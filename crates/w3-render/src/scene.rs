//! 只读消费边界与表现层场景状态。
//!
//! `Scene` 是表现层**唯一**持有实体状态的地方：它只消费 `WorldView` 的
//! 所有权拷贝与 `Event` 切片，从不持有 `RtsMatch`，因此结构上无法反写
//! 任何权威模拟状态（见 ADR 0002 与 `3d-rendering` spec）。
//! 视觉插值、动画切换、模型缺失降级全部只改本结构内的 `f32` / 枚举数据。

use std::collections::{BTreeMap, BTreeSet};

use w3_content::RgbaImage;
use w3_core::{Event, EventKind, SCALE, WorldView};

use crate::gpu::{
    CAMERA_HORIZONTAL, CAMERA_NEAR_PLANE, CAMERA_OPENING_PRESET, Camera,
    camera_preset_pitch_degrees,
};
use crate::model::{
    ModelLibrary, REASON_ASSET_MISSING, REASON_MODEL_KEY_MISSING, TeamPalette, team_color,
};
use crate::model_geometry::{
    BakedModel, ENTITY_DISPLAY_SCALE, MODEL_DISPLAY_SCALE, ModelTransform, expand_model_with_team,
};
use crate::orientation::Facing;
use crate::terrain::{TerrainMesh, TerrainVertex};

/// 定点世界坐标（Q47.16）→ 表现层 `f32` 世界单位。
pub const fn world_to_f32(raw: i64) -> f32 {
    raw as f32 / SCALE as f32
}

/// 把只读视图的离散角解释为绕 +Z 的弧度，沿用静态摆放的朝向约定。
pub fn facing_to_radians(raw: i64) -> f32 {
    Facing::from_discrete(raw).radians()
}

/// 一帧只读输入：调用方从 `RtsMatch::read_view()` / `drain_events()` 取得。
/// 生命周期只覆盖一次 `consume` 调用，`Scene` 不会保存它。
pub struct FrameInput<'a> {
    pub view: &'a WorldView,
    pub events: &'a [Event],
}

/// 一帧表现层迷雾可见性输入（P8.5e / R10.1 / R10.5）。
///
/// 调用方在本 crate 之外从只读 `WorldView` 与表现层三态网格派生两组编号；
/// 本结构只携带 owned 整数集合，不持有 `RtsMatch`、不进权威状态 / 状态哈希 /
/// 快照 / `first_difference()`。`visible_entity_ids` 按本帧只读视图重建，
/// `remembered_entity_ids` 只用于 FOGGED 格冻结上一已知态；MASKED 格不在
/// 任一集合内，既不绘制也不冻结。`BTreeSet` 保证稳定顺序、无 `HashMap`
/// 迭代顺序 / 墙钟 / 渲染帧率 / 独立随机源。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RenderFogVisibility {
    /// 当前 VISIBLE 格内可呈现的实体编号（己方单位由调用方恒纳入）。
    pub visible_entity_ids: BTreeSet<u64>,
    /// FOGGED 格内按上一已知态冻结呈现的实体编号。
    pub remembered_entity_ids: BTreeSet<u64>,
}

/// 纹理采样模式（写入顶点 `tex_mode`，由片元着色器分支）。
/// - `0` 顶点色：`color` 即最终颜色（程序化几何 / 无贴图资产 / 纯色水体）。
/// - `1` 纹理不透明：采样 `texture_2d_array` 第 `tex_layer` 层。
/// - `2` 纹理 + alpha test：采样并对 alpha 低于阈值者 `discard`（树叶 / 旗帜）。
pub const TEX_MODE_COLOR: f32 = 0.0;
pub const TEX_MODE_TEXTURE: f32 = 1.0;
pub const TEX_MODE_ALPHA_TEST: f32 = 2.0;
/// 纹理 alpha 在实体队伍色和漫反射 RGB 间混合，输出仍不透明。
pub(crate) const TEX_MODE_TEAM_COLOR: f32 = 3.0;
/// 地表图集的底层与四角过渡层。
const TEX_MODE_TERRAIN_ATLAS: f32 = 4.0;
/// 动态实体加法材质：保留源 alpha，绘制时使用独立混合状态。
pub(crate) const TEX_MODE_ADDITIVE: f32 = 5.0;

/// 镜头遮挡剔除的视线通道半径（世界单位）。
///
/// `[待核]` 取值由本机组图离屏 A-B 对照与 10 / 12 / 14 半径扫描选定：
/// 10 的 `[25,25,29]` 背景占比 11.111% 最低、土黄 / 中性地面占比
/// 17.969% 最高、≥100px 背景连通域 24 个最少，目视亦保留更完整的
/// 左侧树冠与左上模型。判据是本机组图目视 + 像素统计，不来自相机
/// 数据表、不含导出资产、不入库。纯表现层 `f32`，不进权威状态 /
/// 哈希 / 快照。
///
/// 已知限制：剔除树冠后会暴露既存的菱形缺块，精确 RGB `(25,25,29)`
/// 即 `CLEAR_COLOR_SRGB`，属无片元覆盖的背景露出，不是地表层 PNG
/// 全黑（全黑会得 `(0,0,0)`）。形状是斜视下的 2×2 地形格，剔除前
/// 被树冠遮住、更早的离屏图亦有。本轮只做遮挡剔除、不修该呈现层
/// 根因，也不声称开局画面已与经典截图一致。
const OCCLUSION_RADIUS: f32 = 10.0;
/// 视线通道在 `eye → target` 线段参数 `t` 上的远端比例上限。
///
/// 只剔除比焦点更靠近眼位的遮挡物，末端留出的余量对应焦点附近空地，
/// 避免把玩家要看的近处摆放一并剔除。纯表现层常量。
const OCCLUSION_FAR_RATIO: f32 = 0.85;

/// 三角形重心是否落在 `eye → target` 视线通道内且比 `target` 更靠近眼位。
///
/// `t` 为重心在线段上的投影参数；下界由近裁剪面换算，上界为
/// [`OCCLUSION_FAR_RATIO`]；`d` 是到线段所在直线的垂直距离，与
/// [`OCCLUSION_RADIUS`] 比较。纯 `f32` 确定性判据，无随机源、无集合迭代。
fn triangle_occludes_sightline(centroid: [f32; 3], eye: [f32; 3], target: [f32; 3]) -> bool {
    let direction = [target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]];
    let length_sq =
        direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2];
    if length_sq <= 0.0 {
        return false;
    }
    let delta = [
        centroid[0] - eye[0],
        centroid[1] - eye[1],
        centroid[2] - eye[2],
    ];
    let t =
        (delta[0] * direction[0] + delta[1] * direction[1] + delta[2] * direction[2]) / length_sq;
    let near_t = CAMERA_NEAR_PLANE / length_sq.sqrt();
    if t <= near_t || t >= OCCLUSION_FAR_RATIO {
        return false;
    }
    let mut distance_sq = 0.0;
    for axis in 0..3 {
        let offset = delta[axis] - t * direction[axis];
        distance_sq += offset * offset;
    }
    distance_sq < OCCLUSION_RADIUS * OCCLUSION_RADIUS
}

/// 按视线通道整三角形剔除静态真实模型顶点，保持原有顺序。
pub(crate) fn append_static_models_with_occlusion(
    vertices: &mut Vec<SceneVertex>,
    models: &[SceneVertex],
    eye: [f32; 3],
    target: [f32; 3],
) {
    let mut chunks = models.chunks_exact(3);
    for triangle in chunks.by_ref() {
        let centroid = [
            (triangle[0].position[0] + triangle[1].position[0] + triangle[2].position[0]) / 3.0,
            (triangle[0].position[1] + triangle[1].position[1] + triangle[2].position[1]) / 3.0,
            (triangle[0].position[2] + triangle[1].position[2] + triangle[2].position[2]) / 3.0,
        ];
        if !triangle_occludes_sightline(centroid, eye, target) {
            vertices.extend_from_slice(triangle);
        }
    }
    // 非 3 倍数尾部原样保留，维持旧行为的逐顶点顺序。
    vertices.extend_from_slice(chunks.remainder());
}

/// 3×3 旋转矩阵（列向量语义）：三列依次是局部 +X / +Y / +Z 变换后的世界方向。
///
/// 只承载逐帧 billboard 的纯表现层 `f32` 推导，MUST NOT 进入权威状态 /
/// FNV-1a 状态哈希 / 快照 / `first_difference()`（ADR 0002）。
pub type BillboardRotation = [[f32; 3]; 3];

/// 逐帧 billboard 退化模式（仅供反向验证注入，生产实现恒为 [`Self::None`]）。
///
/// 参考 `CODEBUDDY.md §5` 形态① / ②：两类缺陷态都真经
/// [`Scene::build_vertices_with_occlusion`] 的生产展开路径，只是把「按当前
/// 相机射线重算」替换为固定射线来源，用以证明判据非恒真。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BillboardDefectMode {
    /// 正式态：每帧由当前相机位姿的逆旋转射线重算节点局部旋转。
    #[default]
    None,
    /// 缺陷态①：退回装配期一次性整树后仰，固定的常量射线不随相机更新。
    AssemblyTilt,
    /// 缺陷态②：相机变化后不更新，冻结在默认相机的首帧朝向。
    FrozenOnCameraChange,
}

