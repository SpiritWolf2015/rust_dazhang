//! 多 tileset 地表混合的只读表现层配置（草 / 泥土 / 雪地，按地图切换）。
//!
//! 由导出地图的 [`TerrainHeightfield`] 与 `TerrainArt/Terrain.yaml` 派生
//! 6 层地表贴图文件名与目录，供 `real_map::assemble_map_assets` 在玩家本机
//! `local_data/textures/TerrainArt/<dir>` 运行时装载（ADR 0001 / ADR 0004）。
//! 路径名是运行时索引，不含任何暴雪资产字节；仓库零 PNG（R10.1 / R13.6）。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use w3_content::{SlkTable, TerrainHeightfield};

/// 6 层地表贴图槽位（与 `TerrainTextureLayers.ground[0..6]` 一一对应）。
pub const GROUND_LAYER_COUNT: usize = 6;

/// 地表主题分类（用于回归断言不同地图产出不同贴图层集合）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TilesetKind {
    /// 草地 / 泥土混合（Lordaeron Summer、Ashenvale）。
    Grass,
    /// 干旱泥土 / 荒地（Barrens、Ruins）。
    Dirt,
    /// 雪地（Lordaeron Winter、Icecrown、Northrend）。
    Snow,
    /// 岩石 / 地下城。
    Rock,
    /// 其它导出 tileset。
    Other,
}

/// 一张地图的 tileset 只读配置（表现层，不进权威状态 / 哈希 / 快照）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TilesetProfile {
    /// 目录名（如 `LordaeronSummer` / `LordaeronWinter` / `Ashenvale`）。
    pub dir_name: String,
    /// 导出表里的 tileset 名称（如 `Lordaeron Summer`）。
    pub display_name: String,
    /// 6 层地表 PNG 文件名（按 `groundTilesets` 稳定顺序）。
    pub layers: [String; GROUND_LAYER_COUNT],
    /// 主题分类。
    pub kind: TilesetKind,
}

impl TilesetProfile {
    /// 主题分类（仅依据导出目录名与图层名字符串，不冻结数值）。
    pub fn kind(&self) -> TilesetKind {
        let hint = format!("{} {}", self.dir_name, self.layers.join(" ")).to_ascii_lowercase();
        if hint.contains("snow")
            || hint.contains("winter")
            || hint.contains("icecrown")
            || hint.contains("northrend")
        {
            TilesetKind::Snow
        } else if hint.contains("grass")
            || hint.contains("ashen")
            || hint.contains("lords")
            || hint.contains("felwood")
        {
            TilesetKind::Grass
        } else if hint.contains("barrens") || hint.contains("ruins") || hint.contains("dirt") {
            TilesetKind::Dirt
        } else if hint.contains("rock") || hint.contains("dungeon") {
            TilesetKind::Rock
        } else {
            TilesetKind::Other
        }
    }

    /// 贴图目录（相对 `local_data/textures/TerrainArt`）。
    pub fn directory(&self) -> PathBuf {
        PathBuf::from("TerrainArt").join(&self.dir_name)
    }

    /// 是否包含雪地 / 草地 / 泥土混合层（至少两种不同前缀）。
    pub fn is_mixed(&self) -> bool {
        let prefixes: std::collections::BTreeSet<String> = self
            .layers
            .iter()
            .map(|name| {
                // 取tileset 前缀后的地表语义词（Dirt / Grass / Snow / Rock）。
                let stem = name.split('_').nth(1).unwrap_or(name.as_str());
                stem.trim_end_matches(".png").to_ascii_lowercase()
            })
            .collect();
        prefixes.len() >= 2
    }
}

/// 从地图高度场与可选 `Terrain.yaml` 派生 tileset 配置。
///
/// `Terrain.yaml` 存在时按 `tileID → file` 精确映射 `groundTilesets` 顺序；
/// 缺表或列缺失时按 `mainTilesetName` 使用明确的中性文件名模板，并以英文
/// 结构化 `key=value` 日志报告降级，不臆造资产内容（ADR 0004 / R10.1）。
pub fn derive_tileset_profile(
    heightfield: &TerrainHeightfield,
    terrain_table: Option<&SlkTable>,
) -> TilesetProfile {
    let display_name = heightfield
        .main_tileset_name
        .clone()
        .unwrap_or_else(|| "Unknown".to_owned());
    let by_id = terrain_index(terrain_table);
    let dir_name = heightfield
        .ground_tilesets
        .iter()
        .find_map(|tile_id| by_id.get(tile_id).map(|entry| entry.0.clone()))
        .unwrap_or_else(|| display_name.replace(' ', ""));
    let mut layers: Vec<String> = heightfield
        .ground_tilesets
        .iter()
        .take(GROUND_LAYER_COUNT)
        .map(|tile_id| {
            by_id
                .get(tile_id)
                .map(|(_, file)| file.clone())
                .unwrap_or_else(|| fallback_layer(&dir_name, tile_id))
        })
        .collect();
    if layers.len() < GROUND_LAYER_COUNT {
        for template in default_layers(&dir_name) {
            if layers.len() >= GROUND_LAYER_COUNT {
                break;
            }
            if !layers.contains(&template) {
                layers.push(template);
            }
        }
    }
    while layers.len() < GROUND_LAYER_COUNT {
        layers.push(
            layers
                .first()
                .cloned()
                .unwrap_or_else(|| "Lords_Dirt.png".to_owned()),
        );
    }
    let mut fixed = [const { String::new() }; GROUND_LAYER_COUNT];
    for (index, name) in layers.into_iter().take(GROUND_LAYER_COUNT).enumerate() {
        fixed[index] = name;
    }
    if by_id.is_empty() {
        log::warn!(
            target: "w3_client",
            "tileset table unavailable: reason=missing_or_empty name={} scope=presentation_only fallback=canonical_layer_names",
            dir_name
        );
    }
    let profile = TilesetProfile {
        dir_name,
        display_name,
        layers: fixed,
        kind: TilesetKind::Other,
    };
    let kind = profile.kind();
    TilesetProfile { kind, ..profile }
}

