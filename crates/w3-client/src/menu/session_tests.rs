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
        difficulty: None,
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
                ..MapOptions::default()
            },
            slots: vec![RoomSlot::for_index(0), slot()],
            session_id: 0x5eed,
            identity: crate::menu::MapIdentity {
                map_hash: 0x1111,
                defs_hash: 0x2222,
            },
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
                ..MapOptions::default()
            },
        },
        RoomMessage::CountdownStart { seconds: 5 },
        RoomMessage::MapIdentity {
            identity: crate::menu::MapIdentity {
                map_hash: 0xaaaa,
                defs_hash: 0xbbbb,
            },
        },
        RoomMessage::LoadComplete { slot: 1 },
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
        identity: crate::menu::MapIdentity::default(),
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
    // payload 起始：index + 6 字节槽位描述符（族 / 颜色 / 队伍 / 血量 /
    // 类型 / 难度码），旧 5 字节布局的偏移判据逐项仍成立。
    for (offset, code) in [(SESSION_HEADER + 1, 99u8), (SESSION_HEADER + 2, 99)] {
        let mut bytes = base.clone();
        bytes[offset] = code;
        assert!(RoomMessage::decode(&bytes).is_err());
    }
    let mut bad_handicap = base.clone();
    bad_handicap[SESSION_HEADER + 4] = 60;
    assert!(RoomMessage::decode(&bad_handicap).is_err());
    let mut bad_kind = base.clone();
    bad_kind[SESSION_HEADER + 5] = 9;
    assert!(RoomMessage::decode(&bad_kind).is_err());
    let mut bad_difficulty = base;
    bad_difficulty[SESSION_HEADER + 6] = 9;
    let error = RoomMessage::decode(&bad_difficulty).unwrap_err();
    assert!(error.contains("reason=unknown_difficulty"), "error={error}");
}

/// 三档电脑难度编解码往返、槽位描述符定长 6 字节与非法组合显式失败。
#[test]
fn computer_difficulty_codes_roundtrip_and_reject_invalid_combinations() {
    use w3_core::AiDifficulty;

    assert_eq!(
        bytes_of_computer(AiDifficulty::Newbie)[SESSION_HEADER + 6],
        1
    );
    assert_eq!(
        bytes_of_computer(AiDifficulty::Normal)[SESSION_HEADER + 6],
        2
    );
    assert_eq!(
        bytes_of_computer(AiDifficulty::Insane)[SESSION_HEADER + 6],
        3
    );
    for tier in [
        AiDifficulty::Newbie,
        AiDifficulty::Normal,
        AiDifficulty::Insane,
    ] {
        let bytes = bytes_of_computer(tier);
        assert_eq!(bytes.len(), SESSION_HEADER + 1 + 6);
        let RoomMessage::SlotUpdate { slot, .. } = RoomMessage::decode(&bytes).unwrap() else {
            panic!("session tests: reason=slot_update_expected");
        };
        assert_eq!(slot.kind, SlotKind::Computer);
        assert_eq!(slot.difficulty, Some(tier));
    }
    // 缺陷态：电脑槽缺难度 / 非电脑槽带难度 / 伪造难度码，全部显式拒绝。
    let mut no_difficulty = bytes_of_computer(AiDifficulty::Insane);
    no_difficulty[SESSION_HEADER + 6] = 0;
    let error = RoomMessage::decode(&no_difficulty).unwrap_err();
    assert!(
        error.contains("reason=slot_difficulty_kind_mismatch"),
        "error={error}"
    );
    let mut open_with_difficulty = RoomMessage::SlotUpdate {
        index: 0,
        slot: slot(),
    }
    .encode()
    .unwrap();
    open_with_difficulty[SESSION_HEADER + 6] = 2;
    let error = RoomMessage::decode(&open_with_difficulty).unwrap_err();
    assert!(
        error.contains("reason=slot_difficulty_kind_mismatch"),
        "error={error}"
    );
    let mut forged = bytes_of_computer(AiDifficulty::Insane);
    forged[SESSION_HEADER + 6] = 4;
    let error = RoomMessage::decode(&forged).unwrap_err();
    assert!(error.contains("reason=unknown_difficulty"), "error={error}");
    // 元断言：正式态仍通过，防判据恒真。
    assert!(RoomMessage::decode(&bytes_of_computer(AiDifficulty::Insane)).is_ok());
}

