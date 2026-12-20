//! M8 形态①反向验证（tasks 4.2）：内容身份敏感性与 `first_difference()` 回归。
//!
//! 本文件只做**测试内反例 / 元断言**，不动任何正式实现、不改 `w3-core`、
//! 不新增权威状态字段、不 bump 三版本号。四组缺陷态分别以测试内构造的
//! 退化路径注入同一装配与推进接缝，断言「逐帧哈希 / 快照字节相同、
//! `first_difference()` 为 `None`、表现层只读派生稳定序与显式降级契约
//! 成立」这一判据在缺陷态必失败、正式态必通过，并以元断言证明判据非恒真
//! （`CODEBUDDY.md §5` / ADR 0002 §5 / 设计 D2 / D5 / R1.4 / R13.6）。
//!
//! 覆盖的缺陷态：
//! - ① FDF 布局矩形 / 皮肤槽位 / 字体字节 / 中文 i18n 文案漏进权威状态或
//!   哈希 / 快照（四种真值各对应一条可分辨 `first_difference()` 诊断名）；
//! - ② 布局消费顺序改成不稳定（设计 D2 备选 B 的测试内反例）；
//! - ③ 缺源降级改成静默伪造布局（设计 D5 备选 A 的测试内反例）；
//! - ④ R1.4 分层可移动性过滤改成不过滤（含建筑 / 资源点的 `Move` 必被拒）。
//!
//! 全部为合成原创整数 fixture、合成 FDF 文本片段与合成字体头字节：无真实
//! MPQ 派生 FDF 明文 / UI PNG / 字体 / 导出数据入库，无文件 IO、不读墙钟、
//! 不用 `f64` 作权威输入、不依赖 `HashMap` 迭代顺序、不开 GPU 窗口。合成
//! 槽名 / 文案 / 字体头 MUST NOT 冒充原版真值或本机导出数据（ADR 0001 /
//! ADR 0004 / 设计 D3）。表现层 MUST 只读消费权威派生、MUST NOT 反写模拟
//! 状态；UI 中文文案只作只读指纹，不进日志 / 权威状态 / 状态哈希。

use std::collections::{BTreeMap, BTreeSet};

use w3_client::fdf_layout::{
    FdfFallback, FdfLayout, FdfSource, NORM_UNITS, load_layout, parse_sources,
};
use w3_client::i18n::{UiLocale, menu_texts, texts};
use w3_client::real_map::HUD_SKIN_SLOTS;
use w3_client::{
    ClientCommand, FrameAccumulator, InputAction, InputState, MovabilityMap, ScreenMapper,
    TICKS_PER_LOGIC_FRAME, filter_movable,
};
use w3_core::{
    Command, CommandKind, EntityId, EntityView, Frame, FrozenDefinitions, MatchConfig, RtsMatch,
    SCALE, SNAPSHOT_VERSION, SimFixed, Snapshot, StaticWorld, WorldView,
};
use w3_net::{FrameCommands, apply_frame, first_difference_field};

/// 冻结种子与内容身份（合成原创常量，不来自任何本机导出数据）。
const SEED: u64 = 0x5eed_c0de_1234_5678;
const CONTENT_HASH: u64 = 0x0fed_cba9_8765_4321;
/// 每个 fixture 的逻辑帧数 / 表现层消费轮数。
const FRAMES: u64 = 6;
const ROUNDS: u64 = 6;
/// FNV-1a 64 位偏移基与素数（只用于合成真值身份，不进权威状态）。
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// 逐帧权威检查点：帧号 / 状态哈希 / 快照（与 M7 范本同口径）。
type Trace = Vec<(u64, u64, Snapshot)>;

// ---------------------------------------------------------------------------
// 一、合成 fixture、判据与元断言
// ---------------------------------------------------------------------------

/// 由冻结身份装配独立对局；全部 fixture 走同一装配路径。
fn make_match_with(seed: u64, content_hash: u64) -> RtsMatch {
    RtsMatch::create_with_definitions(
        MatchConfig {
            seed,
            logic_fps: 30,
            content_hash,
        },
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        FrozenDefinitions::empty(),
    )
}

fn make_match() -> RtsMatch {
    make_match_with(SEED, CONTENT_HASH)
}

