//! AI 施法决策分层与友敌池（按 `openwar3` 固定提交 `f66d2830` 承接，伞 change 总纲 §2.3）。
//!
//! 只读对照：`openwar3/src/ai/casting.ts:605,613,618`（`tryCast` / 决策分层 / 独立 pass 时钟）、`:681,691,715-731`（`pickTarget` 友敌池 / `score`）、`src/ai/plus/casting.ts:46-70,1228`（ROLE 优先级）。
//! 本模块只登记编译期形状分类与纯函数判据，**code 键为本项目回归夹具的代表键**
//! （`[取舍]`，非上游语义真值一一对应），不复制 TypeScript 源文件、
//! 不新增权威运行态字段、不冻结数值真值（ADR 0001 / 0004）。

use crate::ability_semantics::code_id;
use crate::gameplay::DefId;

/// 决策相位 / 可用性门 / 友敌池静态表的形状枚举。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AiCastPhase {
    CardOrder,
    DeliberateGate,
    PickTarget,
    Score,
    Commit,
}

/// 一条形状记录：code 分派键 → 形状。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CodeShape {
    pub code: DefId,
    pub shape: AiCastPhase,
}

/// 决策相位 / 可用性门 / 友敌池静态表（按 code 字面量稳定序、无重复）。
pub const AI_CAST_PHASES: &[CodeShape] = &[
    CodeShape {
        code: code_id("AAns"),
        shape: AiCastPhase::CardOrder,
    },
    CodeShape {
        code: code_id("ACbf"),
        shape: AiCastPhase::DeliberateGate,
    },
    CodeShape {
        code: code_id("ANbf"),
        shape: AiCastPhase::PickTarget,
    },
    CodeShape {
        code: code_id("AOsh"),
        shape: AiCastPhase::Score,
    },
    CodeShape {
        code: code_id("AUcs"),
        shape: AiCastPhase::Commit,
    },
];

/// 精确查表：缺表显式回落。
pub fn cast_phase(code: DefId) -> Option<AiCastPhase> {
    AI_CAST_PHASES
        .iter()
        .find(|r| r.code == code)
        .map(|r| r.shape)
}

#[cfg(test)]
#[path = "ability_ai_casting_rules_tests.rs"]
mod tests;
