//! `p23-lan-playable-window` 组 3 回归：联机回放往返、逐帧哈希一致、
//! 一局胜负闭环与 `CODEBUDDY.md §5` 形态①反向验证。
//!
//! 全部为零资产合成 fixture（不读本机导出数据），经内存回环
//! `LoopbackBus` 与生产 `ClientSession` / `NetSessionDriver` 路径注入，
//! 不建旁路模拟、不读墙钟。回放 v3 追加双模式（双真人 / 真人对 AI）
//! 记录 → 保存/加载 → 逐帧重放与快照恢复验收，覆盖开局重传 / 补发
//! 的帧 0 唯一性与「无第二份 AI 决策命令」改坏验红（tasks 4.1 / D5）。

use w3_app::{Injection, Replay, ReplayError, inject_map, load_replay, save_replay};
use w3_content::{ParsedMap, Position3, TerrainHeightfield, UnitPlacement};
use w3_core::{
    Command, CommandKind, EntityId, FactionSlot, FactionUnitRole, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, MeleeMechanismsConstants, RtsMatch,
    SimFixed, Snapshot, UnitDef,
};
use w3_net::packet::{Packet, PacketKind, encode_commands};
use w3_net::payload::payload_resync_replay;
use w3_net::transport::{Endpoint, LoopbackBus, LoopbackTransport};
use w3_net::{ClientSession, FrameCommands, Transport};

use super::{apply_lan_replay, replay_from_driver};
use crate::accumulator::TICKS_PER_LOGIC_FRAME;
use crate::app::StepDriver;
use crate::melee::lan_setup::LanOpening;
use crate::melee::lan_start::COORDINATE_DIVISOR;
use crate::net_driver::NetSessionDriver;

const SEED: u64 = 0x5eed;
const RELAY_ID: u8 = 9;
const FIRST_ID: u8 = 1;
const SECOND_ID: u8 = 2;
const AI_PLAYER: u8 = 2;
const INPUT_TIMEOUT: u64 = 100_000;
/// 本地攻击者贴近 AI 主城，使既有 `Attack` 在短窗口命中。
const ATTACKER_X: f64 = 895.0;
const ATTACKER_Y: f64 = 895.0;
const AI_HALL_X: f64 = 900.0;
const AI_HALL_Y: f64 = 900.0;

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
            placement("htow", AI_PLAYER as i64, AI_HALL_X, AI_HALL_Y, 2),
            placement("hpea", 1, ATTACKER_X, ATTACKER_Y, 3),
            // CPU 闭环 fixture 把金矿登记在 AI 席位：真实导出数据的中立
            // 席位 12 会进 `players`，使 `resolve_victory` 的
            // `active.len()==1` 判据不成立，该口径差登记为已知限制、
            // 不静默改内核（design D3 / `decision-memo.md`）。
            placement("ngol", AI_PLAYER as i64, 930.0, 900.0, 4),
        ],
        doodads: Vec::new(),
    }
}

struct Harness {
    first: Driver,
    second: Driver,
    relay: LoopbackTransport,
    injection: Injection,
    opening: LanOpening,
    snapshots: Vec<Snapshot>,
}

fn fixture() -> Harness {
    let injection = inject_map(&fixture_map()).expect("lan replay tests: reason=inject_valid");
    harness(injection, FrozenDefinitions::empty())
}

fn harness(injection: Injection, defs: FrozenDefinitions) -> Harness {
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
        defs.clone(),
        first_session,
    );
    let second = NetSessionDriver::with_definitions(
        SEED,
        injection.content_hash,
        injection.world.clone(),
        defs,
        second_session,
    );
    let opening = LanOpening::from_injection(&injection, AI_PLAYER, 0);
    Harness {
        first,
        second,
        relay,
        injection,
        opening,
        snapshots: Vec::new(),
    }
}

/// 把两类命令封成 `PacketKind::Frame` 从伪 relay 注入指定端点。
fn send_frame(
    relay: &mut LoopbackTransport,
    target: u8,
    sequence: u32,
    frame: u64,
    commands: &[Command],
    gameplay: &[GameplayCommand],
) {
    let payload = encode_commands(commands, gameplay).expect("protobuf encoding is deterministic");
    let packet = Packet::new(PacketKind::Frame, RELAY_ID, sequence, frame, payload);
    let bytes = packet.encode().expect("W3N1 header encoding succeeds");
    relay
        .send(&Endpoint::Loopback(target), &bytes)
        .expect("loopback send succeeds");
}

