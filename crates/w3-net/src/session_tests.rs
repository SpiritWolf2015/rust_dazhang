//! `ClientSession` 的 v18 应用游标 / Melee 绑定回归。

use super::*;
use crate::melee::{MELEE_MODE, MeleeConfig, payload_welcome_melee};
use crate::transport::{Endpoint, LoopbackBus, LoopbackTransport};
use w3_core::{CommandKind, Frame};

fn commands(frame: u64, player: u8, sequence: u32) -> Command {
    Command::new(Frame::new(frame), player, sequence, CommandKind::Noop)
}

fn frame_commands(frame: u64) -> FrameCommands {
    FrameCommands {
        frame,
        commands: vec![commands(frame, 1, frame as u32 + 1)],
        gameplay: vec![],
    }
}

fn bus_pair() -> (
    crate::transport::SharedBus,
    LoopbackTransport,
    LoopbackTransport,
) {
    let bus = LoopbackBus::shared();
    let relay = LoopbackTransport::new(0, &bus);
    let client = LoopbackTransport::new(1, &bus);
    (bus, relay, client)
}

fn send_frame(relay: &mut LoopbackTransport, client_id: u8, frame: FrameCommands) -> Vec<u8> {
    let packet = Packet::new(
        PacketKind::Frame,
        0,
        frame.frame as u32 + 100,
        frame.frame,
        encode_commands(&frame.commands, &frame.gameplay).unwrap(),
    );
    let bytes = packet.encode().unwrap();
    relay.send(&Endpoint::Loopback(client_id), &bytes).unwrap();
    bytes
}

#[test]
fn pop_ready_does_not_advance_apply_cursor() {
    let (_bus, mut relay, client) = bus_pair();
    let mut session = ClientSession::new(client, Endpoint::Loopback(0), 1, 0);
    send_frame(&mut relay, 1, frame_commands(0));
    session.poll().unwrap();
    let frame = session.pop_ready().unwrap();
    assert_eq!(frame.frame, 0);
    assert_eq!(session.apply_status(), ApplyStatus::InFlight(0));
    assert_eq!(session.scheduler().next_applied_frame(), Some(0));
    assert_eq!(session.reconnect().cursor().next_frame, 0);
    assert_eq!(session.scheduler().next_frame(), 1);
    assert!(
        session.pop_ready().is_none(),
        "stop advancing while in flight"
    );
    // 模拟 app 层唯一推进点成功后确认。
    session.confirm_applied(0).unwrap();
    assert_eq!(session.apply_status(), ApplyStatus::Idle);
    assert_eq!(session.reconnect().cursor().next_frame, 1);
    assert_eq!(session.scheduler().next_applied_frame(), None);
    assert!(matches!(
        session.confirm_applied(0),
        Err(NetError::Session(_))
    ));
}

#[test]
fn failed_apply_keeps_frame_and_safe_retry_reapplies_once() {
    let (_bus, mut relay, client) = bus_pair();
    let mut session = ClientSession::new(client, Endpoint::Loopback(0), 1, 0);
    send_frame(&mut relay, 1, frame_commands(0));
    send_frame(&mut relay, 1, frame_commands(1));
    session.poll().unwrap();
    let first = session.pop_ready().unwrap();
    assert_eq!(first.frame, 0);
    session
        .fail_apply(0, "reason=simulated_apply_failure")
        .unwrap();
    assert_eq!(
        session.apply_status(),
        ApplyStatus::Failed {
            frame: 0,
            reason: "reason=simulated_apply_failure".into()
        }
    );
    assert!(session.pop_ready().is_none(), "no advance after failure");
    assert_eq!(session.reconnect().cursor().next_frame, 0);
    session.recover_apply().unwrap();
    let retry = session.pop_ready().unwrap();
    assert_eq!(retry, first, "retry uses the same frozen frame");
    session.confirm_applied(0).unwrap();
    let next = session.pop_ready().unwrap();
    assert_eq!(next.frame, 1);
    session.confirm_applied(1).unwrap();
    assert_eq!(session.reconnect().cursor().next_frame, 2);
}

