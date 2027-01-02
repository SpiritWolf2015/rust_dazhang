//! wgpu / winit GPU 基建：窗口、交换链、渲染管线与只读帧循环。
//!
//! 本模块只消费 [`crate::scene::Scene`] 生成的只读顶点与 `Camera` 矩阵，
//! 不接触 `RtsMatch`。`RendererApp` 通过 [`FrameProducer`] 从 app 层取得
//! owned `WorldView` + 事件拷贝，表现层与确定性内核之间只有这条只读边界。
//!
//! `SharedWindow` 让 wgpu surface 与 app 共享同一个 `Arc<Window>`，避免
//! unsafe 表面创建，也避免自引用结构体。

mod block_on;
pub mod readback;

use std::sync::Arc;

use wgpu::rwh::{DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle};
use wgpu::util::DeviceExt;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

use w3_core::{Event, WorldView};

use crate::error::RenderError;
use crate::model::ModelLibrary;
use crate::scene::{
    BillboardRotation, FrameInput, Scene, SceneVertex, TEX_MODE_ADDITIVE, apply_rotation,
};
use crate::terrain::TerrainMesh;

use block_on::block_on;

const SHADER: &str = include_str!("../shaders/scene.wgsl");
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// 一个 `mat4x4<f32>` uniform 的字节数。
const UNIFORM_SIZE: u64 = 64;
/// 场景 Clear 背景色（线性空间，见 `record_scene`）。
///
/// 暗中性色：俯视取景下地图边界之外不露出亮蓝天幕，纯表现层常量。
const CLEAR_COLOR: wgpu::Color = wgpu::Color {
    r: 0.01,
    g: 0.01,
    b: 0.012,
    a: 1.0,
};
/// 上述 Clear 线性值写入 sRGB framebuffer 后 readback 的 sRGB 字节。
///
/// sRGB 编码 `linear→srgb`（近似 `1.055·c^(1/2.4)−0.055`）：
/// (0.01, 0.01, 0.012) → (0.100, 0.100, 0.112) → (25, 25, 29)。GPU 空流渲染
/// 与 `render_headless_rgba` 的 CPU 早退路径 MUST 用同一个值，否则空流基线
/// 在两条路径间不一致、无法作为可断言的背景基准。
pub const CLEAR_COLOR_SRGB: [u8; 4] = [25, 25, 29, 255];

/// 经典斜俯视相机的档位数量（六档联动**结构**，不是数据表数值）。
pub const CAMERA_PRESET_COUNT: usize = 6;
/// 开局档位索引：俯角最大的最远档。
pub const CAMERA_OPENING_PRESET: usize = 0;
/// 开局俯角（度，表现层 `[待核]` 拍板值）。
pub const CAMERA_OPENING_PITCH_DEGREES: f32 = 56.0;
/// 最近档俯角（度）；与开局档一起界定六档联动俯角区间。
pub const CAMERA_CLOSEST_PITCH_DEGREES: f32 = 21.0;
/// 垂直 FOV（度，表现层 `[待核]` 视觉 oracle 拍板值，六档恒定）。
///
/// 35° 由 Warsmash 运行时垂直全角语义推导，作为本机组图校准起点，
/// 不冒充已核实经典事实；不写入任何数据源 / MPQ 派生数值。与
/// [`CAMERA_EYE_SPAN_RATIO`]、模型显示尺度、纹理平铺尺度联动校准，
/// 只改本常量会过度放大模型并使纹理显粗（见 `scene_tests` 联动判据）。
pub const CAMERA_VERTICAL_FOV_DEGREES: f32 = 35.0;
/// 眼位水平方向系数（XY 平面）：经典水平角 0 对应方位 -90°（眼位沿 -Y）。
///
/// `[0.0, -1.1401754]` 的模长与旧字面量 `[0.7, 0.9]` 的 `hypot` 逐位相同
/// （`f32` 位模式 `0x3f91f144`），故 [`camera_preset_height_factor`] /
/// [`camera_preset_distance_scale`] / 俯角 / 眼距 / 六档联动全部不变，
/// 只把水平朝向从约 52.1° 校正到经典 -90°。Warsmash
/// `GameCameraManager.java:103,109` 的 `horizontalAngle=0` 给出眼位方向
/// 眼位在地图 -Y 侧；地图 X/Y 不换轴。
/// 旧 `[0.7, 0.9]` 是离屏夹具继承的非经典方位。
pub const CAMERA_HORIZONTAL: [f32; 2] = [0.0, -1.1401754];
/// 眼到目标直线距离与 `extent / zoom` 的比值（表现层 `[待核]` 视觉 oracle）。
///
/// 与 [`CAMERA_VERTICAL_FOV_DEGREES`] 联动校准：本机离屏 A-B 判据里改造前
/// 眼距约为经典内容区 1.13 倍，收窄到 1.45 后水平视野约为经典内容区
/// 1.11 倍；且 MUST 由同一组具名常量供 [`Camera::matrix`] /
/// [`ScreenProjection`] / 视野宽度公式复用，不立第二套口径。
///
/// 本比值**只**决定眼距，与内容区 `aspect` / 内容区高比无关：内容区比例
/// 与经典构图的差异 MUST 由视口口径吸收，MUST NOT 用本比值、模型显示尺度
/// 或纹理平铺尺度做等价补偿掩盖。比例裁决属 `[待核]` 表现层参数、须真窗口
/// 人工拍板后写入常量，本批次不冻结新值。
pub const CAMERA_EYE_SPAN_RATIO: f32 = 1.45;
/// 近裁剪面（世界单位）。
pub const CAMERA_NEAR_PLANE: f32 = 1.0;
/// 远裁剪面相对地形范围的倍率。
pub const CAMERA_FAR_PLANE_EXTENT_RATIO: f32 = 8.0;

/// 档位俯角（度）：从最远档到最近档线性联动，不含任何数据源数值。
pub fn camera_preset_pitch_degrees(index: usize) -> f32 {
    let step = (CAMERA_OPENING_PITCH_DEGREES - CAMERA_CLOSEST_PITCH_DEGREES)
        / (CAMERA_PRESET_COUNT - 1) as f32;
    CAMERA_OPENING_PITCH_DEGREES - step * index.min(CAMERA_PRESET_COUNT - 1) as f32
}

/// 档位垂直 FOV（弧度）：六档恒定，由拍板角度换算。
pub fn camera_preset_fov_radians(_index: usize) -> f32 {
    CAMERA_VERTICAL_FOV_DEGREES.to_radians()
}

/// 档位眼位高度系数：水平系数模长 × tan(俯角)，可直接复算俯角。
pub fn camera_preset_height_factor(index: usize) -> f32 {
    let horizontal = CAMERA_HORIZONTAL[0].hypot(CAMERA_HORIZONTAL[1]);
    horizontal * camera_preset_pitch_degrees(index).to_radians().tan()
}

/// 档位 `distance` 缩放：以恒定眼到目标直线距离反解水平距离参数。
pub fn camera_preset_distance_scale(index: usize) -> f32 {
    let horizontal = CAMERA_HORIZONTAL[0].hypot(CAMERA_HORIZONTAL[1]);
    let span = horizontal.hypot(camera_preset_height_factor(index));
    CAMERA_EYE_SPAN_RATIO / span
}

/// 由水平 / 高度系数复算俯角（度），供 CPU 判据与口径核对。
pub fn camera_pitch_degrees_from_factors(horizontal: [f32; 2], height_factor: f32) -> f32 {
    height_factor
        .atan2(horizontal[0].hypot(horizontal[1]))
        .to_degrees()
}

/// 开局俯角复算值（度），读取实现常量推导而非硬编码。
pub fn camera_opening_pitch_degrees() -> f32 {
    camera_pitch_degrees_from_factors(
        CAMERA_HORIZONTAL,
        camera_preset_height_factor(CAMERA_OPENING_PRESET),
    )
}

/// 开局垂直 FOV 复算值（度），读取实现常量推导而非硬编码。
pub fn camera_opening_fov_degrees() -> f32 {
    camera_preset_fov_radians(CAMERA_OPENING_PRESET).to_degrees()
}

/// 开局档在 target 平面的可视世界宽度（16:9 / 4:3 等宽高比可代入）。
///
/// 由具名常量调 [`camera_visible_width`]，与 [`Camera::matrix`] 的透视参数
/// 同源；表现层 `f32` 派生值，不进权威状态 / 状态哈希 / 快照。
pub fn camera_opening_visible_width(extent: f32, zoom: f32, aspect: f32) -> f32 {
    camera_visible_width(
        CAMERA_VERTICAL_FOV_DEGREES,
        CAMERA_EYE_SPAN_RATIO,
        extent,
        zoom,
        aspect,
    )
}

/// 显式 FOV / 眼距口径下的 target 平面可视世界宽度（唯一公式）。
///
/// 供 CPU 判据把改造前的 FOV / 眼距常量作为缺陷态注入同一条真实判据路径，
/// 不旁路模拟；正式渲染口径仍只由 [`camera_opening_visible_width`] 取具名常量。
/// 纯表现层 `f32` 计算，MUST NOT 由墙钟 / 刷新率 / 权威状态推导。
pub fn camera_visible_width(
    fov_degrees: f32,
    eye_span_ratio: f32,
    extent: f32,
    zoom: f32,
    aspect: f32,
) -> f32 {
    let eye_span = eye_span_ratio * extent / zoom.max(0.05);
    2.0 * eye_span * (fov_degrees.to_radians() * 0.5).tan() * aspect
}

/// 让 surface 与 app 共享窗口所有权：surface 持一个 Arc，app 持另一个 Arc
/// 用于 `request_redraw`。实现 `rwh` 句柄 trait 委托给内层 `Window`。
struct SharedWindow(Arc<Window>);

impl HasWindowHandle for SharedWindow {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.0.window_handle()
    }
}

impl HasDisplayHandle for SharedWindow {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        self.0.display_handle()
    }
}

