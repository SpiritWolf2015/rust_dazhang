//! 局域网房间发现 CPU 回归（beacon 编解码 / 浏览去重，不碰权威状态）。

use std::net::UdpSocket;

use super::discovery::*;
use super::state::{GameSpeed, MapOptions, ObserverMode, ROOM_SLOTS, ResourceLevel, RoomSettings};

fn beacon() -> RoomBeacon {
    RoomBeacon {
        game_name: "Local Game".into(),
        map_name: "Echo Isles".into(),
        relay: "192.168.1.20:9000".into(),
        host: "192.168.1.20".into(),
        players: 1,
        capacity: ROOM_SLOTS as u8,
        options: MapOptions {
            revealed: true,
            teams_together: false,
            lock_teams: true,
            starting_resources: ResourceLevel::High,
            game_speed: GameSpeed::Slow,
            observers: ObserverMode::Referees,
        },
    }
}

/// 编码 → 严格解码往返，字段与选项位不丢失。
#[test]
fn beacon_roundtrip_preserves_all_fields() {
    let bytes = beacon().encode().expect("encode must succeed");
    assert!(bytes.starts_with(BEACON_MAGIC));
    assert_eq!(bytes[4], BEACON_VERSION);
    assert_eq!(
        RoomBeacon::decode(&bytes).expect("decode must succeed"),
        beacon()
    );
    let room = beacon().to_room();
    assert_eq!(room.options, beacon().options);
    assert_eq!(room.capacity, ROOM_SLOTS as u8);
}

/// 从房主设置派生 beacon，选项位与设置一致。
#[test]
fn beacon_from_settings_carries_map_options() {
    let mut settings = RoomSettings::default();
    settings.options.revealed = true;
    settings.options.teams_together = true;
    settings.options.lock_teams = true;
    settings.options.starting_resources = ResourceLevel::Low;
    let value = RoomBeacon::from_settings(&settings, "host.local", 1);
    assert_eq!(value.relay, settings.relay);
    assert_eq!(value.host, "host.local");
    assert_eq!(value.options, settings.options);
    assert_eq!(RoomBeacon::decode(&value.encode().unwrap()).unwrap(), value);
}

/// 畸形包逐类显式拒绝（改坏验红：漏掉任一守卫都会让断言失败）。
#[test]
fn malformed_beacons_are_rejected() {
    let good = beacon().encode().unwrap();
    assert!(RoomBeacon::decode(&[]).is_err());
    let mut wrong_magic = good.clone();
    wrong_magic[0] = b'X';
    assert!(RoomBeacon::decode(&wrong_magic).is_err());
    let mut wrong_version = good.clone();
    wrong_version[4] = BEACON_VERSION + 1;
    assert!(RoomBeacon::decode(&wrong_version).is_err());
    assert!(RoomBeacon::decode(&good[..good.len() - 1]).is_err());
    let mut trailing = good.clone();
    trailing.push(0);
    assert!(RoomBeacon::decode(&trailing).is_err());
    let mut invalid_utf8 = good.clone();
    invalid_utf8[6] = 0xff;
    assert!(RoomBeacon::decode(&invalid_utf8).is_err());
    let mut huge_field = good.clone();
    huge_field[5] = (MAX_FIELD_BYTES as u8) + 1;
    assert!(RoomBeacon::decode(&huge_field).is_err());
    let long = "x".repeat(MAX_FIELD_BYTES + 1);
    let mut oversized = beacon();
    oversized.game_name = long;
    assert!(oversized.encode().is_err());
}

/// 广播目标解析与显式失败。
#[test]
fn broadcast_targets_are_parsed_with_discovery_port() {
    let targets = broadcast_targets(&["127.0.0.1"], DISCOVERY_PORT).unwrap();
    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].port(), DISCOVERY_PORT);
    let host_targets = broadcast_targets(&["127.0.0.1"], DISCOVERY_HOST_PORT).unwrap();
    assert_eq!(host_targets[0].port(), DISCOVERY_HOST_PORT);
    assert!(broadcast_targets(&["not-an-address"], DISCOVERY_PORT).is_err());
}

/// 浏览器按稳定键去重、按 (relay, game_name) 稳定排序，重复广播只更新。
#[test]
fn browser_deduplicates_and_sorts_rooms() {
    let recv = UdpSocket::bind("127.0.0.1:0").expect("bind recv");
    let mut browser = RoomBrowser::with_socket(recv).unwrap();
    assert!(browser.poll().is_empty());
    let mut second = beacon();
    second.game_name = "Alpha Game".into();
    second.relay = "192.168.1.30:9000".into();
    // 直接经接纳入口喂包：去掉 loopback 非阻塞时序，CPU 回归可复现。
    browser.accept_bytes(&beacon().encode().unwrap());
    browser.accept_bytes(&second.encode().unwrap());
    browser.accept_bytes(&beacon().encode().unwrap());
    browser.accept_bytes(b"W3LN\x01garbage");
    let rooms = browser.poll();
    assert_eq!(rooms.len(), 2);
    // 稳定序按 (relay, game_name)：20 段在 30 段之前。
    assert_eq!(rooms[0].relay, "192.168.1.20:9000");
    assert_eq!(rooms[0].game_name, "Local Game");
    assert_eq!(rooms[1].game_name, "Alpha Game");
    assert_eq!(rooms, browser.rooms());
    assert_eq!(browser.poll(), rooms);
}

