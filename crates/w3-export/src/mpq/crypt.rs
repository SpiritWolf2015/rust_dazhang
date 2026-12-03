//! Blizzard MPQ 哈希与流加密原语（按公开格式规格自研）。
//!
//! `StormBuffer` 是 0x500 项的 u32 种子表；`hash_string` 用于 hash 表查找与
//! 文件密钥派生，`encrypt_block` / `decrypt_block` 用于表与文件数据的流加密。
//! 全部为纯整数运算，不依赖平台字节序之外的任何外部状态。

use std::sync::OnceLock;

/// hash 类型偏移：公开 MPQ 格式规格把 `StormBuffer` 分成五个 256 项段。
/// 起始探测下标用 `HASH_TABLE_INDEX`，验证哈希用 `NAME_A` / `NAME_B`，
/// 文件密钥用 `HASH_FILE_KEY`，块解密的二级混淆用 `HASH_KEY2_MIX`。
pub const HASH_TABLE_INDEX: u32 = 0x000;
pub const HASH_NAME_A: u32 = 0x100;
pub const HASH_NAME_B: u32 = 0x200;
pub const HASH_FILE_KEY: u32 = 0x300;
pub const HASH_KEY2_MIX: u32 = 0x400;

/// hash 表与 block 表的流加密密钥，分别由
/// `hash_string("(hash table)", HASH_FILE_KEY)` 与
/// `hash_string("(block table)", HASH_FILE_KEY)` 得出（`StormLib.h:299-300`）。
pub const KEY_HASH_TABLE: u32 = 0xC3AF_3770;
pub const KEY_BLOCK_TABLE: u32 = 0xEC83_B3A3;

static STORM_BUFFER: OnceLock<Vec<u32>> = OnceLock::new();

/// 构造 0x500 项 `StormBuffer`；种子与迭代次数取自 MPQ 公开格式规格。
fn storm_buffer() -> &'static [u32] {
    STORM_BUFFER.get_or_init(|| {
        let mut seed: u64 = 0x0010_0001;
        let mut buffer = vec![0u32; 0x500];
        for index1 in 0..0x100usize {
            let mut index2 = index1;
            for _ in 0..5 {
                seed = (seed * 125 + 3) % 0x002A_AAAB;
                let high = ((seed & 0xFFFF) as u32) << 0x10;
                seed = (seed * 125 + 3) % 0x002A_AAAB;
                buffer[index2] = high | (seed as u32 & 0xFFFF);
                index2 += 0x100;
            }
        }
        buffer
    })
}

/// 计算 MPQ 名字哈希；路径分隔符归一为反斜杠、字母统一大写。
pub fn hash_string(name: &str, hash_type: u32) -> u32 {
    let buffer = storm_buffer();
    let mut seed1: u32 = 0x7FED_7FED;
    let mut seed2: u32 = 0xEEEE_EEEE;
    for raw in name.bytes() {
        let upper = raw.to_ascii_uppercase();
        let ch = if upper == b'/' { b'\\' } else { upper };
        let index = (hash_type + u32::from(ch)) as usize;
        seed1 = buffer[index] ^ seed1.wrapping_add(seed2);
        seed2 = u32::from(ch)
            .wrapping_add(seed1)
            .wrapping_add(seed2)
            .wrapping_add(seed2 << 5)
            .wrapping_add(3);
    }
    seed1
}

/// 解密一段 4 字节对齐的数据；余数不足 4 字节的部分保持原样。
pub fn decrypt_block(data: &mut [u8], key: u32) {
    transform_block(data, key, false);
}

/// 加密一段 4 字节对齐的数据（用于合成 fixture 构造）。
pub fn encrypt_block(data: &mut [u8], key: u32) {
    transform_block(data, key, true);
}

