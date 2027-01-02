//! p26 真数据启动派生（tasks 2.4 / 2.6）零资产合成回归。
//!
//! 覆盖「Hello 先于装配」「装配后由席 1 提交帧 0」「两端派生集合与帧 0
//! 应用后实体一致」「帧 0 payload ≤ 1175」「本地静默注入静态摆放验红」
//! 「R1.4 过滤与 P24 视口不退化」。全部经生产接缝：
//! `w3_app::inject_map` / `FrozenDefinitions::with_static_placements` /
//! `NetSessionDriver::with_definitions` / `w3_app::create_match` /
//! `w3_net::apply_frame` / `ClientApp::apply_input`，不建旁路模拟、
//! 不读墙钟、不带资产 / 录像 / 截图入库（ADR 0001 / 0002 / 0005 §4）。
//!
//! 形态①元断言：把 Hello 挪到装配之后、把静态摆放塞回帧 0、把装配层
//! 可移动性映射退回未偏移口径，同一判据都必验红；正式态通过。

use std::collections::{BTreeMap, BTreeSet};

use w3_client::accumulator::TICKS_PER_LOGIC_FRAME;
use w3_client::app::StepDriver;
use w3_client::input::{AimState, ClientCommand, InputAction, MovabilityMap};
use w3_client::melee::lan_seats::SeatPlan;
use w3_client::melee::lan_setup::LanOpening;
use w3_client::net_driver::NetSessionDriver;
use w3_client::runtime_models::{
    DerivedPlacementSources, bind_opening_entities, verify_opening_bindings,
};
use w3_client::viewport::ViewportLayout;
use w3_client::{CameraState, ClientApp, FixedStepClient};
use w3_content::{ParsedMap, Position3, TerrainHeightfield, UnitPlacement};
use w3_core::{
    Command, CommandKind, EntityId, Frame, FrozenDefinitions, MatchConfig, RtsMatch, SCALE,
    SimFixed, StaticPlacement, UnitDef, WorldView,
};
use w3_net::melee::{
    MAX_OPENING_PAYLOAD, MeleeConfig, SEAT_ONE, canonical_opening_batch,
    check_single_packet_budget, validate_opening_batch,
};
use w3_net::packet::encode_commands;
use w3_net::transport::{Endpoint, LoopbackBus, LoopbackTransport};
use w3_net::{ClientSession, apply_frame};
use w3_render::{FrameInput, Model, ModelLibrary, Scene, TerrainMesh, TerrainVertex};

const SEED: u64 = 0x5eed;
const RELAY_ID: u8 = 9;
const CLIENT_ID: u8 = 1;
const INPUT_TIMEOUT: u64 = 100_000;
/// 联机装配入口（`lan_melee` example 主体已抽到 lib，菜单入口共用）。
const LAN_SRC: &str = include_str!("../src/melee/lan_launch.rs");
const LAN_SETUP_SRC: &str = include_str!("../src/melee/lan_setup.rs");

/// 冻结定义里的两类开局单位与两类不可移动中立实体。
fn unit(speed_raw: i64) -> UnitDef {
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

fn defs() -> FrozenDefinitions {
    let units = [("htow", 0), ("hpea", 2), ("ngol", 0), ("nftt", 0)]
        .iter()
        .map(|&(key, speed)| (w3_app::definition_id(key), unit(speed)))
        .collect();
    FrozenDefinitions::new(units, vec![], vec![], vec![])
        .expect("p26 tests: reason=valid_definitions")
}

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

/// 反序起始点（槽 1 先于槽 0）、可玩预放、中立金矿 / 树木，再加足量中立
/// 摆放使「静态 `Spawn` 塞回帧 0」反例必然超出单包预算。
fn synthetic_map() -> ParsedMap {
    let mut units = vec![
        place("sloc", 1, 4672.0, 2944.0, 48),
        place("hpea", 1, 4608.0, 2944.0, 2),
        place("ngol", 15, 0.0, 512.0, 9),
        place("sloc", 0, -5184.0, 2944.0, 7),
        place("hpea", 0, -5120.0, 2944.0, 3),
        place("nftt", 12, 0.0, -2048.0, 13),
    ];
    for index in 0..120i64 {
        let x = -3000.0 + (index % 20) as f64 * 256.0;
        let y = -2000.0 + (index / 20) as f64 * 256.0;
        let type_id = if index % 2 == 0 { "nftt" } else { "ngol" };
        units.push(place(type_id, 12 + index % 4, x, y, 1000 + index));
    }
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
        units,
        doodads: Vec::new(),
    }
}

/// 与 `w3_app::build_static_placements` 同口径的零资产冻结登记段：
/// 索引取 `map.units` 枚举位、`sloc` 只作元数据、坐标经既有冻结边界。
fn registration(map: &ParsedMap, world: &w3_core::StaticWorld) -> BTreeMap<u32, StaticPlacement> {
    let mut table = BTreeMap::new();
    for (index, unit) in map.units.iter().enumerate() {
        if unit.type_id == "sloc" {
            continue;
        }
        let cell = world.world_to_cell(
            w3_app::freeze_f64(unit.position.x).expect("p26 tests: reason=bounded_x"),
            w3_app::freeze_f64(unit.position.y).expect("p26 tests: reason=bounded_y"),
        );
        table.insert(
            index as u32,
            StaticPlacement {
                def_id: w3_app::definition_id(&unit.type_id),
                owner: unit.owner as u8,
                cell_x: cell.x,
                cell_y: cell.y,
            },
        );
    }
    table
}

struct Fixture {
    parsed: ParsedMap,
    injection: w3_app::Injection,
    defs: FrozenDefinitions,
    config: MeleeConfig,
    opening: LanOpening,
    /// 未清空的 `inject_map` 摆放命令，只作「塞回帧 0」反例来源。
    raw_spawns: Vec<Command>,
}

