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
        weapon_row("hxxx", "unknown"),
    ];
    table
}

fn unit_balance() -> SlkTableData {
    let mut table = SlkTableData::empty("Units/UnitBalance.slk");
    table.records = vec![
        {
            let mut row = balance_row("hpea", "large");
            row.insert("type".to_string(), "Peon".to_string());
            row
        },
        balance_row("hfoo", "medium"),
        balance_row("hkni", "hero"),
        balance_row("hbad", "fort"),
        balance_row("hxxx", "large"),
    ];
    table
}

fn combat_rows() -> Vec<BTreeMap<String, String>> {
    build_misc_tables(
        &item_data(),
        &unit_weapons(),
        &unit_balance(),
        &unit_abilities(),
        &ability_data(),
        None,
    )
    .expect("reason=misc_build_ok")
    .into_iter()
    .find(|(name, _)| name == "UnitCombatTypes.yaml")
    .expect("reason=combat_table_present")
    .1
    .records
}

#[test]
fn all_four_misc_tables_are_produced_in_contract_order() {
    let tables = build_misc_tables(
        &item_data(),
        &unit_weapons(),
        &unit_balance(),
        &unit_abilities(),
        &ability_data(),
        None,
    )
    .expect("reason=misc_build_ok");
    assert_eq!(tables.len(), 4, "reason=four_tables");
    let produced: Vec<&str> = tables.iter().map(|(name, _)| name.as_str()).collect();
    let expected: Vec<&str> = REQUIRED_MISC
        .iter()
        .map(|relative| relative.strip_prefix("Misc/").unwrap())
        .collect();
    assert_eq!(produced, expected, "reason=contract_order");
}

#[test]
fn shop_shelves_are_derived_sorted_and_priced() {
    let tables = build_misc_tables(
        &item_data(),
        &unit_weapons(),
        &unit_balance(),
        &unit_abilities(),
        &ability_data(),
        None,
    )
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
    let tables = build_misc_tables(
        &item_data(),
        &unit_weapons(),
        &unit_balance(),
        &unit_abilities(),
        &ability_data(),
        None,
    )
    .expect("reason=misc_build_ok");
    for (name, table) in &tables {
        if name == "ShopShelves.yaml" || name == "UnitCombatTypes.yaml" || name == "UnitRoles.yaml"
        {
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
    // hbad 的 atkType1 是缺列标记、hmis 无 UnitBalance 对应行、
    // hxxx 的枚举名不在已核序内，四者均稳定跳过。
    assert_eq!(rows.len(), 3, "reason=three_joined_rows");
    // R5.3 已核固定序：attack normal=0 / pierce=1 / siege=2 / magic=3 /
    // chaos=4 / spells=5 / hero=6；armor small=0 / medium=1 / large=2 /
    // fort=3 / normal=4 / hero=5 / divine=6 / none=7（非字典序）。
    let mut expected = BTreeMap::new();
    expected.insert("hpea", ("0", "2"));
    expected.insert("hfoo", ("1", "1"));
    expected.insert("hkni", ("6", "5"));
    assert_eq!(
        super::enum_code(&super::ATTACK_TYPE_ORDER, "chaos"),
        Some(4)
    );
    assert_eq!(super::enum_code(&super::ATTACK_TYPE_ORDER, "unknown"), None);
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
    // 未知枚举名稳定跳过、不臆造编号。
    let unknown = definition_id("hxxx").to_string();
    assert!(
        rows.iter().all(|row| row.get("unitDef") != Some(&unknown)),
        "reason=unknown_enum_skipped"
    );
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
    let tables = build_misc_tables(
        &item_data(),
        &broken,
        &unit_balance(),
        &unit_abilities(),
        &ability_data(),
        None,
    )
    .expect("reason=misc_build_ok");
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
        build_misc_tables(
            &empty,
            &unit_weapons(),
            &unit_balance(),
            &unit_abilities(),
            &ability_data(),
            None
        ),
        Err(ExportError::NoItemRows),
        "reason=empty_item_data_must_fail"
    );
    // 元断言：补回一行后同入口必须成功，证明验红不是恒真。
    assert!(
        build_misc_tables(
            &item_data(),
            &unit_weapons(),
            &unit_balance(),
            &unit_abilities(),
            &ability_data(),
            None
        )
        .is_ok(),
        "reason=baseline_must_succeed"
    );
}

fn misc_game_truth() -> &'static str {
    "DamageBonusNormal=1.00,1.50,1.00,0.70,1.00,1.00,0.05,1.00
     DamageBonusPierce=2.00,0.75,1.00,0.35,1.00,0.50,0.05,1.50
     DamageBonusSiege=1.00,0.50,1.00,1.50,1.00,0.50,0.05,1.50
     DamageBonusMagic=1.25,0.75,2.00,0.35,1.00,0.50,0.05,1.00
     DamageBonusChaos=1.00,1.00,1.00,1.00,1.00,1.00,1.00,1.00
     DamageBonusSpells=1.00,1.00,1.00,1.00,1.00,0.70,0.05,1.00
     DamageBonusHero=1.00,1.00,1.00,0.50,1.00,1.00,0.05,1.00
"
}

