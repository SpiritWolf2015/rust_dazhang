//! 攻防升级真实 ID / 费用 / 前置与主基地 T1→T2→T3 tier 链的纯函数规则（伞 change 第 7 项）。
//!
//! 只读对照（`openwar3` MIT 固定提交 `f66d2830`，用 Rust 重写等价语义、不复制源文件）：
//! K1 `src/ai/human.ts:137-207`、`orc.ts:165-211`、`elf.ts:183-217`、
//! `undead.ts:150-180`（`setBuildUpgr` 行的顺序与 tier 分层语义）；
//! K2 `src/ai/aiPlayer.ts:695`（`setBuildUnit`）、`:954-957`（tier 属主城升级）、
//! `:860`（`runBuildLoop` 预算循环）、`src/ai/index.ts:248-266`（`buildPass` 稳定序）。
//! 业务规则 `R12.7` / `R4.1` / `R3.2` / `R3.3` / `S1`，数值真值 `[待核]`
//! 按 ADR 0004 运行时由本机合法导出表注入，MUST NOT 冻结编译期玩法常量。
//!
//! 本模块只做**冻结定义层 + 既有权威态 owned 投影**的精确查表与显式准入：
//! 升级 `DefId` 取 `upgrade_costs` 与 `tier_requirements` 双真值登记的
//! 稳定 `DefId` 序；费用取 `UpgradeCostDef.gold_cost_base` /
//! `lumber_cost_base`，前置取 `tier_requirements` 的需求 tier 与
//! `UpgradeCostDef.required_tier`，主城升级费用取 `TownHallConstants::cost`。
//! MUST NOT 按 `rank` 取模、名字 / rawcode 白名单或合成常量选升级；
//! `tier_requirements` 为空 MUST 显式拒单，不得把空需求链当恒 true 放行。
//!
//! 决策侧与权威侧共用 [`research_admission`] 同一门；产出的命令仍走
//! `Research` / `UpgradeTownHall` 既有命令面，逐条经
//! `validate_gameplay_command` + `apply_gameplay` 落地。本模块不写
//! `RtsMatch`、不新增权威运行态字段 / 随机流 / 帧阶段 / 命令变体 /
//! 命令排序键，不进 `compute_state_hash()` / 快照 / `first_difference()`，
//! 不 bump 三版本号（ADR 0002 §2-8 / ADR 0004）。

use std::collections::BTreeSet;

use crate::entity::EntityId;
use crate::gameplay::{DefId, FrozenDefinitions, TownHallTier};

/// 研发 / tier 链决策的 owned 只读投影（不进权威状态）。
///
/// 全部来自既有 `PlayerEconomy` / `TownHallUpgradeState` / census 的键序，
/// 由唯一决策编排点构造；缺省空投影即「无已完成 / 无进行中 / 无主城」。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ResearchAdmission {
    /// 已完成科技（稳定 `DefId` 序，取 `PlayerEconomy.upgrades` 为真者）。
    pub completed: BTreeSet<DefId>,
    /// 进行中的研发 `DefId`（取 `PlayerEconomy.research` 单槽）。
    pub in_progress: Option<DefId>,
    /// 目标席主城实体与定义（稳定 `EntityId` 序）。
    pub town_halls: Vec<(EntityId, DefId)>,
    /// 已有进行中主城升级的主城实体（稳定 `EntityId` 序）。
    pub town_hall_queue: BTreeSet<EntityId>,
}

/// 一次研发真值候选（全整数，不进权威状态）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ResearchCandidate {
    /// 冻结真值登记的升级 `DefId`（不用形状表 `rank` / 白名单）。
    pub upgrade: DefId,
    /// 一级升级黄金基础价（`UpgradeCostDef.gold_cost_base`）。
    pub gold_cost: i64,
    /// 一级升级木材基础价（`UpgradeCostDef.lumber_cost_base`）。
    pub lumber_cost: i64,
    /// 需求链登记的研发所需最低主城等级。
    pub required_tier: TownHallTier,
}

/// 一次主城 tier 升级真值候选（全整数，不进权威状态）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TierUpgradeCandidate {
    /// 既有主城实体（稳定 `EntityId` 序中的首个可用者）。
    pub town_hall: EntityId,
    /// 主城定义 ID（须命中 `town_hall_defs` 类别表）。
    pub town_hall_def: DefId,
    /// 当前 tier 的下一级（T1→T2→T3，禁止跳级）。
    pub target_tier: TownHallTier,
    /// 目标等级黄金费用（`TownHallConstants::cost`）。
    pub gold_cost: i64,
    /// 目标等级木材费用（`TownHallConstants::cost`）。
    pub lumber_cost: i64,
}

/// tier 需求链是否真实登记；空链 MUST NOT 当恒 true 放行（Scenario ②）。
pub fn tier_chain_is_registered(defs: &FrozenDefinitions) -> bool {
    !defs.tier_requirements().is_empty()
}

