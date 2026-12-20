//! M7 形态①反向验证（tasks 5.2）：内容身份敏感性与 `first_difference()` 回归。
//!
//! 本文件只做**测试内反例 / 元断言**，不动任何正式实现：五类缺陷态分别以
//! 测试内构造的退化路径注入同一装配与推进接缝，断言「逐帧哈希 / 快照字节
//! 相同且 `first_difference()` 为 `None`」这一内容身份判据在缺陷态必失败、
//! 正式态必通过，并以元断言证明判据非恒真、正式态与缺陷态轨迹可分辨
//! （`CODEBUDDY.md §5` / ADR 0002 §5 / 设计 D1–D3）。
//!
//! 覆盖的缺陷态：
//! - ① 观看倍率接入联机 `FrameAccumulator` / `step()` 推进（R12.3）；
//! - ② 多视角 / 观战席位 / 命令卡真值漏进权威状态或哈希 / 快照（R12.5 / R13.6）；
//! - ③ 追帧游标与回放加载互相注入帧流（R12.4 / R12.5）；
//! - ④ 帧批改成携带游戏状态、成为第二状态所有者（R12.2 / ADR 0005）；
//! - ⑤ R1.4 分层可移动性过滤改成不过滤（R1.4 / R13.6）。
//!
//! 全部为合成原创整数 fixture：无录像样本 / 导出表 / 资产入库、无文件 IO、
//! 不读墙钟、不用 `f64` 作权威输入、不依赖 `HashMap` 迭代顺序、不开 GPU
//! 窗口。键位真值以合成原创字节表表达，MUST NOT 冒充原版键位表；`[待核]`
//! 项不冻结进编译期常量 / 权威定义（ADR 0001 路径 A / ADR 0004 / 设计 D3）。

use std::collections::{BTreeMap, BTreeSet};

use w3_app::{Replay, ReplayError, apply_replay};
use w3_client::{
    FrameAccumulator, MovabilityMap, PlaybackSpeed, SpectatorRegistry, TICKS_PER_LOGIC_FRAME,
    ViewSeat, ViewingSession, filter_movable,
};
use w3_core::{
    Command, CommandKind, EntityId, Frame, FrozenDefinitions, MatchConfig, RtsMatch,
    SNAPSHOT_VERSION, SimFixed, Snapshot, StaticWorld,
};
use w3_net::payload::{decode_commands, encode_commands};
use w3_net::{
    DEFAULT_INPUT_TIMEOUT_FRAMES, FrameCommands, FrameScheduler, FrameStep, apply_frame,
    first_difference_field,
};

/// 冻结种子与内容身份（合成原创常量，不来自任何本机导出数据）。
const SEED: u64 = 0x5eed_c0de_1234_5678;
const CONTENT_HASH: u64 = 0x0fed_cba9_8765_4321;
/// 每个 fixture 的逻辑帧数。
const FRAMES: u64 = 6;
/// FNV-1a 64 位偏移基与素数（只用于合成真值身份，不进权威状态）。
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// 逐帧检查点：帧号 / 状态哈希 / 快照（`Snapshot: PartialEq + Eq + Debug`）。
type Trace = Vec<(u64, u64, Snapshot)>;

// ---------------------------------------------------------------------------
// 一、公用夹具与内容身份判据
// ---------------------------------------------------------------------------

/// 由冻结身份装配独立对局；全部 fixture 走同一装配路径。
fn make_match_with(seed: u64, content_hash: u64) -> RtsMatch {
    RtsMatch::create_with_definitions(
        MatchConfig {
            seed,
            logic_fps: 30,
            content_hash,
        },
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        FrozenDefinitions::empty(),
    )
}

fn make_match() -> RtsMatch {
    make_match_with(SEED, CONTENT_HASH)
}

