//! 局域网房间发现（UDP 广播公告 / 非阻塞浏览）。
//!
//! 独立于 `w3-net` 的 lockstep 帧流：短 beacon 只带房间元数据与会话参数，
//! 不改 `PROTOCOL_VERSION`、不进权威状态 / 状态哈希 / 快照（ADR 0002 /
//! ADR 0005）。房主周期广播，加入方在固定发现端口非阻塞收包并按稳定键
//! 去重，产出大厅房间列表（纯表现层数据）。

use std::collections::BTreeSet;
use std::net::{SocketAddr, UdpSocket};

use super::state::{LanRoom, MapOptions, ROOM_SLOTS, RoomSettings};

/// 发现端口（与 Relay 的会话端口分离，不复用 lockstep 传输）。
pub const DISCOVERY_PORT: u16 = 9130;
/// beacon 魔数与版本；版本不符的包一律显式丢弃。
pub const BEACON_MAGIC: &[u8; 4] = b"W3LN";
pub const BEACON_VERSION: u8 = 1;
/// 房主 Start Game 信号的魔数 / 版本（与房间公告分流，不进 lockstep 帧流）。
pub const START_MAGIC: &[u8; 4] = b"W3LS";
pub const START_VERSION: u8 = 1;
/// 单个变长字段与整包的长度上限，防畸形包撑爆大厅列表。
pub const MAX_FIELD_BYTES: usize = 96;
pub const MAX_BEACON_BYTES: usize = 512;
/// 默认广播目标：受限广播 + 回环（同机双窗口自测也能发现）。
pub const DEFAULT_BROADCAST_TARGETS: [&str; 2] = ["255.255.255.255", "127.0.0.1"];

/// 房主广播的房间元数据（会话层，不是权威命令）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomBeacon {
    pub game_name: String,
    pub map_name: String,
    pub relay: String,
    pub host: String,
    pub players: u8,
    pub capacity: u8,
    pub revealed: bool,
    pub teams_together: bool,
}

/// 选项位：地图全亮 / 队伍同起点。
const OPTION_REVEALED: u8 = 1 << 0;
const OPTION_TEAMS_TOGETHER: u8 = 1 << 1;

impl RoomBeacon {
    /// 从房主设置派生广播内容；`players` 由大厅会话给出，不猜网络状态。
    pub fn from_settings(settings: &RoomSettings, host: &str, players: u8) -> Self {
        Self {
            game_name: settings.game_name.clone(),
            map_name: settings.map_name.clone(),
            relay: settings.relay.clone(),
            host: host.to_owned(),
            players,
            capacity: ROOM_SLOTS as u8,
            revealed: settings.options.revealed,
            teams_together: settings.options.teams_together,
        }
    }

    /// 大厅列表项（发现层 → 状态机的唯一转换入口）。
    pub fn to_room(&self) -> LanRoom {
        LanRoom {
            game_name: self.game_name.clone(),
            map_name: self.map_name.clone(),
            relay: self.relay.clone(),
            host: self.host.clone(),
            players: self.players,
            capacity: self.capacity,
            options: MapOptions {
                revealed: self.revealed,
                teams_together: self.teams_together,
            },
        }
    }

