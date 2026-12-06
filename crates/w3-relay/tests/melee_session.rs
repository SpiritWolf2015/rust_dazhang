//! P25 / v18 生产收发接缝回归：`ClientSession::with_melee` → MeleeRelay →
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
        let bus = LoopbackBus::shared();
        let relay =
            MeleeRelay::with_deadline(LoopbackTransport::new(0, &bus), human_count, 2, 90).unwrap();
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
        assert_eq!(PROTOCOL_VERSION, 18);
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
    // 旧客户端 → 新 Relay：v17 Melee Hello 回 Reject，载荷不解码。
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
    stale[4] = 17;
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

    // 新客户端 → 旧 Relay：v17 Welcome 让 ClientSession::poll 明确报错。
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
    welcome.version = 17;
    old_relay
        .send(&Endpoint::Loopback(10), &welcome.encode().unwrap())
        .unwrap();
    assert!(matches!(
        session.poll(),
        Err(NetError::VersionMismatch {
            expected: 18,
            found: 17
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
