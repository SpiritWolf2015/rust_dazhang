//! 工人采集往返（金 / 木）的唯一权威结算点（`sim_match` 子模块）。
//!
//! 外置以守 `sim_match_world.rs` 单文件代码预算；方法都在 `impl RtsMatch`
//! 上，字段私有性不变。作业推进挂在既有 `advance_gameplay_timers`
//! 阶段 8 末尾，与 `advance_building_placements()` 相邻，**不新增帧阶段、
//! 不新增随机流、不改命令排序键**（ADR 0002 §2-4）。
//! 资源点类别只查冻结定义层 `lumber_resources` 表（按 `DefId`），
//! MUST NOT 用名字 / rawcode 白名单（R1.2 / R1.5）。
//! `dropoff == EntityId::NONE` 逐字节保留 v32 中性两相位兼容路径；
//! 注入开局经济真值且存在完工主城时，金 / 木共用本文件的四相位闭环
//! （趋近 → 采集 → 携载送回 → 入账），金矿扣减与维护费税率复用
//! `sim_match_gold_gathering.rs` 的既有入账口径，不另起并行状态机。

use super::*;
use crate::lumber_harvest::{LumberPhase, LumberWorker};

/// 单次往返整数帧的下限（30 Hz 语义，非采集效率真值）。
const MIN_TRIP_FRAMES: u64 = 1;
/// 往返整数帧的绝对上限，防止超大坐标派生出不可复现的长时间作业。
const MAX_TRIP_FRAMES: u64 = 600;

impl RtsMatch {
    /// 登记一次采木 / 采金拒单计数（按资源点 `DefId` 稳定键序，已进四处同步）。
    fn reject_lumber_harvest(&mut self, def_id: DefId) {
        let entry = self
            .gameplay
            .lumber_harvest
            .rejections
            .entry(def_id)
            .or_insert(0);
        *entry = entry.saturating_add(1);
    }

    /// 完整采集往返闭环的启用门：开局经济真值注入即启用（数据驱动，
    /// 未注入的合成夹具逐字节回落 v32 / 既有中性路径，ADR 0004）。
    pub(super) fn roundtrip_enabled(&self) -> bool {
        self.defs.opening_economy().is_some()
    }

    /// 实体是否为该玩家已完工的主城 / 送回点：存活、归属匹配、定义层
    /// `town_hall_defs` 命中，且不在进行中的施工占位表中。
    pub(super) fn is_completed_town_hall(&self, entity: EntityId, player: u8) -> bool {
        if entity == EntityId::NONE {
            return false;
        }
        let Some(unit) = self.units.get(&entity) else {
            return false;
        };
        if !unit.alive || unit.owner != player || !self.defs.is_town_hall(unit.def_id) {
            return false;
        }
        let cell = (unit.x.floor_to_i64() as i32, unit.y.floor_to_i64() as i32);
        !self.gameplay.building_placements.active.contains_key(&cell)
    }

    /// 按稳定 `EntityId` 序取玩家首个完工主城作为送回点；无主城时
    /// 显式 `None`，不伪造送回点、不静默入账（R3.1 / R3.3）。
    pub(super) fn resolve_dropoff(&self, player: u8) -> Option<EntityId> {
        self.units
            .keys()
            .copied()
            .filter(|&id| self.is_completed_town_hall(id, player))
            .min()
    }

    /// 实体是否为冻结定义层登记且存活的树木 / 木材资源点（R1.5）。
    fn is_lumber_tree(&self, entity: EntityId) -> bool {
        self.units
            .get(&entity)
            .is_some_and(|unit| unit.alive && self.defs.is_lumber_resource(unit.def_id))
    }

