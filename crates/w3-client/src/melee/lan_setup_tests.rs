//! `p23-lan-playable-window` 组 2 回归：联机开局冻结命令夹具经 relay
//! 帧流同步 + `run_ai` AI 席位 + `CODEBUDDY.md §5` 形态①反向验证。
//!
//! 全部为零资产合成 fixture（不读本机导出数据），经内存回环
//! `LoopbackBus` 与生产 `ClientSession` / `NetSessionDriver` 路径注入，
//! 不建旁路模拟、不读墙钟。

use w3_app::{Injection, inject_map};
use w3_content::{ParsedMap, Position3, TerrainHeightfield, UnitPlacement};
use w3_core::{
    Command, CommandKind, FrozenDefinitions, GameplayCommand, GameplayCommandKind, UnitDef,
};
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
/// 静态世界冻结范围：`129` 格 × 2 世界单位，Q47.16 raw。
const STATIC_WORLD_BOUND_RAW: i64 = 129 * w3_core::SCALE;
/// 装配层呈现对齐投影分母（`WORLD_SCALE=2/128=1/64` 的冻结整数倒数）。
const COORDINATE_DIVISOR: i64 = 64;

fn within_static_world(raw: i64) -> bool {
    raw.saturating_abs() <= STATIC_WORLD_BOUND_RAW
}

fn spawn_coords(commands: &[Command]) -> Vec<(i64, i64)> {
    commands
        .iter()
        .filter_map(|command| match command.kind {
            CommandKind::Spawn { x, y, .. } => Some((x.raw(), y.raw())),
            _ => None,
        })
        .collect()
}

/// 带两个 `sloc` 起始点的零资产地图（真实导出 schema 的合成子集）。
fn start_map() -> ParsedMap {
    let mut map = fixture_map();
    map.units.push(placement("sloc", 0, -5184.0, 2944.0, 7));
    map.units
        .push(placement("sloc", AI_PLAYER as i64, 4672.0, 2944.0, 48));
    map
}

