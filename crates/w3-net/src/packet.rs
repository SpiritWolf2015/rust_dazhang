//! 本项目私有 Event 线格式（W3N1）的帧头。
//!
//! 借鉴 `vera20k` 的 lockstep / reliable UDP 架构，但**不复用**其 RA2
//! `FRAMEINFO` / `FRAMESYNC` 包布局：magic、包头与校验和自定义，显式小端
//! 整数编码，与 ADR 0002 的确定性字节约定一致。
//! payload 层改用 Protocol Buffers（见 `payload.rs` / ADR 0005）；**帧头
//! 的 25B 布局与处理逻辑保持不变**，继续承载帧号、sequence、版本与校验。

use crate::error::NetError;

// payload 编解码 API 显式重导出，保持 `packet` 模块下的调用方 import 不变；
// 不导出 `pb` 生成类型与内部辅助，避免公开面扩散到帧头模块之外（ISP / SRP）。
pub use crate::payload::{
    FrameCommands, decode_commands, encode_commands, entity_from_raw, parse_ack, parse_checksum,
    parse_reject, parse_resync_replay, parse_resync_request, parse_welcome, payload_ack,
    payload_checksum, payload_reject, payload_resync_replay, payload_resync_request,
    payload_welcome,
};

/// 四字节 magic，明确与 RA2 原生包区分。
pub const MAGIC: [u8; 4] = *b"W3N1";
/// 协议版本；客户端与 relay 必须一致，不匹配明确拒绝。
/// 2 = payload 改用 protobuf（ADR 0005，BREAKING，schema 变更须继续递增）。
/// 3 = 玩法命令线格式，ADR 0005 §3（顶层 `CommandBatch` 追加玩法命令批）；
///     明确拒绝 v2，不保留解码垫片，不按新 schema 解码旧 payload。
/// 4 = 新增游戏玩法命令变体 `ReviveHero` / `CancelRevive`（ADR 0005 §3，
///     `GameplayCommand.oneof` 只追加 tag 33 / 34）；明确拒绝 v3，玩法命令
///     字段不被静默当作 unknown field，客户端与 relay 同步发布。
/// 5 = 新增游戏玩法命令变体 `UpgradeTownHall`（ADR 0005 §3，
///     `GameplayCommand.oneof` 只追加 tag 35，`cancel` 为变体内字段）；
///     明确拒绝 v4，玩法命令字段不被静默当作 unknown field。
/// 6 = 新增系统级游戏玩法命令变体 `SeedCreepCamp`（ADR 0005 §3，
///     `GameplayCommand.oneof` 只追加 tag 36，`reserved 14 to 32` 原样保留）；
///     `player_id` 的中立归属同源校验仍由 `w3-core` 承担；明确拒绝 v5，
///     玩法命令字段不被静默当作 unknown field，客户端与 relay 同步发布。
/// 7 = 新增 9 个 P8.5d 物品 / 商店 / 回城玩法命令变体（ADR 0005 §3，
///     `GameplayCommand.oneof` 只追加 tag 37–45，`reserved 14 to 32` 与
///     tag 33–36 一字不动）；明确拒绝 v6，玩法命令字段不被静默当作
///     unknown field，客户端与 relay 同步发布。
/// 8 = 新增 13 个 P9 族特色机制玩法命令变体（ADR 0005 §3，
///     `GameplayCommand.oneof` 只追加 tag 46–58，`reserved 14 to 32` 与
///     tag 33–45 一字不动）；明确拒绝 v7，玩法命令字段不被静默当作
///     unknown field，客户端与 relay 同步发布。
/// 9 = 新增 5 个 P11 技能系统施法 / 英雄技能玩法命令变体（ADR 0005 §3，
///     `GameplayCommand.oneof` 只追加 tag 59–63，`reserved 14 to 32` 与
///     tag 4–13 / 33–58 一字不动，`EffectDef` 字段编号保持不动）；明确
///     拒绝 v8，玩法命令字段不被静默当作 unknown field，客户端与 relay
///     同步发布。
/// 10 = 新增 P18 酒馆买活玩法命令变体 `BuybackHero`（ADR 0005 §3，
///     `GameplayCommand.oneof` 只追加 tag 64，`reserved 14 to 32` 与
///     tag 4–13 / 33–63 一字不动）；明确拒绝 v9，玩法命令字段不被静默
///     当作 unknown field，客户端与 relay 同步发布。
/// 11 = 仅因 `SIM_VERSION` 10→11 同步 bump（ADR 0002 §7 / ADR 0005 §3），
///     `GameplayCommand.oneof` 无新增 tag：技能命令 tag 4 / 59–64 已齐备、
///     新增权威运行态为模拟内部结算状态由已有命令驱动、不进线格式；
///     `reserved 14 to 32` 与既有 tag 4–64 一字不动；明确拒绝 v10，
///     玩法命令字段不被静默当作 unknown field，客户端与 relay 同步发布。
/// 12 = P19 三条经典单位命令变体（R13.2 / R13.6）：`Command.oneof`
///     只追加 tag 17 / 18 / 19（跳过 `reserved 11 to 16`），新增
///     PatrolCommand / HoldPosition / AttackMoveCommand 三个 message；
///     `GameplayCommand.oneof` 与既有 `Command` tag 4–10 一字不动；
///     明确拒绝 v11，三新命令字段不被静默当作 unknown field 丢弃后
///     进入权威命令流，客户端与 relay 同步发布（ADR 0005 §3）。
/// 与 `w3-core` 的 `SNAPSHOT_VERSION` / `SIM_VERSION` 是相互独立的版本号。
/// 14（块三十 R5.3 克制矩阵 7×8 + 完整按 DefId）：`Spawn` 线格式追加
/// `unit_def`（uint32，proto tag 7），三版本号 13→14 全套同步，旧 v13
/// 网络包按 `VersionMismatch` 明确拒绝（ADR 0002 / ADR 0005 §3）。
/// 15（块三十二 R6.4 属性书永久加成）：本块 proto 线格式一字不动
/// （`Command` / `GameplayCommand` 无新增 tag、既有 reserved 全保留），
/// 仅因 `StatMods` 新增三个权威运行态字段联动 `SIM_VERSION` 14→15，
/// 按 ADR 0002 §7 / ADR 0005 §3 同步 bump `PROTOCOL_VERSION` 14→15，
/// 旧 v14 网络包按 `VersionMismatch` 明确拒绝，客户端与 relay 同步发布。
/// 16（块三十三 R6.4 攻速承接）：本块 proto 线格式一字不动
/// （`Command` / `GameplayCommand` 无新增 tag、既有 reserved 全保留），
/// 仅因 `UnitGameplayState` 新增 `attack_cooldown_frames` 权威运行态
/// 字段联动 `SIM_VERSION` 15→16，按 ADR 0002 §7 / ADR 0005 §3 同步
/// bump `PROTOCOL_VERSION` 15→16，旧 v15 网络包按 `VersionMismatch`
/// 明确拒绝，客户端与 relay 同步发布。
/// 17（块三十六 道具属性修正回退）：本块 proto 线格式一字不动
/// （`Command` / `GameplayCommand` 无新增 tag、既有 reserved 全保留），
/// 仅因 `ItemInstanceState` 新增两个权威运行态账本字段联动
/// `SIM_VERSION` 16→17，按 ADR 0002 §7 / ADR 0005 §3 同步
/// bump `PROTOCOL_VERSION` 16→17，旧 v16 网络包按 `VersionMismatch`
/// 明确拒绝，客户端与 relay 同步发布。
/// 18（P25 联机席位与启动控制，ADR 0005 §3）：`W3N1` 25B 帧头、
/// 既有命令标签 / 字段名 / reserved 号与 `GameplaySetAi` 线字段不变；
/// 只追加 `MeleeHello` / `MeleeDescriptor` / `MeleeReady` 三个控制消息、
/// `Welcome` 可选 tag 7 与包种类 `Ready`（下一未用值 10）。Melee Hello
/// 用新消息载荷、普通 Hello 仍为空载荷；旧 v17 明确按 `VersionMismatch`
/// 拒绝，不把玩法命令字段静默当作 unknown field，两端同步发布。
/// 19（P26 静态摆放身份派生，ADR 0002 §7 / ADR 0005 §3）：`w3net.proto`
/// 一字不动、无新增 message / oneof 变体 / 字段 / tag，帧 0 批由契约层
/// 收缩接纳范围；仅因 `SIM_VERSION` 18→19 与派生语义变更同步 bump，
/// 旧 v18 及更早网络包按 `VersionMismatch` 明确拒绝、不提供迁移垫片，
/// 玩法命令字段与 Melee 控制字段 MUST NOT 被静默当作 unknown field，
/// 客户端与 relay 同步发布。
/// 23（M3 迷雾权威化，ADR 0002 §7 / ADR 0005 §3）：`w3net.proto`
/// 一字不动、无新增 message / oneof 变体 / 字段 / tag；仅因 `SIM_VERSION`
/// 22→23 与新增迷雾分槽权威态同步 bump，旧 v22 及更早网络包按
/// `VersionMismatch` 明确拒绝、不提供迁移垫片，客户端与 relay 同步发布。
/// 24（M4 能力 / 效果层全量，ADR 0002 §7 / ADR 0005 §3）：`w3net.proto`
/// 一字不动、无新增 message / oneof 变体 / 字段 / tag；仅因 `SIM_VERSION`
/// 23→24 与新增效果组合分派权威态同步 bump，旧 v23 及更早网络包按
/// `VersionMismatch` 明确拒绝、不提供迁移垫片，客户端与 relay 同步发布。
/// 25（C24 最后 11 个固有盲区 code 的逐 code 分派与施法 `ctx`，ADR 0002 §7
/// / ADR 0005 §3）：`w3net.proto` 一字不动、无新增 message / oneof 变体 /
/// 字段 / tag；仅因 `SIM_VERSION` 24→25 与新增整数帧权威时效运行态同步
/// bump，旧 v24 及更早网络包按 `VersionMismatch` 明确拒绝、不提供迁移垫片，
/// 客户端与 relay 同步发布。
/// 26（C25 光环深层效果，ADR 0002 §7 / ADR 0005 §3）：C25 新增光环深层
/// 语义权威状态字段，`SNAPSHOT_VERSION` / `SIM_VERSION` 与本版本号三版本号
/// 25→26 全套同步；旧 v25 及更早网络包按 `VersionMismatch` 明确拒绝、
/// 不提供跨版本迁移垫片，客户端与 relay 同步发布。ADR 0005 canonical
/// 线格式不变（字段编号只追加 / 不复用 / 不改名、`repeated` + 显式顺序、
/// 禁止 unknown fields 透传、禁止非规范 varint）；`w3net.proto` 一字不动，
/// 本批不新增 proto tag / 变体 / 线格式字段，故只是版本号随动。
/// 27（C26 波次预算重入，ADR 0002 §7 / ADR 0005 §3）：C26 新增权威
/// 波前运行态字段（`CastContext.wave` 预算重入 / `WaveImpact` 对象展开），
/// `SNAPSHOT_VERSION` / `SIM_VERSION` 与本版本号三版本号 26→27 全套同步；
/// 旧 v26 及更早网络包按 `VersionMismatch` 明确拒绝、不提供跨版本迁移，
/// 客户端与 relay 同步发布。ADR 0005 canonical 线格式不变（字段编号只追加 /
/// 不复用 / 不改名、`repeated` + 显式顺序、禁止 unknown fields 透传、禁止
/// 非规范 varint）；`w3net.proto` 一字不动，本批不新增 proto tag / 变体 /
/// 线格式字段，故只是版本号随动。
/// 28（C27 深层判据 helper，ADR 0002 §7 / ADR 0005 §3）：C27 新增权威
/// 状态字段与规则组（getUnit / hostile / lv 深层判据 helper 承接），
/// `SNAPSHOT_VERSION` / `SIM_VERSION` 与本版本号三版本号 27→28 全套同步；
/// 旧 v27 及更早网络包按 `VersionMismatch` 明确拒绝、不提供跨版本迁移，
/// 客户端与 relay 同步发布。ADR 0005 canonical 线格式不变（字段编号只追加 /
/// 不复用 / 不改名、`repeated` + 显式顺序、禁止 unknown fields 透传、禁止
/// 非规范 varint）；`w3net.proto` 一字不动，本批不新增 proto tag / 变体 /
/// 线格式字段，故只是版本号随动。
/// 29（C28 接入运行链，ADR 0002 §7 / ADR 0005 §3）：C28 新增权威
/// 状态字段（真实联盟矩阵注入与英雄等级门运行态承接），
/// `SNAPSHOT_VERSION` / `SIM_VERSION` 与本版本号三版本号 28→29 全套同步；
/// 旧 v28 及更早网络包按 `VersionMismatch` 明确拒绝、不提供跨版本迁移，
/// 客户端与 relay 同步发布。ADR 0005 canonical 线格式不变（字段编号只追加 /
/// 不复用 / 不改名、`repeated` + 显式顺序、禁止 unknown fields 透传、禁止
/// 非规范 varint）；`w3net.proto` 一字不动，本批不新增 proto tag / 变体 /
/// 线格式字段，故只是版本号随动。
/// 30（2027-01-01 零真人裁判观战 / 双 AI 席位，ADR 0002 §7 / ADR 0005 §3）：
/// `MeleeDescriptor` 的 `human_count` 值域由 1|2 扩为 0|1|2、角色表允许
/// `[Ai, Ai]`，并新增观战令牌 / `OBSERVER_SEAT` 控制语义；`w3net.proto`
/// 一字不动、无新增 message / oneof 变体 / 字段 / tag，只是描述符合法值域
/// 与随动版本号变更；`SNAPSHOT_VERSION` / `SIM_VERSION` 因 `AiState` 多目标
/// 权威态同步 29→30，旧 v29 及更早网络包按 `VersionMismatch` 明确拒绝、
/// 不提供跨版本迁移，客户端与 relay 同步发布。
/// 31（AI 建造放置命令面，ADR 0002 §7 / ADR 0005 §3）：`w3net.proto`
/// 只追加 `GameplayBuild` 消息与 `GameplayCommand.oneof` tag 65（kind 码
/// 43），`GameplayTrain`、`reserved 14 to 32` 与既有 tag 4–13 / 33–64
/// 一字不动；`SNAPSHOT_VERSION` / `SIM_VERSION` 因建造占位 / 施工进度
/// 新增权威态同步 30→31，旧 v30 及更早网络包按 `VersionMismatch` 明确
/// 拒绝、玩法命令字段绝不被静默当作 unknown field，不提供跨版本迁移，
/// 客户端与 relay 同步发布。
/// 32（AI 采木命令面，ADR 0002 §7 / ADR 0005 §3）：`w3net.proto`
/// 只追加 `GameplayHarvestLumber` 消息与 `GameplayCommand.oneof` tag 66
/// （kind 码 44），`Gather` / `GameplayTrain` / `GameplayBuild`、
/// `reserved 14 to 32` 与既有 tag 4–13 / 33–65 一字不动；
/// `SNAPSHOT_VERSION` / `SIM_VERSION` 因树木 / 木材工人权威态同步
/// 31→32，旧 v31 及更早网络包按 `VersionMismatch` 明确拒绝、玩法命令
/// 字段绝不被静默当作 unknown field，不提供跨版本迁移，客户端与
/// relay 同步发布。
/// 33（ai-captain-and-waves captain 四态机与编组 / 进攻 / 撤退权威态，
/// ADR 0002 §7 / ADR 0005 §3）：captain 四态机、六级 `pickTarget` ladder
/// 与编组 / 进攻 / 撤退权威态进四处同步，决策不进联机 `CommandBatch`；
/// `SNAPSHOT_VERSION` / `SIM_VERSION` 与本版本号三版本号 32→33 全套同步、
/// golden hash 按新实现重取；旧 v32 及更早网络包按 `VersionMismatch`
/// 明确拒绝、不提供跨版本迁移垫片，确定性门禁口径不变，客户端与
/// relay 同步发布。ADR 0005 canonical 线格式不变（字段编号只追加 /
/// 不复用 / 不改名、`repeated` + 显式顺序、禁止 unknown fields 透传、
/// 禁止非规范 varint）；`w3net.proto` 一字不动，本批不新增 proto
/// message / tag / 变体 / 线格式字段，故只是版本号随动。
/// 34（`melee-1-0-openwar3-parity` 开局经济真值段 `OpeningEconomyDef`，
/// ADR 0002 §7 / ADR 0005 §3）：`FrozenDefinitions` 新增可选开局经济真值段
///（R3.1 / R3.2），经 `compute_defs_hash` 进入 `defs_hash` / `content_hash`
/// 快照头；`SNAPSHOT_VERSION` / `SIM_VERSION` 与本版本号三版本号 33→34 全套
/// 同步；旧 v33 及更早网络包按 `VersionMismatch` 明确拒绝、不提供跨版本迁移
/// 垫片，客户端与 relay 同步发布。ADR 0005 canonical 线格式不变（字段编号
/// 只追加 / 不复用 / 不改名、`repeated` + 显式顺序、禁止 unknown fields
/// 透传、禁止非规范 varint）；`w3net.proto` schema 定义一字不动，本批不新增
/// proto message / tag / 变体 / 线格式字段，故只是版本号随动。
/// 35（采集往返权威态 `LumberWorker` / `LumberPhase`，ADR 0002 §7 /
/// ADR 0005 §3）：`LumberWorker` 新增 `dropoff` / `carried_gold` / `is_gold`
/// 与 `LumberPhase::AtResource` / `ToDropoff` 权威态，四处同步进状态哈希 /
/// 快照 / `first_difference()` / `restore_snapshot`（R1.4 / R3.1 / R3.3）；
/// `SNAPSHOT_VERSION` / `SIM_VERSION` 与本版本号三版本号 34→35 全套同步，
/// 旧 v34 及更早网络包按 `VersionMismatch` 明确拒绝、不提供跨版本迁移垫片，
/// 客户端与 relay 同步发布。ADR 0005 canonical 线格式不变（字段编号只追加 /
/// 不复用 / 不改名、`repeated` + 显式顺序、禁止 unknown fields 透传、禁止
/// 非规范 varint）；`w3net.proto` schema 定义一字不动，本批不新增 proto
/// message / tag / 变体 / 线格式字段，故只是版本号随动。
pub const PROTOCOL_VERSION: u8 = 35;
/// 固定包头长度：magic4 + version1 + kind1 + sender1 + seq4 + frame8 + len2 + sum4。
pub const HEADER_LEN: usize = 25;
const MAX_PAYLOAD: usize = u16::MAX as usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PacketKind {
    Hello = 1,
    Welcome = 2,
    Input = 3,
    Frame = 4,
    Ack = 5,
    Checksum = 6,
    ResyncRequest = 7,
    ResyncReplay = 8,
    Reject = 9,
    /// PROTOCOL_VERSION 18：Melee 开局确认包（下一未用值，只追加）。
    Ready = 10,
}

