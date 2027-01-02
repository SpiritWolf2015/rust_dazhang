//! 命令卡与 UI 真值段的合成 fixture 回归测试（不含任何本机导出真值 / 资产）。

use std::collections::BTreeSet;

use super::*;

/// 从合成 YAML 文本解析中立表。
fn table(yaml: &str) -> SlkTable {
    serde_yml::from_str(yaml).expect("synthetic table parses")
}

/// 独立实现的 FNV-1a 32 位参考值，用于防退化元断言。
fn fnv1a_32_reference(raw: &str) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in raw.as_bytes() {
        hash = (hash ^ u32::from(*byte)).wrapping_mul(0x0100_0193);
    }
    hash
}

/// 完整列集合下：分族集合、生产者 / 工人映射、技能原始码与可选 UI 映射逐项派生。
#[test]
fn derives_faction_sets_producer_maps_and_ui_mappings() {
    let unit_data = table(
        r#"
source: "Synthetic/UnitData"
columns: 2
rows: 5
headers: ["unitID", "race"]
recordCount: 5
records:
  - {unitID: "T001", race: "human"}
  - {unitID: "T002", race: "human"}
  - {unitID: "B001", race: "human"}
  - {unitID: "T003", race: "orc"}
  - {unitID: "B002", race: "orc"}
"#,
    );
    let unit_balance = table(
        r#"
source: "Synthetic/UnitBalance"
columns: 2
rows: 5
headers: ["unitBalanceID", "isbldg"]
recordCount: 5
records:
  - {unitBalanceID: "T001", isbldg: "0"}
  - {unitBalanceID: "T002", isbldg: "0"}
  - {unitBalanceID: "B001", isbldg: "1"}
  - {unitBalanceID: "T003", isbldg: "0"}
  - {unitBalanceID: "B002", isbldg: "1"}
"#,
    );
    let unit_roles = table(
        r#"
source: "synthetic derived roles"
columns: 0
rows: 2
headers: []
recordCount: 2
records:
  - {unitID: "P001", trains: "T001,T002,B001,_", builds: "B001"}
  - {unitID: "P002", trains: "T003,B002,-", builds: "B002,B002"}
"#,
    );
    let unit_abilities = table(
        r#"
source: "Synthetic/UnitAbilities"
columns: 3
rows: 1
headers: ["unitAbilID", "abilList", "heroAbilList"]
recordCount: 1
records:
  - {unitAbilID: "T001", abilList: "A001,_", heroAbilList: "-"}
"#,
    );
    let ability_data = table(
        r#"
source: "Synthetic/AbilityData"
columns: 2
rows: 1
headers: ["alias", "code"]
recordCount: 1
records:
  - {alias: "A001", code: "ACOD", extraIgnoredColumn: "ignored"}
"#,
    );
    let ui = table(
        r#"
source: "Synthetic/CommandCard"
columns: 4
rows: 1
headers: ["alias", "Buttonpos", "Hotkey", "Icon"]
recordCount: 1
records:
  - alias: "A001"
    Buttonpos: "2,1"
    Hotkey: "Q"
    Icon: "ReplaceableTextures/CommandButtons/BTNSynthetic.blp"
"#,
    );
    let truth = CommandCardTruth::from_tables(
        &DefinitionTables {
            unit_data: Some(&unit_data),
            unit_balance: Some(&unit_balance),
            unit_roles: Some(&unit_roles),
            unit_abilities: Some(&unit_abilities),
            ability_data: Some(&ability_data),
            ..DefinitionTables::default()
        },
        Some(&ui),
    );
    let id = command_card_def_id;
    assert!(!truth.is_neutral());
    assert_eq!(
        truth.faction_trainable.get("human"),
        Some(&BTreeSet::from([id("T001"), id("T002")]))
    );
    assert_eq!(
        truth.faction_trainable.get("orc"),
        Some(&BTreeSet::from([id("T003")]))
    );
    assert_eq!(
        truth.faction_buildable.get("human"),
        Some(&BTreeSet::from([id("B001")]))
    );
    assert_eq!(
        truth.faction_buildable.get("orc"),
        Some(&BTreeSet::from([id("B002")]))
    );
    assert_eq!(
        truth.producer_trains.get(&id("P001")),
        Some(&BTreeSet::from([id("T001"), id("T002"), id("B001")]))
    );
    assert_eq!(
        truth.worker_builds.get(&id("P002")),
        Some(&BTreeSet::from([id("B002")]))
    );
    assert_eq!(
        truth.unit_abilities.get(&id("T001")),
        Some(&(vec!["A001".to_owned()], Vec::new()))
    );
    assert_eq!(
        truth.ability_codes.get("A001").map(String::as_str),
        Some("ACOD")
    );
    assert_eq!(truth.button_positions.get(&id("A001")), Some(&(2, 1)));
    assert_eq!(
        truth.hotkeys.get(&id("A001")).map(String::as_str),
        Some("Q")
    );
    assert_eq!(
        truth.icon_paths.get(&id("A001")).map(String::as_str),
        Some("ReplaceableTextures/CommandButtons/BTNSynthetic.blp")
    );
}

