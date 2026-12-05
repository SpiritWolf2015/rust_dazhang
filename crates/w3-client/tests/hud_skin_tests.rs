//! 批次 A：底栏美术皮肤 / 九宫格命令卡 / 程序化小地图底图的 CPU 回归。
//!
//! 全部为合成地形与合成脚本，不开 GPU 窗口、不读本机导出资产；视角 /
//! HUD 皮肤 / 选中集合一律表现层状态，`compute_state_hash()` 与
//! `capture_snapshot()` 字节在操作前后 MUST 逐帧一致（ADR 0002 §5）。

use std::collections::{BTreeMap, BTreeSet};

use w3_client::{
    CameraAction, ClientApp, FixedStepClient, HudAssets, HudModel, TICKS_PER_LOGIC_FRAME, ZH,
    hud::{
        HUD_CARD_COLUMNS, HUD_CARD_ROWS, HUD_CARD_SLOTS, MINIMAP_PROCEDURAL_GRID,
        bottom_region_rects, nine_grid_buttons, procedural_minimap_backdrop, skin_palette,
    },
    melee::EntityKind,
    melee::defs::HUMAN_PEASANT,
    viewport::{BOTTOM_COLUMN_COUNT, BOTTOM_PANEL_RATIO, ViewportLayout},
};
use w3_core::{
    EntityView, Event, SCALE, SNAPSHOT_VERSION, SimFixed, Snapshot, StaticWorld, WorldView,
};
use w3_render::{ModelLibrary, ScreenProjection, TerrainMesh, TerrainVertex};

const SEED: u64 = 0x5eed;
const CONTENT_HASH: u64 = 0xC0FFEE;
const HUD_SRC: &str = include_str!("../src/hud.rs");
const SKIN_SRC: &str = include_str!("../src/hud_skin.rs");

/// 合成地形：4 个顶点带高度 / 地表 / 水体属性，不依赖本机导出资产。
fn synthetic_terrain() -> TerrainMesh {
    TerrainMesh {
        vertices: vec![
            TerrainVertex {
                position: [0.0, 0.0, 0.0],
                surface: 0.0,
                water: 0.0,
                ..TerrainVertex::default()
            },
            TerrainVertex {
                position: [128.0, 12.0, 0.0],
                surface: 2.0,
                water: 0.0,
                ..TerrainVertex::default()
            },
            TerrainVertex {
                position: [0.0, 4.0, 128.0],
                surface: 3.0,
                water: 1.0,
                ..TerrainVertex::default()
            },
            TerrainVertex {
                position: [128.0, 24.0, 128.0],
                surface: 5.0,
                water: 0.0,
                ..TerrainVertex::default()
            },
        ],
        indices: vec![0, 2, 1, 1, 2, 3],
        columns: 2,
        rows: 2,
        cell_size: 128.0,
        origin: [0.0, 0.0],
        cliff_layers: 2,
        water_level: 6.0,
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

/// 带选中单位与 Worker 命令卡的只读 HUD 模型（合成视图，不触碰权威状态）。
fn selected_model(app: &ClientApp<FixedStepClient>) -> HudModel {
    let view = WorldView {
        tick: 1,
        rng: 0,
        entities: vec![EntityView {
            id: 1,
            x: 0,
            y: 0,
            facing: 0,
            speed: 3 * SCALE,
            hp: 60,
            owner: 1,
            alive: true,
            has_target: false,
        }],
    };
    let snapshot: Snapshot = app.driver().sim().capture_snapshot();
    let selection: BTreeSet<u64> = [1u64].into_iter().collect();
    let events: Vec<Event> = Vec::new();
    let kinds: BTreeMap<u64, EntityKind> = [(1u64, EntityKind::Peasant)].into_iter().collect();
    let defs: BTreeMap<u64, u32> = [(1u64, HUMAN_PEASANT)].into_iter().collect();
    HudModel::collect(
        &view,
        &snapshot,
        &selection,
        &events,
        &app.screen_mapper(),
        1,
    )
    .with_kinds(kinds)
    .with_entity_defs(defs)
    .with_catalog(w3_client::CommandCatalog::standard())
    .with_minimap_backdrop(Some(procedural_minimap_backdrop(&synthetic_terrain(), 24)))
}

/// 递归收集一帧 egui 输出的文本与矩形填充，供几何 / 文案判据使用。
fn collect_shapes(
    shapes: &[egui::epaint::ClippedShape],
) -> (Vec<(f32, String)>, Vec<(egui::Rect, egui::Color32)>) {
    fn visit(
        shape: &egui::Shape,
        texts: &mut Vec<(f32, String)>,
        rects: &mut Vec<(egui::Rect, egui::Color32)>,
    ) {
        match shape {
            egui::Shape::Vec(children) => {
                for child in children {
                    visit(child, texts, rects);
                }
            }
            egui::Shape::Text(text) => texts.push((text.pos.y, text.galley.text().to_string())),
            egui::Shape::Rect(rect) => rects.push((rect.rect, rect.fill)),
            _ => {}
        }
    }
    let mut texts = Vec::new();
    let mut rects = Vec::new();
    for clipped in shapes {
        visit(&clipped.shape, &mut texts, &mut rects);
    }
    (texts, rects)
}

/// 绘制一帧并立刻清理 egui 输出，返回收集到的文本 / 矩形填充。
/// 先清理再断言，避免断言失败时 `TexturesDelta` 的 drop 再 panic。
fn draw_frame(
    width: f32,
    height: f32,
    model: &HudModel,
) -> (Vec<(f32, String)>, Vec<(egui::Rect, egui::Color32)>) {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(width, height),
        )),
        ..Default::default()
    };
    let output = ctx.run_pass(input, |ctx| {
        w3_client::draw(ctx, model, &ZH, HudAssets { text_enabled: true });
    });
    let shapes = collect_shapes(&output.shapes);
    output.drop_without_applying_deltas();
    shapes
}

