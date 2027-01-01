//! `ai_difficulty_rules` 单元测试（同模块外置，守单文件代码预算）。

use super::*;

/// 表形态判据：三档恰各一条、按 code 严格升序、码值与上游常量一致、枚举列互逆。
fn table_is_wellformed(rules: &[DifficultyRule]) -> bool {
    if rules.len() != 3 {
        return false;
    }
    let expected = [MELEE_NEWBIE, MELEE_NORMAL, MELEE_INSANE];
    let variants = [
        AiDifficulty::Newbie,
        AiDifficulty::Normal,
        AiDifficulty::Insane,
    ];
    rules.windows(2).all(|w| w[0].code < w[1].code)
        && rules.iter().enumerate().all(|(i, rule)| {
            rule.code == expected[i]
                && rule.difficulty == variants[i]
                && difficulty_code(rule.difficulty) == rule.code
        })
}

/// 语义分层判据：Newbie 仅脚本守卫、Insane 仅引擎特权、Normal 两者皆无。
fn layering_is_consistent(rules: &[DifficultyRule]) -> bool {
    rules.len() == 3
        && rules.iter().all(|rule| {
            let expected_script = rule.difficulty == AiDifficulty::Newbie;
            let expected_engine = rule.difficulty == AiDifficulty::Insane;
            rule.script_guard == expected_script && rule.engine_privilege == expected_engine
        })
}

/// 缺陷态查找器：未知码越权回落到默认档，仅供反向验证使用。
fn fallback_lookup(code: u8) -> Option<&'static DifficultyRule> {
    difficulty_rule(code).or_else(|| DIFFICULTY_RULES.first())
}

/// 稳定序与精确查表：三档恰各一条、按码升序无重复、码值与上游常量一致、互逆。
#[test]
fn stable_order_and_exact_lookup() {
    assert_eq!(MELEE_NEWBIE, 1, "upstream MELEE_NEWBIE code");
    assert_eq!(MELEE_NORMAL, 2, "upstream MELEE_NORMAL code");
    assert_eq!(MELEE_INSANE, 3, "upstream MELEE_INSANE code");
    assert_eq!(DIFFICULTY_RULES.len(), 3, "exactly three difficulty rows");
    assert!(
        table_is_wellformed(DIFFICULTY_RULES),
        "table shape must hold: stable ascending unique codes"
    );
    assert!(
        DIFFICULTY_RULES.windows(2).all(|w| w[0].code != w[1].code),
        "codes must be unique"
    );
    for rule in DIFFICULTY_RULES {
        assert_eq!(
            difficulty_rule(rule.code),
            Some(rule),
            "each code must resolve to exactly its own row"
        );
        assert_eq!(
            difficulty_code(rule.difficulty),
            rule.code,
            "enum to code must round-trip"
        );
        assert_eq!(
            difficulty_rule(difficulty_code(rule.difficulty)),
            Some(rule),
            "difficulty_code and difficulty_rule must be inverse"
        );
    }
    for code in [0u8, 4, 99, u8::MAX] {
        assert_eq!(
            difficulty_rule(code),
            None,
            "unknown code must fail explicitly without fallback"
        );
    }
}

/// 三档语义分层与合成中性形状列可读性。
#[test]
fn three_tier_semantic_layering() {
    assert!(
        layering_is_consistent(DIFFICULTY_RULES),
        "script guard and engine privilege must be disjoint by tier"
    );
    assert_eq!(
        script_guard(AiDifficulty::Newbie),
        Some(true),
        "Newbie must hit script guard"
    );
    assert_eq!(
        engine_privilege(AiDifficulty::Newbie),
        Some(false),
        "Newbie must not hit engine privilege"
    );
    assert_eq!(
        script_guard(AiDifficulty::Normal),
        Some(false),
        "Normal must not hit script guard"
    );
    assert_eq!(
        engine_privilege(AiDifficulty::Normal),
        Some(false),
        "Normal must not hit engine privilege"
    );
    assert_eq!(
        script_guard(AiDifficulty::Insane),
        Some(false),
        "Insane must not hit script guard"
    );
    assert_eq!(
        engine_privilege(AiDifficulty::Insane),
        Some(true),
        "Insane must hit engine privilege"
    );
    // 两个布尔判据 MUST 由查表列得出，不写散落 if 链。
    for rule in DIFFICULTY_RULES {
        assert_eq!(
            script_guard(rule.difficulty),
            Some(rule.script_guard),
            "script_guard must agree with its table row"
        );
        assert_eq!(
            engine_privilege(rule.difficulty),
            Some(rule.engine_privilege),
            "engine_privilege must agree with its table row"
        );
    }

    let newbie = difficulty_rule(MELEE_NEWBIE).expect("newbie row must exist");
    let normal = difficulty_rule(MELEE_NORMAL).expect("normal row must exist");
    let insane = difficulty_rule(MELEE_INSANE).expect("insane row must exist");
    assert_eq!(newbie.label, "COMPUTER_NEWBIE", "newbie label shape");
    assert_eq!(normal.label, "COMPUTER_NORMAL", "normal label shape");
    assert_eq!(insane.label, "COMPUTER_INSANE", "insane label shape");
    assert_eq!(newbie.max_upgrade_rank, 1, "shaped newbie upgrade rank");
    assert_eq!(normal.max_upgrade_rank, 2, "shaped normal upgrade rank");
    assert_eq!(insane.max_upgrade_rank, 3, "shaped insane upgrade rank");
    assert_eq!(
        newbie.first_wave_delay_frames,
        240 * 30,
        "shaped newbie first wave delay at frozen 30 Hz"
    );
    assert_eq!(
        newbie.wave_gap_frames,
        60 * 30,
        "shaped newbie wave gap at frozen 30 Hz"
    );
    assert_eq!(newbie.expansion_patience, 3, "shaped newbie patience");
    assert_eq!(normal.expansion_patience, 1, "shaped normal patience");
    assert_eq!(insane.expansion_patience, 0, "shaped insane patience");
    assert_eq!(
        newbie.harvest_factor_numerator, 1,
        "shaped newbie harvest numerator"
    );
    assert_eq!(
        normal.harvest_factor_numerator, 1,
        "shaped normal harvest numerator"
    );
    assert_eq!(
        insane.harvest_factor_numerator, 2,
        "shaped insane harvest numerator"
    );
    // 非 newbie 档延迟 / 间隔为中性占位，不是冻结真值。
    assert_eq!(
        normal.first_wave_delay_frames, 0,
        "shaped normal delay placeholder"
    );
    assert_eq!(normal.wave_gap_frames, 0, "shaped normal gap placeholder");
    assert_eq!(
        insane.first_wave_delay_frames, 0,
        "shaped insane delay placeholder"
    );
    assert_eq!(insane.wave_gap_frames, 0, "shaped insane gap placeholder");
}

