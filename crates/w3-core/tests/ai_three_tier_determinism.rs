//! 三档 AI 决策的集成确定性回归（子 change `ai-determinism-regression` §2.1–2.3）。
//!
//! 只读验收线：以 `FrozenDefinitions::with_ai_difficulty` 构造同源对局、
//! 提交同一份真人命令流与 `SetAi`，交错推进覆盖三档多次决策日程的 120 个
//! 整数帧，逐帧核对 FNV-1a 状态哈希 / `capture_snapshot()` / `first_difference()`，
//! 并覆盖帧提交后快照往返、决策源唯一与不入联机帧流、未注入态中性回落
//! 逐字节不变，以及 `CODEBUDDY.md §5` 形态①反例元断言（改坏验红）。
//!
//! 全部经 `create_with_definitions` / `submit_command` /
//! `submit_gameplay_command` / `step()` / `capture_snapshot()` /
//! `restore_snapshot()` / `compute_state_hash()` / `first_difference()`
//! 公共入口，不旁路写权威状态、不访问私有 API、不改生产代码。
//! v30（2027-01-01）起扩展为双 AI 目标形态，三版本号同步 29→30；
//! 新增 Scenario 4 / 5 覆盖三档 × 双目标交错、快照往返、回放一致、
//! 第二目标漏接的形态①反例，以及四族席位内容身份同源判据。
//! 业务规则 `R12.2` / `R12.4` / `R12.7`，兼顾 `R10.5` 迷雾权威分槽与
//! `R1.1` 实体分类；ADR 0002 / 0004 / 0005 口径不变。
//! 本回归只在 CPU 侧证明同源确定性，不冒充 macOS / ARM64 / 其它 rustc
//! 版本的跨平台确定性已达成，也不代签人工验收。

use w3_core::{
    AiDifficulty, AiState, Command, CommandKind, EntityId, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION,
    SimFixed, Snapshot, SnapshotError, StateHasher, StaticWorld, WorldGameplayState,
};

/// 推进帧数：覆盖 Newbie 12 / Normal 10 / Insane 4 的多次决策日程。
const ADVANCE_FRAMES: u64 = 120;
/// 快照恢复后继续推进的帧数，用于验证从 `next_decision_frame` 续跑。
const RESUME_FRAMES: u64 = 20;
/// 真人席 / AI 目标席 / 第三席。
const HUMAN: u8 = 1;
const AI_PLAYER: u8 = 2;
const THIRD: u8 = 3;
/// 三档按难度码升序。
const TIERS: [AiDifficulty; 3] = [
    AiDifficulty::Newbie,
    AiDifficulty::Normal,
    AiDifficulty::Insane,
];
/// 外部玩法命令只提交 `SetAi` 一条，故到达序号基线为 1。
const EXTERNAL_GAMEPLAY_ARRIVALS: u64 = 1;
/// v30 双目标形态提交两条 `SetAi`，故到达序号基线为 2。
const DUAL_EXTERNAL_GAMEPLAY_ARRIVALS: u64 = 2;
/// 未注入态沿用既有中性决策周期（整数帧）。
const NEUTRAL_PERIOD: u32 = 10;

fn defs(difficulty: Option<AiDifficulty>) -> FrozenDefinitions {
    match difficulty {
        Some(tier) => FrozenDefinitions::empty().with_ai_difficulty(tier),
        None => FrozenDefinitions::empty(),
    }
}

fn config(frozen: &FrozenDefinitions) -> MatchConfig {
    MatchConfig {
        seed: 0x5eed,
        logic_fps: 30,
        content_hash: frozen.content_hash(),
    }
}

fn spawn(owner: u8, sequence: u32, x: i64) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).unwrap(),
            y: SimFixed::from_int(0).unwrap(),
            hp: 100,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 10,
            attack_range: SimFixed::from_int(10).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    )
}

fn move_cmd(entity: EntityId, x: i64, y: i64, frame: u64, player: u8, seq: u32) -> Command {
    Command::new(
        Frame::new(frame),
        player,
        seq,
        CommandKind::Move {
            entity,
            x: SimFixed::from_int(x).unwrap(),
            y: SimFixed::from_int(y).unwrap(),
            group: 0,
            append: false,
        },
    )
}

/// 固定的真人命令流：三席开局 + 真人席移动 / 停止；AI 席保持空闲。
/// 第 0 帧三个 `Spawn` 按 `PlayerId` 稳定序分配稳定 `EntityId` 1/2/3。
fn human_script() -> Vec<Command> {
    let first = EntityId::new(1).unwrap();
    let third = EntityId::new(3).unwrap();
    vec![
        spawn(HUMAN, 1, 0),
        spawn(AI_PLAYER, 2, 1),
        spawn(THIRD, 3, 2),
        move_cmd(first, 5, 3, 1, HUMAN, 4),
        move_cmd(third, -4, 2, 1, THIRD, 5),
        Command::new(Frame::new(6), HUMAN, 6, CommandKind::Stop { entity: first }),
    ]
}

fn set_ai() -> GameplayCommand {
    set_ai_for(AI_PLAYER, 1)
}

