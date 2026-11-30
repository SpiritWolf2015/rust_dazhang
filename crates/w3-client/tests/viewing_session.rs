//! 块二十六 R12.3 变速 / 多视角、R12.5 观战席位「只读观看会话」CPU 回归。
//!
//! 用户 2026-11-30 拍板把「变速与多视角（R12.3 后半句）、观战 / 断线重连
//! （R12.5）」纳入 1.0。本回归覆盖其中三个**纯表现层只读**状态机：回放
//! 变速（整数分子 / 分母节拍缩放）、多视角观看席位（稳定序切换）、观战
//! 席位登记（不参与命令）。断线重连网络层 `w3_net::ReconnectController`
//! 已完整，客户端会话接线属后续块、本块不冒充已实现。
//!
//! 全部为合成原创整数 fixture，不读真实导出数据、不引入墙钟 / `f64` 时间
//! 参数；观看会话不持有 / 不写入 `RtsMatch`，MUST NOT 进状态哈希 / 快照
//! （ADR 0002 §2、§5），变速 MUST 只用于回放观看、MUST NOT 作用于联机
//! lockstep 对局（ADR 0002 §3 / ADR 0005）。
//!
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式倍率态通过、缺陷态（恒忽略
//! 倍率）必失败 + 元断言防恒真；另以「缺陷态改坏验红」临时改源码实跑。

use w3_client::{
    FrameAccumulator, PlaybackSpeed, SpectatorRegistry, TICKS_PER_LOGIC_FRAME, ViewSeat,
    ViewingSession,
};
use w3_core::{MatchConfig, RtsMatch, SimFixed, StaticWorld};

/// 一个逻辑帧的整数节拍数（24）；便于断言倍率与步数。
const TICKS: u64 = TICKS_PER_LOGIC_FRAME;

// ---------------------------------------------------------------------------
// 一、整数倍率缩放（无墙钟 / 无 f64 / 半速不丢帧）
// ---------------------------------------------------------------------------

#[test]
fn playback_speed_scale_ticks_is_integer_exact() {
    assert_eq!(PlaybackSpeed::Paused.numerator(), 0);
    assert_eq!(PlaybackSpeed::Normal.denominator(), 1);
    assert_eq!(PlaybackSpeed::Half.denominator(), 2);
    assert!(PlaybackSpeed::Paused.is_paused());
    assert!(!PlaybackSpeed::Quadruple.is_paused());
    assert_eq!(PlaybackSpeed::Normal.scale_ticks(TICKS, 0), (TICKS, 0));
    assert_eq!(PlaybackSpeed::Double.scale_ticks(TICKS, 0), (2 * TICKS, 0));
    assert_eq!(
        PlaybackSpeed::Quadruple.scale_ticks(TICKS, 0),
        (4 * TICKS, 0)
    );
    assert_eq!(PlaybackSpeed::Half.scale_ticks(TICKS, 0), (TICKS / 2, 0));
}

#[test]
fn half_speed_keeps_integer_carry_without_dropping_frames() {
    // 半速：每次喂 1 个逻辑帧节拍只缩放出半帧，显式余量 MUST 保留，
    // 两次累计恰好推进 1 帧、不因整除丢帧。
    let mut session = ViewingSession::new([]);
    session.set_speed(PlaybackSpeed::Half);
    let first = session.advance(TICKS);
    assert_eq!(first.steps, 0, "reason=half_frame_accumulates");
    assert_eq!(session.scale_carry(), 0, "reason=even_division_no_carry");
    let second = session.advance(TICKS);
    assert_eq!(second.steps, 1, "reason=two_halves_make_one_frame");
}

#[test]
fn half_speed_odd_ticks_preserves_remainder() {
    // 奇数节拍（3 ticks）半速 → 1 tick + 余量 1；再用余量喂入不丢。
    let (scaled, carry) = PlaybackSpeed::Half.scale_ticks(3, 0);
    assert_eq!(scaled, 1);
    assert_eq!(carry, 1, "reason=remainder_preserved");
    let (scaled2, carry2) = PlaybackSpeed::Half.scale_ticks(3, carry);
    assert_eq!(scaled2, 2, "reason=carry_feeds_next_call");
    assert_eq!(carry2, 0);
}

#[test]
fn paused_never_advances_steps() {
    let mut session = ViewingSession::new([]);
    session.set_speed(PlaybackSpeed::Paused);
    for _ in 0..8 {
        let plan = session.advance(TICKS);
        assert_eq!(plan.steps, 0, "reason=paused_has_zero_steps");
        assert_eq!(plan.dropped_ticks, 0);
    }
    assert_eq!(
        session.pending_ticks(),
        0,
        "reason=paused_keeps_accumulator"
    );
}

