//! 近战 AI 三档难度的确定性语义表（按 `openwar3` 固定提交 `f66d2830` 承接，伞 change 总纲 §2.1）。
//!
//! 只读对照：`openwar3/src/ai/ids.ts:383-385`（`MELEE_NEWBIE=1` / `MELEE_NORMAL=2` /
//! `MELEE_INSANE=3`，对应 WC3 `common.ai` 的 `MeleeDifficulty()` 与 GlobalStrings.fdf 的
//! COMPUTER_NEWBIE / NORMAL / INSANE）、`docs/melee-ai.md:221-266`（「The difficulty spread」：
//! Easy 全在脚本守卫、Insane 全在引擎特权、Normal 两者皆无）、
//! `src/ai/aiPlayer.ts:723-727`（easy 只研 1 级）、`:331-352,376-425`（`bypassFog` / `knows` 门）、
//! `src/ai/index.ts:37-40,366-369`（`NEWBIE_FIRST_WAVE_DELAY=240` / `NEWBIE_WAVE_GAP=60`、
//! 扩张耐心 `NEWBIE ? 3 : allies && NORMAL ? 1 : 0`）、
//! `src/ai/ids.ts:387-402`（`INSANE_HARVEST_FACTOR=2`，自述社区经验值）。
//!
//! 本模块只登记编译期语义分类与纯函数判据：不复制 TypeScript 源文件、
//! 不新增权威运行态字段、不进 `compute_state_hash()` / 由 `SNAPSHOT_VERSION` 定义的快照 /
//! `first_difference()`，不 bump 三版本号，也不改 `run_ai` 既有中性回落路径
//! （ADR 0001 / 0002 / 0004）。业务规则 `R12.7` / `R12.2` / `R12.4`。

/// 新手难度码（与上游 `MELEE_NEWBIE` 同值）。
pub const MELEE_NEWBIE: u8 = 1;
/// 普通难度码（与上游 `MELEE_NORMAL` 同值）。
pub const MELEE_NORMAL: u8 = 2;
/// 疯狂难度码（与上游 `MELEE_INSANE` 同值）。
pub const MELEE_INSANE: u8 = 3;

/// 近战 AI 三档难度；`#[repr(u8)]` 判别式与上游难度码同值。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum AiDifficulty {
    /// 新手：差异全部由脚本守卫表达。
    Newbie = MELEE_NEWBIE,
    /// 普通：既无脚本守卫也无引擎特权，是中间基准档。
    Normal = MELEE_NORMAL,
    /// 疯狂：差异全部由引擎特权表达。
    Insane = MELEE_INSANE,
}

/// 一条难度语义记录：难度码 → 语义列。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DifficultyRule {
    /// 难度码（与上游 `MELEE_*` 常量同值）。
    pub code: u8,
    /// 难度枚举。
    pub difficulty: AiDifficulty,
    /// 语义标签（上游 GlobalStrings.fdf 键名），只作对照与诊断，不进权威状态。
    pub label: &'static str,
    /// 该档差异是否全部由脚本守卫表达（Easy 全在脚本）。
    pub script_guard: bool,
    /// 该档差异是否全部由引擎特权表达（Insane 全在引擎）。
    pub engine_privilege: bool,
    /// 升级上限（合成中性形状，真值 `[待核]`）。
    pub max_upgrade_rank: u8,
    /// 首波延迟整数帧（合成中性形状，真值 `[待核]`）。
    pub first_wave_delay_frames: u64,
    /// 波间隔整数帧（合成中性形状，真值 `[待核]`）。
    pub wave_gap_frames: u64,
    /// 扩张耐心次数（合成中性形状，真值 `[待核]`）。
    pub expansion_patience: u8,
    /// 采集倍率分子（合成中性形状，真值 `[待核]`）。
    pub harvest_factor_numerator: u32,
}

