//! `ai_insane_rules` 单元测试（同模块外置，守单文件代码预算）。

use std::collections::BTreeMap;

use super::*;
use crate::ai_difficulty_rules::{DIFFICULTY_RULES, MELEE_INSANE, MELEE_NEWBIE, MELEE_NORMAL};
use crate::gameplay::DifficultyBonusDef;

/// 三档倍率冻结真值注入夹具（合成原创整数 `[待核]`，非经典真值）。
fn injected_defs() -> FrozenDefinitions {
    let bonuses = BTreeMap::from([
        (MELEE_NEWBIE, DifficultyBonusDef::default()),
        (MELEE_NORMAL, DifficultyBonusDef::default()),
        (
            MELEE_INSANE,
            DifficultyBonusDef {
                deposit_bonus_numerator: 3,
                ..DifficultyBonusDef::default()
            },
        ),
    ]);
    FrozenDefinitions::empty().with_difficulty_bonuses(bonuses)
}

/// 表形态判据：码升序、精确查表互逆、两项特权都只登记 `Insane`。
fn table_is_wellformed(rows: &[InsanePrivilegeRule]) -> bool {
    rows.windows(2).all(|w| w[0].code < w[1].code)
        && rows.iter().all(|row| privilege_rule(row.code) == Some(row))
        && rows
            .iter()
            .all(|row| row.difficulty == AiDifficulty::Insane)
        && rows
            .iter()
            .map(|row| row.privilege)
            .eq([InsanePrivilege::BypassFog, InsanePrivilege::DepositBonus])
}

/// 知识门判据：只含两问，地图已知数据 MUST NOT 被登记为知识问题。
fn knowledge_gate_is_narrow(questions: &[KnowledgeQuestion]) -> bool {
    questions.len() == 2
        && questions.contains(&KnowledgeQuestion::EnemyExpansionVisible)
        && questions.contains(&KnowledgeQuestion::ExpansionTowered)
}

/// 缺陷态：把两档非特权难度也授予特权，仅供反向验证使用。
fn defect_all_tiers_privileged() -> Vec<InsanePrivilegeRule> {
    let mut rows: Vec<InsanePrivilegeRule> = Vec::new();
    for (index, rule) in DIFFICULTY_RULES.iter().enumerate() {
        rows.push(InsanePrivilegeRule {
            code: (index + 1) as u8,
            privilege: InsanePrivilege::BypassFog,
            difficulty: rule.difficulty,
        });
    }
    rows
}

/// 稳定序与精确查表：两行升序、特权码互逆、未知码显式失败。
#[test]
fn stable_order_and_exact_lookup() {
    assert!(
        table_is_wellformed(INSANE_PRIVILEGES),
        "reason=fixed_table_must_pass_predicate"
    );
    assert_eq!(INSANE_PRIVILEGES.len(), 2, "reason=two_privileges");
    for code in [0u8, 3, 99, u8::MAX] {
        assert_eq!(privilege_rule(code), None, "reason=unknown_code_must_fail");
    }
    assert!(
        knowledge_gate_is_narrow(KNOWLEDGE_QUESTIONS),
        "reason=knowledge_gate_must_stay_narrow"
    );
}