/// 同一冻结帧注入两端并各推进恰好一帧。
fn apply_both(
    h: &mut Harness,
    sequence: u32,
    frame: u64,
    commands: &[Command],
    gameplay: &[GameplayCommand],
) {
    send_frame(&mut h.relay, FIRST_ID, sequence, frame, commands, gameplay);
    send_frame(&mut h.relay, SECOND_ID, sequence, frame, commands, gameplay);
    let applied_before = h.first.applied_frames().len();
    h.first.advance_ticks(TICKS_PER_LOGIC_FRAME);
    h.second.advance_ticks(TICKS_PER_LOGIC_FRAME);
    if h.first.applied_frames().len() > applied_before {
        let snapshot = h.first.sim().capture_snapshot();
        assert_eq!(snapshot, h.second.sim().capture_snapshot());
        h.snapshots.push(snapshot);
    }
}

/// 按冻结坐标 + owner 从只读视图中定位唯一实体。
///
/// 期望值按 `COORDINATE_DIVISOR` 整数投影到玩法世界尺度，与
/// `inject_map` 的冻结边界同源（导出单位常量本身不改）。
fn entity_at(view: &w3_core::WorldView, x: f64, y: f64, owner: u8) -> EntityId {
    let fx = w3_app::freeze_f64(x).expect("bounded fixture x").raw() / COORDINATE_DIVISOR;
    let fy = w3_app::freeze_f64(y).expect("bounded fixture y").raw() / COORDINATE_DIVISOR;
    let entity = view
        .entities
        .iter()
        .find(|entity| entity.x == fx && entity.y == fy && entity.owner == owner)
        .expect("lan replay tests: reason=fixture_entity_present");
    EntityId::new(entity.id).expect("lan replay tests: reason=positive_entity_id")
}

/// 注入开局帧 + 若干 Noop 帧，返回推进后的夹具。
fn fixture_with_frames(count: u64) -> Harness {
    let mut h = fixture();
    let opening_commands = h.opening.commands.clone();
    let opening_gameplay = h.opening.gameplay.clone();
    apply_both(&mut h, 1, 0, &opening_commands, &opening_gameplay);
    for frame in 1..count {
        let commands = vec![Command::new(
            Frame::new(frame),
            FIRST_ID,
            frame as u32 + 100,
            CommandKind::Noop,
        )];
        apply_both(&mut h, frame as u32 + 10, frame, &commands, &[]);
    }
    h
}

#[test]
fn replay_roundtrip_matches_applied_frames_and_hashes() {
    let h = fixture_with_frames(6);
    assert_eq!(h.first.applied_trace(), h.second.applied_trace());
    assert_eq!(h.first.sim().first_difference(h.second.sim()), None);

    let replay = replay_from_driver(&h.first);
    let bytes = replay
        .encode()
        .expect("lan replay tests: reason=encode_valid");
    let decoded = Replay::decode(&bytes).expect("lan replay tests: reason=decode_valid");
    assert_eq!(decoded.encode().expect("roundtrip encode"), bytes);

    // 保存 / 加载往返（临时目录，不落仓库、不入库任何资产）。
    let path = std::env::temp_dir().join("p23_lan_replay_roundtrip.bin");
    save_replay(&path, &replay).expect("lan replay tests: reason=save_valid");
    let loaded = load_replay(&path).expect("lan replay tests: reason=load_valid");
    assert_eq!(loaded.encode().expect("loaded encode"), bytes);
    let _ = std::fs::remove_file(&path);

    // 回放逐帧哈希与原局一致（R12.4）：用同一份权威帧流重放。
    let mut target = replay_sim(&h.injection);
    assert_application(&mut target, &loaded, &h, 0);
    assert_eq!(target.first_difference(h.first.sim()), None);
}

