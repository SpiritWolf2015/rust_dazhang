//! 本机导出数据的确定性身份摘要（跨机 LAN 一致性校验）。
//!
//! 只摘要**玩家本机已导出的**地图 / 表目录：按相对路径稳定排序，逐文件
//! 把「相对路径 + 内容」喂进 FNV-1a 累加器，得到两个 `u64`。摘要经 TCP
//! 房间会话在两端同步，装配前与本机导出数据逐项比对，不一致以英文
//! `key=value` 显式失败，避免两端不同源却进入同一条 lockstep 帧流。
//!
//! 摘要是纯会话参数：不进权威状态、状态哈希、快照与帧流（ADR 0002），
//! 也不传输任何暴雪资产或 MPQ 派生数据本体（ADR 0001）——传输的只是
//! 本机导出字节的摘要，缺项时提示玩家在自己机器上补齐导出，不静默降级。

use std::path::{Path, PathBuf};

/// 单个目录下允许的文件数上限，防畸形目录拖垮房间校验。
pub const MAX_IDENTITY_FILES: usize = 256;
/// 单个文件读取上限（64 MiB），防异常大文件撑爆内存。
pub const MAX_IDENTITY_FILE_BYTES: u64 = 64 * 1024 * 1024;

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
/// 文件之间的分隔字节，避免「路径 A + 内容 A」与「路径 B + 内容 B」
/// 拼接歧义；内容本身不保证不含该字节，但后续路径长度前缀已隔离边界。
const FILE_SEPARATOR: u8 = 0xff;

/// 一份导出目录的身份摘要（两端 MUST 同源）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapIdentity {
    /// 地图目录（地图几何 / 摆放 / 地图信息）摘要。
    pub map_hash: u64,
    /// 冻结定义表目录摘要。
    pub defs_hash: u64,
}

impl MapIdentity {
    /// 是否为空摘要（CLI 开发夹具 / 尚未同步房间摘要时豁免校验）。
    pub fn is_empty(self) -> bool {
        self.map_hash == 0 && self.defs_hash == 0
    }

    /// 严格小端 16 字节编解码，供会话层复用（无浮点、无变长前缀）。
    pub fn encode(self) -> [u8; 16] {
        let mut out = [0u8; 16];
        out[..8].copy_from_slice(&self.map_hash.to_le_bytes());
        out[8..].copy_from_slice(&self.defs_hash.to_le_bytes());
        out
    }

    pub fn decode(bytes: [u8; 16]) -> Self {
        Self {
            map_hash: u64::from_le_bytes(bytes[..8].try_into().expect("identity: bounded slice")),
            defs_hash: u64::from_le_bytes(bytes[8..].try_into().expect("identity: bounded slice")),
        }
    }
}

/// 逐字节推进 FNV-1a 累加器（与 `w3_net::melee::fnv1a64` 同族，非认证用途）。
fn fnv_update(hash: u64, bytes: &[u8]) -> u64 {
    let mut hash = hash;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

/// 递归收集目录内普通文件，返回稳定升序的 `(相对路径, 绝对路径)` 列表。
///
/// 相对路径统一用 `/` 分隔，消除 Windows / Linux 分隔符差异；排序只按
/// 相对路径字符串，不依赖 `read_dir` 的宿主顺序，保证两端同源。
fn collect_files(dir: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let mut out = Vec::new();
    let mut pending = vec![(String::new(), dir.to_path_buf())];
    while let Some((prefix, current)) = pending.pop() {
        let entries = std::fs::read_dir(&current).map_err(|error| {
            format!(
                "map_identity: reason=read_dir_failed path={} error={error}",
                current.display()
            )
        })?;
        for entry in entries {
            let entry = entry.map_err(|error| {
                format!(
                    "map_identity: reason=read_dir_entry_failed path={} error={error}",
                    current.display()
                )
            })?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let relative = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            let path = entry.path();
            let metadata = entry.metadata().map_err(|error| {
                format!(
                    "map_identity: reason=metadata_failed path={} error={error}",
                    path.display()
                )
            })?;
            if metadata.is_dir() {
                pending.push((relative, path));
            } else if metadata.is_file() {
                out.push((relative, path));
            }
        }
    }
    out.sort_by(|left, right| left.0.cmp(&right.0));
    if out.len() > MAX_IDENTITY_FILES {
        return Err(format!(
            "map_identity: reason=too_many_files count={} limit={MAX_IDENTITY_FILES}",
            out.len()
        ));
    }
    Ok(out)
}

/// 单个目录的确定性内容摘要（相对路径 + 内容，稳定升序）。
pub fn directory_digest(dir: &Path) -> Result<u64, String> {
    let files = collect_files(dir)?;
    if files.is_empty() {
        return Err(format!(
            "map_identity: reason=empty_export_dir path={}",
            dir.display()
        ));
    }
    let mut hash = FNV_OFFSET;
    for (relative, path) in files {
        let metadata = std::fs::metadata(&path).map_err(|error| {
            format!(
                "map_identity: reason=file_metadata_failed path={} error={error}",
                path.display()
            )
        })?;
        if metadata.len() > MAX_IDENTITY_FILE_BYTES {
            return Err(format!(
                "map_identity: reason=file_too_large path={} bytes={} limit={MAX_IDENTITY_FILE_BYTES}",
                path.display(),
                metadata.len()
            ));
        }
        let content = std::fs::read(&path).map_err(|error| {
            format!(
                "map_identity: reason=file_read_failed path={} error={error}",
                path.display()
            )
        })?;
        hash = fnv_update(hash, relative.as_bytes());
        hash = fnv_update(hash, &(content.len() as u64).to_le_bytes());
        hash = fnv_update(hash, &content);
        hash = fnv_update(hash, &[FILE_SEPARATOR]);
    }
    Ok(hash)
}

/// 从本机两个导出目录计算完整身份摘要。
pub fn compute_identity(map_dir: &Path, defs_dir: &Path) -> Result<MapIdentity, String> {
    Ok(MapIdentity {
        map_hash: directory_digest(map_dir)?,
        defs_hash: directory_digest(defs_dir)?,
    })
}

/// 装配前核对本机摘要与房主权威摘要，不一致逐项英文显式失败。
///
/// `expected.is_empty()` 表示 CLI 开发夹具或房间尚未同步摘要，豁免校验，
/// 不冒充已核对；核对结果不进权威状态 / 哈希 / 快照。
pub fn verify_identity(expected: &MapIdentity, actual: &MapIdentity) -> Result<(), String> {
    if expected.is_empty() {
        return Ok(());
    }
    for (field, want, got) in [
        ("map_hash", expected.map_hash, actual.map_hash),
        ("defs_hash", expected.defs_hash, actual.defs_hash),
    ] {
        if want != got {
            return Err(format!(
                "map_identity: reason=export_mismatch field={field} expected={want:#x} actual={got:#x}"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "map_identity_tests.rs"]
mod tests;