/// 目标等级在需求链里是否有解锁项（逐级解锁建筑与科技）。
///
/// 只查冻结 `tier_requirements` 的稳定 `DefId` 键序，不用等级字面量
/// 反推任何真值；无解锁项即显式不可升级。
pub fn tier_chain_unlocks(defs: &FrozenDefinitions, target: TownHallTier) -> bool {
    tier_chain_is_registered(defs)
        && defs
            .tier_requirements()
            .values()
            .any(|&required| required == target)
}

/// 研发真值行的稳定 `DefId` 序解析：双真值表登记且前置不冲突。
///
/// `upgrade_costs` 是 `BTreeMap<DefId, _>`，天然稳定键序；`rank` 既不
/// 作下标也不作取模输入，未登记 `DefId` 显式剔除。
pub fn resolve_research_row(defs: &FrozenDefinitions) -> Option<DefId> {
    if !tier_chain_is_registered(defs) {
        return None;
    }
    defs.upgrade_costs()
        .keys()
        .copied()
        .find(|&def_id| defs.tier_requirement(def_id).is_some())
}

/// 单一研发的显式准入（决策侧与权威侧同源）：返回真值费用，否则拒单。
///
/// 六道门全部只读冻结真值与 owned 投影：① 需求链非空；② 该升级已登记
/// 需求链（缺登记不是「无门槛」而是拒单）；③ 当前 tier ≥ 需求 tier；
/// ④ `upgrade_costs` 有费用真值且注入的 `required_tier` 已满足；
/// ⑤ 未完成 / 无进行中研发（不重复扣费）；⑥ 黄金 / 木材足额。
/// 任一门不过返回 `None`，调用侧 MUST NOT 写任何权威字段。
pub fn research_admission(
    defs: &FrozenDefinitions,
    upgrade: DefId,
    tier: TownHallTier,
    gold: i64,
    lumber: i64,
    admission: &ResearchAdmission,
) -> Option<ResearchCandidate> {
    if !tier_chain_is_registered(defs) {
        return None;
    }
    let required_tier = defs.tier_requirement(upgrade)?;
    if required_tier > tier {
        return None;
    }
    let cost = defs.upgrade_cost(upgrade)?;
    if cost.required_tier.is_some_and(|required| required > tier) {
        return None;
    }
    if admission.completed.contains(&upgrade) || admission.in_progress.is_some() {
        return None;
    }
    let gold_cost = cost.gold_cost_base.max(0);
    let lumber_cost = cost.lumber_cost_base.max(0);
    if gold < gold_cost || lumber < lumber_cost {
        return None;
    }
    Some(ResearchCandidate {
        upgrade,
        gold_cost,
        lumber_cost,
        required_tier,
    })
}

/// 按稳定 `DefId` 序挑首个通过 [`research_admission`] 的研发真值行。
///
/// 真值注入态的 `setProduce` 升级落点；空链 / 缺前置 / 缺费用 / 已完成
/// 一律显式 `None`，不回落形状表或合成键。
pub fn select_research(
    defs: &FrozenDefinitions,
    tier: TownHallTier,
    gold: i64,
    lumber: i64,
    admission: &ResearchAdmission,
) -> Option<ResearchCandidate> {
    if !tier_chain_is_registered(defs) {
        return None;
    }
    defs.upgrade_costs()
        .keys()
        .copied()
        .find_map(|def_id| research_admission(defs, def_id, tier, gold, lumber, admission))
}

/// 主城 T1→T2→T3 逐级升级真值候选。
///
/// 需求链为空 / 目标 tier 无解锁项 / 已到 T3 / 无主城实体 / 无类别登记 /
/// 无冻结费用 / 主城已在升级队列时显式 `None`；`TownHallTier::successor`
/// 保证逐级递进，稳定 `EntityId` 序由 census 的 `town_halls` 保证。
pub fn select_town_hall_upgrade(
    defs: &FrozenDefinitions,
    tier: TownHallTier,
    admission: &ResearchAdmission,
) -> Option<TierUpgradeCandidate> {
    if !tier_chain_is_registered(defs) {
        return None;
    }
    let target_tier = tier.successor()?;
    if !tier_chain_unlocks(defs, target_tier) {
        return None;
    }
    let cost = defs.town_hall_constants().cost(target_tier)?;
    let (town_hall, town_hall_def) =
        admission.town_halls.iter().copied().find(|&(id, def_id)| {
            !admission.town_hall_queue.contains(&id) && defs.is_town_hall(def_id)
        })?;
    Some(TierUpgradeCandidate {
        town_hall,
        town_hall_def,
        target_tier,
        gold_cost: cost.gold,
        lumber_cost: cost.lumber,
    })
}

#[cfg(test)]
#[path = "ai_research_tier_rules_tests.rs"]
mod tests;
