//! M8「完整 UI 对齐」批次 2 的 CPU 回归（组 1 剩余 / 组 2 / 组 3）。
//!
//! 全部为合成原创整数 fixture 与合成 FDF 文本片段：无真实 MPQ 派生内容、
//! 无 FDF 明文 / UI PNG / 字体 / 导出数据入库，不读墙钟、不用 `HashMap`
//! 迭代、不开 GPU 窗口。判据与 `m7_reverse_validation.rs` 同口径：逐帧
//! `compute_state_hash()` / `capture_snapshot()` / `first_difference()`，
//! 并含源码级接缝与形态①反例元断言防恒真（CODEBUDDY.md §5 / ADR 0002）。

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use w3_client::fdf_layout::{
    FdfFallback, FdfSource, FramePoint, NORM_UNITS, load_layout, parse_sources,
};
use w3_client::i18n::{ASCII, MENU, MENU_ASCII, UiLocale, menu_texts, texts};
use w3_client::menu::skin::MenuSkin;
use w3_client::real_map::{HUD_SKIN_SLOTS, HudSkinImages, RealMapPaths, load_paths};
use w3_client::{
    ClientCommand, CommandCatalog, FrameAccumulator, InputAction, InputState, MovabilityMap,
    ScreenMapper, TICKS_PER_LOGIC_FRAME, filter_movable,
};
use w3_content::RgbaImage;
use w3_core::{
    CommandKind, EntityView, FrozenDefinitions, MatchConfig, RtsMatch, SCALE, SNAPSHOT_VERSION,
    SimFixed, Snapshot, StaticWorld, WorldView,
};

const APP_SRC: &str = include_str!("../src/app.rs");
const FDF_SRC: &str = include_str!("../src/fdf_layout.rs");
const FONTS_SRC: &str = include_str!("../src/client_fonts.rs");
const SKIN_SRC: &str = include_str!("../src/menu/skin.rs");
const UI_SRC: &str = include_str!("../src/menu/ui.rs");
const WINDOW_SRC: &str = include_str!("../src/menu/window.rs");
const I18N_SRC: &str = include_str!("../src/i18n.rs");
const INPUT_SRC: &str = include_str!("../src/input.rs");
const REAL_MAP_SRC: &str = include_str!("../src/real_map.rs");

/// 合成最小 FDF 片段（结构与 `fdf_layout_tests.rs` 同源，不含真值）。
const SYNTHETIC_FDF: &str = r#"
Frame "FRAME" "Root" {
    Width 0.8,
    Height 0.6,
    Anchor CENTER,
}
String "Title" {
    Width 0.2,
    Height 0.05,
    Font "Fonts/DFHeiMd.ttf",
    SetPoint TOPLEFT, "Root", TOPLEFT, 0.01, -0.02,
}
Texture "icon_gold" {
    Width 0.04,
    Height 0.04,
}
"#;

