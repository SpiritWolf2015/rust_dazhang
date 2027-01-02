//! 命令卡按钮禁用态、提示文案与训练进度 / 队列的只读表现层投影。
//!
//! 全部字段由只读 [`Snapshot`]、只读 [`CommandCatalog`] 与表现层图标索引
//! 派生，MUST NOT 反写 `RtsMatch`、进入 FNV-1a 状态哈希 / 快照
//! （ADR 0002 §5 / R4.1 / R13.1 / R13.5）。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{DefId, Snapshot};

use crate::i18n::Texts;
use crate::melee::command_card::{CARD_SLOTS, CardCommand, CommandCard, CommandCatalog};

/// 按钮禁用原因（纯表现层枚举，UI 文案走 i18n，不进日志 / 权威状态）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ButtonDisableReason {
    /// 黄金不足。
    InsufficientGold,
    /// 木材不足。
    InsufficientLumber,
    /// 人口上限不足。
    InsufficientSupply,
    /// 技能 / 生产冷却剩余整数帧。
    Cooldown(u32),
    /// 法力不足。
    InsufficientMana,
}

impl ButtonDisableReason {
    /// 按 i18n 文案返回提示短语（UI 文案，不进日志 / 权威状态 / 哈希）。
    pub fn label(self, texts: &Texts) -> String {
        match self {
            Self::InsufficientGold => texts.insufficient_gold.to_owned(),
            Self::InsufficientLumber => texts.insufficient_lumber.to_owned(),
            Self::InsufficientSupply => texts.insufficient_supply.to_owned(),
            Self::Cooldown(frames) => format!("{} {:.1}s", texts.on_cooldown, frames as f32 / 30.0),
            Self::InsufficientMana => texts.insufficient_mana.to_owned(),
        }
    }
}

/// 单格命令按钮的只读视图（含图标、热键、禁用态与 tooltip）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandButtonView {
    pub slot: u8,
    pub def_id: DefId,
    pub command: CardCommand,
    /// 导出热键；`None` 表示不绘制角标。
    pub hotkey: Option<char>,
    /// 展示名（导出真值派生，UI 文案）。
    pub label: String,
    /// 本机导出的图标相对路径。
    pub icon_path: Option<String>,
    /// 在动态图标表中的下标（缺图标为 `None`）。
    pub icon_index: Option<usize>,
    /// 悬浮提示（含热键 + 禁用原因，UI 文案）。
    pub tooltip: String,
    /// 禁用原因；`None` 表示可点击。
    pub disabled: Option<ButtonDisableReason>,
}

/// 训练进度条与等待队列格的只读视图（从选中生产建筑的权威队列派生）。
#[derive(Clone, Debug, PartialEq)]
pub struct TrainingProgressView {
    /// 选中生产建筑实体编号。
    pub entity: u64,
    /// 当前训练项定义 ID；队列为空时无进度条。
    pub current_unit_def: DefId,
    /// 当前项剩余整数帧。
    pub remaining_frames: u32,
    /// 当前项总整数帧（由冻结定义 `train_frames` 派生，缺项取剩余帧）。
    pub total_frames: u32,
    /// 完成进度 `0.0..=1.0`（表现层浮点，不进哈希）。
    pub fraction: f32,
    /// 剩余秒数（按冻结 30 Hz 取整显示，UI 文案）。
    pub remaining_seconds: u32,
    /// 等待队列格（含当前项，稳定顺序）。
    pub queue: Vec<TrainingQueueSlot>,
    /// `Training (Ns)` 展示文案（走 i18n）。
    pub label: String,
}

/// 训练队列中的一格（序号 + 图标 + 剩余帧）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrainingQueueSlot {
    pub sequence: usize,
    pub unit_def: DefId,
    pub remaining_frames: u32,
    pub icon_path: Option<String>,
    pub icon_index: Option<usize>,
}

/// 从只读快照派生 12 格命令按钮视图（空格位保持 `None`）。
///
/// 禁用态判据按稳定顺序检查：冷却 → 黄金 → 木材 → 人口 → 法力；
/// 禁用格 MUST NOT 触发任何命令提交（R13.1）。
#[allow(clippy::too_many_arguments)]
pub fn derive_command_buttons(
    card: &CommandCard,
    catalog: &CommandCatalog,
    snapshot: &Snapshot,
    selection: &BTreeSet<u64>,
    local_player: u8,
    texts: &Texts,
    icon_index: &BTreeMap<String, usize>,
) -> [Option<CommandButtonView>; CARD_SLOTS] {
    let economy = snapshot.gameplay.players.get(&local_player);
    let gold = economy.map_or(0, |e| e.gold);
    let lumber = economy.map_or(0, |e| e.lumber);
    let supply_used = economy.map_or(0, |e| e.supply_used);
    let supply_cap = economy.map_or(0, |e| e.supply_cap);
    let selected_records: Vec<_> = snapshot
        .positions
        .iter()
        .filter(|position| selection.contains(&position.entity))
        .collect();
    let mut buttons = [const { None }; CARD_SLOTS];
    for (index, slot_button) in card.buttons.iter().enumerate() {
        let Some(button) = slot_button else {
            continue;
        };
        let meta = catalog.button_meta(button.def_id);
        let icon_path = meta.and_then(|m| m.icon_path.clone());
        let icon_index = icon_path
            .as_deref()
            .and_then(|path| icon_index.get(path).copied());
        let label = meta.map_or_else(|| button.label.to_owned(), |m| m.label.clone());
        let hotkey = (button.hotkey != ' ').then_some(button.hotkey);
        let disabled = button_disabled(
            button.command,
            meta,
            snapshot,
            &selected_records,
            gold,
            lumber,
            supply_used,
            supply_cap,
        );
        let mut tooltip = match hotkey {
            Some(key) => format!("[{}] {}", key, label),
            None => label.clone(),
        };
        if let Some(reason) = disabled {
            tooltip.push_str(" - ");
            tooltip.push_str(&reason.label(texts));
        }
        buttons[index] = Some(CommandButtonView {
            slot: button.slot,
            def_id: button.def_id,
            command: button.command,
            hotkey,
            label,
            icon_path,
            icon_index,
            tooltip,
            disabled,
        });
    }
    buttons
}

