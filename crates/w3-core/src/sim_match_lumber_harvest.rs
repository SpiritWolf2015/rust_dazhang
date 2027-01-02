//! v32 采木往返的唯一权威结算点（`sim_match` 子模块）。
//!
//! 外置以守 `sim_match_world.rs` 单文件代码预算；方法都在 `impl RtsMatch`
//! 上，字段私有性不变。作业推进挂在既有 `advance_gameplay_timers`
//! 阶段 8 末尾，与 `advance_building_placements()` 相邻，**不新增帧阶段、
//! 不新增随机流、不改命令排序键**（ADR 0002 §2-4）。
//! 资源点类别只查冻结定义层 `lumber_resources` 表（按 `DefId`），
//! MUST NOT 用名字 / rawcode 白名单（R1.2 / R1.5）。
//! 每趟携木量优先取冻结真值 `CombatConstants.gather_lumber_base`；
//! 未注入时由 `lumber_trip_frames()` 的权威距离派生合成中性形状（与
//! `gather_gold_base = 1` 每帧基准对称，见 `lumber_per_trip`），往返
//! 整数帧由工人与资源点的权威 Q47.16 坐标纯整数派生，MUST NOT 冻结成
//! 编译期常量或硬编码经典数值冒充真值（ADR 0004）。

use super::*;
use crate::lumber_harvest::{LumberPhase, LumberWorker};

/// 单次往返整数帧的下限（30 Hz 语义，非采集效率真值）。
const MIN_TRIP_FRAMES: u64 = 1;
/// 往返整数帧的绝对上限，防止超大坐标派生出不可复现的长时间作业。
const MAX_TRIP_FRAMES: u64 = 600;

impl RtsMatch {
    /// 登记一次采木拒单计数（按资源点 `DefId` 稳定键序，已进四处同步）。
    fn reject_lumber_harvest(&mut self, def_id: DefId) {
        let entry = self
            .gameplay
            .lumber_harvest
            .rejections
            .entry(def_id)
            .or_insert(0);
        *entry = entry.saturating_add(1);
    }

    /// 纯整数往返帧：由工人与资源点的权威 Q47.16 坐标按曼哈顿距离派生。
    /// 不读墙钟 / 不消费 RNG / 不引入 `f64`，坐标已进哈希与快照。
    fn lumber_trip_frames(&self, worker: EntityId, tree: EntityId) -> u64 {
        let (wx, wy) = self
            .units
            .get(&worker)
            .map(|unit| (unit.x.raw(), unit.y.raw()))
            .unwrap_or((0, 0));
        let (tx, ty) = self
            .units
            .get(&tree)
            .map(|unit| (unit.x.raw(), unit.y.raw()))
            .unwrap_or((0, 0));
        let distance = wx
            .saturating_sub(tx)
            .abs()
            .saturating_add(wy.saturating_sub(ty).abs());
        u64::try_from(distance / SCALE)
            .unwrap_or(0)
            .clamp(MIN_TRIP_FRAMES, MAX_TRIP_FRAMES)
    }

    /// 每趟携木量：注入真值 > 0 时严格取 `gather_lumber_base`、既有行为
    /// 不变；未注入时返回 `lumber_trip_frames(worker, tree).max(1)`。
    ///
    /// ① 未注入值是**合成中性形状、非经典真值**：本机合法导出表无
    /// 「每趟采木量」列，MUST NOT 硬编码 10 木/趟一类经典数值冒充真值
    /// （ADR 0004 `[待核]`）。
    /// ② 形状由权威距离派生且与采金对称：采金侧
    /// `CombatConstants::default().gather_gold_base = 1` 的中性形状是
    /// 「每工人每帧 1 金」；采木整趟约 `2 × trip_frames` 帧（`ToTree`
    /// 与 `Returning` 各一段），故每趟取 `trip_frames` 即「每工人每帧
    /// 平均 0.5 木」，与采金同量级。`trip_frames` 来自工人↔树木
    /// Q47.16 距离 / `SCALE` 并 clamp 到 `[MIN_TRIP_FRAMES,
    /// MAX_TRIP_FRAMES]`，全整数、无浮点、不读墙钟；只解决「往返
    /// 权威态产出恒 0 / 与采金差两个数量级」的自洽性。
    /// ③ `[待核]` 真值按 ADR 0004 由本机合法导出表运行时注入覆盖，
    /// `gather_lumber_base > 0` 时注入优先、直接返回真值。
    ///
    /// 不改 `CombatConstants::default()`、不改相位与权威态写入、
    /// 不新增权威字段，故状态哈希 / 快照四处同步、三版本号与
    /// golden hash 口径均不变。
    fn lumber_per_trip(&self, worker: EntityId, tree: EntityId) -> i64 {
        let truth = self.defs.melee_mechanisms().combat.gather_lumber_base;
        if truth > 0 {
            return truth;
        }
        i64::try_from(self.lumber_trip_frames(worker, tree))
            .unwrap_or(i64::MAX)
            .max(1)
    }