/// 逐帧 billboard 节点组：pivot + 局部偏移顶点组在静态顶点流中的范围。
///
/// 参考 Warsmash `viewer5/SkeletalNode.java:134-200`（三分支取 `billboardedVectors[6]`
/// 求节点局部旋转、父级逆旋转参与复合）与 godot
/// `tools/godot/import_billboard_pose.gd`（相机朝向替换源骨骼旋转、保留
/// pivot / scale）的**语义**，不复制其代码。本机导出 glTF 无 MDX 骨骼节点 /
/// billboard 标志位 / pivot 元数据，故由装配层按 `ModelClass::Tree` 既有分类
/// 以摆放原点作 pivot、`static_model_vertices[start..start+len]` 的位置减
/// `pivot` 作局部偏移；`parent_yaw` 是导出 `angle` 已烘焙进顶点的父级旋转。
/// 全部为表现层只读派生数据，MUST NOT 进权威状态 / 状态哈希 / 快照。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BillboardNodeGroup {
    /// 摆放原点（世界单位），节点旋转中心。
    pub pivot: [f32; 3],
    /// 装配期已烘焙进顶点与法线的父级 yaw（弧度）。
    pub parent_yaw: f32,
    /// 局部偏移顶点组在 `static_model_vertices` 中的起始下标。
    pub start: usize,
    /// 局部偏移顶点组的顶点数（保持装配期逐顶点顺序）。
    pub len: usize,
}

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize3(v: [f32; 3]) -> Option<[f32; 3]> {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if !length.is_finite() || length <= 1.0e-6 {
        return None;
    }
    Some([v[0] / length, v[1] / length, v[2] / length])
}

/// 矩阵乘（列向量语义）：结果的第 `i` 列是 `a` 作用于 `b` 的第 `i` 列。
fn mat_mul3(a: BillboardRotation, b: BillboardRotation) -> BillboardRotation {
    [
        apply_rotation(a, b[0]),
        apply_rotation(a, b[1]),
        apply_rotation(a, b[2]),
    ]
}

/// 把旋转作用于向量：`r[0]·v.x + r[1]·v.y + r[2]·v.z`。
pub fn apply_rotation(r: BillboardRotation, v: [f32; 3]) -> [f32; 3] {
    [
        r[0][0] * v[0] + r[1][0] * v[1] + r[2][0] * v[2],
        r[0][1] * v[0] + r[1][1] * v[1] + r[2][1] * v[2],
        r[0][2] * v[0] + r[1][2] * v[1] + r[2][2] * v[2],
    ]
}

/// 世界空间相机射线（Warsmash `billboardedVectors[6]` 语义）。
///
/// `Camera::matrix` 的 `look_at_rh` 视矩阵是相机世界旋转的逆；取该逆的共轭
/// （即相机世界旋转，列为 right / up / backward）把相机空间射线 `[0,0,-1]`
/// 变换到世界空间，得到 `eye → target`。只由 [`Camera::eye_and_target`] 的
/// 只读位姿与地形推导，与 `Camera::matrix` / `ScreenProjection` 同源、不立
/// 第二套投影口径；退化位姿显式返回 `None`，不静默取随机朝向。
pub fn billboard_camera_ray(camera: &Camera, terrain: &TerrainMesh) -> Option<[f32; 3]> {
    let (eye, target) = camera.eye_and_target(terrain);
    normalize3([target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]])
}

/// 装配期一次性后仰对应的固定相机射线（仅供缺陷态注入与口径核对）。
///
/// 由 [`CAMERA_HORIZONTAL`] 与开局档俯角复算，与
/// `w3-client::camera::opening_camera_azimuth()` 同源；不含相机运行时位姿、
/// 不含任何 MDX 标志位臆造映射。纯表现层常量派生。
pub fn billboard_assembly_ray() -> Option<[f32; 3]> {
    let [hx, hy] = CAMERA_HORIZONTAL;
    let horizontal = hx.hypot(hy);
    let pitch = camera_preset_pitch_degrees(CAMERA_OPENING_PRESET).to_radians();
    let (sin, cos) = pitch.sin_cos();
    normalize3([-hx / horizontal * cos, -hy / horizontal * cos, -sin])
}

/// 在右手 Z-up 空间构造节点旋转：局部 +X、+Y、+Z 分别对齐相机右方、视线、上方。
/// 垂直射线令 right 退化时返回 None；不把此几何近似当成经典 MDX 标志语义。
pub fn billboard_world_rotation(ray: [f32; 3]) -> Option<BillboardRotation> {
    let backward = [-ray[0], -ray[1], -ray[2]];
    let right = normalize3(cross3([0.0, 0.0, 1.0], backward))?;
    let up = cross3(backward, right);
    Some([right, ray, up])
}

/// 顶点已随父级绕 +Z 旋转，先消去父级角，再作用节点期望的世界旋转。
pub fn billboard_local_rotation(world: BillboardRotation, parent_yaw: f32) -> BillboardRotation {
    let (sin, cos) = parent_yaw.sin_cos();
    let parent_inverse = [[cos, -sin, 0.0], [sin, cos, 0.0], [0.0, 0.0, 1.0]];
    mat_mul3(world, parent_inverse)
}

/// 围绕 pivot 逐帧展开局部偏移顶点组，位置与法线同步旋转。
///
/// 只改 `SceneVertex` 的 `position` / `normal`，UV / 层 / 采样模式 / 顶点数 /
/// 逐顶点顺序均不变；组范围异常时以英文结构化 `key=value` 日志明确报告并
/// 跳过该组，不静默降级、不 panic。纯表现层只读派生，稳定顺序、无墙钟 /
/// `HashMap` 迭代顺序 / 独立随机源。
pub(crate) fn expand_billboard_node_groups(
    vertices: &mut [SceneVertex],
    groups: &[BillboardNodeGroup],
    world: BillboardRotation,
) {
    for group in groups {
        let Some(end) = group.start.checked_add(group.len) else {
            log::warn!(
                target: "w3_render",
                "billboard group skipped: reason=range_overflow start={} len={}",
                group.start,
                group.len
            );
            continue;
        };
        let Some(slice) = vertices.get_mut(group.start..end) else {
            log::warn!(
                target: "w3_render",
                "billboard group skipped: reason=range_out_of_bounds start={} len={} vertices={}",
                group.start,
                group.len,
                vertices.len()
            );
            continue;
        };
        let local = billboard_local_rotation(world, group.parent_yaw);
        for vertex in slice {
            let offset = [
                vertex.position[0] - group.pivot[0],
                vertex.position[1] - group.pivot[1],
                vertex.position[2] - group.pivot[2],
            ];
            let rotated = apply_rotation(local, offset);
            vertex.position = [
                group.pivot[0] + rotated[0],
                group.pivot[1] + rotated[1],
                group.pivot[2] + rotated[2],
            ];
            vertex.normal = apply_rotation(local, vertex.normal);
        }
    }
}

/// 地形 GPU 平铺贴图在统一 `texture_2d_array` 中的层索引。
///
/// 由装配层把 6 张地表 tileset + 1 张水贴图追加到模型贴图数组后注入
/// [`Scene`]；`build_vertices` 据此让地形改走 GPU 逐像素平铺采样，而不再用
/// CPU 逐顶点颜色（后者三角形内是插值纯色，无法呈现贴图细节）。层索引均为
/// 表现层 `f32`，负数表示该层缺失、对应顶点回退到纯色。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerrainTextureLayers {
    /// 6 张地表 tileset 层索引，与 `groundTextures` 的 0..5 对应。
    pub ground: [f32; 6],
    /// 水面贴图层索引；负数表示无水贴图、水顶点回退半透明纯色。
    pub water: f32,
}

/// GPU 顶点；`#[repr(C)]` + `bytemuck::Pod`，可直接上传。
///
/// 位置 / 法线 / 颜色之外新增贴图 UV、数组纹理层与采样模式，供真 GPU 纹理
/// 管线使用；`surface` 保留旧语义（地表索引 / 单位 -1），供 HUD 与 CPU 验收。
/// 全部字段为 `f32`，15 个分量 = 60 字节，无 padding，`Pod` 合法。
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct SceneVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 4],
    /// 贴图 UV（地形为世界平铺坐标，模型为 glTF UV）。
    pub uv: [f32; 2],
    /// `texture_2d_array` 层索引；负值表示不使用纹理。
    pub tex_layer: f32,
    /// [`TEX_MODE_COLOR`] / [`TEX_MODE_TEXTURE`] / [`TEX_MODE_ALPHA_TEST`]。
    pub tex_mode: f32,
    /// 地表索引；单位标记为 -1。
    pub surface: f32,
}

impl SceneVertex {
    /// 构造纯顶点色顶点（程序化几何 / 测试 / 纯色），采样模式为 `COLOR`。
    /// 保留既有路径语义，纹理相关字段取中性值。
    pub fn colored(position: [f32; 3], normal: [f32; 3], color: [f32; 4], surface: f32) -> Self {
        Self {
            position,
            normal,
            color,
            uv: [0.0, 0.0],
            tex_layer: -1.0,
            tex_mode: TEX_MODE_COLOR,
            surface,
        }
    }

    /// 构造纹理采样顶点（地形 / 真实 glTF 模型）。
    pub fn textured(
        position: [f32; 3],
        normal: [f32; 3],
        color: [f32; 4],
        uv: [f32; 2],
        tex_layer: f32,
        tex_mode: f32,
        surface: f32,
    ) -> Self {
        Self {
            position,
            normal,
            color,
            uv,
            tex_layer,
            tex_mode,
            surface,
        }
    }
}

/// 表现层实例：`EntityId → 视觉状态`。全部为派生数据，绝不回写内核。
#[derive(Clone, Debug, PartialEq)]
pub struct Instance {
    pub id: u64,
    /// 插值后的当前视觉位置（世界单位）。
    pub x: f32,
    pub y: f32,
    /// 上一帧 / 本帧逻辑位置，用于两帧之间插值。
    pub prev_x: f32,
    pub prev_y: f32,
    pub target_x: f32,
    pub target_y: f32,
    /// 朝向（弧度）。
    pub facing: f32,
    pub team: u8,
    pub hp: i64,
    pub alive: bool,
    /// 模型资源键；`None` 表示资源缺失，单位不显示。
    pub model_key: Option<String>,
    /// 当前动画序列索引。
    pub sequence: usize,
}

