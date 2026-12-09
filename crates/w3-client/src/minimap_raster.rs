//! 运行时 256×256 真小地图底图栅格化（D3 / Q3 / T3 / T5）。
//!
//! 两级来源：`config.toml` 的 `minimap_image` 指向本机合法真实底图优先；缺图时
//! 由本机合法导出地形高度场（`heights` / `waterHeights` / `groundTextures` /
//! `layerHeights` / `cliffTextures` / `flagsPacked`）与 6 张地表 PNG 的
//! `minimap_color`（最低 mip / 块平均色）实时栅格化为 256×256 RGBA。参考对照
//! 「小地图 2/3」：崖灰 `(128,128,128,255)`、地表块平均色、水深浅、不可玩区
//! `darkened(0.55)`、写入 Y 翻转 `(height-1-j)`、Nearest 不拉伸、非方图较长边
//! contain + 居中 pad（`map_minimap_raster.gd:139-163` 唯一锚）。
//!
//! 全部为组装期 / 表现层只读派生：不读文件（贴图由 `real_map` 装配注入）、
//! 不写磁盘、不引入 GPU 纹理句柄，产物只留玩家本机内存（ADR 0001）。纯整数
//! 颜色与稳定行主序 `iy*width+ix`，无平台相关浮点累积，MUST NOT 反写
//! `RtsMatch` / 进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION`（19）快照 /
//! `first_difference()`（R10.5 / ADR 0002 §5）。与归一化轴单一真值源
//! [`crate::minimap_axis`] 共用 WC3 X/Y 口径：`centerOffset` 由 `origin` 承担、
//! `tileSize=128` / `WORLD_SCALE=1/64`，Y 翻转至多一次且只在写入边界。

use w3_content::{ParsedMap, RgbaImage, TerrainHeightfield};

use crate::hud::{MinimapIcon, MinimapIconKind};
use crate::minimap_axis::{normalized_axis, north_up_write_flip, write_row};
use crate::real_map::WORLD_SCALE;

/// 官方 / 参考项目统一的小地图画布边长（RGBA、Nearest）。
pub const MINIMAP_RASTER_SIZE: usize = 256;
/// 崖灰（参考对照「小地图 2」`CLIFF_COLOR`）。
const CLIFF_COLOR: [u8; 4] = [128, 128, 128, 255];
/// 导出 `flagsPacked` 位（参考项目 `wc3_coords.gd`）。
const FLAG_WATER: i64 = 1;
const FLAG_BOUNDARY: i64 = 8;
const FLAG_MAP_EDGE: i64 = 16;
/// HiveWE 深水阈值 0.5「层」= 64 WC3 单位；浅水用 0.75、深水用 0.5625。
const WATER_DEEP_DELTA: f64 = 64.0;
/// 不可玩区 `darkened(0.55)` 即 RGB × 0.45。
const UNPLAYABLE_MUL: u32 = 45;

/// 一个静态图标的世界坐标规格（装配期从 `units.yaml` 派生，尚未归一化）。
///
/// `x` / `y` 是 `WORLD_SCALE` 投影后的表现层世界单位；归一化由
/// [`normalize_icons`] 用与单位点 / 视口框同一 [`crate::minimap_axis`] 完成。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MinimapIconSpec {
    pub x: f32,
    pub y: f32,
    pub kind: MinimapIconKind,
}

