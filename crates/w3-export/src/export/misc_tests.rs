//! `misc.rs` 单元测试：8 张表结构、ShopShelves / UnitCombatTypes 派生值与缺陷态验红。

use std::collections::BTreeMap;

use crate::export::{ExportError, REQUIRED_MISC, SlkTableData};

use super::{build_misc_tables, definition_id};

fn item_row(item_id: &str, gold: &str, klass: &str, uses: &str) -> BTreeMap<String, String> {
    let mut row = BTreeMap::new();
    row.insert("itemID".to_string(), item_id.to_string());
    row.insert("goldcost".to_string(), gold.to_string());
    row.insert("class".to_string(), klass.to_string());
    row.insert("uses".to_string(), uses.to_string());
    row.insert("stockMax".to_string(), "4".to_string());
    row
}

fn item_data() -> SlkTableData {
    let mut table = SlkTableData::empty("Units/ItemData.slk");
    table.records = vec![
        item_row("pgem", "100", "permanent", "1"),
        item_row("phea", "50", "consumable", "0"),
        item_row("ankh", "200", "permanent", "3"),
    ];
    table
}

fn weapon_row(id: &str, attack: &str) -> BTreeMap<String, String> {
    let mut row = BTreeMap::new();
    row.insert("unitWeapID".to_string(), id.to_string());
    row.insert("atkType1".to_string(), attack.to_string());
    row
}

fn balance_row(id: &str, armor: &str) -> BTreeMap<String, String> {
    let mut row = BTreeMap::new();
    row.insert("unitBalanceID".to_string(), id.to_string());
    row.insert("defType".to_string(), armor.to_string());
    row
}

fn unit_weapons() -> SlkTableData {
    let mut table = SlkTableData::empty("Units/UnitWeapons.slk");
    table.records = vec![
        weapon_row("hpea", "normal"),
        weapon_row("hfoo", "pierce"),
        weapon_row("hkni", "hero"),
        weapon_row("hbad", "_"),
        weapon_row("hmis", "magic"),
    ];
    table
}

fn unit_balance() -> SlkTableData {
    let mut table = SlkTableData::empty("Units/UnitBalance.slk");
    table.records = vec![
        balance_row("hpea", "large"),
        balance_row("hfoo", "medium"),
        balance_row("hkni", "hero"),
        balance_row("hbad", "fort"),
    ];
    table
}

fn combat_rows() -> Vec<BTreeMap<String, String>> {
    build_misc_tables(&item_data(), &unit_weapons(), &unit_balance())
        .expect("reason=misc_build_ok")
        .into_iter()
        .find(|(name, _)| name == "UnitCombatTypes.yaml")
        .expect("reason=combat_table_present")
        .1
        .records
}

#[test]
fn all_eight_misc_tables_are_produced_in_contract_order() {
    let tables = build_misc_tables(&item_data(), &unit_weapons(), &unit_balance())
        .expect("reason=misc_build_ok");
    assert_eq!(tables.len(), 8, "reason=eight_tables");
    let produced: Vec<&str> = tables.iter().map(|(name, _)| name.as_str()).collect();
    let expected: Vec<&str> = REQUIRED_MISC
        .iter()
        .map(|relative| relative.strip_prefix("Misc/").unwrap())
        .collect();
    assert_eq!(produced, expected, "reason=contract_order");
}

#[test]
fn shop_shelves_are_derived_sorted_and_priced() {
    let tables = build_misc_tables(&item_data(), &unit_weapons(), &unit_balance())
        .expect("reason=misc_build_ok");
    let shelves = &tables
        .iter()
        .find(|(name, _)| name == "ShopShelves.yaml")
        .expect("reason=shelves_present")
        .1;
    assert_eq!(shelves.records.len(), 3, "reason=three_shelf_rows");
    // 按 itemID 稳定排序：ankh / pgem / phea。
    assert_eq!(shelves.records[0].get("itemID").unwrap(), "ankh");
    assert_eq!(shelves.records[1].get("itemID").unwrap(), "pgem");
    assert_eq!(shelves.records[2].get("itemID").unwrap(), "phea");
    // R7.4 回购价 = 购入价 50%；permanent 类别码为 2。
    assert_eq!(shelves.records[0].get("price").unwrap(), "200");
    assert_eq!(shelves.records[0].get("sellPrice").unwrap(), "100");
    assert_eq!(shelves.records[0].get("category").unwrap(), "2");
    assert_eq!(shelves.records[2].get("category").unwrap(), "1");
    // uses=0 回落到 1，stockMax=4 原样承接。
    assert_eq!(shelves.records[2].get("charges").unwrap(), "1");
    assert_eq!(shelves.records[2].get("stockMax").unwrap(), "4");
    assert_eq!(shelves.records[0].get("shelfID").unwrap(), "1");
}

