//! 自建 TCP 房间会话（房主星型中心，借鉴 War3 W3GS 房间层语义）。
//!
//! 与官方 W3GS **不兼容**：精简定长整数消息、独立魔数、无 0xF7 头、
//! 不做地图文件下载 / CRC-16；UDP 广播只负责发现（见 [`super::discovery`]），
//! 加入请求 / 权威槽位广播 / 导出身份摘要同步 / 聊天与设置变更 / 倒计时 /
//! 载入预检确认 / 开始都走这里的有序可靠通道。两端只交换**摘要**与会话
//! 参数，资产本体留在各自玩家本机（ADR 0001）。对局阶段仍是既有
//! `w3-net` / `w3-relay` 的 UDP lockstep 帧流（ADR 0005），本模块不碰
//! `RtsMatch`、不进状态哈希 / 快照 / 权威命令。
//!
//! 只用 `std::net`，零新增依赖；所有 socket 非阻塞，由 egui 宿主每帧驱动，
//! MUST NOT 阻塞窗口事件循环（ADR 0002 §5 表现层边界）。

use std::collections::VecDeque;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::time::Duration;

use super::map_identity::MapIdentity;
use super::state::{Handicap, MapOptions, PlayerColor, RoomSlot, SlotKind};
use crate::melee::Race;
use w3_core::{AiDifficulty, difficulty_code, difficulty_rule};

/// 会话魔数 / 版本；与发现层 `W3LN` / `W3LS` 分流。
///
/// v2 起 `JoinAccept` 带导出身份摘要、`CountdownStart` 带秒数、`MapOptions`
/// 升级为固定 4 字节结构化编码，并追加 `MapIdentity` / `LoadComplete` 两类
/// 消息；消息 kind 只追加、不复用、不改名（ADR 0005 §3 同精神）。
/// 槽位描述符为固定 6 字节（族码 / 颜色码 / 队伍 / 血量 / 类型 / 难度码），
/// 难度码 `0=None` / `1=Newbie` / `2=Normal` / `3=Insane`，与 `MELEE_*` 同值；
/// 族码 `5=Random` 只是会话参数，装配前由冻结 seed + 席位号解析。
pub const SESSION_MAGIC: &[u8; 4] = b"W3LR";
pub const SESSION_VERSION: u8 = 2;
/// 8 字节头：magic 4 + version 1 + kind 1 + length 2（小端，含头）。
pub const SESSION_HEADER: usize = 8;
/// 整包与单字符串上限，防畸形包撑爆房间状态。
pub const MAX_SESSION_BYTES: usize = 2048;
pub const MAX_STRING_BYTES: usize = 96;
/// 客户端连接超时（墙钟只作失败上界，不驱动模拟）。
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
/// 单次非阻塞读取缓冲。
const READ_BUFFER: usize = 1024;

/// 消息类型（只追加、不复用、不改名，与 ADR 0005 §3 同精神）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MessageKind {
    JoinRequest = 1,
    JoinAccept = 2,
    JoinReject = 3,
    SlotUpdate = 4,
    SlotRequest = 5,
    Chat = 6,
    MapOptions = 7,
    CountdownStart = 8,
    StartGame = 9,
    Leave = 10,
    /// 房主权威导出身份摘要广播（导出目录变更后同步）。
    MapIdentity = 11,
    /// 加入方装配前同源预检完成确认。
    LoadComplete = 12,
}

impl MessageKind {
    pub fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            1 => Self::JoinRequest,
            2 => Self::JoinAccept,
            3 => Self::JoinReject,
            4 => Self::SlotUpdate,
            5 => Self::SlotRequest,
            6 => Self::Chat,
            7 => Self::MapOptions,
            8 => Self::CountdownStart,
            9 => Self::StartGame,
            10 => Self::Leave,
            11 => Self::MapIdentity,
            12 => Self::LoadComplete,
            _ => return None,
        })
    }
}

/// 加入被拒原因（英文结构化日志用，UI 文案走 i18n）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RejectReason {
    Full = 1,
    Started = 2,
    Invalid = 3,
}

impl RejectReason {
    pub fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            1 => Self::Full,
            2 => Self::Started,
            3 => Self::Invalid,
            _ => return None,
        })
    }
}

