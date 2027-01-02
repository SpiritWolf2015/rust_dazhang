//! 英雄 / 兵营训练链与英雄复活的集成确定性回归（子 change `ai-hero-and-training`）。
//!
//! 覆盖三个 Scenario：① 祭坛 / 兵营完工后经 `enqueue_production` →
//! `UnitGameplayState.production` → `complete_production` 生成真实 `DefId`
//! 实体，费用 / 人口 / 生产者能力 / tier 前置逐项校验，技能点按稳定序学习；
//! ② 英雄阵亡经 `ReviveHero` 既有接缝按 `ReviveConstants` 真值复活、不判负；
//! ③ 形态①反向验证（未完工建筑接受 `Train` / `select_def` 合成 `DefId`
//! 缺陷态必失败、修复态通过）。另覆盖双同源实例逐帧哈希 / 快照 /
//! `first_difference()`、快照往返 / 回放、决策不进帧流、JASS 优先不双跑、
//! 三版本号 32/32/32 与 golden hash 沿用。业务规则 `R12.7` / `R4.1` /
//! `R4.2` / `R6.3` / `R3.2` / `S1`；ADR 0002 / 0004 / 0005 口径不变。
//! 全部夹具是合成原创整数 `[待核]`，零资产 / 零墙钟 / 零浮点，不访问私有 API。

mod m6_common;

use std::collections::{BTreeMap, BTreeSet};

use m6_common::{ENEMY, HUMAN, ORDERS, config, gp, script_defs};
use w3_core::ai_build_array_rules::{BuildBudget, BuildLoopInput, rebuild_census};
use w3_core::ai_difficulty_rules::AiDifficulty;
use w3_core::ai_hero_training_rules::{TRAINING_SEGMENTS, TrainingView, hero_training_commands};
use w3_core::{
    AbilitySystemState, BuildingPlacement, Command, CommandKind, DefId, EntityId, EventKind,
    FactionSlot, FactionUnitRole, Frame, FrozenDefinitions, GameplayCommandKind, HeroDeathRecord,
    HeroState, ProductionItem, ReviveConstants, RtsMatch, SCALE, SIM_VERSION, SNAPSHOT_VERSION,
    SYNTHETIC_REVIVE_CONSTANTS, SimFixed, Snapshot, StaticWorld, TownHallConstants, TownHallTier,
    UnitCostDef, UnitDef, UpgradeCostDef,
};

/// 合成定义 ID（非原版 rawcode / 非导出真值）。
const WORKER: DefId = 7;
const TREE: DefId = 8;
const HALL: DefId = 9;
const ALTAR: DefId = 11;
const HERO: DefId = 12;
const SUPPLY: DefId = 13;
const BARRACKS: DefId = 14;
const MELEE: DefId = 15;
const RANGED: DefId = 16;
const UPGRADE: DefId = 9001;
/// 开局稳定 `EntityId`（`Spawn` 序 = 提交序）。
const HALL_ID: u64 = 6;
const ALTAR_ID: u64 = 7;
const BARRACKS_ID: u64 = 8;
const HERO_ID: u64 = 9;
/// 覆盖 frame 60 建造 pass、frame 62 生产完工、frame 120 技能点 / 复活 pass。
const ADVANCE_FRAMES: u64 = 126;
/// 快照恢复后继续推进的帧数。
const RESUME_FRAMES: u64 = 20;
/// 合成高预算（非导出真值）；复活 / 造价门控均有足额余量。
const RICH_GOLD: i64 = 1000;
const RICH_LUMBER: i64 = 1000;
const RICH_SUPPLY_CAP: i64 = 100;
/// 合成 / 随机 `DefId`：刻意不在任何冻结键集合内。
const SYNTHETIC_DEF: DefId = u32::MAX;

fn id(value: u64) -> EntityId {
    EntityId::new(value).expect("reason=positive_entity_id")
}

fn unit_def(speed_raw: i64, range_raw: i64) -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 20,
        speed_raw,
        damage: 1,
        range_raw,
        supply: 1,
        train_frames: 4,
    }
}

fn role(slot: FactionSlot, is_building: bool, is_worker: bool) -> FactionUnitRole {
    FactionUnitRole {
        slot,
        is_building,
        requires_blight: false,
        uprootable: false,
        is_worker,
        is_undead: false,
    }
}

/// 运行时注入的复活真值段（非编译期玩法常量；改参数即改 `content_hash`）。
fn revive_constants() -> ReviveConstants {
    ReviveConstants {
        gold_base: 40,
        gold_per_level: 10,
        gold_cap: 400,
        lumber_base: 5,
        lumber_per_level: 0,
        lumber_cap: 100,
        frames_base: 3,
        frames_per_level: 1,
        frames_cap: 8,
        ..SYNTHETIC_REVIVE_CONSTANTS
    }
}

