//! 真实导出地图 + 真实 glTF 模型的表现层装配（对齐 `godot_warcraft3` 水位）。
//!
//! 本模块把本机 `map-parsed/<slug>/` 的导出数据装配成客户端可直接呈现的
//! `TerrainMesh` 与静态摆放 `StaticMarker`：
//!
//! - 原始导出坐标（`f64`，世界单位约 ±8192）是**冻结输入**（ADR 0002），
//!   不进入权威状态、状态哈希或快照；这里只在表现层缩放到玩法世界尺度。
//! - `TerrainHeightfield` 的网格拓扑（129×97）、地表 / 悬崖 / 层高 / 水体
//!   平行数组全部保留，仅缩放 `tileSize` / `centerOffset` / `heights` /
//!   `waterHeights`，使真实地图形状、分区、崖层、水体与摆放相对位置不变。
//! - 缩放目标是让 `columns * cell_size` 与既有玩法世界（约 256 单位）一致，
//!   这样相机、拾取、`StaticWorld`、玩法单位坐标全部无需改动。
//! - 阶段 1 用 6 种 Lordaeron Summer 地表调色板 + 程序化几何区分摆放；
//!   阶段 2 起从本机 `tileset_dir` / `minimap_image` 读取真实 BLP→PNG
//!   地表贴图与小地图底图；阶段 3 起从 `models_dir` / `slk_dir` 经
//!   [`crate::model_assembly`] 装配真实 glTF WC3 模型，把 2588 个静态摆放
//!   与 6 类动态单位替换为真实网格（可玩入口缺资产时显式报错，不回退
//!   程序化几何；仅 [`assemble_from`] 的纯装配保留无资产几何）。
//!   以上全部是纯表现层数据，不进权威状态 / 哈希 / 快照；逐帧骨骼动画与
//!   逐像素 GPU 纹理过滤留后续阶段。
//!
//! 路径来源：gitignored 的本机 `config.toml`（ADR 0001 / CODEBUDDY.md §6）。
//! 这里只做极简 `key = "value"` 解析（不引入 `toml` 解析 crate）；真实 glTF
//! 解析与 PNG 解码在 `w3-content` 内复用已有 `serde_json` / `image`，阶段 3
//! 零新增 Cargo 依赖。仓库不含任何导出资产。

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use w3_content::{
    CenterOffset, DoodadPlacement, ModelCatalog, ParsedMap, RgbaImage, TerrainHeightfield,
    TextureArray, TextureArrayBuilder, UnitPlacement, Wc3ModelSource, load_rgba, load_table,
};
use w3_render::{
    BakedModel, BillboardNodeGroup, SceneVertex, StaticMarker, StaticShape, TerrainMesh,
    TerrainTextureLayers,
};

use crate::melee::lan_start::START_LOCATION_ID;
use crate::model_assembly::{AssembledModels, ModelStats, assemble_models, map_unit_model_key};

/// 上游导出的瓦片边长（Echo Isles `tileSize=128`）。
const EXPORT_TILE_SIZE: f64 = 128.0;
/// 缩放到玩法世界后的瓦片边长：129 格 × 2 ≈ 258 世界单位，与合成世界对齐。
const WORLD_TILE_SIZE: f64 = 2.0;
/// 表现层坐标缩放比（只作用于 `f64` 冻结输入与 `f32` 呈现数据）。
pub(super) const WORLD_SCALE: f64 = WORLD_TILE_SIZE / EXPORT_TILE_SIZE;

/// 静态摆放基准尺寸（相对 258 的地图跨度）。
const MARKER_SIZE: f32 = 3.5;

/// 摆放语义色（阶段 1 用稳定色块，阶段 2 由真实贴图/模型替换）。
const TREE_COLOR: [f32; 4] = [0.16, 0.42, 0.18, 1.0];
const ROCK_COLOR: [f32; 4] = [0.48, 0.47, 0.44, 1.0];
const GOLD_COLOR: [f32; 4] = [0.92, 0.75, 0.16, 1.0];
const STONE_COLOR: [f32; 4] = [0.62, 0.58, 0.50, 1.0];

/// 本机导出路径（来自 gitignored `config.toml`）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RealMapPaths {
    /// `assets/map-parsed/<slug>/` 目录。
    pub map_dir: PathBuf,
    /// 可选：`local_data/tables/TerrainArt/Terrain.yaml`（阶段 2 贴图映射用）。
    pub tileset_table: Option<PathBuf>,
    /// 可选：`war3mapMap.png`（阶段 2 小地图底图用）。
    pub minimap_image: Option<PathBuf>,
    /// 可选：6 张 BLP→PNG 地表贴图目录（阶段 2 真实地表用）。
    pub tileset_dir: Option<PathBuf>,
    /// 可选：`asset-converted/` 目录（阶段 3 真实 glTF 模型用）。
    pub models_dir: Option<PathBuf>,
    /// 每个模型目录使用一个显式来源声明。
    pub models_source: Wc3ModelSource,
    /// 可选：`slk-exported/` 目录（阶段 3 模型映射表用）。
    pub slk_dir: Option<PathBuf>,
    /// 可选：真实水面贴图 PNG（阶段 4 真 GPU 纹理管线的水贴图层）。
    /// 未配置时 `water` 层置负、水顶点回退半透明纯色（不阻断装配）；
    /// 已配置但读取 / 解码失败 MUST 显式报 `RealMapError::Texture`，与其余
    /// 已配置资产口径一致，不静默回落。
    pub water_texture: Option<PathBuf>,
    /// 可选：`local_data/textures/UI` 目录（本机自研导出的 HUD 皮肤 PNG）。
    /// 未配置或单张解码失败时逐项降级为程序化皮肤，不阻断装配。
    pub ui_texture_dir: Option<PathBuf>,
    /// 可选：`local_data/ui` 目录（本机合法导出的 FDF / 界面明文）。
    /// 缺项由 `fdf_layout::load_layout` 显式降级到既有程序化皮肤布局。
    pub fdf_dir: Option<PathBuf>,
    /// 可选：`local_data/fonts` 目录（本机合法导出的客户端字体）。
    /// 缺项由 `client_fonts::configure` 中性回落到 `default_fonts` + ASCII。
    pub fonts_dir: Option<PathBuf>,
}

