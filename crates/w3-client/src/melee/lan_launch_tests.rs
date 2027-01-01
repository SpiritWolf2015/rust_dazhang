//! 房间会话票据与席位绑定核对的 CPU 回归（零资产、纯配置）。
//!
//! 三档 AI 难度接线另含「解析契约 + 源码接线契约」单一判据与形态①反例
//! 元断言：伪造值被当合法 / 非法值静默回落 / 难度未进注入入口三类缺陷态
//! 必判红，正式态通过；纯字符串 / 源码级判据，不依赖真窗口与资产。

use super::{parse_launch_difficulty, room_assembly, validate_launch_identity};
use crate::melee::Race;
use crate::menu::{Handicap, LaunchConfig, MapIdentity, PlayerColor, RoomSlot};
use w3_core::AiDifficulty;

/// 联机装配入口源码（生产接线判据）。
const LAN_SRC: &str = include_str!("lan_launch.rs");
/// `lan_melee` CLI 夹具源码（显式启动参数判据）。
const EXAMPLE_SRC: &str = include_str!("../../examples/lan_melee.rs");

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
        // 默认夹具无显式启动难度，保持未注入态逐字节不变。
        ai_difficulty: None,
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

/// 解析契约（纯函数判据）：三档字符串大小写不敏感精确映射、缺省 `None`、
/// 各档互不串档，未知 / 空 / 带空白值一律以英文 `key=value` 显式失败。
fn difficulty_parse_contract(
    parse: impl Fn(Option<&str>) -> Result<Option<AiDifficulty>, String>,
) -> bool {
    if parse(None) != Ok(None) {
        return false;
    }
    let tiers = [
        ("newbie", AiDifficulty::Newbie),
        ("normal", AiDifficulty::Normal),
        ("insane", AiDifficulty::Insane),
    ];
    for (value, tier) in tiers {
        let upper = value.to_ascii_uppercase();
        if parse(Some(value)) != Ok(Some(tier)) || parse(Some(&upper)) != Ok(Some(tier)) {
            return false;
        }
    }
    let parsed: Vec<_> = tiers.iter().map(|(value, _)| parse(Some(value))).collect();
    if parsed
        .iter()
        .enumerate()
        .any(|(index, left)| parsed.iter().skip(index + 1).any(|right| left == right))
    {
        return false;
    }
    for invalid in ["expert", "", " newbie", "NEWBIE ", "0", "insane2"] {
        match parse(Some(invalid)) {
            Ok(_) => return false,
            Err(error) => {
                if !error.contains("reason=invalid_ai_difficulty")
                    || !error.contains(&format!("value={invalid}"))
                    || !error.contains("expected=newbie|normal|insane")
                {
                    return false;
                }
            }
        }
    }
    true
}

/// 源码接线契约（纯函数判据）：难度只经 `LaunchConfig` 的只读字段进入
/// `w3_app` 的新注入入口；CLI 夹具把显式启动参数折进该字段；后续
/// `frozen` / `content_hash` / 创建接缝仍取同一份 `Injection`，
/// 既有装配顺序与 `config.ai_target()` 派生不变。
fn difficulty_wiring_is_explicit(lan: &str, example: &str) -> bool {
    let Some(inject) = lan.find("w3_app::real_melee::inject_real_melee_with_difficulty(") else {
        return false;
    };
    // 只在注入调用之后找难度实参，避免把装配前的日志字段当接线证据。
    let Some(argument) = lan[inject..]
        .find("launch.ai_difficulty")
        .map(|offset| inject + offset)
    else {
        return false;
    };
    let Some(frozen) = lan.find("let frozen = &injection.definitions;") else {
        return false;
    };
    let (Some(classic), Some(creation)) = (
        lan.find("classic_opening::assemble("),
        lan.find("NetSessionDriver::with_definitions("),
    ) else {
        return false;
    };
    inject < argument
        && argument < frozen
        && frozen < classic
        && classic < creation
        && !lan.contains("inject_real_melee(")
        && lan.contains("assembly.teams,")
        && lan.contains("parse_launch_difficulty(")
        && lan.contains("AI_DIFFICULTY_ENV")
        && lan.contains("frozen.content_hash()")
        && lan.contains("frozen.clone()")
        && lan.contains("injection.content_hash,")
        && lan.contains("&injection,")
        && lan.contains("config.ai_target()")
        && example.contains("AI_DIFFICULTY_ENV")
        && example.contains("parse_launch_difficulty(")
        && example.contains("std::env::var(")
        && example.contains(".get(6)")
        && example.contains("ai_difficulty: difficulty")
        && example.contains("lan_melee: {error}")
}

/// 单一判据：解析契约与源码接线契约同时成立，任一缺陷态必判红。
fn difficulty_contract(
    parse: impl Fn(Option<&str>) -> Result<Option<AiDifficulty>, String>,
    lan: &str,
    example: &str,
) -> bool {
    difficulty_parse_contract(parse) && difficulty_wiring_is_explicit(lan, example)
}