/// 只读帧源：本地与联机对局共用的唯一呈现管线接缝。
///
/// 实现者持有唯一 `RtsMatch`，但 [`FrameProducer::next_frame`] 只交出
/// **当前**只读 `WorldView` 与事件拷贝，MUST NOT 调用 `RtsMatch::step()`；
/// 逻辑帧推进由客户端固定 30 Hz 整数帧累加器独立驱动（ADR 0002 §2、
/// design D2）。[`FrameProducer::interpolation_alpha`] 把累加器余数作为
/// 表现层插值系数送入渲染帧：默认 1.0 表示不插值，便于现有实现者零改动
/// 迁移；该系数只存在于表现层，MUST NOT 写回权威状态、状态哈希或快照。
pub trait FrameProducer {
    /// 只交出当前只读视图与事件拷贝，MUST NOT 推进模拟。
    fn next_frame(&mut self) -> (WorldView, Vec<Event>);

    /// 表现层插值系数，来自固定累加器的整数余数；默认不插值。
    fn interpolation_alpha(&self) -> f32 {
        1.0
    }
}

/// 相机空间基向量个数：6 个轴向 + 第 7 个相机前向射线。
///
/// 借鉴 Warsmash `viewer5/Camera.java` 的 `vectors[7]` /
/// `billboardedVectorsBase[7]` / `billboardedVectors[7]` 语义（只借鉴设计
/// 语义、不复制 AGPLv3 代码）；第 7 项即 `billboardedVectors[6]` 的相机
/// 射线，与 `scene::billboard_camera_ray` 同源。纯表现层常量。
pub const CAMERA_VECTOR_COUNT: usize = 7;
/// 视锥平面数（左 / 右 / 下 / 上 / 近 / 远）。
pub const CAMERA_PLANE_COUNT: usize = 6;
/// 相机空间 7 个基向量（未变换的常量基，纯表现层 `f32`）。
const BILLBOARDED_BASE: [[f32; 3]; CAMERA_VECTOR_COUNT] = [
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
    [0.0, 0.0, -1.0],
];

/// 表现层相机：按地形范围生成 MVP（WebGPU 深度 0..1），支持平移 / 缩放 / 旋转。
///
/// 全部字段都是**表现层专属**的 `f32` 状态，MUST NOT 反写 `RtsMatch`、
/// 进入 FNV-1a 状态哈希或 `SNAPSHOT_VERSION`（当前 30）快照（design D5）。
/// 默认参数（pan 为零、zoom 为 1、yaw 为 0）生成与 P3 既有验收一致的固定视角，
/// 因此扩展后已有呈现基线不变。
///
/// 常驻状态（4 组矩阵、`location` / `rotation` / `inverseRotation`、三方向轴、
/// 7 组向量、`planes[6]`、`dirty`）按 `update()` 的 dirty 门控 9 步重算，
/// 静止帧复用缓存；`matrix()` 仍是 `ScreenProjection` 与拾取共用的唯一
/// 公式来源，常驻缓存不构成第二套投影口径。
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    /// 视口宽高比。
    pub aspect: f32,
    /// 观察目标相对地形中心的 XY 平移（世界单位）。
    pub pan: [f32; 2],
    /// 缩放倍率（> 0，1.0 为默认距离）。
    pub zoom: f32,
    /// 绕 +Z 轴旋转（弧度）。
    pub yaw: f32,
    /// 相机世界位置（`eye`），仅在 dirty 帧重算。
    location: [f32; 3],
    /// 相机世界旋转（列向量语义），`viewMatrix` 3×3 的共轭。
    rotation: BillboardRotation,
    /// `rotation` 的共轭（相机世界旋转的逆）。
    inverse_rotation: BillboardRotation,
    /// 三方向轴：世界空间 right / up / backward。
    direction_x: [f32; 3],
    direction_y: [f32; 3],
    direction_z: [f32; 3],
    /// 投影矩阵。
    projection_matrix: glam::Mat4,
    /// 观察矩阵。
    view_matrix: glam::Mat4,
    /// 投影 × 观察矩阵（与 `matrix()` 输出逐位一致）。
    view_projection_matrix: glam::Mat4,
    /// `view_projection_matrix` 的逆。
    inverse_view_projection_matrix: glam::Mat4,
    /// 7 个世界轴向量（静止帧复用缓存）。
    vectors: [[f32; 3]; CAMERA_VECTOR_COUNT],
    /// 7 个相机空间常量基向量。
    billboarded_vectors_base: [[f32; 3]; CAMERA_VECTOR_COUNT],
    /// 7 个由 `inverseRotation` 变换后的 billboard 向量。
    billboarded_vectors: [[f32; 3]; CAMERA_VECTOR_COUNT],
    /// 从 `viewProjectionMatrix` 提取的 6 个视锥平面（`[nx, ny, nz, d]`）。
    planes: [[f32; 4]; CAMERA_PLANE_COUNT],
    /// 常驻缓存是否过期；所有 setter MUST 置 `true`。
    dirty: bool,
    /// `update()` 实际重算次数（表现层诊断计数，不进权威状态 / 哈希）。
    recalculations: u64,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            aspect: 1.0,
            pan: [0.0; 2],
            zoom: 1.0,
            yaw: 0.0,
            location: [0.0; 3],
            rotation: [[0.0; 3]; 3],
            inverse_rotation: [[0.0; 3]; 3],
            direction_x: [0.0; 3],
            direction_y: [0.0; 3],
            direction_z: [0.0; 3],
            projection_matrix: glam::Mat4::IDENTITY,
            view_matrix: glam::Mat4::IDENTITY,
            view_projection_matrix: glam::Mat4::IDENTITY,
            inverse_view_projection_matrix: glam::Mat4::IDENTITY,
            vectors: [[0.0; 3]; CAMERA_VECTOR_COUNT],
            billboarded_vectors_base: BILLBOARDED_BASE,
            billboarded_vectors: [[0.0; 3]; CAMERA_VECTOR_COUNT],
            planes: [[0.0; 4]; CAMERA_PLANE_COUNT],
            dirty: true,
            recalculations: 0,
        }
    }
}

impl Camera {
    /// 按视口宽高比构造默认相机，收窄 `Camera { aspect }` 字面量的 BREAKING 破坏面。
    pub fn new(aspect: f32) -> Self {
        Self {
            aspect,
            ..Self::default()
        }
    }

    /// 设置宽高比（窗口 `Resized` 输入映射专用，链式构造）。
    pub fn with_aspect(mut self, aspect: f32) -> Self {
        self.aspect = aspect;
        self.dirty = true;
        self
    }

    /// 设置平移（表现层输入映射专用，链式构造）。
    pub fn with_pan(mut self, pan: [f32; 2]) -> Self {
        self.pan = pan;
        self.dirty = true;
        self
    }

    /// 设置缩放，非法值钳到正值，避免矩阵退化。
    pub fn with_zoom(mut self, zoom: f32) -> Self {
        self.zoom = if zoom.is_finite() && zoom > 0.0 {
            zoom
        } else {
            1.0
        };
        self.dirty = true;
        self
    }

    /// 设置绕 +Z 轴旋转（弧度）。
    pub fn with_yaw(mut self, yaw: f32) -> Self {
        self.yaw = if yaw.is_finite() { yaw } else { 0.0 };
        self.dirty = true;
        self
    }

    /// 常驻缓存是否过期（只读，供 dirty 门控回归核对）。
    pub fn dirty(&self) -> bool {
        self.dirty
    }

    /// 实际重算次数（只读诊断，静止帧 MUST NOT 增长）。
    pub fn recalculations(&self) -> u64 {
        self.recalculations
    }

    /// 常驻 4 组矩阵（投影 / 观察 / 投影×观察 / 其逆，只读）。
    pub fn matrices(&self) -> [glam::Mat4; 4] {
        [
            self.projection_matrix,
            self.view_matrix,
            self.view_projection_matrix,
            self.inverse_view_projection_matrix,
        ]
    }

    /// 三方向轴（世界空间 right / up / backward，只读）。
    pub fn directions(&self) -> [[f32; 3]; 3] {
        [self.direction_x, self.direction_y, self.direction_z]
    }

    /// 7 个变换后的 billboard 向量（只读）；第 7 项是相机世界射线。
    pub fn billboarded_vectors(&self) -> [[f32; 3]; CAMERA_VECTOR_COUNT] {
        self.billboarded_vectors
    }

    /// 7 个常量基向量（只读，供复算判据核对）。
    pub fn billboarded_vectors_base(&self) -> [[f32; 3]; CAMERA_VECTOR_COUNT] {
        self.billboarded_vectors_base
    }

    /// 6 个视锥平面（只读，供 `test_sphere` 剔除）。
    pub fn planes(&self) -> [[f32; 4]; CAMERA_PLANE_COUNT] {
        self.planes
    }

    /// 相机世界位置（只读）。
    pub fn location(&self) -> [f32; 3] {
        self.location
    }

    /// 视锥球体剔除：`camera.planes` 的 6 个半空间全部满足才可见。
    ///
    /// 纯表现层 `f32` 判据，无墙钟 / 集合迭代 / 独立随机源；未 `update()`
    /// 的相机平面为零向量，等价于「不剔除」，不静默改画面语义。
    pub fn test_sphere(&self, center: [f32; 3], radius: f32) -> bool {
        self.planes.iter().all(|plane| {
            plane[0] * center[0] + plane[1] * center[1] + plane[2] * center[2] + plane[3] >= -radius
        })
    }