/// 当前对局 FNV 定义键集合（`p20` 方案 B）。
fn fnv_definitions() -> FrozenDefinitions {
    FrozenDefinitions::new(
        vec![
            (
                w3_app::definition_id("htow"),
                UnitDef {
                    hp: 100,
                    mana: 0,
                    speed_raw: 0,
                    damage: 10,
                    range_raw: 0,
                    supply: 1,
                    train_frames: 10,
                },
            ),
            (
                w3_app::definition_id("hpea"),
                UnitDef {
                    hp: 100,
                    mana: 0,
                    speed_raw: 2,
                    damage: 10,
                    range_raw: 0,
                    supply: 1,
                    train_frames: 10,
                },
            ),
        ],
        vec![],
        vec![],
        vec![],
    )
    .expect("lan setup tests: reason=valid_definitions")
}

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
            // 原始 owner 是地图槽号，不是联机席位；`start_map` 的两条 `sloc`
            // 槽为 0 / 2，P25 升序重映射到 1 / 2，中立 owner=12 保留原归属。
            placement("htow", 0, 100.0, 100.0, 1),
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
    // `SetAi{enabled:true}` 的外层 `player_id` 是 AI 目标席（2），两端
    // `AiState::targets` 有序集合一致；旧 `enabled: bool` 语义已由 v18 移除。
    let first_snapshot = fx.first.sim().capture_snapshot();
    let second_snapshot = fx.second.sim().capture_snapshot();
    assert!(first_snapshot.gameplay.ai.targets.contains(&AI_PLAYER));
    assert_eq!(
        first_snapshot.gameplay.ai.targets,
        second_snapshot.gameplay.ai.targets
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

#[test]
fn opening_with_melee_start_uplinks_projected_commands_via_submit_input_only() {
    let mut fx = fixture();
    let map = start_map();
    let defs = fnv_definitions();
    let start = crate::melee::lan_start::melee_start_commands(&map, &defs)
        .expect("lan setup tests: reason=valid_melee_start");
    let opening =
        LanOpening::from_injection_with_melee_start(&fx.injection, &map, &defs, AI_PLAYER, 0)
            .expect("lan setup tests: reason=valid_opening");
    assert_eq!(
        opening.commands.len(),
        fx.injection.spawn_commands.len() + start.len()
    );
    assert_eq!(
        &opening.commands[fx.injection.spawn_commands.len()..],
        start.as_slice()
    );
    assert!(opening.gameplay_is_only_set_ai());

    // 注入批已在冻结边界投影：真实摆放段与新增开局段、旧入口同处
    // 静态世界空间，装配层 MUST NOT 二次投影。
    let before = spawn_coords(&fx.opening.commands);
    let after = spawn_coords(&opening.commands);
    assert_eq!(after.len(), opening.commands.len());
    assert!(
        after
            .iter()
            .all(|&(x, y)| within_static_world(x) && within_static_world(y))
    );
    assert!(
        before
            .iter()
            .all(|&(x, y)| within_static_world(x) && within_static_world(y))
    );
    // 元断言：显式构造「退回导出尺度」的缺陷态，同一判据必失败（非恒真）。
    let defect: Vec<(i64, i64)> = before
        .iter()
        .map(|&(x, y)| (x * COORDINATE_DIVISOR, y * COORDINATE_DIVISOR))
        .collect();
    assert_ne!(defect, before);
    assert!(
        !defect
            .iter()
            .all(|&(x, y)| within_static_world(x) && within_static_world(y)),
        "reason=export_scale_placements_must_fail_static_world_criterion"
    );
    for (injected, opening_coord) in before.iter().zip(after.iter()) {
        assert_eq!(opening_coord.0, injected.0, "reason=no_second_projection_x");
        assert_eq!(opening_coord.1, injected.1, "reason=no_second_projection_y");
    }

    // 开局命令仍只经 `submit_input` 上行同一个 `CommandBatch`。
    opening
        .uplink(fx.first.session_mut())
        .expect("lan setup tests: reason=uplink_valid");
    let (_, bytes) = fx
        .relay
        .recv()
        .expect("lan setup tests: reason=input_packet_received")
        .expect("lan setup tests: reason=input_packet_not_empty");
    let packet = Packet::decode(&bytes).expect("lan setup tests: reason=packet_valid");
    assert_eq!(packet.kind, PacketKind::Input);
    assert_eq!(packet.frame, 0);
    let (commands, gameplay) =
        decode_commands(&packet.payload).expect("lan setup tests: reason=payload_valid");
    assert_eq!(commands, opening.commands);
    assert_eq!(gameplay, opening.gameplay);
    assert_eq!(
        commands.len(),
        fx.injection.spawn_commands.len() + start.len()
    );
}

/// 双 AI 目标（零真人）按稳定席位序发两条 `SetAi`；单目标逐字节不变、
/// 双真人玩法段为空，且缺陷态（错序 / AI 决策进帧流）必判红。
#[test]
fn dual_ai_targets_emit_two_set_ai_in_stable_seat_order() {
    use super::{SET_AI_SEQUENCE, set_ai_sequence};

    let fx = fixture();
    let map = start_map();
    let defs = fnv_definitions();
    let start = crate::melee::lan_start::melee_start_commands(&map, &defs)
        .expect("lan setup tests: reason=valid_melee_start");
    let single =
        LanOpening::from_start_commands(&fx.injection, &map, &defs, &[2], 0, start.clone())
            .expect("lan setup tests: reason=single_target_valid");
    let dual =
        LanOpening::from_start_commands(&fx.injection, &map, &defs, &[1, 2], 0, start.clone())
            .expect("lan setup tests: reason=dual_target_valid");
    let none = LanOpening::from_start_commands(&fx.injection, &map, &defs, &[], 0, start.clone())
        .expect("lan setup tests: reason=no_target_valid");
    // 常规命令段与既有 1 真人形态完全同源，只有玩法段按目标数扩展。
    assert_eq!(single.commands, dual.commands);
    assert_eq!(single.commands, none.commands);
    assert_eq!(single.gameplay.len(), 1);
    assert_eq!(single.gameplay[0].player_id, 2);
    assert_eq!(single.gameplay[0].sequence, SET_AI_SEQUENCE);
    assert!(single.gameplay_matches_ai_target(Some(2), 0));
    assert!(single.gameplay_is_only_set_ai());
    assert_eq!(dual.gameplay.len(), 2);
    assert!(dual.gameplay_matches_ai_targets(&[1, 2], 0));
    assert_eq!(dual.gameplay[0].sequence, set_ai_sequence(0));
    assert_eq!(dual.gameplay[1].sequence, set_ai_sequence(1));
    assert!(dual.gameplay.iter().all(|command| {
        command.execute_frame.value() == 0
            && matches!(command.kind, GameplayCommandKind::SetAi { enabled: true })
    }));
    assert!(none.gameplay.is_empty());
    assert!(none.gameplay_matches_ai_targets(&[], 0));
    // 形态①反例 ①：目标序被交换，同一判据必红。
    assert!(!dual.gameplay_matches_ai_targets(&[2, 1], 0));
    assert!(!dual.gameplay_matches_ai_targets(&[2], 0));
    // 形态①反例 ②：把 AI 决策命令混进帧 0 批，玩法段判据必红。
    let mut with_ai_decision = dual.clone();
    with_ai_decision.gameplay.push(GameplayCommand::new(
        w3_core::Frame::new(0),
        1,
        SET_AI_SEQUENCE + 10,
        GameplayCommandKind::SetAi { enabled: true },
    ));
    assert!(!with_ai_decision.gameplay_matches_ai_targets(&[1, 2], 0));
    // 元断言：正式态仍通过，防判据恒真。
    assert!(dual.gameplay_matches_ai_targets(&[1, 2], 0));
}
