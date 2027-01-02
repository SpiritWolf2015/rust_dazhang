//! AI 行为证据的只读观察层（伞 change 第 10 项 `ai-ei-behavior-verification` 验收线）。
//!
//! 本模块只消费 [`crate::app::StepDriver::snapshot`] 交出的 owned 只读快照拷贝
//! （联机路径即 `w3_net::apply_frame` 推进后的 `RtsMatch::capture_snapshot()`），
//! 从**权威状态本身**派生四类行为证据：v31 已完工建筑占地、训练完成后的实体、
//! v32 木材工人往返相位、v33 captain 进攻态。MUST NOT 从 `select_def` /
//! `SpawnWave` / 形状表 / `model fallback` 计数等源码级判据或表现层告警推断。
//!
//! 全部状态（去重 `BTreeSet` / 上一帧摘要 / 归属摘要）是**表现层专属**，
//! MUST NOT 进 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照或
//! `first_difference()`；本模块不持有 `&mut RtsMatch`、不调用 `step()`、
//! 不提交命令、不新增权威状态字段或决策源（ADR 0002 §5 / R12.7）。
//!
//! 分类只查冻结定义层 / 四族建造表的语义：`is_altar` / `is_hero` 类别表、
//! `production_options` 生产者表、`faction_unit_roles` 角色表与
//! `UnitDef.range_raw` 近战分界，对齐 `RowTarget::Altar` /
//! `RowTarget::Producer` / `RowTarget::Hero` / `RowTarget::Army` 与
//! `TrainingView::barracks` / `push_army_training` 口径，MUST NOT 用 rawcode /
//! 名字 / `DefId` 数值白名单硬编码分派（SRP / OCP / CARP）。
//!
//! 每类事件只在状态变化时打一次英文结构化 `key=value` 日志
//! （`log::info!(target: "w3_client", ...)`），稳定前缀 `ai_behavior_evidence:`
//! 便于逐项 grep；去重避免真窗口每帧刷屏。冻结类别表 / 生产者表缺列时
//! `category` 显式报 `unclassified`（不静默降级、不伪造分类，ADR 0004）。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::ai_captain_state_rules::CaptainPhase;
use w3_core::{DefId, FrozenDefinitions, LumberPhase, SCALE, Snapshot};

/// 四类证据日志的稳定前缀。
pub const EVIDENCE_LOG_PREFIX: &str = "ai_behavior_evidence:";

/// `kind` 的四个稳定取值（顺序即报告稳定序）。
pub const KINDS: [&str; 4] = [
    "building_complete",
    "unit_trained",
    "lumber_worker",
    "army_attack",
];

/// 建筑完工分类；语义由冻结定义表 / 四族建造表派生。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BuildingCategory {
    /// 祭坛（`altar_defs` 类别表 / `RowTarget::Altar`）。
    Altar,
    /// 兵营类生产者（`production_options` 键且建筑角色 / `RowTarget::Producer`）。
    Barracks,
    /// 冻结类别表 / 生产者表缺列时的显式未登记报告（不伪造分类）。
    Unclassified,
}

impl BuildingCategory {
    /// 稳定的英文日志取值。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Altar => "altar",
            Self::Barracks => "barracks",
            Self::Unclassified => "unclassified",
        }
    }
}

/// 训练完成分类；语义由冻结定义表 / 四族建造表派生。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnitCategory {
    /// 英雄（`hero_defs` 类别表 / `RowTarget::Hero`）。
    Hero,
    /// 近战军队（被生产者列出且冻结射程不高于一个整数格 / `RowTarget::Army`）。
    Melee,
    /// 冻结类别表 / 生产者表缺列时的显式未登记报告（不伪造分类）。
    Unclassified,
}

impl UnitCategory {
    /// 稳定的英文日志取值。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hero => "hero",
            Self::Melee => "melee",
            Self::Unclassified => "unclassified",
        }
    }
}

