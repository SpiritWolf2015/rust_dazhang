//! P25 / v18 引入、P26 / v19 收缩的生产收发接缝回归：`ClientSession::with_melee` → MeleeRelay →
//! `apply_frame` → `confirm_applied`，双端逐帧哈希与恢复游标一致。
//!
//! 只用合成夹具，不读取本机导出数据；不把本地结果写作双平台编码通过。

use std::collections::BTreeMap;

use w3_core::{
    Command, CommandKind, Frame, GameplayCommand, GameplayCommandKind, MatchConfig, RtsMatch,
    SimFixed, StaticWorld,
};
use w3_net::melee::{MELEE_MODE, MeleeConfig, MeleeOpening, ReadyClaim, canonical_opening_batch};
use w3_net::packet::{
    FrameCommands, Packet, PacketKind, encode_commands, parse_reject, payload_welcome,
};
use w3_net::transport::{Endpoint, LoopbackBus, LoopbackTransport, SharedBus, Transport};
use w3_net::{ClientSession, NetError, PROTOCOL_VERSION, apply_frame};
use w3_relay::{MeleePhase, MeleeRelay};

fn spawn(frame: u64, player: u8, sequence: u32) -> Command {
    Command::new(
        Frame::new(frame),
        player,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_raw(65536 * i64::from(sequence)),
            y: SimFixed::from_raw(65536),
            hp: 100,
            speed: SimFixed::from_raw(196608),
            attack_damage: 10,
            attack_range: SimFixed::from_raw(655360),
            unit_def: 0,
            facing: 0,
        },
    )
}

fn noop(frame: u64, player: u8, sequence: u32) -> Command {
    Command::new(Frame::new(frame), player, sequence, CommandKind::Noop)
}

fn set_ai(frame: u64, player: u8, sequence: u32) -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(frame),
        player,
        sequence,
        GameplayCommandKind::SetAi { enabled: true },
    )
}

fn new_match() -> RtsMatch {
    RtsMatch::create_with_world(
        MatchConfig::default(),
        StaticWorld::open_world(16, 16, SimFixed::from_int(8).unwrap()),
    )
}

struct Harness {
    bus: SharedBus,
    relay: MeleeRelay<LoopbackTransport>,
    sessions: BTreeMap<u8, ClientSession<LoopbackTransport>>,
    sims: BTreeMap<u8, RtsMatch>,
    config: MeleeConfig,
    opening: MeleeOpening,
    commands: Vec<Command>,
    gameplay: Vec<GameplayCommand>,
    hashes: Vec<u64>,
}

impl Harness {
    fn new(human_count: u8) -> Self {
        Self::with_deadline(human_count, 90)
    }

    fn with_deadline(human_count: u8, deadline: u64) -> Self {
        let bus = LoopbackBus::shared();
        let relay =
            MeleeRelay::with_deadline(LoopbackTransport::new(0, &bus), human_count, 2, deadline)
                .unwrap();
        let config = MeleeConfig::new(human_count).unwrap();
        let gameplay = if config.ai_target().is_some() {
            vec![set_ai(0, 2, 1)]
        } else {
            vec![]
        };
        let commands = vec![spawn(0, 1, 1), spawn(0, 2, 2)];
        let batch = canonical_opening_batch(&commands, &gameplay).unwrap();
        let opening = MeleeOpening::new(0xaa, 0xbb, 7, config.clone(), batch).unwrap();
        let mut sessions = BTreeMap::new();
        let mut sims = BTreeMap::new();
        for (index, id) in [10u8, 11u8].iter().enumerate() {
            let seat = index as u8 + 1;
            if seat <= config.human_count {
                sessions.insert(
                    seat,
                    ClientSession::with_melee(
                        LoopbackTransport::new(*id, &bus),
                        Endpoint::Loopback(0),
                        99,
                        0,
                        2,
                    ),
                );
                sims.insert(seat, new_match());
            }
        }
        Self {
            bus,
            relay,
            sessions,
            sims,
            config,
            opening,
            commands,
            gameplay,
            hashes: Vec::new(),
        }
    }

