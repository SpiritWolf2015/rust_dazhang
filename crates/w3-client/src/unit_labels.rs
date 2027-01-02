//! 本机导出表的单位展示名与护甲只读投影（纯表现层，运行时读本机 YAML）。
//!
//! 由 `Units/unitUI.yaml` 的 `name` 与 `Units/UnitBalance.yaml` 的 `def`
//! 列按 `DefId` 派生展示名 / 护甲数值；仅用于底栏中间状态区，MUST NOT
//! 冻结进编译期默认常量、MUST NOT 进入 `w3-core` 权威状态 / FNV-1a 状态哈希 /
//! 快照（ADR 0001 / ADR 0002 / ADR 0004）。缺表或列时显式日志并留空回退。

use std::collections::BTreeMap;
use std::path::Path;

use w3_content::{command_card_def_id, load_table};

/// 单位展示名与护甲数值的只读查表（表现层专属）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnitInfoTable {
    /// `DefId → unitUI.yaml::name`（如 `hfoo` → `footman`）。
    names: BTreeMap<u32, String>,
    /// `DefId → UnitBalance.yaml::def`（护甲整数值）。
    armor: BTreeMap<u32, i64>,
}

impl UnitInfoTable {
    /// 从本机 `slk_dir` 一次性读取两张导出表；缺项 / 缺列显式报告并留空。
    pub fn load(slk_dir: Option<&Path>) -> Self {
        let mut table = Self::default();
        let Some(dir) = slk_dir else {
            log::warn!(
                target: "w3_client",
                "unit info tables skipped: reason=missing_slk_dir scope=presentation_only fallback=generic_labels"
            );
            return table;
        };
        match load_table(&dir.join("Units/unitUI.yaml")) {
            Ok(ui) => {
                for row in &ui.records {
                    let (Some(raw), Some(name)) = (
                        row.get("unitUIID").and_then(|v| v.as_str()),
                        row.get("name").and_then(|v| v.as_str()),
                    ) else {
                        continue;
                    };
                    let clean = name.trim();
                    if !clean.is_empty() && clean != "-" && clean != "_" {
                        table
                            .names
                            .insert(command_card_def_id(raw.trim()), clean.to_owned());
                    }
                }
            }
            Err(error) => {
                log::warn!(
                    target: "w3_client",
                    "unit info table unavailable: file=Units/unitUI.yaml reason=decode_failed error={} scope=presentation_only fallback=generic_labels",
                    error
                );
            }
        }
        match load_table(&dir.join("Units/UnitBalance.yaml")) {
            Ok(balance) => {
                for row in &balance.records {
                    let Some(raw) = row.get("unitBalanceID").and_then(|v| v.as_str()) else {
                        continue;
                    };
                    let armor = row.get("def").and_then(|v| match v {
                        serde_json::Value::Number(number) => number.as_i64(),
                        serde_json::Value::String(text) => text.trim().parse::<i64>().ok(),
                        _ => None,
                    });
                    if let Some(armor) = armor {
                        table.armor.insert(command_card_def_id(raw.trim()), armor);
                    }
                }
            }
            Err(error) => {
                log::warn!(
                    target: "w3_client",
                    "unit info table unavailable: file=Units/UnitBalance.yaml reason=decode_failed error={} scope=presentation_only fallback=zero_armor",
                    error
                );
            }
        }
        log::info!(
            target: "w3_client",
            "unit info tables loaded: names={} armor={} scope=presentation_only",
            table.names.len(),
            table.armor.len()
        );
        table
    }

    /// 只读展示名；缺失时返回 `None`，调用方回落通用标签。
    pub fn name(&self, def_id: u32) -> Option<&str> {
        self.names.get(&def_id).map(String::as_str)
    }

    /// 护甲整数值；缺失时返回 `0`。
    pub fn armor(&self, def_id: u32) -> i64 {
        self.armor.get(&def_id).copied().unwrap_or(0)
    }
}
