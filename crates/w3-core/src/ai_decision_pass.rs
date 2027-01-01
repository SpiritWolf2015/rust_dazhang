//! 三档 AI 决策的确定性编排（`sim_match` 子模块，外置以守单文件代码预算）。
//!
//! 形态①「冻结定义只读分派」的**唯一决策编排点**：只在
//! `FrozenDefinitions::ai_difficulty()` 为 `Some` 时按六段稳定顺序
//! （经济维修 → 采集切片 → 扩张 → 四族建造表 → 波次 → 施法）组装
//! 既有 `GameplayCommandKind` 变体的内部命令；施法 pass 复用既有
//! `sim_match_ai_casting.rs` / `run_ai_casting` 单一接缝，MUST NOT 新增第二套
//! 施法决策源 / 随机流（ADR 0002 §4 / R12.7 / K5 / K7 / K8）。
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
//! v32 注入态采集切片改发 `HarvestLumber`，权威往返态由唯一状态所有者
//! 在阶段 8 结算，本模块仍不写任何权威字段（ADR 0002 §5）。
//! 三档差异只由 `difficulty_rule` 与形状表的查表列体现，不写散落 if 链；
//! 形状数值真值 `[待核]` 按 ADR 0004 运行时读本机合法导出表注入。

use super::*;
use crate::ai_build_array_rules::{
    BuildBudget, BuildLoopInput, attack_period_frames, build_pass_due, census_race_code,
    rebuild_census, run_build_loop,
};
use crate::ai_captain_rules::{
    captain_rules, first_wave_frames, target_ladder, target_step, wave_gap_frames,
};
use crate::ai_casting_rules::{
    CAST_COMMAND_CARD_ORDER, CAST_DECISION_ORDER, CAST_PASSES, CastAdmission, CastGate,
    cast_admission,
};
use crate::ai_difficulty_rules::{AiDifficulty, difficulty_code, difficulty_rule};
use crate::ai_economy_rules::{
    ECONOMY_PASSES, EconomyPass, expansion_delay_frames, harvest_slices, repair_applies,
};
use crate::ai_insane_rules::{KnowledgeQuestion, deposit_bonus_numerator, knows_gate, privileges};
use crate::ai_race_profiles::race_profile;

/// 决策编排的 owned 只读世界投影（稳定 `EntityId` / `DefId` 序，不反写权威态）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct DecisionView {
    /// 目标席可操作且仍空闲的单位（稳定 `EntityId` 序）。
    pub idle: Vec<EntityId>,
    /// 冻结定义层判据筛出的树木 / 木材资源点（稳定 `EntityId` 序）。
    pub lumber_trees: Vec<EntityId>,
    /// 波次形状基址（合成中性形状）。
    pub wave_id: u32,
    /// 四族建造表消费的只读输入（含按单位类型重建的 census 与运行预算）。
    pub build_input: BuildLoopInput,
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

/// 合成形状族码映射：仅供经济采集切分的形状列使用（真值 `[待核]` 运行时注入）。
///
/// 建造表 MUST 用 `census_race_code` 的真实族码，不得复用本合成映射。
fn shaped_race_code(target: u8) -> u8 {
    target.saturating_sub(1) % 4 + 1
}

/// 内部命令统一构造：冻结帧 / 目标席 / 序号 0，到达序号保持 0（不入队）。
fn internal_command(frame: Frame, target: u8, kind: GameplayCommandKind) -> GameplayCommand {
    GameplayCommand::new(frame, target, 0, kind)
}

/// v32 采集切片：按稳定 `EntityId` 序游标把空闲工人派往真实树木资源点。
///
/// 资源点由 `decision_view` 依冻结定义层 `lumber_resources` 表筛出，
/// 选点按稳定序取模、不消费 RNG；无资源点时**不产出命令**（显式失败、
/// 不静默回落到 `Gather { mine: EntityId::NONE }` 旧中性形状）。
fn push_gather(
    commands: &mut Vec<GameplayCommand>,
    cursor: &mut usize,
    view: &DecisionView,
    frame: Frame,
    target: u8,
) {
    let Some(&unit) = view.idle.get(*cursor) else {
        return;
    };
    *cursor = cursor.saturating_add(1);
    if view.lumber_trees.is_empty() {
        return;
    }
    let tree = view.lumber_trees[*cursor % view.lumber_trees.len()];
    commands.push(internal_command(
        frame,
        target,
        GameplayCommandKind::HarvestLumber { worker: unit, tree },
    ));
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
    for kind in outcome.commands {
        commands.push(internal_command(frame, target, kind));
    }
}

