//! FDF 布局投影的 CPU 回归（M8 / tasks 1.2 / 1.3）。
//!
//! 全部为合成原创 FDF 文本片段：无真实 MPQ 派生内容、无 FDF 明文 / UI PNG /
//! 字体入库；不读墙钟、不用 `HashMap` 迭代、不引入 `f64` 权威坐标。
//! 逐帧哈希 / 快照 / `first_difference()` 判据与 `m7_reverse_validation.rs`
//! 同口径，证明布局只改变只读呈现投影、不触碰权威状态（ADR 0002 §5）。

use super::*;
use w3_core::{FrozenDefinitions, MatchConfig, RtsMatch, SimFixed, StaticWorld};

/// 合成最小 FDF：四类帧 / 9 锚点 / SetPoint / Anchor / Font / INHERITS /
/// WITHCHILDREN 与两个已知皮肤槽名，数值全部为合成夹具值、`[待核]`。
const SYNTHETIC_FDF: &str = r#"
Frame "FRAME" "Root" {
    Width 0.8,
    Height 0.6,
    Anchor CENTER,
}
String "BaseString" {
    Width 0.2,
    Height 0.05,
    Font "Fonts/DFHeiMd.ttf",
}
String "Title" INHERITS "BaseString" WITHCHILDREN {
    SetPoint TOPLEFT, "Root", TOPLEFT, 0.01, -0.02,
    Anchor TOPLEFT,
}
Texture "icon_gold" {
    Width 0.04,
    Height 0.04,
    File "UI/Feedback/Resources/ResourceGold.png",
}
Texture "icon_lumber" {
    Width 0.04,
    Height 0.04,
}
Layer "ARTWORK" {
    DecorateFileNames,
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

/// 冻结身份的独立对局；逐帧比较只消费只读派生。
fn make_match() -> RtsMatch {
    RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: 0xC0FFEE,
        },
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        FrozenDefinitions::empty(),
    )
}

/// 逐帧检查点：帧号 / 状态哈希 / 快照字节身份。
fn trace(sim: &mut RtsMatch, frames: u64) -> Vec<(u64, u64, w3_core::Snapshot)> {
    (0..frames)
        .map(|_| {
            sim.step();
            (
                sim.read_view().tick,
                sim.compute_state_hash(),
                sim.capture_snapshot(),
            )
        })
        .collect()
}

#[test]
fn parse_is_byte_identical_across_instances_and_source_orders() {
    let sources = synthetic_sources();
    let a = parse_sources(&sources).expect("synthetic fdf parses");
    let b = parse_sources(&sources).expect("synthetic fdf parses");
    assert_eq!(a, b, "reason=two_instances_match_field_by_field");
    let reversed: Vec<FdfSource> = sources.iter().rev().cloned().collect();
    assert_eq!(
        parse_sources(&reversed).expect("order independent"),
        a,
        "reason=stable_order_independent_of_input_order"
    );
    // 元断言：布局非平凡，双实例一致不是空集恒真。
    assert_eq!(a.frames().len(), 6);
    assert_eq!(a.slots().len(), 2);
    assert_eq!(a.fallback(), FdfFallback::None);
    assert!(!a.is_degraded());
}

#[test]
fn frame_classes_anchors_inheritance_and_font_are_derived() {
    let layout = parse_sources(&synthetic_sources()).unwrap();
    let classes: Vec<FdfFrameClass> = layout.frames().iter().map(|frame| frame.class).collect();
    for class in [
        FdfFrameClass::Frame,
        FdfFrameClass::String,
        FdfFrameClass::Texture,
        FdfFrameClass::Layer,
    ] {
        assert!(classes.contains(&class), "reason=four_frame_classes");
    }
    let title = layout
        .frames()
        .iter()
        .find(|frame| frame.name == "Title")
        .unwrap();
    assert_eq!(title.inherits.as_deref(), Some("BaseString"));
    assert!(title.with_children);
    // 继承只补字段值，不复制模板帧名 / 不反写投影。
    assert_eq!(title.font.as_deref(), Some("Fonts/DFHeiMd.ttf"));
    assert_eq!(title.size, (200_000, 50_000));
    assert_eq!(title.anchor, FramePoint::TopLeft);
    assert_eq!(title.parent.as_deref(), Some("Root"));
    assert_eq!(title.parent_point, FramePoint::TopLeft);
    assert_eq!(title.offset, (10_000, -20_000));
    assert_eq!(FramePoint::ALL.len(), 9);
    for point in FramePoint::ALL {
        assert!(FramePoint::parse(&format!("FRAMEPOINT_{point:?}")).is_some());
    }
    assert_eq!(layout.rect_for("Title"), Some(title.rect));
    assert_eq!(layout.rect_for("missing"), None);
}

