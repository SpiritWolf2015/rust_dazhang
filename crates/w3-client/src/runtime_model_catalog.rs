//! 运行时实体的数据驱动真实 glTF 模型目录（表现层只读派生，A / D / E 修复）。
//!
//! 历史实现把运行时动态实体按 `owner` 席位段 + 只读 `EntityView.speed`
//! 映射到合成段代表键（`undead-unit` / `nightelf-building` 等），导致本机全量
//! 导出后仍以 `reason=asset_missing` 落到程序化几何，用户看到「建成的祭坛 /
//! 兵营不可见」「暗夜主基地走来走去」。
//!
//! 本模块只读消费 `Snapshot.positions` 的权威 `def_id`（不新增权威字段、
//! 不反写模拟状态），按 `w3-app::definition_id` 与 `Units/unitUI.yaml` 的
//! `unitUIID → file` 列建立 `DefId → 真实 glTF` 映射；路径大小写归一由
//! [`w3_content::ModelCatalog`] 统一完成，Linux 区分大小写由文件扫描真值保证。
//! 烘焙按首次出现的 `def_id` 懒执行，贴图增量上传 GPU，避免一次性烘焙
//! 835 个单位超过 `MAX_TEXTURE_LAYERS`。
//!
//! 腐地贴图按 tileset 前缀只读定位 `TerrainArt/Blight/<Prefix>_Blight.png`；
//! 缺资源以英文结构化错误明确报告，不生成任何程序化几何。

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use w3_content::{
    ModelCatalog, TextureArrayBuilder, Wc3ModelSource, load_rgba, load_table, load_wc3_gltf,
};
use w3_core::DefId;
use w3_render::BakedModel;
use w3_render::model_geometry::bake_dynamic_model_with_layers;

/// 单个 `DefId` 对应的真实模型线索（全部来自本机导出表，非编译期资产常量）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeModelEntry {
    /// `Units/unitUI.yaml` 的 `unitUIID` 四字符键。
    pub fourcc: String,
    /// `Units/unitUI.yaml` 的 `file` 逻辑路径（原始大小写）。
    pub file: String,
    /// `models_dir` 下实际存在的 glTF 绝对路径；缺失时为 `None`。
    pub gltf: Option<PathBuf>,
}

/// 本机导出目录的只读模型与腐地线索表。
#[derive(Clone, Debug)]
pub struct RuntimeModelCatalog {
    /// `DefId → 真实模型线索`（稳定序）。
    pub by_def: BTreeMap<DefId, RuntimeModelEntry>,
    /// 地图主 tileset 名（如 `Lordaeron Summer`），用于可替换树贴图季节。
    pub tileset_name: Option<String>,
    /// 模型来源声明。
    pub source: Wc3ModelSource,
    /// `TerrainArt/Blight/<Prefix>_Blight.png` 的只读路径（缺失时报告错误）。
    pub blight_texture: Option<PathBuf>,
}

impl RuntimeModelCatalog {
    /// 从 `slk_dir` / `models_dir` / `tileset_dir` 建立只读线索表。
    pub fn load(
        models_dir: &Path,
        slk_dir: &Path,
        tileset_dir: Option<&Path>,
        tileset_name: Option<&str>,
    ) -> Result<Self, String> {
        let catalog = ModelCatalog::load(models_dir, slk_dir)
            .map_err(|error| format!("runtime_model_catalog: reason=index_failed error={error}"))?;
        let table = load_table(&slk_dir.join("Units/unitUI.yaml")).map_err(|error| {
            format!(
                "runtime_model_catalog: reason=unit_ui_read_failed path={} error={error}",
                slk_dir.join("Units/unitUI.yaml").display()
            )
        })?;
        let mut by_def = BTreeMap::new();
        for row in &table.records {
            let (Some(fourcc), Some(file)) = (
                row.get("unitUIID").and_then(|v| v.as_str()),
                row.get("file").and_then(|v| v.as_str()),
            ) else {
                continue;
            };
            if fourcc.is_empty() || file.is_empty() || file == "_" {
                continue;
            }
            let gltf = catalog.resolve_unit(fourcc);
            by_def.insert(
                w3_app::definition_id(fourcc),
                RuntimeModelEntry {
                    fourcc: fourcc.to_string(),
                    file: file.to_string(),
                    gltf,
                },
            );
        }
        let blight_texture = tileset_dir.and_then(find_blight_texture);
        Ok(Self {
            by_def,
            tileset_name: tileset_name.map(str::to_string),
            source: Wc3ModelSource::Project,
            blight_texture,
        })
    }