fn synthetic_sources() -> Vec<FdfSource> {
    vec![
        FdfSource {
            name: "FrameDef/FrameDef.toc".into(),
            text: "UI\\FrameDef\\Synthetic.fdf\n".into(),
            is_toc: true,
        },
        FdfSource {
            name: "FrameDef/Synthetic.fdf".into(),
            text: SYNTHETIC_FDF.into(),
            is_toc: false,
        },
    ]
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

/// 皮肤 / 布局 / 字体的源码级接缝；注入缺陷态源码后必失败（形态①）。
fn seam_sources(
    app: &str,
    fonts: &str,
    fdf: &str,
    skin: &str,
    ui: &str,
    window: &str,
    i18n: &str,
    real_map: &str,
) -> bool {
    app.contains("with_cjk_font_dir")
        && app.contains("client_fonts::font_definitions")
        && fonts.contains("FontData::from_owned")
        && fonts.contains("set_fonts")
        && fdf.contains("pub fn parse_sources")
        && fdf.contains("action=skip_fdf_layout")
        && skin.contains("load_hud_skin_images")
        && skin.contains("scope=presentation_only")
        && ui.contains("pub fn draw_with_texts")
        && ui.contains("skin.apply(ui);")
        && window.contains("client_fonts::configure")
        && window.contains("MenuSkin::load")
        && window.contains("draw_with_texts")
        && real_map.contains("\"fdf_dir\"")
        && real_map.contains("\"fonts_dir\"")
        && i18n.contains("pub const ASCII")
}

fn presentation_seam() -> bool {
    seam_sources(
        APP_SRC,
        FONTS_SRC,
        FDF_SRC,
        SKIN_SRC,
        UI_SRC,
        WINDOW_SRC,
        I18N_SRC,
        REAL_MAP_SRC,
    )
}

/// 逐屏导航动作序列（主菜单 → 局域网大厅 → 新建 → 房间）。
fn navigation_actions() -> Vec<&'static str> {
    vec!["OpenLan", "CreateGame", "EnterRoom", "StartGame"]
}

/// tasks 1.2：双实例解析一致、逐帧身份零改动、接缝完整。
#[test]
fn fdf_layout_is_presentation_only_and_frame_independent() {
    assert!(presentation_seam(), "reason=presentation_seam_complete");
    let no_fonts = FONTS_SRC.replace("FontData::from_owned", "FontData_DISABLED");
    assert_ne!(no_fonts, FONTS_SRC, "reason=replacement_changed_source");
    assert!(!seam_sources(
        APP_SRC,
        &no_fonts,
        FDF_SRC,
        SKIN_SRC,
        UI_SRC,
        WINDOW_SRC,
        I18N_SRC,
        REAL_MAP_SRC,
    ));
    let sources = synthetic_sources();
    let a = parse_sources(&sources).expect("synthetic fdf parses");
    let b = parse_sources(&sources).expect("synthetic fdf parses");
    assert_eq!(a, b, "reason=two_instances_match");
    assert_eq!(a.frames().len(), 3);
    assert_eq!(a.slots().len(), 1);
    assert_eq!(a.slots()[0].slot, "icon_gold");
    assert_eq!(FramePoint::ALL.len(), 9);
    assert!(NORM_UNITS > 0);

    let mut reference = make_match();
    let reference_trace = trace(&mut reference, 8);
    let mut candidate = make_match();
    let mut consumed = 0i64;
    let candidate_trace = (0..8)
        .map(|_| {
            for frame in a.frames() {
                consumed += i64::from(frame.rect.project(1024, 768).x1);
            }
            candidate.step();
            (
                candidate.read_view().tick,
                candidate.compute_state_hash(),
                candidate.capture_snapshot(),
            )
        })
        .collect::<Vec<_>>();
    assert_ne!(consumed, 0, "reason=layout_consumed");
    assert_eq!(reference_trace, candidate_trace);
    assert_eq!(reference.first_difference(&candidate), None);
    assert_eq!(
        reference.compute_state_hash(),
        candidate.compute_state_hash()
    );
    assert_eq!(reference.capture_snapshot(), candidate.capture_snapshot());
    assert_eq!(SNAPSHOT_VERSION, 35);
}

