//! 客户端会话：把传输 / 可靠层 / 帧编排 / checksum / 重连串起来。
//!
//! 本结构**不持有** `RtsMatch`；权威状态由 app 层持有并调用
//! [`crate::frame::apply_frame`]。网络层只编排输入命令与校验值。
//!
//! v18 起调度游标与应用提交游标分离：`pop_ready()` 只取出冻结帧批，
//! `confirm_applied()` 在 `apply_frame` 成功后才追加已应用记录并推进
//! 游标；`fail_apply()` 保留该帧未提交，安全重试需显式 `recover_apply()`，
//! 不能安全恢复则 `terminate_apply()` 以结构化英文原因终止该局。
//!
//! [`FrameScheduler`] 与 [`ClientSession::pop_ready`] 共同承接
//! `GameTurnManager` / `QueuedMessage` 的「按帧 / turn 排队、本地追到才
//! 放行」语义：收包与排队都不推进模拟，放行只按连续整数帧号，
//! `apply_frame` 成功后才由 `confirm_applied()` 推进提交游标；
//! 不引入 delta / 墙钟 / 渲染帧率 / 浮点数值。

use std::collections::VecDeque;

use w3_core::{Command, GameplayCommand};

use crate::checksum::{ChecksumExchange, FrameChecksum};
use crate::error::NetError;
use crate::frame::{DEFAULT_INPUT_TIMEOUT_FRAMES, FrameScheduler};
use crate::melee::{
    MELEE_MODE, MeleeConfig, MeleeOpening, MeleeSeatBinding, ReadyClaim,
    check_single_packet_budget, payload_melee_hello, payload_ready, validate_opening_batch,
    validate_runtime_batch,
};
use crate::packet::{
    FrameCommands, Packet, PacketKind, decode_commands, encode_commands, parse_ack, parse_reject,
    parse_resync_replay, parse_welcome,
};
use crate::reconnect::{ReconnectController, SessionCursor, resync_request_packet};
use crate::reliable::{ReliableReceiver, ReliableSender, ack_packet};
use crate::transport::{Endpoint, Transport};

/// 一次帧批的应用状态；取出 / 入队 / ACK 都不冒充成功提交。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApplyStatus {
    /// 无在途帧批。
    Idle,
    /// 已 `pop_ready()` 但尚未确认成功应用。
    InFlight(u64),
    /// 应用失败、帧批保留未提交，等待安全重试或诊断终止。
    Failed { frame: u64, reason: String },
    /// 无法安全恢复，会话终止。
    Terminated { reason: String },
}

/// 一个联机客户端会话。
pub struct ClientSession<T: Transport> {
    transport: T,
    relay: Endpoint,
    player_id: u8,
    scheduler: FrameScheduler,
    checksums: ChecksumExchange,
    reconnect: ReconnectController,
    sender: ReliableSender,
    receiver: ReliableReceiver,
    ready: VecDeque<FrameCommands>,
    tick: u64,
    /// v18 Melee 身份绑定；`None` 为普通 Relay 路径。
    melee: Option<MeleeSeatBinding>,
    /// 是否已收到首个合法 Welcome（重复 Welcome 不 rebase、不清游标）。
    welcomed: bool,
    /// 已 `pop_ready()` 但尚未确认成功应用的帧号（调度游标，不冒充提交）。
    in_flight: VecDeque<u64>,
    /// 应用失败 / 终止态；失败时停止当次推进。
    apply_state: ApplyFailure,
}

/// 应用失败 / 终止的内部状态。
#[derive(Clone, Debug, PartialEq, Eq)]
enum ApplyFailure {
    None,
    Failed { frame: u64, reason: String },
    Terminated { reason: String },
}

impl<T: Transport> ClientSession<T> {
    pub fn new(transport: T, relay: Endpoint, player_id: u8, start_frame: u64) -> Self {
        Self::with_timeout(
            transport,
            relay,
            player_id,
            start_frame,
            DEFAULT_INPUT_TIMEOUT_FRAMES,
        )
    }