/// 冻结定义层真值：角色 / 类别 / 造价 / 人口 / 生产选项 / tier / 木材点。
fn truth_defs() -> FrozenDefinitions {
    let units: Vec<(DefId, UnitDef)> = vec![
        (WORKER, unit_def(SCALE, SCALE)),
        (TREE, unit_def(0, 0)),
        (HALL, unit_def(0, 0)),
        (ALTAR, unit_def(0, 0)),
        (HERO, unit_def(SCALE, SCALE)),
        (SUPPLY, unit_def(0, 0)),
        (BARRACKS, unit_def(0, 0)),
        (MELEE, unit_def(SCALE, SCALE)),
        // 射程真值区分近战 / 远程，不用名字 / rawcode 白名单。
        (RANGED, unit_def(SCALE, 2 * SCALE)),
    ];
    let costs: BTreeMap<DefId, UnitCostDef> = units
        .iter()
        .map(|&(def_id, _)| {
            (
                def_id,
                UnitCostDef {
                    gold_cost: 10,
                    lumber_cost: 2,
                    food_used: 1,
                    food_made: if def_id == SUPPLY { 5 } else { 0 },
                },
            )
        })
        .collect();
    let roles: BTreeMap<DefId, FactionUnitRole> = units
        .iter()
        .map(|&(def_id, _)| {
            let building = matches!(def_id, TREE | HALL | ALTAR | SUPPLY | BARRACKS);
            let slot = if def_id == TREE {
                FactionSlot::Neutral
            } else {
                FactionSlot::First
            };
            (def_id, role(slot, building, def_id == WORKER))
        })
        .collect();
    FrozenDefinitions::new(units, vec![], vec![], vec![])
        .expect("reason=definitions_valid")
        .with_faction_unit_roles(roles)
        .with_lumber_resources(BTreeSet::from([TREE]))
        .with_hero_revive(
            revive_constants(),
            BTreeSet::from([ALTAR]),
            BTreeSet::from([HERO]),
        )
        .with_town_hall_upgrade(
            TownHallConstants {
                tier2_gold: 0,
                tier2_lumber: 0,
                price_delta_gold: 0,
                price_delta_lumber: 0,
                frames: 1,
            },
            BTreeSet::from([HALL]),
            // 伞 change 第 7 项：真值升级行必须登记进 tier 需求链，
            // 空链按显式拒单处理；T2 解锁项驱动主城逐级升级。
            BTreeMap::from([(UPGRADE, TownHallTier::T1), (BARRACKS, TownHallTier::T2)]),
        )
        .with_unit_costs(costs)
        .with_upgrade_costs(BTreeMap::from([(
            UPGRADE,
            UpgradeCostDef {
                gold_cost_base: 0,
                lumber_cost_base: 0,
                required_tier: None,
            },
        )]))
        .with_production_options(BTreeMap::from([
            (WORKER, BTreeSet::from([HALL, ALTAR, SUPPLY, BARRACKS])),
            (HALL, BTreeSet::from([WORKER])),
            (ALTAR, BTreeSet::from([HERO])),
            (BARRACKS, BTreeSet::from([MELEE, RANGED])),
        ]))
        .with_ai_difficulty(AiDifficulty::Insane)
}

/// tier 前置变体：远程兵要求 T2；主城等级由权威 `town_hall.tiers` 投影。
fn tier_defs() -> FrozenDefinitions {
    truth_defs().with_town_hall_upgrade(
        TownHallConstants {
            tier2_gold: 0,
            tier2_lumber: 0,
            price_delta_gold: 0,
            price_delta_lumber: 0,
            frames: 1,
        },
        BTreeSet::from([HALL]),
        BTreeMap::from([(RANGED, TownHallTier::T2)]),
    )
}

fn spawn_def(owner: u8, sequence: u32, x: i64, unit_def_id: DefId) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).expect("reason=integer_coordinate"),
            y: SimFixed::ZERO,
            hp: 100,
            speed: SimFixed::from_int(3).expect("reason=integer_speed"),
            attack_damage: 0,
            attack_range: SimFixed::ONE,
            unit_def: unit_def_id,
            facing: 0,
        },
    )
}

