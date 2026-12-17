//! P19 三命令变体（R13.2 / R13.6）正向 CPU 回归。
//!
//! 覆盖：`HoldPosition` 钉住单位并原地反击、`AttackMove` 遇敌停下交战 / 目标
//! 消失恢复行军、`Patrol` 两点往返且 MUST NOT 退化为 `Idle`、R1.4 / 归属
//! 过滤、双实例逐帧哈希一致、快照往返、回放逐帧一致。全部数值为编译期
//! 合成原创整数 `[待核]`，零文件 IO、零资产、无 `f64`（ADR 0001 / 0002 /
//! 0004）；索敌半径同理是合成常量，MUST NOT 冒充原版数值。

use w3_core::{
    Command, CommandKind, EntityId, Frame, MatchConfig, OrderRecord, PositionRecord, RtsMatch,
    SIM_VERSION, SNAPSHOT_VERSION, SimFixed, Snapshot, StaticWorld,
};

const CONTENT: u64 = 0x19AB_CDEF;

fn config() -> MatchConfig {
    MatchConfig {
        seed: 0x19,
        logic_fps: 30,
        content_hash: CONTENT,
    }
}

fn sf(value: i64) -> SimFixed {
    SimFixed::from_int(value).unwrap()
}

fn id(value: u64) -> EntityId {
    EntityId::new(value).unwrap()
}

/// frame-0 `Spawn`：命令按 `(ExecuteFrame, PlayerId, Sequence)` 稳定排序，
/// 因此内核「ID 绝不复用」的计数器按提交顺序分配 1..N，测试刻意依赖这一点。
fn spawn(player: u8, seq: u32, x: i64, y: i64, hp: i64, damage: i64, range: i64) -> Command {
    Command::new(
        Frame::new(0),
        player,
        seq,
        CommandKind::Spawn {
            x: sf(x),
            y: sf(y),
            hp,
            speed: sf(3),
            attack_damage: damage,
            attack_range: sf(range),
            unit_def: 0,
            facing: 0,
        },
    )
}

fn hold(entity: EntityId, frame: u64, player: u8, seq: u32) -> Command {
    Command::new(
        Frame::new(frame),
        player,
        seq,
        CommandKind::HoldPosition { entity },
    )
}

fn patrol(entity: EntityId, x: i64, y: i64, frame: u64, player: u8, seq: u32) -> Command {
    Command::new(
        Frame::new(frame),
        player,
        seq,
        CommandKind::Patrol {
            entity,
            x: sf(x),
            y: sf(y),
            group: 0,
            append: false,
        },
    )
}

fn attack_move(entity: EntityId, x: i64, y: i64, frame: u64, player: u8, seq: u32) -> Command {
    Command::new(
        Frame::new(frame),
        player,
        seq,
        CommandKind::AttackMove {
            entity,
            x: sf(x),
            y: sf(y),
            group: 0,
            append: false,
        },
    )
}

fn seeded(script: &[Command]) -> RtsMatch {
    let mut sim = RtsMatch::create(config());
    for command in script {
        sim.submit_command(*command).unwrap();
    }
    sim
}

fn record(snapshot: &Snapshot, entity: u64) -> &PositionRecord {
    snapshot
        .positions
        .iter()
        .find(|p| p.entity == entity)
        .expect("reason=entity_present_in_snapshot")
}

fn order_of(sim: &RtsMatch, entity: u64) -> OrderRecord {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|p| p.entity == entity)
        .expect("reason=entity_present_in_snapshot")
        .order
}

/// 三条命令同时生效的混合脚本：U1 保持位置、U2 巡逻、U3 攻击移动，
/// U4 / U5 是各自警戒范围内的敌方单位，用于触发反击 / 交战。
fn three_command_script() -> Vec<Command> {
    vec![
        spawn(1, 1, 0, 0, 100, 100, 100),  // U1 owner1 → HoldPosition
        spawn(1, 2, 0, 5, 100, 0, 100),    // U2 owner1 → Patrol
        spawn(1, 3, 0, 10, 100, 100, 100), // U3 owner1 → AttackMove
        spawn(2, 4, 2, 0, 100, 0, 0),      // U4 owner2 → U1 射程内敌人
        spawn(2, 5, 2, 10, 50, 0, 0),      // U5 owner2 → U3 交战目标
        hold(id(1), 1, 1, 6),
        patrol(id(2), 3, 5, 1, 1, 7),
        attack_move(id(3), 20, 10, 1, 1, 8),
    ]
}

