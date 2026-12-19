//! M3 迷雾权威态 CPU 回归：按玩家视角分槽、四处同步、双实例逐帧一致、
//! 快照往返与旧版本拒绝（R10.5 / ADR 0002 §6-8 / D1 / D4）。
//!
//! 全部 fixture 为合成原创整数常量 `[待核]`、零文件 IO、零资产，
//! 只经 `w3-core` 公开 API 构造；权威状态注入一律走
//! `capture_snapshot()` → 改 public 字段 → `restore_snapshot()` 生产路径。

use std::collections::BTreeSet;

use w3_core::{
    Command, CommandKind, DayNightPhase, EntityId, FOG_GRID_SIDE, FOG_HASHED_FIELDS, FogCell,
    FogOfWarState, Frame, MatchConfig, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION, SimFixed,
    SnapshotError, StateHasher, StaticWorld,
};

const CONTENT: u64 = 0xC0_FF_EE;
const PLAYER_A: u8 = 1;
const PLAYER_B: u8 = 2;
const PLAYER_C: u8 = 3;

fn config() -> MatchConfig {
    MatchConfig {
        seed: 0x5eed,
        logic_fps: 30,
        content_hash: CONTENT,
    }
}

fn spawn(frame: u64, player: u8, seq: u32, x: i64, y: i64) -> Command {
    Command::new(
        Frame::new(frame),
        player,
        seq,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).unwrap(),
            y: SimFixed::from_int(y).unwrap(),
            hp: 100,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 1,
            attack_range: SimFixed::from_int(10).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    )
}

fn move_cmd(frame: u64, player: u8, seq: u32, entity: u64, x: i64) -> Command {
    Command::new(
        Frame::new(frame),
        player,
        seq,
        CommandKind::Move {
            entity: EntityId::new(entity).unwrap(),
            x: SimFixed::from_int(x).unwrap(),
            y: SimFixed::ZERO,
            group: 0,
            append: false,
        },
    )
}

/// 三视角同帧推进的确定性脚本：帧 0 三个 Spawn、帧 3 一次 Move。
fn script() -> Vec<Command> {
    vec![
        spawn(0, PLAYER_A, 1, 0, 0),
        spawn(0, PLAYER_B, 1, 20, 0),
        spawn(0, PLAYER_C, 1, -20, 0),
        move_cmd(3, PLAYER_A, 2, 1, 40),
    ]
}

fn build(commands: &[Command]) -> RtsMatch {
    let mut sim = RtsMatch::create_with_world(config(), StaticWorld::default());
    for command in commands {
        sim.submit_command(command.clone()).unwrap();
    }
    sim
}

fn hash_state(state: &FogOfWarState) -> u64 {
    let mut hasher = StateHasher::new();
    state.hash(&mut hasher);
    hasher.finish()
}

/// 多视角分槽逐帧确定：双实例交错推进（含一次推进 8 帧），逐帧哈希 /
/// 快照 / 只读投影 / 首差异一致，槽位顺序稳定。
#[test]
fn multi_view_slots_match_frame_hashes_and_snapshots() {
    let mut a = build(&script());
    let mut b = build(&script());
    assert_eq!(a.fog_of_war_state(), FogOfWarState::default());
    for _ in 0..8 {
        a.step();
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=dual_instance_hash"
        );
        assert_eq!(
            a.capture_snapshot(),
            b.capture_snapshot(),
            "reason=dual_instance_snapshot"
        );
        assert_eq!(
            a.fog_of_war_state(),
            b.fog_of_war_state(),
            "reason=dual_instance_fog_projection"
        );
        assert_eq!(a.first_difference(&b), None, "reason=no_first_difference");
    }
    // 一次推进 8 帧与逐帧推进同一命令序列，权威分槽态仍逐字节一致。
    let mut batched = build(&script());
    for _ in 0..8 {
        batched.step();
    }
    assert_eq!(a.compute_state_hash(), batched.compute_state_hash());
    let state = a.fog_of_war_state();
    let players: Vec<u8> = state.slots.keys().copied().collect();
    assert_eq!(
        players,
        vec![PLAYER_A, PLAYER_B, PLAYER_C],
        "reason=stable_slots"
    );
    for (&player, slot) in &state.slots {
        assert_eq!(slot.player, player);
        assert_eq!(slot.cells.len(), FOG_GRID_SIDE * FOG_GRID_SIDE);
        assert!(slot.cells.iter().any(|cell| cell.is_explored()));
        assert!(!slot.visible.is_empty());
    }
    // 各视角当前可见 / 已探索层按 PlayerId 分槽，不是同一份全局网格。
    assert_ne!(
        state.slot(PLAYER_A).unwrap().cells,
        state.slot(PLAYER_B).unwrap().cells
    );
}

