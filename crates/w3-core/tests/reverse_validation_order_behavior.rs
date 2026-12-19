//! M2 反向验证：`CODEBUDDY.md §5` 形态① 测试内反例元断言防恒真。
//!
//! 形态② A-B 对照（刻意改坏验红 / 逐字节恢复验绿）由 VM 侧命令输出
//! 保留在 `decision-memo.md`；本文件只做「缺陷态必失败」的测试内反例：
//! 相位漂移、漏接哈希字段、诊断名恒真、旧版本冒充通过四类反例在新实现
//! 下 MUST 全部被检出，避免只靠「全绿」冒充反向验证。

use w3_core::{
    Command, CommandKind, EntityId, Frame, MatchConfig, ORDER_SKELETON_PHASES,
    OrderBehaviorRuntimeState, OrderPhase, PathfindingSlotState, RtsMatch, SIM_VERSION,
    SNAPSHOT_VERSION, SimFixed, SnapshotError, StaticWorld, UnitBehaviorRecord,
    order_phase_advance,
};

const CONTENT: u64 = 0x5a5a_1234;

fn config() -> MatchConfig {
    MatchConfig {
        seed: 0x2b,
        logic_fps: 30,
        content_hash: CONTENT,
    }
}

fn spawn(player: u8, seq: u32) -> Command {
    Command::new(
        Frame::new(0),
        player,
        seq,
        CommandKind::Spawn {
            x: SimFixed::ZERO,
            y: SimFixed::ZERO,
            hp: 100,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 1,
            attack_range: SimFixed::from_int(10).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    )
}

#[test]
fn phase_drift_counterexample_is_detected() {
    // 反例：把相位序列改成不稳定/重复序列，固定序列断言必失败；
    // 元断言防恒真（长度与循环性同时检查）。
    let mut phase = OrderPhase::OwnershipCheck;
    let mut seen = Vec::new();
    for _ in 0..ORDER_SKELETON_PHASES.len() {
        seen.push(phase);
        phase = order_phase_advance(phase);
    }
    assert_eq!(seen, ORDER_SKELETON_PHASES.to_vec(), "reason=phase_drift");
    assert_eq!(phase, ORDER_SKELETON_PHASES[0], "reason=phase_not_cyclic");
    assert_eq!(
        seen.iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        ORDER_SKELETON_PHASES.len(),
        "reason=duplicate_phase"
    );
}

#[test]
fn missing_hash_field_counterexample_is_detected() {
    // 反例：只差一个权威字段的两个状态若哈希相同，说明漏接字段；
    // 元断言先确认两状态确实不同，防止断言恒真。
    let mut a = OrderBehaviorRuntimeState::default();
    let mut b = OrderBehaviorRuntimeState::default();
    let entity = EntityId::new(1).unwrap();
    a.units.insert(entity, UnitBehaviorRecord::idle());
    let mut record = UnitBehaviorRecord::idle();
    record.phase = OrderPhase::BehaviorUpdate;
    b.units.insert(entity, record);
    assert_ne!(a, b, "reason=counterexample_is_degenerate");
    let mut hasher = w3_core::StateHasher::new();
    a.hash(&mut hasher);
    let first = hasher.finish();
    let mut hasher = w3_core::StateHasher::new();
    b.hash(&mut hasher);
    assert_ne!(first, hasher.finish(), "reason=behavior_record_not_hashed");

    let mut c = OrderBehaviorRuntimeState::default();
    c.slots.insert(1, PathfindingSlotState::new(1));
    let mut d = c.clone();
    d.slots.get_mut(&1).unwrap().obstacle_edits = 1;
    assert_ne!(c, d, "reason=slot_counterexample_is_degenerate");
    let mut hasher = w3_core::StateHasher::new();
    c.hash(&mut hasher);
    let first = hasher.finish();
    let mut hasher = w3_core::StateHasher::new();
    d.hash(&mut hasher);
    assert_ne!(first, hasher.finish(), "reason=slot_field_not_hashed");
}

#[test]
fn missing_submission_check_counterexample_is_detected() {
    // 反例：去掉提交时第一次归属校验的结论登记，哈希与诊断名必可分辨；
    // 元断言先确认两状态确实不同，防止断言恒真。
    let mut a = OrderBehaviorRuntimeState::default();
    a.record_submission_check(
        EntityId::new(1).unwrap(),
        w3_core::OrderExecutorCheck::Accepted(OrderPhase::Target),
    );
    let mut b = a.clone();
    b.submission_checks.clear();
    assert_ne!(a, b, "reason=counterexample_is_degenerate");
    assert_eq!(
        a.first_difference(&b),
        Some("order_behavior_submission_checks")
    );
    let mut hasher = w3_core::StateHasher::new();
    a.hash(&mut hasher);
    let first = hasher.finish();
    let mut hasher = w3_core::StateHasher::new();
    b.hash(&mut hasher);
    assert_ne!(first, hasher.finish(), "reason=submission_check_not_hashed");
}

#[test]
fn diagnostic_names_are_not_tautological() {
    // 反例：诊断名必须在「只差对应字段」时精确命中，且相等时返回 None。
    let mut a = OrderBehaviorRuntimeState::default();
    let mut b = a.clone();
    b.slots.insert(2, PathfindingSlotState::new(2));
    assert_eq!(a.first_difference(&b), Some("order_behavior_slots"));
    a.units
        .insert(EntityId::new(3).unwrap(), UnitBehaviorRecord::idle());
    assert_eq!(a.first_difference(&b), Some("order_behavior_units"));
    assert_eq!(
        a.first_difference(&a),
        None,
        "reason=diagnostic_is_tautological"
    );
    assert_eq!(w3_core::ORDER_BEHAVIOR_HASHED_FIELDS.len(), 3);
}

#[test]
fn old_version_cannot_be_accepted_as_current() {
    // 反例：把旧版本快照版本号刷成当前值不应掩盖 sim_version 不匹配，
    // 也不能让旧 v21 快照静默进入新权威流。
    let mut sim = RtsMatch::create_with_world(config(), StaticWorld::default());
    sim.submit_command(spawn(1, 1)).unwrap();
    sim.step();
    let mut old = sim.capture_snapshot();
    old.version = SNAPSHOT_VERSION;
    old.sim_version = 21;
    assert!(
        matches!(
            RtsMatch::restore_snapshot(old, StaticWorld::default(), CONTENT),
            Err(SnapshotError::SimVersionMismatch {
                found: 21,
                expected
            }) if expected == SIM_VERSION
        ),
        "reason=old_snapshot_silently_accepted"
    );
    assert_eq!(SNAPSHOT_VERSION, 23);
    assert_eq!(SIM_VERSION, 23);
}
