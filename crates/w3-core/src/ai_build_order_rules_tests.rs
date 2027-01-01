//! `ai_build_order_rules` 单元测试（同模块外置，守单文件代码预算）。

use super::*;
use crate::ai_difficulty_rules::DIFFICULTY_RULES;

/// 表形态判据：按行码严格升序、无重复、精确查表互逆。
fn table_is_wellformed(rows: &[BuildOrderRule]) -> bool {
    !rows.is_empty()
        && rows.windows(2).all(|w| w[0].code < w[1].code)
        && rows
            .iter()
            .all(|row| build_order_rule(row.code) == Some(row))
}

/// 类别覆盖判据：三类 row MUST 全部登记。
fn kinds_are_covered(rows: &[BuildOrderRule]) -> bool {
    [BuildKind::Unit, BuildKind::Upgrade, BuildKind::Expand]
        .iter()
        .all(|kind| rows.iter().any(|row| row.kind == *kind))
}

/// 缺陷态：把未知行码静默回落到首行，仅供反向验证使用。
fn fallback_lookup(code: u8) -> Option<&'static BuildOrderRule> {
    build_order_rule(code).or_else(|| BUILD_ORDER_RULES.first())
}

/// 稳定序与精确查表：行码升序无重复、三类 row 精确命中、未知码显式失败。
#[test]
fn stable_order_and_exact_lookup() {
    assert!(
        table_is_wellformed(BUILD_ORDER_RULES),
        "reason=fixed_table_must_pass_shape_predicate"
    );
    assert_eq!(BUILD_ORDER_RULES.len(), 8, "reason=eight_shaped_rows");
    for (index, row) in BUILD_ORDER_RULES.iter().enumerate() {
        assert_eq!(row.code as usize, index + 1, "reason=ascending_row_codes");
        assert_eq!(
            build_order_rule(row.code),
            Some(row),
            "reason=exact_lookup_round_trip"
        );
    }
    for code in [0u8, 9, 99, u8::MAX] {
        assert_eq!(
            build_order_rule(code),
            None,
            "reason=unknown_code_must_fail_explicitly"
        );
    }
}

/// 形状覆盖与三档分账：newbie 只 1 级、守卫行被拒，Normal / Insane 顺序一致。
#[test]
fn shape_covers_three_tiers_and_guard() {
    assert!(
        kinds_are_covered(BUILD_ORDER_RULES),
        "reason=all_three_row_kinds_must_be_registered"
    );
    assert_eq!(DIFFICULTY_RULES.len(), 3, "reason=three_difficulty_rows");
    let newbie: Vec<u8> = build_order_rules(AiDifficulty::Newbie)
        .map(|row| row.code)
        .collect();
    let normal: Vec<u8> = build_order_rules(AiDifficulty::Normal)
        .map(|row| row.code)
        .collect();
    let insane: Vec<u8> = build_order_rules(AiDifficulty::Insane)
        .map(|row| row.code)
        .collect();
    assert_eq!(newbie, vec![1, 2], "reason=newbie_rank_one_only");
    assert!(
        newbie.len() < normal.len() && normal.len() < insane.len(),
        "reason=tiers_must_differ_by_table_shape"
    );
    assert!(
        normal.windows(2).all(|w| w[0] < w[1]) && insane.windows(2).all(|w| w[0] < w[1]),
        "reason=tier_iterators_keep_stable_table_order"
    );
    assert_eq!(
        normal.as_slice(),
        &insane[..normal.len()],
        "reason=normal_and_insane_share_build_order"
    );
    for row in BUILD_ORDER_RULES
        .iter()
        .filter(|row| row.requires_script_guard)
    {
        assert!(
            !allows_build_order(AiDifficulty::Newbie, row),
            "reason=guarded_rows_must_be_denied_to_newbie"
        );
    }
    for row in BUILD_ORDER_RULES {
        assert_eq!(
            allows_build_order(AiDifficulty::Newbie, row),
            row.rank <= 1
                && row.min_difficulty == AiDifficulty::Newbie
                && !row.requires_script_guard,
            "reason=newbie_admission_is_table_driven"
        );
    }
    assert!(
        BUILD_ORDER_RULES
            .iter()
            .filter(|row| row.kind == BuildKind::Upgrade)
            .any(|row| row.rank == 1),
        "reason=rank_one_upgrade_row_exists"
    );
}

/// 反向验证（改坏验红）形态①：缺行 / 重复 / 错序 / 越权回落 / newbie 越权必判红。
#[test]
fn reverse_validation_form_one_counterexamples() {
    assert!(
        table_is_wellformed(BUILD_ORDER_RULES),
        "reason=fixed_state_must_pass_predicate"
    );
    let mut duplicate = BUILD_ORDER_RULES.to_vec();
    duplicate[1].code = duplicate[0].code;
    assert!(
        !table_is_wellformed(&duplicate),
        "reason=duplicate_row_code_must_be_rejected"
    );
    let mut unordered = BUILD_ORDER_RULES.to_vec();
    unordered.swap(0, 1);
    assert!(
        !table_is_wellformed(&unordered),
        "reason=wrong_row_order_must_be_rejected"
    );
    let missing = &BUILD_ORDER_RULES[..2];
    assert!(
        !kinds_are_covered(missing),
        "reason=missing_row_kind_must_be_rejected"
    );
    assert_eq!(build_order_rule(9), None, "reason=exact_lookup_rejects");
    assert_eq!(
        fallback_lookup(9),
        BUILD_ORDER_RULES.first(),
        "reason=defect_fixture_must_degrade"
    );
    assert_ne!(
        build_order_rule(9),
        fallback_lookup(9),
        "reason=exact_lookup_must_differ_from_fallback_defect"
    );
    // 缺陷态：守卫行被 newbie 越权消费（绕过 script_guard 查表列）。
    let guarded = build_order_rule(3).expect("reason=guarded_row_exists");
    let defect_unchecked = difficulty_code(AiDifficulty::Newbie)
        >= difficulty_code(guarded.min_difficulty)
        && guarded.rank <= 1;
    assert!(
        defect_unchecked,
        "reason=defect_without_guard_must_admit_the_row"
    );
    assert!(
        !allows_build_order(AiDifficulty::Newbie, guarded),
        "reason=fixed_state_must_deny_guarded_row"
    );
    assert_ne!(
        build_order_rules(AiDifficulty::Newbie).count(),
        build_order_rules(AiDifficulty::Insane).count(),
        "reason=tier_counts_must_not_collapse"
    );
}