#[test]
fn unsafe_retry_terminates_with_structured_reason() {
    let (_bus, mut relay, client) = bus_pair();
    let mut session = ClientSession::new(client, Endpoint::Loopback(0), 1, 0);
    send_frame(&mut relay, 1, frame_commands(0));
    session.poll().unwrap();
    assert_eq!(session.pop_ready().unwrap().frame, 0);
    session.fail_apply(0, "reason=simulated_failure").unwrap();
    // 制造「最后成功状态不可安全重试」：待应用帧批已被取走。
    session.ready.pop_front();
    let error = session.recover_apply().unwrap_err();
    assert!(matches!(error, NetError::Session(ref text) if text.contains("session terminated")));
    assert!(matches!(
        session.apply_status(),
        ApplyStatus::Terminated { .. }
    ));
    assert!(session.pop_ready().is_none());
}

#[test]
fn resync_request_uses_first_unsuccessfully_applied_frame() {
    let (_bus, mut relay, client) = bus_pair();
    let mut session = ClientSession::new(client, Endpoint::Loopback(0), 1, 0);
    send_frame(&mut relay, 1, frame_commands(0));
    send_frame(&mut relay, 1, frame_commands(1));
    session.poll().unwrap();
    assert_eq!(session.pop_ready().unwrap().frame, 0);
    session.confirm_applied(0).unwrap();
    // 帧 1 已取出但未应用，补发起点必须仍是 1。
    assert_eq!(session.pop_ready().unwrap().frame, 1);
    session.request_resync().unwrap();
    // 帧接收产生的 ACK 也在同一队列里，按包种类过滤出重连请求。
    let mut request = None;
    while let Some((_from, bytes)) = relay.recv().unwrap() {
        let packet = Packet::decode(&bytes).unwrap();
        if packet.kind == PacketKind::ResyncRequest {
            request = Some(packet);
            break;
        }
    }
    let request = request.expect("resync request missing");
    assert_eq!(
        crate::packet::parse_resync_request(&request.payload).unwrap(),
        (1, 1)
    );
}

#[test]
fn ordinary_welcome_rebase_and_explicit_commit_are_equivalent() {
    // 普通入口仍按 Welcome 对齐调度基准；显式确认后游标与旧「pop 即提交」
    // 行为等价，且重放帧不会重复应用。
    let (_bus, mut relay, client) = bus_pair();
    let mut session = ClientSession::new(client, Endpoint::Loopback(0), 1, 0);
    let welcome = Packet::new(
        PacketKind::Welcome,
        0,
        0,
        0,
        crate::packet::payload_welcome(1, 0),
    )
    .encode()
    .unwrap();
    relay.send(&Endpoint::Loopback(1), &welcome).unwrap();
    session.poll().unwrap();
    assert_eq!(session.scheduler().next_frame(), 0);
    send_frame(&mut relay, 1, frame_commands(0));
    session.poll().unwrap();
    assert_eq!(session.pop_ready().unwrap().frame, 0);
    session.confirm_applied(0).unwrap();
    // 重复 Frame 与 ResyncReplay 的已应用帧都不再产出。
    send_frame(&mut relay, 1, frame_commands(0));
    let replay = crate::reconnect::resync_replay_packet(0, &[frame_commands(0), frame_commands(1)])
        .unwrap()
        .encode()
        .unwrap();
    relay.send(&Endpoint::Loopback(1), &replay).unwrap();
    session.poll().unwrap();
    assert_eq!(session.pop_ready().unwrap().frame, 1);
    session.confirm_applied(1).unwrap();
    assert!(session.pop_ready().is_none());
    assert_eq!(session.scheduler().next_applied_frame(), None);
}

