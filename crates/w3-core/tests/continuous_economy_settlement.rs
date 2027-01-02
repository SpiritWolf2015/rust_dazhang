//! 采金持续结算与采木合成中性形状的正向 / 反向验证（形态①反例 + 元断言）。
//!
//! 全部经 `w3-core` 公开 API 走真实命令面：`Spawn` / `Gather` /
//! `HarvestLumber` 提交、`step()` 逐整数帧推进，观测
//! `capture_snapshot()` / `restore_snapshot()` / `compute_state_hash()` /
//! `first_difference()`。fixture 均为合成原创整数、冻结定义注入，
//! 零文件资产、零墙钟、零浮点（ADR 0001 / 0002 / 0004）。
//! 覆盖：5 名 `gathered > 0` 工人的逐帧单调入账、与「每帧显式 `Gather`
//! 命令」基准一致、双实例交错逐帧哈希 / 快照 / 首差异一致、无在采工人
//! 逐字节中性、采木占位按权威往返帧派生 / 注入真值 7 严格覆盖 /
//! 不同距离不同占位且稳定可复现 / 900 帧量级形状自洽、
//! `ToTree → Returning → 入账` 相位不变，以及旧实现必失败的反例元断言。

use std::collections::BTreeSet;

use w3_core::{
    AiDifficulty, Command, CommandKind, DefId, EntityId, Frame, FrozenDefinitions, GameplayCommand,
    GameplayCommandKind, LumberPhase, MatchConfig, MeleeMechanismsConstants, RtsMatch, SimFixed,
    StaticWorld,
};

/// 在采工人数量（稳定 `EntityId` 1..=5）。
const WORKERS: u64 = 5;
/// 观察帧数。
const OBSERVE_FRAMES: u64 = 12;
/// 工人 / 树木资源点的合成定义键。
const WORKER_DEF: DefId = 7;
const TREE_DEF: DefId = 8;
/// 工人与资源点相距 2 格 → `lumber_trip_frames()` 派生 2 帧/相位。
const TRIP_FRAMES: u64 = 2;
/// 相距 15 格 → 派生 15 帧/相位（不同距离的占位形状对照）。
const FAR_TRIP_FRAMES: u64 = 15;
/// 形状自洽性判据的观察帧数（EI 实跑量级，非经典真值）。
const SHAPE_FRAMES: u64 = 900;
/// 祭坛 `lumbercost = 140`：只作测试侧形状判据门槛，不冻结进权威定义。
const ALTAR_LUMBER_COST: i64 = 140;
/// 注入的每趟木材真值（合成整数，非导出真值）。
const INJECTED_PER_TRIP: i64 = 7;

fn spawn(sequence: u32, x: i64, def_id: DefId) -> Command {
    Command::new(
        Frame::new(0),
        1,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).expect("reason=bounded_spawn_x"),
            y: SimFixed::ZERO,
            hp: 100,
            speed: SimFixed::from_int(3).expect("reason=bounded_spawn_speed"),
            attack_damage: 0,
            attack_range: SimFixed::ONE,
            unit_def: def_id,
            facing: 0,
        },
    )
}

fn gather(frame: u64, sequence: u32, unit: EntityId) -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(frame),
        1,
        sequence,
        GameplayCommandKind::Gather {
            unit,
            mine: EntityId::NONE,
        },
    )
}

/// 冻结定义：注入三档 AI 难度（启用逐帧经济结算的同源门）、可选注入
/// 每趟木材真值，并登记木材资源点类别。
fn defs(lumber_base: i64) -> FrozenDefinitions {
    let mut mechanisms = MeleeMechanismsConstants::default();
    mechanisms.combat.gather_lumber_base = lumber_base;
    FrozenDefinitions::empty()
        .with_lumber_resources(BTreeSet::from([TREE_DEF]))
        .with_melee_mechanisms(mechanisms)
        .with_ai_difficulty(AiDifficulty::Insane)
}

/// 由冻结定义构造对局，配置的内容身份与定义层一致。
fn create(defs: FrozenDefinitions) -> RtsMatch {
    RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: defs.content_hash(),
        },
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        defs,
    )
}

