//! M7 / 1.3 同序列 CPU 回归：授权席位 → `start` → 唯一帧 0 封存 → 按帧广播
//! 冻结帧批 → 断线重连追帧 → 回放加载。
//!
//! 沿用 `server_lifecycle_tests.rs` / `melee_session.rs` 的合成夹具风格：
//! `MeleeRelay` 会话令牌式席位授权经生产 `ClientSession::with_melee` 收发，
//! 双份 `RtsMatch`（真人端点与只读模拟端点）由同一冻结帧批经
//! `w3_net::apply_frame` 唯一接缝推进；逐帧比对 `compute_state_hash()` /
//! `capture_snapshot()` / `first_difference()`。会话令牌、席位元数据与服务器
//! 节奏计数只留在会话层，不进权威状态、哈希或快照；`w3-core` 零改动。
//!
//! AI 口径按 §0.3 T5 三口径 / R12.7：AI 席位由冻结开局里唯一的 `SetAi`
//! 命令目标指定，内核 `run_ai` 在 `step()` 内各端确定性重算，内部决策命令
//! MUST NOT 写回联机 `CommandBatch`。回放加载阶段复用
//! `w3_net::payload::{payload_resync_replay, parse_resync_replay}`（即
//! `w3-app::replay::Replay` 编解码与 `apply_replay` 所用的同一 protobuf
//! 帧批载体）与 `w3_net::apply_frame`，与断线补帧的 `ClientSession` 路径
//! 互不注入帧流；`w3-app` 入口本身不在本 crate 依赖范围内，由 2.1 组回归覆盖。
//!
//! 每个判据都配「缺陷态反例」元断言，证明内容身份敏感性、非恒真。

use w3_core::{
    Command, CommandKind, EntityId, Frame, GameplayCommand, GameplayCommandKind, MatchConfig,
    RtsMatch, SNAPSHOT_VERSION, SimFixed, Snapshot, StaticWorld,
};
use w3_net::melee::{MeleeConfig, MeleeOpening, ReadyClaim, SEAT_TWO, canonical_opening_batch};
use w3_net::packet::{
    FrameCommands, HEADER_LEN, MAGIC, PROTOCOL_VERSION, Packet, PacketKind, decode_commands,
    encode_commands, parse_resync_replay, payload_resync_replay,
};
use w3_net::transport::{Endpoint, LoopbackBus, LoopbackTransport, SharedBus, Transport};
use w3_net::{ClientSession, ReconnectPhase, apply_frame};
use w3_relay::{MeleePhase, MeleeRelay, SessionToken};

/// 真人席（唯一授权会话端点）。
const HUMAN_SEAT: u8 = 1;
/// AI 席，与 `MeleeConfig::ai_target()` 及 `SetAi` 命令目标一致。
const AI_SEAT: u8 = 2;
/// 真人端点在回环总线上的编号。
const CLIENT_ID: u8 = 10;
/// 只读模拟端点的编号，只接收权威冻结帧批副本。
const MIRROR_ID: u8 = 11;
/// 向只读端点转发副本的注入端点，与 relay 端点 0 隔离。
const INJECTOR_ID: u8 = 90;
/// 合成 / 原创的内容身份，不读取本机导出数据。
const CONTENT_HASH: u64 = 0xbb;
/// 合成 / 原创的冻结种子。
const SEED: u64 = 7;
/// 同序列末帧：覆盖帧 10 的首次 AI 决策周期。
const LAST_FRAME: u64 = 11;
/// 短暂断线起点（首个未成功应用帧）。
const DISCONNECT_FROM: u64 = 5;
/// 短暂断线期间关闭的末帧。
const DISCONNECT_TO: u64 = 6;
/// 首次内核 AI 决策帧，由 `SetAi` 的决策周期派生。
const AI_DECISION_FRAME: u64 = 10;
/// 内核 `run_ai` 的决策周期（整数帧）。
const AI_DECISION_PERIOD: u64 = 10;

/// 所有对局实例共用同一冻结世界，保证快照身份一致。
fn world() -> StaticWorld {
    StaticWorld::open_world(16, 16, SimFixed::from_int(8).unwrap())
}

/// 所有对局实例共用同一冻结配置。
fn config() -> MatchConfig {
    MatchConfig {
        seed: SEED,
        logic_fps: 30,
        content_hash: CONTENT_HASH,
    }
}