/// 合成原创命令帧流：帧 0 装配两实体，帧 2 移动其一，其余帧 Noop。
/// 每条命令的 `ExecuteFrame` 都等于该帧冻结整数帧号、`PlayerId` / `Sequence`
/// 齐全，绝不来自墙钟 / 渲染帧率（ADR 0002 §2-3）。
fn frame_commands() -> Vec<FrameCommands> {
    (0..FRAMES)
        .map(|frame| {
            let commands = match frame {
                0 => vec![
                    Command::new(Frame::new(0), 1, 1, spawn(0)),
                    Command::new(Frame::new(0), 1, 2, spawn(SimFixed::ONE.raw())),
                ],
                2 => vec![Command::new(
                    Frame::new(2),
                    1,
                    3,
                    CommandKind::Move {
                        entity: EntityId::new(1).expect("reason=entity_id_1_valid"),
                        x: SimFixed::from_int(4).expect("reason=fixed_x"),
                        y: SimFixed::from_int(5).expect("reason=fixed_y"),
                        group: 0,
                        append: false,
                    },
                )],
                _ => vec![Command::new(
                    Frame::new(frame),
                    1,
                    frame as u32 + 10,
                    CommandKind::Noop,
                )],
            };
            FrameCommands {
                frame,
                commands,
                gameplay: vec![],
            }
        })
        .collect()
}

fn spawn(x_raw: i64) -> CommandKind {
    CommandKind::Spawn {
        x: SimFixed::from_raw(x_raw),
        y: SimFixed::from_raw(0),
        hp: 100,
        speed: SimFixed::from_int(3).expect("reason=fixed_speed"),
        attack_damage: 0,
        attack_range: SimFixed::from_int(1).expect("reason=fixed_range"),
        unit_def: 0,
        facing: 0,
    }
}

/// 经既有 `apply_frame` 逐帧应用并返回检查点轨迹（唯一推进接缝）。
fn trace_of(sim: &mut RtsMatch, frames: &[FrameCommands]) -> Trace {
    frames
        .iter()
        .map(|frame| {
            let hash = apply_frame(sim, &frame.commands, &frame.gameplay)
                .expect("reason=valid_frame_stream");
            (sim.read_view().tick, hash, sim.capture_snapshot())
        })
        .collect()
}

/// 30 Hz 整数帧累加器驱动无参 `step()` 的逐帧检查点（不接受 delta / 墙钟）。
fn trace(sim: &mut RtsMatch, rounds: u64) -> Trace {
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

/// 合成原创 FNV-1a：把表现层真值字节折成整数身份（不进权威状态）。
fn fnv_bytes(bytes: &[u8]) -> u64 {
    bytes.iter().fold(FNV_OFFSET, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
    })
}

/// 合成最小 FDF 片段（结构与批次 2 同源，全部为自研整数刻度、不含真值）。
const SYNTHETIC_FDF: &str = r#"
Frame "FRAME" "Root" {
    Width 0.8,
    Height 0.6,
    Anchor CENTER,
}
String "Title" {
    Width 0.2,
    Height 0.05,
    Font "Fonts/Synthetic.ttf",
    SetPoint TOPLEFT, "Root", TOPLEFT, 0.01, -0.02,
}
Texture "icon_gold" {
    Width 0.04,
    Height 0.04,
}
Texture "icon_lumber" {
    Width 0.04,
    Height 0.04,
}
Texture "icon_move" {
    Width 0.04,
    Height 0.04,
}
"#;

/// 合成 TOC + FDF 源文本（相对名作稳定序键，不含绝对路径 / 真值）。
fn synthetic_sources() -> Vec<FdfSource> {
    vec![
        FdfSource {
            name: "FrameDef/FrameDef.toc".into(),
            text: "UI\\FrameDef\\M8Synthetic.fdf\n".into(),
            is_toc: true,
        },
        FdfSource {
            name: "FrameDef/M8Synthetic.fdf".into(),
            text: SYNTHETIC_FDF.into(),
            is_toc: false,
        },
    ]
}

/// 正式布局投影：既有稳定序解析路径（BTreeMap / TOC 顺序，非缺陷态）。
fn formal_layout() -> FdfLayout {
    parse_sources(&synthetic_sources()).expect("reason=synthetic_fdf_parses")
}

/// 合成字体头字节（最小 TrueType 头 + 填充，不是可排版字体 / 不入库）。
fn font_bytes() -> Vec<u8> {
    let mut bytes = vec![0x00u8, 0x01, 0x00, 0x00];
    bytes.extend_from_slice(&[0u8; 32]);
    bytes
}

/// 四类表现层只读真值的合成身份（全部来自合成 fixture，不写状态）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PresentationTruth {
    rects: u64,
    slots: u64,
    font: u64,
    cjk: u64,
}

fn presentation_truth(layout: &FdfLayout) -> PresentationTruth {
    let mut cjk_bytes = Vec::new();
    cjk_bytes.extend_from_slice(texts(UiLocale::Cjk).hud_title.as_bytes());
    cjk_bytes.extend_from_slice(menu_texts(UiLocale::Cjk).main_title.as_bytes());
    PresentationTruth {
        rects: rect_digest(layout, &stable_order(0, layout.frames().len())),
        slots: slot_digest(layout),
        font: fnv_bytes(&font_bytes()),
        cjk: fnv_bytes(&cjk_bytes),
    }
}