#[test]
fn hold_position_pins_unit_and_strikes_back_in_range() {
    let mut sim = seeded(&[
        spawn(1, 1, 0, 0, 100, 10, 100),
        spawn(2, 1, 2, 0, 100, 0, 0),
        hold(id(1), 1, 1, 2),
    ]);
    sim.step(); // frame 0：装配两个单位
    sim.step(); // frame 1：HoldPosition 生效并原地反击

    let snapshot = sim.capture_snapshot();
    assert_eq!(
        record(&snapshot, 1).order,
        OrderRecord::HoldPosition,
        "reason=hold_position_order_is_authoritative"
    );
    assert_eq!(
        (record(&snapshot, 1).x, record(&snapshot, 1).y),
        (0, 0),
        "reason=hold_position_must_not_move"
    );
    assert!(
        record(&snapshot, 2).hp < 100,
        "reason=hold_position_strikes_back_at_in_range_enemy"
    );

    for _ in 0..8 {
        sim.step();
    }
    let later = sim.capture_snapshot();
    assert_eq!(
        record(&later, 1).order,
        OrderRecord::HoldPosition,
        "reason=hold_position_is_persistent_order_not_stop"
    );
    assert_eq!(
        (record(&later, 1).x, record(&later, 1).y),
        (0, 0),
        "reason=hold_position_stays_pinned_over_frames"
    );
}

#[test]
fn attack_move_engages_enemy_then_resumes_march_when_target_dies() {
    let mut sim = seeded(&[
        spawn(1, 1, 0, 0, 100, 100, 100),
        spawn(2, 1, 3, 0, 50, 0, 0),
        attack_move(id(1), 20, 0, 1, 1, 2),
    ]);
    sim.step(); // frame 0
    sim.step(); // frame 1：转入交战并一击击杀目标

    let engaged = sim.capture_snapshot();
    assert_eq!(
        record(&engaged, 1).order,
        OrderRecord::AttackMoveEngaged {
            x: sf(20).raw(),
            y: 0,
            group: 0,
            target: 2,
        },
        "reason=attack_move_engages_and_keeps_the_original_march_goal"
    );
    assert!(
        !record(&engaged, 2).alive,
        "reason=one_shot_damage_kills_the_target"
    );

    sim.step(); // frame 2：目标已死 → 恢复原行军目标
    let resumed = sim.capture_snapshot();
    assert_eq!(
        record(&resumed, 1).order,
        OrderRecord::AttackMove {
            x: sf(20).raw(),
            y: 0,
            group: 0,
        },
        "reason=attack_move_resumes_the_original_march_after_target_disappears"
    );
}

#[test]
fn patrol_shuttles_two_points_and_never_degrades_to_idle() {
    let mut sim = seeded(&[spawn(1, 1, 0, 0, 100, 0, 0), patrol(id(1), 3, 0, 1, 1, 2)]);
    sim.step(); // frame 0
    sim.step(); // frame 1：巡逻订单建立

    let initial = sim.capture_snapshot();
    assert!(
        matches!(
            record(&initial, 1).order,
            OrderRecord::Patrol { leg: true, .. }
        ),
        "reason=patrol_starts_on_the_outbound_leg"
    );

    let mut saw_flip = false;
    let mut degraded = false;
    for _ in 0..600 {
        sim.step();
        match order_of(&sim, 1) {
            OrderRecord::Patrol { leg, .. } => {
                if !leg {
                    saw_flip = true;
                }
            }
            _ => degraded = true,
        }
    }
    assert!(
        !degraded,
        "reason=patrol_is_a_persistent_order_and_must_not_become_idle"
    );
    assert!(
        saw_flip,
        "reason=patrol_flips_leg_on_arrival_for_two_point_shuttle"
    );
}

