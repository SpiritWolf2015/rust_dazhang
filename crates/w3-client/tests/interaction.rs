//! 批次 B 验收：HUD / 相机 / 输入翻译 / 命令提交 / 冻结边界 / 节拍接入。
//!
//! 全部用合成命令脚本与合成地形，不读取任何真实导出资产、不开 GPU 窗口、
//! 不引入墙钟（宿主时钟仅测其整数换算纯度）。核心断言：
//! - HUD 生命周期、相机操作后，`compute_state_hash()` 与快照逐字节不变，
//!   `SNAPSHOT_VERSION` 仍为 12；
//! - 60 Hz / 144 Hz 呈现节奏经宿主整数 tick 喂入后逐帧帧号与哈希一致；
//! - 命令只经 `submit_command` / `submit_gameplay_command`，执行帧由冻结
//!   帧号推导，坐标经 `freeze_f64` 冻结边界；
//! - 选中集合变化不生成命令、不改哈希；提交失败显式返回错误；
//! - `WindowEvent::Resized` 等价动作只改 aspect，MUST NOT 推进逻辑帧。

use w3_client::{
    ClientApp, ClientCommand, ClientError, FixedStepClient, FrameAdvance, HudAssetError, HudAssets,
    HudModel, InputAction, InputError, InputState, LEAD_FRAMES, MovabilityMap, ScreenMapper,
    StepDriver, TICKS_PER_LOGIC_FRAME, TICKS_PER_SECOND, ZH,
};
use w3_core::{
    AbilityDef, Command, CommandError, CommandKind, EffectDef, EffectKind, EntityId, Event, Frame,
    FrozenDefinitions, GameplayCommand, GameplayCommandKind, MatchConfig, RtsMatch, SCALE,
    SNAPSHOT_VERSION, SimFixed, Snapshot, StaticWorld, UnitDef, WorldView,
};
use w3_render::{Camera, ModelLibrary, ScreenProjection, TerrainMesh, TerrainVertex};

const SEED: u64 = 0x5eed;
const CONTENT_HASH: u64 = 0xC0FFEE;

fn spawn(x: i64, y: i64, owner: u8) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        1,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).unwrap(),
            y: SimFixed::from_int(y).unwrap(),
            hp: 100,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 10,
            attack_range: SimFixed::from_int(10).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    )
}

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

/// 装配一个带两个己方单位与一个敌方单位的客户端应用。
fn build_app() -> ClientApp<FixedStepClient> {
    let mut driver = FixedStepClient::new(SEED, CONTENT_HASH, StaticWorld::default());
    driver.submit_command(spawn(0, 0, 1)).unwrap();
    driver.submit_command(spawn(4, 0, 1)).unwrap();
    driver.submit_command(spawn(-4, 0, 2)).unwrap();
    let mut app = ClientApp::new(driver, synthetic_terrain(), ModelLibrary::default(), 0);
    // 推进一帧让 Spawn 生效（step 无参，由累加器整数 tick 驱动）。
    app.advance_with_ticks(TICKS_PER_LOGIC_FRAME);
    app
}

fn hash(app: &ClientApp<FixedStepClient>) -> u64 {
    app.driver().sim().compute_state_hash()
}

fn snapshot(app: &ClientApp<FixedStepClient>) -> Snapshot {
    app.driver().sim().capture_snapshot()
}

/// 稳定字节视图：内核未暴露快照字节编码，用 `Debug` 表示作为可观测代理，
/// 配合 `Snapshot: PartialEq` 逐字段相等断言。
fn snapshot_bytes(snapshot: &Snapshot) -> Vec<u8> {
    format!("{snapshot:?}").into_bytes()
}

/// 既有 interaction 单测未注入判据映射：空映射沿用「全部可移动」的
/// 旧行为契约（design D1 的 `unwrap_or(true)` 回落），仅适配 `apply` 新签名。
fn legacy_movability() -> MovabilityMap {
    MovabilityMap::new()
}

/// 按当前同源投影反推覆盖己方实体屏幕盒的框选矩形。
///
/// 经典方位校正为 -90° 后眼位翻到世界 -Z 侧，合成实体屏幕落点整体迁移到
/// 整窗之外，写死的 `[0,0]~[1280,720]` 不再覆盖它们。判据与
/// `commit_selection` 完全同源（`ScreenMapper::entity_screen_box`），只换算
/// 表现层拾取坐标，不触碰权威状态、命令语义与元断言判别力。
fn projected_selection_rect(
    mapper: &ScreenMapper,
    view: &WorldView,
    owner: u8,
) -> ([f64; 2], [f64; 2]) {
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    for entity in &view.entities {
        if !entity.alive || entity.owner != owner {
            continue;
        }
        let world = [
            entity.x as f64 / SCALE as f64,
            entity.y as f64 / SCALE as f64,
        ];
        let (lo, hi) = mapper.entity_screen_box(entity.id, world);
        for axis in 0..2 {
            min[axis] = min[axis].min(lo[axis]);
            max[axis] = max[axis].max(hi[axis]);
        }
    }
    assert!(
        min.iter().chain(max.iter()).all(|value| value.is_finite()),
        "reason=own_entities_have_projected_boxes"
    );
    ([min[0] - 8.0, min[1] - 8.0], [max[0] + 8.0, max[1] + 8.0])
}

/// 经 `ClientApp` 按同源投影矩形框选全部己方单位并断言选中非空。
fn select_all_projected(app: &mut ClientApp<FixedStepClient>) {
    let mapper = app.screen_mapper();
    let view = app.driver().sim().read_view();
    let (start, end) = projected_selection_rect(&mapper, &view, 1);
    app.apply_input(InputAction::SelectStart(start)).unwrap();
    app.apply_input(InputAction::SelectEnd(end)).unwrap();
    assert!(
        !app.selection().is_empty(),
        "reason=selection_via_projected_rect"
    );
}

// ---------------------------------------------------------------------------
// B4：HUD 只读，生命周期内权威状态哈希与快照不变
// ---------------------------------------------------------------------------

#[test]
fn hud_lifecycle_keeps_state_hash_and_snapshot_bytes() {
    let mut rendered = build_app();
    let mut plain = build_app();
    let ctx = egui::Context::default();

    for _ in 0..24 {
        // rendered 一侧反复派生 HUD 数据并用 egui 绘制（纯 CPU，无 GPU）。
        let model = rendered.hud_model();
        let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            w3_client::draw(ctx, &model, &ZH, HudAssets::text_only());
        });
        // 测试不接 GPU 后端，显式丢弃本帧纹理增量，满足 egui `TexturesDelta`
        // 的 Drop 契约（生产路径在 `ClientApp::render_one` 中真正消费）。
        let _drawn_shapes = output.shapes.len();
        output.drop_without_applying_deltas();

        rendered.advance_with_ticks(TICKS_PER_LOGIC_FRAME);
        plain.advance_with_ticks(TICKS_PER_LOGIC_FRAME);

        assert_eq!(
            hash(&rendered),
            hash(&plain),
            "HUD drawing changed the state hash"
        );
        assert_eq!(
            snapshot(&rendered),
            snapshot(&plain),
            "HUD drawing changed the snapshot"
        );
        assert_eq!(
            snapshot_bytes(&snapshot(&rendered)),
            snapshot_bytes(&snapshot(&plain)),
            "HUD drawing changed the snapshot bytes"
        );
        assert_eq!(snapshot(&rendered).version, SNAPSHOT_VERSION);
        assert_eq!(SNAPSHOT_VERSION, 24);
    }
}

