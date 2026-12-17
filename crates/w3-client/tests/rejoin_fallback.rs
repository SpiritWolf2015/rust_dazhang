//! 块二十七 R12.5「客户端断线重连会话接线 / 中途加入降级契约」CPU 回归。
//!
//! 用户 2026-11-30 拍板把「变速与多视角（R12.3 后半句）、观战 / 断线重连
//! （R12.5）」纳入 1.0。块二十六已落地 `viewing` 三个只读观看状态机并如实
//! 标注「断线重连客户端会话接线 / 中途加入降级契约属后续块」，本回归覆盖该
//! 接线：`RejoinController`（生命周期相位 + 降级决策）与 `NetSessionDriver`
//! 的只读门 / 追帧接线。
//!
//! 核心断言：
//! - 无补发帧 / 落后过大 MUST 显式降级为只读观战席位并拒绝命令；
//! - `NetSessionDriver::enqueue` 在非 `Active` 相位 MUST 显式返回
//!   `ClientError::ReadOnly`，MUST NOT 静默本地代跑（ADR 0002 / 0005）；
//! - 全部状态表现层只读，不持有 / 不写入 `RtsMatch`，独立对局哈希不变，
//!   MUST NOT 进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION`（当前 20）快照；
//! - 双实例相同事件序列结果一致（ADR 0002 §1-4）。
//!
//! 全部为合成原创整数 fixture、内存回环 `LoopbackBus`，不读真实导出数据、
//! 不引入墙钟 / `f64` 时间参数 / GPU 窗口。含 `CODEBUDDY.md §5` 形态①反向
//! 验证：正式降级态通过、退化态（恒允许输入）必失败 + 元断言防恒真；另以
//! 「缺陷态把 enqueue 只读门改坏」实跑改坏验红。

use w3_client::{
    CatchUpDecision, ClientCommand, ClientError, DegradeReason, NetSessionDriver, RejoinController,
    RejoinPhase, StepDriver, TICKS_PER_LOGIC_FRAME,
};
use w3_core::{
    Command, CommandKind, EntityId, Frame, MatchConfig, RtsMatch, SimFixed, StaticWorld,
};
use w3_net::packet::{Packet, PacketKind, encode_commands};
use w3_net::transport::{Endpoint, LoopbackBus, LoopbackTransport, SharedBus};
use w3_net::{ClientSession, Transport};

const SEED: u64 = 0x5eed;
const CONTENT_HASH: u64 = 0xC0FFEE;
const CLIENT_ID: u8 = 1;
const RELAY_ID: u8 = 9;
const START_FRAME: u64 = 0;
/// 缺帧等待上限设大，避免测试中产生超时日志噪音；不读墙钟、不改确定性超时语义。
const INPUT_TIMEOUT: u64 = 100_000;

fn world() -> StaticWorld {
    StaticWorld::open_world(16, 16, SimFixed::from_int(8).unwrap())
}

/// 帧 0 生成两个单位，后续帧为 Noop（与 lockstep.rs 同源、已被 `apply_frame`
/// 验证可成功应用）；每帧命令按稳定序排列。
fn frame_commands(frame: u64) -> Vec<Command> {
    if frame == 0 {
        return vec![
            Command::new(
                Frame::new(0),
                1,
                1,
                CommandKind::Spawn {
                    x: SimFixed::from_int(2).unwrap(),
                    y: SimFixed::from_int(3).unwrap(),
                    hp: 100,
                    speed: SimFixed::from_int(3).unwrap(),
                    attack_damage: 10,
                    attack_range: SimFixed::from_int(10).unwrap(),
                    unit_def: 0,
                    facing: 0,
                },
            ),
            Command::new(
                Frame::new(0),
                1,
                2,
                CommandKind::Spawn {
                    x: SimFixed::from_int(-4).unwrap(),
                    y: SimFixed::from_int(6).unwrap(),
                    hp: 100,
                    speed: SimFixed::from_int(3).unwrap(),
                    attack_damage: 10,
                    attack_range: SimFixed::from_int(10).unwrap(),
                    unit_def: 0,
                    facing: 0,
                },
            ),
        ];
    }
    vec![Command::new(
        Frame::new(frame),
        1,
        frame as u32 + 10,
        CommandKind::Noop,
    )]
}