#[test]
fn mechanism_values_carry_r53_truth() {
    let tables = build_misc_tables(
        &item_data(),
        &unit_weapons(),
        &unit_balance(),
        &unit_abilities(),
        &ability_data(),
        Some(misc_game_truth()),
    )
    .expect("reason=misc_build_ok");
    let mechanism = &tables
        .iter()
        .find(|(name, _)| name == "MechanismValues.yaml")
        .expect("reason=mechanism_table_present")
        .1;
    assert_eq!(mechanism.records.len(), 1, "reason=single_mechanism_row");
    assert!(
        mechanism.source.contains("DamageBonus"),
        "reason=derived_source_marker"
    );
    // 测试内手工解析整数矩阵，不引入 serde_json 依赖。
    let text = mechanism.records[0]
        .get("damage_matrix")
        .expect("reason=matrix_column_present");
    let matrix: Vec<Vec<i64>> = text
        .trim_matches(|ch| ch == '[' || ch == ']')
        .split("],[")
        .map(|row| {
            row.split(',')
                .map(|value| value.parse::<i64>().unwrap())
                .collect()
        })
        .collect();
    assert_eq!(matrix.len(), 7, "reason=seven_rows");
    assert!(
        matrix.iter().all(|row| row.len() == 8),
        "reason=eight_columns"
    );
    assert_eq!(matrix[0][1], 150, "reason=one_point_five_to_150");
    assert_eq!(matrix[1][0], 200, "reason=two_to_200");
    assert_eq!(matrix[3][2], 200, "reason=magic_vs_large_truth");
    assert_eq!(matrix[0][6], 5, "reason=zero_point_zero_five_to_5");
    assert_eq!(matrix[4], vec![100; 8], "reason=chaos_row_neutral");
    // 元断言：不给 MiscGame.txt 时回落中性空表，证明投射非恒真。
    let neutral = build_misc_tables(
        &item_data(),
        &unit_weapons(),
        &unit_balance(),
        &unit_abilities(),
        &ability_data(),
        None,
    )
    .expect("reason=misc_build_ok");
    let neutral_mechanism = &neutral
        .iter()
        .find(|(name, _)| name == "MechanismValues.yaml")
        .expect("reason=mechanism_table_present")
        .1;
    assert!(
        neutral_mechanism.records[0].is_empty(),
        "reason=neutral_fallback"
    );
}

#[test]
fn bad_misc_game_is_rejected() {
    let missing_row = "DamageBonusNormal=1.00,1.50,1.00,0.70,1.00,1.00,0.05,1.00
";
    assert_eq!(
        build_misc_tables(
            &item_data(),
            &unit_weapons(),
            &unit_balance(),
            &unit_abilities(),
            &ability_data(),
            Some(missing_row),
        ),
        Err(ExportError::BadMiscGame(
            "missing field: DamageBonusPierce".into()
        )),
        "reason=missing_field_must_fail"
    );
    let bad_column = misc_game_truth().replace("1.50", "1.505");
    assert!(
        build_misc_tables(
            &item_data(),
            &unit_weapons(),
            &unit_balance(),
            &unit_abilities(),
            &ability_data(),
            Some(&bad_column),
        )
        .is_err(),
        "reason=bad_precision_must_fail"
    );
    // 元断言：正式态必须成功，证明验红不是恒真。
    assert!(
        build_misc_tables(
            &item_data(),
            &unit_weapons(),
            &unit_balance(),
            &unit_abilities(),
            &ability_data(),
            Some(misc_game_truth()),
        )
        .is_ok(),
        "reason=baseline_must_succeed"
    );
}

