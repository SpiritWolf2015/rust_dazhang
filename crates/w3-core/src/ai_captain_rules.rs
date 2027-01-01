//! captain 进攻波次 / 目标阶梯 / 英雄复活计价的形状表（伞 change 子 change 5）。
//!
//! 只读对照（固定提交 `f66d2830`）：`openwar3/docs/melee-ai.md:64-98`
//! （死去的英雄是 build row、按复活价而非基地价计价、复活队列计入 census）、
//! `:189-205`（The captain 六级 `pickTarget` ladder 与撤退 / 复原）、
//! `openwar3/src/ai/index.ts:37-40`（`NEWBIE_FIRST_WAVE_DELAY=240` /
//! `NEWBIE_WAVE_GAP=60`）、`:272-404`（`attackPass` / `tickIdle` / `pickTarget`
//! 单组状态机与阶梯短路顺序）。业务规则 `R12.7` / `R12.2` / `R9.3` / `R1.1`。
//!
//! 本模块只登记编译期语义形状与纯函数判据：不新增权威运行态字段、不进
//! `compute_state_hash()` / 快照 / `first_difference()`，不 bump 三版本号，
//! 只读既有 match-owned 主 LCG 当前值、MUST NOT 新增第二套随机流
//! （ADR 0001 / 0002 / 0004）。**数值真值 `[待核]`，按 ADR 0004 运行时读
//! 本机合法导出表注入**；帧数 / 复活系数 / 阶梯码一律是合成中性形状，
//! 浮点秒周期按冻结的 30 Hz 换算成整数帧，不读墙钟。

use crate::ai_difficulty_rules::{AiDifficulty, difficulty_code, difficulty_rule};
use crate::gameplay::FrozenDefinitions;

/// 单个 captain 编组的波次相位（稳定序）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WavePhase {
    /// 待机（首波延迟 / 波间隔内）。
    Idle,
    /// 编组（`FormGroup` 门槛）。
    Forming,
    /// 进攻（`attackPass`）。
    Attacking,
    /// 撤退 / 归巢（`tickIdle` 复原）。
    Home,
}

/// 六级目标阶梯 + 兜底项的稳定序标签。
///
/// 前六项对应 `SingleMeleeAttack` 分级短路求值，末项 `BaseFallback` 是
/// 阶梯未命中时的兜底敌方主基地；顺序即优先级，MUST NOT 动态重排。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TargetLadder {
    /// 清己方扩张 / 需要经验。
    NeedsExp,
    /// 拒敌扩张（塔 / `expSeen` 耐心）。
    DenyExpansion,
    /// 有攻城且白天或有空军则打主基地。
    BaseAssault,
    /// 等级窗口内野怪营地。
    CreepWindow,
    /// 主要野怪营地。
    MajorCamp,
    /// 次要野怪营地。
    SmallCamp,
    /// 兜底敌方主基地。
    BaseFallback,
}

/// 一条目标阶梯记录（稳定码 → 阶梯标签）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TargetStep {
    /// 稳定阶梯码（升序、无重复）。
    pub code: u8,
    /// 阶梯标签。
    pub ladder: TargetLadder,
}

/// 目标 ladder 稳定序（按短路求值次序登记，无重复）。
pub const TARGET_LADDER: &[TargetStep] = &[
    TargetStep {
        code: 1,
        ladder: TargetLadder::NeedsExp,
    },
    TargetStep {
        code: 2,
        ladder: TargetLadder::DenyExpansion,
    },
    TargetStep {
        code: 3,
        ladder: TargetLadder::BaseAssault,
    },
    TargetStep {
        code: 4,
        ladder: TargetLadder::CreepWindow,
    },
    TargetStep {
        code: 5,
        ladder: TargetLadder::MajorCamp,
    },
    TargetStep {
        code: 6,
        ladder: TargetLadder::SmallCamp,
    },
    TargetStep {
        code: 7,
        ladder: TargetLadder::BaseFallback,
    },
];

/// 一条 captain 形状记录：难度 × 波次相位的稳定表。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CaptainRule {
    /// 稳定码（升序、无重复）。
    pub code: u8,
    /// 适用难度。
    pub difficulty: AiDifficulty,
    /// 波次相位。
    pub phase: WavePhase,
    /// 复活价基础形状（真值 `[待核]`）。
    pub revive_base: u32,
    /// 复活价等级步长形状（真值 `[待核]`）。
    pub revive_level_step: u32,
}

