//! P25 / tasks 3.1 / 3.2 / 3.3 合成端到端回归（零资产、无窗口、无 GPU）。
//!
//! 生产接缝：`ClientSession::with_melee` → 显式 `MeleeRelay`（同工作区 crate）
//! → `NetSessionDriver` / `ClientApp` 的同一呈现管线 → `apply_frame` /
//! `confirm_applied` → 只读视图与哈希。键鼠手势经 `ClientApp::apply_input`
//! 归一化，命令只经 `submit_input` 上行，MUST NOT 本地静默提交、不以训练 /
//! 建造菜单、动画或发送日志代替「已执行」。
//!
//! 全部为合成 `ParsedMap` / `FrozenDefinitions`，不读本机导出、不带资产 /
//! 录像 / 截图入库；不声称跨平台确定性已达成。

use std::collections::{BTreeMap, BTreeSet};

use w3_client::accumulator::TICKS_PER_LOGIC_FRAME;
use w3_client::input::{InputAction, MovabilityMap, ScreenMapper};
use w3_client::melee::lan_seats::SeatPlan;
use w3_client::melee::lan_setup::LanOpening;
use w3_client::net_driver::NetSessionDriver;
use w3_client::runtime_models::{
    DerivedPlacementSources, LAN_OPENING_SEAT_KEYS, verify_opening_bindings,
};
use w3_client::{ClientApp, StepDriver};
use w3_content::{ParsedMap, Position3, TerrainHeightfield, UnitPlacement};
use w3_core::{
    Command, CommandKind, EntityView, Frame, FrozenDefinitions, GameplayCommandKind, SimFixed,
    UnitDef, WorldView,
};
use w3_net::ClientSession;
use w3_net::melee::payload_welcome_melee;
use w3_net::melee::{MeleeConfig, MeleeOpening, ReadyClaim, SEAT_ONE, SEAT_TWO};
use w3_net::packet::{Packet, PacketKind, encode_commands};
use w3_net::transport::{Endpoint, LoopbackBus, LoopbackTransport, SharedBus, Transport};
use w3_relay::{MeleePhase, MeleeRelay};
use w3_render::{Model, ModelLibrary, TerrainMesh, TerrainVertex};

const SEED: u64 = 0x5eed;
const RELAY_ENDPOINT: u8 = 9;
const FIRST_ENDPOINT: u8 = 10;
const SECOND_ENDPOINT: u8 = 11;
const CLI_LABEL: u8 = 99;
const INPUT_TIMEOUT: u64 = 100_000;

type Driver = NetSessionDriver<LoopbackTransport>;
type App = ClientApp<Driver>;

fn place(type_id: &str, owner: i64, x: f64, y: f64, creation_number: i64) -> UnitPlacement {
    UnitPlacement {
        type_id: type_id.to_string(),
        variation: 0,
        position: Position3 { x, y, z: 0.0 },
        angle: 0.0,
        owner,
        flags: 0,
        creation_number,
    }
}

/// 两条原始槽（0 / 1）反序列出，另有可玩预放与明确中立实体。
fn synthetic_map() -> ParsedMap {
    ParsedMap {
        heightfield: TerrainHeightfield {
            tilepoint_width: 2,
            tilepoint_height: 2,
            map_width: 1,
            map_height: 1,
            center_offset: None,
            main_tileset: None,
            main_tileset_name: None,
            ground_tilesets: Vec::new(),
            cliff_tilesets: Vec::new(),
            tile_size: None,
            heights: vec![0.0; 4],
            ground_textures: Vec::new(),
            ground_variations: Vec::new(),
            cliff_textures: Vec::new(),
            cliff_variations: Vec::new(),
            layer_heights: Vec::new(),
            water_heights: Vec::new(),
            flags_packed: Vec::new(),
        },
        units: vec![
            place("sloc", 1, 4672.0, 2944.0, 48),
            place("hpea", 1, 4608.0, 2944.0, 2),
            place("ngol", 15, 0.0, 512.0, 9),
            place("sloc", 0, -5184.0, 2944.0, 7),
            place("hpea", 0, -5120.0, 2944.0, 3),
            place("nftt", 12, 0.0, -2048.0, 13),
        ],
        doodads: Vec::new(),
    }
}

fn unit_def(speed_raw: i64) -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 0,
        speed_raw,
        damage: 10,
        range_raw: 0,
        supply: 1,
        train_frames: 10,
    }
}

/// FNV 冻结定义（人族主城不可移动 / 农民可移动，R1.4 / R13.6）。
fn defs() -> FrozenDefinitions {
    FrozenDefinitions::new(
        vec![
            (w3_app::definition_id("htow"), unit_def(0)),
            (w3_app::definition_id("hpea"), unit_def(2)),
        ],
        vec![],
        vec![],
        vec![],
    )
    .expect("p25 seat tests: reason=valid_definitions")
}

