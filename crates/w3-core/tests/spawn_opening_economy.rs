//! 帧零 `Spawn` 开局路径的权威金木 / 人口投影回归（ADR 0002 / ADR 0004 / R3.1）。
//!
//! LAN 真窗口路径的静态摆放表为空，开局实体全部由帧零 `CommandKind::Spawn`
//! 创建：旧实现只在 `create_with_definitions` 对静态预放做投影，导致 HUD
//! 显示 `0 金 / 0 木 / 0/0 人口`。本族覆盖首次建槽投影 500 金 / 150 木且
//! 仅一次、按 `unit_cost` 投影人口且与单位一致、后续 `Spawn` 不重复发钱、
//! 中立槽跳过，以及状态哈希 / 快照 / `first_difference()` / 恢复四处同步。
//!
//! 反向验证（改坏验红）：把 `sim_match_frame.rs` 中 `CommandKind::Spawn`
//! 分支的 `project_spawned_unit_economy` 接线撤掉（回到仅静态预放投影）后
//! 运行 `cargo test -p w3-core --test spawn_opening_economy -- --nocapture
//! --test-threads=1`，实测输出：
//! `panicked ... reason=active_player_slot_exists` 与
//! `panicked ... reason=spawn_projection_wired`，
//! `test result: FAILED. 0 passed; 2 failed`；恢复接线后同一命令
//! `test result: ok. 2 passed; 0 failed`，证明断言在缺陷态验红。

use std::collections::BTreeMap;

use w3_core::{
    Command, CommandKind, DefId, Frame, FrozenDefinitions, MatchConfig, OpeningEconomyDef,
    RtsMatch, SIM_VERSION, SNAPSHOT_VERSION, SimFixed, StaticPlacement, StaticWorld, UnitCostDef,
    UnitDef,
};

const SEED: u64 = 0x5eed;
const HUMAN: u8 = 1;
const ENEMY: u8 = 2;
const HALL: DefId = 11;
const WORKER: DefId = 13;

fn fixed(value: i64) -> SimFixed {
    SimFixed::from_int(value).expect("reason=bounded_fixture_fixed")
}

fn classic_opening() -> OpeningEconomyDef {
    OpeningEconomyDef {
        gold: Some(500),
        lumber: Some(150),
        upkeep_tax_percent: Some([0, 30, 60]),
        upkeep_thresholds: Some([(40, 70), (50, 80), (90, 100)]),
        upkeep_row_index: Some(0),
    }
}

/// 无静态预放的定义：开局实体全部由帧零 `Spawn` 命令落地。
fn definitions(opening: Option<OpeningEconomyDef>) -> FrozenDefinitions {
    let units = vec![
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
    ];
    let costs = BTreeMap::from([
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
                food_used: 1,
                food_made: 0,
            },
        ),
    ]);
    let mut defs = FrozenDefinitions::new(units, Vec::new(), Vec::new(), Vec::new())
        .expect("reason=valid_fixture_units")
        .with_static_placements(BTreeMap::<u32, StaticPlacement>::new())
        .with_unit_costs(costs);
    if let Some(opening) = opening {
        defs = defs.with_opening_economy(opening);
    }
    defs
}

fn world() -> StaticWorld {
    StaticWorld::open_world(32, 32, SimFixed::ONE)
}