    /// 仅 dirty 时按 9 步重算常驻缓存并清 dirty，静止帧复用缓存。
    ///
    /// 步骤：① 投影矩阵 → ② `rotation.toMatrix(viewMatrix)` + translate →
    /// ③ `inverseRotation` 共轭 → ④ `viewProjectionMatrix` → ⑤ `unpackPlanes`
    /// → ⑥ `inverseViewMatrix` 求逆 → ⑦ 三方向轴变换 →
    /// ⑧ `inverseViewProjectionMatrix` 求逆 → ⑨ 7 个 `billboardedVectors`
    /// 变换 → `dirty=false`。④ 直接复用 [`Self::matrix`] 的同一公式结果，
    /// 故 `ScreenProjection` / 拾取仍是唯一投影口径。
    /// 所有缓存都是表现层只读派生，MUST NOT 写回权威状态 / 哈希 / 快照。
    pub fn update(&mut self, terrain: &TerrainMesh) {
        if !self.dirty {
            return;
        }
        // ① 投影矩阵：与 `matrix()` 的 `perspective_rh` 参数同源。
        self.projection_matrix = self.projection(terrain);
        // ② viewMatrix + translate；`location` 与 `eye_and_target` 同源。
        let (eye, target) = self.eye_and_target(terrain);
        self.location = eye;
        self.view_matrix = Self::view(eye, target);
        // ③ inverseRotation 共轭：viewMatrix 3×3 是相机世界旋转的转置。
        self.rotation = std::array::from_fn(|i| {
            [
                self.view_matrix.col(0)[i],
                self.view_matrix.col(1)[i],
                self.view_matrix.col(2)[i],
            ]
        });
        self.inverse_rotation = std::array::from_fn(|i| {
            [
                self.rotation[0][i],
                self.rotation[1][i],
                self.rotation[2][i],
            ]
        });
        // ④ viewProjectionMatrix：与 `matrix()` 输出逐位一致。
        self.view_projection_matrix = self.projection_matrix * self.view_matrix;
        debug_assert_eq!(
            self.view_projection_matrix.to_cols_array(),
            self.matrix(terrain).to_cols_array(),
            "reason=camera_cache_must_share_matrix_seam"
        );
        // ⑤ unpackPlanes：从 viewProjectionMatrix 提取 6 个视锥平面。
        self.planes = unpack_planes(self.view_projection_matrix);
        // ⑥ inverseViewMatrix 求逆（步骤 ⑦ 的中间量，不作为第 5 组常驻矩阵）。
        let inverse_view_matrix = self.view_matrix.inverse();
        // ⑦ 三方向轴变换：由 inverseViewMatrix 的列取相机世界旋转轴。
        self.direction_x = [
            inverse_view_matrix.col(0)[0],
            inverse_view_matrix.col(0)[1],
            inverse_view_matrix.col(0)[2],
        ];
        self.direction_y = [
            inverse_view_matrix.col(1)[0],
            inverse_view_matrix.col(1)[1],
            inverse_view_matrix.col(1)[2],
        ];
        self.direction_z = [
            inverse_view_matrix.col(2)[0],
            inverse_view_matrix.col(2)[1],
            inverse_view_matrix.col(2)[2],
        ];
        // ⑧ inverseViewProjectionMatrix 求逆。
        self.inverse_view_projection_matrix = self.view_projection_matrix.inverse();
        // ⑨ 7 个 billboardedVectors 变换；`vectors` 保留上一帧缓存供复用。
        for index in 0..CAMERA_VECTOR_COUNT {
            self.billboarded_vectors[index] =
                apply_rotation(self.rotation, self.billboarded_vectors_base[index]);
        }
        self.vectors = self.billboarded_vectors;
        self.recalculations += 1;
        self.dirty = false;
    }

    /// 观察矩阵的眼位与焦点，公式与 [`Camera::matrix`] 共用的唯一真值源。
    ///
    /// 按地形范围、`pan` / `zoom` / `yaw` 与开局档位系数复算，供视线通道
    /// 判据等表现层几何复用，避免另立第二套眼位口径。返回值是纯表现层
    /// `f32` 世界坐标，MUST NOT 进入权威状态、FNV-1a 状态哈希或快照。
    pub fn eye_and_target(&self, terrain: &TerrainMesh) -> ([f32; 3], [f32; 3]) {
        let cx = terrain.origin[0] + terrain.columns as f32 * terrain.cell_size * 0.5 + self.pan[0];
        let cy = terrain.origin[1] + terrain.rows as f32 * terrain.cell_size * 0.5 + self.pan[1];
        let preset = CAMERA_OPENING_PRESET;
        let extent = (terrain.columns.max(terrain.rows) as f32 * terrain.cell_size).max(1.0);
        let distance = extent * camera_preset_distance_scale(preset) / self.zoom.max(0.05);
        let (sin, cos) = self.yaw.sin_cos();
        let [hx, hy] = CAMERA_HORIZONTAL;
        let ground = terrain.height_at_world(cx, cy);
        let eye = [
            cx + distance * (hx * cos - hy * sin),
            cy + distance * (hx * sin + hy * cos),
            ground + distance * camera_preset_height_factor(preset),
        ];
        (eye, [cx, cy, ground])
    }

    /// 生成 MVP；几何常量表达经典六档 AOA / FOV / Distance / NearZ / FarZ
    /// 联动结构，`pan` / `zoom` / `yaw` 只影响观察矩阵，不触碰任何权威状态。
    pub fn matrix(self, terrain: &TerrainMesh) -> glam::Mat4 {
        let (eye, target) = self.eye_and_target(terrain);
        self.projection(terrain) * Self::view(eye, target)
    }

    fn view(eye: [f32; 3], target: [f32; 3]) -> glam::Mat4 {
        glam::Mat4::look_at_rh(eye.into(), target.into(), glam::Vec3::Z)
    }

    fn projection(&self, terrain: &TerrainMesh) -> glam::Mat4 {
        let extent = (terrain.columns.max(terrain.rows) as f32 * terrain.cell_size).max(1.0);
        glam::Mat4::perspective_rh(
            camera_preset_fov_radians(CAMERA_OPENING_PRESET),
            self.aspect.max(0.001),
            CAMERA_NEAR_PLANE,
            extent * CAMERA_FAR_PLANE_EXTENT_RATIO,
        )
    }
}

/// 从 `viewProjectionMatrix` 提取 6 个视锥平面（Gribb / Hartmann 行提取）。
///
/// WebGPU 深度 0..1 下近平面取第 2 行、远平面取 `row3 - row2`；归一化后
/// 平面为 `[nx, ny, nz, d]`，内侧满足 `n·p + d >= 0`。纯表现层 `f32`
/// 派生，无随机源、无集合迭代顺序，不进权威状态 / 哈希 / 快照。
fn unpack_planes(matrix: glam::Mat4) -> [[f32; 4]; CAMERA_PLANE_COUNT] {
    let row = |r: usize| {
        [
            matrix.col(0)[r],
            matrix.col(1)[r],
            matrix.col(2)[r],
            matrix.col(3)[r],
        ]
    };
    let (r0, r1, r2, r3) = (row(0), row(1), row(2), row(3));
    let combine = |a: [f32; 4], b: [f32; 4], sign: f32| {
        std::array::from_fn::<f32, 4, _>(|i| a[i] + sign * b[i])
    };
    let planes = [
        combine(r3, r0, 1.0),
        combine(r3, r0, -1.0),
        combine(r3, r1, 1.0),
        combine(r3, r1, -1.0),
        r2,
        combine(r3, r2, -1.0),
    ];
    std::array::from_fn(|index| {
        let plane = planes[index];
        let length = plane[0].hypot(plane[1]).hypot(plane[2]);
        if !length.is_finite() || length <= 1.0e-9 {
            [0.0; 4]
        } else {
            [
                plane[0] / length,
                plane[1] / length,
                plane[2] / length,
                plane[3] / length,
            ]
        }
    })
}

/// 屏幕 ↔ 世界（XY 平面）的拾取投影，与 [`Camera::matrix`] 由同一组参数构造。
///
/// 输入拾取（框选 / 命中 / HUD 位置）复用它，消除「渲染用透视斜视投影、
/// 拾取用线性正交映射」两套口径造成的错位。`world_to_screen` 以单位占位
/// 标记的中心平面为基准（与用户看到的四面体对齐），`screen_to_world` 以
/// z=0 地面为基准（命令目标落在地面）；二者各司其职，均为表现层 `f32` /
/// `f64` 运算，MUST NOT 进入权威状态、状态哈希或快照。
#[derive(Clone, Copy, Debug)]
pub struct ScreenProjection {
    view_proj: glam::Mat4,
    inverse: glam::Mat4,
    width: f32,
    height: f32,
    /// 内容区相对整窗左上角的原点（物理像素），默认铺满整窗。
    offset: [f32; 2],
}

impl ScreenProjection {
    /// 由相机与地形构造；矩阵与 [`Camera::matrix`] 输出逐位一致。
    pub fn new(camera: &Camera, terrain: &TerrainMesh, width: f32, height: f32) -> Self {
        Self::with_viewport(camera, terrain, width, height, [0.0, 0.0])
    }

    /// 由相机、地形与 3D 内容区矩形构造（HUD 扣除后的视区）。
    ///
    /// `width` / `height` 是内容区尺寸、`offset` 是内容区原点；矩阵仍与
    /// [`Camera::matrix`] 同源（`aspect` 由内容区尺寸给出），只是把 NDC
    /// 映射到整窗坐标下的子矩形，绝不引入第二套投影口径。
    pub fn with_viewport(
        camera: &Camera,
        terrain: &TerrainMesh,
        width: f32,
        height: f32,
        offset: [f32; 2],
    ) -> Self {
        let view_proj = (*camera).matrix(terrain);
        Self {
            view_proj,
            inverse: view_proj.inverse(),
            width: width.max(1.0),
            height: height.max(1.0),
            offset,
        }
    }

    /// 内容区尺寸（物理像素），供视区同源验收。
    pub fn viewport_size(&self) -> [f32; 2] {
        [self.width, self.height]
    }

    /// 内容区原点（物理像素），供视区同源验收。
    pub fn viewport_offset(&self) -> [f32; 2] {
        self.offset
    }

    fn project_point(&self, x: f64, y: f64, z: f64) -> [f64; 2] {
        let clip = self.view_proj * glam::Vec4::new(x as f32, y as f32, z as f32, 1.0);
        if clip.w <= 0.0 {
            // 点在相机背后：返回屏幕外的确定值，使命中测试自然失败。
            return [-1.0e6, -1.0e6];
        }
        let ndc = clip.truncate() / clip.w;
        [
            (f64::from(ndc.x) + 1.0) * 0.5 * f64::from(self.width) + f64::from(self.offset[0]),
            (1.0 - f64::from(ndc.y)) * 0.5 * f64::from(self.height) + f64::from(self.offset[1]),
        ]
    }

