//! v34 开局经济真值与 R3.2 维护费三档的确定性回归（ADR 0002 / ADR 0004）。
//!
//! 覆盖：`FrozenDefinitions::with_opening_economy()` 真值注入在帧零投影
//! 500 金 / 150 木与人口四字段；R3.2 三档采金税率 0% / 30% / 60% 与
//! `(40,70)` / `(50,80)` / `(90,100)` 三行按全局索引 0..=2 选行，在唯一
//! `gather()` 路径一次性折减；缺真值段合成路径逐字节中性；`defs_hash` /
//! `content_hash` / 状态哈希 / 快照 / `first_difference()` 四处同步；
//! 并含 `CODEBUDDY.md §5` 形态①缺陷态 A-B 对照与反例元断言。

use std::collections::BTreeMap;

use w3_core::{
    CombatConstants, Command, CommandKind, DefId, EntityId, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, MeleeMechanismsConstants, OpeningEconomyDef,
    PlayerEconomy, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION, SimFixed, StateHasher, StaticPlacement,
    StaticWorld, UnitCostDef, UnitDef, hash_defs_opening_tail,
};

const SEED: u64 = 0x5eed;
const HUMAN: u8 = 1;
const ENEMY: u8 = 2;
const HALL: DefId = 11;
const WORKER: DefId = 13;

fn fixed(value: i64) -> SimFixed {
    SimFixed::from_int(value).expect("reason=bounded_fixture_fixed")
}

fn fixture_units() -> Vec<(DefId, UnitDef)> {
    vec![
        (
            HALL,
            UnitDef {
                hp: 100,
                mana: 0,
                speed_raw: 0,
                damage: 0,
                range_raw: 0,
                supply: 0,
                train_frames: 1,
            },
        ),
        (
            WORKER,
            UnitDef {
                hp: 100,
                mana: 0,
                speed_raw: fixed(3).raw(),
                damage: 0,
                range_raw: 0,
                supply: 1,
                train_frames: 1,
            },
        ),
    ]
}

/// 合成原创整数真值（非原版数值，只用于确定性口径断言，ADR 0004）。
fn fixture_costs(worker_food_used: i64) -> BTreeMap<DefId, UnitCostDef> {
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
            WORKER,
            UnitCostDef {
                gold_cost: 0,
                lumber_cost: 0,
                food_used: worker_food_used,
                food_made: 0,
            },
        ),
    ])
}

/// 稳定索引顺序的静态摆放：两活跃席位各一主城一工人，另含中立槽。
fn fixture_placements() -> BTreeMap<u32, StaticPlacement> {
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
                def_id: WORKER,
                owner: HUMAN,
                cell_x: 4,
                cell_y: 5,
            },
        ),
        (
            3,
            StaticPlacement {
                def_id: HALL,
                owner: ENEMY,
                cell_x: 6,
                cell_y: 7,
            },
        ),
        (
            4,
            StaticPlacement {
                def_id: WORKER,
                owner: ENEMY,
                cell_x: 8,
                cell_y: 9,
            },
        ),
        (
            5,
            StaticPlacement {
                def_id: HALL,
                owner: 0,
                cell_x: 10,
                cell_y: 11,
            },
        ),
    ])
}

/// R3.1 / R3.2 1.27a 拍板真值段：500 金 / 150 木、税率 0/30/60、
/// 阈值 fallback 三行与全局选行索引 0。
fn classic_opening() -> OpeningEconomyDef {
    OpeningEconomyDef {
        gold: Some(500),
        lumber: Some(150),
        upkeep_tax_percent: Some([0, 30, 60]),
        upkeep_thresholds: Some([(40, 70), (50, 80), (90, 100)]),
        upkeep_row_index: Some(0),
    }
}

fn build_defs(
    opening: Option<OpeningEconomyDef>,
    combat: Option<CombatConstants>,
    worker_food_used: i64,
) -> FrozenDefinitions {
    let mut defs = FrozenDefinitions::new(fixture_units(), Vec::new(), Vec::new(), Vec::new())
        .expect("reason=valid_fixture_units")
        .with_static_placements(fixture_placements())
        .with_unit_costs(fixture_costs(worker_food_used));
    if let Some(opening) = opening {
        defs = defs.with_opening_economy(opening);
    }
    if let Some(combat) = combat {
        let mut constants = MeleeMechanismsConstants::default();
        constants.combat = combat;
        defs = defs.with_melee_mechanisms(constants);
    }
    defs
}