fn fixture() -> Fixture {
    let parsed = synthetic_map();
    let base = w3_app::inject_map(&parsed).expect("p26 tests: reason=inject_valid");
    let table = registration(&parsed, &base.world);
    assert!(!table.is_empty(), "reason=registration_non_empty");
    let defs = defs().with_static_placements(table);
    let config = MeleeConfig::new(2).expect("p26 tests: reason=valid_config");
    let mut injection = w3_app::inject_map(&parsed).expect("p26 tests: reason=inject_valid");
    // 与 `inject_map_with_definitions` 一致：登记段非空即清空摆放命令。
    let raw_spawns = injection.spawn_commands.clone();
    injection.spawn_commands.clear();
    injection.content_hash =
        w3_app::combine_content_hash(injection.content_hash, defs.content_hash());
    injection.definitions = defs.clone();
    let opening = LanOpening::from_melee(&injection, &parsed, &defs, config.ai_target(), 0)
        .expect("p26 tests: reason=valid_opening");
    Fixture {
        parsed,
        injection,
        defs,
        config,
        opening,
        raw_spawns,
    }
}

/// 生产创建接缝：`w3_app::create_match` 在登记段非空时不提交摆放命令。
fn create(fx: &Fixture) -> RtsMatch {
    w3_app::create_match(&fx.injection, SEED)
}

fn apply_zero(fx: &Fixture, sim: &mut RtsMatch) -> u64 {
    apply_frame(sim, &fx.opening.commands, &fx.opening.gameplay)
        .expect("p26 tests: reason=frame_zero_valid")
}

fn derived(fx: &Fixture, sim: &RtsMatch) -> DerivedPlacementSources {
    DerivedPlacementSources::new(&fx.defs, &sim.static_placement_state())
        .expect("p26 tests: reason=derived_sources_valid")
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
    library.insert("peasant", Model::default());
    library.insert("town-hall", Model::default());
    library
}

fn online_driver(
    fx: &Fixture,
    id: u8,
    bus: &w3_net::transport::SharedBus,
) -> NetSessionDriver<LoopbackTransport> {
    let session = ClientSession::with_timeout(
        LoopbackTransport::new(id, bus),
        Endpoint::Loopback(RELAY_ID),
        id,
        0,
        INPUT_TIMEOUT,
    );
    NetSessionDriver::with_definitions(
        SEED,
        fx.injection.content_hash,
        fx.injection.world.clone(),
        fx.defs.clone(),
        session,
    )
}

// ---------------------------------------------------------------------------
// 一、2.4 Hello 先于装配（源码级次序判据 + 形态①缺陷态）
// ---------------------------------------------------------------------------

fn token_position(src: &str, token: &str) -> usize {
    src.find(token)
        .unwrap_or_else(|| panic!("p26 tests: reason=missing_token token={token}"))
}

/// 入口判据：Hello → 有效 Welcome → 资产装配 → FNV 冻结定义注入 →
/// 经典开局装配 → 席 1 帧 0 → 创建接缝 → 派生呈现绑定；且无本地静默
/// 提交 / 第二份 `Spawn` 来源。
fn startup_order_is_hello_first(src: &str) -> bool {
    let hello = token_position(src, "session.send_melee_hello()");
    let welcome = token_position(src, "melee().and_then(|binding| binding.seat())");
    let valid_config = token_position(src, "config.validate()");
    let load_map = token_position(src, "load_map(map_dir)");
    let assemble = token_position(src, "assemble_for_lan(&parsed");
    let inject = token_position(src, "inject_real_melee_with_difficulty(");
    let classic = token_position(src, "classic_opening::assemble(");
    let seat_one = token_position(src, "if seat == SEAT_ONE");
    let uplink = token_position(src, ".uplink_canonical(&mut session)");
    let creation = token_position(src, "NetSessionDriver::with_definitions(");
    let derived = token_position(src, "DerivedPlacementSources::new(");
    // `injection.spawn_commands.len()` 只作日志 / 计数，不产出第二份命令来源。
    hello < welcome
        && welcome < valid_config
        && valid_config < load_map
        && load_map < assemble
        && assemble < inject
        && inject < classic
        && classic < seat_one
        && seat_one < uplink
        && uplink < creation
        && creation < derived
        && src.contains("opening.commands.len()")
        && src.contains(".with_classic_binding_source(")
        && src.contains("opening.canonical_batch()")
        && src.contains("parsed.units.clone()")
        && src.contains("injection.spawn_commands.len()")
        && src.contains("DerivedPlacementSources::new(")
        && src.contains("&derived,")
        && !src.contains("submit_command(")
        && !src.contains("submit_gameplay_command(")
        && LAN_SETUP_SRC.contains("reason=derived_placements_duplicate_spawn_source")
}

#[test]
fn hello_precedes_asset_assembly_and_seat_one_submits_frame_zero_after_assembly() {
    assert!(startup_order_is_hello_first(LAN_SRC));
    // 帧 0 只在装配之后由席 1 上行，Welcome 身份只作表现层 / 提交主体。
    assert!(LAN_SRC.contains("if seat == SEAT_ONE {"));
    assert!(LAN_SRC.contains("config.is_human(seat)"));
    // 创建接缝仍只接收同一冻结输入，不新增权威状态字段或本地注入路径；
    // 定义取注入房间队伍归属后的冻结版本（`frozen`），与 Ready 摘要同源。
    assert!(LAN_SRC.contains("injection.world.clone()"));
    assert!(LAN_SRC.contains("frozen.clone()"));
    assert!(LAN_SRC.contains("SEED,"));
    assert!(LAN_SRC.contains("injection.content_hash,"));
}

