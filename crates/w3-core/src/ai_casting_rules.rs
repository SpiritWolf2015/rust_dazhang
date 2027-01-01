//! 施法决策分层与不作弊可用性门的形状表（伞 change 子 change 6）。
//!
//! 只读对照（固定提交 `f66d2830`）：`openwar3/src/ai/casting.ts:45`
//! （`CAST_PERIOD` 独立时钟）、`:226`（`AiCaster.pass` 友敌池）、
//! `:497-524`（`armAutocasts` → `tickDefend` → `tryCast` 与 `castUseError`
//! 可用性门）、`:605-623`（`wants` / `aim`）、`openwar3/docs/melee-ai.md:268-334`
//! （Spells 段与「where it runs, and why it cannot cheat」）。
//! 业务规则 `R12.7` / `R12.2` / `R10.5` / `R9.3` / `R1.1`。
//!
//! 本模块只登记编译期形状与纯函数判据：实际 `Cast` 命令仍由既有
//! `sim_match_ai_casting.rs` / `run_ai_casting` **单一接缝**产出，
//! MUST NOT 新增第二套施法决策源 / 随机流；可见性只读消费 `R10.5`
//! 按玩家视角分槽的权威迷雾状态，MUST NOT 反写 `RtsMatch` / 另立网格。
//! 不新增权威运行态字段、不进哈希 / 快照 / `first_difference()`、不 bump
//! 三版本号（ADR 0001 / 0002 / 0004）。**数值真值 `[待核]`，按 ADR 0004
//! 运行时读本机合法导出表注入**；周期按冻结的 30 Hz 换算成整数帧。

/// 施法 pass 独立时钟的 30 Hz 整数帧形状（真值 `[待核]`）。
const SHAPED_CAST_PERIOD_FRAMES: u32 = 30;

/// 施法决策的三个 pass（稳定序：`armAutocasts` → `tickDefend` → `tryCast`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CastPass {
    /// 装配自动施法。
    ArmAutocasts,
    /// 防御推进。
    TickDefend,
    /// 尝试施法。
    TryCast,
}

/// 友敌池分槽（按稳定 `EntityId` 序构造）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CastPool {
    /// 友方池 `own`。
    Own,
    /// 敌方池 `foes`（可见性只读消费权威迷雾分槽）。
    Foes,
}

/// 决策顺序形状：MUST 先问 legality gate，再问 wants / aim。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CastGate {
    /// 合法性门（魔力 / 冷却 / 升级前置 / Targets Allowed / 阵营 / 尸体）。
    Legality,
    /// 意愿门。
    Wants,
    /// 目标选择门。
    Aim,
}

/// 一条施法 pass 形状记录。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CastPassRule {
    /// 稳定码（升序、无重复）。
    pub code: u8,
    /// pass 类别。
    pub pass: CastPass,
    /// 友敌池。
    pub pool: CastPool,
    /// 独立时钟整数帧（形状）。
    pub period_frames: u32,
    /// 命令卡序（稳定）。
    pub card_rank: u8,
}

/// 施法 pass 形状静态表（独立时钟、友敌池与命令卡序稳定）。
pub const CAST_PASSES: &[CastPassRule] = &[
    CastPassRule {
        code: 1,
        pass: CastPass::ArmAutocasts,
        pool: CastPool::Own,
        period_frames: SHAPED_CAST_PERIOD_FRAMES,
        card_rank: 1,
    },
    CastPassRule {
        code: 2,
        pass: CastPass::TickDefend,
        pool: CastPool::Foes,
        period_frames: SHAPED_CAST_PERIOD_FRAMES,
        card_rank: 2,
    },
    CastPassRule {
        code: 3,
        pass: CastPass::TryCast,
        pool: CastPool::Foes,
        period_frames: SHAPED_CAST_PERIOD_FRAMES,
        card_rank: 3,
    },
];

/// 决策顺序稳定表：legality gate MUST 在 wants / aim 之前。
pub const CAST_DECISION_ORDER: &[CastGate] = &[CastGate::Legality, CastGate::Wants, CastGate::Aim];

/// 命令卡序稳定表（与 `CAST_PASSES.card_rank` 同序）。
pub const CAST_COMMAND_CARD_ORDER: &[CastPass] = &[
    CastPass::ArmAutocasts,
    CastPass::TickDefend,
    CastPass::TryCast,
];

/// 施法 pass 独立时钟（30 Hz 整数帧形状，真值 `[待核]`）。
pub fn casting_period_frames() -> u32 {
    SHAPED_CAST_PERIOD_FRAMES
}

/// 精确查表：未知 pass 码显式返回 `None`，不回落默认 pass。
pub fn cast_pass(code: u8) -> Option<&'static CastPassRule> {
    CAST_PASSES.iter().find(|rule| rule.code == code)
}

/// 不作弊可用性门的只读输入（不写权威状态、不另立网格）。
///
/// 所有列都由既有技能 / 命令校验门与 `R10.5` 权威迷雾分槽只读派生；
/// AI MUST NOT 比玩家的点击更宽松。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CastAdmission {
    /// 施法者当前魔力（整数）。
    pub mana: i64,
    /// 技能魔力消耗（整数）。
    pub mana_cost: i64,
    /// 该技能是否仍在冷却。
    pub cooldown_active: bool,
    /// 已学等级。
    pub learned_level: u8,
    /// 升级前置要求等级。
    pub required_level: u8,
    /// Targets Allowed 是否放行。
    pub target_allowed: bool,
    /// 目标阵营是否匹配。
    pub target_side_matches: bool,
    /// 该技能是否需要尸体。
    pub needs_corpse: bool,
    /// 是否存在尸体。
    pub corpse_available: bool,
    /// 目标是否被权威迷雾分槽揭示（只读）。
    pub fog_visible: bool,
}

/// 不作弊可用性门判据：legality gate 的所有列 MUST 全数放行。
///
/// 非法目标 / 冷却中 / 魔力不足 / 未达升级前置 / 无尸体 / 未被反隐揭示
/// 一律显式拒绝；AI 与玩家点击共用同一判据口径，不新增旁路。
pub fn cast_admission(rule: &CastAdmission) -> bool {
    rule.mana >= rule.mana_cost
        && !rule.cooldown_active
        && rule.learned_level >= rule.required_level
        && rule.target_allowed
        && rule.target_side_matches
        && rule.fog_visible
        && (!rule.needs_corpse || rule.corpse_available)
}

#[cfg(test)]
#[path = "ai_casting_rules_tests.rs"]
mod tests;
