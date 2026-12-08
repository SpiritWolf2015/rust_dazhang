//! 本机 UI 皮肤贴图接缝的 CPU 回归（无本机资产也可全绿）。
//!
//! 判据分三层：① 配置键 / 装配字段 / egui 纹理上传 / 绘制调用的源码级
//! 接缝（含形态①反例元断言，不依赖本机资产，CI 必跑）；② 本机
//! `local_data/textures/UI` 真实 PNG 的逐槽加载与「非程序化色块」像素证据
//! （无导出数据时跳过，不冒充已验收）；③ CPU egui 一帧的形状证据——
//! `TextureId` 真的出现在绘制形状里、无贴图时完全退化为程序化皮肤且不崩，
//! 权威状态哈希 / 快照版本不受皮肤绘制影响（ADR 0002 §5）。

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use w3_client::melee::EntityKind;
use w3_client::melee::defs::HUMAN_PEASANT;
use w3_client::real_map::{HUD_SKIN_SLOTS, load_hud_skin_images, load_paths};
use w3_client::{
    ClientApp, CommandCatalog, FixedStepClient, HudAssets, HudModel, HudSkinTextures, ZH,
};
use w3_core::{EntityView, Event, SCALE, SNAPSHOT_VERSION, StaticWorld, WorldView};
use w3_render::{ModelLibrary, TerrainMesh, TerrainVertex};

const APP_SRC: &str = include_str!("../src/app.rs");
const HUD_SRC: &str = include_str!("../src/hud.rs");
const SKIN_SRC: &str = include_str!("../src/hud_skin.rs");
const REAL_MAP_SRC: &str = include_str!("../src/real_map.rs");
const MELEE_SRC: &str = include_str!("../examples/melee.rs");
/// 联机装配入口（原 `lan_melee` example 主体已抽到 lib，菜单入口共用）。
const LAN_LAUNCH_SRC: &str = include_str!("../src/melee/lan_launch.rs");

/// 相对 integration test crate 根定位仓库根目录。
fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// 皮肤接缝的单一判据：配置 → 装配 → 句柄保活 → egui 上传 → 绘制调用。
///
/// 任何一环被去掉都返回 false，是形态①改坏验红的共用判据。
fn skin_seam(app: &str, hud: &str, skin: &str, real_map: &str, melee: &str, lan: &str) -> bool {
    let inject = ".with_hud_skin_images(real_map.hud_skin_images)";
    app.contains("pub fn with_hud_skin_images")
        && app.contains("hud_skin_handles")
        && app.contains("load_texture(")
        && app.contains("upload_hud_skin_textures()")
        && hud.contains("assets.skin")
        && hud.contains("pub struct HudSkinTextures")
        && skin.contains("HudSkinTextures")
        && skin.contains("painter.image(")
        && real_map.contains("ui_texture_dir")
        && real_map.contains("load_hud_skin_images")
        && real_map.contains("hud_skin_images")
        && melee.contains(inject)
        && lan.contains(inject)
}

