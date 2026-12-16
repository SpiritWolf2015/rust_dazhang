//! 真窗口与单机 / 离屏夹具单套 yaw 口径的 CPU 回归（零资产、无 GPU 窗口）。
//!
//! 覆盖 `apply_local_seat` 的 `Some(pan)` / `None` 两路分支、
//! `with_local_seat` / `apply_local_seat` / `sync_local_seat` 与每帧入口，
//! 以及形态①改坏验红：漏判 else 分支 / 把夹具专用 -52° 注入真窗口。
//! 相机位姿 / yaw 全是表现层只读派生，逐帧 `compute_state_hash()` 与
//! `capture_snapshot()` 字节 MUST 与未操作相机的实例一致。

use std::collections::BTreeSet;

use w3_client::app::StepDriver;
use w3_client::{
    CameraAction, CameraState, ClientApp, ClientCommand, ClientError, FixedStepClient,
    FrameAdvance, OPENING_PAN, OPENING_ZOOM, TICKS_PER_LOGIC_FRAME, TICKS_PER_SECOND,
};
use w3_core::{Event, SNAPSHOT_VERSION, Snapshot, StaticWorld, WorldView};
use w3_render::{FrameProducer, ModelLibrary, TerrainMesh, TerrainVertex};

const SEED: u64 = 0x5eed;
const CONTENT_HASH: u64 = 0xC0FFEE;
/// 生产源码级判据的锚（`include_str!` 只读，不写文件）。
const APP_SRC: &str = include_str!("../src/app.rs");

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

