//! 局域网房间发现（UDP 广播，仅用于发现；房间会话本身走 TCP）。
//!
//! 借鉴 War3 W3GS 发现层语义：加入方广播 `SearchRequest`，房主周期广播
//! `RoomBeacon`（0x32 REFRESHGAME 类比）、对请求单播 `GameInfo`（0x30
//! 类比），开始 / 撤销房间广播 `DecreateSignal`（0x33 类比）。加入方在
//! 固定发现端口非阻塞收包并按稳定键去重，产出大厅房间列表。
//!
//! 独立于 `w3-net` 的 lockstep 帧流：短包只带房间元数据与会话参数，不改
//! `PROTOCOL_VERSION`、不进权威状态 / 状态哈希 / 快照（ADR 0002 / ADR 0005）。

use std::collections::BTreeSet;
use std::net::{SocketAddr, UdpSocket};

use super::state::{LanRoom, MapOptions, ROOM_SLOTS, RoomSettings};

/// 加入方浏览端口（与 Relay 的会话端口分离，不复用 lockstep 传输）。
pub const DISCOVERY_PORT: u16 = 9130;
/// 房主监听搜索请求的端口：与浏览端口分离，同机双窗口不抢端口。
pub const DISCOVERY_HOST_PORT: u16 = 9131;
/// beacon 魔数与版本；版本不符的包一律显式丢弃。
pub const BEACON_MAGIC: &[u8; 4] = b"W3LN";
pub const BEACON_VERSION: u8 = 1;
/// 加入方搜索请求（0x2F SEARCHGAME 类比）。
pub const SEARCH_MAGIC: &[u8; 4] = b"W3LQ";
/// 房主对搜索请求的单播应答（0x30 GAMEINFO 类比）。
pub const INFO_MAGIC: &[u8; 4] = b"W3LI";
/// 房主撤销房间（0x33 DECREATEGAME 类比）。
pub const DECREATE_MAGIC: &[u8; 4] = b"W3LD";
pub const SIGNAL_VERSION: u8 = 1;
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

/// 房间身份短包：撤销房间用，只有 Relay 地址与房间名。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomIdentity {
    pub relay: String,
    pub game_name: String,
}

/// 用给定魔数编码两个长度前缀 UTF-8 字段。
fn encode_signal(magic: &[u8; 4], identity: &RoomIdentity) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(32);
    out.extend_from_slice(magic);
    out.push(SIGNAL_VERSION);
    for field in [&identity.relay, &identity.game_name] {
        let bytes = field.as_bytes();
        if bytes.len() > MAX_FIELD_BYTES {
            return Err(format!(
                "discovery: reason=field_too_long field_bytes={} limit={MAX_FIELD_BYTES}",
                bytes.len()
            ));
        }
        out.push(bytes.len() as u8);
        out.extend_from_slice(bytes);
    }
    Ok(out)
}

/// 严格解码两个长度前缀字段；魔数 / 版本 / 尾字节 / 空字段显式拒绝。
fn decode_signal(bytes: &[u8], magic: &[u8; 4]) -> Result<RoomIdentity, String> {
    let head = magic.len() + 1;
    if bytes.len() > MAX_BEACON_BYTES || bytes.len() < head || &bytes[..magic.len()] != magic {
        return Err("discovery: reason=magic_or_length_mismatch".into());
    }
    if bytes[magic.len()] != SIGNAL_VERSION {
        return Err(format!(
            "discovery: reason=version_mismatch version={} expected={SIGNAL_VERSION}",
            bytes[magic.len()]
        ));
    }
    let mut cursor = head;
    let mut fields = Vec::with_capacity(2);
    for _ in 0..2 {
        let Some(&len) = bytes.get(cursor) else {
            return Err("discovery: reason=missing_field_length".into());
        };
        cursor += 1;
        let end = cursor
            .checked_add(len as usize)
            .ok_or("discovery: reason=field_length_overflow")?;
        let raw = bytes
            .get(cursor..end)
            .ok_or("discovery: reason=truncated_field")?;
        fields.push(
            std::str::from_utf8(raw)
                .map_err(|_| "discovery: reason=invalid_utf8".to_owned())?
                .to_owned(),
        );
        cursor = end;
    }
    if cursor != bytes.len() {
        return Err("discovery: reason=trailing_bytes".into());
    }
    if fields[0].is_empty() || fields[1].is_empty() {
        return Err("discovery: reason=empty_required_field".into());
    }
    Ok(RoomIdentity {
        game_name: fields.remove(1),
        relay: fields.remove(0),
    })
}

