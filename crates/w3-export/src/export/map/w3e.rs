//! `war3map.w3e` v11 地形解析（顶点平行数组）。
//!
//! 格式语义按只读参考项目 `tools/map-parse/src/parsers/w3e.js` 的公开子集
//! （design.md G4）：每个瓦片点 7 字节，高度 / 水位 / 标志 / 地表 / 悬崖
//! 层拆成平行数组；`tilepointWidth = mapWidth + 1`、
//! `index = iy * tilepointWidth + ix`。本实现自研、不复制上游 JS 代码。
//! 这些 `f64` 是冻结输入数据，不进权威状态 / 哈希 / 快照（ADR 0002）。

use super::MapError;
use super::reader::BinaryReader;

/// 防御性上限：避免畸形维度声明撑爆内存。
const MAX_TILEPOINTS: usize = 4_000_000;
const MAX_TILESET_LIST: i32 = 256;

/// 格式规定的主 tileset 单字符 → 名称映射（参考实现 `TILESET_NAMES`）。
fn tileset_name(code: &str) -> String {
    let name = match code {
        "A" => "Ashenvale",
        "B" => "Barrens",
        "C" => "Felwood",
        "D" => "Dungeon",
        "F" => "Lordaeron Fall",
        "G" => "Underground",
        "L" => "Lordaeron Summer",
        "N" => "Northrend",
        "Q" => "Village Fall",
        "V" => "Village",
        "W" => "Lordaeron Winter",
        "X" => "Dalaran",
        "Y" => "Cityscape",
        "Z" => "Sunken Ruins",
        "I" => "Icecrown",
        "J" => "Dalaran Ruins",
        "O" => "Outland",
        "K" => "Black Citadel",
        _ => return code.to_string(),
    };
    name.to_string()
}

fn read_four_cc_list(
    reader: &mut BinaryReader<'_>,
    count: i32,
    what: &'static str,
) -> Result<Vec<String>, MapError> {
    if count < 0 || count > MAX_TILESET_LIST {
        return Err(MapError::InvalidCount { what, found: count });
    }
    let mut out = Vec::with_capacity(count as usize);
    for _ in 0..count {
        out.push(reader.four_cc(what)?);
    }
    Ok(out)
}

/// 一张 w3e 地形解析结果，字段与 `w3_content::TerrainHeightfield` 对齐。
#[derive(Clone, Debug, PartialEq)]
pub struct Terrain {
    pub format_version: i32,
    pub main_tileset: String,
    pub main_tileset_name: String,
    pub ground_tilesets: Vec<String>,
    pub cliff_tilesets: Vec<String>,
    pub tilepoint_width: usize,
    pub tilepoint_height: usize,
    pub map_width: usize,
    pub map_height: usize,
    pub center_offset: (f64, f64),
    pub tile_size: f64,
    pub heights: Vec<f64>,
    pub ground_textures: Vec<i64>,
    pub ground_variations: Vec<i64>,
    pub cliff_textures: Vec<i64>,
    pub cliff_variations: Vec<i64>,
    pub layer_heights: Vec<i64>,
    pub water_heights: Vec<f64>,
    pub flags_packed: Vec<i64>,
}