/// 合成原创命令帧流：帧 0 装配两实体，帧 2 移动其一，其余帧 Noop。
/// 每条命令的 `ExecuteFrame` 都等于该帧冻结整数帧号、`PlayerId` / `Sequence`
/// 齐全，绝不来自墙钟 / 渲染帧率（ADR 0002 §2-3）。
fn frame_commands() -> Vec<FrameCommands> {
    (0..FRAMES)
        .map(|frame| {
            let commands = match frame {
                0 => vec![
                    Command::new(Frame::new(0), 1, 1, spawn(0)),
                    Command::new(Frame::new(0), 1, 2, spawn(SimFixed::ONE.raw())),
                ],
                2 => vec![Command::new(
                    Frame::new(2),
                    1,
                    3,
                    CommandKind::Move {
                        entity: EntityId::new(1).expect("reason=entity_id_1_valid"),
                        x: SimFixed::from_int(4).expect("reason=fixed_x"),
                        y: SimFixed::from_int(5).expect("reason=fixed_y"),
                        group: 0,
                        append: false,
                    },
                )],
                _ => vec![Command::new(
                    Frame::new(frame),
                    1,
                    frame as u32 + 10,
                    CommandKind::Noop,
                )],
            };
            FrameCommands {
                frame,
                commands,
                gameplay: vec![],
            }
        })
        .collect()
}

fn spawn(x_raw: i64) -> CommandKind {
    CommandKind::Spawn {
        x: SimFixed::from_raw(x_raw),
        y: SimFixed::from_raw(0),
        hp: 100,
        speed: SimFixed::from_int(3).expect("reason=fixed_speed"),
        attack_damage: 0,
        attack_range: SimFixed::from_int(1).expect("reason=fixed_range"),
        unit_def: 0,
        facing: 0,
    }
}

/// 经既有 `apply_frame` 逐帧应用并返回检查点轨迹（唯一推进接缝）。
fn trace_of(sim: &mut RtsMatch, frames: &[FrameCommands]) -> Trace {
    frames
        .iter()
        .map(|frame| {
            let hash = apply_frame(sim, &frame.commands, &frame.gameplay)
                .expect("reason=valid_frame_stream");
            (sim.read_view().tick, hash, sim.capture_snapshot())
        })
        .collect()
}

/// **被反向验证的内容身份判据**：逐帧检查点相同、`first_difference()` 为
/// `None`、最终状态哈希与快照逐字段相同。判据只消费只读派生，不写状态。
fn identity_holds(
    reference: &RtsMatch,
    candidate: &RtsMatch,
    reference_trace: &[(u64, u64, Snapshot)],
    candidate_trace: &[(u64, u64, Snapshot)],
) -> bool {
    reference.first_difference(candidate).is_none()
        && reference.compute_state_hash() == candidate.compute_state_hash()
        && reference.capture_snapshot() == candidate.capture_snapshot()
        && reference_trace == candidate_trace
}

/// 元断言：判据可真可假，`first_difference()` 对内容身份与 tick 均敏感，
/// 证明「缺陷态必失败」不是恒真的空判据（`CODEBUDDY.md §5` 形态①）。
fn assert_criterion_is_not_tautological(reference: &RtsMatch) {
    let formal = make_match();
    assert!(
        identity_holds(reference, &formal, &[], &[]),
        "reason=formal_identity_passes"
    );
    let other_seed = make_match_with(SEED ^ 1, CONTENT_HASH);
    // 种子喂入权威随机流，故 `first_difference()` 按稳定序先报 `rng`；
    // 快照头部的 `seed` 与状态哈希同样随内容身份变化。
    assert_eq!(
        reference.first_difference(&other_seed),
        Some("rng"),
        "reason=seed_feeds_rng_is_content_identity"
    );
    assert_ne!(
        reference.compute_state_hash(),
        other_seed.compute_state_hash(),
        "reason=seed_changes_state_hash"
    );
    assert_ne!(
        reference.capture_snapshot().seed,
        other_seed.capture_snapshot().seed,
        "reason=seed_in_snapshot_header"
    );
    let other_content = make_match_with(SEED, CONTENT_HASH ^ 1);
    assert_eq!(
        reference.first_difference(&other_content),
        Some("content_hash"),
        "reason=content_hash_is_content_identity"
    );
    let mut ticked = make_match();
    ticked.step();
    assert_eq!(
        reference.first_difference(&ticked),
        Some("tick"),
        "reason=frame_advance_changes_identity"
    );
    assert!(
        !identity_holds(reference, &ticked, &[], &[]),
        "reason=criterion_can_fail"
    );
    assert_eq!(
        first_difference_field(reference, &ticked),
        reference.first_difference(&ticked),
        "reason=net_wrapper_matches_core"
    );
    assert_eq!(SNAPSHOT_VERSION, 24, "reason=snapshot_version_frozen");
}