#[test]
fn melee_welcome_binds_seat_once_and_never_rebases() {
    let (_bus, mut relay, client) = bus_pair();
    let mut session = ClientSession::with_melee(client, Endpoint::Loopback(0), 77, 0, 2);
    assert_eq!(session.melee().unwrap().label, 77);
    assert!(session.melee().unwrap().seat().is_none());
    let config = MeleeConfig::new(2).unwrap();
    let welcome = Packet::new(
        PacketKind::Welcome,
        0,
        0,
        0,
        payload_welcome_melee(2, 0, &config).unwrap(),
    )
    .encode()
    .unwrap();
    relay.send(&Endpoint::Loopback(1), &welcome).unwrap();
    session.poll().unwrap();
    assert_eq!(session.player_id(), 2);
    assert_eq!(session.reconnect().cursor().player_id, 2);
    send_frame(&mut relay, 1, frame_commands(0));
    session.poll().unwrap();
    assert_eq!(session.pop_ready().unwrap().frame, 0);
    session.confirm_applied(0).unwrap();
    // 重复 Welcome 不 rebase、不清身份 / 游标；故意携带已推进的广播帧号，
    // 让旧「每次 Welcome 都 rebase」实现必然把调度基准前移。
    let repeated = Packet::new(
        PacketKind::Welcome,
        0,
        0,
        5,
        payload_welcome_melee(2, 5, &config).unwrap(),
    )
    .encode()
    .unwrap();
    relay.send(&Endpoint::Loopback(1), &repeated).unwrap();
    relay.send(&Endpoint::Loopback(1), &welcome).unwrap();
    session.poll().unwrap();
    assert_eq!(session.player_id(), 2);
    assert_eq!(session.scheduler().next_frame(), 1);
    assert_eq!(session.reconnect().cursor().next_frame, 1);
}

#[test]
fn frame_before_welcome_is_not_applied_and_does_not_skip_zero() {
    let (_bus, mut relay, client) = bus_pair();
    let mut session = ClientSession::with_melee(client, Endpoint::Loopback(0), 1, 0, 2);
    send_frame(&mut relay, 1, frame_commands(0));
    session.poll().unwrap();
    assert!(session.melee().unwrap().seat().is_none());
    assert_eq!(session.scheduler().next_frame(), 0);
    assert!(session.pop_ready().is_none());
    let config = MeleeConfig::new(1).unwrap();
    let welcome = Packet::new(
        PacketKind::Welcome,
        0,
        0,
        0,
        payload_welcome_melee(1, 0, &config).unwrap(),
    )
    .encode()
    .unwrap();
    relay.send(&Endpoint::Loopback(1), &welcome).unwrap();
    session.poll().unwrap();
    assert_eq!(session.player_id(), 1);
    // 之后依重传 / 补发取得连续序列，帧 0 仍只应用一次。
    send_frame(&mut relay, 1, frame_commands(0));
    session.poll().unwrap();
    assert_eq!(session.pop_ready().unwrap().frame, 0);
    session.confirm_applied(0).unwrap();
    assert_eq!(session.scheduler().next_frame(), 1);
    assert_eq!(session.reconnect().cursor().next_frame, 1);
    assert_eq!(MELEE_MODE, 1);
}

#[test]
fn melee_submit_input_uses_bound_seat_and_rejects_wrong_frame() {
    let (_bus, mut relay, client) = bus_pair();
    let mut session = ClientSession::with_melee(client, Endpoint::Loopback(0), 99, 0, 2);
    let config = MeleeConfig::new(2).unwrap();
    let welcome = Packet::new(
        PacketKind::Welcome,
        0,
        0,
        0,
        payload_welcome_melee(2, 0, &config).unwrap(),
    )
    .encode()
    .unwrap();
    relay.send(&Endpoint::Loopback(1), &welcome).unwrap();
    session.poll().unwrap();
    assert!(session.submit_input(1, &[commands(2, 2, 1)], &[]).is_err());
    assert!(session.submit_input(1, &[commands(1, 1, 1)], &[]).is_err());
    session.submit_input(1, &[commands(1, 2, 1)], &[]).unwrap();
    let (_from, bytes) = relay.recv().unwrap().unwrap();
    let packet = Packet::decode(&bytes).unwrap();
    assert_eq!(packet.sender, 2, "bound seat, not CLI label");
    assert_eq!(packet.frame, 1);
    let (decoded, _) = decode_commands(&packet.payload).unwrap();
    assert_eq!(decoded[0].player_id, 2);
    assert_eq!(decoded[0].execute_frame.value(), 1);
}

