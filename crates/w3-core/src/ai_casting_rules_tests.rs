//! `ai_casting_rules` 单元测试（同模块外置，守单文件代码预算）。

use super::*;

/// 表形态判据：码升序、卡序升序、精确查表互逆、独立时钟整数帧。
fn passes_are_wellformed(rows: &[CastPassRule]) -> bool {
    rows.windows(2)
        .all(|w| w[0].code < w[1].code && w[0].card_rank < w[1].card_rank)
        && rows.iter().all(|row| cast_pass(row.code) == Some(row))
        && rows
            .iter()
            .all(|row| row.period_frames == casting_period_frames())
        && rows
            .iter()
            .zip(CAST_COMMAND_CARD_ORDER.iter())
            .all(|(row, pass)| row.pass == *pass)
}

/// 决策序判据：legality gate MUST 在 wants / aim 之前。
fn decision_order_is_stable(order: &[CastGate]) -> bool {
    order.first() == Some(&CastGate::Legality)
        && order.len() == 3
        && order[1] == CastGate::Wants
        && order[2] == CastGate::Aim
}

/// 合法门输入夹具（所有列放行）。
fn admitted() -> CastAdmission {
    CastAdmission {
        mana: 100,
        mana_cost: 40,
        cooldown_active: false,
        learned_level: 2,
        required_level: 1,
        target_allowed: true,
        target_side_matches: true,
        needs_corpse: false,
        corpse_available: false,
        fog_visible: true,
    }
}

/// 稳定序与精确查表：pass 表 / 命令卡序 / 决策序无重复、未知码显式失败。
#[test]
fn stable_order_and_exact_lookup() {
    assert!(
        passes_are_wellformed(CAST_PASSES),
        "reason=fixed_pass_table_must_pass_predicate"
    );
    assert_eq!(CAST_PASSES.len(), 3, "reason=three_casting_passes");
    assert_eq!(
        casting_period_frames(),
        30,
        "reason=cast_period_is_30_hz_integer_frames"
    );
    assert!(
        decision_order_is_stable(CAST_DECISION_ORDER),
        "reason=legality_gate_must_come_first"
    );
    assert_eq!(
        CAST_DECISION_ORDER.first(),
        Some(&CastGate::Legality),
        "reason=first_gate_is_legality"
    );
    for code in [0u8, 4, 99, u8::MAX] {
        assert_eq!(cast_pass(code), None, "reason=unknown_code_must_fail");
    }
}

/// 形状覆盖：独立时钟、友敌池、命令卡序、不作弊可用性门全列拒绝态。
#[test]
fn shape_covers_pools_card_order_and_admission() {
    let pools: Vec<CastPool> = CAST_PASSES.iter().map(|row| row.pool).collect();
    assert!(
        pools.contains(&CastPool::Own),
        "reason=friendly_pool_exists"
    );
    assert!(
        pools.contains(&CastPool::Foes),
        "reason=hostile_pool_exists"
    );
    assert_eq!(
        CAST_COMMAND_CARD_ORDER,
        &[
            CastPass::ArmAutocasts,
            CastPass::TickDefend,
            CastPass::TryCast
        ],
        "reason=command_card_order_is_stable"
    );
    assert!(cast_admission(&admitted()), "reason=legal_input_must_pass");
    let mut cases = Vec::new();
    let mut lacking_mana = admitted();
    lacking_mana.mana = 1;
    cases.push(("mana", lacking_mana));
    let mut on_cooldown = admitted();
    on_cooldown.cooldown_active = true;
    cases.push(("cooldown", on_cooldown));
    let mut unlearned = admitted();
    unlearned.learned_level = 0;
    cases.push(("required_level", unlearned));
    let mut illegal_target = admitted();
    illegal_target.target_allowed = false;
    cases.push(("targets_allowed", illegal_target));
    let mut wrong_side = admitted();
    wrong_side.target_side_matches = false;
    cases.push(("target_side", wrong_side));
    let mut hidden = admitted();
    hidden.fog_visible = false;
    cases.push(("fog_visible", hidden));
    let mut no_corpse = admitted();
    no_corpse.needs_corpse = true;
    cases.push(("corpse", no_corpse));
    for (label, case) in cases {
        assert!(
            !cast_admission(&case),
            "reason=legality_gate_must_reject_{label}"
        );
    }
    // 决策顺序 MUST 先问 legality 再问 wants / aim，不倒置。
    assert!(
        CAST_DECISION_ORDER
            .windows(2)
            .all(|w| format!("{:?}", w[0]) != format!("{:?}", w[1])),
        "reason=decision_order_has_no_duplicates"
    );
}

/// 反向验证（改坏验红）形态①：错序 / 重复码 / 绕过可用性门 / 时钟错位 /
/// 未知码回落必判红。
#[test]
fn reverse_validation_form_one_counterexamples() {
    assert!(
        passes_are_wellformed(CAST_PASSES),
        "reason=fixed_state_must_pass_predicate"
    );
    let mut unordered = CAST_PASSES.to_vec();
    unordered.swap(0, 1);
    assert!(
        !passes_are_wellformed(&unordered),
        "reason=unordered_passes_must_be_rejected"
    );
    let mut duplicate = CAST_PASSES.to_vec();
    duplicate[1].code = duplicate[0].code;
    assert!(
        !passes_are_wellformed(&duplicate),
        "reason=duplicate_code_must_be_rejected"
    );
    let mut broken_clock = CAST_PASSES.to_vec();
    broken_clock[0].period_frames = 0;
    assert!(
        !passes_are_wellformed(&broken_clock),
        "reason=broken_independent_clock_must_be_rejected"
    );
    let mut reversed_order = CAST_DECISION_ORDER.to_vec();
    reversed_order.reverse();
    assert!(
        !decision_order_is_stable(&reversed_order),
        "reason=legality_gate_first_defect_must_be_rejected"
    );
    // 缺陷态：绕过 castUseError 可用性门，冷却 / 魔力不足仍放行。
    let mut on_cooldown = admitted();
    on_cooldown.cooldown_active = true;
    let defect_bypass = on_cooldown.mana >= on_cooldown.mana_cost;
    assert!(defect_bypass, "reason=bypass_defect_must_admit");
    assert!(
        !cast_admission(&on_cooldown),
        "reason=fixed_gate_must_deny_cooldown"
    );
    assert_eq!(cast_pass(4), None, "reason=exact_lookup_denies");
    let defect_fallback = cast_pass(4).or_else(|| CAST_PASSES.first());
    assert!(
        defect_fallback.is_some(),
        "reason=defect_fixture_must_degrade"
    );
    assert_ne!(
        cast_pass(4),
        defect_fallback,
        "reason=exact_lookup_must_differ_from_fallback_defect"
    );
}
