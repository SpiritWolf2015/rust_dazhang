//! P25 / v18 Melee 启动控制与运行期输入校验的共享协议面。
//!
//! 本模块只描述 `W3N1` 包内 canonical protobuf 控制载荷和确定性校验规则：
//! 不持有 `RtsMatch`、不推进模拟、不读墙钟。`Welcome` 的冻结角色与端点
//! 授席由 `w3-relay` 按有效 Hello 首次到达顺序完成；客户端只接受配置
//! Relay 的合法 v18 Melee Welcome 绑定本席，CLI 标签不参与身份。
//!
//! 一致性摘要用定宽小端字段 + canonical 帧 0 批字节喂给 FNV-1a 64，
//! 只作同源一致性检查，**不是签名、不是对端认证**（ADR 0005 §3）。

use prost::Message;
use w3_core::{Command, CommandKind, Frame, GameplayCommand, GameplayCommandKind, NEUTRAL_OWNER};

use crate::error::NetError;
use crate::frame::{TYPE_TAG_GAMEPLAY, TYPE_TAG_SIMULATION, stabilize, stabilize_gameplay};
use crate::packet::{HEADER_LEN, encode_commands};
use crate::payload::pb;

/// 固定模式码：显式 Melee（普通 Relay 不编码该描述）。
pub const MELEE_MODE: u32 = 1;
/// 席位角色稳定码：真人。
pub const ROLE_HUMAN: u32 = 1;
/// 席位角色稳定码：AI。
pub const ROLE_AI: u32 = 2;
/// 本项目席位编号取舍：真人首席。
pub const SEAT_ONE: u8 = 1;
/// 本项目席位编号取舍：对手席（真人或 AI）。
pub const SEAT_TWO: u8 = 2;
/// 实际 UDP 单包字节预算（含 25B 帧头）；不分片、不追加分片协议。
pub const MAX_UDP_PACKET_BYTES: usize = 1200;
/// 帧 0 批编码后的最大 payload 字节数。
pub const MAX_OPENING_PAYLOAD: usize = MAX_UDP_PACKET_BYTES - HEADER_LEN;
/// 独立启动期限（认证时钟 tick）；只给出失败上界，不补帧、不空补。
pub const DEFAULT_STARTUP_DEADLINE_TICKS: u64 = 90;
/// 运行期按目标帧暂存的有界窗口帧数（至少当前与下一帧）。
pub const RUNTIME_FRAME_WINDOW: u64 = 2;
/// 稳定命令键： `(execute_frame, player_id, sequence, type_tag)`。
pub type CommandKey = (u64, u8, u32, u8);

/// 冻结席位角色。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeatRole {
    Human,
    Ai,
}

impl SeatRole {
    pub fn code(self) -> u32 {
        match self {
            Self::Human => ROLE_HUMAN,
            Self::Ai => ROLE_AI,
        }
    }

    pub fn from_code(code: u32) -> Result<Self, NetError> {
        match code {
            ROLE_HUMAN => Ok(Self::Human),
            ROLE_AI => Ok(Self::Ai),
            _ => Err(NetError::Malformed(format!(
                "unknown seat role: code={code}"
            ))),
        }
    }
}

/// 冻结模式与角色表；共享角色不含端点、CLI 标签或镜头。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeleeConfig {
    pub mode: u32,
    pub human_count: u8,
    /// 有序席位表（升序，1 起）。
    pub seats: Vec<u8>,
    /// 与 `seats` 一一对应的角色码序列。
    pub roles: Vec<SeatRole>,
}

impl MeleeConfig {
    /// 真人数只能是 1（1=真人, 2=AI）或 2（1=真人, 2=真人）。
    pub fn new(human_count: u8) -> Result<Self, NetError> {
        let roles = match human_count {
            1 => vec![SeatRole::Human, SeatRole::Ai],
            2 => vec![SeatRole::Human, SeatRole::Human],
            _ => {
                return Err(NetError::Session(format!(
                    "invalid melee player count: count={human_count} allowed=1,2"
                )));
            }
        };
        Ok(Self {
            mode: MELEE_MODE,
            human_count,
            seats: vec![SEAT_ONE, SEAT_TWO],
            roles,
        })
    }