fn transform_block(data: &mut [u8], key: u32, encrypt: bool) {
    let buffer = storm_buffer();
    let mut seed1 = key;
    let mut seed2: u32 = 0xEEEE_EEEE;
    for chunk in data.chunks_exact_mut(4) {
        seed2 = seed2.wrapping_add(buffer[(HASH_KEY2_MIX + (seed1 & 0xFF)) as usize]);
        let raw = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let value = raw ^ seed1.wrapping_add(seed2);
        seed1 = (!seed1 << 0x15).wrapping_add(0x1111_1111) | (seed1 >> 0x0B);
        let plain = if encrypt { raw } else { value };
        seed2 = plain
            .wrapping_add(seed2)
            .wrapping_add(seed2 << 5)
            .wrapping_add(3);
        chunk.copy_from_slice(&value.to_le_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storm_buffer_matches_public_format_vectors() {
        // 公开 MPQ 格式规格「Encryption Table - Known Values」的固定值。
        let buffer = storm_buffer();
        assert_eq!(buffer[0x000], 0x55C6_36E2);
        assert_eq!(buffer[0x001], 0x02BE_0170);
        assert_eq!(buffer[0x002], 0x584B_71D4);
        assert_eq!(buffer[0x100], 0x76F8_C1B1);
        assert_eq!(buffer[0x200], 0x3DF6_965D);
        assert_eq!(buffer[0x300], 0x15F2_61D3);
        assert_eq!(buffer[0x400], 0x193A_A698);
    }

    #[test]
    fn hash_string_matches_public_format_vectors() {
        // 权威向量来自 wowdev.wiki/MPQ「Hash String - Known Values」与
        // StormLib.h:299-300 的表密钥注释。这五项把 hash 类型常量锁死，
        // 防止「合成 fixture 自洽但常量整体偏移」的缺陷再次回归。
        assert_eq!(hash_string("(listfile)", HASH_TABLE_INDEX), 0x5F3D_E859);
        assert_eq!(hash_string("(hash table)", HASH_FILE_KEY), KEY_HASH_TABLE);
        assert_eq!(hash_string("(block table)", HASH_FILE_KEY), KEY_BLOCK_TABLE);
        assert_eq!(hash_string("file.txt", HASH_TABLE_INDEX), 0x3EA9_8D7A);
        assert_eq!(hash_string(r"path\to\file", HASH_TABLE_INDEX), 0x534C_C8EE);
    }

    #[test]
    fn hash_string_is_stable_and_case_insensitive() {
        let a = hash_string("Units\\UnitBalance.slk", HASH_NAME_A);
        let b = hash_string("units/unitbalance.slk", HASH_NAME_A);
        assert_eq!(a, b, "reason=path_and_case_normalized");
        assert_ne!(a, 0, "reason=hash_nonzero");
        assert_ne!(
            hash_string("x", HASH_NAME_A),
            hash_string("x", HASH_NAME_B),
            "reason=hash_types_differ"
        );
    }

    #[test]
    fn encrypt_decrypt_roundtrip() {
        let mut data = vec![0u8; 32];
        for (index, byte) in data.iter_mut().enumerate() {
            *byte = index as u8;
        }
        let original = data.clone();
        encrypt_block(&mut data, 0x1234_5678);
        assert_ne!(data, original, "reason=ciphertext_differs_from_plaintext");
        decrypt_block(&mut data, 0x1234_5678);
        assert_eq!(data, original, "reason=roundtrip_exact");
    }

    #[test]
    fn wrong_key_does_not_recover_plaintext() {
        let mut data = vec![0xABu8; 16];
        let original = data.clone();
        encrypt_block(&mut data, 1);
        decrypt_block(&mut data, 2);
        assert_ne!(data, original, "reason=wrong_key_is_not_silent_passthrough");
    }

    #[test]
    fn hash_table_key_roundtrips() {
        let mut raw = (0..16u32).flat_map(u32::to_le_bytes).collect::<Vec<u8>>();
        let original = raw.clone();
        encrypt_block(&mut raw, KEY_HASH_TABLE);
        decrypt_block(&mut raw, KEY_HASH_TABLE);
        assert_eq!(raw, original, "reason=storm_buffer_key_consistent");
    }
}