    /// 把任意世界点 `(x,y,z)` 投影到屏幕像素坐标（含显式高度 `z`）。
    ///
    /// 供 HUD / 拾取在已知模型贴地高度或模型顶点高度时精确投影，避免
    /// [`Self::world_to_screen`] 固定用占位标记中心平面的低空假设，在真实
    /// 模型放大 / 地形起伏下把选中框拉到与模型不同的屏幕位置。纯表现层。
    pub fn project_world_point(&self, x: f64, y: f64, z: f64) -> [f64; 2] {
        self.project_point(x, y, z)
    }

    /// 单位世界坐标 `(x, y)` → 屏幕像素坐标，投影到单位占位标记中心平面。
    pub fn world_to_screen(&self, world: [f64; 2]) -> [f64; 2] {
        self.project_point(
            world[0],
            world[1],
            f64::from(crate::scene::UNIT_MARKER_SIZE * 0.8),
        )
    }

    /// 单位占位标记在屏幕上的保守包围盒：覆盖任意朝向的四面体，
    /// 供框选 / 命中 / HUD 选中框使用，避免固定小半径漏点。
    pub fn unit_screen_bounds(&self, world: [f64; 2]) -> ([f64; 2], [f64; 2]) {
        let size = f64::from(crate::scene::UNIT_MARKER_SIZE);
        let mut min = [f64::MAX, f64::MAX];
        let mut max = [f64::MIN, f64::MIN];
        for (dx, z, dy) in [
            (0.0, size * 1.6, 0.0),
            (-size, 0.0, -size),
            (size, 0.0, -size),
            (-size, 0.0, size),
            (size, 0.0, size),
        ] {
            let point = self.project_point(world[0] + dx, world[1] + dy, z);
            for axis in 0..2 {
                min[axis] = min[axis].min(point[axis]);
                max[axis] = max[axis].max(point[axis]);
            }
        }
        (min, max)
    }

    /// 屏幕像素坐标 → 与 z=0 地面平面的交点世界坐标 `(x, y)`；
    /// 射线与地面平行时返回 `None`，由调用方显式报错。
    pub fn screen_to_world(&self, screen: [f64; 2]) -> Option<[f64; 2]> {
        let local_x = screen[0] - f64::from(self.offset[0]);
        let local_y = screen[1] - f64::from(self.offset[1]);
        let nx = (local_x / f64::from(self.width)) * 2.0 - 1.0;
        let ny = 1.0 - (local_y / f64::from(self.height)) * 2.0;
        let unproject = |z: f32| {
            let point = self.inverse * glam::Vec4::new(nx as f32, ny as f32, z, 1.0);
            if point.w.abs() < 1.0e-9 {
                None
            } else {
                Some(point.truncate() / point.w)
            }
        };
        let near = unproject(0.0)?;
        let far = unproject(1.0)?;
        let direction = far - near;
        if direction.z.abs() < 1.0e-9 {
            return None;
        }
        let t = -near.z / direction.z;
        let hit = near + direction * t;
        Some([f64::from(hit.x), f64::from(hit.y)])
    }
}

#[cfg(test)]
mod projection_tests {
    use super::*;