/// 按 `tileID` 索引 `Terrain.yaml` 的 `(dir_name, file)` 对。
fn terrain_index(table: Option<&SlkTable>) -> BTreeMap<String, (String, String)> {
    let Some(table) = table else {
        return BTreeMap::new();
    };
    let has_id = table.headers.iter().any(|header| header == "tileID")
        || table.records.iter().any(|row| row.contains_key("tileID"));
    let has_file = table.headers.iter().any(|header| header == "file")
        || table.records.iter().any(|row| row.contains_key("file"));
    if !has_id || !has_file {
        return BTreeMap::new();
    }
    let mut out = BTreeMap::new();
    for row in &table.records {
        let (Some(id), Some(file)) = (
            row.get("tileID").and_then(|v| v.as_str()),
            row.get("file").and_then(|v| v.as_str()),
        ) else {
            continue;
        };
        let dir = row
            .get("dir")
            .and_then(|v| v.as_str())
            .and_then(|path| path.rsplit(['\\', '/']).next())
            .unwrap_or("")
            .to_owned();
        if dir.is_empty() {
            continue;
        }
        let layer = if file.ends_with(".png") {
            file.to_owned()
        } else {
            format!("{file}.png")
        };
        out.insert(id.to_owned(), (dir, layer));
    }
    out
}

/// 缺 `Terrain.yaml` 时按已知目录前缀生成中性图层名模板。
fn default_layers(dir_name: &str) -> Vec<String> {
    let prefix = if dir_name.contains("Winter") || dir_name.contains("Icecrown") {
        "Lordw"
    } else if dir_name.contains("Ashenvale") {
        "Ashen"
    } else if dir_name.contains("Barrens") {
        "Barn"
    } else {
        "Lords"
    };
    let stems = if prefix == "Lordw" {
        ["Dirt", "DirtRough", "Rock", "Grass", "Snow", "SnowGrass"]
    } else {
        [
            "Dirt",
            "DirtRough",
            "DirtGrass",
            "Rock",
            "Grass",
            "GrassDark",
        ]
    };
    stems
        .iter()
        .map(|stem| format!("{prefix}_{stem}.png"))
        .collect()
}

/// 缺表时按 `tileID` 尾字符给出稳定的中性图层名。
fn fallback_layer(dir_name: &str, tile_id: &str) -> String {
    default_layers(dir_name)
        .into_iter()
        .find(|layer| {
            let suffix = &tile_id[tile_id.len().saturating_sub(2)..];
            layer
                .to_ascii_lowercase()
                .contains(suffix.to_ascii_lowercase().as_str())
        })
        .unwrap_or_else(|| format!("{tile_id}.png"))
}

/// 按 profile 的稳定层序读取 6 张地表 PNG，并校验尺寸一致。
///
/// 缺图 / 解码失败 / 尺寸不一致一律显式返回英文 `key=value` 错误，
/// 不静默降级为纯色或错层贴图（ADR 0001 / R10.1 / R13.6）。
pub fn load_profile_tileset(
    dir: &Path,
    profile: &TilesetProfile,
) -> Result<Vec<w3_content::RgbaImage>, String> {
    let mut images = Vec::with_capacity(GROUND_LAYER_COUNT);
    for name in &profile.layers {
        let path = dir.join(name);
        let image = w3_content::load_rgba(&path).map_err(|error| {
            format!(
                "tileset load failed: reason=decode_failed path={} error={}",
                path.display(),
                error
            )
        })?;
        images.push(image);
    }
    let expected = (images[0].width, images[0].height);
    for (index, image) in images.iter().enumerate() {
        if (image.width, image.height) != expected {
            return Err(format!(
                "tileset load failed: reason=inconsistent_layer_size index={} width={} height={} expected_width={} expected_height={}",
                index, image.width, image.height, expected.0, expected.1
            ));
        }
    }
    log::info!(
        target: "w3_client",
        "tileset layers loaded: dir={} layers={} kind={:?} scope=presentation_only",
        dir.display(),
        images.len(),
        profile.kind
    );
    Ok(images)
}

/// 从本机 `textures` 根目录解析 tileset 贴图目录；优先地图派生 profile，
/// 缺失时回落到显式 `tileset_dir`，并以英文结构化日志记录。
pub fn resolve_tileset_dir(
    textures_root: &Path,
    profile: &TilesetProfile,
    configured: Option<&PathBuf>,
) -> Option<PathBuf> {
    let derived = textures_root.join(profile.directory());
    if derived.is_dir() {
        return Some(derived);
    }
    if let Some(dir) = configured
        && dir.is_dir()
    {
        log::warn!(
            target: "w3_client",
            "tileset profile directory unavailable: reason=fallback_to_configured dir={} scope=presentation_only",
            derived.display()
        );
        return Some(dir.clone());
    }
    log::warn!(
        target: "w3_client",
        "tileset directory unavailable: reason=profile_and_config_missing dir={} scope=presentation_only fallback=vertex_colors",
        derived.display()
    );
    None
}

#[cfg(test)]
#[path = "tileset_profile_tests.rs"]
mod tests;
