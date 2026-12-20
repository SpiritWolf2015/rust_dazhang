//! M8「完整 UI 对齐」对局 HUD 的 FDF 布局只读投影 CPU 回归。
//!
//! 全部为合成原创整数 fixture 与合成 FDF 文本片段：无 FDF 明文 / UI PNG /
//! 字体 / 导出数据入库，不读墙钟、不用 `HashMap` 迭代、不开 GPU 窗口。
//! 判据沿用 `m8_reverse_validation.rs` 口径：逐帧 `compute_state_hash()` /
//! `capture_snapshot()` / `first_difference()`，并含源码级接缝与形态①反例
//! 元断言防恒真（CODEBUDDY.md §5 / ADR 0002）。

use std::collections::{BTreeMap, BTreeSet};

use egui::{Pos2, Rect, vec2};
use w3_client::ClientApp;
use w3_client::FixedStepClient;
use w3_client::fdf_layout::{FdfFallback, FdfLayout, FdfSource, parse_sources};
use w3_client::hud::{HudAssets, HudModel, HudSkinTextures, bottom_region_rects};
use w3_client::hud_fdf::{HUD_RECT_KEYS, HudFdfProjection};
use w3_client::i18n::{UiLocale, texts};
use w3_client::{CARD_SLOTS, FrameAccumulator, ScreenMapper, TICKS_PER_LOGIC_FRAME};
use w3_core::{
    FrozenDefinitions, MatchConfig, RtsMatch, SCALE, SNAPSHOT_VERSION, SimFixed, Snapshot,
    StaticWorld, WorldView,
};
use w3_render::{ModelLibrary, TerrainMesh};

const APP_SRC: &str = include_str!("../src/app.rs");
const HUD_SRC: &str = include_str!("../src/hud.rs");
const SKIN_SRC: &str = include_str!("../src/hud_skin.rs");
const PROJ_SRC: &str = include_str!("../src/hud_fdf.rs");
const FDF_SRC: &str = include_str!("../src/fdf_layout.rs");
const MELEE_SRC: &str = include_str!("../examples/melee.rs");
const LAN_SRC: &str = include_str!("../src/melee/lan_launch.rs");

/// 合成最小 FDF：底栏三分区 / 顶栏 / 小地图命名帧 + 一个已知皮肤槽位。
/// 数值全部为合成夹具值，不冒充原版真值（`[待核]` 制度性真值）。
const SYNTHETIC_FDF: &str = r#"
Frame "FRAME" "ConsoleUI" {
    Width 0.8,
    Height 0.6,
    Anchor TOPLEFT,
}
Frame "FRAME" "ResourceBar" {
    Width 0.8,
    Height 0.04,
    SetPoint TOPLEFT, "ConsoleUI", TOPLEFT, 0.0, 0.0,
}
Frame "FRAME" "bottom_tile" {
    Width 0.25,
    Height 0.15,
    SetPoint BOTTOMLEFT, "ConsoleUI", BOTTOMLEFT, 0.0, 0.0,
}
Frame "FRAME" "portrait_tile" {
    Width 0.30,
    Height 0.15,
    SetPoint BOTTOMLEFT, "ConsoleUI", BOTTOMLEFT, 0.25, 0.0,
}
Frame "FRAME" "command_tile" {
    Width 0.25,
    Height 0.15,
    SetPoint BOTTOMLEFT, "ConsoleUI", BOTTOMLEFT, 0.55, 0.0,
}
Frame "FRAME" "Minimap" {
    Width 0.18,
    Height 0.12,
    SetPoint BOTTOMLEFT, "ConsoleUI", BOTTOMLEFT, 0.02, -0.01,
}
Texture "icon_move" {
    Width 0.04,
    Height 0.04,
    SetPoint TOPLEFT, "ConsoleUI", TOPLEFT, 0.30, 0.40,
}
"#;

/// 把合成 FDF 装配成稳定序源文本（TOC + FDF，不含绝对路径）。
fn sources(text: &str) -> Vec<FdfSource> {
    vec![
        FdfSource {
            name: "FrameDef/FrameDef.toc".into(),
            text: "UI\\FrameDef\\Synthetic.fdf\n".into(),
            is_toc: true,
        },
        FdfSource {
            name: "FrameDef/Synthetic.fdf".into(),
            text: text.into(),
            is_toc: false,
        },
    ]
}

