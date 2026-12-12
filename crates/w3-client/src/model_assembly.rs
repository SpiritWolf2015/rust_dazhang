//! 真实模型装配：把导出地图的摆放与动态实体类型键解析成表现层顶点。
//!
//! 阶段 4（真 GPU 纹理管线）：[`w3_content::ModelCatalog`] 把 `typeId` /
//! `doodadID` 映射到本机 glTF，`w3_content::load_gltf` 读网格 + PNG 贴图，
//! 贴图按 URI 去重收集进 [`w3_content::TextureArrayBuilder`] 得到统一数组纹理；
//! `w3_render::bake_model_with_layers` 把网格烘焙成带 UV / 层 / alpha 模式的
//! 三角形，再按摆放位姿展开成 [`SceneVertex`]。全部是**纯表现层派生数据**，
//! MUST NOT 进入权威状态、状态哈希或快照（ADR 0002）。
//!
//! - 静态摆放（2588 个）：按 `WORLD_SCALE` 缩放到玩法世界、贴地、套用导出
//!   `angle`，预展开成一份静态顶点流，装配一次后由 `Scene` 逐帧拼接。
//! - 动态实体：`ENTITY_MODEL_FILES` 的类型键烘焙成 `BakedModel`，按实例位姿
//!   每帧展开。
//! - 同一 glTF 只解码一次（树占 1588 个摆放），用 `BTreeMap` 缓存保证稳定顺序。
//! - 缺失 / 损坏的单个模型只记英文警告并跳过该摆放，其余照常；不静默冒充成功。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use w3_content::{
    ENTITY_MODEL_FILES, ModelCatalog, ModelClass, ParsedMap, TextureArray, TextureArrayBuilder,
    load_gltf, load_gltf_seasonal,
};
use w3_render::model_geometry::ROCK_DISPLAY_SCALE;
use w3_render::{
    BakedModel, MODEL_DISPLAY_SCALE, ModelTransform, SceneVertex, TerrainMesh,
    bake_model_with_layers, expand_model,
};

use crate::melee::lan_start::START_LOCATION_ID;
use crate::real_map::WORLD_SCALE;

/// 静态模型顶点预算上限（防御异常导出导致内存 / 上传爆炸；纯表现层参数）。
const MAX_STATIC_MODEL_VERTICES: usize = 3_000_000;
/// 单个摆放烘焙模型的最大三角形数（超出跳过，防御异常资产）。
const MAX_TRIANGLES_PER_MODEL: usize = 20_000;

/// 装配统计（只读诊断，供日志与验收）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModelStats {
    /// 静态摆放总数。
    pub placements: usize,
    /// 成功解析到真实模型的摆放数。
    pub resolved: usize,
    /// 解析失败 / 无模型而跳过的摆放数。
    pub skipped: usize,
    /// 静态真实模型预展开顶点数。
    pub static_vertices: usize,
    /// 烘焙的动态实体模型数。
    pub entity_models: usize,
    /// 命中缓存（未重复解码）的次数。
    pub cache_hits: usize,
    /// 因顶点预算被截断的摆放数。
    pub budget_truncated: usize,
    /// 收集到的统一数组纹理层数（供日志与验收）。
    pub texture_layers: u32,
}

/// 装配产物：静态顶点流 + 动态实体模型库 + 统一贴图数组 + 统计。
#[derive(Clone, Debug)]
pub struct AssembledModels {
    pub static_vertices: Vec<SceneVertex>,
    pub entity_models: BTreeMap<String, BakedModel>,
    /// 上传 GPU 的 `texture_2d_array` 数据。
    pub textures: TextureArray,
    pub stats: ModelStats,
}

/// `doodadID` → 语义类别，用于 `file` 缺失时兜底到同类真实模型。
/// 与 `real_map::doodad_marker` 的树 / 岩石分类保持一致，并补足植物 / 水体。
fn doodad_class(id: &str) -> ModelClass {
    if id.starts_with("LT") || id.contains("Tree") {
        return ModelClass::Tree;
    }
    if id.contains("rk") || id.contains("Rk") || id.contains("Rock") {
        return ModelClass::Rock;
    }
    // 水体 / 水生装饰物（前缀含 W 的类别码或 Water 语义）。
    if id.starts_with("ZW") || id.starts_with("NW") || id.starts_with("AW") || id.starts_with("IW")
    {
        return ModelClass::Water;
    }
    ModelClass::Plant
}

