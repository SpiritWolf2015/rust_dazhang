//! 开局玩家经济人口初值投影的同模块外置回归（守单文件代码预算）。
//!
//! 覆盖：定义层 `unit_costs` 人口真值 + 静态摆放实体 → 既有
//! `PlayerEconomy.supply_cap` / `supply_used` 精确累加；缺真值表时与既有
//! 基线 `compute_state_hash()` / `capture_snapshot()` 逐字节一致；同源双
//! 实例交错逐帧哈希 / 快照 / `first_difference()` 一致；占 1 人口的英雄经
//! 既有 `Train` → `enqueue_production` → `complete_production` 不再被人口门
//! 拒单；并构造人口上限为 0 的反例元断言证明正式态断言族在缺陷态必失败
//! （ADR 0002 §5-8 / ADR 0004 / R1.2 / R3.2）。

use super::*;
use crate::gameplay::{UnitCostDef, UnitDef};

const SEED: u64 = 0x5eed;
const HUMAN: u8 = 1;
const ENEMY: u8 = 2;
const HALL: DefId = 11;
const FARM: DefId = 12;
const WORKER: DefId = 13;
const ALTAR: DefId = 14;
const HERO: DefId = 15;
/// 缺 `unit_costs` 中性夹具在初值投影落地前的 `compute_state_hash()` 实测
/// 基线；逐字节一致由本常量与撤掉投影的改坏验红共同守住（ADR 0002 §6）。
const BASELINE_NEUTRAL_HASH: u64 = 0x34386214d789219;

/// 合成原创整数单位定义，`supply` 只供既有生产产物增量路径消费。
fn unit_def(supply: i64, train_frames: u32) -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 0,
        speed_raw: SimFixed::from_int(3)
            .expect("reason=bounded_fixture_speed")
            .raw(),
        damage: 0,
        range_raw: 0,
        supply,
        train_frames,
    }
}

/// 五类 `DefId`：人口建筑 / 占人口建筑 / 工人 / 祭坛 / 英雄。
fn units() -> Vec<(DefId, UnitDef)> {
    vec![
        (HALL, unit_def(0, 1)),
        (FARM, unit_def(0, 1)),
        (WORKER, unit_def(1, 1)),
        (ALTAR, unit_def(0, 1)),
        (HERO, unit_def(1, 2)),
    ]
}

/// 冻结人口真值：提供人口与占用人口均为非零整数，数值合成原创 `[待核]`。
fn costs() -> BTreeMap<DefId, UnitCostDef> {
    BTreeMap::from([
        (
            HALL,
            UnitCostDef {
                gold_cost: 0,
                lumber_cost: 0,
                food_used: 0,
                food_made: 10,
            },
        ),
        (
            FARM,
            UnitCostDef {
                gold_cost: 0,
                lumber_cost: 0,
                food_used: 1,
                food_made: 5,
            },
        ),
        (
            WORKER,
            UnitCostDef {
                gold_cost: 0,
                lumber_cost: 0,
                food_used: 2,
                food_made: 0,
            },
        ),
        (
            ALTAR,
            UnitCostDef {
                gold_cost: 0,
                lumber_cost: 0,
                food_used: 0,
                food_made: 0,
            },
        ),
        (
            HERO,
            UnitCostDef {
                gold_cost: 0,
                lumber_cost: 0,
                food_used: 1,
                food_made: 0,
            },
        ),
    ])
}