/// 同房间更新（玩家数变化）不新增条目，只替换内容。
#[test]
fn repeated_beacon_updates_existing_room() {
    let recv = UdpSocket::bind("127.0.0.1:0").unwrap();
    let mut browser = RoomBrowser::with_socket(recv).unwrap();
    browser.accept_bytes(&beacon().encode().unwrap());
    assert_eq!(browser.poll().len(), 1);
    let mut updated = beacon();
    updated.players = 2;
    browser.accept_bytes(&updated.encode().unwrap());
    let rooms = browser.poll();
    assert_eq!(rooms.len(), 1);
    assert_eq!(rooms[0].players, 2);
}

/// 搜索请求 / 单播应答 / 撤销包往返与畸形包拒绝。
#[test]
fn search_info_and_decreate_roundtrip() {
    let request = encode_search();
    assert!(request.starts_with(SEARCH_MAGIC));
    assert_eq!(request.len(), SEARCH_MAGIC.len() + 1);
    let info = encode_game_info(&beacon()).unwrap();
    assert!(info.starts_with(INFO_MAGIC));
    assert_eq!(decode_game_info(&info).unwrap(), beacon());
    let identity = RoomIdentity {
        relay: "192.168.1.20:9000".into(),
        game_name: "Local Game".into(),
    };
    let decreate = encode_decreate(&identity).unwrap();
    assert!(decreate.starts_with(DECREATE_MAGIC));
    assert_eq!(decode_decreate(&decreate).unwrap(), identity);
    // 魔数分流：应答不是 beacon，撤销不是应答，请求不是 beacon。
    assert!(RoomBeacon::decode(&info).is_err());
    assert!(decode_game_info(&decreate).is_err());
    assert!(decode_decreate(&info).is_err());
    assert!(RoomBeacon::decode(&request).is_err());
    let mut wrong_version = decreate.clone();
    wrong_version[4] = SIGNAL_VERSION + 1;
    assert!(decode_decreate(&wrong_version).is_err());
    let mut trailing = decreate.clone();
    trailing.push(0);
    assert!(decode_decreate(&trailing).is_err());
    assert!(decode_decreate(&decreate[..decreate.len() - 1]).is_err());
    let mut invalid_utf8 = decreate.clone();
    invalid_utf8[6] = 0xff;
    assert!(decode_decreate(&invalid_utf8).is_err());
    let mut empty = identity.clone();
    empty.game_name.clear();
    assert!(decode_decreate(&encode_decreate(&empty).unwrap()).is_err());
    let mut bad_info = info.clone();
    bad_info[4] = SIGNAL_VERSION + 1;
    assert!(decode_game_info(&bad_info).is_err());
}

/// 单播应答进房间列表、撤销包移除列表项并允许同名房间再次出现。
#[test]
fn browser_accepts_game_info_and_removes_on_decreate() {
    let recv = UdpSocket::bind("127.0.0.1:0").unwrap();
    let mut browser = RoomBrowser::with_socket(recv).unwrap();
    browser.accept_bytes(&encode_game_info(&beacon()).unwrap());
    assert_eq!(browser.poll().len(), 1);
    browser.accept_bytes(
        &encode_decreate(&RoomIdentity {
            relay: beacon().relay,
            game_name: beacon().game_name,
        })
        .unwrap(),
    );
    assert!(browser.poll().is_empty());
    // 撤销后同名房间可再次出现（seen 键已清理）。
    browser.accept_bytes(&beacon().encode().unwrap());
    assert_eq!(browser.poll().len(), 1);
    // 无关房间的撤销不影响现有条目。
    browser.accept_bytes(
        &encode_decreate(&RoomIdentity {
            relay: "192.168.1.99:9000".into(),
            game_name: "Other".into(),
        })
        .unwrap(),
    );
    assert_eq!(browser.poll().len(), 1);
}

/// 公告器能向指定目标发送合法包（非广播回环路径，CI 无需广播权限）。
#[test]
fn announcer_sends_to_configured_target() {
    let recv = UdpSocket::bind(format!("127.0.0.1:{DISCOVERY_PORT}"));
    if recv.is_err() {
        // 发现端口被同机其它进程占用时跳过网络段，编解码回归仍覆盖协议。
        return;
    }
    let recv = recv.unwrap();
    recv.set_read_timeout(Some(std::time::Duration::from_millis(500)))
        .unwrap();
    let announcer = RoomAnnouncer::new(&["127.0.0.1"]).unwrap();
    announcer.announce(&beacon()).unwrap();
    let mut buffer = [0u8; MAX_BEACON_BYTES];
    let (len, _) = recv.recv_from(&mut buffer).unwrap();
    assert_eq!(RoomBeacon::decode(&buffer[..len]).unwrap(), beacon());
}
