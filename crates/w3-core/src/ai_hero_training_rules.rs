//! 英雄池 / 兵营训练 / 技能点 / 祭坛复活的冻结定义只读分派规则。
//!
//! 伞 change 第 6 项子 change `ai-hero-and-training` 的纯函数规则层：以
//! `openwar3`（MIT，固定提交 `f66d2830`）的语义为参考、用 Rust 重写等价
//! 逻辑，不复制 TypeScript 源文件。对照锚（见本 change `design.md`
//! 「## 参考项目对照」）：K1 四族英雄池与建造行 `src/ai/human.ts:137-207` /
//! `orc.ts:165-211` / `elf.ts:183-217` / `undead.ts:150-180`；K2 英雄作为
//! build row 与技能点顺序 `src/ai/aiPlayer.ts:1095-1384`（单点 `:1110
//! setProduce`）、`src/ai/index.ts:248-266`（`spendSkillPoints`）；K3 建筑
//! 生产槽位与复活完成 `src/sim/world.ts:1424` / `:7236`；K4 不作弊口径
//! `docs/melee-ai.md:509-522` / `src/ai/plus/profile.ts:20-22`。
//! 业务规则 `R12.7` / `R4.1` / `R4.2` / `R6.3` / `R3.2` / `S1`。
//!
//! 本模块只登记编译期语义形状 + 只读冻结定义层判据：`DefId` 一律按
//! `hero_defs` / `altar_defs` / `production_options` / `unit_costs` /
//! `tier_requirements` / `faction_unit_roles` 的稳定键序数据驱动解析，
//! MUST NOT 用名字 / rawcode 白名单、MUST NOT 用 `select_def` 合成 /
//! 随机 `DefId`、MUST NOT 按 `rank` 取模从 `defs.units()` 挑键（ADR 0004）。
//! 复活费用 / 时间只查 `ReviveConstants` 冻结真值段（经 `revive_cost`），
//! 技能学习只查 `AbilityCatalog` 的族别 / 等级 / 层数真值，数值一律
//! `[待核]` 按 ADR 0004 运行时由本机合法导出表注入，不冻结编译期玩法真值。
//!
//! 产出的 `GameplayCommandKind` 只是内部意图，调用侧逐条经既有
//! `validate_gameplay_command` + `apply_gameplay` 同一门落地；本模块不写
//! `RtsMatch`、不新增权威运行态字段 / 帧阶段 / 随机流 / 命令变体 / 第二
//! 决策源，不进 `compute_state_hash()` / `SNAPSHOT_VERSION` 快照 /
//! `first_difference()`，不 bump 三版本号（ADR 0001 / 0002 / 0004）。

use std::collections::{BTreeMap, BTreeSet};

use crate::ability_system::AbilityCategory;
use crate::ai_build_array_rules::{BuildBudget, BuildLoopInput, RowCost, unit_row_cost};
use crate::entity::EntityId;
use crate::fixed::SCALE;
use crate::gameplay::{DefId, FrozenDefinitions, GameplayCommandKind, TownHallTier};

/// 训练链四段稳定语义顺序（诊断 / 回归判据，不进权威状态）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrainingSegment {
    /// 祭坛完工后出英雄。
    Hero,
    /// 兵营完工后训练近战 / 远程兵。
    Army,
    /// 英雄技能点按稳定 `DefId` 序学习。
    Skill,
    /// 阵亡英雄在祭坛按冻结真值复活。
    Revive,
}

/// 四段稳定执行顺序；与 `hero_training_commands` 的拼接顺序一致。
pub const TRAINING_SEGMENTS: [TrainingSegment; 4] = [
    TrainingSegment::Hero,
    TrainingSegment::Army,
    TrainingSegment::Skill,
    TrainingSegment::Revive,
];