    fn terrain() -> TerrainMesh {
        let hf: w3_content::TerrainHeightfield = serde_yml::from_str(
            r#"{"tilepointWidth":2,"tilepointHeight":2,"mapWidth":1,"mapHeight":1,
                "heights":[0,0,0,0]}"#,
        )
        .unwrap();
        TerrainMesh::from_heightfield(&hf).unwrap()
    }

    #[test]
    fn screen_to_world_inverts_ground_projection() {
        let camera = Camera::new(16.0 / 9.0);
        let terrain = terrain();
        let view_proj = camera.matrix(&terrain);
        let projection = ScreenProjection::new(&camera, &terrain, 1280.0, 720.0);
        for world in [[0.0, 0.0], [32.0, -16.0], [-32.0, 24.0], [8.0, 8.0]] {
            // 地面点（z=0）经 `Camera::matrix` 投影到屏幕。
            let clip = view_proj * glam::Vec4::new(world[0] as f32, world[1] as f32, 0.0, 1.0);
            let ndc = clip.truncate() / clip.w;
            let screen = [
                (f64::from(ndc.x) + 1.0) * 0.5 * 1280.0,
                (1.0 - f64::from(ndc.y)) * 0.5 * 720.0,
            ];
            let back = projection.screen_to_world(screen).expect("ground hit");
            // f32 矩阵求逆带来的误差远小于 1 像素，对拾取无影响。
            assert!(
                (back[0] - world[0]).abs() < 0.1 && (back[1] - world[1]).abs() < 0.1,
                "world={world:?} screen={screen:?} back={back:?}"
            );
        }
    }

    #[test]
    fn z_up_cardinals_and_rotated_view_roundtrip_share_one_projection() {
        let terrain = terrain();
        for [width, height] in [[1280.0, 640.0], [768.0, 704.0]] {
            for yaw in [0.0, 0.71] {
                let mut camera = Camera::new(width / height).with_yaw(yaw);
                camera.update(&terrain);
                let view =
                    ScreenProjection::with_viewport(&camera, &terrain, width, height, [12.0, 40.0]);
                assert_eq!(camera.matrices()[2], view.view_proj);
                let (_, target) = camera.eye_and_target(&terrain);
                let [cx, cy, _] = target.map(f64::from);
                let points = [
                    [cx - 19.0, cy],
                    [cx + 19.0, cy],
                    [cx, cy + 23.0],
                    [cx, cy - 23.0],
                ];
                let pixels = points.map(|[x, y]| view.project_world_point(x, y, 0.0));
                assert!(pixels[0][0] < pixels[1][0], "west must be left of east");
                assert!(pixels[2][1] < pixels[3][1], "north must be above south");
                for (point, pixel) in points.into_iter().zip(pixels) {
                    let hit = view.screen_to_world(pixel).expect("ground hit");
                    assert!(
                        (hit[0] - point[0]).hypot(hit[1] - point[1]) < 0.08,
                        "{point:?} {hit:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn gpu_projection_rejects_stale_picking_projection() {
        let terrain = terrain();
        let [width, height] = [1216.0_f32, 656.0];
        let offset = [24.0_f32, 76.0];
        let mut camera = Camera::new(width / height).with_yaw(0.71);
        camera.update(&terrain);
        let view = ScreenProjection::with_viewport(&camera, &terrain, width, height, offset);
        let world = [31.0, -17.0];
        // 从 GPU 使用的相机矩阵独立得到可见地标像素，不让拾取矩阵自证闭合。
        let clip = camera.matrix(&terrain) * glam::Vec4::new(31.0, -17.0, 0.0, 1.0);
        let ndc = clip.truncate() / clip.w;
        let pixel = [
            f64::from(offset[0] + (ndc.x + 1.0) * 0.5 * width),
            f64::from(offset[1] + (1.0 - ndc.y) * 0.5 * height),
        ];
        let matches_gpu = |view: ScreenProjection| {
            let forward = view.project_world_point(world[0], world[1], 0.0);
            (forward[0] - pixel[0]).hypot(forward[1] - pixel[1]) < 0.01
                && view
                    .screen_to_world(pixel)
                    .is_some_and(|hit| (hit[0] - world[0]).hypot(hit[1] - world[1]) < 0.08)
        };
        assert!(
            matches_gpu(view),
            "picking must use the GPU view and inverse"
        );

        // 相机已转动：拾取整套矩阵停在旧姿态，或者仅逆矩阵停在旧姿态。
        let stale_camera = Camera::new(width / height);
        let stale = ScreenProjection::with_viewport(&stale_camera, &terrain, width, height, offset);
        assert!(!matches_gpu(stale), "a second picking projection must fail");
        assert!(
            !matches_gpu(ScreenProjection {
                inverse: stale.inverse,
                ..view
            }),
            "a stale inverse alone must fail"
        );
    }

    /// 经典眼位水平方位 -90° 与模长守恒的 CPU 判据。
    ///
    /// Warsmash `GameCameraManager.java:103,109` 的 `horizontalAngle=0`
    /// 给出眼位在地图 -Y 侧、水平角为 -90°。
    /// 形态①：旧字面量 `[0.7, 0.9]` 的约 52.1° 方位必被同一判据拒绝；
    /// 模长逐位相同则俯角 / 眼距 / 六档联动 / 拾取同源性都不退化。
    #[test]
    fn classic_horizontal_azimuth_keeps_eye_span_unchanged() {
        let [hx, hz] = CAMERA_HORIZONTAL;
        let azimuth = hz.atan2(hx).to_degrees();
        let legacy: [f32; 2] = [0.7, 0.9];
        let legacy_azimuth = legacy[1].atan2(legacy[0]).to_degrees();
        assert!(
            (azimuth + 90.0).abs() < 1.0e-3,
            "reason=azimuth_must_be_minus_90 azimuth={azimuth}"
        );
        assert!(
            (legacy_azimuth + 90.0).abs() > 30.0,
            "reason=legacy_azimuth_must_fail criterion legacy={legacy_azimuth}"
        );
        assert_eq!(
            hx.hypot(hz).to_bits(),
            legacy[0].hypot(legacy[1]).to_bits(),
            "reason=horizontal_modulus_bitwise_unchanged"
        );
        assert!(
            (camera_opening_pitch_degrees() - CAMERA_OPENING_PITCH_DEGREES).abs() < 1.0e-3,
            "reason=pitch_from_same_factors"
        );
        let camera = Camera::new(16.0 / 9.0).with_zoom(7.0);
        let (eye, target) = camera.eye_and_target(&terrain());
        let dx = eye[0] - target[0];
        let dy = eye[1] - target[1];
        assert!(
            dx.abs() < 1.0e-4 && dy < 0.0,
            "reason=eye_direction_is_minus_y dx={dx} dy={dy}"
        );
        // `ScreenProjection` 仍与 `Camera::matrix` 同源，框选 / 拾取不退化。
        let projection = ScreenProjection::new(&camera, &terrain(), 1280.0, 720.0);
        let back = projection
            .screen_to_world([640.0, 360.0])
            .expect("center ground hit");
        assert!(back.iter().all(|v| v.is_finite()));
    }

    /// 六档联动结构、35° 允许下界与开局取景的 CPU 判据（spec 六档语义与区间判据）。
    ///
    /// 形态①反向验证：把区间下界 / FOV / 眼距常量退回旧值时，区间与元断言
    /// 必失败；旧几何（高度系数 1.1、FOV 0.9 rad）作为反例显式参与，
    /// 防止判据退化成与常量自比较的恒真式。
    #[test]
    fn opening_camera_geometry_is_recomputable_and_in_classic_range() {
        const FOV_RANGE: std::ops::RangeInclusive<f32> = 35.0..=70.0;
        const LEGACY_FOV_LOWER_BOUND: f32 = 50.0;
        const LEGACY_FOV_DEGREES: f32 = 50.0;
        const LEGACY_EYE_SPAN_RATIO: f32 = 1.58429795;
        let pitch = camera_opening_pitch_degrees();
        let fov = camera_opening_fov_degrees();
        assert!(
            (21.0..=56.0).contains(&pitch),
            "pitch out of classic range: pitch={pitch}"
        );
        assert!(
            FOV_RANGE.contains(&fov),
            "fov out of classic range: fov={fov}"
        );
        // 35° 允许下界：下界收窄回 50° 时正式常量必被拒，元断言防判据恒真。
        assert!(FOV_RANGE.contains(&35.0));
        assert!(!FOV_RANGE.contains(&34.0));
        assert!(
            !(LEGACY_FOV_LOWER_BOUND..=70.0).contains(&fov),
            "narrowed lower bound must reject the 35 degree constant: fov={fov}"
        );
        assert!(
            (pitch - CAMERA_OPENING_PITCH_DEGREES).abs() < 1.0e-3,
            "pitch must be recomputed from height factor: pitch={pitch}"
        );
        assert!(
            (fov - CAMERA_VERTICAL_FOV_DEGREES).abs() < 1.0e-3,
            "fov must be recomputed from radians: fov={fov}"
        );

        // 反例：旧高度系数 1.1 复算约 44°、旧 FOV 0.9 rad 约 51.6°。
        // 后者仍落在 35°–70° 区间内，故用它证明「复算值必须等于具名常量」
        // 这条判据有判别力、不是把区间自比较当通过（形态①改坏验红）。
        let old_pitch = camera_pitch_degrees_from_factors(CAMERA_HORIZONTAL, 1.1);
        let old_fov = 0.9_f32.to_degrees();
        assert!(
            (old_pitch - pitch).abs() > 5.0 && old_pitch < 50.0,
            "old pitch must differ from opening pitch: old={old_pitch} new={pitch}"
        );
        assert!(
            FOV_RANGE.contains(&old_fov) && (old_fov - fov).abs() > 10.0,
            "old fov must not pass the opening fov criterion: old={old_fov} new={fov}"
        );

        // 六档结构：俯角单调递减、FOV 恒定、distance 缩放单调补足眼距。
        assert_eq!(CAMERA_PRESET_COUNT, 6);
        for index in 1..CAMERA_PRESET_COUNT {
            assert!(
                camera_preset_pitch_degrees(index) < camera_preset_pitch_degrees(index - 1),
                "preset pitch must decrease: index={index}"
            );
            assert!(
                camera_preset_distance_scale(index) > camera_preset_distance_scale(index - 1),
                "preset distance scale must grow: index={index}"
            );
            assert_eq!(
                camera_preset_fov_radians(index),
                camera_preset_fov_radians(index - 1)
            );
            let span = CAMERA_HORIZONTAL[0]
                .hypot(CAMERA_HORIZONTAL[1])
                .hypot(camera_preset_height_factor(index));
            assert!(
                (span * camera_preset_distance_scale(index) - CAMERA_EYE_SPAN_RATIO).abs() < 1.0e-5,
                "eye span must stay constant across presets: index={index}"
            );
        }

        // 视野尺度不退化改为联动校准口径：开局 zoom=7、16:9 下约 60 世界
        // 单位，与经典内容区同量级；改造前约 97（离屏 A-B 的 1.79 倍差距），
        // 旧态由同一 `camera_visible_width` 公式注入并断言必失败（形态①）。
        let width = camera_opening_visible_width(258.0, 7.0, 16.0 / 9.0);
        let legacy_width = camera_visible_width(
            LEGACY_FOV_DEGREES,
            LEGACY_EYE_SPAN_RATIO,
            258.0,
            7.0,
            16.0 / 9.0,
        );
        assert!(
            (45.0..=70.0).contains(&width),
            "opening visible width regressed: width={width}"
        );
        assert!(
            !(45.0..=70.0).contains(&legacy_width),
            "legacy fov and eye span must fail linkage criterion: legacy_width={legacy_width}"
        );
        // 与 `Camera::matrix` 同源：矩阵有限、拾取反投影仍可闭合。
        let camera = Camera::new(16.0 / 9.0).with_zoom(7.0);
        let projection = ScreenProjection::new(&camera, &terrain(), 1280.0, 720.0);
        let back = projection
            .screen_to_world([640.0, 360.0])
            .expect("center ground hit");
        assert!(back.iter().all(|v| v.is_finite()));
    }

    /// 内容区视区与拾取同源：偏移只是整窗坐标下的矩形原点，反投影仍闭合。
    #[test]
    fn viewport_offset_keeps_single_projection_seam() {
        let terrain = terrain();
        let camera = Camera::new(16.0 / 9.0);
        let full = ScreenProjection::new(&camera, &terrain, 1280.0, 720.0);
        let offset = ScreenProjection::with_viewport(&camera, &terrain, 1280.0, 500.0, [0.0, 40.0]);
        assert_eq!(offset.viewport_size(), [1280.0, 500.0]);
        assert_eq!(offset.viewport_offset(), [0.0, 40.0]);
        assert_eq!(full.viewport_offset(), [0.0, 0.0]);
        // 同一矩阵；不同点只因视区高度不同，偏移本身不改变世界点。
        let world = [8.0, -4.0];
        let local = full.world_to_screen(world);
        let shifted = offset.world_to_screen(world);
        assert!((shifted[0] - local[0]).abs() < 1.0e-6);
        assert!((shifted[1] - local[1] * (500.0 / 720.0) - 40.0).abs() < 1.0e-4);
        let back = offset.screen_to_world(shifted).expect("content ground hit");
        let ground = ScreenProjection::with_viewport(&camera, &terrain, 1280.0, 500.0, [0.0, 40.0])
            .screen_to_world(offset.project_world_point(world[0], world[1], 0.0))
            .expect("ground point hit");
        assert!((ground[0] - world[0]).abs() < 0.1 && (ground[1] - world[1]).abs() < 0.1);
        assert!(back.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn projection_matches_camera_matrix() {
        let terrain = terrain();
        let camera = Camera::new(1.5)
            .with_pan([8.0, -4.0])
            .with_zoom(1.5)
            .with_yaw(0.3);
        let view_proj = camera.matrix(&terrain);
        let projection = ScreenProjection::new(&camera, &terrain, 800.0, 600.0);
        let world = [16.0, 24.0];
        let pick_height = crate::scene::UNIT_MARKER_SIZE * 0.8;
        let clip = view_proj * glam::Vec4::new(world[0] as f32, world[1] as f32, pick_height, 1.0);
        let ndc = clip.truncate() / clip.w;
        let expected = [
            (f64::from(ndc.x) + 1.0) * 0.5 * 800.0,
            (1.0 - f64::from(ndc.y)) * 0.5 * 600.0,
        ];
        let actual = projection.world_to_screen(world);
        assert!((actual[0] - expected[0]).abs() < 1.0e-6);
        assert!((actual[1] - expected[1]).abs() < 1.0e-6);
    }
}

fn create_depth_view(device: &wgpu::Device, width: u32, height: u32) -> wgpu::TextureView {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("w3-render depth"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: DEPTH_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

/// 一条场景管线的全部资源；地形与单位共用一个 pipeline（CPU 已展开三角形）。
/// 纹理数组 / sampler / 布局也在此持有，保证 bind group 引用的资源存活。
struct PipelineResources {
    pipeline: wgpu::RenderPipeline,
    additive_pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    uniform_buffer: wgpu::Buffer,
    // 以下资源由 bind group 引用，需在此持有以保活（wgpu 资源为引用计数句柄）。
    _texture: wgpu::Texture,
    _texture_view: wgpu::TextureView,
    _sampler: wgpu::Sampler,
}

/// 创建 `texture_2d_array` 纹理 + view + sampler。
///
/// `textures` 为 `None` / 空时创建 1 层纯白占位纹理：无本机资产 / 纯顶点色
/// 路径下 shader 的 `tex_mode=0` 不采样纹理，占位资源仅保证 bind group 合法，
/// 使既有入口与 headless 单测零语义改动。真实资产路径上传全部层。
///
/// 每行 `TEXTURE_LAYER_SIZE(256) × 4 = 1024` 字节天然满足 wgpu 的 256 字节
/// 行对齐；`depth_or_array_layers` 用 `D2Array` view，供 WGSL `texture_2d_array`。
fn create_scene_textures(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    textures: Option<&w3_content::TextureArray>,
) -> (wgpu::Texture, wgpu::TextureView, wgpu::Sampler) {
    use w3_content::TEXTURE_LAYER_SIZE;
    let placeholder_bytes = vec![255u8; (TEXTURE_LAYER_SIZE * TEXTURE_LAYER_SIZE * 4) as usize];
    // 上传前校验数组完整性：数据被写坏时显式英文日志 + 回退纯白占位层，
    // 绝不静默跳过某层上传（否则该层读到未初始化纹素会花屏）。`None` 是
    // 无本机资产的既有合法路径（顶点色模式），不算异常。
    let valid = textures.is_some_and(|array| array.is_valid());
    if let Some(array) = textures {
        if !valid {
            log::warn!(
                target: "w3_render",
                "scene texture array invalid: size={} layers={} pixels={} fallback=placeholder_white",
                array.size,
                array.layer_count,
                array.pixels.len(),
            );
        }
    }
    let (size, layers, pixels): (u32, u32, &[u8]) = match textures {
        Some(array) if valid => (array.size, array.layer_count, array.pixels.as_slice()),
        _ => (TEXTURE_LAYER_SIZE, 1, placeholder_bytes.as_slice()),
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("w3-render scene texture array"),
        size: wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: layers,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let layer_bytes = (size * size * 4) as usize;
    // `is_valid` / 占位路径已保证 `pixels.len() == layers * layer_bytes`，故
    // `chunks_exact` 恰好产出 `layers` 个完整层，不存在静默跳过某层的分支。
    for (layer, chunk) in pixels.chunks_exact(layer_bytes).enumerate() {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: layer as u32,
                },
                aspect: wgpu::TextureAspect::All,
            },
            chunk,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size * 4),
                rows_per_image: Some(size),
            },
            wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 1,
            },
        );
    }
    let texture_view = texture.create_view(&wgpu::TextureViewDescriptor {
        label: Some("w3-render scene texture array view"),
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    });
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("w3-render scene sampler"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Nearest,
        ..Default::default()
    });
    (texture, texture_view, sampler)
}

fn build_pipeline(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    format: wgpu::TextureFormat,
    textures: Option<&w3_content::TextureArray>,
) -> PipelineResources {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("w3-render scene shader"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("w3-render globals + textures"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2Array,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("w3-render pipeline layout"),
        bind_group_layouts: &[Some(&bind_group_layout)],
        ..Default::default()
    });
    let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("w3-render mvp"),
        size: UNIFORM_SIZE,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let (texture, texture_view, sampler) = create_scene_textures(device, queue, textures);
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("w3-render globals + textures"),
        layout: &bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&texture_view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ],
    });
    let make_pipeline = |label, blend, depth_write| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<SceneVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x3,
                            offset: 0,
                            shader_location: 0,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x3,
                            offset: 12,
                            shader_location: 1,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 24,
                            shader_location: 2,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 40,
                            shader_location: 3,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32,
                            offset: 48,
                            shader_location: 4,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32,
                            offset: 52,
                            shader_location: 5,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32,
                            offset: 56,
                            shader_location: 6,
                        },
                    ],
                })],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                // WC3 树叶 / 树冠是 `doubleSided` 的竖直 billboard 面片，正面剔除
                // 会把背对相机的一半面片剔掉、只剩细杆。单管线 / 单 draw call 无法
                // 按几何区分剔除模式，故全局关闭背面剔除，让双面 billboard 完整显示。
                cull_mode: None,
                front_face: wgpu::FrontFace::Ccw,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(depth_write),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(blend),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    let pipeline = make_pipeline(
        "w3-render scene pipeline",
        wgpu::BlendState::ALPHA_BLENDING,
        true,
    );
    let additive_pipeline = make_pipeline(
        "w3-render additive scene pipeline",
        wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        },
        false,
    );
    PipelineResources {
        pipeline,
        additive_pipeline,
        bind_group,
        uniform_buffer,
        _texture: texture,
        _texture_view: texture_view,
        _sampler: sampler,
    }
}

