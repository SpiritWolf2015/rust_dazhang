//! v30 多 AI 目标的确定性编排（`sim_match` 子模块，外置以守单文件代码预算）。
//!
//! `AiState.targets` 是 `BTreeSet<PlayerId>` 稳定席位序的零 / 一 / 两个权威
//! 目标；本模块是 `run_ai` 的**唯一编排点**：先按席位序重新校验存活与
//! 归属，再按既有共享日程成熟判定推进一次日程，最后让每个目标各自走
//! `run_ai_decision_chain` 的 JASS / 决策编排 / 中性 `Gather` / 施法接缝。
//!
//! 日程（决策帧 / 周期）与待处理状态仍复用既有四字段语义、由全部目标
//! 共享一份，MUST NOT 新增第二套日程 / 启用真值 / 随机流；命令仍经
//! `validate_gameplay_command` + `apply_gameplay` 同一门、不写回队列、
//! 不注入重放、不改 `step()` 帧阶段（ADR 0002 §2-3 / §6-8 / R12.7）。
//! 单目标时空集 / 校验 / 日程 / 决策链顺序与 v29 逐字节一致。

use super::*;

/// `run_ai` 编排：稳定席位序逐目标执行既有决策链。
///
/// 先取 owned 目标快照并过滤失效席（执行时重新校验存活与归属），再判定
/// 共享日程；日程推进只做一次，避免第二个目标被首个目标推进的日程挡住。
/// 定义层只读分派沿用 `difficulty_schedule` 的既有形状表，注入态与
/// `None` 态两分支逐字节不变（形态① / R12.7 / ADR 0002 §4）。
pub(super) fn run_ai_targets(sim: &mut RtsMatch, frame: Frame) {
    let targets: Vec<u8> = sim.gameplay.ai.targets.iter().copied().collect();
    // 与 v29 一致：目标全不合法时不推进共享日程，也不做全局实体扫描。
    let active: Vec<u8> = targets
        .into_iter()
        .filter(|&player| sim.is_playable_ai_target(player))
        .collect();
    if active.is_empty() || frame.value() < sim.gameplay.ai.next_decision_frame {
        return;
    }
    if let Some(period) = sim
        .defs
        .ai_difficulty()
        .and_then(super::difficulty_schedule::injected_decision_period)
    {
        sim.gameplay.ai.decision_period = period;
        sim.gameplay.ai.next_decision_frame = frame.value().saturating_add(u64::from(period));
    } else {
        let period = sim.gameplay.ai.decision_period.max(1) as u64;
        sim.gameplay.ai.next_decision_frame = frame.value().saturating_add(period);
    }
    for target in active {
        sim.run_ai_decision_chain(frame, target);
    }
}

#[cfg(test)]
#[path = "ai_multi_target_pass_tests.rs"]
mod tests;
