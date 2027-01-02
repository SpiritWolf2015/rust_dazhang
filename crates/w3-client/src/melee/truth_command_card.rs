//! 真值驱动命令卡的装配（`melee-1-0-openwar3-parity` 第三批 / D3 / R13.1–R13.3）。
//!
//! 消费 [`w3_content::CommandCardTruth`] 从玩家本机合法导出表派生的
//! `Trains` / `Builds` / `Buttonpos` / `Hotkey` / `Icon` 集合，替换编译期
//! `1xx–4xx` 常量表；格位冲突按稳定顺序顺延、超过 12 格的按钮显式丢弃并
//! 以英文结构化 `key=value` 日志记录。所有产出均为表现层只读派生，
//! MUST NOT 进入 `w3-core` 权威状态 / FNV-1a 状态哈希 / 快照（ADR 0002 /
//! ADR 0004）。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;
use w3_content::{CommandCardTruth, command_card_def_id, load_table};
use w3_core::{DefId, FrozenDefinitions};

use super::command_card::{
    BTN_ATTACK, BTN_CANCEL, BTN_GATHER, BTN_MOVE, BTN_STOP, ButtonDef, ButtonMeta, CARD_SLOTS,
    CardCommand, CardId, CardKind, CommandCard, CommandCatalog,
};

/// 动态图标表的容量上限（稳定路径序，超出部分显式丢弃并记录）。
pub const MAX_COMMAND_ICONS: usize = 256;

/// 一条待落格按钮的只读规格（格位偏好 / 热键 / 图标均由导出真值派生）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ButtonSpec {
    /// 按钮标识（真值卡使用目标 `DefId`；通用命令使用表现层按钮常量）。
    pub def_id: DefId,
    /// `Buttonpos` 偏好格 `(x, y)`；缺失时按稳定顺序从 0 号格顺延。
    pub preferred: Option<(u32, u32)>,
    /// 导出热键；缺失时保留 `None`，不臆造键位。
    pub hotkey: Option<char>,
    /// 映射到的既有命令面动作。
    pub command: CardCommand,
    /// 缺图标派生名时的中性展示名（UI 文案，不进日志）。
    pub fallback_label: &'static str,
}

/// 生产 / 技能 / 道具的只读费用真值（表现层派生，不进权威状态）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProductionCosts {
    /// 单位 `DefId → 黄金费用`。
    pub unit_gold: BTreeMap<DefId, i64>,
    /// 单位 `DefId → 木材费用`。
    pub unit_lumber: BTreeMap<DefId, i64>,
    /// 技能 `DefId → 法力费用`。
    pub ability_mana: BTreeMap<DefId, i64>,
}

/// 把一组按钮按 `Buttonpos` 偏好落到 4×3 格位；冲突按稳定顺序顺延，超 12 丢弃。
///
/// 返回落格后的 12 格数组与被丢弃按钮数。同一格位绝不重复，后者不覆盖前者；
/// 丢弃以英文结构化 `key=value` 日志明确报告，不静默截断（R13.1）。
pub fn place_buttons(
    entries: &[ButtonSpec],
    context: &str,
) -> ([Option<ButtonDef>; CARD_SLOTS], usize) {
    let mut buttons = [None; CARD_SLOTS];
    let mut dropped = 0usize;
    for entry in entries {
        let start = entry
            .preferred
            .filter(|(x, y)| {
                *x < super::command_card::GRID_WIDTH as u32
                    && *y < super::command_card::GRID_HEIGHT as u32
            })
            .map(|(x, y)| super::command_card::slot(x as u8, y as u8) as usize)
            .unwrap_or(0);
        let mut placed = None;
        for step in 0..CARD_SLOTS {
            let candidate = (start + step) % CARD_SLOTS;
            if buttons[candidate].is_none() {
                placed = Some(candidate);
                break;
            }
        }
        if let Some(index) = placed {
            buttons[index] = Some(ButtonDef {
                def_id: entry.def_id,
                slot: index as u8,
                // 无导出热键时留空字符，展示层据 `ButtonMeta.hotkey` 决定是否画角标。
                hotkey: entry.hotkey.unwrap_or(' '),
                command: entry.command,
                label: entry.fallback_label,
            });
        } else {
            dropped += 1;
            log::warn!(
                target: "w3_client",
                "command card button dropped: reason=grid_full context={} def_id={} slot_requested={} scope=presentation_only",
                context,
                entry.def_id,
                entry.preferred.map_or(-1, |(x, y)| (y * 4 + x) as i64),
            );
        }
    }
    (buttons, dropped)
}