/// 构造一份独立对局；不持有任何会话元数据。
fn new_match() -> RtsMatch {
    RtsMatch::create_with_world(config(), world())
}

/// 帧 0 静态摆放命令，也是冻结开局定义，不是 AI 决策命令。
fn spawn(frame: u64, player: u8, sequence: u32) -> Command {
    Command::new(
        Frame::new(frame),
        player,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_raw(65536 * i64::from(sequence)),
            y: SimFixed::from_raw(65536),
            hp: 100,
            speed: SimFixed::from_raw(196608),
            attack_damage: 10,
            attack_range: SimFixed::from_raw(655360),
            unit_def: 0,
            facing: 0,
        },
    )
}

/// 运行期真人席的普通输入命令。
fn noop(frame: u64, player: u8, sequence: u32) -> Command {
    Command::new(Frame::new(frame), player, sequence, CommandKind::Noop)
}

/// 冻结开局里唯一的 `SetAi` 命令；命令目标即 AI 席位。
fn set_ai() -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(0),
        SEAT_TWO,
        1,
        GameplayCommandKind::SetAi { enabled: true },
    )
}

/// 冻结开局的静态摆放与唯一 AI 席位指定命令。
fn opening_commands() -> (Vec<Command>, Vec<GameplayCommand>) {
    (
        vec![spawn(0, HUMAN_SEAT, 1), spawn(0, AI_SEAT, 2)],
        vec![set_ai()],
    )
}

/// 一帧的权威身份记录，供回放阶段逐帧比对。
struct Trace {
    frame: FrameCommands,
    hash: u64,
    snapshot: Snapshot,
}

/// 帧批不得携带 AI 决策命令：帧 0 只允许静态 `Spawn` 与唯一 `SetAi`，
/// 运行期只允许真人席普通输入命令（缺席端为空批）。
fn no_ai_decision_commands(frame: &FrameCommands) -> bool {
    for command in &frame.commands {
        if command.execute_frame.value() != frame.frame {
            return false;
        }
        let allowed = if frame.frame == 0 {
            matches!(command.kind, CommandKind::Spawn { .. })
                && (command.player_id == HUMAN_SEAT || command.player_id == AI_SEAT)
        } else {
            command.player_id == HUMAN_SEAT && matches!(command.kind, CommandKind::Noop)
        };
        if !allowed {
            return false;
        }
    }
    for command in &frame.gameplay {
        if command.execute_frame.value() != frame.frame {
            return false;
        }
        if frame.frame != 0
            || command.player_id != AI_SEAT
            || !matches!(command.kind, GameplayCommandKind::SetAi { enabled: true })
        {
            return false;
        }
    }
    frame.frame != 0 || frame.gameplay.len() == 1
}

/// canonical 载荷判据：解码结果等于冻结帧批、解码→再编码字节一致。
fn canonical_payload(bytes: &[u8], frame: &FrameCommands) -> bool {
    let Ok((commands, gameplay)) = decode_commands(bytes) else {
        return false;
    };
    if commands != frame.commands || gameplay != frame.gameplay {
        return false;
    }
    encode_commands(&commands, &gameplay)
        .map(|again| again == bytes)
        .unwrap_or(false)
}

/// canonical 帧批判据：两端字节一致、解码→再编码一致、无额外状态字节。
fn canonical_frame(frame: &FrameCommands, logged: &FrameCommands) -> bool {
    let (Ok(bytes), Ok(again)) = (
        encode_commands(&frame.commands, &frame.gameplay),
        encode_commands(&logged.commands, &logged.gameplay),
    ) else {
        return false;
    };
    bytes == again && canonical_payload(&bytes, frame)
}

/// 逐帧身份判据：状态哈希与快照同时等于同序列记录值。
fn trace_identity(hash: u64, snapshot: &Snapshot, trace: &Trace) -> bool {
    hash == trace.hash && snapshot == &trace.snapshot
}

/// 回放帧流判据：帧数与逐帧命令批都等于原始权威帧批。
fn frames_match_trace(frames: &[FrameCommands], trace: &[Trace]) -> bool {
    frames.len() == trace.len()
        && frames
            .iter()
            .zip(trace)
            .all(|(left, right)| left == &right.frame)
}

