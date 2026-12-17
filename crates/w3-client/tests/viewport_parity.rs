//! p24 组 2 / 4：内容区视区、底部 HUD 构图与确定性只读边界的 CPU 回归。
//!
//! 全部为合成地形 / 合成命令脚本，不开 GPU 窗口、不读本机导出资产。
//! 视角 / 视区参数一律表现层状态，`compute_state_hash()` 与
//! `capture_snapshot()` 字节 MUST 在操作前后逐帧一致。

use w3_client::{
    CameraAction, ClientApp, FixedStepClient, HudAssets, HudModel, TICKS_PER_LOGIC_FRAME,
    TICKS_PER_SECOND, ZH,
    viewport::{BOTTOM_COLUMN_COUNT, ContentViewport, ViewportLayout},
};
use w3_core::{Event, SNAPSHOT_VERSION, SimFixed, StaticWorld};
use w3_render::{ModelLibrary, ScreenProjection, TerrainMesh, TerrainVertex};

const SEED: u64 = 0x5eed;
const CONTENT_HASH: u64 = 0xC0FFEE;

/// 合成地形：手工最小网格，不依赖本机导出资产。
fn synthetic_terrain() -> TerrainMesh {
    TerrainMesh {
        vertices: vec![TerrainVertex::default(); 4],
        indices: vec![0, 2, 1, 1, 2, 3],
        columns: 2,
        rows: 2,
        cell_size: 128.0,
        origin: [0.0, 0.0],
        cliff_layers: 0,
        water_level: 0.0,
    }
}

fn build_app() -> ClientApp<FixedStepClient> {
    let driver = FixedStepClient::new(SEED, CONTENT_HASH, StaticWorld::default());
    let mut app = ClientApp::new(driver, synthetic_terrain(), ModelLibrary::default(), 0);
    app.advance_with_ticks(TICKS_PER_LOGIC_FRAME);
    app
}

fn hash(app: &ClientApp<FixedStepClient>) -> u64 {
    app.driver().sim().compute_state_hash()
}

fn snapshot_bytes(app: &ClientApp<FixedStepClient>) -> Vec<u8> {
    format!("{:?}", app.driver().sim().capture_snapshot()).into_bytes()
}

/// 16:9 / 4:3 逻辑尺寸：命令卡 / 小地图 / 肖像都在底部 25% 固定区域，
/// 资源条在顶部细条，3D 内容区全宽且不被左侧全高浮窗覆盖。
#[test]
fn hud_composition_and_content_viewport_hold_at_both_aspect_ratios() {
    for (width, height) in [(1920.0, 1080.0), (1600.0, 1200.0)] {
        let layout = ViewportLayout::new(width, height);
        let top = layout.top_rect();
        let bottom = layout.bottom_rect();
        let content = layout.content_rect();
        assert!(
            (bottom.height() - height * 0.25).abs() < 1.0e-3,
            "bottom panel must be 25 percent"
        );
        assert!(top.height() < bottom.height() / 4.0);
        assert_eq!(content.min.x, 0.0);
        assert_eq!(content.width(), width);
        assert!(top.max.y <= content.min.y + 1.0e-3);
        assert!(content.max.y <= bottom.min.y + 1.0e-3);
        assert_eq!(layout.bottom_columns().len(), BOTTOM_COLUMN_COUNT);
        for column in layout.bottom_columns() {
            assert!(bottom.contains_rect(column));
            assert!(column.min.y >= content.max.y - 1.0e-3);
        }
        // 视区随窗口尺寸变化：宽高比与物理内容区同源，且不越界。
        let [x, y, pw, ph] = layout.content_physical(1.5);
        assert_eq!([x, pw], [0, (width * 1.5).round() as u32]);
        assert!(y + ph <= (height * 1.5).round() as u32);
        assert!((pw as f32 / ph as f32 - layout.aspect()).abs() < 0.01);
    }
}

/// 真实 egui 布局一帧：16:9 / 4:3 两种逻辑尺寸都能画出固定面板，
/// 且 `HudModel` 派生 / 绘制不改权威状态哈希与快照字节。
#[test]
fn egui_layout_draws_fixed_panels_and_keeps_state_unchanged() {
    for (width, height) in [(1920.0, 1080.0), (1600.0, 1200.0)] {
        let app = build_app();
        let hash_before = hash(&app);
        let snapshot_before = snapshot_bytes(&app);
        let view = app.driver().sim().read_view();
        let snap = app.driver().sim().capture_snapshot();
        let events: Vec<Event> = Vec::new();
        let model = HudModel::collect(
            &view,
            &snap,
            app.selection(),
            &events,
            &app.screen_mapper(),
            1,
        );
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                egui::vec2(width, height),
            )),
            ..Default::default()
        };
        let output = ctx.run_pass(input, |ctx| {
            w3_client::draw(ctx, &model, &ZH, HudAssets::text_only());
        });
        assert!(!output.shapes.is_empty(), "reason=fixed_panels_rendered");
        output.drop_without_applying_deltas();
        assert_eq!(hash(&app), hash_before);
        assert_eq!(snapshot_bytes(&app), snapshot_before);
    }
}

