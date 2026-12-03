//! Baseline JPEG 解码（WC3 BLP1 内嵌的 4 分量 JPEG，按公开 ISO/IEC 10918-1
//! 格式规格自研，不复制第三方实现代码）。
//!
//! 支持子集：baseline SOF0、8 位精度、**4 分量 1×1 采样**（经典 1.27a BLP1
//! 实测全为此布局）、8 / 16 位量化表、DHT 标准 Huffman 表、DRI 重启间隔、
//! `0xFF00` 字节填充。显式拒绝渐进式 SOF2 / 非 1×1 采样 / 非 4 分量 /
//! 算术编码，绝不静默产出错位像素（`design.md` 参考缺口①诚实边界）。
//!
//! 定点 IDCT 用公开 AAN 11 乘法算法的整数常量，逐样本与只读参考实现
//! （`war3-model` 内 jpeg-js 的定点 IDCT）一致；4 分量输出通道顺序沿用
//! BLP1 既有语义 `comp[2], comp[1], comp[0], comp[3]`（原始 CMYK 样本，
//! 不套 CMYK→RGB 变换），与本机上游 PNG 产物同构。错误文本一律英文
//! （CODEBUDDY.md §3）。

use std::collections::HashMap;
use std::fmt;

/// JPEG 解码错误；文本一律英文。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JpegError {
    Truncated(&'static str),
    Unsupported(&'static str),
    Invalid(&'static str),
}

impl fmt::Display for JpegError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated(reason) => write!(f, "jpeg stream truncated: {reason}"),
            Self::Unsupported(reason) => write!(f, "unsupported jpeg feature: {reason}"),
            Self::Invalid(reason) => write!(f, "invalid jpeg stream: {reason}"),
        }
    }
}

/// 解码结果：RGBA8 像素（4 通道顺序见模块说明）。
pub struct DecodedJpeg {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// 标准 zigzag 顺序表：第 k 个 DCT 系数落在自然下标 `ZIGZAG[k]`。
const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

const DCT_COS1: i32 = 4017;
const DCT_SIN1: i32 = 799;
const DCT_COS3: i32 = 3406;
const DCT_SIN3: i32 = 2276;
const DCT_COS6: i32 = 1567;
const DCT_SIN6: i32 = 3784;
const DCT_SQRT2: i32 = 5793;
const DCT_SQRT1D2: i32 = 2896;

/// 规范化 Huffman 表：`(码长, 码字) → 符号`。
struct HuffTable {
    map: HashMap<(u8, u16), u8>,
}

impl HuffTable {
    fn new(counts: &[u8], symbols: &[u8]) -> Result<Self, JpegError> {
        let total: usize = counts.iter().map(|&count| usize::from(count)).sum();
        if symbols.len() != total {
            return Err(JpegError::Invalid("DHT symbol count mismatch"));
        }
        let mut map = HashMap::new();
        let mut code: u32 = 0;
        let mut cursor = 0usize;
        for length in 1..=16u8 {
            for _ in 0..counts[length as usize - 1] {
                let symbol = *symbols
                    .get(cursor)
                    .ok_or(JpegError::Invalid("DHT symbols truncated"))?;
                cursor += 1;
                if code > 0xFFFF {
                    return Err(JpegError::Invalid("DHT canonical code overflow"));
                }
                map.insert((length, code as u16), symbol);
                code += 1;
            }
            // 最后一层之后不再左移，否则空码长会把 code 推到 2^16 而误报溢出。
            if length < 16 {
                code <<= 1;
            }
        }
        Ok(Self { map })
    }

