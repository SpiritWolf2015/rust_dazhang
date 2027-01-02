//! w3-relay：自建 lobby / 认证时钟 / 不可变命令流。
//!
//! relay 只广播玩家输入命令与帧号，不持有、不计算游戏状态；`w3-core`
//! 不依赖本 crate。帧包由 relay 的认证时钟关闭后广播，客户端按收到的
//! 帧包推进本地模拟，因此 relay 的节拍不进入客户端的确定性状态。
//! 版本不匹配明确拒绝（design 的 Risks，见 ADR 0001 自建服务边界）。
//! 上下行都走可靠发送队列：下行 Frame 按玩家独立确认与重传。

use std::collections::BTreeMap;

use thiserror::Error;
use w3_net::frame::FrameAssembler;
use w3_net::packet::{
    FrameCommands, Packet, PacketKind, decode_commands, encode_commands, parse_ack,
    parse_resync_request, payload_reject, payload_welcome,
};
use w3_net::transport::{Endpoint, Transport};
use w3_net::{NetError, ReliableSender, ack_packet, resync_replay_packet};

/// 显式 Melee Relay 状态机（P25 / v18）。
pub mod melee;

pub use melee::{MeleePhase, MeleeRelay, SessionToken};

/// relay 侧错误；错误文本一律英文。
#[derive(Debug, Error)]
pub enum RelayError {
    #[error("net error: {0}")]
    Net(#[from] NetError),
    #[error("lobby error: {0}")]
    Lobby(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

/// lobby：登记端点、分配稳定的 `player_id`（0 保留给 relay）。
#[derive(Default)]
pub struct Lobby {
    next_player_id: u8,
    players: BTreeMap<u8, Endpoint>,
    endpoints: BTreeMap<Endpoint, u8>,
    started: bool,
    /// v18 Melee 的冻结真人数上限；普通 Relay 为 `None`（行为不变）。
    capacity: Option<u8>,
}

impl Lobby {
    pub fn new() -> Self {
        Self {
            next_player_id: 1,
            ..Self::default()
        }
    }

    /// 显式 Melee 模式：按首次到达顺序最多授 `capacity` 个真人席。
    /// 零真人形态保留 1 个会话槽给观战者（房主裁判位）：观战者占会话
    /// 但不占权威席、不进 `MeleeConfig.seats` / `roles`、不提交对局输入。
    pub fn with_capacity(capacity: u8) -> Self {
        Self {
            capacity: Some(capacity.max(1)),
            ..Self::new()
        }
    }

    /// 加入或重连（同一端点幂等，保持身份不变）。
    pub fn join(&mut self, endpoint: Endpoint) -> Result<u8, RelayError> {
        if let Some(&player_id) = self.endpoints.get(&endpoint) {
            return Ok(player_id);
        }
        if let Some(capacity) = self.capacity {
            if self.players.len() >= usize::from(capacity) {
                return Err(RelayError::Lobby(format!(
                    "lobby full: capacity={capacity} registered={}",
                    self.players.len()
                )));
            }
        }
        let player_id = self.next_player_id;
        self.next_player_id = self
            .next_player_id
            .checked_add(1)
            .ok_or_else(|| RelayError::Lobby("player id exhausted".into()))?;
        self.players.insert(player_id, endpoint.clone());
        self.endpoints.insert(endpoint, player_id);
        Ok(player_id)
    }

    pub fn player_for(&self, endpoint: &Endpoint) -> Option<u8> {
        self.endpoints.get(endpoint).copied()
    }

    pub fn endpoint_for(&self, player_id: u8) -> Option<&Endpoint> {
        self.players.get(&player_id)
    }

    pub fn players(&self) -> Vec<u8> {
        self.players.keys().copied().collect()
    }

    pub fn start(&mut self) {
        self.started = true;
    }

    pub fn is_started(&self) -> bool {
        self.started
    }
}

/// 不可变命令流：每帧只记录一次，供断线重连补发。
#[derive(Default)]
pub struct CommandLog {
    frames: BTreeMap<u64, FrameCommands>,
}

impl CommandLog {
    /// 已存在同帧则忽略，保证命令流不可变。
    pub fn record(&mut self, frame: FrameCommands) {
        self.frames.entry(frame.frame).or_insert(frame);
    }

    /// 从 `from_frame` 起（含）按帧号顺序返回补发帧。
    pub fn from_frame(&self, from_frame: u64) -> Vec<FrameCommands> {
        self.frames
            .range(from_frame..)
            .map(|(_, frame)| frame.clone())
            .collect()
    }

    pub fn len(&self) -> usize {
        self.frames.len()
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }
}

/// relay 主体：驱动 lobby、帧装配、上下行可靠广播与重连补发。
pub struct Relay<T: Transport> {
    transport: T,
    lobby: Lobby,
    assembler: FrameAssembler,
    log: CommandLog,
    /// 每个玩家独立的下行可靠发送器（Frame 广播按玩家确认与重传）。
    downlink: BTreeMap<u8, ReliableSender>,
    expected_player_count: usize,
    tick: u64,
}

impl<T: Transport> Relay<T> {
    /// `player_count` 为预期玩家数（用于帧装配的收齐判定）。
    pub fn new(transport: T, player_count: u8, timeout_ticks: u64) -> Self {
        let expected: Vec<u8> = (1..=player_count).collect();
        Self {
            transport,
            lobby: Lobby::new(),
            assembler: FrameAssembler::new(0, &expected, timeout_ticks),
            log: CommandLog::default(),
            downlink: BTreeMap::new(),
            expected_player_count: expected.len(),
            tick: 0,
        }
    }

    pub fn lobby(&self) -> &Lobby {
        &self.lobby
    }

    pub fn log(&self) -> &CommandLog {
        &self.log
    }

    pub fn current_frame(&self) -> u64 {
        self.assembler.current_frame()
    }

    pub fn transport(&self) -> &T {
        &self.transport
    }

    /// 处理所有待收包；返回已处理包数。
    pub fn poll(&mut self) -> Result<usize, RelayError> {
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
        Ok(handled)
    }

    fn handle_packet(
        &mut self,
        packet: Packet,
        from: Endpoint,
        raw: &[u8],
    ) -> Result<(), RelayError> {
        match packet.kind {
            PacketKind::Hello => {
                let player_id = self.lobby.join(from.clone())?;
                self.downlink
                    .entry(player_id)
                    .or_insert_with(|| ReliableSender::new(3));
                let current = self.assembler.current_frame();
                let welcome = Packet::new(
                    PacketKind::Welcome,
                    0,
                    0,
                    current,
                    payload_welcome(player_id, current),
                );
                self.transport.send(&from, &welcome.encode()?)?;
                if self.lobby.players().len() >= self.expected_player_count {
                    self.lobby.start();
                }
            }
            PacketKind::Input => {
                if let Some(player_id) = self.lobby.player_for(&from) {
                    // Input 包同时承载普通命令与玩法命令，交给装配器一并收集。
                    let (commands, gameplay) = decode_commands(&packet.payload)?;
                    self.assembler.submit(player_id, commands, gameplay);
                    let ack = ack_packet(0, packet.sequence, packet.frame);
                    self.transport.send(&from, &ack.encode()?)?;
                } else {
                    // 显式拒绝未登记端点的输入，仍回 ACK 避免发送端无限重传。
                    log::warn!(target: "w3_relay", "input from unregistered endpoint: {:?}", from);
                    let ack = ack_packet(0, packet.sequence, packet.frame);
                    self.transport.send(&from, &ack.encode()?)?;
                }
            }
            PacketKind::Ack => {
                let sequence = parse_ack(&packet.payload)?;
                match self.lobby.player_for(&from) {
                    Some(player_id) => {
                        if let Some(sender) = self.downlink.get_mut(&player_id) {
                            sender.on_ack(sequence);
                        }
                    }
                    None => {
                        log::warn!(target: "w3_relay", "ack from unregistered endpoint: {:?}", from)
                    }
                }
            }
            PacketKind::Checksum => {
                // 转发给除发送者外的所有已登记玩家，供逐帧比对。
                for player_id in self.lobby.players() {
                    if let Some(endpoint) = self.lobby.endpoint_for(player_id) {
                        if endpoint != &from {
                            self.transport.send(endpoint, raw)?;
                        }
                    }
                }
            }
            PacketKind::ResyncRequest => {
                let (_, from_frame) = parse_resync_request(&packet.payload)?;
                let frames = self.log.from_frame(from_frame);
                let replay = resync_replay_packet(0, &frames)?;
                self.transport.send(&from, &replay.encode()?)?;
            }
            PacketKind::Frame
            | PacketKind::Welcome
            | PacketKind::Ready
            | PacketKind::ResyncReplay
            | PacketKind::Reject => {
                log::warn!(target: "w3_relay", "unexpected downlink packet: kind={:?}", packet.kind);
            }
        }
        Ok(())
    }

    /// 推进一个认证时钟 tick：收齐或超时则关闭帧并广播；重传未确认下行帧。
    /// lobby 未收齐预期玩家前不启动帧时钟，避免帧号先行推进，导致后加入
    /// 的客户端从帧 0 起等待一个永远不会到达的帧。
    pub fn tick(&mut self) -> Result<(), RelayError> {
        if !self.lobby.is_started() {
            return Ok(());
        }
        self.tick += 1;
        if let Some(frame) = self.assembler.tick() {
            self.broadcast_frame(frame)?;
        }
        for (player_id, sender) in &mut self.downlink {
            let Some(endpoint) = self.lobby.endpoint_for(*player_id).cloned() else {
                continue;
            };
            for bytes in sender.tick(self.tick) {
                self.transport.send(&endpoint, &bytes)?;
            }
        }
        Ok(())
    }

    fn broadcast_frame(&mut self, frame: FrameCommands) -> Result<(), RelayError> {
        self.log.record(frame.clone());
        // Frame 广播同时编码两类命令；CommandLog 与 ResyncReplay 补发沿用
        // 同一份含两类命令的 FrameCommands，顺序与原始权威帧批一致。
        let payload = encode_commands(&frame.commands, &frame.gameplay)?;
        for player_id in self.lobby.players() {
            let Some(endpoint) = self.lobby.endpoint_for(player_id).cloned() else {
                continue;
            };
            let Some(sender) = self.downlink.get_mut(&player_id) else {
                continue;
            };
            // sequence 由各玩家独立的 ReliableSender 分配。
            let packet = Packet::new(PacketKind::Frame, 0, 0, frame.frame, payload.clone());
            let (_, bytes) = sender.queue(packet)?;
            self.transport.send(&endpoint, &bytes)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3_net::LoopbackBus;
    use w3_net::LoopbackTransport;
    use w3_net::PROTOCOL_VERSION;
    use w3_net::Transport;
    use w3_net::packet::{
        parse_reject, parse_resync_replay, parse_welcome, payload_resync_request,
    };

    fn hello() -> Vec<u8> {
        Packet::new(PacketKind::Hello, 0, 0, 0, vec![])
            .encode()
            .unwrap()
    }

    #[test]
    fn lobby_assigns_stable_ids_and_is_idempotent() {
        let mut lobby = Lobby::new();
        let a = Endpoint::Loopback(10);
        let b = Endpoint::Loopback(11);
        assert_eq!(lobby.join(a.clone()).unwrap(), 1);
        assert_eq!(lobby.join(b.clone()).unwrap(), 2);
        assert_eq!(lobby.join(a.clone()).unwrap(), 1);
        assert_eq!(lobby.player_for(&b), Some(2));
        assert_eq!(lobby.players(), vec![1, 2]);
    }

    #[test]
    fn command_log_is_immutable_and_ordered() {
        let mut log = CommandLog::default();
        log.record(FrameCommands {
            frame: 2,
            commands: vec![],
            gameplay: vec![],
        });
        log.record(FrameCommands {
            frame: 1,
            commands: vec![],
            gameplay: vec![],
        });
        log.record(FrameCommands {
            frame: 1,
            commands: vec![w3_core::Command::new(
                w3_core::Frame::new(1),
                1,
                1,
                w3_core::CommandKind::Noop,
            )],
            gameplay: vec![],
        });
        assert_eq!(log.len(), 2);
        let replay = log.from_frame(1);
        assert_eq!(
            replay.iter().map(|f| f.frame).collect::<Vec<_>>(),
            vec![1, 2]
        );
        assert!(replay[0].commands.is_empty());
    }

    #[test]
    fn relay_welcomes_players_and_rejects_bad_version() {
        assert_eq!(PROTOCOL_VERSION, 35);
        let bus = LoopbackBus::shared();
        let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
        let mut client = LoopbackTransport::new(1, &bus);
        client.send(&Endpoint::Loopback(0), &hello()).unwrap();
        assert_eq!(relay.poll().unwrap(), 1);
        let (_, bytes) = client.recv().unwrap().unwrap();
        let welcome = Packet::decode(&bytes).unwrap();
        assert_eq!(welcome.kind, PacketKind::Welcome);
        assert_eq!(parse_welcome(&welcome.payload).unwrap().0, 1);

        let mut bad = hello();
        bad[4] = PROTOCOL_VERSION + 1;
        client.send(&Endpoint::Loopback(0), &bad).unwrap();
        relay.poll().unwrap();
        let (_, bytes) = client.recv().unwrap().unwrap();
        let reject = Packet::decode(&bytes).unwrap();
        assert_eq!(reject.kind, PacketKind::Reject);
    }

    #[test]
    fn relay_rejects_version_two_before_decoding_payload() {
        use w3_core::{GameplayCommand, GameplayCommandKind};

        let bus = LoopbackBus::shared();
        let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
        let mut client = LoopbackTransport::new(1, &bus);

        // 伪装成旧 v2 的 Input 包，载荷携带玩法命令字段；当前版本 relay 必须在
        // 解码 payload 之前按版本回 Reject，玩法字段绝不被静默丢弃后进入命令流。
        // v18 角色语义：`SetAi.player_id` 是 AI 目标席（人机唯一目标席 2），
        // 不再沿用外层真人席 1 作目标。
        let gameplay = GameplayCommand::new(
            w3_core::Frame::new(0),
            2,
            2,
            GameplayCommandKind::SetAi { enabled: true },
        );
        let payload = encode_commands(&[], &[gameplay]).unwrap();
        let mut stale = Packet::new(PacketKind::Input, 1, 7, 0, payload)
            .encode()
            .unwrap();
        stale[4] = 2;

        client.send(&Endpoint::Loopback(0), &stale).unwrap();
        relay.poll().unwrap();
        let (_, bytes) = client.recv().unwrap().unwrap();
        let reject = Packet::decode(&bytes).unwrap();
        assert_eq!(reject.kind, PacketKind::Reject);
        assert!(
            relay.log().is_empty(),
            "stale payload must not enter command stream"
        );
    }

    #[test]
    fn relay_rejects_version_four_carrying_new_variant() {
        use w3_core::{GameplayCommand, GameplayCommandKind, TownHallTier};

        let bus = LoopbackBus::shared();
        let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
        let mut client = LoopbackTransport::new(1, &bus);

        // 伪装成旧 v4 的 Input 包，载荷携带 PROTOCOL_VERSION 5 新增的
        // UpgradeTownHall 玩法命令（tag 35）；v5 relay 必须在解码 payload
        // 之前回 Reject，新玩法命令字段绝不被静默丢弃后进入权威命令流。
        let gameplay = GameplayCommand::new(
            w3_core::Frame::new(0),
            1,
            2,
            GameplayCommandKind::UpgradeTownHall {
                town_hall: w3_core::EntityId::new(1).unwrap(),
                town_hall_def: 7,
                target_tier: TownHallTier::T2,
                cancel: false,
            },
        );
        let payload = encode_commands(&[], &[gameplay]).unwrap();
        let mut stale = Packet::new(PacketKind::Input, 1, 7, 0, payload)
            .encode()
            .unwrap();
        stale[4] = 4;

        client.send(&Endpoint::Loopback(0), &stale).unwrap();
        relay.poll().unwrap();
        let (_, bytes) = client.recv().unwrap().unwrap();
        let reject = Packet::decode(&bytes).unwrap();
        assert_eq!(reject.kind, PacketKind::Reject);
        assert_eq!(
            parse_reject(&reject.payload).unwrap(),
            "protocol version mismatch"
        );
        assert!(
            relay.log().is_empty(),
            "stale payload must not enter command stream"
        );
    }

    #[test]
    fn relay_rejects_version_five_carrying_new_variant() {
        use w3_core::{GameplayCommand, GameplayCommandKind, NEUTRAL_OWNER};

        let bus = LoopbackBus::shared();
        let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
        let mut client = LoopbackTransport::new(1, &bus);

        // 伪装成旧 v5 的 Input 包，载荷携带 PROTOCOL_VERSION 6 新增的
        // SeedCreepCamp 玩法命令（tag 36）；v6 relay 必须在解码 payload
        // 之前回 Reject，新玩法命令字段绝不被静默丢弃后进入权威命令流。
        let gameplay = GameplayCommand::new(
            w3_core::Frame::new(0),
            NEUTRAL_OWNER,
            2,
            GameplayCommandKind::SeedCreepCamp {
                camp: 5,
                script: 41,
            },
        );
        let payload = encode_commands(&[], &[gameplay]).unwrap();
        let mut stale = Packet::new(PacketKind::Input, 1, 7, 0, payload)
            .encode()
            .unwrap();
        stale[4] = 5;

        client.send(&Endpoint::Loopback(0), &stale).unwrap();
        relay.poll().unwrap();
        let (_, bytes) = client.recv().unwrap().unwrap();
        let reject = Packet::decode(&bytes).unwrap();
        assert_eq!(reject.kind, PacketKind::Reject);
        assert_eq!(
            parse_reject(&reject.payload).unwrap(),
            "protocol version mismatch"
        );
        assert!(
            relay.log().is_empty(),
            "stale payload must not enter command stream"
        );
    }

    #[test]
    fn relay_rejects_version_six_carrying_new_variant() {
        use w3_core::{GameplayCommand, GameplayCommandKind};

        let bus = LoopbackBus::shared();
        let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
        let mut client = LoopbackTransport::new(1, &bus);

        // 伪装成旧 v6 的 Input 包，载荷携带 PROTOCOL_VERSION 7 新增的
        // PickupGroundItem 玩法命令（tag 37）；v7 relay 必须在解码 payload
        // 之前回 Reject，新玩法命令字段绝不被静默丢弃后进入权威命令流。
        let gameplay = GameplayCommand::new(
            w3_core::Frame::new(0),
            1,
            2,
            GameplayCommandKind::PickupGroundItem {
                hero: w3_core::EntityId::new(20).unwrap(),
                ground_item: w3_core::EntityId::new(21).unwrap(),
            },
        );
        let payload = encode_commands(&[], &[gameplay]).unwrap();
        let mut stale = Packet::new(PacketKind::Input, 1, 7, 0, payload)
            .encode()
            .unwrap();
        stale[4] = 6;

        client.send(&Endpoint::Loopback(0), &stale).unwrap();
        relay.poll().unwrap();
        let (_, bytes) = client.recv().unwrap().unwrap();
        let reject = Packet::decode(&bytes).unwrap();
        assert_eq!(reject.kind, PacketKind::Reject);
        assert_eq!(
            parse_reject(&reject.payload).unwrap(),
            "protocol version mismatch"
        );
        assert!(
            relay.log().is_empty(),
            "stale payload must not enter command stream"
        );
    }

    #[test]
    fn relay_rejects_version_seven_carrying_new_variant() {
        use w3_core::{GameplayCommand, GameplayCommandKind, RegenCondition};

        let bus = LoopbackBus::shared();
        let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
        let mut client = LoopbackTransport::new(1, &bus);

        // 伪装成旧 v7 的 Input 包，载荷携带 PROTOCOL_VERSION 8 新增的
        // SeedBlight（tag 46）与 SetRegenCondition（tag 58）；v8 relay 必须
        // 在解码 payload 之前回 Reject，玩法命令字段绝不被静默当作
        // unknown field 丢弃后进入权威命令流（ADR 0005 §3 / R12.2）。
        let gameplay = vec![
            GameplayCommand::new(
                w3_core::Frame::new(0),
                1,
                1,
                GameplayCommandKind::SeedBlight {
                    source: w3_core::EntityId::new(20).unwrap(),
                    cell_x: -3,
                    cell_y: 7,
                },
            ),
            GameplayCommand::new(
                w3_core::Frame::new(0),
                1,
                2,
                GameplayCommandKind::SetRegenCondition {
                    unit: w3_core::EntityId::new(21).unwrap(),
                    condition: RegenCondition::Blight,
                },
            ),
        ];
        let payload = encode_commands(&[], &gameplay).unwrap();
        let mut stale = Packet::new(PacketKind::Input, 1, 7, 0, payload)
            .encode()
            .unwrap();
        stale[4] = 7;

        client.send(&Endpoint::Loopback(0), &stale).unwrap();
        relay.poll().unwrap();
        let (_, bytes) = client.recv().unwrap().unwrap();
        let reject = Packet::decode(&bytes).unwrap();
        assert_eq!(reject.kind, PacketKind::Reject);
        assert_eq!(
            parse_reject(&reject.payload).unwrap(),
            "protocol version mismatch"
        );
        assert!(
            relay.log().is_empty(),
            "stale payload must not enter command stream"
        );
    }

    #[test]
    fn relay_rejects_version_eight_carrying_new_variant() {
        use w3_core::{GameplayCommand, GameplayCommandKind};

        let bus = LoopbackBus::shared();
        let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
        let mut client = LoopbackTransport::new(1, &bus);

        // 伪装成旧 v8 的 Input 包，载荷携带 PROTOCOL_VERSION 9 新增的
        // CastPoint（tag 59）与 LevelUpHero（tag 63）；v9 relay 必须在
        // 解码 payload 之前回 Reject，tag 59–63 玩法命令字段绝不被静默
        // 当作 unknown field 丢弃后进入权威命令流（ADR 0005 §3 / R12.2）。
        let gameplay = vec![
            GameplayCommand::new(
                w3_core::Frame::new(0),
                1,
                1,
                GameplayCommandKind::CastPoint {
                    caster: w3_core::EntityId::new(20).unwrap(),
                    ability: 10,
                    x: -65536,
                    y: 131072,
                },
            ),
            GameplayCommand::new(
                w3_core::Frame::new(0),
                1,
                2,
                GameplayCommandKind::LevelUpHero {
                    hero: w3_core::EntityId::new(21).unwrap(),
                },
            ),
        ];
        let payload = encode_commands(&[], &gameplay).unwrap();
        let mut stale = Packet::new(PacketKind::Input, 1, 7, 0, payload)
            .encode()
            .unwrap();
        stale[4] = 8;

        client.send(&Endpoint::Loopback(0), &stale).unwrap();
        relay.poll().unwrap();
        let (_, bytes) = client.recv().unwrap().unwrap();
        let reject = Packet::decode(&bytes).unwrap();
        assert_eq!(reject.kind, PacketKind::Reject);
        assert_eq!(
            parse_reject(&reject.payload).unwrap(),
            "protocol version mismatch"
        );
        assert!(
            relay.log().is_empty(),
            "stale payload must not enter command stream"
        );
    }

    #[test]
    fn relay_rejects_version_nine_carrying_p18_variant() {
        use w3_core::{GameplayCommand, GameplayCommandKind};

        let bus = LoopbackBus::shared();
        let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
        let mut client = LoopbackTransport::new(1, &bus);

        // 伪装成旧 v9 的 Input 包，载荷携带 PROTOCOL_VERSION 10 新增的
        // BuybackHero 玩法命令（tag 64）；当前版本 relay 必须在解码 payload
        // 之前回 Reject("protocol version mismatch")，tag 64 玩法命令
        // 字段绝不被静默当作 unknown field 丢弃后进入权威命令流
        //（ADR 0005 §3 / R12.2）。
        let gameplay = GameplayCommand::new(
            w3_core::Frame::new(0),
            1,
            1,
            GameplayCommandKind::BuybackHero {
                hero: w3_core::EntityId::new(20).unwrap(),
                tavern: w3_core::EntityId::new(21).unwrap(),
            },
        );
        let payload = encode_commands(&[], &[gameplay]).unwrap();
        let mut stale = Packet::new(PacketKind::Input, 1, 7, 0, payload)
            .encode()
            .unwrap();
        stale[4] = 9;

        client.send(&Endpoint::Loopback(0), &stale).unwrap();
        relay.poll().unwrap();
        let (_, bytes) = client.recv().unwrap().unwrap();
        let reject = Packet::decode(&bytes).unwrap();
        assert_eq!(reject.kind, PacketKind::Reject);
        assert_eq!(
            parse_reject(&reject.payload).unwrap(),
            "protocol version mismatch"
        );
        assert!(
            relay.log().is_empty(),
            "stale payload must not enter command stream"
        );
    }

    #[test]
    fn relay_rejects_version_ten_before_decoding_payload() {
        use w3_core::{GameplayCommand, GameplayCommandKind};

        let bus = LoopbackBus::shared();
        let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
        let mut client = LoopbackTransport::new(1, &bus);

        // 伪装成旧 v10 的 Input 包，载荷携带当前版本技能命令字段；
        // 本次仅因 SIM_VERSION 10→11 同步把 PROTOCOL_VERSION bump 到 11，
        // 玩法 oneof 无新增 tag，但两端权威运行态、逐帧哈希不同，若放行
        // 则 desync 不可见。v11 relay 必须在解码 payload 之前回
        // Reject("protocol version mismatch")，玩法命令字段绝不进入权威
        // 命令流（ADR 0005 §3 / R12.2）。
        let gameplay = GameplayCommand::new(
            w3_core::Frame::new(0),
            1,
            1,
            GameplayCommandKind::LearnAbility {
                hero: w3_core::EntityId::new(20).unwrap(),
                ability: 62,
            },
        );
        let payload = encode_commands(&[], &[gameplay]).unwrap();
        let mut stale = Packet::new(PacketKind::Input, 1, 7, 0, payload)
            .encode()
            .unwrap();
        stale[4] = 10;

        client.send(&Endpoint::Loopback(0), &stale).unwrap();
        relay.poll().unwrap();
        let (_, bytes) = client.recv().unwrap().unwrap();
        let reject = Packet::decode(&bytes).unwrap();
        assert_eq!(reject.kind, PacketKind::Reject);
        assert_eq!(
            parse_reject(&reject.payload).unwrap(),
            "protocol version mismatch"
        );
        assert!(
            relay.log().is_empty(),
            "stale payload must not enter command stream"
        );
    }

    #[test]
    fn relay_assembles_broadcasts_and_replays_both_command_types() {
        use w3_core::{GameplayCommand, GameplayCommandKind};

        let bus = LoopbackBus::shared();
        let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
        let mut a = LoopbackTransport::new(1, &bus);
        let mut b = LoopbackTransport::new(2, &bus);
        a.send(&Endpoint::Loopback(0), &hello()).unwrap();
        b.send(&Endpoint::Loopback(0), &hello()).unwrap();
        relay.poll().unwrap();
        a.recv().unwrap();
        b.recv().unwrap();

        let ordinary =
            w3_core::Command::new(w3_core::Frame::new(0), 1, 1, w3_core::CommandKind::Noop);
        let gameplay = GameplayCommand::new(
            w3_core::Frame::new(0),
            1,
            2,
            GameplayCommandKind::Cast {
                caster: w3_core::EntityId::new(1).unwrap(),
                ability: 7,
                target: w3_core::EntityId::new(2).unwrap(),
            },
        );
        // 两个端点都上行含两类命令的 Input；装配器按端点区分玩家。
        let payload = encode_commands(&[ordinary], &[gameplay]).unwrap();
        let input = Packet::new(PacketKind::Input, 1, 7, 0, payload)
            .encode()
            .unwrap();
        a.send(&Endpoint::Loopback(0), &input).unwrap();
        b.send(&Endpoint::Loopback(0), &input).unwrap();
        relay.poll().unwrap();
        relay.tick().unwrap();

        // 权威帧（CommandLog）同时含两类命令。
        let recorded = relay.log().from_frame(0);
        assert_eq!(recorded.len(), 1);
        assert_eq!(recorded[0].commands.len(), 2);
        assert_eq!(recorded[0].gameplay.len(), 2);

        // 广播 Frame 载荷可解出两类命令。
        let mut frame = None;
        while let Some((_, bytes)) = a.recv().unwrap() {
            let packet = Packet::decode(&bytes).unwrap();
            if packet.kind == PacketKind::Frame {
                frame = Some(packet);
                break;
            }
        }
        let frame = frame.expect("frame broadcast missing");
        let (commands, gameplay_decoded) = decode_commands(&frame.payload).unwrap();
        assert_eq!(commands.len(), 2);
        assert_eq!(gameplay_decoded.len(), 2);

        // ResyncReplay 补发的帧与原始权威帧批逐字段一致（含两类命令顺序）。
        let request = Packet::new(
            PacketKind::ResyncRequest,
            1,
            0,
            0,
            payload_resync_request(1, 0),
        )
        .encode()
        .unwrap();
        a.send(&Endpoint::Loopback(0), &request).unwrap();
        relay.poll().unwrap();
        let mut replay = None;
        while let Some((_, bytes)) = a.recv().unwrap() {
            let packet = Packet::decode(&bytes).unwrap();
            if packet.kind == PacketKind::ResyncReplay {
                replay = Some(packet);
                break;
            }
        }
        let replay = replay.expect("resync replay missing");
        let frames = parse_resync_replay(&replay.payload).unwrap();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0], recorded[0]);
    }

    #[test]
    fn relay_broadcasts_frames_and_replays_from_cursor() {
        let bus = LoopbackBus::shared();
        let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
        let mut a = LoopbackTransport::new(1, &bus);
        let mut b = LoopbackTransport::new(2, &bus);
        a.send(&Endpoint::Loopback(0), &hello()).unwrap();
        b.send(&Endpoint::Loopback(0), &hello()).unwrap();
        relay.poll().unwrap();
        a.recv().unwrap();
        b.recv().unwrap();

        let input = Packet::new(
            PacketKind::Input,
            1,
            7,
            0,
            encode_commands(
                &[w3_core::Command::new(
                    w3_core::Frame::new(0),
                    1,
                    1,
                    w3_core::CommandKind::Noop,
                )],
                &[],
            )
            .unwrap(),
        )
        .encode()
        .unwrap();
        a.send(&Endpoint::Loopback(0), &input).unwrap();
        b.send(&Endpoint::Loopback(0), &input).unwrap();
        relay.poll().unwrap();
        relay.tick().unwrap();

        // 队列里可能先有 Input 的 ACK，过滤出 Frame 广播。
        let mut frame = None;
        while let Some((_, bytes)) = a.recv().unwrap() {
            let packet = Packet::decode(&bytes).unwrap();
            if packet.kind == PacketKind::Frame {
                frame = Some(packet);
                break;
            }
        }
        let frame = frame.expect("frame broadcast missing");
        assert_eq!(frame.frame, 0);
        assert_eq!(relay.log().len(), 1);

        let request = Packet::new(
            PacketKind::ResyncRequest,
            1,
            0,
            0,
            payload_resync_request(1, 0),
        )
        .encode()
        .unwrap();
        a.send(&Endpoint::Loopback(0), &request).unwrap();
        relay.poll().unwrap();
        let mut found = false;
        while let Some((_, bytes)) = a.recv().unwrap() {
            if Packet::decode(&bytes).unwrap().kind == PacketKind::ResyncReplay {
                let replay = Packet::decode(&bytes).unwrap();
                assert_eq!(parse_resync_replay(&replay.payload).unwrap().len(), 1);
                found = true;
                break;
            }
        }
        assert!(found);
    }

    #[test]
    fn frame_clock_does_not_advance_before_lobby_is_full() {
        let bus = LoopbackBus::shared();
        let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 1);
        // 无玩家时反复 tick，帧时钟必须停在 0、命令流为空。
        for _ in 0..10 {
            relay.tick().unwrap();
        }
        assert_eq!(relay.current_frame(), 0);
        assert!(relay.log().is_empty());

        let mut a = LoopbackTransport::new(1, &bus);
        let mut b = LoopbackTransport::new(2, &bus);
        a.send(&Endpoint::Loopback(0), &hello()).unwrap();
        b.send(&Endpoint::Loopback(0), &hello()).unwrap();
        relay.poll().unwrap();
        assert!(relay.lobby().is_started());

        // 收齐玩家后第一个权威帧必须是帧 0。
        relay.tick().unwrap();
        assert_eq!(
            relay.log().from_frame(0).first().map(|frame| frame.frame),
            Some(0)
        );
    }

    /// PROTOCOL_VERSION 31：携带 tag 65 `GameplayBuild` 的旧 v30 Input 包
    /// 必须在解码 payload 之前按版本回 `Reject`，新命令字段绝不被静默
    /// 当作 unknown field 丢弃后进入权威命令流（ADR 0005 §3）。
    /// 形态①反例元断言：同一载荷只用当前版本字节时可被解码为 `Build`，
    /// 证明拒绝仅来自版本不匹配；若放宽为静默接纳旧版，本用例必判红。
    #[test]
    fn relay_rejects_version_thirty_carrying_build_variant() {
        use w3_core::{GameplayCommand, GameplayCommandKind};

        let bus = LoopbackBus::shared();
        let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
        let mut client = LoopbackTransport::new(1, &bus);
        let gameplay = GameplayCommand::new(
            w3_core::Frame::new(0),
            1,
            2,
            GameplayCommandKind::Build {
                worker: w3_core::EntityId::new(20).unwrap(),
                unit_def: 43,
                cell_x: -7,
                cell_y: 9,
            },
        );
        let payload = encode_commands(&[], &[gameplay]).unwrap();
        let mut stale = Packet::new(PacketKind::Input, 1, 7, 0, payload)
            .encode()
            .unwrap();
        // 元断言防退化：当前版本同一载荷确实解码为 Build 四字段。
        let (_, decoded) = decode_commands(&Packet::decode(&stale).unwrap().payload).unwrap();
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].kind, gameplay.kind);

        // 缺陷态：伪装成旧 v30，relay 必须回 Reject 且不写命令日志。
        stale[4] = 30;
        client.send(&Endpoint::Loopback(0), &stale).unwrap();
        relay.poll().unwrap();
        let (_, bytes) = client.recv().unwrap().unwrap();
        let reject = Packet::decode(&bytes).unwrap();
        assert_eq!(reject.kind, PacketKind::Reject);
        assert_eq!(
            parse_reject(&reject.payload).unwrap(),
            "protocol version mismatch"
        );
        assert!(
            relay.log().is_empty(),
            "stale payload must not enter command stream"
        );
    }

