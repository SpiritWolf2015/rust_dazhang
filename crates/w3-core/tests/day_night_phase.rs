//! 块十六 R10.2 开局相位偏移的 CPU 确定性回归。
//!
//! 全部为合成 fixture（编译期原创整数），不读任何真实导出数据、不入库
//! （ADR 0001 / 0004）。注入路径：`FrozenDefinitions::with_faction_mechanics`
//! 把 `FactionMechanicsConstants.opening_phase_offset_frames` 冻结进对局，
//! `create_with_definitions` 由纯函数 `opening_day_night()` 投影成
//! `DayNightClock` 权威运行态初值；**默认中性**（偏移 0）派生白昼起点
//! `Day / 0 / 0`、既有行为逐字节一致，注入真值后开局相位真正参与昼夜
//! 结算（野怪睡眠 / 夜间隐身 / 回血条件 / 首次入夜时机）。
//!
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态通过、中性退化态必失败，
//! 元断言防「缺陷态必失败」退化成恒真。

use w3_core::{
    DayNightClock, DayNightPhase, EntityId, FactionMechanicsConstants, FrozenDefinitions,
    MatchConfig, RtsMatch, SYNTHETIC_FACTION_MECHANICS, Snapshot, StaticWorld,
};

/// 缩短白昼 / 夜晚便于逐帧验证，其余沿用合成默认值；偏移由参数注入。
fn short_constants(offset: u32) -> FactionMechanicsConstants {
    FactionMechanicsConstants {
        day_frames: 4,
        night_frames: 3,
        opening_phase_offset_frames: offset,
        ..SYNTHETIC_FACTION_MECHANICS
    }
}

fn match_with(constants: FactionMechanicsConstants) -> RtsMatch {
    let frozen = FrozenDefinitions::empty().with_faction_mechanics(constants);
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: frozen.content_hash(),
    };
    RtsMatch::create_with_definitions(config, StaticWorld::default(), frozen)
}

/// 经真实 `capture_snapshot` → 改 public 字段 → `restore_snapshot` 生产路径
/// 注入只读快照改动，非旁路手搓权威状态。
fn with_state<F>(sim: &RtsMatch, content: u64, mutate: F) -> RtsMatch
where
    F: FnOnce(&mut Snapshot),
{
    let mut snapshot = sim.capture_snapshot();
    mutate(&mut snapshot);
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content).unwrap()
}

fn clock(sim: &RtsMatch) -> DayNightClock {
    sim.faction_mechanics_state().day_night
}

// ---------------------------------------------------------------------------
// 一、纯函数折算（定义层常量 → 昼夜时钟初值）
// ---------------------------------------------------------------------------

#[test]
fn opening_day_night_zero_offset_is_default_neutral() {
    assert_eq!(
        short_constants(0).opening_day_night(),
        DayNightClock::default(),
        "reason=zero_offset_is_day_zero"
    );
    assert_eq!(
        SYNTHETIC_FACTION_MECHANICS.opening_day_night(),
        DayNightClock::default(),
        "reason=synthetic_default_is_day_zero"
    );
}

#[test]
fn opening_day_night_maps_into_day_segment() {
    let clock = short_constants(2).opening_day_night();
    assert_eq!(clock.phase, DayNightPhase::Day, "reason=within_day_segment");
    assert_eq!(clock.elapsed_frames, 2, "reason=day_elapsed_equals_offset");
    assert_eq!(clock.cycles, 0, "reason=no_full_cycle_elapsed");
}

#[test]
fn opening_day_night_maps_into_night_segment() {
    // 白昼 4 帧 + 夜晚 3 帧；偏移 5 落在夜晚段第 1 帧。
    let clock = short_constants(5).opening_day_night();
    assert_eq!(
        clock.phase,
        DayNightPhase::Night,
        "reason=within_night_segment"
    );
    assert_eq!(
        clock.elapsed_frames, 1,
        "reason=night_elapsed_is_offset_minus_day"
    );
    assert_eq!(clock.cycles, 0, "reason=no_full_cycle_elapsed");
}