/// 一次派生的只读行为证据事件（owned，表现层专属，不进哈希 / 快照）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum BehaviorEvent {
    /// 一处施工占位完工并登记为已完工占地。
    BuildingComplete {
        frame: u64,
        player: u8,
        unit_def: DefId,
        category: BuildingCategory,
    },
    /// 训练完成后新出现的实体。
    UnitTrained {
        frame: u64,
        player: u8,
        unit_def: DefId,
        category: UnitCategory,
    },
    /// 木材工人往返相位变化。
    LumberWorker {
        frame: u64,
        player: u8,
        worker: u64,
        tree: u64,
        phase: LumberPhase,
    },
    /// captain 编组进入进攻相位并命中 ladder 目标 / 波次。
    ArmyAttack {
        frame: u64,
        player: u8,
        group: u8,
        target: Option<u64>,
        ladder_step: u8,
        members: usize,
        waves: u64,
    },
}

/// 采木相位的稳定英文取值（不依赖枚举 `Debug` 表示）。
const fn phase_label(phase: LumberPhase) -> &'static str {
    match phase {
        LumberPhase::ToTree => "to_tree",
        LumberPhase::Returning => "returning",
        LumberPhase::AtResource => "at_resource",
        LumberPhase::ToDropoff => "to_dropoff",
    }
}

impl BehaviorEvent {
    /// `kind` 的四个稳定取值之一。
    pub fn kind(&self) -> &'static str {
        match self {
            Self::BuildingComplete { .. } => KINDS[0],
            Self::UnitTrained { .. } => KINDS[1],
            Self::LumberWorker { .. } => KINDS[2],
            Self::ArmyAttack { .. } => KINDS[3],
        }
    }

    /// 派生该事件的权威整数帧号（只读快照 `tick`）。
    pub fn frame(&self) -> u64 {
        match self {
            Self::BuildingComplete { frame, .. }
            | Self::UnitTrained { frame, .. }
            | Self::LumberWorker { frame, .. }
            | Self::ArmyAttack { frame, .. } => *frame,
        }
    }

    /// 事件所属玩家席位（只读快照的权威归属）。
    pub fn player(&self) -> u8 {
        match self {
            Self::BuildingComplete { player, .. }
            | Self::UnitTrained { player, .. }
            | Self::LumberWorker { player, .. }
            | Self::ArmyAttack { player, .. } => *player,
        }
    }

    /// 稳定的英文结构化日志文本（`key=value`，无中文路径 / 文案）。
    pub fn log_line(&self) -> String {
        match self {
            Self::BuildingComplete {
                frame,
                player,
                unit_def,
                category,
            } => format!(
                "{EVIDENCE_LOG_PREFIX} kind=building_complete frame={frame} player={player} unit_def={unit_def} category={}",
                category.as_str()
            ),
            Self::UnitTrained {
                frame,
                player,
                unit_def,
                category,
            } => format!(
                "{EVIDENCE_LOG_PREFIX} kind=unit_trained frame={frame} player={player} unit_def={unit_def} category={}",
                category.as_str()
            ),
            Self::LumberWorker {
                frame,
                player,
                worker,
                tree,
                phase,
            } => format!(
                "{EVIDENCE_LOG_PREFIX} kind=lumber_worker frame={frame} player={player} worker={worker} tree={tree} phase={}",
                phase_label(*phase)
            ),
            Self::ArmyAttack {
                frame,
                player,
                group,
                target,
                ladder_step,
                members,
                waves,
            } => {
                let target = target.map_or_else(|| "none".to_owned(), |id| id.to_string());
                format!(
                    "{EVIDENCE_LOG_PREFIX} kind=army_attack frame={frame} player={player} group={group} target={target} ladder_step={ladder_step} members={members} waves={waves}"
                )
            }
        }
    }

    /// 以英文结构化日志报告一次，仅在状态变化时由 [`BehaviorEvidence::observe`] 调用。
    fn emit(&self) {
        log::info!(target: "w3_client", "{}", self.log_line());
    }
}