/// 静态摆放登记段：按稳定索引顺序确定归属与 `EntityId` 生成顺序，
/// 末项是无主中立槽（`owner == 0`），必须被初值投影显式跳过。
fn placements() -> BTreeMap<u32, StaticPlacement> {
    BTreeMap::from([
        (
            1,
            StaticPlacement {
                def_id: HALL,
                owner: HUMAN,
                cell_x: 2,
                cell_y: 3,
            },
        ),
        (
            2,
            StaticPlacement {
                def_id: FARM,
                owner: HUMAN,
                cell_x: 4,
                cell_y: 5,
            },
        ),
        (
            3,
            StaticPlacement {
                def_id: WORKER,
                owner: HUMAN,
                cell_x: 6,
                cell_y: 7,
            },
        ),
        (
            4,
            StaticPlacement {
                def_id: ALTAR,
                owner: HUMAN,
                cell_x: 8,
                cell_y: 9,
            },
        ),
        (
            5,
            StaticPlacement {
                def_id: HALL,
                owner: ENEMY,
                cell_x: 10,
                cell_y: 11,
            },
        ),
        (
            6,
            StaticPlacement {
                def_id: WORKER,
                owner: ENEMY,
                cell_x: 12,
                cell_y: 13,
            },
        ),
        (
            7,
            StaticPlacement {
                def_id: FARM,
                owner: 0,
                cell_x: 14,
                cell_y: 15,
            },
        ),
    ])
}

/// 真值注入态与中性夹具共用同一静态摆放段与四参数冻结定义构造入口。
fn defs(with_costs: bool) -> FrozenDefinitions {
    let base = FrozenDefinitions::new(units(), Vec::new(), Vec::new(), Vec::new())
        .expect("reason=valid_fixture_definitions")
        .with_static_placements(placements());
    if with_costs {
        base.with_unit_costs(costs())
            .with_production_options(BTreeMap::from([(ALTAR, BTreeSet::from([HERO]))]))
    } else {
        base
    }
}

fn world() -> StaticWorld {
    StaticWorld::open_world(32, 32, SimFixed::ONE)
}

/// 生产创建接缝：只传同一组冻结输入，不提交任何出生命令。
fn make(with_costs: bool) -> RtsMatch {
    let defs = defs(with_costs);
    let config = MatchConfig {
        seed: SEED,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    RtsMatch::create_with_definitions(config, world(), defs)
}

fn hero_train() -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(0),
        HUMAN,
        1,
        GameplayCommandKind::Train {
            producer: EntityId::new(4).expect("reason=nonzero_fixture_entity_id"),
            unit_def: HERO,
            is_building: false,
        },
    )
}

/// 真值投影公式：按稳定 `EntityId` 序逐实体累加 `food_made.max(0)` /
/// `food_used.max(0)`，只写既有两字段，不动其它经济字段与随机流。
#[test]
fn static_placements_project_frozen_population_truth_exactly() {
    let sim = make(true);
    let snap = sim.capture_snapshot();
    let players = &snap.gameplay.players;
    assert_eq!(players.len(), 2, "reason=only_positive_owner_slots_created");
    assert!(!players.contains_key(&0), "reason=neutral_owner_excluded");
    assert_eq!(players[&HUMAN].supply_cap, 15, "reason=human_cap_10_plus_5");
    assert_eq!(players[&HUMAN].supply_used, 3, "reason=human_used_1_plus_2");
    assert_eq!(players[&ENEMY].supply_cap, 10, "reason=enemy_cap_10");
    assert_eq!(players[&ENEMY].supply_used, 2, "reason=enemy_used_2");
    for economy in players.values() {
        assert_eq!(economy.gold, 0, "reason=gold_untouched");
        assert_eq!(economy.lumber, 0, "reason=lumber_untouched");
        assert_eq!(economy.produced, 0, "reason=produced_untouched");
        assert!(economy.active, "reason=active_untouched");
    }
    assert_eq!(snap.alive_entities, (1..=7).collect::<Vec<u64>>());
    assert_eq!(snap.rng, SEED, "reason=no_rng_consumed");
    assert!(
        snap.pending_commands.is_empty(),
        "reason=no_commands_written"
    );
    assert_eq!(snap.next_event_seq, 0, "reason=no_historical_events");
    assert_eq!(
        snap.gameplay, sim.gameplay,
        "reason=snapshot_mirrors_authority"
    );
}

