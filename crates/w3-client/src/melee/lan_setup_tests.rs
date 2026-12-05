//! `p23-lan-playable-window` 组 2 回归：联机开局冻结命令夹具经 relay
//! 帧流同步 + `run_ai` AI 席位 + `CODEBUDDY.md §5` 形态①反向验证。
//!
//! 全部为零资产合成 fixture（不读本机导出数据），经内存回环
//! `LoopbackBus` 与生产 `ClientSession` / `NetSessionDriver` 路径注入，
//! 不建旁路模拟、不读墙钟。

use w3_app::{Injection, inject_map};
use w3_content::{ParsedMap, Position3, TerrainHeightfield, UnitPlacement};
use w3_core::{Command, FrozenDefinitions, GameplayCommand, GameplayCommandKind};
use w3_net::packet::{Packet, PacketKind, decode_commands, encode_commands};
use w3_net::transport::{Endpoint, LoopbackBus, LoopbackTransport};
use w3_net::{ClientSession, Transport};

use super::LanOpening;
use crate::accumulator::TICKS_PER_LOGIC_FRAME;
use crate::app::StepDriver;
use crate::net_driver::NetSessionDriver;

const SEED: u64 = 0x5eed;
const RELAY_ID: u8 = 9;
const FIRST_ID: u8 = 1;
const SECOND_ID: u8 = 2;
const AI_PLAYER: u8 = 2;
const INPUT_TIMEOUT: u64 = 100_000;

type Driver = NetSessionDriver<LoopbackTransport>;

fn placement(type_id: &str, owner: i64, x: f64, y: f64, creation_number: i64) -> UnitPlacement {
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

/// 最小真实结构摆放：双方主城 / 农民 / 金矿。
fn fixture_map() -> ParsedMap {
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
            placement("htow", 1, 100.0, 100.0, 1),
            placement("htow", AI_PLAYER as i64, 900.0, 900.0, 2),
            placement("hpea", AI_PLAYER as i64, 910.0, 900.0, 3),
            placement("ngol", 12, 930.0, 900.0, 4),
        ],
        doodads: Vec::new(),
    }
}

/// 与组 1 装配入口同源的冻结定义（空集合，联机开局夹具不消费具体定义）。
fn defs() -> FrozenDefinitions {
    FrozenDefinitions::empty()
}

struct LanFixture {
    first: Driver,
    second: Driver,
    relay: LoopbackTransport,
    injection: Injection,
    opening: LanOpening,
}

/// 共享内存总线上的两个联机端点 + 伪 relay 端点。
fn fixture() -> LanFixture {
    let injection = inject_map(&fixture_map()).expect("lan setup tests: reason=inject_valid");
    let bus = LoopbackBus::shared();
    let first_transport = LoopbackTransport::new(FIRST_ID, &bus);
    let second_transport = LoopbackTransport::new(SECOND_ID, &bus);
    let relay = LoopbackTransport::new(RELAY_ID, &bus);
    let first_session = ClientSession::with_timeout(
        first_transport,
        Endpoint::Loopback(RELAY_ID),
        FIRST_ID,
        0,
        INPUT_TIMEOUT,
    );
    let second_session = ClientSession::with_timeout(
        second_transport,
        Endpoint::Loopback(RELAY_ID),
        SECOND_ID,
        0,
        INPUT_TIMEOUT,
    );
    let first = NetSessionDriver::with_definitions(
        SEED,
        injection.content_hash,
        injection.world.clone(),
        defs(),
        first_session,
    );
    let second = NetSessionDriver::with_definitions(
        SEED,
        injection.content_hash,
        injection.world.clone(),
        defs(),
        second_session,
    );
    let opening = LanOpening::from_injection(&injection, AI_PLAYER, 0);
    LanFixture {
        first,
        second,
        relay,
        injection,
        opening,
    }
}

/// 把两类命令封成 `PacketKind::Frame` 从伪 relay 注入指定端点。
fn send_frame(
    relay: &mut LoopbackTransport,
    target: u8,
    sequence: u32,
    commands: &[Command],
    gameplay: &[GameplayCommand],
) {
    let payload = encode_commands(commands, gameplay).expect("protobuf encoding is deterministic");
    let packet = Packet::new(PacketKind::Frame, RELAY_ID, sequence, 0, payload);
    let bytes = packet.encode().expect("W3N1 header encoding succeeds");
    relay
        .send(&Endpoint::Loopback(target), &bytes)
        .expect("loopback send succeeds");
}

/// 同一冻结开局帧注入两端并经 `apply_frame` 消费一帧。
fn apply_opening(fx: &mut LanFixture, commands: &[Command], gameplay: &[GameplayCommand]) {
    send_frame(&mut fx.relay, FIRST_ID, 1, commands, gameplay);
    send_frame(&mut fx.relay, SECOND_ID, 1, commands, gameplay);
    fx.first.advance_ticks(TICKS_PER_LOGIC_FRAME);
    fx.second.advance_ticks(TICKS_PER_LOGIC_FRAME);
}

