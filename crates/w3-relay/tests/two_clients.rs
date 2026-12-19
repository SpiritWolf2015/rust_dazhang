//! 任务 3.1 / 8.2：双客户端同图对战跑通并逐帧哈希一致（含玩法命令）。
//!
//! 两个 `RtsMatch` 经自建 relay 的权威帧命令流推进，只传输入命令、
//! 不传状态；逐帧比对 `compute_state_hash()`、`read_view()`、
//! `first_difference()` 与双方 checksum 交换结果。权威帧批轮转携带 37 类
//! 玩法命令样本（含 PROTOCOL_VERSION 4 新增的 `ReviveHero` /
//! `CancelRevive`、PROTOCOL_VERSION 5 新增的 `UpgradeTownHall`、
//! PROTOCOL_VERSION 6 新增的系统级 `SeedCreepCamp`、PROTOCOL_VERSION 7
//! 新增的 9 个 P8.5d 物品 / 商店 / 回城变体、PROTOCOL_VERSION 8 新增的
//! 13 个 P9 族特色机制变体，以及 PROTOCOL_VERSION 10 新增的 P18 酒馆买活
//! `BuybackHero` 变体），验证联机与本地行为一致、
//! 联机唯一推进点仍是 `w3_net::apply_frame`。
//! 注意：此处两个客户端实例跑在内存回环总线上；真实 UDP 双进程实机
//! 验收另见 `vera20k-mapping.md`，对应 tasks.md 的人工验收项。

use w3_core::{
    Command, CommandKind, EffectDef, EffectKind, EntityId, Frame, GameplayCommand,
    GameplayCommandKind, MatchConfig, NEUTRAL_OWNER, RegenCondition, RtsMatch, SimFixed,
    StaticWorld, TownHallTier,
};
use w3_net::packet::{Packet, PacketKind, encode_commands, parse_reject};
use w3_net::transport::{Endpoint, LoopbackBus, LoopbackTransport, SharedBus, Transport};
use w3_net::{ClientSession, apply_frame};
use w3_relay::Relay;

const FRAMES: u64 = 37;

fn new_match() -> RtsMatch {
    RtsMatch::create_with_world(
        MatchConfig {
            seed: 42,
            logic_fps: 30,
            content_hash: 0,
        },
        StaticWorld::open_world(16, 16, SimFixed::from_int(8).unwrap()),
    )
}

/// 每个玩家每帧提交一条输入命令；帧 0 出生，之后周期性移动。
fn commands_for(frame: u64, player: u8) -> Vec<Command> {
    if frame == 0 {
        return vec![Command::new(
            Frame::new(0),
            player,
            1,
            CommandKind::Spawn {
                x: SimFixed::from_raw(65536 * (i64::from(player) + 1)),
                y: SimFixed::from_raw(65536),
                hp: 100,
                speed: SimFixed::from_raw(196608),
                attack_damage: 10,
                attack_range: SimFixed::from_raw(655360),
                unit_def: 0,
                facing: 0,
            },
        )];
    }
    if frame % 4 == 0 {
        return vec![Command::new(
            Frame::new(frame),
            player,
            frame as u32,
            CommandKind::Move {
                entity: EntityId::new(u64::from(player)).unwrap(),
                x: SimFixed::from_raw(262144),
                y: SimFixed::from_raw(262144),
                group: 0,
                append: false,
            },
        )];
    }
    vec![Command::new(
        Frame::new(frame),
        player,
        frame as u32,
        CommandKind::Noop,
    )]
}