#[test]
fn defect_assembly_before_hello_fails_startup_order_criterion() {
    let hello_line = "    session.send_melee_hello().unwrap_or_else(|error| {";
    let load_line = "    let parsed = load_map(map_dir).unwrap_or_else(|error| {";
    let sentinel = "__P26_HELLO_SENTINEL__";
    assert!(LAN_SRC.contains(hello_line));
    assert_eq!(LAN_SRC.matches(load_line).count(), 1);
    // 幂等重发里还有一处 Hello，只交换首次上行 Hello 与 `load_map` 行。
    let defect = LAN_SRC
        .replacen(hello_line, sentinel, 1)
        .replace(load_line, hello_line)
        .replace(sentinel, load_line);
    assert_ne!(defect, LAN_SRC, "reason=defect_must_differ");
    assert!(
        !startup_order_is_hello_first(&defect),
        "reason=assembly_before_hello_must_fail"
    );
    // 正式态仍通过（元断言防恒真）。
    assert!(startup_order_is_hello_first(LAN_SRC));
}

/// 取出 `bind_welcome` 函数体（只审启动握手段，不误判后续呈现装配）。
fn welcome_handshake_body(src: &str) -> &str {
    let start = token_position(src, "fn bind_welcome(");
    // 生产装配入口已从 example 的 `main` 抽成 lib 的 `run_match`。
    let end = token_position(src, "pub fn run_match(");
    &src[start..end]
}

/// 握手节流判据：固定间隔等待先于每次 `poll()`、按固定间隔幂等重发 Hello、
/// `tick()` 语义不变、轮询有界且失败显式；等待段不触碰模拟推进点。
fn handshake_is_paced(src: &str) -> bool {
    let body = welcome_handshake_body(src);
    let (Some(sleep), Some(poll), Some(tick), Some(resend)) = (
        body.find("std::thread::sleep(WELCOME_POLL_INTERVAL)"),
        body.find("session.poll()"),
        body.find("session.tick()"),
        body.find("polls % WELCOME_HELLO_RESEND_POLLS == 0"),
    ) else {
        return false;
    };
    sleep < poll
        && resend < poll
        && poll < tick
        && body.contains("session.send_melee_hello()")
        && body.contains("polls >= WELCOME_POLL_LIMIT")
        && body.contains("reason=welcome_timeout")
        && !body.contains("advance_ticks")
        && !body.contains("step()")
        && !body.contains("submit_input(")
        && src.contains("use std::time::Duration;")
        && src.contains("const WELCOME_POLL_INTERVAL: Duration = Duration::from_millis(33)")
        && src.contains("const WELCOME_HELLO_RESEND_POLLS: u64 = 10")
        && src.contains("const WELCOME_POLL_LIMIT: u64 = 256")
}

#[test]
fn handshake_waits_for_network_round_trip_and_retransmits_hello() {
    assert!(handshake_is_paced(LAN_SRC));
    // 等待只用于启动握手的传输层往返，不驱动 30 Hz 累加器 / 不补帧。
    let body = welcome_handshake_body(LAN_SRC);
    assert!(!body.contains("HostClock"));
    assert!(!body.contains("ClientApp"));
    assert!(!body.contains("FrameAccumulator"));
}

/// 形态①缺陷态：退回「256 次非阻塞轮询瞬间耗尽」busy-wait、去掉幂等
/// 重发、或把固定间隔改成 0，同一节流判据都必验红；正式态通过。
#[test]
fn defect_busy_wait_polling_fails_handshake_pacing_criterion() {
    let busy_wait = LAN_SRC.replace("        std::thread::sleep(WELCOME_POLL_INTERVAL);", "");
    assert_ne!(busy_wait, LAN_SRC, "reason=defect_must_differ");
    assert!(
        !handshake_is_paced(&busy_wait),
        "reason=busy_wait_must_fail_pacing_criterion"
    );
    let no_resend = LAN_SRC.replace("polls % WELCOME_HELLO_RESEND_POLLS == 0", "false");
    assert_ne!(no_resend, LAN_SRC, "reason=defect_must_differ");
    assert!(
        !handshake_is_paced(&no_resend),
        "reason=missing_hello_retransmit_must_fail"
    );
    let zero_interval = LAN_SRC.replace("Duration::from_millis(33)", "Duration::from_millis(0)");
    assert_ne!(zero_interval, LAN_SRC, "reason=defect_must_differ");
    assert!(
        !handshake_is_paced(&zero_interval),
        "reason=zero_interval_must_fail"
    );
    assert!(handshake_is_paced(LAN_SRC));
}

/// 生产接缝功能回归：重复 Melee Hello 等同重传幂等，绑定同一席位且
/// 不覆盖已接受候选（P25 D5）；用内存回环 `MeleeRelay` 不依赖真实 UDP。
#[test]
fn repeated_melee_hello_is_idempotent_and_binds_same_seat() {
    use w3_relay::MeleeRelay;

    let bus = LoopbackBus::shared();
    let mut relay = MeleeRelay::with_deadline(LoopbackTransport::new(RELAY_ID, &bus), 2, 2, 900)
        .expect("p26 tests: reason=valid_relay");
    let mut session = ClientSession::with_melee(
        LoopbackTransport::new(CLIENT_ID, &bus),
        Endpoint::Loopback(RELAY_ID),
        99,
        0,
        INPUT_TIMEOUT,
    );
    for round in 0..4 {
        session
            .send_melee_hello()
            .expect("p26 tests: reason=hello_sent");
        relay.poll().expect("p26 tests: reason=relay_poll");
        session.poll().expect("p26 tests: reason=welcome_poll");
        session.tick().expect("p26 tests: reason=session_tick");
        assert_eq!(
            session.melee().and_then(|binding| binding.seat()),
            Some(1),
            "reason=same_seat_on_retransmit round={round}"
        );
    }
    assert_eq!(session.player_id(), 1);
    assert_eq!(
        relay.lobby().endpoint_for(1),
        Some(&Endpoint::Loopback(CLIENT_ID))
    );
}

// ---------------------------------------------------------------------------
// 二、2.4 派生一致性、帧 0 单包预算与本地静默注入验红
// ---------------------------------------------------------------------------

