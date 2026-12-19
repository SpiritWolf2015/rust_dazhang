//! 服务器角色与生命周期的 CPU 回归：会话令牌式席位授权、`join` / `start`
//! 生命周期、按帧收集广播、节奏计数与 `W3N1` 线格式零改动。
//!
//! 每个判据都配有「缺陷态反例」元断言，证明判据不是恒真条件：正式态
//! 走 `MeleeRelay` 生产收发路径，反例在同一判据函数上注入非法值并验红。

use super::*;
use w3_core::{
    CommandKind, Frame, GameplayCommandKind, MatchConfig, RtsMatch, SimFixed, StaticWorld,
};
use w3_net::apply_frame;
use w3_net::melee::{
    MeleeOpening, SEAT_TWO, canonical_opening_batch, parse_welcome_melee, payload_melee_hello,
    payload_ready,
};
use w3_net::packet::{HEADER_LEN, MAGIC, PROTOCOL_VERSION, parse_reject};
use w3_net::transport::{LoopbackBus, LoopbackTransport, SharedBus};

fn spawn(frame: u64, player: u8, sequence: u32) -> Command {
    Command::new(
        Frame::new(frame),
        player,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_raw(65536 * i64::from(sequence)),
            y: SimFixed::from_raw(131072),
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

fn opening_commands(config: &MeleeConfig) -> (Vec<Command>, Vec<GameplayCommand>) {
    let gameplay = if config.ai_target().is_some() {
        vec![GameplayCommand::new(
            Frame::new(0),
            SEAT_TWO,
            1,
            GameplayCommandKind::SetAi { enabled: true },
        )]
    } else {
        vec![]
    };
    (vec![spawn(0, 1, 1), spawn(0, 2, 2)], gameplay)
}

fn opening(config: &MeleeConfig) -> MeleeOpening {
    let (commands, gameplay) = opening_commands(config);
    MeleeOpening::new(
        0x1111_2222,
        0x3333_4444,
        42,
        config.clone(),
        canonical_opening_batch(&commands, &gameplay).unwrap(),
    )
    .unwrap()
}

fn new_match() -> RtsMatch {
    RtsMatch::create_with_world(
        MatchConfig::default(),
        StaticWorld::open_world(8, 8, SimFixed::from_int(4).unwrap()),
    )
}

/// 收空某端点队列并返回所有已解码包。
fn drain(client: &mut LoopbackTransport) -> Vec<Packet> {
    let mut packets = Vec::new();
    while let Some((_, bytes)) = client.recv().unwrap() {
        packets.push(Packet::decode(&bytes).unwrap());
    }
    packets
}

/// 广播帧批只含输入命令的判据：逐字节等于 canonical 命令编码，且解码
/// 结果与权威帧批一致；任何附带状态字节都会令判据失败。
fn broadcast_is_input_only(packet: &Packet, logged: &FrameCommands) -> bool {
    if packet.kind != PacketKind::Frame {
        return false;
    }
    let Ok(expected) = encode_commands(&logged.commands, &logged.gameplay) else {
        return false;
    };
    if packet.payload != expected {
        return false;
    }
    decode_commands(&packet.payload)
        .map(|(commands, gameplay)| commands == logged.commands && gameplay == logged.gameplay)
        .unwrap_or(false)
}

/// `W3N1` 25 字节头逐字节对照：magic / 版本 / 种类 / 发送者 / sequence /
/// 帧号 / 载荷长度均按显式小端，校验和覆盖前 21 字节与整个载荷。
fn w3n1_header_is_intact(packet: &Packet) -> bool {
    let Ok(bytes) = packet.encode() else {
        return false;
    };
    if bytes.len() != HEADER_LEN + packet.payload.len() || HEADER_LEN != 25 {
        return false;
    }
    if bytes[..4] != MAGIC || MAGIC != *b"W3N1" || bytes[4] != PROTOCOL_VERSION {
        return false;
    }
    if PROTOCOL_VERSION != 22 || bytes[5] != PacketKind::Frame.tag() || bytes[6] != packet.sender {
        return false;
    }
    if bytes[7..11] != packet.sequence.to_le_bytes()
        || bytes[11..19] != packet.frame.to_le_bytes()
        || bytes[19..21] != (packet.payload.len() as u16).to_le_bytes()
    {
        return false;
    }
    Packet::decode(&bytes).is_ok()
}

/// 缺陷态反例：端点数是否超出服务器授权席位容量。
fn extra_endpoint_squeezes_in(players: &[u8], capacity: usize) -> bool {
    players.len() > capacity
}

/// 缺陷态反例：join 计数不足时是否被错误放行 start。
fn start_permitted_too_early(joined: usize, expected: usize, permitted: bool) -> bool {
    permitted && joined < expected
}

/// 缺陷态反例：服务器节奏计数是否被误当作模拟推进次数。
fn turn_tick_drove_simulation(server_turn_tick: u64, steps: u64) -> bool {
    server_turn_tick > steps
}

struct Harness {
    bus: SharedBus,
    relay: MeleeRelay<LoopbackTransport>,
    clients: BTreeMap<u8, LoopbackTransport>,
    config: MeleeConfig,
}

impl Harness {
    fn new(human_count: u8, deadline: u64) -> Self {
        let bus = LoopbackBus::shared();
        let relay =
            MeleeRelay::with_deadline(LoopbackTransport::new(0, &bus), human_count, 2, deadline)
                .unwrap();
        let config = MeleeConfig::new(human_count).unwrap();
        Self {
            bus,
            relay,
            clients: BTreeMap::new(),
            config,
        }
    }

    fn client(&mut self, id: u8) -> &mut LoopbackTransport {
        self.clients
            .entry(id)
            .or_insert_with(|| LoopbackTransport::new(id, &self.bus))
    }

    /// 上行有效 Melee Hello 并取出 Welcome。
    fn hello(&mut self, id: u8) -> Packet {
        let hello = Packet::new(PacketKind::Hello, 0, 0, 0, payload_melee_hello(MELEE_MODE))
            .encode()
            .unwrap();
        self.client(id)
            .send(&Endpoint::Loopback(0), &hello)
            .unwrap();
        self.relay.poll().unwrap();
        drain(self.client(id))
            .into_iter()
            .find(|packet| packet.kind == PacketKind::Welcome)
            .expect("welcome missing")
    }

    /// 只上行 Hello、不取 Welcome（用于观察拒绝包）。
    fn hello_without_drain(&mut self, id: u8) {
        let hello = Packet::new(PacketKind::Hello, 0, 0, 0, payload_melee_hello(MELEE_MODE))
            .encode()
            .unwrap();
        self.client(id)
            .send(&Endpoint::Loopback(0), &hello)
            .unwrap();
        self.relay.poll().unwrap();
    }

    fn send_ready(&mut self, id: u8, claim: &ReadyClaim) {
        let packet = Packet::new(
            PacketKind::Ready,
            claim.player_id,
            0,
            0,
            payload_ready(claim).unwrap(),
        )
        .encode()
        .unwrap();
        self.client(id)
            .send(&Endpoint::Loopback(0), &packet)
            .unwrap();
        self.relay.poll().unwrap();
    }

    fn send_opening(&mut self, id: u8, batch: &[u8]) {
        let packet = Packet::new(PacketKind::Input, SEAT_ONE, 0, 0, batch.to_vec())
            .encode()
            .unwrap();
        self.client(id)
            .send(&Endpoint::Loopback(0), &packet)
            .unwrap();
        self.relay.poll().unwrap();
    }

    fn send_runtime(&mut self, id: u8, seat: u8, frame: u64, commands: &[Command]) {
        let packet = Packet::new(
            PacketKind::Input,
            seat,
            0,
            frame,
            encode_commands(commands, &[]).unwrap(),
        )
        .encode()
        .unwrap();
        self.client(id)
            .send(&Endpoint::Loopback(0), &packet)
            .unwrap();
        self.relay.poll().unwrap();
    }

    fn ready_claim(&self, seat: u8, value: &MeleeOpening) -> ReadyClaim {
        ReadyClaim::new(seat, value.clone()).unwrap()
    }

    /// 按登记顺序建立全部真人席，返回端点 id。
    fn register_all(&mut self) -> Vec<u8> {
        let count = usize::from(self.config.human_count);
        (0..count)
            .map(|index| {
                let id = 10 + index as u8;
                let welcome = self.hello(id);
                let (seat, frame, descriptor) = parse_welcome_melee(&welcome.payload).unwrap();
                assert_eq!(seat as usize, index + 1);
                assert_eq!(frame, 0);
                assert_eq!(descriptor, Some(self.config.clone()));
                id
            })
            .collect()
    }

    /// 全部 Ready + 帧 0 批 → 唯一封存。
    fn seal(&mut self, endpoints: &[u8]) -> FrameCommands {
        let value = opening(&self.config);
        let (commands, gameplay) = opening_commands(&self.config);
        self.send_opening(endpoints[0], &value.batch);
        for (index, &id) in endpoints.iter().enumerate() {
            let seat = index as u8 + 1;
            self.send_ready(id, &self.ready_claim(seat, &value));
        }
        assert_eq!(self.relay.phase(), &MeleePhase::Running);
        FrameCommands {
            frame: 0,
            commands,
            gameplay,
        }
    }

    /// 推进认证时钟直到指定帧被关闭并广播。
    fn close_frame(&mut self, frame: u64) {
        for _ in 0..8 {
            if self.relay.current_frame() > frame {
                return;
            }
            self.relay.tick().unwrap();
        }
        panic!("frame was not closed: frame={frame}");
    }

    /// 从端点队列里取指定帧的广播包。
    fn frame_broadcast(&mut self, id: u8, frame: u64) -> Packet {
        drain(self.client(id))
            .into_iter()
            .find(|packet| packet.kind == PacketKind::Frame && packet.frame == frame)
            .expect("frame broadcast missing")
    }
}

/// 1.1 / 未授权、重复与满员显式拒绝：令牌绑定唯一授权席位，
/// 三类非法输入均不改变席位表与 start 条件。
#[test]
fn session_token_authorizes_one_seat_and_rejects_three_illegal_joins() {
    let mut harness = Harness::new(2, 90);
    let authorized = harness.relay.authorized_seats();
    assert_eq!(authorized.len(), 2);
    assert_eq!(authorized[0].1, 1);
    assert_eq!(authorized[1].1, 2);
    assert_eq!(harness.relay.joined_count(), 0);
    assert!(!harness.relay.start_permitted());
    assert!(
        harness.relay.log().is_empty(),
        "no runtime frame broadcast before start"
    );

    // 未授权令牌：英文结构化原因显式失败，席位表与 start 条件不变。
    let error = harness
        .relay
        .join(Endpoint::Loopback(200), SessionToken(99))
        .unwrap_err()
        .to_string();
    assert!(error.contains("unauthorized session token"), "{error}");
    assert!(error.contains("action=reject"), "{error}");
    assert_eq!(harness.relay.authorized_seats(), authorized);
    assert_eq!(harness.relay.joined_count(), 0);
    assert!(!harness.relay.start_permitted());

    let token_one = authorized[0].0;
    let token_two = authorized[1].0;
    assert_eq!(harness.relay.permitted_slot(token_one), Some(1));
    assert_eq!(harness.relay.permitted_slot(token_two), Some(2));
    assert_eq!(harness.relay.permitted_slot(SessionToken(99)), None);

    // 生产路径 Hello 授权席 1；此时 start 门槛未达成。
    let welcome = harness.hello(10);
    assert_eq!(parse_welcome_melee(&welcome.payload).unwrap().0, 1);
    assert_eq!(
        harness.relay.session_token(&Endpoint::Loopback(10)),
        Some(token_one)
    );
    assert_eq!(harness.relay.joined_count(), 1);
    assert!(!harness.relay.start_permitted());

    // 重复 join：已授权端点不得占第二个席位。
    let error = harness
        .relay
        .join(Endpoint::Loopback(10), token_two)
        .unwrap_err()
        .to_string();
    assert!(error.contains("duplicate join"), "{error}");
    assert_eq!(harness.relay.authorized_seats(), authorized);
    assert_eq!(harness.relay.joined_count(), 1);
    assert!(!harness.relay.start_permitted());

    // 已认领令牌不得再授权给另一个端点（重复授权显式失败）。
    let error = harness
        .relay
        .join(Endpoint::Loopback(12), token_one)
        .unwrap_err()
        .to_string();
    assert!(error.contains("session token already claimed"), "{error}");
    assert_eq!(harness.relay.lobby().players(), vec![1]);
    assert_eq!(harness.relay.joined_count(), 1);

    let welcome = harness.hello(11);
    assert_eq!(parse_welcome_melee(&welcome.payload).unwrap().0, 2);
    assert_eq!(
        harness.relay.session_token(&Endpoint::Loopback(11)),
        Some(token_two)
    );
    assert_eq!(harness.relay.joined_count(), 2);
    assert!(harness.relay.start_permitted());
    assert_eq!(harness.relay.phase(), &MeleePhase::Starting);

    // 满员后新端：Hello 路径回 Reject，显式 join 也以结构化原因失败。
    harness.hello_without_drain(12);
    let reject = drain(harness.client(12))
        .into_iter()
        .find(|packet| packet.kind == PacketKind::Reject)
        .expect("reject missing");
    assert_eq!(parse_reject(&reject.payload).unwrap(), "melee lobby full");
    let error = harness
        .relay
        .join(Endpoint::Loopback(12), token_one)
        .unwrap_err()
        .to_string();
    assert!(error.contains("lobby full"), "{error}");
    assert_eq!(harness.relay.lobby().players(), vec![1, 2]);
    assert_eq!(harness.relay.authorized_seats(), authorized);
    assert!(harness.relay.start_permitted());
    assert!(
        harness.relay.log().is_empty(),
        "no runtime frame broadcast before start"
    );

    // 元断言：判据能检出「额外端静默挤入」缺陷态，不是恒真条件。
    assert!(!extra_endpoint_squeezes_in(
        &harness.relay.lobby().players(),
        authorized.len()
    ));
    assert!(extra_endpoint_squeezes_in(&[1, 2, 3], authorized.len()));
    assert!(!start_permitted_too_early(
        2,
        2,
        harness.relay.start_permitted()
    ));
    assert!(start_permitted_too_early(1, 2, true));
}

/// 1.2 / 服务器授权席位与 join/start 生命周期：计数达标才允许 start，
/// start 前不广播帧批，帧 0 唯一封存门与阶段迁移不退化。
#[test]
fn join_count_gates_start_and_frame_zero_still_seals_once() {
    let mut harness = Harness::new(2, 90);
    let first = harness.hello(10);
    assert_eq!(parse_welcome_melee(&first.payload).unwrap().0, 1);
    assert_eq!(harness.relay.joined_count(), 1);
    assert!(!harness.relay.start_permitted());

    let error = harness.relay.start().unwrap_err().to_string();
    assert!(error.contains("start before all humans joined"), "{error}");
    assert!(error.contains("joined=1"), "{error}");
    assert!(error.contains("expected=2"), "{error}");
    assert_eq!(harness.relay.phase(), &MeleePhase::Starting);
    assert_eq!(harness.relay.server_turn_tick(), 0);
    assert!(harness.relay.log().is_empty());

    // start 门槛未达成时，即使 Ready 与帧 0 批齐备也不封帧、不广播。
    let value = opening(&harness.config);
    harness.send_ready(10, &harness.ready_claim(1, &value));
    harness.send_opening(10, &value.batch);
    assert_eq!(harness.relay.phase(), &MeleePhase::Starting);
    assert_eq!(harness.relay.current_frame(), 0);
    assert!(harness.relay.log().is_empty());
    assert_eq!(harness.relay.server_turn_tick(), 0);

    // 第二个端点登记后自动进入 start 门槛，仍不广播帧批。
    let second = harness.hello(11);
    assert_eq!(parse_welcome_melee(&second.payload).unwrap().0, 2);
    assert!(harness.relay.start_permitted());
    assert_eq!(harness.relay.phase(), &MeleePhase::Starting);
    assert!(harness.relay.log().is_empty());
    let error = harness.relay.start().unwrap_err().to_string();
    assert!(error.contains("duplicate start"), "{error}");

    let claim_two = harness.ready_claim(2, &value);
    harness.send_ready(11, &claim_two);
    assert_eq!(harness.relay.phase(), &MeleePhase::Running);
    assert_eq!(harness.relay.current_frame(), 1);
    assert_eq!(harness.relay.log().len(), 1);
    assert_eq!(harness.relay.server_turn_tick(), 1);

    // 重复 Ready / 帧 0 重传不产生第二次封存或广播。
    harness.send_ready(10, &harness.ready_claim(1, &value));
    harness.send_opening(10, &value.batch);
    assert_eq!(harness.relay.log().len(), 1);
    assert_eq!(harness.relay.server_turn_tick(), 1);
    assert_eq!(harness.relay.log().from_frame(0)[0].frame, 0);
    assert!(!start_permitted_too_early(
        2,
        2,
        harness.relay.start_permitted()
    ));
}

/// 1.3 / 按帧收集广播不改只传输入命令：服务器只广播冻结命令批，
/// 两端应用后逐帧哈希一致、无首差异，且不成为第二状态所有者。
#[test]
fn server_collects_per_frame_and_broadcasts_only_input_commands() {
    let mut harness = Harness::new(2, 90);
    let endpoints = harness.register_all();
    let expected = harness.seal(&endpoints);
    assert_eq!(harness.relay.log().from_frame(0), vec![expected.clone()]);

    // 故意让席 2 先到、席 1 后到，且序列也反向：到达顺序不决定执行顺序。
    harness.send_runtime(endpoints[1], 2, 1, &[noop(1, 2, 9), noop(1, 2, 1)]);
    harness.send_runtime(endpoints[0], 1, 1, &[noop(1, 1, 7)]);
    assert_eq!(harness.relay.runtime_command_count(1), 3);
    assert!(
        harness.relay.log().from_frame(1).is_empty(),
        "frame not closed by arrival"
    );
    harness.close_frame(1);

    let logged = harness.relay.log().from_frame(1);
    assert_eq!(logged.len(), 1);
    assert_eq!(logged[0].frame, 1);
    // 稳定排序按 (execute_frame, player_id, sequence)，与到达顺序无关。
    let keys: Vec<_> = logged[0]
        .commands
        .iter()
        .map(|command| (command.player_id, command.sequence))
        .collect();
    assert_eq!(keys, vec![(1, 7), (2, 1), (2, 9)]);

    let broadcast = harness.frame_broadcast(endpoints[0], 1);
    assert!(broadcast_is_input_only(&broadcast, &logged[0]));
    assert!(w3n1_header_is_intact(&broadcast));
    assert_eq!(harness.relay.server_turn_tick(), 2);
    assert_eq!(harness.relay.current_frame(), 2);

    // 两端对同一冻结命令流应用后逐帧哈希一致且无首差异。
    let mut a = new_match();
    let mut b = new_match();
    let hash_0 = apply_frame(&mut a, &expected.commands, &expected.gameplay).unwrap();
    let hash_0_remote = apply_frame(&mut b, &expected.commands, &expected.gameplay).unwrap();
    assert_eq!(hash_0, hash_0_remote);
    let hash_1 = apply_frame(&mut a, &logged[0].commands, &logged[0].gameplay).unwrap();
    let hash_1_remote = apply_frame(&mut b, &logged[0].commands, &logged[0].gameplay).unwrap();
    assert_eq!(hash_1, hash_1_remote);
    assert_eq!(a.first_difference(&b), None);
    assert_eq!(a.read_view().tick, 2, "exactly one step per frame");

    // 元断言：把状态哨兵字节塞进广播载荷，判据必须验红（非恒真）。
    let mut tampered = broadcast.clone();
    tampered.payload.extend_from_slice(&[0xde, 0xad]);
    assert!(
        !broadcast_is_input_only(&tampered, &logged[0]),
        "criterion must detect state injection"
    );
    let mut bad_magic = broadcast.clone();
    let mut bytes = bad_magic.encode().unwrap();
    bytes[0] = b'X';
    assert!(
        Packet::decode(&bytes).is_err(),
        "magic check must be sensitive"
    );
    bad_magic.kind = PacketKind::Input;
    assert!(!broadcast_is_input_only(&bad_magic, &logged[0]));
}

/// 1.3 / 服务器节奏计数不驱动模拟：延迟到达 / 等同重传只补齐原定帧，
/// 客户端 step 次数只由 apply_frame 决定。
#[test]
fn server_turn_tick_does_not_drive_simulation() {
    let mut harness = Harness::new(2, 90);
    let endpoints = harness.register_all();
    let expected = harness.seal(&endpoints);
    assert_eq!(harness.relay.server_turn_tick(), 1);

    // 帧 1：先只让席 1 上行，等同重传幂等；席 2 在截止前延迟到达。
    let late = vec![noop(1, 1, 3)];
    harness.send_runtime(endpoints[0], 1, 1, &late);
    harness.send_runtime(endpoints[0], 1, 1, &late);
    harness.send_runtime(endpoints[1], 2, 1, &[noop(1, 2, 4)]);
    assert_eq!(
        harness.relay.runtime_command_count(1),
        2,
        "idempotent retransmission"
    );
    harness.close_frame(1);
    let frame_one = harness.relay.log().from_frame(1).remove(0);
    assert_eq!(frame_one.commands.len(), 2);

    // 帧 2 无输入：服务器节奏计数仍推进，但不产生命令、不改帧序。
    harness.close_frame(2);
    let frame_two = harness.relay.log().from_frame(2).remove(0);
    assert!(frame_two.commands.is_empty());
    assert_eq!(frame_two.frame, 2);
    assert_eq!(harness.relay.server_turn_tick(), 3);
    assert_eq!(harness.relay.current_frame(), 3);

    // 客户端只按收到的冻结帧批应用，每帧恰好一次 step。
    let mut sim = new_match();
    apply_frame(&mut sim, &expected.commands, &expected.gameplay).unwrap();
    apply_frame(&mut sim, &frame_one.commands, &frame_one.gameplay).unwrap();
    apply_frame(&mut sim, &frame_two.commands, &frame_two.gameplay).unwrap();
    let steps = sim.read_view().tick;
    assert_eq!(steps, 3, "step count equals applied frames only");
    assert_eq!(harness.relay.server_turn_tick(), steps);
    assert!(!turn_tick_drove_simulation(
        harness.relay.server_turn_tick(),
        steps
    ));
    // 元断言：构造「服务器节奏计数额外驱动一次推进」的反例必须验红。
    assert!(turn_tick_drove_simulation(steps + 1, steps));
}

/// 1.6 / 六项契约与 W3N1 线格式零改动：帧头逐字节对照，
/// 版本与包种类常量不变，改 magic 的反例被显式拒绝。
#[test]
fn w3n1_header_byte_layout_is_unchanged_by_server_role() {
    assert_eq!(MAGIC, *b"W3N1");
    assert_eq!(HEADER_LEN, 25);
    assert_eq!(PROTOCOL_VERSION, 22);
    assert_eq!(PacketKind::Ready.tag(), 10);

    let packet = Packet::new(
        PacketKind::Frame,
        0,
        7,
        5,
        encode_commands(&[noop(5, 1, 1)], &[]).unwrap(),
    );
    assert!(w3n1_header_is_intact(&packet));
    let bytes = packet.encode().unwrap();
    assert_eq!(&bytes[..4], b"W3N1");
    assert_eq!(bytes[4], 22);
    assert_eq!(bytes[5], PacketKind::Frame.tag());
    assert_eq!(bytes[6], 0);
    assert_eq!(&bytes[7..11], &7u32.to_le_bytes());
    assert_eq!(&bytes[11..19], &5u64.to_le_bytes());
    assert_eq!(&bytes[19..21], &(packet.payload.len() as u16).to_le_bytes());
    assert_eq!(&bytes[HEADER_LEN..], &packet.payload[..]);
    assert_eq!(Packet::decode(&bytes).unwrap(), packet);

    // 元断言：改 magic / 版本 / 校验和都会被解码显式拒绝。
    let mut bad_magic = bytes.clone();
    bad_magic[0] = b'X';
    assert!(Packet::decode(&bad_magic).is_err());
    let mut bad_version = bytes.clone();
    bad_version[4] = 18;
    assert!(matches!(
        Packet::decode(&bad_version),
        Err(NetError::VersionMismatch {
            expected: 22,
            found: 18
        })
    ));
    let mut bad_sum = bytes.clone();
    bad_sum[21] ^= 0xff;
    assert!(Packet::decode(&bad_sum).is_err());
    // 超单包预算的载荷无法编码，判据也验红（非恒真）。
    assert!(!w3n1_header_is_intact(&Packet::new(
        PacketKind::Frame,
        0,
        0,
        0,
        vec![0xff; u16::MAX as usize + 1]
    )));
}