/// v30：`SetAi` 的目标取外层 `player_id`，两条命令按稳定席位序进入权威集合。
fn set_ai_for(player: u8, sequence: u32) -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(0),
        player,
        sequence,
        GameplayCommandKind::SetAi { enabled: true },
    )
}

/// 单一冻结定义 + 同一真人命令流 + `SetAi` 的装配夹具。
fn make(difficulty: Option<AiDifficulty>) -> RtsMatch {
    let frozen = defs(difficulty);
    let mut sim =
        RtsMatch::create_with_definitions(config(&frozen), StaticWorld::default(), frozen);
    for command in human_script() {
        sim.submit_command(command).unwrap();
    }
    sim.submit_gameplay_command(set_ai()).unwrap();
    sim
}

/// 帧提交后快照按同源冻结内容身份恢复。
fn restore(snapshot: Snapshot, frozen: &FrozenDefinitions) -> RtsMatch {
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), frozen.content_hash())
        .expect("reason=restore_snapshot_ok")
}

fn advance(sim: &mut RtsMatch, frames: u64) {
    for _ in 0..frames {
        sim.step();
    }
}

/// 交错推进两台实例并逐帧比对哈希 / 快照 / 差异诊断，返回逐帧哈希轨迹。
fn interleave(left: &mut RtsMatch, right: &mut RtsMatch, frames: u64) -> Vec<u64> {
    let mut hashes = Vec::new();
    for frame in 0..frames {
        if frame % 2 == 0 {
            left.step();
            right.step();
        } else {
            right.step();
            left.step();
        }
        assert_eq!(
            left.compute_state_hash(),
            right.compute_state_hash(),
            "reason=interleaved_state_hash frame={frame} diff={:?}",
            left.first_difference(right)
        );
        assert_eq!(
            left.first_difference(right),
            None,
            "reason=no_first_difference frame={frame}"
        );
        assert_eq!(
            left.capture_snapshot(),
            right.capture_snapshot(),
            "reason=interleaved_snapshot frame={frame}"
        );
        hashes.push(left.compute_state_hash());
    }
    hashes
}

/// 联机帧流判据：外部命令队列排空、玩法命令队列排空、到达序号不被 AI 决策改写。
fn stream_is_clean(snapshot: &Snapshot) -> bool {
    snapshot.pending_commands.is_empty()
        && snapshot.gameplay.commands.pending().is_empty()
        && snapshot.gameplay.commands.next_arrival() == EXTERNAL_GAMEPLAY_ARRIVALS
}

/// 注入身份判据：未注入与三档共四个内容身份 MUST 两两不同。
fn identity_is_injection_sensitive(hashes: &[u64; 4]) -> bool {
    let mut sorted = *hashes;
    sorted.sort();
    sorted.windows(2).all(|w| w[0] < w[1])
}

/// 三档周期形状 MUST 严格递减（Newbie 12 > Normal 10 > Insane 4）。
fn period_shape_is_stable(periods: &[u32; 3]) -> bool {
    periods[0] > periods[1] && periods[1] > periods[2] && periods[2] > 0
}

/// 日程轨迹 MUST 非降，且下一决策帧与当前帧的间隔不超过该档整数周期。
fn schedule_is_stable(trace: &[(u64, u64)], period: u32) -> bool {
    trace.windows(2).all(|w| w[0].1 <= w[1].1)
        && trace
            .iter()
            .all(|&(frame, next)| next >= frame && next - frame <= u64::from(period))
}

/// 未注入态判据：身份中性、10 帧中性周期、日程按周期对齐。
fn neutral_is_unchanged(
    getter: Option<AiDifficulty>,
    defs_hash: u64,
    neutral_hash: u64,
    ai: &AiState,
) -> bool {
    getter.is_none()
        && defs_hash == neutral_hash
        && ai.decision_period == NEUTRAL_PERIOD
        && ai.next_decision_frame % u64::from(NEUTRAL_PERIOD) == 0
}

/// 正式权威玩法运行态的 FNV-1a 编码（公开哈希入口）。
fn gameplay_hash(state: &WorldGameplayState) -> u64 {
    let mut hasher = StateHasher::new();
    state.hash(&mut hasher);
    hasher.finish()
}

/// 记录 `(当前整数帧, 下一决策帧)` 轨迹，用于稳定序判据。
fn schedule_trace(sim: &mut RtsMatch, frames: u64) -> Vec<(u64, u64)> {
    let mut trace = Vec::new();
    for _ in 0..frames {
        let snapshot = sim.capture_snapshot();
        trace.push((snapshot.tick, snapshot.gameplay.ai.next_decision_frame));
        sim.step();
    }
    trace
}

/// 稳定诊断名集合：三档 / 注入未注入态差异 MUST 由既有独立诊断名定位。
const TIER_DIAGNOSES: &[&str] = &[
    "content_hash",
    "rng",
    "entities",
    "units",
    "ai_next_decision_frame",
    "ai_decision_period",
    "ai_pending_tasks",
];

