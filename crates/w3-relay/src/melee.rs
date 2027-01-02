//! 显式 Melee Relay：登记 / 等 Ready 与候选开局 → 一次封存帧 0 → 运行。
//!
//! 本继电器按 Warsmash 式专用服务器角色组织生命周期：会话令牌式席位
//! 授权（`sessionToken` 语义）、`join` 计数 → `start` 门槛、按帧收集各端
//! 输入并广播冻结帧批、`currentTurnTick` 式服务器侧节奏计数。令牌 / 席位 /
//! 节奏计数都是服务器会话元数据，不进线格式、不进模拟权威状态、哈希或快照。
//! Relay 只持有席位 / 帧权威与不可变命令日志，不加载地图、不持有
//! `RtsMatch`、不推进模拟、不成为第二状态所有者；墙钟只给启动失败上界，
//! 不驱动帧序。帧 0 只在所有确认同源、完整批匹配、角色合法时封存一次，
//! 且先写 `CommandLog` 再广播；运行期按有界帧窗口与稳定命令键收集独立命令，
//! 迟到输入在 relay 统一钳制到当前收集帧，越界未来帧明确拒绝。

use std::collections::BTreeMap;

use w3_core::{Command, GameplayCommand};
use w3_net::frame::{stabilize, stabilize_gameplay};
use w3_net::melee::{
    CommandEntry, CommandKey, DEFAULT_STARTUP_DEADLINE_TICKS, MELEE_MODE, MeleeConfig,
    OBSERVER_SEAT, OBSERVER_TOKEN, RUNTIME_FRAME_WINDOW, ReadyClaim, SEAT_ONE,
    canonical_opening_batch, check_single_packet_budget, parse_melee_hello, parse_ready,
    payload_welcome_melee, remap_runtime_batch_frame, validate_opening_batch,
    validate_runtime_batch,
};
use w3_net::packet::{
    FrameCommands, Packet, PacketKind, decode_commands, encode_commands, parse_ack,
    parse_resync_request, payload_reject,
};
use w3_net::transport::{Endpoint, Transport};
use w3_net::{NetError, ReliableSender, ack_packet, resync_replay_packet};

use crate::{CommandLog, Lobby, RelayError};

/// 服务器签发的会话令牌（`sessionToken` 语义）：绑定唯一授权席位，
/// 只作会话元数据，不进 `W3N1` 线格式、不进模拟权威状态 / 哈希 / 快照。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SessionToken(u64);

impl SessionToken {
    /// 令牌的定宽数值，只用于结构化诊断输出。
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Melee 对局阶段。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MeleePhase {
    /// 登记 / 等 Ready 与候选开局，未封存帧 0。
    Starting,
    /// 帧 0 已唯一封存，运行期从帧 1 开始。
    Running,
    /// 确认冲突 / 启动期限到达 / 非法输入，以结构化英文原因终止。
    Failed { reason: String },
}

/// 单一目标帧的独立命令缓存；键为当前稳定命令键（含固定类别）。
#[derive(Default)]
struct FrameCollector {
    entries: BTreeMap<CommandKey, (Vec<u8>, CommandEntry)>,
}

impl FrameCollector {
    /// 整批先校验、再写缓存；同键等同重传幂等，同键不同内容明确拒绝。
    fn merge(&mut self, batch: Vec<CommandEntry>) -> Result<(), NetError> {
        let mut incoming: BTreeMap<CommandKey, Vec<u8>> = BTreeMap::new();
        for entry in &batch {
            let key = entry.key();
            let bytes = entry.canonical_bytes()?;
            if let Some(existing) = incoming.get(&key) {
                if existing != &bytes {
                    return Err(NetError::Session(format!(
                        "command key conflict inside batch: key={key:?}"
                    )));
                }
                continue;
            }
            if let Some((existing, _)) = self.entries.get(&key) {
                if existing != &bytes {
                    return Err(NetError::Session(format!(
                        "command key conflict with accepted candidate: key={key:?}"
                    )));
                }
                continue;
            }
            incoming.insert(key, bytes);
        }
        // 全部校验通过后才写缓存，不在部分失败后留下半批。
        for entry in batch {
            let key = entry.key();
            let bytes = entry.canonical_bytes()?;
            if !self.entries.contains_key(&key) {
                self.entries.insert(key, (bytes, entry));
            }
        }
        Ok(())
    }

    fn take(&mut self) -> (Vec<Command>, Vec<GameplayCommand>) {
        let mut commands = Vec::new();
        let mut gameplay = Vec::new();
        for (_, (_, entry)) in std::mem::take(&mut self.entries) {
            match entry {
                CommandEntry::Simulation(command) => commands.push(command),
                CommandEntry::Gameplay(command) => gameplay.push(command),
            }
        }
        stabilize(&mut commands);
        stabilize_gameplay(&mut gameplay);
        (commands, gameplay)
    }

