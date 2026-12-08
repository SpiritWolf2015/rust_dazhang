//! 自建 TCP 房间会话 CPU 回归（编解码 / 切包 / 回环星型往返）。

use std::time::Duration;

use super::session::*;
use super::state::{Handicap, MapOptions, PlayerColor, RoomSlot, SlotKind};
use crate::melee::Race;

fn slot() -> RoomSlot {
    RoomSlot {
        race: Race::NightElf,
        color: PlayerColor::Teal,
        team: 3,
        handicap: Handicap::SeventyFive,
        kind: SlotKind::Open,
    }
}

fn messages() -> Vec<RoomMessage> {
    vec![
        RoomMessage::JoinRequest {
            name: "Grubby".into(),
        },
        RoomMessage::JoinAccept {
            slot: 1,
            game_name: "Local Game".into(),
            map_name: "Echo Isles".into(),
            relay: "127.0.0.1:9000".into(),
            options: MapOptions {
                revealed: true,
                teams_together: true,
            },
            slots: vec![RoomSlot::for_index(0), slot()],
            session_id: 0x5eed,
        },
        RoomMessage::JoinReject {
            reason: RejectReason::Full,
        },
        RoomMessage::SlotUpdate {
            index: 1,
            slot: slot(),
        },
        RoomMessage::SlotRequest {
            index: 1,
            slot: slot(),
        },
        RoomMessage::Chat {
            sender: 1,
            text: "gl hf".into(),
        },
        RoomMessage::MapOptions {
            options: MapOptions {
                revealed: true,
                teams_together: false,
            },
        },
        RoomMessage::CountdownStart,
        RoomMessage::StartGame,
        RoomMessage::Leave { slot: 1 },
    ]
}

/// 全部消息类型编解码往返，kind 与字段不丢失。
#[test]
fn all_message_kinds_roundtrip() {
    for message in messages() {
        let bytes = message.encode().unwrap();
        assert!(bytes.starts_with(SESSION_MAGIC));
        assert_eq!(bytes[4], SESSION_VERSION);
        assert_eq!(
            bytes.len(),
            u16::from_le_bytes([bytes[6], bytes[7]]) as usize
        );
        let decoded = RoomMessage::decode(&bytes).unwrap();
        assert_eq!(decoded, message);
        assert_eq!(decoded.kind(), message.kind());
    }
}

/// 畸形包逐类显式拒绝（改坏验红：漏掉任一守卫断言会失败）。
#[test]
fn malformed_messages_are_rejected() {
    let good = RoomMessage::Chat {
        sender: 1,
        text: "hi".into(),
    }
    .encode()
    .unwrap();
    assert!(RoomMessage::decode(&[]).is_err());
    let mut wrong_magic = good.clone();
    wrong_magic[0] = b'X';
    assert!(RoomMessage::decode(&wrong_magic).is_err());
    let mut wrong_version = good.clone();
    wrong_version[4] = SESSION_VERSION + 1;
    assert!(RoomMessage::decode(&wrong_version).is_err());
    let mut unknown_kind = good.clone();
    unknown_kind[5] = 200;
    assert!(RoomMessage::decode(&unknown_kind).is_err());
    let mut wrong_len = good.clone();
    wrong_len[6] = 0;
    assert!(RoomMessage::decode(&wrong_len).is_err());
    let mut trailing = good.clone();
    trailing.push(0);
    assert!(RoomMessage::decode(&trailing).is_err());
    let mut truncated = good.clone();
    truncated.pop();
    assert!(RoomMessage::decode(&truncated).is_err());
    let mut invalid_utf8 = good.clone();
    *invalid_utf8.last_mut().unwrap() = 0xff;
    assert!(RoomMessage::decode(&invalid_utf8).is_err());
    let oversized = "x".repeat(MAX_STRING_BYTES + 1);
    assert!(
        RoomMessage::Chat {
            sender: 1,
            text: oversized
        }
        .encode()
        .is_err()
    );
}

/// 会话票据（u64 小端）往返不丢失，缺尾字节显式拒绝。
#[test]
fn join_accept_ticket_is_strict() {
    let accept = RoomMessage::JoinAccept {
        slot: 1,
        game_name: "Local Game".into(),
        map_name: "Echo Isles".into(),
        relay: "127.0.0.1:9000".into(),
        options: MapOptions::default(),
        slots: vec![RoomSlot::for_index(0), slot()],
        session_id: 0xdead_beef_5eed,
    };
    let bytes = accept.encode().unwrap();
    assert_eq!(RoomMessage::decode(&bytes).unwrap(), accept);
    assert!(RoomMessage::decode(&bytes[..bytes.len() - 8]).is_err());
    let mut trailing = bytes.clone();
    trailing.push(0);
    assert!(RoomMessage::decode(&trailing).is_err());
}