/// 每个玩家每帧提交一条玩法命令；按帧号轮换覆盖 37 类
/// `GameplayCommandKind` 样本（含 PROTOCOL_VERSION 4 新增的 `ReviveHero` /
/// `CancelRevive`、PROTOCOL_VERSION 5 新增的 `UpgradeTownHall`、
/// PROTOCOL_VERSION 6 新增的系统级 `SeedCreepCamp`、PROTOCOL_VERSION 7
/// 新增的 9 个 P8.5d 物品 / 商店 / 回城变体、PROTOCOL_VERSION 8 新增的
/// 13 个 P9 族特色机制变体，以及 PROTOCOL_VERSION 10 新增的 P18 酒馆
/// 买活 `BuybackHero` 变体），且 `execute_frame` 落在原定帧，
/// 验证玩法命令仍在原定 `ExecuteFrame` 执行一次、不改变帧序、
/// 两端逐帧哈希一致。
fn gameplay_for(frame: u64, player: u8) -> Vec<GameplayCommand> {
    let entity = EntityId::new(u64::from(player)).unwrap();
    let altar = EntityId::new(u64::from(player) + 100).unwrap();
    let slot = frame % 37;
    let kind = match slot {
        0 => GameplayCommandKind::Cast {
            caster: entity,
            ability: 10,
            target: entity,
        },
        1 => GameplayCommandKind::Train {
            producer: entity,
            unit_def: 11,
            is_building: false,
        },
        2 => GameplayCommandKind::CancelTrain {
            producer: entity,
            index: 0,
        },
        3 => GameplayCommandKind::Research { upgrade: 12 },
        4 => GameplayCommandKind::BuyItem {
            unit: entity,
            item: 13,
        },
        5 => GameplayCommandKind::Gather {
            unit: entity,
            mine: EntityId::NONE,
        },
        6 => GameplayCommandKind::RegisterBehavior {
            id: 14,
            effect: EffectDef {
                kind: EffectKind::Heal,
                amount: 5,
                duration_frames: 3,
            },
        },
        7 => GameplayCommandKind::SpawnWave { id: 15, period: 4 },
        8 => GameplayCommandKind::SetAi { enabled: false },
        9 => GameplayCommandKind::Leave { player },
        10 => GameplayCommandKind::ReviveHero {
            hero: entity,
            altar,
            altar_def: 16,
        },
        11 => GameplayCommandKind::CancelRevive { hero: entity },
        // 12：PROTOCOL_VERSION 5 新增的独立主城升级命令（cancel 为变体内
        // 字段，false 发起 / true 取消，二者共用同一变体、同一 tag 35）。
        12 => GameplayCommandKind::UpgradeTownHall {
            town_hall: entity,
            town_hall_def: 17,
            target_tier: TownHallTier::T2,
            cancel: false,
        },
        // 13：PROTOCOL_VERSION 6 新增的系统级营地装配命令（单一变体、
        // tag 36）。camp / script 为冻结定义层的营地实例 id / 脚本 id，
        // player_id 必须是 NEUTRAL_OWNER(0)，由 w3-core 同源校验。
        13 => GameplayCommandKind::SeedCreepCamp {
            camp: 90 + u32::from(player),
            script: 41,
        },
        // 14–22：PROTOCOL_VERSION 7 新增的 9 个 P8.5d 物品 / 商店 / 回城
        // 变体（tag 37–45）。实体字段均为合法非零值，保证 `apply_frame`
        // 提交时的同源校验通过；命令语义（拾取 / 购买 / 使用 / 回城）由
        // w3-core 权威帧阶段确定性结算，两端脚本一致即逐帧哈希一致。
        14 => GameplayCommandKind::PickupGroundItem {
            hero: entity,
            ground_item: altar,
        },
        15 => GameplayCommandKind::BuyFromShop {
            hero: entity,
            shop: 700 + u32::from(player),
            shelf: 41,
        },
        16 => GameplayCommandKind::UseItem {
            hero: entity,
            instance: altar,
            target: entity,
        },
        17 => GameplayCommandKind::DropItem {
            hero: entity,
            instance: altar,
        },
        18 => GameplayCommandKind::TransferItem {
            from_hero: entity,
            to_hero: altar,
            instance: entity,
        },
        19 => GameplayCommandKind::SellItem {
            hero: entity,
            instance: altar,
            shop: 700 + u32::from(player),
        },
        20 => GameplayCommandKind::UseTownPortal {
            hero: entity,
            instance: altar,
        },
        21 => GameplayCommandKind::CancelTownPortal { hero: entity },
        // 22：系统级市场刷新（tag 45）。shop / batch 非零，player_id 必须是
        // NEUTRAL_OWNER(0)，由 w3-core 同源校验。
        22 => GameplayCommandKind::RefreshMarket {
            shop: 700 + u32::from(player),
            batch: 90 + u32::from(player),
        },
        // 23–35：PROTOCOL_VERSION 8 新增的 13 个 P9 族特色机制变体
        // （tag 46–58）。实体字段均为合法非零值，整数 / 布尔参数按帧号
        // 确定性派生；两端脚本一致即逐帧哈希一致。线格式只传输入命令，
        // 语义结算由 w3-core 权威帧阶段确定性完成。
        23 => GameplayCommandKind::SeedBlight {
            source: entity,
            cell_x: -(frame as i32) - 1,
            cell_y: frame as i32,
        },
        24 => GameplayCommandKind::RaiseCorpse {
            corpse: altar,
            decay_frames: (frame as u32) + 30,
        },
        25 => GameplayCommandKind::ConsumeCorpse {
            consumer: entity,
            corpse: altar,
        },
        26 => GameplayCommandKind::HauntGoldMine { mine: entity },
        27 => GameplayCommandKind::EntangleGoldMine { mine: altar },
        28 => GameplayCommandKind::SetAncientRoot {
            ancient: entity,
            rooted: frame % 2 == 0,
        },
        29 => GameplayCommandKind::BindMoonWell {
            well: entity,
            restore: i64::from(frame as u32) + 25,
        },
        30 => GameplayCommandKind::SetStealth {
            unit: entity,
            cloaked: true,
        },
        31 => GameplayCommandKind::RegisterDetector { unit: altar },
        32 => GameplayCommandKind::SetNightCloak {
            unit: entity,
            enabled: frame % 2 == 0,
        },
        33 => GameplayCommandKind::MarkSightBlocker {
            blocker: altar,
            blocking: true,
        },
        34 => GameplayCommandKind::SetCreepSleep {
            creep: altar,
            sleeps_at_night: frame % 2 == 0,
        },
        35 => GameplayCommandKind::SetRegenCondition {
            unit: entity,
            condition: RegenCondition::Night,
        },
        // 36：PROTOCOL_VERSION 10 新增的 P18 酒馆买活命令（tag 64）。
        // hero / tavern 均为合法非零 EntityId，保证 `apply_frame` 提交时
        // 同源校验通过；语义结算由 w3-core 权威帧阶段确定性完成。
        36 => GameplayCommandKind::BuybackHero {
            hero: entity,
            tavern: altar,
        },
        _ => unreachable!("slot out of range: slot={slot}"),
    };
    // 两个系统级命令（slot 13 `SeedCreepCamp` / slot 22 `RefreshMarket`）
    // 由中立归属提交；其余 35 类沿用玩家 id，保证两端一致。
    let command_player = if slot == 13 || slot == 22 {
        NEUTRAL_OWNER
    } else {
        player
    };
    vec![GameplayCommand::new(
        Frame::new(frame),
        command_player,
        (frame as u32) + 1000,
        kind,
    )]
}