/// 同序列夹具：一个 Melee relay、一个生产会话、一个只读模拟端点与两份对局。
struct Harness {
    bus: SharedBus,
    relay: MeleeRelay<LoopbackTransport>,
    client: ClientSession<LoopbackTransport>,
    mirror: ClientSession<LoopbackTransport>,
    injector: LoopbackTransport,
    live: RtsMatch,
    mirror_sim: RtsMatch,
    opening: MeleeOpening,
    trace: Vec<Trace>,
}

impl Harness {
    fn new() -> Self {
        let bus = LoopbackBus::shared();
        let relay = MeleeRelay::with_deadline(LoopbackTransport::new(0, &bus), 1, 2, 90).unwrap();
        let client = ClientSession::with_melee(
            LoopbackTransport::new(CLIENT_ID, &bus),
            Endpoint::Loopback(0),
            99,
            0,
            2,
        );
        let mirror = ClientSession::new(
            LoopbackTransport::new(MIRROR_ID, &bus),
            Endpoint::Loopback(0),
            HUMAN_SEAT,
            0,
        );
        let injector = LoopbackTransport::new(INJECTOR_ID, &bus);
        let (commands, gameplay) = opening_commands();
        let batch = canonical_opening_batch(&commands, &gameplay).unwrap();
        let config = MeleeConfig::new(1).unwrap();
        let defs_hash = new_match().definitions().content_hash();
        let opening = MeleeOpening::new(defs_hash, CONTENT_HASH, SEED, config, batch).unwrap();
        Self {
            bus,
            relay,
            client,
            mirror,
            injector,
            live: new_match(),
            mirror_sim: new_match(),
            opening,
            trace: Vec::new(),
        }
    }

    /// 阶段一：令牌式席位授权 → join 计数达标 → 唯一 `start`。
    fn authorize_and_start(&mut self) -> Vec<(SessionToken, u8)> {
        assert_eq!(MAGIC, *b"W3N1", "reason=magic_mismatch");
        assert_eq!(HEADER_LEN, 25, "reason=header_len_changed");
        assert_eq!(PROTOCOL_VERSION, 24, "reason=protocol_version_changed");
        assert_eq!(SNAPSHOT_VERSION, 24, "reason=snapshot_version_changed");
        let authorized = self.relay.authorized_seats();
        assert_eq!(authorized.len(), 1, "reason=authorized_seat_count_mismatch");
        assert_eq!(authorized[0].1, HUMAN_SEAT, "reason=seat_mismatch");
        assert_eq!(self.relay.joined_count(), 0, "reason=join_count_not_zero");
        assert!(
            !self.relay.start_permitted(),
            "reason=start_permitted_too_early"
        );
        assert!(self.relay.log().is_empty(), "reason=broadcast_before_start");
        assert_eq!(self.relay.server_turn_tick(), 0, "reason=tick_before_start");

        let error = self.relay.start().unwrap_err().to_string();
        assert!(error.contains("start before all humans joined"), "{error}");
        assert!(error.contains("joined=0"), "{error}");
        assert!(error.contains("expected=1"), "{error}");

        self.client.send_melee_hello().unwrap();
        self.relay.poll().unwrap();
        self.client.poll().unwrap();
        assert_eq!(
            self.client.player_id(),
            HUMAN_SEAT,
            "reason=seat_binding_failed"
        );
        assert_eq!(
            self.relay.session_token(&Endpoint::Loopback(CLIENT_ID)),
            Some(authorized[0].0),
            "reason=session_token_not_bound"
        );
        assert_eq!(self.relay.permitted_slot(authorized[0].0), Some(HUMAN_SEAT));
        assert_eq!(self.relay.joined_count(), 1, "reason=join_count_mismatch");
        assert!(
            self.relay.start_permitted(),
            "reason=start_gate_not_reached"
        );
        assert_eq!(self.relay.phase(), &MeleePhase::Starting);
        assert!(
            self.relay.log().is_empty(),
            "reason=broadcast_before_frame_zero"
        );
        // join 计数达标时已自动 start；重复 start 必须显式失败。
        let error = self.relay.start().unwrap_err().to_string();
        assert!(error.contains("duplicate start"), "{error}");
        authorized
    }