#[test]
fn two_endpoints_derive_same_static_placements_and_frame_zero_entities_match() {
    let fx = fixture();
    let bus = LoopbackBus::shared();
    let first = online_driver(&fx, CLIENT_ID, &bus);
    let second = online_driver(&fx, CLIENT_ID + 1, &bus);
    let derived_count = fx.defs.static_placements().len();
    assert_eq!(
        first.sim().static_placement_state(),
        second.sim().static_placement_state()
    );
    assert_eq!(
        first.sim().static_placement_state().entity_ids,
        (1..=derived_count as u64).collect::<Vec<_>>()
    );
    assert_eq!(
        first.sim().compute_state_hash(),
        second.sim().compute_state_hash()
    );
    assert_eq!(first.sim().first_difference(second.sim()), None);
    assert_eq!(first.sim().read_view().entities.len(), derived_count);
    assert_eq!(
        first.sim().read_view().tick,
        0,
        "reason=creation_does_not_advance"
    );

    // 同一帧 0 批经生产 `apply_frame` 应用到两端，实体集合与逐帧哈希一致。
    let mut sim_a = create(&fx);
    let mut sim_b = create(&fx);
    let hash_a = apply_zero(&fx, &mut sim_a);
    let hash_b = apply_zero(&fx, &mut sim_b);
    assert_eq!(hash_a, hash_b);
    assert_eq!(
        sim_a.read_view().entities.len(),
        derived_count + fx.opening.commands.len()
    );
    assert_eq!(sim_a.read_view().entities, sim_b.read_view().entities);
    assert_eq!(sim_a.first_difference(&sim_b), None);
    assert_eq!(
        sim_a.static_placement_state(),
        first.sim().static_placement_state()
    );
    assert_eq!(
        derived(&fx, &sim_a).first_opening_entity_id(),
        Ok(derived_count as u64 + 1)
    );

    // 派生身份只差一个冻结字段即分叉，帧 0 前可诊断（R12.4）。
    let mut variant = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: SEED,
            logic_fps: 30,
            content_hash: fx.injection.content_hash + 1,
        },
        fx.injection.world.clone(),
        fx.defs.clone(),
    );
    assert_ne!(
        variant.static_placement_state().identity,
        sim_a.static_placement_state().identity
    );
    assert!(variant.first_difference(&sim_a).is_some());
    let _ = apply_zero(&fx, &mut variant);
    assert_ne!(variant.compute_state_hash(), sim_a.compute_state_hash());
}

#[test]
fn frame_zero_payload_fits_single_packet_budget_and_stuffed_static_spawns_fail() {
    let fx = fixture();
    assert_eq!(MAX_OPENING_PAYLOAD, 1175, "reason=budget_not_relaxed");
    let batch = fx
        .opening
        .canonical_batch()
        .expect("p26 tests: reason=canonical_batch");
    assert!(
        batch.len() <= MAX_OPENING_PAYLOAD,
        "reason=frame_zero_single_packet"
    );
    let (commands, gameplay) =
        validate_opening_batch(&batch, &fx.config).expect("p26 tests: reason=validated_batch");
    assert_eq!(commands.len(), fx.opening.commands.len());
    assert!(gameplay.is_empty(), "reason=two_humans_have_no_set_ai");
    let hall = w3_app::definition_id("htow");
    let worker = w3_app::definition_id("hpea");
    assert!(commands.iter().all(|command| matches!(
        command.kind,
        CommandKind::Spawn { unit_def, .. } if unit_def == hall || unit_def == worker
    )));
    assert_eq!(commands.len(), 12, "reason=only_opening_entities");
    assert!(
        fx.injection.spawn_commands.is_empty(),
        "reason=static_placements_not_in_frame_stream"
    );

    // 反例：把静态摆放重新塞回帧 0，单包预算检查明确失败、不分片。
    let mut stuffed = fx.opening.commands.clone();
    stuffed.extend(fx.raw_spawns.iter().copied());
    assert!(stuffed.len() > fx.opening.commands.len());
    let encoded =
        encode_commands(&stuffed, &fx.opening.gameplay).expect("p26 tests: reason=defect_encoding");
    assert!(encoded.len() > MAX_OPENING_PAYLOAD);
    assert!(check_single_packet_budget(encoded.len()).is_err());
    assert!(canonical_opening_batch(&stuffed, &fx.opening.gameplay).is_err());
    // 正式态仍通过（元断言防恒真）。
    assert!(canonical_opening_batch(&fx.opening.commands, &fx.opening.gameplay).is_ok());
    // 装配层守卫：登记段非空时残留摆放命令 MUST 显式失败，不静默裁剪。
    let duplicate = w3_app::Injection {
        world: fx.injection.world.clone(),
        content_hash: fx.injection.content_hash,
        spawn_commands: fx.raw_spawns.clone(),
        definitions: fx.defs.clone(),
    };
    let error = LanOpening::from_melee(&duplicate, &fx.parsed, &fx.defs, fx.config.ai_target(), 0)
        .expect_err("p26 tests: reason=duplicate_spawn_source_must_fail");
    assert!(error.contains("reason=derived_placements_duplicate_spawn_source"));
}

