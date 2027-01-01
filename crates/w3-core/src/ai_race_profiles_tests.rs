//! `ai_race_profiles` 单元测试（同模块外置，守单文件代码预算）。

use super::*;
use crate::ai_build_order_rules::build_order_rule;
use crate::ai_economy_rules::harvest_slice;

/// 表形态判据：四族恰各一条、族码 1..=4 升序、精确查表互逆、脚本名正确。
fn table_is_wellformed(rows: &[RaceProfile]) -> bool {
    let scripts = ["human.ai", "orc.ai", "elf.ai", "undead.ai"];
    rows.len() == 4
        && rows.windows(2).all(|w| w[0].race_code < w[1].race_code)
        && rows.iter().enumerate().all(|(index, row)| {
            row.race_code as usize == index + 1
                && row.script_label == scripts[index]
                && race_profile(row.race_code) == Some(row)
        })
}

/// 五组形状判据：建造行 / 英雄池 / 技能数组 / 采集切分 / 脚本名齐备且键可查。
fn shapes_are_resolvable(row: &RaceProfile) -> bool {
    !row.hero_pool.is_empty()
        && !row.build_rows.is_empty()
        && !row.skill_order.is_empty()
        && !row.harvest_split.is_empty()
        && row
            .build_rows
            .iter()
            .all(|code| build_order_rule(*code).is_some())
        && row
            .harvest_split
            .iter()
            .all(|code| harvest_slice(*code).is_some())
        && row.script_label.ends_with(".ai")
}

/// 缺陷态：未知族静默回落到首族，仅供反向验证使用。
fn fallback_lookup(code: u8) -> Option<&'static RaceProfile> {
    race_profile(code).or_else(|| RACE_PROFILES.first())
}

/// 稳定序与精确查表：四族恰各一条、族码升序无重复、未知族显式失败。
#[test]
fn stable_order_and_exact_lookup() {
    assert!(
        table_is_wellformed(RACE_PROFILES),
        "reason=fixed_table_must_pass_predicate"
    );
    assert_eq!(RACE_PROFILES.len(), 4, "reason=four_classic_races");
    assert_eq!(
        race_profile(3).map(|row| row.script_label),
        Some("elf.ai"),
        "reason=elf_script_name"
    );
    for code in [0u8, 5, 99, u8::MAX] {
        assert_eq!(race_profile(code), None, "reason=unknown_race_must_fail");
    }
}

/// 形状覆盖：按族五组形状分派、策略行由既有 build array 消费、暗夜映射。
#[test]
fn shape_covers_five_profile_groups() {
    for row in RACE_PROFILES {
        assert!(
            shapes_are_resolvable(row),
            "reason=all_five_shape_groups_must_resolve"
        );
        assert!(
            row.build_rows.windows(2).all(|w| w[0] < w[1]),
            "reason=build_rows_keep_stable_order"
        );
        assert!(
            row.harvest_split.windows(2).all(|w| w[0] < w[1]),
            "reason=harvest_split_is_cumulative_ordered"
        );
        assert!(
            row.hero_pool.iter().all(|label| label.len() == 4),
            "reason=four_character_semantic_labels"
        );
        assert!(
            row.build_rows.contains(&1),
            "reason=classic_opening_row_is_present"
        );
    }
    assert!(
        RACE_PROFILES.iter().any(|row| row.script_label == "elf.ai"),
        "reason=elf_ai_script_is_registered"
    );
    assert!(
        RACE_PROFILES
            .iter()
            .all(|row| row.script_label != "nightelf.ai"),
        "reason=nightelf_spelling_must_not_appear"
    );
    // Computer+ 只作对照：四族表内不存在任何 PlusProfile 形状行。
    assert_eq!(RACE_PROFILES.len(), 4, "reason=no_plus_profile_rows");
}

/// 反向验证（改坏验红）形态①：未知族回落 / 重复族码 / 错序 /
/// 把 `PlusProfile` 数值当经典真值 / 策略行查表失败必判红。
#[test]
fn reverse_validation_form_one_counterexamples() {
    assert!(
        table_is_wellformed(RACE_PROFILES),
        "reason=fixed_state_must_pass_predicate"
    );
    assert_eq!(race_profile(9), None, "reason=exact_lookup_denies");
    assert_eq!(
        fallback_lookup(9),
        RACE_PROFILES.first(),
        "reason=defect_fixture_must_degrade"
    );
    assert_ne!(
        race_profile(9),
        fallback_lookup(9),
        "reason=exact_lookup_must_differ_from_fallback_defect"
    );
    let mut duplicate = RACE_PROFILES.to_vec();
    duplicate[1].race_code = duplicate[0].race_code;
    assert!(
        !table_is_wellformed(&duplicate),
        "reason=duplicate_race_code_must_be_rejected"
    );
    let mut unordered = RACE_PROFILES.to_vec();
    unordered.swap(0, 1);
    assert!(
        !table_is_wellformed(&unordered),
        "reason=wrong_race_order_must_be_rejected"
    );
    // 缺陷态：用 Computer+ 原创形状冒充经典 elf 行（脚本名与键都漂移）。
    let mut plus_as_classic = *race_profile(3).expect("reason=elf_row");
    plus_as_classic.script_label = "nightelf.ai";
    plus_as_classic.build_rows = &[99];
    assert_eq!(
        race_profile(3).map(|row| row.script_label),
        Some("elf.ai"),
        "reason=fixed_state_keeps_classic_elf"
    );
    assert!(
        !shapes_are_resolvable(&plus_as_classic),
        "reason=plus_profile_as_classic_truth_must_be_rejected"
    );
    assert!(
        !table_is_wellformed(&[plus_as_classic]),
        "reason=defect_row_must_not_form_a_valid_table"
    );
}