/// 房间会话消息（纯会话数据，不进权威状态 / 哈希 / 快照）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoomMessage {
    JoinRequest {
        name: String,
    },
    JoinAccept {
        slot: u8,
        game_name: String,
        map_name: String,
        relay: String,
        options: MapOptions,
        slots: Vec<RoomSlot>,
        /// 房主会话票据（稳定派生，仅会话层一致性留痕，不进权威状态）。
        session_id: u64,
        /// 房主本机导出数据的权威身份摘要（加入方据此核对同源）。
        identity: MapIdentity,
    },
    JoinReject {
        reason: RejectReason,
    },
    /// 房主权威槽位广播；加入方据此同步本席与他人槽位。
    SlotUpdate {
        index: u8,
        slot: RoomSlot,
    },
    /// 加入方请求改本席槽位（房主裁决后广播 `SlotUpdate`）。
    SlotRequest {
        index: u8,
        slot: RoomSlot,
    },
    Chat {
        sender: u8,
        text: String,
    },
    MapOptions {
        options: MapOptions,
    },
    /// 房主权威导出身份摘要（加入方比对本机导出，不一致显式拒绝开局）。
    MapIdentity {
        identity: MapIdentity,
    },
    CountdownStart {
        seconds: u8,
    },
    StartGame,
    /// 加入方装配前同源预检完成（房主收齐后才广播 `StartGame`）。
    LoadComplete {
        slot: u8,
    },
    Leave {
        slot: u8,
    },
}

impl RoomMessage {
    pub fn kind(&self) -> MessageKind {
        match self {
            Self::JoinRequest { .. } => MessageKind::JoinRequest,
            Self::JoinAccept { .. } => MessageKind::JoinAccept,
            Self::JoinReject { .. } => MessageKind::JoinReject,
            Self::SlotUpdate { .. } => MessageKind::SlotUpdate,
            Self::SlotRequest { .. } => MessageKind::SlotRequest,
            Self::Chat { .. } => MessageKind::Chat,
            Self::MapOptions { .. } => MessageKind::MapOptions,
            Self::MapIdentity { .. } => MessageKind::MapIdentity,
            Self::CountdownStart { .. } => MessageKind::CountdownStart,
            Self::StartGame => MessageKind::StartGame,
            Self::LoadComplete { .. } => MessageKind::LoadComplete,
            Self::Leave { .. } => MessageKind::Leave,
        }
    }