impl Instance {
    /// 两帧之间视觉插值：只改 `x` / `y`，不触碰 `target_*` 或任何权威状态。
    pub fn interpolate(&mut self, alpha: f32) {
        let alpha = alpha.clamp(0.0, 1.0);
        self.x = self.prev_x + (self.target_x - self.prev_x) * alpha;
        self.y = self.prev_y + (self.target_y - self.prev_y) * alpha;
    }
}

/// 表现层持有的场景状态。`BTreeMap` 保证稳定迭代顺序，使 readback 可复现。
#[derive(Default)]
pub struct Scene {
    instances: BTreeMap<u64, Instance>,
    /// 导出地图的静态摆放（units / doodads），纯表现层，MUST NOT 进入
    /// 权威状态 / 状态哈希 / 快照；由 `set_static_markers` 注入，
    /// `consume` 不触碰。
    static_markers: Vec<StaticMarker>,
    /// 真实地表 tileset 贴图的 CPU 副本（6 层 RGBA8）。纯表现层数据，
    /// 顶点色由它按 `surface` 层索引 + 世界 XY 平铺采样得到；
    /// `None` 时回退到 6 色调色板（既有路径 / CI 无本机资产）。
    terrain_tiles: Option<Vec<RgbaImage>>,
    /// 地形 GPU 平铺贴图（6 张地表 tileset + 水面）在统一 `texture_2d_array`
    /// 中的层索引。`Some` 时地形改走 GPU 逐像素平铺采样（真 GPU 纹理管线），
    /// `None` 时回退 CPU 顶点色。纯表现层数据，由
    /// [`Scene::set_terrain_texture_layers`] 注入，`consume` 不触碰；
    /// 不进权威状态 / 状态哈希 / 快照（ADR 0002）。
    terrain_texture_layers: Option<TerrainTextureLayers>,
    /// 真实地图静态摆放的 glTF 模型（已按位姿预展开成 `SceneVertex`）。
    /// 由装配层注入，`build_vertices` 直接拼接；`consume` 不触碰。
    static_model_vertices: Vec<SceneVertex>,
    /// 腐地贴图的预展开地面四边形（按只读权威腐地格派生），纯表现层数据。
    blight_vertices: Vec<SceneVertex>,
    /// 逐帧 billboard 的「pivot + 局部偏移」顶点组元数据（按装配期顺序）。
    /// 由装配层经 [`Scene::set_billboard_node_groups`] 注入，只在
    /// `build_vertices_with_occlusion` 每帧只读派生接缝内消费；纯表现层
    /// 数据，MUST NOT 进权威状态 / 状态哈希 / 快照。
    billboard_node_groups: Vec<BillboardNodeGroup>,
    /// 逐帧 billboard 退化开关（仅供反向验证注入，生产态恒为
    /// [`BillboardDefectMode::None`]）。
    billboard_defect: BillboardDefectMode,
    /// 动态实体类型键 → 真实烘焙模型（按实例位姿逐帧展开）。
    /// `BTreeMap` 保证稳定迭代；缺键时该实例回退到程序化几何。
    entity_models: BTreeMap<String, BakedModel>,
    /// 已消费事件的最高 sequence，用于重复投递去重。
    max_sequence: Option<u64>,
    /// 最近消费的逻辑帧号。
    last_tick: u64,
    /// 实际应用的事件数（诊断用，表现层元数据）。
    applied_events: u64,
    /// 最近一次 `consume` 记录的显式回退诊断（表现层只读元数据）。
    /// `EntityId → reason`，MUST NOT 进权威状态 / 状态哈希 / 快照；
    /// 供 CPU 回归核对「缺键 / 缺资产显式可诊断回退」（Q3 / C9）。
    fallback_diagnostics: BTreeMap<u64, &'static str>,
    /// 静默回退退化开关（仅供 tasks 6.1 ④ 反向验证注入）。
    /// 默认 `false` = 显式可诊断；`true` = 静默吞掉日志 = 缺陷态。
    silent_fallback: bool,
    /// 可选迷雾可见性；`None` 表示资源缺失 / 旧入口，不绘制雾遮罩。
    /// 纯表现层 owned 整数集合，MUST NOT 进权威状态 / 哈希 / 快照。
    fog_visibility: Option<RenderFogVisibility>,
    /// FOGGED 格冻结的上一已知态；VISIBLE 重新进入时改读当前 `instances`。
    /// 纯表现层缓存，MUST NOT 写回 `RtsMatch` / 进快照 / 状态哈希。
    remembered_instances: BTreeMap<u64, Instance>,
    /// 迷雾资源缺失日志去重位；仍以英文结构化 `key=value` 明确报告一次。
    fog_missing_reported: bool,
    /// 房间颜色覆盖（纯表现层）：`owner → TEAM_COLORS` 索引，默认恒等。
    /// 由装配层经 `set_team_palette` 注入，`sync` 只把它用于实例队伍色，
    /// MUST NOT 反写权威状态 / 进状态哈希 / 快照（ADR 0002）。
    team_palette: TeamPalette,
    /// 常驻实例 / 批次 / 游标 / 节点层（方案 1）：`update → startFrame → render`
    /// 相位，容量与槽位跨帧复用；纯表现层只读派生，不进权威状态 / 哈希 /
    /// 快照（ADR 0002 / design D1）。
    resident: crate::resident::ResidentScene,
}

/// 按迷雾可见性筛选动态实例（自由函数，便于字段级借用下构造常驻槽位）。
///
/// 纯函数、稳定 `BTreeMap` 顺序、无随机源；与 [`Scene::drawable_instances`]
/// 共用同一实现，避免常驻组织另立第二套实例顺序口径。
pub(crate) fn drawable_instances<'a>(
    instances: &'a BTreeMap<u64, Instance>,
    remembered_instances: &'a BTreeMap<u64, Instance>,
    fog_visibility: Option<&'a RenderFogVisibility>,
) -> Vec<&'a Instance> {
    let Some(fog) = fog_visibility else {
        return instances
            .values()
            .filter(|instance| instance.alive)
            .collect();
    };
    let mut drawable: BTreeMap<u64, &Instance> = BTreeMap::new();
    for (&id, instance) in instances {
        if instance.alive && fog.visible_entity_ids.contains(&id) {
            drawable.insert(id, instance);
        }
    }
    for (&id, instance) in remembered_instances {
        if instance.alive
            && fog.remembered_entity_ids.contains(&id)
            && !fog.visible_entity_ids.contains(&id)
            && !drawable.contains_key(&id)
        {
            drawable.insert(id, instance);
        }
    }
    drawable.into_values().collect()
}

/// 单个存活实例的真实顶点流（自由函数，供常驻展开与屏幕包围盒共用）。
pub(crate) fn instance_vertices(
    instance: &Instance,
    terrain: &TerrainMesh,
    entity_models: &BTreeMap<String, BakedModel>,
) -> Vec<SceneVertex> {
    let Some(key) = instance.model_key.as_deref() else {
        return Vec::new();
    };
    if let Some(model) = entity_models.get(key) {
        if !model.is_empty() {
            let transform = ModelTransform::from_facing(
                [
                    instance.x,
                    instance.y,
                    terrain.height_at_world(instance.x, instance.y),
                ],
                MODEL_DISPLAY_SCALE * ENTITY_DISPLAY_SCALE,
                Facing::from_radians(instance.facing),
            );
            return expand_model_with_team(model, &transform, instance.team);
        }
    }
    // 真实网格缺失（本机资产缺失 / 键未烘焙）：显式不绘制该实例，
    // MUST NOT 生成程序化几何（用户明确要求「不要再搞几何体」）；
    // 具体 entity / key / 期望 glTF / 补导命令由 `consume` 以英文结构化
    // `level=error` 报告，MUST NOT 改变模拟推进 / 状态哈希 / 快照。
    let _ = (terrain, key);
    Vec::new()
}

/// 本帧节点期望的世界旋转：正式态由当前相机逆旋转射线导出。
///
/// 两类缺陷态只替换射线来源（装配期常量射线 / 默认相机冻结射线），仍
/// 经同一展开路径，用于证明「相机变化后逐帧重算朝向」判据非恒真。
pub(crate) fn billboard_frame_rotation(
    defect: BillboardDefectMode,
    camera: &Camera,
    terrain: &TerrainMesh,
) -> Option<BillboardRotation> {
    let ray = match defect {
        BillboardDefectMode::None => billboard_camera_ray(camera, terrain)?,
        BillboardDefectMode::AssemblyTilt => billboard_assembly_ray()?,
        BillboardDefectMode::FrozenOnCameraChange => {
            billboard_camera_ray(&Camera::default(), terrain)?
        }
    };
    billboard_world_rotation(ray)
}

fn switch_sequence(instance: &mut Instance, library: &ModelLibrary, name: &str) {
    let key = match &instance.model_key {
        Some(key) => key,
        None => return,
    };
    if let Some(model) = library.get(key) {
        if let Some(index) = model.sequence_index_by_name(name) {
            instance.sequence = index;
        }
    }
}