/// 把一帧冻结命令封成 `PacketKind::Frame` 并从伪 relay 注入客户端队列。
fn inject_frame(relay: &mut LoopbackTransport, frame: u64, sequence: u32, commands: &[Command]) {
    let payload = encode_commands(commands, &[]).expect("protobuf encoding is deterministic");
    let packet = Packet::new(PacketKind::Frame, RELAY_ID, sequence, frame, payload);
    let bytes = packet.encode().expect("W3N1 header encoding succeeds");
    relay
        .send(&Endpoint::Loopback(CLIENT_ID), &bytes)
        .expect("loopback send succeeds");
}

/// 构造联机驱动 + 伪 relay + 共享总线（与 lockstep.rs 同源）。
fn online() -> (
    NetSessionDriver<LoopbackTransport>,
    LoopbackTransport,
    SharedBus,
) {
    let bus = LoopbackBus::shared();
    let client = LoopbackTransport::new(CLIENT_ID, &bus);
    let relay = LoopbackTransport::new(RELAY_ID, &bus);
    let session = ClientSession::with_timeout(
        client,
        Endpoint::Loopback(RELAY_ID),
        1,
        START_FRAME,
        INPUT_TIMEOUT,
    );
    let driver = NetSessionDriver::new(SEED, CONTENT_HASH, world(), session);
    (driver, relay, bus)
}

/// 一条普通模拟命令（Noop）；只读门测试不依赖命令内容，Active 相位可上行广播。
fn simulation_command() -> ClientCommand {
    ClientCommand::Simulation(Command::new(Frame::new(0), 1, 1, CommandKind::Noop))
}

/// 一条玩法命令；验证只读门对两类命令一律生效。
fn gameplay_command() -> ClientCommand {
    let producer = EntityId::new(1).expect("entity id 1 is valid");
    ClientCommand::Gameplay(w3_core::GameplayCommand::new(
        Frame::new(1),
        1,
        9,
        w3_core::GameplayCommandKind::Train {
            producer,
            unit_def: 1,
            is_building: false,
        },
    ))
}

// ---------------------------------------------------------------------------
// 一、生命周期相位与降级决策（控制器纯函数）
// ---------------------------------------------------------------------------

#[test]
fn new_defaults_to_active_player() {
    let c = RejoinController::new(3, 5);
    assert_eq!(c.phase(), RejoinPhase::Active);
    assert_eq!(c.player_id(), 3);
    assert_eq!(c.next_frame(), 5);
    assert_eq!(c.catch_up_target(), 5);
    assert_eq!(c.max_catchup_frames(), u64::MAX, "reason=neutral_default");
    assert_eq!(c.degrade_reason(), None);
    assert!(c.spectators().is_empty());
    assert!(c.allows_input());
    assert!(!c.is_spectator());
}

#[test]
fn note_timeout_transitions_once_and_blocks_input() {
    let mut c = RejoinController::new(1, 0);
    assert!(c.note_timeout(7), "reason=first_timeout_requests_resync");
    assert_eq!(c.phase(), RejoinPhase::AwaitingResync);
    assert_eq!(c.next_frame(), 7);
    assert!(!c.allows_input(), "reason=non_active_blocks_input");
    // 重复超时不重复触发、不重复发包。
    assert!(!c.note_timeout(8), "reason=duplicate_timeout_ignored");
    assert_eq!(c.phase(), RejoinPhase::AwaitingResync);
    assert_eq!(c.next_frame(), 7, "reason=cursor_not_rewritten");
}

#[test]
fn plan_catch_up_replays_within_limit() {
    let mut c = RejoinController::with_max_catchup_frames(1, 4, 5);
    c.note_timeout(4);
    let decision = c.plan_catch_up(&[4, 5, 6]);
    assert_eq!(decision, CatchUpDecision::Replay { frames: 3 });
    assert_eq!(c.phase(), RejoinPhase::CatchingUp);
    assert_eq!(c.catch_up_target(), 6);
    assert!(!c.allows_input());
    assert_eq!(c.degrade_reason(), None);
}