/// 合成地形：4 顶点，不依赖本机导出资产。
fn synthetic_terrain() -> TerrainMesh {
    TerrainMesh {
        vertices: vec![
            TerrainVertex {
                position: [0.0, 0.0, 0.0],
                ..TerrainVertex::default()
            },
            TerrainVertex {
                position: [128.0, 12.0, 0.0],
                surface: 2.0,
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
    let driver = FixedStepClient::new(0x5eed, 0xC0FFEE, StaticWorld::default());
    ClientApp::new(driver, synthetic_terrain(), ModelLibrary::default(), 0)
}

/// 带选中单位与 Worker 命令卡的只读 HUD 模型（合成视图，不碰权威状态）。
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
    let snapshot = app.driver().sim().capture_snapshot();
    let selection: BTreeSet<u64> = [1u64].into_iter().collect();
    let events: Vec<Event> = Vec::new();
    let kinds: BTreeMap<u64, EntityKind> = [(1u64, EntityKind::Peasant)].into_iter().collect();
    let defs: BTreeMap<u64, u32> = [(1u64, HUMAN_PEASANT)].into_iter().collect();
    let mapper = app.screen_mapper();
    assert_eq!(mapper.width, 1280.0);
    HudModel::collect(&view, &snapshot, &selection, &events, &mapper, 1)
        .with_kinds(kinds)
        .with_entity_defs(defs)
        .with_catalog(CommandCatalog::standard())
}

/// 递归收集一帧 egui 输出的文本、矩形填充与贴图 mesh 的纹理 id。
fn collect_shapes(
    shapes: &[egui::epaint::ClippedShape],
) -> (
    Vec<String>,
    Vec<(egui::Rect, egui::Color32)>,
    Vec<egui::TextureId>,
) {
    fn visit(
        shape: &egui::Shape,
        texts: &mut Vec<String>,
        rects: &mut Vec<(egui::Rect, egui::Color32)>,
        images: &mut Vec<egui::TextureId>,
    ) {
        match shape {
            egui::Shape::Vec(children) => {
                for child in children {
                    visit(child, texts, rects, images);
                }
            }
            egui::Shape::Text(text) => texts.push(text.galley.text().to_string()),
            egui::Shape::Rect(rect) => rects.push((rect.rect, rect.fill)),
            egui::Shape::Mesh(mesh) => images.push(mesh.texture_id),
            _ => {}
        }
    }
    let mut texts = Vec::new();
    let mut rects = Vec::new();
    let mut images = Vec::new();
    for clipped in shapes {
        visit(&clipped.shape, &mut texts, &mut rects, &mut images);
    }
    (texts, rects, images)
}

/// 绘制一帧并立刻清理 egui 输出，返回收集到的形状证据。
fn draw_frame(
    ctx: &egui::Context,
    model: &HudModel,
    assets: HudAssets,
) -> (
    Vec<String>,
    Vec<(egui::Rect, egui::Color32)>,
    Vec<egui::TextureId>,
) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(1920.0, 1080.0),
        )),
        ..Default::default()
    };
    let output = ctx.run_pass(input, |ctx| {
        w3_client::draw(ctx, model, &ZH, assets);
    });
    let shapes = collect_shapes(&output.shapes);
    output.drop_without_applying_deltas();
    shapes
}

/// 在 CPU egui 上下文中注册各槽的合成贴图，返回句柄与对应的 id 集合。
/// 句柄由调用方保活，模拟 `ClientApp::hud_skin_handles` 的持有语义。
fn synthetic_skin_ids(ctx: &egui::Context) -> (Vec<egui::TextureHandle>, HudSkinTextures) {
    let mut handles = Vec::new();
    let mut ids = HudSkinTextures::default();
    for (index, (slot, _)) in HUD_SKIN_SLOTS.iter().enumerate() {
        let shade = (index * 17 + 40) as u8;
        let pixels: Vec<u8> = (0..16u8)
            .flat_map(|p| [shade, p.wrapping_mul(16), 255 - shade, 255])
            .collect();
        let image = egui::ColorImage::from_rgba_unmultiplied([4, 4], &pixels);
        let handle = ctx.load_texture(
            format!("w3_client_hud_skin_test_{slot}"),
            image,
            Default::default(),
        );
        assert!(ids.set(slot, handle.id()), "reason=slot_must_be_known");
        handles.push(handle);
    }
    (handles, ids)
}