/// 本机自研导出的 HUD 皮肤贴图槽位与相对 `ui_texture_dir` 的路径。
///
/// 导出器只产 PNG；绘制层按控制台的分片裁切四张皮肤，不读取 FDF。全部为纯表现层 CPU 数据，
/// MUST NOT 进权威状态 / 状态哈希 / 快照（ADR 0002 §5）。
pub const HUD_SKIN_SLOTS: [(&str, &str); 31] = [
    ("bottom_tile", "Console/Human/HumanUITile01.png"),
    ("portrait_tile", "Console/Human/HumanUITile02.png"),
    ("command_tile", "Console/Human/HumanUITile03.png"),
    ("strip_tile", "Console/Human/HumanUITile04.png"),
    (
        "button_border",
        "Widgets/Console/Human/CommandButton/human-activebutton.png",
    ),
    ("portrait_mask", "Console/Human/HumanUIPortraitMask.png"),
    ("hp_fill", "Feedback/HPBarConsole/human-healthbar-fill.png"),
    (
        "mana_fill",
        "Feedback/ManaBarConsole/human-manabar-fill.png",
    ),
    ("icon_gold", "Feedback/Resources/ResourceGold.png"),
    ("icon_lumber", "Feedback/Resources/ResourceLumber.png"),
    ("icon_supply", "Feedback/Resources/ResourceSupply.png"),
    (
        "clock_frame",
        "Console/Human/HumanUITile-TimeIndicatorFrame.png",
    ),
    ("clock_sky", "Console/Human/HumanUITile-TimeIndicator.png"),
    (
        "icon_move",
        "ReplaceableTextures/CommandButtons/BTNMove.png",
    ),
    (
        "icon_attack",
        "ReplaceableTextures/CommandButtons/BTNAttack.png",
    ),
    (
        "icon_stop",
        "ReplaceableTextures/CommandButtons/BTNStop.png",
    ),
    (
        "icon_patrol",
        "ReplaceableTextures/CommandButtons/BTNPatrol.png",
    ),
    (
        "icon_hold",
        "ReplaceableTextures/CommandButtons/BTNHoldPosition.png",
    ),
    (
        "icon_gather",
        "ReplaceableTextures/CommandButtons/BTNGatherGold.png",
    ),
    (
        "icon_build",
        "ReplaceableTextures/CommandButtons/BTNHumanBuild.png",
    ),
    (
        "icon_cancel",
        "ReplaceableTextures/CommandButtons/BTNCancel.png",
    ),
    (
        "icon_peasant",
        "ReplaceableTextures/CommandButtons/BTNPeasant.png",
    ),
    (
        "icon_town_hall",
        "ReplaceableTextures/CommandButtons/BTNTownHall.png",
    ),
    (
        "icon_footman",
        "ReplaceableTextures/CommandButtons/BTNFootman.png",
    ),
    (
        "icon_rifleman",
        "ReplaceableTextures/CommandButtons/BTNRifleman.png",
    ),
    (
        "icon_farm",
        "ReplaceableTextures/CommandButtons/BTNFarm.png",
    ),
    (
        "icon_barracks",
        "ReplaceableTextures/CommandButtons/BTNHumanBarracks.png",
    ),
    (
        "icon_smithy",
        "ReplaceableTextures/CommandButtons/BTNBlacksmith.png",
    ),
    (
        "icon_altar",
        "ReplaceableTextures/CommandButtons/BTNAltarOfKings.png",
    ),
    (
        "icon_mortar",
        "ReplaceableTextures/CommandButtons/BTNMortarTeam.png",
    ),
    (
        "icon_paladin",
        "ReplaceableTextures/CommandButtons/BTNHeroPaladin.png",
    ),
];

/// HUD 皮肤贴图的具名集合（全部可选，缺失即程序化皮肤兜底）。
///
/// 每项是从本机 `local_data/` 运行时读出的 RGBA8 数据；仓库与提交里
/// MUST NOT 出现任何 PNG（ADR 0001）。字段与 [`HUD_SKIN_SLOTS`] 一一对应，
/// 便于在 egui 侧逐槽上传成 `TextureId` 后交给 [`crate::hud`] 只读绘制。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HudSkinImages {
    /// 底栏小地图分区的石质瓦片。
    pub bottom_tile: Option<RgbaImage>,
    /// 中间肖像分区的拱形石框瓦片。
    pub portrait_tile: Option<RgbaImage>,
    /// 右侧命令卡分区的格框瓦片。
    pub command_tile: Option<RgbaImage>,
    /// 控制台最右端的窄瓦片，补全命令卡第四列。
    pub strip_tile: Option<RgbaImage>,
    /// 可用命令按钮的边框贴图。
    pub button_border: Option<RgbaImage>,
    /// 肖像区的遮罩 / 装饰框。
    pub portrait_mask: Option<RgbaImage>,
    /// 血量条填充贴图。
    pub hp_fill: Option<RgbaImage>,
    /// 魔法条填充贴图（当前 HUD 只展示血量，保留接缝供后续只读呈现）。
    pub mana_fill: Option<RgbaImage>,
    /// 金币图标。
    pub icon_gold: Option<RgbaImage>,
    /// 木材图标。
    pub icon_lumber: Option<RgbaImage>,
    /// 人口图标。
    pub icon_supply: Option<RgbaImage>,
    /// 顶部时刻盘框。
    pub clock_frame: Option<RgbaImage>,
    /// 昼夜时刻盘的天空图集。
    pub clock_sky: Option<RgbaImage>,
    /// 控制台动作和静态肖像共用的本机按钮图标。
    icons: BTreeMap<&'static str, RgbaImage>,
}

impl HudSkinImages {
    /// 按槽名只读取一张贴图；槽名不在 [`HUD_SKIN_SLOTS`] 内返回 `None`。
    pub fn get(&self, slot: &str) -> Option<&RgbaImage> {
        match slot {
            "bottom_tile" => self.bottom_tile.as_ref(),
            "portrait_tile" => self.portrait_tile.as_ref(),
            "command_tile" => self.command_tile.as_ref(),
            "strip_tile" => self.strip_tile.as_ref(),
            "button_border" => self.button_border.as_ref(),
            "portrait_mask" => self.portrait_mask.as_ref(),
            "hp_fill" => self.hp_fill.as_ref(),
            "mana_fill" => self.mana_fill.as_ref(),
            "icon_gold" => self.icon_gold.as_ref(),
            "icon_lumber" => self.icon_lumber.as_ref(),
            "icon_supply" => self.icon_supply.as_ref(),
            "clock_frame" => self.clock_frame.as_ref(),
            "clock_sky" => self.clock_sky.as_ref(),
            _ => self.icons.get(slot),
        }
    }

    /// 按槽名写入一张贴图；未知槽名返回 false（不静默吞掉拼接口径错误）。
    pub fn set(&mut self, slot: &str, image: RgbaImage) -> bool {
        let target = match slot {
            "bottom_tile" => &mut self.bottom_tile,
            "portrait_tile" => &mut self.portrait_tile,
            "command_tile" => &mut self.command_tile,
            "strip_tile" => &mut self.strip_tile,
            "button_border" => &mut self.button_border,
            "portrait_mask" => &mut self.portrait_mask,
            "hp_fill" => &mut self.hp_fill,
            "mana_fill" => &mut self.mana_fill,
            "icon_gold" => &mut self.icon_gold,
            "icon_lumber" => &mut self.icon_lumber,
            "icon_supply" => &mut self.icon_supply,
            "clock_frame" => &mut self.clock_frame,
            "clock_sky" => &mut self.clock_sky,
            _ => {
                let Some(index) = hud_icon_index(slot) else {
                    return false;
                };
                self.icons.insert(HUD_SKIN_SLOTS[index].0, image);
                return true;
            }
        };
        *target = Some(image);
        true
    }

    /// 已加载槽位数量（供装配 / 上传诊断，纯表现层）。
    pub fn len(&self) -> usize {
        HUD_SKIN_SLOTS
            .iter()
            .filter(|(slot, _)| self.get(slot).is_some())
            .count()
    }

    /// 是否一张贴图都没有（无本机 UI 资产环境的程序化皮肤分支）。
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 消费集合，按 [`HUD_SKIN_SLOTS`] 稳定顺序产出 `(槽名, 贴图)`。
    pub fn into_entries(self) -> Vec<(&'static str, RgbaImage)> {
        let mut images = self;
        HUD_SKIN_SLOTS
            .iter()
            .filter_map(|(slot, _)| images.take(slot).map(|image| (*slot, image)))
            .collect()
    }

