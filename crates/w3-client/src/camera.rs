//! 相机输入映射（表现层，tasks 7.1–7.4、design D5）。
//!
//! 相机几何（MVP 矩阵）留在 `w3-render::Camera`；本模块只把 winit 键鼠 /
//! 滚轮事件归一化为平移 / 缩放 / 旋转的**表现层状态**，再构造 `Camera`。
//! 这些 `f32` 位姿 MUST NOT 反写 `RtsMatch`、进入状态哈希或快照；
//! `WindowEvent::Resized` 只更新宽高比与交换链，MUST NOT 触发 `step()`。

use w3_render::{Camera, TerrainMesh};

use crate::viewport::ContentViewport;

/// 平移步长（世界单位 / 按键事件）。
pub const PAN_STEP: f32 = 32.0;
/// 缩放步长（每次滚轮事件）。
pub const ZOOM_STEP: f32 = 0.1;
/// 旋转步长（弧度 / 按键事件）。
pub const YAW_STEP: f32 = 0.05;
/// 缩放上下限，防止矩阵退化。
///
/// `Camera::matrix` 里 `distance = extent * distance_scale(preset) / zoom`
/// （`extent≈258`，`distance_scale` 由俯角 / 恒定眼距反解）。俯角固定 56°、
/// `preset` 固定 0，拉近时眼位沿同一视线向目标点收拢、高度线性下降：
/// zoom 过大会钻进起点外围的静态树冠，触发近裁剪面穿模、整屏被
/// alpha-test 三角形糊住。上限 20 只给滚轮主动拉近看单位细节与离线
/// 取景留出余量，不承诺该范围全程无穿模（滚轮拉近到 18 以上仍可能
/// 穿模，作为已知限制如实登记）；下限 0.25 保持可拉远看全图。开局
/// 取值另由 `OPENING_ZOOM` 单独约束。纯表现层 clamp 上下限，数值
/// `[待核]`、不来自相机数据表、不入库，不进权威状态 / 哈希 / 快照。
pub const MIN_ZOOM: f32 = 0.25;
pub const MAX_ZOOM: f32 = 20.0;
/// 以当前 Echo Isles 的开局主城和五个农民为取景对象，不以起始点标记为画面中心。
/// 俯角与 FOV 保持不变；同时给宽窄视区保留模型边距。
pub const OPENING_ZOOM: f32 = 14.0;
/// 一次性开局镜头焦点，由本地席 `sloc` 的冻结投影单源派生（D1 / ADR 0004）。
///
/// 与 `SeatPlan::camera_pan(seat)`、地形 `origin+(ix,iy)*cell`、小地图归一化轴
/// 共用 WC3 X/Y 口径；基准是 `sloc` 落点，再加由同一冻结 `WORKER_OFFSETS` 簇
/// 中心派生的**取景 pad**（只作用于表现层取景，MUST NOT 反写权威坐标）。
/// 旧的「向开局实体群偏移」`[-67, 47]` 是硬编码的第二套落点口径，MUST NOT
/// 再作为镜头焦点来源。`OPENING_ZOOM` 只是取景缩放，仍为表现层参数，
/// MUST NOT 进权威状态 / 哈希 / 快照；开局取景距离 / 近远裁剪面口径仍
/// `[待核]`、不冻结新常量。
pub const OPENING_PAN: [f32; 2] = crate::melee::start_locations::opening_pan();

/// 地形中心的世界坐标（与 `Camera::eye_and_target` 同一公式）。
///
/// `eye_and_target` 把 `pan` 定义为相对地形中心的平移：
/// `cx = origin[0] + columns * cell_size * 0.5 + pan[0]`，
/// `cz = origin[1] + rows * cell_size * 0.5 + pan[1]`。此函数只复算
/// 前两项，供焦点换算与判据共用同一组参数，MUST NOT 另立第二套中心口径。
/// 纯表现层 `f32` 派生，不进权威状态 / FNV-1a 状态哈希 / 快照。
pub fn terrain_center(terrain: &TerrainMesh) -> [f32; 2] {
    [
        terrain.origin[0] + terrain.columns as f32 * terrain.cell_size * 0.5,
        terrain.origin[1] + terrain.rows as f32 * terrain.cell_size * 0.5,
    ]
}

/// 开局绝对世界焦点换算成 `Camera` 相对地形中心平移的**唯一接缝**。
///
/// `OPENING_PAN` / `SeatPlan::camera_pan(seat)` 给的是本席 `sloc` 落点
/// 加取景 pad 的绝对焦点；`Camera::eye_and_target` 的 `pan` 是相对地形
/// 中心的平移，故真窗口、单机 / 离屏夹具与每帧入口 MUST 都经本函数
/// 换算后再交给 `set_initial_view`，MUST NOT 由各夹具各自补偿一次中心，
/// 也 MUST NOT 以眼距 / FOV / 模型显示尺度 / 纹理平铺尺度掩盖焦点偏差。
/// 换算全是 `f32` 表现层只读派生，零新增权威状态、不进状态哈希与快照
/// （ADR 0002 §5 / ADR 0005）；`sloc` 单源派生与相机相对语义均不变。
pub fn opening_focus_pan(focus: [f32; 2], terrain: &TerrainMesh) -> [f32; 2] {
    let center = terrain_center(terrain);
    [focus[0] - center[0], focus[1] - center[1]]
}