#[test]
fn defect_state_fails_replay_criterion() {
    let h = fixture_with_frames(4);
    let replay = replay_from_driver(&h.first);
    assert!(replay.encode().is_ok());

    // 元断言：正式态帧号严格递增、判据非恒真。
    let frames: Vec<FrameCommands> = h.first.applied_frames().to_vec();
    assert!(frames.windows(2).all(|pair| pair[0].frame < pair[1].frame));

    // 缺陷态 1：帧号乱序（本地静默拼接命令流的典型退化）→ encode 显式失败。
    let mut defect_frames = frames.clone();
    defect_frames.swap(0, 1);
    let defect_replay = Replay::new(
        h.first.sim().definitions().content_hash(),
        h.first.sim().capture_snapshot().content_hash,
        h.first.sim().config().seed,
        defect_frames,
    );
    assert!(
        defect_replay.encode().is_err(),
        "reason=non_monotonic_frames_must_fail"
    );

    // 缺陷态 2：只给一端注入帧（等价一端本地代跑）→ 两端逐帧哈希不一致。
    let mut one_sided = fixture();
    let opening_commands = one_sided.opening.commands.clone();
    let opening_gameplay = one_sided.opening.gameplay.clone();
    send_frame(
        &mut one_sided.relay,
        FIRST_ID,
        1,
        0,
        &opening_commands,
        &opening_gameplay,
    );
    one_sided.first.advance_ticks(TICKS_PER_LOGIC_FRAME);
    one_sided.second.advance_ticks(TICKS_PER_LOGIC_FRAME);
    assert_ne!(
        one_sided.first.applied_trace(),
        one_sided.second.applied_trace()
    );
    assert!(
        one_sided
            .first
            .sim()
            .first_difference(one_sided.second.sim())
            .is_some()
    );

    // 正式态仍通过（元断言防退化）。
    assert!(replay.encode().is_ok());
    assert_eq!(h.first.sim().first_difference(h.second.sim()), None);
}

#[test]
fn frozen_command_flow_replays_victory_by_destroying_the_last_building() {
    let mut map = fixture_map();
    // 合成矿只作经济登记目标，不留一个另算建筑的敌方预放。
    map.units.retain(|unit| unit.type_id != "ngol");
    let mut injection = inject_map(&map).expect("valid victory map");
    const HALL: w3_core::DefId = 71;
    for spawn in &mut injection.spawn_commands {
        let CommandKind::Spawn {
            unit_def,
            hp,
            attack_damage,
            ..
        } = &mut spawn.kind
        else {
            panic!("expected synthetic placement spawn");
        };
        if spawn.sequence <= 2 {
            *unit_def = HALL;
            *hp = 100;
            *attack_damage = 0;
        } else {
            *attack_damage = 100;
        }
    }
    let mut mechanisms = MeleeMechanismsConstants::default();
    mechanisms.combat.victory_requires_buildings = true;
    mechanisms.combat.rooted_ancients_block_move = true;
    let hall = UnitDef {
        hp: 100,
        mana: 0,
        speed_raw: SimFixed::ONE.raw(),
        damage: 0,
        range_raw: 0,
        supply: 0,
        train_frames: 1,
    };
    let role = FactionUnitRole {
        slot: FactionSlot::First,
        is_building: true,
        uprootable: false,
        requires_blight: false,
        is_worker: false,
        is_undead: false,
    };
    let defs = FrozenDefinitions::new(vec![(HALL, hall)], vec![], vec![], vec![])
        .unwrap()
        .with_faction_unit_roles([(HALL, role)].into())
        .with_melee_mechanisms(mechanisms);
    let mut h = harness(injection, defs.clone());
    let opening = h.opening.clone();
    apply_both(&mut h, 1, 0, &opening.commands, &opening.gameplay);
    let view = h.first.sim().read_view();
    let attacker = entity_at(&view, ATTACKER_X, ATTACKER_Y, FIRST_ID);
    let ai_hall = entity_at(&view, AI_HALL_X, AI_HALL_Y, AI_PLAYER);
    let gather = [(FIRST_ID, attacker), (AI_PLAYER, ai_hall)].map(|(player, unit)| {
        GameplayCommand::new(
            Frame::new(1),
            player,
            10,
            GameplayCommandKind::Gather {
                unit,
                mine: EntityId::NONE,
            },
        )
    });
    apply_both(&mut h, 2, 1, &[], &gather);
    assert!(!h.snapshots[1].gameplay.victory.resolved);
    assert_eq!(h.snapshots[1].gameplay.players.len(), 2);
    let attack = Command::new(
        Frame::new(2),
        FIRST_ID,
        11,
        CommandKind::Attack {
            attacker,
            target: ai_hall,
        },
    );
    apply_both(&mut h, 3, 2, &[attack], &[]);
    assert!(
        !h.first
            .sim()
            .read_view()
            .entities
            .iter()
            .any(|e| e.id == ai_hall.value() && e.alive)
    );
    let victory = h.first.sim().capture_snapshot().gameplay.victory;
    assert!(victory.resolved);
    assert_eq!(victory.winner, Some(FIRST_ID));
    assert_eq!(victory.resolved_frame, 2);
    for frame in 3..=8 {
        apply_both(&mut h, frame as u32 + 1, frame, &[], &[]);
        assert_eq!(h.first.sim().capture_snapshot().gameplay.victory, victory);
    }

    let recording = replay_from_driver(&h.first);
    let replay = Replay::decode(&recording.encode().unwrap()).unwrap();
    let mut target = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: SEED,
            logic_fps: 30,
            content_hash: h.injection.content_hash,
        },
        h.injection.world.clone(),
        defs,
    );
    assert_application(&mut target, &replay, &h, 0);
    assert_eq!(target.first_difference(h.first.sim()), None);
    assert_eq!(target.capture_snapshot().gameplay.victory, victory);
}

