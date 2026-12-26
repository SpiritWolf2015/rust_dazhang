//! 元数据字段映射与对象合并层（Warsmash `MutableObjectData` 语义的 Rust 承接）。
//!
//! `Units/*MetaData.slk` 定义四字符字段 ID 到可读字段名的映射，例如
//! `ureq`/`urqa`/`urqc`/`urq1..8` → `Requires`/`Requiresamount`/
//! `Requirescount`/`Requires1..8`（`slk: Profile`，`type: techList`）。
//! 本模块只做「字段 ID → 可读名」的元数据解析与基础表列名合并视图，
//! 不臆造地图对象覆盖（`war3map.w3u` 原生二进制属既有参考缺口②），
//! 不进 `content_hash` / `defs_hash` / 快照（ADR 0002）。

use std::collections::BTreeMap;

use serde_json::Value;

use crate::table::SlkTable;

/// 一条元数据字段定义。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MetaDataField {
    /// 四字符字段 ID（如 `ureq`）。
    pub id: String,
    /// 可读字段名（如 `Requires`）。
    pub field: String,
    /// 所属 SLK 逻辑分组（如 `Profile`）。
    pub slk: String,
    /// 字段序号；`-1` 表示无序号。
    pub index: i64,
    /// 分类（如 `tech`）。
    pub category: String,
    /// 字段类型（如 `techList`）。
    pub type_name: String,
    /// `useSpecific` 白名单（稳定序；空表示适用全部技能）。
    pub use_specific: Vec<String>,
    /// `notSpecific` 黑名单（稳定序；空表示不排除）。
    pub not_specific: Vec<String>,
    /// `data` 列：1–9 对应 `DataA..DataI` 槽位；0 / 负表示非数据槽位。
    pub data_slot: i64,
    /// 字段可读名的本地化键（如 `WESTRING_AEVAL_HBZ1`）。
    pub display_name: String,
}

/// 字段本地化键的 FNV-1a 64 标签，供定义层内容身份校验使用。
///
/// 只编码键文本、不解析明文、不冻结任何数值真值（ADR 0001 / 0004）。
pub fn field_tag(display_name: &str) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = OFFSET;
    for byte in display_name.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

/// 逗号分隔的 code / alias 列表：去空白、滤空与 `_`，保留原大小写供
/// `data_slots()` 派生键（归属判定时按 ASCII 大小写不敏感比对）。
fn id_list(value: Option<&Value>) -> Vec<String> {
    let mut out: Vec<String> = text(value)
        .split(',')
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty() && item != "_")
        .collect();
    out.sort();
    out.dedup();
    out
}

/// 元数据表：按字段 ID 稳定序索引。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MetaData {
    pub fields: BTreeMap<String, MetaDataField>,
}

/// 由 `useSpecific` 组派生的一条 Data 槽位规格。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MetaDataSlot {
    /// base code（与 `useSpecific` 列表同口径、保留原大小写）。
    pub code: String,
    /// 0–8 槽位（`data` 列 1–9 减 1，对应 `DataA..DataI`）。
    pub slot: u8,
    /// `displayName` 的 FNV-1a 64 标签。
    pub tag: u64,
    /// 字段类型（如 `int` / `unreal`）。
    pub type_name: String,
}

fn text(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(value)) => value.trim().to_string(),
        Some(Value::Number(value)) => value.to_string(),
        Some(Value::Bool(value)) => value.to_string(),
        _ => String::new(),
    }
}

fn index(value: Option<&Value>) -> i64 {
    match value {
        Some(Value::Number(value)) => value.as_i64().unwrap_or(-1),
        Some(Value::String(value)) => value.trim().parse::<i64>().unwrap_or(-1),
        _ => -1,
    }
}