/// 从只读导出单位表派生小地图静态图标（金矿 / 出生点 / 中立建筑 / 野怪）。
///
/// 参考对照「小地图 4」：`ngol` / `sloc` / `nbmm_icon` / `owner=12` 野怪
/// 分类，`256` WC3 单位内的同类图标合并（按 `/64` 后 4 世界单位量化去重），
/// 纯稳定排序、无随机源；树轻量遮罩不改底图，故不在此派生。
pub fn icon_specs(parsed: &ParsedMap) -> Vec<MinimapIconSpec> {
    let mut seen = std::collections::BTreeSet::new();
    let mut specs = Vec::new();
    for unit in &parsed.units {
        let kind = match unit.type_id.as_str() {
            "sloc" => MinimapIconKind::StartLocation,
            "ngol" => MinimapIconKind::GoldMine,
            id if id.starts_with('n') => MinimapIconKind::NeutralBuilding,
            _ if (12..=15).contains(&unit.owner) => MinimapIconKind::Creep,
            _ => continue,
        };
        let x = (unit.position.x * WORLD_SCALE) as f32;
        let y = (unit.position.y * WORLD_SCALE) as f32;
        // 同一类、同一 4 世界单位量化格内合并，避免图标堆叠。
        let key = (kind, (x / 4.0) as i64, (y / 4.0) as i64);
        if seen.insert(key) {
            specs.push(MinimapIconSpec { x, y, kind });
        }
    }
    specs
}

/// 由地形跨度推出「呈现层写入边界是否需要一次 `v=1.0-v`」，方向由数据推出。
///
/// 北 / 南地标（±extent/2 世界单位）经同一 `normalized_axis` 归一化后交给
/// 批次 A 的 `north_up_write_flip`；这是栅格 `(height-1-j)` 与 HUD 单位点 /
/// 图标 / 视口框 / 迷雾遮罩**共享的同一次翻转判据**，MUST NOT 各层各翻一次。
pub fn north_up_axis_flip(extent: f32) -> Option<bool> {
    north_up_write_flip(
        normalized_axis(f64::from(extent) / 2.0, extent),
        normalized_axis(-f64::from(extent) / 2.0, extent),
    )
}

/// 呈现层写入边界的一次 `v=1.0-v`（`flip` 由 [`north_up_axis_flip`] 推出）。
pub fn north_up_axis(axis: f32, flip: bool) -> f32 {
    if flip { 1.0 - axis } else { axis }
}

/// 世界 X → 归一化 u（不翻转，参考项目 `Vector2(u, 1.0-v)` 只翻 v）。
pub fn presentation_x(world: f64, extent: f32) -> f32 {
    normalized_axis(world, extent).clamp(0.0, 1.0)
}

/// 世界 Y → 归一化 v（至多一次 `v=1.0-v`，与栅格 `(height-1-j)` 同源）。
pub fn presentation_y(world: f64, extent: f32) -> f32 {
    let flip = north_up_axis_flip(extent).unwrap_or(false);
    north_up_axis(normalized_axis(world, extent), flip).clamp(0.0, 1.0)
}

/// 视口框四角 → 呈现轴（u 不翻、v 至多一次翻；不钳制，供开孔裁剪）。
///
/// 参考项目 `map_minimap_utils.gd` 的 `Vector2(u, 1.0-v)`；与图标 / 单位点
/// 共用同一翻转判据，仅不在喂入 `MinimapModel` 前钳制（由 HUD 开孔裁剪）。
pub fn presentation_viewport(world: [f64; 2], extent: f32) -> [f32; 2] {
    let flip = north_up_axis_flip(extent).unwrap_or(false);
    [
        normalized_axis(world[0], extent),
        north_up_axis(normalized_axis(world[1], extent), flip),
    ]
}

/// 图标规格 → 归一化图标；与 `derive_minimap` 的 `normalize_world` 同一呈现轴。
pub fn normalize_icons(specs: &[MinimapIconSpec], extent: f32) -> Vec<MinimapIcon> {
    specs
        .iter()
        .map(|spec| MinimapIcon {
            nx: presentation_x(f64::from(spec.x), extent),
            ny: presentation_y(f64::from(spec.y), extent),
            kind: spec.kind,
        })
        .collect()
}

