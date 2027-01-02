//! P13 顺延项全量技能系统权威运行态（apply 批次 2 / #11 核心）。
//!
//! 本模块只承载定宽整数与 `BTreeMap` / `BTreeSet` 稳定序数据，不读取文件、
//! 不依赖内容层 / 网络 / 表现层，不持有闭包、墙钟、浮点或独立随机流。
//! 分两层，MUST NOT 混淆（ADR 0002 §6-8 / `design.md` D1 / spec MODIFIED Req1）：
//! - **冻结定义层**：全量技能清单的分类 / 族别 / 分段席位在
//!   [`crate::ability_system`] 的合成常量表中，经 `compute_defs_hash`
//!   进入 `defs_hash` / `content_hash` 快照头部，不进本容器。
//! - **权威运行态层**：本容器的 [`AbilityRosterRuntimeState`] 作为
//!   `WorldGameplayState.ability_roster` 由 `RtsMatch` 独占写入，MUST
//!   同时进入 `compute_state_hash`（经 `WorldGameplayState::hash`）、
//!   `first_difference`（经 `WorldGameplayState::first_difference`）、
//!   `capture_snapshot` / `restore_snapshot` 四处；`Snapshot` 顶层字段与
//!   `Snapshot.gameplay.ability_roster` 互为镜像，恢复时不一致明确拒绝
//!   （`CODEBUDDY.md §5` / `design.md` D4）。
//!
//! 清单逐项 SLK 人工核对**尚未执行**、实际条目数**未核实**；MUST NOT
//! 冒充「已逐项核对完成」，不臆造精确条目数，数值一律 `[待核]` 结构占位
//! （P3 / D3 / R2 / ADR 0001 / 0004）。批次 2 曾保持 `SNAPSHOT_VERSION` /
//! `SIM_VERSION` 为 10；批次 3 已 bump 10→11 并按 v11 新实现重取 golden
//! hash，不沿用 v10 基线。MUST NOT 声称双平台 / 全平台确定性已验证。
//! 迷雾 / 视野由 `fog_of_war` 权威态持有，表现层只读消费、
//! MUST NOT 反写权威状态（R10.5 / ADR 0002 §5）。

use std::collections::{BTreeMap, BTreeSet};

use crate::entity::EntityId;
use crate::gameplay::DefId;
use crate::gameplay_architecture::OrderPhase;
use crate::state_hash::StateHasher;

/// 技能运行态的行为骨架相位（`CBehavior` 语义）：按整数帧递减冷却 /
/// 施法剩余帧属于 `BehaviorUpdate`，`BehaviorBegin` 由订单分发处建立。
/// 纯编译期常量，无 delta / 墙钟 / 渲染帧率、不新增权威状态。
pub const ABILITY_BEHAVIOR_TICK_PHASES: [OrderPhase; 2] =
    [OrderPhase::BehaviorBegin, OrderPhase::BehaviorUpdate];

/// 单次技能施放记录；全部为定宽整数与稳定 `EntityId` / `DefId`。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct AbilityCastRecord {
    pub caster: EntityId,
    pub ability: DefId,
    /// 分类码（结构占位 `[待核]`，不登记经典名称 / rawcode）。
    pub category: u8,
    /// 族别码（结构占位 `[待核]`，四族 + 非四族）。
    pub race: u8,
    /// 施放逻辑帧（整数帧，非墙钟）。
    pub frame: u64,
}

/// 全部新增权威运行态字段名；四处同步与形态①反向验证以此清单为准。
pub const ABILITY_ROSTER_HASHED_FIELDS: &[&str] = &[
    "ability_roster_learned_levels",
    "ability_roster_cooldowns",
    "ability_roster_cast_records",
    "ability_roster_category_counts",
    "ability_roster_race_counts",
    "ability_roster_registered_abilities",
    "ability_roster_next_cast_seq",
];