/// 生产入口链源码：CLI 薄包装 + 唯一装配模块（`war3_lan` 菜单入口共用
/// 后者），断言口径与改动前一致（tasks 3.4 / 规格门 B1）。
const ENTRY_SRC: &str = concat!(
    include_str!("../../examples/lan_melee.rs"),
    include_str!("lan_launch.rs")
);

/// 联机入口参数化与失败显式性的判据（tasks 3.4 / 规格门 B1）。
fn entry_is_parameterized(src: &str) -> bool {
    src.contains("args.len() < 6")
        && src.contains("UdpTransport::bind(bind)")
        && src.contains("reason=udp_bind_failed")
        && !src.contains("bind(\"127.0.0.1:0\")")
}

#[test]
fn lan_entry_parameters_are_explicit_and_not_loopback_hardcoded() {
    let src = ENTRY_SRC;
    assert!(entry_is_parameterized(src));
    // 地址解析显式失败 / 可达地址显式成功，无静默回退。
    assert!("not-an-address".parse::<std::net::SocketAddr>().is_err());
    assert!("192.168.1.10:0".parse::<std::net::SocketAddr>().is_ok());
    assert!(src.contains("reason=relay_address_invalid"));
    assert!(src.contains("reason=player_id_invalid"));
    assert!(src.contains("reason=load_map_failed"));
}

#[test]
fn defect_silent_loopback_fallback_fails_parameter_criterion() {
    let src = ENTRY_SRC;
    assert!(entry_is_parameterized(src));
    // 缺陷态：把参数化绑定改为回环硬编码（静默回退），经同一判据必失败。
    let defect = src.replace(
        "UdpTransport::bind(bind)",
        "UdpTransport::bind(\"127.0.0.1:0\")",
    );
    assert!(
        !entry_is_parameterized(&defect),
        "reason=silent_loopback_fallback_must_fail"
    );
    // 元断言：缺陷串确实含回环硬编码、判据非恒真。
    assert!(defect.contains("bind(\"127.0.0.1:0\")"));
    assert!(entry_is_parameterized(src));
}

// ---------------------------------------------------------------------------
// 五、回放 v3 双模式记录 → 保存/加载 → 逐帧重放 / 快照恢复（tasks 4.1）
// ---------------------------------------------------------------------------

/// 双真人夹具：与 `fixture()` 同源，仅开局玩法段为空（不开 AI）。
fn fixture_human_vs_human() -> Harness {
    let mut h = fixture();
    h.opening = LanOpening {
        commands: h.injection.spawn_commands.clone(),
        gameplay: Vec::new(),
        frame: 0,
    };
    h
}