/// 缺 `race` / `isbldg` / `trains` / `builds` / `Buttonpos` / `Hotkey` / `Icon`
/// 列时，各段保持显式中性，不臆造集合或格位。
#[test]
fn missing_columns_are_neutral() {
    let unit_data = table(
        r#"
source: "Synthetic/UnitData"
columns: 1
rows: 1
headers: ["unitID"]
recordCount: 1
records:
  - {unitID: "T001"}
"#,
    );
    let unit_balance = table(
        r#"
source: "Synthetic/UnitBalance"
columns: 1
rows: 1
headers: ["unitBalanceID"]
recordCount: 1
records:
  - {unitBalanceID: "T001"}
"#,
    );
    let unit_roles = table(
        r#"
source: "synthetic derived roles"
columns: 0
rows: 1
headers: []
recordCount: 1
records:
  - {unitID: "P001"}
"#,
    );
    let ui = table(
        r#"
source: "Synthetic/CommandCard"
columns: 1
rows: 1
headers: ["alias"]
recordCount: 1
records:
  - {alias: "A001"}
"#,
    );
    let truth = CommandCardTruth::from_tables(
        &DefinitionTables {
            unit_data: Some(&unit_data),
            unit_balance: Some(&unit_balance),
            unit_roles: Some(&unit_roles),
            ..DefinitionTables::default()
        },
        Some(&ui),
    );
    assert!(truth.is_neutral());
    assert!(truth.faction_trainable.is_empty());
    assert!(truth.faction_buildable.is_empty());
    assert!(truth.producer_trains.is_empty());
    assert!(truth.worker_builds.is_empty());
    assert!(truth.button_positions.is_empty());
    assert!(truth.hotkeys.is_empty());
    assert!(truth.icon_paths.is_empty());
}

/// `DefId` 编码与内核 FNV-1a 32 位逐字节一致（缺陷态元断言）。
#[test]
fn def_id_matches_fnv1a_32_reference() {
    for raw in ["", "T001", "B001", "A001", "units/synthetic"] {
        assert_eq!(command_card_def_id(raw), fnv1a_32_reference(raw));
    }
}

/// `Buttonpos0` / `Buttonpos1` 索引列形态同样可解析。
#[test]
fn button_pos_supports_indexed_columns() {
    let ui = table(
        r#"
source: "Synthetic/CommandCardIndexed"
columns: 3
rows: 1
headers: ["alias", "Buttonpos0", "Buttonpos1"]
recordCount: 1
records:
  - {alias: "A002", Buttonpos0: "3", Buttonpos1: "0"}
"#,
    );
    let truth = CommandCardTruth::from_tables(&DefinitionTables::default(), Some(&ui));
    assert_eq!(
        truth.button_positions.get(&command_card_def_id("A002")),
        Some(&(3, 0))
    );
    assert!(truth.hotkeys.is_empty());
    assert!(truth.icon_paths.is_empty());
}