/// 单位 `typeId` → 语义类别（建筑 / 单位 / 金矿 / 起始点）。
fn unit_class(type_id: &str) -> ModelClass {
    match type_id {
        "sloc" => ModelClass::Generic,
        id if id.starts_with('n') || id.starts_with('h') || id.starts_with('o') => {
            ModelClass::Structure
        }
        _ => ModelClass::Unit,
    }
}

/// 静态摆放的表现层尺寸系数（按语义类别选）。
///
/// 只有 `Rock` 类乘 [`ROCK_DISPLAY_SCALE`]，用于压小离开局相机很近、
/// 灰白大块岩石压过主城 + 农民簇的问题；`Tree` 的树冠可见性与
/// `Structure` / `Unit` / `Plant` / `Water` / `Generic` 一律沿用
/// [`MODEL_DISPLAY_SCALE`]。动态单位走 `scene.rs` 的
/// `MODEL_DISPLAY_SCALE × ENTITY_DISPLAY_SCALE`，不受本函数影响。
/// `rock_coefficient` 由调用方传入便于零资产 CPU 回归构造缺陷态，
/// 生产入口恒传编译期常量。纯表现层 `f32` 派生，不进权威状态 /
/// 状态哈希 / 快照（ADR 0002）。
fn display_scale_for_class(class: ModelClass, rock_coefficient: f32) -> f32 {
    if class == ModelClass::Rock {
        MODEL_DISPLAY_SCALE * rock_coefficient
    } else {
        MODEL_DISPLAY_SCALE
    }
}

fn to_model_class(shape: w3_render::StaticShape) -> ModelClass {
    use w3_render::StaticShape;
    match shape {
        StaticShape::Tree => ModelClass::Tree,
        StaticShape::Rock => ModelClass::Rock,
        StaticShape::GoldMine | StaticShape::Building => ModelClass::Structure,
        StaticShape::StartLocation | StaticShape::Generic => ModelClass::Generic,
    }
}

/// 把导出的 `angle`（弧度）转成表现层 yaw；非有限值退化为 0。
fn to_yaw(angle: f64) -> f32 {
    if angle.is_finite() { angle as f32 } else { 0.0 }
}

/// 摆放的世界坐标（缩放到玩法世界 + 贴地）。
fn placement_origin(position: &w3_content::Position3, terrain: &TerrainMesh) -> [f32; 3] {
    let x = (position.x * WORLD_SCALE) as f32;
    let z = (position.y * WORLD_SCALE) as f32;
    let y = terrain.height_at_world(x, z);
    [x, y, z]
}

struct ModelCache {
    catalog: ModelCatalog,
    baked: BTreeMap<PathBuf, BakedModel>,
    /// 统一贴图数组构建器：加载模型时按 URI 去重登记贴图并分配层。
    textures: TextureArrayBuilder,
    /// 地图 `mainTilesetName`（如 "Lordaeron Summer"），用于可替换树贴图季节
    /// 重定向。`None` 时走中立 `load_gltf`。纯表现层，不进权威状态 / 哈希。
    tileset_name: Option<String>,
    hits: usize,
}

impl ModelCache {
    fn new(catalog: ModelCatalog, tileset_name: Option<String>) -> Self {
        Self {
            catalog,
            baked: BTreeMap::new(),
            textures: TextureArrayBuilder::default(),
            tileset_name,
            hits: 0,
        }
    }

    fn texture_layers(&self) -> u32 {
        self.textures.layer_count()
    }

    fn build_textures(&self) -> TextureArray {
        self.textures.build()
    }

    /// 按 glTF 路径取烘焙模型（带缓存）；失败返回 `None` 并记录英文警告。
    fn get(&mut self, path: &Path) -> Option<&BakedModel> {
        if self.baked.contains_key(path) {
            self.hits += 1;
            return self.baked.get(path);
        }
        let loaded = match &self.tileset_name {
            Some(tileset) => load_gltf_seasonal(path, tileset),
            None => load_gltf(path),
        };
        let mesh = match loaded {
            Ok(mesh) => mesh,
            Err(error) => {
                log::warn!(
                    target: "w3_client",
                    "model skipped: path={} error={}",
                    path.display(),
                    error
                );
                return None;
            }
        };
        // 为每个子网格登记贴图 URI → 层；无贴图 / 无 URI 的子网格回退顶点色。
        let layers: Vec<f32> = mesh
            .submeshes
            .iter()
            .map(|sub| match (&sub.texture_uri, &sub.texture) {
                (Some(uri), Some(image)) => self.textures.push(uri, image) as f32,
                _ => -1.0,
            })
            .collect();
        let baked = bake_model_with_layers(&mesh, &layers);
        if baked.is_empty() {
            log::warn!(
                target: "w3_client",
                "model skipped: path={} reason=empty_mesh",
                path.display()
            );
            return None;
        }
        if baked.triangle_count() > MAX_TRIANGLES_PER_MODEL {
            log::warn!(
                target: "w3_client",
                "model skipped: path={} reason=too_many_triangles count={}",
                path.display(),
                baked.triangle_count()
            );
            return None;
        }
        self.baked.insert(path.to_path_buf(), baked);
        self.baked.get(path)
    }
}