    pub fn role_for(&self, seat: u8) -> Option<SeatRole> {
        self.seats
            .iter()
            .position(|&candidate| candidate == seat)
            .and_then(|index| self.roles.get(index).copied())
    }

    pub fn is_human(&self, seat: u8) -> bool {
        self.role_for(seat) == Some(SeatRole::Human)
    }

    /// 唯一 AI 目标：仅真人对 AI 时为席 2。
    pub fn ai_target(&self) -> Option<u8> {
        (self.human_count == 1).then_some(SEAT_TWO)
    }

    /// 校验描述符：模式、真人数、有序席位表与角色表必须逐项一致。
    pub fn validate(&self) -> Result<(), NetError> {
        if self.mode != MELEE_MODE {
            return Err(NetError::Session(format!(
                "melee mode mismatch: expected={MELEE_MODE} found={}",
                self.mode
            )));
        }
        let expected = Self::new(self.human_count)?;
        if self.seats != expected.seats || self.roles != expected.roles {
            return Err(NetError::Session(format!(
                "melee descriptor mismatch: seats={:?} roles={:?}",
                self.seats, self.roles
            )));
        }
        Ok(())
    }
}

/// FNV-1a 64 位一致性检查（与 `w3-core` 状态哈希同族，不用于认证）。
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// 校验编码后开局批能否装入同一个 `W3N1` 包并满足实际 UDP 字节预算。
pub fn check_single_packet_budget(payload_len: usize) -> Result<(), NetError> {
    if payload_len > MAX_OPENING_PAYLOAD
        || HEADER_LEN.saturating_add(payload_len) > MAX_UDP_PACKET_BYTES
    {
        return Err(NetError::Malformed(format!(
            "opening batch exceeds udp budget: payload={payload_len} max_payload={MAX_OPENING_PAYLOAD} header={HEADER_LEN} max_packet={MAX_UDP_PACKET_BYTES}"
        )));
    }
    Ok(())
}

/// 帧 0 命令批的 canonical 字节：两类命令各自稳定排序后编码。
pub fn canonical_opening_batch(
    commands: &[Command],
    gameplay: &[GameplayCommand],
) -> Result<Vec<u8>, NetError> {
    let mut ordinary = commands.to_vec();
    let mut play = gameplay.to_vec();
    stabilize(&mut ordinary);
    stabilize_gameplay(&mut play);
    let bytes = encode_commands(&ordinary, &play)?;
    check_single_packet_budget(bytes.len())?;
    Ok(bytes)
}

/// 冻结开局身份：摘要绑定定义 / 内容身份、seed、模式、有序席位表与规范帧 0 批。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeleeOpening {
    pub defs_hash: u64,
    pub content_hash: u64,
    pub seed: u64,
    pub config: MeleeConfig,
    /// 稳定排序后的 canonical 帧 0 命令批字节。
    pub batch: Vec<u8>,
}

impl MeleeOpening {
    pub fn new(
        defs_hash: u64,
        content_hash: u64,
        seed: u64,
        config: MeleeConfig,
        batch: Vec<u8>,
    ) -> Result<Self, NetError> {
        config.validate()?;
        check_single_packet_budget(batch.len())?;
        Ok(Self {
            defs_hash,
            content_hash,
            seed,
            config,
            batch,
        })
    }

    /// 定宽小端字段 + 有序席位 / 角色表 + 长度前缀批字节组成摘要输入。
    pub fn digest_input(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(64 + self.batch.len());
        bytes.extend_from_slice(&self.defs_hash.to_le_bytes());
        bytes.extend_from_slice(&self.content_hash.to_le_bytes());
        bytes.extend_from_slice(&self.seed.to_le_bytes());
        bytes.extend_from_slice(&self.config.mode.to_le_bytes());
        bytes.extend_from_slice(&u32::from(self.config.human_count).to_le_bytes());
        bytes.extend_from_slice(&(self.config.seats.len() as u64).to_le_bytes());
        for (&seat, &role) in self.config.seats.iter().zip(self.config.roles.iter()) {
            bytes.extend_from_slice(&u32::from(seat).to_le_bytes());
            bytes.extend_from_slice(&role.code().to_le_bytes());
        }
        bytes.extend_from_slice(&(self.batch.len() as u64).to_le_bytes());
        bytes.extend_from_slice(&self.batch);
        bytes
    }