/// 只覆盖 `bound_seat()` 的最小本地夹具驱动，令每帧 `sync_local_seat`
/// 真经 `apply_local_seat`；其余接缝原样委托 `FixedStepClient`，不建旁路模拟。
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

    fn snapshot(&self) -> Snapshot {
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

/// 单套 yaw 口径：`CameraState::default()` 的具名默认偏航（0）。
fn shared_yaw() -> f32 {
    CameraState::default().camera().yaw
}

fn hash(app: &ClientApp<BoundSeatDriver>) -> u64 {
    app.driver().sim().compute_state_hash()
}

fn snapshot_bytes(app: &ClientApp<BoundSeatDriver>) -> Vec<u8> {
    format!("{:?}", app.driver().sim().capture_snapshot()).into_bytes()
}

/// 源码级单套 yaw 判据：两路分支归一、每帧入口仍在、开局焦点只经
/// `opening_focus_pan` 单点换算，且 `set_opening_view` 只剩夹具 builder
/// 一处（不再出现在 `apply_local_seat` 的 else 分支）。
fn single_yaw_source_criterion(src: &str) -> bool {
    src.matches("self.camera.set_opening_view(&self.terrain);")
        .count()
        == 1
        && src.contains("let focus = self.seat_camera_pan.unwrap_or(OPENING_PAN);")
        && src.contains("crate::camera::opening_focus_pan(focus, &self.terrain)")
        && src.contains("self.sync_local_seat();")
}

/// 两路分支 + 三个入口 + 每帧入口的 yaw 与初始视角全部相等。
#[test]
fn both_branches_and_per_frame_entry_share_one_yaw() {
    let expected = shared_yaw();
    let fixture_pan = OPENING_PAN;
    // `with_local_seat` 的 `Some(pan)` 分支。
    let some_branch = bound_app().with_local_seat(1, Some(fixture_pan));
    // `with_local_seat` 的 `None` 分支（旧实现经 `set_opening_view` 带 -52°）。
    let none_branch = bound_app().with_local_seat(1, None);
    let expected_pan = w3_client::camera::opening_focus_pan(fixture_pan, &synthetic_terrain());
    // `apply_local_seat` 直接入口。
    let mut direct = bound_app();
    direct.apply_local_seat(1);
    // 单机 / 离屏夹具入口。
    let mut fixture = CameraState::new(2.5);
    fixture.set_opening_view(&synthetic_terrain());

    assert_eq!(some_branch.camera().yaw, expected);
    assert_eq!(none_branch.camera().yaw, expected);
    assert_eq!(direct.camera().yaw, expected);
    assert_eq!(fixture.camera().yaw, expected);
    assert_eq!(some_branch.camera().zoom, OPENING_ZOOM);
    assert_eq!(none_branch.camera().zoom, OPENING_ZOOM);
    assert_eq!(none_branch.camera().pan, expected_pan);
    assert_eq!(some_branch.camera().pan, expected_pan);
    assert_ne!(
        expected_pan, OPENING_PAN,
        "reason=focus_pan_is_not_absolute_focus"
    );
    // 元断言：夹具专用 -52° 与单套口径确有差别，判据非恒真。
    let legacy_fixture_yaw = -52.0_f32.to_radians();
    assert!((legacy_fixture_yaw - expected).abs() > 0.1);

    // 每帧入口：推进若干整数逻辑帧后逐帧核对，不推进模拟以外的状态。
    let mut per_frame = bound_app();
    for _ in 0..8 {
        per_frame.advance_with_ticks(TICKS_PER_LOGIC_FRAME);
        per_frame.sync_local_seat();
        assert_eq!(per_frame.camera().yaw, expected);
        assert_eq!(per_frame.camera().zoom, OPENING_ZOOM);
    }
    assert_eq!(per_frame.local_seat(), Some(1));
    assert!(single_yaw_source_criterion(APP_SRC));
    assert_eq!(TICKS_PER_SECOND / TICKS_PER_LOGIC_FRAME, 30);
}

/// 改坏验红：只修 `Some(pan)` 而漏判 else 分支（把夹具 -52° 带回真窗口）
/// 与经每帧入口注入夹具 yaw，两类缺陷态均必须让单套判据失败。
#[test]
fn defect_states_fail_single_yaw_criterion() {
    assert!(single_yaw_source_criterion(APP_SRC));
    // 缺陷态①：源码退回两路分支 + else 的 `set_opening_view`。
    let defective_src = APP_SRC.replace(
        "let focus = self.seat_camera_pan.unwrap_or(OPENING_PAN);\n        let pan = crate::camera::opening_focus_pan(focus, &self.terrain);\n        self.camera.set_initial_view(OPENING_ZOOM, pan);",
        "if let Some(pan) = self.seat_camera_pan {\n            self.camera.set_initial_view(OPENING_ZOOM, pan);\n        } else {\n            self.camera.set_opening_view(&self.terrain);\n        }",
    );
    assert_ne!(defective_src, APP_SRC, "reason=source_defect_must_apply");
    assert!(!single_yaw_source_criterion(&defective_src));

    // 缺陷态②：把夹具 -52° 经真实 `apply_camera` → `CameraState::apply`
    // 生产路径注入，运行时 yaw 判据必红；正式态通过。
    let formal = bound_app().with_local_seat(1, None);
    let mut injected = bound_app().with_local_seat(1, None);
    injected.apply_camera(CameraAction::Rotate(-52.0_f32.to_radians()));
    let yaw_is_shared =
        |app: &ClientApp<BoundSeatDriver>| (app.camera().yaw - shared_yaw()).abs() < 1.0e-6;
    assert!(yaw_is_shared(&formal));
    assert!(!yaw_is_shared(&injected));
    assert!((injected.camera().yaw - formal.camera().yaw).abs() > 0.1);
}

/// 视角 / yaw / 朝向派生与每帧入口不改确定性：逐帧状态哈希、快照字节、
/// `SNAPSHOT_VERSION` 与未操作相机的实例一致。
#[test]
fn camera_and_facing_operations_keep_per_frame_hash_and_snapshot() {
    let mut moved = bound_app();
    let mut plain = bound_app();
    let mut yaw_trace = Vec::new();
    for frame in 0..30 {
        moved.apply_camera(CameraAction::Pan([0.5, -0.25]));
        moved.apply_camera(CameraAction::Zoom(0.01));
        moved.apply_camera(CameraAction::Rotate(0.005));
        if frame % 6 == 0 {
            moved.apply_camera(CameraAction::Resize(1600, 900));
        }
        moved.sync_local_seat();
        plain.sync_local_seat();
        // 朝向派生只读，不经任何权威状态写入口。
        let derived = w3_render::facing_to_radians(49_152);
        assert!(derived.is_finite());
        let _ = w3_render::presentation_yaw(
            w3_render::Facing::from_discrete(49_152),
            w3_render::FacingDefectMode::None,
        );
        yaw_trace.push(moved.camera().yaw);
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
    assert_eq!(yaw_trace.len(), 30);
    assert!(yaw_trace.iter().all(|yaw| yaw.is_finite()));
    assert_eq!(
        moved.driver().sim().capture_snapshot().version,
        SNAPSHOT_VERSION
    );
    assert_eq!(moved.selection(), &BTreeSet::<u64>::new());
}
