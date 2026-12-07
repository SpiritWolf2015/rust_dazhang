//! 技能面板的只读 HUD 派生（P13 技能全量 / 1.0 完整 HUD）。
//!
//! 本模块只消费 `w3-core` 权威运行态的只读投影
//! [`AbilityRosterRuntimeState`] 与冻结技能目录 [`AbilityCatalogEntry`]，
//! 派生选中施法者的技能等级 / 冷却剩余 / 大招 6 级解锁 / 最近施放帧。
//! 全部是表现层只读数据，MUST NOT 反写权威状态，也不进 FNV-1a 状态哈希、
//! `SNAPSHOT_VERSION`（当前 19）定义的快照或 `first_difference()`
//! （ADR 0002 §5 / R10.5）。
//!
//! 真窗口下的技能特效与 HUD 绘制属 p13 8.1–8.2 人工验收项，本模块只提供
//! 可 CPU 验证的只读数据层，MUST NOT 冒充人工验收通过。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{AbilityCatalogEntry, AbilityRosterRuntimeState, DefId, EntityId};

/// 单个技能槽位的只读 HUD 数据；全部为定宽整数与稳定 `DefId`。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AbilitySlotHud {
    /// 技能定义 ID（合成原创，稳定排序键）。
    pub ability: DefId,
    /// 已学等级（0 表示未学）。
    pub learned_level: u32,
    /// 冷却剩余整数帧（0 表示可施放）。
    pub cooldown_remaining: u32,
    /// 学习等级需求（结构元数据 `[待核]`，大招为 6）。
    pub level_req: u8,
    /// 当前施法者等级是否满足等级需求。
    pub unlocked: bool,
    /// 最近一次施放的逻辑帧（无记录时为 `None`）。
    pub last_cast_frame: Option<u64>,
}

/// 选中施法者技能面板的只读 HUD 投影。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct AbilityHudModel {
    /// 选中施法者（空选中时为 `None`，此时 `slots` 为空）。
    pub caster: Option<EntityId>,
    /// 按 `DefId` 稳定升序排列的技能槽位。
    pub slots: Vec<AbilitySlotHud>,
}

impl AbilityHudModel {
    /// 从权威运行态只读投影派生技能面板。
    ///
    /// `catalog` 提供 `DefId → level_req` 结构元数据；`hero_level` 是选中
    /// 施法者的当前英雄等级（表现层只读输入，非权威状态写入）。槽位集合取
    /// 该施法者「已学等级」与「冷却中」两类 `DefId` 的并集，经 `BTreeSet`
    /// 去重后按 `DefId` 升序输出，与内核 `BTreeMap` 遍历顺序一致。
    pub fn derive(
        roster: &AbilityRosterRuntimeState,
        catalog: &[AbilityCatalogEntry],
        caster: EntityId,
        hero_level: u32,
    ) -> Self {
        let level_reqs: BTreeMap<DefId, u8> = catalog
            .iter()
            .map(|entry| (entry.id, entry.level_req))
            .collect();
        let abilities: BTreeSet<DefId> = roster
            .learned_levels
            .keys()
            .chain(roster.cooldowns.keys())
            .filter(|(entity, _)| *entity == caster)
            .map(|(_, ability)| *ability)
            .collect();
        let mut last_cast: BTreeMap<DefId, u64> = BTreeMap::new();
        for record in roster.cast_records.values() {
            if record.caster == caster {
                let latest = last_cast.entry(record.ability).or_insert(record.frame);
                *latest = (*latest).max(record.frame);
            }
        }
        let slots = abilities
            .into_iter()
            .map(|ability| {
                let learned_level = roster
                    .learned_levels
                    .get(&(caster, ability))
                    .copied()
                    .unwrap_or(0);
                let cooldown_remaining = roster
                    .cooldowns
                    .get(&(caster, ability))
                    .copied()
                    .unwrap_or(0);
                let level_req = level_reqs.get(&ability).copied().unwrap_or(1);
                AbilitySlotHud {
                    ability,
                    learned_level,
                    cooldown_remaining,
                    level_req,
                    unlocked: hero_level >= u32::from(level_req),
                    last_cast_frame: last_cast.get(&ability).copied(),
                }
            })
            .collect();
        Self {
            caster: Some(caster),
            slots,
        }
    }

    /// 空选中时的只读投影；与 [`Default`] 一致，显式命名便于装配层调用。
    pub fn empty() -> Self {
        Self::default()
    }
}

#[cfg(test)]
#[path = "ability_hud_tests.rs"]
mod tests;