    /// 生产入口：Melee Hello → 合法 Welcome 绑定本席。
    fn register(&mut self) {
        // 以会话键升序登记，端点首次到达顺序即授席顺序；CLI 标签一律 99。
        let keys: Vec<u8> = self.sessions.keys().copied().collect();
        for key in keys {
            self.sessions
                .get_mut(&key)
                .unwrap()
                .send_melee_hello()
                .unwrap();
            self.relay.poll().unwrap();
        }
        for session in self.sessions.values_mut() {
            session.poll().unwrap();
        }
        for (key, session) in &self.sessions {
            assert_eq!(session.player_id(), *key, "bound seat");
            assert_eq!(session.melee().unwrap().label, 99, "CLI label is a tag");
            assert_eq!(session.melee_config(), Some(&self.config));
        }
        assert_eq!(self.relay.lobby().players().len(), self.sessions.len());
        assert_eq!(PROTOCOL_VERSION, 21);
    }

    /// 各真人确认同一冻结开局，席 1 经 submit_input 上行完整帧 0。
    fn confirm_and_uplink(&mut self) {
        let opening = self.opening.clone();
        for session in self.sessions.values_mut() {
            let claim = ReadyClaim::new(session.player_id(), opening.clone()).unwrap();
            session.send_ready(&claim).unwrap();
            self.relay.poll().unwrap();
        }
        let seat_one = self
            .sessions
            .iter()
            .find(|(_, session)| session.player_id() == 1)
            .map(|(key, _)| *key)
            .unwrap();
        self.sessions
            .get_mut(&seat_one)
            .unwrap()
            .submit_input(0, &self.commands, &self.gameplay)
            .unwrap();
        self.relay.poll().unwrap();
    }

    /// 双端取出 / 应用 / 确认同一冻结帧，逐帧哈希一致。
    fn apply_one_frame(&mut self, expected_frame: u64) {
        for session in self.sessions.values_mut() {
            session.poll().unwrap();
        }
        let mut hashes = Vec::new();
        let frames: Vec<FrameCommands> = self
            .sessions
            .values_mut()
            .map(|session| session.pop_ready().expect("ready frame missing"))
            .collect();
        for frame in &frames {
            assert_eq!(frame.frame, expected_frame);
        }
        assert_eq!(
            frames[0],
            frames[frames.len() - 1],
            "same frozen frame on both clients"
        );
        for (seat, sim) in self.sims.iter_mut() {
            let frame = &frames[0];
            let hash = apply_frame(sim, &frame.commands, &frame.gameplay).unwrap();
            self.sessions
                .get_mut(seat)
                .unwrap()
                .confirm_applied(frame.frame)
                .unwrap();
            hashes.push(hash);
        }
        assert!(hashes.windows(2).all(|pair| pair[0] == pair[1]));
        self.hashes.push(hashes[0]);
        let sims: Vec<&RtsMatch> = self.sims.values().collect();
        assert_eq!(sims[0].first_difference(sims[sims.len() - 1]), None);
    }

    /// 运行期双端同帧输入，经 relay 的帧截止封存。
    fn runtime_frame(&mut self, frame: u64) {
        for (seat, session) in self.sessions.iter_mut() {
            let player = session.player_id();
            assert_eq!(player, *seat, "session key is the bound seat");
            session
                .submit_input(frame, &[noop(frame, player, frame as u32 + 1)], &[])
                .unwrap();
        }
        self.relay.poll().unwrap();
        assert_eq!(self.relay.current_frame(), frame, "no early close");
        self.relay.tick().unwrap();
        assert_eq!(self.relay.current_frame(), frame, "deadline not reached");
        self.relay.tick().unwrap();
        assert_eq!(self.relay.current_frame(), frame + 1);
        self.apply_one_frame(frame);
    }
}