#[test]
fn on_frame_applied_finishes_catch_up() {
    let mut c = RejoinController::with_max_catchup_frames(1, 4, 5);
    c.note_timeout(4);
    let _ = c.plan_catch_up(&[4, 5, 6]);
    c.on_frame_applied(4);
    assert_eq!(c.phase(), RejoinPhase::CatchingUp, "reason=below_target");
    assert_eq!(c.next_frame(), 5);
    c.on_frame_applied(5);
    assert_eq!(
        c.phase(),
        RejoinPhase::CatchingUp,
        "reason=still_below_target"
    );
    c.on_frame_applied(6);
    assert_eq!(c.phase(), RejoinPhase::Active, "reason=target_reached");
    assert_eq!(c.next_frame(), 7);
    assert!(c.allows_input());
}

#[test]
fn finish_catch_up_is_explicit_and_idempotent() {
    let mut c = RejoinController::with_max_catchup_frames(1, 0, 5);
    c.note_timeout(0);
    let _ = c.plan_catch_up(&[0, 1]);
    c.finish_catch_up();
    assert_eq!(c.phase(), RejoinPhase::Active);
    c.finish_catch_up();
    assert_eq!(c.phase(), RejoinPhase::Active, "reason=idempotent");
}

#[test]
fn empty_replay_degrades_to_spectator() {
    let mut c = RejoinController::new(2, 0);
    c.note_timeout(0);
    let decision = c.plan_catch_up(&[]);
    assert_eq!(
        decision,
        CatchUpDecision::Degraded(DegradeReason::ReplayUnavailable)
    );
    assert_eq!(c.phase(), RejoinPhase::DegradedSpectator);
    assert_eq!(c.degrade_reason(), Some(DegradeReason::ReplayUnavailable));
    assert!(c.is_spectator());
    assert!(!c.allows_input());
    assert!(
        c.spectators().is_spectator(2),
        "reason=degraded_seat_registered"
    );
    assert_eq!(c.spectators().len(), 1);
}

#[test]
fn gap_too_large_degrades_to_spectator() {
    let mut c = RejoinController::with_max_catchup_frames(1, 0, 2);
    c.note_timeout(0);
    let decision = c.plan_catch_up(&[0, 1, 2, 3]);
    assert_eq!(
        decision,
        CatchUpDecision::Degraded(DegradeReason::GapTooLarge)
    );
    assert_eq!(c.phase(), RejoinPhase::DegradedSpectator);
    assert_eq!(c.degrade_reason(), Some(DegradeReason::GapTooLarge));
    assert!(!c.allows_input());
}

#[test]
fn default_never_degrades_by_gap_only_by_empty() {
    // 中性默认：大量补发帧仍追帧、不因差距降级；仅无补发帧流才降级。
    let mut c = RejoinController::new(1, 0);
    c.note_timeout(0);
    let frames: Vec<u64> = (0..100).collect();
    assert_eq!(
        c.plan_catch_up(&frames),
        CatchUpDecision::Replay { frames: 100 }
    );
    assert_eq!(c.phase(), RejoinPhase::CatchingUp);
    assert!(!c.is_spectator());
}

#[test]
fn degraded_is_terminal_until_reset() {
    let mut c = RejoinController::new(1, 0);
    c.note_timeout(0);
    let _ = c.plan_catch_up(&[]);
    // 降级后即使有补发帧也保持降级、不偷偷恢复。
    assert_eq!(
        c.plan_catch_up(&[0, 1]),
        CatchUpDecision::Degraded(DegradeReason::ReplayUnavailable)
    );
    assert_eq!(c.phase(), RejoinPhase::DegradedSpectator);
    // reset 才恢复，且清空观战登记、保留装配层阈值配置。
    c.set_max_catchup_frames(3);
    c.reset(2, 10);
    assert_eq!(c.phase(), RejoinPhase::Active);
    assert_eq!(c.player_id(), 2);
    assert_eq!(c.next_frame(), 10);
    assert_eq!(c.max_catchup_frames(), 3, "reason=config_preserved");
    assert_eq!(c.degrade_reason(), None);
    assert!(c.spectators().is_empty());
    assert!(c.allows_input());
}