    /// 阶段二：全部 Ready 同源 + 帧 0 唯一封存，AI 席位由冻结开局目标指定。
    fn seal_unique_frame_zero(&mut self, authorized: &[(SessionToken, u8)]) {
        self.client.verify_opening(&self.opening).unwrap();
        let claim = ReadyClaim::new(HUMAN_SEAT, self.opening.clone()).unwrap();
        self.client.send_ready(&claim).unwrap();
        self.relay.poll().unwrap();
        let (commands, gameplay) = opening_commands();
        self.client.submit_input(0, &commands, &gameplay).unwrap();
        self.relay.poll().unwrap();
        assert_eq!(self.relay.phase(), &MeleePhase::Running);
        assert_eq!(
            self.relay.current_frame(),
            1,
            "reason=frame_zero_not_sealed"
        );
        assert_eq!(self.relay.log().len(), 1, "reason=frame_zero_sealed_twice");
        assert_eq!(
            self.relay.server_turn_tick(),
            1,
            "reason=turn_tick_mismatch"
        );
        assert_eq!(
            self.relay.authorized_seats(),
            authorized,
            "reason=seat_table_changed"
        );

        let logged = self.relay.log().from_frame(0);
        assert_eq!(logged.len(), 1, "reason=frame_zero_missing");
        let opening = &logged[0];
        assert_eq!(opening.gameplay.len(), 1, "reason=set_ai_count_mismatch");
        assert_eq!(
            opening.gameplay[0].player_id, AI_SEAT,
            "reason=ai_target_mismatch"
        );
        assert_eq!(self.relay.config().ai_target(), Some(AI_SEAT));
        assert_eq!(SEAT_TWO, AI_SEAT, "reason=ai_seat_constant_changed");
        assert!(
            no_ai_decision_commands(opening),
            "reason=ai_decision_in_opening"
        );
        self.apply_next(0, opening);
        let snapshot = &self.trace[0].snapshot;
        assert_eq!(
            snapshot.gameplay.ai.target,
            Some(AI_SEAT),
            "reason=ai_state_target_missing"
        );
        assert_eq!(
            snapshot.gameplay.ai.next_decision_frame, AI_DECISION_FRAME,
            "reason=ai_initial_decision_frame_mismatch"
        );
    }

    /// 阶段三：按帧收集真人输入、截止后广播唯一冻结帧批。
    fn broadcast_frame(&mut self, frame: u64) {
        let input = vec![noop(frame, HUMAN_SEAT, frame as u32 + 100)];
        self.client.submit_input(frame, &input, &[]).unwrap();
        self.relay.poll().unwrap();
        assert_eq!(
            self.relay.current_frame(),
            frame,
            "reason=arrival_closed_frame"
        );
        self.relay.tick().unwrap();
        assert_eq!(
            self.relay.current_frame(),
            frame,
            "reason=deadline_not_reached"
        );
        self.relay.tick().unwrap();
        assert_eq!(
            self.relay.current_frame(),
            frame + 1,
            "reason=frame_not_closed"
        );
        let logged = self.relay.log().from_frame(frame);
        assert_eq!(
            logged.len(),
            1,
            "reason=frame_batch_not_unique frame={frame}"
        );
        assert_eq!(
            logged[0].commands, input,
            "reason=stable_input_missing frame={frame}"
        );
        self.apply_next(frame, &logged[0]);
        assert_eq!(
            self.relay.server_turn_tick(),
            frame + 1,
            "reason=server_tick_not_frame_bound frame={frame}"
        );
    }

    /// 阶段四前半：短暂断线期间服务器仍按整数帧关闭并广播缺席端空批。
    fn close_offline_frames(&mut self) {
        self.bus.borrow_mut().disconnect(CLIENT_ID);
        for frame in DISCONNECT_FROM..=DISCONNECT_TO {
            assert_eq!(
                self.relay.current_frame(),
                frame,
                "reason=frame_order_shifted"
            );
            self.relay.tick().unwrap();
            self.relay.tick().unwrap();
            assert_eq!(
                self.relay.current_frame(),
                frame + 1,
                "reason=offline_frame_not_closed"
            );
            let logged = self.relay.log().from_frame(frame);
            assert_eq!(
                logged.len(),
                1,
                "reason=offline_batch_not_unique frame={frame}"
            );
            assert!(
                logged[0].commands.is_empty(),
                "reason=absent_input_fabricated frame={frame}"
            );
            assert!(
                logged[0].gameplay.is_empty(),
                "reason=ai_decision_fabricated frame={frame}"
            );
        }
        assert_eq!(self.client.scheduler().next_applied_frame(), None);
        assert_eq!(self.client.reconnect().cursor().next_frame, DISCONNECT_FROM);
    }