/// 稳定消费顺序：帧名稳定序（与 BTreeMap 一致）的索引序列。
fn stable_order(_: u64, len: usize) -> Vec<usize> {
    (0..len).collect()
}

/// 缺陷态②（测试内构造）：不稳定消费顺序，由轮次 / 合成刷新率派生旋转量，
/// 逐轮改变帧序；替代 BTreeMap 稳定序即设计 D2 备选 B 的退化形态。
fn unstable_order(round: u64, len: usize) -> Vec<usize> {
    let mut order = stable_order(round, len);
    if len > 1 {
        // 旋转量取 1..len-1，保证每轮都与稳定序不同且逐轮变化。
        order.rotate_left((round as usize * 7 + 3) % (len - 1) + 1);
    }
    order
}

/// 按给定顺序只读消费帧矩形，产出整数摘要（表现层派生，不写状态）。
fn rect_digest(layout: &FdfLayout, order: &[usize]) -> u64 {
    let mut bytes = Vec::new();
    for &index in order {
        let rect = layout
            .frames()
            .get(index)
            .expect("reason=order_index_valid")
            .rect;
        for value in [rect.x0, rect.y0, rect.x1, rect.y1] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
    }
    fnv_bytes(&bytes)
}

/// 皮肤槽位稳定序摘要（只认既有 `HUD_SKIN_SLOTS` 精确匹配的槽名）。
fn slot_digest(layout: &FdfLayout) -> u64 {
    let mut bytes = Vec::new();
    for slot in layout.slots() {
        bytes.extend_from_slice(slot.slot.as_bytes());
        for value in [slot.rect.x0, slot.rect.y0, slot.rect.x1, slot.rect.y1] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
    }
    fnv_bytes(&bytes)
}

/// 表现层只读派生检查点：消费顺序摘要 / 槽位摘要 / 降级 / 静默伪造标记。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PresentationCheckpoint {
    rect_digest: u64,
    slot_digest: u64,
    degraded: bool,
    pretend: bool,
}

type PresentationTrace = Vec<PresentationCheckpoint>;

/// 逐轮只读消费布局；`order` 给出该轮帧序，`pretend` 为静默伪造标记。
fn presentation_trace(
    layout: &FdfLayout,
    rounds: u64,
    order: impl Fn(u64, usize) -> Vec<usize>,
    pretend: bool,
) -> PresentationTrace {
    (0..rounds)
        .map(|round| PresentationCheckpoint {
            rect_digest: rect_digest(layout, &order(round, layout.frames().len())),
            slot_digest: slot_digest(layout),
            degraded: layout.is_degraded(),
            pretend,
        })
        .collect()
}

/// 稳定序 / 显式降级不变式：逐轮摘要相同、无静默伪造（设计 D2 / D5）。
fn presentation_invariants_hold(trace: &[PresentationCheckpoint]) -> bool {
    let Some(first) = trace.first() else {
        return false;
    };
    trace.iter().all(|checkpoint| {
        checkpoint.rect_digest == first.rect_digest
            && checkpoint.slot_digest == first.slot_digest
            && checkpoint.degraded == first.degraded
            && !checkpoint.pretend
    })
}

/// 缺源显式降级契约：降级标志 + 显式回落原因 + 空投影，不伪造数据齐全。
fn explicit_degrade_holds(layout: &FdfLayout) -> bool {
    layout.is_degraded()
        && layout.frames().is_empty()
        && layout.slots().is_empty()
        && matches!(layout.fallback(), FdfFallback::ProceduralSkin(_))
}

/// **被反向验证的判据**：权威内容身份（逐帧检查点 / `first_difference()` /
/// 状态哈希 / 快照）与表现层只读派生不变式同时成立；判据只消费只读派生。
fn criterion_holds(
    reference: &RtsMatch,
    candidate: &RtsMatch,
    reference_trace: &[(u64, u64, Snapshot)],
    candidate_trace: &[(u64, u64, Snapshot)],
    reference_presentation: &[PresentationCheckpoint],
    candidate_presentation: &[PresentationCheckpoint],
) -> bool {
    reference.first_difference(candidate).is_none()
        && reference.compute_state_hash() == candidate.compute_state_hash()
        && reference.capture_snapshot() == candidate.capture_snapshot()
        && reference_trace == candidate_trace
        && reference_presentation == candidate_presentation
        && presentation_invariants_hold(candidate_presentation)
}

