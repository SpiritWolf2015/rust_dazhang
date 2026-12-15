use super::*;
use crate::camera::CameraState;
use w3_render::{CAMERA_EYE_SPAN_RATIO, CAMERA_VERTICAL_FOV_DEGREES, camera_visible_width};

/// 生产源码级静态判据：主面板必须是固定顶栏 / 底栏，而非可拖动浮窗。
/// 把 HUD 判据改回浮窗形态时此处失败（p24 4.1 改坏验红的测试内形态①）。
const HUD_SRC: &str = include_str!("hud.rs");
const APP_SRC: &str = include_str!("app.rs");

#[test]
fn hud_uses_fixed_panels_not_floating_main_window() {
    assert!(HUD_SRC.contains("egui::Panel::top(\"w3_client_resource_bar\")"));
    assert!(HUD_SRC.contains("egui::Panel::bottom(\"w3_client_bottom_hud\")"));
    assert!(HUD_SRC.contains("ViewportLayout::new("));
    assert!(HUD_SRC.contains("input.key_pressed(egui::Key::F12)"));
    // 选族 overlay 与只读 HudModel 派生不退化。
    assert!(HUD_SRC.contains("egui::Window::new(texts.faction_title)"));
    assert!(APP_SRC.contains("HudModel::collect_with_fog("));
    assert!(APP_SRC.contains("gpu.set_scene_viewport("));
    // 投影 / 视口 / aspect 由 `ContentViewport` 单一参数组构造，
    // 宿主不再直接拼第二套 `ScreenProjection::with_viewport` 口径。
    assert!(APP_SRC.contains("pub fn content_viewport(&self) -> ContentViewport"));
    assert!(APP_SRC.contains("apply_content_viewport(&viewport)"));
    assert!(APP_SRC.contains(".projection(&self.camera.camera()"));
    assert!(!APP_SRC.contains("ScreenProjection::with_viewport("));
    // 元断言：判据可真可假，退回旧的直接拼装即失败。
    let legacy = APP_SRC.replace(
        ".projection(&self.camera.camera()",
        "ScreenProjection::with_viewport(&self.camera.camera()",
    );
    assert_ne!(legacy, APP_SRC);
    assert!(legacy.contains("ScreenProjection::with_viewport("));
}

/// 固定面板 / 内容区 / 底栏分区的 CPU 判据；16:9 与 4:3 两种逻辑尺寸。
#[test]
fn fixed_panels_leave_full_width_content_area() {
    for (width, height) in [(1920.0, 1080.0), (1600.0, 1200.0)] {
        let layout = ViewportLayout::new(width, height);
        let top = layout.top_rect();
        let bottom = layout.bottom_rect();
        let content = layout.content_rect();

        // 底栏约 1/4 高、顶部细条明显更细，二者不重叠。
        assert!(
            (bottom.height() - height * 0.25).abs() < 1.0e-3,
            "bottom panel must be 25 percent"
        );
        assert!(top.height() < bottom.height() / 4.0);
        assert!((top.max.y - content.min.y).abs() < 1.0e-3);
        assert!((content.max.y - bottom.min.y).abs() < 1.0e-3);

        // 3D 内容区是全宽的连续矩形，不被左侧全高浮窗覆盖。
        assert_eq!(content.min.x, 0.0);
        assert_eq!(content.width(), width);
        // 相邻矩形共享边界；用「不重叠」而非 `intersects`（后者把共边算相交）。
        assert!(top.max.y <= content.min.y + 1.0e-3);
        assert!(content.max.y <= bottom.min.y + 1.0e-3);
        assert!((layout.aspect() - content.width() / content.height()).abs() < 1.0e-6);

        // 反例锚：旧的左侧 25% 全高浮窗会覆盖内容区，判据因此有判别力。
        let legacy = Rect::from_min_size(
            pos2(0.0, 0.0),
            vec2(width * LEGACY_SIDE_WINDOW_RATIO, height),
        );
        assert!(content.intersects(legacy));
        assert!((content.width() - legacy.width()).abs() > 1.0);

        // 命令卡 / 小地图 / 肖像三分区全部在底部固定区域内。
        let columns = layout.bottom_columns();
        assert_eq!(columns.len(), BOTTOM_COLUMN_COUNT);
        for column in columns {
            assert!(bottom.contains_rect(column));
            assert!(column.min.y >= content.max.y - 1.0e-3);
        }
        assert!(columns[0].max.x <= columns[1].min.x + 1.0e-3);
        assert!(columns[1].max.x <= columns[2].min.x + 1.0e-3);
    }
}

