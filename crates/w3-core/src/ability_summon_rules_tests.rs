//! `ability_summon_rules` 单元测试（同模块外置，守单文件代码预算）。

use super::*;

#[test]
fn summon_rules_are_stable_and_dispatchable() {
    assert!(!SUMMON_RULES.is_empty(), "召唤族表不得为空");
    assert!(
        SUMMON_RULES.windows(2).all(|w| w[0].code != w[1].code),
        "召唤族 MUST 按 code 字面量稳定序且无重复"
    );
    for rule in SUMMON_RULES {
        assert_eq!(
            summon_shape(rule.code),
            Some(rule.shape),
            "每条召唤规则 MUST 精确查表"
        );
    }
    assert_eq!(summon_shape(code_id("Aeye")), Some(SummonShape::Ward));
    assert_eq!(summon_shape(code_id("ANto")), Some(SummonShape::Tornado));
    assert_eq!(summon_shape(code_id("AOwd")), Some(SummonShape::AtPoint));
}

#[test]
fn summon_shapes_are_partitioned() {
    assert!(!is_many(SummonShape::AtCaster));
    assert!(!is_many(SummonShape::Ward));
    assert!(is_many(SummonShape::Many), "批量形状 MUST 走 summonMany");
    assert_eq!(
        SUMMON_RULES
            .iter()
            .filter(|r| r.shape == SummonShape::Ward)
            .count(),
        3,
        "守卫类 MUST 为 Aeye / Ahwd / Asta 三个"
    );
}

/// 反向验证（改坏验红）形态①：缺表 / 重复 / 形状混淆反例 MUST 被判据识别。
#[test]
fn reverse_validation_counterexamples() {
    assert_eq!(summon_shape(code_id("ZZZZ")), None, "缺表 MUST 显式回落");
    let mut broken = SUMMON_RULES.to_vec();
    if broken.len() >= 2 {
        broken[1].code = broken[0].code;
        assert!(
            !broken.windows(2).all(|w| w[0].code != w[1].code),
            "重复 code 反例 MUST 被唯一性判据判红"
        );
    }
    assert_ne!(
        summon_shape(code_id("Aeye")),
        summon_shape(code_id("ANsg")),
        "守卫与施法者位置形状 MUST 不同"
    );
}