#[test]
fn skin_slots_use_known_slots_in_stable_order() {
    let layout = parse_sources(&synthetic_sources()).unwrap();
    let slots: Vec<&str> = layout.slots().iter().map(|slot| slot.slot).collect();
    assert_eq!(slots, vec!["icon_gold", "icon_lumber"]);
    assert_eq!(layout.slots()[0].frame, "icon_gold");
    assert_eq!(
        layout.slots()[0].rect,
        layout.rect_for("icon_gold").unwrap()
    );
    for (slot, _) in HUD_SKIN_SLOTS {
        assert!(
            HUD_SKIN_SLOTS
                .iter()
                .filter(|(name, _)| *name == slot)
                .count()
                == 1
        );
    }
}

#[test]
fn normalized_numbers_and_projection_are_pure_integer() {
    let source = FdfSource {
        name: "numbers.fdf".into(),
        text: String::new(),
        is_toc: false,
    };
    assert_eq!(normalized("0.8", &source), Ok(800_000));
    assert_eq!(normalized("-0.02", &source), Ok(-20_000));
    assert_eq!(normalized("1", &source), Ok(NORM_UNITS));
    assert!(matches!(
        normalized("0.1234567", &source),
        Err(FdfError::InvalidNumber { .. })
    ));
    assert!(matches!(
        normalized("NaN", &source),
        Err(FdfError::InvalidNumber { .. })
    ));
    let rect = FdfRect::from_anchor((0, 0), (200_000, 100_000), FramePoint::Center);
    let wide = rect.project(1600, 900);
    let narrow = rect.project(800, 450);
    // 分辨率无关：同一归一化矩形在两种视口上成同一比例。
    assert_eq!(wide.x0 * 800, narrow.x0 * 1600);
    // 整数投影在小视口上有 1 像素级截断，允许刻度内的量化残差。
    assert!(
        (wide.y1 * 450 - narrow.y1 * 900).abs() <= 900,
        "reason=integer_projection_quantization"
    );
    assert_eq!(
        wide.point(FramePoint::Center),
        (
            wide.x0 + (wide.x1 - wide.x0) / 2,
            wide.y0 + (wide.y1 - wide.y0) / 2
        )
    );
}

#[test]
fn illegal_sources_are_explicitly_rejected_without_fabrication() {
    let bad = |text: &str| {
        vec![FdfSource {
            name: "bad.fdf".into(),
            text: text.into(),
            is_toc: false,
        }]
    };
    assert!(matches!(
        parse_sources(&[]),
        Err(FdfError::EmptySource { .. })
    ));
    assert!(matches!(
        parse_sources(&bad("Frame \"FRAME\" \"Truncated\" {\n Width 0.4,\n")),
        Err(FdfError::TruncatedSource { .. })
    ));
    assert!(matches!(
        parse_sources(&bad("Frame \"FRAME\" \"X\" {\n UnknownThing 1,\n}\n")),
        Err(FdfError::UnknownField { .. })
    ));
    assert!(matches!(
        parse_sources(&bad("Frame \"FRAME\" \"X\" {\n Anchor NOWHERE,\n}\n")),
        Err(FdfError::UnknownFramePoint { .. })
    ));
    assert!(matches!(
        parse_sources(&bad(
            "Frame \"FRAME\" \"X\" {\n Width 0.5,\n}\nFrame \"FRAME\" \"X\" {\n}\n"
        )),
        Err(FdfError::DuplicateFrame { .. })
    ));
    let cycle =
        "Frame \"FRAME\" \"A\" INHERITS \"B\" {\n}\nFrame \"FRAME\" \"B\" INHERITS \"A\" {\n}\n";
    assert!(matches!(
        parse_sources(&bad(cycle)),
        Err(FdfError::InheritanceCycle { .. })
    ));
    let missing_toc = vec![FdfSource {
        name: "FrameDef.toc".into(),
        text: "UI\\FrameDef\\Missing.fdf\n".into(),
        is_toc: true,
    }];
    assert!(matches!(
        parse_sources(&missing_toc),
        Err(FdfError::MissingTemplate { .. })
    ));
    for error in [
        FdfError::TruncatedSource {
            source: "bad.fdf".into(),
            frame: "X".into(),
        },
        FdfError::InheritanceCycle { frame: "A".into() },
        FdfError::DecodeFailed {
            source: "bad.fdf".into(),
        },
    ] {
        assert!(!error.reason_key().is_empty());
        assert!(!error.to_string().is_empty());
    }
}