/// 建筑完工分类：只查冻结定义层的类别表 / 角色表 / 生产者表。
///
/// 与 `RowTarget::Altar` / `RowTarget::Producer` 及 `TrainingView::barracks`
/// 同口径（排除祭坛 / 主城专属行），不含任何 `DefId` 数值白名单。
pub fn building_category(defs: &FrozenDefinitions, def_id: DefId) -> Option<BuildingCategory> {
    if defs.is_altar(def_id) {
        return Some(BuildingCategory::Altar);
    }
    let role = defs.faction_role(def_id)?;
    if defs.production_options().contains_key(&def_id)
        && role.is_building
        && !defs.is_town_hall(def_id)
    {
        return Some(BuildingCategory::Barracks);
    }
    None
}

/// 训练完成分类：只查冻结定义层的类别表 / 角色表 / 生产者表 / 射程真值。
///
/// 与 `RowTarget::Hero`、`RowTarget::Army` 及 `push_army_training` 的近战
/// 分界（`UnitDef.range_raw <= SCALE` 整数比较）同口径；不含名字 / rawcode
/// 白名单，也不引入族码硬编码（观察层不参与决策）。
pub fn unit_category(defs: &FrozenDefinitions, def_id: DefId) -> Option<UnitCategory> {
    if defs.is_hero(def_id) {
        return Some(UnitCategory::Hero);
    }
    let role = defs.faction_role(def_id)?;
    let listed = defs
        .production_options()
        .values()
        .any(|options| options.contains(&def_id));
    let melee_range = defs
        .units()
        .get(&def_id)
        .is_some_and(|unit| unit.range_raw <= SCALE);
    if listed && !role.is_building && !role.is_worker && melee_range {
        return Some(UnitCategory::Melee);
    }
    None
}

/// 只读行为证据观察器；去重集合 / 摘要一律表现层专属。
#[derive(Clone, Debug, Default)]
pub struct BehaviorEvidence {
    /// 是否已建立首帧基线；基线帧只登记存量，不把开局实体误报为训练产物。
    initialized: bool,
    /// 已登记的 v31 已完工占地格。
    seen_cells: BTreeSet<(i32, i32)>,
    /// 已登记的实体编号（含基线）。
    seen_entities: BTreeSet<u64>,
    /// 已报告的采木键 `(worker, tree, phase code)`。
    seen_workers: BTreeSet<(u64, u64, u8)>,
    /// 已报告的进攻键 `(player, target, ladder_step, waves)`。
    seen_attacks: BTreeSet<(u8, Option<u64>, u8, u64)>,
    /// 已由回落路径报告过的建筑实体。
    seen_building_entities: BTreeSet<u64>,
    /// 上一帧施工占位摘要（格 → `(unit_def, owner)`），纯表现层。
    previous_active: BTreeMap<(i32, i32), (DefId, u8)>,
    /// 实体归属摘要，供采木工人 `player` 字段稳定读取。
    owners: BTreeMap<u64, u8>,
}

impl BehaviorEvidence {
    /// 新建空观察器（表现层状态，不触碰权威状态）。
    pub fn new() -> Self {
        Self::default()
    }

