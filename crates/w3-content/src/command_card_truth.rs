//! 命令卡与 UI 真值段：从本机导出表派生表现层只读集合与可选格位 / 热键 / 图标映射。
//!
//! 本模块只读取 [`SlkTable`] 的中立行，不依赖 `w3-core`、不含 `f64`、
//! 不冻结任何编译期原版真值（ADR 0001 / ADR 0004）。表缺失或列缺失一律
//! 保持空集合（显式中性）；未知列由按名取值自然忽略，schema 增长不破坏读取器。
//!
//! 与 `w3-core::FrozenDefinitions` 的边界：生产者 → 可训练单位、工人 → 可建造
//! 建筑两张 DefId 表已由 `w3-app` 经已有 builder 注入内核定义哈希；本段的
//! 分族集合、按钮格位 / 热键 / 图标路径在 `w3-core` 中无对应字段，故以
//! `w3-content` 公开 API 提供给 `w3-client` 只读消费，不进权威状态 /
//! 状态哈希 / 快照（ADR 0002）。

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::definitions::DefinitionTables;
use crate::table::SlkTable;

/// 与 `w3-app::definition_id`（即 `w3-core::DefId`）一致的 FNV-1a 32 位编码。
///
/// 纯平台无关整数函数，令本 crate 无需依赖 `w3-core` 即可产出可直接消费的
/// `DefId` 值（R1.2 / R13.1）。
pub fn command_card_def_id(raw: &str) -> u32 {
    const OFFSET: u32 = 0x811c_9dc5;
    const PRIME: u32 = 0x0100_0193;
    let mut hash = OFFSET;
    for byte in raw.as_bytes() {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

/// 命令卡与 UI 真值段（表现层只读派生，不参与内容哈希 / 状态哈希）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandCardTruth {
    /// 种族名（导出 `race` 原值） → 可训练非建筑单位 DefId 集合。
    pub faction_trainable: BTreeMap<String, BTreeSet<u32>>,
    /// 种族名（导出 `race` 原值） → 可建造建筑 DefId 集合。
    pub faction_buildable: BTreeMap<String, BTreeSet<u32>>,
    /// 生产者 DefId → 可训练单位 DefId 集合（`UnitRoles.trains`）。
    pub producer_trains: BTreeMap<u32, BTreeSet<u32>>,
    /// 工人 DefId → 可建造建筑 DefId 集合（`UnitRoles.builds`）。
    pub worker_builds: BTreeMap<u32, BTreeSet<u32>>,
    /// 单位 DefId → `(abilList, heroAbilList)` 原始码列表。
    pub unit_abilities: BTreeMap<u32, (Vec<String>, Vec<String>)>,
    /// `AbilityData.alias` → `AbilityData.code` 原始码映射。
    pub ability_codes: BTreeMap<String, String>,
    /// 按钮原始码 DefId → `(x, y)` 格位；仅在源表给出 `Buttonpos` 类列时填充。
    pub button_positions: BTreeMap<u32, (u32, u32)>,
    /// 按钮原始码 DefId → 热键字符；仅在源表给出 `Hotkey` 列时填充。
    pub hotkeys: BTreeMap<u32, String>,
    /// 按钮原始码 DefId → 图标路径；仅在源表给出 `Icon` 列时填充。
    pub icon_paths: BTreeMap<u32, String>,
}

impl CommandCardTruth {
    /// 所有集合与映射均为空（缺表 / 缺列的显式中性态）。
    pub fn is_neutral(&self) -> bool {
        self.faction_trainable.is_empty()
            && self.faction_buildable.is_empty()
            && self.producer_trains.is_empty()
            && self.worker_builds.is_empty()
            && self.unit_abilities.is_empty()
            && self.ability_codes.is_empty()
            && self.button_positions.is_empty()
            && self.hotkeys.is_empty()
            && self.icon_paths.is_empty()
    }

    /// 从导出表派生命令卡与 UI 真值段。
    ///
    /// `ui` 是可选的命令卡字段表（含 `Buttonpos` / `Hotkey` / `Icon` 列时
    /// 才填充对应可选映射）；缺表或其列缺失时三项映射保持空，不臆造格位 /
    /// 热键 / 图标（R13.1 / ADR 0004）。
    pub fn from_tables(tables: &DefinitionTables<'_>, ui: Option<&SlkTable>) -> Self {
        let mut truth = Self::default();
        let race_by_id = string_index(tables.unit_data, "unitID", "race");
        let building_by_id = bool_index(tables.unit_balance, "unitBalanceID", "isbldg");
        // 分族集合依赖 `race` 与 `isbldg` 两列同时可核，缺任一列保持中性。
        let split_factions = race_by_id.is_empty() || building_by_id.is_empty();
        truth.ability_codes = string_index(tables.ability_data, "alias", "code");

        if let Some(unit_abilities) = tables.unit_abilities {
            if has_column(unit_abilities, "unitAbilID")
                && (has_column(unit_abilities, "abilList")
                    || has_column(unit_abilities, "heroAbilList"))
            {
                for row in &unit_abilities.records {
                    let Some(id) = clean_token(row.get("unitAbilID").and_then(Value::as_str))
                    else {
                        continue;
                    };
                    let normal = raw_list(row.get("abilList").and_then(Value::as_str));
                    let hero = raw_list(row.get("heroAbilList").and_then(Value::as_str));
                    if !normal.is_empty() || !hero.is_empty() {
                        truth
                            .unit_abilities
                            .insert(command_card_def_id(&id), (normal, hero));
                    }
                }
            }
        }

        if let Some(roles) = tables.unit_roles {
            if has_column(roles, "unitID") {
                for row in &roles.records {
                    let Some(producer) = clean_token(row.get("unitID").and_then(Value::as_str))
                    else {
                        continue;
                    };
                    let producer_id = command_card_def_id(&producer);
                    for raw in raw_list(row.get("trains").and_then(Value::as_str)) {
                        let target = command_card_def_id(&raw);
                        truth
                            .producer_trains
                            .entry(producer_id)
                            .or_default()
                            .insert(target);
                        if !split_factions
                            && building_by_id.get(&raw) != Some(&true)
                            && let Some(race) = race_by_id.get(&raw)
                        {
                            truth
                                .faction_trainable
                                .entry(race.clone())
                                .or_default()
                                .insert(target);
                        }
                    }
                    for raw in raw_list(row.get("builds").and_then(Value::as_str)) {
                        let target = command_card_def_id(&raw);
                        truth
                            .worker_builds
                            .entry(producer_id)
                            .or_default()
                            .insert(target);
                        if !split_factions
                            && building_by_id.get(&raw) == Some(&true)
                            && let Some(race) = race_by_id.get(&raw)
                        {
                            truth
                                .faction_buildable
                                .entry(race.clone())
                                .or_default()
                                .insert(target);
                        }
                    }
                }
            }
        }

        if let Some(ui) = ui {
            fill_ui_mappings(ui, &mut truth);
        }
        truth
    }
}

/// 判断表中是否存在某列；兼顾带 `headers` 的 SLK 表与 `headers: []` 的派生表。
fn has_column(table: &SlkTable, column: &str) -> bool {
    table.headers.iter().any(|header| header == column)
        || table.records.iter().any(|row| row.contains_key(column))
}

/// 清理原始码字符串：空串 / `_` / `-` 占位一律视为缺值。
fn clean_token(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|text| !text.is_empty() && *text != "_" && *text != "-")
        .map(str::to_owned)
}