/// 反向验证（改坏验红）形态①：缺表 / 重复 / 错序 / 伪造难度码 / 越权回落 MUST 判红。
#[test]
fn reverse_validation_table_counterexamples() {
    // 元断言基线：正式态 MUST 判绿，判据本身不得是恒真函数。
    assert!(
        table_is_wellformed(DIFFICULTY_RULES),
        "fixed state must pass the same predicate"
    );

    let missing = DIFFICULTY_RULES[..2].to_vec();
    assert_ne!(
        missing.as_slice(),
        DIFFICULTY_RULES,
        "missing-row defect must be non-trivial"
    );
    assert!(
        !table_is_wellformed(&missing),
        "missing row must be rejected"
    );

    let mut duplicate = DIFFICULTY_RULES.to_vec();
    duplicate[1].code = duplicate[0].code;
    assert!(
        duplicate.windows(2).any(|w| w[0].code >= w[1].code),
        "duplicate fixture must actually break ascending order"
    );
    assert!(
        !table_is_wellformed(&duplicate),
        "duplicate code must be rejected"
    );

    let mut unordered = DIFFICULTY_RULES.to_vec();
    unordered.swap(0, 1);
    assert_ne!(
        unordered.as_slice(),
        DIFFICULTY_RULES,
        "wrong-order defect must be non-trivial"
    );
    assert!(
        !table_is_wellformed(&unordered),
        "wrong order must be rejected"
    );

    let mut forged = DIFFICULTY_RULES.to_vec();
    forged[2].code = 99;
    assert_eq!(
        difficulty_rule(forged[2].code),
        None,
        "forged code must not resolve in the fixed table"
    );
    assert!(
        !table_is_wellformed(&forged),
        "forged code must be rejected"
    );
    let mut forged_variant = DIFFICULTY_RULES.to_vec();
    forged_variant[1].difficulty = AiDifficulty::Insane;
    assert!(
        !table_is_wellformed(&forged_variant),
        "forged variant column must be rejected"
    );

    // 越权回落：缺陷态把未知码回落到默认档，精确查表 MUST 与之不同。
    assert_eq!(
        difficulty_rule(4),
        None,
        "exact lookup must reject unknown code"
    );
    assert_eq!(
        fallback_lookup(4),
        DIFFICULTY_RULES.first(),
        "defect fixture must actually degrade to the default row"
    );
    assert_ne!(
        difficulty_rule(4),
        fallback_lookup(4),
        "exact lookup must differ from the fallback defect"
    );
    assert_eq!(difficulty_rule(0), None, "exact lookup must reject code 0");
    assert_eq!(
        fallback_lookup(0),
        DIFFICULTY_RULES.first(),
        "fallback defect must also degrade on code 0"
    );
}

/// 反向验证（改坏验红）形态①：越权 / 错位语义列 MUST 被分层判据判红。
#[test]
fn reverse_validation_layering_counterexamples() {
    assert!(
        layering_is_consistent(DIFFICULTY_RULES),
        "fixed state must pass the same layering predicate"
    );

    let mut newbie_privileged = DIFFICULTY_RULES.to_vec();
    newbie_privileged[0].engine_privilege = true;
    assert!(
        !layering_is_consistent(&newbie_privileged),
        "Newbie with engine privilege must be rejected"
    );
    assert_eq!(
        engine_privilege(AiDifficulty::Newbie),
        Some(false),
        "fixed state must deny Newbie engine privilege"
    );

    let mut insane_guarded = DIFFICULTY_RULES.to_vec();
    insane_guarded[2].script_guard = true;
    assert!(
        !layering_is_consistent(&insane_guarded),
        "Insane with script guard must be rejected"
    );
    assert_eq!(
        script_guard(AiDifficulty::Insane),
        Some(false),
        "fixed state must deny Insane script guard"
    );

    let mut normal_both = DIFFICULTY_RULES.to_vec();
    normal_both[1].script_guard = true;
    normal_both[1].engine_privilege = true;
    assert!(
        !layering_is_consistent(&normal_both),
        "Normal with both columns must be rejected"
    );
    assert_eq!(
        script_guard(AiDifficulty::Normal),
        Some(false),
        "fixed state must deny Normal script guard"
    );
    assert_eq!(
        engine_privilege(AiDifficulty::Normal),
        Some(false),
        "fixed state must deny Normal engine privilege"
    );
}
