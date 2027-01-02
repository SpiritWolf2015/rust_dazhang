//! 命令卡与 UI 真值段的装配期派生回归（R13.1 / ADR 0001 / ADR 0002 / ADR 0004）。
//!
//! 夹具全部是**真实导出列名 / 目录形状 + 合成 ID 与整数**，不含任何本机
//! 导出真值或资产；校验真值派生、缺列 / 缺表中性与身份不变三条断言族。

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use w3_app::{
    combine_content_hash, definition_id,
    real_melee::{
        inject_real_melee, inject_real_melee_with_command_card_truth, load_command_card_truth,
    },
};
use w3_content::{DoodadsFile, ParsedMap, TerrainHeightfield, UnitsFile, command_card_def_id};

const EMPTY_TABLE: &str = "{\"records\":[]}";
const REQUIRED_EMPTY_TABLES: &[&str] = &[
    "Units/UnitWeapons.yaml",
    "Units/ItemData.yaml",
    "Units/UpgradeData.yaml",
    "Units/AbilityBuffData.yaml",
    "Misc/MechanismValues.yaml",
    "Misc/ShopShelves.yaml",
    "Misc/UnitCombatTypes.yaml",
];

/// 写一份合成导出包到系统临时目录（不写仓库、不生成缓存）。
fn fixture_dir(tag: &str, with_ui: bool, with_roles_columns: bool) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "w3_command_card_truth_{tag}_{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("Units")).unwrap();
    fs::create_dir_all(dir.join("Misc")).unwrap();
    for &relative in REQUIRED_EMPTY_TABLES {
        fs::write(dir.join(relative), EMPTY_TABLE.as_bytes()).unwrap();
    }
    fs::write(
        dir.join("Units/UnitData.yaml"),
        r#"{"recordCount":4,"records":[
            {"unitID":"T001","race":"human"},
            {"unitID":"B001","race":"human"},
            {"unitID":"T002","race":"orc"},
            {"unitID":"B002","race":"orc"}]}"#,
    )
    .unwrap();
    fs::write(
        dir.join("Units/UnitBalance.yaml"),
        r#"{"recordCount":4,"records":[
            {"unitBalanceID":"T001","isbldg":"0"},
            {"unitBalanceID":"B001","isbldg":"1"},
            {"unitBalanceID":"T002","isbldg":"0"},
            {"unitBalanceID":"B002","isbldg":"1"}]}"#,
    )
    .unwrap();
    fs::write(
        dir.join("Units/UnitAbilities.yaml"),
        r#"{"recordCount":1,"records":[
            {"unitAbilID":"T001","abilList":"A001","heroAbilList":"-"}]}"#,
    )
    .unwrap();
    fs::write(
        dir.join("Units/AbilityData.yaml"),
        r#"{"recordCount":1,"records":[{"alias":"A001","code":"ACOD"}]}"#,
    )
    .unwrap();
    let roles = if with_roles_columns {
        r#"{"recordCount":2,"records":[
            {"unitID":"P001","trains":"T001,B001","builds":"B001"},
            {"unitID":"P002","trains":"T002,B002","builds":"B002"}]}"#
    } else {
        fs::write(
            dir.join("Units/UnitAbilities.yaml"),
            r#"{"recordCount":1,"records":[{"unitAbilID":"T001"}]}"#,
        )
        .unwrap();
        fs::write(
            dir.join("Units/AbilityData.yaml"),
            r#"{"recordCount":1,"records":[{"alias":"A001"}]}"#,
        )
        .unwrap();
        r#"{"recordCount":2,"records":[
            {"unitID":"P001"},{"unitID":"P002"}]}"#
    };
    fs::write(dir.join("Misc/UnitRoles.yaml"), roles.as_bytes()).unwrap();
    if with_ui {
        fs::write(
            dir.join("Units/CommandCard.yaml"),
            r#"{"recordCount":1,"records":[
                {"alias":"A001","Buttonpos":"2,1","Hotkey":"Q","Icon":"CommandButtons/BTNSynthetic.blp"}]}"#,
        )
        .unwrap();
    }
    dir
}