    /// 严格编码：显式小端整数 + u8 长度前缀 UTF-8 字符串，无浮点、无 map。
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        let mut payload = Vec::new();
        match self {
            Self::JoinRequest { name } => put_string(&mut payload, name)?,
            Self::JoinAccept {
                slot,
                game_name,
                map_name,
                relay,
                options,
                slots,
                session_id,
                identity,
            } => {
                payload.push(*slot);
                put_string(&mut payload, game_name)?;
                put_string(&mut payload, map_name)?;
                put_string(&mut payload, relay)?;
                payload.extend_from_slice(&options.encode_bytes());
                payload.push(slots.len() as u8);
                for slot in slots {
                    put_slot(&mut payload, slot);
                }
                payload.extend_from_slice(&session_id.to_le_bytes());
                payload.extend_from_slice(&identity.encode());
            }
            Self::JoinReject { reason } => payload.push(*reason as u8),
            Self::SlotUpdate { index, slot } | Self::SlotRequest { index, slot } => {
                payload.push(*index);
                put_slot(&mut payload, slot);
            }
            Self::Chat { sender, text } => {
                payload.push(*sender);
                put_string(&mut payload, text)?;
            }
            Self::MapOptions { options } => payload.extend_from_slice(&options.encode_bytes()),
            Self::MapIdentity { identity } => payload.extend_from_slice(&identity.encode()),
            Self::CountdownStart { seconds } => payload.push(*seconds),
            Self::StartGame => {}
            Self::LoadComplete { slot } => payload.push(*slot),
            Self::Leave { slot } => payload.push(*slot),
        }
        let len = SESSION_HEADER
            .checked_add(payload.len())
            .ok_or("session_encode: reason=length_overflow")?;
        if len > MAX_SESSION_BYTES {
            return Err(format!(
                "session_encode: reason=message_too_long bytes={len} limit={MAX_SESSION_BYTES}"
            ));
        }
        let mut out = Vec::with_capacity(len);
        out.extend_from_slice(SESSION_MAGIC);
        out.push(SESSION_VERSION);
        out.push(self.kind() as u8);
        out.extend_from_slice(&(len as u16).to_le_bytes());
        out.extend_from_slice(&payload);
        Ok(out)
    }

    /// 严格解码：魔数 / 版本 / kind / 长度 / 尾字节 / 槽位编码一律显式拒绝。
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < SESSION_HEADER || &bytes[..4] != SESSION_MAGIC {
            return Err("session_decode: reason=magic_or_length_mismatch".into());
        }
        if bytes[4] != SESSION_VERSION {
            return Err(format!(
                "session_decode: reason=version_mismatch version={} expected={SESSION_VERSION}",
                bytes[4]
            ));
        }
        let kind = MessageKind::from_code(bytes[5]).ok_or("session_decode: reason=unknown_kind")?;
        let len = u16::from_le_bytes([bytes[6], bytes[7]]) as usize;
        if len != bytes.len() || len > MAX_SESSION_BYTES {
            return Err(format!(
                "session_decode: reason=length_mismatch declared={len} actual={}",
                bytes.len()
            ));
        }
        let mut reader = Reader::new(&bytes[SESSION_HEADER..]);
        let message = match kind {
            MessageKind::JoinRequest => Self::JoinRequest {
                name: reader.string()?,
            },
            MessageKind::JoinAccept => {
                let slot = reader.byte()?;
                let game_name = reader.string()?;
                let map_name = reader.string()?;
                let relay = reader.string()?;
                let options = read_options(&mut reader)?;
                let count = reader.byte()? as usize;
                let mut slots = Vec::with_capacity(count);
                for _ in 0..count {
                    slots.push(read_slot(&mut reader)?);
                }
                let session_id = reader.u64()?;
                let identity = MapIdentity::decode(reader.array16()?);
                Self::JoinAccept {
                    slot,
                    game_name,
                    map_name,
                    relay,
                    options,
                    slots,
                    session_id,
                    identity,
                }
            }
            MessageKind::JoinReject => Self::JoinReject {
                reason: RejectReason::from_code(reader.byte()?)
                    .ok_or("session_decode: reason=unknown_reject_reason")?,
            },
            MessageKind::SlotUpdate | MessageKind::SlotRequest => {
                let index = reader.byte()?;
                let slot = read_slot(&mut reader)?;
                if kind == MessageKind::SlotUpdate {
                    Self::SlotUpdate { index, slot }
                } else {
                    Self::SlotRequest { index, slot }
                }
            }
            MessageKind::Chat => Self::Chat {
                sender: reader.byte()?,
                text: reader.string()?,
            },
            MessageKind::MapOptions => Self::MapOptions {
                options: read_options(&mut reader)?,
            },
            MessageKind::MapIdentity => Self::MapIdentity {
                identity: MapIdentity::decode(reader.array16()?),
            },
            MessageKind::CountdownStart => Self::CountdownStart {
                seconds: reader.byte()?,
            },
            MessageKind::StartGame => Self::StartGame,
            MessageKind::LoadComplete => Self::LoadComplete {
                slot: reader.byte()?,
            },
            MessageKind::Leave => Self::Leave {
                slot: reader.byte()?,
            },
        };
        reader.finish()?;
        Ok(message)
    }
}

/// 从字节流按长度前缀切出完整包；返回包与剩余字节数。
pub fn take_frame(buffer: &[u8]) -> Result<Option<(Vec<u8>, usize)>, String> {
    if buffer.len() < SESSION_HEADER {
        return Ok(None);
    }
    if &buffer[..4] != SESSION_MAGIC {
        return Err("session: reason=magic_mismatch".into());
    }
    let len = u16::from_le_bytes([buffer[6], buffer[7]]) as usize;
    if len < SESSION_HEADER || len > MAX_SESSION_BYTES {
        return Err(format!("session: reason=invalid_length declared={len}"));
    }
    if buffer.len() < len {
        return Ok(None);
    }
    Ok(Some((buffer[..len].to_vec(), len)))
}

fn put_string(out: &mut Vec<u8>, value: &str) -> Result<(), String> {
    let bytes = value.as_bytes();
    if bytes.len() > MAX_STRING_BYTES {
        return Err(format!(
            "session_encode: reason=string_too_long bytes={} limit={MAX_STRING_BYTES}",
            bytes.len()
        ));
    }
    out.push(bytes.len() as u8);
    out.extend_from_slice(bytes);
    Ok(())
}