/// 三档字符串精确映射、大小写不敏感，缺省为 `None`（未注入态）。
#[test]
fn three_tier_difficulty_parses_exactly_and_defaults_to_none() {
    assert_eq!(parse_launch_difficulty(None), Ok(None));
    assert_eq!(
        parse_launch_difficulty(Some("newbie")),
        Ok(Some(AiDifficulty::Newbie))
    );
    assert_eq!(
        parse_launch_difficulty(Some("NORMAL")),
        Ok(Some(AiDifficulty::Normal))
    );
    assert_eq!(
        parse_launch_difficulty(Some("InSaNe")),
        Ok(Some(AiDifficulty::Insane))
    );
    // 与 `w3-core` 难度码同值，防映射串档。
    assert_eq!(AiDifficulty::Newbie as u8, 1);
    assert_eq!(AiDifficulty::Normal as u8, 2);
    assert_eq!(AiDifficulty::Insane as u8, 3);
    assert_eq!(config(0, 0, 1, 2).ai_difficulty, None);
}

/// 未知 / 空 / 带空白值 MUST 显式失败，错误文本为英文 `key=value`。
#[test]
fn unknown_difficulty_fails_with_structured_error() {
    for invalid in ["expert", "", " newbie", "NEWBIE "] {
        let error = parse_launch_difficulty(Some(invalid)).unwrap_err();
        assert!(
            error.contains("reason=invalid_ai_difficulty"),
            "error={error}"
        );
        assert!(error.contains(&format!("value={invalid}")), "error={error}");
        assert!(
            error.contains("expected=newbie|normal|insane"),
            "error={error}"
        );
    }
    // 元断言：正式值不经错误路径，防判据恒真。
    assert!(parse_launch_difficulty(Some("normal")).is_ok());
}

/// 正式态：解析契约与生产 / 夹具接线契约同时通过。
#[test]
fn formal_difficulty_wiring_passes_contract() {
    assert!(difficulty_contract(
        parse_launch_difficulty,
        LAN_SRC,
        EXAMPLE_SRC
    ));
    assert!(difficulty_wiring_is_explicit(LAN_SRC, EXAMPLE_SRC));
    assert!(!LAN_SRC.contains("w3_app::real_melee::inject_real_melee("));
}

/// 形态①反例元断言：伪造值被当合法 / 非法值静默回落 / 难度未进注入入口
/// 三类缺陷态在同一判据下必判红，正式态仍通过。
#[test]
fn defect_difficulty_states_fail_contract() {
    assert!(difficulty_contract(
        parse_launch_difficulty,
        LAN_SRC,
        EXAMPLE_SRC
    ));
    // 缺陷态 ①：伪造值 `"expert"` 被当合法疯狂档。
    let forged = |value: Option<&str>| match value {
        Some("expert") => Ok(Some(AiDifficulty::Insane)),
        other => parse_launch_difficulty(other),
    };
    assert!(
        !difficulty_contract(forged, LAN_SRC, EXAMPLE_SRC),
        "reason=forged_value_must_fail"
    );
    // 缺陷态 ②：非法值静默回落中性档 `None`。
    let silent = |value: Option<&str>| parse_launch_difficulty(value).or(Ok(None));
    assert!(
        !difficulty_contract(silent, LAN_SRC, EXAMPLE_SRC),
        "reason=silent_fallback_must_fail"
    );
    // 缺陷态 ③a：注入入口丢弃难度参数，退回中性回落。
    let unwired = LAN_SRC.replace("launch.ai_difficulty", "None");
    assert_ne!(unwired, LAN_SRC, "reason=defect_must_differ");
    assert!(
        !difficulty_contract(parse_launch_difficulty, &unwired, EXAMPLE_SRC),
        "reason=missing_difficulty_argument_must_fail"
    );
    // 缺陷态 ③b：注入入口退回旧函数，难度根本不进定义注入。
    let legacy = LAN_SRC.replace("inject_real_melee_with_difficulty(", "inject_real_melee(");
    assert_ne!(legacy, LAN_SRC, "reason=defect_must_differ");
    assert!(
        !difficulty_contract(parse_launch_difficulty, &legacy, EXAMPLE_SRC),
        "reason=legacy_injection_entry_must_fail"
    );
    // 缺陷态 ③c：CLI 夹具不把解析结果折进装配配置。
    let unwired_example = EXAMPLE_SRC.replace("ai_difficulty: difficulty", "ai_difficulty: None");
    assert_ne!(unwired_example, EXAMPLE_SRC, "reason=defect_must_differ");
    assert!(
        !difficulty_contract(parse_launch_difficulty, LAN_SRC, &unwired_example),
        "reason=unwired_launch_config_must_fail"
    );
    // 元断言：正式态仍通过，防判据恒真。
    assert!(difficulty_contract(
        parse_launch_difficulty,
        LAN_SRC,
        EXAMPLE_SRC
    ));
}
