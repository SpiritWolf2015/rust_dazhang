//! 相机输入映射（表现层，tasks 7.1–7.4、design D5）。
//!
//! 相机几何（MVP 矩阵）留在 `w3-render::Camera`；本模块只把 winit 键鼠 /
//! 滚轮事件归一化为平移 / 缩放 / 旋转的**表现层状态**，再构造 `Camera`。
//! 这些 `f32` 位姿 MUST NOT 反写 `RtsMatch`、进入状态哈希或快照；
//! `WindowEvent::Resized` 只更新宽高比与交换链，MUST NOT 触发 `step()`。

use w3_render::Camera;

/// 平移步长（世界单位 / 按键事件）。
pub const PAN_STEP: f32 = 32.0;
/// 缩放步长（每次滚轮事件）。
pub const ZOOM_STEP: f32 = 0.1;
/// 旋转步长（弧度 / 按键事件）。
pub const YAW_STEP: f32 = 0.05;
/// 缩放上下限，防止矩阵退化。
///
/// `Camera::matrix` 里 `distance = extent * distance_scale(preset) / zoom`
/// （`extent≈258`，`distance_scale` 由俯角 / 恒定眼距反解）。默认开局取
/// `OPENING_ZOOM`：HUD 扣除后的内容区（宽高比约 2.5）可视世界宽度约
/// 50 单位量级（≈26 tile），使己方主城 + 农民簇 + 周边树带成为画面主体
/// （见 `examples/melee.rs`）。上限 20 给滚轮拉近看单位细节与离线取景
/// 留出余量，开局 18 仍在范围内且留有滚轮余量；下限 0.25 保持可拉远
/// 看全图。纯表现层 clamp 上下限，不进权威状态 / 哈希 / 快照。
pub const MIN_ZOOM: f32 = 0.25;
pub const MAX_ZOOM: f32 = 20.0;
/// 开局缩放：对准己方起始点投影后的局部战场视角。
///
/// 由 `w3_render::camera_opening_visible_width(258.0, zoom, 2.5)` 实算，
/// `zoom=18` 时内容区可视宽度约 53 世界单位（≈26 tile，`cell_size=2`），
/// 落在经典一屏 20–26 tile 的量级；旧的 `zoom=9` 约 106 单位（≈53 tile）
/// 会把物体压得过小。数值是本机组图判据、`[待核]`、不来自相机数据表、
/// 不入库，纯表现层取值、不进权威状态 / 哈希 / 快照。
pub const OPENING_ZOOM: f32 = 18.0;
/// 开局平移：对准 `sloc` owner=0 导出坐标 `(-5184, 2944)` 经
/// `COORDINATE_DIVISOR=64` 投影后的静态世界坐标 `(-81, 46)`。
///
/// `Camera::matrix` 的目标点为 `origin + extent*0.5 + pan`，本图
/// `origin=(-128,-96)`、`extent=258` 使 `pan` 近似等于世界坐标本身。
/// 起点半径 8 世界单位内无树、25 世界单位内有树带，故镜头 MUST 对准
/// 起点本身，才能形成己方主城 + 农民簇居中、外围树带环绕的经典开局
/// 构图；旧的 `[-76, 38]` 偏离约 9.43 单位，落在森林带。数值是本机
/// 组图判据、`[待核]`、不来自相机数据表、不入库，纯表现层取值。
pub const OPENING_PAN: [f32; 2] = [-81.0, 46.0];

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
    use std::ops::RangeInclusive;

    /// 修复前的旧开局取景反例；仅供反向验证，不参与任何呈现路径。
    const LEGACY_OPENING_ZOOM: f32 = 9.0;
    const LEGACY_OPENING_PAN: [f32; 2] = [-76.0, 38.0];
    /// `sloc` owner=0 导出坐标经装配层整数投影后的静态世界坐标。
    const SLOC_PROJECTED: [f32; 2] = [-81.0, 46.0];
    /// 经典开局一屏可视宽度判据（世界单位，约 20–35 tile）。
    const CLASSIC_WIDTH_RANGE: RangeInclusive<f32> = 40.0..=70.0;
    /// 旧 pan 偏离起点的最小阈值（世界单位）。
    const PAN_DEVIATION_THRESHOLD: f32 = 4.0;
    /// 新 pan 与起点投影允许的最大误差（世界单位）。
    const PAN_ALIGN_EPSILON: f32 = 1.0e-3;
    /// 反例与修复态必须存在差异，避免判据退化为与常量自比较。
    const COUNTEREXAMPLE_MARGIN: f32 = 1.0;

    /// 两个 XZ 平移之间的欧氏距离，仅用于表现层判据。
    fn pan_distance(left: [f32; 2], right: [f32; 2]) -> f32 {
        (left[0] - right[0]).hypot(left[1] - right[1])
    }

    /// 形态①反向验证：显式构造旧取景反例并加元断言防退化。
    ///
    /// CPU 回归零资产可用：反例常量与投影坐标写在测试内，不读本机
    /// `local_data`，也不改 `w3-core` 权威状态 / 哈希 / 快照。
    #[test]
    fn opening_framing_rejects_legacy_view() {
        let legacy_width = w3_render::camera_opening_visible_width(258.0, LEGACY_OPENING_ZOOM, 2.5);
        let opening_width = w3_render::camera_opening_visible_width(258.0, OPENING_ZOOM, 2.5);
        assert!(
            legacy_width > *CLASSIC_WIDTH_RANGE.end(),
            "reason=legacy_zoom_must_fail legacy_width={legacy_width} upper={}",
            CLASSIC_WIDTH_RANGE.end()
        );
        assert!(
            CLASSIC_WIDTH_RANGE.contains(&opening_width),
            "reason=opening_zoom_must_pass opening_width={opening_width}"
        );
        // 元断言：新旧视野必须不同，否则反例无判别力。
        assert!(
            (legacy_width - opening_width).abs() > COUNTEREXAMPLE_MARGIN,
            "reason=zoom_counterexample_must_differ legacy_width={legacy_width} opening_width={opening_width}"
        );

        let legacy_offset = pan_distance(LEGACY_OPENING_PAN, SLOC_PROJECTED);
        let opening_offset = pan_distance(OPENING_PAN, SLOC_PROJECTED);
        assert!(
            legacy_offset > PAN_DEVIATION_THRESHOLD,
            "reason=legacy_pan_must_fail legacy_offset={legacy_offset} threshold={PAN_DEVIATION_THRESHOLD}"
        );
        assert!(
            opening_offset < PAN_ALIGN_EPSILON,
            "reason=opening_pan_must_align opening_offset={opening_offset} epsilon={PAN_ALIGN_EPSILON}"
        );
        // 元断言：新旧 pan 偏移必须有上述量级的差别。
        assert!(
            legacy_offset - opening_offset > PAN_DEVIATION_THRESHOLD,
            "reason=pan_counterexample_must_differ legacy_offset={legacy_offset} opening_offset={opening_offset}"
        );
        assert!(
            OPENING_ZOOM > MIN_ZOOM && OPENING_ZOOM < MAX_ZOOM,
            "reason=opening_zoom_within_bounds zoom={OPENING_ZOOM} min={MIN_ZOOM} max={MAX_ZOOM}"
        );
    }

    #[test]
    fn opening_zoom_is_within_bounds_not_clamped() {
        // 默认开局取景常量生效（不改哈希/快照，纯表现层）。
        let mut state = CameraState::default();
        state.set_initial_view(OPENING_ZOOM, OPENING_PAN);
        assert_eq!(state.zoom(), OPENING_ZOOM, "reason=opening_zoom_must_apply");
        assert_eq!(state.pan(), OPENING_PAN);
        assert!(OPENING_ZOOM > MIN_ZOOM && OPENING_ZOOM < MAX_ZOOM);
        let width = w3_render::camera_opening_visible_width(258.0, OPENING_ZOOM, 2.5);
        assert!(
            CLASSIC_WIDTH_RANGE.contains(&width),
            "reason=opening_width_out_of_classic_range width={width}"
        );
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
}