fn race_code(race: Race) -> u8 {
    match race {
        Race::Human => 1,
        Race::Orc => 2,
        Race::Undead => 3,
        Race::NightElf => 4,
        // 随机种族是会话参数，装配前经冻结 seed + 席位号解析成四族。
        Race::Random => 5,
    }
}

fn read_race(code: u8) -> Option<Race> {
    Some(match code {
        1 => Race::Human,
        2 => Race::Orc,
        3 => Race::Undead,
        4 => Race::NightElf,
        5 => Race::Random,
        _ => return None,
    })
}

/// 难度码：`0` 表示非电脑槽 / 未设难度，`1..=3` 与 `MELEE_*` 同值。
fn put_difficulty(difficulty: Option<AiDifficulty>) -> u8 {
    difficulty.map(difficulty_code).unwrap_or(0)
}

/// 严格解码难度码；未知码 MUST 以英文 `key=value` 显式拒绝。
fn read_difficulty(code: u8) -> Result<Option<AiDifficulty>, String> {
    if code == 0 {
        return Ok(None);
    }
    difficulty_rule(code)
        .map(|rule| Some(rule.difficulty))
        .ok_or_else(|| "session_decode: reason=unknown_difficulty".into())
}

fn color_code(color: PlayerColor) -> u8 {
    PlayerColor::ALL
        .iter()
        .position(|candidate| *candidate == color)
        .unwrap_or(0) as u8
}

fn read_color(code: u8) -> Option<PlayerColor> {
    PlayerColor::ALL.get(code as usize).copied()
}

/// 固定 6 字节槽位描述符：族码 / 颜色码 / 队伍 / 血量 / 槽位类型 / 难度码。
fn put_slot(out: &mut Vec<u8>, slot: &RoomSlot) {
    out.push(race_code(slot.race));
    out.push(color_code(slot.color));
    out.push(slot.team);
    out.push(slot.handicap.percent());
    out.push(match slot.kind {
        SlotKind::Open => 0,
        SlotKind::Closed => 1,
        SlotKind::Computer => 2,
    });
    out.push(put_difficulty(slot.difficulty));
}

/// 严格读 6 字节槽位描述符；难度码与槽位类型组合非法时显式拒绝。
fn read_slot(reader: &mut Reader<'_>) -> Result<RoomSlot, String> {
    let race = read_race(reader.byte()?).ok_or("session_decode: reason=unknown_race")?;
    let color = read_color(reader.byte()?).ok_or("session_decode: reason=unknown_color")?;
    let team = reader.byte()?;
    let handicap =
        Handicap::from_percent(reader.byte()?).ok_or("session_decode: reason=unknown_handicap")?;
    let kind = match reader.byte()? {
        0 => SlotKind::Open,
        1 => SlotKind::Closed,
        2 => SlotKind::Computer,
        _ => return Err("session_decode: reason=unknown_slot_kind".into()),
    };
    let difficulty = read_difficulty(reader.byte()?)?;
    RoomSlot::validate_kind_difficulty(kind, difficulty).map_err(|error| {
        format!("session_decode: reason=slot_difficulty_kind_mismatch detail={error}")
    })?;
    Ok(RoomSlot {
        race,
        color,
        team,
        handicap,
        kind,
        difficulty,
    })
}

/// 房间选项共用 `MapOptions` 的固定 4 字节严格编解码。
fn read_options(reader: &mut Reader<'_>) -> Result<MapOptions, String> {
    MapOptions::decode_bytes(reader.array4()?)
}