#[test]
fn font_degradation_does_not_change_authoritative_state() {
    let ctx = egui::Context::default();
    // 显式空字体定义 MUST 被判为资源不可用（spec「资源缺失」Scenario）。
    assert_eq!(
        HudAssets::from_fonts(&ctx, egui::FontDefinitions::empty()),
        Err(HudAssetError::EmptyFontData)
    );
    // 启用 `default_fonts` 后内置字体数据非空，HUD 文字元素正常绘制。
    assert_eq!(HudAssets::prepare(&ctx), Ok(HudAssets::text_only()));

    // 降级路径：文字元素不绘制、几何元素仍呈现，权威状态不变。
    let mut degraded = build_app();
    let mut plain = build_app();
    for _ in 0..8 {
        let model = degraded.hud_model();
        let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            w3_client::draw(ctx, &model, &ZH, HudAssets::degraded());
        });
        let _drawn_shapes = output.shapes.len();
        output.drop_without_applying_deltas();
        degraded.advance_with_ticks(TICKS_PER_LOGIC_FRAME);
        plain.advance_with_ticks(TICKS_PER_LOGIC_FRAME);
        assert_eq!(hash(&degraded), hash(&plain));
        assert_eq!(snapshot(&degraded), snapshot(&plain));
        assert_eq!(snapshot(&degraded).version, SNAPSHOT_VERSION);
    }
}

#[test]
fn hud_assets_accept_available_font_definitions() {
    let ctx = egui::Context::default();
    // 提供非空字体数据时（例如人工拍板启用 default_fonts 后），资源准备成功。
    let mut fonts = egui::FontDefinitions::empty();
    fonts.font_data.insert(
        "synthetic".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(b"")),
    );
    assert_eq!(
        HudAssets::from_fonts(&ctx, fonts),
        Ok(HudAssets::text_only())
    );
}

#[test]
fn hud_model_is_read_only_projection() {
    let app = build_app();
    let view: WorldView = app.driver().sim().read_view();
    let snap = snapshot(&app);
    let mapper = app.screen_mapper();
    let events: Vec<Event> = Vec::new();
    let model = HudModel::collect(
        &view,
        &snap,
        app.selection(),
        &events,
        &mapper,
        app.selection().len() as u8,
    );
    assert_eq!(model.tick, view.tick);
    assert_eq!(model.units.len(), view.entities.len());
    assert_eq!(model.selected_count, 0);
    assert!(model.queue.is_empty());
    assert_eq!(snap.version, SNAPSHOT_VERSION);
}

// ---------------------------------------------------------------------------
// B5：相机操作不改哈希与快照
// ---------------------------------------------------------------------------

#[test]
fn camera_operations_keep_state_hash_and_snapshot_v11() {
    use w3_client::CameraAction;

    let mut moved = build_app();
    let mut plain = build_app();
    for step in 0..24 {
        moved.apply_camera(CameraAction::Pan([8.0, -4.0]));
        moved.apply_camera(CameraAction::Zoom(0.05));
        moved.apply_camera(CameraAction::Rotate(0.02));
        if step % 4 == 0 {
            moved.apply_camera(CameraAction::Resize(1600, 900));
        }
        let _matrix = moved.camera();

        moved.advance_with_ticks(TICKS_PER_LOGIC_FRAME);
        plain.advance_with_ticks(TICKS_PER_LOGIC_FRAME);
        assert_eq!(
            hash(&moved),
            hash(&plain),
            "camera operations changed the state hash"
        );
        assert_eq!(
            snapshot(&moved),
            snapshot(&plain),
            "camera operations changed the snapshot"
        );
        assert_eq!(snapshot(&moved).version, SNAPSHOT_VERSION);
        assert_eq!(snapshot(&moved).defs_hash, snapshot(&plain).defs_hash);
    }
}

#[test]
fn with_initial_camera_is_presentation_only() {
    // 初始相机 builder（拉近到局部战场）只改表现层位姿，不推进逻辑帧、
    // 不改状态哈希 / 快照，且 MVP 矩阵与默认相机确实不同（builder 生效）。
    let terrain = synthetic_terrain();

    let default_driver = FixedStepClient::new(SEED, CONTENT_HASH, StaticWorld::default());
    let default_app = ClientApp::new(default_driver, terrain.clone(), ModelLibrary::default(), 0);
    let default_view_proj = default_app.camera().matrix(&terrain);

    let focused_driver = FixedStepClient::new(SEED, CONTENT_HASH, StaticWorld::default());
    let focused = ClientApp::new(focused_driver, terrain.clone(), ModelLibrary::default(), 0)
        .with_initial_camera(3.5, [-92.0, 0.0]);
    let focused_view_proj = focused.camera().matrix(&terrain);

    assert_ne!(
        default_view_proj.to_cols_array(),
        focused_view_proj.to_cols_array(),
        "初始相机必须改变 MVP，证明 builder 生效"
    );
    // 未推进逻辑帧、权威状态与全新 app 一致（纯表现层）。
    assert_eq!(focused.driver().sim().read_view().tick, 0);
    assert_eq!(hash(&focused), hash(&default_app), "初始相机不得改状态哈希");
    assert_eq!(
        snapshot(&focused),
        snapshot(&default_app),
        "初始相机不得改快照"
    );
}

#[test]
fn resize_only_changes_aspect_and_never_steps() {
    use w3_client::CameraAction;

    let mut app = build_app();
    let tick_before = app.driver().sim().read_view().tick;
    let hash_before = hash(&app);
    for _ in 0..32 {
        app.apply_camera(CameraAction::Resize(1920, 1080));
    }
    // Resize 是纯表现层动作：帧号与哈希不变（MUST NOT 触发 step()）。
    assert_eq!(app.driver().sim().read_view().tick, tick_before);
    assert_eq!(hash(&app), hash_before);
}

// ---------------------------------------------------------------------------
// B2：宿主整数 tick 节拍接入，双刷新率逐帧一致
// ---------------------------------------------------------------------------

/// 按 `refresh_hz` 呈现节奏喂整数 tick，返回逐帧 `(tick, hash)` 序列。
fn host_replay(refresh_hz: u64, seconds: u64) -> Vec<(u64, u64)> {
    let ticks_per_redraw = TICKS_PER_SECOND / refresh_hz;
    assert_eq!(ticks_per_redraw * refresh_hz, TICKS_PER_SECOND);
    let mut app = build_app();
    let mut trace = Vec::new();
    for _ in 0..(refresh_hz * seconds) {
        let plan: FrameAdvance = app.advance_with_ticks(ticks_per_redraw);
        // 每个整数逻辑帧推进后记录帧号与权威状态哈希。
        let steps = plan.steps;
        if steps > 0 {
            // 累加器在一轮内可能推进多帧；逐帧哈希由「末尾 tick + 对拍实例」保证，
            // 这里记录本轮末尾帧号，并与 30 Hz 基准逐帧比对。
            trace.push((app.driver().sim().read_view().tick, hash(&app)));
        }
    }
    trace
}

