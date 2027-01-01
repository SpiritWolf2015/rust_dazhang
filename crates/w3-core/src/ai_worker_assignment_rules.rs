//! 工人调度的累积有序金 / 木切片、维修 crew 优先名额与稳定 `EntityId` 序规则
//! （伞 change `ai-behavior-full-completion-milestone` 第 5 项子 change）。
//!
//! 只读对照（`openwar3` MIT 固定提交 `f66d2830`，用 Rust 重写等价逻辑、
//! 不复制源文件）：K1 `src/ai/human.ts:341-350 peonAssignment`、
//! `src/ai/aiPlayer.ts:1861-1943`（`ClearHarvestAI` / `HarvestGold` /
//! `HarvestWood` / `applyHarvest` 累积有序切片、已在岗不重派）与单点锚
//! `:322 harvestPlan`；K2 `src/ai/aiPlayer.ts:2250-2313 applyRepairs`、
//! `src/ai/index.ts:248-266 buildPass`（维修先于采集切分）；K3
//! `src/sim/world.ts:1302 WorkerState`、`:2440-2446 buildPending`；
//! K4 `godot_warcraft3`（`18b7a70`）`docs/data/PIPELINE.md` 与矩阵
//! `UPSTREAM.md:100`。业务规则 `R12.7` / `R1.5` / `R3.3` / `R3.2` /
//! `R1.4` / `S1`，1.0 范围 `S1`。
//!
//! 本模块只登记编译期语义形状与纯函数判据：输入全部是既有权威态的
//! **owned 只读投影**（空闲工人 / 金矿 / 木材资源点 / 受损建筑 / 采金与
//! 采木在岗工人），以稳定 `EntityId` 序给出；输出只是既有
//! `GameplayCommandKind`（`Gather` / `HarvestLumber`）意图，由
//! `ai_decision_pass` 逐条经同一 `validate_gameplay_command` +
//! `apply_gameplay` 门落地。MUST NOT 新增权威运行态字段 / 随机流 /
//! 帧阶段 / 命令变体 / 第二套工人状态，不进 `compute_state_hash()` /
//! 快照 / `first_difference()`、不 bump 三版本号（ADR 0002 §2-8）。
//! 整数帧周期沿用 `ai_build_array_rules` 的 `build_period_frames()` /
//! `attack_period_frames()` 口径，不新增旁路 pass。
//! 数值真值 `[待核]` 按 ADR 0004 运行时读本机合法导出表注入；本表只给
//! 合成中性形状，不冻结编译期玩法真值，不借上游浮点速率 / 每趟收益数值、
//! 不照搬 `Map` 组织与秒制计时。

use std::collections::{BTreeMap, BTreeSet};

use crate::ai_difficulty_rules::{AiDifficulty, DifficultyRule, difficulty_code};
use crate::ai_economy_rules::{harvest_slice, harvest_slices, repair_applies};
use crate::ai_race_profiles::RaceProfile;
use crate::entity::EntityId;
use crate::gameplay::{DefId, FrozenDefinitions, GameplayCommandKind};
use crate::gameplay_architecture::DefinitionTables;

/// 采集切片的资源类别（由语义表按稳定切片码精确查表，不用名字 / rawcode 白名单）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorkerResource {
    /// 金矿切片，落既有 `Gather` 命令面。
    Gold,
    /// 树木 / 木材切片，落 v32 `HarvestLumber` 命令面。
    Lumber,
}

impl WorkerResource {
    /// 稳定单字节码（1 金 / 2 木）。
    pub const fn code(self) -> u8 {
        match self {
            Self::Gold => 1,
            Self::Lumber => 2,
        }
    }
}

/// 切片码 → 资源类别的语义记录。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WorkerSliceSemantics {
    /// 稳定切片码（与 `HARVEST_SLICES.code` 对齐）。
    pub code: u8,
    /// 资源类别（金 / 木判据，不读 rawcode）。
    pub resource: WorkerResource,
}

/// 三片累积有序切片的金 / 木语义表（按切片码升序、无重复）。
///
/// 对应 `GOLD_PRIMARY` / `LUMBER_PRIMARY` / `GOLD_SECONDARY`：同一资源
/// 可以再次出现于后续切片，声明顺序本身就是优先级（上游 `harvestPlan`
/// 「CUMULATIVE, in call order」语义）。
pub const WORKER_SLICE_SEMANTICS: &[WorkerSliceSemantics] = &[
    WorkerSliceSemantics {
        code: 1,
        resource: WorkerResource::Gold,
    },
    WorkerSliceSemantics {
        code: 2,
        resource: WorkerResource::Lumber,
    },
    WorkerSliceSemantics {
        code: 3,
        resource: WorkerResource::Gold,
    },
];