#[test]
fn local_silent_static_spawn_injection_fails_hash_and_first_difference() {
    let fx = fixture();
    let mut formal = create(&fx);
    let mut defect = create(&fx);
    apply_zero(&fx, &mut formal);
    apply_zero(&fx, &mut defect);
    assert_eq!(formal.compute_state_hash(), defect.compute_state_hash());
    // 缺陷态：一端绕过 Relay 帧流在本地静默注入静态摆放 Spawn（帧 1）。
    let extra: Vec<Command> = (0..3)
        .map(|slot| {
            Command::new(
                Frame::new(1),
                SEAT_ONE,
                900_000 + slot,
                CommandKind::Spawn {
                    x: SimFixed::from_int(1).expect("p26 tests: reason=bounded_x"),
                    y: SimFixed::from_int(1).expect("p26 tests: reason=bounded_y"),
                    hp: 100,
                    speed: SimFixed::from_int(3).expect("p26 tests: reason=bounded_speed"),
                    attack_damage: 10,
                    attack_range: SimFixed::from_int(10).expect("p26 tests: reason=bounded_range"),
                    unit_def: 0,
                    facing: 0,
                },
            )
        })
        .collect();
    apply_frame(&mut defect, &extra, &[]).expect("p26 tests: reason=defect_state_constructed");
    assert_ne!(
        defect.compute_state_hash(),
        formal.compute_state_hash(),
        "reason=local_silent_injection_must_fail"
    );
    assert!(defect.first_difference(&formal).is_some());
    assert_eq!(
        defect.read_view().entities.len(),
        formal.read_view().entities.len() + extra.len()
    );
    // 正式态仍通过（元断言防退化）：同源帧 0 重放哈希 / 首差异一致。
    let mut replayed = create(&fx);
    apply_zero(&fx, &mut replayed);
    assert_eq!(formal.compute_state_hash(), replayed.compute_state_hash());
    assert_eq!(formal.first_difference(&replayed), None);
}

// ---------------------------------------------------------------------------
// 三、2.6 R1.4 过滤与 P24 视口不退化（含建筑选中集合 / 经典 M 键）
// ---------------------------------------------------------------------------

fn command_world(command: &Command) -> [f64; 2] {
    match command.kind {
        CommandKind::Spawn { x, y, .. } => {
            [x.raw() as f64 / SCALE as f64, y.raw() as f64 / SCALE as f64]
        }
        _ => [0.0, 0.0],
    }
}

fn positions(view: &WorldView, ids: &[u64]) -> Vec<(i64, i64)> {
    ids.iter()
        .map(|id| {
            let entity = view
                .entities
                .iter()
                .find(|entity| entity.id == *id)
                .expect("p26 tests: reason=entity_exists");
            (entity.x, entity.y)
        })
        .collect()
}

/// 登记段里 `speed_raw == 0` 的金矿 / 树木 / 建筑 / 资源点派生实体。
fn immovable_derived(fx: &Fixture, derived: &DerivedPlacementSources) -> Vec<u64> {
    derived
        .pairs()
        .filter_map(|(id, index)| {
            let placement = fx.parsed.units.get(index)?;
            let def = fx
                .defs
                .units()
                .get(&w3_app::definition_id(&placement.type_id))?;
            (def.speed_raw == 0).then_some(id)
        })
        .collect()
}

/// 夹具取景焦点：只读视图里全部实体世界坐标的包围盒中心（表现层 `f32`）。
///
/// 单套 yaw=0 下 `Camera::eye_and_target` 的眼位在焦点 -Y 侧，旧夹具用
/// `-OPENING_PAN` 把焦点推回地形中心会让实体落到相机背后；这里只给出世界
/// 焦点，平移量仍由 `camera::opening_focus_pan` 按生产同一换算接缝派生，
/// 不新增第二套相机 / yaw 口径，不进权威状态、FNV-1a 状态哈希或快照。
fn entity_focus(view: &WorldView) -> [f32; 2] {
    assert!(!view.entities.is_empty(), "reason=focus_entities_non_empty");
    let mut min = [f64::MAX, f64::MAX];
    let mut max = [f64::MIN, f64::MIN];
    for entity in &view.entities {
        let world = [
            entity.x as f64 / SCALE as f64,
            entity.y as f64 / SCALE as f64,
        ];
        for axis in 0..2 {
            min[axis] = min[axis].min(world[axis]);
            max[axis] = max[axis].max(world[axis]);
        }
    }
    [
        ((min[0] + max[0]) * 0.5) as f32,
        ((min[1] + max[1]) * 0.5) as f32,
    ]
}

/// 同源内容区判据：选中 / 定点用的屏幕点 MUST 落在 3D 内容区，不能是
/// 相机背后的确定 `-1e6` 退化值。
fn in_content_viewport(app: &ClientApp<FixedStepClient>, point: [f64; 2]) -> bool {
    let [x, y, width, height] = app.content_viewport().rect();
    point[0] >= f64::from(x)
        && point[0] < f64::from(x) + f64::from(width)
        && point[1] >= f64::from(y)
        && point[1] < f64::from(y) + f64::from(height)
}

/// 由同源 `ContentViewport` / `ScreenMapper` 派生一个明确的地面定点。
///
/// 内容区中心屏幕点经 `screen_to_world` 反解到 y=0 地面，再用同一
/// `freeze_point` 冻结边界自检；逐实体核对定点不与拾取包围盒相交，保证
/// 经典 `M` 的 `AimPoint` 经 R1.4 过滤走 `Move` 而非 `Attack`。相机 yaw /
/// zoom / pan 全部来自 `apply_local_seat` 的单套口径，不硬编码像素偏移、
/// 不改权威状态 / 哈希 / 快照。
fn ground_aim_point(app: &ClientApp<FixedStepClient>) -> [f64; 2] {
    let mapper = app.screen_mapper();
    let [x, y, width, height] = app.content_viewport().rect();
    let point = [
        f64::from(x) + f64::from(width) * 0.5,
        f64::from(y) + f64::from(height) * 0.5,
    ];
    assert!(
        in_content_viewport(app, point),
        "reason=aim_point_in_content"
    );
    let world = mapper
        .screen_to_world(point)
        .expect("p26 tests: reason=ground_hit");
    assert!(
        world.iter().all(|value| value.is_finite()),
        "reason=aim_ground_point_finite"
    );
    mapper
        .freeze_point(point)
        .expect("p26 tests: reason=freeze_ground_point");
    // 元断言：定点不命中任何实体包围盒；容差取生产 `input.rs::PICK_RADIUS`
    // 的两倍保守余量，命中即说明同源投影退化、`pick_enemy` 会转成 `Attack`。
    let margin = 48.0;
    let view = app.driver().view();
    assert!(!view.entities.is_empty(), "reason=aim_entities_exist");
    assert!(
        view.entities.iter().all(|entity| {
            let world = [
                entity.x as f64 / SCALE as f64,
                entity.y as f64 / SCALE as f64,
            ];
            let (min, max) = mapper.entity_screen_box(entity.id, world);
            !(point[0] >= min[0] - margin
                && point[0] <= max[0] + margin
                && point[1] >= min[1] - margin
                && point[1] <= max[1] + margin)
        }),
        "reason=aim_point_is_ground_not_entity"
    );
    point
}