fn make(defs: FrozenDefinitions) -> RtsMatch {
    make_with_content(defs.clone(), defs.content_hash())
}

fn make_with_content(defs: FrozenDefinitions, content_hash: u64) -> RtsMatch {
    let config = MatchConfig {
        seed: SEED,
        logic_fps: 30,
        content_hash,
    };
    RtsMatch::create_with_definitions(config, StaticWorld::open_world(32, 32, SimFixed::ONE), defs)
}

fn economy(sim: &RtsMatch, player: u8) -> (i64, i64, i64, i64) {
    let e = sim
        .capture_snapshot()
        .gameplay
        .players
        .get(&player)
        .cloned()
        .expect("reason=active_player_slot_exists");
    (e.gold, e.lumber, e.supply_cap, e.supply_used)
}

/// 帧 1 对目标工人提交一次 Gather 并结算一帧（先空过帧 0 使当前帧为 1）。
fn gather_once(sim: &mut RtsMatch, player: u8, unit: u64) {
    sim.step();
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        player,
        1,
        GameplayCommandKind::Gather {
            unit: EntityId::new(unit).expect("reason=valid_fixture_entity"),
            mine: EntityId::NONE,
        },
    ))
    .expect("reason=valid_gather_command");
    sim.step();
}

#[test]
fn frame_zero_projects_classic_500_gold_150_lumber_and_supply() {
    let defs = build_defs(Some(classic_opening()), None, 2);
    let sim = make(defs.clone());
    let snap = sim.capture_snapshot();
    assert_eq!(SNAPSHOT_VERSION, 35, "reason=v35_snapshot_version");
    assert_eq!(SIM_VERSION, 35, "reason=v35_sim_version");
    assert_eq!(
        snap.defs_hash,
        defs.content_hash(),
        "reason=defs_hash_header"
    );
    assert_eq!(
        economy(&sim, HUMAN),
        (500, 150, 10, 2),
        "reason=human_opening"
    );
    assert_eq!(
        economy(&sim, ENEMY),
        (500, 150, 10, 2),
        "reason=enemy_opening"
    );
    assert!(
        !snap.gameplay.players.contains_key(&0),
        "reason=neutral_skipped"
    );
    assert_eq!(snap.rng, SEED, "reason=no_rng_consumed");
    assert!(
        snap.pending_commands.is_empty(),
        "reason=no_commands_written"
    );
    let neutral = make_with_content(build_defs(None, None, 2), defs.content_hash());
    assert_ne!(
        sim.compute_state_hash(),
        neutral.compute_state_hash(),
        "reason=opening_gold_lumber_in_state_hash"
    );
    assert_eq!(
        sim.first_difference(&neutral),
        Some("frozen_definitions"),
        "reason=first_difference_reports_definition_toggle"
    );
    // 同一冻结定义下把开局金木改回 0（旧实现缺陷态），差异诊断定位经济字段。
    let mut defect_snap = sim.capture_snapshot();
    for economy in defect_snap.gameplay.players.values_mut() {
        economy.gold = 0;
        economy.lumber = 0;
    }
    let defect = RtsMatch::restore_snapshot(
        defect_snap,
        StaticWorld::open_world(32, 32, SimFixed::ONE),
        defs.content_hash(),
    )
    .expect("reason=defect_restore_ok");
    assert_eq!(
        sim.first_difference(&defect),
        Some("gameplay_players"),
        "reason=first_difference_locates_economy"
    );
}