    fn len(&self) -> usize {
        self.entries.len()
    }
}

/// 显式 Melee Relay 主体。
pub struct MeleeRelay<T: Transport> {
    transport: T,
    config: MeleeConfig,
    lobby: Lobby,
    phase: MeleePhase,
    downlink: BTreeMap<u8, ReliableSender>,
    log: CommandLog,
    /// 各真人已接受的 Ready 确认（等同重传幂等、冲突不覆盖）。
    readies: BTreeMap<u8, ReadyClaim>,
    /// 席 1 已登记原端点上行的唯一完整帧 0 候选。
    opening_candidate: Option<(Endpoint, FrameCommands)>,
    /// 运行期按目标帧暂存的有界窗口。
    runtime: BTreeMap<u64, FrameCollector>,
    current_frame: u64,
    runtime_waited: u64,
    timeout_ticks: u64,
    startup_ticks: u64,
    startup_deadline: u64,
    tick: u64,
    /// `sessionTokenToPermittedSlot` 语义：令牌 → 唯一授权席位（会话元数据）。
    permitted_slots: BTreeMap<SessionToken, u8>,
    /// 已被端点认领的令牌；未认领令牌按升序供新端点取用。
    claimed_tokens: BTreeMap<SessionToken, Endpoint>,
    /// 端点 → 已签发令牌（重连沿用，不新增授权）。
    endpoint_tokens: BTreeMap<Endpoint, SessionToken>,
    /// `joinGame` 计数：已取得授权席位的端点数（观战者不计入）。
    joined_count: usize,
    /// 零真人形态下已连入的观战者端点；观战者占会话但不占权威席。
    observer_endpoint: Option<Endpoint>,
    /// `startGame` 门槛：仅当 join 计数达标才置真；不改 `MeleePhase`、
    /// 不广播帧批，帧 0 唯一封存门仍由 `try_seal` 把守。
    start_permitted: bool,
    /// `currentTurnTick` 式服务器侧节奏计数：只随广播的冻结帧批递增，
    /// 不是模拟时钟，不驱动客户端 30 Hz 累加器或 `step()` 次数。
    server_turn_tick: u64,
}

impl<T: Transport> MeleeRelay<T> {
    /// `human_count` 为真人数（0 → 裁判观战 + `1=AI, 2=AI`；
    /// 1 → `1=真人, 2=AI`；2 → `1=真人, 2=真人`）。
    pub fn new(transport: T, human_count: u8, timeout_ticks: u64) -> Result<Self, RelayError> {
        Self::with_deadline(
            transport,
            human_count,
            timeout_ticks,
            DEFAULT_STARTUP_DEADLINE_TICKS,
        )
    }

    pub fn with_deadline(
        transport: T,
        human_count: u8,
        timeout_ticks: u64,
        startup_deadline: u64,
    ) -> Result<Self, RelayError> {
        let config = MeleeConfig::new(human_count)
            .map_err(|error| RelayError::Lobby(format!("invalid melee configuration: {error}")))?;
        // 每个真人席预授权一个会话令牌；令牌值等于席号，确定性且不含端点。
        let mut permitted_slots: BTreeMap<SessionToken, u8> = config
            .seats
            .iter()
            .copied()
            .filter(|&seat| config.is_human(seat))
            .map(|seat| (SessionToken(u64::from(seat)), seat))
            .collect();
        // 零真人形态无真人令牌，只签发一个观战令牌；观战席 0 不占权威席、
        // 不进 `seats` / `roles`，仅供房主裁判客户端收 Welcome 与上行开局批。
        if human_count == 0 {
            permitted_slots.insert(SessionToken(OBSERVER_TOKEN), OBSERVER_SEAT);
        }
        Ok(Self {
            transport,
            config,
            lobby: Lobby::with_capacity(human_count),
            phase: MeleePhase::Starting,
            downlink: BTreeMap::new(),
            log: CommandLog::default(),
            readies: BTreeMap::new(),
            opening_candidate: None,
            runtime: BTreeMap::new(),
            current_frame: 0,
            runtime_waited: 0,
            timeout_ticks: timeout_ticks.max(1),
            startup_ticks: 0,
            startup_deadline: startup_deadline.max(1),
            tick: 0,
            permitted_slots,
            claimed_tokens: BTreeMap::new(),
            endpoint_tokens: BTreeMap::new(),
            joined_count: 0,
            observer_endpoint: None,
            start_permitted: false,
            server_turn_tick: 0,
        })
    }

    pub fn config(&self) -> &MeleeConfig {
        &self.config
    }

    pub fn lobby(&self) -> &Lobby {
        &self.lobby
    }

    pub fn log(&self) -> &CommandLog {
        &self.log
    }

    pub fn phase(&self) -> &MeleePhase {
        &self.phase
    }