    /// 为某个 `DefId` 懒烘焙真实动态模型，返回表现层模型键 `map-unit:<fourcc>`。
    ///
    /// 任何缺失 / 解码失败一律返回带 `entity` / `def_id` / `fourcc` /
    /// `expected_gltf` / 补导命令的英文结构化错误，MUST NOT 生成几何体。
    pub fn bake_entity_model(
        &self,
        entity_id: u64,
        def_id: DefId,
        models_dir: &Path,
        textures: &mut TextureArrayBuilder,
        baked: &mut BTreeMap<String, BakedModel>,
    ) -> Result<String, String> {
        let key = |fourcc: &str, file: &str, gltf: &str| {
            format!(
                "runtime_model_bake: reason=real_gltf_unavailable entity={entity_id} def_id={def_id} fourcc={fourcc} key=map-unit:{fourcc} expected_file={file} expected_gltf={gltf} hint=\"w3-export --assets-dir {} --include {fourcc} && w3-export --defs-dir {}\"",
                models_dir.display(),
                models_dir
                    .parent()
                    .unwrap_or(models_dir)
                    .join("tables")
                    .display()
            )
        };
        let Some(entry) = self.by_def.get(&def_id) else {
            return Err(key(
                "unknown",
                "unregistered_in_Units/unitUI.yaml",
                "unresolved",
            ));
        };
        let model_key = format!("map-unit:{}", entry.fourcc);
        if baked.contains_key(&model_key) {
            return Ok(model_key);
        }
        let Some(path) = entry.gltf.as_deref() else {
            return Err(key(&entry.fourcc, &entry.file, "missing_under_models_dir"));
        };
        let loaded = load_wc3_gltf(path, self.tileset_name.as_deref(), self.source).map_err(
            |error| {
                format!(
                    "runtime_model_bake: reason=gltf_load_failed entity={entity_id} def_id={def_id} fourcc={} key={model_key} expected_gltf={} error={error} hint=\"reexport war3 MPQ with w3-export --assets-dir {}\"",
                    entry.fourcc,
                    path.display(),
                    models_dir.display()
                )
            },
        )?;
        let layers: Vec<f32> = loaded
            .mesh
            .submeshes
            .iter()
            .map(|sub| match (&sub.texture_uri, &sub.texture) {
                (Some(uri), Some(image)) => textures.push(uri, image) as f32,
                _ => -1.0,
            })
            .collect();
        if textures.layer_count() > w3_content::MAX_TEXTURE_LAYERS {
            return Err(format!(
                "runtime_model_bake: reason=texture_layer_limit entity={entity_id} def_id={def_id} fourcc={} layers={} max={}",
                entry.fourcc,
                textures.layer_count(),
                w3_content::MAX_TEXTURE_LAYERS
            ));
        }
        let model = bake_dynamic_model_with_layers(&loaded.mesh, &layers);
        if model.is_empty() || model.triangle_count() == 0 {
            return Err(key(&entry.fourcc, &entry.file, &path.display().to_string()));
        }
        baked.insert(model_key.clone(), model);
        Ok(model_key)
    }
}

/// 由 tileset 目录中的地表贴图前缀定位真实腐地贴图（保留原始大小写）。
///
/// 例：`local_data/textures/LordaeronSummer/Lords_Dirt.png` →
/// `local_data/textures/TerrainArt/Blight/Lords_Blight.png`。
fn find_blight_texture(tileset_dir: &Path) -> Option<PathBuf> {
    let mut prefix = None;
    if let Ok(entries) = std::fs::read_dir(tileset_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.to_ascii_lowercase().ends_with(".png") {
                continue;
            }
            let stem = name.trim_end_matches(".png").trim_end_matches(".PNG");
            if let Some((head, _)) = stem.split_once('_') {
                prefix = Some(head.to_string());
                break;
            }
        }
    }
    let prefix = prefix?;
    let root = tileset_dir.parent()?;
    let candidate = root
        .join("TerrainArt/Blight")
        .join(format!("{prefix}_Blight.png"));
    candidate.is_file().then_some(candidate)
}

/// 只读加载腐地贴图；失败以英文结构化错误明确报告，不生成纯色几何。
pub fn load_blight_image(path: Option<&Path>) -> Result<w3_content::RgbaImage, String> {
    let Some(path) = path else {
        return Err(
            "blight_texture: reason=missing_blight_texture expected=local_data/textures/TerrainArt/Blight/<Tileset>_Blight.png hint=\"w3-export --textures-dir local_data/textures\""
                .to_string(),
        );
    };
    load_rgba(path).map_err(|error| {
        format!(
            "blight_texture: reason=decode_failed path={} error={error} hint=\"reexport TerrainArt/Blight with w3-export\"",
            path.display()
        )
    })
}

/// 由只读权威腐地格与不死族建筑占地构造真实贴图四边形（表现层专属）。
///
/// `cells` 为世界坐标的格中心集合（已按只读 `Snapshot` 派生），按稳定序展开
/// 两个三角形；`layer` 是腐地 PNG 在统一 `TextureArray` 中的层索引。
pub fn build_blight_vertices(
    cells: &BTreeSet<(i32, i32)>,
    terrain: &w3_render::TerrainMesh,
    cell_size: f32,
    layer: f32,
) -> Vec<w3_render::SceneVertex> {
    use w3_render::{SceneVertex, TEX_MODE_TEXTURE};
    let mut out = Vec::with_capacity(cells.len() * 6);
    let half = cell_size * 0.5;
    let lift = 0.02;
    for &(cx, cy) in cells {
        let x = terrain.origin[0] + (cx as f32 + 0.5) * cell_size;
        let y = terrain.origin[1] + (cy as f32 + 0.5) * cell_size;
        let corners = [
            [x - half, y - half],
            [x + half, y - half],
            [x - half, y + half],
            [x + half, y + half],
        ]
        .map(|[px, py]| [px, py, terrain.height_at_world(px, py) + lift]);
        let normal = [0.0, 0.0, 1.0];
        let uv = [[0.0, 1.0], [1.0, 1.0], [0.0, 0.0], [1.0, 0.0]];
        for index in [0, 1, 2, 1, 3, 2] {
            out.push(SceneVertex::textured(
                corners[index],
                normal,
                [1.0, 1.0, 1.0, 1.0],
                uv[index],
                layer,
                TEX_MODE_TEXTURE,
                -1.0,
            ));
        }
    }
    out
}