/// 开局眼位相对焦点的水平方位（弧度，从世界 +X 轴起算，Z 为正方向）。
///
/// 真窗口与单机 / 离屏夹具共用 `CameraState::default()` 的 0 偏航（也对应
/// 经典 `Rotation=90 → horizontalAngle=0`），不再有夹具专用的 -52° 开局
/// yaw；`with_local_seat` / `apply_local_seat` / `sync_local_seat` 的
/// `Some(pan)` / `None` 两路分支与每帧入口因此落在同一套 yaw 口径上。
/// 静态 billboard 由 0 偏航与 `CAMERA_HORIZONTAL` 复算，不与夹具口径混用
/// （2026-12-12 真窗口截图发现两路差 52° 会让树干斜插）。
/// `CAMERA_HORIZONTAL` 校正到经典方位 -90° 后本函数即 `-π/2`（眼位沿
/// -Z），billboard 后仰轴随同源常量一起变化、模长与俯角不变。纯 `f32`
/// 只读派生，MUST NOT 进权威状态 / 哈希 / 快照（ADR 0002）。
pub fn opening_camera_azimuth() -> f32 {
    let [hx, hz] = w3_render::CAMERA_HORIZONTAL;
    hz.atan2(hx)
}

/// 归一化的相机输入动作；宿主把 winit 事件映射为此枚举。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CameraAction {
    /// 按 XZ 世界单位平移。
    Pan([f32; 2]),
    /// 缩放增量（正为拉近）。
    Zoom(f32),
    /// 绕 Y 轴旋转增量（弧度）。
    Rotate(f32),
    /// 视口尺寸变化：只更新宽高比，不推进逻辑帧。
    Resize(u32, u32),
}

/// 表现层相机状态；纯 `f32`，不进哈希 / 快照。
#[derive(Clone, Copy, Debug)]
pub struct CameraState {
    aspect: f32,
    pan: [f32; 2],
    zoom: f32,
    yaw: f32,
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            aspect: 1.0,
            pan: [0.0; 2],
            zoom: 1.0,
            yaw: 0.0,
        }
    }
}

impl CameraState {
    /// 以初始宽高比创建默认相机状态。
    pub fn new(aspect: f32) -> Self {
        Self {
            aspect,
            ..Self::default()
        }
    }

    /// 显式设置初始缩放与平移（纯表现层，用于可玩入口一开局呈现局部战场
    /// 视角）。直接赋值而非经增量 `Zoom(delta)`，不隐含依赖 `default().zoom`。
    /// `zoom` 经 MIN/MAX clamp；`pan` 取有限值，非有限则忽略该轴。
    /// `pan` 是相对地形中心的平移（见 [`opening_focus_pan`]），不是绝对
    /// 世界焦点；调用方 MUST 经唯一换算接缝传入。
    pub fn set_initial_view(&mut self, zoom: f32, pan: [f32; 2]) {
        if zoom.is_finite() {
            self.zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        }
        if pan[0].is_finite() {
            self.pan[0] = pan[0];
        }
        if pan[1].is_finite() {
            self.pan[1] = pan[1];
        }
    }

    /// 设定可玩入口共享的开局取景（真窗口与单机 / 离屏夹具同一口径）。
    ///
    /// 只覆盖缩放与焦点，`yaw` 保持 `CameraState::default()` 的单套口径；
    /// 夹具专用的 -52° MUST NOT 经此入口或 `apply_local_seat` 的两路分支
    /// 进入真窗口呈现路径。绝对焦点经 [`opening_focus_pan`] 单点换算成
    /// 相对平移，与生产接线共用同一组地形参数，夹具不再各自补地形中心。
    pub fn set_opening_view(&mut self, terrain: &TerrainMesh) {
        self.set_initial_view(OPENING_ZOOM, opening_focus_pan(OPENING_PAN, terrain));
    }

    /// 由内容区单一参数组更新宽高比（视口 / 投影 / 裁剪同源）。
    ///
    /// 只改 `aspect`，不涉及交换链尺寸以外的任何模拟状态，MUST NOT 触发
    /// `step()`；`Resize` 动作保留给既有输入映射，其宽高亦来自同一组参数。
    pub fn apply_content_viewport(&mut self, viewport: &ContentViewport) {
        if viewport.aspect().is_finite() && viewport.aspect() > 0.0 {
            self.aspect = viewport.aspect();
        }
    }

    /// 应用一个归一化相机输入动作；`Resize` 只改宽高比。
    pub fn apply(&mut self, action: CameraAction) {
        match action {
            CameraAction::Pan(delta) => {
                if delta.iter().all(|v| v.is_finite()) {
                    self.pan[0] += delta[0];
                    self.pan[1] += delta[1];
                }
            }
            CameraAction::Zoom(delta) => {
                if delta.is_finite() {
                    self.zoom = (self.zoom + delta).clamp(MIN_ZOOM, MAX_ZOOM);
                }
            }
            CameraAction::Rotate(delta) => {
                if delta.is_finite() {
                    self.yaw += delta;
                }
            }
            CameraAction::Resize(width, height) => {
                if height > 0 {
                    self.aspect = width as f32 / height as f32;
                }
            }
        }
    }

