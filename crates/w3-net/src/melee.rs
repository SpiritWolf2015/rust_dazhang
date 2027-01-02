//! P25 / v18 引入、P26 / v19 收缩的 Melee 启动控制与运行期输入校验协议面。
//!
//! 本模块只描述 `W3N1` 包内 canonical protobuf 控制载荷和确定性校验规则：
//! 不持有 `RtsMatch`、不推进模拟、不读墙钟。`Welcome` 的冻结角色与端点
//! 授席由 `w3-relay` 按有效 Hello 首次到达顺序完成；客户端只接受配置
//! Relay 的合法 v19 Melee Welcome 绑定本席，CLI 标签不参与身份。
//! 帧 0 只接纳开局实体与可玩预放；静态摆放由各端从冻结身份本地派生，
//! 本模块不上行状态、不生成派生身份、不把摘要当签名或认证。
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
/// 观战者席位：房主裁判位不参战，不占权威席、不进 `seats` / `roles`。
pub const OBSERVER_SEAT: u8 = 0;
/// 观战者会话令牌值：只作 relay 会话元数据，不进 `W3N1` 线格式。
pub const OBSERVER_TOKEN: u64 = 0;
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
    /// 真人数只能是 0（裁判观战 + 双 AI）、1（1=真人, 2=AI）或
    /// 2（1=真人, 2=真人）；席位表恒为 `[1, 2]` 且按升序冻结。
    pub fn new(human_count: u8) -> Result<Self, NetError> {
        let roles = match human_count {
            0 => vec![SeatRole::Ai, SeatRole::Ai],
            1 => vec![SeatRole::Human, SeatRole::Ai],
            2 => vec![SeatRole::Human, SeatRole::Human],
            _ => {
                return Err(NetError::Session(format!(
                    "invalid melee player count: count={human_count} allowed=0,1,2"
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

    /// 唯一 AI 目标：仅真人对 AI 时为席 2；零真人双 AI / 双真人均返回 `None`。
    pub fn ai_target(&self) -> Option<u8> {
        (self.human_count == 1).then_some(SEAT_TWO)
    }

    /// 按 `seats` 稳定升序返回全部 AI 席位：零真人 `[1, 2]`、
    /// 真人对 AI `[2]`、双真人空表；不依赖 `HashMap` 迭代顺序。
    pub fn ai_targets(&self) -> Vec<u8> {
        self.seats
            .iter()
            .zip(self.roles.iter())
            .filter(|(_, role)| **role == SeatRole::Ai)
            .map(|(&seat, _)| seat)
            .collect()
    }

    /// 观战者（裁判位）判定：不占权威席、不进 `seats` / `roles`、
    /// 不提交对局输入，只作会话身份与开局批上行路径使用。
    pub fn is_observer(&self, player_id: u8) -> bool {
        player_id == OBSERVER_SEAT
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

/// 一份 Ready 确认：席位（真人席或观战席）+ 冻结开局 + FNV-1a 一致性检查值。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadyClaim {
    pub player_id: u8,
    pub opening: MeleeOpening,
    pub digest: u64,
}

impl ReadyClaim {
    /// 真人席就绪：仍要求 `is_human`，零真人形态不能经此路径放宽。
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

    /// 观战者开局批上行确认：只在零真人形态合法，席位固定为 `OBSERVER_SEAT`，
    /// 摘要仍绑定同一份冻结开局；观战者不占权威席、不被当作真人席绑定。
    pub fn observer_ready(opening: MeleeOpening) -> Result<Self, NetError> {
        if opening.config.human_count != 0 {
            return Err(NetError::Session(format!(
                "observer ready requires zero-human melee: human_count={}",
                opening.config.human_count
            )));
        }
        let claim = Self {
            player_id: OBSERVER_SEAT,
            digest: opening.digest(),
            opening,
        };
        claim.validate()?;
        Ok(claim)
    }

    /// 是否为观战者开局批确认（仅作会话身份判定，不授予权威席）。
    pub fn is_observer_claim(&self) -> bool {
        self.opening.config.is_observer(self.player_id)
    }

    /// 摘要自洽校验；真人席仍必须 `is_human`，观战席只在零真人形态合法。
    pub fn validate(&self) -> Result<(), NetError> {
        self.opening.config.validate()?;
        check_single_packet_budget(self.opening.batch.len())?;
        if self.opening.config.is_observer(self.player_id) {
            if self.opening.config.human_count != 0 {
                return Err(NetError::Session(format!(
                    "observer ready requires zero-human melee: human_count={}",
                    self.opening.config.human_count
                )));
            }
            if self.opening.config.seats.contains(&self.player_id) {
                return Err(NetError::Session(format!(
                    "observer seat must not occupy an authoritative slot: player_id={}",
                    self.player_id
                )));
            }
        } else if !self.opening.config.is_human(self.player_id) {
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

/// 含冻结模式 / 角色的 v19 Melee Welcome 载荷（线字段沿用 v18 只追加 tag 7）。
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

/// 系统 / 安装类玩法命令的固定类别；常规运行期入口一律挡住。
/// 帧 0 收缩后这些类别同样不在接纳范围内（见 `validate_opening_batch`）。
pub fn is_startup_control(kind: &GameplayCommandKind) -> bool {
    matches!(
        kind,
        GameplayCommandKind::SetAi { .. }
            | GameplayCommandKind::SeedCreepCamp { .. }
            | GameplayCommandKind::RegisterBehavior { .. }
            | GameplayCommandKind::SpawnWave { .. }
    )
}

/// 帧 0 收缩后的接纳范围：只含开局实体与可玩预放的 `Spawn`，以及按角色
/// 允许的 `SetAi`。静态摆放已由各端从冻结身份派生，MUST NOT 全量 `Spawn`
/// 上行或夹带安装 / 障碍命令；席位映射与中立归属沿用既有同源校验。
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
        if !matches!(command.kind, CommandKind::Spawn { .. }) {
            return Err(NetError::Session(format!(
                "opening command outside narrowed scope: kind={:?} action=reject",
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
    // AI 目标由冻结角色表稳定升序派生；零真人双 AI 需两条 `SetAi`，
    // 真人席一律不要求 Ready，观战者不是命令目标、不进命令流。
    let ai_targets = config.ai_targets();
    let mut ai_seen: Vec<u8> = Vec::new();
    let mut ai_commands = 0usize;
    for command in &gameplay {
        if command.execute_frame != Frame::new(0) {
            return Err(NetError::Session(format!(
                "opening gameplay frame mismatch: frame={}",
                command.execute_frame.value()
            )));
        }
        let GameplayCommandKind::SetAi { enabled } = command.kind else {
            return Err(NetError::Session(format!(
                "opening gameplay outside narrowed scope: kind={:?} action=reject",
                command.kind
            )));
        };
        ai_commands += 1;
        if ai_targets.is_empty() {
            return Err(NetError::Session(
                "set_ai is not allowed in melee 2-human mode".into(),
            ));
        }
        if !enabled
            || ai_commands > ai_targets.len()
            || !ai_targets.contains(&command.player_id)
            || ai_seen.contains(&command.player_id)
        {
            return Err(NetError::Session(format!(
                "set_ai target invalid: player_id={} enabled={enabled} count={ai_commands} targets={ai_targets:?}",
                command.player_id
            )));
        }
        ai_seen.push(command.player_id);
    }
    if let Some(target) = config.ai_target() {
        if ai_commands != 1 {
            return Err(NetError::Session(format!(
                "melee human-vs-ai requires exactly one set_ai: count={ai_commands} target={target}"
            )));
        }
    } else if ai_targets.is_empty() {
        if ai_commands != 0 {
            return Err(NetError::Session(format!(
                "melee 2-human mode forbids set_ai: count={ai_commands}"
            )));
        }
    } else if ai_commands != ai_targets.len() {
        return Err(NetError::Session(format!(
            "melee multi-ai requires one set_ai per target: count={ai_commands} targets={ai_targets:?}"
        )));
    }
    Ok((commands, gameplay))
}

/// 迟到运行期整批帧号重映射：只把目标帧与包帧一致的命令改写到当前收集帧。
///
/// 该重映射只由 relay 在解码后、校验前统一执行一次；包帧与命令内部目标帧
/// 本来就不一致的批保持原样，交由 `validate_runtime_batch` 显式拒绝，
/// 不做静默猜测。重映射后集合键、缓存、ACK 与广播均使用同一当前帧，
/// 不改变命令按 `(ExecuteFrame, PlayerId, Sequence, Arrival)` 的稳定排序语义。
pub fn remap_runtime_batch_frame(
    packet_frame: u64,
    current_frame: u64,
    commands: &mut [Command],
    gameplay: &mut [GameplayCommand],
) {
    if packet_frame >= current_frame {
        return;
    }
    for command in commands
        .iter_mut()
        .filter(|command| command.execute_frame.value() == packet_frame)
    {
        command.execute_frame = Frame::new(current_frame);
    }
    for command in gameplay
        .iter_mut()
        .filter(|command| command.execute_frame.value() == packet_frame)
    {
        command.execute_frame = Frame::new(current_frame);
    }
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

/// 客户端侧的 Welcome 身份绑定：只认配置 Relay 的合法 v19 Melee Welcome。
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
        // 零真人形态的首个合法 Welcome 可把观战席 0 绑定为只读身份；
        // 其余形态仍只认 `is_human` 的真人席，不凭 CLI 标签授席。
        let observer_seat = config.human_count == 0 && config.is_observer(player_id);
        if !config.is_human(player_id) && !observer_seat {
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

    /// 未认证首个 Welcome 前不应用 Frame，也不跳 0；零真人形态返回观战席 0。
    pub fn ensure_authenticated(&self) -> Result<u8, NetError> {
        self.seat.ok_or_else(|| {
            NetError::Session("frame before authenticated welcome: action=reject_no_rebase".into())
        })
    }
}

#[cfg(test)]
#[path = "melee_tests.rs"]
mod tests;