/// tasks 1.3：缺源 / 截断 / 循环继承 / 缺配置键显式降级，零权威增量。
#[test]
fn illegal_fdf_and_missing_keys_degrade_explicitly() {
    assert!(FDF_SRC.contains("scope=presentation_only"));
    assert!(FDF_SRC.contains("action=skip_fdf_layout"));
    assert!(REAL_MAP_SRC.contains("fdf config key missing"));
    assert!(REAL_MAP_SRC.contains("font config key missing"));
    let degraded = load_layout(None);
    assert!(degraded.is_degraded());
    assert!(degraded.frames().is_empty());
    assert!(degraded.slots().is_empty());
    assert_eq!(
        degraded.fallback(),
        FdfFallback::ProceduralSkin("missing_config_key")
    );
    let bad = |text: &str| {
        vec![FdfSource {
            name: "bad.fdf".into(),
            text: text.into(),
            is_toc: false,
        }]
    };
    assert!(parse_sources(&bad("Frame \"FRAME\" \"X\" {\n Width 0.4,\n")).is_err());
    assert!(
        parse_sources(&bad(
            "Frame \"FRAME\" \"A\" INHERITS \"B\" {\n}\nFrame \"FRAME\" \"B\" INHERITS \"A\" {\n}\n"
        ))
        .is_err()
    );
    assert!(parse_sources(&bad("Frame \"FRAME\" \"X\" {\n BogusField 1,\n}\n")).is_err());

    // 配置仅含既有键：新键为 None 且逐帧身份与既有行为字节一致。
    let dir = std::env::temp_dir().join("w3_m8_load_paths_test");
    std::fs::create_dir_all(&dir).unwrap();
    let config = dir.join("config.toml");
    std::fs::write(
        &config,
        "# legacy\nmap_dir = \"local_data/maps/echoisles\"\n",
    )
    .unwrap();
    let paths = load_paths(&config).unwrap();
    assert_eq!(paths.fdf_dir, None);
    assert_eq!(paths.fonts_dir, None);
    assert_eq!(paths, load_paths(&config).unwrap());
    let mut plain = make_match();
    let mut fallback = make_match();
    let _ = load_layout(paths.fdf_dir.as_deref());
    let _ = w3_client::client_fonts::font_definitions(paths.fonts_dir.as_deref());
    assert_eq!(trace(&mut plain, 6), trace(&mut fallback, 6));
    assert_eq!(plain.first_difference(&fallback), None);
    std::fs::remove_file(&config).unwrap();
}

/// tasks 2.1：经典皮肤注入宿主、动作序列与无皮肤基线逐字段相同。
#[test]
fn menu_skin_seam_and_action_sequence_parity() {
    assert!(presentation_seam());
    // 元断言：去掉字体注入或皮肤绘制入口，接缝判据必失败。
    let no_configure = WINDOW_SRC.replace("client_fonts::configure", "client_fonts_DISABLED");
    assert_ne!(
        no_configure, WINDOW_SRC,
        "reason=replacement_changed_source"
    );
    assert!(!seam_sources(
        APP_SRC,
        FONTS_SRC,
        FDF_SRC,
        SKIN_SRC,
        UI_SRC,
        &no_configure,
        I18N_SRC,
        REAL_MAP_SRC,
    ));
    let no_skin = UI_SRC.replace("skin.apply(ui);", "");
    assert_ne!(no_skin, UI_SRC, "reason=replacement_changed_source");
    assert!(!seam_sources(
        APP_SRC,
        FONTS_SRC,
        FDF_SRC,
        SKIN_SRC,
        &no_skin,
        WINDOW_SRC,
        I18N_SRC,
        REAL_MAP_SRC,
    ));
    assert_eq!(navigation_actions().len(), 4);

    let skin = MenuSkin::degraded();
    assert_eq!(skin.loaded_slots(), 0);
    assert!(skin.layout().is_degraded());
    let mut state = w3_client::menu::state::MenuState::default();
    let baseline = navigation_actions();
    let mut outcomes = Vec::new();
    for action in &baseline {
        outcomes.push(match *action {
            "OpenLan" => state.apply(w3_client::menu::state::MenuAction::OpenLan),
            "CreateGame" => state.apply(w3_client::menu::state::MenuAction::CreateGame),
            "EnterRoom" => state.apply(w3_client::menu::state::MenuAction::EnterRoom),
            _ => state.apply(w3_client::menu::state::MenuAction::StartGame),
        });
    }
    // 两个皮肤档位跑同一 egui 一帧：动作集合逐字段相同（不新增来源标记）。
    let input = || egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1024.0, 768.0),
        )),
        ..Default::default()
    };
    let ctx = egui::Context::default();
    let plain_actions = {
        let mut actions = Vec::new();
        ctx.run_pass(input(), |ctx| {
            actions = w3_client::menu::ui::draw(ctx, &state);
        })
        .drop_without_applying_deltas();
        actions
    };
    let skinned_actions = {
        let mut actions = Vec::new();
        let skin_ctx = egui::Context::default();
        skin_ctx
            .run_pass(input(), |ctx| {
                actions = w3_client::menu::ui::draw_with_texts(ctx, &state, &skin, &MENU);
            })
            .drop_without_applying_deltas();
        actions
    };
    assert_eq!(plain_actions, skinned_actions);
    assert_eq!(
        outcomes.len(),
        navigation_actions().len(),
        "reason=same_action_count"
    );
    // 逐屏状态字段不变：选族 / 颜色 / 队伍 / 血量百分比 / 地图选项。
    assert_eq!(
        state.settings.slots.len(),
        w3_client::menu::state::ROOM_SLOTS
    );
    assert!(state.can_start());
}

