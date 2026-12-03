//! RGBA8 PNG 写出（零新增依赖）。
//!
//! BLP→PNG 产物是表现层只读资产，只写 git 排除的 `local_data/textures/`。
//! 用 `flate2` 做 zlib 压缩、`crc32fast` 做 chunk 校验：PNG 签名 +
//! IHDR / IDAT / IEND，每行 filter 0，颜色类型 6（RGBA8）、位深 8。
//! 不引入图像 crate，错误文本一律英文（CODEBUDDY.md §3）。

use std::io::Write;

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// 写一个 PNG chunk：长度（大端）+ tag + 数据 + CRC32（大端）。
fn chunk(out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(data);
    let mut hasher = crc32fast::Hasher::new();
    hasher.update(tag);
    hasher.update(data);
    out.extend_from_slice(&hasher.finalize().to_be_bytes());
}

/// 把 RGBA8 像素编码成 PNG 字节；`rgba.len()` 必须等于 `width * height * 4`。
pub fn encode_rgba(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let row_bytes = (width as usize) * 4;
    assert_eq!(
        rgba.len(),
        row_bytes * (height as usize),
        "reason=pixel_length_mismatch"
    );

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);

    let mut raw = Vec::with_capacity((row_bytes + 1) * (height as usize));
    for row in rgba.chunks_exact(row_bytes) {
        raw.push(0u8); // filter type 0：不做预测
        raw.extend_from_slice(row);
    }
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder
        .write_all(&raw)
        .expect("reason=png_zlib_write_failed");
    let idat = encoder.finish().expect("reason=png_zlib_finish_failed");

    let mut out = Vec::with_capacity(idat.len() + 64);
    out.extend_from_slice(&PNG_SIGNATURE);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &idat);
    chunk(&mut out, b"IEND", &[]);
    out
}

#[cfg(test)]
#[path = "png_tests.rs"]
mod tests;