/// 元断言：判据可真可假，`first_difference()` 对 `rng` / `content_hash` /
/// `tick` / `next_arrival` 给出可分辨诊断名，表现层轨迹对稳定序与显式降级
/// 契约敏感，证明「缺陷态必失败」不是恒真的空判据（`CODEBUDDY.md §5`）。
fn assert_criterion_is_not_tautological() {
    let reference = make_match();
    let stable = presentation_trace(&formal_layout(), ROUNDS, stable_order, false);
    assert!(
        criterion_holds(&reference, &make_match(), &[], &[], &stable, &stable),
        "reason=formal_identity_passes"
    );
    let other_seed = make_match_with(SEED ^ 1, CONTENT_HASH);
    assert_eq!(
        reference.first_difference(&other_seed),
        Some("rng"),
        "reason=seed_feeds_rng_is_content_identity"
    );
    let other_content = make_match_with(SEED, CONTENT_HASH ^ 1);
    assert_eq!(
        reference.first_difference(&other_content),
        Some("content_hash"),
        "reason=content_hash_is_content_identity"
    );
    let mut ticked = make_match();
    ticked.step();
    assert_eq!(
        reference.first_difference(&ticked),
        Some("tick"),
        "reason=frame_advance_changes_identity"
    );
    let mut submitted = make_match();
    submitted
        .submit_command(Command::new(Frame::new(0), 1, 1, CommandKind::Noop))
        .expect("reason=legal_command_submission");
    assert_eq!(
        reference.first_difference(&submitted),
        Some("next_arrival"),
        "reason=command_submission_is_detected"
    );
    assert_eq!(
        first_difference_field(&reference, &ticked),
        reference.first_difference(&ticked),
        "reason=net_wrapper_matches_core"
    );
    assert!(
        !criterion_holds(&reference, &ticked, &[], &[], &stable, &stable),
        "reason=criterion_can_fail_on_identity"
    );
    let mut permuted = stable.clone();
    permuted[1].rect_digest ^= 1;
    assert!(
        !criterion_holds(&reference, &make_match(), &[], &[], &stable, &permuted),
        "reason=criterion_can_fail_on_order"
    );
    let mut pretend = stable.clone();
    pretend[0].pretend = true;
    assert!(
        !criterion_holds(&reference, &make_match(), &[], &[], &stable, &pretend),
        "reason=criterion_can_fail_on_degrade_contract"
    );
    assert_eq!(SNAPSHOT_VERSION, 24, "reason=snapshot_version_frozen");
}

/// 四类真值合成身份非平凡且互不相同的元断言（防恒真 / 防退化成空指纹）。
fn truth_is_nontrivial(truth: PresentationTruth) {
    assert!(NORM_UNITS > 0, "reason=integer_norm_scale");
    assert!(HUD_SKIN_SLOTS.len() > 3, "reason=synthetic_slot_names");
    for value in [truth.rects, truth.slots, truth.font, truth.cjk] {
        assert_ne!(value, FNV_OFFSET, "reason=truth_is_not_empty_digest");
        assert_ne!(value, 0, "reason=truth_is_nontrivial");
    }
    assert_ne!(truth.rects, truth.slots, "reason=rects_and_slots_differ");
    assert_ne!(truth.font, truth.cjk, "reason=font_and_cjk_differ");
}

// ---------------------------------------------------------------------------
// 二、① 四类表现层真值漏进权威状态或哈希 / 快照
// ---------------------------------------------------------------------------

/// 缺陷态①-a（测试内构造）：布局矩形真值折进内容身份，进快照头部 /
/// 状态哈希的最小可观测形态；诊断名 `content_hash`。
#[test]
fn reverse_validation_fdf_rect_leak_fails_identity() {
    let truth = presentation_truth(&formal_layout());
    truth_is_nontrivial(truth);
    let frames = frame_commands();
    let presentation = presentation_trace(&formal_layout(), ROUNDS, stable_order, false);
    let mut reference = make_match();
    let reference_trace = trace_of(&mut reference, &frames);
    let mut formal = make_match();
    let formal_trace = trace_of(&mut formal, &frames);
    // 同一合成真值在正式态只被只读派生消费，不写回对局。
    let mut degenerate = make_match_with(SEED, CONTENT_HASH ^ truth.rects);
    let degenerate_trace = trace_of(&mut degenerate, &frames);

    assert_criterion_is_not_tautological();
    assert!(
        criterion_holds(
            &reference,
            &formal,
            &reference_trace,
            &formal_trace,
            &presentation,
            &presentation
        ),
        "reason=formal_fdf_layout_is_read_only"
    );
    assert!(
        !criterion_holds(
            &reference,
            &degenerate,
            &reference_trace,
            &degenerate_trace,
            &presentation,
            &presentation
        ),
        "reason=fdf_rect_leak_must_fail_identity"
    );
    assert_eq!(
        first_difference_field(&reference, &degenerate),
        Some("content_hash"),
        "reason=rect_leak_reported_by_first_difference"
    );
    assert_ne!(
        reference.capture_snapshot().content_hash,
        degenerate.capture_snapshot().content_hash,
        "reason=rect_leak_enters_snapshot_header"
    );
    assert_ne!(
        formal_trace, degenerate_trace,
        "reason=formal_and_rect_leak_traces_are_distinguishable"
    );
}