#[test]
fn opening_day_night_wraps_multiple_cycles() {
    // 周期 7；偏移 16 = 2 个完整周期 + 2 帧白昼。
    let clock = short_constants(16).opening_day_night();
    assert_eq!(clock.phase, DayNightPhase::Day, "reason=wraps_back_to_day");
    assert_eq!(clock.elapsed_frames, 2, "reason=within_is_offset_mod_cycle");
    assert_eq!(clock.cycles, 2, "reason=two_full_cycles_counted");
}

#[test]
fn opening_day_night_large_offset_is_deterministic() {
    let constants = short_constants(u32::MAX);
    let first = constants.opening_day_night();
    let second = constants.opening_day_night();
    assert_eq!(first, second, "reason=pure_function_is_deterministic");
    let cycle = 7u64;
    assert_eq!(
        u64::from(first.cycles),
        u64::from(u32::MAX) / cycle,
        "reason=cycles_from_large_offset"
    );
    assert_eq!(
        u64::from(first.elapsed_frames),
        (u64::from(u32::MAX) % cycle).min(4),
        "reason=within_is_bounded"
    );
}

#[test]
fn opening_day_night_zero_frames_are_safe() {
    let constants = FactionMechanicsConstants {
        day_frames: 0,
        night_frames: 0,
        opening_phase_offset_frames: 3,
        ..SYNTHETIC_FACTION_MECHANICS
    };
    // `max(1)` 兜底后周期 2、偏移 3 → 夜晚段第 0 帧、1 个完整周期，不除零。
    let derived = constants.opening_day_night();
    assert_eq!(derived.phase, DayNightPhase::Night, "reason=night_segment");
    assert_eq!(derived.cycles, 1, "reason=one_cycle");
    assert_eq!(derived.elapsed_frames, 0, "reason=night_elapsed_zero");
}

// ---------------------------------------------------------------------------
// 二、建局投影：默认中性逐字节不变 / 注入生效
// ---------------------------------------------------------------------------

#[test]
fn default_neutral_initial_clock_equals_state_default() {
    let sim = match_with(SYNTHETIC_FACTION_MECHANICS);
    assert_eq!(
        clock(&sim),
        DayNightClock::default(),
        "reason=neutral_projection_is_byte_identical_to_existing_default"
    );
}

#[test]
fn injected_offset_sets_night_clock_initial_value() {
    let sim = match_with(short_constants(5));
    assert_eq!(
        clock(&sim).phase,
        DayNightPhase::Night,
        "reason=opens_at_night"
    );
    assert_eq!(clock(&sim).elapsed_frames, 1, "reason=night_elapsed_one");
}

#[test]
fn injected_offset_sets_day_segment_elapsed() {
    let sim = match_with(short_constants(2));
    assert_eq!(
        clock(&sim).phase,
        DayNightPhase::Day,
        "reason=opens_mid_day"
    );
    assert_eq!(clock(&sim).elapsed_frames, 2, "reason=day_elapsed_two");
}

// ---------------------------------------------------------------------------
// 三、开局相位「真正参与结算」：首帧野怪睡眠 / 首次入夜时机
// ---------------------------------------------------------------------------

/// 登记一只野怪夜间睡眠（经真实快照恢复路径），推进首帧，返回其是否入睡。
fn sleeping_at_first_frame(offset: u32) -> bool {
    let constants = short_constants(offset);
    let frozen = FrozenDefinitions::empty().with_faction_mechanics(constants);
    let content = frozen.content_hash();
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: content,
    };
    let sim = RtsMatch::create_with_definitions(config, StaticWorld::default(), frozen);
    let creep = EntityId::new(9).unwrap();
    let mut sim = with_state(&sim, content, |snapshot| {
        snapshot.faction_mechanics.creep_sleep.insert(creep, true);
    });
    sim.step();
    sim.faction_mechanics_state()
        .sleeping_creeps
        .contains(&creep)
}