/// 伪 relay 以 `ResyncReplay` 补发同一开局批（只含帧 0），验证
/// `plan_replay` 跳过已成功应用帧、帧 0 不重复执行（D4）。
fn send_resync_opening(
    relay: &mut LoopbackTransport,
    target: u8,
    sequence: u32,
    opening: &LanOpening,
) {
    let frames = vec![FrameCommands {
        frame: 0,
        commands: opening.commands.clone(),
        gameplay: opening.gameplay.clone(),
    }];
    let payload = payload_resync_replay(&frames).expect("protobuf encoding is deterministic");
    let packet = Packet::new(PacketKind::ResyncReplay, RELAY_ID, sequence, 0, payload);
    let bytes = packet.encode().expect("W3N1 header encoding succeeds");
    relay
        .send(&Endpoint::Loopback(target), &bytes)
        .expect("loopback send succeeds");
}

/// 开局重传 / 补发后只应用一次帧 0，再推进若干运行帧。
fn fixture_with_opening_retransmit(mut h: Harness, count: u64) -> Harness {
    let opening = h.opening.clone();
    // 首次封存帧 0 上行，各端推进恰好一帧。
    apply_both(&mut h, 1, 0, &opening.commands, &opening.gameplay);
    // 同 sequence 重传（`ReliableReceiver` 去重，is_new=false）。
    apply_both(&mut h, 1, 0, &opening.commands, &opening.gameplay);
    // 不同 sequence 的同帧补发（`FrameScheduler::offer` 忽略已取出 / 已过帧）。
    apply_both(&mut h, 2, 0, &opening.commands, &opening.gameplay);
    // `ResyncReplay` 补发路径（`plan_replay` 跳过已提交帧）。
    send_resync_opening(&mut h.relay, FIRST_ID, 3, &opening);
    send_resync_opening(&mut h.relay, SECOND_ID, 3, &opening);
    h.first.advance_ticks(TICKS_PER_LOGIC_FRAME);
    h.second.advance_ticks(TICKS_PER_LOGIC_FRAME);
    for frame in 1..count {
        let commands = vec![Command::new(
            Frame::new(frame),
            FIRST_ID,
            frame as u32 + 100,
            CommandKind::Noop,
        )];
        apply_both(&mut h, frame as u32 + 10, frame, &commands, &[]);
    }
    h
}

/// 按原局冻结输入独立创建重放目标，不从被校验录像读取身份。
fn replay_sim(injection: &Injection) -> RtsMatch {
    RtsMatch::create_with_definitions(
        MatchConfig {
            seed: SEED,
            logic_fps: 30,
            content_hash: injection.content_hash,
        },
        injection.world.clone(),
        FrozenDefinitions::empty(),
    )
}

fn replay_hashes_match(injection: &Injection, replay: &Replay, expected: &[u64]) -> bool {
    let mut target = replay_sim(injection);
    let mut actual = Vec::new();
    apply_lan_replay(&mut target, replay, |_, _, hash| actual.push(hash)).is_ok()
        && actual == expected
}

/// 同原局在驱动实际应用批后的观测逐帧比较，含命令原样和完整快照。
fn assert_application(target: &mut RtsMatch, replay: &Replay, h: &Harness, start: usize) {
    let mut index = start;
    apply_lan_replay(target, replay, |frame, state, hash| {
        assert_eq!(frame, &h.first.applied_frames()[index]);
        assert_eq!((frame.frame, hash), h.first.applied_trace()[index]);
        assert_eq!(state.capture_snapshot(), h.snapshots[index]);
        index += 1;
    })
    .expect("lan replay tests: reason=replay_frame_valid");
    assert_eq!(index, start + replay.frames.len());
}