    pub fn digest(&self) -> u64 {
        fnv1a64(&self.digest_input())
    }
}

/// 一份 Ready 确认：席位 + 冻结开局 + FNV-1a 一致性检查值。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadyClaim {
    pub player_id: u8,
    pub opening: MeleeOpening,
    pub digest: u64,
}

impl ReadyClaim {
    pub fn new(player_id: u8, opening: MeleeOpening) -> Result<Self, NetError> {
        if !opening.config.is_human(player_id) {
            return Err(NetError::Session(format!(
                "ready seat is not human: player_id={player_id}"
            )));
        }
        Ok(Self {
            player_id,
            digest: opening.digest(),
            opening,
        })
    }

    /// 摘要自洽校验；失败显式返回，不猜测、不回退。
    pub fn validate(&self) -> Result<(), NetError> {
        self.opening.config.validate()?;
        check_single_packet_budget(self.opening.batch.len())?;
        if !self.opening.config.is_human(self.player_id) {
            return Err(NetError::Session(format!(
                "ready seat is not human: player_id={}",
                self.player_id
            )));
        }
        let expected = self.opening.digest();
        if expected != self.digest {
            return Err(NetError::Session(format!(
                "ready digest mismatch: expected={expected:#x} found={:#x}",
                self.digest
            )));
        }
        Ok(())
    }
}

/// Melee Hello 载荷（普通 Hello 保持空载荷）。
pub fn payload_melee_hello(mode: u32) -> Vec<u8> {
    pb::MeleeHello { mode }.encode_to_vec()
}

pub fn parse_melee_hello(bytes: &[u8]) -> Result<u32, NetError> {
    let message = pb::MeleeHello::decode(bytes)
        .map_err(|error| NetError::Malformed(format!("melee hello decode failed: {error}")))?;
    Ok(message.mode)
}

/// 含冻结模式 / 角色的 v18 Melee Welcome 载荷。
pub fn payload_welcome_melee(
    player_id: u8,
    current_frame: u64,
    config: &MeleeConfig,
) -> Result<Vec<u8>, NetError> {
    config.validate()?;
    Ok(pb::Welcome {
        player_id: u32::from(player_id),
        current_frame,
        melee: Some(pb::MeleeDescriptor {
            mode: config.mode,
            player_count: u32::from(config.human_count),
            seats: config.seats.iter().map(|&seat| u32::from(seat)).collect(),
            roles: config.roles.iter().map(|role| role.code()).collect(),
        }),
    }
    .encode_to_vec())
}

/// 解析 Welcome 的 Melee 描述；普通 Welcome 返回 `None`。
pub fn parse_welcome_melee(bytes: &[u8]) -> Result<(u8, u64, Option<MeleeConfig>), NetError> {
    let message = pb::Welcome::decode(bytes)
        .map_err(|error| NetError::Malformed(format!("welcome decode failed: {error}")))?;
    let player_id = u8::try_from(message.player_id).map_err(|_| {
        NetError::Malformed(format!("player_id out of range: {}", message.player_id))
    })?;
    let config = match message.melee {
        None => None,
        Some(descriptor) => {
            let human_count = u8::try_from(descriptor.player_count).map_err(|_| {
                NetError::Malformed(format!(
                    "player_count out of range: {}",
                    descriptor.player_count
                ))
            })?;
            let mut seats = Vec::with_capacity(descriptor.seats.len());
            for seat in &descriptor.seats {
                seats.push(
                    u8::try_from(*seat)
                        .map_err(|_| NetError::Malformed(format!("seat out of range: {seat}")))?,
                );
            }
            let mut roles = Vec::with_capacity(descriptor.roles.len());
            for role in &descriptor.roles {
                roles.push(SeatRole::from_code(*role)?);
            }
            Some(MeleeConfig {
                mode: descriptor.mode,
                human_count,
                seats,
                roles,
            })
        }
    };
    Ok((player_id, message.current_frame, config))
}