/// 联机正式推进：冻结 30 Hz 整数累加器决定唯一的 `step()` 次数，
/// 与观看倍率 / 刷新率无关（ADR 0002 §2-3）。
fn advance_online(sim: &mut RtsMatch, ticks: u64, rounds: u64) -> Trace {
    let mut accumulator = FrameAccumulator::new();
    let mut trace = Vec::new();
    for _ in 0..rounds {
        let plan = accumulator.advance(ticks);
        for _ in 0..plan.steps {
            sim.step();
        }
        trace.push((
            sim.read_view().tick,
            sim.compute_state_hash(),
            sim.capture_snapshot(),
        ));
    }
    trace
}

/// 缺陷态①（测试内构造）：把观看倍率的整数缩放接到联机累加器，
/// 令联机路径按倍率改变 `step()` 次数；正式实现绝不留此接线。
fn advance_online_with_speed(sim: &mut RtsMatch, speed: PlaybackSpeed, rounds: u64) -> Trace {
    let mut accumulator = FrameAccumulator::new();
    let mut carry = 0;
    let mut trace = Vec::new();
    for _ in 0..rounds {
        let (scaled, next_carry) = speed.scale_ticks(TICKS_PER_LOGIC_FRAME, carry);
        carry = next_carry;
        let plan = accumulator.advance(scaled);
        for _ in 0..plan.steps {
            sim.step();
        }
        trace.push((
            sim.read_view().tick,
            sim.compute_state_hash(),
            sim.capture_snapshot(),
        ));
    }
    trace
}

/// 合成原创 FNV-1a：把表现层真值字节折成整数身份（不进权威状态）。
fn fnv_bytes(bytes: &[u8]) -> u64 {
    bytes.iter().fold(FNV_OFFSET, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
    })
}

// ---------------------------------------------------------------------------
// 二、① 观看倍率接入联机帧推进
// ---------------------------------------------------------------------------

#[test]
fn reverse_validation_speed_wired_into_lockstep_fails_identity() {
    let mut reference = make_match();
    let reference_trace = advance_online(&mut reference, TICKS_PER_LOGIC_FRAME, FRAMES);
    let mut formal = make_match();
    let formal_trace = advance_online(&mut formal, TICKS_PER_LOGIC_FRAME, FRAMES);
    let mut degenerate = make_match();
    let degenerate_trace =
        advance_online_with_speed(&mut degenerate, PlaybackSpeed::Double, FRAMES);

    assert_criterion_is_not_tautological(&make_match());
    assert!(
        identity_holds(&reference, &formal, &reference_trace, &formal_trace),
        "reason=formal_lockstep_ignores_playback_speed"
    );
    assert!(
        !identity_holds(&reference, &degenerate, &reference_trace, &degenerate_trace),
        "reason=speed_wired_into_lockstep_must_fail"
    );
    assert_eq!(
        first_difference_field(&reference, &degenerate),
        Some("tick"),
        "reason=defect_changes_authoritative_frame"
    );
    assert_ne!(
        formal_trace, degenerate_trace,
        "reason=formal_and_defect_traces_are_distinguishable"
    );
    // 元断言：倍率确实作用于**观看**呈现计划，只是不作用于联机推进。
    let mut viewing = ViewingSession::new([]);
    viewing.set_speed(PlaybackSpeed::Double);
    assert_eq!(
        viewing.advance(TICKS_PER_LOGIC_FRAME).steps,
        2,
        "reason=speed_is_effective_for_viewing_only"
    );
    assert_eq!(
        advance_online_with_speed(&mut make_match(), PlaybackSpeed::Normal, FRAMES),
        reference_trace,
        "reason=normal_speed_is_byte_identical_to_formal"
    );
}