/// 零真人形态：观战客户端绑定观战席 0 后只上行帧 0 开局批与观战 Ready，
/// 运行期输入明确失败；所有上行包的 sender 恒为观战席、不冒充真人席。
#[test]
fn zero_human_observer_session_only_uplinks_frame_zero_opening_batch() {
    use crate::melee::{MeleeOpening, OBSERVER_SEAT, ReadyClaim, canonical_opening_batch};
    use w3_core::{GameplayCommand, GameplayCommandKind};

    let (_bus, mut relay, client) = bus_pair();
    let mut session = ClientSession::with_melee(client, Endpoint::Loopback(0), 99, 0, 8);
    let config = MeleeConfig::new(0).unwrap();
    let welcome = Packet::new(
        PacketKind::Welcome,
        0,
        0,
        0,
        payload_welcome_melee(OBSERVER_SEAT, 0, &config).unwrap(),
    )
    .encode()
    .unwrap();
    relay.send(&Endpoint::Loopback(1), &welcome).unwrap();
    session.poll().unwrap();
    assert_eq!(session.player_id(), OBSERVER_SEAT);
    assert_eq!(session.melee_config(), Some(&config));
    let gameplay = vec![
        GameplayCommand::new(
            Frame::new(0),
            1,
            1,
            GameplayCommandKind::SetAi { enabled: true },
        ),
        GameplayCommand::new(
            Frame::new(0),
            2,
            2,
            GameplayCommandKind::SetAi { enabled: true },
        ),
    ];
    session.submit_input(0, &[], &gameplay).unwrap();
    let opening = MeleeOpening::new(
        0x1111,
        0x2222,
        42,
        config,
        canonical_opening_batch(&[], &gameplay).unwrap(),
    )
    .unwrap();
    let claim = ReadyClaim::observer_ready(opening).unwrap();
    session.send_ready(&claim).unwrap();
    assert!(session.submit_input(1, &[commands(1, 1, 1)], &[]).is_err());
    let mut uplinks = Vec::new();
    while let Some((_, bytes)) = relay.recv().unwrap() {
        uplinks.push(Packet::decode(&bytes).unwrap());
    }
    assert!(
        uplinks
            .iter()
            .any(|packet| packet.kind == PacketKind::Ready)
    );
    assert!(
        uplinks
            .iter()
            .any(|packet| packet.kind == PacketKind::Input && packet.frame == 0)
    );
    assert!(uplinks.iter().all(|packet| packet.sender == OBSERVER_SEAT));
}

/// 普通入口的生产应用接缝，与 `examples/lockstep_client.rs` 的循环体一致：
/// `pop_ready()` → `apply_frame()` → `report_checksum()` → `confirm_applied()`。
/// 没有 `confirm_applied` 的缺陷态会让下方补发游标回归必失败（A-B 反向验证）。
fn ordinary_entry_apply<T: Transport>(
    session: &mut ClientSession<T>,
    sim: &mut w3_core::RtsMatch,
    frame: &FrameCommands,
) -> Result<u64, NetError> {
    let hash = crate::frame::apply_frame(sim, &frame.commands, &frame.gameplay)?;
    session.report_checksum(frame.frame, hash)?;
    session.confirm_applied(frame.frame)?;
    Ok(hash)
}