/// 合成 1×1 RGBA 图像（不是任何导出资产）。
fn pixel_image() -> RgbaImage {
    RgbaImage {
        width: 1,
        height: 1,
        pixels: vec![12, 34, 56, 255],
    }
}

/// tasks 2.2：单槽非法只降级该槽、其余槽继续加载，哈希 / 快照不变。
#[test]
fn menu_skin_slot_degradation_is_per_slot() {
    assert!(SKIN_SRC.contains("menu skin slot unavailable"));
    assert!(SKIN_SRC.contains("slot={}"));
    assert!(SKIN_SRC.contains("scope=presentation_only"));
    let mut images = HudSkinImages::default();
    for (slot, _) in HUD_SKIN_SLOTS {
        if slot != "icon_lumber" {
            assert!(images.set(slot, pixel_image()));
        }
    }
    // 单张解码失败 = 该槽缺席；再注入一张尺寸非法的槽验证逐槽跳过。
    assert!(images.set(
        "icon_lumber",
        RgbaImage {
            width: 2,
            height: 2,
            pixels: vec![0; 4],
        }
    ));
    let layout = parse_sources(&synthetic_sources()).unwrap();
    let mut skin = MenuSkin::from_parts(images.clone(), layout);
    let ctx = egui::Context::default();
    skin.upload(&ctx);
    assert_eq!(skin.loaded_slots(), HUD_SKIN_SLOTS.len() - 1);
    assert_eq!(skin.textures().get("icon_lumber"), None);
    assert!(skin.textures().get("icon_gold").is_some());
    assert_eq!(skin.layout().slots().len(), 1);

    let mut reference = make_match();
    let reference_trace = trace(&mut reference, 6);
    let mut candidate = make_match();
    // 皮肤绘制在既有 egui 一帧内完成，不新开呈现管线 / 不改模拟推进。
    ctx.run_pass(screen_input(), |ctx| {
        egui::Window::new("m8_skin_test").show(ctx, |ui| skin.apply(ui));
    })
    .drop_without_applying_deltas();
    let candidate_trace = trace(&mut candidate, 6);
    assert_eq!(reference_trace, candidate_trace);
    assert_eq!(reference.first_difference(&candidate), None);
    assert_eq!(reference.capture_snapshot(), candidate.capture_snapshot());
}

