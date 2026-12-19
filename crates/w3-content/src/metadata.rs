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
}

/// 元数据表：按字段 ID 稳定序索引。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MetaData {
    pub fields: BTreeMap<String, MetaDataField>,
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
            });
        }
        Ok(Self { fields })
    }

    /// 四字符字段 ID → 可读字段名；未登记返回 `None`。
    pub fn field(&self, id: &str) -> Option<&str> {
        self.fields.get(id).map(|entry| entry.field.as_str())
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
