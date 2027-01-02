//! 工人采集往返（金 / 木）的唯一权威运行态（v32 采木往返 → v35 统一采集闭环）。
//!
//! 本模块只承载**每帧权威运行态**，全整数、稳定 `EntityId` 键序；采集命令
//! 只带工人与资源点意图，携载量 / 往返整数帧由权威侧按冻结真值
//! （`CombatConstants.gather_lumber_base` / 金矿储量与维护费税率）与权威
//! Q47.16 坐标推导，MUST NOT 冻结成编译期常量（ADR 0004）。
//! `Gather` 与 `HarvestLumber` 共用本容器这一套往返状态机：
//! `dropoff == EntityId::NONE` 保留 v32 中性两相位兼容路径，注入开局经济
//! 真值且存在完工主城时启用「趋近 → 采集 → 携载送回 → 入账」完整闭环，
//! 金矿经 `MeleeMechanismsState.gold_mine_remaining` 扣减、树木按稳定
//! `EntityId` 序轮转。作业推进挂在既有 `advance_gameplay_timers` 阶段 8
//! 末尾，不新增帧阶段 / 独立随机流 / 排序键；显式小端编码进 FNV-1a 状态
//! 哈希、由 `SNAPSHOT_VERSION` 定义的 `Snapshot.gameplay` 整体克隆与恢复、
//! 以及 `first_difference()` 的独立诊断名四处同步
//! （ADR 0002 §6-8 / `CODEBUDDY.md §5`）。

use std::collections::BTreeMap;

use crate::entity::EntityId;
use crate::gameplay::DefId;
use crate::state_hash::StateHasher;

/// 本容器权威字段的稳定诊断名清单（反向验证按此清单逐一注入差异）。
pub const LUMBER_HARVEST_HASHED_FIELDS: [&str; 9] = [
    "lumber_harvest_workers",
    "lumber_harvest_targets",
    "lumber_carried",
    "lumber_harvest_frames",
    "lumber_harvest_phase",
    "lumber_harvest_rejections",
    "lumber_harvest_dropoffs",
    "lumber_carried_gold",
    "lumber_harvest_resource_kind",
];

/// 工人采集往返相位（离散值，显式 `code()` 编码、不依赖枚举内存布局）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LumberPhase {
    /// 趋近资源点（去矿 / 去树，携载量为 0）。
    #[default]
    ToTree,
    /// v32 兼容路径的携载返回（携木量按冻结真值，无送回点绑定）。
    Returning,
    /// 到达资源点后的离散采集帧（按冻结真值装填携载量 / 扣减金矿储量）。
    AtResource,
    /// 携载返回完工主城 / 送回点，到达后一次性入账。
    ToDropoff,
}

impl LumberPhase {
    /// 稳定的单字节编码：趋近 1 / 兼容返回 2 / 采集 3 / 携载送回 4。
    pub const fn code(self) -> u8 {
        match self {
            LumberPhase::ToTree => 1,
            LumberPhase::Returning => 2,
            LumberPhase::AtResource => 3,
            LumberPhase::ToDropoff => 4,
        }
    }

    /// 从显式编码还原；非法值返回 `None`。
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            1 => Some(LumberPhase::ToTree),
            2 => Some(LumberPhase::Returning),
            3 => Some(LumberPhase::AtResource),
            4 => Some(LumberPhase::ToDropoff),
            _ => None,
        }
    }
}

/// 单个工人的权威往返状态（金矿 / 树木共用一套状态机）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LumberWorker {
    /// 目标资源点实体（树木或金矿）。
    pub tree: EntityId,
    /// 本趟携木量（返回相位才为非零，按冻结真值派生）。
    pub carried_lumber: i64,
    /// 本相位剩余 30 Hz 整数帧数。
    pub remaining_frames: u64,
    /// 当前往返相位。
    pub phase: LumberPhase,
    /// 完工主城 / 送回点实体；`EntityId::NONE` 表示 v32 中性兼容路径。
    pub dropoff: EntityId,
    /// 本趟携金量（采集帧按金矿储量扣减，入账时按维护费一次性折减）。
    pub carried_gold: i64,
    /// 目标资源是否为金矿（区分金 / 木两条入账口径，同一状态机分派）。
    pub is_gold: bool,
}

/// 采集往返权威运行态的唯一容器。
///
/// `workers` 以稳定 `EntityId` 为键；`rejections` 按冻结资源点 `DefId`
/// 登记显式拒单计数（沿用 `placement_rejections` 先例），两者一起构成
/// 「显式失败、不静默降级」的可观测口径。默认空态仍以显式长度 0
/// 进入哈希链，中性夹具不改变帧阶段 / 命令排序。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct LumberHarvestState {
    /// 工人实体 → 往返状态（稳定 `EntityId` 键序）。
    pub workers: BTreeMap<EntityId, LumberWorker>,
    /// 资源点 `DefId` → 拒单计数（稳定 `DefId` 键序）。
    pub rejections: BTreeMap<DefId, u32>,
}

impl LumberHarvestState {
    /// 全部权威字段显式小端编码进同一条 FNV-1a 链，字段顺序与
    /// `first_difference()` 一致；漏接任一字段 MUST 验红。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.workers.len() as u64);
        for (&id, worker) in &self.workers {
            hasher.write_u64(id.value());
            hasher.write_u64(worker.tree.value());
            hasher.write_i64(worker.carried_lumber);
            hasher.write_u64(worker.remaining_frames);
            hasher.write_u8(worker.phase.code());
            hasher.write_u64(worker.dropoff.value());
            hasher.write_i64(worker.carried_gold);
            hasher.write_u8(u8::from(worker.is_gold));
        }
        hasher.write_u64(self.rejections.len() as u64);
        for (&def_id, &count) in &self.rejections {
            hasher.write_u32(def_id);
            hasher.write_u32(count);
        }
    }

    /// 按同一稳定顺序返回首个差异字段，便于 desync 定位。
    /// 工人表逐键细分出目标 / 携木量 / 帧数 / 相位 / 送回点 / 携金量 /
    /// 资源类别七枚独立诊断名。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.workers != other.workers {
            if self.workers.len() == other.workers.len() {
                for (&id, worker) in &self.workers {
                    let Some(other_worker) = other.workers.get(&id) else {
                        break;
                    };
                    if worker.tree != other_worker.tree {
                        return Some("lumber_harvest_targets");
                    }
                    if worker.carried_lumber != other_worker.carried_lumber {
                        return Some("lumber_carried");
                    }
                    if worker.remaining_frames != other_worker.remaining_frames {
                        return Some("lumber_harvest_frames");
                    }
                    if worker.phase != other_worker.phase {
                        return Some("lumber_harvest_phase");
                    }
                    if worker.dropoff != other_worker.dropoff {
                        return Some("lumber_harvest_dropoffs");
                    }
                    if worker.carried_gold != other_worker.carried_gold {
                        return Some("lumber_carried_gold");
                    }
                    if worker.is_gold != other_worker.is_gold {
                        return Some("lumber_harvest_resource_kind");
                    }
                }
            }
            return Some("lumber_harvest_workers");
        }
        if self.rejections != other.rejections {
            return Some("lumber_harvest_rejections");
        }
        None
    }
}