    /// 编码为固定序短包。字段一律 `u8` 长度前缀 + UTF-8 字节，末尾两个
    /// 字节分别为人数 / 容量与人数 / 选项位；无浮点、无 map、无 unknown 回显。
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        let mut out = Vec::with_capacity(64);
        out.extend_from_slice(BEACON_MAGIC);
        out.push(BEACON_VERSION);
        for field in [&self.game_name, &self.map_name, &self.relay, &self.host] {
            let bytes = field.as_bytes();
            if bytes.len() > MAX_FIELD_BYTES {
                return Err(format!(
                    "beacon_encode: reason=field_too_long field_bytes={} limit={MAX_FIELD_BYTES}",
                    bytes.len()
                ));
            }
            out.push(bytes.len() as u8);
            out.extend_from_slice(bytes);
        }
        out.push(self.players);
        out.push(self.capacity);
        out.push(self.option_bits());
        if out.len() > MAX_BEACON_BYTES {
            return Err(format!(
                "beacon_encode: reason=beacon_too_long bytes={} limit={MAX_BEACON_BYTES}",
                out.len()
            ));
        }
        Ok(out)
    }

    /// 严格解码：魔数 / 版本 / 长度 / 尾字节 / 空关键字段一律显式拒绝。
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > MAX_BEACON_BYTES {
            return Err(format!(
                "beacon_decode: reason=beacon_too_long bytes={} limit={MAX_BEACON_BYTES}",
                bytes.len()
            ));
        }
        let head = BEACON_MAGIC.len() + 1;
        if bytes.len() < head || &bytes[..BEACON_MAGIC.len()] != BEACON_MAGIC {
            return Err("beacon_decode: reason=magic_mismatch".into());
        }
        if bytes[BEACON_MAGIC.len()] != BEACON_VERSION {
            return Err(format!(
                "beacon_decode: reason=version_mismatch version={} expected={BEACON_VERSION}",
                bytes[BEACON_MAGIC.len()]
            ));
        }
        let mut cursor = head;
        let mut fields = Vec::with_capacity(4);
        for _ in 0..4 {
            let Some(&len) = bytes.get(cursor) else {
                return Err("beacon_decode: reason=missing_field_length".into());
            };
            cursor += 1;
            let len = len as usize;
            if len > MAX_FIELD_BYTES {
                return Err(format!(
                    "beacon_decode: reason=field_too_long field_bytes={len} limit={MAX_FIELD_BYTES}"
                ));
            }
            let end = cursor
                .checked_add(len)
                .ok_or("beacon_decode: reason=field_length_overflow")?;
            let raw = bytes
                .get(cursor..end)
                .ok_or("beacon_decode: reason=truncated_field")?;
            let value = std::str::from_utf8(raw)
                .map_err(|_| "beacon_decode: reason=invalid_utf8".to_owned())?
                .to_owned();
            fields.push(value);
            cursor = end;
        }
        let tail = bytes
            .get(cursor..cursor + 3)
            .ok_or("beacon_decode: reason=missing_tail")?;
        if cursor + 3 != bytes.len() {
            return Err("beacon_decode: reason=trailing_bytes".into());
        }
        if fields[0].is_empty() || fields[2].is_empty() || tail[1] == 0 {
            return Err("beacon_decode: reason=empty_required_field".into());
        }
        Ok(Self {
            game_name: fields.remove(0),
            map_name: fields.remove(0),
            relay: fields.remove(0),
            host: fields.remove(0),
            players: tail[0],
            capacity: tail[1],
            revealed: tail[2] & OPTION_REVEALED != 0,
            teams_together: tail[2] & OPTION_TEAMS_TOGETHER != 0,
        })
    }

    fn option_bits(&self) -> u8 {
        let mut bits = 0;
        if self.revealed {
            bits |= OPTION_REVEALED;
        }
        if self.teams_together {
            bits |= OPTION_TEAMS_TOGETHER;
        }
        bits
    }
}

/// 房主 Start Game 信号：加入方据此与房主同步进入对局。
///
/// 只带房间身份（Relay 地址 + 房间名），不携带权威命令 / 帧号 / 快照，
/// 也不进 lockstep 帧流；两端各自的本机导出目录与席位设置仍是本地会话
/// 参数（ADR 0001 / ADR 0004 / ADR 0005）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartSignal {
    pub relay: String,
    pub game_name: String,
}