/// frame 0 生成 `count` 个玩家 1 单位（稳定 `EntityId` 1..=count）。
fn spawn_workers(sim: &mut RtsMatch, count: u64) {
    for id in 1..=count {
        sim.submit_command(spawn(id as u32, 0, WORKER_DEF))
            .expect("reason=valid_spawn");
    }
    sim.step();
}

/// frame 1 给每个工人一次显式 `Gather`，确立 `gathered > 0` 权威判据。
fn assign_workers(sim: &mut RtsMatch, count: u64) {
    for id in 1..=count {
        let unit = EntityId::new(id).expect("reason=worker_id");
        sim.submit_gameplay_command(gather(1, id as u32, unit))
            .expect("reason=valid_gather");
    }
    sim.step();
}

fn gold(sim: &RtsMatch) -> i64 {
    sim.capture_snapshot()
        .gameplay
        .players
        .get(&1)
        .map(|economy| economy.gold)
        .unwrap_or(0)
}

fn lumber(sim: &RtsMatch) -> i64 {
    sim.capture_snapshot()
        .gameplay
        .players
        .get(&1)
        .map(|economy| economy.lumber)
        .unwrap_or(0)
}

/// 形态①判据：逐帧严格单调递增（旧实现「命令只入账一次」必然停滞）。
fn curve_grows(curve: &[i64]) -> bool {
    curve.windows(2).all(|pair| pair[0] < pair[1])
}

/// 形态①判据：一趟往返 MUST 真实入账（占位恒 0 的旧实现必然失败）。
fn lumber_credit_is_effective(credited: i64) -> bool {
    credited > 0
}

/// 正式态断言族：占位 MUST 等于由权威距离派生的 `trip_frames` 且 > 0。
fn placeholder_shape_holds(credited: i64, trip_frames: u64) -> bool {
    credited == trip_frames.max(1) as i64 && lumber_credit_is_effective(credited)
}

/// 采金持续结算：5 个在采工人逐帧增长，且与每帧显式 `Gather` 基准一致。
#[test]
fn continuous_gold_gathering_matches_explicit_command_baseline() {
    let mut continuous = create(defs(0));
    spawn_workers(&mut continuous, WORKERS);
    assign_workers(&mut continuous, WORKERS);
    let mut baseline = create(defs(0));
    spawn_workers(&mut baseline, WORKERS);
    assign_workers(&mut baseline, WORKERS);

    let mut continuous_curve = vec![gold(&continuous)];
    let mut baseline_curve = vec![gold(&baseline)];
    for step in 0..OBSERVE_FRAMES {
        let frame = 2 + step;
        // 基准：每帧给每个工人一条显式 `Gather`；持续结算：无命令。
        for id in 1..=WORKERS {
            let unit = EntityId::new(id).expect("reason=worker_id");
            baseline
                .submit_gameplay_command(gather(frame, id as u32, unit))
                .expect("reason=valid_baseline_gather");
        }
        continuous.step();
        baseline.step();
        continuous_curve.push(gold(&continuous));
        baseline_curve.push(gold(&baseline));
    }
    assert_eq!(
        continuous_curve[0], WORKERS as i64,
        "reason=one_assignment_tick"
    );
    assert!(
        curve_grows(&continuous_curve),
        "reason=gold_grows_every_integer_frame"
    );
    assert_eq!(
        continuous_curve, baseline_curve,
        "reason=continuous_equals_explicit_gather_baseline"
    );
    // 每帧 5 金（`gather_gold_base = 1` × 5 名工人），无翻倍 / 无跳帧。
    for pair in continuous_curve.windows(2) {
        assert_eq!(
            pair[1] - pair[0],
            WORKERS as i64,
            "reason=exactly_one_gather_per_worker_per_frame"
        );
    }
}