/// 缺 `unit_costs` 时全 0，且与既有基线的状态哈希 / 快照逐字节一致。
#[test]
fn missing_unit_costs_is_byte_identical_to_existing_baseline() {
    let sim = make(false);
    let snap = sim.capture_snapshot();
    assert!(
        snap.gameplay.players.is_empty(),
        "reason=no_economy_slots_without_truth"
    );
    assert_eq!(
        sim.compute_state_hash(),
        BASELINE_NEUTRAL_HASH,
        "reason=neutral_hash_matches_pre_projection_baseline"
    );
    let other = make(false);
    assert_eq!(
        snap,
        other.capture_snapshot(),
        "reason=neutral_snapshot_identical"
    );
    assert_eq!(sim.first_difference(&other), None);
    let restored = RtsMatch::restore_snapshot(snap.clone(), world(), sim.config.content_hash)
        .expect("reason=neutral_snapshot_restores");
    assert_eq!(
        restored.capture_snapshot(),
        snap,
        "reason=neutral_roundtrip_identical"
    );
    assert_eq!(
        restored.compute_state_hash(),
        BASELINE_NEUTRAL_HASH,
        "reason=neutral_roundtrip_hash_identical"
    );
}

/// 同源双实例交错逐帧哈希 / 快照 / 首个差异字段一致，并覆盖既有生产路径。
#[test]
fn two_instances_match_frame_hashes_snapshots_and_first_difference() {
    let mut a = make(true);
    let mut b = make(true);
    a.submit_gameplay_command(hero_train())
        .expect("reason=command_a_accepted");
    b.submit_gameplay_command(hero_train())
        .expect("reason=command_b_accepted");
    assert_eq!(a.first_difference(&b), None);
    assert_eq!(
        a.gameplay.players[&HUMAN].supply_cap, 15,
        "reason=interleaved_cap_from_projection"
    );
    assert_eq!(
        a.gameplay.players[&HUMAN].supply_used, 3,
        "reason=interleaved_used_from_projection"
    );
    for frame in 0..12 {
        if frame % 2 == 0 {
            a.step();
            b.step();
        } else {
            b.step();
            a.step();
        }
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=interleaved_diverged frame={frame} diff={:?}",
            a.first_difference(&b)
        );
        assert_eq!(
            a.capture_snapshot(),
            b.capture_snapshot(),
            "reason=interleaved_snapshot_diverged frame={frame}"
        );
        assert_eq!(a.first_difference(&b), None, "reason=first_difference_none");
    }
    let snap = a.capture_snapshot();
    let mut restored = RtsMatch::restore_snapshot(snap, world(), a.config.content_hash)
        .expect("reason=truth_snapshot_restores");
    for _ in 0..6 {
        a.step();
        restored.step();
    }
    assert_eq!(a.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(a.first_difference(&restored), None);
    assert_eq!(
        a.gameplay.players[&HUMAN].produced, 1,
        "reason=restored_hero_produced_once"
    );
    assert_eq!(
        a.gameplay.players[&HUMAN].supply_cap, 16,
        "reason=restored_no_double_counted_cap"
    );
    assert_eq!(
        a.gameplay.players[&HUMAN].supply_used, 4,
        "reason=restored_no_double_counted_used"
    );
}