    /// 阶段四后半：以首个未成功应用帧补发，追帧游标只按成功应用推进。
    fn catch_up(&mut self) {
        self.bus.borrow_mut().reconnect(CLIENT_ID);
        self.client.request_resync().unwrap();
        self.relay.poll().unwrap();
        self.client.poll().unwrap();
        assert_eq!(self.client.reconnect().phase(), ReconnectPhase::Healthy);
        let replayed = self.relay.log().from_frame(DISCONNECT_FROM);
        assert_eq!(
            replayed.iter().map(|frame| frame.frame).collect::<Vec<_>>(),
            (DISCONNECT_FROM..=DISCONNECT_TO).collect::<Vec<_>>(),
            "reason=resync_start_frame_mismatch"
        );
        for frame in &replayed {
            self.apply_next(frame.frame, frame);
        }
        assert_eq!(
            self.client.reconnect().cursor().next_frame,
            DISCONNECT_TO + 1
        );
        assert!(
            self.client.queued_frames().is_empty(),
            "reason=unapplied_frames_remain"
        );
        assert_eq!(self.client.scheduler().next_applied_frame(), None);
    }

    /// 只读模拟端点接收同一冻结帧批副本，仍走生产 `ClientSession` 收包接缝。
    fn feed_mirror(&mut self, frame: &FrameCommands) {
        let payload = encode_commands(&frame.commands, &frame.gameplay).unwrap();
        // 高 sequence 与 relay 下行序列隔离，副本不参与任何权威命令制作。
        let packet = Packet::new(
            PacketKind::Frame,
            0,
            1000 + frame.frame as u32,
            frame.frame,
            payload.clone(),
        );
        let bytes = packet.encode().unwrap();
        assert_eq!(
            bytes.len(),
            HEADER_LEN + payload.len(),
            "reason=w3n1_header_len_changed"
        );
        assert_eq!(&bytes[..4], &MAGIC, "reason=w3n1_magic_changed");
        assert_eq!(bytes[4], PROTOCOL_VERSION, "reason=w3n1_version_changed");
        self.injector
            .send(&Endpoint::Loopback(MIRROR_ID), &bytes)
            .unwrap();
        self.mirror.poll().unwrap();
    }

    /// 两端经 `pop_ready()` → `apply_frame()` → `confirm_applied()` 推进一帧。
    fn apply_next(&mut self, frame: u64, authoritative: &FrameCommands) {
        self.feed_mirror(authoritative);
        self.client.poll().unwrap();
        let live_frame = self.client.pop_ready().expect("reason=live_frame_missing");
        let mirror_frame = self
            .mirror
            .pop_ready()
            .expect("reason=mirror_frame_missing");
        assert_eq!(live_frame.frame, frame, "reason=live_frame_number_mismatch");
        assert_eq!(
            mirror_frame.frame, frame,
            "reason=mirror_frame_number_mismatch"
        );
        assert_eq!(
            live_frame, *authoritative,
            "reason=live_frame_not_authoritative"
        );
        assert_eq!(
            mirror_frame, *authoritative,
            "reason=mirror_frame_not_authoritative"
        );
        assert!(
            canonical_frame(&live_frame, authoritative),
            "reason=canonical_live_mismatch"
        );
        assert!(
            canonical_frame(&mirror_frame, authoritative),
            "reason=canonical_mirror_mismatch"
        );
        assert!(
            no_ai_decision_commands(&live_frame),
            "reason=ai_decision_on_wire frame={frame}"
        );

        let hash_live =
            apply_frame(&mut self.live, &live_frame.commands, &live_frame.gameplay).unwrap();
        let hash_mirror = apply_frame(
            &mut self.mirror_sim,
            &mirror_frame.commands,
            &mirror_frame.gameplay,
        )
        .unwrap();
        self.client.confirm_applied(frame).unwrap();
        self.mirror.confirm_applied(frame).unwrap();
        assert_eq!(
            hash_live, hash_mirror,
            "reason=state_hash_diverged frame={frame}"
        );
        let snapshot_live = self.live.capture_snapshot();
        let snapshot_mirror = self.mirror_sim.capture_snapshot();
        assert_eq!(
            snapshot_live, snapshot_mirror,
            "reason=capture_snapshot_diverged frame={frame}"
        );
        assert_eq!(
            self.live.first_difference(&self.mirror_sim),
            None,
            "reason=first_difference_not_none frame={frame}"
        );
        assert_eq!(
            self.live.read_view().tick,
            frame + 1,
            "reason=step_count_mismatch frame={frame}"
        );
        // 追帧阶段服务器已关闭更多帧，节奏计数只反映已广播冻结帧批数，
        // 不因客户端补发应用而回退，也不额外驱动 `step()`。
        assert!(
            self.relay.server_turn_tick() >= frame + 1,
            "reason=server_tick_behind_broadcast frame={frame}"
        );
        assert_eq!(self.client.reconnect().cursor().next_frame, frame + 1);
        self.trace.push(Trace {
            frame: authoritative.clone(),
            hash: hash_live,
            snapshot: snapshot_live,
        });
    }

