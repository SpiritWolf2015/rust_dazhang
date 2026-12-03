//! `misc.rs` 单元测试：8 张表结构、ShopShelves 派生值与缺陷态验红。

use std::collections::BTreeMap;

use crate::export::{ExportError, REQUIRED_MISC, SlkTableData};

use super::build_misc_tables;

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

#[test]
fn all_eight_misc_tables_are_produced_in_contract_order() {
    let tables = build_misc_tables(&item_data()).expect("reason=misc_build_ok");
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
    let tables = build_misc_tables(&item_data()).expect("reason=misc_build_ok");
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
    let tables = build_misc_tables(&item_data()).expect("reason=misc_build_ok");
    for (name, table) in &tables {
        if name == "ShopShelves.yaml" {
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
fn item_data_without_usable_rows_is_rejected() {
    let mut empty = item_data();
    empty.records.clear();
    assert_eq!(
        build_misc_tables(&empty),
        Err(ExportError::NoItemRows),
        "reason=empty_item_data_must_fail"
    );
    // 元断言：补回一行后同入口必须成功，证明验红不是恒真。
    assert!(
        build_misc_tables(&item_data()).is_ok(),
        "reason=baseline_must_succeed"
    );
}
