//! 模型、骨骼动画、队伍色与挂点（表现层数据结构）。
//!
//! 复用上游 `godot_warcraft3/docs/design/asset-convert/` 记录的 MDX 语义：
//! 骨骼（Bone）、动画序列（Sequence）、GeosetAnim、FilterMode、挂点。
//! 转换器产出的 glTF/JSON 留在玩家本机，由 `ModelLibrary` 按路径读取；
//! 本 crate 不提交任何资产（见 ADR 0001）。所有动画采样都是纯表现层
//! `f32` 运算，绝不写回模拟状态。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use glam::{Mat4, Quat, Vec3};
use serde::Deserialize;
use w3_core::EntityView;

use crate::error::RenderError;

/// 默认动画帧率（30 Hz 冻结，见 ADR 0002）。
const DEFAULT_FPS: f32 = 30.0;

fn default_fps() -> f32 {
    DEFAULT_FPS
}

fn default_one() -> f32 {
    1.0
}

fn default_white() -> [f32; 3] {
    [1.0; 3]
}

// ---- 上游转换规格 JSON（glTF / 导出元数据，字段采用 camelCase）----

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoneDef {
    pub name: String,
    #[serde(default)]
    pub parent: Option<usize>,
    #[serde(default)]
    pub pivot: [f32; 3],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceDef {
    pub name: String,
    pub start: f32,
    pub end: f32,
    #[serde(default = "default_fps")]
    pub fps: f32,
    #[serde(default)]
    pub looping: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeosetAnimDef {
    pub geoset: u32,
    #[serde(default = "default_one")]
    pub alpha: f32,
    #[serde(default = "default_white")]
    pub color: [f32; 3],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentDef {
    pub name: String,
    pub bone: usize,
    #[serde(default)]
    pub offset: [f32; 3],
}

/// MDX 材质混合模式（上游 FilterMode）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum FilterMode {
    Opaque,
    Blend,
    Additive,
    AddAlpha,
    Modulate,
    Modulate2x,
}

impl Default for FilterMode {
    fn default() -> Self {
        Self::Opaque
    }
}

impl FilterMode {
    /// 是否需要透明混合（供 GPU 管线选择 blend state）。
    pub fn is_transparent(self) -> bool {
        !matches!(self, Self::Opaque)
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialDef {
    #[serde(default)]
    pub filter_mode: Option<FilterMode>,
    #[serde(default)]
    pub texture: Option<String>,
    #[serde(default)]
    pub team_color: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackDef {
    pub bone: usize,
    pub times: Vec<f32>,
    #[serde(default)]
    pub translations: Vec<[f32; 3]>,
    #[serde(default)]
    pub rotations: Vec<[f32; 4]>,
    #[serde(default)]
    pub scales: Vec<[f32; 3]>,
}

/// 上游 MDX→glTF 转换产物的 JSON 子集。
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelDocument {
    #[serde(default)]
    pub bones: Vec<BoneDef>,
    #[serde(default)]
    pub sequences: Vec<SequenceDef>,
    #[serde(default)]
    pub geoset_anims: Vec<GeosetAnimDef>,
    #[serde(default)]
    pub attachments: Vec<AttachmentDef>,
    #[serde(default)]
    pub materials: Vec<MaterialDef>,
    #[serde(default)]
    pub tracks: Vec<TrackDef>,
}

// ---- 运行时结构 ----

#[derive(Clone, Debug)]
pub struct Bone {
    pub name: String,
    pub parent: Option<usize>,
    pub pivot: [f32; 3],
}

#[derive(Clone, Debug)]
pub struct Sequence {
    pub name: String,
    pub start: f32,
    pub end: f32,
    pub fps: f32,
    pub looping: bool,
}

#[derive(Clone, Debug)]
pub struct Track {
    pub bone: usize,
    pub times: Vec<f32>,
    pub translations: Vec<[f32; 3]>,
    pub rotations: Vec<[f32; 4]>,
    pub scales: Vec<[f32; 3]>,
}

#[derive(Clone, Debug)]
pub struct GeosetAnim {
    pub geoset: u32,
    pub alpha: f32,
    pub color: [f32; 3],
}

#[derive(Clone, Debug)]
pub struct Attachment {
    pub bone: usize,
    pub offset: [f32; 3],
}

#[derive(Clone, Debug)]
pub struct Material {
    pub filter_mode: FilterMode,
    pub texture: Option<String>,
    pub team_color: bool,
}

/// 应用队伍色之后的材质，供 GPU 管线使用。
#[derive(Clone, Debug)]
pub struct ResolvedMaterial {
    pub filter_mode: FilterMode,
    pub texture: Option<String>,
    pub team_color: [f32; 4],
}

impl Material {
    pub fn resolve(&self, owner: u8) -> ResolvedMaterial {
        ResolvedMaterial {
            filter_mode: self.filter_mode,
            texture: self.texture.clone(),
            team_color: if self.team_color {
                team_color(owner)
            } else {
                [1.0; 4]
            },
        }
    }
}

/// 12 支队伍的队伍色（RGBA）。索引按 `owner % 12` 取。
pub const TEAM_COLORS: [[f32; 4]; 12] = [
    [0.89, 0.11, 0.11, 1.0],
    [0.16, 0.35, 0.94, 1.0],
    [0.12, 0.75, 0.35, 1.0],
    [0.55, 0.25, 0.75, 1.0],
    [0.98, 0.95, 0.20, 1.0],
    [0.98, 0.55, 0.10, 1.0],
    [0.20, 0.80, 0.85, 1.0],
    [0.90, 0.35, 0.70, 1.0],
    [0.60, 0.60, 0.60, 1.0],
    [0.45, 0.70, 0.95, 1.0],
    [0.20, 0.45, 0.20, 1.0],
    [0.55, 0.30, 0.15, 1.0],
];

/// 按 `owner` 取队伍色；越界回绕，绝不 panic。
pub fn team_color(owner: u8) -> [f32; 4] {
    TEAM_COLORS[owner as usize % TEAM_COLORS.len()]
}

/// 房间颜色覆盖：`owner`（权威 `PlayerId`）→ `TEAM_COLORS` 索引。
///
/// 纯表现层参数，MUST NOT 进权威状态 / 状态哈希 / 快照。默认恒等映射，
/// 使 `team_color(palette.color_index(owner)) == team_color(owner)`，
/// 未注入房间颜色时所有既有呈现逐字节不变。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TeamPalette {
    mapping: [u8; 12],
}

impl Default for TeamPalette {
    fn default() -> Self {
        let mut mapping = [0u8; 12];
        for (index, value) in mapping.iter_mut().enumerate() {
            *value = index as u8;
        }
        Self { mapping }
    }
}

impl TeamPalette {
    /// 给一个 `owner` 绑定房间颜色索引；越界显式失败，不静默回绕。
    pub fn with_owner(mut self, owner: u8, color_index: u8) -> Result<Self, String> {
        if color_index as usize >= TEAM_COLORS.len() {
            return Err(format!(
                "team_palette: reason=color_index_out_of_range index={color_index} limit={}",
                TEAM_COLORS.len()
            ));
        }
        self.mapping[owner as usize % self.mapping.len()] = color_index;
        Ok(self)
    }

    /// 取该 `owner` 的队伍色索引（恒等映射时等于 `owner % 12`）。
    pub fn color_index(self, owner: u8) -> u8 {
        self.mapping[owner as usize % self.mapping.len()]
    }
}

/// 解析后的模型：骨骼层级、动画序列、关键帧轨道、挂点与材质。
#[derive(Clone, Debug, Default)]
pub struct Model {
    pub bones: Vec<Bone>,
    pub sequences: Vec<Sequence>,
    pub tracks: Vec<Track>,
    pub attachments: BTreeMap<String, Attachment>,
    pub geoset_anims: Vec<GeosetAnim>,
    pub materials: Vec<Material>,
}

fn valid_optional_len(len: usize, times: usize) -> bool {
    len == 0 || len == times
}

/// 取关键帧区间并线性插值 TRS。缺帧 / 空轨道降级为单位矩阵或默认值，
/// 不抛错，保证动画异常不影响呈现也不影响模拟。
fn sample_track(track: &Track, frame: f32) -> Mat4 {
    let times = &track.times;
    let mut k = 0usize;
    while k + 1 < times.len() && times[k + 1] <= frame {
        k += 1;
    }
    let vec3_at = |values: &[[f32; 3]], idx: usize, default: [f32; 3]| -> Vec3 {
        Vec3::from_array(values.get(idx).copied().unwrap_or(default))
    };
    let quat_at = |values: &[[f32; 4]], idx: usize| -> Quat {
        Quat::from_array(values.get(idx).copied().unwrap_or([0.0, 0.0, 0.0, 1.0]))
    };

    let (translation, rotation, scale) = if k + 1 < times.len() && times[k + 1] > times[k] {
        let alpha = ((frame - times[k]) / (times[k + 1] - times[k])).clamp(0.0, 1.0);
        (
            vec3_at(&track.translations, k, [0.0; 3])
                .lerp(vec3_at(&track.translations, k + 1, [0.0; 3]), alpha),
            quat_at(&track.rotations, k).slerp(quat_at(&track.rotations, k + 1), alpha),
            vec3_at(&track.scales, k, [1.0; 3])
                .lerp(vec3_at(&track.scales, k + 1, [1.0; 3]), alpha),
        )
    } else {
        (
            vec3_at(&track.translations, k, [0.0; 3]),
            quat_at(&track.rotations, k),
            vec3_at(&track.scales, k, [1.0; 3]),
        )
    };
    Mat4::from_scale_rotation_translation(scale, rotation, translation)
}

/// 递归累积父链矩阵；`visiting` 防止异常数据里的环导致无限递归。
fn global_matrix(
    index: usize,
    bones: &[Bone],
    locals: &[Mat4],
    cache: &mut [Option<Mat4>],
    visiting: &mut [bool],
) -> Mat4 {
    if let Some(matrix) = cache[index] {
        return matrix;
    }
    if visiting[index] {
        return locals[index];
    }
    visiting[index] = true;
    let local = locals[index];
    let matrix = match bones[index].parent {
        Some(parent) if parent < bones.len() && parent != index => {
            global_matrix(parent, bones, locals, cache, visiting) * local
        }
        _ => local,
    };
    visiting[index] = false;
    cache[index] = Some(matrix);
    matrix
}

impl Model {
    /// 从上游转换规格 JSON 文本解析模型。
    pub fn from_json(text: &str) -> Result<Self, RenderError> {
        let doc: ModelDocument = serde_json::from_str(text)?;
        let bones: Vec<Bone> = doc
            .bones
            .iter()
            .map(|b| Bone {
                name: b.name.clone(),
                parent: b.parent,
                pivot: b.pivot,
            })
            .collect();
        let sequences: Vec<Sequence> = doc
            .sequences
            .iter()
            .map(|s| Sequence {
                name: s.name.clone(),
                start: s.start,
                end: s.end,
                fps: s.fps,
                looping: s.looping,
            })
            .collect();

        let mut tracks = Vec::new();
        for def in &doc.tracks {
            if def.times.is_empty() || def.bone >= bones.len() {
                log::warn!(target: "w3_render", "track skipped: bone={} reason=invalid_index", def.bone);
                continue;
            }
            let times = def.times.len();
            if !valid_optional_len(def.translations.len(), times)
                || !valid_optional_len(def.rotations.len(), times)
                || !valid_optional_len(def.scales.len(), times)
            {
                return Err(RenderError::Model(format!(
                    "track bone={} has mismatched keyframe arrays",
                    def.bone
                )));
            }
            tracks.push(Track {
                bone: def.bone,
                times: def.times.clone(),
                translations: def.translations.clone(),
                rotations: def.rotations.clone(),
                scales: def.scales.clone(),
            });
        }

        let mut attachments = BTreeMap::new();
        for def in &doc.attachments {
            if def.bone >= bones.len() {
                log::warn!(target: "w3_render", "attachment skipped: name={} reason=invalid_bone", def.name);
                continue;
            }
            attachments.insert(
                def.name.clone(),
                Attachment {
                    bone: def.bone,
                    offset: def.offset,
                },
            );
        }

        let geoset_anims = doc
            .geoset_anims
            .iter()
            .map(|g| GeosetAnim {
                geoset: g.geoset,
                alpha: g.alpha,
                color: g.color,
            })
            .collect();
        let materials = doc
            .materials
            .iter()
            .map(|m| Material {
                filter_mode: m.filter_mode.unwrap_or_default(),
                texture: m.texture.clone(),
                team_color: m.team_color,
            })
            .collect();

        Ok(Self {
            bones,
            sequences,
            tracks,
            attachments,
            geoset_anims,
            materials,
        })
    }

    /// 从本机文件加载；缺失 / 不可读时返回 `RenderError::Asset`，
    /// 由调用方降级为"单位不显示"。
    pub fn from_path(path: &Path) -> Result<Self, RenderError> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| RenderError::Asset(format!("path={} error={}", path.display(), e)))?;
        Self::from_json(&text)
    }

    /// 动画序列时长（秒）。
    pub fn sequence_duration(&self, sequence: usize) -> f32 {
        match self.sequences.get(sequence) {
            Some(seq) => {
                let fps = if seq.fps > 0.0 { seq.fps } else { DEFAULT_FPS };
                (seq.end - seq.start).max(0.0) / fps
            }
            None => 0.0,
        }
    }

    /// 按名字查找序列索引，用于事件驱动的动画切换。
    pub fn sequence_index_by_name(&self, name: &str) -> Option<usize> {
        self.sequences.iter().position(|s| s.name == name)
    }

    fn sequence_frame(&self, sequence: usize, time_seconds: f32) -> f32 {
        let seq = match self.sequences.get(sequence) {
            Some(seq) => seq,
            None => return 0.0,
        };
        let fps = if seq.fps > 0.0 { seq.fps } else { DEFAULT_FPS };
        let span = (seq.end - seq.start).max(1.0);
        let elapsed = time_seconds.max(0.0) * fps;
        if seq.looping {
            seq.start + (elapsed % span)
        } else {
            seq.start + elapsed.min(span)
        }
    }

    /// 在给定表现层时刻采样所有骨骼的全局矩阵（长度 = `bones.len()`）。
    /// 纯函数，不依赖墙钟、不写回任何状态。
    pub fn sample(&self, sequence: usize, time_seconds: f32) -> Vec<Mat4> {
        let count = self.bones.len();
        if count == 0 {
            return Vec::new();
        }
        let frame = self.sequence_frame(sequence, time_seconds);
        let mut locals = vec![Mat4::IDENTITY; count];
        for track in &self.tracks {
            if track.bone < count {
                locals[track.bone] = sample_track(track, frame);
            }
        }
        let mut cache = vec![None; count];
        let mut visiting = vec![false; count];
        (0..count)
            .map(|i| global_matrix(i, &self.bones, &locals, &mut cache, &mut visiting))
            .collect()
    }

    /// 挂点世界坐标：用骨骼全局矩阵变换挂点偏移。
    pub fn attachment_world(&self, name: &str, globals: &[Mat4]) -> Option<Vec3> {
        let attachment = self.attachments.get(name)?;
        let matrix = globals.get(attachment.bone)?;
        Some(matrix.transform_point3(Vec3::from_array(attachment.offset)))
    }
}

/// 席位（`owner`）对应的段模型键（表现层只读，Q3）。
///
/// `w3-core` 的 `EntityView` 无 `def_id`、`complete_production` 只
/// `entities.spawn()+units.insert()`、不发 `Spawned` 事件，故运行时
/// `Train` / `Build` 新实体无法精确取得 DefId。改由 `owner` 席位反推
/// 所属族段（`1xx` 人族 / `2xx` 兽族 / `9xx` 中立）+ 只读 `speed`
/// （建筑 `0`、可移动单位 `> 0`）派生该段代表真实模型键。段键表由装配层
/// 从 `w3-content::ENTITY_MODEL_FILES` 只读注入，MUST NOT 进权威状态 /
/// 状态哈希 / 快照（ADR 0002）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeatModels {
    /// 该族段可移动单位的代表真实模型键。
    pub unit_key: String,
    /// 该族段建筑的代表真实模型键。
    pub building_key: String,
}

/// 运行时实体未命中任何类型 / 席位绑定、回落 `"default"` 时的回退原因。
pub const REASON_MODEL_KEY_MISSING: &str = "reason=model_key_missing";
/// 已解析到真实模型键但本机 glTF / 烘焙网格缺失时的回退原因。
pub const REASON_ASSET_MISSING: &str = "reason=asset_missing";

/// 模型键解析结果（表现层只读，含显式可诊断回退原因）。
///
/// `reason` 为 `Some` 时表示走了**显式**回退，消费方 MUST 以英文结构化
/// `key=value` 日志记录；`None` 表示命中真实键、不降级（Q3 / C9）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelResolution {
    /// 采用的模型键；`None` 表示连 `"default"` 都缺失（实例不显示）。
    pub key: Option<String>,
    /// 回退原因（英文结构化常量），`None` 表示正常命中。
    pub reason: Option<&'static str>,
}

