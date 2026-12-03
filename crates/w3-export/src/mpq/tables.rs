//! MPQ hash 表 / block 表项：各 16 字节，解密后解析。
//!
//! 表本身在归档中是加密的，由 `archive` 用 `KEY_HASH_TABLE` /
//! `KEY_BLOCK_TABLE` 解密后传入本模块的 `parse_*`。

use super::MpqError;

/// 单个 hash / block 表项字节数。
pub const HASH_ENTRY_SIZE: usize = 16;
pub const BLOCK_ENTRY_SIZE: usize = 16;
/// 空 hash 项的 block 下标哨兵：探测遇到即终止。
pub const HASH_FREE: u32 = 0xFFFF_FFFF;
/// 已删除 hash 项的 block 下标哨兵：探测须跳过继续。
pub const HASH_DELETED: u32 = 0xFFFF_FFFE;

/// 文件标志位（规格索引 `StormLib.h:222-232`）。
pub const FILE_IMPLODE: u32 = 0x0000_0100;
pub const FILE_COMPRESS: u32 = 0x0000_0200;
pub const FILE_ENCRYPTED: u32 = 0x0001_0000;
pub const FILE_FIX_KEY: u32 = 0x0002_0000;
pub const FILE_PATCH_FILE: u32 = 0x0010_0000;
pub const FILE_SINGLE_UNIT: u32 = 0x0100_0000;
pub const FILE_DELETE_MARKER: u32 = 0x0200_0000;
pub const FILE_SECTOR_CRC: u32 = 0x0400_0000;
pub const FILE_EXISTS: u32 = 0x8000_0000;

/// hash 表项：名字双哈希 + locale/platform + block 下标。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HashEntry {
    pub name_hash_a: u32,
    pub name_hash_b: u32,
    pub locale: u16,
    pub platform: u16,
    pub block_index: u32,
}

/// block 表项：文件位置、压缩 / 未压缩大小与标志。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockEntry {
    pub file_pos: u32,
    pub compressed_size: u32,
    pub file_size: u32,
    pub flags: u32,
}

fn read_u32(data: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(
        data[offset..offset + 4]
            .try_into()
            .expect("slice length is 4"),
    )
}

fn read_u16(data: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes(
        data[offset..offset + 2]
            .try_into()
            .expect("slice length is 2"),
    )
}

impl HashEntry {
    pub fn from_bytes(data: &[u8]) -> Self {
        Self {
            name_hash_a: read_u32(data, 0),
            name_hash_b: read_u32(data, 4),
            locale: read_u16(data, 8),
            platform: read_u16(data, 10),
            block_index: read_u32(data, 12),
        }
    }

    pub fn to_bytes(&self) -> [u8; HASH_ENTRY_SIZE] {
        let mut out = [0u8; HASH_ENTRY_SIZE];
        out[0..4].copy_from_slice(&self.name_hash_a.to_le_bytes());
        out[4..8].copy_from_slice(&self.name_hash_b.to_le_bytes());
        out[8..10].copy_from_slice(&self.locale.to_le_bytes());
        out[10..12].copy_from_slice(&self.platform.to_le_bytes());
        out[12..16].copy_from_slice(&self.block_index.to_le_bytes());
        out
    }

    pub fn is_free(&self) -> bool {
        self.block_index == HASH_FREE
    }
}

impl BlockEntry {
    pub fn from_bytes(data: &[u8]) -> Self {
        Self {
            file_pos: read_u32(data, 0),
            compressed_size: read_u32(data, 4),
            file_size: read_u32(data, 8),
            flags: read_u32(data, 12),
        }
    }

    pub fn to_bytes(&self) -> [u8; BLOCK_ENTRY_SIZE] {
        let mut out = [0u8; BLOCK_ENTRY_SIZE];
        out[0..4].copy_from_slice(&self.file_pos.to_le_bytes());
        out[4..8].copy_from_slice(&self.compressed_size.to_le_bytes());
        out[8..12].copy_from_slice(&self.file_size.to_le_bytes());
        out[12..16].copy_from_slice(&self.flags.to_le_bytes());
        out
    }

    /// 文件是否以单块（非扇区）方式存储。
    pub fn is_single_unit(&self) -> bool {
        self.flags & FILE_SINGLE_UNIT != 0
    }

    /// 文件数据是否需要解压（压缩或 implode）。
    pub fn is_compressed(&self) -> bool {
        self.flags & (FILE_COMPRESS | FILE_IMPLODE) != 0
    }

    /// 文件数据是否加密。
    pub fn is_encrypted(&self) -> bool {
        self.flags & FILE_ENCRYPTED != 0
    }

    /// 文件是否存在且未被删除。
    pub fn is_present(&self) -> bool {
        self.flags & FILE_EXISTS != 0 && self.flags & FILE_DELETE_MARKER == 0
    }
}

/// 解析连续的 hash 表项；数据长度必须是 `HASH_ENTRY_SIZE` 的整数倍。
pub fn parse_hash_table(data: &[u8]) -> Result<Vec<HashEntry>, MpqError> {
    if data.len() % HASH_ENTRY_SIZE != 0 {
        return Err(MpqError::TableOutOfRange(
            "hash table length is not a multiple of 16".into(),
        ));
    }
    Ok(data
        .chunks_exact(HASH_ENTRY_SIZE)
        .map(HashEntry::from_bytes)
        .collect())
}

/// 解析连续的 block 表项。
pub fn parse_block_table(data: &[u8]) -> Result<Vec<BlockEntry>, MpqError> {
    if data.len() % BLOCK_ENTRY_SIZE != 0 {
        return Err(MpqError::TableOutOfRange(
            "block table length is not a multiple of 16".into(),
        ));
    }
    Ok(data
        .chunks_exact(BLOCK_ENTRY_SIZE)
        .map(BlockEntry::from_bytes)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_roundtrip() {
        let hash = HashEntry {
            name_hash_a: 0x1122_3344,
            name_hash_b: 0x5566_7788,
            locale: 0,
            platform: 0,
            block_index: 3,
        };
        let block = BlockEntry {
            file_pos: 512,
            compressed_size: 100,
            file_size: 200,
            flags: FILE_EXISTS | FILE_COMPRESS | FILE_SINGLE_UNIT,
        };
        assert_eq!(HashEntry::from_bytes(&hash.to_bytes()), hash);
        assert_eq!(BlockEntry::from_bytes(&block.to_bytes()), block);
        assert!(block.is_compressed());
        assert!(block.is_single_unit());
        assert!(block.is_present());
        assert!(!block.is_encrypted());
    }

    #[test]
    fn free_marker_and_missing_flag() {
        let hash = HashEntry {
            name_hash_a: 0,
            name_hash_b: 0,
            locale: 0,
            platform: 0,
            block_index: HASH_FREE,
        };
        assert!(hash.is_free());
        let block = BlockEntry {
            file_pos: 0,
            compressed_size: 0,
            file_size: 0,
            flags: 0,
        };
        assert!(!block.is_present());
    }

    #[test]
    fn malformed_table_length_is_rejected() {
        assert!(matches!(
            parse_hash_table(&[0u8; 17]),
            Err(MpqError::TableOutOfRange(_))
        ));
    }
}
