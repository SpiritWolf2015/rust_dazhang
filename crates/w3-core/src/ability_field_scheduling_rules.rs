//! 持续场与波次整数帧调度（按 `openwar3` 固定提交 `f66d2830` 承接，伞 change 总纲 §2.4）。
//!
//! 只读对照：`openwar3/src/sim/world.ts:23092,23114,23136-23141,23368,23449,23506`（`addSpellFieldInternal` / `areaEffectAffects` / `tickSpellFields` / `landWave`）。
//! 本模块只登记编译期形状分类与纯函数判据，**code 键为本项目回归夹具的代表键**
//! （`[取舍]`，非上游语义真值一一对应），不复制 TypeScript 源文件、
//! 不新增权威运行态字段、不冻结数值真值（ADR 0001 / 0004）。

use crate::ability_semantics::code_id;
use crate::gameplay::DefId;

/// 持续场调度形状静态表的形状枚举。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FieldTickShape {
    SpellField,
    AreaEffect,
    WaveLanding,
    Drain,
    AuraReapply,
}

/// 一条形状记录：code 分派键 → 形状。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CodeShape {
    pub code: DefId,
    pub shape: FieldTickShape,
}

/// 持续场调度形状静态表（按 code 字面量稳定序、无重复）。
pub const FIELD_TICK_SHAPES: &[CodeShape] = &[
    CodeShape {
        code: code_id("AHbz"),
        shape: FieldTickShape::SpellField,
    },
    CodeShape {
        code: code_id("ANrf"),
        shape: FieldTickShape::AreaEffect,
    },
    CodeShape {
        code: code_id("ACbf"),
        shape: FieldTickShape::WaveLanding,
    },
    CodeShape {
        code: code_id("ANbf"),
        shape: FieldTickShape::Drain,
    },
    CodeShape {
        code: code_id("Aapl"),
        shape: FieldTickShape::AuraReapply,
    },
];

/// 精确查表：缺表显式回落。
pub fn field_tick_shape(code: DefId) -> Option<FieldTickShape> {
    FIELD_TICK_SHAPES
        .iter()
        .find(|r| r.code == code)
        .map(|r| r.shape)
}

#[cfg(test)]
#[path = "ability_field_scheduling_rules_tests.rs"]
mod tests;
