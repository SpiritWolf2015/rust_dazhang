//! `metadata.rs` 单元测试：字段 ID 映射、合并视图与缺陷态验红。

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::MetaData;
use crate::table::SlkTable;

fn table(records: Vec<Value>) -> SlkTable {
    let rows: Vec<BTreeMap<String, Value>> = records
        .into_iter()
        .map(|value| {
            value
                .as_object()
                .expect("reason=fixture_row_is_object")
                .iter()
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect()
        })
        .collect();
    SlkTable {
        source: Some("Units/UnitMetaData.slk".to_string()),
        columns: 0,
        rows: rows.len(),
        headers: vec!["ID".to_string(), "ureq".to_string(), "unknown".to_string()],
        record_count: rows.len(),
        records: rows,
    }
}

fn metadata() -> MetaData {
    MetaData::from_table(&table(vec![
        json!({"ID": "ureq", "field": "Requires", "slk": "Profile", "index": -1,
               "category": "tech", "type": "techList"}),
        json!({"ID": "urqa", "field": "Requiresamount", "slk": "Profile", "index": -1,
               "category": "tech", "type": "intList"}),
        json!({"ID": "urqc", "field": "Requirescount", "slk": "Profile", "index": 0,
               "category": "tech", "type": "int"}),
        json!({"ID": "urq1", "field": "Requires1", "slk": "Profile", "index": -1,
               "category": "tech", "type": "techList"}),
        json!({"ID": "urq2", "field": "Requires2", "slk": "Profile", "index": -1,
               "category": "tech", "type": "techList"}),
    ]))
    .expect("reason=metadata_fixture_ok")
}

#[test]
fn field_ids_resolve_to_readable_names() {
    let meta = metadata();
    assert_eq!(meta.field("ureq"), Some("Requires"));
    assert_eq!(meta.field("urq1"), Some("Requires1"));
    assert_eq!(meta.field("missing"), None);
    assert_eq!(meta.fields.len(), 5, "reason=stable_indexed_fields");
    assert_eq!(meta.fields["urqc"].index, 0);
    assert_eq!(meta.fields["urqc"].type_name, "int");
    assert_eq!(meta.fields["ureq"].slk, "Profile");
}

#[test]
fn columns_view_merges_registered_ids_only() {
    let meta = metadata();
    let view = meta.columns(&table(vec![json!({"ID": "ureq"})]));
    assert_eq!(view["ID"], "ID", "reason=unregistered_column_unchanged");
    assert_eq!(view["ureq"], "Requires", "reason=registered_id_is_merged");
    assert_eq!(view["unknown"], "unknown");
    // 合并视图只做列名映射，不改写表内容。
    assert_eq!(view.len(), 3);
    assert_eq!(
        meta.requirement_fields(),
        vec![(1, "Requires1".to_string()), (2, "Requires2".to_string())]
    );
}

#[test]
fn defect_states_are_rejected() {
    // 缺 ID 列显式报错，不静默跳过。
    let broken = table(vec![json!({"field": "Requires"})]);
    assert!(
        MetaData::from_table(&broken).is_err(),
        "reason=missing_id_must_fail"
    );
    // 空元数据表合法且中性。
    let empty = table(vec![]);
    let meta = MetaData::from_table(&empty).expect("reason=empty_metadata_ok");
    assert!(meta.fields.is_empty());
    assert!(meta.requirement_fields().is_empty());
    // 元断言：正式态必须解析出字段，证明验红不是恒真。
    assert_eq!(metadata().field("ureq"), Some("Requires"));
}
