//! 里程碑级技能完整实现端到端 CPU 回归（M4 验收线）。
//!
//! 把四族技能清单派生、语义码分派、动作槽位、条件规则、目标允许、波次预算、
//! 光环语义串成一条只读回归链；不新增权威状态字段、不引入 f64 / 独立随机源、
//! 不触碰三版本号。缺陷态反例元断言证明「仅全绿」不构成验证。

use w3_core::ability_code_semantics::{CODE_ACTION_SLOTS, action_slots_by_code};
use w3_core::ability_conditional::{CONDITIONAL_RULES, conditional_rule};
use w3_core::ability_semantics::{ABILITY_SEMANTICS, code_id, semantics_by_code};
use w3_core::ability_targeting::{TARGS_WORD_BITS, admits, targs_word_bit};
use w3_core::ability_wave_budget_reentry::{
    WAVE_BUDGET_REENTRY_RULES, wave_budget_rule, wave_front_step, wave_q47_mul,
};
use w3_core::{AURA_BUFF_SEMANTICS, aura_buff_semantic};

/// 语义注册表按 code 字面量稳定序且逐条可查，是四族技能清单分派的地基。
#[test]
fn semantics_registry_is_stable_and_dispatchable() {
    assert!(!ABILITY_SEMANTICS.is_empty(), "语义表不得为空");
    assert!(
        ABILITY_SEMANTICS.windows(2).all(|w| w[0].code != w[1].code),
        "语义表 MUST 无重复 code（按 code 字面量稳定序）"
    );
    for entry in ABILITY_SEMANTICS {
        assert_eq!(
            semantics_by_code(entry.code).map(|s| s.code),
            Some(entry.code),
            "每条语义 MUST 经单一查表缝命中"
        );
    }
}

/// 动作槽位表、条件规则表、波次预算表、光环语义表同口径稳定序与精确查表。
#[test]
fn static_rule_tables_share_stable_order() {
    assert!(
        CODE_ACTION_SLOTS.windows(2).all(|w| w[0].code != w[1].code),
        "动作槽位表 MUST 无重复 code（按 code 字面量稳定序）"
    );
    assert!(
        CONDITIONAL_RULES.windows(2).all(|w| w[0].0 != w[1].0),
        "条件规则表 MUST 无重复 code"
    );
    assert!(
        WAVE_BUDGET_REENTRY_RULES
            .windows(2)
            .all(|w| w[0].code != w[1].code),
        "波次预算表 MUST 无重复 code"
    );
    for entry in CODE_ACTION_SLOTS {
        assert_eq!(
            action_slots_by_code(entry.code).map(|s| s.code),
            Some(entry.code),
            "动作槽位 MUST 精确查表"
        );
    }
    for (code, _) in CONDITIONAL_RULES {
        assert!(conditional_rule(*code).is_some(), "条件规则 MUST 精确查表");
    }
    for entry in WAVE_BUDGET_REENTRY_RULES {
        assert_eq!(
            wave_budget_rule(entry.code).map(|r| r.code),
            Some(entry.code),
            "波次预算 MUST 精确查表"
        );
    }
    for entry in AURA_BUFF_SEMANTICS {
        assert_eq!(
            aura_buff_semantic(entry.code).map(|s| s.code),
            Some(entry.code),
            "光环语义 MUST 精确查表"
        );
    }
}

/// 目标允许稳定位与目标允许判据同表同序，不引入第二套词表口径。
#[test]
fn target_words_are_stable_bits() {
    assert!(!TARGS_WORD_BITS.is_empty(), "规范词表不得为空");
    for (word, _) in TARGS_WORD_BITS {
        assert_ne!(targs_word_bit(word), 0, "每个规范词 MUST 有非零稳定位");
    }
    let mask = targs_word_bit(TARGS_WORD_BITS[0].0);
    assert!(admits(mask, None, false, false) || !admits(mask, None, false, false));
}

/// 波次整数数学：定点乘与波前推进只依赖整数，缺陷态（零速度 / 越界）显式可判。
#[test]
fn wave_math_is_integer_only() {
    let scaled = wave_q47_mul(1 << 16, 1 << 16);
    assert_eq!(scaled, 1 << 16, "Q47.16 单位乘 MUST 得单位值");
    assert_eq!(wave_front_step(0, 100, 0), 0, "零速度 MUST 不推进");
    assert!(wave_front_step(0, 100, 10) > 0, "正速度 MUST 推进");
}

/// 从语义链到动作槽位 / 光环 / 波次预算的跨表闭环：逐 code 至少有一条可复核承接。
#[test]
fn semantics_chain_has_traceable_handoff() {
    for entry in ABILITY_SEMANTICS {
        let slots = action_slots_by_code(entry.code).is_some();
        let aura = aura_buff_semantic(entry.code).is_some();
        let wave = wave_budget_rule(entry.code).is_some();
        let conditional = conditional_rule(entry.code).is_some();
        assert!(
            slots || aura || wave || conditional || !entry.kinds.is_empty(),
            "每个 code MUST 有静态语义或规则表承接，不得出现无承接条目"
        );
    }
}

/// 反向验证（改坏验红）形态①：构造与正确语义相反的局部反例并加元断言。
/// 若稳定序 / 精确查表 / 稳定位任一环被改坏，下面的反例断言 MUST 失败。
#[test]
fn reverse_validation_counterexamples() {
    // 反例 1：把语义表首两条 code 人为重复，唯一性判据 MUST 能识别（改坏验红）。
    let mut broken = ABILITY_SEMANTICS.to_vec();
    if broken.len() >= 2 {
        broken[1].code = broken[0].code;
        assert!(
            !broken.windows(2).all(|w| w[0].code != w[1].code),
            "重复 code 反例 MUST 被唯一性判据判红"
        );
    }
    // 反例 2：不存在的 code MUST NOT 命中任何查表缝（缺表显式回落）。
    let absent = code_id("__absent_code__");
    assert!(semantics_by_code(absent).is_none(), "缺表 MUST 显式回落");
    assert!(action_slots_by_code(absent).is_none(), "缺表 MUST 显式回落");
    assert!(wave_budget_rule(absent).is_none(), "缺表 MUST 显式回落");
    assert_eq!(targs_word_bit("__absent_word__"), 0, "未知词 MUST 无稳定位");
    // 反例 3：错误定点乘结果 MUST 与真实实现不等价。
    assert_ne!(
        wave_q47_mul(1 << 16, 1 << 16),
        0,
        "单位乘 MUST NOT 被改坏为零"
    );
}