// ---------------------------------------------------------------------------
// 三、② 多视角 / 观战席位 / 命令卡真值漏进权威状态或哈希 / 快照
// ---------------------------------------------------------------------------

/// 合成原创真值身份：视角当前席位 + 观战席位稳定序 + 命令卡 12 格槽位序号。
/// 槽位序号是合成夹具，不是键位字母、MUST NOT 冒充原版键位表 / 导出真值
/// （`[待核]` 不冻结进编译期常量 / 权威定义，设计 D3 / ADR 0001 / 0004）。
fn presentation_truth(view: &ViewSeat, spectators: &SpectatorRegistry) -> (u64, [u8; 12]) {
    let card_slots = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
    let mut bytes = Vec::new();
    if let Some(seat) = view.current() {
        bytes.push(seat);
    }
    bytes.extend(spectators.seats().iter().copied());
    bytes.extend_from_slice(&card_slots);
    (fnv_bytes(&bytes), card_slots)
}

#[test]
fn reverse_validation_presentation_truth_leak_fails_identity() {
    let mut view = ViewSeat::new([3, 1, 2]);
    let mut spectators = SpectatorRegistry::default();
    spectators.register(7);
    spectators.register(4);
    view.cycle();
    let (truth, card_slots) = presentation_truth(&view, &spectators);
    assert_ne!(truth, 0, "reason=synthetic_truth_is_nontrivial");
    assert_eq!(card_slots.len(), 12, "reason=twelve_slot_card");

    // 正式态：切换视角 / 登记观战席 / 刷新 12 格命令卡真值都不触碰对局。
    let mut reference = make_match();
    let reference_trace = trace_of(&mut reference, &frame_commands());
    let mut formal = make_match();
    let mut session = ViewingSession::new([3, 1, 2]);
    session.spectators_mut().register(7);
    session.spectators_mut().register(4);
    session.view_mut().cycle();
    session.set_speed(PlaybackSpeed::Quadruple);
    // 同一合成真值在正式态只被只读派生消费，不写回对局。
    let (formal_truth, _) = presentation_truth(session.view(), session.spectators());
    assert_eq!(formal_truth, truth, "reason=truth_is_presentation_derived");
    let formal_trace = trace_of(&mut formal, &frame_commands());
    assert!(
        identity_holds(&reference, &formal, &reference_trace, &formal_trace),
        "reason=formal_presentation_is_read_only"
    );

    // 缺陷态②-a：真值漏进内容身份（进快照头部 / 状态哈希的最小可观测形态）。
    let mut leaked_identity = make_match_with(SEED, CONTENT_HASH ^ truth);
    let leaked_identity_trace = trace_of(&mut leaked_identity, &frame_commands());
    assert_eq!(
        first_difference_field(&reference, &leaked_identity),
        Some("content_hash"),
        "reason=truth_leak_reported_by_first_difference"
    );
    assert!(
        !identity_holds(
            &reference,
            &leaked_identity,
            &reference_trace,
            &leaked_identity_trace
        ),
        "reason=truth_leak_must_fail_identity"
    );

    // 缺陷态②-b：真值经既有 `submit_command` 漏成权威命令（观战席零提交）。
    let mut leak_baseline = make_match();
    let leak_baseline_trace = trace_of(&mut leak_baseline, &frame_commands());
    let fresh_leak_baseline = make_match();
    let mut leaked_command = make_match();
    leaked_command
        .submit_command(Command::new(
            Frame::new(0),
            view.current().expect("reason=view_seat_present"),
            truth as u32,
            CommandKind::Noop,
        ))
        .expect("reason=legal_command_submission");
    assert_eq!(
        first_difference_field(&fresh_leak_baseline, &leaked_command),
        Some("next_arrival"),
        "reason=spectator_command_submission_is_detected"
    );
    let leaked_command_trace = trace_of(&mut leaked_command, &frame_commands());
    assert!(
        !identity_holds(
            &leak_baseline,
            &leaked_command,
            &leak_baseline_trace,
            &leaked_command_trace
        ),
        "reason=spectator_command_leak_must_fail_identity"
    );
    assert_ne!(
        formal_trace, leaked_identity_trace,
        "reason=formal_and_leak_traces_are_distinguishable"
    );
}