// 合成中性形状的帧换算口径：30 Hz 冻结整数帧（ADR 0002 §2），只用于回归夹具。
const SHAPED_LOGIC_FPS: u64 = 30;
const NEWBIE_FIRST_WAVE_DELAY_FRAMES: u64 = 240 * SHAPED_LOGIC_FPS;
const NEWBIE_WAVE_GAP_FRAMES: u64 = 60 * SHAPED_LOGIC_FPS;

/// 三档难度语义静态表（按 `code` 稳定升序、无重复）。
///
/// 数值列为**合成中性形状**：升级上限 `1/2/3`、扩张耐心 `3/1/0`、
/// 采集倍率分子 `1/1/2`；newbie 首波 240 秒 / 波间隔 60 秒按冻结的 30 Hz
/// 换算成 `7200` / `1800` 整数帧，非 newbie 档的延迟 / 间隔用 `0` 帧中性占位。
/// 数值真值 `[待核]`，按 ADR 0004 运行时读本机合法导出表注入，
/// **不冻结进编译期玩法常量**；本表只供查表、语义分层与回归夹具使用，
/// 不进权威状态 / 状态哈希 / 快照 / `first_difference()`。
pub const DIFFICULTY_RULES: &[DifficultyRule] = &[
    DifficultyRule {
        code: MELEE_NEWBIE,
        difficulty: AiDifficulty::Newbie,
        label: "COMPUTER_NEWBIE",
        script_guard: true,
        engine_privilege: false,
        max_upgrade_rank: 1,
        first_wave_delay_frames: NEWBIE_FIRST_WAVE_DELAY_FRAMES,
        wave_gap_frames: NEWBIE_WAVE_GAP_FRAMES,
        expansion_patience: 3,
        harvest_factor_numerator: 1,
    },
    DifficultyRule {
        code: MELEE_NORMAL,
        difficulty: AiDifficulty::Normal,
        label: "COMPUTER_NORMAL",
        script_guard: false,
        engine_privilege: false,
        max_upgrade_rank: 2,
        first_wave_delay_frames: 0,
        wave_gap_frames: 0,
        expansion_patience: 1,
        harvest_factor_numerator: 1,
    },
    DifficultyRule {
        code: MELEE_INSANE,
        difficulty: AiDifficulty::Insane,
        label: "COMPUTER_INSANE",
        script_guard: false,
        engine_privilege: true,
        max_upgrade_rank: 3,
        first_wave_delay_frames: 0,
        wave_gap_frames: 0,
        expansion_patience: 0,
        harvest_factor_numerator: 2,
    },
];

/// 精确查表：按难度码返回唯一规则行；未知码返回 `None`，不回落默认档。
pub fn difficulty_rule(code: u8) -> Option<&'static DifficultyRule> {
    DIFFICULTY_RULES.iter().find(|rule| rule.code == code)
}

/// 难度枚举 → 难度码；`#[repr(u8)]` 判别式即上游难度码，无运行时分支。
pub fn difficulty_code(difficulty: AiDifficulty) -> u8 {
    difficulty as u8
}

/// 该档差异是否由脚本守卫表达；经 `difficulty_rule` 查表，不写散落 if 链。
///
/// 未登记档显式返回 `None`（显式失败、不静默降级、不授予特权）。
pub fn script_guard(difficulty: AiDifficulty) -> Option<bool> {
    difficulty_rule(difficulty_code(difficulty)).map(|rule| rule.script_guard)
}

/// 该档差异是否由引擎特权表达；经 `difficulty_rule` 查表，不写散落 if 链。
///
/// 未登记档显式返回 `None`（显式失败、不静默降级、不授予特权）。
pub fn engine_privilege(difficulty: AiDifficulty) -> Option<bool> {
    difficulty_rule(difficulty_code(difficulty)).map(|rule| rule.engine_privilege)
}

#[cfg(test)]
#[path = "ai_difficulty_rules_tests.rs"]
mod tests;
