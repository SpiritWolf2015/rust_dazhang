//! MPQ 扇区 / 单块数据的压缩解码。
//!
//! 当前批次实现 zlib（DEFLATE）；PKWARE implode 与 Blizzard Huffman 的解码器
//! 需要只读参考项目未提供的固定权重表与 DCL 位流规格细节，属已登记的参考缺口，
//! 对相关标志显式返回 `MpqError::UnsupportedCompression`，绝不静默降级。

use std::io::Read;

use super::MpqError;

/// 多压缩字节中的各压缩位（规格索引 `StormLib.h:277-285`）。
/// 注意 `0x10` 是 BZIP2（Warcraft III 新增）、`0x20` 才是 SPARSE（SC2 新增）。
pub const COMPRESSION_HUFFMANN: u8 = 0x01;
pub const COMPRESSION_ZLIB: u8 = 0x02;
pub const COMPRESSION_PKWARE: u8 = 0x08;
pub const COMPRESSION_BZIP2: u8 = 0x10;
pub const COMPRESSION_SPARSE: u8 = 0x20;
pub const COMPRESSION_ADPCM_MONO: u8 = 0x40;
pub const COMPRESSION_ADPCM_STEREO: u8 = 0x80;

/// 本批次尚未实现、且遇到时必须显式失败的压缩位。
const UNSUPPORTED_MASK: u8 = COMPRESSION_HUFFMANN
    | COMPRESSION_PKWARE
    | COMPRESSION_BZIP2
    | COMPRESSION_SPARSE
    | COMPRESSION_ADPCM_MONO
    | COMPRESSION_ADPCM_STEREO;

/// 按多压缩字节 `mask` 把 `data` 解成恰好 `expected` 字节。
pub fn decompress(data: &[u8], expected: usize, mask: u8) -> Result<Vec<u8>, MpqError> {
    if mask & UNSUPPORTED_MASK != 0 {
        return Err(MpqError::UnsupportedCompression(mask));
    }
    if mask == 0 {
        if data.len() < expected {
            return Err(MpqError::Truncated("uncompressed sector too short".into()));
        }
        return Ok(data[..expected].to_vec());
    }
    if mask & COMPRESSION_ZLIB != 0 {
        return zlib_decompress(data, expected);
    }
    Err(MpqError::UnsupportedCompression(mask))
}

/// zlib / DEFLATE 解压，复用 `flate2`（`Cargo.lock` 既有依赖）。
fn zlib_decompress(data: &[u8], expected: usize) -> Result<Vec<u8>, MpqError> {
    let mut out = Vec::with_capacity(expected);
    let mut decoder = flate2::read::ZlibDecoder::new(data);
    decoder
        .read_to_end(&mut out)
        .map_err(|error| MpqError::DecompressFailed(error.to_string()))?;
    if out.len() != expected {
        return Err(MpqError::DecompressFailed(format!(
            "zlib output length {} != expected {expected}",
            out.len()
        )));
    }
    Ok(out)
}

/// CRC32 校验助手（`crc32fast`）；供 `FILE_SECTOR_CRC` 扇区校验预留，
/// 本批次尚未接线（与 `NOTICE.md` 的「预留能力」措辞一致）。
#[allow(dead_code)]
pub fn crc32(data: &[u8]) -> u32 {
    let mut hasher = crc32fast::Hasher::new();
    hasher.update(data);
    hasher.finalize()
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::Compression;
    use flate2::write::ZlibEncoder;
    use std::io::Write;

    fn zlib_bytes(plain: &[u8]) -> Vec<u8> {
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(plain).expect("reason=zlib_write_ok");
        encoder.finish().expect("reason=zlib_finish_ok")
    }

    #[test]
    fn zlib_roundtrip_and_length_check() {
        let plain = b"MPQ sector payload for deterministic export".to_vec();
        let encoded = zlib_bytes(&plain);
        assert_eq!(
            decompress(&encoded, plain.len(), COMPRESSION_ZLIB).unwrap(),
            plain
        );
        assert!(matches!(
            decompress(&encoded, plain.len() + 1, COMPRESSION_ZLIB),
            Err(MpqError::DecompressFailed(_))
        ));
    }

    #[test]
    fn uncompressed_mask_zero_is_passthrough() {
        let data = b"plain bytes".to_vec();
        assert_eq!(decompress(&data, 4, 0).unwrap(), b"plai");
        assert!(matches!(
            decompress(&data, 100, 0),
            Err(MpqError::Truncated(_))
        ));
    }

    #[test]
    fn unsupported_compression_is_explicit_not_silent() {
        for mask in [
            COMPRESSION_HUFFMANN,
            COMPRESSION_PKWARE,
            COMPRESSION_BZIP2,
            COMPRESSION_SPARSE,
            COMPRESSION_ADPCM_MONO,
            COMPRESSION_ADPCM_STEREO,
        ] {
            assert_eq!(
                decompress(b"anything", 8, mask),
                Err(MpqError::UnsupportedCompression(mask)),
                "reason=defect_state_must_fail mask=0x{mask:02x}"
            );
        }
    }

    #[test]
    fn crc32_is_stable() {
        let a = crc32(b"war3");
        let b = crc32(b"war3");
        assert_eq!(a, b);
        assert_ne!(a, crc32(b"war4"));
    }
}