/// 决策编排的 owned 只读训练投影（稳定 `EntityId` / `DefId` 键序）。
///
/// 全部由既有权威态（实体表 / 生产队列 / 施工占位 / 技能点 / 死亡与复活
/// 登记）投影，不反写任何权威字段、不新增第二套训练 / 复活状态。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct TrainingView {
    /// 目标席存活英雄（稳定 `EntityId` 序）：`(实体, 定义, 等级)`。
    pub heroes: Vec<(EntityId, DefId, u32)>,
    /// 目标席存活祭坛（稳定 `EntityId` 序）：`(实体, 定义)`。
    pub altars: Vec<(EntityId, DefId)>,
    /// 目标席存活兵营类生产者（稳定 `EntityId` 序）：`(实体, 定义)`。
    pub barracks: Vec<(EntityId, DefId)>,
    /// 已登记死亡且可复活的英雄（稳定 `EntityId` 序）：`(实体, 等级)`。
    pub dead_heroes: Vec<(EntityId, u32)>,
    /// 已在复活队列中的英雄（稳定 `EntityId` 序）。
    pub queued_revives: BTreeSet<EntityId>,
    /// 英雄剩余技能点（稳定 `EntityId` 键序）。
    pub skill_points: BTreeMap<EntityId, u32>,
    /// 已学技能等级（稳定 `(EntityId, DefId)` 键序）。
    pub learned: BTreeMap<(EntityId, DefId), u32>,
    /// 施工占位或建筑生产队列未完工的生产者（建筑未完工 MUST 拒单）。
    pub under_construction: BTreeSet<EntityId>,
}

/// 冻结角色登记的本族判据；不按席位号 / 名字 / rawcode 合成族别。
fn race_matches(defs: &FrozenDefinitions, race_code: u8, def_id: DefId) -> bool {
    defs.faction_role(def_id)
        .is_some_and(|role| role.slot.code() == race_code)
}

/// 冻结 tier 需求链判据；未登记需求视为无门槛（与权威侧同口径）。
///
/// 伞 change 第 7 项：真值注入态（`upgrade_costs` 非空）下需求链为空
/// MUST 显式拒单，不把空链当恒 true 放行；完全未注入的中性夹具沿用
/// 既有回落、逐字节不变。
fn tier_ok(defs: &FrozenDefinitions, tier: TownHallTier, def_id: DefId) -> bool {
    if !defs.upgrade_costs().is_empty() && defs.tier_requirements().is_empty() {
        return false;
    }
    defs.tier_requirement(def_id)
        .is_none_or(|required| required <= tier)
}

/// 英雄池判据：类别表 + 本族角色 + 生产者能力 + 造价真值 + tier 前置。
fn hero_candidate(
    defs: &FrozenDefinitions,
    input: &BuildLoopInput,
    race_code: u8,
    altar_def: DefId,
    hero_def: DefId,
) -> bool {
    defs.is_hero(hero_def)
        && race_matches(defs, race_code, hero_def)
        && defs.can_produce(altar_def, hero_def)
        && defs.units().contains_key(&hero_def)
        && defs.unit_cost(hero_def).is_some()
        && tier_ok(defs, input.town_hall_tier, hero_def)
}

/// 军队判据：被本族生产者列出、非建筑 / 非工人 / 非英雄、造价与 tier 齐备。
fn army_candidate(
    defs: &FrozenDefinitions,
    input: &BuildLoopInput,
    race_code: u8,
    def_id: DefId,
) -> bool {
    defs.faction_role(def_id)
        .is_some_and(|role| role.slot.code() == race_code && !role.is_building && !role.is_worker)
        && !defs.is_hero(def_id)
        && defs.units().contains_key(&def_id)
        && defs.unit_cost(def_id).is_some()
        && tier_ok(defs, input.town_hall_tier, def_id)
}

