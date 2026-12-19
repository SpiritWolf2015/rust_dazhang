//! M2 订单 / 行为逐帧状态机与碰撞 / 寻路玩家分槽正向 CPU 回归。
//!
//! 覆盖：固定相位序列与稳定 `EntityId` 序、提交 / 目标帧两次归属校验、
//! 定义层可移动性资格（R1.4 / R13.6，不用白名单）、行为状态与分槽进入
//! 四处同步（哈希 / 快照 / `first_difference()` / 恢复）、多玩家同帧寻路
//! 双实例逐帧一致、既有「停住单位不被推移」契约不变、旧版本明确拒绝。
//! 全部数值为编译期合成原创整数 `[待核]`，零文件 IO、零资产、无 `f64`
//! （ADR 0001 / 0002 / 0004）。

use std::collections::BTreeMap;

use w3_core::{
    Command, CommandKind, DefinitionTables, EntityId, Frame, FrozenDefinitions, LayeredView,
    MatchConfig, ORDER_SKELETON_PHASES, OrderBehaviorRuntimeState, OrderPhase, OrderRecord,
    RtsMatch, SIM_VERSION, SNAPSHOT_VERSION, SimFixed, Snapshot, SnapshotError, StaticWorld,
    UnitDef, order_phase_advance,
};

const CONTENT: u64 = 0x1b2c_3d4e;