#[test]
fn injected_offset_triggers_creep_sleep_on_first_frame() {
    assert!(
        sleeping_at_first_frame(5),
        "reason=night_opening_phase_lets_creep_sleep_immediately"
    );
}

#[test]
fn neutral_offset_does_not_sleep_on_first_frame() {
    assert!(
        !sleeping_at_first_frame(0),
        "reason=day_opening_phase_keeps_creep_awake"
    );
}

/// 首次相位切到夜晚所需的推进帧数（纯增量 `settle()` 结算，不改其逻辑）。
fn first_night_step(offset: u32) -> usize {
    let mut sim = match_with(short_constants(offset));
    for step in 1..=24 {
        sim.step();
        if clock(&sim).phase == DayNightPhase::Night {
            return step;
        }
    }
    usize::MAX
}

#[test]
fn injected_offset_advances_first_night() {
    assert_eq!(
        first_night_step(0),
        4,
        "reason=neutral_first_night_at_full_day_limit"
    );
    assert_eq!(
        first_night_step(2),
        2,
        "reason=mid_day_opening_shortens_first_day"
    );
}

// ---------------------------------------------------------------------------
// 四、确定性 / 快照 / 内容身份
// ---------------------------------------------------------------------------

#[test]
fn double_instance_frame_hashes_are_identical() {
    let mut a = match_with(short_constants(5));
    let mut b = match_with(short_constants(5));
    for _ in 0..12 {
        a.step();
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=identical_defs_and_commands"
        );
        assert_eq!(a.first_difference(&b), None, "reason=no_state_divergence");
    }
}

#[test]
fn snapshot_roundtrip_preserves_opening_clock() {
    let frozen = FrozenDefinitions::empty().with_faction_mechanics(short_constants(5));
    let content = frozen.content_hash();
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: content,
    };
    let mut sim = RtsMatch::create_with_definitions(config, StaticWorld::default(), frozen);
    for _ in 0..3 {
        sim.step();
    }
    let snapshot = sim.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content).unwrap();
    assert_eq!(
        clock(&sim),
        clock(&restored),
        "reason=clock_survives_roundtrip"
    );
    assert_eq!(
        sim.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=hash_survives_roundtrip"
    );
    assert_eq!(
        sim.first_difference(&restored),
        None,
        "reason=no_divergence"
    );
}

#[test]
fn content_hash_is_sensitive_to_opening_offset() {
    let neutral = FrozenDefinitions::empty().with_faction_mechanics(short_constants(0));
    let injected = FrozenDefinitions::empty().with_faction_mechanics(short_constants(2));
    assert_ne!(
        neutral.content_hash(),
        injected.content_hash(),
        "reason=offset_enters_defs_hash"
    );
}

#[test]
fn constants_first_difference_locates_opening_offset() {
    assert_eq!(
        short_constants(0).first_difference(&short_constants(2)),
        Some("faction_const_opening_phase_offset_frames"),
        "reason=first_difference_locates_new_field"
    );
}

// ---------------------------------------------------------------------------
// 五、形态①反向验证（改坏验红）+ 元断言防恒真
// ---------------------------------------------------------------------------

/// 形态①不变量：注入开局夜晚偏移后，首帧结算 MUST 让登记野怪入睡。
fn opening_night_is_effective(sleeping: bool) -> bool {
    sleeping
}

#[test]
fn reverse_validation_formal_passes_the_assertion() {
    assert!(
        opening_night_is_effective(sleeping_at_first_frame(5)),
        "reason=formal_injection_is_effective"
    );
}

#[test]
fn reverse_validation_neutral_degenerate_fails_with_meta_assertion() {
    let formal = sleeping_at_first_frame(5);
    let degenerate = sleeping_at_first_frame(0);
    assert!(
        opening_night_is_effective(formal),
        "reason=formal_still_passes"
    );
    assert!(
        !opening_night_is_effective(degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}
