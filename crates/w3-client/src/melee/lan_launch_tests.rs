//! 房间会话票据与席位绑定核对的 CPU 回归（零资产、纯配置）。

use super::{room_assembly, validate_launch_identity};
use crate::melee::Race;
use crate::menu::{Handicap, LaunchConfig, MapIdentity, PlayerColor, RoomSlot};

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
        expected_identity: MapIdentity::default(),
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

/// CLI 开发夹具：默认人族 / 100% / 独立阵营 / 恒等调色板逐字节不变。
#[test]
fn cli_fixture_assembly_is_neutral() {
    let assembly = room_assembly(&config(0, 0, 1, 2), false).unwrap();
    assert_eq!(assembly.races, [Race::Human; 2]);
    assert_eq!(assembly.handicaps, [100, 100]);
    assert_eq!(assembly.teams, [0, 0]);
    assert_eq!(assembly.palette.color_index(1), 1);
    assert_eq!(assembly.palette.color_index(2), 2);
}

/// 菜单路径：选族 / handicap / team / color 全部由权威槽位派生（改坏验红）。
#[test]
fn menu_assembly_derives_from_authoritative_slots() {
    let mut launch = config(0x5eed, 1, 2, 2);
    launch.slots[0].race = Race::Undead;
    launch.slots[0].handicap = Handicap::SeventyFive;
    launch.slots[0].team = 9;
    launch.slots[0].color = PlayerColor::Teal;
    launch.slots[1].race = Race::NightElf;
    launch.slots[1].handicap = Handicap::Fifty;
    launch.slots[1].color = PlayerColor::LightBlue;
    let assembly = room_assembly(&launch, true).unwrap();
    assert_eq!(assembly.races, [Race::Undead, Race::NightElf]);
    assert_eq!(assembly.handicaps, [75, 50]);
    // team 9 钳到经典 1..=4 档；槽位 1 默认队伍 2。
    assert_eq!(assembly.teams, [4, 2]);
    // 席位 1 / 2 → `PlayerColor::ALL` 索引（与 TEAM_COLORS 同序）。
    assert_eq!(assembly.palette.color_index(1), 2);
    assert_eq!(assembly.palette.color_index(2), 9);
    assert_eq!(assembly.palette.color_index(3), 3);
    // 元断言：换槽位必须改变装配参数，防判据恒真。
    launch.slots[1].handicap = Handicap::Full;
    assert_ne!(room_assembly(&launch, true).unwrap(), assembly);
}

/// 菜单路径槽位表缺失 MUST 显式失败，不静默回落 CLI 夹具。
#[test]
fn menu_assembly_rejects_incomplete_slots() {
    let error = room_assembly(&config(0x5eed, 0, 1, 1), true).unwrap_err();
    assert!(error.contains("reason=room_slots_missing"), "error={error}");
}