#[test]
fn three_commands_ignore_enemy_and_missing_entities() {
    let mut sim = seeded(&[
        spawn(1, 1, 0, 0, 100, 0, 0),
        spawn(2, 1, 2, 0, 100, 0, 0),
        hold(id(2), 1, 1, 2),
        patrol(id(2), 9, 9, 1, 1, 3),
        attack_move(id(2), 9, 9, 1, 1, 4),
        hold(id(999), 1, 1, 5),
        patrol(id(999), 9, 9, 1, 1, 6),
        attack_move(id(999), 9, 9, 1, 1, 7),
    ]);
    for _ in 0..6 {
        sim.step();
    }
    let snapshot = sim.capture_snapshot();
    assert_eq!(
        record(&snapshot, 2).order,
        OrderRecord::Idle,
        "reason=enemy_entity_must_not_receive_player_commands"
    );
    assert_eq!(
        record(&snapshot, 1).order,
        OrderRecord::Idle,
        "reason=unrelated_unit_is_untouched"
    );
}

#[test]
fn three_commands_are_deterministic_across_two_instances() {
    let script = three_command_script();
    let mut a = seeded(&script);
    let mut b = seeded(&script);
    let mut hashes = Vec::new();
    for frame in 0..120 {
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
            "reason=frame_{frame}_diverged_at_{:?}",
            a.first_difference(&b)
        );
        assert_eq!(a.first_difference(&b), None);
        hashes.push(a.compute_state_hash());
    }
    assert!(
        hashes.windows(2).any(|pair| pair[0] != pair[1]),
        "reason=simulation_actually_advanced"
    );
}

#[test]
fn snapshot_roundtrip_preserves_three_command_orders() {
    let script = three_command_script();
    let mut original = seeded(&script);
    for _ in 0..12 {
        original.step();
    }
    let snapshot = original.capture_snapshot();
    assert_eq!(snapshot.version, SNAPSHOT_VERSION);
    assert_eq!(snapshot.sim_version, SIM_VERSION);
    // 三条命令的订单 MUST 都进入 SNAPSHOT_VERSION(12) 定义的快照。
    assert_eq!(
        record(&snapshot, 1).order,
        OrderRecord::HoldPosition,
        "reason=hold_position_is_captured"
    );
    assert!(
        matches!(record(&snapshot, 2).order, OrderRecord::Patrol { .. }),
        "reason=patrol_is_captured"
    );
    assert!(
        matches!(
            record(&snapshot, 3).order,
            OrderRecord::AttackMove { .. } | OrderRecord::AttackMoveEngaged { .. }
        ),
        "reason=attack_move_or_engaged_is_captured"
    );

    let mut restored = RtsMatch::restore_snapshot(
        snapshot.clone(),
        StaticWorld::default(),
        config().content_hash,
    )
    .unwrap();
    assert_eq!(original.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(original.read_view(), restored.read_view());

    let mut reference = seeded(&script);
    for _ in 0..24 {
        reference.step();
    }
    for _ in 0..12 {
        original.step();
        restored.step();
    }
    assert_eq!(
        reference.compute_state_hash(),
        original.compute_state_hash(),
        "reason=original_continues_identically"
    );
    assert_eq!(
        reference.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=restored_continues_identically"
    );
}

#[test]
fn replay_of_three_commands_matches_frame_by_frame() {
    let script = three_command_script();
    let mut original = seeded(&script);
    let expected: Vec<u64> = (0..60)
        .map(|_| {
            original.step();
            original.compute_state_hash()
        })
        .collect();

    let mut replay = seeded(&script);
    for (frame, hash) in expected.iter().enumerate() {
        replay.step();
        assert_eq!(
            replay.compute_state_hash(),
            *hash,
            "reason=replay_frame_{frame}_matches_original"
        );
    }
}