// ---------------------------------------------------------------------------
// 二、倍率对逻辑帧步数的影响 / 切换连续性 / 确定性
// ---------------------------------------------------------------------------

fn steps_at_speed(speed: PlaybackSpeed, ticks: u64) -> u32 {
    let mut session = ViewingSession::new([]);
    session.set_speed(speed);
    session.advance(ticks).steps
}

#[test]
fn speed_scales_frame_steps() {
    assert_eq!(steps_at_speed(PlaybackSpeed::Normal, TICKS), 1);
    assert_eq!(steps_at_speed(PlaybackSpeed::Double, TICKS), 2);
    assert_eq!(steps_at_speed(PlaybackSpeed::Quadruple, TICKS), 4);
    assert_eq!(steps_at_speed(PlaybackSpeed::Paused, TICKS), 0);
}

#[test]
fn speed_switch_keeps_accumulator_continuity() {
    // 半速先积累半帧余数，切到常速后余数连续、不因切换清零。
    let mut session = ViewingSession::new([]);
    session.set_speed(PlaybackSpeed::Half);
    assert_eq!(session.advance(TICKS).steps, 0);
    let pending_before = session.pending_ticks();
    assert_eq!(pending_before, TICKS / 2);
    session.set_speed(PlaybackSpeed::Normal);
    let plan = session.advance(TICKS);
    assert_eq!(
        session.pending_ticks(),
        TICKS / 2,
        "reason=switch_does_not_reset_pending"
    );
    assert_eq!(plan.steps, 1, "reason=pending_plus_full_frame");
}

#[test]
fn double_instance_is_deterministic() {
    let mut a = ViewingSession::new([1, 2, 3]);
    let mut b = ViewingSession::new([1, 2, 3]);
    a.set_speed(PlaybackSpeed::Double);
    b.set_speed(PlaybackSpeed::Double);
    let ticks = [TICKS, TICKS / 2, 3 * TICKS, 1, 7];
    for &t in &ticks {
        assert_eq!(a.advance(t), b.advance(t), "reason=identical_tick_sequence");
        assert_eq!(a.view(), b.view());
        assert_eq!(a.spectators(), b.spectators());
    }
}

#[test]
fn quadruple_overflow_is_saturating_not_panicking() {
    // u64::MAX 节拍 × 4 经 u128 中间量钳到 u64::MAX，MUST NOT 溢出 panic。
    let (scaled, carry) = PlaybackSpeed::Quadruple.scale_ticks(u64::MAX, 0);
    assert_eq!(scaled, u64::MAX, "reason=capped_at_u64_max");
    assert_eq!(carry, 0);
}

#[test]
fn viewing_session_matches_scaled_accumulator() {
    // 组合会话的步数 MUST 等于「按倍率缩放后喂既有累加器」的步数。
    let mut session = ViewingSession::new([]);
    session.set_speed(PlaybackSpeed::Quadruple);
    let (scaled, carry) = PlaybackSpeed::Quadruple.scale_ticks(TICKS, 0);
    let mut reference = FrameAccumulator::new();
    let expected = reference.advance(scaled);
    assert_eq!(session.advance(TICKS), expected);
    assert_eq!(session.scale_carry(), carry);
}

// ---------------------------------------------------------------------------
// 三、多视角观看席位（稳定序 / 非法拒绝 / 空集合）
// ---------------------------------------------------------------------------

#[test]
fn view_seat_switch_and_cycle_are_stable() {
    let mut view = ViewSeat::new([3, 1, 2, 1]);
    assert_eq!(view.players(), &[1, 2, 3], "reason=sorted_dedup");
    assert_eq!(view.current(), Some(1), "reason=first_seat_initial");
    assert!(view.switch(3));
    assert_eq!(view.current(), Some(3));
    view.cycle();
    assert_eq!(
        view.current(),
        Some(1),
        "reason=cycle_wraps_in_stable_order"
    );
}

#[test]
fn view_seat_rejects_unknown_seat() {
    let mut view = ViewSeat::new([1, 2]);
    assert!(!view.switch(9), "reason=unknown_seat_rejected");
    assert_eq!(view.current(), Some(1), "reason=view_unchanged_on_reject");
}