/// 应用一个已去重的事件到实例上；纯表现层副作用。
fn apply_event(instance: &mut Instance, event: &Event, library: &ModelLibrary) {
    match event.kind {
        EventKind::Spawned => {
            // 实例已由视图同步创建，这里保持幂等。
        }
        EventKind::Died => switch_sequence(instance, library, "death"),
        // P8.5a 英雄阵亡事实事件：与普通死亡同样切到 "death" 序列；
        // 纯表现层副作用，找不到序列时 `switch_sequence` 本就 no-op，重复投递幂等。
        EventKind::HeroDied => switch_sequence(instance, library, "death"),
        // P8.5a 英雄复活完成事实事件：恢复站立待机序列（复活复用同一实体）。
        EventKind::Revived => switch_sequence(instance, library, "stand"),
        EventKind::AttackHit => switch_sequence(instance, library, "attack"),
        EventKind::Arrived | EventKind::Stopped => {
            switch_sequence(instance, library, "stand");
        }
        EventKind::MoveFailed => {}
        // P8.5b 主城升级开始事实事件：升级进度 / tier / 费用是 `w3-core`
        // 顶层权威状态，只由 `RtsMatch` 写入并进 FNV-1a 状态哈希 / 快照；
        // HUD 从只读 `Snapshot.town_hall` 派生，本场景仅按 sequence 去重消费
        // 事件拷贝，不持有权威句柄、无对应动画序列，故幂等 no-op。
        EventKind::TownHallUpgradeStarted => {}
        // P8.5b 主城升级完成事实事件：tier 递进与解锁由内核结算，
        // 表现层同样只读派生、幂等 no-op，MUST NOT 改哈希 / 快照 / 首差异字段。
        EventKind::TownHallUpgradeCompleted => {}
        // P8.5b 主城升级取消 / 中止事实事件：事务性退款由内核结算，
        // 表现层只读派生、幂等 no-op，重复投递由 `consume` 的 sequence 去重吸收。
        EventKind::TownHallUpgradeCancelled => {}
        // P8.5c 野怪营地 / leash / 掉落六个事实事件：营地 / 野怪 / 中立归属 /
        // 掉落 / 地面物品 / 击杀收益 / 随机码消费序列全是 `w3-core` 顶层权威
        // 状态，只由 `RtsMatch` 写入并进 FNV-1a 状态哈希 / v11 快照；HUD 从
        // 只读 `Snapshot.creep_camps` 派生。本场景不持有权威句柄、无对应动画
        // 序列，故六类事件一律幂等 no-op，重复投递按 sequence 去重吸收，
        // MUST NOT 改哈希 / 快照 / `first_difference()`（ADR 0002 §5 / D7）。
        EventKind::CreepCampSeeded
        | EventKind::CreepEngaged
        | EventKind::CreepLeashReturning
        | EventKind::CreepLeashReturned
        | EventKind::CreepDied
        | EventKind::ItemDropped => {}
        // P8.5d 物品 / 商店 / 回城十一类事实事件：六格实例背包 / 货架库存 /
        // 拾取购买使用丢弃移交售卖事实 / 回城施法 / 市场刷新消费序列全部是
        // `w3-core` 顶层权威状态，只由 `RtsMatch` 写入并进 FNV-1a 状态哈希 /
        // v11 快照；HUD 从只读 `Snapshot.item_shop` 派生。本场景不持有权威
        // 句柄、无对应动画序列，故十一类事件一律幂等 no-op，重复投递按
        // sequence 去重吸收，MUST NOT 改哈希 / 快照 / `first_difference()`
        //（ADR 0002 §5 / D7 / R10.5）。
        EventKind::ItemPickedUp
        | EventKind::ItemPurchased
        | EventKind::ItemUsed
        | EventKind::ItemDiscarded
        | EventKind::ItemTransferred
        | EventKind::ItemSold
        | EventKind::TownPortalStarted
        | EventKind::TownPortalCompleted
        | EventKind::TownPortalCancelled
        | EventKind::MarketRefreshed
        | EventKind::ItemShopCommandRejected => {}
        // P9 / Q2 / Q4 族特色机制二十二类只读事实事件：腐地 / 尸体 /
        // 金矿 / 古树 / 月亮井 / 隐身反隐 / 夜间隐身 / 视线阻挡 / 野怪睡眠 /
        // 回血条件 / 昼夜相位全部是 `w3-core` 顶层权威状态，只由 `RtsMatch`
        // 写入并进 FNV-1a 状态哈希 / v11 快照；HUD 从只读
        // `Snapshot.faction_mechanics` 派生。本场景不持有权威句柄、无对应
        // 动画序列，故一律幂等 no-op，重复投递按 sequence 去重吸收，
        // MUST NOT 改哈希 / 快照 / `first_difference()`，MUST NOT 反写
        // fog 可见性（ADR 0002 §5 / D7 / R10.5 / §0.3 T3）。
        EventKind::BlightSeeded
        | EventKind::CorpseRaised
        | EventKind::CorpseConsumed
        | EventKind::GoldMineHaunted
        | EventKind::GoldMineEntangled
        | EventKind::AncientRootChanged
        | EventKind::MoonWellBound
        | EventKind::StealthTargetChanged
        | EventKind::DetectorRegistered
        | EventKind::NightCloakChanged
        | EventKind::SightBlockerChanged
        | EventKind::CreepSleepRegistered
        | EventKind::RegenConditionChanged
        | EventKind::DayNightPhaseChanged
        | EventKind::StealthRevealed
        | EventKind::BlightExpanded
        | EventKind::CorpseDecayed
        | EventKind::MineSettled
        | EventKind::RegenApplied
        | EventKind::CreepSleepChanged
        | EventKind::NightCloakApplied
        | EventKind::FactionMechanicRejected => {}
    }
}

/// Lordaeron Summer 的 6 种地表调色板，索引与 `groundTilesets`
/// （`Ldrt` / `Ldro` / `Ldrg` / `Lrok` / `Lgrs` / `Lgrd`）一一对应。
/// 阶段 1 用稳定色块区分地表分区；真实 BLP 贴图由后续阶段接入。
pub const LORDAERON_SUMMER_TILES: [[f32; 4]; 6] = [
    [0.55, 0.45, 0.30, 1.0], // Ldrt  Dirt
    [0.46, 0.36, 0.25, 1.0], // Ldro  Rough Dirt
    [0.49, 0.55, 0.29, 1.0], // Ldrg  Grassy Dirt
    [0.53, 0.52, 0.49, 1.0], // Lrok  Rock
    [0.34, 0.57, 0.27, 1.0], // Lgrs  Grass
    [0.26, 0.44, 0.21, 1.0], // Lgrd  Dark Grass
];

/// `cliffTextures` 中 15 表示「无悬崖」，0..14 才是真实悬崖层。
const NO_CLIFF: f32 = 15.0;

/// 真实 tileset 贴图在世界 XY 上的平铺周期（缩放后玩法世界单位）。
///
/// `cell_size=2`，故 4.0 = 2×2 个地形格；旧值 8.0 = 4×4 格是 FOV 50°
/// 试验口径。FOV 收窄到 35° 并联动眼距后
/// `camera_opening_visible_width(258,15,2.5)≈39.32`（改造前约 63.53），
/// 若平铺周期不联动缩小，离屏 1280px 内容区一个贴图周期会从约 161px
/// 涨到约 260px、纹理显粗；取 4.0 后约 130px，细密程度不退化。CPU 顶点色
/// 回退 [`sample_tile`] 与 GPU 平铺共用本常量，避免两条路径密度漂移；
/// 与 FOV / 眼距 / 模型显示尺度构成同一组联动校准参数，不另立第二套口径。
/// 数值是本机组图判据、`[待核]`、不来自相机数据表、不入库，纯表现层
/// `f32`，不进权威状态 / 哈希 / 快照。
pub const TILE_REPEAT_WORLD: f32 = 4.0;
/// 可见水判定裕量（缩放后玩法世界单位）。
///
/// 真实 EI 高度场里，海床 `water-ground`（原始单位）=109~159、浅滩 / 陆地
/// 沟壑 =0~84，二者之间有 90~109 的天然间隙。直接 `water > ground` 会把
/// 浅滩也判成水，在绿地里铺出锯齿水面；加裕量只保留「明显低于水位的海床」
/// 为可见水，滤掉浅滩锯齿。1.6 世界单位 ≈ 原始 102 高度单位（离线量化
/// 落在间隙内），既滤浅滩又不误杀海床。纯表现层常量，不改权威状态 / 快照，
/// 仅影响地形 / 水面着色。
const WATER_VISIBLE_MARGIN: f32 = 1.6;

/// 从一张 RGBA8 tileset 贴图按世界 XY 平铺采样一个像素，转为线性 RGBA。
/// 固定算法、同机可复现，供 CPU 侧把真实贴图颜色烘进地形顶点色（无需 GPU
/// 纹理采样 / shader 改动，避免真窗口画面在 CLI 侧无法验证的风险）；仅表现层
/// 派生数据，不进入权威状态 / 状态哈希 / 快照，不声称跨平台确定性。
fn sample_tile(image: &RgbaImage, world_x: f32, world_z: f32) -> [f32; 4] {
    if image.width == 0 || image.height == 0 || image.pixels.len() < 4 {
        return LORDAERON_SUMMER_TILES[0];
    }
    let u = (world_x / TILE_REPEAT_WORLD).rem_euclid(1.0);
    // 上游 BLP→PNG 未做 1-V 翻转（见 convert 报告）；这里按俯视方向翻转 V。
    let v = 1.0 - (world_z / TILE_REPEAT_WORLD).rem_euclid(1.0);
    let px = ((u * image.width as f32) as u32).min(image.width - 1);
    let py = ((v * image.height as f32) as u32).min(image.height - 1);
    let index = (py * image.width + px) as usize * 4;
    let Some(pixel) = image.pixels.get(index..index + 4) else {
        return LORDAERON_SUMMER_TILES[0];
    };
    // sRGB→线性近似（gamma 2.2），保证光照叠加后颜色不发灰；固定算法、
    // 仅用于表现层顶点色，同机可复现，不进入权威状态 / 哈希 / 快照。
    let to_linear = |c: u8| (c as f32 / 255.0).powf(2.2);
    [
        to_linear(pixel[0]),
        to_linear(pixel[1]),
        to_linear(pixel[2]),
        pixel[3] as f32 / 255.0,
    ]
}