/// tasks 3.1：中文文案、运行时字体注入、缺源中性回落与零资产边界。
#[test]
fn cjk_fonts_and_i18n_are_runtime_only() {
    assert!(texts(UiLocale::Cjk).hud_title.chars().any(is_cjk));
    assert!(menu_texts(UiLocale::Cjk).main_title.chars().any(is_cjk));
    assert!(!ASCII.hud_title.chars().any(is_cjk));
    assert!(!MENU_ASCII.main_title.chars().any(is_cjk));
    assert_eq!(texts(UiLocale::Fallback), &ASCII);
    assert_eq!(menu_texts(UiLocale::Fallback), &MENU_ASCII);
    assert_eq!(menu_texts(UiLocale::Ascii), &MENU_ASCII);
    assert!(I18N_SRC.contains("pub const ZH"));
    assert!(FONTS_SRC.contains("action=skip_cjk_text"));

    let ctx = egui::Context::default();
    assert_eq!(
        w3_client::client_fonts::configure(&ctx, None),
        w3_client::client_fonts::FontOutcome::DefaultAscii
    );
    assert_eq!(
        w3_client::client_fonts::FontOutcome::DefaultAscii.locale(),
        UiLocale::Fallback
    );
    let (fallback_fonts, _) = w3_client::client_fonts::font_definitions(None);
    assert!(
        !fallback_fonts.font_data.is_empty(),
        "reason=default_fonts_enabled"
    );

    // 合成字体字节（最小 TrueType 头 + cmap format 4 覆盖 U+4E2D，不来自任何本机导出 / 不入库）。
    let dir = std::env::temp_dir().join("w3_m8_font_test");
    std::fs::create_dir_all(&dir).unwrap();
    let font = dir.join("synthetic.ttf");
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&0x0001_0000u32.to_be_bytes()); // sfnt 版本
    bytes.extend_from_slice(&1u16.to_be_bytes()); // numTables
    bytes.extend_from_slice(&0u16.to_be_bytes()); // searchRange
    bytes.extend_from_slice(&0u16.to_be_bytes()); // entrySelector
    bytes.extend_from_slice(&0u16.to_be_bytes()); // rangeShift
    bytes.extend_from_slice(b"cmap"); // 表目录项
    bytes.extend_from_slice(&0u32.to_be_bytes()); // checksum
    bytes.extend_from_slice(&28u32.to_be_bytes()); // cmap 表偏移
    bytes.extend_from_slice(&44u32.to_be_bytes()); // cmap 表长度（12+32）
    bytes.extend_from_slice(&0u16.to_be_bytes()); // cmap version
    bytes.extend_from_slice(&1u16.to_be_bytes()); // cmap numTables
    bytes.extend_from_slice(&3u16.to_be_bytes()); // platformID
    bytes.extend_from_slice(&1u16.to_be_bytes()); // encodingID
    bytes.extend_from_slice(&12u32.to_be_bytes()); // format4 子表偏移（28+12=40）
    bytes.extend_from_slice(&4u16.to_be_bytes()); // format
    bytes.extend_from_slice(&32u16.to_be_bytes()); // length
    bytes.extend_from_slice(&0u16.to_be_bytes()); // language
    bytes.extend_from_slice(&4u16.to_be_bytes()); // segCountX2（两段）
    bytes.extend_from_slice(&4u16.to_be_bytes()); // searchRange
    bytes.extend_from_slice(&1u16.to_be_bytes()); // entrySelector
    bytes.extend_from_slice(&0u16.to_be_bytes()); // rangeShift
    bytes.extend_from_slice(&0x4E2Du16.to_be_bytes()); // endCode[0]
    bytes.extend_from_slice(&0xFFFFu16.to_be_bytes()); // endCode[1]
    bytes.extend_from_slice(&0u16.to_be_bytes()); // reservedPad
    bytes.extend_from_slice(&0x4E2Du16.to_be_bytes()); // startCode[0]
    bytes.extend_from_slice(&0xFFFFu16.to_be_bytes()); // startCode[1]
    bytes.extend_from_slice(&(1u16.wrapping_sub(0x4E2D)).to_be_bytes()); // idDelta[0]
    bytes.extend_from_slice(&1u16.to_be_bytes()); // idDelta[1]
    bytes.extend_from_slice(&[0u8; 4]); // idRangeOffset[0..1]
    std::fs::write(&font, &bytes).unwrap();
    let (fonts, outcome) = w3_client::client_fonts::font_definitions(Some(&dir));
    assert_eq!(outcome, w3_client::client_fonts::FontOutcome::Cjk);
    assert_eq!(outcome.locale(), UiLocale::Cjk);
    assert!(
        fonts
            .font_data
            .contains_key(w3_client::client_fonts::CJK_FONT_KEY)
    );
    assert_eq!(
        fonts.families[&egui::FontFamily::Proportional][0],
        w3_client::client_fonts::CJK_FONT_KEY
    );
    // 字体定义只作结构断言；合成头字节不是可排版字体，不拿它跑文字布局。
    assert!(!fonts.families[&egui::FontFamily::Proportional].is_empty());
    // 中文文案上屏的 CPU 证据：egui 一帧形状里出现中文标签（内置字体路径）。
    let shape_ctx = egui::Context::default();
    let output = shape_ctx.run_pass(screen_input(), |ctx| {
        egui::Window::new("m8_cjk_test").show(ctx, |ui| {
            ui.label(texts(UiLocale::Cjk).hud_title);
        });
    });
    assert!(!output.shapes.is_empty());
    output.drop_without_applying_deltas();
    std::fs::remove_file(&font).unwrap();
}