/// 按资源 / 冷却 / 法力真值判定单格按钮禁用原因（只读派生）。
#[allow(clippy::too_many_arguments)]
fn button_disabled(
    command: CardCommand,
    meta: Option<&crate::melee::command_card::ButtonMeta>,
    snapshot: &Snapshot,
    selected: &[&w3_core::PositionRecord],
    gold: i64,
    lumber: i64,
    supply_used: i64,
    supply_cap: i64,
) -> Option<ButtonDisableReason> {
    let (gold_cost, lumber_cost, mana_cost) =
        meta.map_or((0, 0, 0), |m| (m.gold_cost, m.lumber_cost, m.mana_cost));
    let target_def = match command {
        CardCommand::TrainUnit { unit_def, .. } => Some(unit_def),
        CardCommand::ShopItem { item_def } if item_def != 0 => Some(item_def),
        _ => None,
    };
    if let Some(cooldown) = selected
        .iter()
        .filter_map(|record| {
            target_def.and_then(|def| record.gameplay.cooldowns.get(&def).copied())
        })
        .max()
        .filter(|frames| *frames > 0)
    {
        return Some(ButtonDisableReason::Cooldown(cooldown));
    }
    if gold < gold_cost {
        return Some(ButtonDisableReason::InsufficientGold);
    }
    if lumber < lumber_cost {
        return Some(ButtonDisableReason::InsufficientLumber);
    }
    // 与 `w3-core::enqueue_production` 同口径：导出表缺人口真值列
    // (`supply_cap <= 0`) 时不把 0 当真实上限静默禁用训练按钮（ADR 0004）。
    if let Some(unit_def) = target_def
        && supply_cap > 0
        && let Some(unit) = snapshot.defs.units().get(&unit_def)
        && supply_used + unit.supply > supply_cap
    {
        return Some(ButtonDisableReason::InsufficientSupply);
    }
    if mana_cost > 0
        && let Some(mana) = selected.iter().map(|record| record.gameplay.mana).max()
        && mana < mana_cost
    {
        return Some(ButtonDisableReason::InsufficientMana);
    }
    if let CardCommand::ShopItem { item_def } = command
        && item_def != 0
        && snapshot.item_shop.stock.get(&item_def).copied() == Some(0)
    {
        return Some(ButtonDisableReason::InsufficientGold);
    }
    None
}

/// 从选中生产建筑的只读 `production` 队列派生 `Training (Ns)` 进度条与队列格。
pub fn derive_training_progress(
    snapshot: &Snapshot,
    selection: &BTreeSet<u64>,
    catalog: &CommandCatalog,
    texts: &Texts,
    icon_index: &BTreeMap<String, usize>,
) -> Option<TrainingProgressView> {
    let record = snapshot.positions.iter().find(|position| {
        selection.contains(&position.entity) && !position.gameplay.production.is_empty()
    })?;
    let first = record.gameplay.production.first()?;
    let total_frames = snapshot
        .defs
        .units()
        .get(&first.unit_def)
        .map_or(first.remaining_frames, |unit| unit.train_frames.max(1));
    let fraction = (1.0 - first.remaining_frames.min(total_frames) as f32 / total_frames as f32)
        .clamp(0.0, 1.0);
    let remaining_seconds = first.remaining_frames.div_ceil(30);
    let queue = record
        .gameplay
        .production
        .iter()
        .enumerate()
        .map(|(sequence, item)| {
            let icon_path = catalog
                .button_meta(item.unit_def)
                .and_then(|meta| meta.icon_path.clone());
            TrainingQueueSlot {
                sequence,
                unit_def: item.unit_def,
                remaining_frames: item.remaining_frames,
                icon_index: icon_path
                    .as_deref()
                    .and_then(|path| icon_index.get(path).copied()),
                icon_path,
            }
        })
        .collect();
    Some(TrainingProgressView {
        entity: record.entity,
        current_unit_def: first.unit_def,
        remaining_frames: first.remaining_frames,
        total_frames,
        fraction,
        remaining_seconds,
        label: format!("{} ({}s)", texts.training, remaining_seconds),
        queue,
    })
}

#[cfg(test)]
#[path = "command_button_view_tests.rs"]
mod tests;
