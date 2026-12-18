//! 8 张 `Misc/*.yaml` 结构表生成（内容层自定义键，非 MPQ 直接导出）。
//!
//! War3 客户端不导出这些表；`ShopShelves.yaml` 从真实 `Units/ItemData.slk`
//! 逐条派生货架行，`UnitCombatTypes.yaml` 从 `UnitWeapons.slk` 的 `atkType1`
//! 与 `UnitBalance.slk` 的 `defType` 真值枚举派生合成类型码，其余 6 张生成
//! 结构完整的空表、source 明写「无对应导出源」，不编造任何数值 / 原版字段名
//! / rawcode（ADR 0001 / 0004）。语义与 `tools/scripts/gen_misc_tables.py`
//! 一致，但由 Rust 导出器自带，让 CLI 一次产出完整 16 张表、不依赖外部
//! Python 运行时。

use std::collections::{BTreeMap, BTreeSet};

use super::{ExportError, REQUIRED_MISC, SlkTableData};

const DERIVED_SOURCE: &str =
    "derived from Units/ItemData.slk (SLK export); effect* columns left neutral";
const COMBAT_DERIVED_SOURCE: &str = "derived from Units/UnitWeapons.slk atkType1 + Units/UnitBalance.slk defType (SLK export); synthetic enum codes [待核]";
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

/// 与 `w3-app::inject::definition_id` 同款 FNV-1a 32（平台无关）。
/// 导出器不依赖 `w3-app` / `w3-core`，此处内联同款算法保证两套 DefId 空间一致。
fn definition_id(id: &str) -> u32 {
    const OFFSET: u32 = 0x811c_9dc5;
    const PRIME: u32 = 0x0100_0193;
    let mut hash = OFFSET;
    for byte in id.as_bytes() {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

/// 收集某一列的非空去重枚举值，按字典序稳定映射为合成原创整数码。
/// 空值 / `-` / `_` 是 SLK 缺列标记，不参与枚举、不臆造第 8 列。
fn enum_codes(table: &SlkTableData, column: &str) -> BTreeMap<String, u8> {
    let mut values = BTreeSet::new();
    for row in &table.records {
        if let Some(value) = row.get(column) {
            let value = value.trim();
            if !value.is_empty() && value != "-" && value != "_" {
                values.insert(value.to_string());
            }
        }
    }
    values
        .into_iter()
        .enumerate()
        .map(|(index, value)| (value, index as u8))
        .collect()
}

/// 从真实攻击 / 护甲类型枚举派生 `UnitCombatTypes.yaml` 行（M1 第一块）。
///
/// 主键用四字符 String 经同款 FNV-1a 32 转十进制写入 `unitDef`（与权威
/// 定义空间一致）；攻击 / 护甲码是「按字典序稳定编号」的合成原创整数
/// `[待核]`，不冒充原版枚举数值。两表主键未对齐或任一枚举列缺失的行
/// 稳定跳过，不静默补默认值（ADR 0001 / 0004）。
fn build_unit_combat_types(
    unit_weapons: &SlkTableData,
    unit_balance: &SlkTableData,
) -> Vec<BTreeMap<String, String>> {
    let attack = enum_codes(unit_weapons, "atkType1");
    let armor = enum_codes(unit_balance, "defType");
    let mut armor_by_id: BTreeMap<String, String> = BTreeMap::new();
    for row in &unit_balance.records {
        if let (Some(id), Some(value)) = (row.get("unitBalanceID"), row.get("defType")) {
            armor_by_id
                .entry(id.trim().to_string())
                .or_insert(value.trim().to_string());
        }
    }
    let mut rows = Vec::new();
    for row in &unit_weapons.records {
        let Some(id) = row.get("unitWeapID") else {
            continue;
        };
        let id = id.trim();
        if id.is_empty() {
            continue;
        }
        let Some(attack_code) = row
            .get("atkType1")
            .map(|value| value.trim())
            .and_then(|value| attack.get(value))
        else {
            continue;
        };
        let Some(armor_code) = armor_by_id
            .get(id)
            .and_then(|value| armor.get(value.as_str()))
        else {
            continue;
        };
        let mut out = BTreeMap::new();
        out.insert("unitDef".to_string(), definition_id(id).to_string());
        out.insert("attackType".to_string(), attack_code.to_string());
        out.insert("armorType".to_string(), armor_code.to_string());
        rows.push(out);
    }
    rows.sort_by_key(|row| {
        row.get("unitDef")
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0)
    });
    rows
}

/// 生成 8 张 Misc 表；返回「文件名 → 表」按 `REQUIRED_MISC` 顺序。
pub fn build_misc_tables(
    item_data: &SlkTableData,
    unit_weapons: &SlkTableData,
    unit_balance: &SlkTableData,
) -> Result<Vec<(String, SlkTableData)>, ExportError> {
    let mut shelves = build_shop_shelves(item_data)?;
    let mut combat = build_unit_combat_types(unit_weapons, unit_balance);
    let mut out = Vec::with_capacity(REQUIRED_MISC.len());
    for &relative in REQUIRED_MISC {
        let name = relative
            .strip_prefix("Misc/")
            .unwrap_or(relative)
            .to_string();
        let table = match name.as_str() {
            "MechanismValues.yaml" => structure(vec![BTreeMap::new()], PLACEHOLDER_SOURCE),
            "ShopShelves.yaml" => structure(std::mem::take(&mut shelves), DERIVED_SOURCE),
            "UnitCombatTypes.yaml" => structure(std::mem::take(&mut combat), COMBAT_DERIVED_SOURCE),
            _ => structure(Vec::new(), PLACEHOLDER_SOURCE),
        };
        out.push((name, table));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "misc_tests.rs"]
mod tests;