/// 本机模型库：`key → Model`、`owner → key`、`实体 ID → key` 绑定，
/// 以及 Q3 的 `席位 owner → 段模型键` 绑定。
/// 资源缺失时 `resolve` 返回 `None`，实例降级为不显示（spec Scenario）。
#[derive(Default)]
pub struct ModelLibrary {
    models: BTreeMap<String, Model>,
    bindings: BTreeMap<u8, String>,
    /// 按实体 ID 绑定的类型标签（表现层专属，不进权威状态）。
    entity_bindings: BTreeMap<u64, String>,
    /// 已由预展开真实 glTF 静态顶点呈现的派生实体：不再绘制动态占位几何。
    static_only_entities: BTreeSet<u64>,
    /// 运行时动态实体的席位段模型键（Q3，表现层只读，装配期注入）。
    seat_bindings: BTreeMap<u8, SeatModels>,
}

impl ModelLibrary {
    pub fn insert(&mut self, key: impl Into<String>, model: Model) {
        self.models.insert(key.into(), model);
    }

    pub fn bind_team(&mut self, owner: u8, key: &str) {
        self.bindings.insert(owner, key.to_string());
    }

    /// 按实体 ID 绑定类型标签，使不同单位类型呈现不同几何；
    /// 该绑定是纯表现层数据，MUST NOT 进入权威状态、状态哈希或快照。
    pub fn bind_entity(&mut self, entity_id: u64, key: &str) {
        self.static_only_entities.remove(&entity_id);
        self.entity_bindings.insert(entity_id, key.to_string());
    }