/// 静态树 billboard 组绕水平轴后仰的角度（度）。
///
/// 导出 glTF 的树冠是 bind pose 的竖直面片，斜俯视下竖直高度按 `cos(俯角)`
/// 压缩成地面圆斑；经典 WC3 靠面向相机的 billboard 让面片正对视线，屏幕上
/// 保持竖直树形。把面片绕相机右轴后仰「相机俯角」，即可让局部 +Y 对齐
/// 相机 up、面片法线对齐视线。角度由 `w3_render::CAMERA_OPENING_PITCH_DEGREES`
/// 同源派生，纯表现层 `[待核]` 参数、不进权威状态 / 哈希 / 快照。
const TREE_BILLBOARD_TILT_DEGREES: f32 = 56.0;

/// 绕单位轴旋转向量（罗德里格公式），只作用于表现层顶点。
fn rotate_about_axis(v: [f32; 3], axis: [f32; 3], sin: f32, cos: f32) -> [f32; 3] {
    let cross = [
        axis[1] * v[2] - axis[2] * v[1],
        axis[2] * v[0] - axis[0] * v[2],
        axis[0] * v[1] - axis[1] * v[0],
    ];
    let dot = axis[0] * v[0] + axis[1] * v[1] + axis[2] * v[2];
    let k = dot * (1.0 - cos);
    [
        v[0] * cos + cross[0] * sin + axis[0] * k,
        v[1] * cos + cross[1] * sin + axis[1] * k,
        v[2] * cos + cross[2] * sin + axis[2] * k,
    ]
}

/// 把一组已展开的树冠顶点绕摆放原点后仰，使面片正对开局相机。
///
/// 轴为相机右方向 `[-sin(方位), 0, cos(方位)]`，Angle 为俯角；法线同步旋转
/// 保证光照方向不失真。以地面摆放原点为旋转中心，贴地根部位移最小。
/// 只改 `SceneVertex` 的位置 / 法线，不改 UV / 层 / 模式 / 顶点数。
fn face_opening_camera(vertices: &mut [SceneVertex], origin: [f32; 3]) {
    let azimuth = crate::camera::opening_camera_azimuth();
    let axis = [-azimuth.sin(), 0.0, azimuth.cos()];
    let (sin, cos) = TREE_BILLBOARD_TILT_DEGREES.to_radians().sin_cos();
    for vertex in vertices {
        let relative = [
            vertex.position[0] - origin[0],
            vertex.position[1] - origin[1],
            vertex.position[2] - origin[2],
        ];
        let rotated = rotate_about_axis(relative, axis, sin, cos);
        vertex.position = [
            origin[0] + rotated[0],
            origin[1] + rotated[1],
            origin[2] + rotated[2],
        ];
        vertex.normal = rotate_about_axis(vertex.normal, axis, sin, cos);
    }
}

/// 解析并展开单个摆放，追加到 `static_vertices`。
///
/// 按候选顺序依次尝试，跳过上游空占位 / 损坏模型，取第一个能烘焙出真实网格
/// 的候选；全部失败才记 skipped。确定性，不引入随机源。
fn place_one(
    cache: &mut ModelCache,
    paths: Vec<PathBuf>,
    origin: [f32; 3],
    yaw: f32,
    class: ModelClass,
    static_vertices: &mut Vec<SceneVertex>,
    stats: &mut ModelStats,
) {
    stats.placements += 1;
    if paths.is_empty() {
        stats.skipped += 1;
        return;
    }
    if static_vertices.len() >= MAX_STATIC_MODEL_VERTICES {
        stats.budget_truncated += 1;
        return;
    }
    let transform = ModelTransform {
        origin,
        yaw,
        scale: display_scale_for_class(class, ROCK_DISPLAY_SCALE),
    };
    for path in &paths {
        // 借出缓存模型 → 展开后立即释放借用，避免与后续可变借用冲突。
        let expanded = cache.get(path).map(|model| expand_model(model, &transform));
        if let Some(mut vertices) = expanded {
            if class == ModelClass::Tree {
                face_opening_camera(&mut vertices, origin);
            }
            static_vertices.extend(vertices);
            stats.resolved += 1;
            return;
        }
    }
    stats.skipped += 1;
}