/// 源码级接缝 + 形态①反例（CI 必跑，零资产也成立）。
#[test]
fn skin_seam_is_complete_and_defect_states_fail() {
    assert!(skin_seam(
        APP_SRC,
        HUD_SRC,
        SKIN_SRC,
        REAL_MAP_SRC,
        MELEE_SRC,
        LAN_LAUNCH_SRC
    ));
    let no_inject = MELEE_SRC.replace(".with_hud_skin_images(real_map.hud_skin_images)", "");
    assert_ne!(no_inject, MELEE_SRC, "替换必须真的改到源码");
    assert!(!skin_seam(
        APP_SRC,
        HUD_SRC,
        SKIN_SRC,
        REAL_MAP_SRC,
        &no_inject,
        LAN_LAUNCH_SRC
    ));
    let no_upload = APP_SRC.replace("load_texture(", "load_texture_DISABLED(");
    assert!(!skin_seam(
        &no_upload,
        HUD_SRC,
        SKIN_SRC,
        REAL_MAP_SRC,
        MELEE_SRC,
        LAN_LAUNCH_SRC
    ));
    let no_painter = SKIN_SRC.replace("painter.image(", "painter.image_DISABLED(");
    assert!(!skin_seam(
        APP_SRC,
        HUD_SRC,
        &no_painter,
        REAL_MAP_SRC,
        MELEE_SRC,
        LAN_LAUNCH_SRC
    ));
    // `HudAssets` 不再携带 TextureId 等价于丢弃 `assets.skin` 传递。
    let no_ids = HUD_SRC.replace("assets.skin", "HudSkinTextures::default()");
    assert!(!skin_seam(
        APP_SRC,
        &no_ids,
        SKIN_SRC,
        REAL_MAP_SRC,
        MELEE_SRC,
        LAN_LAUNCH_SRC
    ));
}

/// 配置键 / 槽位表契约：本机配置存在时新键仍须 `local_data/` 且无上游 token。
#[test]
fn ui_texture_config_key_and_slots_are_consistent() {
    let slots: BTreeSet<&str> = HUD_SKIN_SLOTS.iter().map(|(slot, _)| *slot).collect();
    assert_eq!(slots.len(), HUD_SKIN_SLOTS.len());
    assert_eq!(HUD_SKIN_SLOTS.len(), 31);
    assert!(
        HUD_SKIN_SLOTS
            .iter()
            .all(|(_, path)| !path.starts_with('/') && !path.contains(".."))
    );
    let root = workspace_root();
    let config = root.join("config.toml");
    if !config.exists() {
        eprintln!("skip=hud_skin_assets_regression reason=no_local_config");
        return;
    }
    let src = std::fs::read_to_string(&config).expect("config must be readable");
    assert!(
        src.contains("ui_texture_dir = \"local_data/textures/UI\""),
        "reason=ui_texture_dir_must_point_to_local_data"
    );
    let upstream = [
        "godot_warcraft3",
        "asset-converted",
        "slk-exported",
        "map-parsed",
    ];
    for line in src.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') || !trimmed.contains('=') {
            continue;
        }
        assert!(trimmed.contains("local_data/"), "reason=local_data_only");
        assert!(
            upstream.iter().all(|token| !trimmed.contains(token)),
            "reason=no_upstream_export_tokens"
        );
    }
    let paths = load_paths(&config).expect("config must parse");
    let dir = paths.ui_texture_dir.expect("ui_texture_dir must parse");
    assert!(dir.starts_with("local_data"));
    assert_eq!(dir, PathBuf::from("local_data/textures/UI"));
    // 反例：替换成上游导出目录即违反配置判据（形态①元断言）。
    assert!(
        !src.replace(
            "local_data/textures/UI",
            "C:/open_rts/godot_warcraft3/assets/UI"
        )
        .contains("ui_texture_dir = \"local_data/textures/UI\"")
    );
}