/// 加入方搜索请求：无载荷，广播到房主监听端口。
pub fn encode_search() -> Vec<u8> {
    let mut out = Vec::with_capacity(5);
    out.extend_from_slice(SEARCH_MAGIC);
    out.push(SIGNAL_VERSION);
    out
}

/// 房主对搜索请求的单播应答：魔数 + 版本 + `RoomBeacon` 字段。
pub fn encode_game_info(beacon: &RoomBeacon) -> Result<Vec<u8>, String> {
    let raw = beacon.encode()?;
    let mut out = Vec::with_capacity(raw.len());
    out.extend_from_slice(INFO_MAGIC);
    out.push(SIGNAL_VERSION);
    out.extend_from_slice(&raw[BEACON_MAGIC.len() + 1..]);
    Ok(out)
}

/// 解码单播应答，复用 `RoomBeacon::decode` 的严格判据。
pub fn decode_game_info(bytes: &[u8]) -> Result<RoomBeacon, String> {
    let head = INFO_MAGIC.len() + 1;
    if bytes.len() > MAX_BEACON_BYTES
        || bytes.len() < head
        || &bytes[..INFO_MAGIC.len()] != INFO_MAGIC
    {
        return Err("discovery: reason=info_magic_or_length_mismatch".into());
    }
    if bytes[INFO_MAGIC.len()] != SIGNAL_VERSION {
        return Err("discovery: reason=info_version_mismatch".into());
    }
    let mut raw = Vec::with_capacity(bytes.len());
    raw.extend_from_slice(BEACON_MAGIC);
    raw.push(BEACON_VERSION);
    raw.extend_from_slice(&bytes[head..]);
    RoomBeacon::decode(&raw)
}

/// 房主撤销房间广播（开始载入 / 关闭房间时发送）。
pub fn encode_decreate(identity: &RoomIdentity) -> Result<Vec<u8>, String> {
    encode_signal(DECREATE_MAGIC, identity)
}

/// 撤销包解码（严格，畸形包丢弃）。
pub fn decode_decreate(bytes: &[u8]) -> Result<RoomIdentity, String> {
    decode_signal(bytes, DECREATE_MAGIC)
}

/// 把广播目标解析成 `[SocketAddr]`（发现层参数，不进权威状态）。
pub fn broadcast_targets(addresses: &[&str], port: u16) -> Result<Vec<SocketAddr>, String> {
    addresses
        .iter()
        .map(|address| {
            format!("{address}:{port}")
                .parse::<SocketAddr>()
                .map_err(|error| {
                    format!(
                        "discovery: reason=invalid_broadcast_target address={address} error={error}"
                    )
                })
        })
        .collect()
}

/// 房主公告器：只发广播 / 单播应答，不绑定发现端口、不接收房间列表。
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
            broadcast_targets(&DEFAULT_BROADCAST_TARGETS, DISCOVERY_PORT)?
        } else {
            broadcast_targets(targets, DISCOVERY_PORT)?
        };
        Ok(Self { socket, targets })
    }

    /// 周期广播房间公告（0x32 REFRESHGAME 类比）。
    pub fn announce(&self, beacon: &RoomBeacon) -> Result<(), String> {
        self.send_all(&beacon.encode()?)
    }

    /// 广播撤销房间（开始载入 / 关闭房间）。
    pub fn announce_decreate(&self, identity: &RoomIdentity) -> Result<(), String> {
        self.send_all(&encode_decreate(identity)?)
    }

    /// 对搜索请求来源单播 `GameInfo`（0x30 类比），目标端口是浏览端口。
    pub fn send_game_info(
        &self,
        beacon: &RoomBeacon,
        host_ip: std::net::IpAddr,
    ) -> Result<(), String> {
        let target = SocketAddr::new(host_ip, DISCOVERY_PORT);
        self.send_to_target(&encode_game_info(beacon)?, target)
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

    fn send_to_target(&self, bytes: &[u8], target: SocketAddr) -> Result<(), String> {
        self.socket
            .send_to(bytes, target)
            .map(|_| ())
            .map_err(|error| {
                format!("discovery: reason=unicast_failed target={target} error={error}")
            })
    }
}

/// 加入方搜索器：进入大厅 / 刷新时广播一次搜索请求。
pub struct RoomSearcher {
    socket: UdpSocket,
    targets: Vec<SocketAddr>,
}

