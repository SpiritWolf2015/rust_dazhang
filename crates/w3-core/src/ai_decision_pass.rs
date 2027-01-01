//! 三档 AI 决策的确定性编排（`sim_match` 子模块，外置以守单文件代码预算）。
//!
//! 形态①「冻结定义只读分派」的**唯一决策编排点**：只在
//! `FrozenDefinitions::ai_difficulty()` 为 `Some` 时按六段稳定顺序
//! （经济维修 → 采集切片 → 扩张 → 四族建造表 → 波次 → 施法）组装
//! 既有 `GameplayCommandKind` 变体的内部命令；施法 pass 复用既有
//! `sim_match_ai_casting.rs` / `run_ai_casting` 单一接缝，MUST NOT 新增第二套
//! 施法决策源 / 随机流（ADR 0002 §4 / R12.7 / K5 / K7 / K8）。
//!
//! 经济三段由 `ai_worker_assignment_rules` 的「累积有序金 / 木切片 +
//! `applyRepairs` 维修 crew 优先 + 稳定 `EntityId` 序」纯函数规则消费：
//! 只读投影既有 `LumberHarvestState` / 金矿登记 / 受损建筑权威态，
//! 金矿与树木目标由冻结定义层判据区分，MUST NOT 用 `producers.first()`
//! 一类形状表选人 / 按取模选人 / 重复 `push_gather` 回落（R1.5 / R3.3 /
//! R1.4 / R12.7 / K1–K4）。
//!
//! 建造 pass 由 `ai_build_array_rules` 的「四族有序建造表 + census +
//! `runBuildLoop` 运行预算 + `setProduce` 四分派」纯函数规则消费，族码取
//! census 的冻结角色登记、行 `DefId` 取冻结真值表，MUST NOT 按 `rank` 取模
//! 从全部 `defs.units()` 键挑 `DefId`、MUST NOT 用名字 / rawcode 白名单；
//! 上游浮点秒周期换算为 30 Hz 纯整数帧。产出的命令逐条经既有
//! `validate_gameplay_command` 校验后 `apply_gameplay`，MUST NOT 写回命令
//! 队列、MUST NOT 注入重放 / 联机 `CommandBatch`、MUST NOT 改 `step()`
//! 帧阶段、不按墙钟补帧、不新增权威运行态字段、不进
//! `compute_state_hash()` / 快照 / `first_difference()`、不 bump 三版本号。
//! `None` 态整条路径不存在（返回 `false`），既有中性 `Gather` 回落逐字节不变；
//! 金 / 木切片分别落既有 `Gather` / v32 `HarvestLumber` 命令面，采木权威往返态
//! 由唯一状态所有者在阶段 8 结算，本模块仍不写任何权威字段（ADR 0002 §5）。
//! 维修 crew 只按权威受损建筑占用名额：内核无独立维修命令变体，
//! MUST NOT 借 `Gather` / `Build` 冒充维修命令（既有命令面不变）。
//! 三档差异按「脚本守卫 + 只读引擎特权」分账：`difficulty_rule` 的语义列
//! 驱动 Easy 缩短建造表 / 只升 1 级 / 延迟首波，`ai_difficulty_behavior`
//! 的脚本守卫能力门驱动 Easy 跳过塔与二英雄；Insane 的 DEPOSIT 倍率与
//! 波次帧只查 [`FrozenDefinitions`] 冻结真值，不写散落 if 链。四族策略按
//! `census_race_code` 的真实族码经 `race_profile` 精确查表，MUST NOT 用
//! 席位号合成族码 / 名字 / rawcode 白名单；数值真值 `[待核]` 按 ADR 0004
//! 运行时读本机合法导出表注入，不冻结编译期玩法常量。
//!
//! 建造 pass 的稳定尾段由 `ai_hero_training_rules` 的「英雄池 → 兵营近战 /
//! 远程兵 → 技能点 → 祭坛复活」四段纯函数分派承接：`Train` 落既有
//! `enqueue_production` → `UnitGameplayState.production` → `complete_production`
//! 队列，`LearnAbility` 落既有技能点门，`ReviveHero` 落既有费用 / 时间事务；
//! 四段仍共用本模块唯一的 `validate_gameplay_command` + `apply_gameplay`
//! 门，不新增权威字段 / 帧阶段 / 随机流 / 命令排序键 / 第二决策源，
//! 建筑未完工 MUST 拒单（R4.1 / R4.2 / R6.3 / R12.7 / ADR 0002 §3-8）。