/// 3D 内容区在交换链纹理上的物理像素矩形（纯表现层视区）。
///
/// x / y 是相对整窗左上角的原点，宽高是内容区尺寸；`None` 表示铺满
/// 交换链。客户端 HUD 用同样的矩形构造 [`ScreenProjection`]，故渲染视口
/// 与拾取投影是同一套口径，不出现第二套投影。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneViewport {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// 对同一三角流稳定分批；没有加法材质时直接上传原始切片。
fn upload_scene_vertices(device: &wgpu::Device, vertices: &[SceneVertex]) -> (wgpu::Buffer, u32) {
    use std::borrow::Cow;
    let additive = |v: &SceneVertex| v.tex_mode == TEX_MODE_ADDITIVE;
    let regular = vertices.iter().filter(|v| !additive(v)).count();
    let ordered = if regular == vertices.len() || regular == 0 {
        Cow::Borrowed(vertices)
    } else {
        Cow::Owned(
            vertices
                .iter()
                .filter(|v| !additive(v))
                .chain(vertices.iter().filter(|v| additive(v)))
                .copied()
                .collect(),
        )
    };
    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("w3-render scene vertices"),
        contents: bytemuck::cast_slice(ordered.as_ref()),
        usage: wgpu::BufferUsages::VERTEX,
    });
    (buffer, regular as u32)
}

/// 记录一次场景 pass；`color_view` / `depth_view` 决定渲染到交换链还是离屏纹理。
fn record_scene(
    encoder: &mut wgpu::CommandEncoder,
    color_view: &wgpu::TextureView,
    depth_view: &wgpu::TextureView,
    resources: &PipelineResources,
    (vertex_buffer, regular_count): (&wgpu::Buffer, u32),
    vertex_count: u32,
    scene_viewport: Option<SceneViewport>,
) {
    let color_attachments = [Some(wgpu::RenderPassColorAttachment {
        view: color_view,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
            load: wgpu::LoadOp::Clear(CLEAR_COLOR),
            store: wgpu::StoreOp::Store,
        },
    })];
    let descriptor = wgpu::RenderPassDescriptor {
        label: Some("w3-render scene pass"),
        color_attachments: &color_attachments,
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: depth_view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(1.0),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        ..Default::default()
    };
    let mut pass = encoder.begin_render_pass(&descriptor);
    // LoadOp::Clear 覆盖整张交换链纹理；随后把视口 / 裁剪矩形收窄到内容区，
    // 使 3D 只占据 HUD 扣除后的矩形，其余区域保持暗背景由 HUD 面板覆盖。
    if let Some(rect) = scene_viewport {
        pass.set_viewport(
            rect.x as f32,
            rect.y as f32,
            rect.width as f32,
            rect.height as f32,
            0.0,
            1.0,
        );
        pass.set_scissor_rect(rect.x, rect.y, rect.width, rect.height);
    }
    pass.set_vertex_buffer(0, vertex_buffer.slice(..));
    pass.set_bind_group(0, &resources.bind_group, &[]);
    if regular_count != 0 {
        pass.set_pipeline(&resources.pipeline);
        pass.draw(0..regular_count, 0..1);
    }
    if regular_count < vertex_count {
        pass.set_pipeline(&resources.additive_pipeline);
        pass.draw(regular_count..vertex_count, 0..1);
    }
}

/// GPU 上下文：持有窗口表面、设备、队列、交换链配置与场景管线。
pub struct GpuContext {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    resources: PipelineResources,
    depth_view: wgpu::TextureView,
    /// 3D 内容区矩形；`None` 表示铺满交换链（既有入口默认值）。
    scene_viewport: Option<SceneViewport>,
    pub width: u32,
    pub height: u32,
    pub format: wgpu::TextureFormat,
}

impl GpuContext {
    /// 在本机窗口上初始化 GPU（无贴图，占位纹理）；保持既有入口零改动。
    pub fn new(window: &Arc<Window>, width: u32, height: u32) -> Result<Self, RenderError> {
        Self::new_with_textures(window, width, height, None)
    }