    pub fn current_frame(&self) -> u64 {
        self.current_frame
    }

    pub fn accepted_readies(&self) -> Vec<u8> {
        self.readies.keys().copied().collect()
    }

    pub fn has_opening_candidate(&self) -> bool {
        self.opening_candidate.is_some()
    }

    pub fn runtime_command_count(&self, frame: u64) -> usize {
        self.runtime.get(&frame).map_or(0, FrameCollector::len)
    }

    pub fn transport(&self) -> &T {
        &self.transport
    }

    /// 已授权的令牌 → 席位表快照（会话元数据，不含端点与权威状态）。
    pub fn authorized_seats(&self) -> Vec<(SessionToken, u8)> {
        self.permitted_slots
            .iter()
            .map(|(&token, &seat)| (token, seat))
            .collect()
    }

    /// 端点已签发的会话令牌；未授权端点返回 `None`。
    pub fn session_token(&self, endpoint: &Endpoint) -> Option<SessionToken> {
        self.endpoint_tokens.get(endpoint).copied()
    }

    /// 令牌绑定的唯一授权席位；未授权令牌返回 `None`。
    pub fn permitted_slot(&self, token: SessionToken) -> Option<u8> {
        self.permitted_slots.get(&token).copied()
    }

    /// `joinGame` 计数（已取得授权席位的端点数；观战者不计入）。
    pub fn joined_count(&self) -> usize {
        self.joined_count
    }

    /// 观战者是否已连入；零真人形态的 `startGame` 门槛判据之一。
    pub fn observer_joined(&self) -> bool {
        self.observer_endpoint.is_some()
    }

    /// `startGame` 门槛是否已达成。
    pub fn start_permitted(&self) -> bool {
        self.start_permitted
    }

    /// `currentTurnTick` 式服务器侧节奏计数；只反映已广播的冻结帧批数。
    pub fn server_turn_tick(&self) -> u64 {
        self.server_turn_tick
    }

    /// 帧 0 开局批的唯一上行席：零真人形态为观战席 0，其余形态仍为席 1。
    fn opening_sender_seat(&self) -> u8 {
        if self.config.human_count == 0 {
            OBSERVER_SEAT
        } else {
            SEAT_ONE
        }
    }

    /// `joinGame` 语义：端点凭授权令牌登记到唯一席位。
    /// 未授权令牌 / 重复 `join` / 满员后新端一律以英文结构化 `key=value`
    /// 原因显式失败，且不改变授权席位表与 `start` 条件；计数达标时自动
    /// 进入 `startGame` 门槛，但仍不广播运行期帧批。
    pub fn join(&mut self, endpoint: Endpoint, token: SessionToken) -> Result<u8, RelayError> {
        let Some(&permitted) = self.permitted_slots.get(&token) else {
            return Err(RelayError::Lobby(format!(
                "unauthorized session token: action=reject token={} permitted={}",
                token.value(),
                self.permitted_slots.len()
            )));
        };
        // 观战令牌分支：只在零真人形态合法，观战者占会话但不占权威席，
        // 不计入 `joined_count`、不授予 1..N 席；既有真人分支逐项不变。
        if permitted == OBSERVER_SEAT {
            let expected = usize::from(self.config.human_count);
            if expected != 0 || self.observer_endpoint.is_some() {
                return Err(RelayError::Lobby(format!(
                    "observer join rejected: action=reject token={} human_count={expected} observer_joined={}",
                    token.value(),
                    self.observer_endpoint.is_some()
                )));
            }
            if self.endpoint_tokens.contains_key(&endpoint) {
                return Err(RelayError::Lobby(format!(
                    "duplicate join: action=reject endpoint={endpoint:?} joined={} start_permitted={}",
                    self.joined_count, self.start_permitted
                )));
            }
            if let Some(claimed) = self.claimed_tokens.get(&token) {
                return Err(RelayError::Lobby(format!(
                    "session token already claimed: action=reject token={} endpoint={claimed:?}",
                    token.value()
                )));
            }
            let session_slot = self.lobby.join(endpoint.clone())?;
            self.claimed_tokens.insert(token, endpoint.clone());
            self.endpoint_tokens.insert(endpoint.clone(), token);
            self.observer_endpoint = Some(endpoint);
            self.downlink
                .entry(session_slot)
                .or_insert_with(|| ReliableSender::new(3));
            log::info!(target: "w3_relay", "observer joined: token={} seat={OBSERVER_SEAT} session_slot={session_slot} joined={} expected={expected}", token.value(), self.joined_count);
            self.start()?;
            return Ok(OBSERVER_SEAT);
        }
        if self.endpoint_tokens.contains_key(&endpoint) {
            return Err(RelayError::Lobby(format!(
                "duplicate join: action=reject endpoint={endpoint:?} joined={} start_permitted={}",
                self.joined_count, self.start_permitted
            )));
        }
        let expected = usize::from(self.config.human_count);
        if self.joined_count >= expected {
            return Err(RelayError::Lobby(format!(
                "lobby full: action=reject joined={} expected={expected} endpoint={endpoint:?}",
                self.joined_count
            )));
        }
        if let Some(claimed) = self.claimed_tokens.get(&token) {
            return Err(RelayError::Lobby(format!(
                "session token already claimed: action=reject token={} endpoint={claimed:?}",
                token.value()
            )));
        }
        let seat = self.lobby.join(endpoint.clone())?;
        if seat != permitted {
            return Err(RelayError::Lobby(format!(
                "permitted slot mismatch: action=reject token={} permitted={permitted} assigned={seat}",
                token.value()
            )));
        }
        self.claimed_tokens.insert(token, endpoint.clone());
        self.endpoint_tokens.insert(endpoint, token);
        self.joined_count += 1;
        self.downlink
            .entry(seat)
            .or_insert_with(|| ReliableSender::new(3));
        log::info!(target: "w3_relay", "join_game: token={} seat={seat} joined={} expected={expected}", token.value(), self.joined_count);
        if self.joined_count == expected {
            self.start()?;
        }
        Ok(seat)
    }