/// 判据：两端逐帧哈希一致、无状态差异、已推进、且开局玩法命令只有 SetAi。
fn synchronized(first: &Driver, second: &Driver, opening: &LanOpening) -> bool {
    first.applied_trace() == second.applied_trace()
        && !first.applied_trace().is_empty()
        && first.sim().first_difference(second.sim()).is_none()
        && opening.gameplay_is_only_set_ai()
}

#[test]
fn opening_uplink_uses_submit_input_only() {
    let mut fx = fixture();
    fx.opening
        .uplink(fx.first.session_mut())
        .expect("lan setup tests: reason=uplink_valid");
    let (_, bytes) = fx
        .relay
        .recv()
        .expect("lan setup tests: reason=input_packet_received")
        .expect("lan setup tests: reason=input_packet_not_empty");
    let packet = Packet::decode(&bytes).expect("lan setup tests: reason=packet_valid");
    assert_eq!(packet.kind, PacketKind::Input);
    assert_eq!(packet.sender, FIRST_ID);
    assert_eq!(packet.frame, 0);
    let (commands, gameplay) =
        decode_commands(&packet.payload).expect("lan setup tests: reason=payload_valid");
    assert_eq!(commands, fx.opening.commands);
    assert_eq!(gameplay, fx.opening.gameplay);
    // 两种命令在同一 CommandBatch 内，无本地静默提交路径。
    assert_eq!(commands.len(), fx.injection.spawn_commands.len());
    assert!(fx.opening.gameplay_is_only_set_ai());
    assert_eq!(fx.opening.frame, 0);
}

#[test]
fn opening_frame_is_synchronized_across_two_endpoints() {
    let mut fx = fixture();
    let commands = fx.opening.commands.clone();
    let gameplay = fx.opening.gameplay.clone();
    apply_opening(&mut fx, &commands, &gameplay);
    assert!(synchronized(&fx.first, &fx.second, &fx.opening));
    // `SetAi{enabled:true}` 启用内核 run_ai、两端 AI 状态一致。
    let first_snapshot = fx.first.sim().capture_snapshot();
    let second_snapshot = fx.second.sim().capture_snapshot();
    assert!(first_snapshot.gameplay.ai.enabled);
    assert_eq!(
        first_snapshot.gameplay.ai.enabled,
        second_snapshot.gameplay.ai.enabled
    );
    // 真实摆放 Spawn 经帧流执行、两端实体同源。
    let first_view = fx.first.sim().read_view();
    let second_view = fx.second.sim().read_view();
    assert_eq!(first_view.entities.len(), fx.injection.spawn_commands.len());
    assert_eq!(first_view.entities, second_view.entities);
    // 无 AiScript 决策命令注入帧流。
    assert!(fx.opening.gameplay_is_only_set_ai());
}

#[test]
fn defect_state_fails_synchronization_criterion() {
    let mut fx = fixture();
    let commands = fx.opening.commands.clone();
    let gameplay = fx.opening.gameplay.clone();
    apply_opening(&mut fx, &commands, &gameplay);
    assert!(synchronized(&fx.first, &fx.second, &fx.opening));

    // 元断言：正式态判据通过、缺陷态构造确实不同、判据非恒真。
    assert!(!fx.first.applied_trace().is_empty());

    // 缺陷态 1：只给一端注入冻结开局帧（等价于一端本地代跑、另一端帧流）。
    let mut one_sided = fixture();
    send_frame(
        &mut one_sided.relay,
        FIRST_ID,
        1,
        &one_sided.opening.commands,
        &one_sided.opening.gameplay,
    );
    one_sided.first.advance_ticks(TICKS_PER_LOGIC_FRAME);
    one_sided.second.advance_ticks(TICKS_PER_LOGIC_FRAME);
    assert!(
        !synchronized(&one_sided.first, &one_sided.second, &one_sided.opening),
        "reason=one_sided_frame_must_break_two_endpoint_identity"
    );

    // 缺陷态 2：把 AiScript 风格的训练命令注入联机帧流。
    let mut script = fixture();
    let mut defect_gameplay = script.opening.gameplay.clone();
    defect_gameplay.push(GameplayCommand::new(
        w3_core::Frame::new(1),
        AI_PLAYER,
        200_000,
        GameplayCommandKind::Train {
            producer: w3_core::EntityId::new(2).expect("non-zero entity"),
            unit_def: w3_app::definition_id("lan.defect.train"),
            is_building: false,
        },
    ));
    assert!(
        !LanOpening {
            gameplay: defect_gameplay.clone(),
            ..script.opening.clone()
        }
        .gameplay_is_only_set_ai()
    );
    let commands = script.opening.commands.clone();
    apply_opening(&mut script, &commands, &defect_gameplay);
    let defect_opening = LanOpening {
        gameplay: defect_gameplay,
        ..script.opening.clone()
    };
    assert!(
        !synchronized(&script.first, &script.second, &defect_opening),
        "reason=ai_script_uplink_must_fail_opening_criterion"
    );
    // 正式态仍通过（元断言防退化）。
    assert!(synchronized(&fx.first, &fx.second, &fx.opening));
}