/// 本机真实 UI PNG：逐槽加载、像素非程序化色块、装配字段非空。
#[test]
fn local_ui_pngs_load_into_real_map_assembly() {
    let root = workspace_root();
    let config = root.join("config.toml");
    let ui_dir = root.join("local_data/textures/UI");
    if !config.exists() || !ui_dir.join("Console/Human/HumanUITile01.png").is_file() {
        eprintln!("skip=hud_skin_assets_regression reason=no_local_ui_export");
        return;
    }
    let images = load_hud_skin_images(&ui_dir);
    assert_eq!(
        images.len(),
        HUD_SKIN_SLOTS.len(),
        "reason=all_slots_loaded"
    );
    let tile = images.bottom_tile.as_ref().expect("bottom tile must load");
    assert_eq!((tile.width, tile.height), (512, 512));
    assert_eq!(tile.pixels.len(), 512 * 512 * 4);
    let mut colors = BTreeSet::new();
    for pixel in tile.pixels.chunks_exact(4) {
        colors.insert([pixel[0], pixel[1], pixel[2], pixel[3]]);
    }
    assert!(
        colors.len() > 200,
        "reason=stone_texture_not_procedural_color_block distinct={}",
        colors.len()
    );
    let mut ids = HudSkinTextures::default();
    for (index, (slot, _)) in HUD_SKIN_SLOTS.iter().enumerate() {
        assert!(
            images.get(slot).is_some(),
            "reason=slot_present slot={slot}"
        );
        assert!(ids.set(slot, egui::TextureId::User(index as u64)));
    }
    assert_eq!(ids.len(), HUD_SKIN_SLOTS.len());
    // 装配层字段：与可玩入口同一份 `assemble_with_assets` 的皮肤集合。
    let parsed_path = root.join("local_data/maps/echoisles");
    if !parsed_path.join("terrain-heightfield.yaml").is_file() {
        eprintln!("skip=hud_skin_assets_regression reason=no_local_map");
        return;
    }
    let parsed = w3_content::load_map(&parsed_path).expect("local map must load");
    let mut paths = load_paths(&config).expect("config must parse");
    paths.ui_texture_dir = Some(ui_dir);
    paths.map_dir = parsed_path.clone();
    for field in [
        &mut paths.tileset_table,
        &mut paths.minimap_image,
        &mut paths.tileset_dir,
        &mut paths.models_dir,
        &mut paths.slk_dir,
        &mut paths.water_texture,
    ] {
        if let Some(path) = field {
            if path.is_relative() {
                *path = root.join(&*path);
            }
        }
    }
    let map = w3_client::real_map::assemble_with_assets(&parsed, &paths)
        .expect("local assets must assemble");
    assert_eq!(map.hud_skin_images.len(), HUD_SKIN_SLOTS.len());
    assert_eq!(map.hud_skin_images, images);
}

/// `HudAssets` 保持 `Copy`，纹理 id 集合与装配槽位表一一对应。
#[test]
fn hud_assets_stay_copy_with_texture_ids() {
    let mut ids = HudSkinTextures::default();
    assert!(ids.is_empty());
    for (index, (slot, _)) in HUD_SKIN_SLOTS.iter().enumerate() {
        let id = egui::TextureId::User(index as u64);
        assert!(ids.set(slot, id));
        assert_eq!(ids.get(slot), Some(id));
    }
    assert_eq!(ids.len(), HUD_SKIN_SLOTS.len());
    assert!(!ids.set("unknown", egui::TextureId::User(99)));
    assert_eq!(ids.get("unknown"), None);
    let copied = ids;
    assert_eq!(copied, ids);
    let assets = HudAssets::text_only().with_skin(ids);
    let by_value: HudAssets = assets;
    assert_eq!(by_value.skin, ids);
    assert!(by_value.text_enabled);
    assert!(HudAssets::degraded().skin.is_empty());
}