    /// `startGame` 语义：join 计数达到配置的预期真人数才允许 start；
    /// 零真人形态额外要求观战者已连入（`expected=0` 但会话不能为空）。
    /// 只置生命周期门槛并记录结构化日志，不改 `MeleePhase`、不封帧、
    /// 不广播运行期帧批；帧 0 仍由 `try_seal` 唯一封存。
    pub fn start(&mut self) -> Result<(), RelayError> {
        let expected = usize::from(self.config.human_count);
        if self.start_permitted {
            return Err(RelayError::Lobby(format!(
                "duplicate start: action=reject joined={} expected={expected}",
                self.joined_count
            )));
        }
        if expected == 0 && !self.observer_joined() {
            return Err(RelayError::Lobby(format!(
                "start before observer joined: action=reject joined={} expected={expected} observer_joined=false",
                self.joined_count
            )));
        }
        if self.joined_count != expected {
            return Err(RelayError::Lobby(format!(
                "start before all humans joined: action=reject joined={} expected={expected}",
                self.joined_count
            )));
        }
        self.start_permitted = true;
        log::info!(target: "w3_relay", "start_game: joined={} expected={} phase=starting frames_broadcast=0", self.joined_count, expected);
        Ok(())
    }

    /// 处理所有待收包；启动期在新确认 / 候选到达时尝试唯一封存。
    pub fn poll(&mut self) -> Result<usize, RelayError> {
        self.check_terminal()?;
        let mut handled = 0usize;
        while let Some((from, bytes)) = self.transport.recv()? {
            match Packet::decode(&bytes) {
                Ok(packet) => self.handle_packet(packet, from, &bytes)?,
                Err(NetError::VersionMismatch { .. }) => {
                    let reject = Packet::new(
                        PacketKind::Reject,
                        0,
                        0,
                        0,
                        payload_reject("protocol version mismatch"),
                    );
                    self.transport.send(&from, &reject.encode()?)?;
                }
                Err(error) => return Err(RelayError::Net(error)),
            }
            handled += 1;
        }
        self.try_seal()?;
        Ok(handled)
    }

    fn check_terminal(&self) -> Result<(), RelayError> {
        if let MeleePhase::Failed { reason } = &self.phase {
            return Err(RelayError::Lobby(format!(
                "melee session terminated: reason={reason}"
            )));
        }
        Ok(())
    }

    /// 以结构化英文原因终止该局，并向已登记端点发一次 Reject。
    fn fail(&mut self, reason: &str) -> Result<(), RelayError> {
        if matches!(self.phase, MeleePhase::Failed { .. }) {
            return Ok(());
        }
        self.phase = MeleePhase::Failed {
            reason: reason.to_owned(),
        };
        log::error!(target: "w3_relay", "melee session failed: reason={reason}");
        let reject = Packet::new(PacketKind::Reject, 0, 0, 0, payload_reject(reason)).encode()?;
        for seat in self.lobby.players() {
            if let Some(endpoint) = self.lobby.endpoint_for(seat) {
                self.transport.send(endpoint, &reject)?;
            }
        }
        Ok(())
    }

    fn handle_packet(
        &mut self,
        packet: Packet,
        from: Endpoint,
        raw: &[u8],
    ) -> Result<(), RelayError> {
        match packet.kind {
            PacketKind::Hello => self.handle_hello(packet, from)?,
            PacketKind::Ready => self.handle_ready(packet, from)?,
            PacketKind::Input => self.handle_input(packet, from)?,
            PacketKind::Ack => self.handle_ack(packet, from)?,
            PacketKind::Checksum => self.forward_checksum(from, raw)?,
            PacketKind::ResyncRequest => self.handle_resync(packet, from)?,
            PacketKind::Frame
            | PacketKind::Welcome
            | PacketKind::ResyncReplay
            | PacketKind::Reject => {
                log::warn!(target: "w3_relay", "unexpected downlink packet: kind={:?}", packet.kind);
            }
        }
        Ok(())
    }

