//! M2 订单 / 行为逐帧状态机与碰撞 / 寻路玩家分槽（ADR 0002 权威状态）。
//!
//! 本模块承接 `CPlayerUnitOrderExecutor → COrder → CBehavior` 的分层语义：
//! 相位按 [`ORDER_SKELETON_PHASES`] 固定顺序逐帧迁移，每帧每个实体只前进
//! 一个相位；当前行为与订单队列长度是状态机的权威字段，行为切换只由
//! `RtsMatch` 唯一状态所有者写入，表现层 MUST NOT 反写。
//!
//! 碰撞 / 寻路按 `PlayerId` 分槽：槽位落 `BTreeMap<u8, _>` 稳定顺序，
//! 每槽每帧按固定工作量推进，记录规划工作量 / 提交作业数 / 动态占地
//! 增删次数。槽位字段是权威状态，MUST 与 `compute_state_hash()` /
//! `capture_snapshot()` / `restore_snapshot()` / `first_difference()`
//! 四处同步（ADR 0002 §6-8）。
//!
//! 全部字段为整数与稳定有序容器；无 `f32` / `f64` / 墙钟 / 渲染帧率 /
//! 独立随机源。每槽工作量上限属编译期合成中性结构参数，MUST NOT 冒充
//! 原版数值、不冻结进权威定义（ADR 0001 / ADR 0004）。

use std::collections::BTreeMap;

use crate::entity::EntityId;
use crate::gameplay_architecture::{
    ORDER_SKELETON_PHASES, OrderExecutorCheck, OrderPhase, order_phase_advance,
};
use crate::snapshot::OrderRecord;
use crate::state_hash::StateHasher;

/// 每槽每帧固定工作量上限（合成中性结构参数，非原版真值）。
pub const SLOT_PLAN_BUDGET: u32 = 64;

/// 本模块新增权威字段的独立诊断名清单（供四处同步元断言核对）。
pub const ORDER_BEHAVIOR_HASHED_FIELDS: &[&str] = &[
    "order_behavior_units",
    "order_behavior_slots",
    "order_behavior_submission_checks",
];

/// 提交时第一次归属校验结论码（`Accepted`）。
pub const SUBMISSION_ACCEPTED: u8 = 1;
/// 提交时第一次归属校验结论码（`Rejected`）。
pub const SUBMISSION_REJECTED: u8 = 0;

/// 单个实体的逐帧行为状态机记录（权威状态）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UnitBehaviorRecord {
    /// 当前相位，逐帧按固定序列前进一位。
    pub phase: OrderPhase,
    /// 当前行为（`BehaviorBegin` 相位由唯一状态所有者同步）。
    pub behavior: OrderRecord,
    /// 订单队列长度（队列本体是 `UnitState.pending`，已进四处同步）。
    pub queue_len: u32,
    /// 最近一次相位推进的逻辑帧。
    pub last_frame: u64,
}

impl UnitBehaviorRecord {
    /// 初始记录：相位从归属校验开始、行为为 Idle、队列为空。
    pub fn idle() -> Self {
        Self {
            phase: OrderPhase::OwnershipCheck,
            behavior: OrderRecord::Idle,
            queue_len: 0,
            last_frame: 0,
        }
    }
}

/// 单个玩家的碰撞 / 寻路分槽状态（权威状态）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PathfindingSlotState {
    pub player: u8,
    /// 本帧已使用的规划工作量（每帧开头归零）。
    pub plan_work: u32,
    /// 累计提交的群体规划作业数。
    pub plans_committed: u32,
    /// 累计动态占地增删次数。
    pub obstacle_edits: u32,
}

impl PathfindingSlotState {
    /// 新建空槽（稳定 `PlayerId` 顺序由外层 `BTreeMap` 保证）。
    pub fn new(player: u8) -> Self {
        Self {
            player,
            plan_work: 0,
            plans_committed: 0,
            obstacle_edits: 0,
        }
    }
}