    /// 按槽名搬出贴图（供 [`Self::into_entries`] 逐项搬出，不复制像素）。
    fn take(&mut self, slot: &str) -> Option<RgbaImage> {
        match slot {
            "bottom_tile" => self.bottom_tile.take(),
            "portrait_tile" => self.portrait_tile.take(),
            "command_tile" => self.command_tile.take(),
            "strip_tile" => self.strip_tile.take(),
            "button_border" => self.button_border.take(),
            "portrait_mask" => self.portrait_mask.take(),
            "hp_fill" => self.hp_fill.take(),
            "mana_fill" => self.mana_fill.take(),
            "icon_gold" => self.icon_gold.take(),
            "icon_lumber" => self.icon_lumber.take(),
            "icon_supply" => self.icon_supply.take(),
            "clock_frame" => self.clock_frame.take(),
            "clock_sky" => self.clock_sky.take(),
            _ => self.icons.remove(slot),
        }
    }
}

/// 按钮槽与固定皮肤槽共用路径表，避免装配和上传分别登记。
pub(crate) fn hud_icon_index(slot: &str) -> Option<usize> {
    HUD_SKIN_SLOTS
        .iter()
        .position(|(name, path)| *name == slot && path.starts_with("ReplaceableTextures/"))
}

/// 从本机 `ui_texture_dir` 逐张读取 HUD 皮肤 PNG。
///
/// 与地表 / 模型资产的「已配置但失败即报错」口径不同，HUD 皮肤是纯装饰：
/// 单张缺失 / 解码失败以英文结构化 `key=value` 日志明确报告并只降级该槽，
/// 其余槽继续加载；全部缺失即完全退化为既有程序化皮肤。MUST NOT 静默、
/// MUST NOT panic、MUST NOT 反写模拟状态。
pub fn load_hud_skin_images(dir: &Path) -> HudSkinImages {
    let mut images = HudSkinImages::default();
    for (slot, relative) in HUD_SKIN_SLOTS {
        let path = if relative.starts_with("ReplaceableTextures/") {
            dir.parent().unwrap_or(dir).join(relative)
        } else {
            dir.join(relative)
        };
        match load_rgba(&path) {
            Ok(image) => {
                images.set(slot, image);
            }
            Err(error) => {
                log::warn!(
                    target: "w3_client",
                    "hud skin image unavailable: slot={} path={} reason=decode_failed error={} scope=presentation_only fallback=procedural_skin",
                    slot,
                    path.display(),
                    error
                );
            }
        }
    }
    log::info!(
        target: "w3_client",
        "hud skin images loaded: loaded={} total={} scope=presentation_only",
        images.len(),
        HUD_SKIN_SLOTS.len()
    );
    images
}

/// 装配错误；错误文本一律英文（CODEBUDDY.md §3）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RealMapError {
    /// 缺 gitignored `config.toml` 或其中缺 `map_dir`。
    MissingConfig { path: PathBuf, key: &'static str },
    /// `config.toml` 无法读取。
    ConfigIo { path: PathBuf, message: String },
    /// 无法识别的模型来源配置。
    InvalidModelSource { path: PathBuf },
    /// 导出目录读取失败（缺失 / 维度或数组长度不符）。
    MapLoad { message: String },
    /// 缩放后的高度场无法生成地形网格。
    Terrain { message: String },
    /// 已配置的贴图资源读取 / 解码失败（不静默回落）。
    Texture { path: PathBuf, message: String },
    /// 可玩装配必需的模型配置键缺失（不静默降级到程序化几何）。
    MissingModelConfig { key: &'static str },
    /// 已配置的模型目录 / 映射表读取失败（不静默回落）。
    Model { path: PathBuf, message: String },
}

impl std::fmt::Display for RealMapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingConfig { path, key } => {
                write!(f, "missing {key} in {}", path.display())
            }
            Self::ConfigIo { path, message } => {
                write!(f, "cannot read {}: {message}", path.display())
            }
            Self::InvalidModelSource { path } => write!(
                f,
                "unsupported models_source in {}: expected project or godot-static",
                path.display()
            ),
            Self::MapLoad { message } => write!(f, "cannot load exported map: {message}"),
            Self::Terrain { message } => write!(f, "cannot build terrain: {message}"),
            Self::Texture { path, message } => {
                write!(f, "cannot decode {}: {message}", path.display())
            }
            Self::MissingModelConfig { key } => write!(
                f,
                "missing required model config: key={key} reason=playable_assets_required fallback=none"
            ),
            Self::Model { path, message } => {
                write!(f, "cannot load models at {}: {message}", path.display())
            }
        }
    }
}

impl std::error::Error for RealMapError {}

/// 极简解析 gitignored `config.toml` 的 `key = "value"` 行，忽略注释与未知键。
/// 不引入 toml 依赖；只识别地图、地表、小地图、模型、水贴图、界面贴图、
/// FDF 明文与字体等目录键（含模型来源声明）。后两个为 M8 可选键，缺失时
/// 以英文结构化日志明确报告降级，不静默回落合成默认（设计 D5）。
pub fn load_paths(config_path: &Path) -> Result<RealMapPaths, RealMapError> {
    let text = std::fs::read_to_string(config_path).map_err(|error| RealMapError::ConfigIo {
        path: config_path.to_path_buf(),
        message: error.to_string(),
    })?;
    let mut map_dir = None;
    let mut tileset_table = None;
    let mut minimap_image = None;
    let mut tileset_dir = None;
    let mut models_dir = None;
    let mut models_source = Wc3ModelSource::Project;
    let mut slk_dir = None;
    let mut water_texture = None;
    let mut ui_texture_dir = None;
    let mut fdf_dir = None;
    let mut fonts_dir = None;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_matches('"').trim_matches('\'');
        if value.is_empty() {
            continue;
        }
        match key.trim() {
            "map_dir" => map_dir = Some(PathBuf::from(value)),
            "tileset_table" => tileset_table = Some(PathBuf::from(value)),
            "minimap_image" => minimap_image = Some(PathBuf::from(value)),
            "tileset_dir" => tileset_dir = Some(PathBuf::from(value)),
            "models_dir" => models_dir = Some(PathBuf::from(value)),
            "models_source" => {
                models_source = match value {
                    "project" => Wc3ModelSource::Project,
                    "godot-static" => Wc3ModelSource::GodotStatic,
                    _ => {
                        return Err(RealMapError::InvalidModelSource {
                            path: config_path.to_path_buf(),
                        });
                    }
                }
            }
            "slk_dir" => slk_dir = Some(PathBuf::from(value)),
            "water_texture" => water_texture = Some(PathBuf::from(value)),
            "ui_texture_dir" => ui_texture_dir = Some(PathBuf::from(value)),
            "fdf_dir" => fdf_dir = Some(PathBuf::from(value)),
            "fonts_dir" => fonts_dir = Some(PathBuf::from(value)),
            _ => {}
        }
    }
    if fdf_dir.is_none() {
        log::error!(
            target: "w3_client",
            "fdf config key missing: key=fdf_dir scope=presentation_only action=skip_fdf_layout hint=\"set fdf_dir in config.toml and run w3-export --fdf-dir\""
        );
    }
    if fonts_dir.is_none() {
        log::error!(
            target: "w3_client",
            "font config key missing: key=fonts_dir scope=presentation_only action=skip_cjk_text hint=\"set fonts_dir in config.toml and run w3-export --fonts-dir\""
        );
    }
    let map_dir = map_dir.ok_or_else(|| RealMapError::MissingConfig {
        path: config_path.to_path_buf(),
        key: "map_dir",
    })?;
    Ok(RealMapPaths {
        map_dir,
        tileset_table,
        minimap_image,
        tileset_dir,
        models_dir,
        models_source,
        slk_dir,
        water_texture,
        ui_texture_dir,
        fdf_dir,
        fonts_dir,
    })
}