#[test]
fn host_tick_source_is_refresh_rate_independent() {
    let at_60 = host_replay(60, 2);
    let at_144 = host_replay(144, 2);
    // 两种呈现节奏在同一整数 tick 总量下推进相同逻辑帧数、逐帧哈希一致。
    assert_eq!(at_60, at_144);
    assert_eq!(at_60.len() as u64, 60);
    for (index, (tick, _)) in at_60.iter().enumerate() {
        assert_eq!(*tick, index as u64 + 2);
    }
}

#[test]
fn step_never_receives_delta_and_advances_integer_frames_only() {
    let mut app = build_app();
    let before = app.driver().sim().read_view().tick;
    // 半个逻辑帧：0 个整数帧。
    let half = app.advance_with_ticks(TICKS_PER_LOGIC_FRAME / 2);
    assert_eq!(half.steps, 0);
    assert_eq!(app.driver().sim().read_view().tick, before);
    // 补齐半帧：恰好 1 个整数帧，余数归零。
    let full = app.advance_with_ticks(TICKS_PER_LOGIC_FRAME / 2);
    assert_eq!(full.steps, 1);
    assert_eq!(app.driver().sim().read_view().tick, before + 1);
    assert!((full.alpha - 0.0).abs() < 1e-6);
}

#[test]
fn host_clock_is_integer_only() {
    use w3_client::HostClock;
    let mut clock = HostClock::new();
    // 首次 poll 为 0（未启动），随后只产出整数 tick，绝不外泄 Instant。
    let first = clock.poll_ticks();
    let second = clock.poll_ticks();
    assert_eq!(first, 0);
    assert!(
        second < TICKS_PER_SECOND,
        "host clock only produces integer ticks"
    );
}

// ---------------------------------------------------------------------------
// B3：输入翻译 → 命令
// ---------------------------------------------------------------------------

#[test]
fn selection_is_presentation_only_and_never_generates_commands() {
    let mut app = build_app();
    let hash_before = hash(&app);
    let tick_before = app.driver().sim().read_view().tick;
    let commands = app
        .apply_input(InputAction::SelectStart([600.0, 340.0]))
        .unwrap();
    assert!(commands.is_empty());
    let commands = app
        .apply_input(InputAction::SelectDrag([700.0, 420.0]))
        .unwrap();
    assert!(commands.is_empty());
    let commands = app
        .apply_input(InputAction::SelectEnd([700.0, 420.0]))
        .unwrap();
    assert!(
        commands.is_empty(),
        "selection MUST NOT generate authoritative commands"
    );
    assert_eq!(hash(&app), hash_before, "selection changed the state hash");
    assert_eq!(app.driver().sim().read_view().tick, tick_before);
}

#[test]
fn context_action_generates_move_with_frozen_frame_and_frozen_coords() {
    let mut app = build_app();
    let mut plain = build_app();
    let view = app.driver().sim().read_view();
    let mapper = app.screen_mapper();
    // 框选全部己方单位（按同源投影反推屏幕矩形覆盖实体屏幕盒）。
    let world = [0.0, 0.0];
    let center = mapper.world_to_screen(world);
    select_all_projected(&mut app);

    // 取远离单位占位包围盒的空地点，确保右键走 Move 而非 Attack 分支。
    let target_point = [center[0] + 320.0, center[1] + 220.0];
    let commands = app
        .apply_input(InputAction::ContextAction(target_point))
        .unwrap();
    assert!(
        !commands.is_empty(),
        "right click should generate a move command"
    );
    for command in &commands {
        match command {
            ClientCommand::Simulation(Command { kind, .. }) => {
                assert!(matches!(kind, CommandKind::Move { .. }));
            }
            other => panic!("unexpected command: {other:?}"),
        }
        let ClientCommand::Simulation(command) = command else {
            unreachable!()
        };
        // 执行帧由冻结整数帧号推导（MUST NOT 用墙钟 / 呈现帧号）。
        assert_eq!(command.execute_frame.value(), view.tick + LEAD_FRAMES);
        assert_eq!(command.player_id, 1);
        if let CommandKind::Move { x, y, .. } = command.kind {
            // 坐标必须是冻结边界产出的 SimFixed（raw 为 Q47.16 整数）。
            let expected = app.screen_mapper().freeze_point(target_point).unwrap();
            assert_eq!(x, expected.0);
            assert_eq!(y, expected.1);
            let _ = (x.raw(), y.raw());
        }
    }
    // 命令经公开 submit_command 入队会合法改变内核队列计数（参与哈希），
    // 这是权威状态所有者的行为，不是表现层反写；此处只断言命令结构正确。
    // 「表现层只读」由框选 / HUD / 相机三类不改哈希的验收覆盖。
    plain.advance_with_ticks(0);
    assert_eq!(hash(&plain), hash(&build_app()));
}

#[test]
fn gameplay_actions_generate_cast_train_cancel_train() {
    let mut app = build_app();
    select_all_projected(&mut app);

    let train = app.apply_input(InputAction::Train).unwrap();
    assert_eq!(train.len(), 1);
    assert!(matches!(
        train[0],
        ClientCommand::Gameplay(ref c) if matches!(c.kind, GameplayCommandKind::Train { .. })
    ));

    let cancel = app.apply_input(InputAction::CancelTrain).unwrap();
    assert!(matches!(
        cancel[0],
        ClientCommand::Gameplay(ref c) if matches!(c.kind, GameplayCommandKind::CancelTrain { .. })
    ));

    // 施法：以敌方单位屏幕点为目标的拾取。
    let view = app.driver().sim().read_view();
    let mapper = app.screen_mapper();
    let enemy = view
        .entities
        .iter()
        .find(|e| e.owner == 2)
        .expect("enemy unit exists");
    let enemy_screen =
        mapper.world_to_screen([enemy.x as f64 / SCALE as f64, enemy.y as f64 / SCALE as f64]);
    let cast = app.apply_input(InputAction::Cast(enemy_screen)).unwrap();
    assert!(matches!(
        cast[0],
        ClientCommand::Gameplay(ref c) if matches!(c.kind, GameplayCommandKind::Cast { .. })
    ));
}

#[test]
fn input_errors_are_explicit_not_silent() {
    let mut app = build_app();
    // 无选中单位：需要施法者 / 生产者的动作显式报错。
    assert_eq!(
        app.apply_input(InputAction::Train),
        Err(w3_client::ClientError::Input(InputError::NoSelection))
    );
    assert_eq!(
        app.apply_input(InputAction::CancelTrain),
        Err(w3_client::ClientError::Input(InputError::NoSelection))
    );
    assert_eq!(
        app.apply_input(InputAction::ContextAction([640.0, 360.0])),
        Err(w3_client::ClientError::Input(InputError::NoSelection))
    );
    // 非法屏幕坐标经冻结边界显式拒绝。
    let bad = ScreenMapper::new(-1.0, 720.0, 256.0, [0.0, 0.0], 1.0);
    assert_eq!(
        bad.freeze_point([f64::NAN, 0.0]),
        Err(InputError::InvalidScreenPoint)
    );
}