/// 双实例交错：逐帧哈希 / 快照 / `first_difference()` 与快照往返一致。
#[test]
fn continuous_gathering_double_instance_and_snapshot_agree() {
    let content = defs(0).content_hash();
    let mut a = create(defs(0));
    let mut b = create(defs(0));
    spawn_workers(&mut a, WORKERS);
    spawn_workers(&mut b, WORKERS);
    assign_workers(&mut a, WORKERS);
    assign_workers(&mut b, WORKERS);
    for step in 0..OBSERVE_FRAMES {
        // 交错推进顺序：不同调用次序 MUST NOT 改变权威状态。
        if step % 2 == 0 {
            a.step();
            b.step();
        } else {
            b.step();
            a.step();
        }
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=identical_defs_and_commands"
        );
        assert_eq!(
            a.capture_snapshot(),
            b.capture_snapshot(),
            "reason=snapshot_is_complete_state"
        );
        assert_eq!(a.first_difference(&b), None, "reason=no_state_divergence");
    }
    let snap = a.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(
        snap,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .expect("reason=snapshot_roundtrip");
    assert_eq!(gold(&a), gold(&restored), "reason=gold_survives_roundtrip");
    assert_eq!(
        a.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=hash_survives_roundtrip"
    );
    assert_eq!(
        a.first_difference(&restored),
        None,
        "reason=restore_no_divergence"
    );
}

/// 无 `gathered > 0` 工人时逐字节中性：黄金不增长，双实例哈希一致。
#[test]
fn no_gathered_worker_is_byte_neutral() {
    let mut a = create(defs(0));
    let mut b = create(defs(0));
    spawn_workers(&mut a, WORKERS);
    spawn_workers(&mut b, WORKERS);
    for _ in 0..OBSERVE_FRAMES {
        a.step();
        b.step();
        assert_eq!(gold(&a), 0, "reason=no_income_without_gathered_worker");
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=neutral_hash_identical"
        );
        assert_eq!(a.first_difference(&b), None, "reason=neutral_no_divergence");
    }
}

/// 形态①反例 + 元断言：旧实现（命令只入账一次）的常值曲线必失败。
#[test]
fn reverse_validation_continuous_gathering_counterexample() {
    let mut formal = create(defs(0));
    spawn_workers(&mut formal, WORKERS);
    assign_workers(&mut formal, WORKERS);
    let mut formal_curve = vec![gold(&formal)];
    for _ in 0..OBSERVE_FRAMES {
        formal.step();
        formal_curve.push(gold(&formal));
    }
    // 退化态：撤掉持续结算后，显式下令一次即停摆的旧行为。
    let degenerate_curve = vec![formal_curve[0]; formal_curve.len()];
    assert!(curve_grows(&formal_curve), "reason=formal_must_pass");
    assert!(
        !curve_grows(&degenerate_curve),
        "reason=degenerate_must_fail"
    );
    assert_ne!(
        formal_curve, degenerate_curve,
        "reason=degenerate_must_differ_from_formal"
    );
}

/// 一次采木往返夹具的逐帧观测（相位、携木量、已入账木材、状态哈希）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LumberFrame {
    phase: LumberPhase,
    carried: i64,
    credited: i64,
    hash: u64,
}

/// 提交 `HarvestLumber` 并逐帧记录；`tree_x` 决定工人↔树木权威
/// Q47.16 距离 → `lumber_trip_frames()`，`observe` 为推进整数帧数。
fn harvest_observe(lumber_base: i64, tree_x: i64, observe: u64) -> Vec<LumberFrame> {
    let mut sim = create(defs(lumber_base));
    sim.submit_command(spawn(1, 0, WORKER_DEF))
        .expect("reason=worker_spawn");
    sim.submit_command(spawn(2, tree_x, TREE_DEF))
        .expect("reason=tree_spawn");
    sim.step();
    let worker = EntityId::new(1).expect("reason=worker_id");
    let tree = EntityId::new(2).expect("reason=tree_id");
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        1,
        1,
        GameplayCommandKind::HarvestLumber { worker, tree },
    ))
    .expect("reason=valid_harvest");
    let mut trace = Vec::new();
    for _ in 0..observe {
        sim.step();
        let snap = sim.capture_snapshot();
        let state = snap.gameplay.lumber_harvest.workers[&worker];
        trace.push(LumberFrame {
            phase: state.phase,
            carried: state.carried_lumber,
            credited: lumber(&sim),
            hash: sim.compute_state_hash(),
        });
    }
    trace
}