    /// 标记实体由静态预展开的真实 glTF 顶点呈现（地图装饰 / 树木派生实体）。
    /// 动态实例不再绘制任何占位几何，也不产生 `model_key_missing` 告警；
    /// 纯表现层只读绑定，MUST NOT 反写权威状态 / 哈希 / 快照。
    pub fn bind_static_only(&mut self, entity_id: u64) {
        self.entity_bindings.remove(&entity_id);
        self.static_only_entities.insert(entity_id);
    }

    /// 只读查询实体是否由静态真实模型顶点呈现。
    pub fn is_static_only(&self, entity_id: u64) -> bool {
        self.static_only_entities.contains(&entity_id)
    }

    /// 注入某席位（`owner`）的段模型键（Q3，装配期按 `FactionSelection`
    /// 从只读 `ENTITY_MODEL_FILES` 键表派生）。纯表现层数据，
    /// MUST NOT 进权威状态 / 状态哈希 / 快照（ADR 0002）。
    pub fn bind_seat(&mut self, owner: u8, unit_key: &str, building_key: &str) {
        self.seat_bindings.insert(
            owner,
            SeatModels {
                unit_key: unit_key.to_string(),
                building_key: building_key.to_string(),
            },
        );
    }

    /// 只读某席位段绑定（验收 / 诊断用）。
    pub fn seat(&self, owner: u8) -> Option<&SeatModels> {
        self.seat_bindings.get(&owner)
    }

