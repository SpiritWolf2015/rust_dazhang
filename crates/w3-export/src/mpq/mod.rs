//! MPQ v1 解包：归档头 / hash 表 / block 表 / 扇区 / 压缩 / Blizzard 加密。
//!
//! 规格索引来自只读参考项目 `godot_warcraft3` 的
//! `tools/mpq-extract/vendor/stormlib/include/StormLib.h` 常量定义；本模块按公开
//! 格式规格自行实现，**不复制任何上游代码或头文件**。加密与哈希原语见 `crypt`。
//!
//! 压缩解码状态（如实登记）：zlib（DEFLATE，复用 `flate2`）、PKWARE DCL
//! （`0x08`，`explode` 自研）、Blizzard 自适应 Huffman（`0x01`，`huffman` 自研）、
//! IMA ADPCM（`0x40` / `0x80`，`adpcm` 自研）与音频组合掩码 `0x41` / `0x81`
//! 已实现；BZIP2 `0x10` / SPARSE `0x20` 及含 PKWARE 的其它组合掩码仍显式返回
//! `MpqError::UnsupportedCompression`，绝不静默降级或臆造解码顺序
//! （`design.md` 参考缺口①、`decision-memo.md` 全扇区统计）。

mod adpcm;
mod archive;
mod compress;
mod crypt;
mod explode;
mod header;
mod huffman;
mod tables;

use std::fmt;

pub use archive::MpqArchive;
pub use crypt::{
    HASH_FILE_KEY, HASH_KEY2_MIX, HASH_NAME_A, HASH_NAME_B, HASH_TABLE_INDEX, KEY_BLOCK_TABLE,
    KEY_HASH_TABLE,
};
pub use crypt::{decrypt_block, encrypt_block, hash_string};
pub use header::{MPQ_MAGIC, MpqHeader};
pub use tables::{
    BLOCK_ENTRY_SIZE, BlockEntry, FILE_COMPRESS, FILE_DELETE_MARKER, FILE_ENCRYPTED, FILE_EXISTS,
    FILE_FIX_KEY, FILE_IMPLODE, FILE_PATCH_FILE, FILE_SECTOR_CRC, FILE_SINGLE_UNIT, HASH_DELETED,
    HASH_ENTRY_SIZE, HASH_FREE, HashEntry, parse_block_table, parse_hash_table,
};

/// MPQ 解包错误；错误文本一律英文（CODEBUDDY.md §3），不含本机绝对路径。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MpqError {
    /// 文件读取失败。
    Io(String),
    /// 归档头 magic 不是 `MPQ\x1A`。
    BadMagic,
    /// 只支持 MPQ 格式版本 0（v1）。
    UnsupportedVersion(u16),
    /// 归档头字段非法。
    InvalidHeader(String),
    /// 表大小 / 位置越界。
    TableOutOfRange(String),
    /// 指定名字在 hash 表中不存在。
    FileNotFound(String),
    /// hash 表指向的 block 下标越界。
    BlockIndexOutOfRange(u32),
    /// 文件未标记为存在或已删除。
    FileNotPresent,
    /// 数据被截断。
    Truncated(String),
    /// 本批次尚未支持的压缩标志。
    UnsupportedCompression(u8),
    /// 解压失败。
    DecompressFailed(String),
    /// 扇区偏移表非法。
    SectorTable(String),
    /// 老式整文件 implode / patch 文件的 block 标志（非多压缩掩码）。
    UnsupportedFileFlags(u32),
}

impl fmt::Display for MpqError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(message) => write!(f, "mpq io error: {message}"),
            Self::BadMagic => write!(f, "mpq bad magic: expected MPQ archive header"),
            Self::UnsupportedVersion(version) => {
                write!(f, "mpq unsupported format version: {version}")
            }
            Self::InvalidHeader(message) => write!(f, "mpq invalid header: {message}"),
            Self::TableOutOfRange(message) => write!(f, "mpq table out of range: {message}"),
            Self::FileNotFound(name) => write!(f, "mpq file not found: {name}"),
            Self::BlockIndexOutOfRange(index) => {
                write!(f, "mpq block index out of range: {index}")
            }
            Self::FileNotPresent => write!(f, "mpq file is deleted or not present"),
            Self::Truncated(message) => write!(f, "mpq truncated data: {message}"),
            Self::UnsupportedCompression(mask) => {
                write!(f, "mpq unsupported compression mask: 0x{mask:02x}")
            }
            Self::DecompressFailed(message) => write!(f, "mpq decompress failed: {message}"),
            Self::SectorTable(message) => write!(f, "mpq invalid sector table: {message}"),
            Self::UnsupportedFileFlags(flags) => {
                write!(f, "mpq unsupported file flags: 0x{flags:08x}")
            }
        }
    }
}

impl std::error::Error for MpqError {}