/// 物理视区与逻辑布局同源：高 DPI 换算后仍在整窗内，宽高比不变。
#[test]
fn physical_content_viewport_is_consistent_with_logical_layout() {
    for (scale, physical) in [
        (1.0, [1920, 1080]),
        (1.5, [2880, 1620]),
        (2.0, [1600, 1200]),
    ] {
        let layout = ViewportLayout::from_physical(physical[0], physical[1], scale);
        let [x, y, width, height] = layout.content_physical(scale);
        assert_eq!([x, width], [0, physical[0]]);
        assert_eq!(y, (layout.top_bar_height() * scale).round() as u32);
        assert!(y + height <= physical[1]);
        assert!(height > 0);
        let expected = layout.content_rect().height() * scale;
        assert!((height as f32 - expected).abs() <= 1.0);
        assert!((width as f32 / height as f32 - layout.aspect()).abs() < 0.01);
    }
}

/// 无窗口 / GPU 的 CPU 回归路径：内容区等于整窗，不扣除 HUD。
#[test]
fn headless_layout_has_no_hud_deduction() {
    let layout = ViewportLayout::full(1280.0, 720.0);
    assert_eq!(layout.top_bar_height(), 0.0);
    assert_eq!(layout.bottom_panel_height(), 0.0);
    assert_eq!(layout.content_rect().height(), 720.0);
    assert_eq!(layout.content_physical(1.0), [0, 0, 1280, 720]);
}

/// 鼠标使用与交换链相同的物理像素边界，不将命令卡和小地图点击路由到战场。
#[test]
fn scene_pointer_excludes_both_hud_bands_at_native_and_scaled_dpi() {
    for (width, height, scale) in [(1920, 1080, 1.0), (2160, 1620, 1.5)] {
        let layout = ViewportLayout::from_physical(width, height, scale);
        let [_, top, _, content] = layout.content_physical(scale);
        let x = f64::from(width) * 0.9;
        let top = f64::from(top);
        let bottom = top + f64::from(content);
        assert!(!layout.contains_scene_pointer([x, top - 1.0], scale));
        assert!(layout.contains_scene_pointer([x, top], scale));
        assert!(layout.contains_scene_pointer([x, bottom - 1.0], scale));
        assert!(!layout.contains_scene_pointer([x, bottom], scale));
        assert!(!layout.contains_scene_pointer([x, f64::from(height) * 0.88], scale));
    }
}

/// 零资产合成地形（视口 / 投影同源判据用，不读本机导出资产）。
fn synthetic_terrain() -> TerrainMesh {
    TerrainMesh {
        vertices: vec![w3_render::TerrainVertex::default(); 4],
        indices: vec![0, 2, 1, 1, 2, 3],
        columns: 2,
        rows: 2,
        cell_size: 128.0,
        origin: [0.0, 0.0],
        cliff_layers: 0,
        water_level: 0.0,
    }
}