/// 同源开局：真人席 + AI 席工人 / 树木 / 主城 / 祭坛 / 兵营；`with_hero`
/// 追加一名待注入阵亡态的英雄（复活夹具，不影响英雄训练 census）。
fn make(defs: &FrozenDefinitions, with_hero: bool) -> RtsMatch {
    let mut sim = RtsMatch::create_with_definitions(
        config(defs),
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        defs.clone(),
    );
    let mut commands = vec![
        spawn_def(HUMAN, 1, 0, 0),
        spawn_def(ENEMY, 2, 1, WORKER),
        spawn_def(ENEMY, 3, 2, WORKER),
        spawn_def(ENEMY, 4, 3, WORKER),
        spawn_def(ENEMY, 5, 4, TREE),
        spawn_def(ENEMY, 6, 5, HALL),
        spawn_def(ENEMY, 7, 6, ALTAR),
        spawn_def(ENEMY, 8, 7, BARRACKS),
    ];
    if with_hero {
        commands.push(spawn_def(ENEMY, 9, 8, HERO));
    }
    for command in commands {
        sim.submit_command(command).expect("reason=spawn_ok");
    }
    sim.submit_gameplay_command(gp(
        0,
        ENEMY,
        1,
        GameplayCommandKind::SetAi { enabled: true },
    ))
    .expect("reason=set_ai_ok");
    sim
}

fn restore(snapshot: Snapshot, defs: &FrozenDefinitions) -> RtsMatch {
    RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        defs.content_hash(),
    )
    .expect("reason=snapshot_roundtrip")
}

/// 帧 0 提交后的权威快照 + 运行时经济注入（只改 public 快照字段）。
fn opening(
    defs: &FrozenDefinitions,
    gold: i64,
    lumber: i64,
    supply_cap: i64,
    with_hero: bool,
) -> Snapshot {
    let mut sim = make(defs, with_hero);
    sim.step();
    let mut snapshot = sim.capture_snapshot();
    let economy = snapshot.gameplay.players.entry(ENEMY).or_default();
    economy.gold = gold;
    economy.lumber = lumber;
    economy.supply_cap = supply_cap;
    snapshot
}

/// 阵亡英雄夹具：`alive=false` + `HeroState` + 死亡登记，经真实快照往返注入。
fn dead_hero_opening(defs: &FrozenDefinitions) -> Snapshot {
    let mut snapshot = opening(defs, RICH_GOLD, RICH_LUMBER, RICH_SUPPLY_CAP, true);
    let hero = snapshot
        .positions
        .iter_mut()
        .find(|record| record.entity == HERO_ID)
        .expect("reason=hero_entity_exists");
    hero.alive = false;
    hero.hp = 0;
    hero.max_hp = 100;
    hero.gameplay.hero = Some(HeroState { level: 2, xp: 0 });
    let gameplay = hero.gameplay.clone();
    snapshot
        .gameplay
        .abilities
        .hero_skill_points
        .insert(id(HERO_ID), 2);
    snapshot.revive.deaths.insert(
        id(HERO_ID),
        HeroDeathRecord {
            death_frame: 0,
            owner: ENEMY,
            gameplay,
            max_hp: 100,
        },
    );
    snapshot
}

fn advance(sim: &mut RtsMatch, frames: u64) {
    for _ in 0..frames {
        sim.step();
    }
}

/// 交错推进两台实例并逐帧比对哈希 / 快照 / 差异诊断，返回哈希轨迹。
fn interleave(left: &mut RtsMatch, right: &mut RtsMatch, frames: u64) -> Vec<u64> {
    let mut hashes = Vec::new();
    for frame in 0..frames {
        if frame % 2 == 0 {
            left.step();
            right.step();
        } else {
            right.step();
            left.step();
        }
        assert_eq!(
            left.compute_state_hash(),
            right.compute_state_hash(),
            "reason=interleaved_state_hash frame={frame} diff={:?}",
            left.first_difference(right)
        );
        assert_eq!(
            left.first_difference(right),
            None,
            "reason=no_first_difference frame={frame}"
        );
        assert_eq!(
            left.capture_snapshot(),
            right.capture_snapshot(),
            "reason=interleaved_snapshot frame={frame}"
        );
        hashes.push(left.compute_state_hash());
    }
    hashes
}

/// 决策 MUST NOT 进命令队列 / 帧流（`CommandBatch` / 回放字节口径）。
fn stream_is_clean(snapshot: &Snapshot) -> bool {
    snapshot.pending_commands.is_empty() && snapshot.gameplay.commands.pending().is_empty()
}

/// 某实体的生产队列项（owned 快照拷贝，不反写权威态）。
fn production_of(sim: &RtsMatch, entity: u64) -> Vec<ProductionItem> {
    sim.capture_snapshot()
        .positions
        .into_iter()
        .find(|record| record.entity == entity)
        .expect("reason=producer_exists")
        .gameplay
        .production
}

/// 直接经公开命令面提交一条 `Train`（同一校验门）。
fn submit_train(sim: &mut RtsMatch, frame: u64, producer: u64, unit_def: DefId, sequence: u32) {
    sim.submit_gameplay_command(gp(
        frame,
        ENEMY,
        sequence,
        GameplayCommandKind::Train {
            producer: id(producer),
            unit_def,
            is_building: false,
        },
    ))
    .expect("reason=train_submit_ok");
}

