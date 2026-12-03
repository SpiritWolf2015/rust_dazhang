//! MPQ IMA ADPCM 解码（多压缩字节 `0x40` mono / `0x80` stereo）。
//!
//! 按公开 MPQ 格式规格自研：输入头两字节为 `0x00` 与位移量（`CompressionLevel-1`），
//! 其后每声道一个 16 位初始样本，再逐字节解码差分样本；步长索引走固定步长表，
//! `0x80` / `0x81` 是步长调整标记。固定步长表 / 索引表是公开格式规定的常量数值，
//! 解码器自行实现、不复制任何第三方实现代码（ADR 0001）。
//!
//! 真实 1.27a 音频几乎全是 `0x41`（Huffman + ADPCM mono）组合：由 `compress.rs`
//! 先 Huffman 解出 ADPCM 字节、再调用本模块解成 PCM 样本；第一个扇区通常是
//! zlib 压缩的 RIFF / WAVE 头，不在本模块职责内。错误文本一律英文（CODEBUDDY.md §3）。

use super::MpqError;

/// 固定步长索引调整表（公开格式规格常量）。
const NEXT_STEP: [i32; 32] = [
    -1, 0, -1, 4, -1, 2, -1, 6, -1, 1, -1, 5, -1, 3, -1, 7, -1, 1, -1, 5, -1, 3, -1, 7, -1, 2, -1,
    4, -1, 6, -1, 8,
];

/// 固定步长表（公开格式规格常量）。
const STEP_SIZE: [i32; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449,
    494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272,
    2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493,
    10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];

const INITIAL_STEP_INDEX: i32 = 0x2C;
const MAX_STEP_INDEX: i32 = 88;

fn next_step_index(index: i32, encoded: u8) -> i32 {
    (index + NEXT_STEP[(encoded & 0x1F) as usize]).clamp(0, MAX_STEP_INDEX)
}

fn update_predicted(predicted: i32, encoded: u8, difference: i32) -> i32 {
    if encoded & 0x40 != 0 {
        (predicted - difference).max(-32768)
    } else {
        (predicted + difference).min(32767)
    }
}

fn decode_sample(predicted: i32, encoded: u8, step_size: i32, difference: i32) -> i32 {
    let mut difference = difference;
    for (shift, mask) in [
        (0, 0x01),
        (1, 0x02),
        (2, 0x04),
        (3, 0x08),
        (4, 0x10),
        (5, 0x20),
    ] {
        if encoded & mask != 0 {
            difference += step_size >> shift;
        }
    }
    update_predicted(predicted, encoded, difference)
}

/// 把一段 ADPCM 字节解成 16 位 PCM 样本字节（小端），输出不超过 `expected`。
/// 不足部分由 `compress.rs` 按公开格式规格补零，不静默产出错位数据。
pub fn decompress(data: &[u8], expected: usize, channels: usize) -> Result<Vec<u8>, MpqError> {
    if !(1..=2).contains(&channels) {
        return Err(MpqError::DecompressFailed(
            "adpcm channel count out of range".into(),
        ));
    }
    // 头两字节：第一字节恒为 0，第二字节是位移量（压缩级别 - 1）。
    let bit_shift = *data
        .get(1)
        .ok_or_else(|| MpqError::DecompressFailed("adpcm header truncated".into()))?;
    if bit_shift > 7 {
        return Err(MpqError::DecompressFailed(
            "adpcm bit shift out of range".into(),
        ));
    }
    let mut cursor = 2usize;
    let mut predicted = [0i32; 2];
    let mut step_index = [INITIAL_STEP_INDEX; 2];
    let mut out = Vec::with_capacity(expected.min(data.len() * 2));

    for channel in 0..channels {
        let bytes = data
            .get(cursor..cursor + 2)
            .ok_or_else(|| MpqError::DecompressFailed("adpcm initial sample truncated".into()))?;
        cursor += 2;
        let sample = i16::from_le_bytes([bytes[0], bytes[1]]) as i32;
        predicted[channel] = sample;
        if out.len() + 2 <= expected {
            out.extend_from_slice(&(sample as i16).to_le_bytes());
        }
    }

    let mut channel_index = channels - 1;
    while let Some(&encoded) = data.get(cursor) {
        cursor += 1;
        channel_index = (channel_index + 1) % channels;
        if encoded == 0x80 {
            if step_index[channel_index] > 0 {
                step_index[channel_index] -= 1;
            }
            if out.len() + 2 > expected {
                break;
            }
            out.extend_from_slice(&(predicted[channel_index] as i16).to_le_bytes());
            continue;
        }
        if encoded == 0x81 {
            step_index[channel_index] = (step_index[channel_index] + 8).min(0x58);
            channel_index = (channel_index + 1) % channels;
            continue;
        }
        let index = step_index[channel_index];
        let step_size = STEP_SIZE[index as usize];
        let difference = step_size >> bit_shift;
        let sample = decode_sample(predicted[channel_index], encoded, step_size, difference);
        predicted[channel_index] = sample;
        if out.len() + 2 > expected {
            break;
        }
        out.extend_from_slice(&(sample as i16).to_le_bytes());
        step_index[channel_index] = next_step_index(index, encoded);
    }
    Ok(out)
}

/// 单声道便捷入口（`0x40` / `0x41`）。
pub fn decompress_mono(data: &[u8], expected: usize) -> Result<Vec<u8>, MpqError> {
    decompress(data, expected, 1)
}

/// 双声道便捷入口（`0x80` / `0x81`）。
#[allow(dead_code)]
pub fn decompress_stereo(data: &[u8], expected: usize) -> Result<Vec<u8>, MpqError> {
    decompress(data, expected, 2)
}

#[cfg(test)]
#[path = "adpcm_tests.rs"]
mod tests;