    /// 只读某实体的精确 `EntityId → key` 绑定（帧 0 应用后核对用）。
    ///
    /// 只给装配层 / 验收读取绑定真值，不含资产可用性判断；不反写任何
    /// 权威状态，MUST NOT 进入状态哈希 / 快照（ADR 0002）。
    pub fn entity_binding(&self, entity_id: u64) -> Option<&str> {
        self.entity_bindings.get(&entity_id).map(String::as_str)
    }

    pub fn get(&self, key: &str) -> Option<&Model> {
        self.models.get(key)
    }

    /// 把实体映射到模型 key：优先按实体 ID 的类型绑定，其次按 `owner`
    /// 的队伍绑定，最后回退 `"default"`；库里没有该 key 时返回 `None`。
    ///
    /// 保持既有签名与逐字节语义（Q3 不改旧入口）；可诊断版本见
    /// [`ModelLibrary::resolve_with_reason`]，它额外按 `owner` 席位段 +
    /// 只读 `speed` 派生运行时动态实体的真实模型键（Q3）。
    pub fn resolve(&self, entity: &EntityView) -> Option<String> {
        let key = self
            .entity_bindings
            .get(&entity.id)
            .or_else(|| self.bindings.get(&entity.owner))
            .cloned()
            .unwrap_or_else(|| "default".to_string());
        self.models.contains_key(&key).then_some(key)
    }