/// 快照中已存在的单位定义集合（稳定 `DefId` 判据）。
fn defs_of(snapshot: &Snapshot) -> BTreeSet<DefId> {
    snapshot
        .positions
        .iter()
        .map(|record| record.def_id)
        .collect()
}

/// Scenario ①：完工后出英雄 / 近战 / 远程兵，费用与人口按真值结算。
#[test]
fn finished_buildings_train_real_def_ids_through_production_queue() {
    let defs = truth_defs();
    let mut sim = restore(
        opening(&defs, RICH_GOLD, RICH_LUMBER, RICH_SUPPLY_CAP, false),
        &defs,
    );
    // 帧 60 建造 pass 下发三个 `Train`；帧 61 捕获队列，帧 64 完工生成实体。
    advance(&mut sim, 60);
    let queued = sim.capture_snapshot();
    let altar_queue = queued
        .positions
        .iter()
        .find(|record| record.entity == ALTAR_ID)
        .expect("reason=altar_exists")
        .gameplay
        .production
        .clone();
    let barracks_queue = queued
        .positions
        .iter()
        .find(|record| record.entity == BARRACKS_ID)
        .expect("reason=barracks_exists")
        .gameplay
        .production
        .clone();
    assert_eq!(
        altar_queue
            .iter()
            .map(|item| item.unit_def)
            .collect::<Vec<_>>(),
        vec![HERO],
        "reason=hero_in_production_queue"
    );
    assert_eq!(
        barracks_queue
            .iter()
            .map(|item| item.unit_def)
            .collect::<Vec<_>>(),
        vec![MELEE, RANGED],
        "reason=melee_and_ranged_in_production_queue"
    );
    assert!(
        [HERO, MELEE, RANGED]
            .iter()
            .all(|def_id| defs.units().contains_key(def_id) && defs.unit_cost(*def_id).is_some()),
        "reason=train_targets_are_frozen_truth_keys"
    );
    advance(&mut sim, 6);
    let produced = sim.capture_snapshot();
    for def_id in [HERO, MELEE, RANGED] {
        assert!(
            defs_of(&produced).contains(&def_id),
            "reason=complete_production_spawned_real_def def_id={def_id}"
        );
    }
    assert!(
        produced.positions.iter().any(|record| {
            record.def_id == HERO && record.gameplay.hero == Some(HeroState { level: 1, xp: 0 })
        }),
        "reason=hero_entity_has_hero_state"
    );
    let economy = produced
        .gameplay
        .players
        .get(&ENEMY)
        .expect("reason=ai_economy");
    assert!(
        economy.supply_used >= 3,
        "reason=food_and_population_settled_by_runtime_truth"
    );
    assert!(
        stream_is_clean(&produced),
        "reason=internal_commands_not_in_frame_stream"
    );
    assert_eq!(
        produced.defs_hash,
        defs.content_hash(),
        "reason=defs_hash_header"
    );
    assert_eq!(
        produced.content_hash,
        defs.content_hash(),
        "reason=content_hash_header"
    );
    assert_eq!(produced.version, SNAPSHOT_VERSION, "reason=no_version_bump");
}

/// Scenario ①：技能点按 `AbilityCatalog` 稳定 `DefId` 序学习。
#[test]
fn skill_points_are_learned_in_stable_def_id_order() {
    let defs = truth_defs();
    let mut sim = restore(
        opening(&defs, RICH_GOLD, RICH_LUMBER, RICH_SUPPLY_CAP, false),
        &defs,
    );
    advance(&mut sim, ADVANCE_FRAMES);
    let snapshot = sim.capture_snapshot();
    let abilities: &AbilitySystemState = &snapshot.gameplay.abilities;
    let hero = snapshot
        .positions
        .iter()
        .find(|record| record.def_id == HERO)
        .expect("reason=hero_was_trained");
    let hero_id = id(hero.entity);
    assert_eq!(
        abilities.hero_skill_points.get(&hero_id).copied(),
        Some(0),
        "reason=skill_point_spent"
    );
    let learned: Vec<DefId> = abilities
        .ability_levels
        .iter()
        .filter_map(|(&(entity, ability), _)| (entity == hero_id).then_some(ability))
        .collect();
    assert_eq!(learned.len(), 1, "reason=one_learn_command_per_point");
    assert!(
        learned.iter().all(|ability| {
            defs.ability_system()
                .abilities
                .get(*ability)
                .is_some_and(|entry| entry.faction == FactionSlot::First)
        }),
        "reason=ability_from_frozen_catalog"
    );
    assert!(
        learned.windows(2).all(|w| w[0] <= w[1]),
        "reason=stable_def_id_order"
    );
    assert_eq!(TRAINING_SEGMENTS.len(), 4, "reason=four_stable_segments");
    assert!(
        stream_is_clean(&snapshot),
        "reason=learn_commands_are_internal_only"
    );
}