/// Ready 载荷编码（含 digest）。
pub fn payload_ready(claim: &ReadyClaim) -> Result<Vec<u8>, NetError> {
    claim.validate()?;
    Ok(pb::MeleeReady {
        player_id: u32::from(claim.player_id),
        defs_hash: claim.opening.defs_hash,
        content_hash: claim.opening.content_hash,
        seed: claim.opening.seed,
        mode: claim.opening.config.mode,
        seats: claim
            .opening
            .config
            .seats
            .iter()
            .map(|&seat| u32::from(seat))
            .collect(),
        opening_batch: claim.opening.batch.clone(),
        digest: claim.digest,
        human_count: u32::from(claim.opening.config.human_count),
    }
    .encode_to_vec())
}

/// Ready 载荷解码；unknown fields 由 prost 丢弃，冲突摘要显式拒绝。
pub fn parse_ready(bytes: &[u8]) -> Result<ReadyClaim, NetError> {
    let message = pb::MeleeReady::decode(bytes)
        .map_err(|error| NetError::Malformed(format!("ready decode failed: {error}")))?;
    let player_id = u8::try_from(message.player_id).map_err(|_| {
        NetError::Malformed(format!("player_id out of range: {}", message.player_id))
    })?;
    let human_count = u8::try_from(message.human_count).map_err(|_| {
        NetError::Malformed(format!("human_count out of range: {}", message.human_count))
    })?;
    // 角色表由模式与真人数冻结派生，不接受 Ready 自带角色（无第二个身份源）。
    let config = MeleeConfig::new(human_count)
        .map_err(|error| NetError::Malformed(format!("ready seat table invalid: {error}")))?;
    let expected_seats = config
        .seats
        .iter()
        .map(|&seat| u32::from(seat))
        .collect::<Vec<u32>>();
    if message.mode != config.mode || message.seats != expected_seats {
        return Err(NetError::Session(format!(
            "ready seat table mismatch: mode={} seats={:?} human_count={human_count}",
            message.mode, message.seats
        )));
    }
    let opening = MeleeOpening::new(
        message.defs_hash,
        message.content_hash,
        message.seed,
        config,
        message.opening_batch,
    )?;
    let claim = ReadyClaim {
        player_id,
        digest: message.digest,
        opening,
    };
    claim.validate()?;
    Ok(claim)
}

/// 稳定命令键（普通固定类别 `type_tag = 0`）。
pub fn command_key(command: &Command) -> CommandKey {
    (
        command.execute_frame.value(),
        command.player_id,
        command.sequence,
        TYPE_TAG_SIMULATION,
    )
}

/// 稳定命令键（玩法固定类别 `type_tag = 1`）。
pub fn gameplay_key(command: &GameplayCommand) -> CommandKey {
    (
        command.execute_frame.value(),
        command.player_id,
        command.sequence,
        TYPE_TAG_GAMEPLAY,
    )
}

/// 一条独立命令的 canonical 内容字节，用于「同键不同内容拒绝」比较。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandEntry {
    Simulation(Command),
    Gameplay(GameplayCommand),
}

impl CommandEntry {
    pub fn key(&self) -> CommandKey {
        match self {
            Self::Simulation(command) => command_key(command),
            Self::Gameplay(command) => gameplay_key(command),
        }
    }

    pub fn canonical_bytes(&self) -> Result<Vec<u8>, NetError> {
        match self {
            Self::Simulation(command) => encode_commands(std::slice::from_ref(command), &[]),
            Self::Gameplay(command) => encode_commands(&[], std::slice::from_ref(command)),
        }
    }

    pub fn player_id(&self) -> u8 {
        match self {
            Self::Simulation(command) => command.player_id,
            Self::Gameplay(command) => command.player_id,
        }
    }