/// 缺陷态①-b（测试内构造）：皮肤槽位真值折进种子 → 权威随机流；
/// 诊断名 `rng`（`first_difference()` 稳定序先报随机流）。
#[test]
fn reverse_validation_skin_slot_leak_fails_identity() {
    let truth = presentation_truth(&formal_layout());
    truth_is_nontrivial(truth);
    let frames = frame_commands();
    let presentation = presentation_trace(&formal_layout(), ROUNDS, stable_order, false);
    let mut reference = make_match();
    let reference_trace = trace_of(&mut reference, &frames);
    let mut formal = make_match();
    let formal_trace = trace_of(&mut formal, &frames);
    let mut degenerate = make_match_with(SEED ^ truth.slots, CONTENT_HASH);
    let degenerate_trace = trace_of(&mut degenerate, &frames);

    assert_criterion_is_not_tautological();
    assert!(
        criterion_holds(
            &reference,
            &formal,
            &reference_trace,
            &formal_trace,
            &presentation,
            &presentation
        ),
        "reason=formal_skin_slots_are_read_only"
    );
    assert!(
        !criterion_holds(
            &reference,
            &degenerate,
            &reference_trace,
            &degenerate_trace,
            &presentation,
            &presentation
        ),
        "reason=skin_slot_leak_must_fail_identity"
    );
    assert_eq!(
        first_difference_field(&reference, &degenerate),
        Some("rng"),
        "reason=slot_leak_reported_by_first_difference"
    );
    assert_ne!(
        reference.compute_state_hash(),
        degenerate.compute_state_hash(),
        "reason=slot_leak_changes_state_hash"
    );
    assert_ne!(
        formal_trace, degenerate_trace,
        "reason=formal_and_slot_leak_traces_are_distinguishable"
    );
}

/// 缺陷态①-c（测试内构造）：字体字节真值经既有 `submit_command` 漏成
/// 权威命令（字体层零提交）；诊断名 `next_arrival`。
#[test]
fn reverse_validation_font_bytes_leak_fails_identity() {
    let truth = presentation_truth(&formal_layout());
    truth_is_nontrivial(truth);
    let frames = frame_commands();
    let presentation = presentation_trace(&formal_layout(), ROUNDS, stable_order, false);
    let mut reference = make_match();
    let reference_trace = trace_of(&mut reference, &frames);
    let mut formal = make_match();
    let formal_trace = trace_of(&mut formal, &frames);
    let mut degenerate = make_match();
    degenerate
        .submit_command(Command::new(
            Frame::new(0),
            1,
            truth.font as u32,
            CommandKind::Noop,
        ))
        .expect("reason=legal_command_submission");
    let degenerate_trace = trace_of(&mut degenerate, &frames);

    assert_criterion_is_not_tautological();
    assert!(
        criterion_holds(
            &reference,
            &formal,
            &reference_trace,
            &formal_trace,
            &presentation,
            &presentation
        ),
        "reason=formal_font_bytes_are_read_only"
    );
    assert_eq!(
        first_difference_field(
            &make_match(),
            &make_match_with(SEED, CONTENT_HASH ^ truth.font)
        ),
        Some("content_hash"),
        "reason=font_truth_is_content_identity_sensitive"
    );
    assert!(
        !criterion_holds(
            &reference,
            &degenerate,
            &reference_trace,
            &degenerate_trace,
            &presentation,
            &presentation
        ),
        "reason=font_bytes_leak_must_fail_identity"
    );
    assert_eq!(
        first_difference_field(&reference, &degenerate),
        Some("next_arrival"),
        "reason=font_leak_reported_by_first_difference"
    );
    assert_ne!(
        formal.capture_snapshot(),
        degenerate.capture_snapshot(),
        "reason=font_leak_enters_snapshot"
    );
    assert_ne!(
        formal_trace, degenerate_trace,
        "reason=formal_and_font_leak_traces_are_distinguishable"
    );
}

/// 缺陷态①-d（测试内构造）：中文 i18n 文案真值驱动一次额外 `step()`，
/// 把表现层文案接进 30 Hz 累加器接缝；诊断名 `tick`。
fn advance_with_text_leak(sim: &mut RtsMatch, rounds: u64, truth: u64) -> Trace {
    let mut accumulator = FrameAccumulator::new();
    let mut result = Vec::new();
    for _ in 0..rounds {
        let plan = accumulator.advance(TICKS_PER_LOGIC_FRAME);
        for _ in 0..plan.steps {
            sim.step();
        }
        // 缺陷接线：文案真值非零即多推一帧，正式实现绝不留此接线。
        if truth != 0 {
            sim.step();
        }
        result.push((
            sim.read_view().tick,
            sim.compute_state_hash(),
            sim.capture_snapshot(),
        ));
    }
    result
}