/// 形状覆盖：三档分账、知识门两问、地图已知数据不受门控、DEPOSIT 倍率形状。
#[test]
fn shape_covers_tiers_gate_and_deposit_bonus() {
    assert_eq!(
        privileges(AiDifficulty::Insane).collect::<Vec<_>>(),
        vec![InsanePrivilege::BypassFog, InsanePrivilege::DepositBonus],
        "reason=only_insane_hits_both_privileges"
    );
    assert!(
        privileges(AiDifficulty::Newbie).next().is_none()
            && privileges(AiDifficulty::Normal).next().is_none(),
        "reason=newbie_and_normal_have_no_privilege"
    );
    assert_eq!(
        knows_gate(InsanePrivilege::BypassFog),
        Some(KNOWLEDGE_QUESTIONS),
        "reason=bypass_fog_admits_exactly_two_questions"
    );
    assert_eq!(
        knows_gate(InsanePrivilege::DepositBonus),
        None,
        "reason=deposit_bonus_is_not_a_knowledge_gate"
    );
    // 地图已知数据没有任何知识问题码，因此不受门控（表外即门控外）。
    assert!(
        KNOWLEDGE_QUESTIONS.len() == 2 && INSANE_PRIVILEGES.len() == 2,
        "reason=map_known_data_is_not_registered_as_question"
    );
    let defs = injected_defs();
    let insane = difficulty_rule(MELEE_INSANE).expect("reason=insane_row");
    assert_eq!(
        deposit_bonus_numerator(&defs, AiDifficulty::Newbie),
        1,
        "reason=newbie_no_bonus"
    );
    assert_eq!(
        deposit_bonus_numerator(&defs, AiDifficulty::Normal),
        1,
        "reason=normal_no_bonus"
    );
    assert_eq!(
        deposit_bonus_numerator(&defs, AiDifficulty::Insane),
        3,
        "reason=insane_bonus_truth_is_injected"
    );
    // 编译期形状倍率 MUST NOT 冒充注入真值；未注入态显式中性 `1`。
    assert_ne!(
        deposit_bonus_numerator(&defs, AiDifficulty::Insane),
        insane.harvest_factor_numerator,
        "reason=shaped_column_must_not_be_the_truth"
    );
    assert_eq!(
        deposit_bonus_numerator(&FrozenDefinitions::empty(), AiDifficulty::Insane),
        1,
        "reason=uninjected_is_neutral"
    );
    assert_eq!(
        engine_privilege(AiDifficulty::Insane),
        Some(true),
        "reason=engine_privilege_is_table_driven"
    );
}

/// 反向验证（改坏验红）形态①：越权享有特权 / 地图已知数据被门控 /
/// 知识门放宽到三问 / 倍率冻结进常量 / 未登记档回落必判红。
#[test]
fn reverse_validation_form_one_counterexamples() {
    assert!(
        table_is_wellformed(INSANE_PRIVILEGES),
        "reason=fixed_state_must_pass_predicate"
    );
    assert!(
        !table_is_wellformed(&defect_all_tiers_privileged()),
        "reason=privilege_escalation_defect_must_be_rejected"
    );
    assert!(
        privileges(AiDifficulty::Newbie).next().is_none(),
        "reason=fixed_state_denies_newbie"
    );
    // 缺陷态：地图已知数据被冒充成第三问，知识门不再窄。
    let mut widened = KNOWLEDGE_QUESTIONS.to_vec();
    widened.push(KnowledgeQuestion::EnemyExpansionVisible);
    assert!(
        !knowledge_gate_is_narrow(&widened),
        "reason=map_known_data_gating_defect_must_be_rejected"
    );
    assert_ne!(
        knows_gate(InsanePrivilege::BypassFog),
        Some(widened.as_slice()),
        "reason=fixed_gate_must_differ_from_widened_defect"
    );
    // 缺陷态：倍率绕过冻结真值表冻结进编译期常量并授予所有档。
    let defect_frozen_constant = 2u32;
    let defs = injected_defs();
    assert_ne!(
        defect_frozen_constant,
        deposit_bonus_numerator(&defs, AiDifficulty::Insane),
        "reason=frozen_constant_defect_must_differ"
    );
    assert_eq!(
        deposit_bonus_numerator(&defs, AiDifficulty::Newbie),
        1,
        "reason=frozen_constant_is_not_granted_to_all_tiers"
    );
    assert_eq!(difficulty_rule(4), None, "reason=unknown_tier_has_no_row");
    let defect_fallback = difficulty_rule(4).or_else(|| DIFFICULTY_RULES.first());
    assert!(
        defect_fallback.is_some(),
        "reason=defect_fixture_must_degrade"
    );
    assert_ne!(
        difficulty_rule(4),
        defect_fallback,
        "reason=exact_lookup_must_differ_from_fallback_defect"
    );
}