/// P13 顺延项全量技能系统权威运行态的唯一顶层容器。
///
/// 全部落 `BTreeMap` / `BTreeSet` 确定性有序容器、按稳定 `EntityId` /
/// `DefId` / `seq` 顺序遍历；字段由 `RtsMatch` 独占写入，MUST 同步进入
/// FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的 `Snapshot`、
/// `first_difference()` 与 `restore_snapshot` 四处（ADR 0002 §6-8）。
/// 本容器只存每帧结算派生出的运行态，MUST NOT 含 fog / 视野 / 表现层
/// 派生结果，也 MUST NOT 含冻结定义层的清单 / 分类常量（D1）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct AbilityRosterRuntimeState {
    /// 技能学习 / 等级（`(施法者 EntityId, DefId)` → 已学等级）。
    pub learned_levels: BTreeMap<(EntityId, DefId), u32>,
    /// 冷却剩余帧（`(施法者 EntityId, DefId)` → 剩余整数帧）。
    pub cooldowns: BTreeMap<(EntityId, DefId), u32>,
    /// 施放记录（稳定 `seq` → 记录），恢复后从 N+1 继续不重复施放。
    pub cast_records: BTreeMap<u64, AbilityCastRecord>,
    /// 分类计数登记（分类码 → 累计登记数），与定义层清单分类对应。
    pub category_counts: BTreeMap<u8, u32>,
    /// 族别计数登记（族别码 → 累计登记数），四族 + 非四族结构分类。
    pub race_counts: BTreeMap<u8, u32>,
    /// 已登记技能集合（稳定 `DefId` 顺序），全量清单的结构接线登记。
    pub registered_abilities: BTreeSet<DefId>,
    /// 下一个施放记录序号（定宽整数，显式写入哈希）。
    pub next_cast_seq: u64,
}

impl AbilityRosterRuntimeState {
    /// 全部权威字段显式小端编码进 FNV-1a；顺序与 `first_difference()` 一致。
    /// 新增字段 MUST 同步接入本方法、`first_difference()` 与四处同步
    /// （`CODEBUDDY.md §5` 硬门禁）。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.learned_levels.len() as u64);
        for (key, &level) in &self.learned_levels {
            hasher.write_u64(key.0.value());
            hasher.write_u32(key.1);
            hasher.write_u32(level);
        }

        hasher.write_u64(self.cooldowns.len() as u64);
        for (key, &remaining) in &self.cooldowns {
            hasher.write_u64(key.0.value());
            hasher.write_u32(key.1);
            hasher.write_u32(remaining);
        }

        hasher.write_u64(self.cast_records.len() as u64);
        for (&seq, record) in &self.cast_records {
            hasher.write_u64(seq);
            hasher.write_u64(record.caster.value());
            hasher.write_u32(record.ability);
            hasher.write_u8(record.category);
            hasher.write_u8(record.race);
            hasher.write_u64(record.frame);
        }

        hasher.write_u64(self.category_counts.len() as u64);
        for (&code, &count) in &self.category_counts {
            hasher.write_u8(code);
            hasher.write_u32(count);
        }

        hasher.write_u64(self.race_counts.len() as u64);
        for (&code, &count) in &self.race_counts {
            hasher.write_u8(code);
            hasher.write_u32(count);
        }

        hasher.write_u64(self.registered_abilities.len() as u64);
        for &ability in &self.registered_abilities {
            hasher.write_u32(ability);
        }

        hasher.write_u64(self.next_cast_seq);
    }

    /// 按同一稳定顺序返回首个差异字段名，便于 desync 诊断（ADR 0002 §6）。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.learned_levels != other.learned_levels {
            return Some("ability_roster_learned_levels");
        }
        if self.cooldowns != other.cooldowns {
            return Some("ability_roster_cooldowns");
        }
        if self.cast_records != other.cast_records {
            return Some("ability_roster_cast_records");
        }
        if self.category_counts != other.category_counts {
            return Some("ability_roster_category_counts");
        }
        if self.race_counts != other.race_counts {
            return Some("ability_roster_race_counts");
        }
        if self.registered_abilities != other.registered_abilities {
            return Some("ability_roster_registered_abilities");
        }
        if self.next_cast_seq != other.next_cast_seq {
            return Some("ability_roster_next_cast_seq");
        }
        None
    }
}