/// 双模式共用验收：记录 → 保存/加载 → 逐帧重放 → 非零帧快照恢复，
/// 比较全部状态哈希与 `first_difference()`。
fn assert_v3_mode_replay(ai_target: Option<u8>, tag: &str) {
    let h = fixture_with_opening_retransmit(
        if ai_target.is_some() {
            fixture()
        } else {
            fixture_human_vs_human()
        },
        6,
    );
    assert_eq!(h.first.applied_trace(), h.second.applied_trace());
    assert_eq!(h.first.sim().first_difference(h.second.sim()), None);

    // (a) 驱动成功应用的帧流：帧 0 唯一、帧号严格递增、无重复。
    let applied: Vec<FrameCommands> = h.first.applied_frames().to_vec();
    assert_eq!(
        applied.iter().filter(|f| f.frame == 0).count(),
        1,
        "reason=unique_actual_frame_0"
    );
    assert_eq!(applied[0].frame, 0, "reason=frame_0_is_first");
    assert!(applied.windows(2).all(|p| p[0].frame < p[1].frame));

    // (b) 录像内容恰是驱动成功应用的权威外部批，seed 取权威配置，
    //     人机恰一条且只在帧 0 的 SetAi，双真人无 AI 决策录入。
    let replay = replay_from_driver(&h.first);
    assert_eq!(replay.frames, applied, "reason=no_second_command_source");
    assert_eq!(
        replay.seed,
        h.first.sim().config().seed,
        "reason=authoritative_seed"
    );
    assert_eq!(replay.seed, SEED);
    assert_eq!(replay.defs_hash, h.first.sim().definitions().content_hash());
    assert_eq!(
        replay.content_hash,
        h.first.sim().capture_snapshot().content_hash
    );
    let set_ai_count = replay
        .frames
        .iter()
        .flat_map(|f| f.gameplay.iter())
        .filter(|c| matches!(c.kind, GameplayCommandKind::SetAi { .. }))
        .count();
    assert_eq!(
        set_ai_count,
        if ai_target.is_some() { 1 } else { 0 },
        "reason=ai_decision_not_recorded_as_external_command"
    );
    if ai_target.is_some() {
        assert!(
            matches!(
                replay.frames[0].gameplay[0].kind,
                GameplayCommandKind::SetAi { enabled: true }
            ),
            "reason=set_ai_only_in_frame_0"
        );
    }

    // (c) 编码 / 保存 / 加载往返（临时目录文件用完删除，不落仓库）。
    let bytes = replay
        .encode()
        .expect("lan replay tests: reason=encode_valid");
    let decoded = Replay::decode(&bytes).expect("lan replay tests: reason=decode_valid");
    assert_eq!(decoded, replay);
    let path =
        std::env::temp_dir().join(format!("p25_replay_v3_{}_{}.bin", std::process::id(), tag));
    save_replay(&path, &replay).expect("lan replay tests: reason=save_valid");
    let loaded = load_replay(&path).expect("lan replay tests: reason=load_valid");
    let _ = std::fs::remove_file(&path);
    assert_eq!(loaded, replay, "reason=file_roundtrip_lossless");

    let mut full = replay_sim(&h.injection);
    assert_application(&mut full, &loaded, &h, 0);
    assert_eq!(full.first_difference(h.first.sim()), None);

    // 从原局非零帧快照恢复，仅续播原始录像的剩余帧。
    let split = loaded.frames.len() / 2;
    let snapshot = h.snapshots[split - 1].clone();
    assert!(snapshot.tick > 0, "reason=nonzero_frame_restore");
    let mut restored = RtsMatch::restore_snapshot(
        snapshot.clone(),
        h.injection.world.clone(),
        h.injection.content_hash,
    )
    .expect("lan replay tests: reason=restore_valid");
    assert_eq!(restored.capture_snapshot(), snapshot);
    let mut tail = loaded;
    tail.frames.drain(..split);
    assert_application(&mut restored, &tail, &h, split);
    assert_eq!(restored.first_difference(h.first.sim()), None);
}

#[test]
fn replay_v3_human_vs_ai_roundtrip_replay_and_snapshot_restore() {
    assert_v3_mode_replay(Some(AI_PLAYER), "human_vs_ai");
}

#[test]
fn replay_v3_human_vs_human_roundtrip_replay_and_snapshot_restore() {
    assert_v3_mode_replay(None, "human_vs_human");
}