#[test]
fn two_humans_share_frame_zero_and_runtime_frames_via_production_seam() {
    let mut harness = Harness::new(2);
    harness.register();
    harness.confirm_and_uplink();
    assert_eq!(harness.relay.phase(), &MeleePhase::Running);
    assert_eq!(harness.relay.log().len(), 1);
    assert_eq!(harness.relay.log().from_frame(0)[0].commands.len(), 2);
    harness.apply_one_frame(0);
    assert_eq!(harness.hashes.len(), 1);
    for frame in 1..4 {
        harness.runtime_frame(frame);
    }
    assert_eq!(harness.hashes.len(), 4);
    assert_eq!(harness.relay.log().len(), 4);
    for (frame, commands) in harness.relay.log().from_frame(0).iter().enumerate() {
        assert_eq!(commands.frame, frame as u64);
    }
    let sims: Vec<&RtsMatch> = harness.sims.values().collect();
    assert_eq!(sims[0].compute_state_hash(), sims[1].compute_state_hash());
    assert_eq!(sims[0].first_difference(sims[1]), None);
    assert_eq!(sims[0].read_view().tick, 4, "exactly one step per frame");
}

#[test]
fn human_vs_ai_opening_has_single_ai_target_and_no_ai_decision_commands() {
    let mut harness = Harness::new(1);
    harness.register();
    harness.confirm_and_uplink();
    assert_eq!(harness.relay.phase(), &MeleePhase::Running);
    let opening = &harness.relay.log().from_frame(0)[0];
    assert_eq!(opening.gameplay.len(), 1);
    assert_eq!(opening.gameplay[0].player_id, 2, "AI target seat");
    assert!(matches!(
        opening.gameplay[0].kind,
        GameplayCommandKind::SetAi { enabled: true }
    ));
    harness.apply_one_frame(0);
    harness.runtime_frame(1);
    let sims: Vec<&RtsMatch> = harness.sims.values().collect();
    assert_eq!(harness.hashes.len(), 2);
    assert_eq!(sims[0].first_difference(sims[0]), None);
}

#[test]
fn melee_resync_replays_from_first_unapplied_frame() {
    let mut harness = Harness::new(2);
    harness.register();
    harness.confirm_and_uplink();
    harness.apply_one_frame(0);
    // 关闭帧 1 / 2 并投到双端；席 2 的帧 1 取出但未应用。
    for _ in 0..4 {
        harness.relay.tick().unwrap();
    }
    for session in harness.sessions.values_mut() {
        session.poll().unwrap();
    }
    let popped = harness.sessions.get_mut(&2).unwrap().pop_ready().unwrap();
    assert_eq!(popped.frame, 1);
    assert_eq!(
        harness
            .sessions
            .get(&2)
            .unwrap()
            .reconnect()
            .cursor()
            .next_frame,
        1,
        "first unsuccessfully applied frame"
    );
    // 席 1 依序应用两帧。
    for frame in 1..=2 {
        let commands = harness.sessions.get_mut(&1).unwrap().pop_ready().unwrap();
        assert_eq!(commands.frame, frame);
        apply_frame(
            harness.sims.get_mut(&1).unwrap(),
            &commands.commands,
            &commands.gameplay,
        )
        .unwrap();
        harness
            .sessions
            .get_mut(&1)
            .unwrap()
            .confirm_applied(frame)
            .unwrap();
    }
    // 原端点补发：Relay 验证席号并按请求游标补帧，不按当前广播帧重新定位。
    harness
        .sessions
        .get_mut(&2)
        .unwrap()
        .request_resync()
        .unwrap();
    harness.relay.poll().unwrap();
    harness.sessions.get_mut(&2).unwrap().poll().unwrap();
    let replay_frames = harness.relay.log().from_frame(1);
    assert_eq!(
        replay_frames
            .iter()
            .map(|frame| frame.frame)
            .collect::<Vec<_>>(),
        vec![1, 2],
        "replay starts at first unapplied frame"
    );
    // 帧 0 与历史事件不重复：席 2 继续从在途帧 1 应用，再应用帧 2。
    assert_eq!(
        harness
            .sessions
            .get(&2)
            .unwrap()
            .scheduler()
            .next_applied_frame(),
        Some(1)
    );
    // 从最后成功状态（帧 0）安全重试帧 1，再确认应用。
    apply_frame(
        harness.sims.get_mut(&2).unwrap(),
        &popped.commands,
        &popped.gameplay,
    )
    .unwrap();
    harness
        .sessions
        .get_mut(&2)
        .unwrap()
        .confirm_applied(1)
        .unwrap();
    let second = harness.sessions.get_mut(&2).unwrap().pop_ready().unwrap();
    assert_eq!(second.frame, 2);
    let hash = apply_frame(
        harness.sims.get_mut(&2).unwrap(),
        &second.commands,
        &second.gameplay,
    )
    .unwrap();
    harness
        .sessions
        .get_mut(&2)
        .unwrap()
        .confirm_applied(2)
        .unwrap();
    assert_eq!(hash, harness.sims.get(&1).unwrap().compute_state_hash());
    assert_eq!(
        harness
            .sims
            .get(&1)
            .unwrap()
            .first_difference(harness.sims.get(&2).unwrap()),
        None
    );
    assert!(harness.sessions.get_mut(&2).unwrap().pop_ready().is_none());
}