/// 从导出图标路径派生中性展示名（如 `BTNFootman` → `Footman`）。
///
/// 仅拆分路径字符串，不冻结任何原版数值或资产内容；缺失时返回中性回退名。
pub fn label_from_icon(icon_path: Option<&str>, fallback: &'static str) -> String {
    icon_path
        .and_then(|path| path.rsplit('/').next())
        .and_then(|name| {
            name.strip_prefix("BTN")
                .or_else(|| name.strip_prefix("DISBTN"))
        })
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| fallback.to_owned())
}

/// 生成稳定的图标路径 → 纹理表下标映射（按路径升序，超容量显式丢弃并记录）。
pub fn icon_indices(truth: &CommandCardTruth) -> BTreeMap<String, usize> {
    let paths: BTreeSet<&str> = truth
        .icon_paths
        .values()
        .map(String::as_str)
        .filter(|path| !path.is_empty())
        .collect();
    let total = paths.len();
    let mut indices = BTreeMap::new();
    for (index, path) in paths.into_iter().enumerate() {
        if index >= MAX_COMMAND_ICONS {
            log::warn!(
                target: "w3_client",
                "command card icon overflow: reason=atlas_full capacity={} remaining={} scope=presentation_only fallback=procedural_skin",
                MAX_COMMAND_ICONS,
                total - index,
            );
            break;
        }
        indices.insert(path.to_owned(), index);
    }
    indices
}

/// 从本机导出 `Units/UnitBalance.yaml` 与 `Units/AbilityData.yaml` 派生只读费用真值。
///
/// 缺表 / 缺列保持中性 `0`，不冻结编译期数值（ADR 0004）。
pub fn load_production_costs(slk_dir: &Path) -> ProductionCosts {
    let mut costs = ProductionCosts::default();
    let balance = slk_dir.join("Units/UnitBalance.yaml");
    if let Ok(table) = load_table(&balance) {
        for row in &table.records {
            let Some(raw) = clean_cell(row, "unitBalanceID") else {
                continue;
            };
            let def = command_card_def_id(&raw);
            if let Some(gold) = cell_i64(row, "goldcost") {
                costs.unit_gold.insert(def, gold);
            }
            if let Some(lumber) = cell_i64(row, "lumbercost") {
                costs.unit_lumber.insert(def, lumber);
            }
        }
    } else {
        log::warn!(
            target: "w3_client",
            "production cost table unavailable: file=Units/UnitBalance.yaml scope=presentation_only fallback=zero_costs"
        );
    }
    let abilities = slk_dir.join("Units/AbilityData.yaml");
    if let Ok(table) = load_table(&abilities) {
        for row in &table.records {
            let Some(raw) = clean_cell(row, "alias") else {
                continue;
            };
            if let Some(mana) = cell_i64(row, "Cost1") {
                costs.ability_mana.insert(command_card_def_id(&raw), mana);
            }
        }
    }
    costs
}

/// 按真值键优先、技能别名次之的稳定顺序查可选映射。
fn truth_lookup<T: Clone>(
    truth: &CommandCardTruth,
    def_id: DefId,
    map: &BTreeMap<DefId, T>,
) -> Option<T> {
    if let Some(value) = map.get(&def_id) {
        return Some(value.clone());
    }
    let (normal, hero) = truth.unit_abilities.get(&def_id)?;
    for alias in normal.iter().chain(hero.iter()) {
        let alias_id = command_card_def_id(alias);
        if let Some(value) = map.get(&alias_id) {
            return Some(value.clone());
        }
        if let Some(code) = truth.ability_codes.get(alias) {
            let code_id = command_card_def_id(code);
            if let Some(value) = map.get(&code_id) {
                return Some(value.clone());
            }
        }
    }
    None
}

