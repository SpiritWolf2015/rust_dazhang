//! M3 迷雾权威态反向验证：`CODEBUDDY.md §5` 形态①测试内反例元断言防恒真。
//!
//! 形态② A-B 对照（刻意改坏验红 / 逐字节恢复验绿）由 VM 侧命令输出
//! 保留在 `decision-memo.md`；本文件只做「缺陷态必失败」的测试内反例：
//! 漏接哈希字段、诊断名恒真、揭示顺序不稳定 / 漏工作量、旧版本冒充
//! 通过四类反例在正式实现下 MUST 全部被检出，避免只靠「全绿」冒充验证。

use std::collections::BTreeSet;

use w3_core::{
    Command, CommandKind, DayNightPhase, EntityId, FOG_HASHED_FIELDS, FOG_SIGHT_DAY_RAW, FogCell,
    FogOfWarState, FogSlot, Frame, MatchConfig, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION, SimFixed,
    SnapshotError, StateHasher, StaticWorld,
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

fn hash_of(state: &FogOfWarState) -> u64 {
    let mut hasher = StateHasher::new();
    state.hash(&mut hasher);
    hasher.finish()
}

/// 反例：只差一个权威字段的两状态若哈希相同，说明漏接字段；
/// 元断言先确认两状态确实不同，且退化哈希器（省略 fog 段）必丢差异。
#[test]
fn missing_hash_field_counterexample_is_detected() {
    let mut a = FogOfWarState::default();
    let slot = a.slot_mut(1);
    slot.reveal_circle(0, 0, FOG_SIGHT_DAY_RAW);
    let mut b = a.clone();
    b.slot_mut(1).cells[0] = FogCell::Fogged;
    assert_ne!(a, b, "reason=counterexample_is_degenerate");
    assert_ne!(hash_of(&a), hash_of(&b), "reason=cells_not_hashed");

    let mut c = a.clone();
    c.slot_mut(1).visible.insert(EntityId::new(7).unwrap());
    assert_ne!(a, c, "reason=visible_counterexample_is_degenerate");
    assert_ne!(hash_of(&a), hash_of(&c), "reason=visible_not_hashed");

    // 退化哈希器：刻意省略 fog 段，等同于「字段漏进哈希」缺陷态。
    let degenerate = |state: &FogOfWarState| {
        let mut hasher = StateHasher::new();
        let _ = state;
        hasher.write_u64(0);
        hasher.finish()
    };
    assert_eq!(
        degenerate(&a),
        degenerate(&b),
        "reason=degenerate_hasher_loses_difference"
    );
    assert_ne!(
        hash_of(&a),
        degenerate(&a),
        "reason=formal_hasher_is_not_degenerate"
    );
}

/// 反例：诊断名必须在「只差对应字段」时精确命中，相等时返回 None；
/// 诊断名清单不得恒真、不得缺项（防退化元断言）。
#[test]
fn diagnostic_names_are_not_tautological() {
    let mut a = FogOfWarState::default();
    a.slot_mut(1);
    assert_eq!(
        a.first_difference(&a),
        None,
        "reason=diagnostic_is_tautological"
    );
    let mut b = a.clone();
    b.slot_mut(2);
    assert_eq!(a.first_difference(&b), Some("fog_of_war_slots"));
    let mut c = a.clone();
    c.slot_mut(1).cells[0] = FogCell::Visible;
    assert_eq!(a.first_difference(&c), Some("fog_of_war_cells"));
    let mut d = a.clone();
    d.slot_mut(1).visible = [EntityId::new(3).unwrap()]
        .into_iter()
        .collect::<BTreeSet<_>>();
    assert_eq!(a.first_difference(&d), Some("fog_of_war_visible"));
    assert_eq!(FOG_HASHED_FIELDS.len(), 3);
    assert!(FOG_HASHED_FIELDS.contains(&"fog_of_war_cells"));
    assert!(FOG_HASHED_FIELDS.contains(&"fog_of_war_visible"));
}

/// 反例：正式结算按稳定 `EntityId` 顺序、每帧固定工作量揭示全部己方单位；
/// 退化态「只揭示第一个单位 / 乱序截断」必被内容身份断言检出。
#[test]
fn unstable_reveal_order_counterexample_is_detected() {
    let units = vec![
        (EntityId::new(1).unwrap(), 0, 0, 1),
        (EntityId::new(2).unwrap(), 40 * w3_core::SCALE, 0, 1),
        (EntityId::new(3).unwrap(), -40 * w3_core::SCALE, 0, 1),
    ];
    let mut formal = FogOfWarState::default();
    formal.settle_frame(&units, DayNightPhase::Day);
    // 稳定序：调用方传入顺序反转，结果仍逐字节一致（BTreeMap 稳定键序）。
    let mut reversed = FogOfWarState::default();
    let mut reversed_units = units.clone();
    reversed_units.reverse();
    reversed.settle_frame(&reversed_units, DayNightPhase::Day);
    assert_eq!(formal, reversed, "reason=stable_entity_order");

    // 退化态：漏掉后两个己方单位的揭示工作量（不稳定 / 截断顺序）。
    let mut degenerate_slot = FogSlot::new(1);
    degenerate_slot.reveal_circle(units[0].1, units[0].2, FOG_SIGHT_DAY_RAW);
    let mut degenerate = FogOfWarState::default();
    degenerate.slots.insert(1, degenerate_slot);
    assert_ne!(formal, degenerate, "reason=degenerate_work_is_detected");
    assert_ne!(
        hash_of(&formal),
        hash_of(&degenerate),
        "reason=degenerate_hash_differs"
    );
    let explored = |state: &FogOfWarState| {
        state
            .slot(1)
            .unwrap()
            .cells
            .iter()
            .filter(|cell| cell.is_explored())
            .count()
    };
    assert!(
        explored(&formal) > explored(&degenerate),
        "reason=meta_assertion_has_power"
    );
}

/// 反例：把旧 v22 版本号刷成当前值不应掩盖 sim_version 不匹配，
/// 也不能让旧 v22 快照静默进入新权威流。
#[test]
fn old_version_cannot_be_accepted_as_current() {
    let mut sim = RtsMatch::create_with_world(config(), StaticWorld::default());
    sim.submit_command(spawn(1, 1)).unwrap();
    sim.step();
    let mut old = sim.capture_snapshot();
    old.version = SNAPSHOT_VERSION;
    old.sim_version = 22;
    assert!(
        matches!(
            RtsMatch::restore_snapshot(old, StaticWorld::default(), CONTENT),
            Err(SnapshotError::SimVersionMismatch {
                found: 22,
                expected
            }) if expected == SIM_VERSION
        ),
        "reason=old_snapshot_silently_accepted"
    );
    assert_eq!(SNAPSHOT_VERSION, 24);
    assert_eq!(SIM_VERSION, 24);
}