/// Scenario 1：三档双实例逐帧哈希 / 快照一致，快照往返逐字节一致，
/// 三档最终状态哈希互异且同档重复运行逐字节一致。
#[test]
fn three_tiers_two_endpoints_match_frame_hashes_and_snapshots() {
    let mut endpoints: Vec<RtsMatch> = Vec::new();
    let mut final_hashes = Vec::new();
    let mut periods = [0u32; 3];

    for (index, tier) in TIERS.iter().enumerate() {
        let frozen = defs(Some(*tier));
        let mut left = make(Some(*tier));
        let mut right = make(Some(*tier));
        assert_eq!(
            frozen.ai_difficulty(),
            Some(*tier),
            "reason=frozen_input_is_injected"
        );
        assert_eq!(
            left.capture_snapshot().defs_hash,
            frozen.content_hash(),
            "reason=defs_hash_header_is_injection_sensitive"
        );
        let hashes = interleave(&mut left, &mut right, ADVANCE_FRAMES);
        assert!(
            hashes.windows(2).any(|w| w[0] != w[1]),
            "reason=simulation_really_advanced"
        );

        let snapshot = left.capture_snapshot();
        assert_eq!(snapshot.version, SNAPSHOT_VERSION, "reason=no_version_bump");
        assert_eq!(snapshot.sim_version, SIM_VERSION, "reason=sim_version");
        assert_eq!(SNAPSHOT_VERSION, 32, "reason=snapshot_version_stays_29");
        assert_eq!(SIM_VERSION, 32, "reason=sim_version_stays_29");
        assert_eq!(
            snapshot.defs_hash,
            frozen.content_hash(),
            "reason=defs_hash"
        );
        assert_eq!(
            snapshot.content_hash,
            frozen.content_hash(),
            "reason=content_hash"
        );
        assert_eq!(
            snapshot.defs.ai_difficulty(),
            Some(*tier),
            "reason=snapshot_carries_frozen_input"
        );
        assert_eq!(snapshot.tick, ADVANCE_FRAMES, "reason=integer_frame_clock");

        // 帧提交后完整状态经 v30 快照 → 恢复逐字节一致。
        let mut restored = restore(snapshot.clone(), &frozen);
        assert_eq!(
            left.compute_state_hash(),
            restored.compute_state_hash(),
            "reason=roundtrip_hash"
        );
        assert_eq!(
            left.first_difference(&restored),
            None,
            "reason=roundtrip_no_difference"
        );
        assert_eq!(
            restored.capture_snapshot(),
            snapshot,
            "reason=roundtrip_snapshot_byte_identical"
        );
        let continue_hashes = interleave(&mut restored, &mut left, RESUME_FRAMES);
        assert_eq!(continue_hashes.len(), RESUME_FRAMES as usize);
        // 恢复后从 `next_decision_frame` 继续，不重复决策：与全量重放同源。
        let mut replay = make(Some(*tier));
        advance(&mut replay, ADVANCE_FRAMES + RESUME_FRAMES);
        assert_eq!(
            replay.capture_snapshot(),
            left.capture_snapshot(),
            "reason=replay_and_resume_agree"
        );
        assert_eq!(
            replay.first_difference(&left),
            None,
            "reason=replay_no_first_difference"
        );

        // 同档重复运行（不与双实例交错）逐字节一致。
        let mut repeat = make(Some(*tier));
        advance(&mut repeat, ADVANCE_FRAMES);
        assert_eq!(
            repeat.compute_state_hash(),
            hashes[hashes.len() - 1],
            "reason=same_tier_repeat_is_byte_identical"
        );
        assert_eq!(
            repeat.capture_snapshot(),
            right.capture_snapshot(),
            "reason=same_tier_repeat_snapshot"
        );

        periods[index] = snapshot.gameplay.ai.decision_period;
        final_hashes.push(replay.compute_state_hash());
        endpoints.push(replay);
    }

    assert!(period_shape_is_stable(&periods), "reason=tier_period_shape");
    let mut distinct = final_hashes.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), 3, "reason=three_tiers_must_diverge");
    for (a, b) in [(0usize, 1usize), (1, 2), (0, 2)] {
        let diagnosis = endpoints[a].first_difference(&endpoints[b]);
        assert!(
            diagnosis.is_some_and(|name| TIER_DIAGNOSES.contains(&name)),
            "reason=independent_diagnosis_names_pair=({a},{b}) diagnosis={diagnosis:?}"
        );
        assert_ne!(
            endpoints[a].capture_snapshot().defs,
            endpoints[b].capture_snapshot().defs,
            "reason=frozen_input_differs_between_tiers"
        );
    }
}