/// 读取单元格并清理空占位。
fn clean_cell(row: &BTreeMap<String, Value>, column: &str) -> Option<String> {
    row.get(column)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty() && *text != "_" && *text != "-")
        .map(str::to_owned)
}

/// 读取整数单元格（兼容 YAML 字符串与 JSON 数字）。
fn cell_i64(row: &BTreeMap<String, Value>, column: &str) -> Option<i64> {
    match row.get(column)? {
        Value::Number(number) => number.as_i64(),
        Value::String(text) => text.trim().parse::<i64>().ok(),
        _ => None,
    }
}

impl CommandCatalog {
    /// 由本机导出真值构造命令卡目录，替换 `1xx–4xx` 编译期表（D3 / R13.1）。
    ///
    /// 主基地按 `producer_trains` 提供农民训练入口，工人按 `worker_builds`
    /// 提供建造项；格位、热键、图标与费用全部来自只读真值段，缺项保持中性。
    /// 真值目录存在时同时登记 `DefId → CardKind`，使按选中实体查卡不依赖
    /// 编译期族段常量（R1.2 / R13.3 / ADR 0004）。
    pub fn from_truth(
        defs: &FrozenDefinitions,
        truth: &CommandCardTruth,
        costs: &ProductionCosts,
    ) -> Result<Self, String> {
        let mut catalog = Self::from_definitions(defs)?;
        let mut truth_cards = BTreeMap::new();
        let mut meta = BTreeMap::new();

        for (&producer, targets) in &truth.producer_trains {
            let card = build_producer_card(truth, costs, producer, targets, &mut meta);
            catalog.def_kinds.insert(producer, CardKind::Producer);
            for card_id in [CardId::Main, CardId::Producer, CardId::Train] {
                truth_cards.insert((producer, card_id), card);
            }
        }
        for (&worker, builds) in &truth.worker_builds {
            let (main, build) = build_worker_cards(truth, costs, worker, builds, &mut meta);
            catalog.def_kinds.insert(worker, CardKind::Worker);
            truth_cards.insert((worker, CardId::Main), main);
            truth_cards.insert((worker, CardId::Build), build);
        }
        catalog.truth_cards = truth_cards;
        catalog.button_meta = meta;
        Ok(catalog)
    }
}

/// 构造生产建筑的训练卡：取消格 + 真值 `trains` 目标（稳定 `BTreeSet` 顺序）。
fn build_producer_card(
    truth: &CommandCardTruth,
    costs: &ProductionCosts,
    producer: DefId,
    targets: &BTreeSet<DefId>,
    meta: &mut BTreeMap<DefId, ButtonMeta>,
) -> CommandCard {
    let mut specs = vec![ButtonSpec {
        def_id: BTN_CANCEL,
        preferred: Some((3, 2)),
        hotkey: Some('c'),
        command: CardCommand::CancelTrain,
        fallback_label: "Cancel",
    }];
    let buildable: BTreeSet<DefId> = truth
        .faction_buildable
        .values()
        .flat_map(|set| set.iter().copied())
        .collect();
    for &target in targets {
        let icon_path = truth_lookup(truth, target, &truth.icon_paths);
        let hotkey = truth_lookup::<String>(truth, target, &truth.hotkeys)
            .and_then(|text| text.chars().next().filter(|ch| !ch.is_whitespace()));
        let preferred = truth_lookup(truth, target, &truth.button_positions);
        let is_building = buildable.contains(&target);
        specs.push(ButtonSpec {
            def_id: target,
            preferred,
            hotkey,
            command: CardCommand::TrainUnit {
                unit_def: target,
                is_building,
            },
            fallback_label: "Train",
        });
        let label = label_from_icon(icon_path.as_deref(), "Train");
        register_meta(
            meta,
            target,
            icon_path,
            label,
            costs.unit_gold.get(&target).copied().unwrap_or(0),
            costs.unit_lumber.get(&target).copied().unwrap_or(0),
            0,
        );
    }
    let (buttons, _) = place_buttons(&specs, "producer");
    let _ = producer;
    CommandCard {
        id: CardId::Producer,
        buttons,
    }
}