/// captain 形状静态表（难度码升序 × 相位稳定序）。
pub const CAPTAIN_RULES: &[CaptainRule] = &[
    CaptainRule {
        code: 1,
        difficulty: AiDifficulty::Newbie,
        phase: WavePhase::Idle,
        revive_base: 10,
        revive_level_step: 2,
    },
    CaptainRule {
        code: 2,
        difficulty: AiDifficulty::Newbie,
        phase: WavePhase::Forming,
        revive_base: 10,
        revive_level_step: 2,
    },
    CaptainRule {
        code: 3,
        difficulty: AiDifficulty::Newbie,
        phase: WavePhase::Attacking,
        revive_base: 10,
        revive_level_step: 2,
    },
    CaptainRule {
        code: 4,
        difficulty: AiDifficulty::Newbie,
        phase: WavePhase::Home,
        revive_base: 10,
        revive_level_step: 2,
    },
    CaptainRule {
        code: 5,
        difficulty: AiDifficulty::Normal,
        phase: WavePhase::Idle,
        revive_base: 20,
        revive_level_step: 4,
    },
    CaptainRule {
        code: 6,
        difficulty: AiDifficulty::Normal,
        phase: WavePhase::Forming,
        revive_base: 20,
        revive_level_step: 4,
    },
    CaptainRule {
        code: 7,
        difficulty: AiDifficulty::Normal,
        phase: WavePhase::Attacking,
        revive_base: 20,
        revive_level_step: 4,
    },
    CaptainRule {
        code: 8,
        difficulty: AiDifficulty::Normal,
        phase: WavePhase::Home,
        revive_base: 20,
        revive_level_step: 4,
    },
    CaptainRule {
        code: 9,
        difficulty: AiDifficulty::Insane,
        phase: WavePhase::Idle,
        revive_base: 30,
        revive_level_step: 6,
    },
    CaptainRule {
        code: 10,
        difficulty: AiDifficulty::Insane,
        phase: WavePhase::Forming,
        revive_base: 30,
        revive_level_step: 6,
    },
    CaptainRule {
        code: 11,
        difficulty: AiDifficulty::Insane,
        phase: WavePhase::Attacking,
        revive_base: 30,
        revive_level_step: 6,
    },
    CaptainRule {
        code: 12,
        difficulty: AiDifficulty::Insane,
        phase: WavePhase::Home,
        revive_base: 30,
        revive_level_step: 6,
    },
];

/// 精确查表：未知 captain 行码显式返回 `None`。
pub fn captain_rule(code: u8) -> Option<&'static CaptainRule> {
    CAPTAIN_RULES.iter().find(|rule| rule.code == code)
}

/// 精确查表：未知阶梯码显式返回 `None`。
pub fn target_step(code: u8) -> Option<&'static TargetStep> {
    TARGET_LADDER.iter().find(|step| step.code == code)
}

/// 只读返回目标 ladder 稳定序（不复制、不重排）。
pub fn target_ladder() -> &'static [TargetStep] {
    TARGET_LADDER
}

/// 按难度过滤 captain 行，保持表内稳定序；未登记档产出空迭代。
pub fn captain_rules(difficulty: AiDifficulty) -> impl Iterator<Item = &'static CaptainRule> {
    CAPTAIN_RULES
        .iter()
        .filter(move |rule| rule.difficulty == difficulty)
}

/// 首波延迟整数帧：冻结真值注入优先，未注入档取语义表的合成中性占位。
///
/// 真值 `[待核]` 按 ADR 0004 运行时读本机合法导出表注入，MUST NOT 把
/// 编译期形状占位冒充经典波次真值；未登记档显式返回 `None`，
/// 不静默回落默认档；不把 0 当真值、显式中性不静默降级（ADR 0004）。
pub fn first_wave_frames(defs: &FrozenDefinitions, difficulty: AiDifficulty) -> Option<u64> {
    let rule = difficulty_rule(difficulty_code(difficulty))?;
    Some(
        defs.difficulty_bonus(rule.code)
            // 不把 0 当真值、显式中性不静默降级：注入 0 档回落语义表占位。
            .filter(|bonus| bonus.first_wave_delay_frames > 0)
            .map_or(rule.first_wave_delay_frames, |b| b.first_wave_delay_frames),
    )
}

/// 波间隔整数帧：注入 > 0 才取真值；不把 0 当真值、显式中性不静默降级。
pub fn wave_gap_frames(defs: &FrozenDefinitions, difficulty: AiDifficulty) -> Option<u64> {
    let rule = difficulty_rule(difficulty_code(difficulty))?;
    Some(
        defs.difficulty_bonus(rule.code)
            // 不把 0 当真值、显式中性不静默降级：注入 0 档回落语义表占位。
            .filter(|bonus| bonus.wave_gap_frames > 0)
            .map_or(rule.wave_gap_frames, |b| b.wave_gap_frames),
    )
}

/// 英雄复活价形状：`base + step × (level − 1)`，按等级计价而非基地价。
///
/// 复活进行中的队列由调用侧计入 census 以避免重复请求；系数 / 等级 / 封顶
/// 真值 `[待核]` 按 ADR 0004 运行时读本机合法导出表注入，全整数无浮点。
pub fn revive_price_shape(rule: &CaptainRule, hero_level: u8) -> u64 {
    u64::from(rule.revive_base).saturating_add(
        u64::from(rule.revive_level_step).saturating_mul(u64::from(hero_level.saturating_sub(1))),
    )
}

#[cfg(test)]
#[path = "ai_captain_rules_tests.rs"]
mod tests;