/// 逗号分隔原始码清单 → 去占位、稳定去重的有序列表。
fn raw_list(raw: Option<&str>) -> Vec<String> {
    let Some(raw) = raw else {
        return Vec::new();
    };
    let mut seen = BTreeSet::new();
    for token in raw.split(',').filter_map(|token| clean_token(Some(token))) {
        seen.insert(token);
    }
    seen.into_iter().collect()
}

/// 按主键读取字符串列。
fn string_index(table: Option<&SlkTable>, key: &str, field: &str) -> BTreeMap<String, String> {
    let Some(table) = table else {
        return BTreeMap::new();
    };
    if !has_column(table, key) || !has_column(table, field) {
        return BTreeMap::new();
    }
    let mut out = BTreeMap::new();
    for row in &table.records {
        if let (Some(k), Some(v)) = (
            clean_token(row.get(key).and_then(Value::as_str)),
            clean_token(row.get(field).and_then(Value::as_str)),
        ) {
            out.insert(k, v);
        }
    }
    out
}

/// 按主键读取 `0` / `1` 布尔列；无法判定为 `0` / `1` 的行不登记。
fn bool_index(table: Option<&SlkTable>, key: &str, field: &str) -> BTreeMap<String, bool> {
    let Some(table) = table else {
        return BTreeMap::new();
    };
    if !has_column(table, key) || !has_column(table, field) {
        return BTreeMap::new();
    }
    let mut out = BTreeMap::new();
    for row in &table.records {
        let Some(k) = clean_token(row.get(key).and_then(Value::as_str)) else {
            continue;
        };
        match row.get(field).and_then(Value::as_str) {
            Some("0") => {
                out.insert(k, false);
            }
            Some("1") => {
                out.insert(k, true);
            }
            _ => {}
        }
    }
    out
}