/// CPU egui 一帧：皮肤 TextureId 真的出现在绘制形状里；无贴图时完全退化为
/// 程序化皮肤、文案与三区色块仍在；绘制前后权威哈希 / 快照版本不变。
#[test]
fn skinned_frame_emits_texture_shapes_and_degrades_cleanly() {
    let app = build_app();
    let model = selected_model(&app);
    let hash_before = app.driver().sim().compute_state_hash();
    let snapshot_version = app.driver().sim().capture_snapshot().version;

    let ctx = egui::Context::default();
    let (_handles, ids) = synthetic_skin_ids(&ctx);
    let (texts_skin, rects_skin, images_skin) =
        draw_frame(&ctx, &model, HudAssets::text_only().with_skin(ids));
    // 降级帧用全新上下文，避免 egui 跨帧持久状态让两帧文案数量不可比。
    let plain_ctx = egui::Context::default();
    let (texts_plain, rects_plain, images_plain) =
        draw_frame(&plain_ctx, &model, HudAssets::text_only());

    assert!(!texts_skin.is_empty(), "reason=labels_still_rendered");
    assert!(texts_skin.iter().any(|text| text == "Peasant"));
    assert!(texts_plain.iter().any(|text| text == "Peasant"));
    assert!(!rects_skin.is_empty() && !rects_plain.is_empty());
    let top = w3_client::viewport::ViewportLayout::new(1920.0, 1080.0).top_rect();
    let top_fills = |rects: &[(egui::Rect, egui::Color32)]| {
        rects
            .iter()
            .filter(|(rect, _)| top.contains_rect(*rect))
            .count()
    };
    // 无 PNG 时必须仍绘制资源单元和三个兜底图标，而非留下三个空格。
    assert!(top_fills(&rects_plain) >= 7);
    assert!(top_fills(&rects_plain) >= top_fills(&rects_skin) + 3);
    let seen: BTreeSet<egui::TextureId> = images_skin.into_iter().collect();
    for (slot, path) in HUD_SKIN_SLOTS {
        // 肖像框已在底栏图集中；未选分支的按钮图标由专门回归覆盖。
        if !matches!(slot, "mana_fill" | "portrait_mask")
            && !path.starts_with("ReplaceableTextures/")
        {
            assert!(
                seen.contains(&ids.get(slot).unwrap()),
                "reason=unused_hud_texture slot={slot}"
            );
        }
    }
    assert!(
        images_plain.is_empty(),
        "reason=no_texture_shapes_without_skin count={}",
        images_plain.len()
    );
    assert_eq!(app.driver().sim().compute_state_hash(), hash_before);
    assert_eq!(
        app.driver().sim().capture_snapshot().version,
        snapshot_version
    );
    assert_eq!(snapshot_version, SNAPSHOT_VERSION);
}

/// 两种比例下检查实际提交给 egui 的底栏网格，并点击右侧第四列和地图开孔。
#[test]
fn selected_portrait_and_command_use_their_exported_icons() {
    use w3_client::{ButtonDef, CardCommand, CardId, CommandCard};

    let mut model = selected_model(&build_app());
    model.command_card = Some(CommandCard::new(
        CardId::Worker,
        &[ButtonDef {
            def_id: 1,
            slot: 0,
            hotkey: 'M',
            command: CardCommand::MoveAim,
            label: "Move",
        }],
    ));
    for width in [1440.0, 1920.0] {
        let ctx = egui::Context::default();
        let (_handles, skin) = synthetic_skin_ids(&ctx);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(width, 1080.0),
            )),
            ..Default::default()
        };
        let output = ctx.run_pass(input, |ctx| {
            w3_client::draw(ctx, &model, &ZH, HudAssets::text_only().with_skin(skin));
        });
        let (_, _, textures) = collect_shapes(&output.shapes);
        output.drop_without_applying_deltas();
        assert!(
            !textures.contains(&skin.get("portrait_mask").expect("exported mask slot")),
            "console atlas already draws the portrait frame: width={width}"
        );
        for slot in ["icon_peasant", "icon_move"] {
            let id = skin.get(slot).expect("exported icon slot");
            assert!(
                textures.contains(&id),
                "reason=icon_not_drawn slot={slot} width={width}"
            );
        }
    }
}

#[test]
fn battle_overlay_is_clipped_at_hud_boundaries() {
    let mut model = selected_model(&build_app());
    model.units[0].screen = [260.0, 811.0];
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1440.0, 1080.0),
        )),
        ..Default::default()
    };
    let paint =
        |ctx: &egui::Context| w3_client::hud::draw(ctx, &model, &ZH, HudAssets::text_only());
    // Area 首帧测量不输出内容；在后续帧取实际绘制形状。
    ctx.run_pass(input.clone(), paint)
        .drop_without_applying_deltas();
    let output = ctx.run_pass(input, paint);
    let clip = output.shapes.iter().find_map(|shape| match &shape.shape {
        egui::Shape::Circle(circle) if circle.center == egui::pos2(260.0, 811.0) => {
            Some(shape.clip_rect)
        }
        _ => None,
    });
    output.drop_without_applying_deltas();
    let clip = clip.expect("battle marker shape");
    assert!(
        (clip.bottom() - 810.0).abs() < 0.01,
        "battle marker must not bleed into the console: bottom={}",
        clip.bottom()
    );
    assert!((clip.top() - 43.2).abs() < 0.01);
}