/// 最小合成地图（不参与命令卡真值判定，仅提供装配入口输入）。
fn fixture_map() -> ParsedMap {
    let heightfield: TerrainHeightfield = serde_yml::from_str(
        r#"{
            "tilepointWidth": 3, "tilepointHeight": 3,
            "mapWidth": 2, "mapHeight": 2,
            "tileSize": 1, "centerOffset": {"x": 0, "y": 0},
            "heights": [0,0,0,0,0,0,0,0,0]
        }"#,
    )
    .unwrap();
    let units: UnitsFile = serde_yml::from_str(r#"{"count":0,"units":[]}"#).unwrap();
    let doodads: DoodadsFile = serde_yml::from_str(r#"{"count":0,"doodads":[]}"#).unwrap();
    ParsedMap {
        heightfield,
        units: units.units,
        doodads: doodads.doodads,
    }
}

/// 满足 `freeze_classes` 全量分类校验的合成导出包（沿用开局经济回归的经典形状）。
fn full_melee_fixture_dir(tag: &str) -> PathBuf {
    let dir = fixture_dir(tag, true, true);
    let unit_rows: &[(&str, &str)] = &[
        ("htow", "human"),
        ("hpea", "human"),
        ("ogre", "orc"),
        ("opeo", "orc"),
        ("unpl", "undead"),
        ("uaco", "undead"),
        ("ugho", "undead"),
        ("etol", "nightelf"),
        ("ewsp", "nightelf"),
    ];
    let unit_data: Vec<String> = unit_rows
        .iter()
        .map(|(id, race)| format!(r#"{{"unitID":"{id}","race":"{race}"}}"#))
        .collect();
    fs::write(
        dir.join("Units/UnitData.yaml"),
        format!(
            r#"{{"recordCount":{},"records":[{}]}}"#,
            unit_data.len(),
            unit_data.join(",")
        ),
    )
    .unwrap();
    let balance: Vec<String> = unit_rows
        .iter()
        .map(|(id, _)| {
            let isbldg = if matches!(*id, "htow" | "ogre" | "unpl" | "etol") {
                "1"
            } else {
                "0"
            };
            let speed = if isbldg == "1" && *id != "etol" {
                "0"
            } else {
                "2.5"
            };
            format!(r#"{{"unitBalanceID":"{id}","isbldg":"{isbldg}","spd":{speed}}}"#)
        })
        .collect();
    fs::write(
        dir.join("Units/UnitBalance.yaml"),
        format!(
            r#"{{"recordCount":{},"records":[{}]}}"#,
            balance.len(),
            balance.join(",")
        ),
    )
    .unwrap();
    let abils: Vec<String> = unit_rows
        .iter()
        .map(|(id, _)| {
            let list = if *id == "etol" { "A001" } else { "_" };
            format!(r#"{{"unitAbilID":"{id}","abilList":"{list}"}}"#)
        })
        .collect();
    fs::write(
        dir.join("Units/UnitAbilities.yaml"),
        format!(
            r#"{{"recordCount":{},"records":[{}]}}"#,
            abils.len(),
            abils.join(",")
        ),
    )
    .unwrap();
    fs::write(
        dir.join("Units/AbilityData.yaml"),
        r#"{"recordCount":1,"records":[{"alias":"A001","code":"Aroo"}]}"#,
    )
    .unwrap();
    fs::write(
        dir.join("Misc/UnitRoles.yaml"),
        r#"{"recordCount":1,"records":[{"unitID":"htow","trains":"hpea","builds":""}]}"#,
    )
    .unwrap();
    dir
}

/// 装配入口派生分族集合、生产者 / 工人映射与可选 UI 映射；DefId 与内核一致。
#[test]
fn load_command_card_truth_derives_faction_sets_and_ui_mappings() {
    let dir = fixture_dir("truth", true, true);
    let truth = load_command_card_truth(&dir).unwrap();
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(command_card_def_id("T001"), definition_id("T001"));
    assert!(!truth.is_neutral());
    assert_eq!(
        truth.faction_trainable.get("human"),
        Some(&BTreeSet::from([definition_id("T001")]))
    );
    assert_eq!(
        truth.faction_buildable.get("orc"),
        Some(&BTreeSet::from([definition_id("B002")]))
    );
    assert_eq!(
        truth.producer_trains.get(&definition_id("P001")),
        Some(&BTreeSet::from([
            definition_id("T001"),
            definition_id("B001")
        ]))
    );
    assert_eq!(
        truth.worker_builds.get(&definition_id("P002")),
        Some(&BTreeSet::from([definition_id("B002")]))
    );
    assert_eq!(
        truth.button_positions.get(&definition_id("A001")),
        Some(&(2, 1))
    );
    assert_eq!(
        truth
            .hotkeys
            .get(&definition_id("A001"))
            .map(String::as_str),
        Some("Q")
    );
    assert_eq!(
        truth
            .icon_paths
            .get(&definition_id("A001"))
            .map(String::as_str),
        Some("CommandButtons/BTNSynthetic.blp")
    );
}

/// 缺可选 UI 表与缺 `trains` / `builds` 列时，全部段显式中性。
#[test]
fn missing_ui_table_and_columns_are_neutral() {
    let dir = fixture_dir("neutral", false, false);
    let truth = load_command_card_truth(&dir).unwrap();
    let _ = fs::remove_dir_all(&dir);
    assert!(truth.is_neutral());
}

/// 表现层真值段不改变内核冻结身份与内容哈希（ADR 0002 只读边界）。
#[test]
fn command_card_truth_does_not_change_core_identity() {
    let dir = full_melee_fixture_dir("identity");
    let map = fixture_map();
    let baseline = inject_real_melee(&map, &dir, [0; 2]).unwrap();
    let (injected, truth) = inject_real_melee_with_command_card_truth(&map, &dir, [0; 2]).unwrap();
    assert!(!truth.is_neutral());
    assert_eq!(
        baseline.definitions.content_hash(),
        injected.definitions.content_hash()
    );
    assert_eq!(
        combine_content_hash(
            baseline.world.identity(),
            baseline.definitions.content_hash()
        ),
        injected.content_hash
    );
    assert_eq!(truth, load_command_card_truth(&dir).unwrap());
    let _ = fs::remove_dir_all(&dir);
}
