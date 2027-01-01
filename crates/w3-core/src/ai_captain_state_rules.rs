//! captain 四态机与六级 `pickTarget` 阶梯的纯函数规则（v33，子 change `ai-captain-and-waves`）。
//!
//! 只读对照（矩阵 T4 主参考，`openwar3` MIT，固定提交 `f66d2830`）：
//! `src/ai/index.ts:272-404`（`attackPass` / `tickIdle` / `pickTarget` 于 `:346`
//! 的单组状态机与六级短路阶梯）、`:155-157`（`captainHeld` 占名额）、
//! `:37-40`（`ATTACK_PERIOD` 秒周期）；`docs/melee-ai.md:189-205,246-263,509-522`
//! （阶梯语义与敌方扩张 / 塔的只读知识门）。矩阵 T2 对照
//! `rts_kernel_cs`（`edb8790`）`docs/MOVEMENT.md` / `docs/NAVIGATION.md` /
//! `docs/FRAMEWORK.md` 的编队落点 / 网格 A* / 帧阶段与只读视图契约；其
//! `double` 路线与「不承诺跨平台确定性」不采用（ADR 0002）。矩阵 T1 对照
//! `vera20k`（`305ea3a75`）`src/net/` 的全状态哈希 / 帧编排，本项目仍以
//! ADR 0002 / ADR 0005 为准。业务规则 `R12.7` / `R12.2` / `R1.4` / `R10.5` / `S1`，
//! 阶梯结论只作本项目设计取舍、`[取舍]`，不得当作 WC3 业务规则事实来源。
//!
//! 本模块只登记编译期语义形状与纯函数判据：全部整数帧、稳定
//! `PlayerId` / `EntityId` / `DefId` 序，无 `f32` / `f64`、无墙钟、无
//! `HashMap` 迭代序、不消费随机流、不新增权威运行态字段，也不进
//! `compute_state_hash()` / 快照 / `first_difference()`（后者由
//! [`crate::ai_captain_state::CaptainState`] 单独承担）。上游浮点秒周期
//! 一律换算成冻结 30 Hz 整数帧；数值真值 `[待核]` 按 ADR 0004 运行时注入。

use crate::ai_build_array_rules::attack_period_frames;
use crate::ai_captain_rules::{
    TargetLadder, TargetStep, first_wave_frames, target_ladder, target_step, wave_gap_frames,
};
use crate::ai_difficulty_rules::AiDifficulty;
use crate::ai_insane_rules::{InsanePrivilege, KnowledgeQuestion, knows_gate, privileges};
use crate::entity::EntityId;
use crate::gameplay::{DefId, FrozenDefinitions};

/// 六级 `pickTarget` 短路阶梯的层数（末项 `BaseFallback` 只作兜底、不参与六层）。
pub const CAPTAIN_LADDER_LEVELS: usize = 6;

/// captain 四态机的稳定相位序列（顺序即优先级，MUST NOT 动态重排）。
pub const CAPTAIN_PHASES: &[CaptainPhase] = &[
    CaptainPhase::Held,
    CaptainPhase::Assemble,
    CaptainPhase::Attack,
    CaptainPhase::Retreat,
];

/// captain 四态（按 `openwar3` 语义用 Rust 重写，离散值显式编码）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CaptainPhase {
    /// 待机 / `captainHeld`：名额被 captain 占用，不发军队订单。
    #[default]
    Held,
    /// 编组：按稳定 `EntityId` 序分配编队落点并出动。
    Assemble,
    /// 进攻：按六级 ladder 目标追击 / 攻击。
    Attack,
    /// 撤退 / 归巢：`tickIdle` 复原语义。
    Retreat,
}

impl CaptainPhase {
    /// 稳定单字节编码，不依赖枚举内存布局。
    pub const fn code(self) -> u8 {
        match self {
            CaptainPhase::Held => 1,
            CaptainPhase::Assemble => 2,
            CaptainPhase::Attack => 3,
            CaptainPhase::Retreat => 4,
        }
    }

    /// 由稳定字节码还原；未知码显式返回 `None`。
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            1 => Some(CaptainPhase::Held),
            2 => Some(CaptainPhase::Assemble),
            3 => Some(CaptainPhase::Attack),
            4 => Some(CaptainPhase::Retreat),
            _ => None,
        }
    }
}

/// 一条相位时钟形状：相位 → 攻击周期整数帧的分母（`[待核]` 合成形状）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PhaseClockRule {
    /// 稳定码（升序、无重复）。
    pub code: u8,
    /// 相位。
    pub phase: CaptainPhase,
    /// 攻击周期整数帧的整除分母（非 0）。
    pub divisor: u64,
}

/// 相位时钟静态表：全部由冻结 30 Hz 攻击周期整数帧整除派生，不读墙钟。
pub const CAPTAIN_PHASE_CLOCKS: &[PhaseClockRule] = &[
    PhaseClockRule {
        code: 1,
        phase: CaptainPhase::Held,
        divisor: 1,
    },
    PhaseClockRule {
        code: 2,
        phase: CaptainPhase::Assemble,
        divisor: 6,
    },
    PhaseClockRule {
        code: 3,
        phase: CaptainPhase::Attack,
        divisor: 2,
    },
    PhaseClockRule {
        code: 4,
        phase: CaptainPhase::Retreat,
        divisor: 3,
    },
];