#[test]
fn stale_version_control_packets_are_rejected_in_both_directions() {
    // 旧 v18 客户端 → 新 v19 Relay：Melee Hello 回 Reject，载荷不解码。
    let mut harness = Harness::new(2);
    let mut stale = Packet::new(
        PacketKind::Hello,
        0,
        0,
        0,
        w3_net::melee::payload_melee_hello(MELEE_MODE),
    )
    .encode()
    .unwrap();
    stale[4] = 18;
    harness.bus.borrow_mut().register(77);
    let mut sender = LoopbackTransport::new(77, &harness.bus);
    sender.send(&Endpoint::Loopback(0), &stale).unwrap();
    harness.relay.poll().unwrap();
    let (_from, bytes) = sender.recv().unwrap().unwrap();
    let reject = Packet::decode(&bytes).unwrap();
    assert_eq!(reject.kind, PacketKind::Reject);
    assert_eq!(
        parse_reject(&reject.payload).unwrap(),
        "protocol version mismatch"
    );
    assert!(harness.relay.lobby().players().is_empty());

    // 新 v19 客户端 → 旧 v18 Relay：Welcome 让 ClientSession::poll 明确报错。
    let bus = LoopbackBus::shared();
    let mut old_relay = LoopbackTransport::new(0, &bus);
    let mut session = ClientSession::with_melee(
        LoopbackTransport::new(10, &bus),
        Endpoint::Loopback(0),
        1,
        0,
        2,
    );
    let mut welcome = Packet::new(PacketKind::Welcome, 0, 0, 0, payload_welcome(1, 0));
    welcome.version = 18;
    old_relay
        .send(&Endpoint::Loopback(10), &welcome.encode().unwrap())
        .unwrap();
    assert!(matches!(
        session.poll(),
        Err(NetError::VersionMismatch {
            expected: 21,
            found: 18
        })
    ));
    assert!(session.melee().unwrap().seat().is_none());
}

#[test]
fn ordinary_udp_memory_path_and_frame_envelope_stay_unchanged() {
    // 普通 Relay 与 ClientSession 的既有路径不切换 Melee；帧头布局不变。
    let bus = LoopbackBus::shared();
    let mut ordinary = w3_relay::Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
    let mut client = LoopbackTransport::new(10, &bus);
    let hello = Packet::new(PacketKind::Hello, 0, 0, 0, vec![])
        .encode()
        .unwrap();
    client.send(&Endpoint::Loopback(0), &hello).unwrap();
    ordinary.poll().unwrap();
    let (_from, bytes) = client.recv().unwrap().unwrap();
    assert_eq!(&bytes[..4], b"W3N1");
    assert_eq!(bytes[4], PROTOCOL_VERSION);
    assert_eq!(
        bytes.len(),
        25 + Packet::decode(&bytes).unwrap().payload.len()
    );
    assert_eq!(
        w3_net::melee::parse_welcome_melee(&Packet::decode(&bytes).unwrap().payload)
            .unwrap()
            .2,
        None
    );
    // canonical 命令批往返：同批两次编码逐字节一致。
    let commands = vec![spawn(0, 1, 1), noop(0, 2, 2)];
    assert_eq!(
        encode_commands(&commands, &[]).unwrap(),
        encode_commands(&commands, &[]).unwrap()
    );
}