/// 精确查表：未知切片码显式返回 `None`，不回落默认资源类别。
pub fn worker_slice_semantics(code: u8) -> Option<&'static WorkerSliceSemantics> {
    WORKER_SLICE_SEMANTICS
        .iter()
        .find(|semantics| semantics.code == code)
}

/// 维修 crew 名额形状（按难度码查表，真值 `[待核]` 按 ADR 0004 注入）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RepairCrewRule {
    /// 难度码（与 `AiDifficulty` 判别式同值）。
    pub difficulty_code: u8,
    /// 单个决策周期最多占用的维修 crew 名额（合成中性形状）。
    pub max_crew: u32,
}

/// 三档维修 crew 名额静态表（按难度码升序、无重复）。
pub const REPAIR_CREW_RULES: &[RepairCrewRule] = &[
    RepairCrewRule {
        difficulty_code: 1,
        max_crew: 1,
    },
    RepairCrewRule {
        difficulty_code: 2,
        max_crew: 2,
    },
    RepairCrewRule {
        difficulty_code: 3,
        max_crew: 3,
    },
];

/// 精确查表：未登记难度码显式返回 `None`（显式失败、不静默授予 crew）。
pub fn repair_crew_limit(difficulty_code: u8) -> Option<u32> {
    REPAIR_CREW_RULES
        .iter()
        .find(|row| row.difficulty_code == difficulty_code)
        .map(|row| row.max_crew)
}

/// 一条累积后的采集切片（owned，不进权威状态）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HarvestSliceEntry {
    /// 稳定切片码（来自 `HARVEST_SLICES.code`）。
    pub code: u8,
    /// 资源类别（由语义表精确查表）。
    pub resource: WorkerResource,
    /// 本片目标名额（合成中性形状，真值 `[待核]`）。
    pub capacity: u32,
}

/// `harvestPlan` 语义的累积有序切片容器（owned，不进权威状态）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct HarvestPlan {
    /// 按调用顺序累积的切片，**不排序、不覆盖、不去重**。
    pub slices: Vec<HarvestSliceEntry>,
}

impl HarvestPlan {
    /// `ClearHarvestAI`：清空计划，不重置任何权威状态 / 事件序号。
    pub fn clear(&mut self) {
        self.slices.clear();
    }

    /// `HarvestGold` / `HarvestWood`：按调用顺序累积一片，只追加。
    pub fn push(&mut self, entry: HarvestSliceEntry) {
        self.slices.push(entry);
    }

    /// 声明顺序的稳定码序列（诊断 / 回归判据）。
    pub fn codes(&self) -> Vec<u8> {
        self.slices.iter().map(|entry| entry.code).collect()
    }
}

/// 计划良构判据：切片码严格升序、每片已登记且资源类别与语义表一致、
/// 名额为正。被打乱的切片顺序接回调度时本判据必判红（形态①）。
pub fn plan_is_wellformed(plan: &HarvestPlan) -> bool {
    plan.slices.windows(2).all(|w| w[0].code < w[1].code)
        && plan.slices.iter().all(|entry| {
            harvest_slice(entry.code).is_some()
                && worker_slice_semantics(entry.code)
                    .is_some_and(|semantics| semantics.resource == entry.resource)
                && entry.capacity > 0
        })
}

/// 按 `harvest_slices` 的稳定序 × 四族 `harvest_split` 累积切片计划。
///
/// 三张表精确查表组合，未知切片码 / 未登记语义显式剔除；返回 `Vec`
/// 保持调用顺序，不按哈希序重排、不静默回落默认切片。
pub fn accumulate_harvest_plan(
    rule: &DifficultyRule,
    profile: &RaceProfile,
    capacity: u32,
) -> HarvestPlan {
    let mut plan = HarvestPlan::default();
    for slice in harvest_slices(rule) {
        if !profile.harvest_split.contains(&slice.code) {
            continue;
        }
        let Some(semantics) = worker_slice_semantics(slice.code) else {
            continue;
        };
        plan.push(HarvestSliceEntry {
            code: slice.code,
            resource: semantics.resource,
            capacity: capacity.max(1),
        });
    }
    plan
}