    /// PROTOCOL_VERSION 35：携带现有命令面 tag 66 `GameplayHarvestLumber`
    /// 的旧 v34 Input 包必须在解码 payload 之前按版本回 `Reject`，命令
    /// 字段绝不被静默当作 unknown field 丢弃后进入权威命令流（ADR 0005
    /// §3）；v34 端与 v35 端权威状态布局 / 逐帧哈希不同，放行会让两端逐帧分叉。
    /// 形态①反例元断言：同一载荷只用当前版本字节时可被解码为
    /// `HarvestLumber`，证明拒绝仅来自版本不匹配；若放宽为静默接纳
    /// 旧版，本用例必判红。
    #[test]
    fn relay_rejects_version_thirty_four_carrying_harvest_lumber_variant() {
        use w3_core::{GameplayCommand, GameplayCommandKind};

        let bus = LoopbackBus::shared();
        let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
        let mut client = LoopbackTransport::new(1, &bus);
        let gameplay = GameplayCommand::new(
            w3_core::Frame::new(0),
            1,
            2,
            GameplayCommandKind::HarvestLumber {
                worker: w3_core::EntityId::new(20).unwrap(),
                tree: w3_core::EntityId::new(21).unwrap(),
            },
        );
        let payload = encode_commands(&[], &[gameplay]).unwrap();
        let mut stale = Packet::new(PacketKind::Input, 1, 7, 0, payload)
            .encode()
            .unwrap();
        // 元断言防退化：当前版本同一载荷确实解码为 HarvestLumber 两字段。
        let (_, decoded) = decode_commands(&Packet::decode(&stale).unwrap().payload).unwrap();
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].kind, gameplay.kind);

        // 缺陷态：伪装成旧 v34，relay 必须回 Reject 且不写命令日志。
        stale[4] = 34;
        client.send(&Endpoint::Loopback(0), &stale).unwrap();
        relay.poll().unwrap();
        let (_, bytes) = client.recv().unwrap().unwrap();
        let reject = Packet::decode(&bytes).unwrap();
        assert_eq!(reject.kind, PacketKind::Reject);
        assert_eq!(
            parse_reject(&reject.payload).unwrap(),
            "protocol version mismatch"
        );
        assert!(
            relay.log().is_empty(),
            "stale payload must not enter command stream"
        );
    }
}