fn wired_app(fx: &Fixture, offset: usize) -> (ClientApp<FixedStepClient>, DerivedPlacementSources) {
    let mut sim = create(fx);
    apply_zero(fx, &mut sim);
    let derived = derived(fx, &sim);
    let plan = SeatPlan::from_map(&fx.parsed, &fx.defs).expect("p26 tests: reason=seat_plan");
    let mut lib = library();
    let (_, starts) = bind_opening_entities(
        &mut lib,
        &fx.opening.commands,
        &fx.parsed.units,
        &BTreeMap::new(),
        &derived,
    )
    .expect("p26 tests: reason=bindings");
    let terrain = terrain();
    let app = ClientApp::new(FixedStepClient::from_match(sim), terrain.clone(), lib, 0)
        .with_movability(plan.opening_movability(&fx.opening.commands, &fx.defs, SEAT_ONE, offset))
        .with_start_locations(starts)
        .with_local_seat(SEAT_ONE, None);
    // `with_local_seat` 的 `None` 分支经 `apply_local_seat` 的唯一换算接缝
    // 把 `OPENING_PAN` 绝对焦点转成相对合成地形中心的平移，与真窗口的
    // `SeatPlan::camera_pan` 派生值同源；夹具 MUST NOT 再补一次 `-center`。
    let focus = plan
        .camera_pan(SEAT_ONE)
        .expect("p26 tests: reason=seat_camera_pan");
    let (_, target) = app.camera().eye_and_target(&terrain);
    assert!(
        (target[0] - focus[0]).abs() < 1.0e-3 && (target[1] - focus[1]).abs() < 1.0e-3,
        "reason=fixture_target_equals_seat_focus target={target:?} focus={focus:?}"
    );
    (app, derived)
}

#[test]
fn derived_presentation_bindings_keep_p24_viewport_boxes() {
    let fx = fixture();
    let mut sim = create(&fx);
    apply_zero(&fx, &mut sim);
    let derived = derived(&fx, &sim);
    let mut lib = library();
    let (bound, _) = bind_opening_entities(
        &mut lib,
        &fx.opening.commands,
        &fx.parsed.units,
        &BTreeMap::new(),
        &derived,
    )
    .expect("p26 tests: reason=bindings");
    assert_eq!(bound, fx.defs.static_placements().len() + 12);
    let view = sim.read_view();
    let ground = terrain();
    // 真实网格可用时屏幕包围盒来自烘焙模型；缺网格不再生成程序化几何。
    let mut baked_models = BTreeMap::new();
    for entity in &view.entities {
        if let Some(key) = lib.entity_binding(entity.id) {
            baked_models.entry(key.to_string()).or_insert_with(|| {
                let p = |x: f32, y: f32| [x, y, 0.5];
                w3_render::BakedModel {
                    triangles: vec![w3_render::BakedTriangle::colored(
                        [p(-0.5, -0.5), p(0.5, -0.5), p(0.0, 0.5)],
                        [[0.0, 0.0, 1.0]; 3],
                        [[1.0; 4]; 3],
                    )],
                }
            });
        }
    }
    for key in baked_models.keys() {
        lib.insert(key.clone(), w3_render::Model::default());
    }
    let mut scene = Scene::default();
    scene.consume(
        FrameInput {
            view: &view,
            events: &[],
        },
        &lib,
    );
    scene.set_entity_models(baked_models);
    for (w, h) in [(1920.0, 1080.0), (1440.0, 1080.0)] {
        let viewport = ViewportLayout::new(w, h).content_viewport(1.0);
        let [_, _, width, height] = viewport.rect();
        let mut state = CameraState::new(viewport.aspect());
        state.set_opening_view(&ground);
        // 单套 yaw=0 下眼位在焦点 -Y 侧；夹具把取景平移到
        // `view.entities` 的包围盒中心，仍经 `opening_focus_pan` 单一
        // 换算接缝（绝对焦点 − 地形中心），再由 `ContentViewport::projection`
        // 给出与呈现 / 拾取同源的投影。zoom / yaw 仍是开局既有值，
        // 不改相机常量、不引入第二套夹具 yaw 口径。
        state.set_initial_view(
            w3_client::OPENING_ZOOM,
            w3_client::camera::opening_focus_pan(entity_focus(&view), &ground),
        );
        let camera = state.camera();
        assert_eq!(camera.yaw, 0.0, "reason=fixture_uses_single_yaw");
        let (eye, target) = camera.eye_and_target(&ground);
        assert!(
            eye[1] < target[1],
            "reason=eye_is_on_minus_z_side viewport={w}:{h}"
        );
        let projection = viewport.projection(&camera, &ground);
        assert_eq!(
            projection.viewport_size(),
            [width as f32, height as f32],
            "reason=projection_shares_content_viewport viewport={w}:{h}"
        );
        // 元断言：同源投影对每个实体都给出有效屏幕盒，避免靠「相机背后
        // 的确定 -1e6」静默通过视口判据。
        assert!(
            view.entities.iter().all(|entity| {
                let screen = projection.world_to_screen([
                    entity.x as f64 / SCALE as f64,
                    entity.y as f64 / SCALE as f64,
                ]);
                screen
                    .iter()
                    .all(|value| value.is_finite() && *value > -1.0e5)
            }),
            "reason=all_derived_entities_are_in_front_of_camera viewport={w}:{h}"
        );
        let boxes = scene.entity_screen_boxes(&ground, &projection);
        // 派生静态摆放实体由预展开真实 glTF 顶点呈现，动态屏幕盒只覆盖
        // 开局实体；缺真实网格时不再生成程序化占位几何。
        let dynamic_count = view
            .entities
            .iter()
            .filter(|entity| !lib.is_static_only(entity.id))
            .count();
        assert_eq!(
            boxes.len(),
            dynamic_count,
            "reason=viewport_not_regressed viewport={w}:{h}"
        );
        assert!(
            derived
                .entity_ids
                .iter()
                .all(|id| lib.is_static_only(*id) || boxes.contains_key(id)),
            "reason=derived_entities_have_real_models viewport={w}:{h}"
        );
    }
    // 只读绑定不反写权威状态：哈希 / 派生身份与装配前一致。
    let hash = sim.compute_state_hash();
    assert_eq!(lib.entity_binding(1), Some("map-unit:hpea"));
    assert_eq!(sim.compute_state_hash(), hash);
    assert_eq!(sim.capture_snapshot().version, w3_core::SNAPSHOT_VERSION);
}