struct Harness {
    bus: SharedBus,
    relay: Relay<LoopbackTransport>,
    client1: ClientSession<LoopbackTransport>,
    client2: ClientSession<LoopbackTransport>,
    sim1: RtsMatch,
    sim2: RtsMatch,
}

fn setup() -> Harness {
    assert_eq!(
        w3_net::PROTOCOL_VERSION,
        22,
        "reason=protocol_version_expected_22"
    );
    assert_eq!(
        w3_core::SNAPSHOT_VERSION,
        22,
        "reason=snapshot_version_expected_20"
    );
    let bus = LoopbackBus::shared();
    let relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
    let client1 = ClientSession::new(LoopbackTransport::new(1, &bus), Endpoint::Loopback(0), 1, 0);
    let client2 = ClientSession::new(LoopbackTransport::new(2, &bus), Endpoint::Loopback(0), 2, 0);
    let mut harness = Harness {
        bus,
        relay,
        client1,
        client2,
        sim1: new_match(),
        sim2: new_match(),
    };

    // lobby 加入：relay 分配稳定 player_id 并回 Welcome。
    let hello = Packet::new(PacketKind::Hello, 0, 0, 0, vec![])
        .encode()
        .unwrap();
    harness
        .client1
        .transport_mut()
        .send(&Endpoint::Loopback(0), &hello)
        .unwrap();
    harness
        .client2
        .transport_mut()
        .send(&Endpoint::Loopback(0), &hello)
        .unwrap();
    harness.relay.poll().unwrap();
    harness.client1.poll().unwrap();
    harness.client2.poll().unwrap();
    assert_eq!(harness.client1.player_id(), 1);
    assert_eq!(harness.client2.player_id(), 2);
    assert!(harness.relay.lobby().is_started());
    harness
}

