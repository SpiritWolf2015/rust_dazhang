//! 光环 / 被动 / buff 深层语义（按 `openwar3` 固定提交 `f66d2830` 承接，伞 change 总纲 §2.6）。
//!
//! 只读对照：`openwar3/src/sim/spells.ts:4985-5007`（光环 / 被动族注释）、`docs/abilities-audit.md`、本项目 `AURA_BUFF_SEMANTICS` 上游锚。
//! 本模块只登记编译期形状分类与纯函数判据，**code 键为本项目回归夹具的代表键**
//! （`[取舍]`，非上游语义真值一一对应），不复制 TypeScript 源文件、
//! 不新增权威运行态字段、不冻结数值真值（ADR 0001 / 0004）。

use crate::ability_semantics::code_id;
use crate::gameplay::DefId;

/// 被动族形状静态表的形状枚举。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PassiveShape {
    Aura,
    BuffStat,
    Thorns,
    DamagePct,
    Evasion,
}

/// 一条形状记录：code 分派键 → 形状。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CodeShape {
    pub code: DefId,
    pub shape: PassiveShape,
}

/// 被动族形状静态表（按 code 字面量稳定序、无重复）。
pub const PASSIVE_SHAPES: &[CodeShape] = &[
    CodeShape {
        code: code_id("AEah"),
        shape: PassiveShape::Aura,
    },
    CodeShape {
        code: code_id("AEar"),
        shape: PassiveShape::BuffStat,
    },
    CodeShape {
        code: code_id("Aapl"),
        shape: PassiveShape::Thorns,
    },
    CodeShape {
        code: code_id("AOae"),
        shape: PassiveShape::DamagePct,
    },
    CodeShape {
        code: code_id("AUau"),
        shape: PassiveShape::Evasion,
    },
];

/// 精确查表：缺表显式回落。
pub fn passive_shape(code: DefId) -> Option<PassiveShape> {
    PASSIVE_SHAPES
        .iter()
        .find(|r| r.code == code)
        .map(|r| r.shape)
}

#[cfg(test)]
#[path = "ability_passive_rules_tests.rs"]
mod tests;