/// 占 1 人口的英雄不再被人口门拒单；同时用零人口上限反例做元断言。
#[test]
fn fused_one_hero_training_is_not_rejected_by_population_gate() {
    let altar = EntityId::new(4).expect("reason=nonzero_fixture_entity_id");
    let mut formal = make(true);
    formal
        .submit_gameplay_command(hero_train())
        .expect("reason=formal_command_accepted");
    formal.step();
    assert_eq!(
        formal.units[&altar].gameplay.production.len(),
        1,
        "reason=population_gate_admits_hero"
    );
    assert_eq!(formal.units[&altar].gameplay.production[0].unit_def, HERO);
    for _ in 0..6 {
        formal.step();
    }
    assert_eq!(
        formal.gameplay.players[&HUMAN].produced, 1,
        "reason=hero_produced_once"
    );
    assert_eq!(
        formal.gameplay.players[&HUMAN].supply_cap, 16,
        "reason=no_double_counted_static_cap"
    );
    assert_eq!(
        formal.gameplay.players[&HUMAN].supply_used, 4,
        "reason=no_double_counted_static_used"
    );
    assert!(
        formal
            .units
            .values()
            .any(|unit| unit.alive && unit.def_id == HERO && unit.owner == HUMAN),
        "reason=hero_entity_exists"
    );

    // 两态对照（缺陷态定义换边、断言强度不弱化）：`supply_cap = 0` 表示
    // 开局导出表无 `fmade` 提供人口真值、`[待核]` 参考缺口，显式中性放行，
    // 同一 `Train` 仍入队并产出英雄，MUST NOT 把 0 当真实上限拒单。
    let mut neutral = make(true);
    neutral.gameplay.players.get_mut(&HUMAN).unwrap().supply_cap = 0;
    neutral
        .submit_gameplay_command(hero_train())
        .expect("reason=neutral_command_accepted");
    neutral.step();
    assert_eq!(
        neutral.units[&altar].gameplay.production.len(),
        1,
        "reason=zero_cap_is_neutral_not_a_real_cap"
    );
    for _ in 0..6 {
        neutral.step();
    }
    assert_eq!(
        neutral.gameplay.players[&HUMAN].produced, 1,
        "reason=neutral_produces_hero"
    );
    assert!(
        neutral
            .units
            .values()
            .any(|unit| unit.alive && unit.def_id == HERO && unit.owner == HUMAN),
        "reason=neutral_hero_entity_exists"
    );
    // 注入 `fmade` 真值使 `supply_cap > 0`（本夹具由 HALL 10 + FARM 5
    // 投影为 15）后人口门恢复严格：把 `supply_used` 抬到上限，
    // `15 + HERO.food_used(1) > 15` 的同一 `Train` 必被拒单。
    let mut strict = make(true);
    assert!(
        strict.gameplay.players[&HUMAN].supply_cap > 0,
        "reason=cap_comes_from_fmade_truth_projection"
    );
    let cap = strict.gameplay.players[&HUMAN].supply_cap;
    strict.gameplay.players.get_mut(&HUMAN).unwrap().supply_used = cap;
    strict
        .submit_gameplay_command(hero_train())
        .expect("reason=strict_command_accepted");
    strict.step();
    assert!(
        strict.units[&altar].gameplay.production.is_empty(),
        "reason=injected_cap_restores_strict_gate"
    );
    for _ in 0..6 {
        strict.step();
    }
    assert_eq!(
        strict.gameplay.players[&HUMAN].produced, 0,
        "reason=strict_produces_nothing"
    );
    // 元断言防退化：三态权威哈希与生产结果可区分，正式态不恒真。
    assert_ne!(
        formal.compute_state_hash(),
        neutral.compute_state_hash(),
        "reason=neutral_counterexample_is_distinguishable"
    );
    assert_ne!(
        neutral.compute_state_hash(),
        strict.compute_state_hash(),
        "reason=neutral_and_strict_states_are_distinguishable"
    );
}