fn formal_layout() -> FdfLayout {
    parse_sources(&sources(SYNTHETIC_FDF)).expect("reason=synthetic_fdf_parses")
}

/// 布局变化的非平凡反例：把三分区锚点整体平移，投影矩形确实改变。
fn altered_layout() -> FdfLayout {
    let text = SYNTHETIC_FDF.replace("0.55, 0.0", "0.50, 0.0");
    assert_ne!(text, SYNTHETIC_FDF, "reason=layout_text_changed");
    parse_sources(&sources(&text)).expect("reason=altered_fdf_parses")
}

fn make_match() -> RtsMatch {
    RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed_c0de,
            logic_fps: 30,
            content_hash: 0xC0FFEE,
        },
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        FrozenDefinitions::empty(),
    )
}

/// 30 Hz 整数帧累加器驱动无参 `step()` 的逐帧检查点。
fn trace(sim: &mut RtsMatch, rounds: u64) -> Vec<(u64, u64, Snapshot)> {
    let mut accumulator = FrameAccumulator::new();
    (0..rounds)
        .map(|_| {
            let plan = accumulator.advance(TICKS_PER_LOGIC_FRAME);
            for _ in 0..plan.steps {
                sim.step();
            }
            (
                sim.read_view().tick,
                sim.compute_state_hash(),
                sim.capture_snapshot(),
            )
        })
        .collect()
}

/// 合成 CPU 一帧的视口输入（不依赖真窗口 / 墙钟）。
fn screen_input() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1920.0, 1080.0))),
        ..Default::default()
    }
}

/// 只读 HUD 模型（空选中 / 合成视图，纯 CPU 派生）。
fn hud_model(sim: &RtsMatch) -> HudModel {
    let view = WorldView {
        tick: sim.read_view().tick,
        rng: 0,
        entities: vec![w3_core::EntityView {
            id: 1,
            x: SCALE,
            y: 0,
            facing: 0,
            speed: 3 * SCALE,
            hp: 100,
            owner: 1,
            alive: true,
            has_target: false,
        }],
    };
    let mapper = ScreenMapper::new(1920.0, 1080.0, 256.0, [0.0, 0.0], 1.0);
    HudModel::collect(
        &view,
        &sim.capture_snapshot(),
        &BTreeSet::new(),
        &[],
        &mapper,
        1,
    )
}

/// 只登记一个合成纹理槽位（不是任何导出资产），句柄保活到帧结束。
fn synthetic_skin(ctx: &egui::Context) -> (Vec<egui::TextureHandle>, HudSkinTextures) {
    let image = egui::ColorImage::from_rgba_unmultiplied([4, 4], &vec![90u8; 4 * 4 * 4]);
    let handle = ctx.load_texture("w3_m8_hud_fdf_test_icon", image, Default::default());
    let mut skin = HudSkinTextures::default();
    assert!(
        skin.set("icon_move", handle.id()),
        "reason=slot_must_be_known"
    );
    (vec![handle], skin)
}

/// 源码级接缝：装配 → 投影查表 → 绘制消费 → 缺源降级，逐环缺一即失败。
fn hud_fdf_seam(
    app: &str,
    hud: &str,
    skin: &str,
    proj: &str,
    melee: &str,
    lan: &str,
    fdf: &str,
) -> bool {
    app.contains("pub fn with_fdf_dir")
        && app.contains("hud::draw_with_layout")
        && hud.contains("pub fn draw_with_layout")
        && hud.contains("HudFdfProjection::derive(layout)")
        && hud.contains("skin::ConsoleLayout::with_projection")
        && skin.contains("projected_regions: rects.regions()")
        && skin.contains("for (slot, rect) in &layout.projected_slots")
        && proj.contains("layout.rect_for(key)")
        && proj.contains(".slots()")
        && melee.contains(".with_fdf_dir(")
        && lan.contains(".with_fdf_dir(")
        && fdf.contains("fallback=procedural_skin")
}