/// 可见水判定：水位明显高于地面顶点才呈现水体（含 [`WATER_VISIBLE_MARGIN`]）。
///
/// `waterHeights` 是水面基准（真实导出为恒定水位，未含层高修正），`position[2]`
/// 是含层高修正的最终地面高度；二者都是缩放后的表现层 `f32`。加裕量滤掉
/// 水位线附近的浅滩 / 沟壑，避免绿地里出现锯齿水面。EI 为岛屿地图，浅海
/// 占比高，水被渲染成有贴图的水面（见 [`build_terrain_vertex`]），而非旧路径
/// 的纯蓝平板。
fn is_water_vertex(vertex: &TerrainVertex) -> bool {
    vertex.water > vertex.position[2] + WATER_VISIBLE_MARGIN
}

/// 每个地块由四角共同选定底层与过渡块；两个三角形复用同一组选择。
pub(crate) fn append_terrain_atlas_quad(
    out: &mut Vec<SceneVertex>,
    terrain: &TerrainMesh,
    indices: &[u32],
    tiles: &[RgbaImage],
    layers: &TerrainTextureLayers,
) -> bool {
    let [a, b, c, _, d, _] = *indices else {
        return false;
    };
    let corners = [a, b, c, d].map(|index| &terrain.vertices[index as usize]);
    if corners.iter().any(|v| is_water_vertex(v)) {
        return false;
    }
    let surfaces = corners.map(|v| v.surface as usize);
    let mut ordered = surfaces;
    ordered.sort_unstable();
    let mut packed = [-1.0; 4];
    let mut slot = 0;
    for (i, &surface) in ordered.iter().enumerate() {
        if i > 0 && surface == ordered[i - 1] {
            continue;
        }
        let (Some(image), Some(&layer)) = (tiles.get(surface), layers.ground.get(surface)) else {
            return false;
        };
        if layer < 0.0 || image.height < 4 || image.height % 4 != 0 {
            return false;
        }
        let extended = match image.width / image.height {
            1 if image.width == image.height => false,
            2 if image.width == 2 * image.height => true,
            _ => return false,
        };
        let cell = if slot == 0 {
            match (extended, corners[0].ground_variation) {
                (true, variation @ 0..=15) => 16 + variation,
                (true, 16) | (false, 1..) => 15,
                _ => 0,
            }
        } else {
            surfaces
                .iter()
                .zip([2, 1, 8, 4])
                .filter(|(corner, _)| **corner == surface)
                .map(|(_, bit)| bit)
                .sum()
        };
        // 每个数组层占 64 个编码，32 区分横向双图集，低 5 位是图块索引。
        packed[slot] = layer * 64.0 + if extended { 32.0 } else { 0.0 } + cell as f32;
        slot += 1;
    }
    let uv = [[0.0, 1.0], [1.0, 1.0], [0.0, 0.0], [1.0, 0.0]];
    for index in [0, 1, 2, 1, 3, 2] {
        let v = corners[index];
        out.push(SceneVertex::textured(
            v.position,
            v.normal,
            packed,
            uv[index],
            layers.ground[surfaces[0]],
            TEX_MODE_TERRAIN_ATLAS,
            v.surface,
        ));
    }
    true
}

/// 地形顶点：真 GPU 纹理管线路径下按水/陆分流到 `textured` 顶点，交由片元
/// 着色器按世界 XY 逐像素平铺采样 `texture_2d_array`（清晰地表 / 水面贴图）；
/// 无贴图数组时回退 CPU 逐顶点颜色 [`terrain_color`]（CI / 既有入口零改动）。
///
/// `uv` 用世界坐标除以平铺周期，配合 `Repeat` sampler 自动平铺。水顶点采样
/// 水波纹贴图并叠浅蓝调制色；`is_water_vertex` 带裕量滤掉浅滩，使水岸以
/// 顶点级过渡而非把浅水铺进绿地。`tex_layer` 在着色器里是
/// `@interpolate(flat)`，跨水陆三角形取 provoking 顶点的层，水岸硬对齐格点、
/// 不产生半透明插值伪影。纯表现层派生数据。
pub(crate) fn build_terrain_vertex(
    vertex: &TerrainVertex,
    tiles: Option<&[RgbaImage]>,
    layers: Option<&TerrainTextureLayers>,
) -> SceneVertex {
    let Some(layers) = layers else {
        return SceneVertex::colored(
            vertex.position,
            vertex.normal,
            terrain_color(vertex, tiles),
            vertex.surface,
        );
    };
    let water = is_water_vertex(vertex);
    let layer = if water {
        layers.water
    } else {
        let index = (vertex.surface as i64).clamp(0, 5) as usize;
        layers.ground[index]
    };
    // 层缺失（负数）时该顶点回退纯色，避免采样到错误层出现花屏。
    if layer < 0.0 {
        let fallback = if water {
            [0.18, 0.38, 0.62, 0.92]
        } else {
            terrain_color(vertex, tiles)
        };
        return SceneVertex::colored(vertex.position, vertex.normal, fallback, vertex.surface);
    }
    let tint = if water {
        [0.78, 0.90, 1.0, 1.0]
    } else {
        [1.0, 1.0, 1.0, 1.0]
    };
    let uv = [
        vertex.position[0] / TILE_REPEAT_WORLD,
        vertex.position[1] / TILE_REPEAT_WORLD,
    ];
    SceneVertex::textured(
        vertex.position,
        vertex.normal,
        tint,
        uv,
        layer,
        TEX_MODE_TEXTURE,
        vertex.surface,
    )
}

/// 地形顶点色：优先真实 tileset 贴图采样，否则回退 6 色调色板。
fn terrain_color(vertex: &TerrainVertex, tiles: Option<&[RgbaImage]>) -> [f32; 4] {
    // CPU 回退路径与 GPU 路径共用同一可见水判定（带裕量），避免判定漂移。
    if is_water_vertex(vertex) {
        return [0.18, 0.38, 0.62, 0.92];
    }
    // 悬崖：15 是「无」哨兵值，0..14 才是真实悬崖层（含 0）。
    if vertex.cliff >= 0.0 && vertex.cliff < NO_CLIFF && vertex.layer > 0.0 {
        return [0.42, 0.37, 0.31, 1.0];
    }
    let index = vertex.surface as i64;
    if let Some(image) = tiles.and_then(|t| t.get(index as usize)) {
        return sample_tile(image, vertex.position[0], vertex.position[1]);
    }
    // 回退：groundTextures 索引取调色板，越界回退到主地表。
    let tile = if (0..6).contains(&index) {
        LORDAERON_SUMMER_TILES[index as usize]
    } else {
        LORDAERON_SUMMER_TILES[0]
    };
    let shade = (vertex.layer * 0.07).fract();
    [
        tile[0] * (0.92 + shade * 0.12),
        tile[1] * (0.92 + shade * 0.12),
        tile[2] * (0.92 + shade * 0.12),
        tile[3],
    ]
}

/// 测试用回退路径入口：`None` 贴图即 6 色调色板。生产路径由
/// `build_vertices` 直接调用 `terrain_color(vertex, tiles)`，故本函数仅在
/// 测试编译中存在，用于验证无本机资产时的降级表现。
#[cfg(test)]
fn surface_color(vertex: &TerrainVertex) -> [f32; 4] {
    terrain_color(vertex, None)
}

fn triangle_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
    [n[0] / len, n[1] / len, n[2] / len]
}

/// 只读派生的实体展示提示（design D5）：队伍色、选中环与血条比例。
/// 纯函数，不写回任何状态、不进入 FNV-1a 状态哈希或快照。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplayHints {
    pub team_color: [f32; 4],
    pub selection_ring: Option<[f32; 4]>,
    pub hp_fraction: f32,
}

/// 由只读字段派生展示提示；`selected` 来自表现层选中集合。
pub fn display_hints(team: u8, hp: i64, max_hp: i64, selected: bool) -> DisplayHints {
    DisplayHints {
        team_color: team_color(team),
        selection_ring: selected.then_some([0.40, 1.0, 0.40, 1.0]),
        hp_fraction: (hp as f32 / max_hp.max(1) as f32).clamp(0.0, 1.0),
    }
}

/// 缺失真实网格时的占位半径（世界单位），与局部战场模型同量级。
pub const UNIT_MARKER_SIZE: f32 = 2.0;

/// 压入一个三角形（单位几何统一入口），应用给定队伍色。
fn push_triangle(
    vertices: &mut Vec<SceneVertex>,
    p0: [f32; 3],
    p1: [f32; 3],
    p2: [f32; 3],
    color: [f32; 4],
) {
    let normal = triangle_normal(p0, p1, p2);
    for position in [p0, p1, p2] {
        vertices.push(SceneVertex::colored(position, normal, color, -1.0));
    }
}

/// 几何锚点：世界 XY 坐标与朝向。动态单位与导出地图的静态摆放共用同一套
/// 几何函数，避免重复；全部为表现层 `f32`，不写回权威状态。
#[derive(Clone, Copy, Debug)]
struct MarkerPose {
    x: f32,
    y: f32,
    facing: f32,
}

impl MarkerPose {
    #[cfg(test)]
    fn from_instance(instance: &Instance) -> Self {
        Self {
            x: instance.x,
            y: instance.y,
            facing: instance.facing,
        }
    }
}

/// 追加可缩放、可着色的四面体（单位占位标记）。
fn append_tetra(
    vertices: &mut Vec<SceneVertex>,
    pose: &MarkerPose,
    terrain: &TerrainMesh,
    size: f32,
    color: [f32; 4],
) {
    let base_z = terrain.height_at_world(pose.x, pose.y);
    let (sin, cos) = pose.facing.sin_cos();
    let forward = [cos, sin];
    let apex = [pose.x, pose.y, base_z + size * 1.6];
    let front = [
        pose.x + forward[0] * size,
        pose.y + forward[1] * size,
        base_z,
    ];
    let left = [
        pose.x - forward[0] * size * 0.5 - forward[1] * size * 0.6,
        pose.y - forward[1] * size * 0.5 + forward[0] * size * 0.6,
        base_z,
    ];
    let right = [
        pose.x - forward[0] * size * 0.5 + forward[1] * size * 0.6,
        pose.y - forward[1] * size * 0.5 - forward[0] * size * 0.6,
        base_z,
    ];
    for &(p0, p1, p2) in &[
        (apex, front, left),
        (apex, left, right),
        (apex, right, front),
        (front, right, left),
    ] {
        push_triangle(vertices, p0, p1, p2, color);
    }
}