    /// AI 三口径核对：席位由冻结开局指定、各端 `run_ai` 重算、不入 `CommandBatch`。
    fn verify_ai_recomputation(&self) {
        for (index, trace) in self.trace.iter().enumerate() {
            let snapshot = &trace.snapshot;
            assert_eq!(
                snapshot.gameplay.ai.target,
                Some(AI_SEAT),
                "reason=ai_target_mismatch frame={index}"
            );
            assert_eq!(
                snapshot.gameplay.ai.decision_period, 10,
                "reason=ai_period_mismatch frame={index}"
            );
            let expected_next = if (index as u64) < AI_DECISION_FRAME {
                AI_DECISION_FRAME
            } else {
                AI_DECISION_FRAME + AI_DECISION_PERIOD
            };
            assert_eq!(
                snapshot.gameplay.ai.next_decision_frame, expected_next,
                "reason=run_ai_not_recomputed frame={index}"
            );
            assert!(
                no_ai_decision_commands(&trace.frame),
                "reason=ai_decision_on_wire frame={index}"
            );
            assert_eq!(
                snapshot.version, SNAPSHOT_VERSION,
                "reason=snapshot_version_changed frame={index}"
            );
            assert_eq!(
                snapshot.seed, SEED,
                "reason=snapshot_seed_changed frame={index}"
            );
            assert_eq!(
                snapshot.content_hash, CONTENT_HASH,
                "reason=content_hash_changed frame={index}"
            );
            assert_eq!(
                snapshot.defs_hash, self.opening.defs_hash,
                "reason=defs_hash_changed frame={index}"
            );
            assert_eq!(
                snapshot.tick,
                index as u64 + 1,
                "reason=snapshot_tick_mismatch frame={index}"
            );
        }
    }

    /// 阶段五：回放加载走独立 protobuf 帧批载体 + `apply_frame`，不注入会话帧流。
    fn load_replay(&mut self) {
        let frames: Vec<FrameCommands> =
            self.trace.iter().map(|trace| trace.frame.clone()).collect();
        let bytes = payload_resync_replay(&frames).unwrap();
        assert_eq!(
            payload_resync_replay(&frames).unwrap(),
            bytes,
            "reason=replay_encoding_not_deterministic"
        );
        let decoded = parse_resync_replay(&bytes).unwrap();
        assert!(
            frames_match_trace(&decoded, &self.trace),
            "reason=replay_frames_mismatch"
        );
        assert!(decoded.windows(2).all(|pair| pair[0].frame < pair[1].frame));
        // 元断言：缺一帧的退化录像必被帧流判据检出，判据非恒真。
        let mut degenerate = decoded.clone();
        degenerate.remove(3);
        assert!(
            !frames_match_trace(&degenerate, &self.trace),
            "reason=degenerate_replay_accepted"
        );

        let mut replay_sim = new_match();
        assert_eq!(
            replay_sim.definitions().content_hash(),
            self.opening.defs_hash
        );
        assert_eq!(
            replay_sim.config(),
            config(),
            "reason=replay_config_mismatch"
        );
        let cursor_before = self.client.reconnect().cursor().next_frame;
        for (index, frame) in decoded.iter().enumerate() {
            assert_eq!(
                frame.frame, index as u64,
                "reason=replay_frame_mismatch index={index}"
            );
            let hash = apply_frame(&mut replay_sim, &frame.commands, &frame.gameplay).unwrap();
            let snapshot = replay_sim.capture_snapshot();
            assert!(
                trace_identity(hash, &snapshot, &self.trace[index]),
                "reason=replay_hash_or_snapshot_diverged frame={}",
                frame.frame
            );
        }
        assert_eq!(
            replay_sim.compute_state_hash(),
            self.live.compute_state_hash()
        );
        assert_eq!(replay_sim.capture_snapshot(), self.live.capture_snapshot());
        assert_eq!(
            replay_sim.first_difference(&self.live),
            None,
            "reason=replay_first_difference"
        );
        // 回放没有向 `ClientSession` 帧流注入任何帧，游标不动。
        assert_eq!(
            self.client.poll().unwrap(),
            0,
            "reason=replay_injected_frame_stream"
        );
        assert!(
            self.client.queued_frames().is_empty(),
            "reason=replay_queued_frames"
        );
        assert_eq!(self.client.reconnect().cursor().next_frame, cursor_before);
        assert_eq!(self.client.scheduler().next_applied_frame(), None);
    }