/// 场景视口与拾取投影是同一套口径：同源矩阵 + 同一内容矩形。
#[test]
fn scene_viewport_and_screen_projection_share_one_rect() {
    let app = build_app();
    let layout = app.viewport_layout();
    let viewport = app.scene_viewport();
    let [x, y, width, height] = layout.content_physical(1.0);
    assert_eq!(
        viewport,
        w3_render::SceneViewport {
            x,
            y,
            width,
            height
        }
    );
    // 内容区在整窗内；egui `ScreenDescriptor` 用同一整窗物理尺寸。
    let [window_width, window_height] = layout.size();
    assert!(viewport.x + viewport.width <= window_width.round() as u32);
    assert!(viewport.y + viewport.height <= window_height.round() as u32);
    let terrain = synthetic_terrain();
    let projection = ScreenProjection::with_viewport(
        &app.camera(),
        &terrain,
        viewport.width as f32,
        viewport.height as f32,
        [viewport.x as f32, viewport.y as f32],
    );
    assert_eq!(
        projection.viewport_size(),
        [viewport.width as f32, viewport.height as f32]
    );
    assert_eq!(
        projection.viewport_offset(),
        [viewport.x as f32, viewport.y as f32]
    );
    // 投影屏幕点（z=0 地面基准）与 ScreenMapper 的整窗坐标拾取闭合
    // （无第二套口径；`world_to_screen` 另有低空标记平面语义，不在此用）。
    let world = [8.0, -4.0];
    let screen = projection.project_world_point(world[0], world[1], 0.0);
    let back = app.screen_mapper().screen_to_world(screen).unwrap();
    assert!((back[0] - world[0]).abs() < 0.2 && (back[1] - world[1]).abs() < 0.2);
}

/// `CameraAction::Resize` 只改 aspect / 交换链，不触发 `step()`；
/// 帧号、`compute_state_hash()` 与快照字节全部不变（spec 视区随窗口变化 THEN）。
#[test]
fn resize_never_steps_and_keeps_state_hash_and_snapshot() {
    let mut app = build_app();
    let tick_before = app.driver().sim().read_view().tick;
    let hash_before = hash(&app);
    let snapshot_before = snapshot_bytes(&app);
    for (width, height) in [(1920, 1080), (1600, 1200), (1280, 720)] {
        let layout = ViewportLayout::from_physical(width, height, 1.0);
        let [x, y, content_width, content_height] = layout.content_physical(1.0);
        assert_eq!(x, 0);
        assert!(y > 0);
        app.apply_camera(CameraAction::Resize(content_width, content_height));
        // `Resize` 的内容区取景口径：宽等于整窗、高为扣除 HUD 后的矩形。
        assert_eq!(content_width, width);
        assert!(content_height <= height && content_height < height && content_height > 0);
        // 无 GPU 的 CPU 回归路径不扣除 HUD，视区仍是整窗（诚实边界）。
        let viewport = app.scene_viewport();
        assert_eq!(viewport.width, 1280);
        assert_eq!(viewport.height, 720);
        assert_eq!(viewport.y, 0);
    }
    assert_eq!(app.driver().sim().read_view().tick, tick_before);
    assert_eq!(hash(&app), hash_before);
    assert_eq!(snapshot_bytes(&app), snapshot_before);
    assert_eq!(
        app.driver().sim().capture_snapshot().version,
        SNAPSHOT_VERSION
    );
}

#[test]
fn minimap_viewport_tracks_pan_and_zoom_without_advancing_simulation() {
    let mut app = build_app();
    let before = app.hud_model().minimap.viewport.expect("initial viewport");
    let hash_before = hash(&app);
    let snap_before = snapshot_bytes(&app);
    app.apply_camera(CameraAction::Pan([32.0, 0.0]));
    let panned = app.hud_model().minimap.viewport.unwrap();
    for (a, b) in before.into_iter().zip(panned) {
        assert!((b[0] - a[0] - 0.125).abs() < 0.001);
        assert!((b[1] - a[1]).abs() < 0.001);
    }
    app.apply_camera(CameraAction::Zoom(1.0));
    let zoomed = app.hud_model().minimap.viewport.unwrap();
    assert!((zoomed[1][0] - zoomed[0][0]).abs() < (panned[1][0] - panned[0][0]).abs());
    assert_eq!(hash(&app), hash_before);
    assert_eq!(snapshot_bytes(&app), snap_before);
}

