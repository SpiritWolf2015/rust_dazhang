//! MPQ 扇区 / 单块数据的压缩解码。
//!
//! 已实现：未压缩、zlib（DEFLATE，复用 `flate2`）、PKWARE DCL implode（多压缩
//! 字节 `0x08`，见 `explode`）、Blizzard 自适应 Huffman（`0x01`，见 `huffman`）、
//! IMA ADPCM mono / stereo（`0x40` / `0x80`，见 `adpcm`），以及音频组合掩码
//! `0x41` / `0x81`（公开格式规格规定先 Huffman 再 ADPCM 解码）。BZIP2 `0x10` /
//! SPARSE `0x20` 与任何其它组合掩码仍显式返回 `MpqError::UnsupportedCompression`，
//! 绝不静默降级或臆造解码顺序（`design.md` 参考缺口①、`decision-memo.md`）。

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
const UNSUPPORTED_MASK: u8 = COMPRESSION_BZIP2 | COMPRESSION_SPARSE;

const MASK_HUFF_MONO: u8 = COMPRESSION_HUFFMANN | COMPRESSION_ADPCM_MONO;
const MASK_HUFF_STEREO: u8 = COMPRESSION_HUFFMANN | COMPRESSION_ADPCM_STEREO;

/// 把解码输出对齐到扇区 `expected`：公开格式规格对短输出补零（StormLib
/// `ReadMpqFileSectorFile` 同样补零），绝不静默产出错位数据。
fn padded(mut data: Vec<u8>, expected: usize) -> Vec<u8> {
    data.truncate(expected);
    data.resize(expected, 0);
    data
}

/// 按多压缩字节 `mask` 把 `data` 解成恰好 `expected` 字节。
pub fn decompress(data: &[u8], expected: usize, mask: u8) -> Result<Vec<u8>, MpqError> {
    // PKWARE 单独掩码交给自研 explode；与其它压缩位组合本批次不臆造解码顺序。
    if mask == COMPRESSION_PKWARE {
        return super::explode::decompress(data, expected);
    }
    if mask & COMPRESSION_PKWARE != 0 || mask & UNSUPPORTED_MASK != 0 {
        return Err(MpqError::UnsupportedCompression(mask));
    }
    if mask == 0 {
        if data.len() < expected {
            return Err(MpqError::Truncated("uncompressed sector too short".into()));
        }
        return Ok(data[..expected].to_vec());
    }
    match mask {
        COMPRESSION_ZLIB => zlib_decompress(data, expected),
        COMPRESSION_HUFFMANN => Ok(padded(
            super::huffman::decompress(data, expected)?,
            expected,
        )),
        COMPRESSION_ADPCM_MONO => Ok(padded(
            super::adpcm::decompress_mono(data, expected)?,
            expected,
        )),
        COMPRESSION_ADPCM_STEREO => Ok(padded(
            super::adpcm::decompress_stereo(data, expected)?,
            expected,
        )),
        MASK_HUFF_MONO => {
            let adpcm = super::huffman::decompress(data, expected)?;
            Ok(padded(
                super::adpcm::decompress_mono(&adpcm, expected)?,
                expected,
            ))
        }
        MASK_HUFF_STEREO => {
            let adpcm = super::huffman::decompress(data, expected)?;
            Ok(padded(
                super::adpcm::decompress_stereo(&adpcm, expected)?,
                expected,
            ))
        }
        _ => Err(MpqError::UnsupportedCompression(mask)),
    }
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

    /// 独立参考实现生成的 `DataType=0` 稀疏 Huffman 流：解出 100 个 0x00
    /// 后接 4 个 0xFF（见 `huffman_tests.rs` 的同类向量）。
    const HUFF_SPARSE: &[u8] = &[
        0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xAF, 0x4A,
    ];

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
        // BZIP2 / SPARSE / 未定义的组合掩码必须显式失败；Huffman 与 ADPCM
        // 已在本批实现，不再属于「不支持」集合。
        for mask in [
            COMPRESSION_BZIP2,
            COMPRESSION_SPARSE,
            COMPRESSION_HUFFMANN | COMPRESSION_ZLIB,
            COMPRESSION_ADPCM_MONO | COMPRESSION_ADPCM_STEREO,
            COMPRESSION_ZLIB | COMPRESSION_ADPCM_MONO,
        ] {
            assert_eq!(
                decompress(b"anything", 8, mask),
                Err(MpqError::UnsupportedCompression(mask)),
                "reason=defect_state_must_fail mask=0x{mask:02x}"
            );
        }
    }

    #[test]
    fn huffman_single_mask_decodes_sparse_vector() {
        let out = decompress(HUFF_SPARSE, 104, COMPRESSION_HUFFMANN).unwrap();
        assert_eq!(out.len(), 104);
        assert_eq!(&out[..8], &[0u8; 8]);
        assert_eq!(&out[100..], &[0xFFu8; 4]);
        // 缺陷态：篡改位流内容不得还原 100 个 0x00 + 4 个 0xFF。
        let mut broken = HUFF_SPARSE.to_vec();
        broken[7] ^= 0x01;
        assert_ne!(
            decompress(&broken, 104, COMPRESSION_HUFFMANN)
                .ok()
                .as_deref(),
            Some(&out[..])
        );
    }

    #[test]
    fn pkware_single_mask_dispatches_to_explode() {
        // 合成 implode 流（binary / dictBits=6，解码为 "AAAAA"）；0x08 单独掩码
        // 必须真正分流到 explode 解码，而不是显式失败或静默降级。
        let body: &[u8] = &[0x00, 0x06, 0x82, 0x66, 0x00];
        assert_eq!(
            decompress(body, 5, COMPRESSION_PKWARE).unwrap(),
            b"AAAAA",
            "reason=pkware_mask_decodes"
        );
    }

    #[test]
    fn pkware_combined_mask_is_explicit_not_silent() {
        // 组合掩码（PKWARE|ZLIB）本批次不臆造解码顺序，必须显式失败。
        for mask in [
            COMPRESSION_PKWARE | COMPRESSION_ZLIB,
            COMPRESSION_PKWARE | COMPRESSION_HUFFMANN,
        ] {
            assert_eq!(
                decompress(b"anything", 8, mask),
                Err(MpqError::UnsupportedCompression(mask)),
                "reason=combined_mask_must_fail mask=0x{mask:02x}"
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