/// 祭坛完工后按稳定 `DefId` 序出英雄；一个祭坛本 pass 只占一次。
fn push_hero_training(
    defs: &FrozenDefinitions,
    input: &BuildLoopInput,
    view: &TrainingView,
    race_code: u8,
    budget: &mut BuildBudget,
    used: &mut BTreeSet<EntityId>,
    commands: &mut Vec<GameplayCommandKind>,
) {
    let mut scheduled: BTreeSet<DefId> = BTreeSet::new();
    for &(altar, altar_def) in &view.altars {
        if view.under_construction.contains(&altar) || used.contains(&altar) {
            continue;
        }
        if !defs.is_altar(altar_def) {
            continue;
        }
        // `hero_defs` 是 `BTreeSet<DefId>`，天然稳定键序；census 已拥有的
        // 英雄不重复训练，避免同一祭坛每 pass 反复下同一个英雄单。
        let Some(hero_def) = defs.hero_defs().iter().copied().find(|&hero_def| {
            !scheduled.contains(&hero_def)
                && input.census.count(hero_def) == 0
                && hero_candidate(defs, input, race_code, altar_def, hero_def)
        }) else {
            continue;
        };
        let Some(cost) = unit_row_cost(defs, hero_def) else {
            continue;
        };
        if !budget.can_afford(&cost) {
            continue;
        }
        budget.spend(&cost);
        scheduled.insert(hero_def);
        used.insert(altar);
        commands.push(GameplayCommandKind::Train {
            producer: altar,
            unit_def: hero_def,
            is_building: false,
        });
    }
}

/// 兵营完工后按稳定 `DefId` 序各挑一个近战 / 远程兵；射程以冻结
/// `UnitDef.range_raw`（Q47.16 原始值）与 `SCALE` 整数比较，无浮点。
/// `[取舍]` 一个整数格为近战 / 远程的分界，属本项目语义形状而非经典
/// 规则真值；真值列缺失时仍只查冻结定义，MUST NOT 用名字白名单代替。
fn push_army_training(
    defs: &FrozenDefinitions,
    input: &BuildLoopInput,
    view: &TrainingView,
    race_code: u8,
    budget: &mut BuildBudget,
    used: &mut BTreeSet<EntityId>,
    commands: &mut Vec<GameplayCommandKind>,
) {
    for &(barracks, barracks_def) in &view.barracks {
        if view.under_construction.contains(&barracks) || used.contains(&barracks) {
            continue;
        }
        let Some(options) = defs.produced_units(barracks_def) else {
            continue;
        };
        let mut melee: Option<DefId> = None;
        let mut ranged: Option<DefId> = None;
        for &def_id in options {
            if !army_candidate(defs, input, race_code, def_id) {
                continue;
            }
            let range_raw = defs
                .units()
                .get(&def_id)
                .map(|unit| unit.range_raw)
                .unwrap_or(0);
            if range_raw > SCALE {
                if ranged.is_none() {
                    ranged = Some(def_id);
                }
            } else if melee.is_none() {
                melee = Some(def_id);
            }
        }
        let mut produced = false;
        for def_id in [melee, ranged].into_iter().flatten() {
            let Some(cost) = unit_row_cost(defs, def_id) else {
                continue;
            };
            if !budget.can_afford(&cost) {
                continue;
            }
            budget.spend(&cost);
            produced = true;
            commands.push(GameplayCommandKind::Train {
                producer: barracks,
                unit_def: def_id,
                is_building: false,
            });
        }
        if produced {
            used.insert(barracks);
        }
    }
}