/// 地表贴图 → `minimap_color`（最低 mip / 块平均色，纯整数 RGBA 均值）。
///
/// 参考对照「小地图 2」：`glGenerateTextureMipmap` 读最低 mip（1×1）等价于
/// 变体 0 整块平均色；本机 6 张地表 PNG 已是单层贴图，直接整图均值。
pub fn ground_minimap_colors(tiles: &[RgbaImage]) -> Vec<[u8; 4]> {
    tiles
        .iter()
        .map(|image| {
            let mut sum = [0u64; 4];
            let mut count = 0u64;
            for pixel in image.pixels.chunks_exact(4) {
                for channel in 0..4 {
                    sum[channel] += u64::from(pixel[channel]);
                }
                count += 1;
            }
            if count == 0 {
                return [0, 0, 0, 255];
            }
            let mut color = [0u8; 4];
            for channel in 0..3 {
                color[channel] = (sum[channel] / count).min(255) as u8;
            }
            color[3] = 255;
            color
        })
        .collect()
}

/// 由高度场数据推出「写入边界是否需要一次 Y 翻转」，不硬编码方向。
///
/// 北 / 南两处 tilepoint 的世界 Y 经同一 [`normalized_axis`] 归一化，交给
/// `north_up_write_flip` 判定（egui 屏幕 Y 向下、UV 北朝上），与批次 A
/// 「四层同轴、翻转至多一次」的 CPU 判据同源。
fn write_flip(hf: &TerrainHeightfield) -> Option<bool> {
    let center = hf.center_offset?;
    let tile_size = hf.tile_size.unwrap_or(128.0);
    let extent =
        (hf.tilepoint_width.max(hf.tilepoint_height) as f64 * tile_size * WORLD_SCALE).max(1.0);
    let south = center.y * WORLD_SCALE;
    let north =
        (center.y + (hf.tilepoint_height.saturating_sub(1) as f64) * tile_size) * WORLD_SCALE;
    north_up_write_flip(
        normalized_axis(north, extent as f32),
        normalized_axis(south, extent as f32),
    )
}

/// 直崖格：四角层高不全相同（参考项目 `wc3_cliff_logic.gd:722`）。
fn is_cliff_tile(layers: &[i64], width: usize, ix: usize, iy: usize) -> bool {
    let height = layers.len();
    let i00 = iy * width + ix;
    let i11 = i00 + width + 1;
    if i11 >= height {
        return false;
    }
    let a = layers[i00];
    a != layers[i00 + 1] || a != layers[i00 + width] || a != layers[i11]
}

/// 角点是否邻接直崖格（检查左 / 下 / 左下 / 本格，参考项目 `:306`）。
fn is_cliff_tile_corner(
    layers: &[i64],
    width: usize,
    height: usize,
    col: usize,
    row: usize,
) -> bool {
    for (dy, dx) in [(0usize, 0usize), (0, 1), (1, 0), (1, 1)] {
        let tx = col.saturating_sub(dx);
        let ty = row.saturating_sub(dy);
        if tx + 1 >= width || ty + 1 >= height {
            continue;
        }
        if is_cliff_tile(layers, width, tx, ty) {
            return true;
        }
    }
    false
}

/// HiveWE 可见水深浅着色（参考项目 `map_minimap_raster.gd:200-215`）。
fn water_tint(mut color: [u8; 4], flags: i64, ground_h: f64, water_h: f64) -> [u8; 4] {
    if flags & FLAG_WATER == 0 || water_h <= ground_h {
        return color;
    }
    let deep = water_h - ground_h > WATER_DEEP_DELTA;
    let (numerator, denominator, blue_add) = if deep {
        (9u32, 16u32, 80u32)
    } else {
        (3u32, 4u32, 48u32)
    };
    for channel in 0..3 {
        color[channel] = ((u32::from(color[channel]) * numerator / denominator).min(255)) as u8;
    }
    color[2] = (u32::from(color[2]) + blue_add).min(255) as u8;
    color[3] = 255;
    color
}

/// 不可玩区 `darkened(0.55)`（RGB × 0.45），alpha 不变。
fn darken(mut color: [u8; 4]) -> [u8; 4] {
    for channel in 0..3 {
        color[channel] = ((u32::from(color[channel]) * UNPLAYABLE_MUL / 100).min(255)) as u8;
    }
    color
}

