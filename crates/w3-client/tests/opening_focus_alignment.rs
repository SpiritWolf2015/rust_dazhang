//! 开局焦点绝对坐标与相机相对平移同源换算的 CPU 回归（零资产、无 GPU 窗口）。
//!
//! 覆盖 `apply_local_seat` 的 `Some(pan)` / `None` 两路分支、
//! `with_local_seat` / `sync_local_seat` 每帧入口与单机 / 离屏夹具入口；
//! 按 `Camera::eye_and_target` 同一公式独立复算 `focus - center` 并核对
//! 实际 `target`。含形态①改坏验红的三类缺陷态与逐帧哈希 / 快照基线。
//! 焦点与换算全是 `f32` 表现层只读派生，零新增权威状态、不进 FNV-1a
//! 状态哈希与快照（ADR 0002 §5 / ADR 0005）。

use std::collections::BTreeSet;

use w3_client::app::StepDriver;
use w3_client::{
    CameraAction, CameraState, ClientApp, ClientCommand, ClientError, FixedStepClient,
    FrameAdvance, OPENING_PAN, OPENING_ZOOM, TICKS_PER_LOGIC_FRAME, TICKS_PER_SECOND,
};
use w3_core::{Event, SNAPSHOT_VERSION, StaticWorld, WorldView};
use w3_render::{FrameProducer, ModelLibrary, TerrainMesh, TerrainVertex};

const SEED: u64 = 0x5eed;
const CONTENT_HASH: u64 = 0xC0FFEE;
/// 源码级单点换算判据的锚（`include_str!` 只读，不写文件）。
const APP_SRC: &str = include_str!("../src/app.rs");
/// 生产接线唯一换算调用（源码级判据不依赖跨行转义）。
const SEAM_LINE: &str = "let pan = crate::camera::opening_focus_pan(focus, &self.terrain);";
/// 焦点比较容差（`f32` 表现层派生，不进权威状态）。
const TOLERANCE: f32 = 1.0e-3;

/// 合成地形：不读本机导出资产。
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

/// 只覆盖 `bound_seat()` 的最小夹具驱动，令每帧 `sync_local_seat`
/// 真经 `apply_local_seat`；其余接缝原样委托 `FixedStepClient`。
struct BoundSeatDriver(FixedStepClient);

impl FrameProducer for BoundSeatDriver {
    fn next_frame(&mut self) -> (WorldView, Vec<Event>) {
        self.0.next_frame()
    }
}

impl StepDriver for BoundSeatDriver {
    fn advance_ticks(&mut self, elapsed_ticks: u64) -> FrameAdvance {
        self.0.advance_ticks(elapsed_ticks)
    }

    fn enqueue(&mut self, command: ClientCommand) -> Result<(), ClientError> {
        self.0.enqueue(command)
    }

    fn view(&self) -> WorldView {
        self.0.view()
    }

    fn snapshot(&self) -> w3_core::Snapshot {
        self.0.snapshot()
    }

    fn bound_seat(&self) -> Option<u8> {
        Some(1)
    }
}

impl BoundSeatDriver {
    fn sim(&self) -> &w3_core::RtsMatch {
        self.0.sim()
    }
}

fn bound_app() -> ClientApp<BoundSeatDriver> {
    let driver = BoundSeatDriver(FixedStepClient::new(
        SEED,
        CONTENT_HASH,
        StaticWorld::default(),
    ));
    ClientApp::new(driver, synthetic_terrain(), ModelLibrary::default(), 0)
}

/// 独立复算地形中心，不调用生产换算函数，保证判据有判别力。
fn independent_center(terrain: &TerrainMesh) -> [f32; 2] {
    [
        terrain.origin[0] + terrain.columns as f32 * terrain.cell_size * 0.5,
        terrain.origin[1] + terrain.rows as f32 * terrain.cell_size * 0.5,
    ]
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < TOLERANCE
}

/// 单一判据：实际 `target` 等于绝对焦点，且 `pan` 等于独立复算的
/// `focus - center`；漏掉换算或把中心当补偿量都必失败。
fn focus_criterion(
    app: &ClientApp<BoundSeatDriver>,
    terrain: &TerrainMesh,
    focus: [f32; 2],
) -> bool {
    let center = independent_center(terrain);
    let pan = app.camera().pan;
    let (_, target) = app.camera().eye_and_target(terrain);
    close(pan[0], focus[0] - center[0])
        && close(pan[1], focus[1] - center[1])
        && close(target[0], focus[0])
        && close(target[1], focus[1])
}