    /// 只读消费一份 owned 快照拷贝，返回本次新增事件并逐条打一次日志。
    ///
    /// 四类事件均来自 `Snapshot` 的权威字段：v31 `building_placements`、
    /// `positions`（实体 / `gameplay.production` 所在的同一份权威投影）、
    /// v32 `lumber_harvest.workers`、v33 `captains.groups`。MUST NOT 持有
    /// `&mut RtsMatch`、不推进 `step()`、不改命令排序与帧号。
    pub fn observe(&mut self, snapshot: &Snapshot) -> Vec<BehaviorEvent> {
        let frame = snapshot.tick;
        let defs = &snapshot.defs;
        let mut events = Vec::new();
        // ① 已完工建筑占地：只在新格登记时派生一次。
        for &cell in &snapshot.gameplay.building_placements.occupied_cells {
            let fresh = self.seen_cells.insert(cell);
            if self.initialized && fresh {
                if let Some((unit_def, player)) = self.completed_building(snapshot, cell) {
                    events.push(BehaviorEvent::BuildingComplete {
                        frame,
                        player,
                        unit_def,
                        category: building_category(defs, unit_def)
                            .unwrap_or(BuildingCategory::Unclassified),
                    });
                }
            }
        }
        // ② 训练完成后的实体：只报告基线之后新出现的非建筑实体
        //    （建筑产物由 ① 的已完工占地覆盖；角色表缺列时中性放行）。
        for position in &snapshot.positions {
            self.owners.insert(position.entity, position.owner);
            let fresh = self.seen_entities.insert(position.entity);
            let is_building = defs
                .faction_role(position.def_id)
                .is_some_and(|role| role.is_building);
            if self.initialized && fresh && !is_building {
                events.push(BehaviorEvent::UnitTrained {
                    frame,
                    player: position.owner,
                    unit_def: position.def_id,
                    category: unit_category(defs, position.def_id)
                        .unwrap_or(UnitCategory::Unclassified),
                });
            }
        }
        // ③ 木材工人往返相位：按 `(worker, tree, phase)` 去重。
        for (&worker, state) in &snapshot.gameplay.lumber_harvest.workers {
            let worker_id = worker.value();
            let key = (worker_id, state.tree.value(), state.phase.code());
            let fresh = self.seen_workers.insert(key);
            if self.initialized && fresh {
                events.push(BehaviorEvent::LumberWorker {
                    frame,
                    player: self.owners.get(&worker_id).copied().unwrap_or(0),
                    worker: worker_id,
                    tree: key.1,
                    phase: state.phase,
                });
            }
        }
        // ④ captain 进攻态：相位 / 目标 / 阶梯码 / 波次变化才报告。
        for (&player, group) in &snapshot.gameplay.captains.groups {
            if group.phase != CaptainPhase::Attack {
                continue;
            }
            let target = group.target.map(|entity| entity.value());
            let key = (player, target, group.ladder_step, group.waves);
            let fresh = self.seen_attacks.insert(key);
            if self.initialized && fresh {
                events.push(BehaviorEvent::ArmyAttack {
                    frame,
                    player,
                    group: player,
                    target,
                    ladder_step: group.ladder_step,
                    members: group.members.len(),
                    waves: group.waves,
                });
            }
        }
        // 更新表现层摘要：下一帧才用得到，本帧不参与判定。
        self.previous_active = snapshot
            .gameplay
            .building_placements
            .active
            .iter()
            .map(|(&cell, placement)| (cell, (placement.unit_def, placement.owner)))
            .collect();
        self.initialized = true;
        for event in &events {
            event.emit();
        }
        events
    }

    /// 解析一处新完工格的 `(unit_def, owner)`：优先取上一帧施工占位摘要
    /// （`BuildingPlacement` 自带冻结定义与归属），无摘要时回落到只读实体
    /// 投影中分类命中的建筑实体（旧快照生产队列的完工路径）。
    /// 两个来源都是权威状态本身，不看源码级判据 / 表现层告警。
    fn completed_building(&mut self, snapshot: &Snapshot, cell: (i32, i32)) -> Option<(DefId, u8)> {
        if let Some(&entry) = self.previous_active.get(&cell) {
            return Some(entry);
        }
        let candidate = snapshot
            .positions
            .iter()
            .filter(|position| !self.seen_building_entities.contains(&position.entity))
            .filter(|position| {
                snapshot
                    .defs
                    .faction_role(position.def_id)
                    .is_some_and(|role| role.is_building)
            })
            .min_by_key(|position| position.entity)?;
        self.seen_building_entities.insert(candidate.entity);
        Some((candidate.def_id, candidate.owner))
    }

    /// 已报告的事件类别计数（验收 / 诊断只读，不进权威状态）。
    pub fn reported_cells(&self) -> usize {
        self.seen_cells.len()
    }
}

#[cfg(test)]
#[path = "behavior_evidence_tests.rs"]
mod tests;