#[test]
fn upkeep_three_tiers_and_threshold_rows_settle_once() {
    // 每工人每帧采金 10，未启用既有 combat 维护费段，隔离 v34 真值段税率。
    let combat = CombatConstants {
        gather_gold_base: 10,
        ..CombatConstants::default()
    };
    // 行 0 阈值 (40,70)：supply 39/40/70 分别命中 0%/30%/60% 税率。
    for (supply_used, expected_gold) in [(39, 510), (40, 507), (70, 504)] {
        let mut opening = classic_opening();
        opening.gold = Some(500);
        let defs = build_defs(Some(opening), Some(combat.clone()), supply_used);
        let mut sim = make(defs);
        gather_once(&mut sim, HUMAN, 2);
        assert_eq!(
            economy(&sim, HUMAN).0,
            expected_gold,
            "reason=upkeep_row0_supply_{supply_used}"
        );
    }
    // 行 1 (50,80) 与行 2 (90,100) 按全局索引选行生效。
    for (row_index, supply_used, expected_gold) in [(1, 60, 507), (1, 80, 504), (2, 95, 507)] {
        let mut opening = classic_opening();
        opening.upkeep_row_index = Some(row_index);
        let mut sim = make(build_defs(Some(opening), Some(combat.clone()), supply_used));
        gather_once(&mut sim, HUMAN, 2);
        assert_eq!(
            economy(&sim, HUMAN).0,
            expected_gold,
            "reason=upkeep_row{row_index}_supply_{supply_used}"
        );
    }
    // 缺陷态 A-B：漏接维护费税率时每帧多入 10 金 / 6 金 / 4 金，证明断言验红。
    let mut untaxed = classic_opening();
    untaxed.upkeep_tax_percent = None;
    let mut defect = make(build_defs(Some(untaxed), Some(combat), 70));
    gather_once(&mut defect, HUMAN, 2);
    assert_eq!(economy(&defect, HUMAN).0, 510, "reason=defect_no_tax");
}

#[test]
fn missing_truth_section_keeps_synthetic_path_byte_identical() {
    assert_eq!(
        PlayerEconomy::default().gold,
        0,
        "reason=no_compile_time_gold"
    );
    assert_eq!(
        PlayerEconomy::default().lumber,
        0,
        "reason=no_compile_time_lumber"
    );
    let baseline = build_defs(None, None, 2);
    let empty_opening = build_defs(Some(OpeningEconomyDef::default()), None, 2);
    assert_eq!(
        baseline.content_hash(),
        empty_opening.content_hash(),
        "reason=empty_opening_hash_neutral"
    );
    assert_eq!(
        make(baseline.clone()).compute_state_hash(),
        make(empty_opening).compute_state_hash(),
        "reason=empty_opening_state_neutral"
    );
    let mut a = make(baseline.clone());
    let mut b = make(baseline);
    for player in [HUMAN, ENEMY] {
        let command = Command::new(
            Frame::new(0),
            player,
            1,
            CommandKind::Spawn {
                x: fixed(1),
                y: fixed(1),
                hp: 100,
                speed: fixed(3),
                attack_damage: 0,
                attack_range: fixed(1),
                unit_def: WORKER,
                facing: 0,
            },
        );
        a.submit_command(command.clone())
            .expect("reason=valid_spawn_a");
        b.submit_command(command).expect("reason=valid_spawn_b");
    }
    for _ in 0..5 {
        a.step();
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=neutral_step_identical"
        );
    }
    assert_eq!(a.first_difference(&b), None, "reason=neutral_no_difference");
}

#[test]
fn every_injected_field_changes_defs_hash_and_snapshot_roundtrips() {
    let base = classic_opening();
    let variants = [
        OpeningEconomyDef {
            gold: Some(501),
            ..base
        },
        OpeningEconomyDef {
            lumber: Some(151),
            ..base
        },
        OpeningEconomyDef {
            upkeep_tax_percent: Some([0, 31, 60]),
            ..base
        },
        OpeningEconomyDef {
            upkeep_thresholds: Some([(41, 70), (50, 80), (90, 100)]),
            ..base
        },
        OpeningEconomyDef {
            upkeep_row_index: Some(1),
            ..base
        },
    ];
    let base_hash = build_defs(Some(base), None, 2).content_hash();
    for (index, variant) in variants.iter().enumerate() {
        assert_ne!(
            build_defs(Some(*variant), None, 2).content_hash(),
            base_hash,
            "reason=defs_hash_sensitive_to_field_{index}"
        );
    }
    let combat = CombatConstants {
        gather_gold_base: 10,
        ..CombatConstants::default()
    };
    let defs = build_defs(Some(base), Some(combat), 70);
    let defs_hash = defs.content_hash();
    let mut sim = make(defs);
    gather_once(&mut sim, HUMAN, 2);
    let snapshot = sim.capture_snapshot();
    assert_eq!(
        snapshot.defs_hash, defs_hash,
        "reason=snapshot_defs_hash_header"
    );
    assert_eq!(
        snapshot.content_hash, defs_hash,
        "reason=snapshot_content_hash_header"
    );
    let restored = RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::open_world(32, 32, SimFixed::ONE),
        defs_hash,
    )
    .expect("reason=snapshot_restore_ok");
    assert_eq!(
        restored.compute_state_hash(),
        sim.compute_state_hash(),
        "reason=snapshot_roundtrip_hash"
    );
    assert_eq!(
        economy(&restored, HUMAN),
        (504, 150, 10, 70),
        "reason=restored_economy"
    );
}