/// 默认夹具：相距 `TRIP_FRAMES` 格、观察 `2 × trip_frames` 帧的一整趟往返。
fn harvest_trace(lumber_base: i64) -> Vec<LumberFrame> {
    harvest_observe(lumber_base, TRIP_FRAMES as i64, TRIP_FRAMES * 2)
}

/// 未注入真值时占位 == `lumber_trip_frames().max(1)`，往返相位序列不变。
#[test]
fn lumber_placeholder_equals_distance_derived_trip_frames() {
    let trace = harvest_trace(0);
    let placeholder = TRIP_FRAMES.max(1) as i64;
    assert_eq!(trace.len() as u64, TRIP_FRAMES * 2, "reason=trace_length");
    assert_eq!(
        (trace[0].phase, trace[0].carried, trace[0].credited),
        (LumberPhase::ToTree, 0, 0),
        "reason=to_tree_start"
    );
    let returning = trace[TRIP_FRAMES as usize - 1];
    assert_eq!(
        (returning.phase, returning.carried, returning.credited),
        (LumberPhase::Returning, placeholder, 0),
        "reason=returning_carries_derived_placeholder"
    );
    let last = trace.last().copied().unwrap();
    assert_eq!(
        (last.phase, last.carried, last.credited),
        (LumberPhase::ToTree, 0, placeholder),
        "reason=derived_placeholder_credited_per_roundtrip"
    );
    assert!(
        placeholder_shape_holds(last.credited, TRIP_FRAMES),
        "reason=formal_placeholder_family_must_pass"
    );
}

/// 注入真值 7 严格覆盖占位：相位序列不变，携木 / 入账 / 哈希按真值变化。
#[test]
fn injected_lumber_truth_strictly_overrides_placeholder() {
    let truth = harvest_trace(INJECTED_PER_TRIP);
    let placeholder = harvest_trace(0);
    assert_eq!(truth.len(), placeholder.len(), "reason=same_phase_length");
    for (index, (formal, neutral)) in truth.iter().zip(placeholder.iter()).enumerate() {
        assert_eq!(
            formal.phase, neutral.phase,
            "reason=phase_unchanged_at_{index}"
        );
        assert!(
            formal.carried == 0 || formal.carried == INJECTED_PER_TRIP,
            "reason=truth_carry_only_at_{index}"
        );
        assert!(
            neutral.carried == 0 || neutral.carried == TRIP_FRAMES as i64,
            "reason=placeholder_carry_only_at_{index}"
        );
    }
    let truth_last = truth.last().copied().unwrap();
    let neutral_last = placeholder.last().copied().unwrap();
    assert_eq!(
        truth_last.credited, INJECTED_PER_TRIP,
        "reason=seven_credited"
    );
    assert_eq!(
        neutral_last.credited, TRIP_FRAMES as i64,
        "reason=derived_placeholder_credited"
    );
    assert_ne!(
        INJECTED_PER_TRIP, TRIP_FRAMES as i64,
        "reason=truth_differs_from_placeholder"
    );
    assert_eq!(
        truth_last.phase,
        LumberPhase::ToTree,
        "reason=to_tree_after_credit"
    );
    assert_ne!(
        truth_last.hash, neutral_last.hash,
        "reason=injection_changes_authoritative_state"
    );
}