#[test]
fn structural_placeholders_carry_no_invented_values() {
    let tables = build_misc_tables(&item_data(), &unit_weapons(), &unit_balance())
        .expect("reason=misc_build_ok");
    for (name, table) in &tables {
        if name == "ShopShelves.yaml" || name == "UnitCombatTypes.yaml" {
            continue;
        }
        assert!(
            table.source.contains("no War3 SLK export counterpart"),
            "reason=placeholder_source_{name}"
        );
        if name == "MechanismValues.yaml" {
            assert_eq!(table.records.len(), 1, "reason=single_empty_row");
            assert!(table.records[0].is_empty(), "reason=empty_row");
        } else {
            assert!(table.records.is_empty(), "reason=no_invented_rows_{name}");
        }
    }
}

#[test]
fn unit_combat_types_are_derived_from_real_enums() {
    let rows = combat_rows();
    // hbad 的 atkType1 是缺列标记、hmis 无 UnitBalance 对应行，均稳定跳过。
    assert_eq!(rows.len(), 3, "reason=three_joined_rows");
    // 枚举按字典序稳定编号：attack hero=0 / magic=1 / normal=2 / pierce=3。
    // armor fort=0 / hero=1 / large=2 / medium=3。
    let mut expected = BTreeMap::new();
    expected.insert("hpea", ("2", "2"));
    expected.insert("hfoo", ("3", "3"));
    expected.insert("hkni", ("0", "1"));
    for row in &rows {
        let def = row.get("unitDef").expect("reason=unit_def_present");
        let id = ["hpea", "hfoo", "hkni"]
            .into_iter()
            .find(|id| definition_id(id).to_string() == *def)
            .expect("reason=known_fnv_space_id");
        let (attack, armor) = expected.get(id).expect("reason=expected_row");
        assert_eq!(
            row.get("attackType").unwrap(),
            *attack,
            "reason=attack_code"
        );
        assert_eq!(row.get("armorType").unwrap(), *armor, "reason=armor_code");
    }
    // 按 FNV 权威定义空间的数值升序稳定排序。
    let values: Vec<u32> = rows
        .iter()
        .map(|row| row.get("unitDef").unwrap().parse::<u32>().unwrap())
        .collect();
    let mut sorted = values.clone();
    sorted.sort_unstable();
    assert_eq!(values, sorted, "reason=numeric_stable_order");
}

#[test]
fn combat_enum_derivation_rejects_defect_states() {
    // 缺陷态：全部攻击类型列为缺列标记，派生行必须为空。
    let mut broken = unit_weapons();
    for row in &mut broken.records {
        row.insert("atkType1".to_string(), "_".to_string());
    }
    let tables =
        build_misc_tables(&item_data(), &broken, &unit_balance()).expect("reason=misc_build_ok");
    let combat = &tables
        .iter()
        .find(|(name, _)| name == "UnitCombatTypes.yaml")
        .expect("reason=combat_table_present")
        .1;
    assert!(
        combat.records.is_empty(),
        "reason=defect_state_must_be_empty"
    );
    assert!(
        combat.source.contains("atkType1"),
        "reason=derived_source_marker"
    );
    // 元断言：正式态必须派生出非空行，证明验红不是恒真。
    assert!(!combat_rows().is_empty(), "reason=baseline_must_derive");
}

#[test]
fn item_data_without_usable_rows_is_rejected() {
    let mut empty = item_data();
    empty.records.clear();
    assert_eq!(
        build_misc_tables(&empty, &unit_weapons(), &unit_balance()),
        Err(ExportError::NoItemRows),
        "reason=empty_item_data_must_fail"
    );
    // 元断言：补回一行后同入口必须成功，证明验红不是恒真。
    assert!(
        build_misc_tables(&item_data(), &unit_weapons(), &unit_balance()).is_ok(),
        "reason=baseline_must_succeed"
    );
}