/// Scenario 2：决策源唯一、不入联机帧流，快照恢复后从日程继续，
/// 且不一致定义经 `SnapshotError::ContentMismatch` 显式拒绝。
#[test]
fn decision_source_is_unique_and_stays_out_of_frame_stream() {
    let neutral = make(None);
    let neutral_initial = neutral.capture_snapshot();
    for tier in TIERS {
        let frozen = defs(Some(tier));
        let mut left = make(Some(tier));
        let mut right = make(Some(tier));
        let initial = left.capture_snapshot();
        // 联机帧流在帧 0 与未注入基线逐字节一致：AI 决策不进 `CommandBatch`。
        assert_eq!(
            initial.pending_commands, neutral_initial.pending_commands,
            "reason=external_command_stream_is_identical"
        );
        assert_eq!(
            initial.gameplay.commands.pending(),
            neutral_initial.gameplay.commands.pending(),
            "reason=gameplay_command_stream_is_identical"
        );
        assert_eq!(
            initial.gameplay.commands.next_arrival(),
            neutral_initial.gameplay.commands.next_arrival(),
            "reason=arrival_counter_is_identical"
        );

        interleave(&mut left, &mut right, ADVANCE_FRAMES);
        let snapshot = left.capture_snapshot();
        let twin = right.capture_snapshot();
        assert!(stream_is_clean(&snapshot), "reason=fixed_stream_is_clean");
        assert!(stream_is_clean(&twin), "reason=fixed_twin_stream_is_clean");
        assert_eq!(
            snapshot.gameplay.ai.pending_tasks, twin.gameplay.ai.pending_tasks,
            "reason=ai_pending_tasks_match"
        );
        assert_eq!(snapshot.defs_hash, twin.defs_hash, "reason=defs_hash_match");
        assert_eq!(
            snapshot.content_hash, twin.content_hash,
            "reason=content_hash_match"
        );
        assert_eq!(
            snapshot.fog_of_war, twin.fog_of_war,
            "reason=fog_slots_are_authoritative_and_match"
        );
        assert_eq!(
            snapshot.gameplay.ai.first_difference(&twin.gameplay.ai),
            None,
            "reason=no_ai_state_difference"
        );
        assert_eq!(
            snapshot.gameplay.commands.next_arrival(),
            EXTERNAL_GAMEPLAY_ARRIVALS,
            "reason=no_internal_command_was_submitted"
        );

        // 定义内容身份不一致 MUST 显式拒绝，不静默接受半初始化对局。
        assert_eq!(
            RtsMatch::restore_snapshot(
                snapshot.clone(),
                StaticWorld::default(),
                defs(None).content_hash()
            )
            .err(),
            Some(SnapshotError::ContentMismatch),
            "reason=mismatched_definition_explicitly_rejected"
        );
        let mut restored = restore(snapshot.clone(), &frozen);
        let due = snapshot.gameplay.ai.next_decision_frame;
        assert!(
            due >= snapshot.tick,
            "reason=decision_schedule_is_future_bound"
        );
        assert_eq!(
            restored.capture_snapshot().gameplay.ai.next_decision_frame,
            due,
            "reason=restored_schedule_is_not_rewound"
        );
        let resumed = interleave(&mut restored, &mut left, RESUME_FRAMES);
        assert_eq!(resumed.len(), RESUME_FRAMES as usize);
        assert_eq!(
            restored.capture_snapshot().gameplay.ai.pending_tasks,
            left.capture_snapshot().gameplay.ai.pending_tasks,
            "reason=no_duplicate_decisions_after_restore"
        );
        let mut replay = make(Some(tier));
        advance(&mut replay, ADVANCE_FRAMES + RESUME_FRAMES);
        assert_eq!(
            replay.compute_state_hash(),
            left.compute_state_hash(),
            "reason=replay_hash_matches_original"
        );
    }
}

/// Scenario 2 分支：未注入中性回落与不含 builder 的对照实例逐字节不变，
/// 中性 `Gather` 仍在结算，三版本号不 bump。
#[test]
fn neutral_fallback_is_byte_identical_without_builder() {
    let frozen = defs(None);
    let control_defs = FrozenDefinitions::default();
    assert_eq!(frozen.ai_difficulty(), None, "reason=neutral_getter");
    assert_eq!(
        frozen.content_hash(),
        control_defs.content_hash(),
        "reason=default_is_neutral"
    );
    assert_eq!(frozen, control_defs, "reason=neutral_definitions_equal");

    let mut neutral = make(None);
    let mut control = RtsMatch::create_with_definitions(
        config(&control_defs),
        StaticWorld::default(),
        control_defs.clone(),
    );
    for command in human_script() {
        control.submit_command(command).unwrap();
    }
    control.submit_gameplay_command(set_ai()).unwrap();
    assert_eq!(
        neutral.capture_snapshot(),
        control.capture_snapshot(),
        "reason=no_builder_control_initial_snapshot"
    );

    interleave(&mut neutral, &mut control, ADVANCE_FRAMES);
    let snapshot = neutral.capture_snapshot();
    let baseline = control.capture_snapshot();
    assert_eq!(
        snapshot, baseline,
        "reason=no_builder_control_is_byte_identical"
    );
    assert_eq!(
        neutral.compute_state_hash(),
        control.compute_state_hash(),
        "reason=neutral_golden_hash_is_unchanged"
    );
    assert_eq!(
        snapshot.defs_hash,
        control_defs.content_hash(),
        "reason=neutral_defs_hash"
    );
    assert_eq!(
        snapshot.content_hash,
        control_defs.content_hash(),
        "reason=neutral_content_hash"
    );
    assert!(
        neutral_is_unchanged(
            frozen.ai_difficulty(),
            snapshot.defs_hash,
            control_defs.content_hash(),
            &snapshot.gameplay.ai,
        ),
        "reason=legacy_period_and_schedule_must_hold"
    );
    assert_eq!(
        snapshot.gameplay.ai, baseline.gameplay.ai,
        "reason=legacy_ai_state_matches_control"
    );
    assert!(
        snapshot.gameplay.ai.pending_tasks.is_empty(),
        "reason=no_script_decision_items"
    );
    assert!(
        snapshot
            .positions
            .iter()
            .any(|record| record.owner == AI_PLAYER && record.gameplay.gathered > 0),
        "reason=neutral_gather_still_settles"
    );
    assert!(stream_is_clean(&snapshot), "reason=neutral_stream_is_clean");
    assert_eq!(
        snapshot.version, SNAPSHOT_VERSION,
        "reason=snapshot_version"
    );
    assert_eq!(snapshot.sim_version, SIM_VERSION, "reason=sim_version");
    assert_eq!(SNAPSHOT_VERSION, 32, "reason=no_snapshot_version_bump");
}