// ---------------------------------------------------------------------------
// 四、③ 追帧游标与回放加载互相注入帧流
// ---------------------------------------------------------------------------

/// 由目标对局的冻结身份构造录像（不含任何样本文件 / 导出数据）。
fn replay_for(target: &RtsMatch) -> Replay {
    Replay::new(
        target.definitions().content_hash(),
        target.config().content_hash,
        target.config().seed,
        frame_commands(),
    )
}

/// 追帧路径：`FrameScheduler` 只按连续整数帧号放行，游标只按成功应用推进。
fn catch_up(sim: &mut RtsMatch, frames: &[FrameCommands]) -> (Trace, u64) {
    let mut scheduler = FrameScheduler::new(0, DEFAULT_INPUT_TIMEOUT_FRAMES);
    scheduler.offer(frames.iter().cloned());
    let mut trace = Vec::new();
    let mut applied = 0;
    while let FrameStep::Ready {
        frame,
        commands,
        gameplay,
    } = scheduler.poll()
    {
        let hash = apply_frame(sim, &commands, &gameplay).expect("reason=catch_up_frame_valid");
        scheduler
            .commit_applied(frame)
            .expect("reason=commit_only_after_apply");
        trace.push((sim.read_view().tick, hash, sim.capture_snapshot()));
        applied += 1;
    }
    (trace, applied)
}

/// 把一帧重编号到 `frame`（命令的 `ExecuteFrame` 同步，保持合成原创整数流）。
fn renumber(frame: &FrameCommands, target: u64) -> FrameCommands {
    FrameCommands {
        frame: target,
        commands: frame
            .commands
            .iter()
            .map(|command| {
                Command::new(
                    Frame::new(target),
                    command.player_id,
                    command.sequence,
                    command.kind,
                )
            })
            .collect(),
        gameplay: frame.gameplay.clone(),
    }
}

/// 缺陷态③（测试内构造）：回放帧流被注入追帧路径，每帧命令集应用两次。
fn injected_frames(frames: &[FrameCommands]) -> Vec<FrameCommands> {
    let mut injected = Vec::new();
    let mut next = 0;
    for frame in frames {
        injected.push(renumber(frame, next));
        next += 1;
        injected.push(renumber(frame, next));
        next += 1;
    }
    injected
}

#[test]
fn reverse_validation_replay_and_catch_up_stream_injection_fails_identity() {
    let frames = frame_commands();
    let mut reference = make_match();
    let reference_trace = trace_of(&mut reference, &frames);

    // 正式态：回放加载与断线补帧各自独立应用同一冻结帧流，同源且只一次。
    let mut replayed = make_match();
    let replay = replay_for(&replayed);
    let mut replay_trace = Vec::new();
    apply_replay(&mut replayed, &replay, |_, sim, hash| {
        replay_trace.push((sim.read_view().tick, hash, sim.capture_snapshot()));
    })
    .expect("reason=formal_replay_apply");
    let mut caught_up = make_match();
    let (catch_up_trace, applied) = catch_up(&mut caught_up, &frames);
    assert_eq!(applied, FRAMES, "reason=catch_up_applies_each_frame_once");
    assert!(
        identity_holds(&reference, &replayed, &reference_trace, &replay_trace),
        "reason=replay_path_matches_original"
    );
    assert!(
        identity_holds(&reference, &caught_up, &reference_trace, &catch_up_trace),
        "reason=catch_up_path_matches_original"
    );
    assert_eq!(
        first_difference_field(&replayed, &caught_up),
        None,
        "reason=two_paths_share_one_identity"
    );

    // 缺陷态③-a：把回放帧流注入追帧游标，帧流翻倍、权威帧号漂移。
    let mut injected = make_match();
    let injected_trace = trace_of(&mut injected, &injected_frames(&frames));
    assert_eq!(
        first_difference_field(&reference, &injected),
        Some("tick"),
        "reason=stream_injection_reported_by_first_difference"
    );
    assert!(
        !identity_holds(&reference, &injected, &reference_trace, &injected_trace),
        "reason=stream_injection_must_fail_identity"
    );
    assert_ne!(
        replay_trace, injected_trace,
        "reason=formal_and_injection_traces_are_distinguishable"
    );

    // 缺陷态③-b：把补帧帧流注入录像帧号，严格帧号校验显式拒绝、零帧应用。
    let mut tampered = replay_for(&make_match());
    tampered.frames[1].frame = 0;
    let mut target = make_match();
    let before = (
        target.read_view().tick,
        target.compute_state_hash(),
        target.capture_snapshot(),
    );
    let error = apply_replay(&mut target, &tampered, |_, _, _| {})
        .expect_err("reason=injected_frame_numbers_are_rejected");
    assert_eq!(
        error,
        ReplayError::FrameMismatch {
            expected: 1,
            actual: 0
        },
        "reason=non_monotonic_frames_rejected"
    );
    let after = (
        target.read_view().tick,
        target.compute_state_hash(),
        target.capture_snapshot(),
    );
    assert_eq!(before, after, "reason=zero_frames_applied");
    assert_eq!(
        first_difference_field(&target, &make_match()),
        None,
        "reason=rejected_replay_keeps_identity"
    );
    assert_criterion_is_not_tautological(&make_match());
}