use super::captain::CaptainDecisionView;
use super::*;
use crate::ai_build_array_rules::{
    BuildBudget, BuildLoopInput, build_pass_due, census_race_code, rebuild_census, run_build_loop,
};
use crate::ai_captain_state_rules::{captain_wave_due, pick_target};
use crate::ai_casting_rules::{
    CAST_COMMAND_CARD_ORDER, CAST_DECISION_ORDER, CAST_PASSES, CastAdmission, CastGate,
    cast_admission,
};
use crate::ai_difficulty_behavior::filter_guarded_commands;
use crate::ai_difficulty_rules::{AiDifficulty, DifficultyRule, difficulty_code, difficulty_rule};
use crate::ai_economy_rules::{
    ECONOMY_PASSES, EconomyPass, expansion_delay_frames, harvest_slice_capacity, repair_applies,
};
use crate::ai_hero_training_rules::{TrainingView, hero_training_commands};
use crate::ai_race_profiles::{RaceProfile, race_profile};
use crate::ai_worker_assignment_rules::{
    WorkerAssignmentInput, accumulate_harvest_plan, assign_workers, expansion_gather,
};

/// 决策编排的 owned 只读世界投影（稳定 `EntityId` / `DefId` 序，不反写权威态）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct DecisionView {
    /// 目标席可操作且仍空闲的单位与定义（稳定 `EntityId` 序）。
    pub workers: Vec<(EntityId, DefId)>,
    /// 权威登记 + 冻结定义层判据筛出的金矿目标（稳定 `EntityId` 序）。
    pub gold_mines: Vec<EntityId>,
    /// 冻结定义层判据筛出的树木 / 木材资源点（稳定 `EntityId` 序）。
    pub lumber_trees: Vec<EntityId>,
    /// 权威 `hp` / `max_hp` + 冻结建筑角色筛出的受损建筑（稳定 `EntityId` 序）。
    pub damaged_buildings: Vec<EntityId>,
    /// 既有采金权威态的工人键序（只读消费，不新增第二套工人状态）。
    pub bound_gold_workers: Vec<EntityId>,
    /// 既有 `LumberHarvestState.workers` 键序（只读消费）。
    pub harvesting_workers: Vec<EntityId>,
    /// 波次形状基址（合成中性形状，v33 起不再驱动 `SpawnWave` 计数器）。
    pub wave_id: u32,
    /// v33 captain 四态机 / 六级 ladder 的 owned 只读投影（不反写权威态）。
    pub captain: CaptainDecisionView,
    /// 四族建造表消费的只读输入（含按单位类型重建的 census 与运行预算）。
    pub build_input: BuildLoopInput,
    /// 英雄 / 兵营训练、技能点与祭坛复活的只读投影（不新增权威字段）。
    pub training: TrainingView,
}

/// 决策编排的稳定 pass 序号（诊断 / 回归判据用，不进权威状态）。
#[cfg(test)]
pub(super) const DECISION_PASS_ORDER: &[&str] = &[
    "economy_repair",
    "economy_harvest",
    "economy_expansion",
    "build",
    "wave",
    "casting",
];

/// 内部命令统一构造：冻结帧 / 目标席 / 序号 0，到达序号保持 0（不入队）。
fn internal_command(frame: Frame, target: u8, kind: GameplayCommandKind) -> GameplayCommand {
    GameplayCommand::new(frame, target, 0, kind)
}

