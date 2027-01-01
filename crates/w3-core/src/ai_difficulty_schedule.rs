//! AI 难度的决策日程只读派生（`sim_match` 子模块，外置以守单文件代码预算）。
//!
//! 形态①「冻结定义层只读分派」：只查 `ai_difficulty_rules` 的冻结语义列，
//! 全整数派生既有 `AiState` 的周期形状；不新增权威运行态字段、不写回命令
//! 队列、不注入重放、不新增第二套随机流（ADR 0002 / ADR 0004 / R12.7）。

use crate::ai_difficulty_rules::{AiDifficulty, MELEE_NORMAL, difficulty_code, difficulty_rule};

/// 既有 `SetAi` 的中性决策周期（整数帧）；`None` 态逐字节沿用此值。
const NEUTRAL_PERIOD: u32 = 10;

/// 按难度规则行派生决策周期（R12.7 / ADR 0002）。
///
/// 全整数、无墙钟、无第二套随机流：以 `SetAi` 既有的 10 帧为中性基准，
/// 难度码相对 `MELEE_NORMAL` 的整数偏移乘该档 `max_upgrade_rank` 的两倍
/// 作步长，得到 Newbie=12 / Normal=10 / Insane=4 的严格递减稳定序。
/// 只查 `difficulty_rule` 的冻结语义列，不写散落 if 链；未登记档返回
/// `None`，调用点保持既有日程、不静默回落默认档。
pub(crate) fn injected_decision_period(difficulty: AiDifficulty) -> Option<u32> {
    let rule = difficulty_rule(difficulty_code(difficulty))?;
    let base = i64::from(NEUTRAL_PERIOD);
    let offset = i64::from(MELEE_NORMAL) - i64::from(rule.code);
    let step = i64::from(rule.max_upgrade_rank) * 2;
    Some((base + offset * step).max(1) as u32)
}

/// `SetAi` 首帧日程周期：注入态按规则行派生，未注入 / 未登记档保持中性 10 帧。
pub(crate) fn period_for(difficulty: Option<AiDifficulty>) -> u32 {
    difficulty
        .and_then(injected_decision_period)
        .unwrap_or(NEUTRAL_PERIOD)
}