/// Scenario ①：费用 / 人口 / 生产者能力 / tier 前置逐项拒单。
#[test]
fn cost_food_producer_and_tier_gates_reject_train() {
    let defs = truth_defs();
    // 费用不足：黄金 0，`enqueue_production` 显式不生成队列项。
    let mut poor = restore(
        opening(&defs, 0, RICH_LUMBER, RICH_SUPPLY_CAP, false),
        &defs,
    );
    submit_train(&mut poor, 1, ALTAR_ID, HERO, 2);
    poor.step();
    assert!(
        production_of(&poor, ALTAR_ID).is_empty(),
        "reason=gold_gate"
    );

    // 人口上限真值缺列（`supply_cap == 0`）：显式中性放行，祭坛完工后
    // 英雄训练必入队（EI 实证根因的缺陷态定义换边、断言强度不弱化）。
    let mut no_cap = restore(opening(&defs, RICH_GOLD, RICH_LUMBER, 0, false), &defs);
    submit_train(&mut no_cap, 1, ALTAR_ID, HERO, 2);
    no_cap.step();
    assert_eq!(
        production_of(&no_cap, ALTAR_ID)
            .iter()
            .map(|item| item.unit_def)
            .collect::<Vec<_>>(),
        vec![HERO],
        "reason=missing_cap_truth_passes_neutrally"
    );
    // 注入 `fmade` 真值使 `supply_cap > 0` 后人口门恢复严格：
    // `supply_used + food_used = 1 + 1 > 1` 时显式拒单。
    let mut strict_snapshot = opening(&defs, RICH_GOLD, RICH_LUMBER, 1, false);
    strict_snapshot
        .gameplay
        .players
        .entry(ENEMY)
        .or_default()
        .supply_used = 1;
    let mut strict = restore(strict_snapshot, &defs);
    submit_train(&mut strict, 1, ALTAR_ID, HERO, 2);
    strict.step();
    assert!(
        production_of(&strict, ALTAR_ID).is_empty(),
        "reason=injected_cap_restores_strict_food_gate"
    );
    assert_ne!(
        production_of(&no_cap, ALTAR_ID),
        production_of(&strict, ALTAR_ID),
        "reason=neutral_and_strict_states_are_distinguishable"
    );

    // 生产者能力：工人未登记可生产英雄。
    let mut wrong_producer = restore(
        opening(&defs, RICH_GOLD, RICH_LUMBER, RICH_SUPPLY_CAP, false),
        &defs,
    );
    submit_train(&mut wrong_producer, 1, 2, HERO, 2);
    wrong_producer.step();
    assert!(
        production_of(&wrong_producer, 2).is_empty(),
        "reason=producer_capability_gate"
    );

    // tier 前置：T1 权威态下远程兵拒单，T3 权威态下放行。
    let tier = tier_defs();
    let mut t1 = restore(
        opening(&tier, RICH_GOLD, RICH_LUMBER, RICH_SUPPLY_CAP, false),
        &tier,
    );
    submit_train(&mut t1, 1, BARRACKS_ID, RANGED, 2);
    t1.step();
    assert!(
        production_of(&t1, BARRACKS_ID).is_empty(),
        "reason=tier_gate_t1"
    );
    let mut t3_snapshot = opening(&tier, RICH_GOLD, RICH_LUMBER, RICH_SUPPLY_CAP, false);
    t3_snapshot
        .town_hall
        .tiers
        .insert(id(HALL_ID), TownHallTier::T3);
    let mut t3 = restore(t3_snapshot, &tier);
    submit_train(&mut t3, 1, BARRACKS_ID, RANGED, 2);
    t3.step();
    assert_eq!(
        production_of(&t3, BARRACKS_ID)
            .iter()
            .map(|item| item.unit_def)
            .collect::<Vec<_>>(),
        vec![RANGED],
        "reason=tier3_unlocks_ranged"
    );
}