/// 经济三段：一次纯函数调度结算维修 crew 与累积有序切片，再按
/// `ECONOMY_PASSES` 稳定序把既有命令面意图转成内部命令。
///
/// 维修 crew 在切片填充前已占名额（`applyRepairs` 先于 `applyHarvest`），
/// 切片按调用顺序累积、工人按稳定 `EntityId` 序；MUST NOT 写回命令队列 /
/// 注入重放 / 新增旁路 pass / 新增权威字段（ADR 0002 §2-8 / R12.7）。
fn push_economy(
    commands: &mut Vec<GameplayCommand>,
    defs: &FrozenDefinitions,
    rule: &DifficultyRule,
    profile: &RaceProfile,
    view: &DecisionView,
    frame: Frame,
    target: u8,
    difficulty: AiDifficulty,
) {
    let input = WorkerAssignmentInput {
        workers: view.workers.clone(),
        gold_mines: view.gold_mines.clone(),
        lumber_trees: view.lumber_trees.clone(),
        damaged_buildings: view.damaged_buildings.clone(),
        bound_gold_workers: view.bound_gold_workers.clone(),
        harvesting_workers: view.harvesting_workers.clone(),
    };
    // 采集目标名额与 DEPOSIT 倍率严格分账：倍率只由冻结真值在权威结算
    // 端乘一次，绝不拿形状列或席位号合成族码来冒充倍率（ADR 0004）。
    let plan = accumulate_harvest_plan(rule, profile, harvest_slice_capacity(rule));
    // 维修 crew 名额在切片填充之前结算，且只消费既有权威态的 owned 投影。
    let assignment = assign_workers(defs, difficulty, &plan, &input);
    for pass in ECONOMY_PASSES {
        match pass.pass {
            EconomyPass::Repair => {
                // 形状表守卫：未登记档显式不产出（不静默授予 crew）。
                if !repair_applies(difficulty) {
                    commands.clear();
                    return;
                }
            }
            EconomyPass::Harvest => {
                for kind in assignment.commands() {
                    commands.push(internal_command(frame, target, kind));
                }
            }
            EconomyPass::Expansion => {
                if frame.value() >= expansion_delay_frames(rule) {
                    // 只用切片填充后的剩余工人，且按稳定 `EntityId` 序取首个。
                    if let Some(&worker) = assignment.unassigned.first() {
                        commands.push(internal_command(
                            frame,
                            target,
                            expansion_gather(&input.gold_mines, worker),
                        ));
                    }
                }
            }
        }
    }
}

/// 建造 pass：整数帧周期门 + 四族真实族码 + 运行预算循环 + 四分派落点。
///
/// 每条内部命令仍由 `run_decision_pass` 逐条经既有校验门，不入队 /
/// 不注入重放 / 不写回外部批；无真值 / 无生产者 / 无格坐标时显式不产出。
fn push_build(
    commands: &mut Vec<GameplayCommand>,
    defs: &FrozenDefinitions,
    view: &DecisionView,
    frame: Frame,
    target: u8,
    difficulty: AiDifficulty,
) {
    if !build_pass_due(frame.value()) {
        return;
    }
    let Some(race_code) = census_race_code(&view.build_input.census, defs) else {
        return;
    };
    let outcome = run_build_loop(defs, race_code, difficulty, &view.build_input);
    // 同一建造 pass 的稳定尾段：英雄 → 近战 / 远程兵 → 技能点 → 复活。
    // 四段只读冻结真值与既有权威态，命令仍逐条经既有校验门落地。
    let mut kinds = outcome.commands;
    kinds.extend(hero_training_commands(
        defs,
        &view.build_input,
        &view.training,
        race_code,
    ));
    // 脚本守卫层能力门：Easy MUST 跳过塔与二英雄；只按稳定序过滤既有
    // 命令变体，不新增 pass / 不写权威态 / 不改用名字白名单分派。
    for kind in filter_guarded_commands(defs, difficulty, kinds) {
        commands.push(internal_command(frame, target, kind));
    }
}

/// 波次 pass（v33）：整数帧首波延迟 / 波间隔 + captain 四态机 + 六级
/// `pickTarget` ladder 稳定短路，产出**纯函数决策计划**而非 `SpawnWave`
/// 计数器。计划经 `run_decision_pass` 落到 `apply_captain_plan` 权威接缝，
/// 由既有 `assign_move` / `chase_target` / `order_attack` 编组出动 /
/// 进攻 / 撤退；MUST NOT 入队 / 注入重放 / 进联机 `CommandBatch`。
///
/// `bypassFog` 只经 `LadderKnowledge` 只读知识门消费 `R10.5` 权威迷雾
/// 分槽，MUST NOT 反写迷雾权威态或另立第二套网格。
fn captain_plan(
    frame: Frame,
    difficulty: AiDifficulty,
    view: &DecisionView,
    defs: &FrozenDefinitions,
) -> Option<(u8, EntityId)> {
    if !captain_wave_due(frame.value(), difficulty, defs) {
        return None;
    }
    let pick = pick_target(&view.captain.buckets, &view.captain.knowledge)?;
    Some((pick.step_code, pick.candidate.entity))
}