#[test]
fn console_tiles_share_seams_and_click_targets_at_both_aspects() {
    use egui::{Event, Modifiers, PointerButton, Pos2, Rect, pos2};
    use w3_client::hud::draw_with_minimap;
    use w3_client::{ButtonDef, CardCommand, CardId, CommandCard};

    let mut model = selected_model(&build_app());
    model.command_card = Some(CommandCard::new(
        CardId::Main,
        &[ButtonDef {
            def_id: 1,
            slot: 3,
            hotkey: 'A',
            command: CardCommand::AttackAim,
            label: "Attack",
        }],
    ));
    for width in [1920.0, 1440.0] {
        let ctx = egui::Context::default();
        let (_handles, skin) = synthetic_skin_ids(&ctx);
        let assets = HudAssets::text_only().with_skin(skin);
        let screen = Rect::from_min_max(Pos2::ZERO, pos2(width, 1080.0));
        let frame = |events| egui::RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        };
        let output = ctx.run_pass(frame(vec![]), |ctx| {
            draw_with_minimap(ctx, &model, &ZH, assets);
        });
        let mut tiles = output
            .shapes
            .iter()
            .filter_map(|shape| {
                let egui::Shape::Mesh(mesh) = &shape.shape else {
                    return None;
                };
                let rect = mesh.calc_bounds();
                let ids = [
                    skin.bottom_tile,
                    skin.portrait_tile,
                    skin.command_tile,
                    skin.strip_tile,
                ];
                (rect.bottom() > 1000.0 && ids.contains(&Some(mesh.texture_id))).then(|| {
                    let uv =
                        Rect::from_points(&mesh.vertices.iter().map(|v| v.uv).collect::<Vec<_>>());
                    (rect, uv, mesh.texture_id)
                })
            })
            .collect::<Vec<_>>();
        tiles.sort_by(|a, b| a.0.left().total_cmp(&b.0.left()));
        assert_eq!(tiles.len(), 5, "reason=console_tile_strips width={width}");
        assert_eq!(tiles[0].0.left(), 0.0);
        assert_eq!(tiles[4].0.right(), width);
        for (rect, uv, _) in &tiles {
            assert_eq!((rect.top(), rect.bottom()), (810.0, 1080.0));
            assert_eq!((uv.top(), uv.bottom()), (184.0 / 512.0, 1.0));
        }
        for pair in tiles.windows(2) {
            assert_eq!(pair[0].0.right(), pair[1].0.left());
        }
        assert_eq!(tiles[1].2, tiles[2].2);
        assert_eq!(tiles[1].1.right(), tiles[2].1.left());
        output.drop_without_applying_deltas();

        let rect = tiles[0].0;
        let map_center = pos2(rect.left() + rect.width() * 157.5 / 512.0, 954.05);
        let right = tiles[4].0;
        let command_center = pos2(right.left() + right.width() * 0.16, 893.14);
        let click = |point| {
            let mut result = Default::default();
            for pressed in [true, false] {
                let events = vec![
                    Event::PointerMoved(point),
                    Event::PointerButton {
                        pos: point,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ];
                ctx.run_pass(frame(events), |ctx| {
                    result = draw_with_minimap(ctx, &model, &ZH, assets);
                })
                .drop_without_applying_deltas();
            }
            result
        };
        let [nx, ny] = click(map_center)
            .minimap_click
            .expect("minimap opening accepts click");
        assert!((nx - 0.5).abs() < 0.002 && (ny - 0.5).abs() < 0.002);
        assert_eq!(click(command_center).command_hotkey, Some('A'));
        assert_eq!(
            click(pos2(command_center.x, command_center.y + 72.0)).command_hotkey,
            None
        );
    }
}