/// 精确查表：未知相位码显式返回 `None`。
pub fn phase_clock(code: u8) -> Option<&'static PhaseClockRule> {
    CAPTAIN_PHASE_CLOCKS.iter().find(|rule| rule.code == code)
}

/// 相位的整数帧时钟（由 30 Hz 攻击周期整除派生，下限 1 帧）。
pub fn phase_frames(phase: CaptainPhase) -> u64 {
    let period = u64::from(attack_period_frames().max(1));
    let divisor = CAPTAIN_PHASE_CLOCKS
        .iter()
        .find(|rule| rule.phase == phase)
        .map(|rule| rule.divisor.max(1))
        .unwrap_or(1);
    (period / divisor).max(1)
}

/// 波次决策是否在本整数帧到期：上游浮点秒周期只以冻结 30 Hz 整数帧表达。
///
/// 首波延迟 / 波间隔由 `ai_captain_rules` 查 `FrozenDefinitions` 的冻结真值
/// （注入优先、未注入取合成中性占位），零间隔档用攻击周期整数帧；未登记档
/// 显式返回 `false`，不静默回落默认档（ADR 0004）。
pub fn captain_wave_due(frame: u64, difficulty: AiDifficulty, defs: &FrozenDefinitions) -> bool {
    let Some(first) = first_wave_frames(defs, difficulty) else {
        return false;
    };
    if frame < first {
        return false;
    }
    let gap = wave_gap_frames(defs, difficulty).unwrap_or(0);
    let period = if gap > 0 {
        gap
    } else {
        u64::from(attack_period_frames())
    }
    .max(1);
    (frame - first) % period == 0
}

/// 四态机的纯函数迁移：只消费稳定布尔判据，不写任何权威状态。
pub fn next_phase(
    current: CaptainPhase,
    has_members: bool,
    target_alive: bool,
    retreat_required: bool,
) -> CaptainPhase {
    match current {
        CaptainPhase::Held => {
            if has_members {
                CaptainPhase::Assemble
            } else {
                CaptainPhase::Held
            }
        }
        CaptainPhase::Assemble => {
            if has_members && target_alive {
                CaptainPhase::Attack
            } else {
                CaptainPhase::Retreat
            }
        }
        CaptainPhase::Attack => {
            if retreat_required || !has_members || !target_alive {
                CaptainPhase::Retreat
            } else {
                CaptainPhase::Attack
            }
        }
        CaptainPhase::Retreat => CaptainPhase::Held,
    }
}

/// 六级 ladder 的只读知识门输入（全为布尔 / 整数语义，不含权威状态引用）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct LadderKnowledge {
    /// `bypassFog` 是否放宽「敌方扩张是否可见 / 是否有塔」两问（R10.5）。
    pub bypass_fog: bool,
    /// 是否有攻城 / 空军单位。
    pub siege_or_air: bool,
    /// 是否为白天（来自既有权威昼夜相位）。
    pub daylight: bool,
    /// 英雄是否需要经验（清己方扩张 / 需要经验层）。
    pub hero_needs_exp: bool,
    /// 英雄等级是否落在野怪营地窗口内。
    pub hero_level_window: bool,
}

/// `bypassFog` 只读知识门：只经 `privileges` + `knows_gate` 精确查表命中 `Insane`。
///
/// 结论只作基于 `R10.5` 权威迷雾分槽的只读判据（该分槽由唯一状态所有者在
/// `sim_match_captain.rs` 只读消费），MUST NOT 反写迷雾权威态或另立第二套网格。
pub fn bypass_fog_admits(difficulty: AiDifficulty, question: KnowledgeQuestion) -> bool {
    privileges(difficulty).any(|privilege| {
        knows_gate(privilege).is_some_and(|questions| questions.contains(&question))
    }) && knows_gate(InsanePrivilege::BypassFog)
        .is_some_and(|questions| questions.contains(&question))
}

/// 单个 ladder 候选目标（稳定 `PlayerId` / `EntityId` / `DefId` 序的 owned 投影）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LadderCandidate {
    /// 目标所属席位（中立野怪营地用中立哨兵席位）。
    pub player: u8,
    /// 目标实体。
    pub entity: EntityId,
    /// 冻结定义 ID（类别判据由定义层给出，不用名字 / rawcode 白名单）。
    pub def_id: DefId,
    /// 野怪营地 id（非营地候选为 0）。
    pub camp: u32,
    /// 该目标在己方 `R10.5` 权威迷雾分槽中当前可见。
    pub visible: bool,
    /// 该扩张是否有塔（知识门第二问）。
    pub tower_protected: bool,
}