    /// `HarvestLumber` 命令的唯一事务入口：冻结定义层判据 → 存活 / 归属 /
    /// 资源点校验 → 登记往返权威态。任一门不通过显式拒单并计数，
    /// **不产生部分写入**（R1.4 / R1.5 / ADR 0002 §3）。
    pub(super) fn start_lumber_harvest(&mut self, worker: EntityId, tree: EntityId, player: u8) {
        // R1：可行动性（存活 / 归属）沿用既有 `is_actionable` 中性放行。
        if !self.is_actionable(worker, player) {
            self.reject_lumber_harvest(0);
            return;
        }
        let Some(tree_unit) = self.units.get(&tree) else {
            self.reject_lumber_harvest(0);
            return;
        };
        if !tree_unit.alive {
            self.reject_lumber_harvest(tree_unit.def_id);
            return;
        }
        // 定义层类别判据：只查冻结登记，不用名字 / rawcode / 数值白名单。
        if !self.defs.is_lumber_resource(tree_unit.def_id) {
            self.reject_lumber_harvest(tree_unit.def_id);
            return;
        }
        let frames = self.lumber_trip_frames(worker, tree);
        self.gameplay.lumber_harvest.workers.insert(
            worker,
            LumberWorker {
                tree,
                carried_lumber: 0,
                remaining_frames: frames,
                phase: LumberPhase::ToTree,
            },
        );
    }

    /// 每帧递减往返剩余整数帧；到 0 时按稳定 `EntityId` 键序切换相位，
    /// 携木返回完成才按冻结真值饱和入账 `PlayerEconomy.lumber`。
    pub(super) fn advance_lumber_harvest(&mut self) {
        let ids: Vec<EntityId> = self
            .gameplay
            .lumber_harvest
            .workers
            .keys()
            .copied()
            .collect();
        let mut delivered: Vec<(u8, i64)> = Vec::new();
        for id in ids {
            let owner = self.units.get(&id).map(|unit| unit.owner).unwrap_or(0);
            let alive = self.units.get(&id).is_some_and(|unit| unit.alive);
            if !alive {
                // 工人阵亡：清除作业，不产生不存在的实体收益。
                self.gameplay.lumber_harvest.workers.remove(&id);
                continue;
            }
            let Some(worker) = self.gameplay.lumber_harvest.workers.get(&id).copied() else {
                continue;
            };
            let frames = self.lumber_trip_frames(id, worker.tree);
            let per_trip = self.lumber_per_trip(id, worker.tree);
            let mut next = worker;
            next.remaining_frames = worker.remaining_frames.saturating_sub(1);
            if next.remaining_frames > 0 {
                self.gameplay.lumber_harvest.workers.insert(id, next);
                continue;
            }
            match worker.phase {
                LumberPhase::ToTree => {
                    next.carried_lumber = per_trip;
                    next.phase = LumberPhase::Returning;
                    next.remaining_frames = frames;
                }
                LumberPhase::Returning => {
                    delivered.push((owner, worker.carried_lumber));
                    next.carried_lumber = 0;
                    next.phase = LumberPhase::ToTree;
                    next.remaining_frames = frames;
                }
            }
            self.gameplay.lumber_harvest.workers.insert(id, next);
        }
        for (owner, amount) in delivered {
            if amount <= 0 {
                continue;
            }
            let economy = self.gameplay.players.entry(owner).or_default();
            economy.lumber = economy.lumber.saturating_add(amount);
        }
    }
}
