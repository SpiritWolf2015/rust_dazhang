use super::*;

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
    assert!(APP_SRC.contains("ScreenProjection::with_viewport("));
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