    /// 收尾：唯一帧编排、零新增权威字段与内容身份敏感性的反例元断言。
    fn final_invariants(&self) {
        assert_eq!(
            self.trace.len() as u64,
            LAST_FRAME + 1,
            "reason=trace_len_mismatch"
        );
        assert_eq!(
            self.relay.log().len() as u64,
            LAST_FRAME + 1,
            "reason=log_len_mismatch"
        );
        assert_eq!(
            self.live.read_view().tick,
            LAST_FRAME + 1,
            "reason=final_step_count_mismatch"
        );
        assert_eq!(
            self.relay.server_turn_tick(),
            LAST_FRAME + 1,
            "reason=final_tick_mismatch"
        );
        assert_eq!(
            self.relay.current_frame(),
            LAST_FRAME + 1,
            "reason=final_frame_mismatch"
        );
        assert_eq!(self.relay.phase(), &MeleePhase::Running);
        assert_eq!(self.client.reconnect().phase(), ReconnectPhase::Healthy);
        assert_eq!(self.client.reconnect().cursor().next_frame, LAST_FRAME + 1);
        assert!(
            self.client.queued_frames().is_empty(),
            "reason=final_queued_frames"
        );
        assert_eq!(
            self.live.compute_state_hash(),
            self.mirror_sim.compute_state_hash()
        );
        assert_eq!(self.live.first_difference(&self.mirror_sim), None);

        let last = &self.trace[LAST_FRAME as usize];
        assert!(trace_identity(last.hash, &last.snapshot, last));
        assert!(
            !trace_identity(last.hash ^ 0xff, &last.snapshot, last),
            "reason=hash_criterion_vacuous"
        );
        let mut tampered = last.snapshot.clone();
        tampered.tick += 1;
        assert!(
            !trace_identity(last.hash, &tampered, last),
            "reason=snapshot_criterion_vacuous"
        );

        // 元断言：把内核 `run_ai` 的内部 `Gather` 塞进联机帧批，判据必验红。
        let mut injected = last.frame.clone();
        injected.gameplay.push(GameplayCommand::new(
            Frame::new(LAST_FRAME),
            AI_SEAT,
            9000,
            GameplayCommandKind::Gather {
                unit: EntityId::new(2).unwrap(),
                mine: EntityId::NONE,
            },
        ));
        assert!(
            !no_ai_decision_commands(&injected),
            "reason=ai_criterion_vacuous"
        );
        // 元断言：把状态哨兵字节塞进冻结帧批，canonical 判据必验红。
        let canonical = encode_commands(&last.frame.commands, &last.frame.gameplay).unwrap();
        assert!(
            canonical_payload(&canonical, &last.frame),
            "reason=canonical_payload_failed"
        );
        let mut state_bytes = canonical.clone();
        state_bytes.extend_from_slice(&[0xde, 0xad]);
        assert!(
            !canonical_payload(&state_bytes, &last.frame),
            "reason=canonical_criterion_vacuous"
        );
    }
}

/// 授权 → `start` → 唯一帧 0 → 按帧广播 → 重连追帧 → 回放加载同序列判据。
#[test]
fn m7_closure_sequence_matches_hashes_snapshots_and_first_difference() {
    let mut harness = Harness::new();
    let authorized = harness.authorize_and_start();
    harness.seal_unique_frame_zero(&authorized);
    for frame in 1..DISCONNECT_FROM {
        harness.broadcast_frame(frame);
    }
    harness.close_offline_frames();
    harness.catch_up();
    for frame in DISCONNECT_TO + 1..=LAST_FRAME {
        harness.broadcast_frame(frame);
    }
    harness.verify_ai_recomputation();
    harness.load_replay();
    harness.final_invariants();
}