/// P26 / 2.1：同版 v19 真实 UDP 包往返仍保持 25B `W3N1` 帧头、
/// `payload_len` / FNV-1a 覆盖与 canonical protobuf 载荷；本地结果不写作
/// 双平台生成代码字节一致。
#[test]
fn same_version_udp_packet_and_canonical_payload_roundtrip() {
    let mut sender = w3_net::UdpTransport::bind("127.0.0.1:0").unwrap();
    let mut receiver = w3_net::UdpTransport::bind("127.0.0.1:0").unwrap();
    let address = match receiver.local() {
        Endpoint::Udp(address) => address,
        _ => panic!("expected Udp endpoint"),
    };
    let commands = vec![spawn(0, 1, 1), noop(0, 2, 2)];
    let payload = encode_commands(&commands, &[]).unwrap();
    let bytes = Packet::new(PacketKind::Input, 1, 3, 5, payload.clone())
        .encode()
        .unwrap();
    assert_eq!(&bytes[..4], b"W3N1");
    assert_eq!(bytes[4], 21);
    assert_eq!(&bytes[19..21], &(payload.len() as u16).to_le_bytes());
    sender.send(&Endpoint::Udp(address), &bytes).unwrap();
    let mut received = None;
    for _ in 0..200 {
        if let Some(packet) = receiver.recv().unwrap() {
            received = Some(packet);
            break;
        }
        std::thread::yield_now();
    }
    let (_from, arrived) = received.expect("udp loopback delivery failed");
    assert_eq!(arrived, bytes);
    let packet = Packet::decode(&arrived).unwrap();
    assert_eq!(packet.version, PROTOCOL_VERSION);
    assert_eq!(packet.frame, 5);
    assert_eq!(packet.payload, payload);
    let (commands, gameplay) = w3_net::packet::decode_commands(&packet.payload).unwrap();
    assert!(gameplay.is_empty());
    assert_eq!(encode_commands(&commands, &gameplay).unwrap(), payload);
}

/// P26 / 2.2：生产入口把静态摆放 `Spawn` 塞回帧 0 批时，`submit_input`
/// 在发送前按单包预算以英文明确失败，Relay 不收到包、不封帧、不空补。
#[test]
fn static_spawn_pushback_is_rejected_by_client_before_send() {
    let mut harness = Harness::new(2);
    harness.register();
    let mut commands = harness.commands.clone();
    for sequence in 3..=109u32 {
        commands.push(spawn(0, 1, sequence));
    }
    let error = harness
        .sessions
        .get_mut(&1)
        .unwrap()
        .submit_input(0, &commands, &harness.gameplay)
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("opening batch exceeds udp budget"),
        "error={error}"
    );
    harness.relay.poll().unwrap();
    assert_eq!(harness.relay.phase(), &MeleePhase::Starting);
    assert_eq!(harness.relay.log().len(), 0);
    assert!(!harness.relay.has_opening_candidate());
    assert_eq!(harness.relay.current_frame(), 0);
}

/// P26 / 2.2：开局批先于末位 Ready、批 / Ready 乱序重传仍只封存一次，
/// 双端逐帧哈希一致、游标只按成功应用推进。
#[test]
fn out_of_order_ready_and_batch_retransmissions_seal_once() {
    let mut harness = Harness::new(2);
    harness.register();
    let opening = harness.opening.clone();
    let commands = harness.commands.clone();
    let gameplay = harness.gameplay.clone();
    // 帧 0 先于两个 Ready 到达。
    harness
        .sessions
        .get_mut(&1)
        .unwrap()
        .submit_input(0, &commands, &gameplay)
        .unwrap();
    harness.relay.poll().unwrap();
    assert_eq!(harness.relay.phase(), &MeleePhase::Starting);
    assert_eq!(harness.relay.log().len(), 0);
    // 末席 Ready 先到、首席 Ready 后到；随后两者与帧 0 等同重传。
    for seat in [2u8, 1u8] {
        let claim = ReadyClaim::new(seat, opening.clone()).unwrap();
        harness
            .sessions
            .get_mut(&seat)
            .unwrap()
            .send_ready(&claim)
            .unwrap();
        harness.relay.poll().unwrap();
    }
    for seat in [1u8, 2u8] {
        let claim = ReadyClaim::new(seat, opening.clone()).unwrap();
        harness
            .sessions
            .get_mut(&seat)
            .unwrap()
            .send_ready(&claim)
            .unwrap();
        harness.relay.poll().unwrap();
    }
    harness
        .sessions
        .get_mut(&1)
        .unwrap()
        .submit_input(0, &commands, &gameplay)
        .unwrap();
    harness.relay.poll().unwrap();
    assert_eq!(harness.relay.phase(), &MeleePhase::Running);
    assert_eq!(harness.relay.log().len(), 1);
    assert_eq!(harness.relay.log().from_frame(0)[0].frame, 0);
    assert_eq!(
        harness.relay.server_turn_tick(),
        1,
        "reason=frame_zero_broadcast_once"
    );
    harness.apply_one_frame(0);
    harness.runtime_frame(1);
    assert_eq!(harness.relay.log().len(), 2);
    let sims: Vec<&RtsMatch> = harness.sims.values().collect();
    assert_eq!(sims[0].compute_state_hash(), sims[1].compute_state_hash());
    assert_eq!(sims[0].first_difference(sims[1]), None);
    assert_eq!(sims[0].read_view().tick, 2, "exactly one step per frame");
}