    /// 树木耗尽或消失时按稳定 `EntityId` 序轮转到下一棵存活资源点；
    /// 无可用树木时显式 `None`（「树木可耗尽或稳定轮转」）。
    fn rotate_lumber_tree(&self, current: EntityId) -> Option<EntityId> {
        let trees: Vec<EntityId> = self
            .units
            .iter()
            .filter(|entry| {
                let (&id, unit) = *entry;
                id != current && unit.alive && self.defs.is_lumber_resource(unit.def_id)
            })
            .map(|(&id, _)| id)
            .collect();
        trees
            .iter()
            .copied()
            .find(|&id| id > current)
            .or_else(|| trees.first().copied())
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

    /// 闭环相位的趋近 / 送回整数帧：由权威 Q47.16 曼哈顿距离按工人移速
    /// 向上取整派生（分母至少 `SCALE` 避免除零），保证 `remaining_frames`
    /// 走完时工人已按 `step_toward` 抵达目标；无浮点、不读墙钟。
    pub(super) fn roundtrip_trip_frames(&self, worker: EntityId, target: EntityId) -> u64 {
        let (wx, wy, speed) = self
            .units
            .get(&worker)
            .map(|unit| (unit.x.raw(), unit.y.raw(), unit.speed.raw()))
            .unwrap_or((0, 0, 0));
        let (tx, ty) = self
            .units
            .get(&target)
            .map(|unit| (unit.x.raw(), unit.y.raw()))
            .unwrap_or((wx, wy));
        let distance = wx
            .saturating_sub(tx)
            .abs()
            .saturating_add(wy.saturating_sub(ty).abs());
        let step = speed.max(SCALE);
        let frames = distance.saturating_add(step - 1) / step;
        u64::try_from(frames)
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

    /// 工人沿 Q47.16 坐标纯整数向目标前进一步（先 X 后 Y，每帧最多
    /// `speed.raw()`，饱和钳制不越界）；仅移动可行动工人实体，资源点 /
    /// 建筑坐标永不变（R1.4）。无移速时视为已就位，不抖动。
    fn step_toward(&mut self, worker: EntityId, target: EntityId) {
        let (wx, wy, speed) = self
            .units
            .get(&worker)
            .map(|u| (u.x.raw(), u.y.raw(), u.speed.raw()))
            .unwrap_or((0, 0, 0));
        let (tx, ty) = self
            .units
            .get(&target)
            .map(|u| (u.x.raw(), u.y.raw()))
            .unwrap_or((wx, wy));
        if speed <= 0 {
            return;
        }
        let dx = tx.saturating_sub(wx);
        let dy = ty.saturating_sub(wy);
        if dx == 0 && dy == 0 {
            return;
        }
        let step_x = dx.clamp(-speed, speed);
        let rest = speed.saturating_sub(step_x.abs());
        let step_y = dy.clamp(-rest, rest);
        if let Some(unit) = self.units.get_mut(&worker) {
            unit.x = SimFixed::from_raw(wx.saturating_add(step_x));
            unit.y = SimFixed::from_raw(wy.saturating_add(step_y));
        }
    }

    /// `HarvestLumber` 命令的唯一事务入口：冻结定义层判据 → 存活 / 归属 /
    /// 可移动性 / 资源点校验 → 登记往返权威态。任一门不通过显式拒单并计数，
    /// **不产生部分写入**（R1.4 / R1.5 / ADR 0002 §3）。
    pub(super) fn start_lumber_harvest(&mut self, worker: EntityId, tree: EntityId, player: u8) {
        // R1：可行动性（存活 / 归属）沿用既有 `is_actionable` 中性放行。
        if !self.is_actionable(worker, player) {
            self.reject_lumber_harvest(0);
            return;
        }
        // R1.4：金矿 / 树木 / 建筑等非可移动实体 MUST NOT 成为采集执行者。
        if !self.is_movable_entity(worker) {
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
        let (dropoff, frames) = if self.roundtrip_enabled() {
            match self.resolve_dropoff(player) {
                Some(hall) => (hall, self.roundtrip_trip_frames(worker, tree)),
                None => {
                    self.reject_lumber_harvest(tree_unit.def_id);
                    return;
                }
            }
        } else {
            (EntityId::NONE, self.lumber_trip_frames(worker, tree))
        };
        self.gameplay.lumber_harvest.workers.insert(
            worker,
            LumberWorker {
                tree,
                carried_lumber: 0,
                remaining_frames: frames,
                phase: LumberPhase::ToTree,
                dropoff,
                carried_gold: 0,
                is_gold: false,
            },
        );
    }

    /// 每帧按稳定 `EntityId` 键序推进往返相位；`dropoff == NONE` 走
    /// v32 兼容路径，绑定完工主城则走四相位闭环，入账只发生在送回到达帧。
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
            if worker.dropoff != EntityId::NONE {
                if let Some(next) = self.advance_roundtrip_worker(id, owner, worker) {
                    self.gameplay.lumber_harvest.workers.insert(id, next);
                } else {
                    self.gameplay.lumber_harvest.workers.remove(&id);
                }
                continue;
            }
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
                // 兼容路径只产生 ToTree / Returning 两相位，绝不出现闭环相位。
                LumberPhase::AtResource | LumberPhase::ToDropoff => {}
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

    /// 四相位闭环单帧推进：趋近 → 采集 → 携载送回 → 入账并重启；
    /// 返回 `None` 表示资源点 / 送回点失效，显式移除作业并登记拒单。
    fn advance_roundtrip_worker(
        &mut self,
        id: EntityId,
        owner: u8,
        worker: LumberWorker,
    ) -> Option<LumberWorker> {
        if !self.is_movable_entity(id) || !self.is_completed_town_hall(worker.dropoff, owner) {
            self.reject_lumber_harvest(0);
            return None;
        }
        // 目标有效性只在趋近 / 采集相位复核：携载送回途中即使金矿刚好耗尽
        // 也必须把已装填的携金送达主城入账，不得丢失在途收益（R3.1 / R3.3）。
        // 木材目标失效时按稳定 `EntityId` 序轮转到下一棵树；金矿耗尽则停作业，
        // 不凭空生成储量 / 携载量（R1.5）。
        let mut target = worker.tree;
        let approaching_resource =
            matches!(worker.phase, LumberPhase::ToTree | LumberPhase::AtResource);
        if approaching_resource {
            if worker.is_gold {
                let remaining = self
                    .melee_mechanisms
                    .gold_mine_remaining
                    .get(&target)
                    .copied()
                    .unwrap_or(0);
                if !self.is_gold_mine_entity(target) || remaining <= 0 {
                    self.reject_lumber_harvest(0);
                    return None;
                }
            } else if !self.is_lumber_tree(target) {
                let Some(next_tree) = self.rotate_lumber_tree(target) else {
                    self.reject_lumber_harvest(0);
                    return None;
                };
                target = next_tree;
            }
        }
        let mut next = worker;
        next.tree = target;
        match worker.phase {
            LumberPhase::ToTree | LumberPhase::AtResource => self.step_toward(id, target),
            LumberPhase::ToDropoff | LumberPhase::Returning => self.step_toward(id, worker.dropoff),
        }
        let remaining = worker.remaining_frames.saturating_sub(1);
        if remaining > 0 {
            next.remaining_frames = remaining;
            return Some(next);
        }
        self.finish_roundtrip_phase(id, owner, next)
    }

    /// 相位到点结算：采集帧装填携载量并扣减金矿储量；送回到达帧按
    /// 维护费税率入账、携载量清零并按权威距离重启下一趟。
    fn finish_roundtrip_phase(
        &mut self,
        id: EntityId,
        owner: u8,
        mut next: LumberWorker,
    ) -> Option<LumberWorker> {
        match next.phase {
            LumberPhase::ToTree => {
                next.phase = LumberPhase::AtResource;
                // 离散采集帧为 1 个 30 Hz 整数帧，非数值真值。
                next.remaining_frames = MIN_TRIP_FRAMES;
            }
            LumberPhase::AtResource => {
                if next.is_gold {
                    next.carried_gold = self.gold_trip_gain(id, next.tree, owner);
                    next.carried_lumber = 0;
                } else {
                    next.carried_lumber = self.lumber_per_trip(id, next.tree);
                    next.carried_gold = 0;
                }
                next.phase = LumberPhase::ToDropoff;
                next.remaining_frames = self.roundtrip_trip_frames(id, next.dropoff);
            }
            LumberPhase::ToDropoff | LumberPhase::Returning => {
                if next.is_gold && next.carried_gold > 0 {
                    self.gold_deposit(owner, next.carried_gold);
                } else if !next.is_gold && next.carried_lumber > 0 {
                    let amount = next.carried_lumber;
                    let economy = self.gameplay.players.entry(owner).or_default();
                    economy.lumber = economy.lumber.saturating_add(amount);
                }
                next.carried_gold = 0;
                next.carried_lumber = 0;
                next.phase = LumberPhase::ToTree;
                next.remaining_frames = self.roundtrip_trip_frames(id, next.tree);
            }
        }
        Some(next)
    }
}