/// 跑一个完整逻辑帧，返回两端状态哈希；同时上行普通与玩法命令，
/// 并在 `apply_frame` 中一次推进两类命令。
fn run_frame(harness: &mut Harness, frame: u64) -> (u64, u64) {
    let g1 = gameplay_for(frame, 1);
    let g2 = gameplay_for(frame, 2);
    harness
        .client1
        .submit_input(frame, &commands_for(frame, 1), &g1)
        .unwrap();
    harness
        .client2
        .submit_input(frame, &commands_for(frame, 2), &g2)
        .unwrap();

    // relay 收 Input 并回 ACK；认证时钟关闭帧并广播权威命令集。
    harness.relay.poll().unwrap();
    harness.relay.tick().unwrap();

    harness.client1.poll().unwrap();
    harness.client2.poll().unwrap();

    let frame1 = harness.client1.pop_ready().unwrap();
    let frame2 = harness.client2.pop_ready().unwrap();
    assert_eq!(frame1, frame2, "both clients must receive the same frame");
    assert_eq!(frame1.frame, frame);
    // 权威帧批确实同时携带两类命令。
    assert!(!frame1.commands.is_empty());
    assert_eq!(frame1.gameplay.len(), 2);

    let hash1 = apply_frame(&mut harness.sim1, &frame1.commands, &frame1.gameplay).unwrap();
    let hash2 = apply_frame(&mut harness.sim2, &frame2.commands, &frame2.gameplay).unwrap();
    // v18 普通入口：`apply_frame` 成功后才确认应用提交游标。
    harness.client1.confirm_applied(frame1.frame).unwrap();
    harness.client2.confirm_applied(frame2.frame).unwrap();

    // 逐帧 checksum 交换（relay 转发给对端）。
    harness
        .client1
        .report_checksum(frame1.frame, hash1)
        .unwrap();
    harness
        .client2
        .report_checksum(frame2.frame, hash2)
        .unwrap();
    harness.relay.poll().unwrap();
    harness.client1.poll().unwrap();
    harness.client2.poll().unwrap();

    harness.client1.tick().unwrap();
    harness.client2.tick().unwrap();
    (hash1, hash2)
}

#[test]
fn two_clients_stay_bit_identical_every_frame_with_gameplay_commands() {
    let mut harness = setup();
    let mut previous: Option<u64> = None;
    for frame in 0..FRAMES {
        let (hash1, hash2) = run_frame(&mut harness, frame);
        assert_eq!(hash1, hash2, "state hash diverged at frame {frame}");
        assert_eq!(
            harness.sim1.read_view(),
            harness.sim2.read_view(),
            "read_view diverged at frame {frame}"
        );
        assert_eq!(
            harness.sim1.first_difference(&harness.sim2),
            None,
            "first_difference must be None at frame {frame}"
        );
        assert!(
            !harness.client1.checksums().has_desync(),
            "client 1 reported desync at frame {frame}"
        );
        assert!(
            !harness.client2.checksums().has_desync(),
            "client 2 reported desync at frame {frame}"
        );
        if let Some(prev) = previous {
            assert_ne!(hash1, prev, "simulation must advance every frame");
        }
        previous = Some(hash1);
    }
    assert_eq!(harness.relay.log().len() as u64, FRAMES);
    assert_eq!(
        harness.sim1.read_view().tick,
        FRAMES,
        "step count unchanged"
    );
    assert_eq!(harness.sim1.drain_events(), harness.sim2.drain_events());
    assert_eq!(harness.bus.borrow().faults.dropped, 0);
}