/// 反例元断言：去掉任一环接缝必失败，证明判据不是恒真的空判据。
fn assert_seam_is_not_tautological() {
    assert!(hud_fdf_seam(
        APP_SRC, HUD_SRC, SKIN_SRC, PROJ_SRC, MELEE_SRC, LAN_SRC, FDF_SRC
    ));
    let no_app = APP_SRC.replace("hud::draw_with_layout", "hud::draw_DISABLED");
    assert_ne!(no_app, APP_SRC, "reason=replacement_changed_source");
    assert!(!hud_fdf_seam(
        &no_app, HUD_SRC, SKIN_SRC, PROJ_SRC, MELEE_SRC, LAN_SRC, FDF_SRC
    ));
    let no_hud = HUD_SRC.replace("HudFdfProjection::derive(layout)", "derive_DISABLED");
    assert_ne!(no_hud, HUD_SRC, "reason=replacement_changed_source");
    assert!(!hud_fdf_seam(
        APP_SRC, &no_hud, SKIN_SRC, PROJ_SRC, MELEE_SRC, LAN_SRC, FDF_SRC
    ));
    let no_skin = SKIN_SRC.replace(
        "projected_regions: rects.regions()",
        "projected_regions: None",
    );
    assert_ne!(no_skin, SKIN_SRC, "reason=replacement_changed_source");
    assert!(!hud_fdf_seam(
        APP_SRC, HUD_SRC, &no_skin, PROJ_SRC, MELEE_SRC, LAN_SRC, FDF_SRC
    ));
    let no_proj = PROJ_SRC.replace("layout.rect_for(key)", "None");
    assert_ne!(no_proj, PROJ_SRC, "reason=replacement_changed_source");
    assert!(!hud_fdf_seam(
        APP_SRC, HUD_SRC, SKIN_SRC, &no_proj, MELEE_SRC, LAN_SRC, FDF_SRC
    ));
    let no_slots = PROJ_SRC.replace(".slots()", ".slots_DISABLED()");
    assert_ne!(no_slots, PROJ_SRC, "reason=replacement_changed_source");
    assert!(!hud_fdf_seam(
        APP_SRC, HUD_SRC, SKIN_SRC, &no_slots, MELEE_SRC, LAN_SRC, FDF_SRC
    ));
    let no_melee = MELEE_SRC.replace(".with_fdf_dir(", ".with_fdf_dir_DISABLED(");
    assert_ne!(no_melee, MELEE_SRC, "reason=replacement_changed_source");
    assert!(!hud_fdf_seam(
        APP_SRC, HUD_SRC, SKIN_SRC, PROJ_SRC, &no_melee, LAN_SRC, FDF_SRC
    ));
    let no_lan = LAN_SRC.replace(".with_fdf_dir(", ".with_fdf_dir_DISABLED(");
    assert_ne!(no_lan, LAN_SRC, "reason=replacement_changed_source");
    assert!(!hud_fdf_seam(
        APP_SRC, HUD_SRC, SKIN_SRC, PROJ_SRC, MELEE_SRC, &no_lan, FDF_SRC
    ));
    let no_fallback = FDF_SRC.replace("fallback=procedural_skin", "fallback_DISABLED");
    assert_ne!(no_fallback, FDF_SRC, "reason=replacement_changed_source");
    assert!(!hud_fdf_seam(
        APP_SRC,
        HUD_SRC,
        SKIN_SRC,
        PROJ_SRC,
        MELEE_SRC,
        LAN_SRC,
        &no_fallback
    ));
}