/// 经典皮肤判据：三区分派、九宫格投影、程序化底图调用同时成立。
/// 把三区退回纯文字面板或把底图退化成全黑时该函数返回 false，
/// 是形态①改坏验红的单一判据（元断言防退化）。
fn classic_skin_judgement(hud_src: &str, skin_src: &str, colors: &[[f32; 4]]) -> bool {
    let three_regions = hud_src.contains("skin::draw_minimap_region")
        && hud_src.contains("skin::draw_selection_region")
        && hud_src.contains("skin::draw_command_region")
        && hud_src.contains("skin::draw_resource_strip")
        && !hud_src.contains("draw_hud_section_1(column");
    let nine_grid = skin_src.contains("HUD_CARD_SLOTS")
        && skin_src.contains("nine_grid_buttons")
        && skin_src.contains("procedural_minimap_backdrop");
    let colorful = !colors.is_empty()
        && colors
            .iter()
            .all(|color| color[0] + color[1] + color[2] > 0.05)
        && distinct_colors(colors) >= 4;
    three_regions && nine_grid && colorful
}

fn distinct_colors(colors: &[[f32; 4]]) -> usize {
    let mut seen = BTreeSet::new();
    for color in colors {
        seen.insert([
            (color[0] * 255.0) as u8,
            (color[1] * 255.0) as u8,
            (color[2] * 255.0) as u8,
        ]);
    }
    seen.len()
}

/// 底栏三区结构：16:9 与 4:3 都成立，比例仍由 `ViewportLayout` 单一真值源给出。
#[test]
fn bottom_bar_has_three_skin_regions_at_both_aspect_ratios() {
    for (width, height) in [(1920.0, 1080.0), (1600.0, 1200.0)] {
        let layout = ViewportLayout::new(width, height);
        let bottom = layout.bottom_rect();
        let regions = bottom_region_rects(width, height);
        assert_eq!(regions.len(), BOTTOM_COLUMN_COUNT);
        assert_eq!(regions.len(), 3, "reason=classic_three_regions");
        assert!(
            (bottom.height() - height * BOTTOM_PANEL_RATIO).abs() < 1.0e-3,
            "reason=bottom_ratio_locked"
        );
        assert!(layout.top_bar_height() < bottom.height() / 4.0);
        for (index, region) in regions.iter().enumerate() {
            assert!(
                bottom.contains_rect(*region),
                "reason=region_in_bar index={index}"
            );
            assert!(region.width() > 0.0 && region.height() > 0.0);
            assert!(region.min.y >= layout.content_rect().max.y - 1.0e-3);
        }
        assert!(regions[0].max.x <= regions[1].min.x + 1.0e-3);
        assert!(regions[1].max.x <= regions[2].min.x + 1.0e-3);
    }
    assert!(classic_skin_judgement(
        HUD_SRC,
        SKIN_SRC,
        &procedural_minimap_backdrop(&synthetic_terrain(), 24).colors
    ));
    // 反例锚：退回纯文字面板的源码 + 全黑底图必令判据失败（元断言）。
    let legacy = HUD_SRC
        .replace("skin::draw_selection_region", "draw_hud_section_1")
        .replace("skin::draw_command_region", "draw_hud_section_2")
        + "\nfn legacy(column: &mut egui::Ui) { draw_hud_section_1(column, &model, texts); }\n";
    let black = vec![[0.0, 0.0, 0.0, 1.0]; MINIMAP_PROCEDURAL_GRID * MINIMAP_PROCEDURAL_GRID];
    assert!(!classic_skin_judgement(&legacy, SKIN_SRC, &black));
    assert!(!classic_skin_judgement(HUD_SRC, SKIN_SRC, &black));
}