/// 同源判据：内容区矩形、`aspect`、`Camera::matrix`、`ScreenProjection`、
/// GPU 视口 / 裁剪由同一组参数构造，框选 / 拾取不出现第二套投影口径。
/// 判据只调用生产方法（`CameraState::camera` / `ContentViewport::projection` /
/// `ScreenProjection::project_world_point`），不在测试里另写一套投影公式。
fn single_source_criterion(viewport: &ContentViewport, state: &CameraState) -> bool {
    let [x, y, width, height] = viewport.rect();
    let camera = state.camera();
    let terrain = synthetic_terrain();
    let projection = viewport.projection(&camera, &terrain);
    let rect_aspect = width as f32 / height as f32;
    if (camera.aspect - viewport.aspect()).abs() > 1.0e-5
        || (viewport.aspect() - rect_aspect).abs() > 1.0e-5
    {
        return false;
    }
    let scene = viewport.scene_viewport();
    if scene
        != (SceneViewport {
            x,
            y,
            width,
            height,
        })
    {
        return false;
    }
    if projection.viewport_size() != [width as f32, height as f32]
        || projection.viewport_offset() != [x as f32, y as f32]
    {
        return false;
    }
    if !camera
        .matrix(&terrain)
        .to_cols_array()
        .iter()
        .all(|v| v.is_finite())
    {
        return false;
    }
    // 矩阵 + 内容区矩形闭合：投影出的地面点能反投影回同一世界点。
    let world = [8.0, -4.0];
    let screen = projection.project_world_point(world[0], 0.0, world[1]);
    match projection.screen_to_world(screen) {
        Some(back) => (back[0] - world[0]).abs() < 0.2 && (back[1] - world[1]).abs() < 0.2,
        None => false,
    }
}

/// 16:9 / 4:3 两种逻辑尺寸：内容区高比 ↔ aspect 联动，且比例差由视口口径
/// 吸收、不靠眼距 / 模型尺度 / 纹理平铺尺度做等价补偿。
fn ratio_absorbed_by_viewport(
    viewport: &ContentViewport,
    full_height: f32,
    eye_span_ratio: f32,
) -> bool {
    let [_, _, width, height] = viewport.rect();
    let full_height = full_height.max(1.0);
    let ratio_ok = (viewport.height_ratio() - height as f32 / full_height).abs() < 1.0e-4;
    let aspect_ok = (viewport.aspect() - width as f32 / height as f32).abs() < 1.0e-5;
    // 眼距是具名常量、不随内容区比例 / aspect 变化；重新启用眼距补偿即失败。
    let eye_span_ok = (eye_span_ratio - CAMERA_EYE_SPAN_RATIO).abs() < 1.0e-6;
    // 可视世界宽度只由 aspect 线性吸收（与 `Camera::matrix` 同一公式）：
    // 以单位 aspect 为基准，比例差不靠眼距 / 模型 / 纹理尺度等价补偿。
    let visible = camera_visible_width(
        CAMERA_VERTICAL_FOV_DEGREES,
        eye_span_ratio,
        258.0,
        14.0,
        viewport.aspect(),
    );
    let unit_aspect_width = camera_visible_width(
        CAMERA_VERTICAL_FOV_DEGREES,
        eye_span_ratio,
        258.0,
        14.0,
        1.0,
    );
    let width_ok = (visible - unit_aspect_width * viewport.aspect()).abs() < 1.0e-3;
    ratio_ok && aspect_ok && eye_span_ok && width_ok
}

/// 同源构造与高比联动正式态（16:9 / 4:3、原生与高 DPI）。
#[test]
fn content_viewport_is_single_source_at_both_aspect_ratios() {
    for (width, height, scale) in [(1920, 1080, 1.0), (1600, 1200, 1.0), (2160, 1620, 1.5)] {
        let layout = ViewportLayout::from_physical(width, height, scale);
        let viewport = layout.content_viewport(scale);
        let [x, y, w, h] = viewport.rect();
        assert_eq!([x, w], [0, width]);
        assert!(y > 0 && y + h <= height);
        assert!(
            (viewport.height_ratio() - (1.0 - TOP_BAR_RATIO - BOTTOM_PANEL_RATIO)).abs() < 1.0e-3,
            "reason=content_height_ratio_comes_from_named_constants"
        );
        // 既有具名常量口径，不冻结 `[待核]` 的 76% 新值。
        assert!((layout.aspect() - viewport.aspect()).abs() < 0.01);
        let mut state = CameraState::new(1.0);
        state.apply_content_viewport(&viewport);
        assert_eq!(viewport.resize_action(), CameraAction::Resize(w, h));
        assert!(single_source_criterion(&viewport, &state));
        assert!(ratio_absorbed_by_viewport(
            &viewport,
            height as f32,
            CAMERA_EYE_SPAN_RATIO
        ));
    }
}