/// 构造工人主卡与建造子卡；建造目标来自 `worker_builds` 真值集合。
fn build_worker_cards(
    truth: &CommandCardTruth,
    costs: &ProductionCosts,
    worker: DefId,
    builds: &BTreeSet<DefId>,
    meta: &mut BTreeMap<DefId, ButtonMeta>,
) -> (CommandCard, CommandCard) {
    let main_specs = [
        (BTN_MOVE, (0, 0), 'm', CardCommand::MoveAim, "Move"),
        (BTN_ATTACK, (1, 0), 'a', CardCommand::AttackAim, "Attack"),
        (BTN_STOP, (2, 0), 's', CardCommand::Stop, "Stop"),
        (BTN_GATHER, (3, 0), 'g', CardCommand::Gather, "Gather"),
        (BTN_CANCEL, (3, 2), 'c', CardCommand::CancelTrain, "Cancel"),
    ]
    .into_iter()
    .map(
        |(def_id, pos, hotkey, command, fallback_label)| ButtonSpec {
            def_id,
            preferred: truth_lookup(truth, def_id, &truth.button_positions).or(Some(pos)),
            hotkey: truth_lookup::<String>(truth, def_id, &truth.hotkeys)
                .and_then(|text| text.chars().next())
                .or(Some(hotkey)),
            command,
            fallback_label,
        },
    )
    .chain(std::iter::once(ButtonSpec {
        def_id: super::command_card::BTN_BUILD_MENU,
        preferred: Some((0, 1)),
        hotkey: Some('b'),
        command: CardCommand::OpenBuildMenu,
        fallback_label: "Build",
    }))
    .collect::<Vec<_>>();
    let (main_buttons, _) = place_buttons(&main_specs, "worker_main");

    let mut build_specs = vec![ButtonSpec {
        def_id: BTN_CANCEL,
        preferred: Some((3, 2)),
        hotkey: Some('c'),
        command: CardCommand::CancelTrain,
        fallback_label: "Cancel",
    }];
    for &target in builds {
        let icon_path = truth_lookup(truth, target, &truth.icon_paths);
        let hotkey = truth_lookup::<String>(truth, target, &truth.hotkeys)
            .and_then(|text| text.chars().next().filter(|ch| !ch.is_whitespace()));
        let preferred = truth_lookup(truth, target, &truth.button_positions);
        let label = label_from_icon(icon_path.as_deref(), "Build");
        build_specs.push(ButtonSpec {
            def_id: target,
            preferred,
            hotkey,
            command: CardCommand::TrainUnit {
                unit_def: target,
                is_building: true,
            },
            fallback_label: "Build",
        });
        register_meta(
            meta,
            target,
            icon_path,
            label,
            costs.unit_gold.get(&target).copied().unwrap_or(0),
            costs.unit_lumber.get(&target).copied().unwrap_or(0),
            0,
        );
    }
    let (build_buttons, _) = place_buttons(&build_specs, "worker_build");
    let _ = worker;
    (
        CommandCard {
            id: CardId::Main,
            buttons: main_buttons,
        },
        CommandCard {
            id: CardId::Build,
            buttons: build_buttons,
        },
    )
}

/// 登记一条按钮的只读展示元数据（费用缺失置 0，不臆造数值）。
fn register_meta(
    meta: &mut BTreeMap<DefId, ButtonMeta>,
    def_id: DefId,
    icon_path: Option<String>,
    label: String,
    gold_cost: i64,
    lumber_cost: i64,
    mana_cost: i64,
) {
    meta.entry(def_id).or_insert_with(|| ButtonMeta {
        icon_path,
        tooltip: label.clone(),
        label,
        gold_cost,
        lumber_cost,
        mana_cost,
    });
}

#[cfg(test)]
#[path = "truth_command_card_tests.rs"]
mod tests;