/// 三态网格每帧先降级再揭示、已探索层单调累积；昼夜相位取权威时钟。
#[test]
fn reveal_downgrade_and_explored_layer_are_monotonic() {
    let mut sim = build(&[spawn(0, PLAYER_A, 1, 0, 0)]);
    sim.step();
    let first = sim.fog_of_war_state();
    let origin_cell = first.slot(PLAYER_A).unwrap().cell_at(0, 0);
    assert_eq!(
        origin_cell,
        FogCell::Visible,
        "reason=revealed_on_spawn_frame"
    );
    let explored_after_first = first
        .slot(PLAYER_A)
        .unwrap()
        .cells
        .iter()
        .filter(|cell| cell.is_explored())
        .count();

    // 单位离开原点后：原点降为 FOGGED、已探索层不回退、可见集合随单位更新。
    let mut moved = build(&[spawn(0, PLAYER_A, 1, 0, 0), move_cmd(1, PLAYER_A, 2, 1, 40)]);
    // 30 Hz 下每帧位移远小于世界单位，需推进到单位真正跨出揭示圈。
    for _ in 0..240 {
        moved.step();
    }
    let later = moved.fog_of_war_state();
    let slot = later.slot(PLAYER_A).unwrap();
    assert!(
        slot.cell_at(0, 0).is_fogged(),
        "reason=origin_downgraded_not_masked"
    );
    let explored_later = slot.cells.iter().filter(|cell| cell.is_explored()).count();
    assert!(
        explored_later >= explored_after_first,
        "reason=explored_monotonic"
    );
    assert!(
        slot.visible.contains(&EntityId::new(1).unwrap()),
        "reason=own_unit_in_visible_set"
    );

    // 权威昼夜相位驱动揭示半径：夜半径严格小于昼半径（合成 `[待核]` 常量）。
    let units = vec![(EntityId::new(1).unwrap(), 0, 0, PLAYER_A)];
    let mut day = FogOfWarState::default();
    day.settle_frame(&units, DayNightPhase::Day);
    let mut night = FogOfWarState::default();
    night.settle_frame(&units, DayNightPhase::Night);
    let visible = |state: &FogOfWarState| {
        state
            .slot(PLAYER_A)
            .unwrap()
            .cells
            .iter()
            .filter(|cell| cell.is_visible())
            .count()
    };
    assert!(
        visible(&day) > visible(&night),
        "reason=night_radius_is_narrower"
    );
}