/// 订单 / 行为状态机与玩家分槽的顶层权威运行态。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct OrderBehaviorRuntimeState {
    /// 逐实体行为状态机记录（稳定 `EntityId` 顺序）。
    pub units: BTreeMap<EntityId, UnitBehaviorRecord>,
    /// 玩家分槽（稳定 `PlayerId` 顺序）。
    pub slots: BTreeMap<u8, PathfindingSlotState>,
    /// 提交时第一次订单执行器归属校验的结论登记（稳定 `EntityId` 顺序）。
    /// 只看定义层资格与运行时权威判据，不看目标帧状态；结论进四处同步，
    /// 去掉该登记 MUST 在反向验证中验红（R1.3 / R13.6 / ADR 0002 §6）。
    pub submission_checks: BTreeMap<EntityId, u8>,
}

impl OrderBehaviorRuntimeState {
    /// 返回固定相位序列中当前相位的下一位（转调骨架纯函数）。
    pub fn next_phase(phase: OrderPhase) -> OrderPhase {
        order_phase_advance(phase)
    }

    /// 相位推进一格并记录逻辑帧（每帧每实体恰好一次）。
    pub fn advance(&mut self, entity: EntityId, frame: u64) {
        let record = self
            .units
            .entry(entity)
            .or_insert_with(UnitBehaviorRecord::idle);
        record.phase = Self::next_phase(record.phase);
        record.last_frame = frame;
    }

    /// `BehaviorBegin` 相位由唯一状态所有者同步当前行为与队列长度，
    /// 并前进到 `BehaviorUpdate`、记录本帧（与固定相位序列一致）。
    pub fn begin_behavior(
        &mut self,
        entity: EntityId,
        behavior: OrderRecord,
        queue_len: u32,
        frame: u64,
    ) {
        let record = self
            .units
            .entry(entity)
            .or_insert_with(UnitBehaviorRecord::idle);
        record.behavior = behavior;
        record.queue_len = queue_len;
        record.phase = OrderPhase::BehaviorUpdate;
        record.last_frame = frame;
    }

    /// 每帧开头清空各槽的当帧工作量，槽位集合本身保持稳定。
    pub fn reset_frame_work(&mut self) {
        for slot in self.slots.values_mut() {
            slot.plan_work = 0;
        }
    }

    /// 登记提交时第一次归属校验的只读结论（唯一状态所有者调用）。
    ///
    /// 覆盖式写入，最终值取决于提交顺序；联机两端由
    /// `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序键保证提交
    /// 顺序一致，且本字段进哈希 / 快照 / `first_difference()`，分歧可检出
    /// （ADR 0002 §3 / R13）。
    pub fn record_submission_check(&mut self, entity: EntityId, check: OrderExecutorCheck) {
        let code = match check {
            OrderExecutorCheck::Accepted(_) => SUBMISSION_ACCEPTED,
            OrderExecutorCheck::Rejected => SUBMISSION_REJECTED,
        };
        self.submission_checks.insert(entity, code);
    }

    /// 取（或稳定插入）指定玩家的分槽。
    pub fn slot_mut(&mut self, player: u8) -> &mut PathfindingSlotState {
        self.slots
            .entry(player)
            .or_insert_with(|| PathfindingSlotState::new(player))
    }

    /// 显式 FNV-1a 编码，字段顺序与 `first_difference()` 一致。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.units.len() as u64);
        for (&id, record) in &self.units {
            hasher.write_u64(id.value());
            hasher.write_u8(phase_code(record.phase));
            hash_order_record(hasher, record.behavior);
            hasher.write_u32(record.queue_len);
            hasher.write_u64(record.last_frame);
        }
        hasher.write_u64(self.slots.len() as u64);
        for (&player, slot) in &self.slots {
            hasher.write_u8(player);
            hasher.write_u32(slot.plan_work);
            hasher.write_u32(slot.plans_committed);
            hasher.write_u32(slot.obstacle_edits);
        }
        hasher.write_u64(self.submission_checks.len() as u64);
        for (&id, &code) in &self.submission_checks {
            hasher.write_u64(id.value());
            hasher.write_u8(code);
        }
    }

    /// 按稳定顺序返回首个差异的独立诊断名。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.units != other.units {
            return Some("order_behavior_units");
        }
        if self.slots != other.slots {
            return Some("order_behavior_slots");
        }
        if self.submission_checks != other.submission_checks {
            return Some("order_behavior_submission_checks");
        }
        None
    }
}