// ---------------------------------------------------------------------------
// 五、④ 帧批改成携带游戏状态
// ---------------------------------------------------------------------------

/// 缺陷态④（测试内构造）：canonical 两类命令之外私带权威状态摘要的帧批。
/// 只存在于测试内，正式 `FrameCommands` 绝不新增此字段。
struct StateBearingBatch {
    frame: FrameCommands,
    state_digest: u64,
}

/// 由只读快照的 `Debug` 表示派生合成状态摘要（进不了权威状态）。
fn state_digest(snapshot: &Snapshot) -> u64 {
    fnv_bytes(format!("{snapshot:?}").as_bytes())
}

#[test]
fn reverse_validation_state_bearing_frame_batch_fails_identity() {
    let frames = frame_commands();
    let canonical = encode_commands(&frames[0].commands, &frames[0].gameplay)
        .expect("reason=canonical_batch_encodes");
    let (commands, gameplay) = decode_commands(&canonical).expect("reason=canonical_batch_decodes");
    assert_eq!(commands, frames[0].commands, "reason=commands_survive");
    assert!(gameplay.is_empty(), "reason=no_gameplay_batch_in_fixture");
    assert_eq!(
        encode_commands(&commands, &gameplay).expect("reason=reencode"),
        canonical,
        "reason=canonical_payload_has_no_state_field"
    );

    // 私带的状态字节（unknown field 100 / varint）被解码丢弃、绝不透传。
    let mut appended = canonical.clone();
    appended.extend_from_slice(&[0xA0, 0x06, 0x7F]);
    let (dropped_commands, dropped_gameplay) =
        decode_commands(&appended).expect("reason=unknown_field_is_ignored");
    assert_eq!(
        dropped_commands, commands,
        "reason=unknown_field_not_forwarded"
    );
    assert_eq!(
        encode_commands(&dropped_commands, &dropped_gameplay).expect("reason=reencode_dropped"),
        canonical,
        "reason=canonical_batch_cannot_carry_game_state"
    );

    // 正式态：帧批只由输入命令组成，摘要只在表现层读、不写回模拟。
    let mut reference = make_match();
    let reference_trace = trace_of(&mut reference, &frames);
    let digest = state_digest(&reference.capture_snapshot());
    let bearing = StateBearingBatch {
        frame: frames[0].clone(),
        state_digest: digest,
    };
    let mut formal = make_match();
    let formal_trace = trace_of(&mut formal, &frames);
    assert_eq!(
        bearing.frame, frames[0],
        "reason=batch_commands_are_canonical"
    );
    assert_ne!(bearing.state_digest, 0, "reason=digest_is_nontrivial");
    assert!(
        identity_holds(&reference, &formal, &reference_trace, &formal_trace),
        "reason=formal_batch_is_input_only"
    );

    // 缺陷态④：摘要被写成对局内容身份，帧批成为第二状态所有者。
    let mut degenerate = make_match_with(SEED, CONTENT_HASH ^ digest);
    let degenerate_trace = trace_of(&mut degenerate, &frames);
    assert_eq!(
        first_difference_field(&reference, &degenerate),
        Some("content_hash"),
        "reason=state_owner_leak_reported_by_first_difference"
    );
    assert!(
        !identity_holds(&reference, &degenerate, &reference_trace, &degenerate_trace),
        "reason=state_bearing_batch_must_fail_identity"
    );
    assert_ne!(
        formal_trace, degenerate_trace,
        "reason=formal_and_state_batch_traces_are_distinguishable"
    );
}