pub(crate) fn map_unit_model_key(type_id: &str) -> String {
    format!("map-unit:{type_id}")
}

/// 从 `ParsedMap` + 模型目录装配真实模型。联机入口的单位摆放由实体实例绘制，
/// 不再烘焙进静态地图，否则模型会绘制两次并绕过实体迷雾。
///
/// `catalog` 由调用方从 gitignored 的本机目录构建；无本机资产时可传入空
/// `ModelCatalog`，此时返回空顶点流（CI / 无资产环境优雅降级，既有测试不受影响）。
pub fn assemble_models(
    parsed: &ParsedMap,
    terrain: &TerrainMesh,
    catalog: ModelCatalog,
    dynamic_units: bool,
) -> AssembledModels {
    // 用地图 `mainTilesetName` 让可替换树贴图按季节重定向（Summer 地图呈
    // 绿树而非上游写死的雪树）。无该字段时走中立加载，行为零改动。
    let tileset_name = parsed.heightfield.main_tileset_name.clone();
    let mut cache = ModelCache::new(catalog, tileset_name);
    let mut stats = ModelStats::default();
    let mut static_vertices: Vec<SceneVertex> = Vec::new();

    let mut entity_models = BTreeMap::new();
    for unit in &parsed.units {
        if unit.type_id == START_LOCATION_ID {
            continue;
        }
        if dynamic_units {
            let key = map_unit_model_key(&unit.type_id);
            if !entity_models.contains_key(&key)
                && let Some(path) = cache.catalog.resolve_unit(&unit.type_id)
                && let Some(model) = cache.get(&path)
            {
                entity_models.insert(key, model.clone());
            }
            continue;
        }
        let origin = placement_origin(&unit.position, terrain);
        let class = unit_class(&unit.type_id);
        let variation = unit.variation.rem_euclid(8) as u32;
        let mut paths: Vec<PathBuf> = Vec::new();
        if let Some(path) = cache.catalog.resolve_unit(&unit.type_id) {
            paths.push(path);
        }
        for candidate in cache
            .catalog
            .resolve_doodad_paths(&unit.type_id, variation, class)
        {
            if !paths.contains(&candidate) {
                paths.push(candidate);
            }
        }
        place_one(
            &mut cache,
            paths,
            origin,
            to_yaw(unit.angle),
            class,
            &mut static_vertices,
            &mut stats,
        );
    }
    for doodad in &parsed.doodads {
        let origin = placement_origin(&doodad.position, terrain);
        let class = doodad_class(&doodad.id);
        let paths = cache.catalog.resolve_doodad_paths(
            &doodad.id,
            doodad.variation.rem_euclid(8) as u32,
            class,
        );
        place_one(
            &mut cache,
            paths,
            origin,
            to_yaw(doodad.angle),
            class,
            &mut static_vertices,
            &mut stats,
        );
    }

    stats.static_vertices = static_vertices.len();
    stats.cache_hits = cache.hits;

    // 动态实体类型键 → 烘焙模型。
    for (key, _) in ENTITY_MODEL_FILES {
        if let Some(path) = cache.catalog.resolve_entity_key(key) {
            if let Some(model) = cache.get(&path) {
                entity_models.insert((*key).to_string(), model.clone());
            }
        }
    }
    stats.entity_models = entity_models.len();
    stats.texture_layers = cache.texture_layers();
    let textures = cache.build_textures();

    if stats.skipped > 0 || stats.budget_truncated > 0 {
        log::warn!(
            target: "w3_client",
            "model assembly partial: placements={} resolved={} skipped={} truncated={} entity_models={}",
            stats.placements, stats.resolved, stats.skipped, stats.budget_truncated, stats.entity_models
        );
    }
    log::info!(
        target: "w3_client",
        "models assembled: placements={} resolved={} static_vertices={} entity_models={} cache_hits={} texture_layers={}",
        stats.placements, stats.resolved, stats.static_vertices, stats.entity_models, stats.cache_hits, stats.texture_layers
    );

    AssembledModels {
        static_vertices,
        entity_models,
        textures,
        stats,
    }
}