/// 稳定候选序：`PlayerId` → `EntityId` → `DefId` → 营地 id，显式排序不留迭代序隐患。
pub fn stable_candidates(mut input: Vec<LadderCandidate>) -> Vec<LadderCandidate> {
    input.sort_by_key(|candidate| {
        (
            candidate.player,
            candidate.entity.value(),
            candidate.def_id,
            candidate.camp,
        )
    });
    input
}

/// 六级阶梯 + 兜底项的 owned 候选桶（每个桶 MUST 已按稳定序排列）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct LadderBuckets {
    /// 清己方扩张 / 需要经验。
    pub needs_exp: Vec<LadderCandidate>,
    /// 拒敌扩张。
    pub deny_expansion: Vec<LadderCandidate>,
    /// 有攻城且白天或有空军则打主基地。
    pub base_assault: Vec<LadderCandidate>,
    /// 等级窗口内野怪营地。
    pub creep_window: Vec<LadderCandidate>,
    /// 主要野怪营地。
    pub major_camp: Vec<LadderCandidate>,
    /// 次要野怪营地。
    pub small_camp: Vec<LadderCandidate>,
    /// 兜底敌方主基地（只作阶梯未命中时的末项）。
    pub base_fallback: Vec<LadderCandidate>,
}

impl LadderBuckets {
    /// 按阶梯标签精确取候选桶（无默认放行）。
    pub fn bucket(&self, ladder: TargetLadder) -> &[LadderCandidate] {
        match ladder {
            TargetLadder::NeedsExp => &self.needs_exp,
            TargetLadder::DenyExpansion => &self.deny_expansion,
            TargetLadder::BaseAssault => &self.base_assault,
            TargetLadder::CreepWindow => &self.creep_window,
            TargetLadder::MajorCamp => &self.major_camp,
            TargetLadder::SmallCamp => &self.small_camp,
            TargetLadder::BaseFallback => &self.base_fallback,
        }
    }
}

/// ladder 的一次短路选择结果（稳定阶梯码 + 稳定候选）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TargetPick {
    /// 命中的稳定阶梯码（与 `TargetStep::code` 同源）。
    pub step_code: u8,
    /// 命中的阶梯标签。
    pub ladder: TargetLadder,
    /// 按稳定序选出的首个候选。
    pub candidate: LadderCandidate,
}

/// 单层的短路放行判据（按 `TARGET_LADDER` 稳定序逐层求值）。
pub fn step_admitted(step: &TargetStep, knowledge: &LadderKnowledge) -> bool {
    match step.ladder {
        TargetLadder::NeedsExp => knowledge.hero_needs_exp,
        TargetLadder::DenyExpansion => true,
        TargetLadder::BaseAssault => knowledge.siege_or_air || knowledge.daylight,
        TargetLadder::CreepWindow => knowledge.hero_level_window,
        TargetLadder::MajorCamp | TargetLadder::SmallCamp => true,
        TargetLadder::BaseFallback => false,
    }
}

/// 候选的只读知识门：只放宽两问，不反写 `R10.5` 权威迷雾分槽。
///
/// [取舍] 野怪营地候选在 `captain_decision_view` 复用同一判据，`visible`
/// 由决策目标席位的权威分槽只读给出；营地候选 `tower_protected` 恒
/// `false`，故只消费「是否可见」一问。`bypass_fog` 只放宽知识判据，
/// MUST NOT 改写分槽 / 另立第二套网格。
pub fn expansion_is_known(candidate: &LadderCandidate, knowledge: &LadderKnowledge) -> bool {
    // 只有 `bypassFog` 能读到「该扩张是否有塔」一问；读到塔则不强攻。
    if candidate.tower_protected && knowledge.bypass_fog {
        return false;
    }
    // 「敌方扩张是否可见」一问同样只由 `bypassFog` 放宽。
    candidate.visible || knowledge.bypass_fog
}

/// 六级 `pickTarget` ladder：按稳定序短路选目标，末项兜底敌方主基地。
///
/// 候选必须先经 [`stable_candidates`] 排成稳定序；六层全部未命中才取
/// `BaseFallback`，显式返回 `None` 而不静默挑第一个实体（ADR 0002 §3）。
pub fn pick_target(buckets: &LadderBuckets, knowledge: &LadderKnowledge) -> Option<TargetPick> {
    for step in target_ladder().iter().take(CAPTAIN_LADDER_LEVELS) {
        if !step_admitted(step, knowledge) {
            continue;
        }
        for &candidate in buckets.bucket(step.ladder) {
            if step.ladder == TargetLadder::DenyExpansion
                && !expansion_is_known(&candidate, knowledge)
            {
                continue;
            }
            return Some(TargetPick {
                step_code: step.code,
                ladder: step.ladder,
                candidate,
            });
        }
    }
    let fallback = target_step(7)?;
    buckets
        .bucket(fallback.ladder)
        .first()
        .map(|&candidate| TargetPick {
            step_code: fallback.code,
            ladder: fallback.ladder,
            candidate,
        })
}

#[cfg(test)]
#[path = "ai_captain_state_rules_tests.rs"]
mod tests;
