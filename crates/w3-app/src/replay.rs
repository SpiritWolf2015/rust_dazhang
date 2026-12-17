//! 回放录像保存 / 加载（R12.3 / R12.4 / R12.6，1.0 范围 S2）。
//!
//! 一局的命令流按帧冻结成录像文件，之后加载并经既有 `w3_net::apply_frame`
//! 逐帧重放；R12.4 要求录像 MUST 含冻结定义哈希 / 内容哈希 / 命令序列 /
//! 帧号，且逐帧重放哈希与原局一致。本模块负责字节格式、文件 IO 和当前构建的身份核对，
//! 命令编解码复用 `w3-net` 既有 `payload_resync_replay` /
//! `parse_resync_replay`（与断线重连补发同一套 protobuf 帧批、同一稳定
//! 排序），`w3-core` 零改动、不新增命令面 / 权威状态 / 三版本号。
//!
//! 回放 v3（p26 / design D2）：与 `SNAPSHOT_VERSION` / `SIM_VERSION` /
//! `PROTOCOL_VERSION` 19 同版发布。头部另存冻结 `seed`，与 `defs_hash` /
//! `content_hash` 同属重放身份，使 AI 内部决策能按同一状态合同重算。录像
//! 只记录实际成功应用的外部命令序列（含唯一实际帧 0），定义 / 内容身份与
//! seed 进头部；AI 决策由 `w3-core` 的 `run_ai` 在 `step()` 内确定性重算、
//! MUST NOT 作为第二份命令制作录入，也 MUST NOT 补造开局帧；本地回放仍走
//! 统一既有 `w3_net::apply_frame` 接缝。旧 v2 及更早录像按
//! `UnsupportedVersion` 显式拒绝、不迁移、不提供兼容垫片。
//!
//! R12.6：录像文件只含整数命令（实体 ID / 坐标 / `DefId` 等）、两个哈希
//! 与冻结种子，MUST NOT 含任何暴雪资产 / MPQ 派生数据 / 导出 JSON / 具体
//! 技能名 / rawcode；仓库 MUST NOT 提交任何录像样本，读写路径由调用方
//! 提供、留在本机（ADR 0001 / 0004）。变速与多视角（R12.3 后半句）、
//! 观战 / 断线重连（R12.5）已由用户 2026-11-30 拍板纳入 1.0（见
//! `WC3-MELEE-RULES.md` §15）；其中变速 / 多视角 / 观战席位由块二十六
//! `w3-client::viewing` 的只读观看会话承接，断线重连客户端会话接线 /
//! 中途加入降级契约由块二十七 `w3-client::rejoin` 承接，本模块只负责录像
//! 字节格式、不承接观看交互与会话接线。
//!
//! 字节格式为显式小端、无 `f32` / `f64` / `HashMap` 迭代的 37 字节固定头：
//! 魔数占 4 字节、版本占 1 字节、冻结定义哈希 / 内容哈希 / 冻结种子各占
//! 8 字节、帧数与帧批长度各占 4 字节，其后紧接 protobuf 帧批。字段偏移为
//! magic 0..4、version 4、defs_hash 5..13、content_hash 13..21、seed
//! 21..29、frame_count 29..33、batch_len 33..37。帧号 MUST 严格递增；
//! 魔数 / 版本 / 长度 / 帧数 / 帧号任一不符均显式拒绝，不静默放行。

use std::fmt;
use std::fs;
use std::path::Path;

use w3_core::RtsMatch;
use w3_net::FrameCommands;
use w3_net::payload::{parse_resync_replay, payload_resync_replay};

/// 录像文件魔数（合成原创常量，非任何原版格式）。
const REPLAY_MAGIC: &[u8; 4] = b"W3RP";
/// 录像格式版本（当前 3；含 v2 在内的其它版本显式拒绝、不提供跨版本迁移）。
pub const REPLAY_VERSION: u8 = 3;
/// 固定头部字节数：magic 4 + version 1 + 哈希 8×2 + seed 8 + 计数 4×2。
const HEADER_LEN: usize = 37;

