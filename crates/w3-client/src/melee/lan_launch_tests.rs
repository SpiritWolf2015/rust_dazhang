//! 房间会话票据与席位绑定核对的 CPU 回归（零资产、纯配置）。

use super::validate_launch_identity;
use crate::melee::Race;
use crate::menu::{Handicap, LaunchConfig, PlayerColor, RoomSlot};

fn config(session_id: u64, room_slot: u8, label: u8, slots: usize) -> LaunchConfig {
    LaunchConfig {
        bind: "0.0.0.0:0".into(),
        relay: "127.0.0.1:9000".into(),
        label,
        map_dir: "local_data/maps/echoisles".into(),
        defs_dir: "local_data/tables".into(),
        player_name: "Player".into(),
        local_race: Race::Human,
        color: PlayerColor::Red,
        team: 1,
        handicap: Handicap::Full,
        revealed_map: false,
        slots: (0..slots).map(RoomSlot::for_index).collect(),
        session_id,
        room_slot,
    }
}

/// CLI 开发夹具（无票据）跳过核对，保持既有验收命令形态。
#[test]
fn cli_fixture_without_ticket_is_accepted() {
    assert!(validate_launch_identity(&config(0, 0, 1, 2)).is_ok());
    assert!(validate_launch_identity(&config(0, 0, 2, 0)).is_ok());
}

/// 菜单路径：slot 0 → label 1、slot 1 → label 2，且槽位表完整。
#[test]
fn menu_ticket_requires_matching_slot_and_label() {
    assert!(validate_launch_identity(&config(0x5eed, 0, 1, 2)).is_ok());
    assert!(validate_launch_identity(&config(0x5eed, 1, 2, 2)).is_ok());
}

/// 席位错配 / 槽位表缺失 MUST 显式失败（形态①改坏验红）。
#[test]
fn mismatched_identity_fails_explicitly() {
    let error = validate_launch_identity(&config(0x5eed, 1, 1, 2)).unwrap_err();
    assert!(
        error.contains("reason=room_slot_label_mismatch"),
        "error={error}"
    );
    let error = validate_launch_identity(&config(0x5eed, 0, 2, 2)).unwrap_err();
    assert!(
        error.contains("reason=room_slot_label_mismatch"),
        "error={error}"
    );
    let error = validate_launch_identity(&config(0x5eed, 0, 1, 1)).unwrap_err();
    assert!(error.contains("reason=room_slots_missing"), "error={error}");
}
