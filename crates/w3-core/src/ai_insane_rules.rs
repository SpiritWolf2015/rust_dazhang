//! INSANE 引擎特权与只读知识门的形状表（伞 change 子 change 7）。
//!
//! 只读对照（固定提交 `f66d2830`）：`openwar3/src/ai/aiPlayer.ts:331-352`
//! （`bypassFog = difficulty === MELEE_INSANE`）、`:376-425`（`knows` 门）、
//! `openwar3/src/game/rts.ts:1465-1480`、`openwar3/src/sim/world.ts:5376-5386,29876-29879`
//! （`harvestBonus` 只在 DEPOSIT 乘一次且仍穿 `upkeepShare` / `afterTax`）、
//! `openwar3/docs/melee-ai.md:246-263`、`openwar3/docs/computer-plus.md:160-175`。
//! 业务规则 `R12.7` / `R12.2` / `R10.5` / `R3.2` / `R9.3`。
//!
//! 特权 MUST 只经 `engine_privilege()` / `difficulty_rule()` 精确查表命中
//! `Insane`；`bypassFog` 只作**基于 `R10.5` 按玩家视角分槽的权威迷雾状态
//! 的只读知识门**，只放宽「地图从未承诺的敌方扩张是否可见 / 该扩张是否有塔」
//! 两问。敌方主基地、野怪营地、己方城镇属地图已知数据，MUST NOT 受门控。
//! MUST NOT 反写 `RtsMatch` / 另立第二套网格 / 改写迷雾权威态；迷雾仍进
//! FNV-1a 状态哈希、`SNAPSHOT_VERSION` 快照、`first_difference()` 与恢复。
//! 本模块不新增权威运行态字段、不 bump 三版本号（ADR 0001 / 0002 / 0004）。
//! **倍率真值 `[待核]`，按 ADR 0004 运行时读本机合法导出表注入**。

use crate::ai_difficulty_rules::{
    AiDifficulty, difficulty_code, difficulty_rule, engine_privilege,
};
use crate::gameplay::FrozenDefinitions;

/// 两项引擎特权（稳定序）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InsanePrivilege {
    /// 迷雾只读知识门（只放宽两问）。
    BypassFog,
    /// DEPOSIT 端一次性采集收益倍率（真值 `[待核]`）。
    DepositBonus,
}

/// 知识门只放宽的两个问题；地图已知数据不在本表内。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KnowledgeQuestion {
    /// 地图从未承诺的敌方扩张是否可见。
    EnemyExpansionVisible,
    /// 该扩张是否有塔。
    ExpansionTowered,
}

/// 一条特权记录（稳定码 → 特权 → 适用难度）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InsanePrivilegeRule {
    /// 稳定码（升序、无重复）。
    pub code: u8,
    /// 特权类别。
    pub privilege: InsanePrivilege,
    /// 适用难度（只登记 `Insane`）。
    pub difficulty: AiDifficulty,
}

/// 特权静态表：两项都只登记 `Insane`。
pub const INSANE_PRIVILEGES: &[InsanePrivilegeRule] = &[
    InsanePrivilegeRule {
        code: 1,
        privilege: InsanePrivilege::BypassFog,
        difficulty: AiDifficulty::Insane,
    },
    InsanePrivilegeRule {
        code: 2,
        privilege: InsanePrivilege::DepositBonus,
        difficulty: AiDifficulty::Insane,
    },
];

/// 知识门只放宽的两问（地图已知数据 MUST NOT 出现在表内）。
pub const KNOWLEDGE_QUESTIONS: &[KnowledgeQuestion] = &[
    KnowledgeQuestion::EnemyExpansionVisible,
    KnowledgeQuestion::ExpansionTowered,
];

/// 精确查表：未知特权码显式返回 `None`。
pub fn privilege_rule(code: u8) -> Option<&'static InsanePrivilegeRule> {
    INSANE_PRIVILEGES.iter().find(|rule| rule.code == code)
}

/// 按难度派生特权：只经 `engine_privilege` 查表列命中 `Insane`，保持表内稳定序。
///
/// `Newbie` / `Normal` 与未登记档产出空迭代（显式失败、不静默授予特权）。
pub fn privileges(difficulty: AiDifficulty) -> impl Iterator<Item = InsanePrivilege> {
    let admitted = engine_privilege(difficulty) == Some(true)
        && difficulty_rule(difficulty_code(difficulty))
            .is_some_and(|rule| rule.difficulty == difficulty);
    INSANE_PRIVILEGES
        .iter()
        .filter(move |rule| admitted && rule.difficulty == difficulty)
        .map(|rule| rule.privilege)
}

/// 只读知识门：只有 `BypassFog` 放宽两问，`DepositBonus` 不涉及知识。
///
/// 返回的两问只作基于权威迷雾分槽的只读判据，MUST NOT 反写 `RtsMatch`、
/// MUST NOT 另立网格；地图已知数据（敌方主基地 / 野怪营地 / 己方城镇）
/// 不在返回集合内，因此不受门控。
pub fn knows_gate(privilege: InsanePrivilege) -> Option<&'static [KnowledgeQuestion]> {
    match privilege {
        InsanePrivilege::BypassFog => Some(KNOWLEDGE_QUESTIONS),
        InsanePrivilege::DepositBonus => None,
    }
}

/// DEPOSIT 端一次性倍率分子：只查 [`FrozenDefinitions`] 的冻结真值表。
///
/// 倍率真值 `[待核]` 按 ADR 0004 运行时读本机合法导出表注入，MUST NOT
/// 冻结进 `DIFFICULTY_RULES` 的编译期形状倍率 / Computer+ 原创数值。
/// 只经 `privileges` → `engine_privilege` 精确查表命中 `Insane` 的
/// `DepositBonus` 特权才授权；`Newbie` / `Normal` / 未登记档与未注入档
/// 一律中性 `1`（显式失败、不静默授予特权）。只在 DEPOSIT 入账乘一次、
/// 仍穿既有 `upkeepShare` / `afterTax` 的 `R3.2` 维护费 / 税收，
/// MUST NOT 改 pickup 携带量 / 矿点枯竭时程 / 资源点权威状态。
pub fn deposit_bonus_numerator(defs: &FrozenDefinitions, difficulty: AiDifficulty) -> u32 {
    if !privileges(difficulty).any(|item| item == InsanePrivilege::DepositBonus) {
        return 1;
    }
    defs.difficulty_bonus(difficulty_code(difficulty))
        .map_or(1, |bonus| bonus.deposit_bonus_numerator.max(1))
}

#[cfg(test)]
#[path = "ai_insane_rules_tests.rs"]
mod tests;
