//! 经典 WC3 地图二进制读取器：小端、边界显式检查。
//!
//! 格式语义按只读参考项目 `tools/map-parse/src/buffer-reader.js` 的公开子集
//! （design.md G4）；本实现自研、不复制上游 JS 代码。所有读取越界一律显式
//! 报错，绝不静默补零，避免畸形地图产出看似合法的空数据。

use super::MapError;

pub struct BinaryReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> BinaryReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn take(&mut self, len: usize, what: &'static str) -> Result<&'a [u8], MapError> {
        let end = self.pos.checked_add(len).ok_or(MapError::Truncated(what))?;
        let slice = self
            .data
            .get(self.pos..end)
            .ok_or(MapError::Truncated(what))?;
        self.pos = end;
        Ok(slice)
    }

    pub fn u8(&mut self, what: &'static str) -> Result<u8, MapError> {
        Ok(self.take(1, what)?[0])
    }

    pub fn u16(&mut self, what: &'static str) -> Result<u16, MapError> {
        let bytes = self.take(2, what)?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    pub fn i32(&mut self, what: &'static str) -> Result<i32, MapError> {
        let bytes = self.take(4, what)?;
        Ok(i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    pub fn u32(&mut self, what: &'static str) -> Result<u32, MapError> {
        let bytes = self.take(4, what)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    pub fn f32(&mut self, what: &'static str) -> Result<f32, MapError> {
        let bytes = self.take(4, what)?;
        Ok(f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// 4 字符 Blizzard ID；按 latin1 保留原始字节，不假定可打印 ASCII。
    pub fn four_cc(&mut self, what: &'static str) -> Result<String, MapError> {
        let bytes = self.take(4, what)?;
        Ok(bytes.iter().map(|&byte| char::from(byte)).collect())
    }

    /// NUL 结尾的 UTF-8 字符串；找不到结尾 NUL 视为截断。
    pub fn c_string(&mut self, what: &'static str) -> Result<String, MapError> {
        let start = self.pos;
        let rel = self.data[start..]
            .iter()
            .position(|&byte| byte == 0)
            .ok_or(MapError::Truncated(what))?;
        let bytes = &self.data[start..start + rel];
        self.pos = start + rel + 1;
        String::from_utf8(bytes.to_vec()).map_err(|_| MapError::NonUtf8String)
    }

    pub fn skip(&mut self, len: usize, what: &'static str) -> Result<(), MapError> {
        self.take(len, what).map(|_| ())
    }
}

#[cfg(test)]
#[path = "reader_tests.rs"]
mod tests;