impl StartSignal {
    /// 与 beacon 同构的短包：魔数 / 版本 + 两个长度前缀 UTF-8 字段。
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        let mut out = Vec::with_capacity(32);
        out.extend_from_slice(START_MAGIC);
        out.push(START_VERSION);
        for field in [&self.relay, &self.game_name] {
            let bytes = field.as_bytes();
            if bytes.len() > MAX_FIELD_BYTES {
                return Err(format!(
                    "start_encode: reason=field_too_long field_bytes={} limit={MAX_FIELD_BYTES}",
                    bytes.len()
                ));
            }
            out.push(bytes.len() as u8);
            out.extend_from_slice(bytes);
        }
        Ok(out)
    }

    /// 严格解码：魔数 / 版本 / 长度 / 尾字节 / 空关键字段一律显式拒绝。
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        let head = START_MAGIC.len() + 1;
        if bytes.len() > MAX_BEACON_BYTES
            || bytes.len() < head
            || &bytes[..START_MAGIC.len()] != START_MAGIC
        {
            return Err("start_decode: reason=magic_or_length_mismatch".into());
        }
        if bytes[START_MAGIC.len()] != START_VERSION {
            return Err(format!(
                "start_decode: reason=version_mismatch version={} expected={START_VERSION}",
                bytes[START_MAGIC.len()]
            ));
        }
        let mut cursor = head;
        let mut fields = Vec::with_capacity(2);
        for _ in 0..2 {
            let Some(&len) = bytes.get(cursor) else {
                return Err("start_decode: reason=missing_field_length".into());
            };
            cursor += 1;
            let end = cursor
                .checked_add(len as usize)
                .ok_or("start_decode: reason=field_length_overflow")?;
            let raw = bytes
                .get(cursor..end)
                .ok_or("start_decode: reason=truncated_field")?;
            fields.push(
                std::str::from_utf8(raw)
                    .map_err(|_| "start_decode: reason=invalid_utf8".to_owned())?
                    .to_owned(),
            );
            cursor = end;
        }
        if cursor != bytes.len() {
            return Err("start_decode: reason=trailing_bytes".into());
        }
        if fields[0].is_empty() || fields[1].is_empty() {
            return Err("start_decode: reason=empty_required_field".into());
        }
        Ok(Self {
            game_name: fields.remove(1),
            relay: fields.remove(0),
        })
    }
}

/// 把广播目标解析成 `[SocketAddr]`（发现层参数，不进权威状态）。
pub fn broadcast_targets(addresses: &[&str]) -> Result<Vec<SocketAddr>, String> {
    addresses
        .iter()
        .map(|address| {
            format!("{address}:{DISCOVERY_PORT}")
                .parse::<SocketAddr>()
                .map_err(|error| {
                    format!(
                        "discovery: reason=invalid_broadcast_target address={address} error={error}"
                    )
                })
        })
        .collect()
}

/// 房主公告器：只发 beacon，不绑定发现端口、不接收房间列表。
pub struct RoomAnnouncer {
    socket: UdpSocket,
    targets: Vec<SocketAddr>,
}

impl RoomAnnouncer {
    /// 绑定本机临时端口并允许广播；`targets` 为空时用默认广播目标。
    pub fn new(targets: &[&str]) -> Result<Self, String> {
        let socket = UdpSocket::bind("0.0.0.0:0")
            .map_err(|error| format!("discovery: reason=announcer_bind_failed error={error}"))?;
        socket
            .set_broadcast(true)
            .map_err(|error| format!("discovery: reason=broadcast_enable_failed error={error}"))?;
        let targets = if targets.is_empty() {
            broadcast_targets(&DEFAULT_BROADCAST_TARGETS)?
        } else {
            broadcast_targets(targets)?
        };
        Ok(Self { socket, targets })
    }

    /// 广播房间公告；向全部目标发同一份编码包。
    pub fn announce(&self, beacon: &RoomBeacon) -> Result<(), String> {
        self.send_all(&beacon.encode()?)
    }

    /// 广播 Start Game 信号（房主点 Start Game 只发一次，加入方据此启动）。
    pub fn announce_start(&self, signal: &StartSignal) -> Result<(), String> {
        self.send_all(&signal.encode()?)
    }

    /// 单个目标失败不影响其它目标，失败以英文结构化文本返回第一条错误，
    /// 不静默降级。
    fn send_all(&self, bytes: &[u8]) -> Result<(), String> {
        let mut first_error = None;
        let mut sent = 0usize;
        for target in &self.targets {
            match self.socket.send_to(bytes, target) {
                Ok(_) => sent += 1,
                Err(error) => {
                    log::warn!(target: "w3_client", "room announce failed: target={} error={}", target, error);
                    if first_error.is_none() {
                        first_error = Some(format!(
                            "discovery: reason=announce_failed target={target} error={error}"
                        ));
                    }
                }
            }
        }
        if sent == 0 {
            Err(first_error.unwrap_or_else(|| "discovery: reason=no_broadcast_target".into()))
        } else {
            Ok(())
        }
    }
}