    /// 可诊断的模型键解析（Q3 生产入口）。
    ///
    /// 优先级：① 装配期 `EntityId → key` 精确绑定；② `owner` 席位段绑定
    /// 按只读 `EntityView.speed`（建筑 `0` / 单位 `> 0`）选代表真实模型键；
    /// ③ 既有 `owner → key` 队伍绑定；④ 显式可诊断的 `"default"` 最后兜底。
    /// ①②③ 命中但该 key 未插入库（本机 glTF 缺失）时以
    /// [`REASON_ASSET_MISSING`] 标注；落到 ④ 时以
    /// [`REASON_MODEL_KEY_MISSING`] 标注，MUST NOT 静默降级、MUST NOT 只在
    /// 「无本机资产」时才可诊断（godot `wc3_game_cursor.gd:219` / C9）。
    ///
    /// 只读派生、确定性（同一 `EntityView` + 同一席位表 → 同一键与原因），
    /// 不反写模拟状态、不进哈希 / 快照（ADR 0002）。
    pub fn resolve_with_reason(&self, entity: &EntityView) -> ModelResolution {
        // ⓪ 已由静态预展开真实 glTF 呈现的派生实体：不绘制动态实例，不算缺键。
        if self.static_only_entities.contains(&entity.id) {
            return ModelResolution {
                key: None,
                reason: None,
            };
        }
        // ① 装配期 frame-0 实体：精确类型绑定优先（P8.0 既有 12 键）。
        if let Some(key) = self.entity_bindings.get(&entity.id) {
            return self.finish_resolve(key.clone());
        }
        // ② 运行时动态实体：owner 席位段 + 只读 speed 派生段代表键。
        if let Some(seat) = self.seat_bindings.get(&entity.owner) {
            let key = if entity.speed == 0 {
                seat.building_key.clone()
            } else {
                seat.unit_key.clone()
            };
            return self.finish_resolve(key);
        }
        // ③ 既有队伍绑定（兼容）。
        if let Some(key) = self.bindings.get(&entity.owner) {
            return self.finish_resolve(key.clone());
        }
        // ④ 显式可诊断最后兜底：保留 `"default"`，但明确标注缺键。
        let key = self
            .models
            .contains_key("default")
            .then(|| "default".to_string());
        ModelResolution {
            key,
            reason: Some(REASON_MODEL_KEY_MISSING),
        }
    }