    fn decode(&self, reader: &mut BitReader<'_>) -> Result<u8, JpegError> {
        let mut code = 0u16;
        for length in 1..=16u8 {
            code = (code << 1) | u16::from(reader.get_bit()?);
            if let Some(&symbol) = self.map.get(&(length, code)) {
                return Ok(symbol);
            }
        }
        Err(JpegError::Invalid("huffman code not found"))
    }
}

/// LSB-first 之外的 JPEG 位流是 **MSB-first**：逐字节读入、按需拼接，
/// 处理 `0xFF00` 填充；`restart()` 在重启间隔处丢弃剩余位并跳过 RST 标记。
struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    buffer: u32,
    bits: u32,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            buffer: 0,
            bits: 0,
        }
    }

    fn load_byte(&mut self) -> Result<u8, JpegError> {
        let byte = *self
            .data
            .get(self.pos)
            .ok_or(JpegError::Truncated("entropy data exhausted"))?;
        self.pos += 1;
        if byte != 0xFF {
            return Ok(byte);
        }
        let next = *self
            .data
            .get(self.pos)
            .ok_or(JpegError::Truncated("stuffed marker missing"))?;
        self.pos += 1;
        if next != 0x00 {
            return Err(JpegError::Invalid("unexpected marker in entropy data"));
        }
        Ok(0xFF)
    }

    fn get_bit(&mut self) -> Result<u8, JpegError> {
        if self.bits == 0 {
            self.buffer = u32::from(self.load_byte()?);
            self.bits = 8;
        }
        self.bits -= 1;
        Ok(((self.buffer >> self.bits) & 1) as u8)
    }

    fn get_bits(&mut self, count: u8) -> Result<u32, JpegError> {
        let mut value = 0u32;
        for _ in 0..count {
            value = (value << 1) | u32::from(self.get_bit()?);
        }
        Ok(value)
    }

    fn restart(&mut self) -> Result<(), JpegError> {
        self.bits = 0;
        // 跳过填充位后的 RSTn（0xFFD0..0xFFD7）；不允许其它标记。
        loop {
            let a = *self
                .data
                .get(self.pos)
                .ok_or(JpegError::Truncated("restart marker missing"))?;
            if a != 0xFF {
                self.pos += 1;
                continue;
            }
            let b = *self
                .data
                .get(self.pos + 1)
                .ok_or(JpegError::Truncated("restart marker truncated"))?;
            self.pos += 2;
            if (0xD0..=0xD7).contains(&b) {
                return Ok(());
            }
            return Err(JpegError::Invalid("unexpected marker at restart interval"));
        }
    }
}

fn receive_extend(reader: &mut BitReader<'_>, size: u8) -> Result<i32, JpegError> {
    if size == 0 {
        return Ok(0);
    }
    let value = reader.get_bits(size)? as i32;
    let half = 1i32 << (size - 1);
    Ok(if value < half {
        value - (1i32 << size) + 1
    } else {
        value
    })
}

struct Component {
    quant_id: usize,
    dc_table: usize,
    ac_table: usize,
    pred: i32,
    plane: Vec<u8>,
    blocks_per_line: usize,
    blocks_per_col: usize,
}

struct Frame {
    width: usize,
    height: usize,
    components: Vec<Component>,
    quant: [[i32; 64]; 4],
    dc: [Option<HuffTable>; 4],
    ac: [Option<HuffTable>; 4],
    restart_interval: usize,
    scan: Vec<usize>,
    entropy_start: usize,
}

fn read_u16(data: &[u8], pos: usize) -> Result<u16, JpegError> {
    let bytes = data
        .get(pos..pos + 2)
        .ok_or(JpegError::Truncated("segment length"))?;
    Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
}