    pub fn with_timeout(
        transport: T,
        relay: Endpoint,
        player_id: u8,
        start_frame: u64,
        input_timeout: u64,
    ) -> Self {
        Self::build(
            transport,
            relay,
            player_id,
            start_frame,
            input_timeout,
            None,
        )
    }

    /// v18 Melee 会话：`label` 只作非权威 CLI 标签，本席由配置 Relay 的
    /// 合法 Welcome 授予；不建立第二个命令制作 / 应用入口。
    pub fn with_melee(
        transport: T,
        relay: Endpoint,
        label: u8,
        start_frame: u64,
        input_timeout: u64,
    ) -> Self {
        Self::build(
            transport,
            relay.clone(),
            label,
            start_frame,
            input_timeout,
            Some(MeleeSeatBinding::new(relay, label)),
        )
    }

    fn build(
        transport: T,
        relay: Endpoint,
        player_id: u8,
        start_frame: u64,
        input_timeout: u64,
        melee: Option<MeleeSeatBinding>,
    ) -> Self {
        Self {
            transport,
            relay,
            player_id,
            scheduler: FrameScheduler::new(start_frame, input_timeout),
            checksums: ChecksumExchange::new(),
            reconnect: ReconnectController::new(SessionCursor::new(player_id, start_frame)),
            sender: ReliableSender::new(3),
            receiver: ReliableReceiver::new(),
            ready: VecDeque::new(),
            tick: 0,
            melee,
            welcomed: false,
            in_flight: VecDeque::new(),
            apply_state: ApplyFailure::None,
        }
    }

    /// 已绑定的本席（Melee）；普通路径返回构造时的 `player_id`。
    pub fn player_id(&self) -> u8 {
        self.melee
            .as_ref()
            .and_then(MeleeSeatBinding::seat)
            .unwrap_or(self.player_id)
    }

    pub fn checksums(&self) -> &ChecksumExchange {
        &self.checksums
    }

    pub fn reconnect(&self) -> &ReconnectController {
        &self.reconnect
    }

    pub fn scheduler(&self) -> &FrameScheduler {
        &self.scheduler
    }

    /// 待应用队列里的帧号（升序只读诊断）；不推进任何游标。
    pub fn queued_frames(&self) -> Vec<u64> {
        self.ready.iter().map(|frame| frame.frame).collect()
    }

    pub fn transport(&self) -> &T {
        &self.transport
    }