#[test]
fn reverse_validation_defect_states_fail_and_fixed_states_pass() {
    // 形态①：源码接线反例元断言（任一接线被删即判缺陷态）。
    let truth_tail_src = include_str!("../src/gameplay_truth_tables.rs");
    let projection_src = include_str!("../src/sim_match_player_economy.rs");
    let gather_src = include_str!("../src/sim_match_world.rs");
    let wired = |tail: &str, proj: &str, gather: &str| {
        tail.contains("hash_defs_opening_tail")
            && proj.contains("economy.gold = gold")
            && proj.contains("economy.lumber = lumber")
            && gather.contains("opening_upkeep_gold_percent")
    };
    assert!(
        wired(truth_tail_src, projection_src, gather_src),
        "reason=all_wired"
    );
    assert!(
        !wired(
            &truth_tail_src.replace("hash_defs_opening_tail", ""),
            projection_src,
            gather_src
        ),
        "reason=defect_missing_defs_tail"
    );
    assert!(
        !wired(
            truth_tail_src,
            &projection_src.replace("economy.lumber = lumber", ""),
            gather_src
        ),
        "reason=defect_missing_lumber_projection"
    );
    // 形态①：0xA6 尾段 A-B——缺陷态（漏接尾段）无法区分 500/501，正式态能。
    let defect_hash = |opening: OpeningEconomyDef| {
        let mut hasher = StateHasher::new();
        hasher.write_u8(0xA5);
        let _ = opening;
        hasher.finish()
    };
    let fixed_hash = |opening: OpeningEconomyDef| {
        let mut hasher = StateHasher::new();
        hash_defs_opening_tail(&mut hasher, Some(opening));
        hasher.finish()
    };
    let a = classic_opening();
    let b = OpeningEconomyDef {
        gold: Some(501),
        ..a
    };
    assert_eq!(
        defect_hash(a),
        defect_hash(b),
        "reason=defect_blind_to_gold"
    );
    assert_ne!(
        fixed_hash(a),
        fixed_hash(b),
        "reason=fixed_distinguishes_gold"
    );
    let neutral = OpeningEconomyDef::default();
    let mut h_empty = StateHasher::new();
    hash_defs_opening_tail(&mut h_empty, Some(neutral));
    let mut h_base = StateHasher::new();
    hash_defs_opening_tail(&mut h_base, None);
    assert_eq!(
        h_empty.finish(),
        h_base.finish(),
        "reason=empty_tail_neutral"
    );
    // 形态②：状态 A-B——把开局金木改回 0（旧实现缺陷态）必产生状态哈希差异
    // 与 first_difference() 定位，修复态则逐字节一致。
    let good = make(build_defs(Some(classic_opening()), None, 2));
    let mut defect_snapshot = good.capture_snapshot();
    for economy in defect_snapshot.gameplay.players.values_mut() {
        economy.gold = 0;
        economy.lumber = 0;
    }
    let defect = RtsMatch::restore_snapshot(
        defect_snapshot,
        StaticWorld::open_world(32, 32, SimFixed::ONE),
        build_defs(Some(classic_opening()), None, 2).content_hash(),
    )
    .expect("reason=defect_restore_ok");
    assert_ne!(
        good.compute_state_hash(),
        defect.compute_state_hash(),
        "reason=defect_state_hash_red"
    );
    assert_eq!(
        good.first_difference(&defect),
        Some("gameplay_players"),
        "reason=defect_first_difference_red"
    );
}
