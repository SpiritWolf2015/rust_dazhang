//! C36 D1 专项回归：`ACbc` 独立 code 静态表登记与 `semantics_by_code()`
//! 单一分派缝复用；用户 2026-12-31 拍板的玩法决策 + 上游固定提交
//! `f66d2830` 无 `SPELL_HANDLERS` 键 / 无 `KNOWN_ABILITIES` 条目的参考缺口
//! （`UPSTREAM.md:114` 回人拍板）；登记为「213 上游真 code 键 +
//! 1 用户拍板条目 = 214」，不冒充上游 213 真 code 键之一、不复制 TS。
//! 全部只读静态表，零文件 IO / 零资产 / 零外部依赖 / 零 `f64` / `HashMap` /
//! 墙钟 / 独立随机源 / 零新增权威运行态字段（ADR 0001 / 0002 / 0004 / 0005）。
//!
//! 形态①元断言防退化：未登记 code / 伪键反例必查不到，独立 code 与 `ANbf`
//! 不归并；缺陷态（去掉 `code_id("ACbc")` 条目）必使本专项验红。

use std::collections::BTreeSet;

use w3_core::EffectKind;
use w3_core::ability_semantics::{ABILITY_SEMANTICS, code_id, semantics_by_code};

/// 上游 213 真 code 键 + 1 用户拍板条目，按 Q10 用相对表达不写死 214。
const UPSTREAM_REAL_CODE_KEYS: usize = 213;
const USER_PINNED_CODE_ENTRIES: usize = 1;
const EXPECTED_SEMANTICS_LEN: usize = UPSTREAM_REAL_CODE_KEYS + USER_PINNED_CODE_ENTRIES;
/// 独立 code 与既有 `ANbf` breath 同组形状，但不静默归并。
const ACBC_CODE: u32 = code_id("ACbc");
const ANBF_CODE: u32 = code_id("ANbf");
/// 刻意不在静态表内的未登记 code 反例。
const UNREGISTERED_CODE: u32 = code_id("ZZZZ");
/// 伪键（对象字段，恰好 4 字符）MUST NOT 进权威表。
const PSEUDO_KEY: u32 = code_id("kind");

/// D1：`ACbc` 作为独立 code 经既有单一查表缝可查、形状与稳定序如实登记。
#[test]
fn acbc_is_independent_code_in_single_lookup() {
    // 表长按定性化口径复核，不写死可漂移计数为「已核」常数。
    assert_eq!(
        ABILITY_SEMANTICS.len(),
        EXPECTED_SEMANTICS_LEN,
        "reason=semantics_len_upstream_plus_pinned"
    );
    let semantic = semantics_by_code(ACBC_CODE).expect("reason=acbc_registered");
    assert_eq!(semantic.code, ACBC_CODE, "reason=acbc_lookup_by_code");
    assert_eq!(
        semantic.kinds,
        &[EffectKind::AreaDamage],
        "reason=acbc_area_damage_shape"
    );
    assert_eq!(semantic.value_slot, 0, "reason=acbc_value_slot_zero");
    // 稳定序：`ACbc` 按 code 字面量排在 `AAns` 之后、`ACbf` 之前。
    let position = |code| {
        ABILITY_SEMANTICS
            .iter()
            .position(|entry| entry.code == code)
    };
    assert!(
        position(code_id("AAns")) < position(ACBC_CODE)
            && position(ACBC_CODE) < position(code_id("ACbf")),
        "reason=acbc_stable_order"
    );
    // 唯一性：新条目使 code 集合恰好增长 1，不与既有上游键冲突。
    let codes: BTreeSet<u32> = ABILITY_SEMANTICS.iter().map(|entry| entry.code).collect();
    assert_eq!(
        codes.len(),
        EXPECTED_SEMANTICS_LEN,
        "reason=code_keys_unique"
    );
}

/// 形态①元断言防退化：查表非恒真，独立 code 不静默归并到 `ANbf` 的 breath。
#[test]
fn unregistered_pseudo_keys_and_no_breath_merge() {
    assert!(
        semantics_by_code(UNREGISTERED_CODE).is_none(),
        "reason=unregistered_code_rejected"
    );
    assert!(
        semantics_by_code(PSEUDO_KEY).is_none(),
        "reason=pseudo_key_excluded"
    );
    assert_ne!(ACBC_CODE, ANBF_CODE, "reason=acbc_not_merged_into_anbf");
    let anbf = semantics_by_code(ANBF_CODE).expect("reason=anbf_registered");
    assert_eq!(
        anbf.kinds,
        &[EffectKind::AreaDamage],
        "reason=anbf_shape_unchanged"
    );
}