/// 施法 pass 形状守卫：MUST 先问 legality gate，实际 `Cast` 命令仍由
/// `run_ai_casting` 单一接缝产出（不新增第二套施法决策源）。
pub(super) fn casting_pass_is_legality_first() -> bool {
    if CAST_DECISION_ORDER.first() != Some(&CastGate::Legality)
        || CAST_PASSES.len() != CAST_COMMAND_CARD_ORDER.len()
        || !CAST_PASSES
            .windows(2)
            .all(|w| w[0].card_rank < w[1].card_rank)
    {
        return false;
    }
    let probe = CastAdmission {
        mana: 0,
        mana_cost: 1,
        cooldown_active: false,
        learned_level: 1,
        required_level: 1,
        target_allowed: true,
        target_side_matches: true,
        needs_corpse: false,
        corpse_available: false,
        fog_visible: true,
    };
    !cast_admission(&probe)
}

/// 纯函数编排：只在注入态产出，按六段稳定顺序组装既有命令变体。
///
/// 优先 `Gather` / `HarvestLumber` / `Train` / `Research` / `Build` /
/// `UpgradeTownHall`；v33 起波次 pass 不再发 `SpawnWave` 计数器，改由
/// `captain_plan` 的六级 ladder 计划经权威接缝驱动军队；`Cast` 由
/// `run_decision_pass` 末尾复用既有 `run_ai_casting` 单一接缝产出。
/// 所有命令都是内部命令（`arrival() == 0`），调用侧 MUST NOT 写回队列 /
/// 注入重放。
pub(super) fn decision_commands(
    defs: &FrozenDefinitions,
    frame: Frame,
    target: u8,
    view: &DecisionView,
) -> Vec<GameplayCommand> {
    let Some(difficulty) = defs.ai_difficulty() else {
        return Vec::new();
    };
    let Some(rule) = difficulty_rule(difficulty_code(difficulty)) else {
        return Vec::new();
    };
    // 四族策略按 census 的冻结角色登记派生真实族码精确查表，MUST NOT
    // 用席位号合成族码 / 名字 / rawcode 白名单分派（R1.2 / R12.7）。
    let Some(race_code) = census_race_code(&view.build_input.census, defs) else {
        return Vec::new();
    };
    let Some(profile) = race_profile(race_code) else {
        return Vec::new();
    };
    if !casting_pass_is_legality_first() {
        return Vec::new();
    }
    let mut commands = Vec::new();
    // 1–3 经济 pass：一次累积有序切片调度 + 维修 crew 优先占名额，
    // 按 `ECONOMY_PASSES` 稳定序（维修 → 采集切分 → 扩张）落既有命令面。
    push_economy(
        &mut commands,
        defs,
        rule,
        profile,
        view,
        frame,
        target,
        difficulty,
    );
    // 4 建造 / 训练 / 升级：四族真实族码的有序建造表经运行预算消费。
    push_build(&mut commands, defs, view, frame, target, difficulty);
    // 5 波次：整数帧波次时钟 + captain 四态机 + 六级 ladder 的纯函数
    // 决策计划（`captain_plan`）由 `run_decision_pass` 在同一 pass 位置
    // 落到权威接缝；此处不再产出任何 `SpawnWave` 计数器命令。
    // 6 施法：形状守卫已在本函数开头问过，命令由既有单一接缝产出。
    commands
}

/// 命令对应的稳定 pass 序号（回归判据用，不是权威校验的穷尽匹配）。
#[cfg(test)]
pub(super) fn pass_tag(kind: &GameplayCommandKind) -> u8 {
    match kind {
        GameplayCommandKind::Gather { .. } | GameplayCommandKind::HarvestLumber { .. } => 1,
        GameplayCommandKind::Train { .. }
        | GameplayCommandKind::Research { .. }
        | GameplayCommandKind::Build { .. }
        | GameplayCommandKind::UpgradeTownHall { .. }
        | GameplayCommandKind::LearnAbility { .. }
        | GameplayCommandKind::ReviveHero { .. } => 2,
        GameplayCommandKind::SpawnWave { .. } => 3,
        GameplayCommandKind::Cast { .. } => 4,
        _ => 0,
    }
}