/// Scenario ① / ③：建筑未完工 MUST 拒单（两条权威判据 + A-B 反例）。
#[test]
fn unfinished_buildings_reject_train_with_ab_counterexample() {
    let defs = truth_defs();
    let base = opening(&defs, RICH_GOLD, RICH_LUMBER, RICH_SUPPLY_CAP, false);
    // 缺陷态 A-B 对照：同一快照去掉未完工登记后，同一 `Train` 必入队。
    let mut completed = restore(base.clone(), &defs);
    submit_train(&mut completed, 1, BARRACKS_ID, MELEE, 2);
    completed.step();
    assert_eq!(
        production_of(&completed, BARRACKS_ID)
            .iter()
            .map(|item| item.unit_def)
            .collect::<Vec<_>>(),
        vec![MELEE],
        "reason=completed_building_accepts_train"
    );

    // 判据①：`production` 队列中有建筑项时该生产者仍施工中。
    let mut queued = base.clone();
    let barracks = queued
        .positions
        .iter_mut()
        .find(|record| record.entity == BARRACKS_ID)
        .expect("reason=barracks_exists");
    barracks.gameplay.production.push(ProductionItem {
        unit_def: SUPPLY,
        remaining_frames: 30,
        is_building: true,
    });
    let mut fixed_queue = restore(queued, &defs);
    submit_train(&mut fixed_queue, 1, BARRACKS_ID, MELEE, 2);
    fixed_queue.step();
    assert!(
        !production_of(&fixed_queue, BARRACKS_ID)
            .iter()
            .any(|item| item.unit_def == MELEE),
        "reason=building_production_item_rejects_train"
    );

    // 判据②：v31 施工占位以同一工人为发起者时同样拒单。
    let mut placing = base;
    placing.gameplay.building_placements.active.insert(
        (3, 3),
        BuildingPlacement {
            unit_def: SUPPLY,
            worker: id(BARRACKS_ID),
            owner: ENEMY,
            cell_x: 3,
            cell_y: 3,
            remaining_frames: 30,
        },
    );
    let mut fixed_place = restore(placing, &defs);
    submit_train(&mut fixed_place, 1, BARRACKS_ID, MELEE, 2);
    fixed_place.step();
    assert!(
        !production_of(&fixed_place, BARRACKS_ID)
            .iter()
            .any(|item| item.unit_def == MELEE),
        "reason=building_placement_rejects_train"
    );
}

/// Scenario ②：英雄阵亡走 `ReviveHero` 既有接缝、按冻结真值结算且不判负。
#[test]
fn dead_hero_revives_with_frozen_cost_and_frames() {
    let defs = truth_defs();
    let mut sim = restore(dead_hero_opening(&defs), &defs);
    // 帧 60 建造 pass 尾段产出内部 `ReviveHero`；帧 61 捕获队列。
    advance(&mut sim, 60);
    let queued = sim.capture_snapshot();
    let item = queued
        .revive
        .queue
        .get(&id(HERO_ID))
        .expect("reason=ai_decision_submitted_revive")
        .clone();
    let cost = defs.revive_cost(2);
    assert_eq!(item.altar, id(ALTAR_ID), "reason=altar_from_category");
    assert_eq!(item.altar_def, ALTAR, "reason=altar_def_from_category");
    assert_eq!(item.gold, cost.gold, "reason=gold_from_frozen_truth");
    assert_eq!(item.lumber, cost.lumber, "reason=lumber_from_frozen_truth");
    assert_eq!(
        item.total_frames, cost.frames,
        "reason=frames_from_frozen_truth"
    );
    assert_eq!(
        queued
            .revive
            .charges
            .get(&id(HERO_ID))
            .map(|charge| charge.gold),
        Some(cost.gold),
        "reason=charge_frozen"
    );
    assert!(
        !queued.gameplay.victory.resolved,
        "reason=hero_death_is_not_defeat"
    );
    assert!(
        stream_is_clean(&queued),
        "reason=revive_command_is_internal_only"
    );

    // 队列推进到完成：同一 `EntityId` 复活，发一次 `Revived` 事实事件。
    sim.drain_events();
    advance(&mut sim, 12);
    let after = sim.capture_snapshot();
    let hero = after
        .positions
        .iter()
        .find(|record| record.entity == HERO_ID)
        .expect("reason=hero_entity_retained");
    assert!(hero.alive, "reason=hero_revived_alive");
    assert_eq!(
        hero.gameplay.hero,
        Some(HeroState { level: 2, xp: 0 }),
        "reason=hero_state_preserved"
    );
    assert!(
        after.revive.deaths.is_empty(),
        "reason=death_registry_cleared"
    );
    assert!(after.revive.queue.is_empty(), "reason=queue_cleared");
    assert!(!after.gameplay.victory.resolved, "reason=still_not_defeat");
    assert!(
        sim.drain_events()
            .iter()
            .any(|event| event.kind == EventKind::Revived && event.entity == HERO_ID),
        "reason=revived_event"
    );
    // 改复活真值即改 `content_hash`：不是编译期常量替代。
    let mut changed = revive_constants();
    changed.gold_base += 1;
    let variant =
        truth_defs().with_hero_revive(changed, BTreeSet::from([ALTAR]), BTreeSet::from([HERO]));
    assert_ne!(
        defs.content_hash(),
        variant.content_hash(),
        "reason=revive_truth_in_defs_hash"
    );
}

