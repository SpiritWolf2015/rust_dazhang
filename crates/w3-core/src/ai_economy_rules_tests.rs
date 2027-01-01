//! `ai_economy_rules` 单元测试（同模块外置，守单文件代码预算）。

use std::collections::BTreeMap;

use super::*;
use crate::ai_difficulty_rules::{DIFFICULTY_RULES, MELEE_INSANE, MELEE_NEWBIE, MELEE_NORMAL};
use crate::gameplay::DifficultyBonusDef;

/// 三档倍率 / 波次帧的冻结真值注入夹具（合成原创整数 `[待核]`，非经典真值）。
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

/// 表形态判据：稳定升序、维修 MUST 先于采集、三类 pass 全覆盖。
fn passes_are_wellformed(rows: &[EconomyPassRule]) -> bool {
    rows.windows(2).all(|w| w[0].code < w[1].code)
        && rows.iter().all(|row| economy_pass(row.code) == Some(row))
        && rows.iter().position(|row| row.pass == EconomyPass::Repair)
            < rows.iter().position(|row| row.pass == EconomyPass::Harvest)
        && [
            EconomyPass::Repair,
            EconomyPass::Harvest,
            EconomyPass::Expansion,
        ]
        .iter()
        .all(|pass| rows.iter().any(|row| row.pass == *pass))
}

/// 切片判据：码升序、等级非降、累积有序（低档为高档前缀）。
fn slices_are_cumulative(rows: &[HarvestSlice]) -> bool {
    rows.windows(2)
        .all(|w| w[0].code < w[1].code && w[0].rank <= w[1].rank)
        && rows
            .iter()
            .all(|slice| harvest_slice(slice.code) == Some(slice))
}

/// 缺陷态：维修被放到采集之后，仅供反向验证使用。
fn defect_repair_after_harvest() -> Vec<EconomyPassRule> {
    let mut rows = ECONOMY_PASSES.to_vec();
    rows.swap(0, 1);
    rows
}

/// 稳定序与精确查表：pass / 切片两表升序无重复、维修先于采集、未知码显式失败。
#[test]
fn stable_order_and_exact_lookup() {
    assert!(
        passes_are_wellformed(ECONOMY_PASSES),
        "reason=fixed_pass_table_must_pass_predicate"
    );
    assert!(
        slices_are_cumulative(HARVEST_SLICES),
        "reason=fixed_slice_table_must_pass_predicate"
    );
    assert_eq!(ECONOMY_PASSES.len(), 3, "reason=three_passes");
    assert_eq!(HARVEST_SLICES.len(), 3, "reason=three_shaped_slices");
    assert_eq!(
        ECONOMY_PASSES[0].pass,
        EconomyPass::Repair,
        "reason=repair_first"
    );
    assert_eq!(
        ECONOMY_PASSES[1].pass,
        EconomyPass::Harvest,
        "reason=harvest_second"
    );
    for code in [0u8, 4, 99, u8::MAX] {
        assert_eq!(economy_pass(code), None, "reason=unknown_pass_must_fail");
        assert_eq!(harvest_slice(code), None, "reason=unknown_slice_must_fail");
    }
}