/// 从既有权威态构造 owned 只读投影（不推进 RNG、不写任何权威字段）。
fn decision_view(sim: &RtsMatch, target: u8) -> DecisionView {
    let mut workers = Vec::new();
    let mut producers = Vec::new();
    let mut lumber_trees = Vec::new();
    let mut gold_mines = Vec::new();
    let mut damaged_buildings = Vec::new();
    let mut owned = Vec::new();
    let mut cells = BTreeSet::new();
    let mut heroes = Vec::new();
    let mut altars = Vec::new();
    let mut barracks = Vec::new();
    let mut under_construction = BTreeSet::new();
    // `sim.units` 是 `BTreeMap<EntityId, _>`，天然稳定 `EntityId` 顺序。
    for (&id, unit) in &sim.units {
        // 冻结定义层 `lumber_resources` 类别表区分树木 / 木材资源点。
        if unit.alive && sim.defs.is_lumber_resource(unit.def_id) {
            lumber_trees.push(id);
        }
        // 金矿目标：既有权威登记 + 冻结定义层类别（不是木材点、且为建筑角色）。
        let registered_mine = sim.melee_mechanisms.gold_mine_remaining.contains_key(&id)
            || sim.faction_mechanics.mines.contains_key(&id);
        if unit.alive
            && registered_mine
            && !sim.defs.is_lumber_resource(unit.def_id)
            && sim
                .defs
                .faction_role(unit.def_id)
                .is_some_and(|role| role.is_building)
        {
            gold_mines.push(id);
        }
        if !unit.alive || unit.owner != target {
            continue;
        }
        owned.push((id, unit.def_id));
        // 训练链只读投影：类别表 / 角色登记 / 生产选项表数据驱动，
        // 不按名字 / rawcode 分派、不新增任何权威运行态字段。
        if sim.defs.is_hero(unit.def_id) {
            if let Some(level) = unit.gameplay.hero.map(|hero| hero.level) {
                heroes.push((id, unit.def_id, level));
            }
        }
        if sim.defs.is_altar(unit.def_id) {
            altars.push((id, unit.def_id));
        } else if sim.defs.production_options().contains_key(&unit.def_id)
            && sim
                .defs
                .faction_role(unit.def_id)
                .is_some_and(|role| role.is_building)
            && !sim.defs.is_town_hall(unit.def_id)
        {
            barracks.push((id, unit.def_id));
        }
        // 建筑未完工 MUST NOT 产兵 / 复活：既有 `Train { is_building: true }`
        // 生产队列项与 v31 施工占位共用同一权威判据。
        if unit.gameplay.production.iter().any(|item| item.is_building) {
            under_construction.insert(id);
        }
        // 受损建筑判据来自权威 `hp` / `max_hp` 与冻结建筑角色，只读消费。
        if unit.hp < unit.max_hp
            && sim
                .defs
                .faction_role(unit.def_id)
                .is_some_and(|role| role.is_building)
        {
            damaged_buildings.push(id);
        }
        if !sim.is_actionable(id, target) {
            continue;
        }
        producers.push((id, unit.def_id));
        if unit.order == Order::Idle {
            workers.push((id, unit.def_id));
        }
        // 选址沿用 v31 建筑放置子 change 的权威判据，纯整数格、稳定序去重。
        if sim
            .defs
            .faction_role(unit.def_id)
            .is_some_and(|role| role.is_worker)
        {
            if let Some(cell) = sim.choose_building_cell(id) {
                cells.insert(cell);
            }
        }
    }
    let census = rebuild_census(&owned, &sim.defs);
    let budget = sim
        .gameplay
        .players
        .get(&target)
        .map(|economy| BuildBudget {
            gold: economy.gold,
            lumber: economy.lumber,
            supply_used: economy.supply_used,
            supply_cap: economy.supply_cap,
        })
        .unwrap_or_default();
    let town_hall_tier = sim
        .town_hall
        .tiers
        .iter()
        .find(|(id, _)| census.town_halls.iter().any(|(hall, _)| hall == *id))
        .map(|(_, &tier)| tier)
        .unwrap_or(TownHallTier::T1);
    DecisionView {
        workers,
        gold_mines,
        lumber_trees,
        damaged_buildings,
        // 既有权威态的只读键序：工人已在岗由唯一状态所有者登记，本模块不写。
        bound_gold_workers: sim
            .melee_mechanisms
            .gold_mine_workers
            .keys()
            .copied()
            .collect(),
        harvesting_workers: sim
            .gameplay
            .lumber_harvest
            .workers
            .keys()
            .copied()
            .collect(),
        wave_id: 1,
        captain: sim.captain_decision_view(target),
        build_input: BuildLoopInput {
            // 伞 change 第 7 项：研发 / tier 链只消费既有权威态的 owned
            // 键序投影，不新增权威字段 / 随机流 / 第二决策源。
            research: crate::ai_research_tier_rules::ResearchAdmission {
                completed: sim
                    .gameplay
                    .players
                    .get(&target)
                    .map(|economy| {
                        economy
                            .upgrades
                            .iter()
                            .filter(|entry| *entry.1)
                            .map(|(&def_id, _)| def_id)
                            .collect()
                    })
                    .unwrap_or_default(),
                in_progress: sim
                    .gameplay
                    .players
                    .get(&target)
                    .and_then(|economy| economy.research.map(|(def_id, _)| def_id)),
                town_halls: census.town_halls.clone(),
                town_hall_queue: sim.town_hall.queue.keys().copied().collect(),
            },
            census,
            budget,
            producers,
            cells: cells.into_iter().collect(),
            town_hall_tier,
        },
        training: TrainingView {
            heroes,
            altars,
            barracks,
            // 死亡登记按稳定 `EntityId` 键序，等级由登记里的英雄状态快照
            // 给出；复活真值仍由 `ReviveConstants` 在权威事务里结算。
            dead_heroes: sim
                .revive
                .deaths
                .iter()
                .filter(|(hero, record)| {
                    record.owner == target
                        && sim
                            .units
                            .get(*hero)
                            .is_some_and(|unit| !unit.alive && unit.owner == target)
                })
                .map(|(hero, record)| {
                    (
                        *hero,
                        record.gameplay.hero.map(|state| state.level).unwrap_or(1),
                    )
                })
                .collect(),
            queued_revives: sim.revive.queue.keys().copied().collect(),
            skill_points: sim.gameplay.abilities.hero_skill_points.clone(),
            learned: sim.gameplay.abilities.ability_levels.clone(),
            under_construction: {
                let mut ids = under_construction;
                ids.extend(
                    sim.gameplay
                        .building_placements
                        .active
                        .values()
                        .map(|placement| placement.worker),
                );
                ids
            },
        },
    }
}