/// 形态①改坏验红：把「AI 内部决策被当作外部命令再录一份」的缺陷态
/// 喂给同一重放判据必失败，正式态通过，元断言防恒真。
#[test]
fn defect_double_recorded_ai_decision_fails_replay_criterion() {
    let h = fixture_with_opening_retransmit(fixture(), 4);
    let replay = replay_from_driver(&h.first);
    let trace: Vec<u64> = h
        .first
        .applied_trace()
        .iter()
        .map(|(_, hash)| *hash)
        .collect();
    assert!(
        replay_hashes_match(&h.injection, &replay, &trace),
        "reason=formal_passes"
    );
    // 缺陷态：最后一帧额外注入一条命令，模拟把 `run_ai` 内部决策录成
    // 第二份外部批（`run_ai` 不入队、不注入重放，R12.7 / D5）。
    let mut defect = replay.frames.clone();
    let last = defect.last_mut().expect("non-empty frame stream");
    last.commands.push(Command::new(
        Frame::new(last.frame),
        FIRST_ID,
        999_999,
        CommandKind::Noop,
    ));
    assert_ne!(defect, replay.frames, "reason=defect_must_differ");
    let defect = Replay {
        frames: defect,
        ..replay
    };
    assert!(
        !replay_hashes_match(&h.injection, &defect, &trace),
        "reason=second_command_source_must_fail"
    );
}

/// 开局重复帧 0 的缺陷态：录像帧流出现两个帧 0 时 `encode` 按既有
/// `NonMonotonicFrames` 判据显式失败（帧 0 唯一、无重复）。
#[test]
fn defect_duplicate_frame_zero_fails_replay_v3_encode() {
    let h = fixture_with_opening_retransmit(fixture(), 3);
    let replay = replay_from_driver(&h.first);
    assert_eq!(
        replay.frames.iter().filter(|f| f.frame == 0).count(),
        1,
        "reason=formal_unique_frame_0"
    );
    let mut defect = replay.frames.clone();
    defect.insert(1, defect[0].clone());
    assert_eq!(defect.iter().filter(|f| f.frame == 0).count(), 2);
    let defect_replay = Replay::new(replay.defs_hash, replay.content_hash, replay.seed, defect);
    assert_eq!(
        defect_replay.encode(),
        Err(ReplayError::NonMonotonicFrames),
        "reason=duplicate_frame_0_must_fail"
    );
    assert!(replay.encode().is_ok(), "reason=formal_still_passes");
}

#[test]
fn legal_replays_from_a_different_identity_apply_zero_frames() {
    let h = fixture_with_frames(4);
    let replay = replay_from_driver(&h.first);
    let wrong_definitions = replay.defs_hash ^ 1;
    let wrong_content = replay.content_hash ^ 1;
    let wrong_seed = replay.seed ^ 1;
    for (defect, error) in [
        (
            Replay {
                defs_hash: wrong_definitions,
                ..replay.clone()
            },
            ReplayError::DefinitionsMismatch {
                expected: replay.defs_hash,
                actual: wrong_definitions,
            },
        ),
        (
            Replay {
                content_hash: wrong_content,
                ..replay.clone()
            },
            ReplayError::ContentMismatch {
                expected: replay.content_hash,
                actual: wrong_content,
            },
        ),
        (
            Replay {
                seed: wrong_seed,
                ..replay.clone()
            },
            ReplayError::SeedMismatch {
                expected: SEED,
                actual: wrong_seed,
            },
        ),
    ] {
        assert_rejected_before_first_frame(&h.injection, &defect, error);
    }
    let mut target = replay_sim(&h.injection);
    assert_application(&mut target, &replay, &h, 0);
    assert_eq!(target.first_difference(h.first.sim()), None);
}

#[test]
fn gapped_replay_is_rejected_before_even_valid_frame_zero() {
    let h = fixture_with_frames(4);
    let mut replay = replay_from_driver(&h.first);
    replay.frames.remove(1);
    assert_rejected_before_first_frame(
        &h.injection,
        &replay,
        ReplayError::FrameMismatch {
            expected: 1,
            actual: 2,
        },
    );
}

fn assert_rejected_before_first_frame(injection: &Injection, replay: &Replay, error: ReplayError) {
    let bytes = replay.encode().expect("valid replay file format");
    let decoded = Replay::decode(&bytes).expect("valid file decodes before applying");
    assert_eq!(&decoded, replay);
    let mut target = replay_sim(injection);
    let before = target.capture_snapshot();
    let hash = target.compute_state_hash();
    assert_eq!(
        apply_lan_replay(&mut target, &decoded, |_, _, _| panic!(
            "unexpected frame application"
        )),
        Err(error),
    );
    assert_eq!(target.read_view().tick, 0);
    assert_eq!(target.compute_state_hash(), hash);
    assert_eq!(target.capture_snapshot(), before);
}