    pub fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }

    pub fn melee(&self) -> Option<&MeleeSeatBinding> {
        self.melee.as_ref()
    }

    pub fn melee_config(&self) -> Option<&MeleeConfig> {
        self.melee.as_ref().and_then(MeleeSeatBinding::config)
    }

    pub fn apply_status(&self) -> ApplyStatus {
        match &self.apply_state {
            ApplyFailure::None => self
                .in_flight
                .front()
                .copied()
                .map_or(ApplyStatus::Idle, ApplyStatus::InFlight),
            ApplyFailure::Failed { frame, reason } => ApplyStatus::Failed {
                frame: *frame,
                reason: reason.clone(),
            },
            ApplyFailure::Terminated { reason } => ApplyStatus::Terminated {
                reason: reason.clone(),
            },
        }
    }

    /// 发送 Melee Hello（新控制消息，普通 Hello 保持空载荷）。
    pub fn send_melee_hello(&mut self) -> Result<(), NetError> {
        if self.melee.is_none() {
            return Err(NetError::Session(
                "melee hello requires a melee session".into(),
            ));
        }
        let packet = Packet::new(PacketKind::Hello, 0, 0, 0, payload_melee_hello(MELEE_MODE));
        self.transport.send(&self.relay, &packet.encode()?)?;
        Ok(())
    }

    /// 发送 Ready 确认；等同重传由同一会话的可靠序列承担。
    pub fn send_ready(&mut self, claim: &ReadyClaim) -> Result<(), NetError> {
        claim.validate()?;
        if self.player_id() != claim.player_id {
            return Err(NetError::Session(format!(
                "ready claim seat mismatch: session={} claim={}",
                self.player_id(),
                claim.player_id
            )));
        }
        let packet = Packet::new(
            PacketKind::Ready,
            claim.player_id,
            0,
            0,
            payload_ready(claim)?,
        );
        let (_, bytes) = self.sender.queue(packet)?;
        self.transport.send(&self.relay, &bytes)?;
        Ok(())
    }

    /// 席位 1 的客户端发送前核对本地开局摘要与单包预算。
    pub fn verify_opening(&self, opening: &MeleeOpening) -> Result<(), NetError> {
        let Some(config) = self.melee_config() else {
            return Err(NetError::Session(
                "opening verification requires melee welcome".into(),
            ));
        };
        if config != &opening.config {
            return Err(NetError::Session(
                "opening config differs from welcome".into(),
            ));
        }
        check_single_packet_budget(opening.batch.len())?;
        validate_opening_batch(&opening.batch, config)?;
        Ok(())
    }

    /// 发送本帧输入到 relay（走可靠队列，丢包会重传）。
    /// 普通命令与玩法命令同时上行到同一个 `CommandBatch`，MUST NOT
    /// 本地静默 `submit_gameplay_command`（否则两端命令流不一致导致 desync）。
    /// v18 Melee 路径额外校验已授权席、正确目标帧、开局例外与单包预算，
    /// 仍只走这一个 `submit_input` 制作 / 上行接缝。
    pub fn submit_input(
        &mut self,
        frame: u64,
        commands: &[Command],
        gameplay: &[GameplayCommand],
    ) -> Result<(), NetError> {
        let sender = self.player_id();
        if let Some(config) = self.melee_config().cloned() {
            let seat = self
                .melee
                .as_ref()
                .expect("melee config implies binding")
                .ensure_authenticated()?;
            if frame == 0 {
                // 零真人形态的开局批由观战者上行；既有真人形态仍只认席 1。
                let opening_seat = if config.human_count == 0 {
                    crate::melee::OBSERVER_SEAT
                } else {
                    crate::melee::SEAT_ONE
                };
                if seat != opening_seat {
                    return Err(NetError::Session(format!(
                        "opening batch is seat one only: seat={seat}"
                    )));
                }
                let bytes = encode_commands(commands, gameplay)?;
                check_single_packet_budget(bytes.len())?;
                validate_opening_batch(&bytes, &config)?;
            } else {
                validate_runtime_batch(frame, seat, &config, commands, gameplay)?;
            }
        }
        let packet = Packet::new(
            PacketKind::Input,
            sender,
            0,
            frame,
            encode_commands(commands, gameplay)?,
        );
        let (_, bytes) = self.sender.queue(packet)?;
        self.transport.send(&self.relay, &bytes)?;
        Ok(())
    }

    /// 上报本帧状态哈希（控制包，直接发送）。
    pub fn report_checksum(&mut self, frame: u64, hash: u64) -> Result<(), NetError> {
        self.checksums.record_local(frame, hash);
        let bytes = FrameChecksum::new(frame, hash)
            .packet(self.player_id(), 0)
            .encode()?;
        self.transport.send(&self.relay, &bytes)?;
        Ok(())
    }

    /// 轮询网络，处理所有待收包；返回当前待应用帧数。
    /// 连续未收到权威帧时累计缺帧等待，用于确定性超时判定。
    pub fn poll(&mut self) -> Result<usize, NetError> {
        let mut received_frames = false;
        while let Some((from, bytes)) = self.transport.recv()? {
            let packet = Packet::decode(&bytes)?;
            if matches!(packet.kind, PacketKind::Frame | PacketKind::ResyncReplay) {
                received_frames = true;
            }
            self.handle_packet(packet, from)?;
        }
        if !received_frames {
            self.scheduler.note_wait();
        }
        Ok(self.ready.len())
    }

    fn handle_packet(&mut self, packet: Packet, from: Endpoint) -> Result<(), NetError> {
        // 未认证首个 Welcome 前不信任身份；早到的 Frame 不应用也不跳 0。
        if self.melee.is_some()
            && matches!(packet.kind, PacketKind::Frame | PacketKind::ResyncReplay)
            && self
                .melee
                .as_ref()
                .and_then(|binding| binding.ensure_authenticated().ok())
                .is_none()
        {
            log::warn!(target: "w3_net", "frame before welcome: action=ignore_no_rebase frame={} kind={:?}", packet.frame, packet.kind);
            return Ok(());
        }
        match packet.kind {
            PacketKind::Ack => {
                let sequence = parse_ack(&packet.payload)?;
                self.sender.on_ack(sequence);
            }
            PacketKind::Frame => {
                let (is_new, sequence) = self.receiver.accept(packet.sequence);
                self.send_ack(sequence, &from)?;
                if is_new {
                    let (commands, gameplay) = decode_commands(&packet.payload)?;
                    self.scheduler.offer([FrameCommands {
                        frame: packet.frame,
                        commands,
                        gameplay,
                    }]);
                    self.drain_scheduler();
                }
            }
            PacketKind::ResyncReplay => {
                let frames = parse_resync_replay(&packet.payload)?;
                let plan = self.reconnect.plan_replay(&frames);
                self.scheduler.offer(plan);
                self.drain_scheduler();
                self.reconnect.finish_catch_up();
            }
            PacketKind::Checksum => {
                let checksum = FrameChecksum::from_packet(&packet)?;
                // 不一致会以 Err(Desync) 显式返回，绝不静默继续。
                self.checksums.record_remote(checksum)?;
            }
            PacketKind::Welcome => self.handle_welcome(packet, from)?,
            PacketKind::Reject => {
                return Err(NetError::Session(parse_reject(&packet.payload)?));
            }
            PacketKind::Hello
            | PacketKind::Input
            | PacketKind::Ready
            | PacketKind::ResyncRequest => {
                log::warn!(target: "w3_net", "unexpected uplink packet: kind={:?}", packet.kind);
            }
        }
        Ok(())
    }

    /// 普通入口保持既有 rebase 行为；Melee 只在首个合法 Welcome 绑定身份，
    /// 重复 Welcome 不 rebase、不清已建立的身份 / 游标。
    fn handle_welcome(&mut self, packet: Packet, from: Endpoint) -> Result<(), NetError> {
        if let Some(binding) = self.melee.as_mut() {
            binding.accept_welcome(&from, &packet.payload)?;
            if !self.welcomed {
                let seat = binding.ensure_authenticated()?;
                self.player_id = seat;
                self.reconnect.set_player_id(seat);
                self.welcomed = true;
            }
            return Ok(());
        }
        let (player_id, current_frame) = parse_welcome(&packet.payload)?;
        self.player_id = player_id;
        // 中途加入或 relay 已推进时，对齐帧基准，避免死等旧帧。
        self.scheduler.rebase(current_frame);
        Ok(())
    }

    fn send_ack(&mut self, sequence: u32, destination: &Endpoint) -> Result<(), NetError> {
        let bytes = ack_packet(self.player_id(), sequence, 0).encode()?;
        self.transport.send(destination, &bytes)?;
        Ok(())
    }

    /// 把调度器中连续就绪的帧全部移入待应用队列（不累计缺帧等待）。
    fn drain_scheduler(&mut self) {
        while let Some(frame) = self.scheduler.take_ready() {
            self.ready.push_back(frame);
        }
    }

    /// 取出下一帧待应用命令集（调度游标），**不**推进应用提交游标。
    /// 应用失败 / 终止时停止当次推进，不确认该帧。
    /// 待应用队列由 `drain_scheduler()` 只按连续整数帧号填充，故放行
    /// 序列恒为连续整数帧、重放不重复执行，与网络到达顺序无关。
    pub fn pop_ready(&mut self) -> Option<FrameCommands> {
        if !matches!(self.apply_state, ApplyFailure::None) {
            return None;
        }
        let frame = self.ready.pop_front()?;
        self.in_flight.push_back(frame.frame);
        Some(frame)
    }

    /// `apply_frame` 成功后调用：追加已应用记录并推进应用游标。
    pub fn confirm_applied(&mut self, frame: u64) -> Result<(), NetError> {
        if self.in_flight.front() != Some(&frame) {
            return Err(NetError::Session(format!(
                "confirm without in-flight application: frame={frame} status={:?}",
                self.apply_status()
            )));
        }
        self.scheduler.commit_applied(frame)?;
        self.reconnect.commit(frame);
        self.in_flight.pop_front();
        Ok(())
    }

    /// `apply_frame` 失败时调用：停止当次推进，该帧及后续已取出帧保留未提交。
    pub fn fail_apply(&mut self, frame: u64, reason: &str) -> Result<(), NetError> {
        if self.in_flight.front() != Some(&frame) {
            return Err(NetError::Session(format!(
                "fail without in-flight application: frame={frame} status={:?}",
                self.apply_status()
            )));
        }
        let requested = self
            .scheduler
            .next_applied_frame()
            .ok_or_else(|| NetError::Session("no unapplied frame".into()))?;
        if requested != frame {
            return Err(NetError::Session(format!(
                "failure frame is not the first unapplied frame: frame={frame} expected={requested}"
            )));
        }
        // 把已取出但未成功应用的帧按原序放回待应用队列，等待安全重试。
        let pending: Vec<u64> = self.in_flight.drain(..).collect();
        for candidate in pending.into_iter().rev() {
            let commands = self.scheduler.taken_frame(candidate).ok_or_else(|| {
                NetError::Session(format!(
                    "unapplied frame missing from scheduler: frame={candidate}"
                ))
            })?;
            self.ready.push_front(commands);
        }
        self.apply_state = ApplyFailure::Failed {
            frame,
            reason: reason.to_owned(),
        };
        Ok(())
    }

    /// 只有能从最后成功状态安全重试才恢复；否则终止并给出结构化诊断。
    pub fn recover_apply(&mut self) -> Result<(), NetError> {
        let ApplyFailure::Failed { frame, reason } = self.apply_state.clone() else {
            return Err(NetError::Session(format!(
                "recover requires a failed application: status={:?}",
                self.apply_status()
            )));
        };
        let safe = self
            .ready
            .front()
            .map(|frame_commands| frame_commands.frame)
            == Some(frame)
            && self.scheduler.next_applied_frame() == Some(frame)
            && self.scheduler.taken_frame(frame).is_some();
        if !safe {
            return self
                .terminate_apply(&format!("unsafe retry: frame={frame} prior_error={reason}"));
        }
        self.apply_state = ApplyFailure::None;
        Ok(())
    }

    /// 明确终止该局，不带部分入队的权威状态继续。
    pub fn terminate_apply(&mut self, reason: &str) -> Result<(), NetError> {
        self.apply_state = ApplyFailure::Terminated {
            reason: reason.to_owned(),
        };
        log::error!(target: "w3_net", "session terminated: reason={reason}");
        Err(NetError::Session(format!(
            "session terminated: reason={reason}"
        )))
    }

    /// 推进一个逻辑 tick：重传未确认包、累计缺帧等待；
    /// 返回是否超时（app 层据此发起重同步）。
    pub fn tick(&mut self) -> Result<bool, NetError> {
        self.tick += 1;
        for bytes in self.sender.tick(self.tick) {
            self.transport.send(&self.relay, &bytes)?;
        }
        Ok(self.scheduler.has_timed_out())
    }

    /// 发起重连请求（断线后由 app 层调用）；补发起点为首个未成功应用帧。
    pub fn request_resync(&mut self) -> Result<(), NetError> {
        self.reconnect.disconnect();
        self.reconnect.begin_catch_up();
        let cursor = self.reconnect.cursor();
        let bytes = resync_request_packet(self.player_id(), cursor).encode()?;
        self.transport.send(&self.relay, &bytes)?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;