// ---------------------------------------------------------------------------
// 六、⑤ R1.4 分层可移动性过滤改成不过滤
// ---------------------------------------------------------------------------

/// 混合选中集合：1 可移动单位、2 建筑、3 金矿 / 资源点（R1.4）。
fn movability_fixture() -> (BTreeSet<u64>, MovabilityMap) {
    let selection: BTreeSet<u64> = [1, 2, 3].into_iter().collect();
    let movability: MovabilityMap = BTreeMap::from([(1, true), (2, false), (3, false)]);
    (selection, movability)
}

/// 缺陷态⑤（测试内构造）：退化过滤器不过滤，把所有实体当可移动。
fn degenerate_filter(selection: &BTreeSet<u64>, _: &MovabilityMap) -> Vec<u64> {
    selection.iter().copied().collect()
}

/// 把筛后实体翻成既有命令面的 `Move` 命令（稳定 `EntityId` 顺序）。
fn move_commands(targets: &[u64], frame: u64) -> Vec<Command> {
    targets
        .iter()
        .enumerate()
        .map(|(index, &entity)| {
            Command::new(
                Frame::new(frame),
                1,
                index as u32 + 20,
                CommandKind::Move {
                    entity: EntityId::new(entity).expect("reason=entity_id_valid"),
                    x: SimFixed::from_int(6).expect("reason=fixed_x"),
                    y: SimFixed::from_int(7).expect("reason=fixed_y"),
                    group: 0,
                    append: false,
                },
            )
        })
        .collect()
}

/// 帧 0 装配 + 帧 1 按给定 `Move` 目标应用，返回检查点轨迹。
fn trace_with_moves(moves: Vec<Command>) -> (RtsMatch, Trace) {
    let mut sim = make_match();
    let mut frames = frame_commands();
    frames.truncate(2);
    frames[1].commands = moves;
    let trace = trace_of(&mut sim, &frames);
    (sim, trace)
}

#[test]
fn reverse_validation_bypass_r14_filter_fails_first_difference() {
    let (selection, movability) = movability_fixture();
    let formal_targets = filter_movable(&selection, &movability);
    let degenerate_targets = degenerate_filter(&selection, &movability);
    assert_eq!(formal_targets, vec![1], "reason=only_movable_unit_moves");
    assert_eq!(
        degenerate_targets,
        vec![1, 2, 3],
        "reason=degenerate_includes_immovable"
    );

    let (reference, reference_trace) = trace_with_moves(move_commands(&formal_targets, 1));
    let (formal, formal_trace) = trace_with_moves(move_commands(&formal_targets, 1));
    let (degenerate, degenerate_trace) = trace_with_moves(move_commands(&degenerate_targets, 1));
    assert!(
        identity_holds(&reference, &formal, &reference_trace, &formal_trace),
        "reason=formal_r14_filter_is_byte_identical"
    );
    assert!(
        first_difference_field(&reference, &degenerate).is_some(),
        "reason=bypassed_filter_changes_authoritative_state"
    );
    assert!(
        !identity_holds(&reference, &degenerate, &reference_trace, &degenerate_trace),
        "reason=bypassed_filter_must_fail_identity"
    );
    assert_ne!(
        formal_trace, degenerate_trace,
        "reason=formal_and_bypass_traces_are_distinguishable"
    );
    assert_criterion_is_not_tautological(&make_match());
}