/// 把导出高度场缩放到玩法世界尺度；网格拓扑与所有索引数组保持不变。
///
/// 只缩放几何量（`tileSize` / `centerOffset` / `heights` / `waterHeights`），
/// 地表 / 悬崖 / 层高 / 变体 / 标记位都是索引或层号，不能缩放。
fn scale_heightfield(source: &TerrainHeightfield) -> TerrainHeightfield {
    let mut scaled = source.clone();
    scaled.tile_size = Some(WORLD_TILE_SIZE);
    scaled.center_offset = scaled.center_offset.map(|offset| CenterOffset {
        x: offset.x * WORLD_SCALE,
        y: offset.y * WORLD_SCALE,
    });
    for height in &mut scaled.heights {
        *height *= WORLD_SCALE;
    }
    for water in &mut scaled.water_heights {
        *water *= WORLD_SCALE;
    }
    scaled
}

/// 导出单位摆放 → 静态标记（按 FourCC 语义分类）。
fn unit_marker(unit: &UnitPlacement) -> StaticMarker {
    let (shape, color, size) = match unit.type_id.as_str() {
        "ngol" => (StaticShape::GoldMine, GOLD_COLOR, MARKER_SIZE * 1.4),
        // 中立建筑 / 野怪建筑（ntav 酒馆、ngme 地精商店等）。
        id if id.starts_with('n') => (StaticShape::Building, STONE_COLOR, MARKER_SIZE * 1.3),
        // 人族建筑（htow 主城、hbar 兵营等）。
        _ => (StaticShape::Building, STONE_COLOR, MARKER_SIZE * 1.3),
    };
    StaticMarker {
        x: (unit.position.x * WORLD_SCALE) as f32,
        y: (unit.position.y * WORLD_SCALE) as f32,
        size,
        color,
        shape,
    }
}

/// 导出装饰物摆放 → 静态标记；绝大多数是树木，岩石/杂物单独区分。
/// `variation` 做确定性的尺寸变化，不引入随机源。
fn doodad_marker(doodad: &DoodadPlacement) -> StaticMarker {
    let id = doodad.id.as_str();
    let is_rock = id.contains("rk") || id.contains("Rk") || id.contains("Rock");
    let (shape, color) = if is_rock {
        (StaticShape::Rock, ROCK_COLOR)
    } else {
        (StaticShape::Tree, TREE_COLOR)
    };
    let variation = doodad.variation.rem_euclid(3) as f32;
    StaticMarker {
        x: (doodad.position.x * WORLD_SCALE) as f32,
        y: (doodad.position.y * WORLD_SCALE) as f32,
        size: MARKER_SIZE * (0.8 + variation * 0.2),
        color,
        shape,
    }
}

/// 从 `ParsedMap` 装配真实地图（纯函数，便于 CPU 自测）。
pub fn assemble_from(parsed: &ParsedMap) -> Result<RealMap, RealMapError> {
    assemble_map_geometry(parsed, false)
}

fn assemble_map_geometry(parsed: &ParsedMap, dynamic_units: bool) -> Result<RealMap, RealMapError> {
    let scaled = scale_heightfield(&parsed.heightfield);
    let terrain =
        TerrainMesh::from_heightfield(&scaled).map_err(|error| RealMapError::Terrain {
            message: format!("{error:?}"),
        })?;

    let mut markers = Vec::with_capacity(parsed.units.len() + parsed.doodads.len());
    if !dynamic_units {
        markers.extend(
            parsed
                .units
                .iter()
                .filter(|unit| unit.type_id != START_LOCATION_ID)
                .map(unit_marker),
        );
    }
    for doodad in &parsed.doodads {
        markers.push(doodad_marker(doodad));
    }
    Ok(RealMap {
        terrain,
        markers,
        terrain_tiles: None,
        minimap_image: None,
        static_model_vertices: Vec::new(),
        billboard_node_groups: Vec::new(),
        entity_models: BTreeMap::new(),
        textures: TextureArray {
            size: w3_content::TEXTURE_LAYER_SIZE,
            layer_count: 0,
            pixels: Vec::new(),
        },
        texture_builder: TextureArrayBuilder::default(),
        terrain_texture_layers: None,
        hud_skin_images: HudSkinImages::default(),
        minimap_icon_specs: crate::minimap_raster::icon_specs(parsed),
        model_stats: ModelStats::default(),
    })
}

/// 装配产物：真实地形网格 + 静态摆放 + 真实模型（全部为表现层数据）。
#[derive(Clone, Debug)]
pub struct RealMap {
    pub terrain: TerrainMesh,
    pub markers: Vec<StaticMarker>,
    /// 真实地表 tileset 贴图的 CPU 副本（6 层 RGBA8）；`None` 回退调色板。
    /// 纯表现层数据，MUST NOT 进入权威状态 / 状态哈希 / 快照。
    pub terrain_tiles: Option<Vec<RgbaImage>>,
    /// 真实小地图底图（RGBA8）：`minimap_image` 配置图优先，缺图时由
    /// `minimap_raster` 运行时栅格化 256×256；`None` 显式降级程序化底。
    pub minimap_image: Option<RgbaImage>,
    /// 静态摆放的真实 glTF 模型（预展开顶点）；空则回退程序化几何。
    pub static_model_vertices: Vec<SceneVertex>,
    /// 静态树 / 装饰物的逐帧 billboard 节点组（pivot + 局部偏移范围）。
    /// 由 [`crate::model_assembly`] 按 `ModelClass::Tree` 既有分类登记，经
    /// `ClientApp` 注入 `Scene` 的每帧只读派生接缝；表现层只读派生数据，
    /// MUST NOT 进权威状态 / 状态哈希 / 快照（ADR 0002）。
    pub billboard_node_groups: Vec<BillboardNodeGroup>,
    /// 动态实体类型键 → 真实烘焙模型。
    pub entity_models: BTreeMap<String, BakedModel>,
    /// 上传 GPU 的统一贴图数组（`texture_2d_array`）；空数组 = 顶点色路径。
    pub textures: TextureArray,
    /// 统一贴图数组构建器（保留 URI 去重映射，供运行期懒烘焙）。
    pub texture_builder: TextureArrayBuilder,
    /// 地形 GPU 平铺贴图层索引；`None` 时地形回退 CPU 顶点色。
    /// 装配层把 6 张 tileset + 1 张水贴图追加到 `textures` 后生成，供
    /// `Scene::set_terrain_texture_layers` 注入，纯表现层数据。
    pub terrain_texture_layers: Option<TerrainTextureLayers>,
    /// 本机自研导出的 HUD 皮肤贴图（空集合即程序化皮肤）。
    /// 由 `ui_texture_dir` 逐张读取，仓库零资产；交给 `ClientApp` 上传成
    /// egui `TextureHandle` 后只读绘制，MUST NOT 进权威状态 / 哈希 / 快照。
    pub hud_skin_images: HudSkinImages,
    /// 小地图静态图标规格（世界单位，装配期从 `units.yaml` 派生）。
    /// 归一化由 `ClientApp` 用与单位点 / 视口框同一 `minimap_axis` 完成。
    pub minimap_icon_specs: Vec<crate::minimap_raster::MinimapIconSpec>,
    /// 模型装配统计（只读诊断）。
    pub model_stats: ModelStats,
}