/// `supply_cap = 0` 中性放行态的双实例交错逐帧哈希 / 快照 /
/// `first_difference()` 与快照往返一致（ADR 0002 §5-8）。
#[test]
fn neutral_cap_two_instances_match_frame_hashes_snapshots_and_first_difference() {
    let mut a = make(true);
    let mut b = make(true);
    a.gameplay.players.get_mut(&HUMAN).unwrap().supply_cap = 0;
    b.gameplay.players.get_mut(&HUMAN).unwrap().supply_cap = 0;
    a.submit_gameplay_command(hero_train())
        .expect("reason=command_a_accepted");
    b.submit_gameplay_command(hero_train())
        .expect("reason=command_b_accepted");
    assert_eq!(a.first_difference(&b), None);
    for frame in 0..12 {
        if frame % 2 == 0 {
            a.step();
            b.step();
        } else {
            b.step();
            a.step();
        }
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=neutral_interleaved_diverged frame={frame} diff={:?}",
            a.first_difference(&b)
        );
        assert_eq!(
            a.capture_snapshot(),
            b.capture_snapshot(),
            "reason=neutral_interleaved_snapshot_diverged frame={frame}"
        );
        assert_eq!(a.first_difference(&b), None, "reason=first_difference_none");
    }
    let snap = a.capture_snapshot();
    let mut restored = RtsMatch::restore_snapshot(snap.clone(), world(), a.config.content_hash)
        .expect("reason=neutral_cap_snapshot_restores");
    assert_eq!(
        restored.capture_snapshot(),
        snap,
        "reason=roundtrip_identical"
    );
    for _ in 0..6 {
        a.step();
        restored.step();
    }
    assert_eq!(a.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(a.first_difference(&restored), None);
    assert_eq!(
        a.gameplay.players[&HUMAN].produced, 1,
        "reason=neutral_cap_produces_hero_once"
    );
}

/// `Build` ④ 门与训练门同口径：真值缺列中性放行、`fmade` 真值注入后
/// 严格拒单；施工占位 / 精确扣费 / 拒单计数路径一字不动。
#[test]
fn building_placement_gate_is_neutral_without_truth_and_strict_with_it() {
    let cell = (20, 20);
    let mut neutral = make(true);
    neutral.gameplay.players.get_mut(&HUMAN).unwrap().supply_cap = 0;
    neutral
        .submit_gameplay_command(farm_build())
        .expect("reason=neutral_build_accepted");
    neutral.step();
    // 本夹具 `train_frames = 1`，施工占位登记后同帧完工并转成占地集合。
    assert!(
        neutral
            .gameplay
            .building_placements
            .occupied_cells
            .contains(&cell),
        "reason=zero_cap_is_neutral_for_build"
    );
    assert_eq!(
        neutral
            .gameplay
            .neutral_buildings
            .placement_rejections
            .get(&FARM),
        None,
        "reason=neutral_build_is_not_rejected"
    );
    // 注入 `fmade` 真值使 `supply_cap > 0` 并把 `supply_used` 抬到上限，
    // `cap + FARM.food_used(1) > cap` 的同一 `Build` 必被拒单。
    let mut strict = make(true);
    let cap = strict.gameplay.players[&HUMAN].supply_cap;
    assert!(cap > 0, "reason=cap_comes_from_fmade_truth_projection");
    strict.gameplay.players.get_mut(&HUMAN).unwrap().supply_used = cap;
    strict
        .submit_gameplay_command(farm_build())
        .expect("reason=strict_build_accepted");
    strict.step();
    assert!(
        !strict
            .gameplay
            .building_placements
            .occupied_cells
            .contains(&cell),
        "reason=injected_cap_restores_strict_build_gate"
    );
    assert_eq!(
        strict
            .gameplay
            .neutral_buildings
            .placement_rejections
            .get(&FARM),
        Some(&1),
        "reason=strict_build_rejection_is_counted"
    );
    assert_ne!(
        neutral.capture_snapshot(),
        strict.capture_snapshot(),
        "reason=neutral_and_strict_states_are_distinguishable"
    );
}

/// `Build` 命令夹具：工人 + 冻结真值 `FARM` + 未被占用的整数格。
fn farm_build() -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(0),
        HUMAN,
        1,
        GameplayCommandKind::Build {
            worker: EntityId::new(3).expect("reason=nonzero_fixture_entity_id"),
            unit_def: FARM,
            cell_x: 20,
            cell_y: 20,
        },
    )
}
