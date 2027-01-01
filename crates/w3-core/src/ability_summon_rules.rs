//! 召唤 / 变形类逐 code 语义形状（按 `openwar3` 固定提交 `f66d2830` 承接）。
//!
//! 上游 `src/sim/spells.ts:5202` 的 `summonSpell` 与 `:1231` 的 `summonMany`
//! 是两个共享 helper，`:2319-2321` / `:4095-4138` / `:4446-4471` 等 handler
//! 以 `{ count, atPoint, ward, tornado, ... }` 选项调用它们；`SpellApiAction::RequestSummon`
//! 的调用点已由 `SPELLAPI_PRIMITIVE_RULES` 承接。本模块登记召唤族 code 与形状分类，
//! 不复制 TypeScript 源文件、不新增权威运行态字段、不冻结数值真值（ADR 0004）。

use crate::ability_semantics::code_id;
use crate::gameplay::DefId;

/// 召唤形状（上游 `summonSpell` / `summonMany` 的选项组合）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SummonShape {
    /// 施法者位置召唤（`atPoint: false`）。
    AtCaster,
    /// 指定点召唤（`atPoint: true`）。
    AtPoint,
    /// 守卫类（`ward`，如 `Aeye` / `Ahwd` / `Asta`）。
    Ward,
    /// 龙卷风类（`tornado`，如 `ANto`）。
    Tornado,
    /// 批量召唤（`summonMany`）。
    Many,
    /// 解散召唤物（`dismissSummons`，如 `Adcn` 相关）。
    Dismiss,
}

/// 一条召唤族记录：code 分派键 → 形状。按 code 字面量稳定序。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SummonRule {
    pub code: DefId,
    pub shape: SummonShape,
}

/// 召唤族静态表（`summonSpell` / `summonMany` 调用点，按 code 字面量稳定序）。
pub const SUMMON_RULES: &[SummonRule] = &[
    SummonRule {
        code: code_id("AEsv"),
        shape: SummonShape::AtCaster,
    },
    SummonRule {
        code: code_id("AEst"),
        shape: SummonShape::AtCaster,
    },
    SummonRule {
        code: code_id("AHpx"),
        shape: SummonShape::AtCaster,
    },
    SummonRule {
        code: code_id("Aeye"),
        shape: SummonShape::Ward,
    },
    SummonRule {
        code: code_id("Ahwd"),
        shape: SummonShape::Ward,
    },
    SummonRule {
        code: code_id("AImo"),
        shape: SummonShape::AtPoint,
    },
    SummonRule {
        code: code_id("AIpm"),
        shape: SummonShape::AtPoint,
    },
    SummonRule {
        code: code_id("AIsh"),
        shape: SummonShape::AtCaster,
    },
    SummonRule {
        code: code_id("ANlm"),
        shape: SummonShape::AtCaster,
    },
    SummonRule {
        code: code_id("ANsg"),
        shape: SummonShape::AtCaster,
    },
    SummonRule {
        code: code_id("ANsq"),
        shape: SummonShape::AtCaster,
    },
    SummonRule {
        code: code_id("ANsw"),
        shape: SummonShape::AtCaster,
    },
    SummonRule {
        code: code_id("ANto"),
        shape: SummonShape::Tornado,
    },
    SummonRule {
        code: code_id("AOwd"),
        shape: SummonShape::AtPoint,
    },
    SummonRule {
        code: code_id("Asta"),
        shape: SummonShape::Ward,
    },
];

/// 精确查表：返回 code 的召唤形状，缺表显式回落。
pub fn summon_shape(code: DefId) -> Option<SummonShape> {
    SUMMON_RULES
        .iter()
        .find(|r| r.code == code)
        .map(|r| r.shape)
}

/// 该形状是否走 `summonMany`（批量）而非 `summonSpell`。
pub const fn is_many(shape: SummonShape) -> bool {
    matches!(shape, SummonShape::Many)
}

#[cfg(test)]
#[path = "ability_summon_rules_tests.rs"]
mod tests;