/// 四处同步：只改 `Snapshot.fog_of_war` 一个权威字段，哈希与
/// `first_difference()` 必须能定位独立诊断名，快照恢复后逐帧继续一致。
#[test]
fn fog_state_is_four_way_synced_and_diagnosable() {
    let mut sim = build(&script());
    for _ in 0..4 {
        sim.step();
    }
    let baseline = sim.capture_snapshot();
    let baseline_hash = sim.compute_state_hash();

    let mut changed_cells = baseline.clone();
    let slot = changed_cells.fog_of_war.slot_mut(PLAYER_A);
    slot.cells[0] = FogCell::Fogged;
    let restored_cells = RtsMatch::restore_snapshot(changed_cells, StaticWorld::default(), CONTENT)
        .expect("reason=fog_cell_snapshot_rejected");
    assert_ne!(
        restored_cells.compute_state_hash(),
        baseline_hash,
        "reason=cells_not_hashed"
    );
    assert_eq!(
        sim.first_difference(&restored_cells),
        Some("fog_of_war_cells")
    );

    let mut changed_visible = baseline.clone();
    changed_visible
        .fog_of_war
        .slot_mut(PLAYER_B)
        .visible
        .insert(EntityId::new(999).unwrap());
    let restored_visible =
        RtsMatch::restore_snapshot(changed_visible, StaticWorld::default(), CONTENT)
            .expect("reason=fog_visible_snapshot_rejected");
    assert_ne!(
        restored_visible.compute_state_hash(),
        baseline_hash,
        "reason=visible_not_hashed"
    );
    assert_eq!(
        sim.first_difference(&restored_visible),
        Some("fog_of_war_visible")
    );

    let mut fewer_slots = baseline.clone();
    fewer_slots.fog_of_war.slots.remove(&PLAYER_C);
    let restored_slots = RtsMatch::restore_snapshot(fewer_slots, StaticWorld::default(), CONTENT)
        .expect("reason=fog_slots_snapshot_rejected");
    assert_eq!(
        sim.first_difference(&restored_slots),
        Some("fog_of_war_slots")
    );

    // 未改动的 v24 快照往返后与销毁前逐帧哈希一致。
    let mut restored = RtsMatch::restore_snapshot(baseline, StaticWorld::default(), CONTENT)
        .expect("reason=baseline_snapshot_rejected");
    assert_eq!(
        restored.compute_state_hash(),
        baseline_hash,
        "reason=roundtrip_hash"
    );
    assert_eq!(restored.fog_of_war_state(), sim.fog_of_war_state());
    restored.step();
    sim.step();
    assert_eq!(
        restored.compute_state_hash(),
        sim.compute_state_hash(),
        "reason=continue_from_n_plus_1"
    );
    assert_eq!(restored.first_difference(&sim), None);
    assert_eq!(FOG_HASHED_FIELDS.len(), 3, "reason=three_diagnostic_names");
}

/// 旧 v22 快照 / sim 版本明确拒绝，不提供跨版本迁移。
#[test]
fn old_v22_snapshot_and_sim_version_are_rejected() {
    let mut sim = build(&script());
    sim.step();
    let snapshot = sim.capture_snapshot();
    assert_eq!(snapshot.version, SNAPSHOT_VERSION);
    assert_eq!(snapshot.sim_version, SIM_VERSION);
    assert_eq!(SNAPSHOT_VERSION, 24);
    assert_eq!(SIM_VERSION, 24);

    let mut old = snapshot.clone();
    old.version = 22;
    assert!(matches!(
        RtsMatch::restore_snapshot(old, StaticWorld::default(), CONTENT),
        Err(SnapshotError::UnsupportedVersion { found: 22 })
    ));
    let mut old_sim = snapshot.clone();
    old_sim.sim_version = 22;
    assert!(matches!(
        RtsMatch::restore_snapshot(old_sim, StaticWorld::default(), CONTENT),
        Err(SnapshotError::SimVersionMismatch {
            found: 22,
            expected: 24
        })
    ));
    assert!(RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), CONTENT).is_ok());
}

/// 表现层只经 owned 只读投影消费：改投影副本 MUST NOT 反写权威状态 /
/// 状态哈希 / 快照 / 首差异（R10.5 / ADR 0002 §5 / D4）。
#[test]
fn owned_projection_cannot_write_back_authoritative_state() {
    let mut sim = build(&script());
    for _ in 0..3 {
        sim.step();
    }
    let baseline_hash = sim.compute_state_hash();
    let baseline_snapshot = sim.capture_snapshot();
    let mut projection = sim.fog_of_war_state();
    let slot = projection.slot_mut(PLAYER_A);
    for cell in &mut slot.cells {
        *cell = FogCell::Visible;
    }
    slot.visible = BTreeSet::new();
    projection.slots.insert(99, w3_core::FogSlot::new(99));

    assert_eq!(
        sim.compute_state_hash(),
        baseline_hash,
        "reason=no_writeback_hash"
    );
    assert_eq!(
        sim.capture_snapshot(),
        baseline_snapshot,
        "reason=no_writeback_snapshot"
    );
    assert_eq!(
        sim.fog_of_war_state().slots.len(),
        3,
        "reason=no_writeback_slots"
    );
    assert_ne!(hash_state(&projection), hash_state(&sim.fog_of_war_state()));
    let mut peer = build(&script());
    for _ in 0..3 {
        peer.step();
    }
    assert_eq!(
        sim.first_difference(&peer),
        None,
        "reason=first_difference_none"
    );
}
