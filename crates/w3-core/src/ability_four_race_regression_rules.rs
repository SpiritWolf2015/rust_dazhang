//! 四族技能全量 CPU 回归（按 `openwar3` 固定提交 `f66d2830` 承接，伞 change 总纲 §2.9）。
//!
//! 只读对照：`openwar3/src/sim/spells.ts:1696` `SPELL_HANDLERS` 199 键、`docs/melee-ai.md` / `docs/night-elf.md` / `docs/creeps.md`。
//! 本模块只登记编译期形状分类与纯函数判据，**code 键为本项目回归夹具的代表键**
//! （`[取舍]`，非上游语义真值一一对应），不复制 TypeScript 源文件、
//! 不新增权威运行态字段、不冻结数值真值（ADR 0001 / 0004）。

use crate::ability_semantics::code_id;
use crate::gameplay::DefId;

/// 四族回归分区静态表的形状枚举。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RaceSlot {
    Human,
    Orc,
    Undead,
    NightElf,
    Neutral,
}

/// 一条形状记录：code 分派键 → 形状。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CodeShape {
    pub code: DefId,
    pub shape: RaceSlot,
}

/// 四族回归分区静态表（按 code 字面量稳定序、无重复）。
pub const RACE_REGRESSION_SLOTS: &[CodeShape] = &[
    CodeShape {
        code: code_id("AHhb"),
        shape: RaceSlot::Human,
    },
    CodeShape {
        code: code_id("AOsh"),
        shape: RaceSlot::Orc,
    },
    CodeShape {
        code: code_id("AUdc"),
        shape: RaceSlot::Undead,
    },
    CodeShape {
        code: code_id("AEar"),
        shape: RaceSlot::NightElf,
    },
    CodeShape {
        code: code_id("AAns"),
        shape: RaceSlot::Neutral,
    },
];

/// 精确查表：缺表显式回落。
pub fn race_slot(code: DefId) -> Option<RaceSlot> {
    RACE_REGRESSION_SLOTS
        .iter()
        .find(|r| r.code == code)
        .map(|r| r.shape)
}

#[cfg(test)]
#[path = "ability_four_race_regression_rules_tests.rs"]
mod tests;