/// 投影矩形真的被绘制层消费：一帧形状里出现该槽位纹理与投影矩形。
#[test]
fn hud_draw_consumes_fdf_projection_rects_and_slots() {
    assert_seam_is_not_tautological();
    let layout = formal_layout();
    let projection = HudFdfProjection::derive(&layout);
    assert_eq!(projection.fallback(), FdfFallback::None);
    assert!(!projection.is_degraded());
    for key in HUD_RECT_KEYS {
        assert_eq!(
            projection.rect_for(key),
            layout.rect_for(key),
            "reason=rect_for_is_a_real_lookup key={key}"
        );
    }
    assert!(projection.rect_for("bottom_tile").is_some());
    assert_eq!(projection.slots().len(), layout.slots().len());
    assert_eq!(projection.slots().len(), 1);
    assert_eq!(projection.slots()[0].slot, "icon_move");
    assert_eq!(
        projection.slots()[0].rect,
        layout.rect_for("icon_move").expect("slot rect")
    );

    let viewport = Rect::from_min_size(Pos2::ZERO, vec2(1920.0, 1080.0));
    let rects = projection.project(viewport);
    let regions = rects.regions().expect("reason=three_projected_regions");
    let procedural = bottom_region_rects(1920.0, 1080.0);
    assert_eq!(procedural.len(), 3);
    assert_ne!(
        regions, procedural,
        "reason=projection_changes_console_layout"
    );
    assert!(rects.rect("Minimap").is_some());
    assert!(rects.rect("ResourceBar").is_some());
    let expected = rects.slots()[0].1;
    assert!(expected.width() > 0.0 && expected.height() > 0.0);

    let sim = make_match();
    let model = hud_model(&sim);
    let ctx = egui::Context::default();
    let (_handles, skin) = synthetic_skin(&ctx);
    let icon = skin.get("icon_move").expect("reason=synthetic_icon_id");
    let assets = HudAssets::text_only().with_skin(skin);
    let input = screen_input();
    let formal = |ctx: &egui::Context| {
        w3_client::hud::draw_with_layout(ctx, &model, texts(UiLocale::Cjk), assets, &layout);
    };
    // Area 首帧测量不输出内容；第二帧取实际绘制形状。
    ctx.run_pass(input.clone(), formal)
        .drop_without_applying_deltas();
    let output = ctx.run_pass(input.clone(), formal);
    let projected: Vec<Rect> = output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Mesh(mesh) if mesh.texture_id == icon => Some(mesh.calc_bounds()),
            _ => None,
        })
        .collect();
    assert!(
        projected.contains(&expected),
        "reason=hud_painted_projected_slot_rect expected={expected:?} actual={projected:?}"
    );
    output.drop_without_applying_deltas();

    // 反例元断言：缺源中性回落与既有程序化入口都不画该投影槽位矩形。
    let degraded = FdfLayout::degraded("missing_config_key");
    let fallback = |ctx: &egui::Context| {
        w3_client::hud::draw_with_layout(ctx, &model, texts(UiLocale::Cjk), assets, &degraded);
    };
    ctx.run_pass(input.clone(), fallback)
        .drop_without_applying_deltas();
    let output = ctx.run_pass(input.clone(), fallback);
    assert!(
        !shape_has_mesh_at(&output.shapes, icon, expected),
        "reason=degraded_falls_back_to_procedural_skin"
    );
    output.drop_without_applying_deltas();
    let procedural_draw = |ctx: &egui::Context| {
        w3_client::hud::draw_with_minimap(ctx, &model, texts(UiLocale::Cjk), assets);
    };
    ctx.run_pass(input.clone(), procedural_draw)
        .drop_without_applying_deltas();
    let output = ctx.run_pass(input, procedural_draw);
    assert!(
        !shape_has_mesh_at(&output.shapes, icon, expected),
        "reason=procedural_entry_unchanged"
    );
    output.drop_without_applying_deltas();
}

fn shape_has_mesh_at(
    shapes: &[egui::epaint::ClippedShape],
    id: egui::TextureId,
    rect: Rect,
) -> bool {
    shapes.iter().any(|shape| match &shape.shape {
        egui::Shape::Mesh(mesh) => mesh.texture_id == id && mesh.calc_bounds() == rect,
        _ => false,
    })
}