/// 一局录像：冻结定义 / 内容身份、冻结种子 + 按帧冻结的命令流。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replay {
    /// 冻结定义哈希（R12.4；与 ADR 0002 快照头部 `defs_hash` 同口径）。
    pub defs_hash: u64,
    /// 内容哈希（R12.4；与 ADR 0002 快照头部 `content_hash` 同口径）。
    pub content_hash: u64,
    /// 冻结种子（与 `MatchConfig.seed` 同源，进状态哈希 / 快照 / 差异诊断）。
    pub seed: u64,
    /// 按帧号严格递增的权威命令流（帧号 + 两类命令）。
    pub frames: Vec<FrameCommands>,
}

/// 录像编解码、文件 IO 或应用错误；文本一律英文（日志 / 错误基线）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayError {
    BadMagic,
    UnsupportedVersion(u8),
    Truncated,
    LengthMismatch { expected: usize, actual: usize },
    FrameCountMismatch { declared: u32, actual: usize },
    NonMonotonicFrames,
    DefinitionsMismatch { expected: u64, actual: u64 },
    ContentMismatch { expected: u64, actual: u64 },
    SeedMismatch { expected: u64, actual: u64 },
    FrameMismatch { expected: u64, actual: u64 },
    Apply { frame: u64, reason: String },
    Encode(String),
    Io(String),
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadMagic => write!(f, "bad replay magic"),
            Self::UnsupportedVersion(version) => {
                write!(f, "unsupported replay version={version}")
            }
            Self::Truncated => write!(f, "truncated replay header"),
            Self::LengthMismatch { expected, actual } => write!(
                f,
                "replay batch length mismatch expected={expected} actual={actual}"
            ),
            Self::FrameCountMismatch { declared, actual } => write!(
                f,
                "replay frame count mismatch declared={declared} actual={actual}"
            ),
            Self::NonMonotonicFrames => write!(f, "replay frames are not strictly increasing"),
            Self::DefinitionsMismatch { expected, actual } => write!(
                f,
                "replay definitions mismatch expected={expected:#x} actual={actual:#x}"
            ),
            Self::ContentMismatch { expected, actual } => write!(
                f,
                "replay content mismatch expected={expected:#x} actual={actual:#x}"
            ),
            Self::SeedMismatch { expected, actual } => write!(
                f,
                "replay seed mismatch expected={expected:#x} actual={actual:#x}"
            ),
            Self::FrameMismatch { expected, actual } => write!(
                f,
                "replay frame mismatch expected={expected} actual={actual}"
            ),
            Self::Apply { frame, reason } => {
                write!(f, "replay frame rejected frame={frame} reason={reason}")
            }
            Self::Encode(message) => write!(f, "replay encode/decode failed: {message}"),
            Self::Io(message) => write!(f, "replay io failed: {message}"),
        }
    }
}

impl std::error::Error for ReplayError {}

impl Replay {
    /// 由两个哈希、冻结种子与按帧命令流构造录像（编码时再校验帧号严格递增）。
    pub fn new(defs_hash: u64, content_hash: u64, seed: u64, frames: Vec<FrameCommands>) -> Self {
        Self {
            defs_hash,
            content_hash,
            seed,
            frames,
        }
    }

    /// 编码成自包含字节流；`batch` 复用 `w3-net` 既有 protobuf 帧批。
    pub fn encode(&self) -> Result<Vec<u8>, ReplayError> {
        if !frames_strictly_increasing(&self.frames) {
            return Err(ReplayError::NonMonotonicFrames);
        }
        let batch = payload_resync_replay(&self.frames)
            .map_err(|error| ReplayError::Encode(error.to_string()))?;
        let batch_len = u32::try_from(batch.len())
            .map_err(|_| ReplayError::Encode("batch too large".into()))?;
        let frame_count = u32::try_from(self.frames.len())
            .map_err(|_| ReplayError::Encode("too many frames".into()))?;
        let mut bytes = Vec::with_capacity(HEADER_LEN.saturating_add(batch.len()));
        bytes.extend_from_slice(REPLAY_MAGIC);
        bytes.push(REPLAY_VERSION);
        bytes.extend_from_slice(&self.defs_hash.to_le_bytes());
        bytes.extend_from_slice(&self.content_hash.to_le_bytes());
        bytes.extend_from_slice(&self.seed.to_le_bytes());
        bytes.extend_from_slice(&frame_count.to_le_bytes());
        bytes.extend_from_slice(&batch_len.to_le_bytes());
        bytes.extend_from_slice(&batch);
        Ok(bytes)
    }

