//! 采金持续结算的唯一权威推进点（`sim_match` 子模块）。
//!
//! 与 v32 `advance_lumber_harvest()` 对称：挂在既有 `advance_gameplay_timers`
//! 阶段 8 末尾，复用既有权威字段（`UnitGameplayState.gathered` /
//! `MeleeMechanismsState.gold_mine_workers` / `PlayerEconomy.gold`），**不新增
//! 任何权威状态字段**，故四处同步（状态哈希 / 快照 / `first_difference()` /
//! 恢复）口径与快照布局一字不动。
//! 不新增帧阶段之外的第二结算点、不新增第二个 `apply_gameplay`、不改
//! `step()` 的无参形态与 `ExecuteFrame → PlayerId → Sequence → Arrival`
//! 命令排序键（ADR 0002 §2-8）。
//! `gather()` 是唯一入账路径：先按稳定 `EntityId` 序（`BTreeMap` 迭代）
//! 拷出在采工人快照与 `gathered` 判据，再逐个调用既有入账逻辑；调用后
//! 把 `gathered` 恢复成快照值，使该字段仍只计「显式命令次数」。
//! 不读墙钟 / 渲染帧率、不消费主 LCG、不引入 `f64` / `HashMap` 迭代顺序。

use super::*;

impl RtsMatch {
    /// 每帧对「正在采金的工人」持续结算一次（与 v32 采木往返对称）。
    ///
    /// 判据只取 `unit.alive && unit.gameplay.gathered > 0`：`gathered` 是
    /// 既有权威态，`Gather` 命令执行一次即置位，之后 AI 不再重复下令，
    /// 本推进点因此把「命令一次性入账」补成「逐帧持续入账」。
    /// `mine` 取 `melee_mechanisms.gold_mine_workers` 的既有绑定，缺失时
    /// 用 `EntityId::NONE` 走 `gather()` 既有全局近似分支；绑定态继续按
    /// 单矿名额 / 储量真值结算，MUST NOT 另立第二套入账路径。
    /// `explicit_gatherers` 为阶段 7 已显式下令的瞬时集合，用于避免同帧
    /// 二次入账（与「每帧显式 `Gather` 命令」基准逐字节一致）。
    ///
    /// 启用门与三档 AI 决策编排同源：`defs.ai_difficulty()` 未注入时
    /// 既有中性 `run_ai` 回落仍每决策帧给空闲工人重新下发 `Gather`，
    /// 不存在「已绑定工人不再重复下令」的停摆，故本推进点整体回落、
    /// 合成夹具与既有回放逐字节不变（ADR 0004 默认中性）。注入态
    /// （真机联机 / EI 实跑）才逐帧补结算，不新增权威字段 / 帧阶段。
    pub(super) fn advance_gold_gathering(&mut self, explicit_gatherers: &BTreeSet<EntityId>) {
        if self.defs.ai_difficulty().is_none() {
            return;
        }
        // 先拷出稳定序快照，避免 `gather()` 的可变借用与遍历冲突。
        let workers: Vec<(EntityId, u8, EntityId, i64)> = self
            .units
            .iter()
            .filter(|&(&id, unit)| {
                unit.alive && unit.gameplay.gathered > 0 && !explicit_gatherers.contains(&id)
            })
            .map(|(&id, unit)| {
                let mine = self
                    .melee_mechanisms
                    .gold_mine_workers
                    .get(&id)
                    .copied()
                    .unwrap_or(EntityId::NONE);
                (id, unit.owner, mine, unit.gameplay.gathered)
            })
            .collect();
        for (id, owner, mine, gathered) in workers {
            // 唯一入账路径仍是 `gather()`；其开头 `gathered += 1` 是
            // 「命令执行一次」的计数语义，持续结算不是新命令，故在调用后
            // 把该既有字段恢复成调用前的快照值。判据仍为 `gathered > 0`，
            // 决策 / 观察层用该计数推断下令次数时逐字节中性，且没有新增
            // 第二套入账路径（ADR 0002 §6-8）。
            self.gather(id, owner, mine);
            if let Some(unit) = self.units.get_mut(&id) {
                unit.gameplay.gathered = gathered;
            }
        }
    }
}