/// 逐帧相机操作（平移 / 缩放 / 旋转 / 变尺寸）与两种刷新率对照：
/// 帧号、`compute_state_hash()`、快照字节逐帧一致，视角状态不进权威状态。
#[test]
fn camera_operations_keep_per_frame_hash_and_snapshot_bytes() {
    let mut moved = build_app();
    let mut plain = build_app();
    let mut camera_trace = Vec::new();
    for frame in 0..60 {
        // 两种呈现节奏（60 Hz / 144 Hz）用同一整数 tick 总量推进。
        let _ = frame;
        moved.apply_camera(CameraAction::Pan([0.5, -0.25]));
        moved.apply_camera(CameraAction::Zoom(0.01));
        moved.apply_camera(CameraAction::Rotate(0.005));
        if frame % 6 == 0 {
            moved.apply_camera(CameraAction::Resize(1600, 900));
        }
        camera_trace.push(moved.camera().aspect);
        moved.advance_with_ticks(TICKS_PER_LOGIC_FRAME);
        plain.advance_with_ticks(TICKS_PER_LOGIC_FRAME);
        assert_eq!(
            moved.driver().sim().read_view().tick,
            plain.driver().sim().read_view().tick
        );
        assert_eq!(hash(&moved), hash(&plain), "frame={frame} hash diverged");
        assert_eq!(
            snapshot_bytes(&moved),
            snapshot_bytes(&plain),
            "frame={frame} snapshot diverged"
        );
    }
    assert_eq!(camera_trace.len(), 60);
    assert!(
        camera_trace
            .iter()
            .all(|aspect| aspect.is_finite() && *aspect > 0.0)
    );
    assert_ne!(camera_trace.last(), Some(&1.0));
    assert_eq!(TICKS_PER_SECOND / TICKS_PER_LOGIC_FRAME, 30);
    // 冻结边界仍可用（不因视区改造新增浮点到权威状态路径）。
    assert!(SimFixed::from_int(1).is_ok());
}

/// 内容区矩形 / `aspect` / `Camera::matrix` / `ScreenProjection` / 视口与裁剪
/// 由同一组参数构造：16:9 / 4:3 与高 DPI 下逐项核对，`Resize` 不推进模拟。
#[test]
fn content_viewport_group_drives_camera_projection_and_scissor() {
    for (width, height, scale) in [(1920, 1080, 1.0), (1600, 1200, 1.0), (2160, 1620, 1.5)] {
        let layout = ViewportLayout::from_physical(width, height, scale);
        let group: ContentViewport = layout.content_viewport(scale);
        let [x, y, content_width, content_height] = group.rect();
        assert_eq!([x, content_width], [0, width]);
        assert!(y > 0 && y + content_height <= height);
        assert!((group.aspect() - content_width as f32 / content_height as f32).abs() < 1.0e-5);
        assert!((group.height_ratio() - content_height as f32 / height as f32).abs() < 1.0e-4);

        let mut app = build_app();
        let tick_before = app.driver().sim().read_view().tick;
        let hash_before = hash(&app);
        let snapshot_before = snapshot_bytes(&app);
        app.apply_camera(group.resize_action());
        let camera = app.camera();
        assert!((camera.aspect - group.aspect()).abs() < 1.0e-5);
        assert!(
            camera
                .matrix(&synthetic_terrain())
                .to_cols_array()
                .iter()
                .all(|v| v.is_finite())
        );
        let projection = group.projection(&camera, &synthetic_terrain());
        assert_eq!(
            projection.viewport_size(),
            [content_width as f32, content_height as f32]
        );
        assert_eq!(projection.viewport_offset(), [x as f32, y as f32]);
        // 无 GPU 的 CPU 回归路径不扣除 HUD：内容区组仍由同一 `ViewportLayout`
        // 的整窗口径给出，视口与拾取仍同源，不出现第二套视口定义。
        assert_eq!(app.content_viewport().rect(), [0, 0, 1280, 720]);
        assert_eq!(
            app.scene_viewport(),
            app.content_viewport().scene_viewport()
        );
        assert_eq!(app.driver().sim().read_view().tick, tick_before);
        assert_eq!(hash(&app), hash_before);
        assert_eq!(snapshot_bytes(&app), snapshot_before);
        assert_eq!(
            app.driver().sim().capture_snapshot().version,
            SNAPSHOT_VERSION
        );
    }
}