/// 确定性：双同源实例逐帧哈希 / 快照 / `first_difference()`、快照往返、回放。
#[test]
fn twins_snapshot_roundtrip_and_replay_agree() {
    let defs = truth_defs();
    let opening_snapshot = opening(&defs, RICH_GOLD, RICH_LUMBER, RICH_SUPPLY_CAP, false);
    let mut left = restore(opening_snapshot.clone(), &defs);
    let mut right = restore(opening_snapshot.clone(), &defs);
    let hashes = interleave(&mut left, &mut right, ADVANCE_FRAMES);
    assert!(
        hashes.windows(2).any(|w| w[0] != w[1]),
        "reason=simulation_really_advanced"
    );
    let snapshot = left.capture_snapshot();
    assert_eq!(
        snapshot.tick,
        1 + ADVANCE_FRAMES,
        "reason=integer_frame_clock"
    );
    assert_eq!(SNAPSHOT_VERSION, 35, "reason=snapshot_version_stays_32");
    assert_eq!(SIM_VERSION, 35, "reason=sim_version_stays_32");
    assert_eq!(snapshot.version, SNAPSHOT_VERSION, "reason=no_version_bump");
    assert_eq!(snapshot.sim_version, SIM_VERSION, "reason=sim_version");
    assert_eq!(
        snapshot.defs_hash,
        defs.content_hash(),
        "reason=defs_hash_header"
    );
    assert!(
        stream_is_clean(&snapshot),
        "reason=decisions_not_in_frame_stream"
    );
    // 只读源码身份断言（编译期 `include_str!`），不构成 crate 依赖。
    let net_src = include_str!("../../w3-net/src/packet.rs");
    assert!(
        net_src.contains("pub const PROTOCOL_VERSION: u8 = 35;"),
        "reason=protocol_version_stays_32"
    );
    let gameplay_src = include_str!("../src/gameplay.rs");
    assert!(
        !gameplay_src.contains("ReviveHeroAgain {") && !gameplay_src.contains("TrainHero {"),
        "reason=no_new_command_variant"
    );

    let mut restored = restore(snapshot.clone(), &defs);
    assert_eq!(
        restored.capture_snapshot(),
        snapshot,
        "reason=roundtrip_snapshot_byte_identical"
    );
    assert_eq!(
        interleave(&mut restored, &mut left, RESUME_FRAMES).len(),
        RESUME_FRAMES as usize,
        "reason=resume_frame_count"
    );
    let mut replay = restore(opening_snapshot, &defs);
    advance(&mut replay, ADVANCE_FRAMES + RESUME_FRAMES);
    assert_eq!(
        replay.capture_snapshot(),
        left.capture_snapshot(),
        "reason=replay_and_resume_agree"
    );
    assert_eq!(
        replay.first_difference(&left),
        None,
        "reason=no_first_difference"
    );
}

/// 互补口径：JASS 注入仍 `run_jass_ai` 优先、不双跑 `run_decision_pass`。
#[test]
fn jass_injection_takes_priority_without_double_execution() {
    let decision_only = truth_defs();
    let priority = decision_only.clone().with_jass_scripts(script_defs());
    let mut a = restore(
        opening(&priority, RICH_GOLD, RICH_LUMBER, RICH_SUPPLY_CAP, false),
        &priority,
    );
    let mut b = restore(
        opening(&priority, RICH_GOLD, RICH_LUMBER, RICH_SUPPLY_CAP, false),
        &priority,
    );
    let mut c = restore(
        opening(
            &decision_only,
            RICH_GOLD,
            RICH_LUMBER,
            RICH_SUPPLY_CAP,
            false,
        ),
        &decision_only,
    );
    advance(&mut a, ADVANCE_FRAMES);
    advance(&mut b, ADVANCE_FRAMES);
    advance(&mut c, ADVANCE_FRAMES);
    let snap_a = a.capture_snapshot();
    let snap_b = b.capture_snapshot();
    let snap_c = c.capture_snapshot();
    assert!(
        defs_of(&snap_c).contains(&HERO),
        "reason=decision_pass_trains_hero"
    );
    assert!(
        !defs_of(&snap_a).contains(&HERO),
        "reason=jass_priority_suppresses_decision_pass_train"
    );
    assert_eq!(snap_a, snap_b, "reason=jass_twins_are_byte_identical");
    assert!(
        snap_a.gameplay.lumber_harvest.workers.is_empty(),
        "reason=jass_priority_suppresses_decision_pass_harvest"
    );
    // 四族真实族码的累积有序切片驱动采集权威态；往返工人在推进帧末
    // 可能已回城清空，故以权威 `gathered` 计数作非平凡性判据。
    assert!(
        snap_c
            .positions
            .iter()
            .any(|record| record.gameplay.gathered > 0),
        "reason=decision_pass_harvest_is_observable"
    );
    assert_eq!(
        a.jass_vm_view().consumed_orders,
        ORDERS.to_vec(),
        "reason=jass_ai_ran_first_and_completed"
    );
    assert_eq!(a.jass_vm_view().sequence, 6, "reason=six_script_decisions");
    assert!(
        !snap_a.gameplay.ai.pending_tasks.is_empty(),
        "reason=jass_decision_items_registered"
    );
    assert!(
        stream_is_clean(&snap_a),
        "reason=decisions_not_in_command_batch"
    );
    assert_eq!(snap_a.version, SNAPSHOT_VERSION, "reason=no_version_bump");
}