/// 九宫格 3×3：格位来自既有 `CommandCatalog` / `slot()` 定义表投影，
/// 所有非空按钮都保留，可用格与禁用格视觉可区分。
#[test]
fn command_card_is_three_by_three_from_catalog() {
    assert_eq!((HUD_CARD_COLUMNS, HUD_CARD_ROWS, HUD_CARD_SLOTS), (3, 3, 9));
    let catalog = w3_client::CommandCatalog::standard();
    for id in catalog.card_ids() {
        let card = catalog.card(id);
        let cells = nine_grid_buttons(&card);
        assert_eq!(cells.len(), HUD_CARD_SLOTS, "reason=nine_grid id={id:?}");
        // 前 3 列 × 3 行按既有格位公式读取定义表；原格非空 MUST 保持。
        for y in 0..HUD_CARD_ROWS {
            for x in 0..HUD_CARD_COLUMNS {
                if let Some(button) = card.at(w3_client::slot(x as u8, y as u8)) {
                    assert_eq!(
                        cells[y * HUD_CARD_COLUMNS + x].map(|b| b.slot),
                        Some(button.slot),
                        "reason=slot_from_catalog id={id:?} x={x} y={y}"
                    );
                }
            }
        }
        // 第 4 列按钮补入展示空格：所有既有命令点击都不丢失。
        let filled = card.filled();
        assert_eq!(
            cells.iter().flatten().count(),
            filled.len(),
            "reason=all_buttons_present id={id:?}"
        );
        let shown: BTreeSet<u8> = cells.iter().flatten().map(|b| b.slot).collect();
        let expected: BTreeSet<u8> = filled.iter().map(|b| b.slot).collect();
        assert_eq!(shown, expected, "reason=slot_set_preserved id={id:?}");
        let hotkeys: BTreeSet<char> = cells.iter().flatten().map(|b| b.hotkey).collect();
        assert_eq!(hotkeys, catalog.key_actions(id).keys().copied().collect());
    }
    let palette = skin_palette();
    assert_ne!(palette[1], palette[2], "reason=enabled_vs_disabled_color");
    assert_ne!(palette[0], palette[1]);
}

/// 程序化小地图底图：地形 / 地表层 / 静态摆放派生，非纯黑且确定性。
#[test]
fn procedural_minimap_backdrop_is_colorful_not_black() {
    let terrain = synthetic_terrain();
    let backdrop = procedural_minimap_backdrop(&terrain, 24);
    let again = procedural_minimap_backdrop(&terrain, 24);
    assert_eq!(backdrop, again, "reason=deterministic_projection");
    assert_eq!(backdrop.grid, MINIMAP_PROCEDURAL_GRID);
    assert_eq!(backdrop.colors.len(), backdrop.grid * backdrop.grid);
    assert!(
        backdrop.colors.iter().all(|c| c[0] + c[1] + c[2] > 0.05),
        "reason=no_black_cells"
    );
    assert!(
        distinct_colors(&backdrop.colors) >= 4,
        "reason=colorful_terrain"
    );
    // 装配层真实注入：无本机 `war3mapMap.png` 时也有程序化彩色底图。
    let app = build_app();
    let model = app.hud_model();
    assert!(
        model.minimap.backdrop.is_some(),
        "reason=app_injects_procedural_backdrop"
    );
    let injected = model.minimap.backdrop.unwrap();
    assert_eq!(injected.colors.len(), backdrop.colors.len());
    assert!(injected.colors.iter().all(|c| c[0] + c[1] + c[2] > 0.05));
}