/// 追加一个朝向标记（四面体）作为单位占位呈现，贴地并应用队伍色。
#[cfg(test)]
fn append_unit_marker(vertices: &mut Vec<SceneVertex>, instance: &Instance, terrain: &TerrainMesh) {
    let color = team_color(instance.team);
    append_tetra(
        vertices,
        &MarkerPose::from_instance(instance),
        terrain,
        UNIT_MARKER_SIZE,
        color,
    );
}

/// 追加长方体（建筑）：四个侧面与顶面，不含底面（贴地）。
fn append_box(
    vertices: &mut Vec<SceneVertex>,
    pose: &MarkerPose,
    terrain: &TerrainMesh,
    half: f32,
    height: f32,
    color: [f32; 4],
) {
    let base_z = terrain.height_at_world(pose.x, pose.y);
    let (x, y) = (pose.x, pose.y);
    let b0 = [x - half, y - half, base_z];
    let b1 = [x + half, y - half, base_z];
    let b2 = [x + half, y + half, base_z];
    let b3 = [x - half, y + half, base_z];
    let t0 = [x - half, y - half, base_z + height];
    let t1 = [x + half, y - half, base_z + height];
    let t2 = [x + half, y + half, base_z + height];
    let t3 = [x - half, y + half, base_z + height];
    push_triangle(vertices, b0, b1, t1, color);
    push_triangle(vertices, b0, t1, t0, color);
    push_triangle(vertices, b1, b2, t2, color);
    push_triangle(vertices, b1, t2, t1, color);
    push_triangle(vertices, b2, b3, t3, color);
    push_triangle(vertices, b2, t3, t2, color);
    push_triangle(vertices, b3, b0, t0, color);
    push_triangle(vertices, b3, t0, t3, color);
    push_triangle(vertices, t0, t1, t2, color);
    push_triangle(vertices, t0, t2, t3, color);
}

/// 追加八面体（金矿）：上下两顶点与四个赤道点。
fn append_octahedron(
    vertices: &mut Vec<SceneVertex>,
    pose: &MarkerPose,
    terrain: &TerrainMesh,
    size: f32,
    color: [f32; 4],
) {
    let base_z = terrain.height_at_world(pose.x, pose.y);
    let (x, y) = (pose.x, pose.y);
    let top = [x, y, base_z + size * 1.6];
    let bottom = [x, y, base_z];
    let east = [x + size, y, base_z + size * 0.8];
    let north = [x, y + size, base_z + size * 0.8];
    let west = [x - size, y, base_z + size * 0.8];
    let south = [x, y - size, base_z + size * 0.8];
    for &(a, b) in &[(east, north), (north, west), (west, south), (south, east)] {
        push_triangle(vertices, top, a, b, color);
        push_triangle(vertices, bottom, b, a, color);
    }
}

/// 追加圆锥（树）：六段侧面三角形。
fn append_cone(
    vertices: &mut Vec<SceneVertex>,
    pose: &MarkerPose,
    terrain: &TerrainMesh,
    size: f32,
    color: [f32; 4],
) {
    let base_z = terrain.height_at_world(pose.x, pose.y);
    let (x, y) = (pose.x, pose.y);
    let apex = [x, y, base_z + size * 2.2];
    let segments = 6usize;
    let ring: Vec<[f32; 3]> = (0..segments)
        .map(|index| {
            let angle = (index as f32) * std::f32::consts::TAU / segments as f32;
            [x + angle.cos() * size, y + angle.sin() * size, base_z]
        })
        .collect();
    for index in 0..segments {
        let next = (index + 1) % segments;
        push_triangle(vertices, apex, ring[index], ring[next], color);
    }
}

/// 按类型键分派几何；不同键输出不同形状（design D5）。
/// 全部为程序化几何、零资产读取，且不写回任何权威状态。
#[cfg(test)]
pub(crate) fn append_typed_marker(
    vertices: &mut Vec<SceneVertex>,
    instance: &Instance,
    terrain: &TerrainMesh,
    key: &str,
) {
    let pose = MarkerPose::from_instance(instance);
    let color = team_color(instance.team);
    let size = UNIT_MARKER_SIZE;
    match key {
        "town-hall" => append_box(vertices, &pose, terrain, size * 0.9, size * 1.4, color),
        "barracks" => append_box(vertices, &pose, terrain, size * 0.7, size * 0.9, color),
        "gold-mine" => append_octahedron(vertices, &pose, terrain, size * 0.9, color),
        "tree" => append_cone(vertices, &pose, terrain, size * 0.8, color),
        "peasant" => append_tetra(vertices, &pose, terrain, size * 0.55, color),
        _ => append_unit_marker(vertices, instance, terrain),
    }
}

/// 静态摆放物的形状分类（由装配层按导出 `typeId`/`id` 判定）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StaticShape {
    /// 树木 / 灌木：圆锥。
    Tree,
    /// 金矿：八面体。
    GoldMine,
    /// 建筑：长方体。
    Building,
    /// 岩石 / 杂物：小八面体。
    Rock,
    /// 起始点：小四面体。
    StartLocation,
    /// 其它单位 / 中立建筑：小四面体。
    Generic,
}

/// 导出地图的静态摆放（units.yaml / doodads.yaml）。纯表现层几何，
/// MUST NOT 进入权威状态、状态哈希或快照；由 [`Scene::set_static_markers`]
/// 一次性注入，`consume` 不触碰。
#[derive(Clone, Debug, PartialEq)]
pub struct StaticMarker {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub color: [f32; 4],
    pub shape: StaticShape,
}

impl StaticMarker {
    fn pose(&self) -> MarkerPose {
        MarkerPose {
            x: self.x,
            y: self.y,
            facing: 0.0,
        }
    }
}

/// 追加一个静态摆放物；颜色由装配层给出（不用队伍色）。
pub(crate) fn append_static_marker(
    vertices: &mut Vec<SceneVertex>,
    marker: &StaticMarker,
    terrain: &TerrainMesh,
) {
    let pose = marker.pose();
    let size = marker.size;
    let color = marker.color;
    match marker.shape {
        StaticShape::Tree => append_cone(vertices, &pose, terrain, size, color),
        StaticShape::GoldMine => append_octahedron(vertices, &pose, terrain, size * 0.9, color),
        StaticShape::Building => {
            append_box(vertices, &pose, terrain, size * 0.7, size * 1.3, color)
        }
        StaticShape::Rock => append_octahedron(vertices, &pose, terrain, size * 0.5, color),
        StaticShape::StartLocation => append_tetra(vertices, &pose, terrain, size * 0.5, color),
        StaticShape::Generic => append_tetra(vertices, &pose, terrain, size * 0.6, color),
    }
}