#[test]
fn reverse_validation_cjk_text_leak_fails_identity() {
    let truth = presentation_truth(&formal_layout());
    truth_is_nontrivial(truth);
    let presentation = presentation_trace(&formal_layout(), ROUNDS, stable_order, false);
    let mut reference = make_match();
    let reference_trace = trace(&mut reference, ROUNDS);
    let mut formal = make_match();
    let formal_trace = trace(&mut formal, ROUNDS);
    let mut degenerate = make_match();
    let degenerate_trace = advance_with_text_leak(&mut degenerate, ROUNDS, truth.cjk);

    assert_criterion_is_not_tautological();
    assert!(
        criterion_holds(
            &reference,
            &formal,
            &reference_trace,
            &formal_trace,
            &presentation,
            &presentation
        ),
        "reason=formal_cjk_texts_are_read_only"
    );
    assert!(
        !criterion_holds(
            &reference,
            &degenerate,
            &reference_trace,
            &degenerate_trace,
            &presentation,
            &presentation
        ),
        "reason=cjk_text_leak_must_fail_identity"
    );
    assert_eq!(
        first_difference_field(&reference, &degenerate),
        Some("tick"),
        "reason=text_leak_reported_by_first_difference"
    );
    assert_ne!(
        formal.capture_snapshot(),
        degenerate.capture_snapshot(),
        "reason=text_leak_enters_snapshot"
    );
    assert_ne!(
        formal_trace, degenerate_trace,
        "reason=formal_and_text_leak_traces_are_distinguishable"
    );
    assert_eq!(
        advance_with_text_leak(&mut make_match(), ROUNDS, 0),
        reference_trace,
        "reason=no_text_truth_keeps_30hz_advance_byte_identical"
    );
}

// ---------------------------------------------------------------------------
// 三、② 布局消费顺序改成不稳定
// ---------------------------------------------------------------------------

#[test]
fn reverse_validation_unstable_layout_order_fails_stable_invariant() {
    let layout = formal_layout();
    let formal_presentation = presentation_trace(&layout, ROUNDS, stable_order, false);
    let degenerate_presentation = presentation_trace(&layout, ROUNDS, unstable_order, false);
    assert!(
        presentation_invariants_hold(&formal_presentation),
        "reason=stable_order_holds_across_rounds"
    );
    assert!(
        !presentation_invariants_hold(&degenerate_presentation),
        "reason=unstable_order_breaks_invariant"
    );
    assert_ne!(
        formal_presentation, degenerate_presentation,
        "reason=stable_and_unstable_traces_are_distinguishable"
    );
    assert_ne!(
        stable_order(0, layout.frames().len()),
        unstable_order(1, layout.frames().len()),
        "reason=degenerate_order_really_permutes_frames"
    );
    assert_eq!(
        layout.frames().len(),
        formal_layout().frames().len(),
        "reason=two_instances_share_stable_parse_order"
    );

    // 正式态 / 缺陷态都不改权威推进：只读消费边界（设计 D2）。
    let mut reference = make_match();
    let reference_trace = trace(&mut reference, ROUNDS);
    let mut formal = make_match();
    let formal_trace = trace(&mut formal, ROUNDS);
    let mut degenerate = make_match();
    let degenerate_trace = trace(&mut degenerate, ROUNDS);
    assert_criterion_is_not_tautological();
    assert!(
        criterion_holds(
            &reference,
            &formal,
            &reference_trace,
            &formal_trace,
            &formal_presentation,
            &formal_presentation
        ),
        "reason=formal_stable_order_passes"
    );
    assert_eq!(
        reference.first_difference(&degenerate),
        None,
        "reason=presentation_only_defect_never_writes_simulation"
    );
    assert!(
        !criterion_holds(
            &reference,
            &degenerate,
            &reference_trace,
            &degenerate_trace,
            &formal_presentation,
            &degenerate_presentation
        ),
        "reason=unstable_order_must_fail_criterion"
    );
    // 内容身份敏感性：不稳定序摘要一旦折进权威身份，诊断名可分辨。
    let perturbed = degenerate_presentation[1].rect_digest;
    let leaky = make_match_with(SEED, CONTENT_HASH ^ perturbed);
    assert_eq!(
        first_difference_field(&make_match(), &leaky),
        Some("content_hash"),
        "reason=unstable_order_truth_is_content_identity_sensitive"
    );
    assert!(
        !criterion_holds(
            &reference,
            &leaky,
            &reference_trace,
            &reference_trace,
            &formal_presentation,
            &formal_presentation
        ),
        "reason=unstable_order_leak_must_fail_identity"
    );
}