    pub fn execute_frame(&self) -> u64 {
        match self {
            Self::Simulation(command) => command.execute_frame.value(),
            Self::Gameplay(command) => command.execute_frame.value(),
        }
    }
}

/// 仅开局允许的系统 / 安装类玩法命令；常规运行期入口一律挡住。
pub fn is_startup_control(kind: &GameplayCommandKind) -> bool {
    matches!(
        kind,
        GameplayCommandKind::SetAi { .. }
            | GameplayCommandKind::SeedCreepCamp { .. }
            | GameplayCommandKind::RegisterBehavior { .. }
            | GameplayCommandKind::SpawnWave { .. }
    )
}

/// 帧 0 是否只含冻结摆放 / 开局安装与按角色允许的 `SetAi`。
pub fn validate_opening_batch(
    batch: &[u8],
    config: &MeleeConfig,
) -> Result<(Vec<Command>, Vec<GameplayCommand>), NetError> {
    config.validate()?;
    check_single_packet_budget(batch.len())?;
    let (commands, gameplay) = crate::packet::decode_commands(batch)?;
    if commands.is_empty() && gameplay.is_empty() {
        return Err(NetError::Session("empty opening batch rejected".into()));
    }
    for command in &commands {
        if command.execute_frame != Frame::new(0) {
            return Err(NetError::Session(format!(
                "opening command frame mismatch: frame={}",
                command.execute_frame.value()
            )));
        }
        let is_placement = matches!(
            command.kind,
            CommandKind::Spawn { .. }
                | CommandKind::SetObstacle { .. }
                | CommandKind::RemoveObstacle { .. }
        );
        if !is_placement {
            return Err(NetError::Session(format!(
                "opening command kind not placement: kind={:?}",
                command.kind
            )));
        }
        if config.role_for(command.player_id).is_none() && command.player_id != NEUTRAL_OWNER {
            return Err(NetError::Session(format!(
                "opening command seat invalid: player_id={}",
                command.player_id
            )));
        }
    }
    let mut ai_commands = 0usize;
    for command in &gameplay {
        if command.execute_frame != Frame::new(0) {
            return Err(NetError::Session(format!(
                "opening gameplay frame mismatch: frame={}",
                command.execute_frame.value()
            )));
        }
        if !is_startup_control(&command.kind) {
            return Err(NetError::Session(format!(
                "opening gameplay kind not installation: kind={:?}",
                command.kind
            )));
        }
        match command.kind {
            GameplayCommandKind::SetAi { enabled } => {
                ai_commands += 1;
                let expected = config.ai_target().ok_or_else(|| {
                    NetError::Session("set_ai is not allowed in melee 2-human mode".into())
                })?;
                if command.player_id != expected || !enabled || ai_commands > 1 {
                    return Err(NetError::Session(format!(
                        "set_ai target invalid: player_id={} enabled={enabled} count={ai_commands} expected={expected}",
                        command.player_id
                    )));
                }
            }
            GameplayCommandKind::SeedCreepCamp { .. }
            | GameplayCommandKind::RegisterBehavior { .. }
            | GameplayCommandKind::SpawnWave { .. } => {
                if config.role_for(command.player_id).is_none()
                    && command.player_id != NEUTRAL_OWNER
                {
                    return Err(NetError::Session(format!(
                        "opening installation seat invalid: player_id={}",
                        command.player_id
                    )));
                }
            }
            _ => unreachable!("startup control allow-list is exhaustive"),
        }
    }
    if let Some(target) = config.ai_target() {
        if ai_commands != 1 {
            return Err(NetError::Session(format!(
                "melee human-vs-ai requires exactly one set_ai: count={ai_commands} target={target}"
            )));
        }
    } else if ai_commands != 0 {
        return Err(NetError::Session(format!(
            "melee 2-human mode forbids set_ai: count={ai_commands}"
        )));
    }
    Ok((commands, gameplay))
}