impl MetaData {
    /// 从 `SlkTable` 解析元数据；缺 `ID` / `field` 列的行显式跳过，
    /// 空 ID 或表校验失败返回英文错误，不静默降级。
    pub fn from_table(table: &SlkTable) -> Result<Self, String> {
        table
            .validate()
            .map_err(|error| format!("metadata table invalid: {error:?}"))?;
        let mut fields = BTreeMap::new();
        for (row_index, row) in table.records.iter().enumerate() {
            let id = text(row.get("ID"));
            let field = text(row.get("field"));
            if id.is_empty() || field.is_empty() {
                return Err(format!("metadata row {row_index} missing ID or field"));
            }
            fields.entry(id.clone()).or_insert(MetaDataField {
                id,
                field,
                slk: text(row.get("slk")),
                index: index(row.get("index")),
                category: text(row.get("category")),
                type_name: text(row.get("type")),
                use_specific: id_list(row.get("useSpecific")),
                not_specific: id_list(row.get("notSpecific")),
                data_slot: index(row.get("data")),
                display_name: text(row.get("displayName")),
            });
        }
        Ok(Self { fields })
    }

    /// 四字符字段 ID → 可读字段名；未登记返回 `None`。
    pub fn field(&self, id: &str) -> Option<&str> {
        self.fields.get(id).map(|entry| entry.field.as_str())
    }

    /// `useSpecific` / `notSpecific` 归属判定：与上游 `fieldBelongsTo` 同口径。
    ///
    /// 白名单非空且不含本技能 / 别名 → 不归属；黑名单命中 → 不归属；
    /// 两列皆空 → 适用全部技能。参数按小写归一后比对。
    pub fn field_belongs_to(&self, code_or_alias: &str, field_id: &str) -> bool {
        let Some(entry) = self.fields.get(field_id) else {
            return false;
        };
        let mine = code_or_alias.trim();
        let has = |ids: &[String]| ids.iter().any(|id| id.eq_ignore_ascii_case(mine));
        if !entry.use_specific.is_empty() && !has(&entry.use_specific) {
            return false;
        }
        !has(&entry.not_specific)
    }

    /// 按 `useSpecific` 组派生 `Data` 槽位规格（按 code、槽位稳定序）。
    ///
    /// 只取 `field == "Data"` 且 `data` 在 1–9 的行；`tag` 为
    /// `displayName` 的 FNV-1a 64 标签，供定义层内容身份校验；
    /// 不解析本地化明文、不冻结任何数值真值（ADR 0001 / 0004）。
    pub fn data_slots(&self) -> Vec<MetaDataSlot> {
        let mut out: Vec<MetaDataSlot> = Vec::new();
        for entry in self.fields.values() {
            if entry.field != "Data" || !(1..=9).contains(&entry.data_slot) {
                continue;
            }
            let slot = (entry.data_slot - 1) as u8;
            let tag = field_tag(&entry.display_name);
            for code in &entry.use_specific {
                out.push(MetaDataSlot {
                    code: code.clone(),
                    slot,
                    tag,
                    type_name: entry.type_name.clone(),
                });
            }
        }
        out.sort_by(|a, b| (&a.code, a.slot).cmp(&(&b.code, b.slot)));
        out.dedup_by(|a, b| a.code == b.code && a.slot == b.slot);
        out
    }

    /// 合并层：把基础表的列名按元数据映射成可读字段名（未登记列原样保留）。
    /// 只做列名视图，不改写表内容、不虚构字段值。
    pub fn columns(&self, table: &SlkTable) -> BTreeMap<String, String> {
        table
            .headers
            .iter()
            .map(|header| {
                let resolved = self
                    .fields
                    .get(header)
                    .map(|entry| entry.field.clone())
                    .unwrap_or_else(|| header.clone());
                (header.clone(), resolved)
            })
            .collect()
    }

    /// `Requires1..8` 需求层级字段（按数字后缀稳定排序），供 tier 需求链
    /// 结构接线使用；值与地图对象覆盖无关时为空集。
    pub fn requirement_fields(&self) -> Vec<(usize, String)> {
        let mut out = Vec::new();
        for entry in self.fields.values() {
            if let Some(suffix) = entry.field.strip_prefix("Requires") {
                if let Ok(tier) = suffix.parse::<usize>() {
                    if (1..=8).contains(&tier) {
                        out.push((tier, entry.field.clone()));
                    }
                }
            }
        }
        out.sort_by_key(|(tier, _)| *tier);
        out
    }
}

#[cfg(test)]
#[path = "metadata_tests.rs"]
mod tests;
