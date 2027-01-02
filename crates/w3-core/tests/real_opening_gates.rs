//! 真实开局三症状的内核权威门控回归（R1.4 / R3.1 / R3.2 / R4.1 / R4.6 /
//! ADR 0002 / ADR 0004）：夹具按本机合法导出表的**列形状**运行时注入
//! `OpeningEconomyDef`（500/150）、`unit_costs`（农民 75/0/1）、
//! `production_options`（主城 → 农民）、`tier_requirements`（T1）与
//! `lumber_resources`，而单矿储量 / 名额 / 每趟真值三列保持导出表实际缺列
//! 的 0 中性态（不在内核冻结编译期经典常量）。
//!
//! 反向验证采用形态①「测试内反例 + 元断言防退化」：每条正向断言都配一个
//! 旧缺陷态反例（空腐地被误播、旧 `gold_mine_initial > 0` 门、资源不足拒单），
//! 使旧实现必失败、修复后通过（CODEBUDDY.md §5）。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{
    Command, CommandKind, DefId, EntityId, FactionSlot, FactionUnitRole, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, MeleeMechanismsConstants, OpeningEconomyDef,
    RtsMatch, SCALE, SimFixed, StaticWorld, TownHallConstants, TownHallTier, UnitCostDef, UnitDef,
};

const HALL: DefId = 101;
const PEASANT: DefId = 102;
const MINE: DefId = 103;
const TREE: DefId = 104;
const HUMAN: u8 = 1;
const ENEMY: u8 = 2;
const SEED: u64 = 0x2027_0102;

/// 人族 vs 人族开局经济真值（由装配层运行时注入，不进 `PlayerEconomy::default()`）。
fn classic_opening() -> OpeningEconomyDef {
    OpeningEconomyDef {
        gold: Some(500),
        lumber: Some(150),
        upkeep_tax_percent: Some([0, 30, 60]),
        upkeep_thresholds: Some([(40, 70), (50, 80), (90, 100)]),
        upkeep_row_index: Some(0),
    }
}

