//! MPQ v1 归档头：32 字节固定布局，全部小端。

use super::MpqError;

/// 归档头 magic：字节序列 `4D 50 51 1A`（`MPQ\x1A`）。
pub const MPQ_MAGIC: u32 = 0x1A51_504D;
/// MPQ v1 头长度。
pub const HEADER_SIZE: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MpqHeader {
    pub header_size: u32,
    pub archive_size: u32,
    pub format_version: u16,
    pub block_size: u16,
    pub hash_table_pos: u32,
    pub block_table_pos: u32,
    pub hash_table_size: u32,
    pub block_table_size: u32,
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

impl MpqHeader {
    /// 解析并校验归档头；只接受格式版本 0（MPQ v1）。
    pub fn parse(data: &[u8]) -> Result<Self, MpqError> {
        if data.len() < HEADER_SIZE {
            return Err(MpqError::Truncated("header shorter than 32 bytes".into()));
        }
        if read_u32(data, 0) != MPQ_MAGIC {
            return Err(MpqError::BadMagic);
        }
        let version = read_u16(data, 12);
        if version != 0 {
            return Err(MpqError::UnsupportedVersion(version));
        }
        let header = Self {
            header_size: read_u32(data, 4),
            archive_size: read_u32(data, 8),
            format_version: version,
            block_size: read_u16(data, 14),
            hash_table_pos: read_u32(data, 16),
            block_table_pos: read_u32(data, 20),
            hash_table_size: read_u32(data, 24),
            block_table_size: read_u32(data, 28),
        };
        if header.header_size as usize != HEADER_SIZE {
            return Err(MpqError::InvalidHeader("header_size is not 32".into()));
        }
        if header.block_size > 20 {
            return Err(MpqError::InvalidHeader("block_size is unreasonable".into()));
        }
        if header.hash_table_size == 0 || !header.hash_table_size.is_power_of_two() {
            return Err(MpqError::InvalidHeader(
                "hash_table_size is not a power of two".into(),
            ));
        }
        if header.block_table_size == 0 {
            return Err(MpqError::InvalidHeader("block_table_size is zero".into()));
        }
        Ok(header)
    }

    /// 每个扇区的未压缩字节数：`512 * 2^block_size`。
    pub fn sector_size(&self) -> usize {
        512usize << self.block_size
    }

    /// 序列化为 32 字节头（用于合成 fixture 构造）。
    pub fn to_bytes(&self) -> [u8; HEADER_SIZE] {
        let mut out = [0u8; HEADER_SIZE];
        out[0..4].copy_from_slice(&MPQ_MAGIC.to_le_bytes());
        out[4..8].copy_from_slice(&self.header_size.to_le_bytes());
        out[8..12].copy_from_slice(&self.archive_size.to_le_bytes());
        out[12..14].copy_from_slice(&self.format_version.to_le_bytes());
        out[14..16].copy_from_slice(&self.block_size.to_le_bytes());
        out[16..20].copy_from_slice(&self.hash_table_pos.to_le_bytes());
        out[20..24].copy_from_slice(&self.block_table_pos.to_le_bytes());
        out[24..28].copy_from_slice(&self.hash_table_size.to_le_bytes());
        out[28..32].copy_from_slice(&self.block_table_size.to_le_bytes());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> MpqHeader {
        MpqHeader {
            header_size: 32,
            archive_size: 4096,
            format_version: 0,
            block_size: 3,
            hash_table_pos: 512,
            block_table_pos: 768,
            hash_table_size: 16,
            block_table_size: 1,
        }
    }

    #[test]
    fn header_roundtrip_and_sector_size() {
        let header = sample();
        assert_eq!(MpqHeader::parse(&header.to_bytes()).unwrap(), header);
        assert_eq!(header.sector_size(), 4096, "reason=512_times_2_pow_3");
    }

    #[test]
    fn bad_magic_is_rejected() {
        let mut bytes = sample().to_bytes();
        bytes[0] = 0;
        assert_eq!(MpqHeader::parse(&bytes), Err(MpqError::BadMagic));
    }

    #[test]
    fn non_power_of_two_hash_table_is_rejected() {
        let mut header = sample();
        header.hash_table_size = 12;
        assert!(matches!(
            MpqHeader::parse(&header.to_bytes()),
            Err(MpqError::InvalidHeader(_))
        ));
    }
}