/// 相位的稳定字节码（与 `ORDER_SKELETON_PHASES` 顺序一致）。
pub fn phase_code(phase: OrderPhase) -> u8 {
    ORDER_SKELETON_PHASES
        .iter()
        .position(|candidate| *candidate == phase)
        .unwrap_or(0) as u8
}

/// 订单记录的显式小端编码（与 `hash_order` 同精神、不复用私有类型）。
fn hash_order_record(hasher: &mut StateHasher, order: OrderRecord) {
    match order {
        OrderRecord::Idle => hasher.write_u8(0),
        OrderRecord::Stop => hasher.write_u8(1),
        OrderRecord::HoldPosition => hasher.write_u8(2),
        OrderRecord::Move { x, y, group } => {
            hasher.write_u8(3);
            hasher.write_i64(x);
            hasher.write_i64(y);
            hasher.write_u32(group);
        }
        OrderRecord::AttackMove { x, y, group } => {
            hasher.write_u8(4);
            hasher.write_i64(x);
            hasher.write_i64(y);
            hasher.write_u32(group);
        }
        OrderRecord::AttackMoveEngaged {
            x,
            y,
            group,
            target,
        } => {
            hasher.write_u8(5);
            hasher.write_i64(x);
            hasher.write_i64(y);
            hasher.write_u32(group);
            hasher.write_u64(target);
        }
        OrderRecord::Patrol {
            x,
            y,
            anchor_x,
            anchor_y,
            group,
            leg,
        } => {
            hasher.write_u8(6);
            hasher.write_i64(x);
            hasher.write_i64(y);
            hasher.write_i64(anchor_x);
            hasher.write_i64(anchor_y);
            hasher.write_u32(group);
            hasher.write_u8(u8::from(leg));
        }
        OrderRecord::Attack { target } => {
            hasher.write_u8(7);
            hasher.write_u64(target);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_cycle_matches_skeleton_order() {
        let mut phase = OrderPhase::OwnershipCheck;
        for expected in ORDER_SKELETON_PHASES {
            assert_eq!(phase, expected);
            phase = OrderBehaviorRuntimeState::next_phase(phase);
        }
        assert_eq!(phase, OrderPhase::OwnershipCheck);
    }

    #[test]
    fn hash_is_sensitive_to_every_authoritative_field() {
        let id = EntityId::new(7).unwrap();
        let mut base = OrderBehaviorRuntimeState::default();
        base.units.insert(id, UnitBehaviorRecord::idle());
        base.slots.insert(1, PathfindingSlotState::new(1));
        let mut hasher = StateHasher::new();
        base.hash(&mut hasher);
        let baseline = hasher.finish();

        let mut phase_changed = base.clone();
        phase_changed.units.get_mut(&id).unwrap().phase = OrderPhase::Target;
        let mut hasher = StateHasher::new();
        phase_changed.hash(&mut hasher);
        assert_ne!(hasher.finish(), baseline, "reason=phase_not_hashed");

        let mut behavior_changed = base.clone();
        behavior_changed.units.get_mut(&id).unwrap().behavior = OrderRecord::Stop;
        let mut hasher = StateHasher::new();
        behavior_changed.hash(&mut hasher);
        assert_ne!(hasher.finish(), baseline, "reason=behavior_not_hashed");

        let mut slot_changed = base.clone();
        slot_changed.slots.get_mut(&1).unwrap().plans_committed = 1;
        let mut hasher = StateHasher::new();
        slot_changed.hash(&mut hasher);
        assert_ne!(hasher.finish(), baseline, "reason=slot_not_hashed");
        assert_eq!(
            base.first_difference(&slot_changed),
            Some("order_behavior_slots")
        );
    }
}