/// 在给定 `ParsedMap` 上注入本机资产（地表 / 水面贴图、小地图、真实 glTF
/// 模型、GPU 平铺贴图层）。
///
/// 与 [`assemble_from`] 的区别：后者是不读文件的纯装配，产物 `textures` 为空
/// 且所有资产字段为 `None`，只适合无本机资产的环境；可玩入口 MUST 走本函数，
/// 否则真 GPU 纹理管线没有贴图可采样，窗口会退化成纯色块。
///
/// 资产路径由 `config.toml` 提供、地图数据由调用方传入，使表现层与权威
/// `inject_map_with_definitions` 共用同一份 `ParsedMap`，不引入第二份地图真值。
/// 装饰性资产（水贴图 / 小地图底图 / HUD 皮肤）未配置时优雅跳过；模型资产
/// 例外：`models_dir` / `slk_dir` 缺省或已配置但读取 / 解码失败 MUST 显式
/// 报错，联机装配还要校验经典开局必需模型键，绝不静默回落成色块 demo。
/// 全部是纯表现层数据，不进权威状态 / 哈希 / 快照。
pub fn assemble_with_assets(
    parsed: &ParsedMap,
    paths: &RealMapPaths,
) -> Result<RealMap, RealMapError> {
    assemble_map_assets(parsed, paths, false)
}

fn assemble_map_assets(
    parsed: &ParsedMap,
    paths: &RealMapPaths,
    dynamic_units: bool,
) -> Result<RealMap, RealMapError> {
    let mut map = assemble_map_geometry(parsed, dynamic_units)?;
    // 多 tileset 地表混合：按当前地图高度场与 `Terrain.yaml` 派生草 / 泥土 /
    // 雪地贴图层集合，按地图切换目录；缺 profile 目录时回落到显式配置。
    let terrain_table = paths
        .tileset_table
        .as_ref()
        .and_then(|path| load_table(path).ok());
    let profile =
        crate::tileset_profile::derive_tileset_profile(&parsed.heightfield, terrain_table.as_ref());
    let textures_root = paths
        .ui_texture_dir
        .as_ref()
        .and_then(|dir| dir.parent())
        .or_else(|| paths.tileset_dir.as_ref().and_then(|dir| dir.parent()))
        .map(std::path::Path::to_path_buf)
        .unwrap_or_default();
    if let Some(dir) = crate::tileset_profile::resolve_tileset_dir(
        &textures_root,
        &profile,
        paths.tileset_dir.as_ref(),
    ) {
        map.terrain_tiles = Some(
            crate::tileset_profile::load_profile_tileset(&dir, &profile).map_err(|error| {
                RealMapError::Texture {
                    path: dir.clone(),
                    message: error,
                }
            })?,
        );
    }
    if let Some(image) = &paths.minimap_image {
        // 第一级来源：`config.toml` 指向的本机合法真实底图优先。
        map.minimap_image = Some(load_rgba(image).map_err(|error| RealMapError::Texture {
            path: image.clone(),
            message: error.to_string(),
        })?);
    } else {
        // 第二级来源（Q3）：缺真图时在 `w3-client` 运行时由高度场 + 地表贴图
        // 栅格化 256×256 真底图，产物只留本机内存、不写磁盘、不入库（ADR 0001）。
        // 栅格化输入缺失时显式以英文结构化日志降级到程序化底，不静默画黑块。
        let raster = match &map.terrain_tiles {
            Some(tiles) => crate::minimap_raster::rasterize_minimap(parsed, tiles),
            None => None,
        };
        if let Some(image) = raster {
            log::info!(
                target: "w3_client",
                "minimap rasterized: source=exported_heightfield_and_tileset scope=presentation_only size=256"
            );
            map.minimap_image = Some(image);
        } else {
            log::warn!(
                target: "w3_client",
                "minimap raster unavailable: reason=missing_tileset_or_heightfield scope=presentation_only fallback=procedural_backdrop"
            );
        }
    }
    // 阶段 3：真实 glTF 模型。两个配置键缺省 MUST 显式报错，不静默降级到
    // 程序化几何（降级后的几何体对玩家无法开局）；已配置但目录读取失败同样报错。
    let Some(models_dir) = paths.models_dir.as_ref() else {
        log::error!(
            target: "w3_client",
            "model config key missing: key=models_dir reason=playable_assets_required fallback=none"
        );
        return Err(RealMapError::MissingModelConfig { key: "models_dir" });
    };
    let Some(slk_dir) = paths.slk_dir.as_ref() else {
        log::error!(
            target: "w3_client",
            "model config key missing: key=slk_dir reason=playable_assets_required fallback=none"
        );
        return Err(RealMapError::MissingModelConfig { key: "slk_dir" });
    };
    let catalog = ModelCatalog::load(models_dir, slk_dir).map_err(|error| RealMapError::Model {
        path: models_dir.clone(),
        message: error.to_string(),
    })?;
    // 装配前先记下经典开局 fourcc 的期望 glTF 路径（catalog 随后被装配消费），
    // 缺键报错时据此给出「该补导哪个 glTF」的可操作诊断。
    let expected_opening_gltf: Vec<(&'static str, Option<PathBuf>)> = opening_model_ids()
        .map(|fourcc| (fourcc, catalog.resolve_unit(fourcc)))
        .collect();
    let assembled: AssembledModels = assemble_models(
        parsed,
        &map.terrain,
        catalog,
        dynamic_units,
        paths.models_source,
    );
    map.static_model_vertices = assembled.static_vertices;
    map.billboard_node_groups = assembled.billboard_node_groups;
    map.textures = assembled.textures;
    map.texture_builder = assembled.texture_builder;
    map.model_stats = assembled.stats;
    let failures = assembled.failures;
    map.entity_models = assembled.entity_models;
    // 联机入口 MUST 在装配期就覆盖经典开局必需模型键，不等到
    // `bind_classic_opening_entities` 才抛无从排查的缺键错误。
    if dynamic_units {
        validate_classic_opening_models(
            &map.entity_models,
            &expected_opening_gltf,
            &failures,
            models_dir,
        )?;
    }
    // 阶段 4（真 GPU 纹理管线）：把地表 tileset 与水面贴图追加到统一
    // `texture_2d_array`。模型顶点已引用 `textures` 的前 N 层，`push_image`
    // 从 `layer_count` 起追加，层索引不冲突。地形据此走 GPU 逐像素平铺采样，
    // 消除 CPU 顶点色的纯色块 / 浅蓝平板。缺 tileset 时不设置 layers，地形
    // 优雅回退 CPU 顶点色（CI / 无本机资产）。
    if let Some(tiles) = &map.terrain_tiles {
        // 地表 / 水面贴图 MUST 与模型贴图共用同一个 `TextureArrayBuilder`，
        // 否则后续追加腐地贴图时重建数组会丢掉地表层、让全图误采样腐地。
        let mut ground = [-1.0f32; 6];
        let builder = &mut map.texture_builder;
        for (index, image) in tiles.iter().take(6).enumerate() {
            let layer = builder.push(&format!("@terrain/{}", profile.layers[index]), image);
            if layer != builder.layer_count() - 1 {
                return Err(RealMapError::Texture {
                    path: PathBuf::from(&profile.layers[index]),
                    message: "terrain texture layer exhausted".into(),
                });
            }
            ground[index] = layer as f32;
        }
        let water = match &paths.water_texture {
            Some(path) => {
                let image = load_rgba(path).map_err(|error| RealMapError::Texture {
                    path: path.clone(),
                    message: error.to_string(),
                })?;
                let layer = builder.push(&format!("@terrain/water/{}", path.display()), &image);
                if layer != builder.layer_count() - 1 {
                    return Err(RealMapError::Texture {
                        path: path.clone(),
                        message: "water texture layer exhausted".into(),
                    });
                }
                layer as f32
            }
            // 未配置水贴图：water 置负，水顶点回退半透明纯色，不阻断装配。
            None => -1.0,
        };
        map.textures = builder.build();
        map.terrain_texture_layers = Some(TerrainTextureLayers { ground, water });
    }
    // 皮肤是纯装饰：逐张装载、逐项失败仅降级对应槽，不阻断地形 / 模型装配。
    if let Some(dir) = &paths.ui_texture_dir {
        map.hud_skin_images = load_hud_skin_images(dir);
    }
    Ok(map)
}

/// 错误文本里最多逐条列出的模型加载失败数（其余以计数汇总）。
const MAX_REPORTED_MODEL_FAILURES: usize = 16;

/// 经典开局必需的非空 FourCC，取自 `w3_app::real_melee::OPENING_IDS`。
fn opening_model_ids() -> impl Iterator<Item = &'static str> {
    w3_app::real_melee::OPENING_IDS
        .into_iter()
        .flatten()
        .filter(|id| !id.is_empty())
}