impl RoomSearcher {
    pub fn new() -> Result<Self, String> {
        let socket = UdpSocket::bind("0.0.0.0:0")
            .map_err(|error| format!("discovery: reason=searcher_bind_failed error={error}"))?;
        socket
            .set_broadcast(true)
            .map_err(|error| format!("discovery: reason=broadcast_enable_failed error={error}"))?;
        Ok(Self {
            socket,
            targets: broadcast_targets(&DEFAULT_BROADCAST_TARGETS, DISCOVERY_HOST_PORT)?,
        })
    }

    /// 广播一次搜索请求；房主收到后单播 `GameInfo` 到浏览端口。
    pub fn send_search(&self) -> Result<(), String> {
        let bytes = encode_search();
        for target in &self.targets {
            if let Err(error) = self.socket.send_to(&bytes, target) {
                log::warn!(target: "w3_client", "room search failed: target={} error={}", target, error);
            }
        }
        Ok(())
    }
}

/// 房主搜索监听：独立端口收 SearchRequest，避免与加入方浏览端口冲突。
pub struct RoomSearchListener {
    socket: UdpSocket,
}

impl RoomSearchListener {
    pub fn new() -> Result<Self, String> {
        let socket = UdpSocket::bind(format!("0.0.0.0:{DISCOVERY_HOST_PORT}")).map_err(|error| {
            format!("discovery: reason=host_listener_bind_failed port={DISCOVERY_HOST_PORT} error={error}")
        })?;
        socket
            .set_nonblocking(true)
            .map_err(|error| format!("discovery: reason=nonblocking_failed error={error}"))?;
        Ok(Self { socket })
    }

    /// 返回本帧所有搜索请求来源 IP（房主据此单播应答）。
    pub fn poll(&self) -> Vec<std::net::IpAddr> {
        let mut sources = Vec::new();
        let mut buffer = [0u8; MAX_BEACON_BYTES];
        loop {
            match self.socket.recv_from(&mut buffer) {
                Ok((len, source)) => {
                    if len == SEARCH_MAGIC.len() + 1
                        && &buffer[..SEARCH_MAGIC.len()] == SEARCH_MAGIC
                        && buffer[SEARCH_MAGIC.len()] == SIGNAL_VERSION
                    {
                        sources.push(source.ip());
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(error) => {
                    log::warn!(target: "w3_client", "room search recv failed: error={}", error);
                    break;
                }
            }
        }
        sources.sort_by_key(|ip| ip.to_string());
        sources.dedup();
        sources
    }
}

/// 加入方浏览器：绑定发现端口、非阻塞收包、按稳定键去重。
pub struct RoomBrowser {
    socket: UdpSocket,
    seen: BTreeSet<String>,
    rooms: Vec<LanRoom>,
}

impl RoomBrowser {
    /// 绑定 `0.0.0.0:PORT` 并设非阻塞；端口被占用时以英文明确失败，
    /// 不换端口（换端口收不到广播，属静默降级）。
    pub fn new() -> Result<Self, String> {
        let socket = UdpSocket::bind(format!("0.0.0.0:{DISCOVERY_PORT}")).map_err(|error| {
            format!("discovery: reason=browser_bind_failed port={DISCOVERY_PORT} error={error}")
        })?;
        Self::with_socket(socket)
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

    /// 注入一份已收到的发现字节（会话层唯一接纳入口）。
    ///
    /// `poll()` 与实际传输解耦，CPU 回归可零网络、零时序地喂包；单播应答 /
    /// 撤销 / 周期公告按魔数分流，畸形包丢弃并以英文 debug 日志留痕，
    /// 不影响其它包。
    pub fn accept_bytes(&mut self, bytes: &[u8]) {
        if let Ok(identity) = decode_decreate(bytes) {
            self.remove_room(&identity);
            return;
        }
        let beacon = if let Ok(beacon) = decode_game_info(bytes) {
            beacon
        } else {
            match RoomBeacon::decode(bytes) {
                Ok(beacon) => beacon,
                Err(error) => {
                    log::debug!(target: "w3_client", "room discovery packet rejected: error={}", error);
                    return;
                }
            }
        };
        self.accept_beacon(beacon);
    }

    /// 稳定去重键：Relay 地址 + 房间名；同房间重复广播只更新不新增。
    fn accept_beacon(&mut self, beacon: RoomBeacon) {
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

    /// 撤销房间后允许同名房间再次出现（清掉去重键）。
    fn remove_room(&mut self, identity: &RoomIdentity) {
        let key = format!("{}|{}", identity.relay, identity.game_name);
        self.rooms
            .retain(|room| format!("{}|{}", room.relay, room.game_name) != key);
        self.seen.remove(&key);
    }
}