/// P26 / 2.2：来源 / 角色 / 摘要失配经生产入口显式失败，不写帧 0。
#[test]
fn source_role_and_summary_mismatches_fail_explicitly() {
    // 席 2 上行帧 0 被 `submit_input` 的席 1 守卫明确拒绝。
    let mut harness = Harness::new(2);
    harness.register();
    let commands = harness.commands.clone();
    let gameplay = harness.gameplay.clone();
    assert!(
        harness
            .sessions
            .get_mut(&2)
            .unwrap()
            .submit_input(0, &commands, &gameplay)
            .is_err()
    );
    harness.relay.poll().unwrap();
    assert_eq!(harness.relay.log().len(), 0);

    // 双真人模式夹带角色非法的 `SetAi` 被收缩后的接纳范围挡住。
    let error = harness
        .sessions
        .get_mut(&1)
        .unwrap()
        .submit_input(0, &commands, &[set_ai(0, 2, 1)])
        .unwrap_err();
    assert!(
        error.to_string().contains("set_ai is not allowed"),
        "error={error}"
    );
    assert_eq!(harness.relay.log().len(), 0);

    // 席 2 的 Ready 摘要与席 1 不同源（派生身份随之分叉），Relay 明确失败。
    let mut other = harness.opening.clone();
    other.seed += 1;
    assert_ne!(
        w3_core::static_placement_identity(
            harness.opening.defs_hash,
            harness.opening.content_hash,
            harness.opening.seed,
            7
        ),
        w3_core::static_placement_identity(other.defs_hash, other.content_hash, other.seed, 7)
    );
    let one = ReadyClaim::new(1, harness.opening.clone()).unwrap();
    harness
        .sessions
        .get_mut(&1)
        .unwrap()
        .send_ready(&one)
        .unwrap();
    harness.relay.poll().unwrap();
    let two = ReadyClaim::new(2, other).unwrap();
    harness
        .sessions
        .get_mut(&2)
        .unwrap()
        .send_ready(&two)
        .unwrap();
    harness.relay.poll().unwrap();
    assert!(matches!(harness.relay.phase(), MeleePhase::Failed { .. }));
    let error = harness.relay.poll().unwrap_err().to_string();
    assert!(error.contains("opening summary mismatch"), "error={error}");
    assert_eq!(harness.relay.log().len(), 0);
}

/// 同冻结身份下只移动一个现有开局实体；两批均用当前编码和本地合法性检查。
fn opening_with_one_shifted_spawn(harness: &Harness) -> (MeleeOpening, Vec<Command>) {
    let mut commands = harness.commands.clone();
    let CommandKind::Spawn { y, .. } = &mut commands[0].kind else {
        panic!("reason=opening_fixture_missing_spawn");
    };
    // 仍在合成地图内，保持命令键、实体属性、其他命令和冻结身份不变。
    *y = SimFixed::from_raw(2 * 65536);
    let mut other = harness.opening.clone();
    other.batch = canonical_opening_batch(&commands, &harness.gameplay)
        .expect("reason=shifted_opening_canonical");
    assert_ne!(
        other.batch, harness.opening.batch,
        "reason=layout_bytes_differ"
    );
    assert_ne!(
        other.digest(),
        harness.opening.digest(),
        "reason=digest_binds_layout"
    );
    for session in harness.sessions.values() {
        for opening in [&harness.opening, &other] {
            session
                .verify_opening(opening)
                .expect("reason=opening_locally_valid");
        }
    }
    (other, commands)
}