/// 联机装配期校验经典开局必需模型键；缺任一键即返回 [`RealMapError::Model`]。
///
/// 错误文本（英文、结构化 `key=value`）同时给出缺失的 `map-unit:*` 键与
/// fourcc、由 `ModelCatalog::resolve_unit` 得到的期望 glTF 路径（解析不到时
/// 指明 `Units/unitUI.yaml` 缺 id 或 `models_dir` 下无对应 glTF）、模型加载
/// 失败明细（glTF 路径 + 具体错误，含缺哪张贴图）与补导提示，便于一眼看出
/// 要补导哪个资源。纯表现层诊断，不进权威状态 / 哈希 / 快照。
fn validate_classic_opening_models(
    entity_models: &BTreeMap<String, BakedModel>,
    expected: &[(&'static str, Option<PathBuf>)],
    failures: &[(PathBuf, String)],
    models_dir: &Path,
) -> Result<(), RealMapError> {
    let missing: Vec<(&'static str, String, Option<PathBuf>)> = expected
        .iter()
        .filter(|(fourcc, _)| !entity_models.contains_key(&map_unit_model_key(fourcc)))
        .map(|(fourcc, path)| (*fourcc, map_unit_model_key(fourcc), path.as_ref().cloned()))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    let keys = missing
        .iter()
        .map(|(_, key, _)| key.as_str())
        .collect::<Vec<_>>()
        .join(",");
    let fourccs = missing
        .iter()
        .map(|(fourcc, _, _)| *fourcc)
        .collect::<Vec<_>>()
        .join(",");
    let mut message = format!(
        "reason=missing_opening_models keys={keys} fourccs={fourccs} models_dir={}",
        models_dir.display()
    );
    for (fourcc, key, expected_gltf) in &missing {
        match expected_gltf {
            Some(path) => message.push_str(&format!(
                " expected_gltf fourcc={fourcc} key={key} path={}",
                path.display()
            )),
            None => message.push_str(&format!(
                " expected_gltf fourcc={fourcc} key={key} path=unresolved reason=missing_id_in_Units/unitUI.yaml_or_no_gltf_under_models_dir"
            )),
        }
    }
    // 与缺失键相关的失败明细优先输出，其余沿用装配期稳定顺序；稳定排序无随机源。
    let relevant_paths: BTreeSet<PathBuf> = missing
        .iter()
        .filter_map(|(_, _, path)| path.as_ref().cloned())
        .collect();
    let mut ordered: Vec<&(PathBuf, String)> = failures.iter().collect();
    ordered.sort_by_key(|item| !relevant_paths.contains(&item.0));
    let mut reported = 0usize;
    for (path, error) in ordered {
        if reported >= MAX_REPORTED_MODEL_FAILURES {
            break;
        }
        message.push_str(&format!(
            " model_load_failure path={} error={}",
            path.display(),
            error
        ));
        reported += 1;
    }
    if failures.is_empty() {
        message.push_str(" model_load_failures=none");
    } else if failures.len() > reported {
        message.push_str(&format!(
            " model_load_failures_omitted={}",
            failures.len() - reported
        ));
    }
    message.push_str(
        " hint=\"w3-export --assets-dir <dir> --include <substring>\" fix=reexport_from_local_mpq",
    );
    log::error!(target: "w3_client", "{}", message);
    Err(RealMapError::Model {
        path: models_dir.to_path_buf(),
        message,
    })
}

/// 从本机 `config.toml` 指向的导出目录装配真实地图（含本机资产）。
///
/// 缺配置或导出数据无效时显式返回错误，MUST NOT 静默回落到合成 demo。
pub fn assemble(config_path: &Path) -> Result<(RealMap, RealMapPaths), RealMapError> {
    let paths = load_paths(config_path)?;
    let parsed = w3_content::load_map(&paths.map_dir).map_err(|error| RealMapError::MapLoad {
        message: error.to_string(),
    })?;
    let map = assemble_with_assets(&parsed, &paths)?;
    Ok((map, paths))
}

/// 可玩入口的表现层装配：与权威装配共用调用方的 `ParsedMap`，只从本机
/// `config.toml` 读取资产路径。
///
/// 未配置、配置不可读或缺少 war3 导出资产时一律以英文结构化错误显式返回，
/// 由调用方报错便于排查具体缺哪个资源；MUST NOT 静默回退 [`assemble_from`]
/// 的程序化顶点色几何（降级后的几何体对玩家无法开局）。
pub fn assemble_for_playable(
    parsed: &ParsedMap,
    config_path: &Path,
) -> Result<RealMap, RealMapError> {
    assemble_playable_map(parsed, config_path, false)
}

/// 联机地图单位已进入首帧实体流，静态几何只装配装饰物。
pub fn assemble_for_lan(parsed: &ParsedMap, config_path: &Path) -> Result<RealMap, RealMapError> {
    assemble_playable_map(parsed, config_path, true)
}

fn assemble_playable_map(
    parsed: &ParsedMap,
    config_path: &Path,
    dynamic_units: bool,
) -> Result<RealMap, RealMapError> {
    let paths = match load_paths(config_path) {
        Ok(paths) => paths,
        Err(error) => {
            log::error!(
                target: "w3_client",
                "local assets unavailable: path={} error={} reason=config_required fallback=none",
                config_path.display(),
                error
            );
            return Err(error);
        }
    };
    assemble_map_assets(parsed, &paths, dynamic_units)
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3_content::{DoodadsFile, Position3, UnitsFile};

    /// 构造一份模拟真实导出 schema 的合成 fixture（不读本机资产）。
    fn fixture() -> ParsedMap {
        let width = 5usize;
        let height = 3usize;
        let count = width * height;
        ParsedMap {
            heightfield: TerrainHeightfield {
                tilepoint_width: width,
                tilepoint_height: height,
                map_width: width - 1,
                map_height: height - 1,
                center_offset: Some(CenterOffset {
                    x: -8192.0,
                    y: -6144.0,
                }),
                main_tileset: Some("L".to_string()),
                main_tileset_name: Some("Lordaeron Summer".to_string()),
                ground_tilesets: vec![
                    "Ldrt".into(),
                    "Ldro".into(),
                    "Ldrg".into(),
                    "Lrok".into(),
                    "Lgrs".into(),
                    "Lgrd".into(),
                ],
                cliff_tilesets: vec!["CLdi".into(), "CLgr".into()],
                tile_size: Some(EXPORT_TILE_SIZE),
                heights: vec![226.0; count],
                ground_textures: (0..count).map(|i| (i % 6) as i64).collect(),
                ground_variations: vec![0; count],
                cliff_textures: vec![15; count],
                cliff_variations: vec![0; count],
                layer_heights: vec![4; count],
                water_heights: vec![384.0; count],
                flags_packed: vec![17; count],
            },
            units: UnitsFile {
                format_version: 1,
                subversion: 0,
                count: 3,
                units: vec![
                    UnitPlacement {
                        type_id: "ngol".to_string(),
                        variation: 0,
                        position: Position3 {
                            x: -5632.0,
                            y: 3584.0,
                            z: 574.25,
                        },
                        angle: 0.0,
                        owner: 15,
                        flags: 2,
                        creation_number: 0,
                    },
                    UnitPlacement {
                        type_id: "sloc".to_string(),
                        variation: 0,
                        position: Position3 {
                            x: 4096.0,
                            y: -2048.0,
                            z: 512.0,
                        },
                        angle: 0.0,
                        owner: 0,
                        flags: 2,
                        creation_number: 1,
                    },
                    UnitPlacement {
                        type_id: "ntav".to_string(),
                        variation: 0,
                        position: Position3 {
                            x: 0.0,
                            y: 0.0,
                            z: 512.0,
                        },
                        angle: 0.0,
                        owner: 15,
                        flags: 2,
                        creation_number: 2,
                    },
                ],
            }
            .units,
            doodads: DoodadsFile {
                format_version: 1,
                subversion: 0,
                count: 2,
                doodads: vec![
                    DoodadPlacement {
                        id: "LTlt".to_string(),
                        variation: 5,
                        position: Position3 {
                            x: -5824.0,
                            y: 4416.0,
                            z: 538.0,
                        },
                        angle: 0.0,
                        flags: 2,
                        life: 100,
                        creation_number: 0,
                    },
                    DoodadPlacement {
                        id: "LRrk".to_string(),
                        variation: 0,
                        position: Position3 {
                            x: 1024.0,
                            y: 1024.0,
                            z: 512.0,
                        },
                        angle: 0.0,
                        flags: 2,
                        life: 100,
                        creation_number: 1,
                    },
                ],
            }
            .doodads,
        }
    }

    #[test]
    fn assemble_preserves_topology_and_scales_geometry() {
        let map = assemble_from(&fixture()).expect("fixture assembles");
        assert_eq!(map.terrain.vertices.len(), 15);
        assert_eq!(map.markers.len(), 4);
        // 缩放后瓦片边长与玩法世界对齐。
        assert!((map.terrain.cell_size - WORLD_TILE_SIZE as f32).abs() < 1.0e-6);
        // 高度按缩放比变换，索引数组保持原值。
        let expected = (226.0 * WORLD_SCALE) as f32;
        assert!((map.terrain.vertices[0].position[2] - expected).abs() < 1.0e-3);
        assert_eq!(map.terrain.vertices[0].surface, 0.0);
        // 静态摆放坐标同步缩放，且分类正确。
        assert!(map.markers.iter().any(|m| m.shape == StaticShape::GoldMine));
        assert!(
            !map.markers
                .iter()
                .any(|m| m.shape == StaticShape::StartLocation)
        );
        let lan = assemble_map_geometry(&fixture(), true).unwrap();
        assert_eq!(lan.markers.len(), 2);
        assert!(
            lan.markers
                .iter()
                .all(|m| matches!(m.shape, StaticShape::Tree | StaticShape::Rock))
        );
        assert!(map.markers.iter().any(|m| m.shape == StaticShape::Building));
        assert!(map.markers.iter().any(|m| m.shape == StaticShape::Tree));
        assert!(map.markers.iter().any(|m| m.shape == StaticShape::Rock));
        let gold = map
            .markers
            .iter()
            .find(|m| m.shape == StaticShape::GoldMine)
            .unwrap();
        assert!((gold.x - (-5632.0 * WORLD_SCALE) as f32).abs() < 1.0e-3);
    }

    #[test]
    fn assemble_is_deterministic() {
        let a = assemble_from(&fixture()).unwrap();
        let b = assemble_from(&fixture()).unwrap();
        assert_eq!(a.terrain.vertices, b.terrain.vertices);
        assert_eq!(a.markers, b.markers);
    }

    #[test]
    fn load_paths_parses_keys_and_skips_comments() {
        let dir = std::env::temp_dir().join("w3_real_map_config_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        std::fs::write(
            &path,
            "# local export paths\nmap_dir = \"C:/maps/echoisles\"\ntileset_table = 'C:/slk/Terrain.yaml'\ntileset_dir = 'C:/converted/LordaeronSummer'\nwater_texture = 'C:/converted/Water/A_Water00.png'\nui_texture_dir = 'C:/converted/UI'\nfdf_dir = 'C:/converted/ui'\nfonts_dir = 'C:/converted/fonts'\nmodels_dir = 'C:/converted'\nslk_dir = 'C:/slk'\nunknown = 1\n",
        )
        .unwrap();
        let paths = load_paths(&path).unwrap();
        assert_eq!(paths.map_dir, PathBuf::from("C:/maps/echoisles"));
        assert_eq!(
            paths.tileset_table,
            Some(PathBuf::from("C:/slk/Terrain.yaml"))
        );
        assert_eq!(
            paths.tileset_dir,
            Some(PathBuf::from("C:/converted/LordaeronSummer"))
        );
        assert_eq!(
            paths.water_texture,
            Some(PathBuf::from("C:/converted/Water/A_Water00.png"))
        );
        assert_eq!(paths.models_dir, Some(PathBuf::from("C:/converted")));
        assert_eq!(paths.slk_dir, Some(PathBuf::from("C:/slk")));
        assert_eq!(paths.ui_texture_dir, Some(PathBuf::from("C:/converted/UI")));
        assert_eq!(paths.fdf_dir, Some(PathBuf::from("C:/converted/ui")));
        assert_eq!(paths.fonts_dir, Some(PathBuf::from("C:/converted/fonts")));
        assert_eq!(paths.minimap_image, None);
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn load_paths_reports_missing_key() {
        let dir = std::env::temp_dir().join("w3_real_map_config_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("empty.toml");
        std::fs::write(&path, "# no map_dir\n").unwrap();
        assert_eq!(
            load_paths(&path),
            Err(RealMapError::MissingConfig {
                path: path.clone(),
                key: "map_dir",
            })
        );
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn assemble_from_has_no_embedded_textures() {
        // 纯装配函数不读任何文件；贴图只由 `assemble_with_assets` 按配置注入。
        // 无本机资产的 CI 走 6 色调色板回退，字段契约必须稳定。
        let map = assemble_from(&fixture()).unwrap();
        assert!(map.terrain_tiles.is_none());
        assert!(map.minimap_image.is_none());
        assert!(map.static_model_vertices.is_empty());
        assert!(map.entity_models.is_empty());
        assert!(map.terrain_texture_layers.is_none());
        assert_eq!(map.textures.layer_count, 0);
    }

    #[test]
    fn assemble_with_assets_requires_model_config_keys() {
        // 资产键全 None 时纯装配仍稳定，但可玩资产装配 MUST 显式报出缺哪个
        // 配置键，不再静默降级成程序化几何。
        let parsed = fixture();
        let mut paths = RealMapPaths {
            map_dir: PathBuf::from("unused"),
            tileset_table: None,
            minimap_image: None,
            tileset_dir: None,
            models_dir: None,
            models_source: Wc3ModelSource::Project,
            slk_dir: None,
            water_texture: None,
            ui_texture_dir: None,
            fdf_dir: None,
            fonts_dir: None,
        };
        let error = assemble_with_assets(&parsed, &paths).unwrap_err();
        assert_eq!(
            error,
            RealMapError::MissingModelConfig { key: "models_dir" }
        );
        paths.models_dir = Some(PathBuf::from("unused_models"));
        let error = assemble_with_assets(&parsed, &paths).unwrap_err();
        assert_eq!(error, RealMapError::MissingModelConfig { key: "slk_dir" });
        // 纯装配字段契约不受影响（旧回退路径确实存在且只给几何体）。
        let pure = assemble_from(&parsed).unwrap();
        assert!(!pure.terrain.vertices.is_empty());
        assert!(pure.entity_models.is_empty());
        assert_eq!(pure.textures.layer_count, 0);
    }

    #[test]
    fn hud_skin_slots_are_unique_stable_and_settable() {
        let slots: std::collections::BTreeSet<&str> =
            HUD_SKIN_SLOTS.iter().map(|(slot, _)| *slot).collect();
        assert_eq!(slots.len(), HUD_SKIN_SLOTS.len());
        assert_eq!(HUD_SKIN_SLOTS.len(), 31);
        assert!(
            HUD_SKIN_SLOTS
                .iter()
                .all(|(_, path)| path.ends_with(".png"))
        );
        let mut images = HudSkinImages::default();
        assert!(images.is_empty());
        for (slot, _) in HUD_SKIN_SLOTS {
            assert!(images.get(slot).is_none());
            assert!(images.set(
                slot,
                RgbaImage {
                    width: 1,
                    height: 1,
                    pixels: vec![1, 2, 3, 4],
                }
            ));
            assert!(images.get(slot).is_some());
        }
        assert_eq!(images.len(), HUD_SKIN_SLOTS.len());
        assert!(!images.set(
            "unknown",
            RgbaImage {
                width: 1,
                height: 1,
                pixels: vec![0; 4],
            }
        ));
        let entries = images.clone().into_entries();
        assert_eq!(entries.len(), HUD_SKIN_SLOTS.len());
        assert_eq!(entries[0].0, HUD_SKIN_SLOTS[0].0);
        assert_eq!(entries[11].0, HUD_SKIN_SLOTS[11].0);
    }

    #[test]
    fn missing_hud_skin_directory_degrades_without_panic() {
        // 不存在的目录：逐项显式降级，返回空集合，装配不中断（无本机资产环境）。
        let dir = std::env::temp_dir().join("w3_client_missing_ui_skin_dir");
        let images = load_hud_skin_images(&dir);
        assert!(images.is_empty());
        let parsed = fixture();
        let mut paths = RealMapPaths {
            map_dir: PathBuf::from("unused"),
            tileset_table: None,
            minimap_image: None,
            tileset_dir: None,
            models_dir: None,
            models_source: Wc3ModelSource::Project,
            slk_dir: None,
            water_texture: None,
            ui_texture_dir: Some(dir),
            fdf_dir: None,
            fonts_dir: None,
        };
        // 皮肤自身逐项降级；资产装配仍按新口径对缺模型配置键显式报错，
        // 不因皮肤目录存在而静默走几何降级。
        let error = assemble_with_assets(&parsed, &paths).unwrap_err();
        assert_eq!(
            error,
            RealMapError::MissingModelConfig { key: "models_dir" }
        );
        paths.ui_texture_dir = None;
        let pure = assemble_from(&parsed).unwrap();
        assert!(pure.hud_skin_images.is_empty());
        assert!(pure.entity_models.is_empty());
    }

    /// 可操作错误判据：必须同时给出缺失键 / fourcc / 期望 glTF 路径 /
    /// 模型加载失败明细与补导提示。
    fn opening_model_error_is_actionable(text: &str) -> bool {
        [
            "reason=missing_opening_models",
            "key=map-unit:htow",
            "fourcc=htow",
            "TownHall.gltf",
            "model_load_failure",
            "w3-export --assets-dir",
            "--include",
        ]
        .iter()
        .all(|token| text.contains(token))
    }

    #[test]
    fn playable_assembly_reports_config_failure_without_geometry_fallback() {
        let parsed = fixture();
        let missing = std::env::temp_dir()
            .join("w3_client_missing_playable_config")
            .join("config.toml");
        // 几何装配本身可成功但只给不可玩的几何体：旧实现的静默降级会返回 Ok。
        let geometry = assemble_from(&parsed).unwrap();
        assert!(!geometry.terrain.vertices.is_empty());
        assert!(geometry.entity_models.is_empty());
        let entries: [fn(&ParsedMap, &Path) -> Result<RealMap, RealMapError>; 2] =
            [assemble_for_playable, assemble_for_lan];
        for entry in entries {
            let error = entry(&parsed, &missing).unwrap_err();
            assert!(
                matches!(error, RealMapError::ConfigIo { .. }),
                "reason=config_error_must_propagate error={error}"
            );
        }
    }

    #[test]
    fn missing_opening_models_report_fourcc_gltf_path_and_failure_detail() {
        let dir = std::env::temp_dir().join(format!(
            "w3_client_opening_model_diag_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let models_dir = dir.join("models");
        let slk_dir = dir.join("tables");
        std::fs::create_dir_all(slk_dir.join("Units")).unwrap();
        std::fs::create_dir_all(slk_dir.join("Doodads")).unwrap();
        std::fs::create_dir_all(models_dir.join("Buildings/Human/TownHall")).unwrap();
        std::fs::write(
            slk_dir.join("Units/unitUI.yaml"),
            r#"{"records":[{"unitUIID":"htow","file":"Buildings/Human/TownHall/TownHall"}]}"#,
        )
        .unwrap();
        std::fs::write(slk_dir.join("Doodads/Doodads.yaml"), r#"{"records":[]}"#).unwrap();
        // 只导出 glTF、未导出其引用的贴图：对应真实案例中 TownHall.gltf 缺
        // Textures/*.png 的情形；内容故意非法以便 CPU 测试稳定复现加载失败。
        let gltf = models_dir.join("Buildings/Human/TownHall/TownHall.gltf");
        std::fs::write(&gltf, "not-json").unwrap();
        let paths = RealMapPaths {
            map_dir: PathBuf::from("unused"),
            tileset_table: None,
            minimap_image: None,
            tileset_dir: None,
            models_dir: Some(models_dir.clone()),
            models_source: Wc3ModelSource::Project,
            slk_dir: Some(slk_dir),
            water_texture: None,
            ui_texture_dir: None,
            fdf_dir: None,
            fonts_dir: None,
        };
        let error = assemble_map_assets(&fixture(), &paths, true).unwrap_err();
        let text = error.to_string();
        assert!(
            matches!(error, RealMapError::Model { .. }),
            "reason=model_error_required error={text}"
        );
        assert!(
            opening_model_error_is_actionable(&text),
            "reason=actionable_error_required error={text}"
        );
        assert!(
            text.contains(&gltf.display().to_string()),
            "reason=expected_gltf_path_required error={text}"
        );
        // 形态①元断言：旧静默降级 / 旧绑定错误文本必失败，判据不是恒真。
        // 拼接而非字面量，避免反例自身在源码里重现旧降级标记。
        let legacy = concat!(
            "local assets unavailable: error=missing fallback=",
            "vertex_color"
        );
        assert!(!opening_model_error_is_actionable(legacy));
        assert!(!opening_model_error_is_actionable(
            "opening binding: reason=missing_or_mismatched_model key=htow"
        ));
        // 非联机装配（dynamic_units=false）不校验开局键，既有烘焙语义零改动。
        assert!(assemble_map_assets(&fixture(), &paths, false).is_ok());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
