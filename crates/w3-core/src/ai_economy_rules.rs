//! 采集 / 维修 / 扩张决策的形状表（伞 change 子 change 4）。
//!
//! 只读对照（固定提交 `f66d2830`）：`openwar3/src/ai/index.ts:248-266`
//! （`buildPass` 中维修先于采集切分）、`openwar3/src/ai/aiPlayer.ts:1873-1880`
//! （`harvestGold` / `harvestWood` 累积有序切片）、`:1889-1943`
//! （`applyHarvest` 按声明顺序逐片分配、已在岗不重派）、
//! `:2250`（`applyRepairs`）、`openwar3/src/sim/world.ts:29876-29899`
//! （`harvestBonus` 只在 DEPOSIT 端乘一次且仍穿 `upkeepShare` / `afterTax`）、
//! `openwar3/docs/melee-ai.md:128-179`（`SetPeonsRepair` 全难度无条件）。
//! 业务规则 `R12.7` / `R12.2` / `R3.2` / `R9.3` / `R1.1`。
//!
//! 本模块只登记编译期语义形状与纯函数判据：不新增权威运行态字段、不进
//! `compute_state_hash()` / 快照 / `first_difference()`，不 bump 三版本号，
//! 不写 `RtsMatch`，不改 pickup 端携带量 / 矿点枯竭时程 / 资源点权威状态
//! （ADR 0001 / 0002 / 0004）。**数值真值 `[待核]`，按 ADR 0004 运行时读
//! 本机合法导出表注入**；切片等级 / 耐心 / 倍率分子一律是合成中性形状。

use crate::ai_difficulty_rules::{AiDifficulty, DifficultyRule, difficulty_code, difficulty_rule};
use crate::ai_insane_rules::deposit_bonus_numerator;
use crate::gameplay::FrozenDefinitions;

/// 冻结的 30 Hz 整数帧换算口径（形状用，非玩法真值）。
pub const SHAPED_LOGIC_FPS: u64 = 30;

/// 经济决策的三类 pass（稳定序：维修 → 采集切分 → 扩张）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EconomyPass {
    /// `SetPeonsRepair`：维修 crew 先占名额，全难度无条件。
    Repair,
    /// `applyHarvest`：按声明次序分配累积有序切片。
    Harvest,
    /// 扩张决策，耐心按难度规则行的 `expansion_patience` 形状。
    Expansion,
}

/// 一个经济 pass 形状记录。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EconomyPassRule {
    /// 稳定码（升序、无重复）。
    pub code: u8,
    /// pass 类别。
    pub pass: EconomyPass,
    /// 扩张耐心权重（只有扩张行取 1，用于帧换算形状）。
    pub patience_weight: u8,
}

/// 经济 pass 静态表（维修 MUST 在采集之前，扩张耐心按规则行派生）。
pub const ECONOMY_PASSES: &[EconomyPassRule] = &[
    EconomyPassRule {
        code: 1,
        pass: EconomyPass::Repair,
        patience_weight: 0,
    },
    EconomyPassRule {
        code: 2,
        pass: EconomyPass::Harvest,
        patience_weight: 0,
    },
    EconomyPassRule {
        code: 3,
        pass: EconomyPass::Expansion,
        patience_weight: 1,
    },
];

/// 一条累积有序的采集切片形状：`rank` 为合成中性难度等级形状。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HarvestSlice {
    /// 稳定切片码（升序、无重复）。
    pub code: u8,
    /// 切片等级形状（累积有序，等级越高切片越多）。
    pub rank: u8,
    /// 语义标签（只作对照，不进权威状态）。
    pub label: &'static str,
}

/// 累积有序切片静态表（按声明次序即优先级）。
pub const HARVEST_SLICES: &[HarvestSlice] = &[
    HarvestSlice {
        code: 1,
        rank: 1,
        label: "GOLD_PRIMARY",
    },
    HarvestSlice {
        code: 2,
        rank: 2,
        label: "LUMBER_PRIMARY",
    },
    HarvestSlice {
        code: 3,
        rank: 3,
        label: "GOLD_SECONDARY",
    },
];