#[test]
fn frame_in_past_submission_is_an_explicit_error() {
    let mut app = build_app();
    // 构造一条执行帧早于当前冻结帧的命令：内核 MUST 显式拒绝，不静默降级。
    let stale = Command::new(Frame::new(0), 1, 99, CommandKind::Noop);
    let result = app.driver_mut().enqueue(ClientCommand::Simulation(stale));
    assert!(
        result.is_err(),
        "frame in the past must be rejected explicitly"
    );
    assert_eq!(
        result.unwrap_err(),
        ClientError::Command(CommandError::FrameInPast)
    );
    assert!(EntityId::new(1).is_some());
}

#[test]
fn commands_carry_frozen_execute_frame_player_and_sequence() {
    let mut app = build_app();
    select_all_projected(&mut app);
    let tick = app.driver().sim().read_view().tick;
    let train = app.apply_input(InputAction::Train).unwrap();
    let ClientCommand::Gameplay(command) = &train[0] else {
        panic!("expected gameplay command")
    };
    assert_eq!(command.execute_frame, Frame::new(tick + LEAD_FRAMES));
    assert_eq!(command.player_id, 1);
    assert!(command.sequence >= 1);
    // 再提交可正常入队（只经公开 API）。
    assert!(
        app.driver_mut()
            .enqueue(ClientCommand::Gameplay(*command))
            .is_ok()
    );
}

// ---------------------------------------------------------------------------
// 拾取映射与呈现投影一致（真实窗口框选 / 命中验收的 CPU 回归）
// ---------------------------------------------------------------------------

#[test]
fn selection_uses_the_render_projection() {
    let mut app = build_app();
    let view = app.driver().sim().read_view();
    let entity = view.entities.first().expect("synthetic unit exists");
    let world = [
        entity.x as f64 / SCALE as f64,
        entity.y as f64 / SCALE as f64,
    ];

    let projected = app.screen_mapper().world_to_screen(world);
    let linear = ScreenMapper::new(1280.0, 720.0, 256.0, [0.0, 0.0], 1.0).world_to_screen(world);
    assert!(
        (projected[0] - linear[0]).abs() > 1.0 || (projected[1] - linear[1]).abs() > 1.0,
        "注入的精确投影必须与旧线性映射不同"
    );

    // 按「渲染投影算出的单位屏幕点」拖一个小框，必须命中该单位。
    app.apply_input(InputAction::SelectStart([
        projected[0] - 8.0,
        projected[1] - 8.0,
    ]))
    .unwrap();
    app.apply_input(InputAction::SelectEnd([
        projected[0] + 8.0,
        projected[1] + 8.0,
    ]))
    .unwrap();
    assert!(
        app.selection().contains(&entity.id),
        "框选按呈现投影计算的单位屏幕点应命中该单位"
    );
}

