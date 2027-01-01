//! 驱散族逐 code 语义与 buff 存活规则（按 `openwar3` 固定提交 `f66d2830` 承接）。
//!
//! 上游 `src/sim/spells.ts:1303` 的 `DISPEL_CODES` 是驱散族五个基 code，
//! `:1306` 的 `worthDispelling` 与 `:1352-1356` 的 `survivesDispel` 给出
//! 「哪些 buff 不被驱散」的四类判据；`SpellApiAction::Dispel` 的 8 处调用点
//! 由 `SPELLAPI_PRIMITIVE_RULES` 承接。本模块只登记编译期分派键与纯函数判据，
//! 不复制 TypeScript 源文件、不新增权威运行态字段、不冻结数值真值（ADR 0004）。

use crate::ability_semantics::code_id;
use crate::gameplay::DefId;

/// 驱散族五个基 code（上游 `DISPEL_CODES`），按 code 字面量稳定序。
pub const DISPEL_CODES: [DefId; 5] = [
    code_id("Aadm"),
    code_id("Adch"),
    code_id("Adis"),
    code_id("Advm"),
    code_id("Aprg"),
];

/// `api.dispel` 的 8 个调用点 code，按 code 字面量稳定序。
pub const DISPEL_CALL_SITES: [DefId; 8] = [
    code_id("AIdc"),
    code_id("AIdi"),
    code_id("Aadm"),
    code_id("Adch"),
    code_id("Adis"),
    code_id("Adtn"),
    code_id("Advm"),
    code_id("Aprg"),
];

/// 不被驱散的 buff 种类（上游 `survivesDispel` 四类 + 一个例外）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DispelSurvivor {
    /// 标记 `undispellable`（Doom 等）。
    Undispellable,
    /// 光环 buff（`timeLeft` 无限，下一帧 `applyAuras` 会重新贴上）。
    Aura,
    /// 冰霜减速 `SLOWED_BUFF`（`dispellable=no`）。
    FrostSlowed,
    /// 眩晕（Storm Bolt / War Stomp / Bash 等）。
    Stun,
    /// 例外：Staff of Sanctuary 的 `untilHealed` 眩晕会随成对再生 buff 一起消失。
    UntilHealedSanctuary,
}

/// 上游 `survivesDispel` 的纯函数判据：四类存活、例外不存活。
pub const fn survives_dispel(kind: DispelSurvivor) -> bool {
    !matches!(kind, DispelSurvivor::UntilHealedSanctuary)
}

/// code 是否属于驱散族（精确查表，不建第二套分派口径）。
pub fn is_dispel_code(code: DefId) -> bool {
    DISPEL_CODES.contains(&code)
}

/// code 是否为 `api.dispel` 调用点（含 `DISPEL_CODES` 之外的别名 / 同族 code）。
pub fn is_dispel_call_site(code: DefId) -> bool {
    DISPEL_CALL_SITES.contains(&code)
}

#[cfg(test)]
#[path = "ability_dispel_rules_tests.rs"]
mod tests;