/// 常规运行期整批校验：端点 / 包 / 命令席与目标帧一致，且无开局 / 系统控制。
pub fn validate_runtime_batch(
    packet_frame: u64,
    seat: u8,
    config: &MeleeConfig,
    commands: &[Command],
    gameplay: &[GameplayCommand],
) -> Result<Vec<CommandEntry>, NetError> {
    config.validate()?;
    if !config.is_human(seat) {
        return Err(NetError::Session(format!(
            "runtime sender is not a human seat: seat={seat}"
        )));
    }
    if packet_frame == 0 {
        return Err(NetError::Session(
            "frame zero is reserved for the sealed opening batch".into(),
        ));
    }
    let mut entries = Vec::with_capacity(commands.len() + gameplay.len());
    for command in commands {
        if command.player_id != seat || command.execute_frame.value() != packet_frame {
            return Err(NetError::Session(format!(
                "runtime command identity mismatch: seat={seat} packet_frame={packet_frame} player_id={} execute_frame={}",
                command.player_id,
                command.execute_frame.value()
            )));
        }
        entries.push(CommandEntry::Simulation(command.clone()));
    }
    for command in gameplay {
        if command.player_id != seat || command.execute_frame.value() != packet_frame {
            return Err(NetError::Session(format!(
                "runtime gameplay identity mismatch: seat={seat} packet_frame={packet_frame} player_id={} execute_frame={}",
                command.player_id,
                command.execute_frame.value()
            )));
        }
        if is_startup_control(&command.kind) {
            return Err(NetError::Session(format!(
                "runtime system control rejected: kind={:?}",
                command.kind
            )));
        }
        entries.push(CommandEntry::Gameplay(command.clone()));
    }
    Ok(entries)
}

/// 客户端侧的 Welcome 身份绑定：只认配置 Relay 的合法 v18 Melee Welcome。
#[derive(Clone, Debug)]
pub struct MeleeSeatBinding {
    relay: crate::transport::Endpoint,
    /// 非权威 CLI 标签，只作诊断，不参与席号 / 游标。
    pub label: u8,
    seat: Option<u8>,
    config: Option<MeleeConfig>,
}

impl MeleeSeatBinding {
    pub fn new(relay: crate::transport::Endpoint, label: u8) -> Self {
        Self {
            relay,
            label,
            seat: None,
            config: None,
        }
    }

    pub fn seat(&self) -> Option<u8> {
        self.seat
    }

    pub fn config(&self) -> Option<&MeleeConfig> {
        self.config.as_ref()
    }

    pub fn relay(&self) -> &crate::transport::Endpoint {
        &self.relay
    }

    /// 首个合法 Welcome 绑定本席；来源不符 / 模式 / 角色 / 席位冲突一律
    /// 不覆盖已接受身份（冲突 Welcome 明确拒绝）。
    pub fn accept_welcome(
        &mut self,
        from: &crate::transport::Endpoint,
        payload: &[u8],
    ) -> Result<(), NetError> {
        if from != &self.relay {
            return Err(NetError::Session(format!(
                "welcome from unconfigured relay: from={from:?} relay={:?}",
                self.relay
            )));
        }
        let (player_id, _, config) = parse_welcome_melee(payload)?;
        let config = config.ok_or_else(|| {
            NetError::Session("non-melee welcome rejected by melee client".into())
        })?;
        config.validate()?;
        if !config.is_human(player_id) {
            return Err(NetError::Session(format!(
                "welcome seat is not human: player_id={player_id}"
            )));
        }
        if let Some(seat) = self.seat {
            let bound = self.config.as_ref().expect("binding config must exist");
            if seat != player_id || bound != &config {
                return Err(NetError::Session(format!(
                    "conflicting welcome rejected: bound_seat={seat} incoming={player_id}"
                )));
            }
            return Ok(());
        }
        self.seat = Some(player_id);
        self.config = Some(config);
        Ok(())
    }

    /// 未认证首个 Welcome 前不应用 Frame，也不跳 0。
    pub fn ensure_authenticated(&self) -> Result<u8, NetError> {
        self.seat.ok_or_else(|| {
            NetError::Session("frame before authenticated welcome: action=reject_no_rebase".into())
        })
    }
}

#[cfg(test)]
#[path = "melee_tests.rs"]
mod tests;