    /// 供输入拾取使用的表现层平移 / 缩放（映射到 `ScreenMapper`）。
    pub fn pan(&self) -> [f32; 2] {
        self.pan
    }

    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    /// 构造 `w3-render::Camera` 交给既有呈现管线生成 MVP。
    pub fn camera(&self) -> Camera {
        Camera::new(self.aspect)
            .with_pan(self.pan)
            .with_zoom(self.zoom)
            .with_yaw(self.yaw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opening_zoom_is_within_bounds_not_clamped() {
        // 默认开局取景常量生效（不改哈希/快照，纯表现层）。
        let mut state = CameraState::default();
        state.set_initial_view(OPENING_ZOOM, OPENING_PAN);
        assert_eq!(state.zoom(), OPENING_ZOOM, "reason=opening_zoom_must_apply");
        assert_eq!(state.pan(), OPENING_PAN);
        assert!(OPENING_ZOOM > MIN_ZOOM && OPENING_ZOOM < MAX_ZOOM);
        // 初始视角仍生成有限 MVP，且与默认相机不同（builder 生效）。
        let terrain = w3_render::TerrainMesh {
            vertices: vec![w3_render::TerrainVertex::default(); 4],
            indices: vec![0, 2, 1, 1, 2, 3],
            columns: 2,
            rows: 2,
            cell_size: 128.0,
            origin: [0.0, 0.0],
            cliff_layers: 0,
            water_level: 0.0,
        };
        let focused = state.camera().matrix(&terrain);
        let default = CameraState::new(2.5).camera().matrix(&terrain);
        assert!(focused.to_cols_array().iter().all(|v| v.is_finite()));
        assert_ne!(focused.to_cols_array(), default.to_cols_array());

        // 判别力：`zoom=12` 在旧的 MAX_ZOOM=8 下会被 clamp 到 8，放宽到 20
        // 后必须原样生效。此断言守护「上限确已放宽、滚轮可进一步拉近」，
        // 若有人把 MAX_ZOOM 退回 8 此处失败（而非与常量自比较恒真）。
        state.set_initial_view(12.0, [0.0, 0.0]);
        assert_eq!(
            state.zoom(),
            12.0,
            "reason=upper_bound_must_stay_relaxed zoom=12.0 max_zoom={MAX_ZOOM}"
        );

        // 越界仍被 clamp（上限提高不破坏既有保护）。
        state.set_initial_view(1000.0, [0.0, 0.0]);
        assert_eq!(state.zoom(), MAX_ZOOM);
        state.set_initial_view(-5.0, [0.0, 0.0]);
        assert_eq!(state.zoom(), MIN_ZOOM);
    }

    /// billboard 用的方位与**真窗口**开局相机（单套 yaw=0）的眼位水平分量
    /// 同源，不与夹具口径混用（形态①改坏验红：方位按旧夹具偏航复算即失败）。
    /// 经典水平角 0 对应眼位 -Y（Z-up）→ 世界 -Z，
    /// 故 `CAMERA_HORIZONTAL` 校正为经典 -90°：退回旧 `[0.7, 0.9]`
    /// 方位这条真实判据路径必红。
    #[test]
    fn opening_camera_azimuth_matches_true_window_eye_direction() {
        let azimuth = opening_camera_azimuth();
        // 元断言：方位有限且非零，防「0 与 0」自比较恒真。
        assert!(azimuth.is_finite() && azimuth.abs() > 0.1);
        assert!(
            (azimuth.to_degrees() + 90.0).abs() < 1.0e-3,
            "reason=classic_azimuth_is_minus_90 degrees={}",
            azimuth.to_degrees()
        );
        let terrain = w3_render::TerrainMesh {
            vertices: vec![w3_render::TerrainVertex::default(); 4],
            indices: vec![0, 2, 1, 1, 2, 3],
            columns: 2,
            rows: 2,
            cell_size: 128.0,
            origin: [0.0, 0.0],
            cliff_layers: 0,
            water_level: 0.0,
        };
        // 真窗口口径：只覆盖 pan / zoom，yaw 保持默认 0。
        let mut state = CameraState::new(2.5);
        state.set_opening_view(&terrain);
        assert_eq!(state.camera().yaw, 0.0, "reason=true_window_yaw_is_zero");
        let (eye, target) = state.camera().eye_and_target(&terrain);
        let dx = eye[0] - target[0];
        let dz = eye[2] - target[2];
        assert!(
            (dz.atan2(dx) - azimuth).abs() < 1.0e-5,
            "reason=azimuth_must_match_camera_eye azimuth={azimuth} eye_dx={dx} eye_dz={dz}"
        );
        assert!(
            dx.abs() < 1.0e-4 && dz < 0.0,
            "reason=true_window_eye_is_minus_z eye_dx={dx} eye_dz={dz}"
        );
    }
}