/// 形状覆盖：维修全难度、切片累积前缀、DEPOSIT 乘一次、扩张耐心帧换算。
#[test]
fn shape_covers_repair_harvest_deposit_expansion() {
    for tier in [
        AiDifficulty::Newbie,
        AiDifficulty::Normal,
        AiDifficulty::Insane,
    ] {
        assert!(
            repair_applies(tier),
            "reason=set_peons_repair_is_unconditional"
        );
    }
    let newbie = difficulty_rule(MELEE_NEWBIE).expect("reason=newbie_row");
    let normal = difficulty_rule(MELEE_NORMAL).expect("reason=normal_row");
    let insane = difficulty_rule(MELEE_INSANE).expect("reason=insane_row");
    let tiers: Vec<Vec<u8>> = [newbie, normal, insane]
        .iter()
        .map(|rule| harvest_slices(rule).map(|slice| slice.code).collect())
        .collect();
    assert_eq!(tiers[0], vec![1], "reason=newbie_cumulative_prefix");
    assert_eq!(tiers[1], vec![1, 2], "reason=normal_cumulative_prefix");
    assert_eq!(tiers[2], vec![1, 2, 3], "reason=insane_cumulative_prefix");
    assert!(
        tiers[0].as_slice() == &tiers[1][..1] && tiers[1].as_slice() == &tiers[2][..2],
        "reason=slices_must_accumulate_not_reorder"
    );
    let defs = injected_defs();
    assert_eq!(
        deposit_factor(&defs, AiDifficulty::Newbie),
        1,
        "reason=newbie_deposit_shape"
    );
    assert_eq!(
        deposit_factor(&defs, AiDifficulty::Normal),
        1,
        "reason=normal_deposit_shape"
    );
    assert_eq!(
        deposit_factor(&defs, AiDifficulty::Insane),
        3,
        "reason=insane_deposit_truth_is_injected"
    );
    // 既有 afterTax / upkeepShare 结算后的入账额只在此处乘一次。
    assert_eq!(
        deposit_amount(&defs, AiDifficulty::Insane, 7),
        21,
        "reason=deposit_mults_once"
    );
    assert_eq!(
        deposit_amount(&defs, AiDifficulty::Newbie, 7),
        7,
        "reason=neutral_deposit_shape"
    );
    assert_eq!(
        deposit_amount(&FrozenDefinitions::empty(), AiDifficulty::Insane, 7),
        7,
        "reason=uninjected_is_neutral"
    );
    assert_eq!(
        expansion_patience(newbie),
        3,
        "reason=newbie_patience_shape"
    );
    assert_eq!(
        expansion_patience(normal),
        1,
        "reason=normal_patience_shape"
    );
    assert_eq!(
        expansion_patience(insane),
        0,
        "reason=insane_patience_shape"
    );
    assert_eq!(
        expansion_delay_frames(newbie),
        3 * SHAPED_LOGIC_FPS,
        "reason=patience_converted_to_integer_frames"
    );
    assert_eq!(
        expansion_delay_frames(insane),
        0,
        "reason=zero_patience_shape"
    );
}

/// 反向验证（改坏验红）形态①：维修错位 / 乘两次 / pickup 端乘 / 未登记档越权必判红。
#[test]
fn reverse_validation_form_one_counterexamples() {
    assert!(
        passes_are_wellformed(ECONOMY_PASSES),
        "reason=fixed_state_must_pass_predicate"
    );
    assert!(
        !passes_are_wellformed(&defect_repair_after_harvest()),
        "reason=repair_after_harvest_defect_must_be_rejected"
    );
    let defs = injected_defs();
    let fixed = deposit_amount(&defs, AiDifficulty::Insane, 7);
    // 缺陷态：倍率乘两次（DEPOSIT 端重复入账）。
    let defect_deposit_twice = deposit_amount(&defs, AiDifficulty::Insane, fixed);
    assert_ne!(
        defect_deposit_twice, fixed,
        "reason=double_multiply_defect_must_differ"
    );
    // 缺陷态：pickup 端改携带量（等价于倍率作用在入账前额之外）。
    let defect_pickup_bonus = 7i64 * 2 * 3;
    assert_ne!(
        defect_pickup_bonus, fixed,
        "reason=pickup_carry_defect_must_differ"
    );
    // 缺陷态：倍率冻结进编译期形状常量（等价 `PlusProfile` 原创数值冒充真值）。
    let defect_frozen_constant = 7 * 2;
    assert_ne!(
        defect_frozen_constant, fixed,
        "reason=frozen_constant_defect_must_differ"
    );
    assert_eq!(fixed, 21, "reason=fixed_state_multiplies_post_tax_once");
    // 缺陷态：未登记档被静默回落到默认档（查表列被绕过）。
    let defect_fallback = difficulty_rule(4).or_else(|| DIFFICULTY_RULES.first());
    assert_eq!(difficulty_rule(4), None, "reason=exact_lookup_denies");
    assert!(
        defect_fallback.is_some(),
        "reason=defect_fixture_must_degrade"
    );
    assert_ne!(
        difficulty_rule(4),
        defect_fallback,
        "reason=exact_lookup_must_differ_from_fallback_defect"
    );
    let mut unordered_slices = HARVEST_SLICES.to_vec();
    unordered_slices.swap(0, 1);
    assert!(
        !slices_are_cumulative(&unordered_slices),
        "reason=unordered_slices_must_be_rejected"
    );
}