/// `run_ai` 注入态的决策编排入口；返回是否接管本帧（未注入态返回 `false`）。
///
/// 逐条经 `validate_gameplay_command` + `apply_gameplay` 同一门，不入队、
/// 不注入重放；末尾复用 `run_ai_casting` 完成施法 pass。未登记档产出空命令
/// 且不回落中性档（显式失败、不静默降级）。
pub(super) fn run_decision_pass(sim: &mut RtsMatch, frame: Frame, target: u8) -> bool {
    if sim.defs.ai_difficulty().is_none() {
        return false;
    }
    let (commands, plan) = {
        let view = decision_view(sim, target);
        let commands = decision_commands(&sim.defs, frame, target, &view);
        // 波次 pass 仍处六段稳定顺序中的第 5 段位置，只把形状表
        // `SpawnWave` 计数器换成 captain 状态机 + ladder 的纯函数计划。
        let plan = sim
            .defs
            .ai_difficulty()
            .and_then(|difficulty| captain_plan(frame, difficulty, &view, &sim.defs));
        (commands, plan)
    };
    // 玩法命令逐条经同一 `validate_gameplay_command` + `apply_gameplay` 门；
    // captain 计划走既有内部接缝（与 `run_creep_ai` 同构），不入队、
    // 不注入重放，也不进联机 `CommandBatch` / 回放字节。
    for command in commands {
        if sim.validate_gameplay_command(&command).is_ok() {
            sim.apply_gameplay(command, frame);
        }
    }
    if let Some((step_code, ladder_target)) = plan {
        sim.apply_captain_plan(target, step_code, ladder_target);
    }
    sim.run_ai_casting(frame, target);
    true
}

#[cfg(test)]
#[path = "ai_decision_pass_tests.rs"]
mod tests;