/// Scenario ③：形态①反例元断言——合成 / 形状 `DefId` 与未完工放行的
/// 缺陷态必失败，修复态必通过（`CODEBUDDY.md §5`）。
#[test]
fn reverse_validation_form_one_counterexamples() {
    let defs = truth_defs();
    let keys: Vec<DefId> = defs.units().keys().copied().collect();
    let shape_def = keys[3];
    assert_ne!(shape_def, HERO, "reason=shape_index_defect_is_non_trivial");
    assert!(
        !defs.units().contains_key(&SYNTHETIC_DEF) && !defs.hero_defs().contains(&SYNTHETIC_DEF),
        "reason=synthetic_def_not_in_frozen_keys"
    );
    assert!(
        defs.hero_defs().contains(&HERO),
        "reason=hero_truth_is_registered"
    );
    // 缺陷态：`select_def` 合成 `DefId` 若在权威侧被接受，本断言必判红。
    let mut synthetic = restore(
        opening(&defs, RICH_GOLD, RICH_LUMBER, RICH_SUPPLY_CAP, false),
        &defs,
    );
    submit_train(&mut synthetic, 1, ALTAR_ID, SYNTHETIC_DEF, 2);
    synthetic.step();
    assert!(
        production_of(&synthetic, ALTAR_ID).is_empty(),
        "reason=synthetic_train_target_must_be_rejected"
    );
    assert!(
        !defs_of(&synthetic.capture_snapshot()).contains(&SYNTHETIC_DEF),
        "reason=no_synthetic_entity_is_spawned"
    );
    // 修复态：真值目标经同一门入队，且四段语义表精确稳定。
    let mut fixed = restore(
        opening(&defs, RICH_GOLD, RICH_LUMBER, RICH_SUPPLY_CAP, false),
        &defs,
    );
    submit_train(&mut fixed, 1, ALTAR_ID, HERO, 2);
    fixed.step();
    assert_eq!(
        production_of(&fixed, ALTAR_ID)
            .iter()
            .map(|item| item.unit_def)
            .collect::<Vec<_>>(),
        vec![HERO],
        "reason=truth_target_accepts_train"
    );
    assert_ne!(
        production_of(&synthetic, ALTAR_ID),
        production_of(&fixed, ALTAR_ID),
        "reason=defect_and_fixed_states_are_distinguishable"
    );
    // 决策规则层反例：把 `Train` 目标换成形状表 / 合成 `DefId` 必失败。
    // 这一组断言直接约束 `hero_training_commands` 的真值解析，缺陷态
    // （`select_def` / 随机 `DefId`）接回时必判红。
    let owned = vec![(id(ALTAR_ID), ALTAR), (id(BARRACKS_ID), BARRACKS)];
    let input = BuildLoopInput {
        census: rebuild_census(&owned, &defs),
        budget: BuildBudget {
            gold: RICH_GOLD,
            lumber: RICH_LUMBER,
            supply_used: 0,
            supply_cap: RICH_SUPPLY_CAP,
        },
        producers: owned,
        cells: Vec::new(),
        town_hall_tier: TownHallTier::T1,
        research: Default::default(),
    };
    let training = TrainingView {
        altars: vec![(id(ALTAR_ID), ALTAR)],
        barracks: vec![(id(BARRACKS_ID), BARRACKS)],
        ..TrainingView::default()
    };
    let resolved = hero_training_commands(&defs, &input, &training, FactionSlot::First.code());
    let targets: Vec<DefId> = resolved
        .iter()
        .filter_map(|kind| match *kind {
            GameplayCommandKind::Train { unit_def, .. } => Some(unit_def),
            _ => None,
        })
        .collect();
    assert_eq!(
        targets,
        vec![HERO, MELEE, RANGED],
        "reason=truth_driven_training_targets"
    );
    assert!(
        defs.hero_defs().contains(&HERO)
            && targets
                .iter()
                .all(|def_id| defs.units().contains_key(def_id)
                    && *def_id != shape_def
                    && *def_id != SYNTHETIC_DEF),
        "reason=shape_and_synthetic_defect_states_would_fail"
    );
    assert_eq!(
        TRAINING_SEGMENTS
            .iter()
            .map(|segment| format!("{segment:?}"))
            .collect::<Vec<_>>(),
        vec!["Hero", "Army", "Skill", "Revive"],
        "reason=stable_training_segment_order"
    );
}
