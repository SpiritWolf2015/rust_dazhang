//! 8 张 `Misc/*.yaml` 结构表生成（内容层自定义键，非 MPQ 直接导出）。
//!
//! War3 客户端不导出这些表；`ShopShelves.yaml` 从真实 `Units/ItemData.slk`
//! 逐条派生货架行，其余 7 张生成结构完整的空表，source 明写「无对应导出
//! 源」，不编造任何数值 / 原版字段名 / rawcode（ADR 0001 / 0004）。
//! 语义与 `tools/gen_misc_tables.py` 一致，但由 Rust 导出器自带，让 CLI
//! 一次产出完整 16 张表、不依赖外部 Python 运行时。

use std::collections::BTreeMap;

use super::{ExportError, REQUIRED_MISC, SlkTableData};

const DERIVED_SOURCE: &str =
    "derived from Units/ItemData.slk (SLK export); effect* columns left neutral";
const PLACEHOLDER_SOURCE: &str = "structural placeholder: no War3 SLK export counterpart";

/// SLK 列可能是数字文本；无法解析时回落显式默认值，不臆造语义。
fn to_i64(value: Option<&String>, fallback: i64) -> i64 {
    value
        .and_then(|text| text.trim().parse::<i64>().ok())
        .unwrap_or(fallback)
}

/// 构造一张合法空结构表（`recordCount` 由 records 长度派生）。
fn structure(records: Vec<BTreeMap<String, String>>, source: &str) -> SlkTableData {
    let mut table = SlkTableData::empty(source);
    table.rows = records.len();
    table.records = records;
    table
}

/// 从真实 `ItemData` 逐条派生货架行，按 itemID 稳定排序保证确定性。
fn build_shop_shelves(
    item_data: &SlkTableData,
) -> Result<Vec<BTreeMap<String, String>>, ExportError> {
    let mut rows: Vec<&BTreeMap<String, String>> = item_data
        .records
        .iter()
        .filter(|row| row.get("itemID").is_some_and(|id| !id.trim().is_empty()))
        .collect();
    rows.sort_by(|left, right| left.get("itemID").cmp(&right.get("itemID")));
    if rows.is_empty() {
        return Err(ExportError::NoItemRows);
    }

    let mut shelves = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        let item_id = row
            .get("itemID")
            .expect("reason=filtered_item_id_present")
            .trim()
            .to_string();
        let gold = to_i64(row.get("goldcost"), 0);
        let klass = row
            .get("class")
            .map(|text| text.to_ascii_lowercase())
            .unwrap_or_default();
        // 1 消耗品 / 2 永久宝物（app 层 category==2 判定 Permanent）。
        let category = if klass.contains("permanent") { 2 } else { 1 };
        let charges = to_i64(row.get("uses"), 1);
        let mut shelf = BTreeMap::new();
        let mut put = |key: &str, value: String| {
            shelf.insert(key.to_string(), value);
        };
        put("shelfID", (index + 1).to_string());
        put("shopID", "1".to_string());
        put("itemID", item_id);
        put("itemDef", "0".to_string());
        put("category", category.to_string());
        put("price", gold.to_string());
        // R7.4 已核 PawnItemRate=0.50：回购价为购入价 50%。
        put("sellPrice", (gold / 2).to_string());
        put("stockMax", to_i64(row.get("stockMax"), 0).to_string());
        put("replenishFrames", "0".to_string());
        put("unlockFrame", "0".to_string());
        put(
            "charges",
            if charges == 0 { 1 } else { charges }.to_string(),
        );
        put("cooldownFrames", "0".to_string());
        put("cooldownGroup", "0".to_string());
        put("effectKind", "0".to_string());
        put("effectAmount", "0".to_string());
        put("effectDuration", "0".to_string());
        put("townPortal", "0".to_string());
        put("usable", to_i64(row.get("usable"), 0).to_string());
        put("saleable", to_i64(row.get("sellable"), 0).to_string());
        put("tomeStr", "0".to_string());
        put("tomeAgi", "0".to_string());
        put("tomeInt", "0".to_string());
        drop(put);
        shelves.push(shelf);
    }
    Ok(shelves)
}

/// 生成 8 张 Misc 表；返回「文件名 → 表」按 `REQUIRED_MISC` 顺序。
pub fn build_misc_tables(
    item_data: &SlkTableData,
) -> Result<Vec<(String, SlkTableData)>, ExportError> {
    let mut shelves = build_shop_shelves(item_data)?;
    let mut out = Vec::with_capacity(REQUIRED_MISC.len());
    for &relative in REQUIRED_MISC {
        let name = relative
            .strip_prefix("Misc/")
            .unwrap_or(relative)
            .to_string();
        let table = match name.as_str() {
            "MechanismValues.yaml" => structure(vec![BTreeMap::new()], PLACEHOLDER_SOURCE),
            "ShopShelves.yaml" => structure(std::mem::take(&mut shelves), DERIVED_SOURCE),
            _ => structure(Vec::new(), PLACEHOLDER_SOURCE),
        };
        out.push((name, table));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "misc_tests.rs"]
mod tests;
