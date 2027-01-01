//! 三档难度的「脚本守卫 + 只读引擎特权」分层分账与冻结真值只读投影。
//!
//! 只读对照（`openwar3` MIT，固定提交 `f66d2830`，用 Rust 重写等价逻辑、
//! 不复制 TypeScript 源文件）：K1 `docs/melee-ai.md:221-266`（Easy 全在
//! SCRIPT、Insane 全在 ENGINE、Normal 皆无）、`src/ai/aiPlayer.ts:334,352,726`
//! （`difficulty` / `bypassFog` / easy 只研 1 级）；K2 `src/ai/human.ts:137-207`
//! / `orc.ts:165-211` / `elf.ts:183-217` / `undead.ts:150-180` 与
//! `src/ai/index.ts:60-65,72-77`（`SCRIPTS` / `AI_SCRIPT_RACES` 四族经典策略）；K3
//! `src/ai/plus/profile.ts:20-22` / `docs/melee-ai.md:509-522`
//! （Computer+ 原创数值只作工程手法对照）；K4 `WC3-MELEE-RULES.md:59,231`
//! 与 `openspec/specs/authoritative-fog-of-war/spec.md`（`R10.5` 迷雾分槽）。
//! 业务规则 `R12.7` / `R12.2` / `R10.5` / `R4.1` / `S1`。
//!
//! 本模块只登记编译期语义分类 + 纯函数只读判据：全部整数帧、稳定
//! `PlayerId` / `EntityId` / `DefId` 序，无 `f32` / `f64`、无墙钟、无
//! `HashMap` 迭代序；不写 `RtsMatch`、不新增权威运行态字段 / 随机流 /
//! 帧阶段 / 命令变体 / 第二决策源，不进 `compute_state_hash()` /
//! 快照 / `first_difference()`、不 bump 三版本号（ADR 0001 / 0002 / 0004）。
//! 倍率与波次帧 `[待核]` 按 ADR 0004 运行时读本机合法导出表注入，
//! MUST NOT 冻结进编译期玩法常量、MUST NOT 用 `PlusProfile` 数值冒充经典真值。

use crate::ai_build_array_rules::build_array_rows;
use crate::ai_captain_rules::first_wave_frames;
use crate::ai_difficulty_rules::{
    AiDifficulty, difficulty_code, difficulty_rule, engine_privilege, script_guard,
};
use crate::ai_insane_rules::{InsanePrivilege, deposit_bonus_numerator, privileges};
use crate::ai_race_profiles::race_profile;
use crate::gameplay::{DefId, FrozenDefinitions, GameplayCommandKind};

/// 难度差异所属层（K1 的「Easy 全在 SCRIPT、Insane 全在 ENGINE、Normal 皆无」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DifficultyLayer {
    /// Easy：差异全部由脚本守卫表达。
    ScriptGuard,
    /// Insane：差异全部由只读引擎特权表达。
    EnginePrivilege,
    /// Normal：两者皆无的中间基准档。
    Neutral,
}

/// 精确分账：只查 `script_guard` / `engine_privilege` 的冻结语义列，
/// 不写散落 if 链；未登记档显式返回 `None`，不静默回落默认档。
pub fn difficulty_layer(difficulty: AiDifficulty) -> Option<DifficultyLayer> {
    let code = difficulty_code(difficulty);
    if difficulty_rule(code).is_none() {
        return None;
    }
    match (script_guard(difficulty), engine_privilege(difficulty)) {
        (Some(true), Some(false)) => Some(DifficultyLayer::ScriptGuard),
        (Some(false), Some(true)) => Some(DifficultyLayer::EnginePrivilege),
        (Some(false), Some(false)) => Some(DifficultyLayer::Neutral),
        _ => None,
    }
}

/// 脚本守卫层门控的两类玩法能力（塔 / 二英雄，Easy MUST 跳过）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GuardedCapability {
    /// 塔一类防御建筑（由冻结定义层数据驱动，不用名字 / rawcode 白名单）。
    Tower,
    /// 第二英雄（守卫档只允许首个英雄训练命令）。
    SecondHero,
}

/// 一条脚本守卫能力记录：稳定码 → 能力 → 守卫档是否放行。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ScriptGuardRule {
    /// 稳定码（升序、无重复）。
    pub code: u8,
    /// 门控能力。
    pub capability: GuardedCapability,
    /// 守卫档（Easy）是否放行（两项均为 `false`）。
    pub easy_allowed: bool,
}

/// 脚本守卫能力静态表：Easy 跳过塔与二英雄，Normal / Insane 皆无守卫。
pub const SCRIPT_GUARD_RULES: &[ScriptGuardRule] = &[
    ScriptGuardRule {
        code: 1,
        capability: GuardedCapability::Tower,
        easy_allowed: false,
    },
    ScriptGuardRule {
        code: 2,
        capability: GuardedCapability::SecondHero,
        easy_allowed: false,
    },
];

/// 精确查表：未知能力码显式返回 `None`。
pub fn script_guard_rule(code: u8) -> Option<&'static ScriptGuardRule> {
    SCRIPT_GUARD_RULES.iter().find(|rule| rule.code == code)
}

