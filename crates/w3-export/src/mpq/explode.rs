//! PKWARE DCL（implode/explode）解码：MPQ 多压缩标志 `0x08` 的解压实现。
//!
//! 这是 StormLib pklib 风格的 LSB-first 位流 + 固定码长表算法，与 ZIP
//! `method 6`（三张动态 Huffman 树）不是同一格式。位流格式与下列数值常量
//! 取自公开的 PKWARE DCL 格式规格：只读参考项目
//! `godot_warcraft3/tools/mpq-extract/vendor/stormlib/include/StormLib.h:277-285`
//! 给出 `MPQ_COMPRESSION_PKWARE=0x08` 等掩码常量（格式常量规格索引，见
//! `design.md` G2）；码长 / 长度 / 距离表与位流语义为 PKWARE DCL 公开格式
//! 规定的固定数值（与 MPQ header magic、`StormBuffer` 种子同类）。本模块按
//! 规格自行实现解码器，**不复制任何第三方实现代码**（ADR 0001）；规格门
//! 阶段的公开资料只读对照见 `decision-memo.md` 参考缺口①。
//!
//! 支持 binary 模式（`cmpType=0`），经典 1.27a 四个 MPQ 的 `0x08` 扇区实测全部
//! 为该模式；ASCII 模式（`cmpType=1`）在真实档未出现，显式返回错误、不臆造解码
//! （见 `decision-memo.md`）。输出长度由 MPQ 扇区 `target` 给定，据此终止位流。

use super::MpqError;

/// binary 模式标志；ASCII 模式为 1。
const CT_BINARY: u8 = 0;
/// 字典位数合法区间（4→1K、5→2K、6→4K 窗口）。
const MIN_DICT_BITS: u8 = 4;
const MAX_DICT_BITS: u8 = 6;
/// 重复串长度码隐含的基数偏移（`literal - 0xFE`）。
const REP_LENGTH_BIAS: u32 = 0x100 - 0xFE;

/// 长度码的规范位长（低 8 位查表得到码序号后用此值消费位）。
const LEN_BITS: [u8; 16] = [
    0x03, 0x02, 0x03, 0x03, 0x04, 0x04, 0x04, 0x05, 0x05, 0x05, 0x05, 0x06, 0x06, 0x06, 0x07, 0x07,
];
/// 长度码的规范码值（反序位模式），用于生成 256 项反查表。
const LEN_CODE: [u8; 16] = [
    0x05, 0x03, 0x01, 0x06, 0x0A, 0x02, 0x0C, 0x14, 0x04, 0x18, 0x08, 0x30, 0x10, 0x20, 0x40, 0x00,
];
/// 每个长度码附带的额外长度位数。
const EX_LEN_BITS: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8];
/// 每个长度码的重复长度基值。
const LEN_BASE: [u32; 16] = [
    0x0000, 0x0001, 0x0002, 0x0003, 0x0004, 0x0005, 0x0006, 0x0007, 0x0008, 0x000A, 0x000E, 0x0016,
    0x0026, 0x0046, 0x0086, 0x0106,
];
/// 距离码的规范位长。
const DIST_BITS: [u8; 64] = [
    0x02, 0x04, 0x04, 0x05, 0x05, 0x05, 0x05, 0x06, 0x06, 0x06, 0x06, 0x06, 0x06, 0x06, 0x06, 0x06,
    0x06, 0x06, 0x06, 0x06, 0x06, 0x06, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07,
    0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07,
    0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08,
];
/// 距离码的规范码值（反序位模式），用于生成 256 项反查表。
const DIST_CODE: [u8; 64] = [
    0x03, 0x0D, 0x05, 0x19, 0x09, 0x11, 0x01, 0x3E, 0x1E, 0x2E, 0x0E, 0x36, 0x16, 0x26, 0x06, 0x3A,
    0x1A, 0x2A, 0x0A, 0x32, 0x12, 0x22, 0x42, 0x02, 0x7C, 0x3C, 0x5C, 0x1C, 0x6C, 0x2C, 0x4C, 0x0C,
    0x74, 0x34, 0x54, 0x14, 0x64, 0x24, 0x44, 0x04, 0x78, 0x38, 0x58, 0x18, 0x68, 0x28, 0x48, 0x08,
    0xF0, 0x70, 0xB0, 0x30, 0xD0, 0x50, 0x90, 0x10, 0xE0, 0x60, 0xA0, 0x20, 0xC0, 0x40, 0x80, 0x00,
];

/// 由（规范码值, 位长）生成 256 项反查表：位流低 8 位 → 码序号。
fn gen_decode_table(starts: &[u8], bits: &[u8]) -> [u8; 256] {
    let mut table = [0u8; 256];
    for (index, (&start, &width)) in starts.iter().zip(bits).enumerate() {
        let step = 1usize << width;
        let mut slot = start as usize;
        while slot < 0x100 {
            table[slot] = index as u8;
            slot += step;
        }
    }
    table
}