/// 加入方浏览器：绑定发现端口、非阻塞收包、按稳定键去重。
pub struct RoomBrowser {
    socket: UdpSocket,
    seen: BTreeSet<String>,
    rooms: Vec<LanRoom>,
    /// 已收到、尚未被宿主取走的 Start Game 信号。
    start_signals: Vec<StartSignal>,
}

impl RoomBrowser {
    /// 绑定 `0.0.0.0:PORT` 并设非阻塞；端口被占用时以英文明确失败，
    /// 不换端口（换端口收不到广播，属静默降级）。
    pub fn new() -> Result<Self, String> {
        let socket = UdpSocket::bind(format!("0.0.0.0:{DISCOVERY_PORT}")).map_err(|error| {
            format!("discovery: reason=browser_bind_failed port={DISCOVERY_PORT} error={error}")
        })?;
        socket
            .set_nonblocking(true)
            .map_err(|error| format!("discovery: reason=nonblocking_failed error={error}"))?;
        Ok(Self {
            socket,
            seen: BTreeSet::new(),
            rooms: Vec::new(),
            start_signals: Vec::new(),
        })
    }

    /// 用外部注入的 socket 构造（测试用，不影响生产入口）。
    pub fn with_socket(socket: UdpSocket) -> Result<Self, String> {
        socket
            .set_nonblocking(true)
            .map_err(|error| format!("discovery: reason=nonblocking_failed error={error}"))?;
        Ok(Self {
            socket,
            seen: BTreeSet::new(),
            rooms: Vec::new(),
            start_signals: Vec::new(),
        })
    }

    /// 非阻塞收完当前积压包；畸形包丢弃并以英文 debug 日志留痕，不影响
    /// 其它包。返回当前稳定序房间列表的克隆。
    pub fn poll(&mut self) -> Vec<LanRoom> {
        let mut buffer = [0u8; MAX_BEACON_BYTES];
        loop {
            match self.socket.recv_from(&mut buffer) {
                Ok((len, _source)) => self.accept_bytes(&buffer[..len]),
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(error) => {
                    log::warn!(target: "w3_client", "room discovery recv failed: error={}", error);
                    break;
                }
            }
        }
        self.rooms.clone()
    }

    /// 当前稳定序列表（不收新包）。
    pub fn rooms(&self) -> &[LanRoom] {
        &self.rooms
    }

    /// 取走并清空已收到的 Start Game 信号（宿主每帧消费一次）。
    pub fn take_start_signals(&mut self) -> Vec<StartSignal> {
        std::mem::take(&mut self.start_signals)
    }

    /// 注入一份已收到的发现字节（会话层唯一接纳入口）。
    ///
    /// `poll()` 与实际传输解耦，CPU 回归可零网络、零时序地喂包；Start
    /// 信号与房间公告按魔数分流，畸形包丢弃并以英文 debug 日志留痕，
    /// 不影响其它包。
    pub fn accept_bytes(&mut self, bytes: &[u8]) {
        if let Ok(signal) = StartSignal::decode(bytes) {
            if !self.start_signals.contains(&signal) {
                self.start_signals.push(signal);
            }
            return;
        }
        let beacon = match RoomBeacon::decode(bytes) {
            Ok(beacon) => beacon,
            Err(error) => {
                log::debug!(target: "w3_client", "room discovery packet rejected: error={}", error);
                return;
            }
        };
        // 稳定去重键：Relay 地址 + 房间名；同房间重复广播只更新不新增。
        let key = format!("{}|{}", beacon.relay, beacon.game_name);
        let room = beacon.to_room();
        if let Some(existing) = self
            .rooms
            .iter_mut()
            .find(|candidate| format!("{}|{}", candidate.relay, candidate.game_name) == key)
        {
            *existing = room;
        } else if self.seen.insert(key) {
            self.rooms.push(room);
            self.rooms.sort_by(|a, b| {
                (a.relay.as_str(), a.game_name.as_str())
                    .cmp(&(b.relay.as_str(), b.game_name.as_str()))
            });
        }
    }
}