#[test]
fn degradation_is_empty_and_explicit() {
    let degraded = FdfLayout::degraded("missing_config_key");
    assert!(degraded.is_degraded());
    assert!(degraded.frames().is_empty());
    assert!(degraded.slots().is_empty());
    assert_eq!(
        degraded.fallback(),
        FdfFallback::ProceduralSkin("missing_config_key")
    );
    assert_eq!(load_layout(None), degraded);
}

#[test]
fn layout_derivation_keeps_state_hash_snapshot_and_first_difference() {
    let mut reference = make_match();
    let reference_trace = trace(&mut reference, 6);
    let mut candidate = make_match();
    let layout_a = parse_sources(&synthetic_sources()).unwrap();
    let layout_b = parse_sources(&synthetic_sources()).unwrap();
    assert_eq!(layout_a, layout_b);
    // 消费只读投影（矩形 / 槽位 / 字体）不改变模拟推进。
    let mut consumed = 0i64;
    let candidate_trace = (0..6)
        .map(|_| {
            for slot in layout_a.slots() {
                consumed += i64::from(slot.rect.project(1024, 768).x0);
            }
            for frame in layout_a.frames() {
                consumed += i64::from(frame.rect.project(1024, 768).y1);
            }
            candidate.step();
            (
                candidate.read_view().tick,
                candidate.compute_state_hash(),
                candidate.capture_snapshot(),
            )
        })
        .collect::<Vec<_>>();
    assert_ne!(consumed, 0, "reason=layout_actually_consumed");
    assert_eq!(reference_trace, candidate_trace);
    assert_eq!(reference.first_difference(&candidate), None);
    assert_eq!(
        reference.compute_state_hash(),
        candidate.compute_state_hash()
    );
    assert_eq!(reference.capture_snapshot(), candidate.capture_snapshot());
    assert_eq!(w3_core::SNAPSHOT_VERSION, 35);
}

/// 本机存在真实 FDF 导出目录时，投影 MUST 命中真实帧而不降级。
/// CI / 无本机资产环境自动跳过，不伪造导出数据。
#[test]
fn real_exported_fdf_layout_is_loaded_without_degradation() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|crates| crates.parent())
        .unwrap_or_else(|| std::path::Path::new("."))
        .join("local_data/ui");
    if !dir.is_dir() {
        return;
    }
    let layout = load_layout(Some(&dir));
    assert!(
        !layout.is_degraded(),
        "reason=real_fdf_layout_degraded fallback={:?}",
        layout.fallback()
    );
    assert!(
        layout.frames().len() > 500,
        "reason=real_fdf_frames_missing count={}",
        layout.frames().len()
    );
    assert!(
        layout.rect_for("ConsoleUI").is_some(),
        "reason=console_ui_frame_missing"
    );
    assert!(
        layout.rect_for("ResourceBarFrame").is_some(),
        "reason=resource_bar_frame_missing"
    );
    assert!(
        layout.rect_for("ScoreScreenTabTextSelected").is_some(),
        "reason=glued_frame_text_header_missing"
    );
}