/// 1px/tilepoint 工作图 → 256×256 画布（Nearest、较长边 contain + 居中 pad）。
///
/// 唯一锚 `map_minimap_raster.gd:139-163`：按 `side/max(sw,sh)` 等比缩到
/// `nw×nh`，透明画布居中 `blit`；正方形源直接 Nearest 放大，绝不 stretch。
/// 纯整数行主序，透明 pad 为 `[0,0,0,0]`。
pub fn nearest_contain_pad(image: &RgbaImage, side: usize) -> Option<RgbaImage> {
    let sw = image.width as usize;
    let sh = image.height as usize;
    if side == 0 || sw == 0 || sh == 0 || image.pixels.len() < sw * sh * 4 {
        return None;
    }
    let scale = side as f64 / sw.max(sh) as f64;
    let nw = ((sw as f64 * scale).round() as usize).clamp(1, side);
    let nh = ((sh as f64 * scale).round() as usize).clamp(1, side);
    let ox = (side - nw) / 2;
    let oy = (side - nh) / 2;
    let mut pixels = vec![0u8; side * side * 4];
    for y in 0..nh {
        let sy = y * sh / nh;
        for x in 0..nw {
            let sx = x * sw / nw;
            let src = (sy * sw + sx) * 4;
            let dst = ((y + oy) * side + x + ox) * 4;
            pixels[dst..dst + 4].copy_from_slice(&image.pixels[src..src + 4]);
        }
    }
    Some(RgbaImage {
        width: side as u32,
        height: side as u32,
        pixels,
    })
}

/// 由导出地形高度场 + 地表贴图栅格化 256×256 真底图（缺输入显式返回 `None`）。
///
/// `None` 即「栅格化输入缺失」，调用方 MUST 显式降级到程序化底并记录英文
/// 结构化 `reason=` / `fallback=procedural_backdrop`，不静默画黑块（4.2）。
pub fn rasterize_minimap(parsed: &ParsedMap, tiles: &[RgbaImage]) -> Option<RgbaImage> {
    let hf = &parsed.heightfield;
    let width = hf.tilepoint_width;
    let height = hf.tilepoint_height;
    let cells = width.checked_mul(height)?;
    if cells == 0 || tiles.is_empty() {
        return None;
    }
    let arrays = [
        hf.heights.len(),
        hf.water_heights.len(),
        hf.ground_textures.len(),
        hf.cliff_textures.len(),
        hf.layer_heights.len(),
        hf.flags_packed.len(),
    ];
    if arrays.iter().any(|&len| len != cells) {
        return None;
    }
    let colors = ground_minimap_colors(tiles);
    let flip = write_flip(hf)?;
    let mut pixels = vec![0u8; cells * 4];
    for j in 0..height {
        for i in 0..width {
            let idx = j * width + i;
            let mut color = if is_cliff_tile_corner(&hf.layer_heights, width, height, i, j) {
                CLIFF_COLOR
            } else {
                colors[(hf.ground_textures[idx] as usize) % colors.len()]
            };
            color = water_tint(
                color,
                hf.flags_packed[idx],
                hf.heights[idx],
                hf.water_heights[idx],
            );
            if hf.flags_packed[idx] & (FLAG_BOUNDARY | FLAG_MAP_EDGE) != 0 {
                color = darken(color);
            }
            // 写入边界的一次 `(height-1-j)` Y 翻转（批次 A 判据推出的方向）。
            let row = write_row(j, height, flip);
            let offset = (row * width + i) * 4;
            pixels[offset..offset + 4].copy_from_slice(&color);
        }
    }
    nearest_contain_pad(
        &RgbaImage {
            width: width as u32,
            height: height as u32,
            pixels,
        },
        MINIMAP_RASTER_SIZE,
    )
}

#[cfg(test)]
#[path = "minimap_raster_tests.rs"]
mod tests;