/// 顶部资源条不出现 `Status:` 调试前缀，调试明细不占底栏主区。
#[test]
fn resource_strip_has_no_status_prefix_and_debug_text_is_collapsed() {
    assert!(HUD_SRC.contains("skin::draw_resource_strip"));
    assert!(
        !SKIN_SRC.contains("texts.hud_title"),
        "reason=status_not_in_strip"
    );
    assert!(!HUD_SRC.contains("Status:"), "reason=no_debug_prefix");
    assert!(
        HUD_SRC.contains("egui::CollapsingHeader::new(texts.hud_title)")
            && HUD_SRC.contains(".default_open(false)"),
        "reason=diagnostics_collapsed"
    );
    for (width, height) in [(1920.0, 1080.0), (1600.0, 1200.0)] {
        let app = build_app();
        let model = selected_model(&app);
        let (texts, rects) = draw_frame(width, height, &model);
        let layout = ViewportLayout::new(width, height);
        let top_height = layout.top_bar_height();
        let bottom_min = layout.bottom_rect().min.y;
        // 顶栏保留 Tick / Gold / Lumber / Supply 信息，但不再是长串调试文字。
        let strip: Vec<&str> = texts
            .iter()
            .filter(|(y, _)| *y < top_height)
            .map(|(_, text)| text.as_str())
            .collect();
        assert!(
            strip.iter().any(|t| t.contains(ZH.tick)),
            "reason=tick_kept"
        );
        assert!(
            strip.iter().any(|t| t.contains(ZH.gold)),
            "reason=gold_kept"
        );
        assert!(
            strip.iter().any(|t| t.contains(ZH.lumber)),
            "reason=lumber_kept"
        );
        assert!(
            strip.iter().any(|t| t.contains(ZH.supply)),
            "reason=supply_kept"
        );
        assert!(
            !strip
                .iter()
                .any(|t| t.contains("Status") || t.contains("Resources")),
            "reason=no_status_prefix_on_strip"
        );
        // 调试明细默认折叠：底栏主区不出现这些标题。
        let debug_titles = [
            ZH.revive_queue,
            ZH.town_hall_queue,
            ZH.creep_camps,
            ZH.item_shop,
            ZH.fog_of_war,
        ];
        for (y, text) in &texts {
            if *y >= bottom_min {
                for title in debug_titles {
                    assert!(
                        !text.contains(title),
                        "reason=debug_text_out_of_main_bar title={title}"
                    );
                }
            }
        }
        // 三区都有皮肤底框；第三列有 3×3 = 9 个格，可用 / 禁用色都出现。
        let skin = skin_palette();
        let regions = bottom_region_rects(width, height);
        for (index, region) in regions.iter().enumerate() {
            assert!(
                rects
                    .iter()
                    .any(|(rect, fill)| region.contains(rect.center()) && *fill == skin[0]),
                "reason=skin_frame_present region={index}"
            );
        }
        let active = rects
            .iter()
            .filter(|(rect, fill)| regions[2].contains(rect.center()) && *fill == skin[1])
            .count();
        let disabled = rects
            .iter()
            .filter(|(rect, fill)| regions[2].contains(rect.center()) && *fill == skin[2])
            .count();
        assert!(
            active + disabled >= HUD_CARD_SLOTS,
            "reason=nine_grid_cells active={active} disabled={disabled}"
        );
        assert!(
            active > 0 && disabled > 0,
            "reason=enabled_vs_disabled_visible active={active} disabled={disabled}"
        );
    }
}

/// 皮肤绘制 + 相机操作不改权威状态哈希 / 快照字节 / 快照版本。
#[test]
fn skin_draw_and_camera_keep_state_hash_and_snapshot() {
    let mut app = build_app();
    let model = selected_model(&app);
    let hash_before = hash(&app);
    let snapshot_before = snapshot_bytes(&app);
    let (texts, rects) = draw_frame(1920.0, 1080.0, &model);
    assert!(
        !texts.is_empty() && !rects.is_empty(),
        "reason=skin_shapes_rendered"
    );
    app.apply_camera(CameraAction::Pan([0.25, -0.5]));
    app.apply_camera(CameraAction::Zoom(0.01));
    assert_eq!(hash(&app), hash_before, "reason=hash_unchanged");
    assert_eq!(
        snapshot_bytes(&app),
        snapshot_before,
        "reason=snapshot_unchanged"
    );
    assert_eq!(
        app.driver().sim().capture_snapshot().version,
        SNAPSHOT_VERSION
    );
    // 视区 / 冻结边界仍走既有单一真值源，不因皮肤改造新增权威路径。
    let layout = app.viewport_layout();
    let [x, y, width, height] = layout.content_physical(1.0);
    let projection = ScreenProjection::with_viewport(
        &app.camera(),
        &synthetic_terrain(),
        width as f32,
        height as f32,
        [x as f32, y as f32],
    );
    assert_eq!(projection.viewport_size(), [width as f32, height as f32]);
    assert!(SimFixed::from_int(1).is_ok());
}
