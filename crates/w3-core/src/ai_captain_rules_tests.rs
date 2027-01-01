//! `ai_captain_rules` 单元测试（同模块外置，守单文件代码预算）。

use super::*;
use crate::ai_difficulty_rules::{MELEE_INSANE, MELEE_NEWBIE, MELEE_NORMAL};

/// 表形态判据：码严格升序、精确查表互逆、三档各四相位。
fn table_is_wellformed(rows: &[CaptainRule]) -> bool {
    rows.windows(2).all(|w| w[0].code < w[1].code)
        && rows.iter().all(|row| captain_rule(row.code) == Some(row))
        && [
            AiDifficulty::Newbie,
            AiDifficulty::Normal,
            AiDifficulty::Insane,
        ]
        .iter()
        .all(|tier| captain_rules(*tier).count() == 4)
}

/// ladder 判据：稳定升序、无重复、精确查表互逆、七级次序完整。
fn ladder_is_stable(steps: &[TargetStep]) -> bool {
    let expected = [
        TargetLadder::NeedsExp,
        TargetLadder::DenyExpansion,
        TargetLadder::BaseAssault,
        TargetLadder::CreepWindow,
        TargetLadder::MajorCamp,
        TargetLadder::SmallCamp,
        TargetLadder::BaseFallback,
    ];
    steps.len() == expected.len()
        && steps.windows(2).all(|w| w[0].code < w[1].code)
        && steps
            .iter()
            .all(|step| target_step(step.code) == Some(step))
        && steps
            .iter()
            .zip(expected.iter())
            .all(|(step, ladder)| step.ladder == *ladder)
}

/// 缺陷态：ladder 次序错排，仅供反向验证使用。
fn defect_unordered_ladder() -> Vec<TargetStep> {
    let mut steps = TARGET_LADDER.to_vec();
    steps.swap(0, 1);
    steps
}

/// 稳定序与精确查表：两表升序无重复、三档各四相位、未知码显式失败。
#[test]
fn stable_order_and_exact_lookup() {
    assert!(
        table_is_wellformed(CAPTAIN_RULES),
        "reason=fixed_captain_table_must_pass_predicate"
    );
    assert_eq!(CAPTAIN_RULES.len(), 12, "reason=three_tiers_four_phases");
    assert_eq!(target_ladder(), TARGET_LADDER, "reason=ladder_is_read_only");
    assert_eq!(TARGET_LADDER.len(), 7, "reason=six_steps_plus_fallback");
    for code in [0u8, 13, 99, u8::MAX] {
        assert_eq!(captain_rule(code), None, "reason=unknown_captain_code");
    }
    for code in [0u8, 8, 99, u8::MAX] {
        assert_eq!(target_step(code), None, "reason=unknown_ladder_code");
    }
    for tier in [
        AiDifficulty::Newbie,
        AiDifficulty::Normal,
        AiDifficulty::Insane,
    ] {
        let phases: Vec<WavePhase> = captain_rules(tier).map(|rule| rule.phase).collect();
        assert_eq!(
            phases,
            vec![
                WavePhase::Idle,
                WavePhase::Forming,
                WavePhase::Attacking,
                WavePhase::Home
            ],
            "reason=phase_order_is_stable"
        );
    }
}

/// 形状覆盖：首波 / 波间隔整数帧、复活按等级计价、ladder 稳定次序。
#[test]
fn shape_covers_wave_frames_revival_and_ladder() {
    let defs = FrozenDefinitions::empty();
    assert!(
        ladder_is_stable(TARGET_LADDER),
        "reason=fixed_ladder_must_pass_predicate"
    );
    let newbie = difficulty_rule(MELEE_NEWBIE).expect("reason=newbie_row");
    let normal = difficulty_rule(MELEE_NORMAL).expect("reason=normal_row");
    let insane = difficulty_rule(MELEE_INSANE).expect("reason=insane_row");
    assert_eq!(
        first_wave_frames(&defs, AiDifficulty::Newbie),
        Some(240 * 30),
        "reason=newbie_first_wave_at_30_hz"
    );
    assert_eq!(
        wave_gap_frames(&defs, AiDifficulty::Newbie),
        Some(60 * 30),
        "reason=newbie_wave_gap_at_30_hz"
    );
    assert_eq!(
        first_wave_frames(&defs, AiDifficulty::Normal),
        Some(0),
        "reason=normal_has_no_delay_guard"
    );
    assert_eq!(
        wave_gap_frames(&defs, AiDifficulty::Insane),
        Some(0),
        "reason=insane_has_no_gap_guard"
    );
    assert_eq!(newbie.expansion_patience, 3, "reason=newbie_patience_shape");
    assert_eq!(normal.expansion_patience, 1, "reason=normal_patience_shape");
    assert_eq!(insane.expansion_patience, 0, "reason=insane_patience_shape");
    // 复活价按等级递增，MUST NOT 按基地价恒定预留。
    let row = captain_rule(1).expect("reason=captain_row_exists");
    let prices: Vec<u64> = (1..=4)
        .map(|level| revive_price_shape(row, level))
        .collect();
    assert!(
        prices.windows(2).all(|w| w[0] < w[1]),
        "reason=revival_price_must_scale_with_hero_level"
    );
    assert_eq!(
        prices[0],
        u64::from(row.revive_base),
        "reason=level_one_base"
    );
    assert_eq!(
        revive_price_shape(row, 0),
        u64::from(row.revive_base),
        "reason=level_zero_saturates_to_base"
    );
}

