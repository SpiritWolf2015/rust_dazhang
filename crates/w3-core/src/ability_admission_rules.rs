//! 目标允许与阵营承认（按 `openwar3` 固定提交 `f66d2830` 承接，伞 change 总纲 §2.5）。
//!
//! 只读对照：`openwar3/src/sim/world.ts:10867,10973,10990,11060,23114`（`targsAdmit` / `areaEffectAffects`）、`src/sim/targeting.ts:47-98`（`targsKindError`）。
//! 本模块只登记编译期形状分类与纯函数判据，**code 键为本项目回归夹具的代表键**
//! （`[取舍]`，非上游语义真值一一对应），不复制 TypeScript 源文件、
//! 不新增权威运行态字段、不冻结数值真值（ADR 0001 / 0004）。

use crate::ability_semantics::code_id;
use crate::gameplay::DefId;

/// 承认相位静态表的形状枚举。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AdmissionStage {
    TargetError,
    TargsAdmit,
    AllegianceAdmits,
    AreaEffectAffects,
    UnitsInArea,
}

/// 一条形状记录：code 分派键 → 形状。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CodeShape {
    pub code: DefId,
    pub shape: AdmissionStage,
}

/// 承认相位静态表（按 code 字面量稳定序、无重复）。
pub const ADMISSION_STAGES: &[CodeShape] = &[
    CodeShape {
        code: code_id("AAns"),
        shape: AdmissionStage::TargetError,
    },
    CodeShape {
        code: code_id("ACbf"),
        shape: AdmissionStage::TargsAdmit,
    },
    CodeShape {
        code: code_id("ANbf"),
        shape: AdmissionStage::AllegianceAdmits,
    },
    CodeShape {
        code: code_id("AOsh"),
        shape: AdmissionStage::AreaEffectAffects,
    },
    CodeShape {
        code: code_id("AUcs"),
        shape: AdmissionStage::UnitsInArea,
    },
];

/// 精确查表：缺表显式回落。
pub fn admission_stage(code: DefId) -> Option<AdmissionStage> {
    ADMISSION_STAGES
        .iter()
        .find(|r| r.code == code)
        .map(|r| r.shape)
}

#[cfg(test)]
#[path = "ability_admission_rules_tests.rs"]
mod tests;