    /// 按有效 Hello 首次到达顺序授权令牌；真人形态授真人席 1..N，
    /// 零真人形态授观战席 0；同端点重登返回原席。
    fn handle_hello(&mut self, packet: Packet, from: Endpoint) -> Result<(), RelayError> {
        if packet.payload.is_empty() {
            return self
                .fail("ordinary hello rejected by melee relay: action=explicit_mode_mismatch");
        }
        let mode = parse_melee_hello(&packet.payload).map_err(RelayError::Net)?;
        if mode != MELEE_MODE {
            return self.fail(&format!(
                "melee mode mismatch: expected={MELEE_MODE} found={mode}"
            ));
        }
        // 已授权端点重发 Hello（重传 / 重连）沿用原令牌与席位，不新增授权、
        // 不改 start 条件；重复 Hello 只回 Welcome，不产生第二次 join。
        let seat = if self.observer_endpoint.as_ref() == Some(&from) {
            log::debug!(target: "w3_relay", "duplicate hello relay: action=keep_original_seat endpoint={from:?} seat={OBSERVER_SEAT} joined={}", self.joined_count);
            OBSERVER_SEAT
        } else if let Some(seat) = self.lobby.player_for(&from) {
            log::debug!(target: "w3_relay", "duplicate hello relay: action=keep_original_seat endpoint={from:?} seat={seat} joined={}", self.joined_count);
            seat
        } else {
            // 新端点领取下一个未认领的预授权令牌；令牌即授权席位。
            let Some(token) = self
                .permitted_slots
                .keys()
                .find(|token| !self.claimed_tokens.contains_key(*token))
                .copied()
            else {
                // 满员后新端明确拒绝，不新增席、不重排已有端点。
                log::warn!(target: "w3_relay", "registration rejected: reason=lobby_full joined={} expected={} from={from:?}", self.joined_count, self.config.human_count);
                let reject = Packet::new(
                    PacketKind::Reject,
                    0,
                    0,
                    0,
                    payload_reject("melee lobby full"),
                );
                self.transport.send(&from, &reject.encode()?)?;
                return Ok(());
            };
            self.join(from.clone(), token)?
        };
        let welcome = Packet::new(
            PacketKind::Welcome,
            0,
            0,
            0,
            payload_welcome_melee(seat, self.current_frame, &self.config)
                .map_err(RelayError::Net)?,
        );
        self.transport.send(&from, &welcome.encode()?)?;
        Ok(())
    }

    /// Ready 可乱序 / 重发；等同重传无副作用，冲突不覆盖已接受确认。
    fn handle_ready(&mut self, packet: Packet, from: Endpoint) -> Result<(), RelayError> {
        let Some(seat) = self.registered_seat(&from, packet.sender, "ready")? else {
            return Ok(());
        };
        let claim = match parse_ready(&packet.payload) {
            Ok(claim) => claim,
            Err(error) => return self.fail(&format!("ready decode failed: error={error}")),
        };
        // 观战者上行开局批确认只在零真人形态合法；真人席仍必须 `is_human`，
        // 观战席不写入真人席表、不被当作真人就绪。
        let observer_ready = self.config.human_count == 0
            && self.observer_joined()
            && seat == OBSERVER_SEAT
            && claim.is_observer_claim()
            && claim.player_id == OBSERVER_SEAT;
        if !observer_ready && (claim.player_id != seat || !self.config.is_human(claim.player_id)) {
            return self.fail(&format!(
                "ready seat mismatch: endpoint={seat} claim={} sender={}",
                claim.player_id, packet.sender
            ));
        }
        if claim.opening.config != self.config {
            return self.fail(&format!(
                "ready config mismatch: seat={seat} human_count={}",
                claim.opening.config.human_count
            ));
        }
        if let Some(accepted) = self.readies.get(&seat) {
            if accepted != &claim {
                return self.fail(&format!("ready conflict: seat={seat} action=no_overwrite"));
            }
        } else if let Some((_, other)) = self.readies.iter().next() {
            if other.opening != claim.opening {
                return self.fail(&format!("opening summary mismatch: seat={seat}"));
            }
            self.readies.insert(seat, claim);
        } else {
            self.readies.insert(seat, claim);
        }
        self.send_ack(&from, packet.sequence, packet.frame)?;
        Ok(())
    }