/// 波次 pass：整数帧首波延迟 / 波间隔、captain 相位与六级 ladder 稳定短路。
fn push_wave(
    commands: &mut Vec<GameplayCommand>,
    view: &DecisionView,
    frame: Frame,
    target: u8,
    difficulty: AiDifficulty,
) {
    let Some(first) = first_wave_frames(difficulty) else {
        return;
    };
    if frame.value() < first || captain_rules(difficulty).next().is_none() {
        return;
    }
    let gap = wave_gap_frames(difficulty).unwrap_or(0);
    let period = if gap > 0 {
        u32::try_from(gap).unwrap_or_else(|_| attack_period_frames())
    } else {
        attack_period_frames()
    }
    .max(1);
    if frame.value() % u64::from(period) != 0 {
        return;
    }
    // INSANE 只读知识门放宽「是否有塔」一问后可选 `DenyExpansion` 阶梯；
    // 其余档走兜底主基地。门只读消费权威迷雾分槽，不反写 `RtsMatch`。
    let knowledge = privileges(difficulty).any(|privilege| {
        knows_gate(privilege)
            .is_some_and(|questions| questions.contains(&KnowledgeQuestion::ExpansionTowered))
    });
    let step = if knowledge {
        target_step(2)
    } else {
        target_ladder().last()
    };
    let Some(step) = step else {
        return;
    };
    commands.push(internal_command(
        frame,
        target,
        GameplayCommandKind::SpawnWave {
            id: view.wave_id.saturating_add(u32::from(step.code)),
            period,
        },
    ));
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
/// 优先 `Gather` / `Train` / `Research` / `Build` / `UpgradeTownHall`，波次用
/// 既有 `SpawnWave`；`Cast` 由 `run_decision_pass` 末尾复用既有
/// `run_ai_casting` 接缝产出。所有命令都是内部命令（`arrival() == 0`），
/// 调用侧 MUST NOT 写回队列 / 注入重放。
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
    let Some(profile) = race_profile(shaped_race_code(target)) else {
        return Vec::new();
    };
    if !casting_pass_is_legality_first() {
        return Vec::new();
    }
    let mut commands = Vec::new();
    let mut cursor = 0usize;
    // 1–3 经济 pass：`ECONOMY_PASSES` 稳定序（维修 → 采集切分 → 扩张）。
    for pass in ECONOMY_PASSES {
        match pass.pass {
            EconomyPass::Repair => {
                if repair_applies(difficulty) {
                    push_gather(&mut commands, &mut cursor, view, frame, target);
                }
            }
            EconomyPass::Harvest => {
                let capacity = deposit_bonus_numerator(rule);
                for _slice in
                    harvest_slices(rule).filter(|slice| profile.harvest_split.contains(&slice.code))
                {
                    for _ in 0..capacity {
                        push_gather(&mut commands, &mut cursor, view, frame, target);
                    }
                }
            }
            EconomyPass::Expansion => {
                if frame.value() >= expansion_delay_frames(rule) {
                    push_gather(&mut commands, &mut cursor, view, frame, target);
                }
            }
        }
    }
    // 4 建造 / 训练 / 升级：四族真实族码的有序建造表经运行预算消费。
    push_build(&mut commands, defs, view, frame, target, difficulty);
    // 5 波次：整数帧波次时钟 + 六级 ladder + INSANE 只读知识门。
    push_wave(&mut commands, view, frame, target, difficulty);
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
        | GameplayCommandKind::UpgradeTownHall { .. } => 2,
        GameplayCommandKind::SpawnWave { .. } => 3,
        GameplayCommandKind::Cast { .. } => 4,
        _ => 0,
    }
}

/// 从既有权威态构造 owned 只读投影（不推进 RNG、不写任何权威字段）。
fn decision_view(sim: &RtsMatch, target: u8) -> DecisionView {
    let mut idle = Vec::new();
    let mut producers = Vec::new();
    let mut lumber_trees = Vec::new();
    let mut owned = Vec::new();
    let mut cells = BTreeSet::new();
    // `sim.units` 是 `BTreeMap<EntityId, _>`，天然稳定 `EntityId` 顺序。
    for (&id, unit) in &sim.units {
        if unit.alive && sim.defs.is_lumber_resource(unit.def_id) {
            lumber_trees.push(id);
        }
        if !unit.alive || unit.owner != target {
            continue;
        }
        owned.push((id, unit.def_id));
        if !sim.is_actionable(id, target) {
            continue;
        }
        producers.push((id, unit.def_id));
        if unit.order == Order::Idle {
            idle.push(id);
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
        idle,
        lumber_trees,
        wave_id: 1,
        build_input: BuildLoopInput {
            census,
            budget,
            producers,
            cells: cells.into_iter().collect(),
            town_hall_tier,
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
    let commands = {
        let view = decision_view(sim, target);
        decision_commands(&sim.defs, frame, target, &view)
    };
    for command in commands {
        if sim.validate_gameplay_command(&command).is_ok() {
            sim.apply_gameplay(command, frame);
        }
    }
    sim.run_ai_casting(frame, target);
    true
}

#[cfg(test)]
#[path = "ai_decision_pass_tests.rs"]
mod tests;