/// 源码级判据：两路分支归一、每帧入口仍在，换算只经一处接缝。
fn single_seam_source_criterion(src: &str) -> bool {
    src.matches(SEAM_LINE).count() == 1
        && src.contains("let focus = self.seat_camera_pan.unwrap_or(OPENING_PAN);")
        && src.contains("self.sync_local_seat();")
        && src.contains("self.camera.set_opening_view(&self.terrain);")
}

fn hash(app: &ClientApp<BoundSeatDriver>) -> u64 {
    app.driver().sim().compute_state_hash()
}

fn snapshot_bytes(app: &ClientApp<BoundSeatDriver>) -> Vec<u8> {
    format!("{:?}", app.driver().sim().capture_snapshot()).into_bytes()
}

/// 两路分支、三个入口、夹具入口与每帧入口的实际取景 target 同源。
#[test]
fn both_branches_and_frame_entries_share_absolute_focus() {
    let terrain = synthetic_terrain();
    let focus = OPENING_PAN;
    let center = independent_center(&terrain);
    // 元断言：中心与焦点都不是零且互不相等，判据非恒真。
    assert!(
        center.iter().all(|value| value.abs() > 1.0),
        "reason=terrain_center_must_be_nonzero center={center:?}"
    );
    assert!(
        (focus[0] - center[0]).abs() > 1.0 && (focus[1] - center[1]).abs() > 1.0,
        "reason=focus_must_differ_from_center focus={focus:?} center={center:?}"
    );
    assert_ne!(
        w3_client::camera::opening_focus_pan(focus, &terrain),
        focus,
        "reason=converted_pan_must_differ_from_absolute_focus"
    );

    let some_branch = bound_app().with_local_seat(1, Some(focus));
    let none_branch = bound_app().with_local_seat(1, None);
    let mut direct = bound_app();
    direct.apply_local_seat(1);
    let builder = bound_app().with_opening_camera();
    // 与 `SeatPlan` 无关的任意绝对焦点也共用同一接缝，防硬编码常量。
    let other_focus = [focus[0] + 17.0, focus[1] - 9.0];
    let other_branch = bound_app().with_local_seat(1, Some(other_focus));
    for app in [&some_branch, &none_branch, &direct, &builder] {
        assert!(
            focus_criterion(app, &terrain, focus),
            "reason=entry_shares_absolute_focus pan={:?} target={:?}",
            app.camera().pan,
            app.camera().eye_and_target(&terrain).1
        );
        assert_eq!(app.camera().zoom, OPENING_ZOOM);
        assert_eq!(app.camera().yaw, 0.0);
    }
    assert!(
        focus_criterion(&other_branch, &terrain, other_focus),
        "reason=distinct_focus_uses_same_seam"
    );
    assert!(
        !focus_criterion(&other_branch, &terrain, focus),
        "reason=distinct_focus_is_discriminating"
    );

    // 单机 / 离屏夹具入口：`set_opening_view` 与生产接线同一组参数。
    let mut fixture = CameraState::new(2.5);
    fixture.set_opening_view(&terrain);
    let (_, fixture_target) = fixture.camera().eye_and_target(&terrain);
    assert!(
        close(fixture_target[0], focus[0]) && close(fixture_target[1], focus[1]),
        "reason=fixture_target_equals_focus target={fixture_target:?} focus={focus:?}"
    );
    let expected_pan = [focus[0] - center[0], focus[1] - center[1]];
    assert!(
        close(fixture.pan()[0], expected_pan[0]) && close(fixture.pan()[1], expected_pan[1]),
        "reason=fixture_pan_equals_focus_minus_center pan={:?} expected={expected_pan:?}",
        fixture.pan()
    );
    let (_, window_target) = some_branch.camera().eye_and_target(&terrain);
    assert!(
        close(window_target[0], fixture_target[0]) && close(window_target[1], fixture_target[1]),
        "reason=true_window_and_fixture_share_target window={window_target:?} fixture={fixture_target:?}"
    );

    // 每帧入口：推进若干整数逻辑帧后逐帧核对，不推进模拟以外的状态。
    let mut per_frame = bound_app();
    for frame in 0..8 {
        per_frame.advance_with_ticks(TICKS_PER_LOGIC_FRAME);
        per_frame.sync_local_seat();
        assert!(
            focus_criterion(&per_frame, &terrain, focus),
            "reason=per_frame_entry_shares_focus frame={frame} pan={:?}",
            per_frame.camera().pan
        );
    }
    assert_eq!(per_frame.local_seat(), Some(1));
    assert!(single_seam_source_criterion(APP_SRC));
    assert_eq!(TICKS_PER_SECOND / TICKS_PER_LOGIC_FRAME, 30);
}