/// 工人调度的 owned 只读输入（不进权威状态、不反写表现层）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct WorkerAssignmentInput {
    /// 空闲可操作实体与定义（稳定 `EntityId` 序，由唯一状态所有者投影）。
    pub workers: Vec<(EntityId, DefId)>,
    /// 金矿目标（稳定 `EntityId` 序；权威登记 + 冻结定义层判据区分）。
    pub gold_mines: Vec<EntityId>,
    /// 树木 / 木材资源点（稳定 `EntityId` 序；冻结 `lumber_resources` 表）。
    pub lumber_trees: Vec<EntityId>,
    /// 受损建筑（稳定 `EntityId` 序；权威 `hp` / `max_hp` 只读消费）。
    pub damaged_buildings: Vec<EntityId>,
    /// 已在采金岗的工人（`melee_mechanisms.gold_mine_workers` 键序）。
    pub bound_gold_workers: Vec<EntityId>,
    /// 已在采木往返的工人（`LumberHarvestState.workers` 键序）。
    pub harvesting_workers: Vec<EntityId>,
}

/// 一条工人分配（owned，不进权威状态）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WorkerAssignment {
    /// 工人实体（稳定 `EntityId` 序内取首个未占用者）。
    pub worker: EntityId,
    /// 所属切片码。
    pub slice_code: u8,
    /// 资源类别。
    pub resource: WorkerResource,
    /// 落既有命令面的内部命令种类。
    pub kind: GameplayCommandKind,
}

/// 一次调度的 owned 结果（诊断 / 回归判据，不是权威状态）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct WorkerAssignmentOutcome {
    /// 维修 crew 与受损建筑按同一稳定序配对的名额占用。
    pub repair_pairs: Vec<(EntityId, EntityId)>,
    /// 按切片声明顺序逐片填充的工人分配。
    pub assignments: Vec<WorkerAssignment>,
    /// 已消费切片码（与 `filled` 对齐）。
    pub consumed_slices: Vec<u8>,
    /// 每片本次新填充的名额数（不含已在岗者）。
    pub filled: Vec<u32>,
    /// 所有切片填充完毕后仍未分配的工人（稳定 `EntityId` 序）。
    pub unassigned: Vec<EntityId>,
}

impl WorkerAssignmentOutcome {
    /// 待经同一校验门落地的内部命令种类（按稳定序）。
    pub fn commands(&self) -> Vec<GameplayCommandKind> {
        self.assignments.iter().map(|entry| entry.kind).collect()
    }
}

/// 冻结定义层驱动的工人候选判据（R1.1 / R1.2 / R1.4）。
///
/// 先剔除冻结 `lumber_resources` 类别的资源点，再走既有
/// `DefinitionTables::is_movable_def` 的建筑 / 中立建筑 / 速度判据；
/// 已注入四族角色表的定义 MUST 显式登记 `is_worker` 且非建筑，未注入
/// 角色表的中性夹具沿用 `is_movable_def` 的「未登记定义放行」口径，
/// MUST NOT 用名字 / rawcode / `DefId` 数值白名单。
pub fn is_worker_candidate(defs: &FrozenDefinitions, def_id: DefId) -> bool {
    if defs.is_lumber_resource(def_id) {
        return false;
    }
    if !DefinitionTables::new(defs).is_movable_def(def_id) {
        return false;
    }
    defs.faction_role(def_id)
        .is_none_or(|role| role.is_worker && !role.is_building)
}

/// 混合选中集合的工人候选过滤（稳定 `EntityId` 序、`BTreeMap` 去重）。
///
/// 含建筑 / 资源点的选中集合只剩可移动工人，MUST NOT 为其生成 `Move`
/// （`R1.4`）；与既有 `movable_selection` 同一数据驱动判据族。
pub fn movable_workers(
    defs: &FrozenDefinitions,
    selection: &[(EntityId, DefId)],
) -> Vec<(EntityId, DefId)> {
    let ordered: BTreeMap<EntityId, DefId> = selection.iter().copied().collect();
    ordered
        .into_iter()
        .filter(|&(_, def_id)| is_worker_candidate(defs, def_id))
        .collect()
}