/// 普通入口恢复行为等价：成功应用的帧不再补发，首个未成功应用帧为补发起
/// 点；`ResyncReplay` 经同一会话入口不得重复已应用帧。
#[test]
fn ordinary_entry_resync_starts_at_first_unapplied_frame() {
    use w3_core::{MatchConfig, RtsMatch, SimFixed, StaticWorld};

    let (_bus, mut relay, client) = bus_pair();
    let mut session = ClientSession::new(client, Endpoint::Loopback(0), 1, 0);
    let mut sim = RtsMatch::create_with_world(
        MatchConfig::default(),
        StaticWorld::open_world(8, 8, SimFixed::from_int(4).unwrap()),
    );
    for frame in 0..3 {
        send_frame(&mut relay, 1, frame_commands(frame));
    }
    session.poll().unwrap();
    let first = session.pop_ready().unwrap();
    let second = session.pop_ready().unwrap();
    ordinary_entry_apply(&mut session, &mut sim, &first).unwrap();
    ordinary_entry_apply(&mut session, &mut sim, &second).unwrap();
    assert_eq!(session.reconnect().applied_count(), 2);
    assert_eq!(session.reconnect().cursor().next_frame, 2);
    // 调度器已取出帧 0..2，首个未成功应用帧是 2（帧 0/1 已确认应用）。
    assert_eq!(session.scheduler().next_applied_frame(), Some(2));

    // 帧 2 已取出但尚未成功应用，补发游标仍停在 2。
    let in_flight = session.pop_ready().unwrap();
    assert_eq!(in_flight.frame, 2);
    session.request_resync().unwrap();
    let mut request = None;
    while let Some((_from, bytes)) = relay.recv().unwrap() {
        let packet = Packet::decode(&bytes).unwrap();
        if packet.kind == PacketKind::ResyncRequest {
            request = Some(packet);
            break;
        }
    }
    let request = request.expect("resync request missing");
    assert_eq!(
        crate::packet::parse_resync_request(&request.payload).unwrap(),
        (1, 2),
        "resync must start at the first unsuccessfully applied frame"
    );

    // 旧 Relay 可能从帧 0 起补发；计划与生产入口都不得重复已应用帧。
    let replay_frames = vec![frame_commands(0), frame_commands(1), frame_commands(2)];
    let plan = session.reconnect().plan_replay(&replay_frames);
    assert_eq!(
        plan.iter().map(|frame| frame.frame).collect::<Vec<_>>(),
        vec![2]
    );
    let replay = crate::reconnect::resync_replay_packet(0, &replay_frames)
        .unwrap()
        .encode()
        .unwrap();
    relay.send(&Endpoint::Loopback(1), &replay).unwrap();
    session.poll().unwrap();
    assert!(
        session.pop_ready().is_none(),
        "already applied frames must not be replayed"
    );
    assert_eq!(session.reconnect().cursor().next_frame, 2);
    assert_eq!(session.scheduler().next_applied_frame(), Some(2));
}

/// 1.5 / 客户端排队语义落在既有整数帧接缝内：乱序、重复与未来帧批
/// 经 `FrameScheduler` 排队后 `pop_ready()` 只按连续整数帧放行，
/// 重放不重复执行，逐帧模拟哈希一致且无首差异。
#[test]
fn pop_ready_releases_only_consecutive_integer_frames() {
    use w3_core::{MatchConfig, RtsMatch, SimFixed, StaticWorld};

    let (_bus, mut relay, client) = bus_pair();
    let mut session = ClientSession::new(client, Endpoint::Loopback(0), 1, 0);
    // 乱序投递：帧 2、帧 1、重复帧 0、未来帧 4、再帧 0、帧 3。
    for frame in [2u64, 1, 0, 4, 0, 3] {
        send_frame(&mut relay, 1, frame_commands(frame));
    }
    session.poll().unwrap();
    assert_eq!(session.queued_frames(), vec![0, 1, 2, 3, 4]);
    assert_eq!(session.scheduler().next_frame(), 5);

    let mut a = RtsMatch::create_with_world(
        MatchConfig::default(),
        StaticWorld::open_world(8, 8, SimFixed::from_int(4).unwrap()),
    );
    let mut b = RtsMatch::create_with_world(
        MatchConfig::default(),
        StaticWorld::open_world(8, 8, SimFixed::from_int(4).unwrap()),
    );
    let mut frames = Vec::new();
    while let Some(frame) = session.pop_ready() {
        frames.push(frame.frame);
        let hash_a = crate::frame::apply_frame(&mut a, &frame.commands, &frame.gameplay).unwrap();
        let hash_b = crate::frame::apply_frame(&mut b, &frame.commands, &frame.gameplay).unwrap();
        assert_eq!(hash_a, hash_b);
        assert_eq!(a.first_difference(&b), None);
        session.confirm_applied(frame.frame).unwrap();
    }
    assert_eq!(frames, (0..5).collect::<Vec<_>>());
    assert_eq!(a.read_view().tick, 5, "exactly one step per frame");
    assert_eq!(session.reconnect().applied_count(), 5);
    // 元断言：按到达顺序放行 / 重放重复帧的反例必须被判据检出。
    let arrival = vec![2u64, 1, 0, 4, 0, 3];
    assert_ne!(arrival, frames, "criterion must detect arrival ordering");
    assert_eq!(frames, (0..5).collect::<Vec<_>>());
}