/// Scenario 3（形态①之一）：决策进帧流 / 三档定义混用 / 注入未进身份哈希 /
/// 未注入态被改写四类缺陷态必判红，修复态必判绿，反例集合非空。
#[test]
fn reverse_validation_frame_stream_and_identity_counterexamples() {
    let mut counterexamples: Vec<(&'static str, bool, bool)> = Vec::new();

    // 缺陷态①：把一条外部 `Gather` 当作 AI 决策写回玩法命令队列。
    let mut dirty = make(Some(AiDifficulty::Insane));
    advance(&mut dirty, ADVANCE_FRAMES);
    dirty
        .submit_gameplay_command(GameplayCommand::new(
            Frame::new(ADVANCE_FRAMES + 1),
            AI_PLAYER,
            9,
            GameplayCommandKind::Gather {
                unit: EntityId::new(2).unwrap(),
                mine: EntityId::NONE,
            },
        ))
        .unwrap();
    let dirty_snapshot = dirty.capture_snapshot();
    counterexamples.push((
        "decision_written_to_frame_stream",
        dirty_snapshot.gameplay.commands.pending().len() == 1
            && dirty_snapshot.gameplay.commands.next_arrival() == EXTERNAL_GAMEPLAY_ARRIVALS + 1,
        stream_is_clean(&dirty_snapshot),
    ));
    let mut fixed = make(Some(AiDifficulty::Insane));
    advance(&mut fixed, ADVANCE_FRAMES);
    assert!(
        stream_is_clean(&fixed.capture_snapshot()),
        "reason=fixed_stream_must_pass"
    );

    // 缺陷态②：三档定义混用（等价于引入第二套决策源），双实例必分叉。
    let mut mixed_left = make(Some(AiDifficulty::Newbie));
    let mut mixed_right = make(Some(AiDifficulty::Normal));
    let mixed_agree = mixed_left.compute_state_hash() == mixed_right.compute_state_hash()
        && mixed_left.first_difference(&mixed_right).is_none();
    mixed_left.step();
    mixed_right.step();
    let mixed_agree = mixed_agree
        && mixed_left.compute_state_hash() == mixed_right.compute_state_hash()
        && mixed_left.first_difference(&mixed_right).is_none();
    counterexamples.push((
        "mixed_tier_definitions",
        defs(Some(AiDifficulty::Newbie)).content_hash()
            != defs(Some(AiDifficulty::Normal)).content_hash(),
        mixed_agree,
    ));
    let mut twin_a = make(Some(AiDifficulty::Insane));
    let mut twin_b = make(Some(AiDifficulty::Insane));
    assert!(
        interleave(&mut twin_a, &mut twin_b, 4).len() == 4,
        "reason=fixed_twins_must_pass"
    );

    // 缺陷态③：注入未进 `defs_hash` / `content_hash`（四档同一身份）。
    let neutral_hash = defs(None).content_hash();
    let defective_hashes = [neutral_hash; 4];
    let mut fixed_hashes = [neutral_hash; 4];
    for (index, tier) in TIERS.iter().enumerate() {
        fixed_hashes[index + 1] = defs(Some(*tier)).content_hash();
    }
    counterexamples.push((
        "injection_not_hashed",
        defective_hashes == [neutral_hash; 4]
            && defs(None)
                .with_ai_difficulty(AiDifficulty::Insane)
                .content_hash()
                != neutral_hash,
        identity_is_injection_sensitive(&defective_hashes),
    ));
    assert!(
        identity_is_injection_sensitive(&fixed_hashes),
        "reason=fixed_identity_must_pass"
    );
    assert_eq!(
        fixed.capture_snapshot().defs_hash,
        defs(Some(AiDifficulty::Insane)).content_hash(),
        "reason=fixed_defs_hash_must_be_injection_sensitive"
    );

    // 缺陷态④：未注入态被按 Insane 档改写（身份 / 难度 / 日程全变）。
    let neutral = defs(None);
    let rewritten = neutral.clone().with_ai_difficulty(AiDifficulty::Insane);
    let mut plain = make(None);
    advance(&mut plain, 1);
    let plain_snapshot = plain.capture_snapshot();
    counterexamples.push((
        "neutral_rewritten",
        rewritten.content_hash() != neutral.content_hash()
            && rewritten.ai_difficulty() == Some(AiDifficulty::Insane),
        neutral_is_unchanged(
            rewritten.ai_difficulty(),
            rewritten.content_hash(),
            neutral_hash,
            &plain_snapshot.gameplay.ai,
        ),
    ));
    assert!(
        neutral_is_unchanged(
            neutral.ai_difficulty(),
            plain_snapshot.defs_hash,
            neutral_hash,
            &plain_snapshot.gameplay.ai,
        ),
        "reason=fixed_neutral_must_pass"
    );

    assert!(
        !counterexamples.is_empty(),
        "reason=counterexample_set_non_empty"
    );
    assert_eq!(
        counterexamples.len(),
        4,
        "reason=counterexample_set_complete"
    );
    for (name, nontrivial, passes) in &counterexamples {
        assert!(*nontrivial, "reason=defect_must_be_non_trivial name={name}");
        assert!(!*passes, "reason=defect_must_be_red name={name}");
    }
}

/// Scenario 3（形态①之二）：快照漏字段（AI 日程 / 迷雾分槽）与日程不稳定序
/// 两类缺陷态必由哈希与独立诊断名验红，修复态必判绿。
#[test]
fn reverse_validation_snapshot_and_schedule_counterexamples() {
    let frozen = defs(Some(AiDifficulty::Insane));
    let mut formal = make(Some(AiDifficulty::Insane));
    let mut counterexamples: Vec<(&'static str, bool, bool)> = Vec::new();
    let trace = schedule_trace(&mut formal, ADVANCE_FRAMES);
    let snapshot = formal.capture_snapshot();
    let period = snapshot.gameplay.ai.decision_period;
    let twin = restore(snapshot.clone(), &frozen);

    // 缺陷态①：AI 决策项字段在快照 / 哈希 / 诊断链上被漏接或改写。
    // 注入一个伪造键构造字段差异：若四处同步缺任一处，本判据即验红。
    let mut missing_ai = snapshot.clone();
    missing_ai.gameplay.ai.pending_tasks.insert(0x4000_0000, 1);
    let degenerate_ai = restore(missing_ai.clone(), &frozen);
    counterexamples.push((
        "snapshot_ai_field_omission",
        missing_ai != snapshot
            && gameplay_hash(&missing_ai.gameplay) != gameplay_hash(&snapshot.gameplay),
        formal.first_difference(&degenerate_ai).is_none(),
    ));
    assert_ne!(
        formal.compute_state_hash(),
        degenerate_ai.compute_state_hash(),
        "reason=ai_omission_must_change_authoritative_hash"
    );
    assert_eq!(
        formal.first_difference(&degenerate_ai),
        Some("ai_pending_tasks"),
        "reason=independent_diagnosis_for_ai_field"
    );

    // 缺陷态②：快照漏写迷雾按玩家视角分槽（R10.5 四处同步）。
    let mut missing_fog = snapshot.clone();
    missing_fog.fog_of_war.slots.remove(&AI_PLAYER);
    assert!(
        snapshot.fog_of_war.slots.contains_key(&AI_PLAYER),
        "reason=fog_slot_really_present"
    );
    let degenerate_fog = restore(missing_fog.clone(), &frozen);
    counterexamples.push((
        "snapshot_fog_slot_omission",
        missing_fog != snapshot && missing_fog.fog_of_war != snapshot.fog_of_war,
        formal.first_difference(&degenerate_fog).is_none(),
    ));
    assert_eq!(
        formal.first_difference(&degenerate_fog),
        Some("fog_of_war_slots"),
        "reason=independent_diagnosis_for_fog_slot"
    );

    // 缺陷态③：日程不稳定序（反转逐帧轨迹）。
    let mut reversed = trace.clone();
    reversed.reverse();
    counterexamples.push((
        "unstable_decision_schedule",
        reversed != trace && trace.windows(2).any(|w| w[0].1 != w[1].1),
        schedule_is_stable(&reversed, period),
    ));

    assert!(
        schedule_is_stable(&trace, period),
        "reason=fixed_schedule_must_pass"
    );
    assert_eq!(
        formal.first_difference(&twin),
        None,
        "reason=fixed_snapshot_must_pass"
    );
    assert_eq!(
        formal.compute_state_hash(),
        twin.compute_state_hash(),
        "reason=fixed_hash_must_pass"
    );
    assert!(
        !counterexamples.is_empty(),
        "reason=counterexample_set_non_empty"
    );
    assert_eq!(
        counterexamples.len(),
        3,
        "reason=counterexample_set_complete"
    );
    for (name, nontrivial, passes) in &counterexamples {
        assert!(*nontrivial, "reason=defect_must_be_non_trivial name={name}");
        assert!(!*passes, "reason=defect_must_be_red name={name}");
    }
}

/// v30 双目标夹具：同一冻结定义 + 同一真人命令流 + 两条 `SetAi`（1、2）。
///
/// 逆序提交（先 2 后 1）证明「提交时冻结到达序号、执行时按
/// `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序」，两条命令
/// 各自插入有序集合、不互相覆盖；不旁路写权威状态（ADR 0002 §3）。
fn make_dual(difficulty: Option<AiDifficulty>) -> RtsMatch {
    let frozen = defs(difficulty);
    let mut sim =
        RtsMatch::create_with_definitions(config(&frozen), StaticWorld::default(), frozen);
    for command in human_script() {
        sim.submit_command(command).unwrap();
    }
    sim.submit_gameplay_command(set_ai_for(AI_PLAYER, 1))
        .unwrap();
    sim.submit_gameplay_command(set_ai_for(HUMAN, 2)).unwrap();
    sim
}

/// 双目标形态的帧流判据：两条外部 `SetAi` 排空、到达序号不被 AI 改写。
fn dual_stream_is_clean(snapshot: &Snapshot) -> bool {
    snapshot.pending_commands.is_empty()
        && snapshot.gameplay.commands.pending().is_empty()
        && snapshot.gameplay.commands.next_arrival() == DUAL_EXTERNAL_GAMEPLAY_ARRIVALS
}

/// 双目标权威集合判据：恰好两个席位、稳定序且不含第三席。
fn dual_targets_are_exact(ai: &AiState) -> bool {
    ai.targets.len() == 2
        && ai.targets.contains(&HUMAN)
        && ai.targets.contains(&AI_PLAYER)
        && !ai.targets.contains(&THIRD)
}

/// Scenario 4（v30）：三档难度 × 双 AI 目标，双实例交错逐帧哈希 / 快照 /
/// `first_difference()` 一致，快照往返、恢复续跑与全量重放一致。
#[test]
fn dual_ai_targets_three_tiers_interleaved_and_roundtrip() {
    for tier in TIERS {
        let frozen = defs(Some(tier));
        let mut left = make_dual(Some(tier));
        let mut right = make_dual(Some(tier));
        let initial = left.capture_snapshot();
        assert_eq!(
            initial.gameplay.commands.pending().len(),
            2,
            "reason=two_set_ai_pending tier={tier:?}"
        );
        assert_eq!(
            initial.gameplay.commands.next_arrival(),
            DUAL_EXTERNAL_GAMEPLAY_ARRIVALS,
            "reason=arrival_is_frozen_at_submit"
        );
        assert_eq!(
            initial,
            right.capture_snapshot(),
            "reason=both_endpoints_start_identical"
        );
        let hashes = interleave(&mut left, &mut right, ADVANCE_FRAMES);
        assert!(
            hashes.windows(2).any(|w| w[0] != w[1]),
            "reason=dual_simulation_really_advanced"
        );
        let snapshot = left.capture_snapshot();
        assert_eq!(snapshot.version, SNAPSHOT_VERSION, "reason=v30_snapshot");
        assert_eq!(snapshot.sim_version, SIM_VERSION, "reason=v30_sim_version");
        assert!(
            dual_targets_are_exact(&snapshot.gameplay.ai),
            "reason=two_authoritative_targets tier={tier:?}"
        );
        assert!(
            dual_stream_is_clean(&snapshot),
            "reason=dual_stream_is_clean"
        );
        assert!(
            dual_stream_is_clean(&right.capture_snapshot()),
            "reason=dual_twin_stream_is_clean"
        );
        let mut restored = restore(snapshot.clone(), &frozen);
        assert_eq!(
            left.first_difference(&restored),
            None,
            "reason=dual_roundtrip_no_difference"
        );
        assert_eq!(
            restored.capture_snapshot(),
            snapshot,
            "reason=dual_roundtrip_snapshot_byte_identical"
        );
        assert!(
            dual_targets_are_exact(&restored.capture_snapshot().gameplay.ai),
            "reason=dual_targets_survive_restore"
        );
        let resumed = interleave(&mut restored, &mut left, RESUME_FRAMES);
        assert_eq!(resumed.len(), RESUME_FRAMES as usize);
        let mut replay = make_dual(Some(tier));
        advance(&mut replay, ADVANCE_FRAMES + RESUME_FRAMES);
        assert_eq!(
            replay.capture_snapshot(),
            left.capture_snapshot(),
            "reason=dual_replay_and_resume_agree"
        );
        assert_eq!(
            replay.first_difference(&left),
            None,
            "reason=dual_replay_no_first_difference"
        );
    }
}

/// Scenario 5（形态①）：第二个目标漏接哈希 / 快照 / 恢复 / 诊断的
/// 缺陷等价态必判红，修复态必判绿，反例集合非空。
#[test]
fn dual_ai_targets_reverse_validation_counterexamples() {
    let frozen = defs(Some(AiDifficulty::Insane));
    let mut formal = make_dual(Some(AiDifficulty::Insane));
    let mut single = make(Some(AiDifficulty::Insane));
    let mut counterexamples: Vec<(&'static str, bool, bool)> = Vec::new();
    advance(&mut formal, 3);
    advance(&mut single, 3);
    let formal_ai = formal.capture_snapshot().gameplay.ai.clone();
    let single_ai = single.capture_snapshot().gameplay.ai.clone();
    assert!(dual_targets_are_exact(&formal_ai));
    assert!(single_ai.targets.len() == 1 && !single_ai.targets.contains(&HUMAN));

    // 缺陷态①：第二个目标不进权威集合（等价于 `set_ai` 覆盖式写入）。
    // 正式哈希与 `first_difference()` MUST 区分，退化判据（只看首项）必失败。
    let first_only = formal_ai.ai_target();
    counterexamples.push((
        "second_target_dropped_from_authority",
        formal_ai.targets.len() == 2 && single_ai.targets.len() == 1,
        formal_ai.ai_target() == first_only && formal_ai.targets == single_ai.targets,
    ));
    assert_eq!(
        formal_ai.first_difference(&single_ai),
        Some("ai_targets"),
        "reason=independent_diagnosis_for_second_target"
    );
    assert_ne!(
        gameplay_hash(&formal.capture_snapshot().gameplay),
        gameplay_hash(&single.capture_snapshot().gameplay),
        "reason=second_target_changes_authoritative_hash"
    );

    // 缺陷态②：快照漏写第二个目标；恢复后两实例 MUST 分叉。
    let mut snapshot = formal.capture_snapshot();
    snapshot.gameplay.ai.targets.remove(&HUMAN);
    let degenerate = restore(snapshot, &frozen);
    counterexamples.push((
        "snapshot_omits_second_target",
        !dual_targets_are_exact(&degenerate.capture_snapshot().gameplay.ai),
        formal.first_difference(&degenerate).is_none(),
    ));
    assert_eq!(
        formal.first_difference(&degenerate),
        Some("ai_targets"),
        "reason=diagnosis_names_omitted_second_target"
    );

    // 修复态：双目标双实例逐帧同源、且未注入中性回落两席均被驱动。
    let mut twin_a = make_dual(Some(AiDifficulty::Insane));
    let mut twin_b = make_dual(Some(AiDifficulty::Insane));
    assert_eq!(interleave(&mut twin_a, &mut twin_b, 24).len(), 24);
    let mut neutral_a = make_dual(None);
    let mut neutral_b = make_dual(None);
    interleave(&mut neutral_a, &mut neutral_b, ADVANCE_FRAMES);
    let rows: Vec<(u8, i64)> = neutral_a
        .capture_snapshot()
        .positions
        .iter()
        .map(|record| (record.owner, record.gameplay.gathered))
        .collect();
    // 真人席 1 的命令仍有效（AI MUST NOT 覆盖），AI 席 2 被重算，
    // 非目标席 3 不被全局扫描；两席均被决策链遍历由
    // `ai_multi_target_pass` 与 `ai_multi_target_reverse_validation` 回归证明。
    assert!(
        rows.iter()
            .any(|&(owner, amount)| owner == AI_PLAYER && amount > 0),
        "reason=ai_target_recomputed rows={rows:?}"
    );
    assert!(
        rows.iter()
            .all(|&(owner, amount)| (owner != HUMAN && owner != THIRD) || amount == 0),
        "reason=player_command_preserved_and_no_global_scan rows={rows:?}"
    );
    assert!(
        !counterexamples.is_empty(),
        "reason=counterexample_non_empty"
    );
    assert_eq!(counterexamples.len(), 2, "reason=counterexample_complete");
    for (name, nontrivial, passes) in &counterexamples {
        assert!(*nontrivial, "reason=defect_must_be_non_trivial name={name}");
        assert!(!*passes, "reason=defect_must_be_red name={name}");
    }
}

/// 子 change 8 边界：随机种族派生归 `w3-client` 的席位会话层，本 crate
/// 只做「四族稳定映射 + 内容身份同源」的纯函数判据（无墙钟 / 无随机流）。
#[test]
fn four_race_slots_identity_is_frozen_and_wallclock_free() {
    use w3_core::FactionSlot;
    use w3_core::ai_race_profiles::{RACE_PROFILES, race_profile};

    assert_eq!(FactionSlot::ALL.len(), 4, "reason=four_faction_slots");
    let codes: Vec<u8> = FactionSlot::ALL.iter().map(|slot| slot.code()).collect();
    assert_eq!(codes, vec![1, 2, 3, 4], "reason=stable_slot_codes");
    assert_eq!(RACE_PROFILES.len(), 4, "reason=four_race_profiles");
    for (index, slot) in FactionSlot::ALL.iter().enumerate() {
        let profile = race_profile(slot.code()).expect("reason=profile_must_exist");
        assert_eq!(profile.race_code as usize, index + 1);
        assert_eq!(race_profile(profile.race_code), Some(profile));
    }
    // 内容身份由冻结定义派生，与构造次数 / 顺序无关，不按墙钟变化。
    for tier in [None, Some(AiDifficulty::Insane)] {
        let first = defs(tier);
        let second = defs(tier);
        assert_eq!(
            first.content_hash(),
            second.content_hash(),
            "reason=same_identity"
        );
        assert_eq!(first, second, "reason=frozen_definitions_equal");
        assert_eq!(
            config(&first).content_hash,
            config(&second).content_hash,
            "reason=both_endpoints_use_same_content_identity"
        );
    }
}