pub fn parse(data: &[u8]) -> Result<Terrain, MapError> {
    let mut reader = BinaryReader::new(data);
    let magic = reader.four_cc("w3e magic")?;
    if magic != "W3E!" {
        return Err(MapError::BadMagic {
            expected: "W3E!",
            found: magic,
        });
    }
    let format_version = reader.i32("w3e version")?;
    if format_version != 11 {
        return Err(MapError::UnsupportedVersion {
            what: "w3e",
            found: format_version,
        });
    }
    let main_byte = reader.u8("w3e main tileset")?;
    let main_tileset = char::from(main_byte).to_string();
    let main_tileset_name = tileset_name(&main_tileset);
    let _custom_tilesets = reader.i32("w3e custom tilesets")?;
    let ground_count = reader.i32("w3e ground count")?;
    let ground_tilesets = read_four_cc_list(&mut reader, ground_count, "w3e ground tilesets")?;
    let cliff_count = reader.i32("w3e cliff count")?;
    let cliff_tilesets = read_four_cc_list(&mut reader, cliff_count, "w3e cliff tilesets")?;
    let width = reader.i32("w3e width")?;
    let height = reader.i32("w3e height")?;
    if width <= 1 || height <= 1 {
        return Err(MapError::InvalidDimension {
            what: "w3e tilepoint",
            found: width.max(height).max(0) as usize,
        });
    }
    let tilepoint_width = width as usize;
    let tilepoint_height = height as usize;
    let count =
        tilepoint_width
            .checked_mul(tilepoint_height)
            .ok_or(MapError::InvalidDimension {
                what: "w3e tilepoint count",
                found: usize::MAX,
            })?;
    if count > MAX_TILEPOINTS {
        return Err(MapError::InvalidDimension {
            what: "w3e tilepoint count",
            found: count,
        });
    }
    let center_x = f64::from(reader.f32("w3e center x")?);
    let center_y = f64::from(reader.f32("w3e center y")?);

    let mut heights = Vec::with_capacity(count);
    let mut ground_textures = Vec::with_capacity(count);
    let mut ground_variations = Vec::with_capacity(count);
    let mut cliff_textures = Vec::with_capacity(count);
    let mut cliff_variations = Vec::with_capacity(count);
    let mut layer_heights = Vec::with_capacity(count);
    let mut water_heights = Vec::with_capacity(count);
    let mut flags_packed = Vec::with_capacity(count);

    for _ in 0..count {
        let ground_raw = reader.u16("w3e ground height")?;
        let water_raw = reader.u16("w3e water and boundary")?;
        let flags_texture = reader.u8("w3e flags and texture")?;
        let detail = reader.u8("w3e detail")?;
        let cliff_layer = reader.u8("w3e cliff and layer")?;

        let boundary1 = water_raw & 0x4000 != 0;
        let water_level = water_raw & 0x3fff;
        let water = flags_texture & 0x40 != 0;
        let blight = flags_texture & 0x20 != 0;
        let ramp = flags_texture & 0x10 != 0;
        let boundary2 = flags_texture & 0x80 != 0;
        let ground_texture = i64::from(flags_texture & 0x0f);
        let ground_variation = i64::from(detail & 0x1f);
        let cliff_variation = i64::from((detail >> 5) & 0x07);
        let cliff_texture = i64::from((cliff_layer >> 4) & 0x0f);
        let layer = i64::from(cliff_layer & 0x0f);

        let final_height = (f64::from(ground_raw) - 8192.0 + (layer - 2) as f64 * 512.0) / 4.0;
        let water_height = (f64::from(water_level) - 8192.0) / 4.0;

        heights.push(final_height);
        ground_textures.push(ground_texture);
        ground_variations.push(ground_variation);
        cliff_textures.push(cliff_texture);
        cliff_variations.push(cliff_variation);
        layer_heights.push(layer);
        water_heights.push(water_height);
        flags_packed.push(
            i64::from(water)
                | (i64::from(blight) << 1)
                | (i64::from(ramp) << 2)
                | (i64::from(boundary2) << 3)
                | (i64::from(boundary1) << 4),
        );
    }

    Ok(Terrain {
        format_version,
        main_tileset,
        main_tileset_name,
        ground_tilesets,
        cliff_tilesets,
        tilepoint_width,
        tilepoint_height,
        map_width: tilepoint_width - 1,
        map_height: tilepoint_height - 1,
        center_offset: (center_x, center_y),
        tile_size: 128.0,
        heights,
        ground_textures,
        ground_variations,
        cliff_textures,
        cliff_variations,
        layer_heights,
        water_heights,
        flags_packed,
    })
}

#[cfg(test)]
#[path = "w3e_tests.rs"]
mod tests;