/// 只读游标：越界 / 无效 UTF-8 / 尾字节一律显式失败。
struct Reader<'a> {
    bytes: &'a [u8],
    cursor: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, cursor: 0 }
    }

    fn byte(&mut self) -> Result<u8, String> {
        let value = *self
            .bytes
            .get(self.cursor)
            .ok_or("session_decode: reason=truncated_payload")?;
        self.cursor += 1;
        Ok(value)
    }

    /// 小端 u64（会话票据），越界显式失败。
    fn u64(&mut self) -> Result<u64, String> {
        let end = self
            .cursor
            .checked_add(8)
            .ok_or("session_decode: reason=u64_length_overflow")?;
        let raw: [u8; 8] = self
            .bytes
            .get(self.cursor..end)
            .ok_or("session_decode: reason=truncated_u64")?
            .try_into()
            .map_err(|_| "session_decode: reason=truncated_u64".to_owned())?;
        self.cursor = end;
        Ok(u64::from_le_bytes(raw))
    }

    /// 固定 4 字节（结构化房间选项），越界显式失败。
    fn array4(&mut self) -> Result<[u8; 4], String> {
        let end = self
            .cursor
            .checked_add(4)
            .ok_or("session_decode: reason=array4_length_overflow")?;
        let raw: [u8; 4] = self
            .bytes
            .get(self.cursor..end)
            .ok_or("session_decode: reason=truncated_array4")?
            .try_into()
            .map_err(|_| "session_decode: reason=truncated_array4".to_owned())?;
        self.cursor = end;
        Ok(raw)
    }

    /// 固定 16 字节（导出身份摘要），越界显式失败。
    fn array16(&mut self) -> Result<[u8; 16], String> {
        let end = self
            .cursor
            .checked_add(16)
            .ok_or("session_decode: reason=array16_length_overflow")?;
        let raw: [u8; 16] = self
            .bytes
            .get(self.cursor..end)
            .ok_or("session_decode: reason=truncated_array16")?
            .try_into()
            .map_err(|_| "session_decode: reason=truncated_array16".to_owned())?;
        self.cursor = end;
        Ok(raw)
    }

    fn string(&mut self) -> Result<String, String> {
        let len = self.byte()? as usize;
        let end = self
            .cursor
            .checked_add(len)
            .ok_or("session_decode: reason=string_length_overflow")?;
        let raw = self
            .bytes
            .get(self.cursor..end)
            .ok_or("session_decode: reason=truncated_string")?;
        self.cursor = end;
        std::str::from_utf8(raw)
            .map(|value| value.to_owned())
            .map_err(|_| "session_decode: reason=invalid_utf8".into())
    }

    fn finish(&self) -> Result<(), String> {
        if self.cursor != self.bytes.len() {
            Err("session_decode: reason=trailing_bytes".into())
        } else {
            Ok(())
        }
    }
}

/// 房主事件（由宿主每帧消费，转成状态机动作 / 广播）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoomEvent {
    Connected {
        client: usize,
    },
    JoinRequest {
        client: usize,
        name: String,
    },
    SlotRequest {
        client: usize,
        index: u8,
        slot: RoomSlot,
    },
    Chat {
        client: usize,
        text: String,
    },
    /// 加入方装配前同源预检完成；`slot` 由房主按连接绑定核对。
    LoadComplete {
        client: usize,
        slot: u8,
    },
    Disconnected {
        client: usize,
    },
}

/// 单条客户端连接（非阻塞 + 收发缓冲）。
struct RoomClient {
    stream: TcpStream,
    inbox: Vec<u8>,
    outbox: VecDeque<u8>,
    slot: Option<u8>,
    alive: bool,
}

/// 房主 TCP 端点：监听、非阻塞 accept、权威槽位广播。
pub struct RoomHost {
    listener: TcpListener,
    clients: Vec<RoomClient>,
}

impl RoomHost {
    /// 绑定本机 TCP 端口并设非阻塞；地址由菜单配置提供，不硬编码回环。
    pub fn bind(address: &str) -> Result<Self, String> {
        let listener = TcpListener::bind(address).map_err(|error| {
            format!("session: reason=host_bind_failed address={address} error={error}")
        })?;
        listener
            .set_nonblocking(true)
            .map_err(|error| format!("session: reason=host_nonblocking_failed error={error}"))?;
        Ok(Self {
            listener,
            clients: Vec::new(),
        })
    }

    /// 本机监听地址（供发现层广播给加入方）。
    pub fn local_addr(&self) -> Result<SocketAddr, String> {
        self.listener
            .local_addr()
            .map_err(|error| format!("session: reason=local_addr_failed error={error}"))
    }

    /// 已接受加入的客户端数（不含房主）。
    pub fn client_count(&self) -> usize {
        self.clients
            .iter()
            .filter(|client| client.slot.is_some())
            .count()
    }