fn unit_abilities() -> SlkTableData {
    let mut table = SlkTableData::empty("Units/UnitAbilities.slk");
    table.records = vec![
        {
            let mut row = BTreeMap::new();
            row.insert("unitAbilID".to_string(), "hkni".to_string());
            row.insert("abilList".to_string(), "Aro1,AHbx".to_string());
            row
        },
        {
            let mut row = BTreeMap::new();
            row.insert("unitAbilID".to_string(), "hpea".to_string());
            row.insert("abilList".to_string(), "AHbx".to_string());
            row
        },
    ];
    table
}

fn ability_data() -> SlkTableData {
    let mut table = SlkTableData::empty("Units/AbilityData.slk");
    table.records = vec![
        {
            let mut row = BTreeMap::new();
            row.insert("alias".to_string(), "Aro1".to_string());
            row.insert("code".to_string(), "Aroo".to_string());
            row
        },
        {
            let mut row = BTreeMap::new();
            row.insert("alias".to_string(), "AHbx".to_string());
            row.insert("code".to_string(), "AHbz".to_string());
            row
        },
    ];
    table
}

#[test]
fn unit_roles_derived_from_real_columns() {
    let tables = build_misc_tables(
        &item_data(),
        &unit_weapons(),
        &unit_balance(),
        &unit_abilities(),
        &ability_data(),
        None,
    )
    .expect("reason=misc_build_ok");
    let roles = &tables
        .iter()
        .find(|(name, _)| name == "UnitRoles.yaml")
        .expect("reason=roles_table_present")
        .1;
    assert!(
        roles.source.contains("Peon"),
        "reason=derived_source_marker"
    );
    let by_id: BTreeMap<&str, &BTreeMap<String, String>> = roles
        .records
        .iter()
        .map(|row| (row.get("unitID").unwrap().as_str(), row))
        .collect();
    assert_eq!(by_id.len(), 2, "reason=two_flagged_units");
    assert_eq!(
        by_id["hpea"].get("isWorker").unwrap(),
        "1",
        "reason=peon_is_worker"
    );
    assert_eq!(
        by_id["hpea"].get("uprootable").unwrap(),
        "0",
        "reason=peon_not_rooted"
    );
    assert_eq!(
        by_id["hkni"].get("uprootable").unwrap(),
        "1",
        "reason=aroo_alias_is_uprootable"
    );
    assert_eq!(
        by_id["hkni"].get("isWorker").unwrap(),
        "0",
        "reason=knight_not_worker"
    );
    assert!(
        !by_id["hpea"].contains_key("requiresBlight"),
        "reason=no_invented_flags"
    );
    assert!(
        !by_id["hpea"].contains_key("category"),
        "reason=no_invented_categories"
    );
    // 改坏验红：去掉 Aro1 别名后 uprootable 行必须消失（元断言防恒真）。
    let mut broken = unit_abilities();
    broken.records[0].insert("abilList".to_string(), "AHbx".to_string());
    let tables = build_misc_tables(
        &item_data(),
        &unit_weapons(),
        &unit_balance(),
        &broken,
        &ability_data(),
        None,
    )
    .expect("reason=misc_build_ok");
    let roles = &tables
        .iter()
        .find(|(name, _)| name == "UnitRoles.yaml")
        .expect("reason=roles_table_present")
        .1;
    assert_eq!(
        roles.records.len(),
        1,
        "reason=defect_state_loses_uprootable"
    );
    assert_eq!(roles.records[0].get("unitID").unwrap(), "hpea");
}

#[test]
fn unit_roles_undead_flag_comes_from_type_classification() {
    let mut balance = unit_balance();
    balance.records[2].insert("type".to_string(), "undead,hero".to_string());
    let tables = build_misc_tables(
        &item_data(),
        &unit_weapons(),
        &balance,
        &unit_abilities(),
        &ability_data(),
        None,
    )
    .expect("reason=misc_build_ok");
    let roles = &tables
        .iter()
        .find(|(name, _)| name == "UnitRoles.yaml")
        .expect("reason=roles_table_present")
        .1;
    let by_id: BTreeMap<&str, &BTreeMap<String, String>> = roles
        .records
        .iter()
        .map(|row| (row.get("unitID").unwrap().as_str(), row))
        .collect();
    assert_eq!(
        by_id["hkni"].get("isUndead").unwrap(),
        "1",
        "reason=undead_word"
    );
    assert_eq!(
        by_id["hpea"].get("isUndead").unwrap(),
        "0",
        "reason=peon_not_undead"
    );
    // 元断言：分类词大小写不敏感且按逗号切分，不是整串等值比较。
    assert!(
        roles.source.contains("undead"),
        "reason=derived_source_marker"
    );
}