fn make(defs: FrozenDefinitions) -> RtsMatch {
    let config = MatchConfig {
        seed: SEED,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    RtsMatch::create_with_definitions(config, world(), defs)
}

fn spawn_command(frame: u64, player: u8, sequence: u32, unit_def: DefId) -> Command {
    Command::new(
        Frame::new(frame),
        player,
        sequence,
        CommandKind::Spawn {
            x: fixed(1),
            y: fixed(1),
            hp: 100,
            speed: fixed(3),
            attack_damage: 0,
            attack_range: fixed(1),
            unit_def,
            facing: 0,
        },
    )
}

fn opening_commands() -> Vec<Command> {
    vec![
        spawn_command(0, HUMAN, 1, HALL),
        spawn_command(0, HUMAN, 2, WORKER),
        spawn_command(0, ENEMY, 1, HALL),
        spawn_command(0, ENEMY, 2, WORKER),
        spawn_command(0, 0, 3, WORKER),
    ]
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

/// 帧零 `Spawn` 路径首次为两活跃席位投影 500/150 与一致人口；后续 `Spawn`
/// 不重复发钱、人口按实体精确累加，中性槽不建经济，四处同步一致。
#[test]
fn spawn_only_opening_projects_gold_lumber_and_supply_exactly_once() {
    let defs = definitions(Some(classic_opening()));
    let mut sim = make(defs.clone());
    let mut twin = make(defs.clone());
    assert_eq!(SNAPSHOT_VERSION, 35, "reason=v35_snapshot_version");
    assert_eq!(SIM_VERSION, 35, "reason=v35_sim_version");
    assert!(
        sim.capture_snapshot().gameplay.players.is_empty(),
        "reason=no_static_placements"
    );
    for command in opening_commands() {
        sim.submit_command(command.clone())
            .expect("reason=valid_spawn_command");
        twin.submit_command(command)
            .expect("reason=valid_spawn_twin");
    }
    sim.step();
    twin.step();
    assert_eq!(
        sim.compute_state_hash(),
        twin.compute_state_hash(),
        "reason=frame0_hash_parity"
    );
    assert_eq!(
        economy(&sim, HUMAN),
        (500, 150, 10, 1),
        "reason=human_opening"
    );
    assert_eq!(
        economy(&sim, ENEMY),
        (500, 150, 10, 1),
        "reason=enemy_opening"
    );
    assert_eq!(
        sim.player_resources(HUMAN),
        Some((500, 1)),
        "reason=hud_resources"
    );
    assert!(
        !sim.capture_snapshot().gameplay.players.contains_key(&0),
        "reason=neutral_skipped"
    );
    let units = sim.capture_snapshot().positions.len();
    assert_eq!(units, 5, "reason=all_spawn_commands_landed");

    // 后续帧额外 Spawn：金木保持 500/150，人口按新增工人精确累加一次。
    for instance in [&mut sim, &mut twin] {
        instance
            .submit_command(spawn_command(1, HUMAN, 10, WORKER))
            .expect("reason=valid_later_spawn");
    }
    for _ in 0..3 {
        sim.step();
        twin.step();
        assert_eq!(
            sim.compute_state_hash(),
            twin.compute_state_hash(),
            "reason=hash_parity"
        );
    }
    assert_eq!(sim.first_difference(&twin), None, "reason=no_difference");
    assert_eq!(
        economy(&sim, HUMAN),
        (500, 150, 10, 2),
        "reason=no_duplicate_funding"
    );
    assert_eq!(
        economy(&sim, ENEMY),
        (500, 150, 10, 1),
        "reason=other_seat_untouched"
    );
    let snapshot = sim.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(snapshot, world(), defs.content_hash())
        .expect("reason=snapshot_restore_ok");
    assert_eq!(
        restored.compute_state_hash(),
        sim.compute_state_hash(),
        "reason=snapshot_roundtrip_hash"
    );
    let mut defect_snap = sim.capture_snapshot();
    for e in defect_snap.gameplay.players.values_mut() {
        e.gold = 0;
        e.lumber = 0;
    }
    let defect = RtsMatch::restore_snapshot(defect_snap, world(), defs.content_hash())
        .expect("reason=defect_restore_ok");
    assert_eq!(
        sim.first_difference(&defect),
        Some("gameplay_players"),
        "reason=first_difference_locates_economy"
    );
}

/// 形态①接线元断言与形态②状态 A-B：缺陷态（仅静态预放投影）必失败。
#[test]
fn spawn_projection_reverse_validation_is_red_against_static_only_defect() {
    let frame_src = include_str!("../src/sim_match_frame.rs");
    let economy_src = include_str!("../src/sim_match_player_economy.rs");
    let wired = |frame: &str, economy: &str| {
        frame.contains("self.project_spawned_unit_economy(id, command.player_id);")
            && economy.contains("pub(super) fn ensure_player_economy")
            && economy.contains("self.project_unit_supply(entity);")
    };
    assert!(
        wired(frame_src, economy_src),
        "reason=spawn_projection_wired"
    );
    assert!(
        !wired(
            &frame_src.replace(
                "self.project_spawned_unit_economy(id, command.player_id);",
                ""
            ),
            economy_src
        ),
        "reason=defect_unwired_spawn_fails_meta_assertion"
    );

    let defs = definitions(Some(classic_opening()));
    let mut fixed_sim = make(defs.clone());
    for command in opening_commands() {
        fixed_sim
            .submit_command(command)
            .expect("reason=valid_spawn");
    }
    fixed_sim.step();
    let mut defect_snap = fixed_sim.capture_snapshot();
    // 回到仅静态预放投影的缺陷态：帧零 Spawn 后金木 / 人口全为 0。
    for e in defect_snap.gameplay.players.values_mut() {
        e.gold = 0;
        e.lumber = 0;
        e.supply_cap = 0;
        e.supply_used = 0;
    }
    let defect = RtsMatch::restore_snapshot(defect_snap, world(), defs.content_hash())
        .expect("reason=defect_restore_ok");
    let assertion = |sim: &RtsMatch| economy(sim, HUMAN) == (500, 150, 10, 1);
    assert!(!assertion(&defect), "reason=static_only_defect_is_red");
    assert!(assertion(&fixed_sim), "reason=spawn_projection_is_green");

    // 中性定义（无 opening_economy）下 Spawn 不凭空发钱，逐字节保持旧基线。
    let neutral = definitions(None);
    let mut neutral_sim = make(neutral);
    for command in opening_commands() {
        neutral_sim
            .submit_command(command)
            .expect("reason=valid_neutral_spawn");
    }
    neutral_sim.step();
    assert_eq!(
        economy(&neutral_sim, HUMAN),
        (0, 0, 10, 1),
        "reason=neutral_no_opening_gold_but_supply_truth_applies"
    );
}