    /// 在本机窗口上初始化 GPU 并上传真实 `texture_2d_array` 贴图数组。
    /// `textures` 为 `None` 时用占位纹理（纯顶点色路径）。
    pub fn new_with_textures(
        window: &Arc<Window>,
        width: u32,
        height: u32,
        textures: Option<&w3_content::TextureArray>,
    ) -> Result<Self, RenderError> {
        let width = width.max(1);
        let height = height.max(1);
        let instance = wgpu::Instance::default();
        let surface = instance
            .create_surface(SharedWindow(Arc::clone(window)))
            .map_err(|e| RenderError::Surface(format!("create_surface: {e:?}")))?;
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .map_err(|e| RenderError::GpuUnavailable(format!("request_adapter: {e:?}")))?;
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("w3-render device"),
            ..Default::default()
        }))
        .map_err(|e| RenderError::GpuUnavailable(format!("request_device: {e:?}")))?;
        let mut config = surface
            .get_default_config(&adapter, width, height)
            .ok_or_else(|| RenderError::Surface("surface incompatible with adapter".into()))?;
        config.usage = wgpu::TextureUsages::RENDER_ATTACHMENT;
        surface.configure(&device, &config);
        let format = config.format;
        let resources = build_pipeline(&device, &queue, format, textures);
        let depth_view = create_depth_view(&device, width, height);
        Ok(Self {
            surface,
            device,
            queue,
            config,
            resources,
            depth_view,
            scene_viewport: None,
            width,
            height,
            format,
        })
    }

    /// 运行时追加真实贴图层后更新 GPU `texture_2d_array`（表现层懒装配接缝）。
    ///
    /// 只重建管线资源（bind group / 纹理)，不改变窗口配置、深度视图、
    /// 顶点布局与着色器；用于运行期实体首次出现时按真实 glTF 烘焙并上传贴图。
    /// 纯表现层数据，MUST NOT 改变模拟推进 / 状态哈希 / 快照。
    pub fn update_scene_textures(&mut self, textures: &w3_content::TextureArray) {
        self.resources = build_pipeline(&self.device, &self.queue, self.format, Some(textures));
    }

    /// 设置 3D 内容区矩形（纯表现层）；`Resize` 后由宿主按新尺寸重设。
    /// 不合法 / 越界矩形显式忽略并保留原值，绝不静默拉伸视口。
    pub fn set_scene_viewport(&mut self, rect: SceneViewport) {
        if rect.width == 0
            || rect.height == 0
            || rect.x.saturating_add(rect.width) > self.width
            || rect.y.saturating_add(rect.height) > self.height
        {
            log::warn!(
                target: "w3_render",
                "scene viewport rejected: reason=out_of_bounds x={} y={} width={} height={} surface_width={} surface_height={}",
                rect.x,
                rect.y,
                rect.width,
                rect.height,
                self.width,
                self.height
            );
            return;
        }
        self.scene_viewport = Some(rect);
    }

    /// 当前 3D 内容区矩形（供验收 / 诊断读取，不推进模拟）。
    pub fn scene_viewport(&self) -> Option<SceneViewport> {
        self.scene_viewport
    }

    /// 交换链尺寸变化：重配 surface 并重建深度纹理。
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 || (width == self.width && height == self.height) {
            return;
        }
        self.width = width;
        self.height = height;
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        self.depth_view = create_depth_view(&self.device, width, height);
        // 窗口缩小后旧内容区可能越界；清除并等宿主按新尺寸重设，不越界绘制。
        if let Some(rect) = self.scene_viewport {
            if rect.x.saturating_add(rect.width) > width
                || rect.y.saturating_add(rect.height) > height
            {
                self.scene_viewport = None;
            }
        }
    }

    /// 渲染一帧到交换链并 present。顶点与 MVP 都是只读表现层数据。
    ///
    /// 这是对 [`GpuContext::render_frame_with_overlay`] 的无 overlay 便捷封装，
    /// 保持既有 `RendererApp` / 呈现验收调用点零改动。
    pub fn render_frame(
        &self,
        vertices: &[SceneVertex],
        view_proj: &glam::Mat4,
    ) -> Result<(), RenderError> {
        self.render_frame_with_overlay(vertices, view_proj, |_, _, _, _, _| {})
    }

    /// 渲染 3D 场景后，把同一交换链纹理的只读 GPU 句柄交给 `overlay` 叠加 2D 表现层。
    ///
    /// `overlay` 只接收 `wgpu` 原生类型（设备 / 队列 / 颜色视图 / 格式 / 命令编码器），
    /// 不引用任何 UI 库：客户端可在同一张纹理上以 `LoadOp::Load` 追加 HUD pass，
    /// 从而复用既有 surface / device / queue / 深度纹理与场景管线（design D4 CARP、
    /// DIP）。该回调在 `record_scene` 之后、`submit` / `present` 之前执行，
    /// 纯表现层，MUST NOT 触碰 `RtsMatch`、状态哈希或快照；回调 MUST NOT
    /// 访问或修改任何非呈现资源或权威模拟状态，只用于在同一交换链纹理上
    /// 追加呈现 pass。
    pub fn render_frame_with_overlay<F>(
        &self,
        vertices: &[SceneVertex],
        view_proj: &glam::Mat4,
        overlay: F,
    ) -> Result<(), RenderError>
    where
        F: FnOnce(
            &wgpu::Device,
            &wgpu::Queue,
            &wgpu::TextureView,
            wgpu::TextureFormat,
            &mut wgpu::CommandEncoder,
        ),
    {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture)
            | wgpu::CurrentSurfaceTexture::Suboptimal(texture) => texture,
            other => return Err(RenderError::Surface(format!("acquire frame: {other:?}"))),
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let (vertex_buffer, regular_count) = upload_scene_vertices(&self.device, vertices);
        self.queue.write_buffer(
            &self.resources.uniform_buffer,
            0,
            bytemuck::cast_slice(&view_proj.to_cols_array()),
        );
        let mut encoder = self.device.create_command_encoder(&Default::default());
        record_scene(
            &mut encoder,
            &view,
            &self.depth_view,
            &self.resources,
            (&vertex_buffer, regular_count),
            vertices.len() as u32,
            self.scene_viewport,
        );
        overlay(&self.device, &self.queue, &view, self.format, &mut encoder);
        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(frame);
        Ok(())
    }

    /// 只渲染 2D overlay（菜单 / 大厅窗口）：跳过场景顶点缓冲 / uniform /
    /// `record_scene`，只在同一交换链纹理上走 overlay 回调。
    ///
    /// 空顶点不能走 [`Self::render_frame_with_overlay`]（`create_buffer_init`
    /// 对空 slice 会 panic）；此入口复用同一 surface / device / queue，且不
    /// 要求调用方依赖 glam 类型。纯表现层，MUST NOT 触碰权威状态。
    pub fn render_overlay_only<F>(&self, overlay: F) -> Result<(), RenderError>
    where
        F: FnOnce(
            &wgpu::Device,
            &wgpu::Queue,
            &wgpu::TextureView,
            wgpu::TextureFormat,
            &mut wgpu::CommandEncoder,
        ),
    {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture)
            | wgpu::CurrentSurfaceTexture::Suboptimal(texture) => texture,
            other => return Err(RenderError::Surface(format!("acquire frame: {other:?}"))),
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        overlay(&self.device, &self.queue, &view, self.format, &mut encoder);
        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(frame);
        Ok(())
    }

    /// GPU readback：离屏渲染同一场景，把颜色纹理拷回 CPU，返回紧凑 RGBA。
    /// 供呈现验收截图使用；行对齐填充与 BGRA 交换都在此处理。
    pub fn capture_rgba(
        &self,
        vertices: &[SceneVertex],
        view_proj: &glam::Mat4,
    ) -> Result<Vec<u8>, RenderError> {
        let width = self.width;
        let height = self.height;
        // copy_texture_to_buffer 要求 bytes_per_row 为 256 的倍数。
        let bytes_per_row = (width * 4).div_ceil(256) * 256;
        let color_texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("w3-render readback color"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let color_view = color_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let depth_view = create_depth_view(&self.device, width, height);
        let (vertex_buffer, regular_count) = upload_scene_vertices(&self.device, vertices);
        self.queue.write_buffer(
            &self.resources.uniform_buffer,
            0,
            bytemuck::cast_slice(&view_proj.to_cols_array()),
        );
        let readback_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("w3-render readback buffer"),
            size: u64::from(bytes_per_row) * u64::from(height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = self.device.create_command_encoder(&Default::default());
        record_scene(
            &mut encoder,
            &color_view,
            &depth_view,
            &self.resources,
            (&vertex_buffer, regular_count),
            vertices.len() as u32,
            None,
        );
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &color_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback_buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(std::iter::once(encoder.finish()));

        let slice = readback_buffer.slice(..);
        let (sender, receiver) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: Some(std::time::Duration::from_secs(10)),
            })
            .map_err(|e| RenderError::Readback(format!("device poll: {e:?}")))?;
        receiver
            .recv()
            .map_err(|e| RenderError::Readback(format!("map callback: {e}")))?
            .map_err(|e| RenderError::Readback(format!("map async: {e:?}")))?;
        let padded = {
            let mapped = slice
                .get_mapped_range()
                .map_err(|e| RenderError::Readback(format!("get_mapped_range: {e:?}")))?;
            mapped.to_vec()
        };
        readback_buffer.unmap();

        let mut rgba = readback::remove_row_padding(&padded, width, height, bytes_per_row)?;
        if matches!(
            self.format,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        ) {
            readback::swap_bgra_to_rgba(&mut rgba);
        }
        Ok(rgba)
    }
}

/// 离屏（headless）渲染一帧并把颜色读回 CPU，返回紧凑 RGBA。
///
/// 不依赖任何窗口 / surface：自建 `Instance` → `adapter` → `device`、
/// 复用同一 `build_pipeline` / `record_scene` / readback 逻辑，用
/// `Rgba8UnormSrgb` 离屏纹理（与真窗口 framebuffer 色彩空间一致）。专供
/// **提交前 GPU 链路自测**——把「真实模型贴图是否真的上屏、是否黑屏 /
/// 纯色块」变成可在 CLI 断言的事实，而不必开窗口人工观察。
/// 无 GPU 适配器时返回 `GpuUnavailable`，由测试跳过（不冒充通过）。
pub fn render_headless_rgba(
    vertices: &[SceneVertex],
    view_proj: &glam::Mat4,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, RenderError> {
    render_headless_rgba_with_textures(vertices, view_proj, width, height, None)
}

/// [`render_headless_rgba`] 的带真实贴图数组变体：上传 `texture_2d_array` 后
/// 渲染，供 GPU 纹理采样 / alpha test 的提交前自测。
pub fn render_headless_rgba_with_textures(
    vertices: &[SceneVertex],
    view_proj: &glam::Mat4,
    width: u32,
    height: u32,
    textures: Option<&w3_content::TextureArray>,
) -> Result<Vec<u8>, RenderError> {
    let width = width.max(1);
    let height = height.max(1);
    // 与真窗口 framebuffer 色彩空间一致：`Bgra8UnormSrgb`（见 winit 日志
    // "linear (sRGBA aware) framebuffer"）。纹理是 `Rgba8UnormSrgb`，采样时
    // 硬件自动 sRGB→linear，shader 在线性空间计算；sRGB framebuffer 在写入时
    // 自动 linear→sRGB 回转，readback 得到的即正确的 sRGB 字节。若用非 sRGB
    // 的 `Rgba8Unorm`，linear 值被当 sRGB 存储，离屏图会整体偏暗、无法反映
    // 真窗口，导致基于错误基线的过度调亮。故此处 MUST 用 sRGB 格式自证。
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    // 空顶点流：无需建 GPU 资源，返回与 `record_scene` 的 Clear 在 sRGB
    // framebuffer 下 readback 一致的背景（CLEAR_COLOR_SRGB），也让 wgpu 的空
    // buffer slice 无从触发。CPU 早退与 GPU 空流 MUST 用同一常量。
    if vertices.is_empty() {
        let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
        for _ in 0..(width as usize * height as usize) {
            rgba.extend_from_slice(&CLEAR_COLOR_SRGB);
        }
        return Ok(rgba);
    }
    let instance = wgpu::Instance::default();
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        compatible_surface: None,
        ..Default::default()
    }))
    .map_err(|e| RenderError::GpuUnavailable(format!("headless request_adapter: {e:?}")))?;
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("w3-render headless device"),
        ..Default::default()
    }))
    .map_err(|e| RenderError::GpuUnavailable(format!("headless request_device: {e:?}")))?;

    let resources = build_pipeline(&device, &queue, format, textures);
    let depth_view = create_depth_view(&device, width, height);
    let color_texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("w3-render headless color"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let color_view = color_texture.create_view(&wgpu::TextureViewDescriptor::default());
    let (vertex_buffer, regular_count) = upload_scene_vertices(&device, vertices);
    queue.write_buffer(
        &resources.uniform_buffer,
        0,
        bytemuck::cast_slice(&view_proj.to_cols_array()),
    );

    let bytes_per_row = (width * 4).div_ceil(256) * 256;
    let readback_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("w3-render headless readback"),
        size: u64::from(bytes_per_row) * u64::from(height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&Default::default());
    record_scene(
        &mut encoder,
        &color_view,
        &depth_view,
        &resources,
        (&vertex_buffer, regular_count),
        vertices.len() as u32,
        None,
    );
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &color_texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback_buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(std::iter::once(encoder.finish()));

    let slice = readback_buffer.slice(..);
    let (sender, receiver) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = sender.send(result);
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: Some(std::time::Duration::from_secs(30)),
        })
        .map_err(|e| RenderError::Readback(format!("headless device poll: {e:?}")))?;
    receiver
        .recv()
        .map_err(|e| RenderError::Readback(format!("headless map callback: {e}")))?
        .map_err(|e| RenderError::Readback(format!("headless map async: {e:?}")))?;
    let padded = {
        let mapped = slice
            .get_mapped_range()
            .map_err(|e| RenderError::Readback(format!("headless get_mapped_range: {e:?}")))?;
        mapped.to_vec()
    };
    readback_buffer.unmap();
    readback::remove_row_padding(&padded, width, height, bytes_per_row)
}