impl Scene {
    /// 消费一帧只读视图与事件，更新表现层实例映射。
    ///
    /// 权威来源是 `view.entities`（与事件是否丢失无关）；事件只用于动画
    /// 序列切换，并按 `sequence` 去重（`drain_events()` 可能重复投递）。
    /// 本函数不接触 `RtsMatch`，因此无法改变模拟推进。
    pub fn consume(&mut self, input: FrameInput<'_>, library: &ModelLibrary) {
        let view = input.view;

        // 1. 只读解析所有实体的模型键与显式回退诊断（Q3 / D3）。
        //    先按只读 `WorldView` 算完再写 `self` 字段，避免与 `instances`
        //    可变借用冲突。运行时动态实体（不在装配期 `EntityId → key`
        //    绑定内）按 `owner` 席位段 + 只读 `speed` 解析真实模型键，
        //    保证新 Train / Build 实体呈现真实 glTF 网格；已精确绑定的
        //    frame-0 实体保持绑定不变（每帧刷新也幂等）。
        let mut resolutions = BTreeMap::new();
        let mut diagnostics = BTreeMap::new();
        for entity in &view.entities {
            let resolution = library.resolve_with_reason(entity);
            // 解析层诊断（缺键 / 键未插入库）优先；否则再核对真实 glTF 网格
            // 是否已烘焙注入。本机资产缺失时 `entity_models` 为空 / 缺该键，
            // 段键虽命中但 `instance_vertices` 仍会走四面体，故 MUST 也显式
            // 诊断（MUST NOT 只在「无本机资产」时才可诊断，C7 / C9）。
            let reason = resolution.reason.or_else(|| {
                let key = resolution.key.as_deref()?;
                let real_mesh = self
                    .entity_models
                    .get(key)
                    .is_some_and(|model| !model.is_empty());
                (!real_mesh).then_some(REASON_ASSET_MISSING)
            });
            if let Some(reason) = reason {
                // 退化实现（仅反向验证注入）：静默吞掉日志 + 不记录诊断。
                if !self.silent_fallback {
                    diagnostics.insert(entity.id, (reason, resolution.key.clone()));
                }
            }
            resolutions.insert(entity.id, resolution);
        }
        // 仅新增实例打一次日志（避免每帧刷屏），诊断元数据每帧刷新。
        let fresh: Vec<(u64, &'static str, Option<String>)> = diagnostics
            .iter()
            .filter(|(id, _)| !self.instances.contains_key(*id))
            .map(|(id, (reason, key))| (*id, *reason, key.clone()))
            .collect();
        self.fallback_diagnostics.clear();
        for (id, reason, key) in fresh {
            if reason == REASON_MODEL_KEY_MISSING || reason == REASON_ASSET_MISSING {
                log::error!(
                    target: "w3_render",
                    "model missing: {} entity={} key={:?} scope=presentation_only action=skip_geometry hint=\"check Units/unitUI.yaml file and local_data/models gltf export\"",
                    reason, id, key
                );
            } else {
                log::error!(
                    target: "w3_render",
                    "model fallback rejected: {} entity={} key={:?} scope=presentation_only action=skip_geometry",
                    reason, id, key
                );
            }
        }
        for (id, (reason, _)) in diagnostics {
            self.fallback_diagnostics.insert(id, reason);
        }

        // 2. 按只读视图同步实例（唯一权威来源）。
        let mut present = BTreeSet::new();
        for entity in &view.entities {
            present.insert(entity.id);
            let target_x = world_to_f32(entity.x);
            let target_y = world_to_f32(entity.y);
            let model_key = resolutions
                .remove(&entity.id)
                .and_then(|resolution| resolution.key);
            if let Some(instance) = self.instances.get_mut(&entity.id) {
                instance.prev_x = instance.target_x;
                instance.prev_y = instance.target_y;
                instance.target_x = target_x;
                instance.target_y = target_y;
                instance.facing = facing_to_radians(entity.facing);
                instance.team = self.team_palette.color_index(entity.owner);
                instance.hp = entity.hp;
                instance.alive = entity.alive;
                instance.model_key = model_key;
            } else {
                self.instances.insert(
                    entity.id,
                    Instance {
                        id: entity.id,
                        x: target_x,
                        y: target_y,
                        prev_x: target_x,
                        prev_y: target_y,
                        target_x,
                        target_y,
                        facing: facing_to_radians(entity.facing),
                        team: self.team_palette.color_index(entity.owner),
                        hp: entity.hp,
                        alive: entity.alive,
                        model_key,
                        sequence: 0,
                    },
                );
            }
        }
        self.instances.retain(|id, _| present.contains(id));

        // 3. 事件消费（按 sequence 稳定排序 + 去重）。
        let mut events: Vec<&Event> = input.events.iter().collect();
        events.sort_by_key(|event| event.sequence);
        for event in events {
            if let Some(max) = self.max_sequence {
                if event.sequence <= max {
                    continue;
                }
            }
            if let Some(instance) = self.instances.get_mut(&event.entity) {
                apply_event(instance, event, library);
            }
            self.max_sequence = Some(match self.max_sequence {
                Some(max) => max.max(event.sequence),
                None => event.sequence,
            });
            self.applied_events += 1;
        }
        // 4. 迷雾缓存：只把本帧 VISIBLE 实例刷新为「上一已知态」。
        //    FOGGED 期间 `instances` 的移动 / 新建 / 阵亡 / 外观变化不写缓存，
        //    MASKED 实体不进缓存；重新 VISIBLE 时上一行已同步本帧只读视图。
        if let Some(fog) = self.fog_visibility.clone() {
            let current: Vec<(u64, Instance)> = self
                .instances
                .iter()
                .map(|(&id, instance)| (id, instance.clone()))
                .collect();
            for (id, instance) in current {
                if fog.visible_entity_ids.contains(&id) {
                    if instance.alive {
                        self.remembered_instances.insert(id, instance);
                    } else {
                        self.remembered_instances.remove(&id);
                    }
                }
            }
            self.remembered_instances.retain(|id, instance| {
                instance.alive
                    && (fog.visible_entity_ids.contains(id)
                        || fog.remembered_entity_ids.contains(id))
            });
        } else {
            self.remembered_instances.clear();
        }
        self.last_tick = view.tick;
    }

    /// 最近一次 `consume` 的显式回退诊断（`EntityId → reason`，只读）。
    /// 供 CPU 回归核对「缺资产显式可诊断回退」（tasks 6.1 ④）。
    pub fn fallback_diagnostics(&self) -> &BTreeMap<u64, &'static str> {
        &self.fallback_diagnostics
    }

    /// 注入一帧迷雾可见性；`None` 表示资源缺失并降级为不绘制雾遮罩。
    ///
    /// 资源缺失 MUST 以英文结构化 `key=value` 日志明确报告一次，随后只跳过
    /// 对应表现层元素，MUST NOT 静默降级、MUST NOT 改变模拟推进或写回
    /// 权威状态（R10.5 / `CODEBUDDY.md` §3）。
    /// 注入房间颜色覆盖；默认恒等映射，注入后只影响实例队伍色呈现。
    pub fn set_team_palette(&mut self, palette: TeamPalette) {
        self.team_palette = palette;
    }

    /// 当前队伍色调色板（供只读派生层复用同一映射）。
    pub fn team_palette(&self) -> TeamPalette {
        self.team_palette
    }

    pub fn set_fog_visibility(&mut self, visibility: Option<RenderFogVisibility>) {
        if visibility.is_none() {
            self.remembered_instances.clear();
            if !self.fog_missing_reported {
                log::warn!(
                    target: "w3_render",
                    "fog visibility unavailable: reason=missing_resource scope=presentation_only action=skip_fog_overlay"
                );
                self.fog_missing_reported = true;
            }
        } else {
            self.fog_missing_reported = false;
        }
        self.fog_visibility = visibility;
    }

    /// 当前迷雾可见性输入（owned 值拷贝，只读验收用）。
    pub fn fog_visibility(&self) -> Option<RenderFogVisibility> {
        self.fog_visibility.clone()
    }

    /// 当前会呈现的动态实例编号（稳定 `EntityId` 顺序，只读验收用）。
    pub fn presented_instance_ids(&self) -> Vec<u64> {
        self.drawable_instances()
            .into_iter()
            .map(|instance| instance.id)
            .collect()
    }

    /// 当前会呈现的动态实例 owned 值拷贝（稳定顺序，只读验收用）。
    pub fn presented_instances(&self) -> Vec<Instance> {
        self.drawable_instances().into_iter().cloned().collect()
    }

    /// 按迷雾可见性筛选动态实例：纯函数、稳定顺序、无随机源。
    ///
    /// VISIBLE 格取本帧 `instances` 的最新只读视图投影；FOGGED 格取上一
    /// 已知态缓存；MASKED 格不呈现。重新进入 VISIBLE 时天然按当前实例重建，
    /// 不会把冻结态写回 `instances` 或任何权威状态。
    fn drawable_instances(&self) -> Vec<&Instance> {
        drawable_instances(
            &self.instances,
            &self.remembered_instances,
            self.fog_visibility.as_ref(),
        )
    }

    /// 注入「静默回退」退化实现（仅供反向验证，tasks 6.1 ④）。
    /// 生产实现 MUST 保持默认 `false`（显式可诊断、写 `key=value` 日志）。
    pub fn with_silent_fallback(mut self, silent: bool) -> Self {
        self.silent_fallback = silent;
        self
    }

    /// 注入逐帧 billboard 退化模式（仅供反向验证，生产态 MUST 保持默认）。
    pub fn with_billboard_defect(mut self, mode: BillboardDefectMode) -> Self {
        self.billboard_defect = mode;
        self
    }

    /// 稳定顺序迭代所有实例（只读）。
    pub fn instances(&self) -> impl Iterator<Item = &Instance> {
        self.instances.values()
    }