// ---------------------------------------------------------------------------
// 四、③ 缺源降级改成静默伪造布局
// ---------------------------------------------------------------------------

/// 缺陷态③（测试内构造）：缺源时用合成片段伪造数据齐全的布局，
/// 不报降级、不留回落原因；正式实现只走 `load_layout(None)` 中性回落。
fn fabricate_layout() -> FdfLayout {
    formal_layout()
}

#[test]
fn reverse_validation_silent_fabricated_layout_fails_explicit_degrade() {
    let degraded = load_layout(None);
    let fabricated = fabricate_layout();
    assert!(
        explicit_degrade_holds(&degraded),
        "reason=formal_explicit_degrade"
    );
    assert_eq!(
        degraded.fallback(),
        FdfFallback::ProceduralSkin("missing_config_key"),
        "reason=degrade_reason_is_explicit"
    );
    assert!(
        !explicit_degrade_holds(&fabricated),
        "reason=fabricated_layout_breaks_degrade_contract"
    );
    assert!(
        !fabricated.is_degraded(),
        "reason=fabrication_hides_fallback"
    );
    assert!(
        !fabricated.frames().is_empty(),
        "reason=fabrication_forge_data"
    );
    let formal_presentation = presentation_trace(&degraded, ROUNDS, stable_order, false);
    let degenerate_presentation = presentation_trace(&fabricated, ROUNDS, stable_order, true);
    assert!(
        presentation_invariants_hold(&formal_presentation),
        "reason=formal_degrade_trace_is_stable"
    );
    assert!(
        !presentation_invariants_hold(&degenerate_presentation),
        "reason=silent_fabrication_breaks_invariant"
    );
    assert_ne!(
        formal_presentation, degenerate_presentation,
        "reason=degrade_and_fabrication_traces_are_distinguishable"
    );

    let mut reference = make_match();
    let reference_trace = trace(&mut reference, ROUNDS);
    let mut formal = make_match();
    let formal_trace = trace(&mut formal, ROUNDS);
    let mut degenerate = make_match();
    let degenerate_trace = trace(&mut degenerate, ROUNDS);
    assert_criterion_is_not_tautological();
    assert!(
        criterion_holds(
            &reference,
            &formal,
            &reference_trace,
            &formal_trace,
            &formal_presentation,
            &formal_presentation
        ),
        "reason=formal_explicit_degrade_passes"
    );
    assert_eq!(
        reference.first_difference(&degenerate),
        None,
        "reason=presentation_only_defect_never_writes_simulation"
    );
    assert!(
        !criterion_holds(
            &reference,
            &degenerate,
            &reference_trace,
            &degenerate_trace,
            &formal_presentation,
            &degenerate_presentation
        ),
        "reason=silent_fabrication_must_fail_criterion"
    );
    // 内容身份敏感性：伪造布局摘要一旦折进权威身份，诊断名可分辨。
    let forged = degenerate_presentation[0].rect_digest;
    let leaky = make_match_with(SEED, CONTENT_HASH ^ forged);
    assert_eq!(
        first_difference_field(&make_match(), &leaky),
        Some("content_hash"),
        "reason=forged_layout_truth_is_content_identity_sensitive"
    );
    assert!(
        !criterion_holds(
            &reference,
            &leaky,
            &reference_trace,
            &reference_trace,
            &formal_presentation,
            &formal_presentation
        ),
        "reason=forged_layout_leak_must_fail_identity"
    );
}

// ---------------------------------------------------------------------------
// 五、④ R1.4 分层可移动性过滤改成不过滤
// ---------------------------------------------------------------------------