/// 改坏验红：三类缺陷态经生产 `apply_camera` 展开路径注入，判据必失败；
/// 正式态通过，元断言防判据恒真与缺陷态重合。
#[test]
fn defect_states_fail_opening_focus_criterion() {
    let terrain = synthetic_terrain();
    let focus = OPENING_PAN;
    let center = independent_center(&terrain);
    assert!(single_seam_source_criterion(APP_SRC));
    let formal = bound_app().with_local_seat(1, None);
    assert!(
        focus_criterion(&formal, &terrain, focus),
        "reason=formal_state_must_pass"
    );

    // 缺陷态①：不换算，绝对焦点直接当相对平移。
    let mut no_conversion = bound_app().with_local_seat(1, None);
    no_conversion.apply_camera(CameraAction::Pan([center[0], center[1]]));
    assert_eq!(
        no_conversion.camera().pan,
        focus,
        "reason=defect_one_is_absolute_focus_as_pan"
    );

    // 缺陷态②：换算重复叠加地形中心（再减一次中心）。
    let mut double_center = bound_app().with_local_seat(1, None);
    double_center.apply_camera(CameraAction::Pan([-center[0], -center[1]]));

    // 缺陷态③：把地形中心乘眼距比率当连续补偿量注入。
    let (eye, formal_target) = formal.camera().eye_and_target(&terrain);
    let extent = (terrain.columns.max(terrain.rows) as f32 * terrain.cell_size).max(1.0);
    let ratio = (eye[2] - formal_target[2]) / extent;
    assert!(
        ratio > 0.0 && (ratio - 1.0).abs() > 0.01,
        "reason=eye_distance_ratio_is_not_unity ratio={ratio}"
    );
    let mut continuous = bound_app().with_local_seat(1, None);
    continuous.apply_camera(CameraAction::Pan([center[0] * ratio, center[1] * ratio]));

    let defects = [&no_conversion, &double_center, &continuous];
    for (index, defect) in defects.iter().enumerate() {
        assert!(
            !focus_criterion(defect, &terrain, focus),
            "reason=defect_state_must_fail index={index} pan={:?}",
            defect.camera().pan
        );
        assert_ne!(
            defect.camera().pan,
            formal.camera().pan,
            "reason=defect_pan_must_differ index={index}"
        );
    }
    assert_ne!(
        no_conversion.camera().pan,
        double_center.camera().pan,
        "reason=defects_are_distinct"
    );
    assert_ne!(
        double_center.camera().pan,
        continuous.camera().pan,
        "reason=defects_are_distinct"
    );
    assert_ne!(
        no_conversion.camera().pan,
        continuous.camera().pan,
        "reason=defects_are_distinct"
    );

    // 源码级反例：漏掉单点换算、或只修 `Some(pan)` 而漏判 `None` 分支。
    let no_seam = APP_SRC.replace(SEAM_LINE, "let pan = focus;");
    assert_ne!(no_seam, APP_SRC, "reason=source_defect_must_apply");
    assert!(!single_seam_source_criterion(&no_seam));
    let none_branch_defect = APP_SRC.replace(
        "let focus = self.seat_camera_pan.unwrap_or(OPENING_PAN);",
        "let focus = self.seat_camera_pan.unwrap_or_default();",
    );
    assert_ne!(
        none_branch_defect, APP_SRC,
        "reason=none_branch_defect_must_apply"
    );
    assert!(!single_seam_source_criterion(&none_branch_defect));
    assert!(focus_criterion(&formal, &terrain, focus));
}

/// 焦点换算 / 相机操作与每帧入口不改确定性：逐帧状态哈希、快照字节、
/// `SNAPSHOT_VERSION` 与未操作相机的实例一致。
#[test]
fn focus_alignment_keeps_per_frame_hash_and_snapshot() {
    let mut moved = bound_app();
    let mut plain = bound_app();
    for frame in 0..30 {
        moved.apply_camera(CameraAction::Pan([0.5, -0.25]));
        moved.apply_camera(CameraAction::Zoom(0.01));
        if frame % 6 == 0 {
            moved.apply_camera(CameraAction::Resize(1600, 900));
        }
        moved.sync_local_seat();
        plain.sync_local_seat();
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
    assert_eq!(
        moved.driver().sim().capture_snapshot().version,
        SNAPSHOT_VERSION
    );
    assert_eq!(moved.selection(), &BTreeSet::<u64>::new());
}
