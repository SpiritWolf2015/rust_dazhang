//! 汇总验收与总纲归档收口（按 `openwar3` 固定提交 `f66d2830` 承接，伞 change 总纲 §2.10）。
//!
//! 只读对照：`docs/roadmap/1.0-gameplay-milestones.md` §4 M4 / §6 验收线、`openspec/specs/ability-system/spec.md` 合并结果。
//! 本模块只登记编译期形状分类与纯函数判据，**code 键为本项目回归夹具的代表键**
//! （`[取舍]`，非上游语义真值一一对应），不复制 TypeScript 源文件、
//! 不新增权威运行态字段、不冻结数值真值（ADR 0001 / 0004）。

use crate::ability_semantics::code_id;
use crate::gameplay::DefId;

/// 子模块完成登记静态表的形状枚举。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClosureStage {
    Proposal,
    Specs,
    Implementation,
    Verification,
    Archive,
}

/// 一条形状记录：code 分派键 → 形状。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CodeShape {
    pub code: DefId,
    pub shape: ClosureStage,
}

/// 子模块完成登记静态表（按 code 字面量稳定序、无重复）。
pub const CLOSURE_STAGES: &[CodeShape] = &[
    CodeShape {
        code: code_id("AAns"),
        shape: ClosureStage::Proposal,
    },
    CodeShape {
        code: code_id("ACbf"),
        shape: ClosureStage::Specs,
    },
    CodeShape {
        code: code_id("ANbf"),
        shape: ClosureStage::Implementation,
    },
    CodeShape {
        code: code_id("AOsh"),
        shape: ClosureStage::Verification,
    },
    CodeShape {
        code: code_id("AUcs"),
        shape: ClosureStage::Archive,
    },
];

/// 精确查表：缺表显式回落。
pub fn closure_stage(code: DefId) -> Option<ClosureStage> {
    CLOSURE_STAGES
        .iter()
        .find(|r| r.code == code)
        .map(|r| r.shape)
}

#[cfg(test)]
#[path = "ability_milestone_closure_rules_tests.rs"]
mod tests;