#[test]
fn rotated_content_viewports_pick_the_rendered_instance() {
    use w3_client::viewport::ViewportLayout;
    use w3_render::{BakedModel, BakedTriangle, FrameInput, Model, Scene};

    let terrain = synthetic_terrain();
    let view = WorldView {
        tick: 0,
        rng: 0,
        entities: vec![w3_core::EntityView {
            id: 1,
            x: 30 * SCALE,
            y: -20 * SCALE,
            facing: 0,
            speed: SCALE,
            hp: 100,
            owner: 1,
            alive: true,
            has_target: false,
        }],
    };
    let mut library = ModelLibrary::default();
    library.insert("probe", Model::default());
    library.bind_entity(1, "probe");
    let mut scene = Scene::default();
    scene.set_entity_models(std::collections::BTreeMap::from([(
        "probe".into(),
        BakedModel {
            triangles: vec![BakedTriangle::colored(
                // 网格偏离逻辑原点，防止占位回退盒碰巧命中渲染点。
                [
                    [4586.0, -5.0, 0.0],
                    [4618.0, -7.0, 1.0],
                    [4602.0, 10.0, 19.0],
                ],
                [[0.0, 0.0, 1.0]; 3],
                [[1.0; 4]; 3],
            )],
        },
    )]));
    scene.consume(
        FrameInput {
            view: &view,
            events: &[],
        },
        &library,
    );
    for (width, height) in [(1280, 720), (960, 720)] {
        let viewport = ViewportLayout::from_physical(width, height, 1.0).content_viewport(1.0);
        let [x, y, w, h] = viewport.rect().map(f64::from);
        for yaw in [0.0, 0.71] {
            let camera = Camera::new(viewport.aspect())
                .with_pan([-64.0, -64.0])
                .with_yaw(yaw);
            let projection = viewport.projection(&camera, &terrain);
            let boxes = scene.entity_screen_boxes(&terrain, &projection);
            let base_mapper =
                ScreenMapper::new(f64::from(width), f64::from(height), 256.0, [0.0; 2], 1.0)
                    .with_projection(projection);
            let mapper = base_mapper.clone().with_entity_boxes(boxes);
            let missing_box = base_mapper.clone().with_entity_boxes(Default::default());
            let gpu = camera.matrix(&terrain);
            let projected: Vec<_> = scene
                .build_vertices_with_occlusion(&terrain, Some(&camera))
                .iter()
                .filter(|v| v.surface < 0.0)
                .map(|v| {
                    let ndc = gpu.project_point3(v.position.into());
                    [
                        x + (1.0 + f64::from(ndc.x)) * w / 2.0,
                        y + (1.0 - f64::from(ndc.y)) * h / 2.0,
                    ]
                })
                .collect();
            assert_eq!(projected.len(), 3);
            let [cx, cy] = [0, 1].map(|axis| projected.iter().map(|p| p[axis]).sum::<f64>() / 3.0);
            assert!(cx > x && cx < x + w && cy > y && cy < y + h);
            for (start, end) in [
                ([cx, cy], [cx, cy]),
                ([cx - 12.0, cy - 12.0], [cx + 12.0, cy + 12.0]),
            ] {
                for (mapper, expected) in [
                    (&mapper, &[1_u64][..]),
                    (&missing_box, &[][..]),
                    (&base_mapper, &[][..]),
                ] {
                    let mut input = InputState::new(1);
                    for action in [InputAction::SelectStart(start), InputAction::SelectEnd(end)] {
                        assert!(
                            input
                                .apply(action, &view, mapper, &[], &legacy_movability())
                                .unwrap()
                                .is_empty()
                        );
                    }
                    assert_eq!(
                        input.selection().iter().copied().collect::<Vec<_>>(),
                        expected,
                        "{width}x{height}, yaw {yaw}, from {start:?} to {end:?}"
                    );
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 高 DPI 坐标空间一致性 / 玩法定义生效（第四轮真窗口反馈的 CPU 回归）
// ---------------------------------------------------------------------------

/// 复现用户环境：物理 2880×1620、逻辑 1920×1080、`scale_factor = 1.5`。
fn dpi_mapper(physical: [f64; 2], logical: [f64; 2]) -> ScreenMapper {
    let terrain = synthetic_terrain();
    let aspect = (physical[0] / physical[1]) as f32;
    let camera = Camera::new(aspect);
    let projection =
        ScreenProjection::new(&camera, &terrain, physical[0] as f32, physical[1] as f32);
    let extent = (terrain.columns.max(terrain.rows) as f64 * terrain.cell_size as f64).max(1.0);
    ScreenMapper::new(physical[0], physical[1], extent, [0.0, 0.0], 1.0)
        .with_projection(projection)
        .with_pixels_per_point(physical[0] / logical[0])
}

#[test]
fn logical_coordinates_are_physical_divided_by_scale_factor() {
    let physical = [2880.0, 1620.0];
    let logical = [1920.0, 1080.0];
    let mapper = dpi_mapper(physical, logical);
    assert_eq!(mapper.logical_size(), logical);

    let world = [8.0, -4.0];
    let physical_point = mapper.world_to_screen(world);
    let logical_point = mapper.to_logical(physical_point);
    assert!((logical_point[0] - physical_point[0] / 1.5).abs() < 1e-9);
    assert!((logical_point[1] - physical_point[1] / 1.5).abs() < 1e-9);

    // 与「直接按逻辑视口尺寸构造的投影」逐位一致：证明 HUD 逻辑坐标
    // 与 3D 呈现在同一逻辑视口内对齐，不再整体偏移 1.5 倍。
    let terrain = synthetic_terrain();
    let camera = Camera::new((logical[0] / logical[1]) as f32);
    let logical_projection =
        ScreenProjection::new(&camera, &terrain, logical[0] as f32, logical[1] as f32);
    let expected = logical_projection.world_to_screen(world);
    assert!((logical_point[0] - expected[0]).abs() < 1e-6);
    assert!((logical_point[1] - expected[1]).abs() < 1e-6);

    let bounds = mapper.unit_screen_bounds(world);
    let (logical_min, logical_max) = mapper.to_logical_bounds(bounds);
    assert!((logical_min[0] - bounds.0[0] / 1.5).abs() < 1e-9);
    assert!((logical_max[1] - bounds.1[1] / 1.5).abs() < 1e-9);
}

#[test]
fn hud_marks_all_alive_units_in_logical_coordinates() {
    let app = build_app();
    let view: WorldView = app.driver().sim().read_view();
    let snap = snapshot(&app);
    let mapper = dpi_mapper([2880.0, 1620.0], [1920.0, 1080.0]);
    let events: Vec<Event> = Vec::new();
    let selection = std::collections::BTreeSet::new();

    let model = HudModel::collect(&view, &snap, &selection, &events, &mapper, 1);
    // 所有存活单位（含未选中的敌方）都必须有 HUD 标记，拾取对象才可见。
    assert_eq!(model.units.len(), view.entities.len());
    assert!(model.units.iter().any(|unit| unit.owner == 2));
    assert_eq!(model.local_player, 1);

    for unit in &model.units {
        let entity = view
            .entities
            .iter()
            .find(|entity| entity.id == unit.id)
            .expect("unit exists in view");
        let world = [
            entity.x as f64 / SCALE as f64,
            entity.y as f64 / SCALE as f64,
        ];
        let (_, expected_max) = mapper.to_logical_bounds(mapper.unit_screen_bounds(world));
        assert!(
            (f64::from(unit.bounds_max[0]) - expected_max[0]).abs() < 1e-3,
            "HUD 包围盒必须是逻辑坐标"
        );
        assert!(
            (f64::from(unit.bounds_max[1]) - expected_max[1]).abs() < 1e-3,
            "HUD 包围盒必须是逻辑坐标"
        );
    }
}

#[test]
fn physical_mouse_picks_enemy_under_high_dpi() {
    let mapper = dpi_mapper([2880.0, 1620.0], [1920.0, 1080.0]);
    let app = build_app();
    let view: WorldView = app.driver().sim().read_view();
    let events: Vec<Event> = Vec::new();
    let mut input = InputState::new(1);

    // 物理像素框选：矩形按同源投影反推（高 DPI 与新方位共用同一真值源）。
    let (start, end) = projected_selection_rect(&mapper, &view, 1);
    input
        .apply(
            InputAction::SelectStart(start),
            &view,
            &mapper,
            &events,
            &legacy_movability(),
        )
        .unwrap();
    input
        .apply(
            InputAction::SelectEnd(end),
            &view,
            &mapper,
            &events,
            &legacy_movability(),
        )
        .unwrap();
    assert!(!input.selection().is_empty());

    // 点敌方单位包围盒中心（物理像素），Cast 必须生成玩法命令。
    let enemy = view
        .entities
        .iter()
        .find(|entity| entity.owner == 2)
        .expect("enemy exists");
    let world = [enemy.x as f64 / SCALE as f64, enemy.y as f64 / SCALE as f64];
    let (min, max) = mapper.unit_screen_bounds(world);
    let center = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
    let commands = input
        .apply(
            InputAction::Cast(center),
            &view,
            &mapper,
            &events,
            &legacy_movability(),
        )
        .unwrap();
    assert!(matches!(
        commands[0],
        ClientCommand::Gameplay(ref command)
            if matches!(command.kind, GameplayCommandKind::Cast { .. })
    ));
}

#[test]
fn frozen_definitions_make_train_and_cast_effective() {
    let unit = UnitDef {
        hp: 100,
        mana: 100,
        speed_raw: SimFixed::from_int(3).unwrap().raw(),
        damage: 10,
        range_raw: SimFixed::from_int(10).unwrap().raw(),
        supply: 1,
        train_frames: 30,
    };
    let ability = AbilityDef {
        semantic_code: 0,
        levels: Vec::new(),
        mana_cost: 10,
        cooldown_frames: 5,
        cast_frames: 3,
        behavior: 0,
        effects: vec![EffectDef {
            kind: EffectKind::Damage,
            amount: 30,
            duration_frames: 0,
        }],
    };
    // 与 example 的 `synthetic_defs` 同构：unit_def 1 / ability 10。
    let defs = FrozenDefinitions::new(vec![(1, unit)], vec![(10, ability)], Vec::new(), Vec::new())
        .unwrap();
    let config = MatchConfig {
        seed: SEED,
        logic_fps: 30,
        content_hash: CONTENT_HASH,
    };
    let mut sim = RtsMatch::create_with_definitions(config, StaticWorld::default(), defs);
    sim.submit_command(spawn(0, 0, 1)).unwrap();
    sim.submit_command(spawn(1, 0, 2)).unwrap();
    sim.step();

    let caster = EntityId::new(1).unwrap();
    let target = EntityId::new(2).unwrap();
    let frame = Frame::new(sim.read_view().tick + 1);
    sim.submit_gameplay_command(GameplayCommand::new(
        frame,
        1,
        1,
        GameplayCommandKind::Train {
            producer: caster,
            unit_def: 1,
            is_building: false,
        },
    ))
    .unwrap();
    sim.submit_gameplay_command(GameplayCommand::new(
        frame,
        1,
        2,
        GameplayCommandKind::Cast {
            caster,
            ability: 10,
            target,
        },
    ))
    .unwrap();
    // 命令执行帧为 `tick + 1`，需推进两帧才会被内核执行。
    for _ in 0..2 {
        sim.step();
    }

    let snap = sim.capture_snapshot();
    assert!(
        snap.positions
            .iter()
            .any(|position| !position.gameplay.production.is_empty()),
        "注入冻结定义后 T 生产必须写入生产队列"
    );
    assert!(
        snap.positions
            .iter()
            .any(|position| position.gameplay.cast.is_some()),
        "注入冻结定义后 Q 施法必须进入引导运行态"
    );
}

#[test]
fn client_app_train_command_reaches_the_kernel() {
    let unit = UnitDef {
        hp: 100,
        mana: 100,
        speed_raw: SimFixed::from_int(3).unwrap().raw(),
        damage: 10,
        range_raw: SimFixed::from_int(10).unwrap().raw(),
        supply: 1,
        train_frames: 30,
    };
    let defs = FrozenDefinitions::new(vec![(1, unit)], Vec::new(), Vec::new(), Vec::new()).unwrap();
    let config = MatchConfig {
        seed: SEED,
        logic_fps: 30,
        content_hash: CONTENT_HASH,
    };
    let mut sim = RtsMatch::create_with_definitions(config, StaticWorld::default(), defs);
    sim.submit_command(spawn(0, 0, 1)).unwrap();
    let driver = FixedStepClient::from_match(sim);
    let mut app = ClientApp::new(driver, synthetic_terrain(), ModelLibrary::default(), 100);
    app.advance_with_ticks(TICKS_PER_LOGIC_FRAME);

    // 真窗口路径：框选 → 按 T → 命令经 ClientApp 提交 → 内核生效。
    select_all_projected(&mut app);
    let commands = app.apply_input(InputAction::Train).unwrap();
    assert!(matches!(
        commands[0],
        ClientCommand::Gameplay(ref command)
            if matches!(command.kind, GameplayCommandKind::Train { .. })
    ));
    for _ in 0..3 {
        app.advance_with_ticks(TICKS_PER_LOGIC_FRAME);
    }
    let snap = app.driver().sim().capture_snapshot();
    assert!(
        snap.positions
            .iter()
            .any(|position| !position.gameplay.production.is_empty()),
        "T 生产命令必须经 ClientApp 提交并在内核生效"
    );
}

/// 单一真值源回归：注入真实模型屏幕包围盒后，框选命中与 HUD 标记锚点都
/// 以它为准，替代旧 `unit_screen_bounds`（24 世界单位四面体近全屏巨框）。
/// 复现用户「选框不贴合模型、选不上」的问题域：box 中心点应精确命中，
/// box 外的点（即便落在旧巨框内）不应命中。
#[test]
fn entity_screen_boxes_drive_selection_and_hud_center() {
    use w3_core::EntityView;

    // 单个己方实体，逻辑坐标 (0,0)。
    let view = WorldView {
        tick: 0,
        rng: 0,
        entities: vec![EntityView {
            id: 1,
            x: 0,
            y: 0,
            facing: 0,
            speed: 3 * SCALE,
            hp: 100,
            owner: 1,
            alive: true,
            has_target: false,
        }],
    };
    let events: Vec<Event> = Vec::new();

    // 真实模型投影出的紧凑 box（模拟 Scene::entity_screen_boxes 产物）。
    let model_box: ([f64; 2], [f64; 2]) = ([600.0, 380.0], [640.0, 440.0]);
    let mut boxes = std::collections::BTreeMap::new();
    boxes.insert(1u64, model_box);
    let mapper = ScreenMapper::new(1280.0, 720.0, 256.0, [0.0, 0.0], 1.0)
        .with_projection(ScreenProjection::new(
            &Camera::new(1280.0 / 720.0),
            &synthetic_terrain(),
            1280.0,
            720.0,
        ))
        .with_entity_boxes(boxes);

    // ① HUD 标记中心 / 命中包围盒 = 注入的真实 box（非旧口径）。
    let center = mapper.entity_screen_center(1, [0.0, 0.0]);
    assert!((center[0] - 620.0).abs() < 1.0e-6);
    assert!((center[1] - 410.0).abs() < 1.0e-6);
    let (min, max) = mapper.entity_screen_box(1, [0.0, 0.0]);
    assert_eq!(min, model_box.0);
    assert_eq!(max, model_box.1);
    // 旧 HUD 锚点 `world_to_screen`（低空四面体平面）与真实模型 box 中心
    // 明显不同——证明注入后确实换了真值源、不再用错位旧口径。
    let old_anchor = mapper.world_to_screen([0.0, 0.0]);
    assert!(
        (old_anchor[0] - center[0]).hypot(old_anchor[1] - center[1]) > 1.0,
        "真实模型中心不应等于旧低空平面锚点 old={old_anchor:?} new={center:?}"
    );

    // ② 在真实 box 中心单击 → 选中该实体。
    let mut input = InputState::new(1);
    input
        .apply(
            InputAction::SelectStart(center),
            &view,
            &mapper,
            &events,
            &legacy_movability(),
        )
        .unwrap();
    input
        .apply(
            InputAction::SelectEnd(center),
            &view,
            &mapper,
            &events,
            &legacy_movability(),
        )
        .unwrap();
    assert!(input.selection().contains(&1), "box 中心单击应选中实体");

    // ③ 在真实 box 外的远点单击 → 不应选中（旧四面体巨框会误中，现已消除）。
    let outside = [min[0] - 60.0, min[1] - 60.0];
    assert!(
        outside[0] < min[0] || outside[0] > max[0] || outside[1] < min[1] || outside[1] > max[1],
        "该点必须落在真实 box 之外"
    );
    let mut input2 = InputState::new(1);
    input2
        .apply(
            InputAction::SelectStart(outside),
            &view,
            &mapper,
            &events,
            &legacy_movability(),
        )
        .unwrap();
    input2
        .apply(
            InputAction::SelectEnd(outside),
            &view,
            &mapper,
            &events,
            &legacy_movability(),
        )
        .unwrap();
    assert!(
        !input2.selection().contains(&1),
        "真实 box 外的点不应选中（旧四面体巨框会误中，现已消除）"
    );
}

/// W1 回归：已注入 boxes 但某实体缺 id（首帧前 scene 空、运行时新实体尚未
/// consume、相机背后被投影过滤）时，`entity_screen_box` 不得回退旧的 24 单位
/// 四面体巨框（否则一框选中全屏、B10③ 复现），应收敛为紧致 box。
#[test]
fn entity_screen_box_missing_id_never_falls_back_to_giant_box() {
    use w3_core::EntityView;

    // 只给 id=2 注入真实 box；id=1 故意缺 id。
    let mut boxes = std::collections::BTreeMap::new();
    boxes.insert(2u64, ([600.0, 380.0], [640.0, 440.0]));
    let mapper = ScreenMapper::new(1280.0, 720.0, 256.0, [0.0, 0.0], 1.0)
        .with_projection(ScreenProjection::new(
            &Camera::new(1280.0 / 720.0),
            &synthetic_terrain(),
            1280.0,
            720.0,
        ))
        .with_entity_boxes(boxes);

    // 缺 id 的 box 紧致（宽高 = 2*PICK_RADIUS=48），远小于旧巨框。
    let (min, max) = mapper.entity_screen_box(1, [0.0, 0.0]);
    assert!(
        (max[0] - min[0]) <= 48.0 && (max[1] - min[1]) <= 48.0,
        "缺 id 不得回退旧四面体巨框，实际 {}x{}",
        max[0] - min[0],
        max[1] - min[1]
    );
    // 未注入 boxes（合成 mapper）仍走旧口径，既有单测零改动。
    let bare = ScreenMapper::new(1280.0, 720.0, 256.0, [0.0, 0.0], 1.0);
    let (bmin, bmax) = bare.entity_screen_box(1, [0.0, 0.0]);
    let (omin, omax) = bare.unit_screen_bounds([0.0, 0.0]);
    assert_eq!(bmin, omin);
    assert_eq!(bmax, omax);

    // 端到端：缺 id 实体不会因巨框被「隔空」拖框误选。
    let view = WorldView {
        tick: 0,
        rng: 0,
        entities: vec![EntityView {
            id: 1,
            x: 0,
            y: 0,
            facing: 0,
            speed: 3 * SCALE,
            hp: 100,
            owner: 1,
            alive: true,
            has_target: false,
        }],
    };
    let events: Vec<Event> = Vec::new();
    let far = [50.0, 50.0]; // 远离逻辑点中心的屏幕角落
    let mut input = InputState::new(1);
    input
        .apply(
            InputAction::SelectStart(far),
            &view,
            &mapper,
            &events,
            &legacy_movability(),
        )
        .unwrap();
    input
        .apply(
            InputAction::SelectEnd(far),
            &view,
            &mapper,
            &events,
            &legacy_movability(),
        )
        .unwrap();
    assert!(
        !input.selection().contains(&1),
        "缺 id 实体不得被远处拖框因巨框误选"
    );
}

/// W3 回归：HUD 真的消费注入的 box（端到端），而非仅 mapper 内部自洽。
/// 断言 `HudModel::collect` 产出的单位 bounds_min/max 等于注入 box（经
/// to_logical 换算）；若 HUD 仍读旧锚点 / 旧巨框，此断言失败。
#[test]
fn hud_collect_uses_injected_entity_box_bounds() {
    let app = build_app();
    let view: WorldView = app.driver().sim().read_view();
    let snap = snapshot(&app);
    let entity_id = view.entities[0].id;

    let injected: ([f64; 2], [f64; 2]) = ([300.0, 200.0], [340.0, 260.0]);
    let mut boxes = std::collections::BTreeMap::new();
    boxes.insert(entity_id, injected);
    // pixels_per_point=2.0 → 逻辑坐标为物理坐标的一半。
    let mapper = ScreenMapper::new(1280.0, 720.0, 256.0, [0.0, 0.0], 1.0)
        .with_projection(ScreenProjection::new(
            &Camera::new(1280.0 / 720.0),
            &synthetic_terrain(),
            1280.0,
            720.0,
        ))
        .with_pixels_per_point(2.0)
        .with_entity_boxes(boxes);

    let hud = HudModel::collect(&view, &snap, &Default::default(), &[], &mapper, 1);
    let unit = hud.units.iter().find(|u| u.id == entity_id).unwrap();
    assert!(
        (unit.bounds_min[0] - 150.0).abs() < 1.0
            && (unit.bounds_min[1] - 100.0).abs() < 1.0
            && (unit.bounds_max[0] - 170.0).abs() < 1.0
            && (unit.bounds_max[1] - 130.0).abs() < 1.0,
        "HUD bounds 应等于注入 box 的 to_logical，实际 min={:?} max={:?}",
        unit.bounds_min,
        unit.bounds_max
    );
    // 中心同样来自注入 box（物理 [320,230] → 逻辑 [160,115]）。
    assert!((unit.screen[0] - 160.0).abs() < 1.0);
    assert!((unit.screen[1] - 115.0).abs() < 1.0);
}

// ---------------------------------------------------------------------------
// B 批拾取修复：单击单选与拖框命中收紧的缺陷态验红（D3.2 / tasks 3.2b）
// ---------------------------------------------------------------------------

/// 可控拾取夹具：`(实体 ID, 席位, 注入屏幕包围盒)` → 只读视图与同源投影的
/// `ScreenMapper`。包围盒与选择中心全由 `with_entity_boxes` 注入值决定，
/// `with_projection` 保证与 Z-up 相机 / 内容区同源；不接 GPU、不读本机资产。
fn pick_fixture(specs: &[(u64, u8, ([f64; 2], [f64; 2]))]) -> (WorldView, ScreenMapper) {
    use w3_core::EntityView;

    let mut boxes = std::collections::BTreeMap::new();
    let entities = specs
        .iter()
        .map(|&(id, owner, bounds)| {
            boxes.insert(id, bounds);
            EntityView {
                id,
                x: 0,
                y: 0,
                facing: 0,
                speed: 3 * SCALE,
                hp: 100,
                owner,
                alive: true,
                has_target: false,
            }
        })
        .collect();
    let view = WorldView {
        tick: 0,
        rng: 0,
        entities,
    };
    let mapper = ScreenMapper::new(1280.0, 720.0, 256.0, [0.0, 0.0], 1.0)
        .with_projection(ScreenProjection::new(
            &Camera::new(1280.0 / 720.0),
            &synthetic_terrain(),
            1280.0,
            720.0,
        ))
        .with_entity_boxes(boxes);
    (view, mapper)
}

/// 两屏幕点的距离平方；仅表现层几何，不进权威状态 / 哈希 / 快照。
fn screen_distance_sq(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}

/// 走与真窗口相同的 `InputState::apply` 路径提交一次单击 / 拖框选择。
fn committed_selection(
    view: &WorldView,
    mapper: &ScreenMapper,
    start: [f64; 2],
    end: [f64; 2],
) -> std::collections::BTreeSet<u64> {
    let events: Vec<Event> = Vec::new();
    let mut input = InputState::new(1);
    for action in [InputAction::SelectStart(start), InputAction::SelectEnd(end)] {
        assert!(
            input
                .apply(action, view, mapper, &events, &legacy_movability())
                .unwrap()
                .is_empty(),
            "selection must not emit commands: reason=presentation_only"
        );
    }
    input.selection().clone()
}

/// ① 单击两个发光包围盒重叠的本席实体：只选选择中心距点击点最近的一个。
/// 旧规则「所有命中插入」在此夹具下必得 ≥2；旧 `PICK_RADIUS` 外扩还会把
/// 盒外 10 像素的点判为命中，故缺陷态在两组断言上分别验红。
#[test]
fn click_on_overlapping_boxes_picks_only_nearest_center() {
    let (view, mapper) = pick_fixture(&[
        (11, 1, ([580.0, 380.0], [660.0, 440.0])), // 选择中心 (620,410)
        (12, 1, ([600.0, 380.0], [680.0, 440.0])), // 选择中心 (640,410)
    ]);
    let click = [632.0, 410.0];

    // 元断言：无外扩命中口径下候选恰有两个，缺陷态「全部插入」必得 ≥2。
    let hits: Vec<u64> = view
        .entities
        .iter()
        .filter(|entity| {
            let (lo, hi) = mapper.entity_screen_box(entity.id, [0.0, 0.0]);
            click[0] >= lo[0] && click[0] <= hi[0] && click[1] >= lo[1] && click[1] <= hi[1]
        })
        .map(|entity| entity.id)
        .collect();
    assert_eq!(
        hits,
        vec![11_u64, 12],
        "reason=two_overlapping_hit_candidates"
    );
    // 中心距平方：11 → 144、12 → 64，最近者必须是 12。
    let center_11 = mapper.entity_screen_center(11, [0.0, 0.0]);
    let center_12 = mapper.entity_screen_center(12, [0.0, 0.0]);
    assert!(
        screen_distance_sq(center_12, click) < screen_distance_sq(center_11, click),
        "reason=nearest_center_is_12"
    );
    assert_eq!(
        committed_selection(&view, &mapper, click, click)
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![12_u64],
        "defect_state=insert_all_hits selects 11 and 12; only 12 must remain"
    );

    // 等距点 (630,410)：按稳定 `EntityId` 次序打破平局，必为 11。
    let tie = [630.0, 410.0];
    assert_eq!(
        screen_distance_sq(center_11, tie),
        screen_distance_sq(center_12, tie),
        "reason=equidistant_centers"
    );
    assert_eq!(
        committed_selection(&view, &mapper, tie, tie)
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![11_u64],
        "defect_state=insert_all_hits breaks the stable id tie-break"
    );

    // 盒外 10 像素、旧 `PICK_RADIUS=24` 覆盖内的点：缺陷态会选中 12。
    let near_outside = [690.0, 410.0];
    assert!(
        near_outside[0] > 680.0 && near_outside[0] < 680.0 + 24.0,
        "reason=point_outside_box_but_within_old_pick_radius"
    );
    assert!(
        committed_selection(&view, &mapper, near_outside, near_outside).is_empty(),
        "defect_state=pick_radius_expansion selects 12 outside its box"
    );
}

/// ② 只圈两个小实体的小拖框：恰好选中它们，不捎带附近大体量建筑。
/// 旧规则按「包围盒与拖框相交」必把生命之树（大盒与拖框相交）收进来；
/// 元断言独立复算该缺陷态命中集合，明确旧规则在此夹具下必失败。
#[test]
fn small_drag_box_excludes_large_building_by_selection_center() {
    let (view, mapper) = pick_fixture(&[
        (21, 1, ([600.0, 400.0], [620.0, 420.0])), // 选择中心 (610,410)
        (22, 1, ([640.0, 400.0], [660.0, 420.0])), // 选择中心 (650,410)
        (30, 1, ([560.0, 360.0], [760.0, 500.0])), // 生命之树，中心 (660,430)
    ]);
    // 拖框右 / 下边界恰落在两个选择中心上，验证「含边界」。
    let start = [600.0, 395.0];
    let end = [650.0, 410.0];
    let [min_x, min_y] = start;
    let [max_x, max_y] = end;
    assert!(
        max_x - min_x >= 4.0 || max_y - min_y >= 4.0,
        "reason=rect_is_drag_not_click"
    );
    assert_eq!(
        mapper.entity_screen_center(30, [0.0, 0.0]),
        [660.0, 430.0],
        "reason=building_center_outside_drag_rect"
    );
    assert!(660.0 > max_x && 430.0 > max_y, "reason=center_outside_rect");

    // 缺陷态复算：旧「包围盒相交」判据下 30 号建筑必在命中集合内。
    let old_rule_hits: Vec<u64> = view
        .entities
        .iter()
        .filter(|entity| {
            let (lo, hi) = mapper.entity_screen_box(entity.id, [0.0, 0.0]);
            lo[0] <= max_x && hi[0] >= min_x && lo[1] <= max_y && hi[1] >= min_y
        })
        .map(|entity| entity.id)
        .collect();
    assert!(
        old_rule_hits.contains(&30),
        "defect_state=box_intersection must wrongly include the building"
    );
    assert_eq!(
        committed_selection(&view, &mapper, start, end)
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![21_u64, 22],
        "defect_state=box_intersection would also select building 30"
    );
}

/// ③ 拖大框仍允许建筑与单位混选，且既有移动资格过滤 / 命令生成不退化。
/// 大框覆盖生命之树选择中心；敌方实体只验本席过滤；选中后右键地面必须
/// 只给两个小单位产出 `Move`（R1.4 / R13.6 / 现有 unit-orders 条款）。
#[test]
fn large_drag_box_mixes_building_and_units_and_keeps_move_filter() {
    let (view, mapper) = pick_fixture(&[
        (21, 1, ([600.0, 400.0], [620.0, 420.0])),
        (22, 1, ([640.0, 400.0], [660.0, 420.0])),
        (30, 1, ([560.0, 360.0], [760.0, 500.0])),
        (40, 2, ([100.0, 100.0], [120.0, 120.0])), // 敌方，不入选中集合
    ]);
    let start = [540.0, 340.0];
    let end = [780.0, 520.0];
    let selection = committed_selection(&view, &mapper, start, end);
    assert_eq!(
        selection.iter().copied().collect::<Vec<_>>(),
        vec![21_u64, 22, 30],
        "large drag box must mix units and building, excluding the enemy"
    );

    // 既有移动资格：建筑 30 显式不可移动；登记项由 `effective_movability` 原样保留。
    let mut movability = MovabilityMap::new();
    movability.insert(21, true);
    movability.insert(22, true);
    movability.insert(30, false);
    assert_eq!(
        w3_client::filter_movable(&selection, &movability),
        vec![21_u64, 22],
        "reason=filter_movable_excludes_building"
    );

    // 端到端命令生成：远离敌方 box 的地面点走既有 `Move` 路径。
    let events: Vec<Event> = Vec::new();
    let mut input = InputState::new(1);
    for action in [InputAction::SelectStart(start), InputAction::SelectEnd(end)] {
        input
            .apply(action, &view, &mapper, &events, &movability)
            .unwrap();
    }
    let commands = input
        .apply(
            InputAction::ContextAction([640.0, 360.0]),
            &view,
            &mapper,
            &events,
            &movability,
        )
        .unwrap();
    let movers: Vec<u64> = commands
        .iter()
        .filter_map(|command| match command {
            ClientCommand::Simulation(value) => match value.kind {
                CommandKind::Move { entity, .. } => Some(entity.value()),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(
        movers,
        vec![21_u64, 22],
        "reason=mixed_selection_emits_move_only_for_movable_units"
    );
}