/// 中文 / ASCII / 缺源中性回落三路径逐帧身份一致；布局变化不改权威态。
#[test]
fn three_locale_paths_and_layout_change_keep_authority_identity() {
    assert_seam_is_not_tautological();
    let mut reference = make_match();
    let reference_trace = trace(&mut reference, 8);
    let formal = formal_layout();
    let altered = altered_layout();
    assert_ne!(
        HudFdfProjection::derive(&formal).rect_for("command_tile"),
        HudFdfProjection::derive(&altered).rect_for("command_tile"),
        "reason=layout_change_is_not_tautological"
    );
    assert_eq!(
        HudFdfProjection::derive(&formal).slots(),
        HudFdfProjection::derive(&altered).slots()
    );
    assert_eq!(CARD_SLOTS, 12);
    assert_eq!(w3_client::hud::HUD_CARD_SLOTS, 12);

    let locales = [UiLocale::Ascii, UiLocale::Cjk, UiLocale::Fallback];
    for locale in locales {
        let mut candidate = make_match();
        let candidate_trace = trace_with_draw(&mut candidate, 8, locale, &formal);
        assert_eq!(
            candidate_trace, reference_trace,
            "reason=locale_identity locale={locale:?}"
        );
        assert_eq!(reference.first_difference(&candidate), None);
        assert_eq!(
            reference.compute_state_hash(),
            candidate.compute_state_hash()
        );
        assert_eq!(reference.capture_snapshot(), candidate.capture_snapshot());
    }
    for layout in [
        &formal,
        &altered,
        &FdfLayout::degraded("missing_config_key"),
    ] {
        let mut candidate = make_match();
        let candidate_trace = trace_with_draw(&mut candidate, 8, UiLocale::Cjk, layout);
        assert_eq!(
            candidate_trace, reference_trace,
            "reason=layout_change_identity"
        );
        assert_eq!(reference.first_difference(&candidate), None);
        assert_eq!(reference.capture_snapshot(), candidate.capture_snapshot());
    }
    assert_eq!(SNAPSHOT_VERSION, 24, "reason=snapshot_version_frozen");
    // R1.4 分层过滤与 12 格命令卡契约不受布局投影影响。
    let selection: BTreeSet<u64> = [1u64, 2, 3].into_iter().collect();
    let map = BTreeMap::from([(1, true), (2, false), (3, false)]);
    assert_eq!(w3_client::filter_movable(&selection, &map), vec![1]);
}

/// 逐帧在既有 egui 一帧内只读消费布局投影，再采集权威身份检查点。
fn trace_with_draw(
    sim: &mut RtsMatch,
    rounds: u64,
    locale: UiLocale,
    layout: &FdfLayout,
) -> Vec<(u64, u64, Snapshot)> {
    let ctx = egui::Context::default();
    let mut accumulator = FrameAccumulator::new();
    (0..rounds)
        .map(|_| {
            let plan = accumulator.advance(TICKS_PER_LOGIC_FRAME);
            for _ in 0..plan.steps {
                sim.step();
            }
            let model = hud_model(sim);
            let output = ctx.run_pass(screen_input(), |ctx| {
                w3_client::hud::draw_with_layout(
                    ctx,
                    &model,
                    texts(locale),
                    HudAssets::text_only(),
                    layout,
                );
            });
            output.drop_without_applying_deltas();
            (
                sim.read_view().tick,
                sim.compute_state_hash(),
                sim.capture_snapshot(),
            )
        })
        .collect()
}

/// 装配层注入同一份只读 `FdfLayout`，缺源时显式降级且不改权威状态。
#[test]
fn app_injects_single_read_only_fdf_projection() {
    let driver = FixedStepClient::new(
        0x5eed,
        0xC0FFEE,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
    );
    let terrain = TerrainMesh {
        vertices: Vec::new(),
        indices: Vec::new(),
        columns: 0,
        rows: 0,
        cell_size: 1.0,
        origin: [0.0, 0.0],
        cliff_layers: 0,
        water_level: 0.0,
    };
    let plain = ClientApp::new(driver, terrain, ModelLibrary::default(), 0);
    assert!(plain.hud_layout().is_degraded());
    assert!(HudFdfProjection::derive(plain.hud_layout()).is_degraded());
    assert!(
        HudFdfProjection::derive(plain.hud_layout())
            .slots()
            .is_empty()
    );
    let layout = formal_layout();
    let app = plain.with_fdf_layout(layout.clone());
    assert_eq!(app.hud_layout(), &layout, "reason=same_projection_injected");
    let projection = HudFdfProjection::derive(app.hud_layout());
    assert_eq!(
        projection.rect_for("bottom_tile"),
        layout.rect_for("bottom_tile")
    );
    assert_eq!(projection.slots().len(), layout.slots().len());
    let degraded = app.with_fdf_dir(None);
    assert!(degraded.hud_layout().is_degraded());
    assert_eq!(
        degraded.hud_layout().fallback(),
        FdfFallback::ProceduralSkin("missing_config_key")
    );
}