#[test]
fn relay_rejects_version_five_carrying_seed_creep_camp() {
    // 对应 P8.5b `relay_rejects_version_four_carrying_new_variant` 范式：
    // 伪装成旧 v5 的 Input 包，载荷携带 PROTOCOL_VERSION 6 新增的
    // SeedCreepCamp 玩法命令（tag 36）；v6 relay 必须在解码 payload
    // 之前回 Reject("protocol version mismatch")，玩法命令字段绝不
    // 被静默当作 unknown field 丢弃后进入权威命令流。
    let bus = LoopbackBus::shared();
    let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
    let mut client = LoopbackTransport::new(1, &bus);

    let gameplay = GameplayCommand::new(
        Frame::new(0),
        NEUTRAL_OWNER,
        1,
        GameplayCommandKind::SeedCreepCamp {
            camp: 91,
            script: 41,
        },
    );
    let payload = encode_commands(&[], &[gameplay]).unwrap();
    let mut stale = Packet::new(PacketKind::Input, 1, 7, 0, payload)
        .encode()
        .unwrap();
    stale[4] = 5;

    client.send(&Endpoint::Loopback(0), &stale).unwrap();
    relay.poll().unwrap();
    let (_, bytes) = client.recv().unwrap().unwrap();
    let reject = Packet::decode(&bytes).unwrap();
    assert_eq!(reject.kind, PacketKind::Reject);
    assert_eq!(
        parse_reject(&reject.payload).unwrap(),
        "protocol version mismatch"
    );
    assert!(
        relay.log().is_empty(),
        "stale payload must not enter command stream"
    );
}

#[test]
fn relay_rejects_version_six_carrying_p8_5d_variant() {
    // 伪装成旧 v6 的 Input 包，载荷携带 PROTOCOL_VERSION 7 新增的
    // PickupGroundItem（tag 37）与 RefreshMarket（tag 45，系统级）；v7 relay
    // 必须在解码 payload 之前回 Reject("protocol version mismatch")，
    // tag 37–45 玩法命令字段绝不被静默当作 unknown field 丢弃后进入
    // 权威命令流（ADR 0005 §3 / R12.2）。
    let bus = LoopbackBus::shared();
    let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
    let mut client = LoopbackTransport::new(1, &bus);

    let hero = EntityId::new(20).unwrap();
    let gameplay = vec![
        GameplayCommand::new(
            Frame::new(0),
            1,
            1,
            GameplayCommandKind::PickupGroundItem {
                hero,
                ground_item: EntityId::new(21).unwrap(),
            },
        ),
        GameplayCommand::new(
            Frame::new(0),
            NEUTRAL_OWNER,
            2,
            GameplayCommandKind::RefreshMarket {
                shop: 701,
                batch: 91,
            },
        ),
    ];
    let payload = encode_commands(&[], &gameplay).unwrap();
    let mut stale = Packet::new(PacketKind::Input, 1, 7, 0, payload)
        .encode()
        .unwrap();
    stale[4] = 6;

    client.send(&Endpoint::Loopback(0), &stale).unwrap();
    relay.poll().unwrap();
    let (_, bytes) = client.recv().unwrap().unwrap();
    let reject = Packet::decode(&bytes).unwrap();
    assert_eq!(reject.kind, PacketKind::Reject);
    assert_eq!(
        parse_reject(&reject.payload).unwrap(),
        "protocol version mismatch"
    );
    assert!(
        relay.log().is_empty(),
        "stale payload must not enter command stream"
    );
}

#[test]
fn relay_rejects_version_seven_carrying_p9_variant() {
    // 伪装成旧 v7 的 Input 包，载荷携带 PROTOCOL_VERSION 8 新增的
    // SeedBlight（tag 46）与 SetRegenCondition（tag 58）；v8 relay 必须
    // 在解码 payload 之前回 Reject("protocol version mismatch")，
    // tag 46–58 玩法命令字段绝不被静默当作 unknown field 丢弃后进入
    // 权威命令流（ADR 0005 §3 / R12.2）。
    let bus = LoopbackBus::shared();
    let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
    let mut client = LoopbackTransport::new(1, &bus);

    let gameplay = vec![
        GameplayCommand::new(
            Frame::new(0),
            1,
            1,
            GameplayCommandKind::SeedBlight {
                source: EntityId::new(20).unwrap(),
                cell_x: -3,
                cell_y: 7,
            },
        ),
        GameplayCommand::new(
            Frame::new(0),
            1,
            2,
            GameplayCommandKind::SetRegenCondition {
                unit: EntityId::new(21).unwrap(),
                condition: RegenCondition::Blight,
            },
        ),
    ];
    let payload = encode_commands(&[], &gameplay).unwrap();
    let mut stale = Packet::new(PacketKind::Input, 1, 7, 0, payload)
        .encode()
        .unwrap();
    stale[4] = 7;

    client.send(&Endpoint::Loopback(0), &stale).unwrap();
    relay.poll().unwrap();
    let (_, bytes) = client.recv().unwrap().unwrap();
    let reject = Packet::decode(&bytes).unwrap();
    assert_eq!(reject.kind, PacketKind::Reject);
    assert_eq!(
        parse_reject(&reject.payload).unwrap(),
        "protocol version mismatch"
    );
    assert!(
        relay.log().is_empty(),
        "stale payload must not enter command stream"
    );
}