/// 由 `StaticShape` 反查 `ModelClass`（供复用既有形状分类的调用方）。
pub fn class_for_shape(shape: w3_render::StaticShape) -> ModelClass {
    to_model_class(shape)
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3_content::{CenterOffset, DoodadsFile, TerrainHeightfield, UnitsFile};

    fn empty_parsed() -> ParsedMap {
        ParsedMap {
            heightfield: TerrainHeightfield {
                tilepoint_width: 2,
                tilepoint_height: 2,
                map_width: 1,
                map_height: 1,
                center_offset: Some(CenterOffset { x: 0.0, y: 0.0 }),
                main_tileset: None,
                main_tileset_name: None,
                ground_tilesets: vec![],
                cliff_tilesets: vec![],
                tile_size: Some(128.0),
                heights: vec![0.0; 4],
                ground_textures: vec![0; 4],
                ground_variations: vec![0; 4],
                cliff_textures: vec![15; 4],
                cliff_variations: vec![0; 4],
                layer_heights: vec![0; 4],
                water_heights: vec![0.0; 4],
                flags_packed: vec![0; 4],
            },
            units: UnitsFile {
                format_version: 1,
                subversion: 0,
                count: 0,
                units: vec![],
            }
            .units,
            doodads: DoodadsFile {
                format_version: 1,
                subversion: 0,
                count: 0,
                doodads: vec![],
            }
            .doodads,
        }
    }

    fn terrain() -> TerrainMesh {
        let hf = TerrainHeightfield {
            tilepoint_width: 2,
            tilepoint_height: 2,
            map_width: 1,
            map_height: 1,
            center_offset: None,
            main_tileset: None,
            main_tileset_name: None,
            ground_tilesets: vec![],
            cliff_tilesets: vec![],
            tile_size: Some(128.0),
            heights: vec![0.0; 4],
            ground_textures: vec![0; 4],
            ground_variations: vec![0; 4],
            cliff_textures: vec![15; 4],
            cliff_variations: vec![0; 4],
            layer_heights: vec![0; 4],
            water_heights: vec![0.0; 4],
            flags_packed: vec![0; 4],
        };
        TerrainMesh::from_heightfield(&hf).unwrap()
    }

    #[test]
    fn empty_catalog_degrades_to_no_model_vertices() {
        let parsed = empty_parsed();
        let result = assemble_models(&parsed, &terrain(), ModelCatalog::default(), false);
        assert!(result.static_vertices.is_empty());
        assert!(result.entity_models.is_empty());
        assert_eq!(result.stats.placements, 0);
    }

    /// 岩石单独缩小的判据：只有 `Rock` 类严格小于原尺寸，树冠与其它类
    /// 一律等于 [`MODEL_DISPLAY_SCALE`]，动态单位系数不受影响。
    fn rock_scale_criterion(rock_coefficient: f32) -> bool {
        let rock = display_scale_for_class(ModelClass::Rock, rock_coefficient);
        rock > 0.0
            && (rock - MODEL_DISPLAY_SCALE * ROCK_DISPLAY_SCALE).abs() < 1e-6
            && [
                ModelClass::Tree,
                ModelClass::Plant,
                ModelClass::Water,
                ModelClass::Structure,
                ModelClass::Unit,
                ModelClass::Generic,
            ]
            .into_iter()
            .all(|class| display_scale_for_class(class, rock_coefficient) == MODEL_DISPLAY_SCALE)
            && display_scale_for_class(ModelClass::Rock, rock_coefficient)
                < display_scale_for_class(ModelClass::Tree, rock_coefficient)
    }

    #[test]
    fn rock_placements_use_a_smaller_scale_without_changing_trees() {
        assert_eq!(doodad_class("LRrk"), ModelClass::Rock);
        assert_eq!(doodad_class("LTlt"), ModelClass::Tree);
        assert!(rock_scale_criterion(ROCK_DISPLAY_SCALE));
        // 形态①元断言：系数退回 1.0（统一放大）时判据必失败。
        assert!(
            !rock_scale_criterion(1.0),
            "reason=uniform_scale_must_fail_rock_criterion"
        );
        assert!(
            !rock_scale_criterion(2.0),
            "reason=enlarged_rock_must_fail_rock_criterion"
        );
        // 动态单位尺度沿用两具名系数之积，不因岩石常量改变；FOV35 联动
        // 校准后为 1.2，旧 FOV50 试验态 2.0 作反例，元断言防判据恒真。
        let unit_scale = MODEL_DISPLAY_SCALE * w3_render::ENTITY_DISPLAY_SCALE;
        assert!(
            (unit_scale - 1.2).abs() < 1.0e-6,
            "reason=linked_unit_scale_must_hold unit_scale={unit_scale}"
        );
        assert!(
            (unit_scale - 2.0).abs() > 0.1,
            "reason=legacy_unit_scale_must_differ unit_scale={unit_scale}"
        );
    }

    #[test]
    fn doodad_and_unit_classification_is_stable() {
        assert_eq!(doodad_class("LTlt"), ModelClass::Tree);
        assert_eq!(doodad_class("LRrk"), ModelClass::Rock);
        assert_eq!(doodad_class("ZWsw"), ModelClass::Water);
        assert_eq!(doodad_class("ZPsh"), ModelClass::Plant);
        assert_eq!(unit_class("sloc"), ModelClass::Generic);
        assert_eq!(unit_class("htow"), ModelClass::Structure);
        assert_eq!(unit_class("ngol"), ModelClass::Structure);
    }

    #[test]
    fn to_yaw_rejects_non_finite() {
        assert_eq!(to_yaw(f64::NAN), 0.0);
        assert_eq!(to_yaw(f64::INFINITY), 0.0);
        assert!((to_yaw(1.5) - 1.5).abs() < 1e-6);
    }

    #[test]
    fn placement_origin_is_finite_and_scaled() {
        let terrain = terrain();
        let origin = placement_origin(
            &w3_content::Position3 {
                x: 128.0,
                y: 256.0,
                z: 0.0,
            },
            &terrain,
        );
        assert!((origin[0] - (128.0 * WORLD_SCALE) as f32).abs() < 1e-5);
        assert!((origin[2] - (256.0 * WORLD_SCALE) as f32).abs() < 1e-5);
        assert!(origin[1].is_finite(), "高度来自地形插值，必须有限");
    }

    /// 树 billboard 后仰角与相机俯角同源、局部 +Y 被旋到相机 up，
    /// 法线同步旋转、顶点数不变；缺陷态（tilt=0 的 bind pose 竖直面片）
    /// 必不满足（形态①改坏验红，元断言防恒真）。
    #[test]
    fn tree_billboard_faces_opening_camera_up() {
        let pitch = w3_render::CAMERA_OPENING_PITCH_DEGREES.to_radians();
        assert!(
            (TREE_BILLBOARD_TILT_DEGREES.to_radians() - pitch).abs() < 1.0e-6,
            "reason=billboard_tilt_must_match_camera_pitch"
        );
        let azimuth = crate::camera::opening_camera_azimuth();
        let (sp, cp) = pitch.sin_cos();
        let up = [-sp * azimuth.cos(), cp, -sp * azimuth.sin()];
        let axis = [-azimuth.sin(), 0.0, azimuth.cos()];
        let defective = rotate_about_axis([0.0, 10.0, 0.0], axis, 0.0, 1.0);
        let defective_dot =
            defective[0] / 10.0 * up[0] + defective[1] / 10.0 * up[1] + defective[2] / 10.0 * up[2];
        assert!(
            defective_dot < 0.9,
            "reason=defect_state_must_not_align_with_camera_up dot={defective_dot}"
        );

        let origin = [4.0, 1.0, -2.0];
        let mut vertices = vec![
            SceneVertex::colored(origin, [0.0, 1.0, 0.0], [0.0; 4], -1.0),
            SceneVertex::colored(
                [origin[0], origin[1] + 10.0, origin[2]],
                [0.0, 1.0, 0.0],
                [0.0; 4],
                -1.0,
            ),
        ];
        face_opening_camera(&mut vertices, origin);
        let dir = [
            (vertices[1].position[0] - vertices[0].position[0]) / 10.0,
            (vertices[1].position[1] - vertices[0].position[1]) / 10.0,
            (vertices[1].position[2] - vertices[0].position[2]) / 10.0,
        ];
        let aligned = dir[0] * up[0] + dir[1] * up[1] + dir[2] * up[2];
        assert!(
            (aligned - 1.0).abs() < 1.0e-5,
            "reason=tree_billboard_must_face_camera_up aligned={aligned}"
        );
        let normal = vertices[1].normal;
        let normal_dot = normal[0] * up[0] + normal[1] * up[1] + normal[2] * up[2];
        assert!(
            (normal_dot - 1.0).abs() < 1.0e-5,
            "reason=normal_must_rotate_with_billboard dot={normal_dot}"
        );
        assert_eq!(vertices.len(), 2, "reason=vertex_count_must_not_change");
    }
}