/// 反向验证（改坏验红）形态①：ladder 错排 / 表重复 / newbie 越权回落 /
/// 复活按基地价 / 未登记档查表必判红。
#[test]
fn reverse_validation_form_one_counterexamples() {
    let defs = FrozenDefinitions::empty();
    assert!(
        ladder_is_stable(TARGET_LADDER),
        "reason=fixed_state_must_pass_ladder_predicate"
    );
    assert!(
        !ladder_is_stable(&defect_unordered_ladder()),
        "reason=unordered_ladder_defect_must_be_rejected"
    );
    let mut duplicate = CAPTAIN_RULES.to_vec();
    duplicate[1].code = duplicate[0].code;
    assert!(
        !table_is_wellformed(&duplicate),
        "reason=duplicate_captain_code_must_be_rejected"
    );
    // 缺陷态：newbie 首波守卫被静默回落到 0 帧。
    let defect_newbie_no_delay = 0u64;
    assert_ne!(
        defect_newbie_no_delay,
        first_wave_frames(&defs, AiDifficulty::Newbie).expect("reason=row_exists"),
        "reason=newbie_guard_defect_must_differ"
    );
    assert_eq!(
        first_wave_frames(&defs, AiDifficulty::Normal),
        Some(defect_newbie_no_delay),
        "reason=normal_has_no_guard_by_design"
    );
    // 缺陷态：复活按基地价恒定计价（不随等级变化）。
    let row = captain_rule(1).expect("reason=captain_row_exists");
    let defect_flat_price = [u64::from(row.revive_base); 3];
    let fixed_prices = [
        revive_price_shape(row, 1),
        revive_price_shape(row, 2),
        revive_price_shape(row, 3),
    ];
    assert!(
        fixed_prices.windows(2).all(|w| w[0] < w[1]),
        "reason=fixed_price_must_scale"
    );
    assert!(
        defect_flat_price.windows(2).all(|w| w[0] == w[1]),
        "reason=flat_price_defect_must_be_flat"
    );
    assert_ne!(
        defect_flat_price, fixed_prices,
        "reason=base_price_defect_must_be_rejected"
    );
    assert_eq!(difficulty_rule(4), None, "reason=unknown_tier_has_no_row");
}

/// 形态①反例元断言：注入 0 档回落语义表占位，注入正数档才覆盖真值。
#[test]
fn injected_zero_falls_back_to_semantic_placeholder() {
    use crate::gameplay::DifficultyBonusDef;
    use std::collections::BTreeMap;
    let rule = difficulty_rule(MELEE_NEWBIE).expect("reason=newbie_row");
    let zero = FrozenDefinitions::empty().with_difficulty_bonuses(BTreeMap::from([(
        MELEE_NEWBIE,
        DifficultyBonusDef {
            deposit_bonus_numerator: 1,
            first_wave_delay_frames: 0,
            wave_gap_frames: 0,
        },
    )]));
    assert_eq!(
        first_wave_frames(&zero, AiDifficulty::Newbie),
        Some(rule.first_wave_delay_frames),
        "reason=zero_injection_is_not_truth"
    );
    assert_eq!(
        wave_gap_frames(&zero, AiDifficulty::Newbie),
        Some(rule.wave_gap_frames),
        "reason=zero_gap_injection_is_not_truth"
    );
    let positive = FrozenDefinitions::empty().with_difficulty_bonuses(BTreeMap::from([(
        MELEE_NEWBIE,
        DifficultyBonusDef {
            deposit_bonus_numerator: 1,
            first_wave_delay_frames: 90,
            wave_gap_frames: 60,
        },
    )]));
    assert_eq!(
        first_wave_frames(&positive, AiDifficulty::Newbie),
        Some(90),
        "reason=positive_injection_overrides_placeholder"
    );
    assert_eq!(
        wave_gap_frames(&positive, AiDifficulty::Newbie),
        Some(60),
        "reason=positive_gap_injection_overrides_placeholder"
    );
}