/// 精确查表：未知 pass 码显式返回 `None`，不回落默认 pass。
pub fn economy_pass(code: u8) -> Option<&'static EconomyPassRule> {
    ECONOMY_PASSES.iter().find(|rule| rule.code == code)
}

/// 精确查表：未知切片码显式返回 `None`。
pub fn harvest_slice(code: u8) -> Option<&'static HarvestSlice> {
    HARVEST_SLICES.iter().find(|slice| slice.code == code)
}

/// 累积有序切片：按难度规则行的等级形状过滤，保持表内稳定序。
///
/// 低档切片必为高档切片前缀（累积而非重排）；已在正确岗位的单位由
/// 调用侧以稳定 `EntityId` 序的空闲集合保证不重派（帧内无序不进入规则）。
pub fn harvest_slices(rule: &DifficultyRule) -> impl Iterator<Item = &'static HarvestSlice> {
    let max_rank = rule.max_upgrade_rank;
    HARVEST_SLICES
        .iter()
        .filter(move |slice| slice.rank <= max_rank)
}

/// `SetPeonsRepair` 全难度无条件：只查规则行是否存在，不写难度散落 if 链。
///
/// 未登记难度显式返回 `false`（显式失败，不静默授予 pass）。
pub fn repair_applies(difficulty: AiDifficulty) -> bool {
    difficulty_rule(difficulty_code(difficulty)).is_some()
}

/// 采集切片的目标名额形状（合成中性形状，真值 `[待核]` 运行时注入）。
///
/// 只查 `harvest_factor_numerator` 语义列，与 DEPOSIT 端倍率严格分账：
/// 倍率只由 [`FrozenDefinitions`] 冻结真值给出，MUST NOT 拿名额形状列
/// 冒充倍率，也 MUST NOT 把编译期形状冻结成 DEPOSIT 入账常量。
pub fn harvest_slice_capacity(rule: &DifficultyRule) -> u32 {
    rule.harvest_factor_numerator.max(1)
}

/// DEPOSIT 端一次性入账倍率分子：只查冻结真值表并经 `Insane` 特权授权。
///
/// 倍率真值 `[待核]` 按 ADR 0004 运行时读本机合法导出表注入；MUST NOT
/// 在 pickup 端乘、MUST NOT 乘两次、MUST NOT 改携带量或矿点枯竭时程，
/// 且仍受既有 `upkeepShare` / `afterTax` 经济规则约束。
pub fn deposit_factor(defs: &FrozenDefinitions, difficulty: AiDifficulty) -> u32 {
    deposit_bonus_numerator(defs, difficulty)
}

/// DEPOSIT 端一次性入账的纯整数结算：入参是既有 `afterTax` /
/// `upkeepShare` 结算后的入账额，倍率只在此处乘一次（无第二套资源账本）。
pub fn deposit_amount(
    defs: &FrozenDefinitions,
    difficulty: AiDifficulty,
    post_tax_amount: i64,
) -> i64 {
    post_tax_amount.saturating_mul(i64::from(deposit_factor(defs, difficulty)))
}

/// 扩张耐心次数（合成中性形状；真值 `[待核]` 按 ADR 0004 运行时注入）。
pub fn expansion_patience(rule: &DifficultyRule) -> u8 {
    rule.expansion_patience
}

/// 扩张耐心换算成 30 Hz 整数帧（ADR 0002 §2），不读墙钟、不引入浮点。
pub fn expansion_delay_frames(rule: &DifficultyRule) -> u64 {
    u64::from(expansion_patience(rule)) * SHAPED_LOGIC_FPS
}

#[cfg(test)]
#[path = "ai_economy_rules_tests.rs"]
mod tests;