/// 能力门：只有脚本守卫层按表收窄，引擎特权层与中间档不收窄；
/// 未登记难度显式返回 `false`（不静默授予能力）。
pub fn capability_allowed(difficulty: AiDifficulty, capability: GuardedCapability) -> bool {
    let Some(row) = SCRIPT_GUARD_RULES
        .iter()
        .find(|rule| rule.capability == capability)
    else {
        return false;
    };
    match difficulty_layer(difficulty) {
        Some(DifficultyLayer::ScriptGuard) => row.easy_allowed,
        Some(DifficultyLayer::EnginePrivilege) | Some(DifficultyLayer::Neutral) => true,
        None => false,
    }
}

/// 只读冻结真值投影：三档可观测差异的六项语义列（诊断 / 回归判据，
/// 不进权威状态）。倍率 / 首波帧均查 [`FrozenDefinitions`] 的注入真值，
/// 建造表长度与升级上限查语义表，塔 / 二英雄查脚本守卫能力门。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct DifficultyObservables {
    /// 四族真实族码下的建造表行数。
    pub build_table_len: usize,
    /// 升级上限（Easy 只升 1 级）。
    pub upgrade_cap: u8,
    /// 是否允许塔。
    pub towers_allowed: bool,
    /// 是否允许二英雄。
    pub second_hero_allowed: bool,
    /// 首波延迟整数帧（注入真值优先）。
    pub first_wave_frame: u64,
    /// DEPOSIT 端一次性入账倍率分子（注入真值优先、只授权 Insane）。
    pub deposit_numerator: u32,
}

/// 按席位真实族码与冻结定义精确投影三档差异；未知族码 / 未登记档
/// 显式返回 `None`，不靠席位号合成族码、不回落默认族。
pub fn difficulty_observables(
    defs: &FrozenDefinitions,
    race_code: u8,
    difficulty: AiDifficulty,
) -> Option<DifficultyObservables> {
    let rule = difficulty_rule(difficulty_code(difficulty))?;
    race_profile(race_code)?;
    Some(DifficultyObservables {
        build_table_len: build_array_rows(race_code, difficulty).len(),
        upgrade_cap: rule.max_upgrade_rank,
        towers_allowed: capability_allowed(difficulty, GuardedCapability::Tower),
        second_hero_allowed: capability_allowed(difficulty, GuardedCapability::SecondHero),
        first_wave_frame: first_wave_frames(defs, difficulty).unwrap_or(0),
        deposit_numerator: deposit_bonus_numerator(defs, difficulty),
    })
}

/// 该档是否享有只读引擎特权（经 `privileges` 精确查表，不写散落 if 链）。
pub fn engine_privilege_admits(difficulty: AiDifficulty, privilege: InsanePrivilege) -> bool {
    privileges(difficulty).any(|item| item == privilege)
}

/// 冻结定义层数据驱动的塔判据：建筑角色 + 速度为 0 + 有攻击伤害，
/// 排除主城 / 祭坛专属类别；MUST NOT 用名字 / rawcode / `DefId` 白名单。
fn is_tower_def(defs: &FrozenDefinitions, def_id: DefId) -> bool {
    let building = defs
        .faction_role(def_id)
        .is_some_and(|role| role.is_building);
    let armed_static = defs
        .units()
        .get(&def_id)
        .is_some_and(|unit| unit.speed_raw == 0 && unit.damage > 0);
    building
        && armed_static
        && !defs.is_town_hall(def_id)
        && !defs.is_altar(def_id)
        && !defs.is_lumber_resource(def_id)
}

/// 该命令是否为「塔」放置命令（只读消费，不产出命令）。
pub fn is_tower_build(defs: &FrozenDefinitions, kind: GameplayCommandKind) -> bool {
    matches!(kind, GameplayCommandKind::Build { unit_def, .. } if is_tower_def(defs, unit_def))
}

/// 该命令是否为英雄训练命令（类别表驱动，非名字白名单）。
pub fn is_hero_train(defs: &FrozenDefinitions, kind: GameplayCommandKind) -> bool {
    matches!(kind, GameplayCommandKind::Train { unit_def, .. } if defs.is_hero(unit_def))
}

/// 建造 / 训练尾段的能力门过滤：Easy 跳过塔与二英雄，其余档原样放行。
///
/// 只按稳定序消费既有 `GameplayCommandKind`，不重排 / 不新增命令变体 /
/// 不写权威状态；「二英雄」以本 pass 内已产出的首个英雄训练命令为界，
/// 与既有 `hero_training_commands` 的祭坛完工判据同源。
pub fn filter_guarded_commands(
    defs: &FrozenDefinitions,
    difficulty: AiDifficulty,
    commands: Vec<GameplayCommandKind>,
) -> Vec<GameplayCommandKind> {
    let towers = capability_allowed(difficulty, GuardedCapability::Tower);
    let second_hero = capability_allowed(difficulty, GuardedCapability::SecondHero);
    let mut heroes = 0usize;
    let mut filtered = Vec::new();
    for kind in commands {
        if !towers && is_tower_build(defs, kind) {
            continue;
        }
        if is_hero_train(defs, kind) {
            if !second_hero && heroes > 0 {
                continue;
            }
            heroes = heroes.saturating_add(1);
        }
        filtered.push(kind);
    }
    filtered
}