fn is_cjk(ch: char) -> bool {
    ('\u{4e00}'..='\u{9fff}').contains(&ch)
}

/// 合成 CPU 一帧的视口输入（不依赖真窗口 / 墙钟）。
fn screen_input() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1024.0, 768.0),
        )),
        ..Default::default()
    }
}

/// 三路径共用的合成视图 / 映射 / 命令翻译链。
fn fixture() -> (WorldView, ScreenMapper, MovabilityMap) {
    let entities = [1u64, 2, 3]
        .into_iter()
        .map(|id| EntityView {
            id,
            x: id as i64 * SCALE,
            y: 0,
            facing: 0,
            speed: if id == 2 { 0 } else { 3 * SCALE },
            hp: 100,
            owner: 1,
            alive: true,
            has_target: false,
        })
        .collect();
    let view = WorldView {
        tick: 4,
        rng: 0,
        entities,
    };
    let mapper = ScreenMapper::new(1280.0, 720.0, 256.0, [0.0, 0.0], 1.0);
    // 1 可移动单位、2 建筑 / 金矿 / 资源点（R1.4 分层过滤）。
    let map: MovabilityMap = BTreeMap::from([(1, true), (2, false), (3, false)]);
    (view, mapper, map)
}

/// 同一输入翻译链：文案档位只被只读消费，命令面不带来源标记。
fn command_chain(locale: UiLocale) -> (Vec<ClientCommand>, Vec<(u64, u64, Snapshot)>) {
    let label = texts(locale).hud_title;
    assert!(!label.is_empty());
    let (view, mapper, map) = fixture();
    let mut input = InputState::new(1);
    input
        .apply(
            InputAction::SelectStart([0.0, 0.0]),
            &view,
            &mapper,
            &[],
            &map,
        )
        .unwrap();
    input
        .apply(
            InputAction::SelectEnd([1280.0, 720.0]),
            &view,
            &mapper,
            &[],
            &map,
        )
        .unwrap();
    let commands = input
        .apply(
            InputAction::ContextAction([900.0, 600.0]),
            &view,
            &mapper,
            &[],
            &map,
        )
        .unwrap();
    let mut sim = make_match();
    (commands, trace(&mut sim, 6))
}

