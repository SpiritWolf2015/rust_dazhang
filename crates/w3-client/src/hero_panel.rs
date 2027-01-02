//! 英雄面板的只读表现层投影（肖像 / HP-MP 双条 / 等级 / 技能网格 / 六格背包）。
//!
//! 只在选中英雄时产出 [`HeroPanelView`]；非英雄单位一律返回 `None`，
//! 不显示装备格，也不复用 4×3 命令卡空槽（R6 / R7 / R13.1 / R13.5）。
//! 全部字段来自只读 [`Snapshot`] 与只读 [`CommandCatalog`] 的值拷贝，
//! MUST NOT 反写权威状态 / 进 FNV-1a 状态哈希 / 快照（ADR 0002 §5）。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{BAG_SLOTS, DefId, EntityId, Snapshot};

use crate::ability_hud::{AbilityHudModel, AbilitySlotHud};
use crate::command_button_view::ButtonDisableReason;
use crate::melee::command_card::CommandCatalog;

/// 英雄技能网格最大展示槽数（3 个普通技能 + 1 个终极技能）。
pub const MAX_HERO_ABILITIES: usize = 4;

/// 英雄技能按钮只读视图。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeroAbilitySlotView {
    pub ability: DefId,
    pub learned_level: u32,
    pub cooldown_remaining: u32,
    pub icon_path: Option<String>,
    pub icon_index: Option<usize>,
    pub hotkey: Option<char>,
    pub mana_cost: i64,
    pub disabled: Option<ButtonDisableReason>,
}

/// 英雄独立六格背包中的一格只读视图。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeroInventorySlotView {
    pub slot_index: usize,
    /// 物品实例 `EntityId` 值拷贝；空槽为 `None`。
    pub instance: Option<u64>,
    pub icon_path: Option<String>,
    pub icon_index: Option<usize>,
    /// 堆叠 / 充能数量（来自权威 `ItemInstanceState.charges`）。
    pub quantity: u32,
}

/// 英雄面板一帧只读投影。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeroPanelView {
    pub hero: u64,
    pub level: u32,
    pub hp: i64,
    pub max_hp: i64,
    pub mana: i64,
    pub max_mana: i64,
    /// 肖像图标路径（由英雄 `DefId` 的图标真值派生）。
    pub portrait_icon: Option<String>,
    pub portrait_icon_index: Option<usize>,
    /// 技能按钮网格（稳定 `DefId` 升序，最多 [`MAX_HERO_ABILITIES`] 格）。
    pub abilities: Vec<HeroAbilitySlotView>,
    /// 独立六格背包（与 4×3 命令卡严格分离）。
    pub inventory: [HeroInventorySlotView; BAG_SLOTS],
}

/// 从只读快照派生选中英雄面板；非英雄或未选中返回 `None`。
///
/// 英雄等级、HP / MP、技能冷却与背包实例全部逐项取自只读快照；
/// 图标与热键来自只读命令卡真值段。表现层派生，不产生任何权威写入。
pub fn derive_hero_panel(
    snapshot: &Snapshot,
    selection: &BTreeSet<u64>,
    catalog: &CommandCatalog,
    icon_indices: &BTreeMap<String, usize>,
) -> Option<HeroPanelView> {
    let record = snapshot.positions.iter().find(|position| {
        selection.contains(&position.entity) && position.alive && position.gameplay.hero.is_some()
    })?;
    let level = record.gameplay.hero.map_or(1, |hero| hero.level);
    let caster = EntityId::new(record.entity)?;
    let portrait_icon = catalog
        .button_meta(record.def_id)
        .and_then(|meta| meta.icon_path.clone());
    let portrait_icon_index = portrait_icon
        .as_deref()
        .and_then(|path| icon_indices.get(path).copied());
    let roster = AbilityHudModel::derive(
        &snapshot.ability_roster,
        &w3_core::SYNTHETIC_ABILITY_CATALOG,
        caster,
        level,
    );
    let abilities = derive_abilities(snapshot, record, &roster, catalog, icon_indices);
    let inventory = derive_inventory(snapshot, record.entity, catalog, icon_indices);
    Some(HeroPanelView {
        hero: record.entity,
        level,
        hp: record.hp,
        max_hp: record.max_hp.max(1),
        mana: record.gameplay.mana,
        max_mana: record.gameplay.max_mana.max(1),
        portrait_icon,
        portrait_icon_index,
        abilities,
        inventory,
    })
}

