//! 建造 / 训练 / 升级决策的 build array 形状表（伞 change 子 change 3）。
//!
//! 只读对照（固定提交 `f66d2830`）：`openwar3/src/ai/aiPlayer.ts:641-727`
//! （`initBuildArray` / `setBuildRow` / `setBuildUpgr` 三类 row 汇入一个 push 口）、
//! `:860`（`runBuildLoop` 逐个消费）、`:1372-1394`（`placeStructure` / `produce` /
//! `research` 的 row → 命令分层）、`openwar3/src/ai/scriptAi.ts:948-964`
//! （`OneBuildLoop` 稳定顺序）、`openwar3/src/ai/human.ts:40-57,76-144`
//! （四族建造行与 newbie 门槛）。业务规则 `R12.7` / `R12.2` / `R1.1`。
//!
//! 本模块只登记编译期语义形状与纯函数判据：不复制 TypeScript 源文件、
//! 不新增权威运行态字段、不进 `compute_state_hash()` / `SNAPSHOT_VERSION`
//! 快照 / `first_difference()`，不 bump 三版本号（ADR 0001 / 0002 / 0004）。
//! **数值真值 `[待核]`，按 ADR 0004 运行时读本机合法导出表注入**，
//! 本表的行码 / 等级 / 守卫视作合成中性形状，不冻结进编译期玩法常量。

use crate::ai_difficulty_rules::{AiDifficulty, difficulty_code, difficulty_rule, script_guard};

/// build array 三类 row（对应上游 `SetBuildUnit` / `SetBuildUpgr` / `SetBuildExpand`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BuildKind {
    /// 生产 / 建造单位行。
    Unit,
    /// 科技升级行。
    Upgrade,
    /// 扩张行。
    Expand,
}

/// 一条建造形状记录：行码 → 语义列。
///
/// `rank` 是合成中性等级形状；`requires_script_guard` 为真的行受脚本守卫列
/// 门控（守卫档 MUST 拒绝），对应「塔 / 二三本生产 / 第二英雄需非 newbie」。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BuildOrderRule {
    /// 稳定行码（升序、无重复）。
    pub code: u8,
    /// row 类别。
    pub kind: BuildKind,
    /// 允许该行的最低难度（按难度码稳定比较）。
    pub min_difficulty: AiDifficulty,
    /// 该行是否受脚本守卫列门控。
    pub requires_script_guard: bool,
    /// 合成中性等级形状（真值 `[待核]`）。
    pub rank: u8,
}

/// 建造形状静态表（按行码稳定升序、无重复）。
///
/// 顺序对齐上游「维修 → 采集切分 → 填 array → 按 row 次序消费 → 技能点」
/// 中「按 row 次序消费」一段；本表只登记形状，消费由 `ai_decision_pass`
/// 编排后经既有 `validate_gameplay_command` + `apply_gameplay` 同一门落地。
pub const BUILD_ORDER_RULES: &[BuildOrderRule] = &[
    BuildOrderRule {
        code: 1,
        kind: BuildKind::Unit,
        min_difficulty: AiDifficulty::Newbie,
        requires_script_guard: false,
        rank: 1,
    },
    BuildOrderRule {
        code: 2,
        kind: BuildKind::Upgrade,
        min_difficulty: AiDifficulty::Newbie,
        requires_script_guard: false,
        rank: 1,
    },
    BuildOrderRule {
        code: 3,
        kind: BuildKind::Unit,
        min_difficulty: AiDifficulty::Newbie,
        requires_script_guard: true,
        rank: 1,
    },
    BuildOrderRule {
        code: 4,
        kind: BuildKind::Upgrade,
        min_difficulty: AiDifficulty::Normal,
        requires_script_guard: true,
        rank: 2,
    },
    BuildOrderRule {
        code: 5,
        kind: BuildKind::Unit,
        min_difficulty: AiDifficulty::Normal,
        requires_script_guard: true,
        rank: 2,
    },
    BuildOrderRule {
        code: 6,
        kind: BuildKind::Expand,
        min_difficulty: AiDifficulty::Normal,
        requires_script_guard: true,
        rank: 2,
    },
    BuildOrderRule {
        code: 7,
        kind: BuildKind::Unit,
        min_difficulty: AiDifficulty::Insane,
        requires_script_guard: true,
        rank: 3,
    },
    BuildOrderRule {
        code: 8,
        kind: BuildKind::Upgrade,
        min_difficulty: AiDifficulty::Insane,
        requires_script_guard: true,
        rank: 3,
    },
];

/// 精确查表：未知行码显式返回 `None`，不回落默认行。
pub fn build_order_rule(code: u8) -> Option<&'static BuildOrderRule> {
    BUILD_ORDER_RULES.iter().find(|rule| rule.code == code)
}

/// 按难度规则行过滤出该档可消费的建造行，保持表内稳定序。
///
/// 只查 `difficulty_rule` / `script_guard` 的冻结语义列，不写散落 if 链；
/// 未登记档产出空迭代（显式失败、不静默回落默认档）。
pub fn build_order_rules(
    difficulty: AiDifficulty,
) -> impl Iterator<Item = &'static BuildOrderRule> {
    BUILD_ORDER_RULES
        .iter()
        .filter(move |rule| allows_build_order(difficulty, *rule))
}

/// 建造行准入判据：难度码下限、升级等级上限与脚本守卫三重门槛。
///
/// newbie 只研 1 级（`max_upgrade_rank` 形状为 1），塔 / 二三本生产等
/// 受守卫列门控的行 MUST 被守卫档拒绝；`Normal` / `Insane` 走同一建造顺序，
/// 差异只由 `difficulty_rule` 的形状列表达，数值真值 `[待核]` 按 ADR 0004 运行时注入。
pub fn allows_build_order(difficulty: AiDifficulty, rule: &BuildOrderRule) -> bool {
    let Some(tier) = difficulty_rule(difficulty_code(difficulty)) else {
        return false;
    };
    let Some(guard) = script_guard(difficulty) else {
        return false;
    };
    difficulty_code(difficulty) >= difficulty_code(rule.min_difficulty)
        && rule.rank <= tier.max_upgrade_rank
        && !(rule.requires_script_guard && guard)
}

#[cfg(test)]
#[path = "ai_build_order_rules_tests.rs"]
mod tests;