/// 混合选中集合：1 可移动单位、2 建筑、3 金矿 / 资源点（R1.4）。
fn movability_fixture() -> (BTreeSet<u64>, MovabilityMap, WorldView, ScreenMapper) {
    let selection: BTreeSet<u64> = [1u64, 2, 3].into_iter().collect();
    let movability: MovabilityMap = BTreeMap::from([(1, true), (2, false), (3, false)]);
    let entities = [1u64, 2, 3]
        .into_iter()
        .map(|id| EntityView {
            id,
            x: id as i64 * SCALE,
            y: 0,
            facing: 0,
            // 装配期 `Builder::spawn` 把 frame-0 建筑速度抬到 max(1)，
            // 故视图 speed 无法区分建筑；判据 MUST 来自冻结定义映射。
            speed: 3 * SCALE,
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
    (selection, movability, view, mapper)
}

/// 缺陷态④（测试内构造）：退化过滤器不过滤，把所有实体当可移动。
fn degenerate_filter(selection: &BTreeSet<u64>, _: &MovabilityMap) -> Vec<u64> {
    selection.iter().copied().collect()
}

/// 真实输入翻译链：框选全屏 + 右键上下文动作，产出既有命令面。
fn selection_commands(
    map: &MovabilityMap,
    view: &WorldView,
    mapper: &ScreenMapper,
) -> Vec<ClientCommand> {
    let mut input = InputState::new(1);
    input
        .apply(InputAction::SelectStart([0.0, 0.0]), view, mapper, &[], map)
        .expect("reason=select_start_valid");
    input
        .apply(
            InputAction::SelectEnd([1280.0, 720.0]),
            view,
            mapper,
            &[],
            map,
        )
        .expect("reason=select_end_valid");
    input
        .apply(
            InputAction::ContextAction([900.0, 600.0]),
            view,
            mapper,
            &[],
            map,
        )
        .expect("reason=context_action_valid")
}

/// 取出命令面里的全部 `Move` 目标（稳定 `EntityId` 顺序，不进权威状态）。
fn move_targets(commands: &[ClientCommand]) -> Vec<u64> {
    commands
        .iter()
        .filter_map(|command| match command {
            ClientCommand::Simulation(simulation) => match simulation.kind {
                CommandKind::Move { entity, .. } => Some(entity.value()),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// 把筛后实体翻成既有命令面的 `Move` 命令（稳定 `EntityId` 顺序）。
fn move_commands(targets: &[u64], frame: u64) -> Vec<Command> {
    targets
        .iter()
        .enumerate()
        .map(|(index, &entity)| {
            Command::new(
                Frame::new(frame),
                1,
                index as u32 + 20,
                CommandKind::Move {
                    entity: EntityId::new(entity).expect("reason=entity_id_valid"),
                    x: SimFixed::from_int(6).expect("reason=fixed_x"),
                    y: SimFixed::from_int(7).expect("reason=fixed_y"),
                    group: 0,
                    append: false,
                },
            )
        })
        .collect()
}

/// 帧 0 装配 + 帧 1 按给定 `Move` 目标应用，返回检查点轨迹。
fn trace_with_moves(moves: Vec<Command>) -> (RtsMatch, Trace) {
    let mut sim = make_match();
    let mut frames = frame_commands();
    frames.truncate(2);
    frames[1].commands = moves;
    let result = trace_of(&mut sim, &frames);
    (sim, result)
}

#[test]
fn reverse_validation_bypass_r14_filter_fails_first_difference() {
    let (selection, movability, view, mapper) = movability_fixture();
    let formal_targets = filter_movable(&selection, &movability);
    let degenerate_targets = degenerate_filter(&selection, &movability);
    assert_eq!(formal_targets, vec![1], "reason=only_movable_unit_moves");
    assert_eq!(
        degenerate_targets,
        vec![1, 2, 3],
        "reason=degenerate_includes_building_and_resource_point"
    );
    // 「含建筑 / 资源点的 Move 必被拒」：正式命令面不生成这两条 Move。
    let formal_commands = selection_commands(&movability, &view, &mapper);
    assert_eq!(move_targets(&formal_commands), formal_targets);
    assert!(!move_targets(&formal_commands).contains(&2));
    assert!(!move_targets(&formal_commands).contains(&3));
    // 退化态经真实 `filter_movable`（空映射的 `unwrap_or(true)`）产出同一缺陷集。
    let degenerate_map = MovabilityMap::new();
    assert_eq!(
        filter_movable(&selection, &degenerate_map),
        degenerate_targets,
        "reason=degenerate_filter_equals_degenerate_map_on_same_selection"
    );
    let broken_commands = selection_commands(&degenerate_map, &view, &mapper);
    assert_eq!(
        move_targets(&broken_commands),
        degenerate_targets,
        "reason=bypassed_filter_generates_move_for_building_and_resource"
    );

    let presentation = presentation_trace(&formal_layout(), ROUNDS, stable_order, false);
    let (reference, reference_trace) = trace_with_moves(move_commands(&formal_targets, 1));
    let (formal, formal_trace) = trace_with_moves(move_commands(&formal_targets, 1));
    let (degenerate, degenerate_trace) = trace_with_moves(move_commands(&degenerate_targets, 1));
    assert_criterion_is_not_tautological();
    assert!(
        criterion_holds(
            &reference,
            &formal,
            &reference_trace,
            &formal_trace,
            &presentation,
            &presentation
        ),
        "reason=formal_r14_filter_is_byte_identical"
    );
    assert_eq!(
        first_difference_field(&reference, &degenerate),
        Some("next_arrival"),
        "reason=bypass_reported_by_first_difference"
    );
    assert!(
        !criterion_holds(
            &reference,
            &degenerate,
            &reference_trace,
            &degenerate_trace,
            &presentation,
            &presentation
        ),
        "reason=bypassed_filter_must_fail_identity"
    );
    assert_ne!(
        formal_trace, degenerate_trace,
        "reason=formal_and_bypass_traces_are_distinguishable"
    );
}