    /// 帧 0 只从席 1 的已登记原端点经 `submit_input` 上行完整批；
    /// 运行期按目标帧暂存，迟到输入统一钳制到当前收集帧，越界未来帧拒绝。
    fn handle_input(&mut self, packet: Packet, from: Endpoint) -> Result<(), RelayError> {
        let Some(seat) = self.registered_seat(&from, packet.sender, "input")? else {
            return Ok(());
        };
        if packet.frame == 0 {
            return self.handle_opening_input(packet, from, seat);
        }
        self.handle_runtime_input(packet, from, seat)
    }

    fn handle_opening_input(
        &mut self,
        packet: Packet,
        from: Endpoint,
        seat: u8,
    ) -> Result<(), RelayError> {
        if matches!(self.phase, MeleePhase::Running) {
            // 帧 0 重复上行等同重传，不重复写日志 / 广播。
            self.send_ack(&from, packet.sequence, packet.frame)?;
            return Ok(());
        }
        if seat != self.opening_sender_seat() {
            return self.fail(&format!("opening batch is seat one only: seat={seat}"));
        }
        if let Err(error) = check_single_packet_budget(packet.payload.len()) {
            return self.fail(&format!("opening batch budget failed: error={error}"));
        }
        let (commands, gameplay) = match decode_commands(&packet.payload) {
            Ok(decoded) => decoded,
            Err(error) => return self.fail(&format!("opening batch decode failed: error={error}")),
        };
        if let Err(error) = validate_opening_batch(&packet.payload, &self.config) {
            return self.fail(&format!("opening batch validation failed: error={error}"));
        }
        let canonical = match canonical_opening_batch(&commands, &gameplay) {
            Ok(bytes) => bytes,
            Err(error) => {
                return self.fail(&format!("opening canonicalization failed: error={error}"));
            }
        };
        if canonical != packet.payload {
            return self.fail("opening batch is not canonical: action=reject_no_rebase");
        }
        let candidate = FrameCommands {
            frame: 0,
            commands,
            gameplay,
        };
        if let Some((endpoint, accepted)) = &self.opening_candidate {
            if endpoint != &from || accepted != &candidate {
                return self.fail("opening candidate conflict: action=no_overwrite");
            }
        } else {
            self.opening_candidate = Some((from.clone(), candidate));
        }
        self.send_ack(&from, packet.sequence, packet.frame)?;
        Ok(())
    }

    fn handle_runtime_input(
        &mut self,
        packet: Packet,
        from: Endpoint,
        seat: u8,
    ) -> Result<(), RelayError> {
        if !matches!(self.phase, MeleePhase::Running) {
            // 封帧前的常规输入不参与开局，也不按到达节拍封帧。
            log::warn!(target: "w3_relay", "runtime input before frame zero seal: frame={} seat={seat}", packet.frame);
            return Ok(());
        }
        // 观战者只上行帧 0 开局批，运行期不提交对局输入、不占权威席。
        if seat == OBSERVER_SEAT {
            return self.fail(&format!(
                "runtime input from observer rejected: action=read_only frame={} seat={seat}",
                packet.frame
            ));
        }
        let upper = self.current_frame.saturating_add(RUNTIME_FRAME_WINDOW - 1);
        if packet.frame > upper {
            // 越界未来帧直接拒绝，不写缓存、不改帧序；结构化英文警告。
            log::warn!(target: "w3_relay", "runtime input beyond frame window: action=reject_future frame={} current={} upper={upper} seat={seat}", packet.frame, self.current_frame);
            return Ok(());
        }
        // 仅迟到运行期输入钳制到当前收集帧；窗口内未来帧保持原目标帧。
        // 重映射只在 relay 发生一次，全部客户端收到一致的广播帧序列，
        // 不把命令挪到已关闭帧，也不改变帧编排顺序。
        let effective_frame = packet.frame.max(self.current_frame);
        if effective_frame != packet.frame {
            log::warn!(target: "w3_relay", "runtime input clamped to current frame: action=clamp_to_current frame={} effective_frame={} current={} upper={upper} seat={seat}", packet.frame, effective_frame, self.current_frame);
        }
        let (mut commands, mut gameplay) = match decode_commands(&packet.payload) {
            Ok(decoded) => decoded,
            Err(error) => return self.fail(&format!("runtime batch decode failed: error={error}")),
        };
        // 命令内部 execute_frame 与包头同步重映射，避免整批校验帧号不匹配。
        remap_runtime_batch_frame(packet.frame, effective_frame, &mut commands, &mut gameplay);
        let batch =
            match validate_runtime_batch(effective_frame, seat, &self.config, &commands, &gameplay)
            {
                Ok(batch) => batch,
                Err(error) => {
                    return self.fail(&format!("runtime batch validation failed: error={error}"));
                }
            };
        let collector = self.runtime.entry(effective_frame).or_default();
        if let Err(error) = collector.merge(batch) {
            return self.fail(&format!("runtime command conflict: error={error}"));
        }
        self.send_ack(&from, packet.sequence, effective_frame)?;
        Ok(())
    }