    /// 非阻塞收完当前积压事件；单个连接断线只产出事件，不拖垮房主。
    pub fn poll(&mut self) -> Result<Vec<RoomEvent>, String> {
        let mut events = Vec::new();
        loop {
            match self.listener.accept() {
                Ok((stream, _peer)) => {
                    if let Err(error) = stream.set_nonblocking(true) {
                        log::warn!(target: "w3_client", "room client nonblocking failed: error={}", error);
                        continue;
                    }
                    let _ = stream.set_nodelay(true);
                    let index = self.clients.len();
                    self.clients.push(RoomClient {
                        stream,
                        inbox: Vec::new(),
                        outbox: VecDeque::new(),
                        slot: None,
                        alive: true,
                    });
                    events.push(RoomEvent::Connected { client: index });
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(error) => {
                    return Err(format!("session: reason=accept_failed error={error}"));
                }
            }
        }
        for index in 0..self.clients.len() {
            if !self.clients[index].alive {
                continue;
            }
            if let Err(error) = self.flush(index) {
                log::warn!(target: "w3_client", "room client flush failed: client={} error={}", index, error);
            }
            let mut buffer = [0u8; READ_BUFFER];
            loop {
                match self.clients[index].stream.read(&mut buffer) {
                    Ok(0) => {
                        events.push(RoomEvent::Disconnected { client: index });
                        self.clients[index].alive = false;
                        self.clients[index].inbox.clear();
                        break;
                    }
                    Ok(len) => {
                        self.clients[index].inbox.extend_from_slice(&buffer[..len]);
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => break,
                    Err(error) => {
                        log::warn!(target: "w3_client", "room client read failed: client={} error={}", index, error);
                        events.push(RoomEvent::Disconnected { client: index });
                        self.clients[index].alive = false;
                        break;
                    }
                }
            }
            loop {
                let frame = match take_frame(&self.clients[index].inbox) {
                    Ok(Some((bytes, consumed))) => {
                        self.clients[index].inbox.drain(..consumed);
                        bytes
                    }
                    Ok(None) => break,
                    Err(error) => {
                        log::warn!(target: "w3_client", "room client frame rejected: client={} error={}", index, error);
                        self.clients[index].inbox.clear();
                        break;
                    }
                };
                match RoomMessage::decode(&frame) {
                    Ok(message) => collect_event(&mut events, index, message),
                    Err(error) => {
                        log::warn!(target: "w3_client", "room client message rejected: client={} error={}", index, error);
                    }
                }
            }
        }
        // 不在 poll 内压缩 clients：事件里的 client 下标须在宿主消费期间
        // 保持稳定（accept_join / slot_of 都按该下标寻址）。
        Ok(events)
    }

    /// 宿主消费完本批事件后显式清理断开连接，之后下标才允许变化。
    pub fn compact(&mut self) {
        self.clients.retain(|client| client.alive);
    }

    /// 接受某客户端加入并把权威槽位表一次性交给它。
    pub fn accept_join(
        &mut self,
        client: usize,
        slot: u8,
        message: &RoomMessage,
    ) -> Result<(), String> {
        let target = self
            .clients
            .get_mut(client)
            .ok_or("session: reason=unknown_client")?;
        target.slot = Some(slot);
        self.send_to(client, message)
    }

    pub fn reject_join(&mut self, client: usize, reason: RejectReason) -> Result<(), String> {
        self.send_to(client, &RoomMessage::JoinReject { reason })
    }

    /// 向所有已接受客户端广播同一消息（房主权威槽位 / 聊天 / 开始）。
    pub fn broadcast(&mut self, message: &RoomMessage) -> Result<(), String> {
        let bytes = message.encode()?;
        let mut first_error = None;
        for index in 0..self.clients.len() {
            if self.clients[index].slot.is_some() {
                self.clients[index].outbox.extend(bytes.iter().copied());
                if let Err(error) = self.flush(index) {
                    if first_error.is_none() {
                        first_error = Some(error);
                    }
                }
            }
        }
        match first_error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    /// 客户端断开时清掉其槽位占位，供宿主广播 Open。
    pub fn slot_of(&self, client: usize) -> Option<u8> {
        self.clients.get(client).and_then(|client| client.slot)
    }

    /// 当前在场真人槽位（房主 0 + 已接受的加入方槽位，稳定升序）。
    pub fn accepted_slots(&self) -> Vec<u8> {
        let mut slots = vec![0];
        slots.extend(
            self.clients
                .iter()
                .filter(|client| client.alive)
                .filter_map(|client| client.slot),
        );
        slots.sort_unstable();
        slots.dedup();
        slots
    }

    fn send_to(&mut self, client: usize, message: &RoomMessage) -> Result<(), String> {
        let bytes = message.encode()?;
        self.clients
            .get_mut(client)
            .ok_or("session: reason=unknown_client")?
            .outbox
            .extend(bytes.iter().copied());
        self.flush(client)
    }

    fn flush(&mut self, client: usize) -> Result<(), String> {
        let target = &mut self.clients[client];
        if target.outbox.is_empty() {
            return Ok(());
        }
        let chunk: Vec<u8> = target.outbox.drain(..).collect();
        match target.stream.write_all(&chunk) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                // 非阻塞下未写出：整体放回队首，下一帧重试，不静默丢包。
                for byte in chunk.into_iter().rev() {
                    target.outbox.push_front(byte);
                }
                Ok(())
            }
            Err(error) => Err(format!(
                "session: reason=write_failed client={client} error={error}"
            )),
        }
    }
}

fn collect_event(events: &mut Vec<RoomEvent>, client: usize, message: RoomMessage) {
    match message {
        RoomMessage::JoinRequest { name } => events.push(RoomEvent::JoinRequest { client, name }),
        RoomMessage::SlotRequest { index, slot } => {
            events.push(RoomEvent::SlotRequest {
                client,
                index,
                slot,
            });
        }
        RoomMessage::Chat { text, .. } => events.push(RoomEvent::Chat { client, text }),
        RoomMessage::LoadComplete { slot } => {
            events.push(RoomEvent::LoadComplete { client, slot });
        }
        _ => {
            log::debug!(target: "w3_client", "room host ignored message: client={} kind={:?}", client, message.kind());
        }
    }
}

/// 加入方 TCP 端点：一条到房主的有序可靠连接。
pub struct RoomGuest {
    stream: TcpStream,
    inbox: Vec<u8>,
    outbox: VecDeque<u8>,
}

impl RoomGuest {
    /// 带超时的连接（墙钟只作失败上界），随后切非阻塞由宿主每帧驱动。
    pub fn connect(address: SocketAddr) -> Result<Self, String> {
        let stream = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT).map_err(|error| {
            format!("session: reason=connect_failed address={address} error={error}")
        })?;
        stream
            .set_nonblocking(true)
            .map_err(|error| format!("session: reason=guest_nonblocking_failed error={error}"))?;
        let _ = stream.set_nodelay(true);
        Ok(Self {
            stream,
            inbox: Vec::new(),
            outbox: VecDeque::new(),
        })
    }