/// 经会话发送 Ready 并让 relay 收包，不直接写测试夹具的 relay 状态。
fn send_opening_ready(harness: &mut Harness, seat: u8, opening: &MeleeOpening) {
    let claim = ReadyClaim::new(seat, opening.clone()).expect("reason=ready_claim_valid");
    harness
        .sessions
        .get_mut(&seat)
        .unwrap()
        .send_ready(&claim)
        .expect("reason=ready_sent");
    harness.relay.poll().expect("reason=ready_received");
}

fn assert_opening_failed_without_frame(harness: &mut Harness, reason: &str) {
    assert_eq!(
        harness.relay.phase(),
        &MeleePhase::Failed {
            reason: reason.to_owned()
        },
        "reason=relay_failed_at_expected_gate"
    );
    assert_eq!(
        harness.relay.current_frame(),
        0,
        "reason=frame_not_advanced"
    );
    assert!(harness.relay.log().is_empty(), "reason=command_log_empty");
    assert_eq!(
        harness.relay.server_turn_tick(),
        0,
        "reason=no_frozen_batch_broadcast"
    );
    let error = harness
        .relay
        .poll()
        .expect_err("reason=failed_phase_is_terminal");
    assert!(
        error
            .to_string()
            .contains(&format!("melee session terminated: reason={reason}")),
        "error={error}"
    );

    // 客户端尚未轮询 Ready / Input 之后的包，直接检查端点队列中的实际广播；
    // 不用客户端调度去重掩盖 relay 误发。
    for (&seat, session) in &mut harness.sessions {
        let receiver = session.transport_mut();
        let mut rejects = Vec::new();
        while let Some((from, bytes)) = receiver.recv().expect("reason=receive_downlink") {
            let packet = Packet::decode(&bytes).expect("reason=decode_current_downlink");
            assert_eq!(
                from,
                Endpoint::Loopback(0),
                "reason=relay_origin seat={seat}"
            );
            match packet.kind {
                PacketKind::Frame | PacketKind::ResyncReplay => {
                    panic!(
                        "reason=unexpected_frame_broadcast seat={seat} frame={}",
                        packet.frame
                    );
                }
                PacketKind::Reject => {
                    rejects.push(parse_reject(&packet.payload).expect("reason=decode_reject"))
                }
                _ => {}
            }
        }
        assert_eq!(rejects, [reason], "reason=single_reject seat={seat}");
        let sim = &harness.sims[&seat];
        assert_eq!(
            sim.read_view().tick,
            0,
            "reason=client_sim_not_advanced seat={seat}"
        );
    }
}

/// 对齐经典开局 D4 / R12.2 / R12.7：跨席合法落点差异与 Ready 到达顺序无关。
#[test]
fn same_identity_different_opening_readies_fail_in_both_orders() {
    for order in [[1u8, 2u8], [2, 1]] {
        let mut harness = Harness::new(2);
        harness.register();
        let original = harness.opening.clone();
        let (shifted, _) = opening_with_one_shifted_spawn(&harness);

        // 先送一份合法候选，使一致的 Ready 本会满足封存条件。
        harness
            .sessions
            .get_mut(&1)
            .unwrap()
            .submit_input(0, &harness.commands, &harness.gameplay)
            .expect("reason=original_candidate_sent");
        harness
            .relay
            .poll()
            .expect("reason=original_candidate_received");
        assert!(
            harness.relay.has_opening_candidate(),
            "reason=original_candidate_admitted"
        );
        assert!(
            harness.relay.start_permitted(),
            "reason=both_seats_registered"
        );
        for (index, seat) in order.into_iter().enumerate() {
            send_opening_ready(
                &mut harness,
                seat,
                if seat == 1 { &original } else { &shifted },
            );
            if index == 0 {
                assert_eq!(
                    harness.relay.phase(),
                    &MeleePhase::Starting,
                    "reason=first_ready_alone_valid seat={seat}"
                );
            }
        }
        assert_opening_failed_without_frame(
            &mut harness,
            &format!("opening summary mismatch: seat={}", order[1]),
        );
    }
}