/// 帧 0 应用后的实际实体审计（与 `ClientApp::verify_opening_binding_once`
/// 同一函数）：派生段 + 帧 0 命令逐项核对，旧 `index+1` 绑定口径必验红。
#[test]
fn derived_view_binding_audit_matches_frame_zero_entities() {
    let fx = fixture();
    let mut sim = create(&fx);
    apply_zero(&fx, &mut sim);
    let derived = derived(&fx, &sim);
    let mut lib = library();
    bind_opening_entities(
        &mut lib,
        &fx.opening.commands,
        &fx.parsed.units,
        &BTreeMap::new(),
        &derived,
    )
    .expect("p26 tests: reason=bindings");
    let view = sim.read_view();
    let verified = verify_opening_bindings(
        &lib,
        &fx.opening.commands,
        &view,
        &fx.parsed.units,
        &derived,
    )
    .expect("p26 tests: reason=audit_passes");
    assert_eq!(verified, fx.defs.static_placements().len() + 12);
    // 形态①缺陷态：绑定退回未偏移口径，派生实体与帧 0 命令全部错位。
    let mut legacy = library();
    bind_opening_entities(
        &mut legacy,
        &fx.opening.commands,
        &fx.parsed.units,
        &BTreeMap::new(),
        &DerivedPlacementSources::default(),
    )
    .expect("p26 tests: reason=legacy_bindings");
    assert!(
        verify_opening_bindings(
            &legacy,
            &fx.opening.commands,
            &view,
            &fx.parsed.units,
            &derived,
        )
        .is_err()
    );
    // 只读审计不改权威哈希 / 快照。
    assert_eq!(sim.capture_snapshot().version, w3_core::SNAPSHOT_VERSION);
}