static TABLES: std::sync::OnceLock<([u8; 256], [u8; 256])> = std::sync::OnceLock::new();

fn tables() -> &'static ([u8; 256], [u8; 256]) {
    TABLES.get_or_init(|| {
        (
            gen_decode_table(&LEN_CODE, &LEN_BITS),
            gen_decode_table(&DIST_CODE, &DIST_BITS),
        )
    })
}

/// LSB-first 位流读取器：按需加载字节到低位缓冲，`peek` 后 `consume`。
struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    buf: u64,
    count: u32,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8], start: usize) -> Self {
        Self {
            data,
            pos: start,
            buf: 0,
            count: 0,
        }
    }

    /// 窥视低 `n` 位（不消费）；位流耗尽返回 `None`。
    fn peek(&mut self, n: u32) -> Option<u32> {
        while self.count < n {
            let byte = *self.data.get(self.pos)? as u64;
            self.buf |= byte << self.count;
            self.pos += 1;
            self.count += 8;
        }
        Some((self.buf & ((1u64 << n) - 1)) as u32)
    }

    fn consume(&mut self, n: u32) {
        self.buf >>= n;
        self.count -= n;
    }
}

fn truncated() -> MpqError {
    MpqError::Truncated("implode bitstream exhausted".into())
}

/// 解码一个 PKWARE implode 流，产出恰好 `expected` 字节。
///
/// `data` 为扇区 mask 字节之后的完整 implode 流：`[cmpType, dictBits, 位流...]`。
pub fn decompress(data: &[u8], expected: usize) -> Result<Vec<u8>, MpqError> {
    if data.len() < 3 {
        return Err(truncated());
    }
    let cmp_type = data[0];
    let dict_bits = data[1];
    if cmp_type != CT_BINARY {
        return Err(MpqError::DecompressFailed(
            "implode ASCII mode is not supported".into(),
        ));
    }
    if !(MIN_DICT_BITS..=MAX_DICT_BITS).contains(&dict_bits) {
        return Err(MpqError::DecompressFailed(
            "implode invalid dictionary size".into(),
        ));
    }
    let dict_mask = (0xFFFFu32 >> (0x10 - u32::from(dict_bits))) as u32;
    let (length_codes, dist_pos_codes) = tables();
    let mut reader = BitReader::new(data, 2);
    let mut out = Vec::with_capacity(expected);

    while out.len() < expected {
        let flag = reader.peek(1).ok_or_else(truncated)?;
        reader.consume(1);
        if flag == 0 {
            // 单字面量：1 位标志 0 + 8 位字面量。
            let literal = reader.peek(8).ok_or_else(truncated)? as u8;
            reader.consume(8);
            out.push(literal);
            continue;
        }
        // 重复串：长度码 → 额外长度位 → 距离码 → 距离低位 → 滑动窗口回拷。
        let length_index = reader.peek(8).ok_or_else(truncated)? as usize;
        let length_code = length_codes[length_index] as usize;
        reader.consume(u32::from(LEN_BITS[length_code]));
        let extra_bits = u32::from(EX_LEN_BITS[length_code]);
        let extra = if extra_bits > 0 {
            let value = reader.peek(extra_bits).ok_or_else(truncated)?;
            reader.consume(extra_bits);
            value
        } else {
            0
        };
        let code = LEN_BASE[length_code] + extra;
        let repetition_length = (code + REP_LENGTH_BIAS) as usize;

        let dist_index = reader.peek(8).ok_or_else(truncated)? as usize;
        let dist_pos_code = dist_pos_codes[dist_index] as usize;
        reader.consume(u32::from(DIST_BITS[dist_pos_code]));
        let (distance, low_bits) = if repetition_length == 2 {
            let low = reader.peek(2).ok_or_else(truncated)?;
            ((dist_pos_code << 2) | low as usize, 2)
        } else {
            let low = reader.peek(u32::from(dict_bits)).ok_or_else(truncated)?;
            (
                (dist_pos_code << dict_bits) | (low & dict_mask) as usize,
                u32::from(dict_bits),
            )
        };
        reader.consume(low_bits);
        let distance = distance + 1;
        if distance == 0 || distance > out.len() {
            return Err(MpqError::DecompressFailed(
                "implode back-reference out of range".into(),
            ));
        }
        for _ in 0..repetition_length {
            let byte = out[out.len() - distance];
            out.push(byte);
        }
        if out.len() > expected {
            out.truncate(expected);
        }
    }
    Ok(out)
}

#[cfg(test)]
#[path = "explode_tests.rs"]
mod tests;