    /// 发一条消息（进 outbox，由 `poll` 非阻塞 flush，不阻塞 GUI）。
    pub fn send(&mut self, message: &RoomMessage) -> Result<(), String> {
        let bytes = message.encode()?;
        self.outbox.extend(bytes.iter().copied());
        self.flush()
    }

    /// 非阻塞收完当前积压消息；主机断开或流错误以英文明确返回。
    pub fn poll(&mut self) -> Result<Vec<RoomMessage>, String> {
        self.flush()?;
        let mut buffer = [0u8; READ_BUFFER];
        loop {
            match self.stream.read(&mut buffer) {
                Ok(0) => return Err("session: reason=host_disconnected".into()),
                Ok(len) => self.inbox.extend_from_slice(&buffer[..len]),
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(error) => {
                    return Err(format!("session: reason=guest_read_failed error={error}"));
                }
            }
        }
        let mut messages = Vec::new();
        loop {
            match take_frame(&self.inbox) {
                Ok(Some((bytes, consumed))) => {
                    self.inbox.drain(..consumed);
                    match RoomMessage::decode(&bytes) {
                        Ok(message) => messages.push(message),
                        Err(error) => {
                            log::warn!(target: "w3_client", "room guest message rejected: error={}", error);
                        }
                    }
                }
                Ok(None) => break,
                Err(error) => {
                    self.inbox.clear();
                    return Err(format!("session: reason=guest_frame_failed error={error}"));
                }
            }
        }
        Ok(messages)
    }

    fn flush(&mut self) -> Result<(), String> {
        if self.outbox.is_empty() {
            return Ok(());
        }
        let chunk: Vec<u8> = self.outbox.drain(..).collect();
        match self.stream.write_all(&chunk) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                for byte in chunk.into_iter().rev() {
                    self.outbox.push_front(byte);
                }
                Ok(())
            }
            Err(error) => Err(format!("session: reason=guest_write_failed error={error}")),
        }
    }
}