fn unit_def(hp: i64, speed_raw: i64) -> UnitDef {
    UnitDef {
        hp,
        mana: 0,
        speed_raw,
        damage: 0,
        range_raw: SCALE,
        supply: 1,
        train_frames: 15,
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

/// 按真实导出表列形状构造定义层：单矿储量 / 名额 / 每趟三列均为 0 缺列态，
/// 采金基础量由导出列 `gather_gold_base` 注入（1），采木每趟量缺列（0）。
fn definitions(opening: Option<OpeningEconomyDef>) -> FrozenDefinitions {
    let mut mechanisms = MeleeMechanismsConstants::default();
    mechanisms.combat.gold_mine_initial = 0;
    mechanisms.combat.gold_mine_max_workers = 0;
    mechanisms.combat.gold_mine_per_tick = 0;
    mechanisms.combat.gather_gold_base = 1;
    mechanisms.combat.gather_lumber_base = 0;
    mechanisms.combat.rooted_ancients_block_move = true;
    let roles = BTreeMap::from([
        (HALL, role(FactionSlot::First, true, false)),
        (PEASANT, role(FactionSlot::First, false, true)),
        (MINE, role(FactionSlot::Neutral, true, false)),
        (TREE, role(FactionSlot::Neutral, true, false)),
    ]);
    let costs = BTreeMap::from([
        (
            HALL,
            UnitCostDef {
                gold_cost: 385,
                lumber_cost: 205,
                food_used: 0,
                food_made: 12,
            },
        ),
        (
            PEASANT,
            UnitCostDef {
                gold_cost: 75,
                lumber_cost: 0,
                food_used: 1,
                food_made: 0,
            },
        ),
        (
            MINE,
            UnitCostDef {
                gold_cost: 0,
                lumber_cost: 0,
                food_used: 0,
                food_made: 0,
            },
        ),
        (
            TREE,
            UnitCostDef {
                gold_cost: 0,
                lumber_cost: 0,
                food_used: 0,
                food_made: 0,
            },
        ),
    ]);
    let mut defs = FrozenDefinitions::new(
        vec![
            (HALL, unit_def(1500, 0)),
            (PEASANT, unit_def(220, 190 * 65536)),
            (MINE, unit_def(150000, 0)),
            (TREE, unit_def(100, 0)),
        ],
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .expect("reason=valid_fixture_definitions")
    .with_faction_unit_roles(roles)
    .with_unit_costs(costs)
    .with_production_options(BTreeMap::from([(HALL, BTreeSet::from([PEASANT]))]))
    .with_lumber_resources(BTreeSet::from([TREE]))
    .with_town_hall_upgrade(
        TownHallConstants::default(),
        BTreeSet::from([HALL]),
        BTreeMap::from([(PEASANT, TownHallTier::T1)]),
    )
    .with_melee_mechanisms(mechanisms);
    if let Some(opening) = opening {
        defs = defs.with_opening_economy(opening);
    }
    defs
}

fn make(defs: FrozenDefinitions) -> RtsMatch {
    let config = MatchConfig {
        seed: SEED,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    RtsMatch::create_with_definitions(config, StaticWorld::open_world(96, 96, SimFixed::ONE), defs)
}

fn spawn(seq: u32, owner: u8, def_id: DefId, x: i64, y: i64) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        seq,
        CommandKind::Spawn {
            x: SimFixed::from_raw(x * SCALE),
            y: SimFixed::from_raw(y * SCALE),
            hp: match def_id {
                MINE => 150000,
                HALL => 1500,
                TREE => 100,
                _ => 220,
            },
            speed: SimFixed::from_raw(if def_id == PEASANT { 190 * 65536 } else { 1 }),
            attack_damage: 0,
            attack_range: SimFixed::from_raw(SCALE),
            unit_def: def_id,
            facing: 0,
        },
    )
}

/// 帧 0 双人族开局：双方各 1 主城 + 5 农民，中立金矿 1 座 + 树 1 棵。
fn opening_match(
    opening: Option<OpeningEconomyDef>,
) -> (RtsMatch, Vec<EntityId>, EntityId, EntityId, EntityId) {
    let mut sim = make(definitions(opening));
    let mut seq = 1;
    for (owner, base_x) in [(HUMAN, 20i64), (ENEMY, 60i64)] {
        sim.submit_command(spawn(seq, owner, HALL, base_x, 20))
            .expect("reason=spawn_hall_ok");
        seq += 1;
        for i in 0..5 {
            sim.submit_command(spawn(seq, owner, PEASANT, base_x + 2 + i, 24))
                .expect("reason=spawn_peasant_ok");
            seq += 1;
        }
    }
    sim.submit_command(spawn(seq, 0, MINE, 25, 20))
        .expect("reason=spawn_mine_ok");
    seq += 1;
    sim.submit_command(spawn(seq, 0, TREE, 20, 16))
        .expect("reason=spawn_tree_ok");
    sim.step();
    let snap = sim.capture_snapshot();
    let hall = EntityId::new(
        snap.positions
            .iter()
            .find(|p| p.owner == HUMAN && p.def_id == HALL)
            .expect("reason=human_hall_exists")
            .entity,
    )
    .expect("reason=valid_hall_id");
    let workers: Vec<EntityId> = snap
        .positions
        .iter()
        .filter(|p| p.owner == HUMAN && p.def_id == PEASANT)
        .map(|p| EntityId::new(p.entity).expect("reason=valid_peasant_id"))
        .collect();
    let mine = EntityId::new(
        snap.positions
            .iter()
            .find(|p| p.def_id == MINE)
            .expect("reason=mine_exists")
            .entity,
    )
    .expect("reason=valid_mine_id");
    let tree = EntityId::new(
        snap.positions
            .iter()
            .find(|p| p.def_id == TREE)
            .expect("reason=tree_exists")
            .entity,
    )
    .expect("reason=valid_tree_id");
    (sim, workers, hall, mine, tree)
}

fn advance(sim: &mut RtsMatch, frames: u64) {
    for _ in 0..frames {
        sim.step();
    }
}

/// 人族 vs 人族开局内核腐地格为空；`SeedBlight` 是腐地非空的唯一来源，
/// 故真窗口腐地视觉归表现层（client-owner）。
#[test]
fn human_vs_human_blight_cells_empty_and_seed_command_is_sensitive() {
    let (mut sim, workers, _hall, _mine, _tree) = opening_match(Some(classic_opening()));
    advance(&mut sim, 60);
    let snap = sim.capture_snapshot();
    assert!(
        snap.faction_mechanics.blight_cells.is_empty(),
        "reason=human_vs_human_blight_cells_empty"
    );
    assert!(
        snap.faction_mechanics.blight_progress.is_empty(),
        "reason=no_blight_source_registered"
    );
    // 反向验证反例：误发一次 SeedBlight 立即使同一断言族验红。
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(61),
        HUMAN,
        99,
        GameplayCommandKind::SeedBlight {
            source: workers[0],
            cell_x: 1,
            cell_y: 1,
        },
    ))
    .expect("reason=seed_blight_command_accepted");
    sim.step();
    assert!(
        !sim.capture_snapshot()
            .faction_mechanics
            .blight_cells
            .is_empty(),
        "reason=seed_blight_makes_blight_nonempty_meta_assertion"
    );
}

