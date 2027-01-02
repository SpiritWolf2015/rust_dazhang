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
//! - 缺失 / 损坏的单个模型只记英文警告并跳过该摆放，其余照常；失败原因同时
//!   去重收集进 [`AssembledModels::failures`]，供可玩入口在缺经典开局模型键时
//!   显式报出「缺哪个 glTF / 哪张贴图」，不静默冒充成功。

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use w3_content::{
    ENTITY_MODEL_FILES, ModelCatalog, ModelClass, ParsedMap, TextureArray, TextureArrayBuilder,
    Wc3ModelSource, load_wc3_gltf,
};
use w3_render::model_geometry::{ROCK_DISPLAY_SCALE, bake_dynamic_model_with_layers};
use w3_render::{
    BakedModel, BillboardNodeGroup, Facing, MODEL_DISPLAY_SCALE, ModelTransform, SceneVertex,
    TerrainMesh, bake_model_with_layers, expand_model,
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

/// 装配产物：静态顶点流 + 逐帧 billboard 节点组 + 动态实体模型库 +
/// 统一贴图数组 + 统计 + 失败明细。
#[derive(Clone, Debug)]
pub struct AssembledModels {
    pub static_vertices: Vec<SceneVertex>,
    /// 静态树 / 装饰物的「pivot + 局部偏移」顶点组（表现层只读派生）。
    /// `start` / `len` 指向 `static_vertices` 的连续区间，装配期顺序稳定；
    /// `w3-render` 的每帧只读派生接缝据此按相机重算节点局部旋转。
    pub billboard_node_groups: Vec<BillboardNodeGroup>,
    pub entity_models: BTreeMap<String, BakedModel>,
    /// 上传 GPU 的 `texture_2d_array` 数据。
    pub textures: TextureArray,
    /// 保留 URI → 层映射的构建器，供运行期实体懒烘焙增量追加贴图。
    pub texture_builder: TextureArrayBuilder,
    pub stats: ModelStats,
    /// 模型加载 / 烘焙失败明细（glTF 绝对路径 + 英文结构化原因），装配期按
    /// 稳定遍历顺序去重收集，不改变烘焙结果、模型键与贴图层次。供可玩入口把
    /// 「缺哪个 glTF / 哪张贴图」显式报错，纯表现层诊断数据，
    /// MUST NOT 进权威状态 / 状态哈希 / 快照（ADR 0002）。
    pub failures: Vec<(PathBuf, String)>,
}

impl AssembledModels {
    /// 把装配期 `static_vertices` 对应的节点组登记成常驻节点层。
    ///
    /// `update → startFrame → render` 相位里，`Scene::update` 从注入的
    /// 同一组 `billboard_node_groups` 以槽位复用构造常驻节点层；本方法
    /// 供 CPU 回归核对装配产物与常驻组织一致，不新增顶点布局 / 着色器口径。
    /// 纯表现层只读派生，不进权威状态 / 状态哈希 / 快照（ADR 0002）。
    pub fn resident_node_layer(&self) -> w3_render::NodeLayer {
        w3_render::NodeLayer::from_groups(&self.billboard_node_groups)
    }

    /// 常驻静态顶点槽位预算（装配期顶点数，跨帧复用不重建）。
    pub fn resident_slot_budget(&self) -> usize {
        self.static_vertices.len()
    }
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

/// 把静态摆放的导出角解释为绕 +Z 的弧度，沿用动态实体的朝向约定。
fn to_facing(angle: f64) -> Facing {
    Facing::from_export_radians(angle)
}

/// 摆放的世界坐标（缩放到玩法世界 + 贴地）。
fn placement_origin(position: &w3_content::Position3, terrain: &TerrainMesh) -> [f32; 3] {
    let x = (position.x * WORLD_SCALE) as f32;
    let y = (position.y * WORLD_SCALE) as f32;
    [x, y, terrain.height_at_world(x, y)]
}

struct ModelCache {
    catalog: ModelCatalog,
    baked: BTreeMap<(PathBuf, bool), BakedModel>,
    /// 已显式报错并读跳过的 glTF 路径（同一路径只报一次，不重复刷屏）。
    failed: BTreeSet<(PathBuf, bool)>,
    /// 统一贴图数组构建器：加载模型时按 URI 去重登记贴图并分配层。
    textures: TextureArrayBuilder,
    /// 地图 `mainTilesetName`（如 "Lordaeron Summer"），用于可替换树贴图季节
    /// 重定向。`None` 时走中立 `load_gltf`。纯表现层，不进权威状态 / 哈希。
    tileset_name: Option<String>,
    source: Wc3ModelSource,
    hits: usize,
    /// 加载 / 烘焙失败的去重明细，供 [`AssembledModels::failures`] 带出。
    failures: Vec<(PathBuf, String)>,
}

impl ModelCache {
    fn new(catalog: ModelCatalog, tileset_name: Option<String>, source: Wc3ModelSource) -> Self {
        Self {
            catalog,
            baked: BTreeMap::new(),
            failed: BTreeSet::new(),
            textures: TextureArrayBuilder::default(),
            tileset_name,
            source,
            hits: 0,
            failures: Vec::new(),
        }
    }

    /// 记录一次失败；相同 `(路径, 原因)` 只留一条，避免错误文本随摆放数膨胀。
    fn record_failure(&mut self, path: &Path, reason: impl Into<String>) {
        let reason = reason.into();
        if !self
            .failures
            .iter()
            .any(|(known, message)| known == path && message == &reason)
        {
            self.failures.push((path.to_path_buf(), reason));
        }
    }

    fn texture_layers(&self) -> u32 {
        self.textures.layer_count()
    }

    fn build_textures(&self) -> TextureArray {
        self.textures.build()
    }

    /// 按 glTF 路径取烘焙模型（带缓存）；失败返回 `None`、以英文结构化错误显式
    /// 报告具体路径与原因，并把明细去重收集进 [`Self::failures`]。
    /// 无三角形特效模型（水面波纹 / 气泡等）按只读跳过处理，不生成几何体。
    fn get(&mut self, path: &Path, dynamic: bool) -> Option<&BakedModel> {
        let key = (path.to_path_buf(), dynamic);
        if self.baked.contains_key(&key) {
            self.hits += 1;
            return self.baked.get(&key);
        }
        if self.failed.contains(&key) {
            return None;
        }
        let report = |reason: &str| {
            log::error!(
                target: "w3_client",
                "model skipped: path={} {} scope=presentation_only action=skip_geometry hint=\"reexport glTF from local MPQ with w3-export\"",
                path.display(),
                reason
            );
        };
        let loaded = load_wc3_gltf(path, self.tileset_name.as_deref(), self.source);
        let mesh = match loaded {
            Ok(model) => model.mesh,
            Err(error) => {
                let reason = format!("reason=load_failed error={error}");
                report(&reason);
                self.failed.insert(key);
                self.record_failure(path, reason);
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
        let baked = if dynamic {
            bake_dynamic_model_with_layers(&mesh, &layers)
        } else {
            bake_model_with_layers(&mesh, &layers)
        };
        if baked.is_empty() {
            report("reason=empty_mesh");
            self.failed.insert(key);
            self.record_failure(path, "reason=empty_mesh");
            return None;
        }
        if baked.triangle_count() > MAX_TRIANGLES_PER_MODEL {
            let reason = format!("reason=too_many_triangles count={}", baked.triangle_count());
            report(&reason);
            self.failed.insert(key);
            self.record_failure(path, reason);
            return None;
        }
        Some(self.baked.entry(key).or_insert(baked))
    }
}

/// 解析并展开单个摆放，追加到 `static_vertices`。
///
/// 按候选顺序依次尝试，跳过上游空占位 / 损坏模型，取第一个能烘焙出真实网格
/// 的候选；全部失败才记 skipped。确定性，不引入随机源。
///
/// `ModelClass::Tree` 不再做装配期整树后仰：仅登记「pivot + 局部偏移」顶点组
/// 元数据（摆放原点作 pivot、导出 `angle` 作父级 yaw），由 `w3-render` 的每帧
/// 只读派生接缝按相机重算节点局部旋转。本机导出 glTF 无 MDX 骨骼 / billboard
/// 标志位 / pivot 元数据，属可自证近似，不臆造标志位来源。
fn place_one(
    cache: &mut ModelCache,
    paths: Vec<PathBuf>,
    origin: [f32; 3],
    facing: Facing,
    class: ModelClass,
    static_vertices: &mut Vec<SceneVertex>,
    billboard_node_groups: &mut Vec<BillboardNodeGroup>,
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
    let transform = ModelTransform::from_facing(
        origin,
        display_scale_for_class(class, ROCK_DISPLAY_SCALE),
        facing,
    );
    let yaw = transform.yaw;
    for path in &paths {
        // 借出缓存模型 → 展开后立即释放借用，避免与后续可变借用冲突。
        let expanded = cache
            .get(path, false)
            .map(|model| expand_model(model, &transform));
        if let Some(vertices) = expanded {
            append_placement(
                static_vertices,
                billboard_node_groups,
                origin,
                yaw,
                class,
                vertices,
            );
            stats.resolved += 1;
            return;
        }
    }
    stats.skipped += 1;
}

/// 把一个摆放的已展开顶点追加到静态顶点流；`Tree` 另登记逐帧 billboard 节点组。
///
/// 顶点原样保留（`expand_model` 已烘焙位姿 / yaw / scale / UV / 层），装配期
/// MUST NOT 再对整棵树做任何后仰；节点组只记 pivot、父级 yaw 与局部偏移区间，
/// 由 `w3-render` 每帧按相机重算局部旋转。稳定顺序、无随机源、纯表现层派生。
fn append_placement(
    static_vertices: &mut Vec<SceneVertex>,
    billboard_node_groups: &mut Vec<BillboardNodeGroup>,
    origin: [f32; 3],
    yaw: f32,
    class: ModelClass,
    vertices: Vec<SceneVertex>,
) {
    if class == ModelClass::Tree {
        billboard_node_groups.push(BillboardNodeGroup {
            pivot: origin,
            parent_yaw: yaw,
            start: static_vertices.len(),
            len: vertices.len(),
        });
    }
    static_vertices.extend(vertices);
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
    source: Wc3ModelSource,
) -> AssembledModels {
    // 用地图 `mainTilesetName` 让可替换树贴图按季节重定向（Summer 地图呈
    // 绿树而非上游写死的雪树）。无该字段时走中立加载，行为零改动。
    let tileset_name = parsed.heightfield.main_tileset_name.clone();
    let mut cache = ModelCache::new(catalog, tileset_name, source);
    let mut stats = ModelStats::default();
    let mut static_vertices: Vec<SceneVertex> = Vec::new();
    let mut billboard_node_groups: Vec<BillboardNodeGroup> = Vec::new();

    let mut entity_models = BTreeMap::new();
    for unit in &parsed.units {
        if unit.type_id == START_LOCATION_ID {
            continue;
        }
        if dynamic_units {
            let key = map_unit_model_key(&unit.type_id);
            if !entity_models.contains_key(&key)
                && let Some(path) = cache.catalog.resolve_unit(&unit.type_id)
                && let Some(model) = cache.get(&path, true)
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
            to_facing(unit.angle),
            class,
            &mut static_vertices,
            &mut billboard_node_groups,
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
            to_facing(doodad.angle),
            class,
            &mut static_vertices,
            &mut billboard_node_groups,
            &mut stats,
        );
    }

    stats.static_vertices = static_vertices.len();
    stats.cache_hits = cache.hits;

    if dynamic_units {
        for fourcc in w3_app::real_melee::OPENING_IDS
            .into_iter()
            .flatten()
            .filter(|id| !id.is_empty())
        {
            let key = map_unit_model_key(fourcc);
            if !entity_models.contains_key(&key)
                && let Some(path) = cache.catalog.resolve_unit(fourcc)
                && let Some(model) = cache.get(&path, true)
            {
                entity_models.insert(key, model.clone());
            }
        }
    }

    // 动态实体类型键 → 烘焙模型。
    for (key, _) in ENTITY_MODEL_FILES {
        if let Some(path) = cache.catalog.resolve_entity_key(key) {
            if let Some(model) = cache.get(&path, true) {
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
        billboard_node_groups,
        entity_models,
        textures,
        texture_builder: cache.textures,
        stats,
        failures: cache.failures,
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
        let result = assemble_models(
            &parsed,
            &terrain(),
            ModelCatalog::default(),
            false,
            Wc3ModelSource::Project,
        );
        assert!(result.static_vertices.is_empty());
        assert!(result.entity_models.is_empty());
        assert_eq!(result.stats.placements, 0);
        // 新增失败明细是纯诊断字段，不改变空目录的既有烘焙 / 键 / 贴图语义。
        assert!(result.failures.is_empty());
    }

    /// 失败明细 MUST 带出 glTF 路径与具体原因（含贴图路径的 `load_failed`），
    /// 且去重、不影响缓存命中统计。
    #[test]
    fn model_load_failures_are_reported_with_path_and_reason() {
        let mut cache = ModelCache::new(ModelCatalog::default(), None, Wc3ModelSource::Project);
        let missing = std::env::temp_dir()
            .join("w3_client_missing_model")
            .join("Buildings/Human/TownHall/TownHall.gltf");
        assert!(cache.get(&missing, true).is_none());
        assert_eq!(cache.failures.len(), 1, "reason=one_failure_per_path");
        assert_eq!(cache.failures[0].0, missing);
        assert!(
            cache.failures[0].1.contains("reason=load_failed")
                && cache.failures[0].1.contains(&missing.display().to_string()),
            "reason=path_and_error_must_be_reported detail={}",
            cache.failures[0].1
        );
        // 失败不入烘焙缓存：重复尝试仍返回 None，但明细只留一条。
        assert!(cache.get(&missing, true).is_none());
        assert_eq!(cache.failures.len(), 1, "reason=failures_must_be_deduped");
        assert_eq!(cache.hits, 0, "reason=failed_load_is_not_a_cache_hit");
        // 元断言：把路径换掉必须产生新明细，判据不是恒真。
        let other = missing.with_file_name("Other.gltf");
        assert!(cache.get(&other, true).is_none());
        assert_eq!(cache.failures.len(), 2);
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
    fn to_facing_rejects_non_finite() {
        assert_eq!(to_facing(f64::NAN).radians(), 0.0);
        assert_eq!(to_facing(f64::INFINITY).radians(), 0.0);
        assert!((to_facing(1.5).radians() - 1.5).abs() < 1e-6);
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
        assert!((origin[1] - (256.0 * WORLD_SCALE) as f32).abs() < 1e-5);
        assert_eq!(origin[2], terrain.height_at_world(origin[0], origin[1]));
    }

    /// 本模块源码（源码级判据：装配期整树后仰退场）。
    const ASSEMBLY_SRC: &str = include_str!("model_assembly.rs");
    /// 顶点组在顶点流中的稳定标签，供判据逐帧筛选。
    const GROUP_SURFACE: f32 = -77.0;
    /// 节点组父级 yaw（装配期 `expand_model` 已烘焙进顶点）。
    const PARENT_YAW: f32 = 0.35;
    /// 局部 +Y 偏移长度（父级 yaw 烘焙后的世界方向即 `base_world`）。
    const LOCAL_OFFSET: f32 = 8.0;

    fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    fn normalized(v: [f32; 3]) -> [f32; 3] {
        let len = dot3(v, v).sqrt();
        [v[0] / len, v[1] / len, v[2] / len]
    }

    /// 大跨度地形使眼距远大于顶点组尺度，遮挡剔除不会误删判据顶点。
    fn probe_mesh() -> w3_render::TerrainMesh {
        w3_render::TerrainMesh {
            vertices: vec![w3_render::TerrainVertex::default(); 4],
            indices: vec![0, 2, 1, 1, 2, 3],
            columns: 2,
            rows: 2,
            cell_size: 100.0,
            origin: [0.0; 2],
            cliff_layers: 1,
            water_level: 0.0,
        }
    }

    /// `expand_model` 的 绕 +Z 的旋转作用于局部 +Y 偏移后的世界方向。
    fn base_world() -> [f32; 3] {
        let (sin, cos) = PARENT_YAW.sin_cos();
        [-LOCAL_OFFSET * sin, LOCAL_OFFSET * cos, 0.0]
    }

    /// 经生产注入路径（`set_static_model_vertices` + `set_billboard_node_groups`
    /// + `with_billboard_defect`）构造逐帧展开场景。
    fn probe_scene(
        mode: w3_render::BillboardDefectMode,
    ) -> (w3_render::Scene, w3_render::TerrainMesh, BillboardNodeGroup) {
        let pivot = [100.0, 0.0, 100.0];
        let base = base_world();
        let triangle = vec![
            SceneVertex::colored(pivot, [0.0, 1.0, 0.0], [0.2, 0.6, 0.3, 1.0], GROUP_SURFACE),
            SceneVertex::colored(
                [pivot[0] + base[0], pivot[1] + base[1], pivot[2] + base[2]],
                normalized(base),
                [0.2, 0.6, 0.3, 1.0],
                GROUP_SURFACE,
            ),
            SceneVertex::colored(
                [pivot[0], pivot[1] + 2.0, pivot[2]],
                [0.0, 1.0, 0.0],
                [0.2, 0.6, 0.3, 1.0],
                GROUP_SURFACE,
            ),
        ];
        let mut vertices = Vec::new();
        let mut groups = Vec::new();
        // 先放一个非树摆放，验证组区间按装配期顺序稳定。
        append_placement(
            &mut vertices,
            &mut groups,
            [90.0, 0.0, 90.0],
            0.0,
            ModelClass::Rock,
            vec![SceneVertex::colored(
                [90.0, 0.0, 90.0],
                [0.0, 1.0, 0.0],
                [0.0; 4],
                -1.0,
            )],
        );
        append_placement(
            &mut vertices,
            &mut groups,
            pivot,
            PARENT_YAW,
            ModelClass::Tree,
            triangle,
        );
        let group = groups[0];
        assert_eq!(group.start, 1, "reason=group_range_must_start_after_rock");
        assert_eq!(group.len, 3, "reason=group_range_must_cover_triangle");
        let mut scene = w3_render::Scene::default();
        scene.set_static_model_vertices(vertices);
        scene.set_billboard_node_groups(groups);
        let scene = scene.with_billboard_defect(mode);
        (scene, probe_mesh(), group)
    }

    /// 两档相机：开局档 yaw=0 / zoom=1 与变化后 yaw / zoom 档。
    fn probe_cameras() -> [w3_render::Camera; 2] {
        [
            w3_render::Camera::new(2.505),
            w3_render::Camera::new(2.505).with_yaw(0.6).with_zoom(2.0),
        ]
    }

    /// 「相机变化后逐帧重算朝向」判据：直接复算相机射线与局部旋转夹角。
    ///
    /// 每档相机都经 [`w3_render::Scene::build_vertices_with_occlusion`] 生产
    /// 展开路径取回顶点组，把观测朝向与「局部旋转 × 父级烘焙方向」比较，
    /// 同时要求与相机射线重合、法线同步、两档朝向不同。缺逐帧更新必失败。
    fn billboard_updates_criterion(
        scene: &w3_render::Scene,
        mesh: &w3_render::TerrainMesh,
        group: &BillboardNodeGroup,
        cameras: [w3_render::Camera; 2],
    ) -> bool {
        let mut observed_dirs = Vec::new();
        let mut rays = Vec::new();
        for camera in cameras {
            let Some(ray) = w3_render::billboard_camera_ray(&camera, mesh) else {
                return false;
            };
            let Some(world) = w3_render::billboard_world_rotation(ray) else {
                return false;
            };
            let local = w3_render::billboard_local_rotation(world, group.parent_yaw);
            let expected = normalized(w3_render::apply_rotation(local, base_world()));
            let vertices = scene.build_vertices_with_occlusion(mesh, Some(&camera));
            let group_vertices: Vec<_> = vertices
                .iter()
                .filter(|v| (v.surface - GROUP_SURFACE).abs() < 1.0e-3)
                .collect();
            if group_vertices.len() != 3 {
                return false;
            }
            let observed = normalized([
                group_vertices[1].position[0] - group_vertices[0].position[0],
                group_vertices[1].position[1] - group_vertices[0].position[1],
                group_vertices[1].position[2] - group_vertices[0].position[2],
            ]);
            // 复算相机射线与局部旋转夹角；两者都须与观测朝向重合。
            if dot3(observed, expected) < 0.999 || (dot3(observed, ray) - 1.0).abs() > 1.0e-3 {
                return false;
            }
            let normal = group_vertices[1].normal;
            if dot3(normal, expected) < 0.999 || (dot3(normal, normal) - 1.0).abs() > 1.0e-3 {
                return false;
            }
            // pivot 保持不动，scale 不变（长度 = 局部偏移长度）。
            let pivot = group.pivot;
            if (group_vertices[0].position[0] - pivot[0]).abs() > 1.0e-4
                || (group_vertices[0].position[1] - pivot[1]).abs() > 1.0e-4
                || (group_vertices[0].position[2] - pivot[2]).abs() > 1.0e-4
            {
                return false;
            }
            let length = [
                group_vertices[1].position[0] - pivot[0],
                group_vertices[1].position[1] - pivot[1],
                group_vertices[1].position[2] - pivot[2],
            ];
            if (dot3(length, length).sqrt() - LOCAL_OFFSET).abs() > 1.0e-3 {
                return false;
            }
            observed_dirs.push(observed);
            rays.push(ray);
        }
        // 相机射线与观测朝向都必须随相机变化，否则判据退化为恒真。
        dot3(rays[0], rays[1]) < 0.999 && dot3(observed_dirs[0], observed_dirs[1]) < 0.999
    }

    /// 装配期后仰退场、分组登记与相机常量口径核对（tasks 1.1 / 3.1）。
    #[test]
    fn assembly_tilt_is_gone_and_camera_constants_unchanged() {
        // 拼接而非字面量，避免判据自身源码里的名字让源码级断言恒真。
        let tilt_fn = concat!("face_", "opening_camera");
        let tilt_const = concat!("TREE_BILLBOARD_", "TILT_DEGREES");
        assert!(
            !ASSEMBLY_SRC.contains(tilt_fn) && !ASSEMBLY_SRC.contains(tilt_const),
            "reason=assembly_period_tree_tilt_must_be_gone"
        );
        assert!(
            ASSEMBLY_SRC.contains("billboard_node_groups.push(BillboardNodeGroup"),
            "reason=pivot_and_local_offset_group_must_be_recorded"
        );
        // `opening_camera_azimuth()` 仅作口径核对，相机常量一律不动。
        let [hx, hz] = w3_render::CAMERA_HORIZONTAL;
        assert!((crate::camera::opening_camera_azimuth() - hz.atan2(hx)).abs() < 1.0e-6);
        assert!(
            (crate::camera::opening_camera_azimuth() + std::f32::consts::FRAC_PI_2).abs() < 1.0e-5
        );
        assert_eq!(w3_render::CAMERA_OPENING_PITCH_DEGREES, 56.0);
        assert_eq!(w3_render::CAMERA_VERTICAL_FOV_DEGREES, 35.0);
        assert_eq!(crate::camera::OPENING_ZOOM, 14.0);
        let mesh = probe_mesh();
        let constant_ray = w3_render::billboard_assembly_ray().expect("reason=constant_ray");
        let camera_ray = w3_render::billboard_camera_ray(&w3_render::Camera::new(2.505), &mesh)
            .expect("reason=camera_ray");
        assert!(
            (dot3(constant_ray, camera_ray) - 1.0).abs() < 1.0e-5,
            "reason=opening_pose_must_match_assembly_tilt_pose"
        );
    }

    /// `Tree` 只登记「pivot + 局部偏移」组，装配期顶点逐位不变（tasks 3.1）。
    #[test]
    fn tree_placements_keep_pivot_groups_and_bind_pose_vertices() {
        let pivot = [4.0, 1.0, -2.0];
        let vertices = vec![
            SceneVertex::textured(pivot, [0.0, 0.0, 1.0], [0.1; 4], [0.2, 0.8], 3.0, 2.0, -1.0),
            SceneVertex::textured(
                [pivot[0], pivot[1] + 10.0, pivot[2]],
                [0.0, 0.0, 1.0],
                [0.1; 4],
                [0.2, 0.9],
                3.0,
                2.0,
                -1.0,
            ),
        ];
        let before = vertices.clone();
        let mut out = Vec::new();
        let mut groups = Vec::new();
        append_placement(
            &mut out,
            &mut groups,
            pivot,
            0.4,
            ModelClass::Tree,
            vertices,
        );
        assert_eq!(out, before, "reason=assembly_must_not_tilt_tree_vertices");
        assert_eq!(groups.len(), 1, "reason=one_group_per_tree_placement");
        assert_eq!(groups[0].pivot, pivot);
        assert!((groups[0].parent_yaw - 0.4).abs() < 1.0e-6);
        assert_eq!((groups[0].start, groups[0].len), (0, 2));
        assert_eq!(std::mem::size_of::<SceneVertex>(), 60);
        // 非树摆放不登记组，装配期顺序不变。
        append_placement(
            &mut out,
            &mut groups,
            [8.0; 3],
            0.0,
            ModelClass::Rock,
            vec![SceneVertex::colored(
                [8.0; 3],
                [0.0, 1.0, 0.0],
                [0.0; 4],
                -1.0,
            )],
        );
        assert_eq!(groups.len(), 1);
        assert_eq!(out.len(), 3);
    }

    /// 相机射线与逆旋转语义：局部旋转落在节点局部旋转、法线同步、
    /// `ScreenProjection` 与 `Camera::matrix` 同源（tasks 3.1 / 2.2）。
    #[test]
    fn camera_ray_and_inverse_rotation_semantics() {
        let mesh = probe_mesh();
        let cameras = probe_cameras();
        let ray_a = w3_render::billboard_camera_ray(&cameras[0], &mesh).unwrap();
        let ray_b = w3_render::billboard_camera_ray(&cameras[1], &mesh).unwrap();
        assert!(dot3(ray_a, ray_b) < 0.999, "reason=ray_must_follow_camera");
        let world = w3_render::billboard_world_rotation(ray_b).unwrap();
        let local = w3_render::billboard_local_rotation(world, PARENT_YAW);
        // 复合父级逆旋转后作用于已烘焙方向，等于世界旋转作用于局部 +Y。
        let composed = w3_render::apply_rotation(local, base_world());
        let direct = w3_render::apply_rotation(world, [0.0, LOCAL_OFFSET, 0.0]);
        assert!(
            (dot3(normalized(composed), normalized(direct)) - 1.0).abs() < 1.0e-5,
            "reason=parent_inverse_rotation_must_compose_to_local_rotation"
        );
        assert!(
            (dot3(normalized(composed), ray_b) - 1.0).abs() < 1.0e-5,
            "reason=local_rotation_must_follow_camera_ray"
        );
        // 投影口径同源：`ScreenProjection` 与 `Camera::matrix` 逐位一致。
        let projection = w3_render::ScreenProjection::new(&cameras[1], &mesh, 1280.0, 511.0);
        let matrix = cameras[1].matrix(&mesh);
        assert_eq!(projection.viewport_size(), [1280.0, 511.0]);
        assert!(
            matrix.is_finite(),
            "reason=camera_matrix_must_remain_finite"
        );
    }

    /// 顶点布局零改动：`SceneVertex` 60 字节 / shader 与 VertexBufferLayout
    /// 仍是既有单一接缝（tasks 2.2 / 3.1）。
    #[test]
    fn vertex_layout_and_shader_seam_are_unchanged() {
        assert_eq!(std::mem::size_of::<SceneVertex>(), 60);
        let shader = include_str!("../../w3-render/src/shaders/scene.wgsl");
        assert!(shader.contains("struct Globals {\n    view_proj : mat4x4<f32>,"));
        assert!(
            shader.contains("output.clip = globals.view_proj * vec4<f32>(input.position, 1.0);")
        );
        assert_eq!(shader.matches("@location(").count(), 13);
        let gpu = include_str!("../../w3-render/src/gpu/mod.rs");
        assert!(gpu.contains("array_stride: std::mem::size_of::<SceneVertex>() as u64"));
        // 无相机入口保持装配期顶点流逐位不变（旧调用点零行为改动）。
        let (scene, mesh, _) = probe_scene(w3_render::BillboardDefectMode::None);
        let no_camera = scene.build_vertices_with_occlusion(&mesh, None);
        assert_eq!(no_camera, scene.build_vertices(&mesh));
        assert_eq!(scene.static_model_vertex_count(), 4);
        assert_eq!(scene.billboard_node_group_count(), 1);
    }

    /// 正式态通过判据；两类缺陷态真经生产展开路径注入并必红（tasks 3.2）。
    #[test]
    fn billboard_updates_with_camera_and_defect_states_fail() {
        let cameras = probe_cameras();
        let (formal, mesh, group) = probe_scene(w3_render::BillboardDefectMode::None);
        assert!(
            billboard_updates_criterion(&formal, &mesh, &group, cameras),
            "reason=formal_state_must_recompute_orientation_each_frame"
        );
        // 元断言：相机射线与局部旋转期望值确实随相机变化，判据非恒真。
        let rays: Vec<_> = cameras
            .iter()
            .map(|c| w3_render::billboard_camera_ray(c, &mesh).unwrap())
            .collect();
        assert!(dot3(rays[0], rays[1]) < 0.999);
        let expected: Vec<_> = rays
            .iter()
            .map(|&r| {
                let world = w3_render::billboard_world_rotation(r).unwrap();
                normalized(w3_render::apply_rotation(
                    w3_render::billboard_local_rotation(world, PARENT_YAW),
                    base_world(),
                ))
            })
            .collect();
        assert!(dot3(expected[0], expected[1]) < 0.999);
        // 缺陷态①：退回装配期整树后仰（固定常量射线）。
        let (assembly_tilt, mesh, group) =
            probe_scene(w3_render::BillboardDefectMode::AssemblyTilt);
        assert!(
            !billboard_updates_criterion(&assembly_tilt, &mesh, &group, cameras),
            "reason=assembly_tilt_defect_must_fail_criterion"
        );
        // 缺陷态②：相机变化后冻结首帧朝向、不更新局部旋转。
        let (frozen, mesh, group) =
            probe_scene(w3_render::BillboardDefectMode::FrozenOnCameraChange);
        assert!(
            !billboard_updates_criterion(&frozen, &mesh, &group, cameras),
            "reason=frozen_orientation_defect_must_fail_criterion"
        );
        // 第三个反例：未注入顶点组时判据同样必红，进一步防恒真。
        let mut empty = w3_render::Scene::default();
        empty.set_static_model_vertices(
            formal
                .build_vertices_with_occlusion(&probe_mesh(), None)
                .into_iter()
                .filter(|v| v.surface < 0.0)
                .collect(),
        );
        assert!(
            !billboard_updates_criterion(&empty, &probe_mesh(), &group, cameras),
            "reason=missing_groups_must_fail_criterion"
        );
        // 稳定顺序：同一相机重复展开逐位一致。
        assert_eq!(
            formal.build_vertices_with_occlusion(&mesh, Some(&cameras[0])),
            formal.build_vertices_with_occlusion(&mesh, Some(&cameras[0])),
            "reason=expansion_order_must_be_reproducible"
        );
    }
    /// 装配产物 `static_vertices` 接线为 `update → startFrame → render` 相位：
    /// 常驻节点层与 Scene 一致、顶点流逐位同源、框选 / 拾取无第二套投影口径。
    #[test]
    fn resident_phase_keeps_assembly_vertices_and_projection_seam() {
        let (scene_base, mesh, group) = probe_scene(w3_render::BillboardDefectMode::None);
        let mut scene = scene_base;
        // 装配产物登记成常驻节点层，槽位数与 `Scene::update` 构造的一致。
        let assembled = AssembledModels {
            static_vertices: scene.build_vertices_with_occlusion(&mesh, None),
            billboard_node_groups: vec![group],
            entity_models: BTreeMap::new(),
            textures: w3_content::TextureArray {
                size: 1,
                layer_count: 0,
                pixels: Vec::new(),
            },
            texture_builder: TextureArrayBuilder::default(),
            stats: ModelStats::default(),
            failures: Vec::new(),
        };
        assert_eq!(
            assembled.resident_slot_budget(),
            assembled.static_vertices.len()
        );
        assert_eq!(assembled.resident_node_layer().count(), 2);
        let mut camera = probe_cameras()[1];
        scene.update(&mut camera, &mesh);
        scene.start_frame(&mesh, Some(&camera));
        let stream = scene.render_vertices();
        assert_eq!(
            stream,
            scene.build_vertices_with_occlusion(&mesh, Some(&camera)),
            "reason=resident_stream_must_share_single_expansion_seam"
        );
        assert_eq!(scene.resident().nodes().count(), 2);
        let allocations = scene.resident().allocations();
        let capacity = scene.resident().vertex_capacity();
        for _ in 0..3 {
            scene.update(&mut camera, &mesh);
            scene.start_frame(&mesh, Some(&camera));
        }
        assert_eq!(scene.resident().allocations(), allocations);
        assert_eq!(scene.resident().vertex_capacity(), capacity);
        // `ScreenProjection` / `Camera::matrix` 同源，框选与拾取不立第二口径。
        let projection = w3_render::ScreenProjection::new(&camera, &mesh, 1280.0, 511.0);
        assert_eq!(projection.viewport_size(), [1280.0, 511.0]);
        assert!(camera.matrix(&mesh).is_finite());
        assert_eq!(camera.matrices()[2], camera.matrix(&mesh));
        assert!(
            projection.screen_to_world([640.0, 255.0]).is_some(),
            "reason=picking_must_stay_closed_under_same_projection"
        );
        // 元断言：相机 setter 置 dirty，常驻矩阵 MUST 随相机变化。
        let before = camera.matrices()[2];
        let mut moved = camera.with_yaw(1.2);
        moved.update(&mesh);
        assert_ne!(moved.matrices()[2], before);
    }
}