    /// 只按「所有确认同源 + 完整批匹配 + 角色合法」一次封存帧 0。
    fn try_seal(&mut self) -> Result<(), RelayError> {
        if !matches!(self.phase, MeleePhase::Starting) {
            return Ok(());
        }
        // join 计数未达预期真人数（startGame 门槛未达成）时不封帧、
        // 不广播；帧 0 唯一封存门仍以全部 Ready 同源与完整批匹配为准。
        if !self.start_permitted {
            return Ok(());
        }
        let mut expected: Vec<u8> = self
            .config
            .seats
            .iter()
            .copied()
            .filter(|&seat| self.config.is_human(seat))
            .collect();
        // 零真人形态唯一确认来自观战者；AI 席位一律不要求 Ready。
        if self.config.human_count == 0 {
            expected.push(OBSERVER_SEAT);
        }
        if self.readies.len() != expected.len()
            || expected.iter().any(|seat| !self.readies.contains_key(seat))
        {
            return Ok(());
        }
        let Some((endpoint, candidate)) = self.opening_candidate.clone() else {
            return Ok(());
        };
        let opening_seat = self.opening_sender_seat();
        if opening_seat == OBSERVER_SEAT {
            if self.observer_endpoint.as_ref() != Some(&endpoint) {
                return self.fail("opening endpoint is not the registered observer");
            }
        } else if self.lobby.player_for(&endpoint) != Some(SEAT_ONE) {
            return self.fail("opening endpoint is not registered seat one");
        }
        let Some(claim) = self.readies.get(&opening_seat).cloned() else {
            return self.fail(if opening_seat == OBSERVER_SEAT {
                "opening confirmation missing for observer"
            } else {
                "opening confirmation missing for seat one"
            });
        };
        let canonical = canonical_opening_batch(&candidate.commands, &candidate.gameplay)
            .map_err(RelayError::Net)?;
        check_single_packet_budget(canonical.len()).map_err(RelayError::Net)?;
        if canonical != claim.opening.batch {
            return self.fail("opening batch does not match ready summary");
        }
        if let Err(error) = validate_opening_batch(&canonical, &self.config) {
            return self.fail(&format!("opening role validation failed: error={error}"));
        }
        for (seat, other) in &self.readies {
            if other.opening != claim.opening {
                return self.fail(&format!("ready summaries diverge: seat={seat}"));
            }
        }
        // 先写 CommandLog 再广播；帧 0 只此一次，之后从帧 1 运行。
        self.log.record(candidate.clone());
        self.broadcast_frame(candidate)?;
        self.phase = MeleePhase::Running;
        self.current_frame = 1;
        self.runtime_waited = 0;
        self.runtime.clear();
        self.server_turn_tick = self.server_turn_tick.saturating_add(1);
        log::info!(target: "w3_relay", "melee frame zero sealed: human_count={} digest={:#x} server_turn_tick={}", self.config.human_count, claim.digest, self.server_turn_tick);
        Ok(())
    }

    /// 认证时钟 tick：启动期只累计独立期限；运行期按既有帧截止封存。
    /// 收齐人数或广播节拍不构成封帧条件。
    pub fn tick(&mut self) -> Result<(), RelayError> {
        self.check_terminal()?;
        self.tick += 1;
        if matches!(self.phase, MeleePhase::Starting) {
            self.startup_ticks += 1;
            if self.startup_ticks >= self.startup_deadline {
                self.fail(&format!(
                    "startup deadline reached: ticks={} deadline={} readies={} opening_candidate={}",
                    self.startup_ticks,
                    self.startup_deadline,
                    self.readies.len(),
                    self.opening_candidate.is_some()
                ))?;
                return self.check_terminal();
            }
            return Ok(());
        }
        self.runtime_waited += 1;
        if self.runtime_waited >= self.timeout_ticks {
            self.close_runtime_frame()?;
        }
        for (seat, sender) in &mut self.downlink {
            let Some(endpoint) = self.lobby.endpoint_for(*seat).cloned() else {
                continue;
            };
            for bytes in sender.tick(self.tick) {
                self.transport.send(&endpoint, &bytes)?;
            }
        }
        Ok(())
    }

    fn close_runtime_frame(&mut self) -> Result<(), RelayError> {
        let frame = self.current_frame;
        let (commands, gameplay) = self.runtime.remove(&frame).unwrap_or_default().take();
        let produced = FrameCommands {
            frame,
            commands,
            gameplay,
        };
        self.log.record(produced.clone());
        self.broadcast_frame(produced)?;
        self.current_frame += 1;
        self.runtime_waited = 0;
        // 关闭后迟到 / 越界包不挪帧，清掉已关闭帧的残留缓存。
        self.runtime
            .retain(|&candidate, _| candidate >= self.current_frame);
        self.server_turn_tick = self.server_turn_tick.saturating_add(1);
        Ok(())
    }

