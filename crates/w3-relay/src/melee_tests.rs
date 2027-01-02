//! Melee Relay 生产收发回归：启动控制、帧 0 唯一封存、运行期分帧收集、
//! 同端点恢复、canonical / 版本 / desync 边界与缺陷态反向验证。

use super::*;
use w3_core::{CommandKind, DefId, EntityId, Frame, GameplayCommandKind, SimFixed};
use w3_net::LoopbackBus;
use w3_net::LoopbackTransport;
use w3_net::SharedBus;
use w3_net::melee::{
    MeleeOpening, OBSERVER_SEAT, canonical_opening_batch, fnv1a64, payload_melee_hello,
    payload_ready, payload_welcome_melee,
};
use w3_net::packet::{
    HEADER_LEN, MAGIC, PROTOCOL_VERSION, encode_commands, parse_welcome, payload_resync_request,
    payload_welcome,
};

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

fn set_ai(frame: u64, player: u8, sequence: u32, enabled: bool) -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(frame),
        player,
        sequence,
        GameplayCommandKind::SetAi { enabled },
    )
}

fn opening_commands(config: &MeleeConfig) -> (Vec<Command>, Vec<GameplayCommand>) {
    // 开局批的 SetAi 数由冻结 AI 目标表稳定推导；既有 1|2 夹具字节不变。
    let gameplay = config
        .ai_targets()
        .iter()
        .enumerate()
        .map(|(index, &seat)| set_ai(0, seat, index as u32 + 1, true))
        .collect::<Vec<_>>();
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

    /// 发送 Hello 并取出 Welcome；`mode` 可注入错模式，空载荷表示普通 Hello。
    fn hello(&mut self, id: u8, mode: Option<u32>) -> Packet {
        let payload = mode.map(payload_melee_hello).unwrap_or_default();
        let hello = Packet::new(PacketKind::Hello, 0, 0, 0, payload)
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

    fn send_opening(&mut self, id: u8, sender: u8, batch: &[u8]) {
        let packet = Packet::new(PacketKind::Input, sender, 0, 0, batch.to_vec())
            .encode()
            .unwrap();
        self.client(id)
            .send(&Endpoint::Loopback(0), &packet)
            .unwrap();
        self.relay.poll().unwrap();
    }

    fn send_runtime(
        &mut self,
        id: u8,
        sender: u8,
        frame: u64,
        commands: &[Command],
        gameplay: &[GameplayCommand],
    ) {
        let packet = Packet::new(
            PacketKind::Input,
            sender,
            0,
            frame,
            encode_commands(commands, gameplay).unwrap(),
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

    /// 按登记顺序建立全部真人席，返回各端点 id。
    fn register_all(&mut self) -> Vec<u8> {
        let count = usize::from(self.config.human_count);
        (0..count)
            .map(|index| {
                let id = 10 + index as u8;
                let welcome = self.hello(id, Some(MELEE_MODE));
                let (seat, frame, descriptor) =
                    w3_net::melee::parse_welcome_melee(&welcome.payload).unwrap();
                assert_eq!(seat as usize, index + 1);
                assert_eq!(frame, 0);
                assert_eq!(descriptor, Some(self.config.clone()));
                id
            })
            .collect()
    }

    /// 全部 Ready + 帧 0 批 → 唯一封存；返回期望的权威帧 0。
    fn seal(&mut self, endpoints: &[u8]) -> FrameCommands {
        let value = opening(&self.config);
        let (commands, gameplay) = opening_commands(&self.config);
        // 故意乱序：开局批先于末位 Ready 到达。
        self.send_opening(endpoints[0], 1, &value.batch);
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
}

/// 收空某端点队列并返回所有已解码包。
fn drain(client: &mut LoopbackTransport) -> Vec<Packet> {
    let mut packets = Vec::new();
    while let Some((_, bytes)) = client.recv().unwrap() {
        packets.push(Packet::decode(&bytes).unwrap());
    }
    packets
}

fn assert_terminal_reason(error: RelayError, expected: &str) {
    let text = error.to_string();
    assert!(text.contains("melee session terminated"), "{text}");
    assert!(text.contains(expected), "reason missing {expected}: {text}");
    assert!(
        !text.contains("timeout"),
        "no silent timeout degradation: {text}"
    );
}

// ---- 2.1 显式入口、授席、角色与欢迎绑定 ----

#[test]
fn hello_assigns_seats_by_first_arrival_and_cli_label_is_irrelevant() {
    let mut harness = Harness::new(2, 90);
    // 反序登记：端点 11 先到获席 1，端点 10 后到获席 2。
    let first = harness.hello(11, Some(MELEE_MODE));
    let second = harness.hello(10, Some(MELEE_MODE));
    assert_eq!(parse_welcome(&first.payload).unwrap().0, 1);
    assert_eq!(parse_welcome(&second.payload).unwrap().0, 2);
    assert_eq!(harness.relay.lobby().players(), vec![1, 2]);
    assert_eq!(
        harness.relay.config().roles,
        vec![w3_net::melee::SeatRole::Human; 2]
    );
    // 同一 CLI 标签（包 sender=0）不参与席号，端点顺序才是唯一授席来源。
    assert_eq!(first.sender, 0);
    assert_eq!(second.sender, 0);
}

#[test]
fn mode_roles_are_frozen_and_illegal_counts_fail_explicitly() {
    assert!(
        MeleeRelay::with_deadline(LoopbackTransport::new(0, &LoopbackBus::shared()), 3, 2, 9)
            .is_err()
    );
    assert!(
        MeleeRelay::with_deadline(LoopbackTransport::new(0, &LoopbackBus::shared()), 255, 2, 9)
            .is_err()
    );
    let mut harness = Harness::new(1, 90);
    assert_eq!(harness.config.roles[1], w3_net::melee::SeatRole::Ai);
    assert_eq!(harness.config.ai_target(), Some(2));
    let welcome = harness.hello(10, Some(MELEE_MODE));
    let (_, _, descriptor) = w3_net::melee::parse_welcome_melee(&welcome.payload).unwrap();
    assert_eq!(descriptor, Some(harness.config.clone()));
}

#[test]
fn same_endpoint_relogin_keeps_seat_and_full_lobby_rejects_new_endpoint() {
    let mut harness = Harness::new(1, 90);
    let first = harness.hello(11, Some(MELEE_MODE));
    assert_eq!(parse_welcome(&first.payload).unwrap().0, 1);
    let relogin = harness.hello(11, Some(MELEE_MODE));
    assert_eq!(parse_welcome(&relogin.payload).unwrap().0, 1);
    assert_eq!(harness.relay.lobby().players(), vec![1]);
    // 满员新端被明确拒绝，不新增席、不重排。
    let hello = Packet::new(PacketKind::Hello, 0, 0, 0, payload_melee_hello(MELEE_MODE))
        .encode()
        .unwrap();
    harness
        .client(12)
        .send(&Endpoint::Loopback(0), &hello)
        .unwrap();
    harness.relay.poll().unwrap();
    let reject = drain(harness.client(12))
        .into_iter()
        .find(|packet| packet.kind == PacketKind::Reject)
        .expect("reject missing");
    assert_eq!(
        w3_net::packet::parse_reject(&reject.payload).unwrap(),
        "melee lobby full"
    );
    assert_eq!(harness.relay.lobby().players(), vec![1]);
}

#[test]
fn ordinary_hello_and_wrong_mode_are_rejected_by_melee_relay() {
    let mut harness = Harness::new(2, 90);
    let ordinary = Packet::new(PacketKind::Hello, 0, 0, 0, vec![])
        .encode()
        .unwrap();
    harness
        .client(10)
        .send(&Endpoint::Loopback(0), &ordinary)
        .unwrap();
    harness.relay.poll().unwrap();
    assert!(matches!(harness.relay.phase(), MeleePhase::Failed { .. }));
    assert_terminal_reason(harness.relay.poll().unwrap_err(), "ordinary hello rejected");

    let mut other = Harness::new(2, 90);
    let wrong = Packet::new(PacketKind::Hello, 0, 0, 0, payload_melee_hello(9))
        .encode()
        .unwrap();
    other
        .client(10)
        .send(&Endpoint::Loopback(0), &wrong)
        .unwrap();
    other.relay.poll().unwrap();
    assert_terminal_reason(other.relay.poll().unwrap_err(), "melee mode mismatch");
}

#[test]
fn non_melee_welcome_does_not_bind_and_ordinary_relay_path_is_unchanged() {
    // 普通 Relay 仍用空载荷 Hello + 无 Melee 描述的 Welcome。
    let bus = LoopbackBus::shared();
    let mut ordinary = crate::Relay::new(LoopbackTransport::new(0, &bus), 2, 2);
    let mut client = LoopbackTransport::new(10, &bus);
    let hello = Packet::new(PacketKind::Hello, 0, 0, 0, vec![])
        .encode()
        .unwrap();
    client.send(&Endpoint::Loopback(0), &hello).unwrap();
    ordinary.poll().unwrap();
    let welcome = drain(&mut client)
        .into_iter()
        .find(|packet| packet.kind == PacketKind::Welcome)
        .unwrap();
    assert_eq!(
        w3_net::melee::parse_welcome_melee(&welcome.payload)
            .unwrap()
            .2,
        None
    );
    assert_eq!(parse_welcome(&welcome.payload).unwrap().0, 1);
    assert_eq!(PROTOCOL_VERSION, 35);
    assert_eq!(MAGIC, *b"W3N1");
    assert_eq!(HEADER_LEN, 25);
    assert_eq!(PacketKind::Ready.tag(), 10);
}

// ---- 2.2 一致摘要、唯一封帧、乱序重传、期限与失配 ----

#[test]
fn ready_and_opening_out_of_order_seal_frame_zero_exactly_once() {
    let mut harness = Harness::new(2, 90);
    let endpoints = harness.register_all();
    let expected = harness.seal(&endpoints);
    assert_eq!(harness.relay.current_frame(), 1);
    assert_eq!(harness.relay.log().len(), 1);
    assert_eq!(harness.relay.log().from_frame(0), vec![expected.clone()]);
    assert_eq!(
        encode_commands(&expected.commands, &expected.gameplay).unwrap(),
        canonical_opening_batch(&expected.commands, &expected.gameplay).unwrap()
    );
    // 重复 Ready / 帧 0 与重复 Hello 不产生第二次封存或广播。
    let value = opening(&harness.config);
    harness.send_ready(endpoints[0], &harness.ready_claim(1, &value));
    harness.send_ready(endpoints[1], &harness.ready_claim(2, &value));
    harness.send_opening(endpoints[0], 1, &value.batch);
    let broadcast = drain(harness.client(endpoints[0]))
        .into_iter()
        .filter(|packet| packet.kind == PacketKind::Frame)
        .collect::<Vec<_>>();
    // 重复 Hello 只回 Welcome，不产生额外权威帧。
    harness.hello(endpoints[0], Some(MELEE_MODE));
    assert_eq!(harness.relay.log().len(), 1);
    assert_eq!(harness.relay.current_frame(), 1);
    assert_eq!(broadcast.len(), 1, "frame zero broadcast exactly once");
    assert_eq!(broadcast[0].frame, 0);
    let (commands, gameplay) = decode_commands(&broadcast[0].payload).unwrap();
    assert_eq!(commands, expected.commands);
    assert_eq!(gameplay, expected.gameplay);
}

#[test]
fn hello_welcome_ready_and_frame_zero_retransmissions_have_no_side_effects() {
    let mut harness = Harness::new(1, 90);
    // 首次 Hello 丢包后重发；Welcome 丢包后重发同端点 Hello 得回原席。
    harness.bus.borrow_mut().drop_next(1);
    let hello = Packet::new(PacketKind::Hello, 0, 0, 0, payload_melee_hello(MELEE_MODE))
        .encode()
        .unwrap();
    harness
        .client(10)
        .send(&Endpoint::Loopback(0), &hello)
        .unwrap();
    harness.relay.poll().unwrap();
    assert!(harness.relay.lobby().players().is_empty());
    harness
        .client(10)
        .send(&Endpoint::Loopback(0), &hello)
        .unwrap();
    harness.relay.poll().unwrap();
    let welcome = drain(harness.client(10))
        .into_iter()
        .find(|packet| packet.kind == PacketKind::Welcome)
        .unwrap();
    assert_eq!(parse_welcome(&welcome.payload).unwrap().0, 1);
    assert_eq!(harness.relay.accepted_readies(), Vec::<u8>::new());

    let value = opening(&harness.config);
    let claim = harness.ready_claim(1, &value);
    // Ready 丢包重传。
    harness.bus.borrow_mut().drop_next(1);
    harness.send_ready(10, &claim);
    assert_eq!(harness.relay.accepted_readies(), Vec::<u8>::new());
    harness.send_ready(10, &claim);
    assert_eq!(harness.relay.accepted_readies(), vec![1]);
    // 帧 0 丢包重传，随后等同重传幂等。
    harness.bus.borrow_mut().drop_next(1);
    harness.send_opening(10, 1, &value.batch);
    assert_eq!(harness.relay.phase(), &MeleePhase::Starting);
    harness.send_opening(10, 1, &value.batch);
    assert_eq!(harness.relay.phase(), &MeleePhase::Running);
    harness.send_opening(10, 1, &value.batch);
    assert_eq!(harness.relay.log().len(), 1);
    assert_eq!(harness.relay.log().from_frame(0)[0].frame, 0);
}

#[test]
fn startup_deadline_fails_without_empty_frame_padding() {
    let mut harness = Harness::new(2, 3);
    let endpoints = harness.register_all();
    let value = opening(&harness.config);
    harness.send_ready(endpoints[0], &harness.ready_claim(1, &value));
    harness.send_opening(endpoints[0], 1, &value.batch);
    for _ in 0..3 {
        if matches!(harness.relay.phase(), MeleePhase::Failed { .. }) {
            break;
        }
        let _ = harness.relay.tick();
    }
    assert!(matches!(harness.relay.phase(), MeleePhase::Failed { .. }));
    assert_terminal_reason(
        harness.relay.poll().unwrap_err(),
        "startup deadline reached",
    );
    assert_eq!(harness.relay.log().len(), 0, "no empty frame zero padding");
    assert_eq!(harness.relay.current_frame(), 0);
}

/// P26 / 2.3 / D4 形态② A-B 对照：资产装配窗口只消耗认证时钟 tick，
/// 不驱动 30 Hz 累加器、不补帧或空补；「Hello 先于装配」配合可配置长档
/// 期限可完成握手，「装配先于 Hello」在短档期限到达时验红。
#[test]
fn hello_before_assembly_vs_assembly_before_hello_ab() {
    const ASSEMBLY_TICKS: u64 = 10;
    const SHORT_DEADLINE: u64 = 3;
    const LONG_DEADLINE: u64 = 30;

    // 正式态 A：Hello 先于装配，长档期限容纳完整装配窗口。
    let mut formal = Harness::new(2, LONG_DEADLINE);
    let endpoints = formal.register_all();
    for _ in 0..ASSEMBLY_TICKS {
        formal.relay.tick().unwrap();
    }
    assert_eq!(
        formal.relay.log().len(),
        0,
        "no frame padding during assembly"
    );
    assert_eq!(formal.relay.current_frame(), 0);
    let expected = formal.seal(&endpoints);
    assert_eq!(formal.relay.log().from_frame(0), vec![expected.clone()]);
    assert_eq!(formal.relay.current_frame(), 1);

    // 正式态 A + 短档：期限仍只给失败上界，不因 Hello 提前而静默延长。
    let mut short = Harness::new(2, SHORT_DEADLINE);
    short.register_all();
    for _ in 0..ASSEMBLY_TICKS {
        if matches!(short.relay.phase(), MeleePhase::Failed { .. }) {
            break;
        }
        let _ = short.relay.tick();
    }
    assert!(matches!(short.relay.phase(), MeleePhase::Failed { .. }));
    assert_terminal_reason(short.relay.poll().unwrap_err(), "startup deadline reached");
    assert_eq!(short.relay.log().len(), 0);

    // 缺陷态 B：装配先于 Hello，短档期限先到达，无法完成握手且验红。
    let mut defect = Harness::new(2, SHORT_DEADLINE);
    for _ in 0..ASSEMBLY_TICKS {
        if matches!(defect.relay.phase(), MeleePhase::Failed { .. }) {
            break;
        }
        let _ = defect.relay.tick();
    }
    assert!(matches!(defect.relay.phase(), MeleePhase::Failed { .. }));
    assert_terminal_reason(defect.relay.poll().unwrap_err(), "startup deadline reached");
    assert!(
        defect.relay.lobby().players().is_empty(),
        "no hello registered"
    );
    assert_eq!(defect.relay.log().len(), 0, "no empty frame zero padding");
    assert_eq!(defect.relay.current_frame(), 0);

    // 对照：同为装配先行但给足期限时，帧 0 批与正式态逐字节一致。
    let mut long_defect = Harness::new(2, LONG_DEADLINE);
    for _ in 0..ASSEMBLY_TICKS {
        long_defect.relay.tick().unwrap();
    }
    let endpoints = long_defect.register_all();
    let other = long_defect.seal(&endpoints);
    assert_eq!(
        other, expected,
        "order does not change the authoritative batch"
    );
    assert_eq!(long_defect.relay.log().len(), 1);
    assert_eq!(long_defect.relay.current_frame(), 1);
}

#[test]
fn opening_mismatches_fail_explicitly_and_never_seal() {
    let cases = ["defs", "content", "seed", "seats", "batch", "mode"];
    for case in cases {
        let mut harness = Harness::new(2, 90);
        let endpoints = harness.register_all();
        let base = opening(&harness.config);
        let mut wrong = base.clone();
        match case {
            "defs" => wrong.defs_hash ^= 1,
            "content" => wrong.content_hash ^= 1,
            "seed" => wrong.seed += 1,
            "seats" => wrong.config.seats = vec![1, 2, 3],
            "batch" => wrong.batch = canonical_opening_batch(&[spawn(0, 1, 1)], &[]).unwrap(),
            "mode" => wrong.config.mode = 9,
            _ => unreachable!(),
        }
        // 席位 2 的 Ready 与席 1 的摘要不同源，或非法摘要 / 模式被拒绝。
        let one = harness.ready_claim(1, &base);
        harness.send_ready(endpoints[0], &one);
        harness.send_opening(endpoints[0], 1, &base.batch);
        let two = ReadyClaim {
            player_id: 2,
            opening: wrong.clone(),
            digest: wrong.digest(),
        };
        if case == "seats" || case == "mode" {
            // 非法描述符在 payload_ready 编码时即明确失败。
            assert!(payload_ready(&two).is_err(), "case={case}");
        } else {
            harness.send_ready(endpoints[1], &two);
            assert!(
                matches!(harness.relay.phase(), MeleePhase::Failed { .. }),
                "case={case} must fail"
            );
            assert_eq!(harness.relay.log().len(), 0, "case={case}");
        }
    }
}

#[test]
fn conflicting_ready_and_candidate_do_not_overwrite_accepted_values() {
    let mut harness = Harness::new(2, 90);
    let endpoints = harness.register_all();
    let base = opening(&harness.config);
    harness.send_ready(endpoints[0], &harness.ready_claim(1, &base));
    let mut other = base.clone();
    other.seed += 1;
    let conflicting = ReadyClaim {
        player_id: 1,
        opening: other.clone(),
        digest: other.digest(),
    };
    harness.send_ready(endpoints[0], &conflicting);
    assert!(matches!(harness.relay.phase(), MeleePhase::Failed { .. }));
    assert_terminal_reason(harness.relay.poll().unwrap_err(), "ready conflict");

    // 冲突开局候选不覆盖已接受候选。
    let mut second = Harness::new(1, 90);
    let endpoints = second.register_all();
    let value = opening(&second.config);
    second.send_opening(endpoints[0], 1, &value.batch);
    assert!(second.relay.has_opening_candidate());
    let different = canonical_opening_batch(&[spawn(0, 1, 9)], &[set_ai(0, 2, 1, true)]).unwrap();
    second.send_opening(endpoints[0], 1, &different);
    assert!(matches!(second.relay.phase(), MeleePhase::Failed { .. }));
    assert_eq!(second.relay.log().len(), 0);
}

#[test]
fn opening_only_from_seat_one_registered_original_endpoint_and_budget_checked() {
    let mut harness = Harness::new(2, 90);
    let endpoints = harness.register_all();
    let value = opening(&harness.config);
    // 席 2 端点经 submit_input 上行帧 0 被拒绝。
    harness.send_opening(endpoints[1], 2, &value.batch);
    assert!(matches!(harness.relay.phase(), MeleePhase::Failed { .. }));
    assert_terminal_reason(harness.relay.poll().unwrap_err(), "seat one only");

    // 客户端发送前与 Relay 封存前均检查实际 UDP 单包预算，不分片。
    let mut client_harness = Harness::new(1, 90);
    let endpoints = client_harness.register_all();
    let oversized = vec![noop(0, 1, 1); w3_net::melee::MAX_OPENING_PAYLOAD];
    assert!(canonical_opening_batch(&oversized, &[]).is_err());
    let huge = vec![0xab; w3_net::melee::MAX_OPENING_PAYLOAD + 1];
    client_harness.send_opening(endpoints[0], 1, &huge);
    assert!(matches!(
        client_harness.relay.phase(),
        MeleePhase::Failed { .. }
    ));
    assert_terminal_reason(
        client_harness.relay.poll().unwrap_err(),
        "opening batch budget failed",
    );
    assert_eq!(client_harness.relay.log().len(), 0);
}

/// P26 / 2.2：把静态摆放 `Spawn` 全量塞回帧 0 批（真实量级 > 预算），
/// 客户端 canonical 检查与 Relay 封存前 `check_single_packet_budget` 均以
/// 英文明确失败；不追加分片协议、不空补、不产生帧 0。
#[test]
fn static_spawns_pushed_back_into_batch_fail_at_single_packet_budget() {
    let mut harness = Harness::new(2, 90);
    let endpoints = harness.register_all();
    let value = opening(&harness.config);
    harness.send_ready(endpoints[0], &harness.ready_claim(1, &value));
    let (mut commands, gameplay) = opening_commands(&harness.config);
    for sequence in 3..=109u32 {
        commands.push(spawn(0, 1, sequence));
    }
    assert!(canonical_opening_batch(&commands, &gameplay).is_err());
    let static_batch = encode_commands(&commands, &gameplay).unwrap();
    assert!(static_batch.len() > w3_net::melee::MAX_OPENING_PAYLOAD);
    let error = check_single_packet_budget(static_batch.len()).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("opening batch exceeds udp budget")
    );
    harness.send_opening(endpoints[0], 1, &static_batch);
    assert!(matches!(harness.relay.phase(), MeleePhase::Failed { .. }));
    assert_terminal_reason(
        harness.relay.poll().unwrap_err(),
        "opening batch budget failed",
    );
    assert_eq!(harness.relay.log().len(), 0, "no empty frame zero padding");
    assert_eq!(harness.relay.current_frame(), 0);
    assert!(!harness.relay.has_opening_candidate());
    assert_eq!(PacketKind::from_tag(11), None, "no fragmentation kind");
}

/// P26 / 2.2：少量静态摆放 `Spawn` 混入批（仍装得下单包）时，规范批字节与
/// Ready 摘要失配，封存以英文明确失败，合法候选不被改写。
#[test]
fn small_static_spawn_injection_diverges_from_ready_summary() {
    let mut harness = Harness::new(2, 90);
    let endpoints = harness.register_all();
    let value = opening(&harness.config);
    harness.send_ready(endpoints[0], &harness.ready_claim(1, &value));
    harness.send_ready(endpoints[1], &harness.ready_claim(2, &value));
    let (mut commands, gameplay) = opening_commands(&harness.config);
    commands.push(spawn(0, w3_core::NEUTRAL_OWNER, 77));
    let polluted = canonical_opening_batch(&commands, &gameplay).unwrap();
    assert_ne!(polluted, value.batch);
    harness.send_opening(endpoints[0], 1, &polluted);
    assert!(matches!(harness.relay.phase(), MeleePhase::Failed { .. }));
    assert_terminal_reason(
        harness.relay.poll().unwrap_err(),
        "opening batch does not match ready summary",
    );
    assert_eq!(harness.relay.log().len(), 0);
    assert_eq!(harness.relay.current_frame(), 0);
}

/// P26 / 2.2：收缩后的接纳范围挡住障碍 / 安装类命令，仍只由席 1 上行。
#[test]
fn narrowed_opening_batch_rejects_obstacles_and_installation_control() {
    let obstacle = Command::new(
        Frame::new(0),
        1,
        3,
        CommandKind::SetObstacle {
            id: 9,
            x: -1,
            y: 2,
            w: 3,
            h: 4,
        },
    );
    let wave = GameplayCommand::new(
        Frame::new(0),
        1,
        2,
        GameplayCommandKind::SpawnWave { id: 1, period: 2 },
    );
    for case in ["obstacle", "installation"] {
        let mut harness = Harness::new(1, 90);
        let endpoints = harness.register_all();
        let (mut commands, gameplay) = opening_commands(&harness.config);
        let mut play = gameplay;
        if case == "obstacle" {
            commands.push(obstacle.clone());
        } else {
            play.push(wave.clone());
        }
        let batch = canonical_opening_batch(&commands, &play).unwrap();
        assert!(w3_net::melee::validate_opening_batch(&batch, &harness.config).is_err());
        harness.send_opening(endpoints[0], 1, &batch);
        assert!(matches!(harness.relay.phase(), MeleePhase::Failed { .. }));
        assert_terminal_reason(
            harness.relay.poll().unwrap_err(),
            "opening batch validation failed",
        );
        assert_eq!(harness.relay.log().len(), 0);
    }
}

/// P26 / 2.2：派生身份不一致（只改 defs / content / seed 之一）时 Ready
/// 摘要失配，在帧 0 前以英文明确失败；FNV-1a 只作同源一致性检查。
#[test]
fn derived_identity_divergence_fails_before_frame_zero() {
    let cases = ["defs", "content", "seed"];
    for case in cases {
        let mut harness = Harness::new(2, 90);
        let endpoints = harness.register_all();
        let base = opening(&harness.config);
        let mut variant = base.clone();
        match case {
            "defs" => variant.defs_hash ^= 1,
            "content" => variant.content_hash ^= 1,
            "seed" => variant.seed += 1,
            _ => unreachable!(),
        }
        let world_identity = 0x1234_5678;
        assert_ne!(
            w3_core::static_placement_identity(
                base.defs_hash,
                base.content_hash,
                base.seed,
                world_identity
            ),
            w3_core::static_placement_identity(
                variant.defs_hash,
                variant.content_hash,
                variant.seed,
                world_identity
            ),
            "case={case} derived identity must diverge"
        );
        harness.send_ready(endpoints[0], &harness.ready_claim(1, &base));
        harness.send_opening(endpoints[0], 1, &base.batch);
        let claim = ReadyClaim {
            player_id: 2,
            opening: variant.clone(),
            digest: variant.digest(),
        };
        harness.send_ready(endpoints[1], &claim);
        assert!(matches!(harness.relay.phase(), MeleePhase::Failed { .. }));
        assert_terminal_reason(
            harness.relay.poll().unwrap_err(),
            "opening summary mismatch",
        );
        assert_eq!(harness.relay.log().len(), 0, "case={case}");
    }
}

#[test]
fn opening_batch_rejects_regular_operations_and_illegal_roles() {
    let mut harness = Harness::new(1, 90);
    let endpoints = harness.register_all();
    let value = opening(&harness.config);
    harness.send_ready(endpoints[0], &harness.ready_claim(1, &value));
    // 常规操作混入开局批。
    let bad = canonical_opening_batch(&[noop(0, 1, 1)], &[set_ai(0, 2, 1, true)]).unwrap();
    harness.send_opening(endpoints[0], 1, &bad);
    assert!(matches!(harness.relay.phase(), MeleePhase::Failed { .. }));
    assert_terminal_reason(
        harness.relay.poll().unwrap_err(),
        "opening batch validation failed",
    );
    assert_eq!(harness.relay.log().len(), 0);
}

// ---- 2.3 运行期分帧收集、去重、冲突与越界 ----

#[test]
fn runtime_merges_independent_commands_before_deadline_without_early_close() {
    let mut harness = Harness::new(2, 90);
    let endpoints = harness.register_all();
    harness.seal(&endpoints);
    let current = harness.relay.current_frame();
    assert_eq!(current, 1);
    // 未来帧先到、同席独立包、双端输入与等同重传。
    harness.send_runtime(
        endpoints[1],
        2,
        current + 1,
        &[noop(current + 1, 2, 7)],
        &[],
    );
    harness.send_runtime(endpoints[0], 1, current, &[noop(current, 1, 1)], &[]);
    harness.send_runtime(
        endpoints[0],
        1,
        current,
        &[noop(current, 1, 2), noop(current, 1, 3)],
        &[],
    );
    harness.send_runtime(endpoints[1], 2, current, &[noop(current, 2, 4)], &[]);
    harness.send_runtime(endpoints[0], 1, current, &[noop(current, 1, 2)], &[]);
    assert_eq!(harness.relay.runtime_command_count(current), 4);
    assert_eq!(harness.relay.runtime_command_count(current + 1), 1);
    // 截止前不因「各端点各来一包」提前封帧。
    harness.relay.tick().unwrap();
    assert_eq!(harness.relay.current_frame(), current);
    assert_eq!(harness.relay.log().len(), 1);
    harness.relay.tick().unwrap();
    assert_eq!(harness.relay.current_frame(), current + 1);
    let closed = harness.relay.log().from_frame(current);
    assert_eq!(closed.len(), 1);
    assert_eq!(closed[0].commands.len(), 4);
    let keys: Vec<_> = closed[0]
        .commands
        .iter()
        .map(|command| (command.player_id, command.sequence))
        .collect();
    assert_eq!(keys, vec![(1, 1), (1, 2), (1, 3), (2, 4)]);
    // 下一帧仍持有先到的独立命令，不被挪帧 / 覆盖。
    assert_eq!(harness.relay.runtime_command_count(current + 1), 1);
}

#[test]
fn runtime_conflict_same_key_different_content_is_rejected() {
    let mut harness = Harness::new(2, 90);
    let endpoints = harness.register_all();
    harness.seal(&endpoints);
    let frame = harness.relay.current_frame();
    harness.send_runtime(endpoints[0], 1, frame, &[noop(frame, 1, 1)], &[]);
    let conflict = Command::new(
        Frame::new(frame),
        1,
        1,
        CommandKind::Stop {
            entity: w3_core::EntityId::new(3).unwrap(),
        },
    );
    harness.send_runtime(endpoints[0], 1, frame, &[conflict], &[]);
    assert!(matches!(harness.relay.phase(), MeleePhase::Failed { .. }));
    assert_terminal_reason(
        harness.relay.poll().unwrap_err(),
        "runtime command conflict",
    );
    assert_eq!(harness.relay.runtime_command_count(frame), 1);
    assert_eq!(harness.relay.log().len(), 1);
}

#[test]
fn runtime_rejects_wrong_endpoint_sender_seat_frame_and_system_control() {
    let cases = ["sender", "seat", "frame", "control", "ai_seat"];
    for case in cases {
        let mut harness = Harness::new(2, 90);
        let endpoints = harness.register_all();
        harness.seal(&endpoints);
        let frame = harness.relay.current_frame();
        match case {
            "sender" => harness.send_runtime(endpoints[0], 2, frame, &[noop(frame, 1, 1)], &[]),
            "seat" => harness.send_runtime(endpoints[0], 1, frame, &[noop(frame, 2, 1)], &[]),
            "frame" => harness.send_runtime(endpoints[0], 1, frame, &[noop(frame + 1, 1, 1)], &[]),
            "control" => {
                harness.send_runtime(endpoints[0], 1, frame, &[], &[set_ai(frame, 2, 1, true)])
            }
            "ai_seat" => {
                // AI 席身份在双真人配置里也不是合法真人端。
                let mut one = Harness::new(1, 90);
                let ids = one.register_all();
                one.seal(&ids);
                let f = one.relay.current_frame();
                let packet = Packet::new(
                    PacketKind::Input,
                    2,
                    0,
                    f,
                    encode_commands(&[noop(f, 2, 1)], &[]).unwrap(),
                )
                .encode()
                .unwrap();
                one.client(77)
                    .send(&Endpoint::Loopback(0), &packet)
                    .unwrap();
                one.relay.poll().unwrap();
                assert_eq!(one.relay.runtime_command_count(f), 0);
                continue;
            }
            _ => unreachable!(),
        }
        let failed = matches!(harness.relay.phase(), MeleePhase::Failed { .. })
            || harness.relay.runtime_command_count(frame) == 0;
        assert!(failed, "case={case} must not enter authoritative batch");
        assert_eq!(harness.relay.log().len(), 1, "case={case}");
    }
}

#[test]
fn future_runtime_packets_beyond_window_are_rejected() {
    let mut harness = Harness::new(2, 90);
    let endpoints = harness.register_all();
    harness.seal(&endpoints);
    let frame = harness.relay.current_frame();
    // 先清空握手阶段遗留 ACK，只观测未来包的处理结果。
    let _ = drain(harness.client(endpoints[0]));
    // 超出有界窗口（当前与下一帧）的未来包继续明确拒绝。
    let packet = Packet::new(
        PacketKind::Input,
        1,
        0,
        frame + 3,
        encode_commands(&[noop(frame + 3, 1, 1)], &[]).unwrap(),
    )
    .encode()
    .unwrap();
    harness
        .client(endpoints[0])
        .send(&Endpoint::Loopback(0), &packet)
        .unwrap();
    harness.relay.poll().unwrap();
    assert_eq!(harness.relay.phase(), &MeleePhase::Running);
    assert_eq!(harness.relay.current_frame(), frame);
    assert_eq!(harness.relay.runtime_command_count(frame + 3), 0);
    assert_eq!(harness.relay.log().len(), 1);
    let acks = drain(harness.client(endpoints[0]))
        .into_iter()
        .filter(|packet| packet.kind == PacketKind::Ack)
        .count();
    assert_eq!(acks, 0, "future frame must not be acknowledged");
}

#[test]
fn late_train_peasant_runtime_input_is_clamped_to_current_frame() {
    let mut harness = Harness::new(2, 90);
    let endpoints = harness.register_all();
    harness.seal(&endpoints);
    // 关闭帧 1，当前收集帧为 2；模拟 llvmpipe 掉帧后训练农民的迟到包。
    harness.relay.tick().unwrap();
    harness.relay.tick().unwrap();
    let current = harness.relay.current_frame();
    assert_eq!(current, 2);
    let late_frame = current - 1;
    let producer = EntityId::new(1).unwrap();
    let unit_def: DefId = 1_580_513_971;
    let train = GameplayCommand::new(
        Frame::new(late_frame),
        1,
        7,
        GameplayCommandKind::Train {
            producer,
            unit_def,
            is_building: false,
        },
    );
    // 反向验证元断言：旧拒绝判据在该包上为真，恢复旧逻辑则下列入队断言必失败。
    assert!(
        late_frame < current,
        "legacy reject predicate must match this late packet"
    );
    let _ = drain(harness.client(endpoints[0]));
    harness.send_runtime(endpoints[0], 1, late_frame, &[], &[train]);
    assert_eq!(harness.relay.phase(), &MeleePhase::Running);
    assert_eq!(
        harness.relay.current_frame(),
        current,
        "clamping must not shift frame sequence"
    );
    assert_eq!(harness.relay.runtime_command_count(late_frame), 0);
    assert_eq!(harness.relay.runtime_command_count(current), 1);

    let ack = drain(harness.client(endpoints[0]))
        .into_iter()
        .find(|packet| packet.kind == PacketKind::Ack)
        .expect("ack missing for clamped late input");
    assert_eq!(ack.frame, current, "ack must use unified current frame");
    assert_eq!(parse_ack(&ack.payload).unwrap(), 0);

    harness.relay.tick().unwrap();
    harness.relay.tick().unwrap();
    assert_eq!(harness.relay.current_frame(), current + 1);
    let logged = harness.relay.log().from_frame(current);
    assert_eq!(logged.len(), 1);
    assert_eq!(logged[0].frame, current);
    assert_eq!(logged[0].gameplay.len(), 1);
    assert_eq!(
        logged[0].gameplay[0].execute_frame,
        Frame::new(current),
        "decoded command execute_frame must be remapped"
    );
    assert_eq!(
        logged[0].gameplay[0].kind,
        GameplayCommandKind::Train {
            producer,
            unit_def,
            is_building: false,
        }
    );
    let broadcasts = endpoints
        .iter()
        .map(|&id| {
            drain(harness.client(id))
                .into_iter()
                .find(|packet| packet.kind == PacketKind::Frame && packet.frame == current)
                .expect("clamped frame broadcast missing")
        })
        .collect::<Vec<_>>();
    assert_eq!(broadcasts[0].payload, broadcasts[1].payload);
    let (commands, gameplay) = decode_commands(&broadcasts[0].payload).unwrap();
    assert!(commands.is_empty());
    assert_eq!(gameplay.len(), 1);
    assert_eq!(gameplay[0].execute_frame, Frame::new(current));
}

// ---- 2.4 同端点恢复、游标与缺陷态反向验证 ----

#[test]
fn resync_replays_from_first_unapplied_frame_and_validates_original_endpoint() {
    let mut harness = Harness::new(2, 90);
    let endpoints = harness.register_all();
    harness.seal(&endpoints);
    // 关闭帧 1 / 2，命令日志有连续三帧。
    for _ in 0..4 {
        harness.relay.tick().unwrap();
    }
    assert_eq!(harness.relay.log().len(), 3);
    let request = Packet::new(
        PacketKind::ResyncRequest,
        1,
        0,
        0,
        payload_resync_request(1, 1),
    )
    .encode()
    .unwrap();
    harness
        .client(endpoints[0])
        .send(&Endpoint::Loopback(0), &request)
        .unwrap();
    harness.relay.poll().unwrap();
    let replay = drain(harness.client(endpoints[0]))
        .into_iter()
        .find(|packet| packet.kind == PacketKind::ResyncReplay)
        .expect("resync replay missing");
    let frames = w3_net::packet::parse_resync_replay(&replay.payload).unwrap();
    assert_eq!(
        frames.iter().map(|frame| frame.frame).collect::<Vec<_>>(),
        vec![1, 2]
    );
    assert_eq!(frames, harness.relay.log().from_frame(1));
    // 不按当前广播帧重新定位：请求帧 0 仍从 0 起。
    let request0 = Packet::new(
        PacketKind::ResyncRequest,
        1,
        0,
        0,
        payload_resync_request(1, 0),
    )
    .encode()
    .unwrap();
    harness
        .client(endpoints[0])
        .send(&Endpoint::Loopback(0), &request0)
        .unwrap();
    harness.relay.poll().unwrap();
    let replay0 = drain(harness.client(endpoints[0]))
        .into_iter()
        .find(|packet| packet.kind == PacketKind::ResyncReplay)
        .unwrap();
    assert_eq!(
        w3_net::packet::parse_resync_replay(&replay0.payload)
            .unwrap()
            .iter()
            .map(|frame| frame.frame)
            .collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
}

#[test]
fn resync_rejects_foreign_endpoint_and_mismatched_requested_seat() {
    let mut harness = Harness::new(2, 90);
    let endpoints = harness.register_all();
    harness.seal(&endpoints);
    let request = Packet::new(
        PacketKind::ResyncRequest,
        2,
        0,
        0,
        payload_resync_request(1, 0),
    )
    .encode()
    .unwrap();
    harness
        .client(77)
        .send(&Endpoint::Loopback(0), &request)
        .unwrap();
    harness.relay.poll().unwrap();
    assert_terminal_reason(
        harness.relay.poll().unwrap_err(),
        "resync from unregistered original endpoint",
    );

    let mut other = Harness::new(2, 90);
    let endpoints = other.register_all();
    other.seal(&endpoints);
    let request = Packet::new(
        PacketKind::ResyncRequest,
        1,
        0,
        0,
        payload_resync_request(2, 0),
    )
    .encode()
    .unwrap();
    other
        .client(endpoints[0])
        .send(&Endpoint::Loopback(0), &request)
        .unwrap();
    other.relay.poll().unwrap();
    assert_terminal_reason(other.relay.poll().unwrap_err(), "resync seat mismatch");
}

/// 形态① 反向验证：在同一测试内构造「旧按人覆盖 / 不看包帧」缺陷态夹具，
/// 证明旧实现必失败、新生产路径必通过；防止退化回旧行为。
#[test]
fn legacy_per_player_overwrite_and_ignored_packet_frame_must_fail() {
    // 缺陷态 A：同席独立包按人覆盖（取最后一次），且不检查包帧。
    fn legacy_collect(packets: &[(u8, u64, Vec<Command>)]) -> Vec<Command> {
        let mut by_player: BTreeMap<u8, Vec<Command>> = BTreeMap::new();
        for (player, _packet_frame, commands) in packets {
            by_player.insert(*player, commands.clone());
        }
        by_player.into_values().flatten().collect()
    }
    let frame = 1u64;
    let packets = vec![
        (1, frame, vec![noop(frame, 1, 1)]),
        (1, frame, vec![noop(frame, 1, 2), noop(frame, 1, 3)]),
        (2, frame, vec![noop(frame, 2, 4)]),
        (1, frame + 1, vec![noop(frame + 1, 1, 9)]),
    ];
    let legacy = legacy_collect(&packets);
    // 元断言：旧实现丢掉独立命令且把未来帧命令混进当前帧。
    assert_eq!(
        legacy.len(),
        2,
        "legacy overwrite loses independent commands"
    );
    assert!(
        legacy
            .iter()
            .any(|command| command.execute_frame.value() == frame + 1),
        "legacy path ignores packet frame"
    );
    assert!(
        !legacy.iter().any(|command| command.sequence == 1),
        "legacy path must fail the production invariant"
    );

    // 正式态：生产 MeleeRelay 合并独立命令、按包帧分窗口、拒绝错帧。
    let mut harness = Harness::new(2, 90);
    let endpoints = harness.register_all();
    harness.seal(&endpoints);
    harness.send_runtime(endpoints[0], 1, frame, &[noop(frame, 1, 1)], &[]);
    harness.send_runtime(
        endpoints[0],
        1,
        frame,
        &[noop(frame, 1, 2), noop(frame, 1, 3)],
        &[],
    );
    harness.send_runtime(endpoints[1], 2, frame, &[noop(frame, 2, 4)], &[]);
    harness.send_runtime(endpoints[1], 2, frame + 1, &[noop(frame + 1, 2, 9)], &[]);
    assert_eq!(harness.relay.runtime_command_count(frame), 4);
    assert_eq!(harness.relay.runtime_command_count(frame + 1), 1);
    harness.relay.tick().unwrap();
    harness.relay.tick().unwrap();
    let closed = harness.relay.log().from_frame(frame)[0].clone();
    assert_eq!(closed.commands.len(), 4);
    assert!(
        closed
            .commands
            .iter()
            .all(|command| command.execute_frame.value() == frame),
        "production path checks every command execute_frame against packet frame"
    );
    assert!(closed.commands.iter().any(|command| command.sequence == 1));
}

/// 形态① 反向验证：旧「取出即提交游标 / 注册即起帧 / 每次 Welcome rebase」
/// 夹具必失败，生产路径须按成功应用帧恢复且只在开局门满足时封帧 0。
#[test]
fn legacy_pop_commits_and_registration_starts_frames_must_fail() {
    fn legacy_cursor(popped: &[u64]) -> u64 {
        // 旧实现：pop 成功即推进游标，不看 apply_frame 结果。
        popped.iter().copied().max().unwrap_or(0).saturating_add(1)
    }
    assert_eq!(legacy_cursor(&[0, 1]), 2, "legacy cursor advances on pop");
    let mut controller = w3_net::ReconnectController::new(w3_net::SessionCursor::new(1, 0));
    // 正式态：只有 commit（成功应用）推进游标。
    controller.commit(0);
    assert_eq!(controller.cursor().next_frame, 1);
    assert_eq!(
        controller
            .plan_replay(&[FrameCommands {
                frame: 0,
                commands: vec![],
                gameplay: vec![]
            }])
            .len(),
        0,
        "already applied frame must not replay"
    );
    assert_ne!(
        legacy_cursor(&[0, 1]),
        controller.cursor().next_frame,
        "legacy early commit must fail the production invariant"
    );

    // 注册齐但不给 Ready / 帧 0 批：绝不因收齐人数或广播节拍起帧。
    let mut harness = Harness::new(2, 90);
    harness.register_all();
    for _ in 0..4 {
        harness.relay.tick().unwrap();
    }
    assert_eq!(harness.relay.log().len(), 0);
    assert_eq!(harness.relay.current_frame(), 0);
    assert_eq!(harness.relay.phase(), &MeleePhase::Starting);
}

// ---- 2.5 canonical / 版本 / desync 边界 ----

#[test]
fn control_payloads_are_canonical_and_unknown_fields_are_dropped() {
    let config = MeleeConfig::new(2).unwrap();
    let claim = ReadyClaim::new(1, opening(&config)).unwrap();
    let bytes = payload_ready(&claim).unwrap();
    assert_eq!(bytes, payload_ready(&claim).unwrap());
    let decoded = w3_net::melee::parse_ready(&bytes).unwrap();
    assert_eq!(decoded, claim);
    assert_eq!(
        payload_ready(&decoded).unwrap(),
        bytes,
        "decode -> encode canonical"
    );
    // unknown field（tag 100，varint）被 prost 丢弃，不存储、不回显。
    let mut with_unknown = bytes.clone();
    with_unknown.extend_from_slice(&[0xa0, 0x06, 0x7f]);
    let dropped = w3_net::melee::parse_ready(&with_unknown).unwrap();
    assert_eq!(payload_ready(&dropped).unwrap(), bytes);
    let hello = payload_melee_hello(MELEE_MODE);
    assert_eq!(hello, payload_melee_hello(MELEE_MODE));
    assert_eq!(fnv1a64(b"abc"), fnv1a64(b"abc"));
    assert_ne!(fnv1a64(b"abc"), fnv1a64(b"abd"));
    let welcome = payload_welcome_melee(2, 0, &config).unwrap();
    assert_eq!(welcome, payload_welcome_melee(2, 0, &config).unwrap());
}

#[test]
fn version_mismatch_is_rejected_in_both_directions() {
    // 旧客户端 → 新 Relay：伪装旧 v34 的 Melee Hello，按版本回 Reject 前不解码载荷。
    let mut harness = Harness::new(2, 90);
    let mut stale = Packet::new(PacketKind::Hello, 0, 0, 0, payload_melee_hello(MELEE_MODE))
        .encode()
        .unwrap();
    stale[4] = PROTOCOL_VERSION - 1;
    harness
        .client(10)
        .send(&Endpoint::Loopback(0), &stale)
        .unwrap();
    harness.relay.poll().unwrap();
    let reject = drain(harness.client(10))
        .into_iter()
        .find(|packet| packet.kind == PacketKind::Reject)
        .unwrap();
    assert_eq!(
        w3_net::packet::parse_reject(&reject.payload).unwrap(),
        "protocol version mismatch"
    );
    assert!(harness.relay.lobby().players().is_empty());
    assert!(harness.relay.log().is_empty());

    // 新客户端 → 旧 Relay：旧版 Welcome 的头版本字节为 34，客户端解码明确拒绝。
    // 直接构造 version=34 的旧 Welcome；encode 会正确覆盖校验和，
    // 保证触发的是「版本不匹配」而不是校验失败。
    let mut old_welcome = Packet::new(PacketKind::Welcome, 0, 0, 0, payload_welcome(1, 0));
    old_welcome.version = PROTOCOL_VERSION - 1;
    let old_welcome = old_welcome.encode().unwrap();
    match Packet::decode(&old_welcome) {
        Err(NetError::VersionMismatch { expected, found }) => {
            assert_eq!(expected, PROTOCOL_VERSION);
            assert_eq!(expected, 35);
            assert_eq!(found, 34);
        }
        other => panic!("old relay welcome must be rejected: {other:?}"),
    }
}

/// P26：旧 v18 输入包触达 v19 Melee Relay 端点时按公共封套规则回 Reject，
/// 不按本版业务 schema 解释旧命令、不注册、不写日志、不封帧 0。
#[test]
fn stale_input_version_is_rejected_by_melee_endpoint() {
    let mut harness = Harness::new(2, 90);
    let endpoints = harness.register_all();
    let value = opening(&harness.config);
    harness.send_ready(endpoints[0], &harness.ready_claim(1, &value));
    let mut stale = Packet::new(PacketKind::Input, 1, 0, 0, value.batch.clone())
        .encode()
        .unwrap();
    stale[4] = 18;
    harness
        .client(endpoints[0])
        .send(&Endpoint::Loopback(0), &stale)
        .unwrap();
    harness.relay.poll().unwrap();
    let reject = drain(harness.client(endpoints[0]))
        .into_iter()
        .find(|packet| packet.kind == PacketKind::Reject)
        .expect("version reject missing");
    assert_eq!(
        w3_net::packet::parse_reject(&reject.payload).unwrap(),
        "protocol version mismatch"
    );
    assert_eq!(harness.relay.phase(), &MeleePhase::Starting);
    assert!(!harness.relay.has_opening_candidate());
    assert!(harness.relay.log().is_empty());
}

#[test]
fn injected_desync_is_detected_by_checksum_exchange() {
    let mut local = w3_net::ChecksumExchange::new();
    let remote = w3_net::ChecksumExchange::new();
    local.record_local(3, 0xaaa);
    let error = local
        .record_remote(w3_net::FrameChecksum::new(3, 0xbbb))
        .unwrap_err();
    assert!(matches!(error, NetError::Desync { frame: 3, .. }));
    assert!(local.has_desync());
    assert!(!remote.has_desync());
}