/// winit 应用：把 `FrameProducer` 的只读帧喂给 `Scene`，再交给 `GpuContext`。
pub struct RendererApp<P: FrameProducer> {
    producer: P,
    scene: Scene,
    terrain: TerrainMesh,
    library: ModelLibrary,
    window: Option<Arc<Window>>,
    gpu: Option<GpuContext>,
    max_frames: u32,
    frames: u32,
}

impl<P: FrameProducer> RendererApp<P> {
    /// `max_frames` 限制渲染帧数，便于无人值守的验收运行。
    pub fn new(producer: P, terrain: TerrainMesh, library: ModelLibrary, max_frames: u32) -> Self {
        Self {
            producer,
            scene: Scene::default(),
            terrain,
            library,
            window: None,
            gpu: None,
            max_frames,
            frames: 0,
        }
    }

    /// 运行事件循环直到 `max_frames` 帧或窗口关闭。
    pub fn run(mut self) -> Result<(), RenderError> {
        let event_loop = EventLoop::builder()
            .build()
            .map_err(|e| RenderError::Surface(format!("event loop: {e:?}")))?;
        event_loop
            .run_app(&mut self)
            .map_err(|e| RenderError::Surface(format!("run_app: {e:?}")))
    }

    fn render_one(&mut self) -> Result<(), RenderError> {
        // alpha 只来自接缝提供的累加器余数，仅存在于表现层。
        let alpha = self.producer.interpolation_alpha();
        let (view, events) = self.producer.next_frame();
        self.scene.consume(
            FrameInput {
                view: &view,
                events: &events,
            },
            &self.library,
        );
        self.scene.interpolate_all(alpha);
        let vertices = self.scene.build_vertices(&self.terrain);
        let gpu = self
            .gpu
            .as_ref()
            .ok_or_else(|| RenderError::GpuUnavailable("gpu context not ready".into()))?;
        let aspect = gpu.width as f32 / gpu.height as f32;
        let view_proj = Camera::new(aspect).matrix(&self.terrain);
        gpu.render_frame(&vertices, &view_proj)?;
        self.frames += 1;
        Ok(())
    }
}

impl<P: FrameProducer> ApplicationHandler<()> for RendererApp<P> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        let attributes = Window::default_attributes().with_title("w3-render");
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                log::error!(target: "w3_render", "window creation failed: error={}", error);
                event_loop.exit();
                return;
            }
        };
        let size = window.inner_size();
        match GpuContext::new(&window, size.width, size.height) {
            Ok(gpu) => {
                self.gpu = Some(gpu);
                self.window = Some(window);
            }
            Err(error) => {
                log::error!(target: "w3_render", "gpu init failed: error={}", error);
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.render_one() {
                    log::error!(target: "w3_render", "frame failed: frame={} error={}", self.frames, error);
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.frames >= self.max_frames {
            event_loop.exit();
            return;
        }
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_matrix_is_finite() {
        let hf: w3_content::TerrainHeightfield = serde_yml::from_str(
            r#"{"tilepointWidth":2,"tilepointHeight":2,"mapWidth":1,"mapHeight":1,
                "heights":[0,0,0,0]}"#,
        )
        .unwrap();
        let terrain = TerrainMesh::from_heightfield(&hf).unwrap();
        let matrix = Camera::new(1.5).matrix(&terrain);
        assert!(matrix.to_cols_array().iter().all(|v| v.is_finite()));
        // 重标后基线：俯角 / FOV 由具名常量给出，与 zoom 无关。
        assert!((camera_opening_pitch_degrees() - CAMERA_OPENING_PITCH_DEGREES).abs() < 1.0e-3);
        assert!((camera_opening_fov_degrees() - CAMERA_VERTICAL_FOV_DEGREES).abs() < 1.0e-3);
        // 相机位姿是表现层专属：平移 / 缩放 / 旋转只改变 MVP，仍保持有限。
        let moved = Camera::new(1.5)
            .with_pan([16.0, -8.0])
            .with_zoom(1.75)
            .with_yaw(0.6)
            .matrix(&terrain);
        assert!(moved.to_cols_array().iter().all(|v| v.is_finite()));
        assert_ne!(moved, matrix);
        // zoom 1.5 / 1.75 只改距离，不改俯角：从 view 矩阵逆出眼位复算夹角。
        let pitch_of = |zoom: f32| {
            let m = Camera::new(1.5).with_zoom(zoom).matrix(&terrain);
            let eye = m.inverse() * glam::Vec4::new(0.0, 0.0, 0.0, 1.0);
            let cx = terrain.origin[0] + terrain.columns as f32 * terrain.cell_size * 0.5;
            let cy = terrain.origin[1] + terrain.rows as f32 * terrain.cell_size * 0.5;
            eye.z.atan2((eye.x - cx).hypot(eye.y - cy)).to_degrees()
        };
        for zoom in [1.5, 1.75] {
            assert!(
                (pitch_of(zoom) - CAMERA_OPENING_PITCH_DEGREES).abs() < 1.0e-3,
                "zoom changed the pitch: zoom={zoom} pitch={}",
                pitch_of(zoom)
            );
        }
        assert_ne!(
            Camera::new(1.5).with_zoom(1.5).matrix(&terrain),
            Camera::new(1.5).with_zoom(1.75).matrix(&terrain)
        );
    }

    /// 眼距不是内容区 `aspect` 的补偿量：比例差由视口口径（aspect）线性
    /// 吸收，`camera_visible_width` 与 `Camera::matrix` 的具名常量同源。
    /// 改坏验红：把「等价补偿眼距」注入同一生产公式即失败。
    #[test]
    fn eye_span_never_compensates_content_aspect() {
        let terrain = {
            let hf: w3_content::TerrainHeightfield = serde_yml::from_str(
                r#"{"tilepointWidth":2,"tilepointHeight":2,"mapWidth":1,"mapHeight":1,
                    "heights":[0,0,0,0]}"#,
            )
            .unwrap();
            TerrainMesh::from_heightfield(&hf).unwrap()
        };
        let extent = 258.0;
        let zoom = 14.0;
        // 判据：同一 aspect 下显式眼距口径与正式具名常量口径逐位一致。
        let no_compensation = |eye_span_ratio: f32, aspect: f32| {
            let explicit = camera_visible_width(
                CAMERA_VERTICAL_FOV_DEGREES,
                eye_span_ratio,
                extent,
                zoom,
                aspect,
            );
            let formal = camera_opening_visible_width(extent, zoom, aspect);
            (explicit - formal).abs() < 1.0e-3
        };
        let aspects = [16.0 / 9.0, 4.0 / 3.0, 1920.0 / (1080.0 * 0.71)];
        for aspect in aspects {
            assert!(no_compensation(CAMERA_EYE_SPAN_RATIO, aspect));
            // 眼距派生量与 aspect 无关（绝不随内容区比例变化）。
            let expected_scale = CAMERA_EYE_SPAN_RATIO
                / CAMERA_HORIZONTAL[0]
                    .hypot(CAMERA_HORIZONTAL[1])
                    .hypot(camera_preset_height_factor(CAMERA_OPENING_PRESET));
            assert!(
                (camera_preset_distance_scale(CAMERA_OPENING_PRESET) - expected_scale).abs()
                    < 1.0e-6
            );
            // 可视宽度只由 aspect 线性吸收，眼距 / 模型 / 纹理尺度不变。
            let unit = camera_visible_width(
                CAMERA_VERTICAL_FOV_DEGREES,
                CAMERA_EYE_SPAN_RATIO,
                extent,
                zoom,
                1.0,
            );
            assert!(
                (camera_opening_visible_width(extent, zoom, aspect) - unit * aspect).abs() < 1.0e-3
            );
            let camera = Camera::new(aspect);
            assert!(
                camera
                    .matrix(&terrain)
                    .to_cols_array()
                    .iter()
                    .all(|v| v.is_finite())
            );
        }
        // 缺陷态：用眼距等价补偿掩盖 4:3 与 16:9 的比例差。
        let compensated = CAMERA_EYE_SPAN_RATIO * (4.0 / 3.0) / (16.0 / 9.0);
        assert!((compensated - CAMERA_EYE_SPAN_RATIO).abs() > 1.0e-3);
        assert!(!no_compensation(compensated, 16.0 / 9.0));
        assert!(no_compensation(CAMERA_EYE_SPAN_RATIO, 16.0 / 9.0));
    }
}
