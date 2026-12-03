//! PNG 写出单测：结构解析 + CRC 校验 + 解压回读，含「改坏验红」元断言。

use super::*;
use flate2::read::ZlibDecoder;
use std::io::Read;

fn parse_chunks(png: &[u8]) -> Vec<([u8; 4], Vec<u8>, u32)> {
    assert_eq!(&png[..8], &PNG_SIGNATURE, "reason=png_signature");
    let mut pos = 8usize;
    let mut out = Vec::new();
    while pos + 12 <= png.len() {
        let len = u32::from_be_bytes(png[pos..pos + 4].try_into().unwrap()) as usize;
        let tag: [u8; 4] = png[pos + 4..pos + 8].try_into().unwrap();
        let data = png[pos + 8..pos + 8 + len].to_vec();
        let crc = u32::from_be_bytes(png[pos + 8 + len..pos + 12 + len].try_into().unwrap());
        let mut hasher = crc32fast::Hasher::new();
        hasher.update(&tag);
        hasher.update(&data);
        assert_eq!(
            hasher.finalize(),
            crc,
            "reason=png_chunk_crc_must_match tag={}",
            String::from_utf8_lossy(&tag)
        );
        out.push((tag, data, crc));
        pos += 12 + len;
    }
    out
}

#[test]
fn encoded_png_has_valid_ihdr_idat_iend() {
    let rgba: Vec<u8> = (0..16u8).collect();
    let png = encode_rgba(2, 2, &rgba);
    let chunks = parse_chunks(&png);
    assert_eq!(chunks.len(), 3);
    assert_eq!(&chunks[0].0, b"IHDR");
    assert_eq!(chunks[0].1.len(), 13);
    assert_eq!(u32::from_be_bytes(chunks[0].1[0..4].try_into().unwrap()), 2);
    assert_eq!(u32::from_be_bytes(chunks[0].1[4..8].try_into().unwrap()), 2);
    assert_eq!(chunks[0].1[8..13], [8, 6, 0, 0, 0]);
    assert_eq!(&chunks[1].0, b"IDAT");
    assert_eq!(&chunks[2].0, b"IEND");
    assert!(chunks[2].1.is_empty());

    let mut decoder = ZlibDecoder::new(&chunks[1].1[..]);
    let mut raw = Vec::new();
    decoder.read_to_end(&mut raw).expect("reason=zlib_read_ok");
    assert_eq!(raw.len(), (2 * 4 + 1) * 2);
    assert_eq!(raw[0], 0, "reason=filter_type_zero");
    assert_eq!(&raw[1..9], &rgba[..8]);
}

#[test]
fn corrupted_crc_is_detected() {
    let rgba: Vec<u8> = vec![0x11; 4 * 4];
    let mut png = encode_rgba(1, 4, &rgba);
    // 缺陷态：篡改 IDAT 的一个数据字节，CRC 校验必须失败。
    let idat_data_offset = 8 + 12 + 13 + 12 + 3;
    png[idat_data_offset] ^= 0x40;
    let mut hasher = crc32fast::Hasher::new();
    let len = u32::from_be_bytes(png[8 + 12 + 13..8 + 12 + 13 + 4].try_into().unwrap()) as usize;
    hasher.update(b"IDAT");
    hasher.update(&png[8 + 12 + 13 + 8..8 + 12 + 13 + 8 + len]);
    let stored = u32::from_be_bytes(
        png[8 + 12 + 13 + 8 + len..8 + 12 + 13 + 12 + len]
            .try_into()
            .unwrap(),
    );
    assert_ne!(hasher.finalize(), stored, "reason=defect_state_must_be_red");
}