impl PacketKind {
    pub fn from_tag(tag: u8) -> Option<Self> {
        Some(match tag {
            1 => Self::Hello,
            2 => Self::Welcome,
            3 => Self::Input,
            4 => Self::Frame,
            5 => Self::Ack,
            6 => Self::Checksum,
            7 => Self::ResyncRequest,
            8 => Self::ResyncReplay,
            9 => Self::Reject,
            10 => Self::Ready,
            _ => return None,
        })
    }

    pub fn tag(self) -> u8 {
        self as u8
    }
}

/// 一个网络包；`frame` 是本包所属逻辑帧，`sequence` 供可靠层去重与确认。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Packet {
    pub version: u8,
    pub kind: PacketKind,
    pub sender: u8,
    pub sequence: u32,
    pub frame: u64,
    pub payload: Vec<u8>,
}

/// FNV-1a 32 位校验和，与 `w3-core` 状态哈希同族但只用于线格式完整性。
fn fnv1a(bytes: &[u8]) -> u32 {
    let mut hash = 0x811c_9dc5u32;
    for &byte in bytes {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

impl Packet {
    pub fn new(kind: PacketKind, sender: u8, sequence: u32, frame: u64, payload: Vec<u8>) -> Self {
        Self {
            version: PROTOCOL_VERSION,
            kind,
            sender,
            sequence,
            frame,
            payload,
        }
    }

    /// 显式小端编码；校验和覆盖包头前 21 字节与整个（protobuf 编码后的）payload。
    pub fn encode(&self) -> Result<Vec<u8>, NetError> {
        if self.payload.len() > MAX_PAYLOAD {
            return Err(NetError::Malformed(format!(
                "payload too large: len={}",
                self.payload.len()
            )));
        }
        let mut out = Vec::with_capacity(HEADER_LEN + self.payload.len());
        out.extend_from_slice(&MAGIC);
        out.push(self.version);
        out.push(self.kind.tag());
        out.push(self.sender);
        out.extend_from_slice(&self.sequence.to_le_bytes());
        out.extend_from_slice(&self.frame.to_le_bytes());
        out.extend_from_slice(&(self.payload.len() as u16).to_le_bytes());
        let mut digest = Vec::with_capacity(21 + self.payload.len());
        digest.extend_from_slice(&out[..21]);
        digest.extend_from_slice(&self.payload);
        out.extend_from_slice(&fnv1a(&digest).to_le_bytes());
        out.extend_from_slice(&self.payload);
        Ok(out)
    }

    /// 解码并校验 magic / 版本 / 长度 / 校验和；任一失败显式报错。
    pub fn decode(bytes: &[u8]) -> Result<Self, NetError> {
        if bytes.len() < HEADER_LEN {
            return Err(NetError::Malformed(format!(
                "packet too short: len={}",
                bytes.len()
            )));
        }
        if bytes[..4] != MAGIC[..] {
            return Err(NetError::Malformed("bad magic".into()));
        }
        let version = bytes[4];
        if version != PROTOCOL_VERSION {
            return Err(NetError::VersionMismatch {
                expected: PROTOCOL_VERSION,
                found: version,
            });
        }
        let kind = PacketKind::from_tag(bytes[5])
            .ok_or_else(|| NetError::Malformed(format!("unknown kind={}", bytes[5])))?;
        let sender = bytes[6];
        let sequence = read_u32(bytes, 7);
        let frame = read_u64(bytes, 11);
        let payload_len = u16::from_le_bytes([bytes[19], bytes[20]]) as usize;
        let expected_sum = read_u32(bytes, 21);
        if bytes.len() != HEADER_LEN + payload_len {
            return Err(NetError::Malformed(format!(
                "length mismatch: header={} actual={}",
                payload_len,
                bytes.len() - HEADER_LEN
            )));
        }
        let mut digest = Vec::with_capacity(21 + payload_len);
        digest.extend_from_slice(&bytes[..21]);
        digest.extend_from_slice(&bytes[HEADER_LEN..]);
        if fnv1a(&digest) != expected_sum {
            return Err(NetError::Malformed("checksum mismatch".into()));
        }
        Ok(Self {
            version,
            kind,
            sender,
            sequence,
            frame,
            payload: bytes[HEADER_LEN..].to_vec(),
        })
    }
}

fn read_u32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn read_u64(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes([
        bytes[at],
        bytes[at + 1],
        bytes[at + 2],
        bytes[at + 3],
        bytes[at + 4],
        bytes[at + 5],
        bytes[at + 6],
        bytes[at + 7],
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3_core::{Command, CommandKind, EntityId, Frame, SimFixed};

    fn sample_commands() -> Vec<Command> {
        vec![
            Command::new(Frame::new(3), 1, 7, CommandKind::Noop),
            Command::new(
                Frame::new(3),
                2,
                8,
                CommandKind::Spawn {
                    x: SimFixed::from_raw(65536),
                    y: SimFixed::from_raw(-131072),
                    hp: 100,
                    speed: SimFixed::from_raw(196608),
                    attack_damage: 10,
                    attack_range: SimFixed::from_raw(655360),
                    unit_def: 0,
                    facing: 0,
                },
            ),
            Command::new(
                Frame::new(4),
                1,
                9,
                CommandKind::Move {
                    entity: EntityId::NONE,
                    x: SimFixed::from_raw(1),
                    y: SimFixed::from_raw(2),
                    group: 3,
                    append: true,
                },
            ),
            Command::new(
                Frame::new(4),
                2,
                10,
                CommandKind::Stop {
                    entity: entity_from_raw(42),
                },
            ),
            Command::new(
                Frame::new(5),
                1,
                11,
                CommandKind::Attack {
                    attacker: entity_from_raw(1),
                    target: entity_from_raw(2),
                },
            ),
            Command::new(
                Frame::new(5),
                2,
                12,
                CommandKind::SetObstacle {
                    id: 9,
                    x: -1,
                    y: 2,
                    w: 3,
                    h: 4,
                },
            ),
            Command::new(Frame::new(6), 1, 13, CommandKind::RemoveObstacle { id: 9 }),
        ]
    }

    #[test]
    fn packet_roundtrip_for_every_kind() {
        let kinds = [
            PacketKind::Hello,
            PacketKind::Welcome,
            PacketKind::Input,
            PacketKind::Frame,
            PacketKind::Ack,
            PacketKind::Checksum,
            PacketKind::ResyncRequest,
            PacketKind::ResyncReplay,
            PacketKind::Reject,
            PacketKind::Ready,
        ];
        for kind in kinds {
            let packet = Packet::new(kind, 3, 0x0102_0304, 77, vec![1, 2, 3, 250]);
            let bytes = packet.encode().unwrap();
            assert_eq!(Packet::decode(&bytes).unwrap(), packet, "kind={kind:?}");
        }
    }

    #[test]
    fn header_is_little_endian_and_magic_is_private() {
        let bytes = Packet::new(
            PacketKind::Ack,
            1,
            0x0403_0201,
            0x0807_0605_0403_0201,
            vec![],
        )
        .encode()
        .unwrap();
        assert_eq!(&bytes[..4], &MAGIC);
        assert_eq!(bytes[4], PROTOCOL_VERSION);
        assert_eq!(bytes[5], PacketKind::Ack.tag());
        assert_eq!(&bytes[7..11], &[1, 2, 3, 4]);
        assert_eq!(&bytes[11..19], &[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(bytes.len(), HEADER_LEN);
    }

    #[test]
    fn malformed_packets_are_rejected() {
        let good = Packet::new(PacketKind::Ack, 1, 1, 1, vec![9])
            .encode()
            .unwrap();
        assert!(matches!(
            Packet::decode(&good[..HEADER_LEN - 1]),
            Err(NetError::Malformed(_))
        ));

        let mut bad_magic = good.clone();
        bad_magic[0] ^= 0xff;
        assert!(matches!(
            Packet::decode(&bad_magic),
            Err(NetError::Malformed(_))
        ));

        let mut bad_version = good.clone();
        bad_version[4] = PROTOCOL_VERSION + 1;
        assert!(matches!(
            Packet::decode(&bad_version),
            Err(NetError::VersionMismatch { .. })
        ));

        let mut bad_sum = good.clone();
        bad_sum[HEADER_LEN] ^= 0xff;
        assert!(matches!(
            Packet::decode(&bad_sum),
            Err(NetError::Malformed(_))
        ));

        let mut bad_len = good.clone();
        bad_len.push(0);
        assert!(matches!(
            Packet::decode(&bad_len),
            Err(NetError::Malformed(_))
        ));
    }

    #[test]
    fn commands_roundtrip_covers_every_kind() {
        let commands = sample_commands();
        let bytes = encode_commands(&commands, &[]).unwrap();
        let (decoded, gameplay) = decode_commands(&bytes).unwrap();
        assert!(gameplay.is_empty());
        assert_eq!(decoded.len(), commands.len());
        for (a, b) in decoded.iter().zip(commands.iter()) {
            assert_eq!(a.execute_frame, b.execute_frame);
            assert_eq!(a.player_id, b.player_id);
            assert_eq!(a.sequence, b.sequence);
            assert_eq!(a.kind, b.kind);
        }
    }

    #[test]
    fn truncated_command_payload_is_rejected() {
        let bytes = encode_commands(&sample_commands(), &[]).unwrap();
        assert!(matches!(
            decode_commands(&bytes[..bytes.len() - 1]),
            Err(NetError::Malformed(_))
        ));
    }

    #[test]
    fn resync_replay_roundtrip() {
        let frames = vec![
            FrameCommands {
                frame: 2,
                commands: sample_commands()[..2].to_vec(),
                gameplay: vec![],
            },
            FrameCommands {
                frame: 3,
                commands: vec![],
                gameplay: vec![],
            },
        ];
        let bytes = payload_resync_replay(&frames).unwrap();
        assert_eq!(parse_resync_replay(&bytes).unwrap(), frames);
    }

    #[test]
    fn scalar_payloads_roundtrip() {
        let (p, f) = parse_welcome(&payload_welcome(2, 99)).unwrap();
        assert_eq!((p, f), (2, 99));
        assert_eq!(parse_ack(&payload_ack(12345)).unwrap(), 12345);
        assert_eq!(
            parse_checksum(&payload_checksum(0xdead_beef)).unwrap(),
            0xdead_beef
        );
        assert_eq!(
            parse_resync_request(&payload_resync_request(1, 42)).unwrap(),
            (1, 42)
        );
        assert_eq!(
            parse_reject(&payload_reject("version mismatch")).unwrap(),
            "version mismatch"
        );
    }

    #[test]
    fn frame_header_unchanged_for_protobuf_payload() {
        let payload = encode_commands(&sample_commands(), &[]).unwrap();
        let bytes = Packet::new(PacketKind::Frame, 0, 7, 4, payload.clone())
            .encode()
            .unwrap();
        assert_eq!(&bytes[..4], &MAGIC);
        assert_eq!(
            bytes[4], PROTOCOL_VERSION,
            "reason=protocol_version_bumped_for_breaking_payload_change expected=35"
        );
        assert_eq!(PROTOCOL_VERSION, 35);
        assert_eq!(&bytes[7..11], &7u32.to_le_bytes());
        assert_eq!(&bytes[11..19], &4u64.to_le_bytes());
        assert_eq!(&bytes[19..21], &(payload.len() as u16).to_le_bytes());
        assert_eq!(&bytes[HEADER_LEN..], &payload[..]);
    }

    #[test]
    fn version_two_packet_is_rejected_before_payload_decode() {
        use w3_core::{GameplayCommand, GameplayCommandKind};

        // 构造一个携带玩法命令字段的当前版本载荷，再把包头版本字节伪装成旧 v2。
        let gameplay = GameplayCommand::new(
            Frame::new(3),
            1,
            1,
            GameplayCommandKind::Cast {
                caster: entity_from_raw(1),
                ability: 7,
                target: entity_from_raw(2),
            },
        );
        let payload = encode_commands(&sample_commands(), &[gameplay]).unwrap();
        let mut bytes = Packet::new(PacketKind::Frame, 0, 7, 4, payload)
            .encode()
            .unwrap();
        bytes[4] = 2;

        // 版本不匹配在解码 payload 之前明确拒绝；玩法命令字段绝不会被
        // 静默当作 v2 的 unknown field 丢弃后继续进入权威命令流。
        match Packet::decode(&bytes) {
            Err(NetError::VersionMismatch { expected, found }) => {
                assert_eq!(expected, PROTOCOL_VERSION);
                assert_eq!(found, 2);
            }
            other => panic!("version=2 must be rejected decisively: {other:?}"),
        }
    }

    #[test]
    fn version_four_packet_carrying_new_variant_is_rejected_before_payload_decode() {
        use w3_core::{GameplayCommand, GameplayCommandKind, TownHallTier};

        // PROTOCOL_VERSION 由 4 bump 到 5（新增 UpgradeTownHall）。
        // 构造一个携带新增玩法命令字段的 v5 载荷，再把包头版本字节伪装成旧 v4。
        let gameplay = GameplayCommand::new(
            Frame::new(3),
            1,
            1,
            GameplayCommandKind::UpgradeTownHall {
                town_hall: entity_from_raw(1),
                town_hall_def: 7,
                target_tier: TownHallTier::T2,
                cancel: false,
            },
        );
        let payload = encode_commands(&sample_commands(), &[gameplay]).unwrap();
        let mut bytes = Packet::new(PacketKind::Frame, 0, 7, 4, payload)
            .encode()
            .unwrap();
        bytes[4] = 4;

        // v4 端会把 tag 35 的新玩法命令字段当 unknown field 静默丢弃，
        // 两端命令流不等 -> desync 不可见。因此必须在解码 payload 之前
        // 按 VersionMismatch 明确拒绝，绝不按新 schema 解码旧版本包。
        match Packet::decode(&bytes) {
            Err(NetError::VersionMismatch { expected, found }) => {
                assert_eq!(expected, PROTOCOL_VERSION);
                assert_eq!(found, 4);
            }
            other => panic!("version=4 must be rejected decisively: {other:?}"),
        }
    }

    #[test]
    fn version_five_packet_carrying_new_variant_is_rejected_before_payload_decode() {
        use w3_core::{GameplayCommand, GameplayCommandKind, NEUTRAL_OWNER};

        // PROTOCOL_VERSION 由 5 bump 到 6（新增系统级 SeedCreepCamp）。
        // 构造一个携带 tag 36 新玩法命令字段的 v6 载荷，再把包头版本字节
        // 伪装成旧 v5；player_id 为 NEUTRAL_OWNER，与内核同源校验一致。
        let gameplay = GameplayCommand::new(
            Frame::new(3),
            NEUTRAL_OWNER,
            1,
            GameplayCommandKind::SeedCreepCamp {
                camp: 5,
                script: 41,
            },
        );
        let payload = encode_commands(&sample_commands(), &[gameplay]).unwrap();
        let mut bytes = Packet::new(PacketKind::Frame, 0, 7, 4, payload)
            .encode()
            .unwrap();
        bytes[4] = 5;

        // v5 端会把 tag 36 的新玩法命令字段当 unknown field 静默丢弃，
        // 两端命令流不等 -> desync 不可见。因此必须在解码 payload 之前
        // 按 VersionMismatch 明确拒绝，玩法命令字段绝不被静默当作 unknown。
        match Packet::decode(&bytes) {
            Err(NetError::VersionMismatch { expected, found }) => {
                assert_eq!(expected, PROTOCOL_VERSION);
                assert_eq!(found, 5);
            }
            other => panic!("version=5 must be rejected decisively: {other:?}"),
        }
    }

    #[test]
    fn version_six_packet_carrying_new_variant_is_rejected_before_payload_decode() {
        use w3_core::{GameplayCommand, GameplayCommandKind};

        // PROTOCOL_VERSION 由 6 bump 到 7（新增 9 个 P8.5d 玩法命令变体）。
        // 构造一个携带 tag 37 新玩法命令字段的 v7 载荷，再把包头版本字节
        // 伪装成旧 v6；两个 EntityId 均为合法非零值，与内核同源校验一致。
        let gameplay = GameplayCommand::new(
            Frame::new(3),
            1,
            1,
            GameplayCommandKind::PickupGroundItem {
                hero: entity_from_raw(20),
                ground_item: entity_from_raw(21),
            },
        );
        let payload = encode_commands(&sample_commands(), &[gameplay]).unwrap();
        let mut bytes = Packet::new(PacketKind::Frame, 0, 7, 4, payload)
            .encode()
            .unwrap();
        bytes[4] = 6;

        // v6 端会把 tag 37–45 的新玩法命令字段当 unknown field 静默丢弃，
        // 两端命令流不等 -> desync 不可见。因此必须在解码 payload 之前
        // 按 VersionMismatch 明确拒绝，玩法命令字段绝不被静默当作 unknown。
        match Packet::decode(&bytes) {
            Err(NetError::VersionMismatch { expected, found }) => {
                assert_eq!(expected, PROTOCOL_VERSION);
                assert_eq!(found, 6);
            }
            other => panic!("version=6 must be rejected decisively: {other:?}"),
        }
    }

    #[test]
    fn version_seven_packet_carrying_new_variant_is_rejected_before_payload_decode() {
        use w3_core::{GameplayCommand, GameplayCommandKind, RegenCondition};

        // PROTOCOL_VERSION 由 7 bump 到 8（新增 13 个 P9 族特色机制变体）。
        // 构造一个携带 tag 58 新玩法命令字段的 v8 载荷，再把包头版本字节
        // 伪装成旧 v7；v7 端会把 tag 46–58 的字段当 unknown field 静默
        // 丢弃，两端命令流不等 -> desync 不可见。因此必须在解码 payload
        // 之前按 VersionMismatch 明确拒绝，不提供跨版本迁移、不静默兼容。
        let gameplay = GameplayCommand::new(
            Frame::new(3),
            1,
            1,
            GameplayCommandKind::SetRegenCondition {
                unit: entity_from_raw(1),
                condition: RegenCondition::Blight,
            },
        );
        let payload = encode_commands(&sample_commands(), &[gameplay]).unwrap();
        let mut bytes = Packet::new(PacketKind::Frame, 0, 7, 4, payload)
            .encode()
            .unwrap();
        bytes[4] = 7;

        match Packet::decode(&bytes) {
            Err(NetError::VersionMismatch { expected, found }) => {
                assert_eq!(expected, PROTOCOL_VERSION);
                assert_eq!(found, 7);
            }
            other => panic!("version=7 must be rejected decisively: {other:?}"),
        }
    }

    #[test]
    fn version_eight_packet_carrying_new_variant_is_rejected_before_payload_decode() {
        use w3_core::{GameplayCommand, GameplayCommandKind};

        // PROTOCOL_VERSION 由 8 bump 到 9（新增 5 个 P11 技能系统施法命令变体）。
        // 构造一个携带 tag 63 新玩法命令字段的 v9 载荷，再把包头版本字节
        // 伪装成旧 v8；v8 端会把 tag 59–63 的字段当 unknown field 静默
        // 丢弃，两端命令流不等 -> desync 不可见。因此必须在解码 payload
        // 之前按 VersionMismatch 明确拒绝，不提供跨版本迁移、不静默兼容。
        let gameplay = GameplayCommand::new(
            Frame::new(3),
            1,
            1,
            GameplayCommandKind::LevelUpHero {
                hero: entity_from_raw(1),
            },
        );
        let payload = encode_commands(&sample_commands(), &[gameplay]).unwrap();
        let mut bytes = Packet::new(PacketKind::Frame, 0, 7, 4, payload)
            .encode()
            .unwrap();
        bytes[4] = 8;

        match Packet::decode(&bytes) {
            Err(NetError::VersionMismatch { expected, found }) => {
                assert_eq!(expected, PROTOCOL_VERSION);
                assert_eq!(found, 8);
            }
            other => panic!("version=8 must be rejected decisively: {other:?}"),
        }
    }

    #[test]
    fn version_nine_packet_carrying_p18_variant_is_rejected_before_payload_decode() {
        use w3_core::{EntityId, GameplayCommand, GameplayCommandKind};

        // PROTOCOL_VERSION 由 9 bump 到 10（P18 新增酒馆买活 BuybackHero，
        // tag 64）。构造一个携带 tag 64 新玩法命令字段的当前版本载荷，再把
        // 包头版本字节伪装成旧 v9；v9 端会把 tag 64 字段当 unknown field
        // 静默丢弃，两端命令流不等 -> desync 不可见。因此必须在解码
        // payload 之前按 VersionMismatch 明确拒绝，不提供跨版本迁移、
        // 不静默兼容，玩法命令字段绝不被静默当作 unknown field。
        let gameplay = GameplayCommand::new(
            Frame::new(3),
            1,
            1,
            GameplayCommandKind::BuybackHero {
                hero: EntityId::new(20).unwrap(),
                tavern: EntityId::new(21).unwrap(),
            },
        );
        let payload = encode_commands(&sample_commands(), &[gameplay]).unwrap();
        let mut bytes = Packet::new(PacketKind::Frame, 0, 7, 4, payload)
            .encode()
            .unwrap();
        bytes[4] = 9;

        match Packet::decode(&bytes) {
            Err(NetError::VersionMismatch { expected, found }) => {
                assert_eq!(expected, PROTOCOL_VERSION);
                assert_eq!(expected, 35);
                assert_eq!(found, 9);
            }
            other => panic!("version=9 must be rejected decisively: {other:?}"),
        }
    }

    #[test]
    fn version_ten_packet_is_rejected_before_payload_decode() {
        use w3_core::{GameplayCommand, GameplayCommandKind};

        // PROTOCOL_VERSION 由 10 bump 到 11（仅因 SIM_VERSION 10→11 同步
        // bump；玩法 oneof 无新增 tag，技能命令 tag 4 / 59–64 已齐备，
        // 新增权威运行态为模拟内部结算状态由已有命令驱动、不进线格式）。
        // 构造一个携带技能命令字段的当前版本载荷，再把包头版本字节伪装成
        // 旧 v10；v10 端与 v11 端的权威运行态、逐帧哈希都不相等，若放行
        // 则 desync 不可见。因此必须在解码 payload 之前按 VersionMismatch
        // 明确拒绝，不提供跨版本迁移、不静默兼容，玩法命令字段绝不被
        // 静默当作 unknown field（ADR 0005 §3）。
        let gameplay = GameplayCommand::new(
            Frame::new(3),
            1,
            1,
            GameplayCommandKind::LearnAbility {
                hero: EntityId::new(20).unwrap(),
                ability: 62,
            },
        );
        let payload = encode_commands(&sample_commands(), &[gameplay]).unwrap();
        let mut bytes = Packet::new(PacketKind::Frame, 0, 7, 4, payload)
            .encode()
            .unwrap();
        bytes[4] = 10;

        match Packet::decode(&bytes) {
            Err(NetError::VersionMismatch { expected, found }) => {
                assert_eq!(expected, PROTOCOL_VERSION);
                assert_eq!(expected, 35);
                assert_eq!(found, 10);
            }
            other => panic!("version=10 must be rejected decisively: {other:?}"),
        }
    }

    /// P25：v17 端会把 `Welcome` 的 tag 7 Melee 描述与 `Ready` 包种类
    /// 当 unknown field / unknown kind 静默丢弃，两端身份与帧 0 契约不等
    /// -> desync 不可见。因此必须在解码 payload 之前按 VersionMismatch
    /// 明确拒绝 v17，不提供跨版本迁移、不静默兼容（ADR 0005 §3）。
    #[test]
    fn version_seventeen_welcome_carrying_melee_descriptor_is_rejected() {
        let config = crate::melee::MeleeConfig::new(2).unwrap();
        let payload = crate::melee::payload_welcome_melee(1, 0, &config).unwrap();
        let mut bytes = Packet::new(PacketKind::Welcome, 0, 0, 0, payload)
            .encode()
            .unwrap();
        bytes[4] = 17;
        match Packet::decode(&bytes) {
            Err(NetError::VersionMismatch { expected, found }) => {
                assert_eq!(expected, PROTOCOL_VERSION);
                assert_eq!(expected, 35);
                assert_eq!(found, 17);
            }
            other => panic!("version=17 carrying melee descriptor must be rejected: {other:?}"),
        }
    }

    /// P26：v18 端与 v19 端的静态摆放派生语义不同，放行会让两端以不同
    /// 权威状态逐帧分叉；携带 Melee 控制字段的旧 v18 包 MUST 在解码
    /// payload 之前按 `VersionMismatch` 明确拒绝，不提供迁移垫片。
    #[test]
    fn version_eighteen_ready_carrying_melee_control_is_rejected() {
        let config = crate::melee::MeleeConfig::new(2).unwrap();
        let mut spawn = sample_commands()[1].clone();
        spawn.execute_frame = Frame::new(0);
        let opening = crate::melee::MeleeOpening::new(
            0xaa,
            0xbb,
            7,
            config,
            crate::melee::canonical_opening_batch(&[spawn], &[]).unwrap(),
        )
        .unwrap();
        let claim = crate::melee::ReadyClaim::new(1, opening).unwrap();
        let payload = crate::melee::payload_ready(&claim).unwrap();
        let mut bytes = Packet::new(PacketKind::Ready, 0, 0, 0, payload)
            .encode()
            .unwrap();
        bytes[4] = 18;
        match Packet::decode(&bytes) {
            Err(NetError::VersionMismatch { expected, found }) => {
                assert_eq!(expected, PROTOCOL_VERSION);
                assert_eq!(expected, 35);
                assert_eq!(found, 18);
            }
            other => panic!("version=18 carrying melee control must be rejected: {other:?}"),
        }
    }

    /// P26：旧 v18 输入包即便携带本版既有玩法命令字段，也必须在解码
    /// payload 之前拒绝；派生语义不同的两端不得静默混跑。
    #[test]
    fn version_eighteen_input_carrying_gameplay_is_rejected_before_decode() {
        use w3_core::{GameplayCommand, GameplayCommandKind};

        let gameplay = GameplayCommand::new(
            Frame::new(3),
            1,
            1,
            GameplayCommandKind::LearnAbility {
                hero: EntityId::new(20).unwrap(),
                ability: 62,
            },
        );
        let payload = encode_commands(&sample_commands(), &[gameplay]).unwrap();
        let mut bytes = Packet::new(PacketKind::Input, 1, 7, 3, payload)
            .encode()
            .unwrap();
        bytes[4] = 18;
        match Packet::decode(&bytes) {
            Err(NetError::VersionMismatch { expected, found }) => {
                assert_eq!(expected, PROTOCOL_VERSION);
                assert_eq!(found, 18);
            }
            other => panic!("version=18 carrying gameplay must be rejected: {other:?}"),
        }
    }

    /// P19：v11 端会把 `Command.oneof` tag 17/18/19 的三新命令字段当
    /// unknown field 静默丢弃，两端命令流不等 -> desync 不可见。因此携带
    /// 新命令字段的旧 v11 包 MUST 在解码 payload 之前按 VersionMismatch
    /// 明确拒绝，不提供跨版本迁移、不静默兼容（ADR 0005 §3）。
    #[test]
    fn version_eleven_packet_carrying_p19_variant_is_rejected_before_payload_decode() {
        use w3_core::{Command, CommandKind, SimFixed};

        let command = Command::new(
            Frame::new(3),
            1,
            1,
            CommandKind::Patrol {
                entity: entity_from_raw(20),
                x: SimFixed::from_raw(65536),
                y: SimFixed::from_raw(-131072),
                group: 0,
                append: false,
            },
        );
        let payload = encode_commands(std::slice::from_ref(&command), &[]).unwrap();
        let mut bytes = Packet::new(PacketKind::Frame, 0, 7, 4, payload)
            .encode()
            .unwrap();
        bytes[4] = 11; // 伪装成旧 v11

        match Packet::decode(&bytes) {
            Err(NetError::VersionMismatch { expected, found }) => {
                assert_eq!(expected, PROTOCOL_VERSION);
                assert_eq!(expected, 35);
                assert_eq!(found, 11);
            }
            other => panic!("version=11 carrying P19 variant must be rejected: {other:?}"),
        }
    }

    /// PROTOCOL_VERSION 31（AI 建造放置命令面）：v30 端会把 tag 65 的
    /// `GameplayBuild` 当 unknown field 静默丢弃，两端命令流不等 ->
    /// desync 不可见。因此携带新变体的旧 v30 包 MUST 在解码 payload
    /// 之前按 `VersionMismatch` 明确拒绝，不提供跨版本迁移、不静默兼容。
    /// 形态①反例元断言：同一载荷只改回当前版本字节必须成功解码为
    /// `Build`，证明拒绝仅来自版本不匹配而非载荷畸形；若把版本校验
    /// 放宽成「静默接纳旧版」，缺陷态必判红（CODEBUDDY.md §5）。
    #[test]
    fn version_thirty_build_variant_is_rejected_before_payload_decode() {
        use w3_core::{GameplayCommand, GameplayCommandKind};

        let build = GameplayCommand::new(
            Frame::new(3),
            1,
            1,
            GameplayCommandKind::Build {
                worker: entity_from_raw(20),
                unit_def: 43,
                cell_x: -7,
                cell_y: 9,
            },
        );
        let payload = encode_commands(&sample_commands(), &[build]).unwrap();
        let mut bytes = Packet::new(PacketKind::Frame, 0, 7, 4, payload)
            .encode()
            .unwrap();
        // 当前版本的同一载荷必须正确解码并还原 Build 四字段。
        let current = Packet::decode(&bytes).unwrap();
        assert_eq!(current.version, PROTOCOL_VERSION);
        let (_, gameplay) = decode_commands(&current.payload).unwrap();
        assert_eq!(gameplay.len(), 1);
        assert_eq!(gameplay[0].kind, build.kind);

        // 缺陷态：把包头版本字节伪装成旧 v30，新 tag 65 绝不被静默接纳。
        bytes[4] = 30;
        match Packet::decode(&bytes) {
            Err(NetError::VersionMismatch { expected, found }) => {
                assert_eq!(expected, PROTOCOL_VERSION);
                assert_eq!(expected, 35);
                assert_eq!(found, 30);
            }
            other => panic!("version=30 carrying build must be rejected decisively: {other:?}"),
        }
    }

    /// PROTOCOL_VERSION 35（采集往返权威态 `LumberWorker` / `LumberPhase`）：
    /// v34 端与 v35 端的权威状态布局 / 逐帧哈希都不相等，放行会让两端
    /// 以不同权威状态分叉。因此携带现有命令面 `HarvestLumber` 的旧 v34
    /// Input 包 MUST 在解码 payload 之前按 `VersionMismatch` 明确拒绝，
    /// 不提供跨版本迁移、不静默兼容、玩法命令字段绝不被静默当作
    /// unknown field。形态①反例元断言：同一载荷只改回当前版本字节必须
    /// 成功解码为 `HarvestLumber`，证明拒绝仅来自版本不匹配而非载荷
    /// 畸形；若把版本校验放宽成「静默接纳旧版」，缺陷态必判红。
    #[test]
    fn version_thirty_four_harvest_lumber_is_rejected_before_payload_decode() {
        use w3_core::{GameplayCommand, GameplayCommandKind};

        let harvest = GameplayCommand::new(
            Frame::new(3),
            1,
            1,
            GameplayCommandKind::HarvestLumber {
                worker: entity_from_raw(20),
                tree: entity_from_raw(21),
            },
        );
        let payload = encode_commands(&sample_commands(), &[harvest]).unwrap();
        let mut bytes = Packet::new(PacketKind::Input, 0, 7, 4, payload)
            .encode()
            .unwrap();
        // 当前版本的同一载荷必须正确解码并还原 worker / tree 两字段。
        let current = Packet::decode(&bytes).unwrap();
        assert_eq!(current.version, PROTOCOL_VERSION);
        let (_, gameplay) = decode_commands(&current.payload).unwrap();
        assert_eq!(gameplay.len(), 1);
        assert_eq!(gameplay[0].kind, harvest.kind);

        // 缺陷态：把包头版本字节伪装成旧 v34，现有命令面绝不被静默接纳。
        bytes[4] = 34;
        match Packet::decode(&bytes) {
            Err(NetError::VersionMismatch { expected, found }) => {
                assert_eq!(expected, PROTOCOL_VERSION);
                assert_eq!(expected, 35);
                assert_eq!(found, 34);
            }
            other => panic!("version=34 carrying harvest must be rejected decisively: {other:?}"),
        }
    }
}