/// 槽位编码非法值（race / color / handicap / kind）显式拒绝。
#[test]
fn invalid_slot_encodings_are_rejected() {
    let base = RoomMessage::SlotUpdate {
        index: 0,
        slot: slot(),
    }
    .encode()
    .unwrap();
    // payload 起始：index + race + color + team + handicap + kind
    for (offset, code) in [(SESSION_HEADER + 1, 99u8), (SESSION_HEADER + 2, 99)] {
        let mut bytes = base.clone();
        bytes[offset] = code;
        assert!(RoomMessage::decode(&bytes).is_err());
    }
    let mut bad_handicap = base.clone();
    bad_handicap[SESSION_HEADER + 4] = 60;
    assert!(RoomMessage::decode(&bad_handicap).is_err());
    let mut bad_kind = base;
    bad_kind[SESSION_HEADER + 5] = 9;
    assert!(RoomMessage::decode(&bad_kind).is_err());
}

/// 长度前缀切包：半包不消费、粘包逐包切出、坏魔数显式失败。
#[test]
fn take_frame_handles_half_and_coalesced_packets() {
    let first = RoomMessage::StartGame.encode().unwrap();
    let second = RoomMessage::CountdownStart.encode().unwrap();
    assert!(take_frame(&first[..4]).unwrap().is_none());
    let (frame, consumed) = take_frame(&first).unwrap().unwrap();
    assert_eq!(frame, first);
    assert_eq!(consumed, first.len());
    let mut joined = first.clone();
    joined.extend_from_slice(&second);
    let (frame, consumed) = take_frame(&joined).unwrap().unwrap();
    assert_eq!(frame, first);
    assert_eq!(consumed, first.len());
    let (frame, _) = take_frame(&joined[consumed..]).unwrap().unwrap();
    assert_eq!(frame, second);
    let mut corrupt = joined.clone();
    corrupt[0] = b'X';
    assert!(take_frame(&corrupt).is_err());
    let mut bad_len = first.clone();
    bad_len[6] = 0xff;
    bad_len[7] = 0xff;
    assert!(take_frame(&bad_len).is_err());
}

/// 回环 TCP 星型：加入 → 权威槽位表 → 槽位请求 / 广播 → 聊天 → 断开。
#[test]
fn host_guest_roundtrip_over_loopback_tcp() {
    let mut host = RoomHost::bind("127.0.0.1:0").unwrap();
    let address = host.local_addr().unwrap();
    let mut guest = RoomGuest::connect(address).unwrap();
    guest
        .send(&RoomMessage::JoinRequest {
            name: "Grubby".into(),
        })
        .unwrap();

    let mut joined = false;
    let mut got_accept = false;
    let mut got_slot = false;
    let mut got_chat = false;
    let mut got_request = false;
    for _ in 0..200 {
        for event in host.poll().unwrap() {
            match event {
                RoomEvent::JoinRequest { client, name } => {
                    assert_eq!(name, "Grubby");
                    let accept = RoomMessage::JoinAccept {
                        slot: 1,
                        game_name: "Local Game".into(),
                        map_name: "Echo Isles".into(),
                        relay: "127.0.0.1:9000".into(),
                        options: MapOptions::default(),
                        slots: vec![RoomSlot::for_index(0), slot()],
                        session_id: 0x5eed,
                    };
                    host.accept_join(client, 1, &accept).unwrap();
                    joined = true;
                }
                RoomEvent::SlotRequest {
                    client,
                    index,
                    slot: requested,
                } => {
                    assert_eq!(index, 1);
                    assert_eq!(requested, slot());
                    assert_eq!(host.slot_of(client), Some(1));
                    got_request = true;
                }
                RoomEvent::Chat { client, text } => {
                    assert_eq!(text, "gl hf");
                    assert_eq!(host.slot_of(client), Some(1));
                    got_chat = true;
                }
                _ => {}
            }
        }
        for message in guest.poll().unwrap() {
            match message {
                RoomMessage::JoinAccept {
                    slot: seat, slots, ..
                } => {
                    assert_eq!(seat, 1);
                    assert_eq!(slots[1], slot());
                    got_accept = true;
                    guest
                        .send(&RoomMessage::SlotRequest {
                            index: 1,
                            slot: slot(),
                        })
                        .unwrap();
                    guest
                        .send(&RoomMessage::Chat {
                            sender: 1,
                            text: "gl hf".into(),
                        })
                        .unwrap();
                }
                RoomMessage::SlotUpdate {
                    index,
                    slot: updated,
                } => {
                    assert_eq!(index, 1);
                    assert_eq!(updated, slot());
                    got_slot = true;
                }
                _ => {}
            }
        }
        if joined && got_accept {
            host.broadcast(&RoomMessage::SlotUpdate {
                index: 1,
                slot: slot(),
            })
            .unwrap();
        }
        host.compact();
        if joined && got_accept && got_slot && got_chat && got_request {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(joined && got_accept, "reason=tcp_join_flow_incomplete");
    assert!(got_slot, "reason=slot_broadcast_not_delivered");
    assert!(
        got_chat && got_request,
        "reason=guest_messages_not_delivered"
    );
    assert_eq!(host.client_count(), 1);
}
