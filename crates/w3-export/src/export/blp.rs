//! BLP1 → RGBA8 解码（离线格式转换，按公开 BLP1 格式规格自研）。
//!
//! BLP1 头共 156 字节：magic `BLP1`、content（0 = JPEG，1 = Direct 调色板）、
//! alphaBits、宽高、pictureType 与 pictureSubType，以及 16 组 mip 偏移和长度。
//! 经典 1.27a 四个 MPQ 实测 BLP 全为 JPEG 型（4 分量 baseline JPEG），但
//! Direct 型同样实现，便于合成像素样本回归与后续兼容。
//!
//! - JPEG：头后 0x9C 处 u32 `sharedHeaderSize`，其后是共享 JPEG 头；每个 mip
//!   的熵数据接在头后构成完整 JPEG 流，交给 `jpeg::decode`。
//! - Direct：0x9C 起 256×4 BGRA 调色板；mip 数据是 `width*height` 个索引字节，
//!   后接 `ceil(width*height*alphaBits/8)` 字节 alpha 位流（MSB-first）。
//!
//! 产物是 MPQ 派生资产，只写 git 排除的 `local_data/textures/`；错误文本一律
//! 英文、不含本机绝对路径（CODEBUDDY.md §3）。

use super::{ExportError, jpeg};

/// BLP1 固定头长度（含 16 组 mip 偏移与长度）。
const BLP_HEADER_SIZE: usize = 0x9C;
/// Direct 型调色板：256 项 BGRA。
const PALETTE_SIZE: usize = 256 * 4;

pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

fn u32_le(data: &[u8], pos: usize) -> Option<u32> {
    let bytes = data.get(pos..pos + 4)?;
    Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn bad(logical: &str, reason: &str) -> ExportError {
    ExportError::BadAsset {
        logical: logical.to_string(),
        reason: reason.to_string(),
    }
}

/// 解码 BLP1 的指定 mip 层（通常取 0）为 RGBA8 像素。
pub fn decode_blp(data: &[u8], mip: usize, logical: &str) -> Result<RgbaImage, ExportError> {
    if data.len() < BLP_HEADER_SIZE {
        return Err(bad(logical, "BLP1 header truncated"));
    }
    if &data[..4] != b"BLP1" {
        return Err(bad(logical, "not a BLP1 image"));
    }
    let content = u32_le(data, 0x04).ok_or_else(|| bad(logical, "content field truncated"))?;
    let alpha_bits = u32_le(data, 0x08).ok_or_else(|| bad(logical, "alphaBits truncated"))?;
    let width = u32_le(data, 0x0C).ok_or_else(|| bad(logical, "width truncated"))?;
    let height = u32_le(data, 0x10).ok_or_else(|| bad(logical, "height truncated"))?;
    if width == 0 || height == 0 || width > 8192 || height > 8192 {
        return Err(bad(logical, "invalid BLP1 dimensions"));
    }
    if mip >= 16 {
        return Err(bad(logical, "mip level out of range"));
    }
    let offset =
        u32_le(data, 0x1C + mip * 4).ok_or_else(|| bad(logical, "mip offset truncated"))? as usize;
    let size =
        u32_le(data, 0x5C + mip * 4).ok_or_else(|| bad(logical, "mip size truncated"))? as usize;
    let mip_width = (width >> mip).max(1);
    let mip_height = (height >> mip).max(1);
    let end = offset
        .checked_add(size)
        .ok_or_else(|| bad(logical, "mip range overflow"))?;
    let mip_data = data
        .get(offset..end)
        .ok_or_else(|| bad(logical, "mip data out of bounds"))?;

    match content {
        0 => decode_jpeg(data, logical, mip_data, mip_width, mip_height),
        1 => decode_direct(data, logical, mip_data, alpha_bits, mip_width, mip_height),
        _ => Err(bad(logical, "unknown BLP1 content type")),
    }
}

fn decode_jpeg(
    data: &[u8],
    logical: &str,
    mip_data: &[u8],
    width: u32,
    height: u32,
) -> Result<RgbaImage, ExportError> {
    let header_size = u32_le(data, BLP_HEADER_SIZE)
        .ok_or_else(|| bad(logical, "shared JPEG header size truncated"))?
        as usize;
    let header_start = BLP_HEADER_SIZE + 4;
    let header_end = header_start
        .checked_add(header_size)
        .ok_or_else(|| bad(logical, "shared JPEG header overflow"))?;
    let shared = data
        .get(header_start..header_end)
        .ok_or_else(|| bad(logical, "shared JPEG header out of bounds"))?;
    let mut stream = Vec::with_capacity(shared.len() + mip_data.len());
    stream.extend_from_slice(shared);
    stream.extend_from_slice(mip_data);
    let decoded = jpeg::decode(&stream)
        .map_err(|error| bad(logical, &format!("jpeg decode failed: {error}")))?;
    if decoded.width != width || decoded.height != height {
        return Err(bad(logical, "JPEG dimensions do not match BLP1 header"));
    }
    Ok(RgbaImage {
        width,
        height,
        rgba: decoded.rgba,
    })
}

fn alpha_value(bits: u32, index: usize, alpha_data: &[u8]) -> Option<u8> {
    if bits == 0 {
        return Some(255);
    }
    if ![1, 4, 8].contains(&bits) {
        return None;
    }
    let per_byte = (8 / bits) as usize;
    let byte_index = index / per_byte;
    let shift = per_byte - 1 - (index % per_byte);
    let byte = *alpha_data.get(byte_index)?;
    let mask = (1u32 << bits) - 1;
    let value = ((byte >> (shift * bits as usize)) as u32) & mask;
    Some(((value * 255) / mask) as u8)
}

fn decode_direct(
    data: &[u8],
    logical: &str,
    mip_data: &[u8],
    alpha_bits: u32,
    width: u32,
    height: u32,
) -> Result<RgbaImage, ExportError> {
    let palette_end = BLP_HEADER_SIZE
        .checked_add(PALETTE_SIZE)
        .ok_or_else(|| bad(logical, "palette range overflow"))?;
    let palette = data
        .get(BLP_HEADER_SIZE..palette_end)
        .ok_or_else(|| bad(logical, "palette out of bounds"))?;
    let pixel_count = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| bad(logical, "pixel count overflow"))?;
    let indices = mip_data
        .get(..pixel_count)
        .ok_or_else(|| bad(logical, "index data truncated"))?;
    let alpha_len = if alpha_bits == 0 {
        0
    } else {
        pixel_count
            .checked_mul(alpha_bits as usize)
            .ok_or_else(|| bad(logical, "alpha length overflow"))?
            .div_ceil(8)
    };
    let alpha_data = mip_data
        .get(pixel_count..pixel_count + alpha_len)
        .ok_or_else(|| bad(logical, "alpha data truncated"))?;

    let mut rgba = Vec::with_capacity(pixel_count * 4);
    for index in 0..pixel_count {
        let palette_index = usize::from(indices[index]) * 4;
        rgba.push(palette[palette_index + 2]); // R
        rgba.push(palette[palette_index + 1]); // G
        rgba.push(palette[palette_index]); // B
        rgba.push(
            alpha_value(alpha_bits, index, alpha_data)
                .ok_or_else(|| bad(logical, "unsupported alphaBits or alpha data truncated"))?,
        );
    }
    Ok(RgbaImage {
        width,
        height,
        rgba,
    })
}

#[cfg(test)]
#[path = "blp_tests.rs"]
mod tests;