/// 从单元格取无符号整数（支持 YAML 字符串与 JSON 整数）。
fn cell_u32(row: &BTreeMap<String, Value>, column: &str) -> Option<u32> {
    let value = row.get(column)?;
    match value {
        Value::Number(number) => number.as_u64().and_then(|n| u32::try_from(n).ok()),
        Value::String(text) => text.trim().parse::<u32>().ok(),
        _ => None,
    }
}

/// 解析按钮格位：支持 `"x,y"` 合并列、`Buttonpos0` / `Buttonpos1` 与
/// `ButtonposX` / `ButtonposY` 三种列形态。
fn cell_button_pos(row: &BTreeMap<String, Value>) -> Option<(u32, u32)> {
    if let Some(text) = row.get("Buttonpos").and_then(Value::as_str) {
        let mut parts = text.split(',').map(str::trim);
        if let (Some(x), Some(y), None) = (parts.next(), parts.next(), parts.next()) {
            if let (Ok(x), Ok(y)) = (x.parse::<u32>(), y.parse::<u32>()) {
                return Some((x, y));
            }
        }
    }
    if has_any_key(row, &["Buttonpos0", "ButtonposX"]) {
        return Some((
            cell_u32(row, "Buttonpos0").or_else(|| cell_u32(row, "ButtonposX"))?,
            cell_u32(row, "Buttonpos1").or_else(|| cell_u32(row, "ButtonposY"))?,
        ));
    }
    None
}

/// 检查行对象中是否存在任一候选键。
fn has_any_key(row: &BTreeMap<String, Value>, candidates: &[&str]) -> bool {
    candidates.iter().any(|key| row.contains_key(*key))
}

/// 填充可选格位 / 热键 / 图标映射；缺列时对应映射保持空。
fn fill_ui_mappings(ui: &SlkTable, truth: &mut CommandCardTruth) {
    const KEY_CANDIDATES: [&str; 6] = ["alias", "ID", "unitID", "itemID", "upgradeid", "abilityID"];
    let Some(key) = KEY_CANDIDATES
        .iter()
        .copied()
        .find(|column| has_column(ui, column))
    else {
        return;
    };
    let pos_columns = has_column(ui, "Buttonpos")
        || (has_column(ui, "Buttonpos0") && has_column(ui, "Buttonpos1"))
        || (has_column(ui, "ButtonposX") && has_column(ui, "ButtonposY"));
    let hotkey_column = has_column(ui, "Hotkey");
    let icon_column = has_column(ui, "Icon");
    for row in &ui.records {
        let Some(button) = clean_token(row.get(key).and_then(Value::as_str)) else {
            continue;
        };
        let button_id = command_card_def_id(&button);
        if pos_columns && let Some(pos) = cell_button_pos(row) {
            truth.button_positions.insert(button_id, pos);
        }
        if hotkey_column
            && let Some(hotkey) = clean_token(row.get("Hotkey").and_then(Value::as_str))
        {
            truth.hotkeys.insert(button_id, hotkey);
        }
        if icon_column && let Some(icon) = clean_token(row.get("Icon").and_then(Value::as_str)) {
            truth.icon_paths.insert(button_id, icon);
        }
    }
}

#[cfg(test)]
#[path = "command_card_truth_tests.rs"]
mod tests;