/// 旧缺陷态：单矿储量真值缺列（0）时 `is_gold_mine_entity` 返回 false，
/// `Gather` 回落成一次性入账 `gather_gold_base = 1`；修复后采金往返闭环启用。
#[test]
fn gold_roundtrip_enabled_without_injected_mine_initial() {
    let defs = definitions(Some(classic_opening()));
    assert_eq!(
        defs.melee_mechanisms().combat.gold_mine_initial,
        0,
        "reason=defect_state_missing_mine_initial"
    );
    assert_eq!(
        defs.melee_mechanisms().combat.gather_gold_base,
        1,
        "reason=injected_one_shot_gold_baseline"
    );
    let (mut sim, workers, _hall, mine, _tree) = opening_match(Some(classic_opening()));
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        HUMAN,
        1,
        GameplayCommandKind::Gather {
            unit: workers[0],
            mine,
        },
    ))
    .expect("reason=gather_command_accepted");
    advance(&mut sim, 60);
    let snap = sim.capture_snapshot();
    assert_eq!(
        snap.melee_mechanisms.gold_mine_workers.get(&workers[0]),
        Some(&mine),
        "reason=gold_mine_binding_registered"
    );
    assert!(
        snap.gameplay
            .lumber_harvest
            .workers
            .get(&workers[0])
            .is_some_and(|w| w.is_gold && w.dropoff != EntityId::NONE),
        "reason=gold_roundtrip_worker_registered"
    );
    let gold = sim.player_resources(HUMAN).expect("reason=human_economy").0;
    assert!(
        gold > 501,
        "reason=continuous_gold_income_exceeds_one_shot_defect gold={gold}"
    );
    assert_eq!(
        snap.melee_mechanisms
            .gold_mine_remaining
            .get(&mine)
            .copied()
            .unwrap_or(150000),
        150000 - (gold - 500),
        "reason=gold_mine_reserve_from_authoritative_hp"
    );
}