#[test]
fn plan_catch_up_filters_already_applied_frames() {
    // 游标已推进到帧 8；补发流中早于 8 的帧 MUST 过滤。
    let mut c = RejoinController::with_max_catchup_frames(1, 8, 5);
    c.note_timeout(8);
    let decision = c.plan_catch_up(&[6, 7, 8, 9, 9]);
    assert_eq!(decision, CatchUpDecision::Replay { frames: 3 });
    assert_eq!(c.catch_up_target(), 9);
}

#[test]
fn double_instance_is_deterministic() {
    let mut a = RejoinController::with_max_catchup_frames(1, 4, 5);
    let mut b = RejoinController::with_max_catchup_frames(1, 4, 5);
    for c in [&mut a, &mut b] {
        c.note_timeout(4);
        let _ = c.plan_catch_up(&[4, 5, 6]);
        c.on_frame_applied(4);
        c.on_frame_applied(5);
        c.on_frame_applied(6);
    }
    assert_eq!(a, b, "reason=same_events_same_state");
    assert_eq!(a.phase(), RejoinPhase::Active);
    assert_eq!(a.next_frame(), 7);
}

#[test]
fn set_max_catchup_frames_changes_decision() {
    let mut c = RejoinController::new(1, 0);
    c.note_timeout(0);
    assert_eq!(
        c.plan_catch_up(&[0, 1, 2]),
        CatchUpDecision::Replay { frames: 3 }
    );
    c.finish_catch_up();
    c.note_timeout(0);
    c.set_max_catchup_frames(2);
    assert_eq!(
        c.plan_catch_up(&[0, 1, 2]),
        CatchUpDecision::Degraded(DegradeReason::GapTooLarge)
    );
}

// ---------------------------------------------------------------------------
// 二、NetSessionDriver 接线与只读边界
// ---------------------------------------------------------------------------

#[test]
fn active_driver_allows_input_and_does_not_apply_locally() {
    let (mut driver, _relay, _bus) = online();
    assert_eq!(driver.rejoin().phase(), RejoinPhase::Active);
    let hash = driver.sim().compute_state_hash();
    assert!(driver.enqueue(simulation_command()).is_ok());
    // 上行广播不本地 `step`：权威哈希 / 已应用帧不变。
    assert_eq!(driver.sim().compute_state_hash(), hash);
    assert!(driver.applied_trace().is_empty());
}

#[test]
fn request_resync_transitions_rejoin_phase_and_blocks_input() {
    let (mut driver, _relay, _bus) = online();
    assert!(driver.request_resync().is_ok());
    assert_eq!(driver.rejoin().phase(), RejoinPhase::AwaitingResync);
    assert!(!driver.rejoin().allows_input());
    // 待补发相位 MUST 显式拒绝两类命令、不本地代跑。
    assert_eq!(
        driver.enqueue(simulation_command()),
        Err(ClientError::ReadOnly)
    );
    assert_eq!(
        driver.enqueue(gameplay_command()),
        Err(ClientError::ReadOnly)
    );
    assert!(driver.applied_trace().is_empty());
}

#[test]
fn degraded_driver_rejects_input_without_local_apply() {
    let (mut driver, _relay, _bus) = online();
    let hash = driver.sim().compute_state_hash();
    let decision = driver.plan_catch_up(&[]);
    assert_eq!(
        decision,
        CatchUpDecision::Degraded(DegradeReason::ReplayUnavailable)
    );
    assert!(driver.rejoin().is_spectator());
    assert_eq!(
        driver.enqueue(gameplay_command()),
        Err(ClientError::ReadOnly),
        "reason=degraded_seat_must_not_submit"
    );
    assert_eq!(
        driver.sim().compute_state_hash(),
        hash,
        "reason=no_local_apply"
    );
    assert!(driver.applied_trace().is_empty());
}

