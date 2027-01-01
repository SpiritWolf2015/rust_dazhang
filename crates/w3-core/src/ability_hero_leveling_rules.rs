//! 技能点 / 等级 / 学习 / 升级（按 `openwar3` 固定提交 `f66d2830` 承接，伞 change 总纲 §2.8）。
//!
//! 只读对照：`openwar3/src/data/abilities.ts:269,314,382,1688-1699`（`levelData[rank-1]` / `reqLevel` / `levelData` 构造）、`src/ai/casting.ts` 学习门。
//! 本模块只登记编译期形状分类与纯函数判据，**code 键为本项目回归夹具的代表键**
//! （`[取舍]`，非上游语义真值一一对应），不复制 TypeScript 源文件、
//! 不新增权威运行态字段、不冻结数值真值（ADR 0001 / 0004）。

use crate::ability_semantics::code_id;
use crate::gameplay::DefId;

/// 等级门形状静态表的形状枚举。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LevelingShape {
    RankLookup,
    UltimateGate,
    LearnAllowed,
    Downgrade,
    SkillPoint,
}

/// 一条形状记录：code 分派键 → 形状。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CodeShape {
    pub code: DefId,
    pub shape: LevelingShape,
}

/// 等级门形状静态表（按 code 字面量稳定序、无重复）。
pub const LEVELING_SHAPES: &[CodeShape] = &[
    CodeShape {
        code: code_id("AAns"),
        shape: LevelingShape::RankLookup,
    },
    CodeShape {
        code: code_id("ACbf"),
        shape: LevelingShape::UltimateGate,
    },
    CodeShape {
        code: code_id("ANbf"),
        shape: LevelingShape::LearnAllowed,
    },
    CodeShape {
        code: code_id("AOsh"),
        shape: LevelingShape::Downgrade,
    },
    CodeShape {
        code: code_id("AUcs"),
        shape: LevelingShape::SkillPoint,
    },
];

/// 精确查表：缺表显式回落。
pub fn leveling_shape(code: DefId) -> Option<LevelingShape> {
    LEVELING_SHAPES
        .iter()
        .find(|r| r.code == code)
        .map(|r| r.shape)
}

#[cfg(test)]
#[path = "ability_hero_leveling_rules_tests.rs"]
mod tests;