fn config() -> MatchConfig {
    MatchConfig {
        seed: 0x22,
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

fn spawn(player: u8, seq: u32, x: i64, y: i64) -> Command {
    Command::new(
        Frame::new(0),
        player,
        seq,
        CommandKind::Spawn {
            x: sf(x),
            y: sf(y),
            hp: 100,
            speed: sf(3),
            attack_damage: 1,
            attack_range: sf(10),
            unit_def: 0,
            facing: 0,
        },
    )
}

fn movement(entity: EntityId, frame: u64, player: u8, seq: u32, group: u32) -> Command {
    Command::new(
        Frame::new(frame),
        player,
        seq,
        CommandKind::Move {
            entity,
            x: sf(5),
            y: sf(4),
            group,
            append: false,
        },
    )
}

fn seeded(script: &[Command]) -> RtsMatch {
    let mut sim = RtsMatch::create(config());
    for &command in script {
        sim.submit_command(command)
            .expect("reason=script_command_rejected");
    }
    sim
}

fn record(snapshot: &Snapshot, entity: u64) -> &w3_core::PositionRecord {
    snapshot
        .positions
        .iter()
        .find(|record| record.entity == entity)
        .expect("reason=entity_position_missing")
}

#[test]
fn phase_sequence_is_the_fixed_skeleton_cycle() {
    assert_eq!(ORDER_SKELETON_PHASES.len(), 5);
    assert_eq!(ORDER_SKELETON_PHASES[0], OrderPhase::OwnershipCheck);
    assert_eq!(ORDER_SKELETON_PHASES[1], OrderPhase::Target);
    assert_eq!(ORDER_SKELETON_PHASES[2], OrderPhase::BehaviorBegin);
    assert_eq!(ORDER_SKELETON_PHASES[3], OrderPhase::BehaviorUpdate);
    assert_eq!(ORDER_SKELETON_PHASES[4], OrderPhase::FrameAdvance);
    let mut phase = OrderPhase::OwnershipCheck;
    for expected in ORDER_SKELETON_PHASES {
        assert_eq!(phase, expected, "reason=phase_order_mismatch");
        phase = order_phase_advance(phase);
    }
    assert_eq!(phase, OrderPhase::OwnershipCheck, "reason=phase_cycle");
}

#[test]
fn behavior_phase_advances_once_per_frame_in_stable_entity_order() {
    let script = vec![spawn(1, 1, 0, 0), spawn(2, 1, 1, 0)];
    let mut sim = seeded(&script);
    let mut twin = seeded(&script);
    for frame in 0..=5u64 {
        sim.step();
        twin.step();
        let state = sim.order_behavior_state();
        // 稳定 EntityId 顺序：BTreeMap 键序即结算顺序。
        let keys: Vec<u64> = state.units.keys().map(|key| key.value()).collect();
        assert_eq!(keys, vec![1, 2], "reason=unstable_entity_order");
        // 初始相位 OwnershipCheck，每帧前进一格；同一帧内所有实体
        // 按稳定 EntityId 序结算到同一相位（相位不依赖实体索引）。
        let expected = ORDER_SKELETON_PHASES[(frame as usize + 1) % 5];
        for (&_entity, record) in state.units.iter() {
            assert_eq!(record.phase, expected, "reason=phase_drift");
            assert_eq!(record.last_frame, frame);
        }
        assert_eq!(
            sim.compute_state_hash(),
            twin.compute_state_hash(),
            "reason=two_instances_diverged"
        );
        assert_eq!(sim.first_difference(&twin), None);
    }
}

#[test]
fn submission_and_execution_frame_both_check_order_ownership() {
    let mut sim = seeded(&[spawn(1, 1, 0, 0)]);
    sim.step();
    // 第一次校验：实体已存在但归属不匹配 → 提交时只读判据把结论登记进
    // `submission_checks`（Rejected），命令仍被接收（接收 != 执行成功），
    // 由执行帧二次校验丢弃；去掉该登记 MUST 在反向验证中验红。
    let wrong_owner = movement(id(1), 2, 2, 9, 0);
    assert_eq!(sim.order_behavior_state().submission_checks.len(), 0);
    assert!(
        sim.submit_command(wrong_owner).is_ok(),
        "reason=submission_must_not_pretend_execution_success"
    );
    assert_eq!(
        sim.order_behavior_state().submission_checks.get(&id(1)),
        Some(&w3_core::SUBMISSION_REJECTED),
        "reason=submission_check_missing"
    );
    // 第二次校验：提交时实体不存在（放行），目标帧仍不存在 → 执行时丢弃，
    // 接收 MUST NOT 等同于执行成功、失败不写入部分状态。
    let ghost = movement(id(999), 2, 1, 3, 0);
    assert!(
        sim.submit_command(ghost).is_ok(),
        "reason=not_yet_existing_entity_must_be_deferred_to_execution_frame"
    );
    // 对照实例提交同一条越权 Move（产生相同的提交校验结论登记）与一条
    // `Noop`（对应 ghost 的到达序号），使既有命令队列权威字段一致，
    // 从而只比较「订单被丢弃」是否留下部分状态变更。
    let mut plain = seeded(&[spawn(1, 1, 0, 0)]);
    plain.step();
    plain.submit_command(wrong_owner).unwrap();
    plain
        .submit_command(Command::new(Frame::new(2), 1, 3, CommandKind::Noop))
        .unwrap();
    for _ in 0..2 {
        sim.step();
        plain.step();
    }
    let snapshot = sim.capture_snapshot();
    let plain_snapshot = plain.capture_snapshot();
    assert!(
        snapshot.pending_commands.is_empty(),
        "reason=command_not_frozen"
    );
    assert!(
        !snapshot.order_behavior.units.contains_key(&id(999)),
        "reason=rejected_order_left_partial_state"
    );
    assert!(!snapshot.positions.iter().any(|p| p.entity == 999));
    assert_eq!(snapshot.positions, plain_snapshot.positions);
    assert_eq!(snapshot.order_behavior, plain_snapshot.order_behavior);
    assert_eq!(sim.compute_state_hash(), plain.compute_state_hash());
    assert_eq!(sim.first_difference(&plain), None);
}

#[test]
fn immovable_definition_layer_qualifications_do_not_use_a_whitelist() {
    // 定义层速度字段为唯一可移动性真值来源之一；建筑 / 中立类别由
    // `DefinitionTables::is_movable_def` 与 `LayeredView::movable_selection`
    // 按 `DefId` 查表，MUST NOT 回退名称白名单（R1.4 / R13.6 / D2）。
    let building = UnitDef {
        hp: 50,
        mana: 0,
        speed_raw: 0,
        damage: 0,
        range_raw: 0,
        supply: 0,
        train_frames: 2,
    };
    let unit = UnitDef {
        hp: 80,
        mana: 0,
        speed_raw: sf(5).raw(),
        damage: 1,
        range_raw: sf(10).raw(),
        supply: 1,
        train_frames: 2,
    };
    let defs = FrozenDefinitions::new(vec![(1, building), (2, unit)], vec![], vec![], vec![])
        .expect("reason=frozen_definitions");
    let tables = DefinitionTables::new(&defs);
    assert!(!tables.is_movable_def(1), "reason=building_must_not_move");
    assert!(tables.is_movable_def(2), "reason=unit_must_move");

    let mut sim = seeded(&[spawn(1, 1, 0, 0), spawn(1, 2, 1, 0)]);
    sim.step();
    let world = StaticWorld::default();
    let view = LayeredView::derive(&tables, &sim.read_view(), &sim.capture_snapshot());
    // 权威视图里单位为可移动、建筑定义不参与任何 Move 落点分配。
    assert_eq!(view.movable_selection(&tables, &[id(1), id(2)]).len(), 2);
    let _ = world.identity();
}

#[test]
fn behavior_and_slot_fields_are_hashed_snapshotted_and_diagnosed() {
    let script = vec![
        spawn(1, 1, 0, 0),
        spawn(2, 1, 1, 0),
        movement(id(1), 1, 1, 2, 7),
        movement(id(2), 1, 2, 2, 7),
    ];
    let mut sim = seeded(&script);
    for _ in 0..4 {
        sim.step();
    }
    let snapshot = sim.capture_snapshot();
    assert_eq!(snapshot.version, SNAPSHOT_VERSION);
    assert_eq!(snapshot.sim_version, SIM_VERSION);
    assert_eq!(SNAPSHOT_VERSION, 22, "reason=v22_snapshot_contract");
    assert_eq!(SIM_VERSION, 22, "reason=v22_sim_contract");
    assert_eq!(snapshot.order_behavior, sim.order_behavior_state());
    assert!(
        !snapshot.order_behavior.units.is_empty(),
        "reason=behavior_state_missing_from_snapshot"
    );
    assert!(
        !snapshot.order_behavior.slots.is_empty(),
        "reason=slot_state_missing_from_snapshot"
    );

    let restored = RtsMatch::restore_snapshot(snapshot.clone(), StaticWorld::default(), CONTENT)
        .expect("reason=snapshot_restore");
    assert_eq!(restored.order_behavior_state(), snapshot.order_behavior);
    assert_eq!(restored.compute_state_hash(), sim.compute_state_hash());
    assert_eq!(restored.first_difference(&sim), None);

    // 内容身份敏感性：只改一个权威槽位字段，哈希与诊断名必变。
    let mut tampered = snapshot.clone();
    let slot = tampered.order_behavior.slots.values_mut().next().unwrap();
    slot.plans_committed = slot.plans_committed.saturating_add(1);
    let mut hasher = w3_core::StateHasher::new();
    snapshot.order_behavior.hash(&mut hasher);
    let before = hasher.finish();
    let mut hasher = w3_core::StateHasher::new();
    tampered.order_behavior.hash(&mut hasher);
    assert_ne!(hasher.finish(), before, "reason=slot_field_not_hashed");
    assert_eq!(
        snapshot
            .order_behavior
            .first_difference(&tampered.order_behavior),
        Some("order_behavior_slots")
    );
}

#[test]
fn old_v21_snapshot_is_explicitly_rejected() {
    let mut sim = seeded(&[spawn(1, 1, 0, 0)]);
    sim.step();
    let mut old = sim.capture_snapshot();
    old.version = 21;
    assert!(matches!(
        RtsMatch::restore_snapshot(old.clone(), StaticWorld::default(), CONTENT),
        Err(SnapshotError::UnsupportedVersion { found: 21 })
    ));
    old.version = SNAPSHOT_VERSION;
    old.sim_version = 21;
    assert!(matches!(
        RtsMatch::restore_snapshot(old, StaticWorld::default(), CONTENT),
        Err(SnapshotError::SimVersionMismatch {
            found: 21,
            expected
        }) if expected == SIM_VERSION
    ));
}

#[test]
fn multi_player_same_frame_pathfinding_is_slot_stable_and_deterministic() {
    // 两个玩家同帧群体移动 + 动态占地增删交错：槽位顺序、落点分配、
    // 逐帧轨迹在双实例一致，分槽字段变化必改变内容身份（R5 / R13 / D3）。
    let mut script = vec![spawn(1, 1, 0, 0), spawn(2, 1, 1, 0)];
    script.push(movement(id(1), 2, 1, 3, 7));
    script.push(movement(id(2), 2, 2, 3, 7));
    script.push(Command::new(
        Frame::new(3),
        2,
        4,
        CommandKind::SetObstacle {
            id: 9,
            x: 2,
            y: 2,
            w: 1,
            h: 1,
        },
    ));
    let mut sim = seeded(&script);
    let mut twin = seeded(&script);
    for _ in 0..8 {
        sim.step();
        twin.step();
        assert_eq!(
            sim.compute_state_hash(),
            twin.compute_state_hash(),
            "reason=slot_planning_diverged"
        );
        assert_eq!(sim.first_difference(&twin), None);
    }
    let slots = sim.order_behavior_state().slots;
    let players: Vec<u8> = slots.keys().copied().collect();
    assert_eq!(players, vec![1, 2], "reason=unstable_slot_order");
    assert!(slots.values().any(|slot| slot.plans_committed > 0));
    assert!(slots.values().any(|slot| slot.obstacle_edits > 0));
}

#[test]
fn stopped_unit_is_not_pushed_by_existing_pathfinding_contract() {
    // 既有 `pathfinding` 契约：停住单位不参与移动积分、不会被推移。
    let mut sim = seeded(&[spawn(1, 1, 0, 0), movement(id(1), 1, 1, 2, 0)]);
    sim.step();
    sim.step();
    let before_snapshot = sim.capture_snapshot();
    let before = record(&before_snapshot, 1);
    let (x, y) = (before.x, before.y);
    sim.submit_command(Command::new(
        Frame::new(2),
        1,
        3,
        CommandKind::Stop { entity: id(1) },
    ))
    .unwrap();
    for _ in 0..6 {
        sim.step();
    }
    let after_snapshot = sim.capture_snapshot();
    let after = record(&after_snapshot, 1);
    assert_eq!(after.x, x, "reason=stopped_unit_moved_x");
    assert_eq!(after.y, y, "reason=stopped_unit_moved_y");
    assert_eq!(after.order, OrderRecord::Stop);
}

#[test]
fn submission_check_is_recorded_in_authoritative_state() {
    // 第一次归属校验的结论必须可观测、进四处同步；去掉登记的缺陷态
    // 会让本测试与 `first_difference()` 诊断名断言变红（形态①）。
    let mut sim = seeded(&[spawn(1, 1, 0, 0)]);
    sim.step();
    assert!(sim.submit_command(movement(id(1), 1, 1, 2, 0)).is_ok());
    let state = sim.order_behavior_state();
    assert_eq!(
        state.submission_checks.get(&id(1)),
        Some(&w3_core::SUBMISSION_ACCEPTED),
        "reason=submission_check_not_recorded"
    );
    let mut cleared = state.clone();
    cleared.submission_checks.clear();
    assert_ne!(state, cleared, "reason=counterexample_is_degenerate");
    assert_eq!(
        state.first_difference(&cleared),
        Some("order_behavior_submission_checks")
    );
    let mut hasher = w3_core::StateHasher::new();
    state.hash(&mut hasher);
    let before = hasher.finish();
    let mut hasher = w3_core::StateHasher::new();
    cleared.hash(&mut hasher);
    assert_ne!(
        before,
        hasher.finish(),
        "reason=submission_check_not_hashed"
    );
    assert_eq!(sim.capture_snapshot().order_behavior, state);
}

#[test]
fn runtime_state_exposes_independent_diagnostic_names() {
    let mut a = OrderBehaviorRuntimeState::default();
    let mut b = OrderBehaviorRuntimeState::default();
    b.slots.insert(1, w3_core::PathfindingSlotState::new(1));
    assert_eq!(a.first_difference(&b), Some("order_behavior_slots"));
    a.units.insert(id(1), w3_core::UnitBehaviorRecord::idle());
    assert_eq!(a.first_difference(&b), Some("order_behavior_units"));
    assert_eq!(a.first_difference(&a), None);
    // 元断言防恒真：清单三个诊断名都必须出现在权威字段清单里。
    for name in w3_core::ORDER_BEHAVIOR_HASHED_FIELDS {
        assert!(
            w3_core::LAYERED_HASHED_FIELDS.contains(name),
            "reason=diagnostic_name_not_registered"
        );
    }
    let _ = BTreeMap::<u8, u32>::new();
}