/// 含建筑选中集合 + 经典 `M` 键：只为可移动农民生成 `Move`，落点按稳定
/// `EntityId` 顺序；金矿 / 树木 / 建筑 / 资源点位置不变。
#[test]
fn r14_classic_m_key_only_moves_workers_and_static_placements_stay_still() {
    let fx = fixture();
    let (mut app, derived) = wired_app(&fx, derived_count(&fx));
    // 反序预放与中立实体同图共存：登记段含中立归属且起点槽为反序。
    assert_eq!(fx.parsed.units[0].type_id, "sloc");
    assert_eq!(fx.parsed.units[0].owner, 1);
    assert_eq!(fx.parsed.units[3].owner, 0);
    assert!(fx.defs.static_placements().values().any(|p| p.owner >= 12));

    let hall_def = w3_app::definition_id("htow");
    let worker_def = w3_app::definition_id("hpea");
    let hall_cmd = fx
        .opening
        .commands
        .iter()
        .find(|command| {
            command.player_id == SEAT_ONE
                && matches!(command.kind, CommandKind::Spawn { unit_def, .. } if unit_def == hall_def)
        })
        .expect("p26 tests: reason=hall_command");
    let worker_cmd = fx
        .opening
        .commands
        .iter()
        .find(|command| {
            command.player_id == SEAT_ONE
                && matches!(command.kind, CommandKind::Spawn { unit_def, .. } if unit_def == worker_def)
        })
        .expect("p26 tests: reason=worker_command");
    let mapper = app.screen_mapper();
    let hall_point = mapper.world_to_screen(command_world(hall_cmd));
    let worker_point = mapper.world_to_screen(command_world(worker_cmd));
    // 单套 yaw=0 下选中点须由同源 `screen_mapper` 落在内容区内，不能是
    // 相机背后的确定 -1e6；此元断言防「退化坐标碰巧框住全部实体」恒真。
    assert!(
        in_content_viewport(&app, hall_point) && in_content_viewport(&app, worker_point),
        "reason=selection_points_in_content"
    );
    app.apply_input(InputAction::SelectStart(hall_point))
        .expect("p26 tests: reason=select_start");
    app.apply_input(InputAction::SelectEnd(worker_point))
        .expect("p26 tests: reason=select_end");
    let selection: BTreeSet<u64> = app.selection().clone();
    assert!(!selection.is_empty(), "reason=mixed_selection_non_empty");
    let plan = SeatPlan::from_map(&fx.parsed, &fx.defs).expect("p26 tests: reason=seat_plan");
    let movability: MovabilityMap = plan.opening_movability(
        &fx.opening.commands,
        &fx.defs,
        SEAT_ONE,
        derived.entity_ids.len(),
    );
    let hall_id = movability
        .iter()
        .find(|(_, movable)| !*movable)
        .map(|(&id, _)| id)
        .expect("p26 tests: reason=hall_id");
    assert!(
        selection.contains(&hall_id),
        "reason=selection_includes_building"
    );
    assert!(selection.iter().any(|id| movability.get(id) == Some(&true)));

    let immovables = immovable_derived(&fx, &derived);
    assert!(
        !immovables.is_empty(),
        "reason=neutral_immovable_entities_exist"
    );
    let before = positions(&app.driver().view(), &immovables);
    let hall_before = positions(&app.driver().view(), &[hall_id]);
    // 经典 `M` 键：进入瞄准态不产命令，定点复用同一 R1.4 过滤入口。
    let aim = app
        .apply_input(InputAction::Hotkey('m'))
        .expect("p26 tests: reason=m_key");
    assert!(aim.is_empty(), "reason=move_aim_is_presentation_only");
    assert_eq!(app.input().aim(), AimState::Move);
    let target = ground_aim_point(&app);
    let produced = app
        .apply_input(InputAction::AimPoint(target))
        .expect("p26 tests: reason=aim_point");
    let movers: Vec<u64> = produced
        .iter()
        .filter_map(|command| match command {
            ClientCommand::Simulation(value) => match value.kind {
                CommandKind::Move { entity, .. } => Some(entity.value()),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert!(!movers.is_empty(), "reason=workers_receive_move");
    assert!(
        movers.windows(2).all(|pair| pair[0] < pair[1]),
        "reason=stable_entity_id_assignment"
    );
    assert!(!movers.contains(&hall_id), "reason=building_does_not_move");
    assert!(
        immovables.iter().all(|id| !movers.contains(id)),
        "reason=gold_mine_tree_building_resource_do_not_move"
    );
    assert!(
        movers
            .iter()
            .all(|id| selection.contains(id) && !immovables.contains(id)),
        "reason=only_selected_movable_entities_move"
    );
    // 全屏框选的正式有效判据：筛后集合与 `filter_movable` 一致。
    let effective = w3_client::input::effective_movability(&movability, &app.driver().view());
    let expected: Vec<u64> = w3_client::input::filter_movable(&selection, &effective);
    assert_eq!(movers, expected, "reason=r14_filter_unchanged");
    assert_eq!(app.input().aim(), AimState::None, "reason=aim_consumed");
    // 推进一帧后不可移动实体与建筑位置不变；派生身份 / 快照版本不变。
    app.advance_with_ticks(TICKS_PER_LOGIC_FRAME);
    let after = app.driver().view();
    assert_eq!(positions(&after, &immovables), before);
    assert_eq!(positions(&after, &[hall_id]), hall_before);
    assert_eq!(app.driver().snapshot().version, w3_core::SNAPSHOT_VERSION);
}

fn derived_count(fx: &Fixture) -> usize {
    fx.defs.static_placements().len()
}

/// 形态①缺陷态：装配层映射退回未偏移 `index+1` 口径后，帧 0 主城被
/// 只读视图 `speed>0` 占位值误判为可移动，R1.4 判据必验红。
#[test]
fn defect_unshifted_movability_moves_hall_under_classic_m_key() {
    let fx = fixture();
    let (mut app, derived) = wired_app(&fx, 0);
    assert!(
        !derived.entity_ids.is_empty(),
        "reason=derived_segment_non_empty"
    );
    let plan = SeatPlan::from_map(&fx.parsed, &fx.defs).expect("p26 tests: reason=seat_plan");
    let shifted = plan.opening_movability(
        &fx.opening.commands,
        &fx.defs,
        SEAT_ONE,
        derived.entity_ids.len(),
    );
    let hall_id = shifted
        .iter()
        .find(|(_, movable)| !*movable)
        .map(|(&id, _)| id)
        .expect("p26 tests: reason=hall_id");
    let mapper = app.screen_mapper();
    let hall_cmd = fx
        .opening
        .commands
        .iter()
        .find(|command| {
            command.player_id == SEAT_ONE
                && matches!(command.kind, CommandKind::Spawn { unit_def, .. } if unit_def == w3_app::definition_id("htow"))
        })
        .expect("p26 tests: reason=hall_command");
    let point = mapper.world_to_screen(command_world(hall_cmd));
    assert!(
        in_content_viewport(&app, point),
        "reason=hall_point_in_content"
    );
    let worker_cmd = fx
        .opening
        .commands
        .iter()
        .find(|command| {
            command.player_id == SEAT_ONE
                && matches!(command.kind, CommandKind::Spawn { unit_def, .. } if unit_def == w3_app::definition_id("hpea"))
        })
        .expect("p26 tests: reason=worker_command");
    let worker_point = mapper.world_to_screen(command_world(worker_cmd));
    assert!(
        in_content_viewport(&app, worker_point),
        "reason=worker_point_in_content"
    );
    app.apply_input(InputAction::SelectStart(point))
        .expect("p26 tests: reason=select_start");
    app.apply_input(InputAction::SelectEnd(worker_point))
        .expect("p26 tests: reason=select_end");
    let selection: BTreeSet<u64> = app.selection().clone();
    assert!(selection.contains(&hall_id), "reason=hall_selected");
    app.apply_input(InputAction::Hotkey('m'))
        .expect("p26 tests: reason=m_key");
    let produced = app
        .apply_input(InputAction::AimPoint(ground_aim_point(&app)))
        .expect("p26 tests: reason=aim_point");
    let movers: Vec<u64> = produced
        .iter()
        .filter_map(|command| match command {
            ClientCommand::Simulation(value) => match value.kind {
                CommandKind::Move { entity, .. } => Some(entity.value()),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert!(
        movers.contains(&hall_id),
        "reason=unshifted_movability_must_fail_r14_criterion"
    );
    // 正式态（偏移口径）仍把主城登记为不可移动。
    assert_eq!(shifted.get(&hall_id), Some(&false));
    assert!(EntityId::new(hall_id).is_some());
}