    /// 严格解码：magic / 版本 / 头长 / 批次长度 / 帧数 / 帧号逐项校验。
    pub fn decode(bytes: &[u8]) -> Result<Self, ReplayError> {
        if bytes.len() < HEADER_LEN {
            return Err(ReplayError::Truncated);
        }
        if &bytes[0..4] != REPLAY_MAGIC {
            return Err(ReplayError::BadMagic);
        }
        let version = bytes[4];
        if version != REPLAY_VERSION {
            return Err(ReplayError::UnsupportedVersion(version));
        }
        let defs_hash = read_u64(&bytes[5..13]);
        let content_hash = read_u64(&bytes[13..21]);
        let seed = read_u64(&bytes[21..29]);
        let frame_count = read_u32(&bytes[29..33]);
        let batch_len = read_u32(&bytes[33..37]) as usize;
        let batch = &bytes[HEADER_LEN..];
        if batch.len() != batch_len {
            return Err(ReplayError::LengthMismatch {
                expected: batch_len,
                actual: batch.len(),
            });
        }
        let frames =
            parse_resync_replay(batch).map_err(|error| ReplayError::Encode(error.to_string()))?;
        if frames.len() != frame_count as usize {
            return Err(ReplayError::FrameCountMismatch {
                declared: frame_count,
                actual: frames.len(),
            });
        }
        if !frames_strictly_increasing(&frames) {
            return Err(ReplayError::NonMonotonicFrames);
        }
        Ok(Self {
            defs_hash,
            content_hash,
            seed,
            frames,
        })
    }
}

/// 帧号严格递增（空 / 单元素帧流视为合法、由 windows(2) 自然成立）。
fn frames_strictly_increasing(frames: &[FrameCommands]) -> bool {
    frames.windows(2).all(|pair| pair[0].frame < pair[1].frame)
}

fn read_u64(bytes: &[u8]) -> u64 {
    let mut buf = [0u8; 8];
    buf.copy_from_slice(bytes);
    u64::from_le_bytes(buf)
}

fn read_u32(bytes: &[u8]) -> u32 {
    let mut buf = [0u8; 4];
    buf.copy_from_slice(bytes);
    u32::from_le_bytes(buf)
}

/// 把录像写到调用方提供的本机路径（不入库、不写仓库样本）。
pub fn save_replay<P: AsRef<Path>>(path: P, replay: &Replay) -> Result<(), ReplayError> {
    let bytes = replay.encode()?;
    fs::write(path, bytes).map_err(|error| ReplayError::Io(error.to_string()))
}

/// 从调用方提供的本机路径读取并严格解码录像。
pub fn load_replay<P: AsRef<Path>>(path: P) -> Result<Replay, ReplayError> {
    let bytes = fs::read(path).map_err(|error| ReplayError::Io(error.to_string()))?;
    Replay::decode(&bytes)
}

/// 核对独立装配的对局身份，从目标当前帧开始应用录像原样帧流（R12.4 / ADR 0002）。
/// 在调用首帧前检查身份及整段帧号；逐帧检查点只读，不重造帧 0 或 AI 决策。
pub fn apply_replay(
    target: &mut RtsMatch,
    replay: &Replay,
    mut checkpoint: impl FnMut(&FrameCommands, &RtsMatch, u64),
) -> Result<(), ReplayError> {
    let config = target.config();
    let expected = target.definitions().content_hash();
    if replay.defs_hash != expected {
        return Err(ReplayError::DefinitionsMismatch {
            expected,
            actual: replay.defs_hash,
        });
    }
    if replay.content_hash != config.content_hash {
        return Err(ReplayError::ContentMismatch {
            expected: config.content_hash,
            actual: replay.content_hash,
        });
    }
    if replay.seed != config.seed {
        return Err(ReplayError::SeedMismatch {
            expected: config.seed,
            actual: replay.seed,
        });
    }
    let start = target.read_view().tick;
    for (offset, frame) in replay.frames.iter().enumerate() {
        let expected = start.saturating_add(offset as u64);
        if frame.frame != expected || expected == u64::MAX {
            return Err(ReplayError::FrameMismatch {
                expected,
                actual: frame.frame,
            });
        }
    }
    for frame in &replay.frames {
        let hash =
            w3_net::apply_frame(target, &frame.commands, &frame.gameplay).map_err(|error| {
                ReplayError::Apply {
                    frame: frame.frame,
                    reason: error.to_string(),
                }
            })?;
        checkpoint(frame, target, hash);
    }
    Ok(())
}