/// 对齐经典开局 D4 / R12.2 / R12.7：单双真人各自确认同批，席 1 不得另送一批。
#[test]
fn same_identity_different_seat_one_uplink_fails_after_agreed_readies() {
    for human_count in [1, 2] {
        let mut harness = Harness::new(human_count);
        harness.register();
        let original = harness.opening.clone();
        let (_, shifted_commands) = opening_with_one_shifted_spawn(&harness);
        for seat in 1..=human_count {
            send_opening_ready(&mut harness, seat, &original);
            assert_eq!(
                harness.relay.phase(),
                &MeleePhase::Starting,
                "reason=waiting_for_candidate seat={seat}"
            );
        }
        assert!(
            harness.relay.start_permitted(),
            "reason=required_seats_registered human_count={human_count}"
        );
        harness
            .sessions
            .get_mut(&1)
            .unwrap()
            .submit_input(0, &shifted_commands, &harness.gameplay)
            .expect("reason=shifted_candidate_sent");
        harness
            .relay
            .poll()
            .expect("reason=shifted_candidate_received");
        assert!(
            harness.relay.has_opening_candidate(),
            "reason=shifted_candidate_passed_ingress_validation"
        );
        assert_opening_failed_without_frame(
            &mut harness,
            "opening batch does not match ready summary",
        );
    }
}

/// P26 / 2.2：有效 Welcome 前到达的 Frame 不应用、不跳帧 0；之后仍按
/// 连续序列只应用一次帧 0，且 `apply_frame` 内部恰好一次 `step()`。
#[test]
fn frame_before_welcome_does_not_rebase_in_production_seam() {
    let mut harness = Harness::new(2);
    let early = Packet::new(
        PacketKind::Frame,
        0,
        1,
        0,
        encode_commands(&harness.commands, &harness.gameplay).unwrap(),
    )
    .encode()
    .unwrap();
    let mut injector = LoopbackTransport::new(0, &harness.bus);
    injector.send(&Endpoint::Loopback(10), &early).unwrap();
    harness.sessions.get_mut(&1).unwrap().poll().unwrap();
    assert!(harness.sessions.get_mut(&1).unwrap().pop_ready().is_none());
    assert!(
        harness
            .sessions
            .get(&1)
            .unwrap()
            .melee()
            .unwrap()
            .ensure_authenticated()
            .is_err()
    );
    harness.register();
    harness.confirm_and_uplink();
    harness.apply_one_frame(0);
    assert_eq!(harness.hashes.len(), 1);
    let sims: Vec<&RtsMatch> = harness.sims.values().collect();
    assert_eq!(sims[0].read_view().tick, 1, "exactly one step");
}

/// P26 / 2.2 / 2.3：生产入口启动期限到期以 `startup deadline reached`
/// 英文结构化原因失败，不空补帧 0、不推进模拟。
#[test]
fn startup_deadline_reached_in_production_seam_fails_without_padding() {
    let mut harness = Harness::with_deadline(2, 3);
    harness.register();
    let claim = ReadyClaim::new(1, harness.opening.clone()).unwrap();
    harness
        .sessions
        .get_mut(&1)
        .unwrap()
        .send_ready(&claim)
        .unwrap();
    harness.relay.poll().unwrap();
    for _ in 0..3 {
        if matches!(harness.relay.phase(), MeleePhase::Failed { .. }) {
            break;
        }
        let _ = harness.relay.tick();
    }
    assert!(matches!(harness.relay.phase(), MeleePhase::Failed { .. }));
    let error = harness.relay.poll().unwrap_err().to_string();
    assert!(error.contains("startup deadline reached"), "error={error}");
    assert!(
        error.contains("ticks=3") && error.contains("deadline=3"),
        "{error}"
    );
    assert_eq!(harness.relay.log().len(), 0);
    assert_eq!(harness.relay.current_frame(), 0);
}