#[test]
fn view_seat_empty_is_none() {
    let mut view = ViewSeat::default();
    assert_eq!(view.current(), None);
    view.cycle();
    assert_eq!(view.current(), None, "reason=empty_cycle_is_noop");
    assert!(!view.switch(1));
}

// ---------------------------------------------------------------------------
// 四、观战席位登记（不参与命令 / 去重 / 撤销）
// ---------------------------------------------------------------------------

#[test]
fn spectator_registry_dedup_and_unregister() {
    let mut registry = SpectatorRegistry::default();
    assert!(registry.is_empty());
    assert!(registry.register(5), "reason=first_register");
    assert!(!registry.register(5), "reason=duplicate_rejected");
    assert!(registry.register(6));
    assert_eq!(registry.len(), 2);
    assert_eq!(
        registry.seats().iter().copied().collect::<Vec<_>>(),
        vec![5, 6],
        "reason=stable_seat_order"
    );
    assert!(registry.is_spectator(5));
    assert!(!registry.is_spectator(9));
    assert!(registry.unregister(5));
    assert!(!registry.unregister(5), "reason=second_unregister_noop");
    assert!(!registry.is_spectator(5));
}

#[test]
fn viewing_session_spectators_and_view_are_read_only() {
    let mut session = ViewingSession::new([1, 2]);
    session.spectators_mut().register(7);
    assert!(session.spectators().is_spectator(7));
    assert_eq!(session.view().current(), Some(1));
    session.view_mut().switch(2);
    assert_eq!(session.view().current(), Some(2));
    // 观看会话的推进 MUST NOT 改动视角 / 观战登记 / 倍率。
    let _ = session.advance(TICKS);
    assert_eq!(session.view().current(), Some(2));
    assert!(session.spectators().is_spectator(7));
    assert_eq!(session.speed(), PlaybackSpeed::Normal);
}

// ---------------------------------------------------------------------------
// 五、只读边界：观看会话不写权威状态
// ---------------------------------------------------------------------------

#[test]
fn viewing_session_never_writes_authoritative_state() {
    // 独立构造一个内核对局，记录哈希；观看会话推进任意节拍后哈希不变
    // （观看会话结构上不持有 RtsMatch、不调用 step / submit）。
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: 0,
    };
    let sim = RtsMatch::create_with_definitions(
        config,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        w3_core::FrozenDefinitions::empty(),
    );
    let before = sim.compute_state_hash();
    let mut session = ViewingSession::new([1, 2]);
    session.set_speed(PlaybackSpeed::Quadruple);
    for _ in 0..16 {
        let _ = session.advance(TICKS);
        session.view_mut().cycle();
    }
    let after = sim.compute_state_hash();
    assert_eq!(before, after, "reason=viewing_is_read_only");
}

// ---------------------------------------------------------------------------
// 六、形态①反向验证（改坏验红）+ 元断言防恒真
// ---------------------------------------------------------------------------

/// 形态①不变量：启用更高倍率时逻辑帧步数 MUST 严格多于常速。
fn speed_is_effective(fast_steps: u32, normal_steps: u32) -> bool {
    fast_steps > normal_steps
}

/// 缺陷态：注入代码恒忽略倍率、按常速推进（等价倍率接线被改坏）。
fn degenerate_steps_at_speed(_speed: PlaybackSpeed, ticks: u64) -> u32 {
    let mut session = ViewingSession::new([]);
    session.set_speed(PlaybackSpeed::Normal);
    session.advance(ticks).steps
}

#[test]
fn reverse_validation_formal_speed_is_effective() {
    let formal = steps_at_speed(PlaybackSpeed::Quadruple, TICKS);
    let normal = steps_at_speed(PlaybackSpeed::Normal, TICKS);
    assert!(
        speed_is_effective(formal, normal),
        "reason=formal_speed_is_effective formal={formal} normal={normal}"
    );
}

#[test]
fn reverse_validation_degenerate_fails_with_meta_assertion() {
    let formal = steps_at_speed(PlaybackSpeed::Quadruple, TICKS);
    let normal = steps_at_speed(PlaybackSpeed::Normal, TICKS);
    let degenerate = degenerate_steps_at_speed(PlaybackSpeed::Quadruple, TICKS);
    let degenerate_normal = degenerate_steps_at_speed(PlaybackSpeed::Normal, TICKS);
    assert!(
        speed_is_effective(formal, normal),
        "reason=formal_still_passes"
    );
    assert!(
        !speed_is_effective(degenerate, degenerate_normal),
        "reason=degenerate_must_fail"
    );
    // 元断言：正式态与退化态可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}