#[test]
fn relay_rejects_version_eight_carrying_p11_variant() {
    // 伪装成旧 v8 的 Input 包，载荷携带 PROTOCOL_VERSION 9 新增的
    // CastPoint（tag 59）与 LevelUpHero（tag 63）；v9 relay 必须在
    // 解码 payload 之前回 Reject("protocol version mismatch")，
    // tag 59–63 玩法命令字段绝不被静默当作 unknown field 丢弃后
    // 进入权威命令流（ADR 0005 §3 / R12.2）。
    let bus = LoopbackBus::shared();
    let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
    let mut client = LoopbackTransport::new(1, &bus);

    let gameplay = vec![
        GameplayCommand::new(
            Frame::new(0),
            1,
            1,
            GameplayCommandKind::CastPoint {
                caster: EntityId::new(20).unwrap(),
                ability: 10,
                x: -65536,
                y: 131072,
            },
        ),
        GameplayCommand::new(
            Frame::new(0),
            1,
            2,
            GameplayCommandKind::LevelUpHero {
                hero: EntityId::new(21).unwrap(),
            },
        ),
    ];
    let payload = encode_commands(&[], &gameplay).unwrap();
    let mut stale = Packet::new(PacketKind::Input, 1, 7, 0, payload)
        .encode()
        .unwrap();
    stale[4] = 8;

    client.send(&Endpoint::Loopback(0), &stale).unwrap();
    relay.poll().unwrap();
    let (_, bytes) = client.recv().unwrap().unwrap();
    let reject = Packet::decode(&bytes).unwrap();
    assert_eq!(reject.kind, PacketKind::Reject);
    assert_eq!(
        parse_reject(&reject.payload).unwrap(),
        "protocol version mismatch"
    );
    assert!(
        relay.log().is_empty(),
        "stale payload must not enter command stream"
    );
}

#[test]
fn relay_rejects_version_nine_carrying_p18_variant() {
    // 伪装成旧 v9 的 Input 包，载荷携带 PROTOCOL_VERSION 10 新增的
    // BuybackHero（tag 64）；当前版本 relay 必须在解码 payload 之前回
    // Reject("protocol version mismatch")，tag 64 玩法命令字段绝不
    // 被静默当作 unknown field 丢弃后进入权威命令流（ADR 0005 §3 / R12.2）。
    let bus = LoopbackBus::shared();
    let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
    let mut client = LoopbackTransport::new(1, &bus);

    let gameplay = GameplayCommand::new(
        Frame::new(0),
        1,
        1,
        GameplayCommandKind::BuybackHero {
            hero: EntityId::new(20).unwrap(),
            tavern: EntityId::new(21).unwrap(),
        },
    );
    let payload = encode_commands(&[], &[gameplay]).unwrap();
    let mut stale = Packet::new(PacketKind::Input, 1, 7, 0, payload)
        .encode()
        .unwrap();
    stale[4] = 9;

    client.send(&Endpoint::Loopback(0), &stale).unwrap();
    relay.poll().unwrap();
    let (_, bytes) = client.recv().unwrap().unwrap();
    let reject = Packet::decode(&bytes).unwrap();
    assert_eq!(reject.kind, PacketKind::Reject);
    assert_eq!(
        parse_reject(&reject.payload).unwrap(),
        "protocol version mismatch"
    );
    assert!(
        relay.log().is_empty(),
        "stale payload must not enter command stream"
    );
}