fn parse_frame(data: &[u8]) -> Result<Frame, JpegError> {
    if read_u16(data, 0)? != 0xFFD8 {
        return Err(JpegError::Invalid("SOI marker missing"));
    }
    let mut quant = [[0i32; 64]; 4];
    let mut dc: [Option<HuffTable>; 4] = [None, None, None, None];
    let mut ac: [Option<HuffTable>; 4] = [None, None, None, None];
    let mut components: Vec<Component> = Vec::new();
    let mut width = 0usize;
    let mut height = 0usize;
    let mut restart_interval = 0usize;
    let mut scan: Vec<usize> = Vec::new();
    let mut entropy_start = 0usize;
    let mut pos = 2usize;

    while pos + 1 < data.len() {
        if data[pos] != 0xFF {
            return Err(JpegError::Invalid("marker prefix missing"));
        }
        while pos < data.len() && data[pos] == 0xFF {
            pos += 1;
        }
        let marker = *data.get(pos).ok_or(JpegError::Truncated("marker byte"))?;
        pos += 1;
        if marker == 0xD9 {
            break;
        }
        if (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        let length = read_u16(data, pos)? as usize;
        let body = data
            .get(pos + 2..pos + length)
            .ok_or(JpegError::Truncated("segment body"))?;
        match marker {
            0xC0 => {
                // SOF0：精度 / 高 / 宽 / 分量数 / 每分量 3 字节。
                if body.len() < 6 || body[0] != 8 {
                    return Err(JpegError::Unsupported("non 8-bit SOF0 precision"));
                }
                height = u16::from_be_bytes([body[1], body[2]]) as usize;
                width = u16::from_be_bytes([body[3], body[4]]) as usize;
                let count = body[5] as usize;
                if count != 4 || body.len() < 6 + count * 3 {
                    return Err(JpegError::Unsupported("non 4-component jpeg"));
                }
                for index in 0..count {
                    let spec = &body[6 + index * 3..9 + index * 3];
                    if spec[1] != 0x11 {
                        return Err(JpegError::Unsupported("subsampled component"));
                    }
                    components.push(Component {
                        quant_id: (spec[2] & 3) as usize,
                        dc_table: 0,
                        ac_table: 0,
                        pred: 0,
                        plane: Vec::new(),
                        blocks_per_line: 0,
                        blocks_per_col: 0,
                    });
                }
            }
            0xC1 | 0xC2 | 0xC3 | 0xC5 | 0xC6 | 0xC7 | 0xC9 | 0xCA | 0xCB | 0xCD | 0xCE | 0xCF => {
                return Err(JpegError::Unsupported("progressive or hierarchical SOF"));
            }
            0xDB => {
                let mut cursor = 0usize;
                while cursor < body.len() {
                    let spec = body[cursor];
                    cursor += 1;
                    let table_id = (spec & 0x0F) as usize;
                    if table_id >= 4 {
                        return Err(JpegError::Invalid("DQT table id out of range"));
                    }
                    let precision = spec >> 4;
                    let mut table = [0i32; 64];
                    for zigzag_index in 0..64 {
                        let value = if precision == 0 {
                            let byte = *body
                                .get(cursor)
                                .ok_or(JpegError::Truncated("DQT 8-bit value"))?;
                            cursor += 1;
                            i32::from(byte)
                        } else {
                            let high = *body
                                .get(cursor)
                                .ok_or(JpegError::Truncated("DQT 16-bit value"))?;
                            let low = *body
                                .get(cursor + 1)
                                .ok_or(JpegError::Truncated("DQT 16-bit value"))?;
                            cursor += 2;
                            i32::from(u16::from_be_bytes([high, low]))
                        };
                        table[ZIGZAG[zigzag_index]] = value;
                    }
                    quant[table_id] = table;
                }
            }
            0xC4 => {
                let mut cursor = 0usize;
                while cursor < body.len() {
                    let spec = body[cursor];
                    cursor += 1;
                    let class = spec >> 4;
                    let table_id = (spec & 0x0F) as usize;
                    if class > 1 || table_id >= 4 {
                        return Err(JpegError::Invalid("DHT table selector out of range"));
                    }
                    let counts = body
                        .get(cursor..cursor + 16)
                        .ok_or(JpegError::Truncated("DHT code counts"))?;
                    cursor += 16;
                    let total: usize = counts.iter().map(|&count| usize::from(count)).sum();
                    let symbols = body
                        .get(cursor..cursor + total)
                        .ok_or(JpegError::Truncated("DHT symbols"))?;
                    cursor += total;
                    let table = HuffTable::new(counts, symbols)?;
                    if class == 0 {
                        dc[table_id] = Some(table);
                    } else {
                        ac[table_id] = Some(table);
                    }
                }
            }
            0xDD => {
                restart_interval = read_u16(&body, 0)? as usize;
            }
            0xDA => {
                // SOS：分量数 / 每分量 (id, DC/AC 表选择) / Ss Se AhAl。
                let count = *body.first().ok_or(JpegError::Truncated("SOS"))? as usize;
                if count != components.len() || body.len() < 1 + count * 2 + 3 {
                    return Err(JpegError::Invalid("SOS component count mismatch"));
                }
                for index in 0..count {
                    let selector = body[1 + index * 2 + 1];
                    components[index].dc_table = (selector >> 4) as usize;
                    components[index].ac_table = (selector & 0x0F) as usize;
                    scan.push(index);
                }
                let tail = &body[1 + count * 2..];
                if tail[0] != 0 || tail[1] != 63 || tail[2] != 0 {
                    return Err(JpegError::Unsupported("non-baseline scan parameters"));
                }
                entropy_start = pos + length;
                break;
            }
            0xE0..=0xEF | 0xFE => {} // APPn / COM：跳过
            _ => return Err(JpegError::Unsupported("unknown jpeg marker")),
        }
        pos += length;
    }
    if entropy_start == 0 || width == 0 || height == 0 {
        return Err(JpegError::Truncated("frame incomplete"));
    }
    if components.is_empty() {
        return Err(JpegError::Invalid("no components"));
    }
    let blocks_per_line = width.div_ceil(8);
    let blocks_per_col = height.div_ceil(8);
    for component in &mut components {
        component.blocks_per_line = blocks_per_line;
        component.blocks_per_col = blocks_per_col;
        component.plane = vec![0u8; blocks_per_line * 8 * blocks_per_col * 8];
    }
    Ok(Frame {
        width,
        height,
        components,
        quant,
        dc,
        ac,
        restart_interval,
        scan,
        entropy_start,
    })
}

/// AAN 定点 IDCT 的行变换（公开整数常量，与只读参考实现一致）。
fn idct_rows(p: &mut [i32; 64]) {
    for row in 0..8 {
        let base = row * 8;
        if p[base + 1..base + 8].iter().all(|&value| value == 0) {
            let t = (DCT_SQRT2 * p[base] + 512) >> 10;
            for value in &mut p[base..base + 8] {
                *value = t;
            }
            continue;
        }
        let mut v0 = (DCT_SQRT2 * p[base] + 128) >> 8;
        let mut v1 = (DCT_SQRT2 * p[base + 4] + 128) >> 8;
        let mut v2 = p[base + 2];
        let mut v3 = p[base + 6];
        let mut v4 = (DCT_SQRT1D2 * (p[base + 1] - p[base + 7]) + 128) >> 8;
        let mut v7 = (DCT_SQRT1D2 * (p[base + 1] + p[base + 7]) + 128) >> 8;
        let mut v5 = p[base + 3] << 4;
        let mut v6 = p[base + 5] << 4;

        let mut t = (v0 - v1 + 1) >> 1;
        v0 = (v0 + v1 + 1) >> 1;
        v1 = t;
        t = (v2 * DCT_SIN6 + v3 * DCT_COS6 + 128) >> 8;
        v2 = (v2 * DCT_COS6 - v3 * DCT_SIN6 + 128) >> 8;
        v3 = t;
        t = (v4 - v6 + 1) >> 1;
        v4 = (v4 + v6 + 1) >> 1;
        v6 = t;
        t = (v7 + v5 + 1) >> 1;
        v5 = (v7 - v5 + 1) >> 1;
        v7 = t;

        t = (v0 - v3 + 1) >> 1;
        v0 = (v0 + v3 + 1) >> 1;
        v3 = t;
        t = (v1 - v2 + 1) >> 1;
        v1 = (v1 + v2 + 1) >> 1;
        v2 = t;
        t = (v4 * DCT_SIN3 + v7 * DCT_COS3 + 2048) >> 12;
        v4 = (v4 * DCT_COS3 - v7 * DCT_SIN3 + 2048) >> 12;
        v7 = t;
        t = (v5 * DCT_SIN1 + v6 * DCT_COS1 + 2048) >> 12;
        v5 = (v5 * DCT_COS1 - v6 * DCT_SIN1 + 2048) >> 12;
        v6 = t;

        p[base] = v0 + v7;
        p[base + 7] = v0 - v7;
        p[base + 1] = v1 + v6;
        p[base + 6] = v1 - v6;
        p[base + 2] = v2 + v5;
        p[base + 5] = v2 - v5;
        p[base + 3] = v3 + v4;
        p[base + 4] = v3 - v4;
    }
}

/// AAN 定点 IDCT 的列变换。
fn idct_columns(p: &mut [i32; 64]) {
    for col in 0..8 {
        if (1..8).all(|row| p[row * 8 + col] == 0) {
            let t = (DCT_SQRT2 * p[col] + 8192) >> 14;
            for row in 0..8 {
                p[row * 8 + col] = t;
            }
            continue;
        }
        let mut v0 = (DCT_SQRT2 * p[col] + 2048) >> 12;
        let mut v1 = (DCT_SQRT2 * p[4 * 8 + col] + 2048) >> 12;
        let mut v2 = p[2 * 8 + col];
        let mut v3 = p[6 * 8 + col];
        let mut v4 = (DCT_SQRT1D2 * (p[8 + col] - p[7 * 8 + col]) + 2048) >> 12;
        let mut v7 = (DCT_SQRT1D2 * (p[8 + col] + p[7 * 8 + col]) + 2048) >> 12;
        let mut v5 = p[3 * 8 + col];
        let mut v6 = p[5 * 8 + col];

        let mut t = (v0 - v1 + 1) >> 1;
        v0 = (v0 + v1 + 1) >> 1;
        v1 = t;
        t = (v2 * DCT_SIN6 + v3 * DCT_COS6 + 2048) >> 12;
        v2 = (v2 * DCT_COS6 - v3 * DCT_SIN6 + 2048) >> 12;
        v3 = t;
        t = (v4 - v6 + 1) >> 1;
        v4 = (v4 + v6 + 1) >> 1;
        v6 = t;
        t = (v7 + v5 + 1) >> 1;
        v5 = (v7 - v5 + 1) >> 1;
        v7 = t;

        t = (v0 - v3 + 1) >> 1;
        v0 = (v0 + v3 + 1) >> 1;
        v3 = t;
        t = (v1 - v2 + 1) >> 1;
        v1 = (v1 + v2 + 1) >> 1;
        v2 = t;
        t = (v4 * DCT_SIN3 + v7 * DCT_COS3 + 2048) >> 12;
        v4 = (v4 * DCT_COS3 - v7 * DCT_SIN3 + 2048) >> 12;
        v7 = t;
        t = (v5 * DCT_SIN1 + v6 * DCT_COS1 + 2048) >> 12;
        v5 = (v5 * DCT_COS1 - v6 * DCT_SIN1 + 2048) >> 12;
        v6 = t;

        p[col] = v0 + v7;
        p[7 * 8 + col] = v0 - v7;
        p[8 + col] = v1 + v6;
        p[6 * 8 + col] = v1 - v6;
        p[2 * 8 + col] = v2 + v5;
        p[5 * 8 + col] = v2 - v5;
        p[3 * 8 + col] = v3 + v4;
        p[4 * 8 + col] = v3 - v4;
    }
}

fn idct_block(coefficients: &[i32; 64], quant: &[i32; 64]) -> [u8; 64] {
    let mut p = [0i32; 64];
    for index in 0..64 {
        p[index] = coefficients[index] * quant[index];
    }
    idct_rows(&mut p);
    idct_columns(&mut p);
    let mut samples = [0u8; 64];
    for index in 0..64 {
        let q = p[index];
        samples[index] = if q <= -2056 {
            0
        } else if q >= 2024 {
            255
        } else {
            ((q + 2056) >> 4) as u8
        };
    }
    samples
}

fn decode_block(
    component: &mut Component,
    frame: &Frame,
    reader: &mut BitReader<'_>,
) -> Result<[u8; 64], JpegError> {
    let dc = frame.dc[component.dc_table]
        .as_ref()
        .ok_or(JpegError::Invalid("DC huffman table missing"))?;
    let ac = frame.ac[component.ac_table]
        .as_ref()
        .ok_or(JpegError::Invalid("AC huffman table missing"))?;
    let mut coefficients = [0i32; 64];
    let category = dc.decode(reader)?;
    component.pred += receive_extend(reader, category & 0x0F)?;
    coefficients[0] = component.pred;
    let mut k = 1usize;
    while k < 64 {
        let symbol = ac.decode(reader)?;
        let size = symbol & 0x0F;
        let run = (symbol >> 4) as usize;
        if size == 0 {
            if run < 15 {
                break; // EOB
            }
            k += 16;
            continue;
        }
        k += run;
        if k >= 64 {
            return Err(JpegError::Invalid("AC coefficient index overflow"));
        }
        let natural = ZIGZAG[k];
        coefficients[natural] = receive_extend(reader, size)?;
        k += 1;
    }
    Ok(idct_block(&coefficients, &frame.quant[component.quant_id]))
}

/// 解码一段完整的 baseline JPEG 流为 RGBA8 像素。
pub fn decode(data: &[u8]) -> Result<DecodedJpeg, JpegError> {
    let mut frame = parse_frame(data)?;
    let mut reader = BitReader::new(&data[frame.entropy_start..]);
    let mcus_per_line = frame.components[0].blocks_per_line;
    let mcu_count = mcus_per_line * frame.components[0].blocks_per_col;
    let scan = frame.scan.clone();
    for mcu in 0..mcu_count {
        let mcu_row = mcu / mcus_per_line;
        let mcu_col = mcu % mcus_per_line;
        for &index in &scan {
            // 借出分量以避免同时可变借用 frame 的其它字段。
            let mut component = std::mem::replace(
                &mut frame.components[index],
                Component {
                    quant_id: 0,
                    dc_table: 0,
                    ac_table: 0,
                    pred: 0,
                    plane: Vec::new(),
                    blocks_per_line: 0,
                    blocks_per_col: 0,
                },
            );
            let samples = decode_block(&mut component, &frame, &mut reader)?;
            let stride = component.blocks_per_line * 8;
            for row in 0..8 {
                let start = (mcu_row * 8 + row) * stride + mcu_col * 8;
                component.plane[start..start + 8].copy_from_slice(&samples[row * 8..row * 8 + 8]);
            }
            frame.components[index] = component;
        }
        if frame.restart_interval > 0 && (mcu + 1) % frame.restart_interval == 0 {
            reader.restart()?;
            for component in &mut frame.components {
                component.pred = 0;
            }
        }
    }

    let mut rgba = Vec::with_capacity(frame.width * frame.height * 4);
    let stride = frame.components[0].blocks_per_line * 8;
    for y in 0..frame.height {
        for x in 0..frame.width {
            let index = y * stride + x;
            // 4 分量 BLP1 通道顺序：comp[2], comp[1], comp[0], comp[3]。
            rgba.push(frame.components[2].plane[index]);
            rgba.push(frame.components[1].plane[index]);
            rgba.push(frame.components[0].plane[index]);
            rgba.push(frame.components[3].plane[index]);
        }
    }
    Ok(DecodedJpeg {
        width: frame.width as u32,
        height: frame.height as u32,
        rgba,
    })
}

#[cfg(test)]
#[path = "jpeg_tests.rs"]
mod tests;