/// 稳定序去重（供目标集合 / 在岗集合共用，禁用 `HashMap` 迭代序）。
fn stable_targets(ids: &[EntityId]) -> Vec<EntityId> {
    ids.iter()
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// 金矿目标按稳定序轮转；未登记单个金矿时沿用既有 `mine: NONE`
/// 全局近似（`R3.3` `[取舍]`），不静默回落到形状表分派。
fn gold_mine_target(mines: &[EntityId], cursor: usize) -> EntityId {
    if mines.is_empty() {
        return EntityId::NONE;
    }
    mines[cursor % mines.len()]
}

/// 树木目标按稳定序轮转；无资源点时显式 `None`，不产出 `HarvestLumber`。
fn lumber_tree_target(trees: &[EntityId], cursor: usize) -> Option<EntityId> {
    trees.get(cursor.checked_rem(trees.len())?).copied()
}

/// 扩张 pass 的剩余工人落点：既有 `Gather` 命令面，不新增旁路 pass。
pub fn expansion_gather(gold_mines: &[EntityId], worker: EntityId) -> GameplayCommandKind {
    GameplayCommandKind::Gather {
        unit: worker,
        mine: gold_mine_target(gold_mines, 0),
    }
}

/// `applyHarvest` 语义：维修 crew 先占名额，再按切片声明顺序填充。
///
/// 与上游一致，切片是 TARGET 而非 ORDER：已在采金 / 采木岗的工人由既有
/// 权威态只读消费并先计入该资源名额，MUST NOT 每帧重派以重置往返；
/// 剩余工人一律按稳定 `EntityId` 序取首个未占用者，`producers.first()`
/// 一类形状表选人 / 字典哈希序 MUST NOT 回来。无树木资源点的木材切片
/// 显式不占名额、不产出命令；无登记金矿时沿用既有全局近似。
/// 维修 crew 只按权威受损建筑占用名额：内核无独立维修命令变体，
/// MUST NOT 借 `Gather` / `Build` 冒充维修命令（既有命令面不变）。
pub fn assign_workers(
    defs: &FrozenDefinitions,
    difficulty: AiDifficulty,
    plan: &HarvestPlan,
    input: &WorkerAssignmentInput,
) -> WorkerAssignmentOutcome {
    let mut outcome = WorkerAssignmentOutcome::default();
    if !plan_is_wellformed(plan) || !repair_applies(difficulty) {
        return outcome;
    }
    let gold_bound = stable_targets(&input.bound_gold_workers);
    let lumber_bound = stable_targets(&input.harvesting_workers);
    let busy: BTreeSet<EntityId> = gold_bound
        .iter()
        .chain(lumber_bound.iter())
        .copied()
        .collect();
    let mut free: Vec<EntityId> = movable_workers(defs, &input.workers)
        .into_iter()
        .map(|(id, _)| id)
        .filter(|id| !busy.contains(id))
        .collect();
    let damaged = stable_targets(&input.damaged_buildings);
    // 1 `applyRepairs`：维修 crew 在切片填充前结算并先占名额。
    let limit = usize::try_from(repair_crew_limit(difficulty_code(difficulty)).unwrap_or(0))
        .unwrap_or(usize::MAX);
    let crew = limit.min(damaged.len()).min(free.len());
    for building in damaged.iter().take(crew) {
        outcome.repair_pairs.push((free.remove(0), *building));
    }
    // 2 `applyHarvest`：按声明顺序逐片消费剩余工人。
    let mines = stable_targets(&input.gold_mines);
    let trees = stable_targets(&input.lumber_trees);
    let mut gold_cursor = 0usize;
    let mut lumber_cursor = 0usize;
    let mut counted: BTreeSet<EntityId> = BTreeSet::new();
    for entry in &plan.slices {
        let working = match entry.resource {
            WorkerResource::Gold => &gold_bound,
            WorkerResource::Lumber => &lumber_bound,
        };
        let mut satisfied = 0u32;
        for &id in working {
            if counted.insert(id) {
                satisfied = satisfied.saturating_add(1);
            }
        }
        let need = entry.capacity.saturating_sub(satisfied);
        let mut filled = 0u32;
        while filled < need {
            let Some(&worker) = free.first() else {
                break;
            };
            let kind = match entry.resource {
                WorkerResource::Gold => {
                    let mine = gold_mine_target(&mines, gold_cursor);
                    gold_cursor = gold_cursor.saturating_add(1);
                    GameplayCommandKind::Gather { unit: worker, mine }
                }
                WorkerResource::Lumber => {
                    let Some(tree) = lumber_tree_target(&trees, lumber_cursor) else {
                        break;
                    };
                    lumber_cursor = lumber_cursor.saturating_add(1);
                    GameplayCommandKind::HarvestLumber { worker, tree }
                }
            };
            free.remove(0);
            outcome.assignments.push(WorkerAssignment {
                worker,
                slice_code: entry.code,
                resource: entry.resource,
                kind,
            });
            filled = filled.saturating_add(1);
        }
        outcome.consumed_slices.push(entry.code);
        outcome.filled.push(filled);
    }
    outcome.unassigned = free;
    outcome
}

#[cfg(test)]
#[path = "ai_worker_assignment_rules_tests.rs"]
mod tests;