#[test]
fn relay_rejects_version_ten_before_decoding_payload() {
    // 伪装成旧 v10 的 Input 包，载荷携带当前版本技能命令字段；本次仅因
    // SIM_VERSION 10→11 同步把 PROTOCOL_VERSION bump 到 11，玩法 oneof
    // 无新增 tag，但两端权威运行态、逐帧哈希不同，若放行则 desync
    // 不可见。v11 relay 必须在解码 payload 之前回
    // Reject("protocol version mismatch")，玩法命令字段绝不进入权威
    // 命令流（ADR 0005 §3 / R12.2）。
    let bus = LoopbackBus::shared();
    let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
    let mut client = LoopbackTransport::new(1, &bus);

    let gameplay = GameplayCommand::new(
        Frame::new(0),
        1,
        1,
        GameplayCommandKind::LearnAbility {
            hero: EntityId::new(20).unwrap(),
            ability: 62,
        },
    );
    let payload = encode_commands(&[], &[gameplay]).unwrap();
    let mut stale = Packet::new(PacketKind::Input, 1, 7, 0, payload)
        .encode()
        .unwrap();
    stale[4] = 10;

    client.send(&Endpoint::Loopback(0), &stale).unwrap();
    relay.poll().unwrap();
    let (_, bytes) = client.recv().unwrap().unwrap();
    let reject = Packet::decode(&bytes).unwrap();
    assert_eq!(reject.kind, PacketKind::Reject);
    assert_eq!(
        parse_reject(&reject.payload).unwrap(),
        "protocol version mismatch"
    );
    assert!(
        relay.log().is_empty(),
        "stale payload must not enter command stream"
    );
}

/// P19：伪装成旧 v11 的 Input 包，载荷携带 PROTOCOL_VERSION 12 新增的
/// 三命令字段（tag 17/18/19）；v11 端会把它们当 unknown field 静默丢弃，
/// 两端命令流不等 -> desync 不可见。v12 relay MUST 在解码 payload 之前
/// 回 Reject("protocol version mismatch")，新命令字段绝不进入权威命令流
/// （ADR 0005 §3 / R12.2）。
#[test]
fn relay_rejects_version_eleven_carrying_p19_variant() {
    let bus = LoopbackBus::shared();
    let mut relay = Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
    let mut client = LoopbackTransport::new(1, &bus);

    let command = Command::new(
        Frame::new(0),
        1,
        1,
        CommandKind::AttackMove {
            entity: EntityId::new(20).unwrap(),
            x: SimFixed::from_raw(65536),
            y: SimFixed::from_raw(131072),
            group: 0,
            append: false,
        },
    );
    let payload = encode_commands(&[command], &[]).unwrap();
    let mut stale = Packet::new(PacketKind::Input, 1, 7, 0, payload)
        .encode()
        .unwrap();
    stale[4] = 11; // 伪装成旧 v11

    client.send(&Endpoint::Loopback(0), &stale).unwrap();
    relay.poll().unwrap();
    let (_, bytes) = client.recv().unwrap().unwrap();
    let reject = Packet::decode(&bytes).unwrap();
    assert_eq!(reject.kind, PacketKind::Reject);
    assert_eq!(
        parse_reject(&reject.payload).unwrap(),
        "protocol version mismatch"
    );
    assert!(
        relay.log().is_empty(),
        "stale P19 variant payload must not enter command stream"
    );
}

#[test]
fn only_input_commands_cross_the_wire() {
    let mut harness = setup();
    // 帧 0 的权威命令集只包含输入命令，且不含任何模拟状态字段。
    let g1 = gameplay_for(0, 1);
    let g2 = gameplay_for(0, 2);
    harness
        .client1
        .submit_input(0, &commands_for(0, 1), &g1)
        .unwrap();
    harness
        .client2
        .submit_input(0, &commands_for(0, 2), &g2)
        .unwrap();
    harness.relay.poll().unwrap();
    harness.relay.tick().unwrap();
    let recorded = harness.relay.log().from_frame(0);
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].commands.len(), 2);
    for command in &recorded[0].commands {
        assert!(matches!(command.kind, CommandKind::Spawn { .. }));
    }
    // 玩法命令也是纯输入命令（定宽 ID / 整数参数），不含权威状态。
    assert_eq!(recorded[0].gameplay.len(), 2);
    for command in &recorded[0].gameplay {
        assert!(matches!(command.kind, GameplayCommandKind::Cast { .. }));
        assert_eq!(command.execute_frame.value(), 0);
    }
}