    /// 收尾解析：真实键已在库 → 直接采用；缺失 → 回落到 `"default"`
    /// 并以 [`REASON_ASSET_MISSING`] 显式标注（不静默产出错误族键）。
    fn finish_resolve(&self, key: String) -> ModelResolution {
        if self.models.contains_key(&key) {
            return ModelResolution {
                key: Some(key),
                reason: None,
            };
        }
        let default = self
            .models
            .contains_key("default")
            .then(|| "default".to_string());
        ModelResolution {
            key: default,
            reason: Some(REASON_ASSET_MISSING),
        }
    }

    /// 按席位段模型库的全部键插入占位 `Model`（供 `synthetic_library` 装配，
    /// 使 `resolve_with_reason` 命中真实段键；真实 glTF 网格仍由
    /// `Scene::set_entity_models` 注入）。纯表现层，不进权威状态。
    pub fn insert_placeholder(&mut self, key: &str) {
        self.models.entry(key.to_string()).or_default();
    }

    /// 从本机目录加载所有 `*.json` 模型，文件名（去扩展名）作为 key。
    /// 单个非法文件只记录警告并跳过，不阻断其余资源。
    pub fn load_dir(&mut self, dir: &Path) -> Result<usize, RenderError> {
        let entries = std::fs::read_dir(dir)
            .map_err(|e| RenderError::Asset(format!("dir={} error={}", dir.display(), e)))?;
        let mut loaded = 0usize;
        for entry in entries {
            let path = entry?.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let key = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_string();
            match Model::from_path(&path) {
                Ok(model) => {
                    self.models.insert(key, model);
                    loaded += 1;
                }
                Err(error) => {
                    log::warn!(target: "w3_render", "model skipped: key={} error={}", key, error);
                }
            }
        }
        Ok(loaded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3_core::SCALE;

    const DOC: &str = r#"{
        "bones": [
            {"name": "root", "parent": null, "pivot": [0,0,0]},
            {"name": "hand", "parent": 0, "pivot": [1,0,0]}
        ],
        "sequences": [
            {"name": "stand", "start": 0, "end": 30, "fps": 30, "looping": true}
        ],
        "attachments": [
            {"name": "weapon", "bone": 1, "offset": [0,0,1]}
        ],
        "materials": [
            {"filterMode": "Blend", "teamColor": true}
        ],
        "geosetAnims": [
            {"geoset": 0, "alpha": 1.0}
        ],
        "tracks": [
            {"bone": 0, "times": [0, 30],
             "translations": [[0,0,0],[1,0,0]],
             "rotations": [[0,0,0,1],[0,0,0,1]],
             "scales": [[1,1,1],[1,1,1]]}
        ]
    }"#;

    fn entity(owner: u8) -> EntityView {
        EntityView {
            id: 1,
            x: 0,
            y: 0,
            facing: 0,
            speed: 3 * SCALE,
            hp: 100,
            owner,
            alive: true,
            has_target: false,
        }
    }

    #[test]
    fn parses_document_and_samples_animation() {
        let model = Model::from_json(DOC).unwrap();
        assert_eq!(model.bones.len(), 2);
        assert_eq!(model.sequences.len(), 1);
        assert_eq!(model.attachments.len(), 1);
        assert_eq!(model.materials[0].filter_mode, FilterMode::Blend);
        assert!(model.sequence_duration(0) - 1.0 < 1e-6);

        let at_start = model.sample(0, 0.0);
        let at_mid = model.sample(0, 0.5);
        let start_x = at_start[0].to_cols_array()[12];
        let mid_x = at_mid[0].to_cols_array()[12];
        assert!(start_x.abs() < 1e-6, "start_x={start_x}");
        assert!((mid_x - 0.5).abs() < 1e-4, "mid_x={mid_x}");

        // 循环：2 秒回绕到接近起点。
        let wrapped = model.sample(0, 2.0);
        assert!(wrapped[0].to_cols_array()[12].abs() < 1e-6);
    }

    #[test]
    fn attachment_follows_bone_matrix() {
        let model = Model::from_json(DOC).unwrap();
        let globals = model.sample(0, 0.0);
        let point = model.attachment_world("weapon", &globals).unwrap();
        assert!((point.x).abs() < 1e-6);
        assert!((point.z - 1.0).abs() < 1e-6);
        assert!(model.attachment_world("missing", &globals).is_none());
    }

    #[test]
    fn team_color_and_material_resolution() {
        assert_eq!(team_color(0), TEAM_COLORS[0]);
        assert_eq!(team_color(12), TEAM_COLORS[0]);
        let model = Model::from_json(DOC).unwrap();
        let resolved = model.materials[0].resolve(2);
        assert_eq!(resolved.filter_mode, FilterMode::Blend);
        assert!(resolved.filter_mode.is_transparent());
        assert_eq!(resolved.team_color, team_color(2));
    }

    /// 房间颜色覆盖：默认恒等逐字节不变，注入后按 owner 取房间色，
    /// 越界索引显式失败（改坏验红）。
    #[test]
    fn team_palette_overrides_owner_color_strictly() {
        let identity = TeamPalette::default();
        for owner in [0u8, 1, 2, 11, 12] {
            assert_eq!(team_color(identity.color_index(owner)), team_color(owner));
        }
        let palette = TeamPalette::default()
            .with_owner(1, 3)
            .and_then(|palette| palette.with_owner(2, 11))
            .unwrap();
        assert_eq!(team_color(palette.color_index(1)), TEAM_COLORS[3]);
        assert_eq!(team_color(palette.color_index(2)), TEAM_COLORS[11]);
        assert_eq!(team_color(palette.color_index(3)), team_color(3));
        assert!(
            palette
                .with_owner(4, 12)
                .unwrap_err()
                .contains("color_index_out_of_range")
        );
    }

    #[test]
    fn missing_and_bound_models() {
        let mut library = ModelLibrary::default();
        assert_eq!(library.resolve(&entity(0)), None);
        library.insert("default", Model::from_json(DOC).unwrap());
        assert_eq!(library.resolve(&entity(0)), Some("default".into()));
        library.bind_team(0, "footman");
        assert_eq!(library.resolve(&entity(0)), None);
        library.insert("footman", Model::default());
        assert_eq!(library.resolve(&entity(0)), Some("footman".into()));
    }

    #[test]
    fn mismatched_keyframe_arrays_are_rejected() {
        let bad = DOC.replace("[[0,0,0],[1,0,0]]", "[[0,0,0]]");
        assert!(matches!(Model::from_json(&bad), Err(RenderError::Model(_))));
    }

    #[test]
    fn missing_file_returns_asset_error() {
        let result = Model::from_path(Path::new("does-not-exist/model.json"));
        assert!(matches!(result, Err(RenderError::Asset(_))));
    }
}