/// 改坏验红：aspect 与投影不同源 / 比例退回旧值并保留眼距补偿 /
/// 重新启用眼距补偿量，同源与联动判据在缺陷态失败、正式态通过。
#[test]
fn viewport_defect_states_fail_single_source_and_ratio_criteria() {
    let layout = ViewportLayout::from_physical(1920, 1080, 1.0);
    let viewport = layout.content_viewport(1.0);
    let [x, y, width, height] = viewport.rect();
    let mut state = CameraState::new(1.0);
    state.apply_content_viewport(&viewport);
    assert!(single_source_criterion(&viewport, &state));
    assert!(ratio_absorbed_by_viewport(
        &viewport,
        1080.0,
        CAMERA_EYE_SPAN_RATIO
    ));

    // 缺陷态①：aspect 取整窗口径（旧值），投影仍用内容区矩形 → 不同源。
    let full_aspect = 1920.0 / 1080.0;
    let mismatched =
        ContentViewport::from_parts([x, y, width, height], full_aspect, viewport.height_ratio());
    let mut mismatched_state = CameraState::new(1.0);
    mismatched_state.apply_content_viewport(&mismatched);
    assert!(
        (full_aspect - viewport.aspect()).abs() > 0.1,
        "reason=defect_aspect_must_differ_from_content_aspect"
    );
    assert!(!single_source_criterion(&mismatched, &mismatched_state));

    // 缺陷态②：相机走整窗 `Resize`、投影走内容区参数（第二套投影口径）。
    let mut full_window_state = CameraState::new(1.0);
    full_window_state.apply(CameraAction::Resize(1920, 1080));
    assert!(!single_source_criterion(&viewport, &full_window_state));

    // 缺陷态③：把内容区比例退回「整窗」旧值并保留眼距等价补偿。
    // 补偿量真经 `camera_visible_width` 生产公式注入，判据必红。
    let legacy_viewport = ViewportLayout::full(1920.0, 1080.0).content_viewport(1.0);
    let compensated_eye_span = CAMERA_EYE_SPAN_RATIO * (1.0 - TOP_BAR_RATIO - BOTTOM_PANEL_RATIO);
    assert!(
        (compensated_eye_span - CAMERA_EYE_SPAN_RATIO).abs() > 1.0e-6,
        "reason=compensation_must_be_discriminating"
    );
    assert!(!ratio_absorbed_by_viewport(
        &legacy_viewport,
        1080.0,
        compensated_eye_span
    ));
    // 元断言：退回旧比例的 aspect 本身与正式态不同（判据非恒真）。
    assert!((legacy_viewport.aspect() - viewport.aspect()).abs() > 0.1);

    // 缺陷态④：把 `[待核]` 的经典高比当补偿量塞进同一内容区矩形，
    // 高比 ↔ aspect 联动判据必红（`ContentViewport::from_parts` 是同一
    // 生产展开路径的显式参数注入口，不在测试里另立公式）。
    let compensated_ratio = ContentViewport::from_parts(
        [x, y, width, height],
        viewport.aspect(),
        viewport.height_ratio() + 0.05,
    );
    assert!(!ratio_absorbed_by_viewport(
        &compensated_ratio,
        1080.0,
        CAMERA_EYE_SPAN_RATIO
    ));
    assert!(single_source_criterion(&compensated_ratio, &state));
}