/// 技能点按 `AbilityCatalog` 稳定 `DefId` 序学习；族别 / 等级需求 / 技能
/// 层数全由冻结清单与既有技能点权威态给出，不写散落名字白名单。
fn push_skill_learning(
    defs: &FrozenDefinitions,
    view: &TrainingView,
    commands: &mut Vec<GameplayCommandKind>,
) {
    for &(hero, hero_def, level) in &view.heroes {
        let points = view.skill_points.get(&hero).copied().unwrap_or(0);
        if points == 0 {
            continue;
        }
        let Some(slot) = defs.faction_role(hero_def).map(|role| role.slot) else {
            continue;
        };
        let mut spent: BTreeMap<DefId, u32> = BTreeMap::new();
        for _ in 0..points {
            let next =
                defs.ability_system()
                    .abilities
                    .entries()
                    .iter()
                    .find_map(|(&ability, entry)| {
                        let learned = view
                            .learned
                            .get(&(hero, ability))
                            .copied()
                            .unwrap_or(0)
                            .saturating_add(spent.get(&ability).copied().unwrap_or(0));
                        (entry.faction == slot
                            && matches!(
                                entry.category,
                                AbilityCategory::HeroBasic | AbilityCategory::HeroUltimate
                            )
                            && u32::from(entry.level_req) <= level
                            && learned < u32::from(entry.levels))
                        .then_some(ability)
                    });
            let Some(ability) = next else {
                break;
            };
            *spent.entry(ability).or_insert(0) += 1;
            commands.push(GameplayCommandKind::LearnAbility { hero, ability });
        }
    }
}

/// 英雄阵亡且祭坛可用时按 `ReviveConstants` 冻结真值提交 `ReviveHero`。
///
/// 费用 / 时间真值由 `defs.revive_cost(level)` 给出，权威结算仍在既有
/// `submit_revive` 事务入口；本函数只做同源预算门控，MUST NOT 新增第二套
/// 复活状态或冻结编译期复活费用。
fn push_revive(
    defs: &FrozenDefinitions,
    view: &TrainingView,
    budget: &mut BuildBudget,
    commands: &mut Vec<GameplayCommandKind>,
) {
    for &(hero, level) in &view.dead_heroes {
        if view.queued_revives.contains(&hero) {
            continue;
        }
        let Some(&(altar, altar_def)) = view
            .altars
            .iter()
            .find(|&&(id, def_id)| defs.is_altar(def_id) && !view.under_construction.contains(&id))
        else {
            break;
        };
        let cost = defs.revive_cost(level);
        let row = RowCost {
            gold: cost.gold,
            lumber: cost.lumber,
            food_used: cost.food,
            food_made: 0,
        };
        if !budget.can_afford(&row) {
            continue;
        }
        budget.spend(&row);
        commands.push(GameplayCommandKind::ReviveHero {
            hero,
            altar,
            altar_def,
        });
    }
}

/// 四段稳定顺序产出内部命令种类（调用侧统一冻结帧 / 席位 / 序号）。
///
/// 与 `run_build_loop` 共用同一份 `BuildLoopInput` 只读投影、同一份运行
/// 预算起点（各自独立 `spend` 副本，不反写权威经济），全整数、无墙钟、
/// 无 `HashMap` 迭代序；缺真值 / 缺生产者 / 未完工 / 买不起一律显式不
/// 产出，不静默回落形状表（ADR 0002 / ADR 0004 / R4.1 / R4.2）。
pub fn hero_training_commands(
    defs: &FrozenDefinitions,
    input: &BuildLoopInput,
    view: &TrainingView,
    race_code: u8,
) -> Vec<GameplayCommandKind> {
    let mut commands = Vec::new();
    let mut budget = input.budget;
    let mut used = BTreeSet::new();
    for segment in TRAINING_SEGMENTS {
        match segment {
            TrainingSegment::Hero => push_hero_training(
                defs,
                input,
                view,
                race_code,
                &mut budget,
                &mut used,
                &mut commands,
            ),
            TrainingSegment::Army => push_army_training(
                defs,
                input,
                view,
                race_code,
                &mut budget,
                &mut used,
                &mut commands,
            ),
            TrainingSegment::Skill => push_skill_learning(defs, view, &mut commands),
            TrainingSegment::Revive => push_revive(defs, view, &mut budget, &mut commands),
        }
    }
    commands
}

#[cfg(test)]
#[path = "ai_hero_training_rules_tests.rs"]
mod tests;