/// 派生技能按钮网格：已学技能 + 冷却中技能，按 `DefId` 稳定升序。
fn derive_abilities(
    snapshot: &Snapshot,
    record: &w3_core::PositionRecord,
    roster: &AbilityHudModel,
    catalog: &CommandCatalog,
    icon_indices: &BTreeMap<String, usize>,
) -> Vec<HeroAbilitySlotView> {
    let mana = record.gameplay.mana;
    roster
        .slots
        .iter()
        .filter(|slot| slot.learned_level > 0 || slot.cooldown_remaining > 0)
        .take(MAX_HERO_ABILITIES)
        .map(|slot| ability_view(snapshot, record, slot, mana, catalog, icon_indices))
        .collect()
}

/// 单技能按钮的图标 / 热键 / 冷却 / 法力不足禁用态派生。
fn ability_view(
    snapshot: &Snapshot,
    record: &w3_core::PositionRecord,
    slot: &AbilitySlotHud,
    mana: i64,
    catalog: &CommandCatalog,
    icon_indices: &BTreeMap<String, usize>,
) -> HeroAbilitySlotView {
    let meta = catalog.button_meta(slot.ability);
    let icon_path = meta.and_then(|entry| entry.icon_path.clone());
    let icon_index = icon_path
        .as_deref()
        .and_then(|path| icon_indices.get(path).copied());
    let mana_cost = meta.map_or_else(
        || {
            snapshot
                .defs
                .abilities()
                .get(&slot.ability)
                .map_or(0, |def| def.mana_cost)
        },
        |entry| entry.mana_cost,
    );
    let cooldown_remaining = record
        .gameplay
        .cooldowns
        .get(&slot.ability)
        .copied()
        .unwrap_or(slot.cooldown_remaining);
    let disabled = if cooldown_remaining > 0 {
        Some(ButtonDisableReason::Cooldown(cooldown_remaining))
    } else if !slot.unlocked || slot.learned_level == 0 {
        Some(ButtonDisableReason::InsufficientMana)
    } else if mana < mana_cost {
        Some(ButtonDisableReason::InsufficientMana)
    } else {
        None
    };
    HeroAbilitySlotView {
        ability: slot.ability,
        learned_level: slot.learned_level,
        cooldown_remaining,
        icon_path,
        icon_index,
        hotkey: None,
        mana_cost,
        disabled,
    }
}

/// 由只读 `ItemShopState.bags` 与 `CreepCampState.item_instances` 派生六格背包。
fn derive_inventory(
    snapshot: &Snapshot,
    hero: u64,
    catalog: &CommandCatalog,
    icon_indices: &BTreeMap<String, usize>,
) -> [HeroInventorySlotView; BAG_SLOTS] {
    let bag = EntityId::new(hero).and_then(|id| snapshot.item_shop.bags.get(&id));
    let mut slots = std::array::from_fn(|slot_index| HeroInventorySlotView {
        slot_index,
        instance: None,
        icon_path: None,
        icon_index: None,
        quantity: 0,
    });
    let Some(bag) = bag else {
        return slots;
    };
    for (slot_index, instance) in bag.slots.iter().enumerate() {
        let Some(instance) = *instance else {
            continue;
        };
        let state = snapshot.creep_camps.item_instances.get(&instance);
        let icon_path = state
            .and_then(|item| catalog.button_meta(item.item_def))
            .and_then(|meta| meta.icon_path.clone());
        let icon_index = icon_path
            .as_deref()
            .and_then(|path| icon_indices.get(path).copied());
        slots[slot_index] = HeroInventorySlotView {
            slot_index,
            instance: Some(instance.value()),
            icon_path,
            icon_index,
            quantity: state.map_or(0, |item| item.charges),
        };
    }
    slots
}

#[cfg(test)]
#[path = "hero_panel_tests.rs"]
mod tests;