    pub fn len(&self) -> usize {
        self.instances.len()
    }

    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }

    pub fn last_tick(&self) -> u64 {
        self.last_tick
    }

    pub fn max_sequence(&self) -> Option<u64> {
        self.max_sequence
    }

    pub fn applied_events(&self) -> u64 {
        self.applied_events
    }

    /// 对所有实例做视觉插值；只改表现层 `x` / `y`。
    pub fn interpolate_all(&mut self, alpha: f32) {
        self.interpolate_all_except(alpha, &BTreeSet::new());
    }

    /// 对除 `static_ids` 之外的实例做视觉插值；扎根古树 / 静止建筑 MUST 静止渲染。
    /// `alpha` 只来自累加器余数，只存在于表现层，不进权威状态 / 哈希 / 快照。
    pub fn interpolate_all_except(&mut self, alpha: f32, static_ids: &BTreeSet<u64>) {
        for (&id, instance) in self.instances.iter_mut() {
            if !static_ids.contains(&id) {
                instance.interpolate(alpha);
            }
        }
    }

    /// 注入导出地图的静态摆放（纯表现层）；`consume` 不会清除它们。
    /// 数据来自本机导出 JSON，MUST NOT 进入权威状态 / 状态哈希 / 快照。
    pub fn set_static_markers(&mut self, markers: Vec<StaticMarker>) {
        self.static_markers = markers;
    }

    /// 静态摆放数量（只读，供验收与诊断）。
    pub fn static_marker_count(&self) -> usize {
        self.static_markers.len()
    }

    /// 注入真实 tileset 贴图（6 层 RGBA8，纯表现层数据）。
    /// `None` 时地形回退到 6 色调色板；`consume` 不触碰本字段。
    pub fn set_terrain_tiles(&mut self, tiles: Option<Vec<RgbaImage>>) {
        self.terrain_tiles = tiles;
    }

    /// 注入地形 GPU 平铺贴图的层索引（真 GPU 纹理管线）。
    /// `Some` 时地形走 GPU 逐像素平铺采样，`None` 时回退 CPU 顶点色。
    /// 纯表现层数据，`consume` 不触碰；不进权威状态 / 状态哈希 / 快照。
    pub fn set_terrain_texture_layers(&mut self, layers: Option<TerrainTextureLayers>) {
        self.terrain_texture_layers = layers;
    }

    /// 注入真实地图静态摆放的 glTF 模型（已按位姿预展开的顶点）。
    /// 非空时 `build_vertices` 用它替代 `static_markers` 的程序化几何；
    /// 纯表现层数据，`consume` 不触碰。
    pub fn set_static_model_vertices(&mut self, vertices: Vec<SceneVertex>) {
        self.static_model_vertices = vertices;
    }

    /// 注入腐地贴图四边形（由只读权威腐地格 / 不死族建筑占地派生）。
    /// 纯表现层数据，`consume` 不触碰、不反写权威状态 / 哈希 / 快照。
    pub fn set_blight_vertices(&mut self, vertices: Vec<SceneVertex>) {
        self.blight_vertices = vertices;
    }

    /// 注入静态树 / 装饰物的逐帧 billboard 节点组（pivot + 局部偏移范围）。
    /// 纯表现层只读派生数据，`consume` 不触碰、不进权威状态 / 哈希 / 快照。
    pub fn set_billboard_node_groups(&mut self, groups: Vec<BillboardNodeGroup>) {
        self.billboard_node_groups = groups;
    }

    /// 逐帧 billboard 节点组数（只读，供验收 / 诊断）。
    pub fn billboard_node_group_count(&self) -> usize {
        self.billboard_node_groups.len()
    }

    /// 静态真实模型顶点数（只读，供验收 / 诊断）。
    pub fn static_model_vertex_count(&self) -> usize {
        self.static_model_vertices.len()
    }

    /// 注入动态实体类型键 → 真实烘焙模型；缺键的实例回退到程序化几何。
    pub fn set_entity_models(&mut self, models: BTreeMap<String, BakedModel>) {
        self.entity_models = models;
    }

    /// 真实绑定模型数（只读，供验收 / 诊断）。
    pub fn entity_model_count(&self) -> usize {
        self.entity_models.len()
    }

    /// 生成一帧的非索引 GPU 顶点：地形三角形 + 静态摆放 + 可见单位标记。
    /// 纯函数，稳定顺序、无随机源，便于 GPU readback 逐帧比对。
    ///
    /// 既有入口等价于 [`Self::build_vertices_with_occlusion`] 传 `None`，
    /// 即不做镜头遮挡剔除；保持全部旧调用点与 CPU 回归行为不变。
    pub fn build_vertices(&self, terrain: &TerrainMesh) -> Vec<SceneVertex> {
        self.build_vertices_with_occlusion(terrain, None)
    }

    /// 生成一帧的非索引 GPU 顶点，可按当前相机剔除遮挡视线的静态真实模型。
    ///
    /// 真实模型阶段：静态摆放优先用 [`Self::set_static_model_vertices`]
    /// 注入的真实网格顶点，动态单位优先用 [`Self::set_entity_models`]
    /// 绑定的真实网格按实例位姿展开；两者缺失时才回退程序化几何。
    /// `camera` 为 `Some` 且静态真实模型顶点非空时，按 [`Camera::eye_and_target`]
    /// 给出的 `eye → target` 视线通道整三角形剔除静态真实模型（War3 遮挡剔除
    /// 语义）；地形顶点、程序化 `static_markers`、动态实体顶点一律不剔除。
    /// 纯表现层 `f32` 派生，稳定顺序、无随机源，不进权威状态 / 哈希 / 快照。
    pub fn build_vertices_with_occlusion(
        &self,
        terrain: &TerrainMesh,
        camera: Option<&Camera>,
    ) -> Vec<SceneVertex> {
        let mut vertices = Vec::new();
        let mut expanded_static = Vec::new();
        self.write_vertices_into(&mut vertices, &mut expanded_static, terrain, camera);
        vertices
    }

    /// 把一帧场景写入调用方提供的常驻顶点槽位（不再是唯一展开方式）。
    ///
    /// 与 [`Self::build_vertices_with_occlusion`] 共用
    /// `resident::write_scene_vertices` 同一实现，故逐顶点顺序 / 遮挡剔除 /
    /// billboard 展开逐位一致；`out` 复用容量时跨帧不产生全量顶点流重建。
    /// 纯表现层 `f32` 派生，稳定顺序、无随机源，不进权威状态 / 哈希 / 快照。
    pub fn write_vertices_into(
        &self,
        out: &mut Vec<SceneVertex>,
        expanded_static: &mut Vec<SceneVertex>,
        terrain: &TerrainMesh,
        camera: Option<&Camera>,
    ) {
        let read = crate::resident::SceneRead {
            terrain_tiles: self.terrain_tiles.as_deref(),
            terrain_texture_layers: self.terrain_texture_layers.as_ref(),
            static_markers: &self.static_markers,
            static_model_vertices: &self.static_model_vertices,
            blight_vertices: &self.blight_vertices,
            billboard_node_groups: &self.billboard_node_groups,
            billboard_defect: self.billboard_defect,
            entity_models: &self.entity_models,
            instances_len: self.instances.len(),
            drawable: self.drawable_instances(),
        };
        crate::resident::write_scene_vertices(out, expanded_static, &read, terrain, camera);
    }

    /// `update` 相位：`camera.update()` → 游标归零 → 内层更新 → 倒序收缩 →
    /// 深度排序；剔除用 `camera.planes` + `testSphere`，呈现与拾取仍同源。
    ///
    /// 只读视图与表现层派生数据不反写 `RtsMatch`，不进权威状态 / 哈希 /
    /// 快照；无墙钟 / `HashMap` 迭代顺序 / 表现层独立随机源。
    pub fn update(&mut self, camera: &mut Camera, terrain: &TerrainMesh) {
        let drawable = drawable_instances(
            &self.instances,
            &self.remembered_instances,
            self.fog_visibility.as_ref(),
        );
        self.resident.update(
            camera,
            terrain,
            &drawable,
            &self.billboard_node_groups,
            &self.static_model_vertices,
        );
    }

    /// `startFrame` 相位：把排序后的场景展开进常驻顶点槽位（复用容量）。
    pub fn start_frame(&mut self, terrain: &TerrainMesh, camera: Option<&Camera>) {
        let read = crate::resident::SceneRead {
            terrain_tiles: self.terrain_tiles.as_deref(),
            terrain_texture_layers: self.terrain_texture_layers.as_ref(),
            static_markers: &self.static_markers,
            static_model_vertices: &self.static_model_vertices,
            blight_vertices: &self.blight_vertices,
            billboard_node_groups: &self.billboard_node_groups,
            billboard_defect: self.billboard_defect,
            entity_models: &self.entity_models,
            instances_len: self.instances.len(),
            drawable: drawable_instances(
                &self.instances,
                &self.remembered_instances,
                self.fog_visibility.as_ref(),
            ),
        };
        self.resident.start_frame(camera, terrain, &read);
    }

    /// `render` 相位：交出常驻顶点槽位的只读切片，不新建顶点流。
    pub fn render_vertices(&self) -> &[SceneVertex] {
        self.resident.render_vertices()
    }

    /// 常驻组织只读访问（供 CPU 回归核对容量 / 分配计数 / 稳定顺序）。
    pub fn resident(&self) -> &crate::resident::ResidentScene {
        &self.resident
    }

    /// 注入常驻组织退化模式（仅供反向验证，生产态 MUST 保持默认）。
    pub fn with_resident_defect(mut self, defect: crate::resident::ResidentDefectMode) -> Self {
        self.resident = self.resident.with_defect(defect);
        self
    }

    /// 单个存活实例的真实顶点流：优先绑定的真实 glTF 网格，缺键回退程序化
    /// 占位标记。`build_vertices` 与 `entity_screen_boxes` 共用本方法，确保
    /// 「用户看到的模型几何」与「HUD / 框选用的屏幕包围盒」逐顶点一致，
    /// 消除两套几何口径造成的选中框错位。纯表现层派生数据。
    fn instance_vertices(&self, instance: &Instance, terrain: &TerrainMesh) -> Vec<SceneVertex> {
        instance_vertices(instance, terrain, &self.entity_models)
    }

    /// 每个存活实体**真实模型顶点**投影到屏幕的包围盒（物理像素坐标），
    /// 作为 HUD 单位标记 / 选中框 / 框选命中的单一真值源。
    ///
    /// 背景：旧 `ScreenProjection::world_to_screen` / `unit_screen_bounds`
    /// 按程序化四面体的固定高度平面估算，
    /// 与阶段 3 起放大 4× 且贴地的真实 glTF 模型严重错位；
    /// zoom 拉近后偏差放大到上百像素、包围盒近全屏，导致「选框不贴合、
    /// 选不上」。本方法直接投影 `instance_vertices` 的真实顶点，天然贴合
    /// 用户所见，且对任意模型尺度 / 地形高度 / 相机 zoom 都成立。
    ///
    /// 返回 `BTreeMap<实体ID, (屏幕最小点, 屏幕最大点)>`；模型在相机背后
    /// （投影失败）时不纳入。`projection` 与渲染 `Camera::matrix` 同源。
    pub fn entity_screen_boxes(
        &self,
        terrain: &TerrainMesh,
        projection: &crate::gpu::ScreenProjection,
    ) -> BTreeMap<u64, ([f64; 2], [f64; 2])> {
        let mut out = BTreeMap::new();
        for instance in self.drawable_instances() {
            if !instance.alive {
                continue;
            }
            let vertices = self.instance_vertices(instance, terrain);
            if vertices.is_empty() {
                continue;
            }
            let mut min = [f64::INFINITY, f64::INFINITY];
            let mut max = [f64::NEG_INFINITY, f64::NEG_INFINITY];
            for v in &vertices {
                let p = projection.project_world_point(
                    f64::from(v.position[0]),
                    f64::from(v.position[1]),
                    f64::from(v.position[2]),
                );
                for axis in 0..2 {
                    min[axis] = min[axis].min(p[axis]);
                    max[axis] = max[axis].max(p[axis]);
                }
            }
            // 投影失败（相机背后）返回 -1e6；以有限性判定，避免污染包围盒。
            if min.iter().all(|v| v.is_finite() && *v > -1.0e5)
                && max.iter().all(|v| v.is_finite() && *v < 1.0e5)
            {
                out.insert(instance.id, (min, max));
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "scene_tests.rs"]
mod tests;
