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
/// 开局缩放：对准己方起始点投影后的局部战场视角，且眼位高于静态树冠。
///
/// 由 `w3_render::camera_opening_visible_width(258.0, zoom, 2.5)` 实算，
/// `zoom=15` 时内容区可视宽度约 63.5 世界单位（≈32 tile，`cell_size=2`），
/// 真窗口宽高比约 2.44 时约 62 单位（≈31 tile），仍在经典一屏量级；
/// 旧的 `zoom=9` 约 106 单位（≈53 tile）会把物体压得过小。拉近时眼位
/// 沿 56° 视线下降，zoom 过大会钻进静态树冠导致近裁剪面穿模；15.0 是
/// 本机离屏扫描得出的最大安全收窄值，眼位约 22.6 世界单位、到最近静态
/// 几何约 3.18 单位 > near plane 1.0（树冠上界约 20，`zoom=18` 眼位约
/// 18.83 落在树冠内部）。经典的 20–26 tile（`CLASSIC_TARGET_TILE_RANGE`）
/// 需 `zoom≥18.3`，与「眼位 > 树冠上界 + near plane + 余量」（解出
/// `zoom≤15.4`）冲突；本轮逐档离屏 A-B 又确认镜头遮挡剔除只清掉焦点
/// 前方树冠、不能抬升眼位，故保持 15.0、不放宽既有判据。地表纹理
/// 细密化另由 `w3-render` 的平铺周期承担，不靠拉近相机。数值是本机
/// 组图判据、`[待核]`、不来自相机数据表、不入库，纯表现层取值、
/// 不进权威状态 / 哈希 / 快照；反向验证判据见
/// `opening_eye_clears_static_tree_canopy` 与
/// `opening_framing_respects_eye_near_plane_and_map_bounds`。
pub const OPENING_ZOOM: f32 = 15.0;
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
    /// 修复前的穿模开局缩放反例（眼位落在静态树冠内部）。
    const CLIPPING_OPENING_ZOOM: f32 = 18.0;
    /// 静态树冠顶部世界高度上界（本机离屏诊断，`[待核]`，零资产）。
    ///
    /// EI 地图起点外围密集 LTlt 树经 `MODEL_DISPLAY_SCALE` / `MODEL_WORLD_SCALE`
    /// 装配后树冠顶部约 y=19~20，取 20.0 作保守上界。纯表现层诊断值，
    /// 不读 `local_data`、不入库、不进权威状态 / 哈希 / 快照。
    const CANOPY_TOP_WORLD_Y: f32 = 20.0;
    /// 离屏扫描的「眼位到最近静态模型顶点距离」A/B 证据（`[待核]`）。
    const CLIPPING_NEAREST_STATIC_GEOMETRY: f32 = 0.637;
    const OPENING_NEAREST_STATIC_GEOMETRY: f32 = 3.178;
    /// 开局地形范围（`Camera::matrix` 的 `extent`，本图量级，世界单位）。
    const OPENING_TERRAIN_EXTENT: f32 = 258.0;
    /// 越过树冠后额外保留的眼位余量（世界单位）。
    const EYE_CLEARANCE_MARGIN: f32 = 1.0;
    /// 经典开局一屏的目标 tile 区间（本轮组图讨论的 20–26 tile）。
    const CLASSIC_TARGET_TILE_RANGE: RangeInclusive<f32> = 20.0..=26.0;
    /// 本图地形边界（EI 导出 `centerOffset` 经 64 缩放后的表现层坐标）。
    const MAP_ORIGIN: [f32; 2] = [-128.0, -96.0];
    const MAP_COLUMNS: u32 = 129;
    const MAP_ROWS: u32 = 97;
    const MAP_CELL_SIZE: f32 = 2.0;
    /// 离屏探针内容区（与 `render_probe` / 真窗口内容区同口径，物理像素）。
    const PROBE_WIDTH_PX: f32 = 1280.0;
    const PROBE_HEIGHT_PX: f32 = 511.0;
    /// 视锥四角允许越过地形边界的最大量（世界单位）；仅容许边缘细缝，
    /// 不容许露出大片暗背景。本机组图判据、`[待核]`。
    const MAP_EDGE_OVERSHOOT_LIMIT: f32 = 4.0;
    /// 眼位到视锥地面交点的最小距离下限（世界单位），须大于 near plane。
    const GROUND_CORNER_EYE_DISTANCE_MIN: f32 = 1.0;

    /// 两个 XZ 平移之间的欧氏距离，仅用于表现层判据。
    fn pan_distance(left: [f32; 2], right: [f32; 2]) -> f32 {
        (left[0] - right[0]).hypot(left[1] - right[1])
    }

    /// 与 `Camera::matrix` 同源的纯常量公式复算开局眼位高度。
    fn opening_eye_world_y(zoom: f32) -> f32 {
        let distance = OPENING_TERRAIN_EXTENT
            * w3_render::camera_preset_distance_scale(w3_render::CAMERA_OPENING_PRESET)
            / zoom.max(0.05);
        distance * w3_render::camera_preset_height_factor(w3_render::CAMERA_OPENING_PRESET)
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

    /// 形态①反向验证：开局眼位 MUST 高于静态树冠并留近裁剪面余量。
    ///
    /// 零资产 CPU 回归：只用 `w3-render` 导出的相机常量复算 `Camera::matrix`
    /// 的 `eye.y`，不读本机 `local_data`、不引入资产依赖（ADR 0001），也不改
    /// `w3-core` 权威状态 / 哈希 / 快照。写死 `CLIPPING_OPENING_ZOOM` 作旧
    /// 实现反例，元断言保证旧态穿模、新态高于树冠，让缺陷态必失败。
    #[test]
    fn opening_eye_clears_static_tree_canopy() {
        let opening_eye_y = opening_eye_world_y(OPENING_ZOOM);
        let clipping_eye_y = opening_eye_world_y(CLIPPING_OPENING_ZOOM);
        // 元断言：写死的旧取值必须是真实穿模反例，否则判据失去判别力。
        assert!(
            clipping_eye_y < CANOPY_TOP_WORLD_Y,
            "reason=clipping_counterexample_must_dip_into_canopy zoom={CLIPPING_OPENING_ZOOM} eye_y={clipping_eye_y} canopy_top={CANOPY_TOP_WORLD_Y}"
        );
        // 主判据：旧实现（zoom=18，眼位约 18.83）必失败，新实现约 22.59 通过。
        assert!(
            opening_eye_y
                > CANOPY_TOP_WORLD_Y + w3_render::CAMERA_NEAR_PLANE + EYE_CLEARANCE_MARGIN,
            "reason=opening_eye_must_clear_canopy zoom={OPENING_ZOOM} eye_y={opening_eye_y} canopy_top={CANOPY_TOP_WORLD_Y} near_plane={} margin={EYE_CLEARANCE_MARGIN}",
            w3_render::CAMERA_NEAR_PLANE
        );
        // 近裁剪面余量判据：离屏扫描的 A/B 最近静态几何距离。
        assert!(
            CLIPPING_NEAREST_STATIC_GEOMETRY < w3_render::CAMERA_NEAR_PLANE,
            "reason=clipping_counterexample_must_cross_near_plane nearest={CLIPPING_NEAREST_STATIC_GEOMETRY} near_plane={}",
            w3_render::CAMERA_NEAR_PLANE
        );
        assert!(
            OPENING_NEAREST_STATIC_GEOMETRY > w3_render::CAMERA_NEAR_PLANE + EYE_CLEARANCE_MARGIN,
            "reason=opening_geometry_must_stay_outside_near_plane nearest={OPENING_NEAREST_STATIC_GEOMETRY} near_plane={}",
            w3_render::CAMERA_NEAR_PLANE
        );
        // 元断言：反例与正式态眼位必须不同，且正式态可视宽度仍在经典区间。
        assert!(
            (opening_eye_y - clipping_eye_y).abs() > COUNTEREXAMPLE_MARGIN,
            "reason=eye_counterexample_must_differ opening_eye_y={opening_eye_y} clipping_eye_y={clipping_eye_y}"
        );
        let opening_width =
            w3_render::camera_opening_visible_width(OPENING_TERRAIN_EXTENT, OPENING_ZOOM, 2.5);
        assert!(
            CLASSIC_WIDTH_RANGE.contains(&opening_width),
            "reason=opening_width_out_of_classic_range width={opening_width}"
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

    /// 零资产的 EI 量级地形（只读相机几何用，顶点留空即可）。
    fn map_sized_terrain() -> w3_render::TerrainMesh {
        w3_render::TerrainMesh {
            vertices: Vec::new(),
            indices: Vec::new(),
            columns: MAP_COLUMNS,
            rows: MAP_ROWS,
            cell_size: MAP_CELL_SIZE,
            origin: MAP_ORIGIN,
            cliff_layers: 0,
            water_level: 0.0,
        }
    }

    /// 取景安全判据：眼位、近裁剪面、地图边界与经典目标区间同时复核。
    ///
    /// 形态①反向验证：把 `OPENING_ZOOM` 改到 16 以上即违反树冠余量，
    /// 改到 9 则违反经典宽度区间，故判据对新旧两态都有判别力。
    /// 只用 `w3-render` 导出的相机 / 投影常量复算，不读本机导出资产、
    /// 不改权威状态 / 哈希 / 快照。
    #[test]
    fn opening_framing_respects_eye_near_plane_and_map_bounds() {
        let terrain = map_sized_terrain();
        let camera = Camera::new(PROBE_WIDTH_PX / PROBE_HEIGHT_PX)
            .with_pan(OPENING_PAN)
            .with_zoom(OPENING_ZOOM);
        let (eye, target) = camera.eye_and_target(&terrain);
        assert_eq!(
            eye[1],
            opening_eye_world_y(OPENING_ZOOM),
            "reason=eye_height_must_share_camera_formula"
        );
        // 眼位与焦点都在地图边界内，且眼位高于树冠 + near plane + 余量。
        let max_x = MAP_ORIGIN[0] + (MAP_COLUMNS - 1) as f32 * MAP_CELL_SIZE;
        let max_z = MAP_ORIGIN[1] + (MAP_ROWS - 1) as f32 * MAP_CELL_SIZE;
        for (label, x, z) in [("eye", eye[0], eye[2]), ("target", target[0], target[2])] {
            assert!(
                x > MAP_ORIGIN[0] && x < max_x && z > MAP_ORIGIN[1] && z < max_z,
                "reason={label}_must_stay_inside_map x={x} z={z} max_x={max_x} max_z={max_z}"
            );
        }
        assert!(
            eye[1] > CANOPY_TOP_WORLD_Y + w3_render::CAMERA_NEAR_PLANE + EYE_CLEARANCE_MARGIN,
            "reason=eye_must_clear_canopy eye_y={} canopy_top={CANOPY_TOP_WORLD_Y}",
            eye[1]
        );
        // 由同一公式反解树冠余量的最大安全 zoom；经典 20–26 tile 需更大值。
        let scale = OPENING_TERRAIN_EXTENT
            * w3_render::camera_preset_distance_scale(w3_render::CAMERA_OPENING_PRESET)
            * w3_render::camera_preset_height_factor(w3_render::CAMERA_OPENING_PRESET);
        let max_safe_zoom =
            scale / (CANOPY_TOP_WORLD_Y + w3_render::CAMERA_NEAR_PLANE + EYE_CLEARANCE_MARGIN);
        assert!(
            OPENING_ZOOM <= max_safe_zoom && OPENING_ZOOM >= 15.0,
            "reason=opening_zoom_must_stay_at_safe_limit zoom={OPENING_ZOOM} max_safe_zoom={max_safe_zoom}"
        );
        assert!(
            CLIPPING_OPENING_ZOOM > max_safe_zoom,
            "reason=clipping_counterexample_must_exceed_limit zoom={CLIPPING_OPENING_ZOOM} max_safe_zoom={max_safe_zoom}"
        );
        let width =
            w3_render::camera_opening_visible_width(OPENING_TERRAIN_EXTENT, OPENING_ZOOM, 2.5);
        let target_tile_width = *CLASSIC_TARGET_TILE_RANGE.end() * MAP_CELL_SIZE;
        let zoom_for_target = OPENING_ZOOM * width / target_tile_width;
        assert!(
            zoom_for_target > max_safe_zoom,
            "reason=classic_tile_goal_needs_unsafe_zoom zoom_for_target={zoom_for_target} max_safe_zoom={max_safe_zoom}"
        );
        assert!(
            !CLASSIC_TARGET_TILE_RANGE.contains(&(width / MAP_CELL_SIZE)),
            "reason=opening_is_not_yet_at_classic_tile_goal tiles={}",
            width / MAP_CELL_SIZE
        );
        assert!(
            CLASSIC_WIDTH_RANGE.contains(&width),
            "reason=classic_width_criterion_must_not_be_relaxed width={width}"
        );

        // 视锥四角与 y=0 地面的交点：边界只允许细缝级越过，且离眼位
        // 大于 near plane（近裁剪面不吞掉可见地面）。
        let projection =
            w3_render::ScreenProjection::new(&camera, &terrain, PROBE_WIDTH_PX, PROBE_HEIGHT_PX);
        for (x, y) in [
            (0.0, 0.0),
            (PROBE_WIDTH_PX, 0.0),
            (0.0, PROBE_HEIGHT_PX),
            (PROBE_WIDTH_PX, PROBE_HEIGHT_PX),
        ] {
            let Some(world) = projection.screen_to_world([f64::from(x), f64::from(y)]) else {
                panic!("reason=corner_must_hit_ground x={x} y={y}");
            };
            let (wx, wz) = (world[0] as f32, world[1] as f32);
            assert!(
                wx > MAP_ORIGIN[0] - MAP_EDGE_OVERSHOOT_LIMIT
                    && wx < max_x + MAP_EDGE_OVERSHOOT_LIMIT
                    && wz > MAP_ORIGIN[1] - MAP_EDGE_OVERSHOOT_LIMIT
                    && wz < max_z + MAP_EDGE_OVERSHOOT_LIMIT,
                "reason=corner_must_not_expose_dark_background x={x} y={y} wx={wx} wz={wz} overshoot={MAP_EDGE_OVERSHOOT_LIMIT}"
            );
            let distance = (wx - eye[0]).hypot(wz - eye[2]).hypot(eye[1]);
            assert!(
                distance > w3_render::CAMERA_NEAR_PLANE + GROUND_CORNER_EYE_DISTANCE_MIN,
                "reason=corner_must_stay_outside_near_plane x={x} y={y} distance={distance}"
            );
        }
    }
}