fn terrain() -> TerrainMesh {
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

fn library() -> ModelLibrary {
    let mut library = ModelLibrary::default();
    library.insert("default", Model::default());
    library.insert(LAN_OPENING_SEAT_KEYS.unit, Model::default());
    library.insert(LAN_OPENING_SEAT_KEYS.building, Model::default());
    library
}

/// 已装配的联机对局：Relay + 两个生产接缝 `ClientApp`（按本席索引）。
struct Harness {
    bus: SharedBus,
    relay: MeleeRelay<LoopbackTransport>,
    apps: BTreeMap<u8, App>,
    config: MeleeConfig,
    opening: LanOpening,
    plan: SeatPlan,
    parsed: ParsedMap,
    defs: FrozenDefinitions,
    content_hash: u64,
    world: w3_core::StaticWorld,
}

impl Harness {
    /// 走完 Hello / Welcome / Ready / 帧 0 上行与封存，再把帧 0 应用到双端，
    /// 最后用同一 `ClientApp` 呈现接缝装配窗口（不调用 `run()`、不开窗口）。
    fn new(human_count: u8) -> Self {
        let bus = LoopbackBus::shared();
        let relay = MeleeRelay::with_deadline(
            LoopbackTransport::new(RELAY_ENDPOINT, &bus),
            human_count,
            2,
            90,
        )
        .expect("p25 seat tests: reason=valid_relay");
        let config = MeleeConfig::new(human_count).expect("p25 seat tests: reason=valid_config");
        let parsed = synthetic_map();
        let defs = defs();
        let injection = w3_app::inject_map(&parsed).expect("p25 seat tests: reason=inject_valid");
        let plan =
            SeatPlan::from_map(&parsed, &defs).expect("p25 seat tests: reason=valid_seat_plan");
        let opening = LanOpening::from_melee(&injection, &parsed, &defs, config.ai_target(), 0)
            .expect("p25 seat tests: reason=valid_opening");
        let batch = opening
            .canonical_batch()
            .expect("p25 seat tests: reason=canonical_batch");
        let melee_opening = MeleeOpening::new(
            defs.content_hash(),
            injection.content_hash,
            SEED,
            config.clone(),
            batch,
        )
        .expect("p25 seat tests: reason=melee_opening");

        let mut sessions: BTreeMap<u8, ClientSession<LoopbackTransport>> = BTreeMap::new();
        for (index, endpoint) in [FIRST_ENDPOINT, SECOND_ENDPOINT].iter().enumerate() {
            let seat = index as u8 + 1;
            if seat <= config.human_count {
                sessions.insert(
                    seat,
                    ClientSession::with_melee(
                        LoopbackTransport::new(*endpoint, &bus),
                        Endpoint::Loopback(RELAY_ENDPOINT),
                        CLI_LABEL,
                        0,
                        INPUT_TIMEOUT,
                    ),
                );
            }
        }
        let mut harness = Self {
            bus,
            relay,
            apps: BTreeMap::new(),
            config,
            opening,
            plan,
            parsed,
            defs,
            content_hash: injection.content_hash,
            world: injection.world.clone(),
        };
        // 登记：CLI 标签一律 99（相同标签），席位由 Hello 首次到达顺序授予。
        let keys: Vec<u8> = sessions.keys().copied().collect();
        for key in &keys {
            sessions
                .get_mut(key)
                .expect("p25 seat tests: reason=session_exists")
                .send_melee_hello()
                .expect("p25 seat tests: reason=hello_sent");
            harness
                .relay
                .poll()
                .expect("p25 seat tests: reason=relay_poll");
        }
        for session in sessions.values_mut() {
            session.poll().expect("p25 seat tests: reason=welcome_poll");
        }
        for (key, session) in &sessions {
            assert_eq!(session.player_id(), *key, "reason=welcome_binds_seat");
            assert_eq!(
                session.melee().expect("melee binding").label,
                CLI_LABEL,
                "reason=cli_label_is_not_identity"
            );
        }
        // 每端确认同一冻结开局；仅席 1 经 `submit_input` 上行完整帧 0。
        for session in sessions.values_mut() {
            let claim = ReadyClaim::new(session.player_id(), melee_opening.clone())
                .expect("p25 seat tests: reason=ready_claim");
            session
                .send_ready(&claim)
                .expect("p25 seat tests: reason=ready_sent");
            harness
                .relay
                .poll()
                .expect("p25 seat tests: reason=ready_poll");
        }
        let seat_one = sessions
            .iter()
            .find(|(_, session)| session.player_id() == SEAT_ONE)
            .map(|(key, _)| *key)
            .expect("p25 seat tests: reason=seat_one_exists");
        harness
            .opening
            .uplink_canonical(sessions.get_mut(&seat_one).expect("seat one session"))
            .expect("p25 seat tests: reason=opening_uplink");
        harness
            .relay
            .poll()
            .expect("p25 seat tests: reason=seal_poll");
        assert_eq!(
            harness.relay.phase(),
            &MeleePhase::Running,
            "reason=frame_zero_sealed"
        );

        // 用 `NetSessionDriver` 的 `advance_ticks` 消费帧 0（唯一推进点），
        // 再包进同一 `ClientApp` 呈现管线。
        let terrain = terrain();
        let mut apps = BTreeMap::new();
        for (_, session) in sessions {
            let mut driver = NetSessionDriver::with_definitions(
                SEED,
                harness.content_hash,
                harness.world.clone(),
                harness.defs.clone(),
                session,
            );
            driver.advance_ticks(TICKS_PER_LOGIC_FRAME);
            let seat = driver
                .bound_seat()
                .expect("p25 seat tests: reason=bound_seat");
            assert_eq!(
                driver.applied_trace().last().map(|(frame, _)| *frame),
                Some(0)
            );
            assert_eq!(
                driver.apply_status(),
                w3_net::session::ApplyStatus::Idle,
                "reason=successful_application_commits_cursor"
            );
            let mut lib = library();
            w3_client::runtime_models::bind_opening_entities(
                &mut lib,
                &harness.opening.commands,
                &harness.parsed.units,
                &BTreeMap::new(),
                &DerivedPlacementSources::default(),
            )
            .expect("p25 seat tests: reason=bind_openings");
            apps.insert(
                seat,
                ClientApp::new(driver, terrain.clone(), lib, u32::MAX)
                    .with_start_locations(BTreeSet::from([1, 2]))
                    .with_opening_binding_source(
                        harness.opening.commands.clone(),
                        harness.parsed.units.clone(),
                        DerivedPlacementSources::default(),
                    )
                    .with_local_seat(seat, harness.plan.camera_pan(seat)),
            );
        }
        harness.apps = apps;
        harness
    }

    /// 关闭一个运行期帧并让双端经生产接缝消费；返回后逐帧哈希一致。
    fn drive_frame(&mut self, expected_frame: u64) {
        for _ in 0..2 {
            self.relay
                .tick()
                .expect("p25 seat tests: reason=relay_tick");
        }
        for app in self.apps.values_mut() {
            app.advance_with_ticks(TICKS_PER_LOGIC_FRAME);
        }
        for app in self.apps.values() {
            let driver = app.driver();
            assert_eq!(
                driver.applied_trace().last().map(|(frame, _)| *frame),
                Some(expected_frame),
                "reason=only_successful_frames_are_reported"
            );
        }
        let hashes: Vec<u64> = self
            .apps
            .values()
            .map(|app| app.driver().sim().compute_state_hash())
            .collect();
        assert!(hashes.windows(2).all(|pair| pair[0] == pair[1]));
    }

    /// 从配置 Relay 端点重发等同 Welcome（重复 Welcome 不 rebase）。
    fn repeat_welcome(&mut self, seat: u8) {
        let payload = payload_welcome_melee(seat, 0, &self.config)
            .expect("p25 seat tests: reason=welcome_payload");
        let packet = Packet::new(PacketKind::Welcome, 0, 0, 0, payload)
            .encode()
            .expect("p25 seat tests: reason=welcome_encode");
        let mut relay_transport = LoopbackTransport::new(RELAY_ENDPOINT, &self.bus);
        let endpoint = self
            .relay
            .lobby()
            .endpoint_for(seat)
            .expect("p25 seat tests: reason=registered_endpoint")
            .clone();
        relay_transport
            .send(&endpoint, &packet)
            .expect("p25 seat tests: reason=welcome_send");
        for app in self.apps.values_mut() {
            app.advance_with_ticks(TICKS_PER_LOGIC_FRAME);
        }
    }
}

/// 本席派生判据：输入身份 / 迷雾 / HUD / 镜头与席位同源，权威哈希不变。
fn seat_criterion(app: &App, seat: u8, pan: [f32; 2], terrain: &TerrainMesh) -> bool {
    let hud = app.hud_model();
    let matrix = app.camera().matrix(terrain).to_cols_array();
    app.local_seat() == Some(seat)
        && app.input().local_player() == seat
        && app.fog_grid().local_player() == seat
        && hud.local_player == seat
        && hud.fog.local_player == seat
        && matrix.iter().all(|value| value.is_finite())
        && app.camera().matrix(terrain).to_cols_array()
            != w3_client::camera::CameraState::new(1.0)
                .camera()
                .matrix(terrain)
                .to_cols_array()
        && pan.iter().all(|value| value.is_finite())
}

/// 帧 0 后按稳定顺序核对实际生成实体与绑定（不猜 `EntityId` 起始值）。
fn entity_ids(commands: &[Command], view: &WorldView) -> Vec<u64> {
    let mut ordered: Vec<&Command> = commands.iter().collect();
    ordered.sort_by_key(|command| {
        (
            command.execute_frame.value(),
            command.player_id,
            command.sequence,
            command.arrival(),
        )
    });
    assert_eq!(ordered.len(), view.entities.len());
    let mut entities: Vec<&EntityView> = view.entities.iter().collect();
    entities.sort_by_key(|entity| entity.id);
    entities.iter().map(|entity| entity.id).collect()
}

/// 取本席 frame-0 主城 / 农民的真实 `EntityId`（按冻结批稳定顺序）。
fn seat_kind_ids(commands: &[Command], view: &WorldView, seat: u8) -> (Vec<u64>, Vec<u64>) {
    let mut ordered: Vec<&Command> = commands.iter().collect();
    ordered.sort_by_key(|command| {
        (
            command.execute_frame.value(),
            command.player_id,
            command.sequence,
            command.arrival(),
        )
    });
    let ids = entity_ids(commands, view);
    let hall_def = w3_app::definition_id("htow");
    let worker_def = w3_app::definition_id("hpea");
    let mut halls = Vec::new();
    let mut workers = Vec::new();
    for (index, command) in ordered.iter().enumerate() {
        if command.player_id != seat {
            continue;
        }
        let CommandKind::Spawn { unit_def, .. } = command.kind else {
            continue;
        };
        if unit_def == hall_def {
            halls.push(ids[index]);
        } else if unit_def == worker_def {
            workers.push(ids[index]);
        }
    }
    (halls, workers)
}

fn world_of(entity: &EntityView) -> [f64; 2] {
    [
        entity.x as f64 / w3_core::SCALE as f64,
        entity.y as f64 / w3_core::SCALE as f64,
    ]
}

/// 经典 -90° 方位下把取景焦点按同源口径对准本席实体群。
///
/// `SeatPlan::camera_pan(seat)` 给的是绝对世界焦点，而
/// `Camera::eye_and_target` 把 `pan` 定义为相对地形中心的平移；旧 +90°
/// 方位下叠加后实体仍在相机前方，方位翻转到 -90° 后眼位改到世界 -Z 侧，
/// 实体全部落到相机背后（`world_to_screen` 返回确定的 -1e6）。这里只做
/// 一次表现层 `CameraAction::Pan` 换算（不改任何相机常量、不反写权威状态），
/// 屏幕点随后仍由同一 `ScreenMapper` 反推，不写死数值。
fn focus_seat_camera(app: &mut App) {
    let ground = terrain();
    let center = [
        ground.origin[0] + ground.columns as f32 * ground.cell_size * 0.5,
        ground.origin[1] + ground.rows as f32 * ground.cell_size * 0.5,
    ];
    app.apply_camera(w3_client::CameraAction::Pan([-center[0], -center[1]]));
}

/// 由同源投影反推一个「相机前方、远离所有非己方实体屏幕盒」的空地屏幕点，
/// 使右键走 `Move` 而非 `Attack`；方位变化后自动跟随，不写死屏幕坐标。
fn empty_ground_screen_point(
    mapper: &ScreenMapper,
    view: &WorldView,
    seat: u8,
    worker: &EntityView,
) -> [f64; 2] {
    let world = world_of(worker);
    let point = mapper.world_to_screen([world[0], world[1] + 40.0]);
    assert!(
        point
            .iter()
            .all(|value| value.is_finite() && *value > -1.0e5),
        "reason=target_point_must_be_in_front_of_camera"
    );
    // 与 `pick_enemy` 共用 `entity_screen_box` 单一真值源，留出拾取半径余量。
    for entity in &view.entities {
        if entity.owner == seat {
            continue;
        }
        let (lo, hi) = mapper.entity_screen_box(entity.id, world_of(entity));
        let hit = point[0] >= lo[0] - 24.0
            && point[0] <= hi[0] + 24.0
            && point[1] >= lo[1] - 24.0
            && point[1] <= hi[1] + 24.0;
        assert!(!hit, "reason=target_point_must_be_empty_ground");
    }
    point
}

fn positions(view: &WorldView, ids: &[u64]) -> Vec<(i64, i64)> {
    ids.iter()
        .map(|id| {
            let entity = view
                .entities
                .iter()
                .find(|entity| entity.id == *id)
                .expect("p25 seat tests: reason=entity_exists");
            (entity.x, entity.y)
        })
        .collect()
}

#[test]
fn welcome_seat_derives_presentation_and_repeat_welcome_does_not_rebase() {
    let mut fx = Harness::new(2);
    let terrain = terrain();
    let pan_one = fx.plan.camera_pan(SEAT_ONE).expect("seat one pan");
    let pan_two = fx.plan.camera_pan(SEAT_TWO).expect("seat two pan");
    assert_ne!(pan_one, pan_two, "reason=seats_have_distinct_opening_focus");
    for (seat, pan) in [(SEAT_ONE, pan_one), (SEAT_TWO, pan_two)] {
        let app = fx
            .apps
            .get(&seat)
            .expect("p25 seat tests: reason=app_exists");
        assert!(seat_criterion(app, seat, pan, &terrain));
    }
    // 一次性开局镜头：两席矩阵不同，且各自对准己方起始点。
    let one = fx.apps[&SEAT_ONE].camera().matrix(&terrain).to_cols_array();
    let two = fx.apps[&SEAT_TWO].camera().matrix(&terrain).to_cols_array();
    assert_ne!(one, two, "reason=seat_specific_opening_camera");
    // HUD 资源由本席经济条目派生：只读快照拷贝上改一席黄金，仅该席 HUD 变。
    let mut owned = fx.apps[&SEAT_ONE].driver().sim().capture_snapshot();
    owned.gameplay.players.entry(SEAT_ONE).or_default().gold = 321;
    let hud_one = fx.apps[&SEAT_ONE].hud_model_for_snapshot(owned.clone());
    let hud_two = fx.apps[&SEAT_TWO].hud_model_for_snapshot(owned);
    assert_eq!(hud_one.gold, 321, "reason=hud_resources_are_seat_keyed");
    assert_eq!(hud_two.gold, 0, "reason=other_seat_hud_is_distinct");
    // 视野 / 小地图：两席迷雾网格按各自本席观察，己方实体恒可见。
    let view = fx.apps[&SEAT_ONE].driver().view();
    let visible_one = fx.apps[&SEAT_ONE].fog_grid().visible_entity_ids(&view);
    let visible_two = fx.apps[&SEAT_TWO].fog_grid().visible_entity_ids(&view);
    assert_ne!(visible_one, visible_two, "reason=seat_specific_visibility");
    // 相同权威哈希与 v19 快照；呈现派生不反写权威状态。
    let hash_one = fx.apps[&SEAT_ONE].driver().sim().compute_state_hash();
    let hash_two = fx.apps[&SEAT_TWO].driver().sim().compute_state_hash();
    assert_eq!(hash_one, hash_two);
    assert_eq!(
        fx.apps[&SEAT_ONE].driver().sim().capture_snapshot().version,
        19
    );
    // 重复 Welcome 不 rebase / 不改镜头 / 不改应用游标 / 不改权威哈希。
    let cursor = fx.apps[&SEAT_ONE]
        .driver()
        .session()
        .scheduler()
        .next_frame();
    fx.repeat_welcome(SEAT_ONE);
    assert_eq!(
        fx.apps[&SEAT_ONE].camera().matrix(&terrain).to_cols_array(),
        one,
        "reason=repeat_welcome_does_not_move_camera"
    );
    assert_eq!(
        fx.apps[&SEAT_ONE]
            .driver()
            .session()
            .scheduler()
            .next_frame(),
        cursor,
        "reason=repeat_welcome_does_not_rebase"
    );
    assert_eq!(
        fx.apps[&SEAT_ONE].driver().sim().compute_state_hash(),
        hash_one
    );
    assert!(seat_criterion(
        &fx.apps[&SEAT_ONE],
        SEAT_ONE,
        pan_one,
        &terrain
    ));
}

#[test]
fn fixed_owner_zero_defect_state_fails_seat_criterion() {
    let fx = Harness::new(2);
    let terrain = terrain();
    let pan = fx.plan.camera_pan(SEAT_ONE).expect("seat one pan");
    let formal = &fx.apps[&SEAT_ONE];
    assert!(seat_criterion(formal, SEAT_ONE, pan, &terrain));
    // 缺陷态：关闭本席派生，退回旧固定 owner=0 的迷雾 / 输入身份。
    let driver = NetSessionDriver::with_definitions(
        SEED,
        fx.content_hash,
        fx.world.clone(),
        fx.defs.clone(),
        ClientSession::with_melee(
            LoopbackTransport::new(FIRST_ENDPOINT, &fx.bus),
            Endpoint::Loopback(RELAY_ENDPOINT),
            CLI_LABEL,
            0,
            INPUT_TIMEOUT,
        ),
    );
    let defect =
        ClientApp::new(driver, terrain.clone(), library(), u32::MAX).with_fog_local_player(0);
    assert!(
        !seat_criterion(&defect, SEAT_ONE, pan, &terrain),
        "reason=fixed_owner_zero_must_fail"
    );
    assert_eq!(
        defect.input().local_player(),
        w3_client::input::LOCAL_PLAYER
    );
    assert_eq!(defect.fog_grid().local_player(), 0);
    assert_eq!(defect.hud_model().local_player, 0);
    // 正式态仍通过（元断言防退化）。
    assert!(seat_criterion(formal, SEAT_ONE, pan, &terrain));
}

#[test]
fn opening_bindings_match_actual_entities_and_stable_batch_order() {
    let fx = Harness::new(2);
    let app = &fx.apps[&SEAT_ONE];
    let view = app.driver().view();
    let mut lib = library();
    w3_client::runtime_models::bind_opening_entities(
        &mut lib,
        &fx.opening.commands,
        &fx.parsed.units,
        &BTreeMap::new(),
        &DerivedPlacementSources::default(),
    )
    .expect("p25 seat tests: reason=bind_openings");
    let verified = verify_opening_bindings(
        &lib,
        &fx.opening.commands,
        &view,
        &fx.parsed.units,
        &DerivedPlacementSources::default(),
    )
    .expect("p25 seat tests: reason=verify_bindings");
    assert!(verified >= 12, "reason=both_seats_opening_units_bound");
    // 缺陷态：实际生成实体数与同一冻结批不一致时核对 MUST 失败。
    let short_view = WorldView {
        tick: view.tick,
        rng: view.rng,
        entities: view.entities[..view.entities.len() - 1].to_vec(),
    };
    assert!(
        verify_opening_bindings(
            &lib,
            &fx.opening.commands,
            &short_view,
            &fx.parsed.units,
            &DerivedPlacementSources::default()
        )
        .is_err(),
        "reason=entity_count_mismatch_must_fail"
    );
    // `sloc` 只作元数据：两个起始点实体不得取得可玩席位。
    let sloc_owners: BTreeSet<u8> = view
        .entities
        .iter()
        .filter(|entity| [1u64, 2].contains(&entity.id))
        .map(|entity| entity.owner)
        .collect();
    assert!(sloc_owners.iter().all(|owner| *owner == 0 || *owner >= 12));
    assert!(
        fx.opening
            .gameplay_matches_ai_target(fx.config.ai_target(), 0)
    );
}

/// 生产键鼠 → `submit_input` → Relay → `apply_frame`：两席农民权威位置推进。
#[test]
fn production_input_moves_both_seats_workers_in_both_views() {
    let mut fx = Harness::new(2);
    let commands = fx.opening.commands.clone();
    let view = fx.apps[&SEAT_ONE].driver().view();
    let (_, workers_one) = seat_kind_ids(&commands, &view, SEAT_ONE);
    let (_, workers_two) = seat_kind_ids(&commands, &view, SEAT_TWO);
    assert!(!workers_one.is_empty() && !workers_two.is_empty());
    let before_one = positions(&view, &workers_one);
    let before_two = positions(&view, &workers_two);

    // 两席各用键鼠选中己方单个农民并对空地右键（同一 `apply_input` 接缝）。
    let mut move_commands = BTreeMap::new();
    for seat in [SEAT_ONE, SEAT_TWO] {
        let app = fx
            .apps
            .get_mut(&seat)
            .expect("p25 seat tests: reason=app_exists");
        focus_seat_camera(app);
        let mapper = app.screen_mapper();
        let view = app.driver().view();
        let (_, workers) = seat_kind_ids(&commands, &view, seat);
        let worker = view
            .entities
            .iter()
            .find(|entity| entity.id == workers[0])
            .expect("p25 seat tests: reason=worker_exists");
        let select_point = mapper.world_to_screen(world_of(worker));
        assert!(
            select_point
                .iter()
                .all(|value| value.is_finite() && *value > -1.0e5),
            "reason=worker_must_be_in_front_of_camera"
        );
        let target_point = empty_ground_screen_point(&mapper, &view, seat, worker);
        app.apply_input(InputAction::SelectStart(select_point))
            .expect("p25 seat tests: reason=select_start");
        let selected = app
            .apply_input(InputAction::SelectEnd(select_point))
            .expect("p25 seat tests: reason=select_end");
        assert!(selected.is_empty(), "reason=selection_is_presentation_only");
        assert!(!app.selection().is_empty(), "reason=own_worker_selected");
        assert!(
            app.selection().iter().all(|id| app
                .driver()
                .view()
                .entities
                .iter()
                .any(|entity| { entity.id == *id && entity.owner == seat })),
            "reason=only_own_entities_are_commanders"
        );
        let produced = app
            .apply_input(InputAction::ContextAction(target_point))
            .expect("p25 seat tests: reason=context_action");
        assert!(!produced.is_empty(), "reason=mouse_move_generates_command");
        for command in &produced {
            let w3_client::input::ClientCommand::Simulation(value) = command else {
                panic!("p25 seat tests: reason=simulation_command_expected");
            };
            assert_eq!(value.player_id, seat, "reason=input_uses_bound_seat");
            assert_eq!(value.execute_frame, Frame::new(2), "reason=packet_frame");
            assert!(matches!(value.kind, CommandKind::Move { .. }));
        }
        move_commands.insert(seat, produced);
    }
    // Relay 按目标帧 2 暂存两席输入；不从总线偷取包（否则 Relay 收不到）。
    fx.relay.poll().expect("p25 seat tests: reason=input_poll");
    assert!(
        fx.relay.runtime_command_count(2) >= 2,
        "reason=both_seats_uplink_input"
    );

    fx.drive_frame(1);
    fx.drive_frame(2);
    // 已封存的帧 2 命令席与 `execute_frame` 均一致（旧包帧缺陷态对照）。
    let frame_two = &fx.relay.log().from_frame(0)[2];
    assert_eq!(frame_two.frame, 2);
    assert_eq!(
        frame_two
            .commands
            .iter()
            .map(|command| command.player_id)
            .collect::<BTreeSet<u8>>(),
        BTreeSet::from([SEAT_ONE, SEAT_TWO])
    );
    assert!(
        frame_two
            .commands
            .iter()
            .all(|command| command.execute_frame == Frame::new(2))
    );
    fx.drive_frame(3);
    let view_one = fx.apps[&SEAT_ONE].driver().view();
    let view_two = fx.apps[&SEAT_TWO].driver().view();
    let after_one = positions(&view_one, &workers_one);
    let after_two = positions(&view_two, &workers_two);
    assert_eq!(positions(&view_two, &workers_one), after_one);
    assert_eq!(positions(&view_one, &workers_two), after_two);
    assert_ne!(after_one, before_one, "reason=seat_one_worker_moved");
    assert_ne!(after_two, before_two, "reason=seat_two_worker_moved");
    assert_eq!(
        fx.apps[&SEAT_ONE].driver().sim().compute_state_hash(),
        fx.apps[&SEAT_TWO].driver().sim().compute_state_hash()
    );
    assert_eq!(
        fx.apps[&SEAT_ONE]
            .driver()
            .sim()
            .first_difference(fx.apps[&SEAT_TWO].driver().sim()),
        None
    );
    // 只报告实际成功帧，帧 0 无重复。
    for app in fx.apps.values() {
        let frames: Vec<u64> = app
            .driver()
            .applied_trace()
            .iter()
            .map(|(frame, _)| *frame)
            .collect();
        assert_eq!(frames, vec![0, 1, 2, 3]);
        assert_eq!(
            app.driver().apply_status(),
            w3_net::session::ApplyStatus::Idle
        );
    }
}

#[test]
fn mixed_selection_keeps_buildings_put_and_enemy_neutral_are_not_commanders() {
    let mut fx = Harness::new(2);
    let commands = fx.opening.commands.clone();
    let app = fx
        .apps
        .get_mut(&SEAT_ONE)
        .expect("p25 seat tests: reason=app_exists");
    focus_seat_camera(app);
    let mapper = app.screen_mapper();
    let view = app.driver().view();
    let (halls, workers) = seat_kind_ids(&commands, &view, SEAT_ONE);
    assert_eq!(halls.len(), 1);
    let hall = view
        .entities
        .iter()
        .find(|entity| entity.id == halls[0])
        .expect("p25 seat tests: reason=hall_exists");
    let worker = view
        .entities
        .iter()
        .find(|entity| entity.id == workers[0])
        .expect("p25 seat tests: reason=worker_exists");
    // 框选覆盖己方主城 + 农民，并覆盖敌方 / 中立实体的屏幕点。
    let hall_point = mapper.world_to_screen(world_of(hall));
    let worker_point = mapper.world_to_screen(world_of(worker));
    let enemy = view
        .entities
        .iter()
        .find(|entity| entity.owner == SEAT_TWO)
        .expect("p25 seat tests: reason=enemy_exists");
    let enemy_point = mapper.world_to_screen(world_of(enemy));
    let neutral = view
        .entities
        .iter()
        .find(|entity| entity.owner == w3_core::NEUTRAL_OWNER)
        .expect("p25 seat tests: reason=neutral_exists");
    let neutral_point = mapper.world_to_screen(world_of(neutral));
    // 框选外接矩形按同源投影反推，覆盖敌方 / 中立实体屏幕点以保留
    // 「只有本席实体可指挥」判据的判别力；方位变化后自动跟随。
    let mut frame_min = [f64::INFINITY; 2];
    let mut frame_max = [f64::NEG_INFINITY; 2];
    for point in [hall_point, worker_point, enemy_point, neutral_point] {
        for axis in 0..2 {
            frame_min[axis] = frame_min[axis].min(point[axis]);
            frame_max[axis] = frame_max[axis].max(point[axis]);
        }
    }
    assert!(
        frame_min
            .iter()
            .chain(frame_max.iter())
            .all(|value| value.is_finite() && *value > -1.0e5),
        "reason=selection_frame_must_be_in_front_of_camera"
    );
    // 冻结 UnitDef 可移动性：主城不可移动、农民可移动（R1.4 / R13.6）。
    let mut movability = MovabilityMap::new();
    movability.insert(halls[0], false);
    for id in &workers {
        movability.insert(*id, true);
    }
    assert_eq!(
        fx.defs
            .units()
            .get(&w3_app::definition_id("htow"))
            .map(|unit| unit.speed_raw),
        Some(0)
    );
    // 直接走输入翻译层同一判据（生产 `apply_input` 已在上个测试覆盖接缝）。
    let mut input = w3_client::input::InputState::new(SEAT_ONE);
    let empty_events = [];
    input
        .apply(
            InputAction::SelectStart(frame_min),
            &view,
            &mapper,
            &empty_events,
            &movability,
        )
        .expect("p25 seat tests: reason=select_start");
    input
        .apply(
            InputAction::SelectEnd(frame_max),
            &view,
            &mapper,
            &empty_events,
            &movability,
        )
        .expect("p25 seat tests: reason=select_end");
    // 敌方 / 中立不进入可指挥选中集合，但仍是合法只读目标。
    assert!(input.selection().iter().all(|id| {
        view.entities
            .iter()
            .any(|entity| entity.id == *id && entity.owner == SEAT_ONE)
    }));
    let target_point = empty_ground_screen_point(&mapper, &view, SEAT_ONE, worker);
    let produced = input
        .apply(
            InputAction::ContextAction(target_point),
            &view,
            &mapper,
            &empty_events,
            &movability,
        )
        .expect("p25 seat tests: reason=context_action");
    let movers: Vec<u64> = produced
        .iter()
        .filter_map(|command| match command {
            w3_client::input::ClientCommand::Simulation(value) => match value.kind {
                CommandKind::Move { entity, .. } => Some(entity.value()),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert!(!movers.is_empty(), "reason=workers_receive_move");
    assert!(!movers.contains(&halls[0]), "reason=building_does_not_move");
    assert!(
        movers.iter().all(|id| view
            .entities
            .iter()
            .any(|entity| entity.id == *id && entity.owner == SEAT_ONE)),
        "reason=only_own_entities_receive_move"
    );
    assert_eq!(
        movers.iter().copied().collect::<BTreeSet<u64>>().len(),
        movers.len()
    );
    assert!(
        movers.windows(2).all(|pair| pair[0] < pair[1]),
        "reason=stable_entity_id_assignment"
    );
    let hall_before = (hall.x, hall.y);
    fx.drive_frame(1);
    let view = fx.apps[&SEAT_ONE].driver().view();
    let hall_after = view
        .entities
        .iter()
        .find(|entity| entity.id == halls[0])
        .map(|entity| (entity.x, entity.y));
    assert_eq!(
        hall_after,
        Some(hall_before),
        "reason=building_position_stable"
    );
    // 敌方 / 中立可只读查看或作合法目标：从本席派生出合法 `Attack` 目标。
    let picked = input
        .apply(
            InputAction::Cast(enemy_point),
            &view,
            &mapper,
            &empty_events,
            &movability,
        )
        .expect("p25 seat tests: reason=enemy_is_legal_target");
    assert!(!picked.is_empty());
    assert!(picked.iter().any(|command| matches!(
        command,
        w3_client::input::ClientCommand::Gameplay(value)
            if matches!(value.kind, GameplayCommandKind::Cast { .. })
    )));
}

#[test]
fn defect_paths_fail_production_seam_criterion() {
    let fx = Harness::new(2);
    // 正式态：帧 0 只由席 1 上行、无本地静默开局，双端哈希一致。
    let log = fx.relay.log().from_frame(0);
    assert_eq!(log.len(), 1, "reason=single_frame_zero");
    assert_eq!(
        encode_commands(&fx.opening.commands, &fx.opening.gameplay)
            .expect("p25 seat tests: reason=encode")
            .len(),
        fx.opening
            .canonical_batch()
            .expect("p25 seat tests: reason=canonical")
            .len()
    );
    assert_eq!(
        fx.apps[&SEAT_ONE].driver().sim().compute_state_hash(),
        fx.apps[&SEAT_TWO].driver().sim().compute_state_hash()
    );
    assert!(fx.opening.gameplay_matches_ai_target(None, 0));
    // 缺陷态 1（旧本席）：把命令 `player_id` 固定为 CLI 标签 / 旧 LOCAL_PLAYER
    // 后不再满足「本席 = Welcome 席位」与 Relay 运行期校验。
    let wrong_seat = Command::new(Frame::new(2), CLI_LABEL, 1, CommandKind::Noop);
    assert!(
        w3_net::melee::validate_runtime_batch(
            2,
            SEAT_ONE,
            &fx.config,
            std::slice::from_ref(&wrong_seat),
            &[],
        )
        .is_err(),
        "reason=legacy_seat_must_fail"
    );
    // 缺陷态 2（旧包帧）：包帧与 `execute_frame` 不一致 MUST 拒绝。
    assert!(
        w3_net::melee::validate_runtime_batch(
            3,
            SEAT_ONE,
            &fx.config,
            std::slice::from_ref(&Command::new(Frame::new(2), SEAT_ONE, 1, CommandKind::Noop)),
            &[],
        )
        .is_err(),
        "reason=legacy_packet_frame_must_fail"
    );
    // 缺陷态 3（本地静默开局）：一端绕过 Relay 帧流在本地 `apply_frame`
    // 注入额外 Spawn，双端逐帧哈希 / 首差异判据必须验红。
    let mut local_sim = w3_core::RtsMatch::create_with_definitions(
        w3_core::MatchConfig {
            seed: SEED,
            logic_fps: 30,
            content_hash: fx.content_hash,
        },
        fx.world.clone(),
        fx.defs.clone(),
    );
    w3_net::apply_frame(&mut local_sim, &fx.opening.commands, &fx.opening.gameplay)
        .expect("p25 seat tests: reason=local_opening_applied");
    let extra = Command::new(
        Frame::new(1),
        SEAT_ONE,
        900_000,
        CommandKind::Spawn {
            x: SimFixed::from_int(1).expect("bounded x"),
            y: SimFixed::from_int(1).expect("bounded y"),
            hp: 100,
            speed: SimFixed::from_int(3).expect("bounded speed"),
            attack_damage: 10,
            attack_range: SimFixed::from_int(10).expect("bounded range"),
            unit_def: 0,
        },
    );
    w3_net::apply_frame(&mut local_sim, std::slice::from_ref(&extra), &[])
        .expect("p25 seat tests: reason=defect_state_constructed");
    let formal_sim = fx.apps[&SEAT_ONE].driver().sim();
    assert_ne!(
        local_sim.compute_state_hash(),
        formal_sim.compute_state_hash(),
        "reason=local_silent_injection_must_fail"
    );
    assert!(local_sim.first_difference(formal_sim).is_some());
    // 正式态仍通过（元断言防退化）。
    assert_eq!(
        fx.apps[&SEAT_ONE].driver().sim().compute_state_hash(),
        fx.apps[&SEAT_TWO].driver().sim().compute_state_hash()
    );
}