#[test]
fn catch_up_lifecycle_through_real_frames_restores_active() {
    // 走真实 `apply_frame` 路径验证 consume_ready_frames → on_frame_applied 接线。
    let (mut driver, mut relay, _bus) = online();
    driver.rejoin_mut().note_timeout(0);
    assert_eq!(
        driver.plan_catch_up(&[0, 1, 2]),
        CatchUpDecision::Replay { frames: 3 }
    );
    assert_eq!(driver.rejoin().phase(), RejoinPhase::CatchingUp);
    for frame in 0..3 {
        inject_frame(&mut relay, frame, frame as u32 + 1, &frame_commands(frame));
    }
    for _ in 0..3 {
        driver.advance_ticks(TICKS_PER_LOGIC_FRAME);
    }
    assert_eq!(
        driver.applied_trace().len(),
        3,
        "reason=three_frames_applied"
    );
    assert_eq!(
        driver.rejoin().phase(),
        RejoinPhase::Active,
        "reason=catch_up_completed_via_real_frames"
    );
    assert!(driver.rejoin().allows_input());
}

#[test]
fn read_only_boundary_independent_sim_hash_unchanged() {
    // 独立构造一个内核对局；重连控制器推进任意事件后哈希不变（结构上
    // 不持有 RtsMatch、不调用 step / submit）。
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: 0,
    };
    let sim = RtsMatch::create_with_world(config, world());
    let before = sim.compute_state_hash();
    let mut c = RejoinController::with_max_catchup_frames(1, 0, 2);
    c.note_timeout(0);
    let _ = c.plan_catch_up(&[]);
    c.on_frame_applied(5);
    c.reset(2, 0);
    let _ = c.plan_catch_up(&[0, 1]);
    assert_eq!(
        before,
        sim.compute_state_hash(),
        "reason=rejoin_is_read_only"
    );
}

// ---------------------------------------------------------------------------
// 三、形态①反向验证（改坏验红）+ 元断言防恒真
// ---------------------------------------------------------------------------

/// 形态①不变量：无补发帧流 MUST 降级为只读观战并拒绝输入。
fn degradation_blocks_input(
    decision: CatchUpDecision,
    is_spectator: bool,
    allows_input: bool,
) -> bool {
    matches!(
        decision,
        CatchUpDecision::Degraded(DegradeReason::ReplayUnavailable)
    ) && is_spectator
        && !allows_input
}

/// 正式态：真实控制器在无补发帧流下的三元组。
fn formal_outcome() -> (CatchUpDecision, bool, bool) {
    let mut c = RejoinController::with_max_catchup_frames(1, 0, 2);
    c.note_timeout(0);
    let decision = c.plan_catch_up(&[]);
    (decision, c.is_spectator(), c.allows_input())
}

/// 退化态：模拟「只读门 / 降级接线被改坏」——恒允许输入、不降级。
fn degenerate_outcome() -> (CatchUpDecision, bool, bool) {
    (CatchUpDecision::Replay { frames: 0 }, false, true)
}

#[test]
fn reverse_validation_formal_degradation_blocks_input() {
    let (decision, is_spectator, allows_input) = formal_outcome();
    assert!(
        degradation_blocks_input(decision, is_spectator, allows_input),
        "reason=formal_degradation_blocks_input"
    );
}

#[test]
fn reverse_validation_degenerate_fails_with_meta_assertion() {
    let formal = formal_outcome();
    let degenerate = degenerate_outcome();
    assert!(
        degradation_blocks_input(formal.0, formal.1, formal.2),
        "reason=formal_still_passes"
    );
    assert!(
        !degradation_blocks_input(degenerate.0, degenerate.1, degenerate.2),
        "reason=degenerate_must_fail"
    );
    // 元断言：正式态与退化态可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
    // 接线侧证据：降级驱动 MUST 显式拒绝命令，而不是静默代跑。
    let (mut driver, _relay, _bus) = online();
    let _ = driver.plan_catch_up(&[]);
    assert_eq!(
        driver.enqueue(gameplay_command()),
        Err(ClientError::ReadOnly),
        "reason=enqueue_gate_is_wired"
    );
}