    fn broadcast_frame(&mut self, frame: FrameCommands) -> Result<(), RelayError> {
        // 只由帧 0 唯一封存门与运行期关帧接缝调用：start 门槛未达成或
        // 会话已失败时绝不广播；广播载荷只由输入命令编码，服务器不持有、
        // 不下发游戏状态，也不成为第二状态所有者。
        if !self.start_permitted || matches!(self.phase, MeleePhase::Failed { .. }) {
            return Err(RelayError::Lobby(format!(
                "frame broadcast before start: action=reject frame={} start_permitted={}",
                frame.frame, self.start_permitted
            )));
        }
        let payload = encode_commands(&frame.commands, &frame.gameplay)?;
        for seat in self.lobby.players() {
            let Some(endpoint) = self.lobby.endpoint_for(seat).cloned() else {
                continue;
            };
            let Some(sender) = self.downlink.get_mut(&seat) else {
                continue;
            };
            let packet = Packet::new(PacketKind::Frame, 0, 0, frame.frame, payload.clone());
            let (_, bytes) = sender.queue(packet)?;
            self.transport.send(&endpoint, &bytes)?;
        }
        Ok(())
    }

    fn handle_ack(&mut self, packet: Packet, from: Endpoint) -> Result<(), RelayError> {
        let sequence = parse_ack(&packet.payload)?;
        if let Some(seat) = self.lobby.player_for(&from) {
            if let Some(sender) = self.downlink.get_mut(&seat) {
                sender.on_ack(sequence);
            }
        } else {
            log::warn!(target: "w3_relay", "ack from unregistered endpoint: from={from:?}");
        }
        Ok(())
    }

    fn forward_checksum(&mut self, from: Endpoint, raw: &[u8]) -> Result<(), RelayError> {
        for seat in self.lobby.players() {
            if let Some(endpoint) = self.lobby.endpoint_for(seat) {
                if endpoint != &from {
                    self.transport.send(endpoint, raw)?;
                }
            }
        }
        Ok(())
    }

    /// 同端点恢复：验证原端点与请求席，按「首个未成功应用帧」补发，
    /// 不按当前广播帧重新定位；补发能力不足时明确失败、不截断历史。
    fn handle_resync(&mut self, packet: Packet, from: Endpoint) -> Result<(), RelayError> {
        let seat = if self.observer_endpoint.as_ref() == Some(&from) {
            OBSERVER_SEAT
        } else {
            let Some(seat) = self.lobby.player_for(&from) else {
                return self.fail("resync from unregistered original endpoint");
            };
            seat
        };
        let (requested_seat, from_frame) = parse_resync_request(&packet.payload)?;
        if requested_seat != seat || packet.sender != seat {
            return self.fail(&format!(
                "resync seat mismatch: endpoint={seat} requested={requested_seat} sender={}",
                packet.sender
            ));
        }
        let frames = self.log.from_frame(from_frame);
        let replay = resync_replay_packet(0, &frames).map_err(RelayError::Net)?;
        let bytes = replay.encode().map_err(RelayError::Net)?;
        if bytes.len() > w3_net::melee::MAX_UDP_PACKET_BYTES {
            return self.fail(&format!(
                "resync replay exceeds bounded capability: bytes={} from_frame={from_frame}",
                bytes.len()
            ));
        }
        self.transport.send(&from, &bytes)?;
        Ok(())
    }

    /// 登记端点与包 sender / 命令席同源校验；无身份返回 `None` 并明确警告。
    fn registered_seat(
        &self,
        from: &Endpoint,
        sender: u8,
        stage: &str,
    ) -> Result<Option<u8>, RelayError> {
        // 观战端点在 lobby 中占会话槽，但同源校验一律按观战席 0 判定，
        // 不把会话槽号误当成权威席、不授予对局输入权。
        let seat = if self.observer_endpoint.as_ref() == Some(from) {
            OBSERVER_SEAT
        } else {
            let Some(seat) = self.lobby.player_for(from) else {
                log::warn!(target: "w3_relay", "packet from unregistered endpoint: stage={stage} from={from:?}");
                return Ok(None);
            };
            seat
        };
        if sender != seat {
            log::warn!(target: "w3_relay", "sender does not match registered endpoint: stage={stage} seat={seat} sender={sender}");
            return Ok(None);
        }
        Ok(Some(seat))
    }

    fn send_ack(&mut self, from: &Endpoint, sequence: u32, frame: u64) -> Result<(), RelayError> {
        let ack = ack_packet(0, sequence, frame);
        self.transport.send(from, &ack.encode()?)?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "melee_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "server_lifecycle_tests.rs"]
mod server_lifecycle_tests;
