//! `war3map.w3i` v25 地图信息（最小子集）。
//!
//! 格式语义按只读参考项目 `tools/map-parse/src/parsers/w3i.js` 的公开子集
//! （design.md G4）。本项目只消费到 `mainGroundType` 为止：后续 loading
//! screen / fog / players / forces 等字段不由内容读取层使用，继续解析只会
//! 引入版本耦合，故显式停在边界、不臆造剩余布局。字符串可能是 `TRIGSTR_`
//! 引用，本项目原样保留、不解析 wts（如实登记在格式规范）。

use super::MapError;
use super::reader::BinaryReader;

/// 经典 WC3 地图版本区间；v25 为冰封王座经典格式。
const MIN_VERSION: i32 = 18;
const MAX_VERSION: i32 = 28;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapInfo {
    pub format_version: i32,
    pub name: String,
    pub author: String,
    pub description: String,
    pub playable_width: i32,
    pub playable_height: i32,
    pub main_ground_type: String,
}

pub fn parse(data: &[u8]) -> Result<MapInfo, MapError> {
    let mut reader = BinaryReader::new(data);
    let format_version = reader.i32("w3i version")?;
    if !(MIN_VERSION..=MAX_VERSION).contains(&format_version) {
        return Err(MapError::UnsupportedVersion {
            what: "w3i",
            found: format_version,
        });
    }
    let _saves = reader.i32("w3i saves")?;
    let _editor_version = reader.i32("w3i editor version")?;
    let name = reader.c_string("w3i name")?;
    let author = reader.c_string("w3i author")?;
    let description = reader.c_string("w3i description")?;
    let _recommended_players = reader.c_string("w3i recommended players")?;
    for _ in 0..8 {
        reader.f32("w3i camera bounds")?;
    }
    for _ in 0..4 {
        reader.i32("w3i camera complements")?;
    }
    let playable_width = reader.i32("w3i playable width")?;
    let playable_height = reader.i32("w3i playable height")?;
    let _flags = reader.u32("w3i flags")?;
    let ground_byte = reader.u8("w3i main ground type")?;
    let main_ground_type = if ground_byte == 0 {
        String::new()
    } else {
        char::from(ground_byte).to_string()
    };

    Ok(MapInfo {
        format_version,
        name,
        author,
        description,
        playable_width,
        playable_height,
        main_ground_type,
    })
}

#[cfg(test)]
#[path = "w3i_tests.rs"]
mod tests;