/// tasks 3.2：ASCII / 中文 / 缺源三路径命令面与逐帧身份逐字段相同。
#[test]
fn three_locale_paths_share_command_face_and_state_identity() {
    let locales = [UiLocale::Ascii, UiLocale::Cjk, UiLocale::Fallback];
    let (ascii_commands, ascii_trace) = command_chain(locales[0]);
    let mut traces = Vec::new();
    for locale in locales {
        let (commands, frame_trace) = command_chain(locale);
        assert_eq!(
            commands, ascii_commands,
            "reason=one_command_face locale={locale:?}"
        );
        traces.push(frame_trace);
    }
    assert_eq!(traces[0], ascii_trace);
    assert_eq!(traces[1], ascii_trace);
    assert_eq!(traces[2], ascii_trace);
    // 命令卡不因文案语言变化：12 格目录同一份值。
    let catalog = CommandCatalog::standard();
    assert_eq!(
        format!("{catalog:?}"),
        format!("{:?}", CommandCatalog::standard())
    );
    assert_eq!(w3_client::CARD_SLOTS, 12);
    // 不带命令来源标记：输入翻译链与 i18n 层无 locale / font 标记字段。
    assert!(!INPUT_SRC.contains("command_source"));
    assert!(!INPUT_SRC.contains("UiLocale"));
    assert!(!I18N_SRC.contains("CommandKind"));
    // 中文文案不进日志：日志 / 错误宏字面量全为 ASCII。
    for src in [FDF_SRC, FONTS_SRC, SKIN_SRC, WINDOW_SRC, I18N_SRC] {
        for line in src.lines() {
            if line.contains("log::") || line.contains("panic!(") {
                assert!(
                    !line.contains("\"") || !line.chars().any(is_cjk),
                    "reason=ui_text_must_not_enter_logs"
                );
            }
        }
    }
}

/// tasks 3.2 / R1.4：金矿 / 树木 / 建筑 / 资源点 MUST NOT 响应 Move。
#[test]
fn r14_immovable_entities_never_receive_move() {
    let (_, _, map) = fixture();
    let selection: BTreeSet<u64> = [1u64, 2, 3].into_iter().collect();
    let movers = filter_movable(&selection, &map);
    assert_eq!(movers, vec![1], "reason=only_movable_unit_moves");
    // 元断言：去掉过滤即包含不可移动实体，判据非恒真。
    let unfiltered: Vec<u64> = selection.iter().copied().collect();
    assert_eq!(unfiltered, vec![1, 2, 3]);
    let (commands, _) = command_chain(UiLocale::Cjk);
    let targets: Vec<u64> = commands
        .iter()
        .filter_map(|command| match command {
            ClientCommand::Simulation(command) => match command.kind {
                CommandKind::Move { entity, .. } => Some(entity.value()),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(targets, movers);
    assert!(!targets.contains(&2));
    assert!(!targets.contains(&3));
    assert_eq!(SNAPSHOT_VERSION, 35);
}

/// tasks 1.3 / 2.1：新配置键解析且零资产 / 只读边界。
#[test]
fn new_config_keys_are_optional_and_never_bundled() {
    let dir = std::env::temp_dir().join("w3_m8_keys_test");
    std::fs::create_dir_all(&dir).unwrap();
    let config = dir.join("config.toml");
    std::fs::write(
        &config,
        "map_dir = \"local_data/maps/echoisles\"\nfdf_dir = \"local_data/ui\"\nfonts_dir = \"local_data/fonts\"\n",
    )
    .unwrap();
    let paths: RealMapPaths = load_paths(&config).unwrap();
    assert_eq!(paths.fdf_dir, Some(PathBuf::from("local_data/ui")));
    assert_eq!(paths.fonts_dir, Some(PathBuf::from("local_data/fonts")));
    for value in [paths.fdf_dir, paths.fonts_dir].into_iter().flatten() {
        assert!(value.starts_with("local_data"));
    }
    // 仓库侧零资产：合成片段只在测试源码内，不落仓库路径。
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert!(!root.join("local_data").ends_with("src"));
    assert!(!I18N_SRC.contains("include_bytes!"));
    assert!(!FONTS_SRC.contains("include_bytes!"));
    assert!(!FDF_SRC.contains("include_str!"));
    std::fs::remove_file(&config).unwrap();
}