/// 单个电脑槽位的编码夹具（固定 6 字节描述符）。
fn bytes_of_computer(difficulty: w3_core::AiDifficulty) -> Vec<u8> {
    let mut computer = slot();
    computer.kind = SlotKind::Computer;
    computer.difficulty = Some(difficulty);
    RoomMessage::SlotUpdate {
        index: 1,
        slot: computer,
    }
    .encode()
    .unwrap()
}

/// 随机种族会话码 5 往返，未知码 6 显式拒绝（改坏验红元断言）。
#[test]
fn random_race_session_code_roundtrips() {
    let mut random = slot();
    random.race = Race::Random;
    let message = RoomMessage::SlotUpdate {
        index: 1,
        slot: random,
    };
    let bytes = message.encode().unwrap();
    assert_eq!(bytes[SESSION_HEADER + 1], 5);
    assert_eq!(RoomMessage::decode(&bytes).unwrap(), message);
    let mut unknown = bytes;
    unknown[SESSION_HEADER + 1] = 6;
    let error = RoomMessage::decode(&unknown).unwrap_err();
    assert!(error.contains("reason=unknown_race"), "error={error}");
    assert_eq!(Race::ALL.len(), 5);
    assert_eq!(Race::FOUR.len(), 4);
}

/// 长度前缀切包：半包不消费、粘包逐包切出、坏魔数显式失败。
#[test]
fn take_frame_handles_half_and_coalesced_packets() {
    let first = RoomMessage::StartGame.encode().unwrap();
    let second = RoomMessage::CountdownStart { seconds: 3 }.encode().unwrap();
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
                        identity: crate::menu::MapIdentity::default(),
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

/// 4 字节结构化选项往返，未知位 / 未知档位码逐项显式拒绝（改坏验红）。
#[test]
fn structured_options_are_strict() {
    use crate::menu::{GameSpeed, ObserverMode, ResourceLevel};

    let options = MapOptions {
        revealed: true,
        teams_together: false,
        lock_teams: true,
        starting_resources: ResourceLevel::High,
        game_speed: GameSpeed::Slow,
        observers: ObserverMode::Referees,
    };
    let message = RoomMessage::MapOptions { options };
    let bytes = message.encode().unwrap();
    assert_eq!(bytes.len(), SESSION_HEADER + 4);
    assert_eq!(RoomMessage::decode(&bytes).unwrap(), message);
    for (offset, code, reason) in [
        (SESSION_HEADER, 0x08, "unknown_option_bits"),
        (SESSION_HEADER + 1, 9, "unknown_resource_level"),
        (SESSION_HEADER + 2, 9, "unknown_game_speed"),
        (SESSION_HEADER + 3, 9, "unknown_observer_mode"),
    ] {
        let mut corrupt = bytes.clone();
        corrupt[offset] = code;
        let error = RoomMessage::decode(&corrupt).unwrap_err();
        assert!(error.contains(reason), "error={error}");
    }
    assert!(RoomMessage::decode(&bytes[..bytes.len() - 1]).is_err());
}

/// 导出身份摘要 / 倒计时 / 载入确认严格编解码，缺字段显式拒绝。
#[test]
fn identity_countdown_load_messages_are_strict() {
    use crate::menu::MapIdentity;

    let identity = MapIdentity {
        map_hash: 0x0123_4567_89ab_cdef,
        defs_hash: 0xfedc_ba98_7654_3210,
    };
    let cases = vec![
        RoomMessage::MapIdentity { identity },
        RoomMessage::CountdownStart { seconds: 5 },
        RoomMessage::LoadComplete { slot: 1 },
    ];
    for message in cases {
        let bytes = message.encode().unwrap();
        assert_eq!(RoomMessage::decode(&bytes).unwrap(), message);
        let mut truncated = bytes.clone();
        truncated.pop();
        assert!(RoomMessage::decode(&truncated).is_err());
        let mut trailing = bytes;
        trailing.push(0);
        assert!(RoomMessage::decode(&trailing).is_err());
    }
    // JoinAccept 的 16 字节摘要同样不能截断（改坏验红元断言）。
    let accept = RoomMessage::JoinAccept {
        slot: 1,
        game_name: "Local Game".into(),
        map_name: "Echo Isles".into(),
        relay: "127.0.0.1:9000".into(),
        options: MapOptions::default(),
        slots: vec![RoomSlot::for_index(0), slot()],
        session_id: 0x5eed,
        identity,
    };
    let bytes = accept.encode().unwrap();
    assert_eq!(RoomMessage::decode(&bytes).unwrap(), accept);
    assert!(RoomMessage::decode(&bytes[..bytes.len() - 16]).is_err());
}

/// 房主 `accepted_slots` 覆盖房主自身与已接受席位，稳定升序去重。
#[test]
fn accepted_slots_include_host_and_joined_clients() {
    let mut host = RoomHost::bind("127.0.0.1:0").unwrap();
    assert_eq!(host.accepted_slots(), vec![0]);
    let address = host.local_addr().unwrap();
    let mut guest = RoomGuest::connect(address).unwrap();
    guest
        .send(&RoomMessage::JoinRequest {
            name: "Guest".into(),
        })
        .unwrap();
    let mut accepted = false;
    for _ in 0..100 {
        for event in host.poll().unwrap() {
            if let RoomEvent::JoinRequest { client, .. } = event {
                host.accept_join(
                    client,
                    1,
                    &RoomMessage::JoinAccept {
                        slot: 1,
                        game_name: "Local Game".into(),
                        map_name: "Echo Isles".into(),
                        relay: "127.0.0.1:9000".into(),
                        options: MapOptions::default(),
                        slots: vec![RoomSlot::for_index(0), slot()],
                        session_id: 0x5eed,
                        identity: crate::menu::MapIdentity::default(),
                    },
                )
                .unwrap();
                accepted = true;
            }
        }
        if accepted {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(accepted);
    assert_eq!(host.accepted_slots(), vec![0, 1]);
    drop(guest);
}

/// 加入方 `LoadComplete` 经回环上行，按连接绑定产出房主事件。
#[test]
fn load_complete_reaches_host_event() {
    let mut host = RoomHost::bind("127.0.0.1:0").unwrap();
    let address = host.local_addr().unwrap();
    let mut guest = RoomGuest::connect(address).unwrap();
    guest
        .send(&RoomMessage::JoinRequest {
            name: "Guest".into(),
        })
        .unwrap();
    let mut accepted = false;
    let mut got_load = false;
    for _ in 0..200 {
        for event in host.poll().unwrap() {
            match event {
                RoomEvent::JoinRequest { client, .. } => {
                    host.accept_join(
                        client,
                        1,
                        &RoomMessage::JoinAccept {
                            slot: 1,
                            game_name: "Local Game".into(),
                            map_name: "Echo Isles".into(),
                            relay: "127.0.0.1:9000".into(),
                            options: MapOptions::default(),
                            slots: vec![RoomSlot::for_index(0), slot()],
                            session_id: 0x5eed,
                            identity: crate::menu::MapIdentity::default(),
                        },
                    )
                    .unwrap();
                    accepted = true;
                }
                RoomEvent::LoadComplete {
                    slot: completed, ..
                } => {
                    assert_eq!(completed, 1);
                    got_load = true;
                }
                _ => {}
            }
        }
        if accepted && !got_load {
            guest.send(&RoomMessage::LoadComplete { slot: 1 }).unwrap();
        }
        if got_load {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(got_load, "reason=load_complete_not_delivered");
}