/// `htow → hpea` 权威门（造价 / 生产选项 / tier / 人口）在 500 金 / 150 木 /
/// 5/12 人口真实开局下全部开放；资源不足反例必须仍拒单（门未放宽）。
#[test]
fn hpea_training_gates_open_and_resource_gate_still_strict() {
    let defs = definitions(Some(classic_opening()));
    assert!(
        defs.can_produce(HALL, PEASANT),
        "reason=town_hall_trains_peasant"
    );
    let cost = defs
        .unit_cost(PEASANT)
        .expect("reason=peasant_cost_registered");
    assert_eq!(
        (cost.gold_cost, cost.lumber_cost, cost.food_used),
        (75, 0, 1),
        "reason=exported_peasant_cost_shape"
    );
    assert_eq!(
        defs.tier_requirement(PEASANT),
        Some(TownHallTier::T1),
        "reason=peasant_t1_requirement"
    );
    let (mut sim, _workers, hall, _mine, _tree) = opening_match(Some(classic_opening()));
    let econ = sim
        .capture_snapshot()
        .gameplay
        .players
        .get(&HUMAN)
        .cloned()
        .expect("reason=human_economy_exists");
    assert_eq!(
        (econ.gold, econ.lumber),
        (500, 150),
        "reason=opening_gold_lumber_projected"
    );
    assert_eq!(
        sim.capture_snapshot()
            .gameplay
            .players
            .get(&HUMAN)
            .map(|e| (e.supply_used, e.supply_cap)),
        Some((5, 12)),
        "reason=opening_supply_projected"
    );
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        HUMAN,
        1,
        GameplayCommandKind::Train {
            producer: hall,
            unit_def: PEASANT,
            is_building: false,
        },
    ))
    .expect("reason=train_command_accepted");
    sim.step();
    assert!(
        sim.capture_snapshot()
            .positions
            .iter()
            .any(|p| p.owner == HUMAN && p.def_id == HALL),
        "reason=hall_alive_after_train"
    );
    advance(&mut sim, 15);
    assert_eq!(
        sim.capture_snapshot()
            .gameplay
            .players
            .get(&HUMAN)
            .map(|e| e.produced),
        Some(1),
        "reason=peasant_training_completed"
    );
    // 反向验证反例：74 金（低于 75 造价）MUST 真拒单，证明资源门未放宽。
    let poor = OpeningEconomyDef {
        gold: Some(74),
        ..classic_opening()
    };
    let (mut poor_sim, _w, poor_hall, _m, _t) = opening_match(Some(poor));
    poor_sim
        .submit_gameplay_command(GameplayCommand::new(
            Frame::new(1),
            HUMAN,
            1,
            GameplayCommandKind::Train {
                producer: poor_hall,
                unit_def: PEASANT,
                is_building: false,
            },
        ))
        .expect("reason=poor_train_command_accepted");
    advance(&mut poor_sim, 20);
    assert_eq!(
        poor_sim
            .capture_snapshot()
            .gameplay
            .players
            .get(&HUMAN)
            .map(|e| e.produced),
        Some(0),
        "reason=insufficient_gold_rejects_training_meta_assertion"
    );
}

/// `HarvestLumber` 在真实开局真值下闭环启用并可入账木材（R1.5 / R3.1）。
#[test]
fn lumber_roundtrip_enabled_under_real_opening_truth() {
    let (mut sim, workers, _hall, _mine, tree) = opening_match(Some(classic_opening()));
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        HUMAN,
        1,
        GameplayCommandKind::HarvestLumber {
            worker: workers[1],
            tree,
        },
    ))
    .expect("reason=harvest_lumber_command_accepted");
    advance(&mut sim, 60);
    let snap = sim.capture_snapshot();
    let lumber = snap
        .gameplay
        .players
        .get(&HUMAN)
        .map(|e| e.lumber)
        .unwrap_or(0);
    assert!(
        lumber > 150,
        "reason=lumber_delivered_to_town_hall lumber={lumber}"
    );
    assert!(
        snap.gameplay.lumber_harvest.rejections.is_empty(),
        "reason=no_lumber_harvest_rejection"
    );
    // 反向验证反例：非木材资源（金矿）作为 tree 目标 MUST 被拒单计数。
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(61),
        HUMAN,
        2,
        GameplayCommandKind::HarvestLumber {
            worker: workers[2],
            tree: _mine,
        },
    ))
    .expect("reason=invalid_harvest_command_accepted");
    sim.step();
    assert!(
        !sim.capture_snapshot()
            .gameplay
            .lumber_harvest
            .rejections
            .is_empty(),
        "reason=non_lumber_resource_rejected_meta_assertion"
    );
}