/// 占位由距离派生：不同距离不同占位，同一距离两次独立对局逐帧
/// （含状态哈希）完全一致；恒 0 / 恒 1 退化态的反例元断言。
#[test]
fn lumber_placeholder_is_distance_derived_and_reproducible() {
    let near = harvest_observe(0, TRIP_FRAMES as i64, TRIP_FRAMES * 2);
    let near_again = harvest_observe(0, TRIP_FRAMES as i64, TRIP_FRAMES * 2);
    let far = harvest_observe(0, FAR_TRIP_FRAMES as i64, FAR_TRIP_FRAMES * 2);
    assert_eq!(
        near, near_again,
        "reason=identical_distance_is_reproducible"
    );
    let near_credit = near.last().copied().unwrap().credited;
    let far_credit = far.last().copied().unwrap().credited;
    assert_eq!(
        near_credit, TRIP_FRAMES as i64,
        "reason=near_equals_trip_frames"
    );
    assert_eq!(
        far_credit, FAR_TRIP_FRAMES as i64,
        "reason=far_equals_trip_frames"
    );
    assert_ne!(
        near_credit, far_credit,
        "reason=distance_derives_placeholder"
    );
    assert_ne!(
        near.last().copied().unwrap().hash,
        far.last().copied().unwrap().hash,
        "reason=distance_changes_authoritative_state"
    );
    assert!(
        placeholder_shape_holds(near_credit, TRIP_FRAMES),
        "reason=near_formal_family_must_pass"
    );
    assert!(
        placeholder_shape_holds(far_credit, FAR_TRIP_FRAMES),
        "reason=far_formal_family_must_pass"
    );
    // 形态①反例元断言：撤掉占位（恒 0）或旧占位恒 1 时正式态断言族必失败。
    let degenerate_zero = 0;
    let degenerate_one = 1;
    assert!(
        !placeholder_shape_holds(degenerate_zero, TRIP_FRAMES),
        "reason=zero_placeholder_must_fail"
    );
    assert!(
        !placeholder_shape_holds(degenerate_zero, FAR_TRIP_FRAMES),
        "reason=zero_placeholder_must_fail_far"
    );
    assert!(
        !placeholder_shape_holds(degenerate_one, TRIP_FRAMES),
        "reason=constant_one_placeholder_must_fail"
    );
    assert!(
        !placeholder_shape_holds(degenerate_one, FAR_TRIP_FRAMES),
        "reason=constant_one_placeholder_must_fail_far"
    );
}

/// 形状自洽性判据（**不是经典真值已核**）：未注入真值时单席单个采木
/// 工人靠距离派生占位，在 900 帧量级内木材入账足以支付祭坛
/// `lumbercost = 140`；恒 1 木/趟退化态在同一往返周期下不足，构成反例。
/// 每趟采木量真值列仍 `[待核]`，按 ADR 0004 由本机导出表运行时注入覆盖。
#[test]
fn placeholder_shape_reaches_altar_lumber_cost_within_900_frames() {
    let far = harvest_observe(0, FAR_TRIP_FRAMES as i64, SHAPE_FRAMES);
    let credited = far.last().copied().unwrap().credited;
    assert!(
        credited >= ALTAR_LUMBER_COST,
        "reason=shape_is_self_consistent_not_classic_truth"
    );
    let first_sufficient = far
        .iter()
        .position(|frame| frame.credited >= ALTAR_LUMBER_COST)
        .map(|index| index as u64 + 1);
    assert!(
        first_sufficient.is_some_and(|frame| frame <= SHAPE_FRAMES),
        "reason=threshold_reached_within_shape_window"
    );
    // 每趟 `trip_frames` 木 × 趟数：精确形状值，可捕获夹具外的额外入账；
    // 每帧平均 0.5 木，与采金「每工人每帧 1 金」同量级、不超一个数量级。
    let trips = SHAPE_FRAMES / (FAR_TRIP_FRAMES * 2);
    let expected = trips as i64 * FAR_TRIP_FRAMES as i64;
    assert_eq!(credited, expected, "reason=exact_distance_derived_shape");
    assert!(
        (credited as i128) <= SHAPE_FRAMES as i128,
        "reason=same_order_as_gather_gold_base"
    );
    // 反例元断言：恒 1 木/趟的旧占位按同一往返周期在 900 帧内不足 140。
    let degenerate = trips as i64;
    assert!(
        degenerate < ALTAR_LUMBER_COST,
        "reason=constant_one_degenerate_fails"
    );
    assert!(credited > degenerate, "reason=formal_exceeds_degenerate");
}

/// 形态①反例 + 元断言：占位恒 0（撤掉占位）时入账断言必失败。
#[test]
fn reverse_validation_lumber_placeholder_counterexample() {
    let formal = harvest_trace(0).last().copied().unwrap().credited;
    let degenerate = 0;
    assert!(
        lumber_credit_is_effective(formal),
        "reason=formal_must_pass"
    );
    assert!(
        !lumber_credit_is_effective(degenerate),
        "reason=degenerate_must_fail"
    );
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}
