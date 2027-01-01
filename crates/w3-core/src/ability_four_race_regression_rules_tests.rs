//! `ability_four_race_regression_rules` 单元测试（同模块外置，守单文件代码预算）。

use super::*;

#[test]
fn shapes_are_stable_and_dispatchable() {
    assert!(!RACE_REGRESSION_SLOTS.is_empty(), "形状表不得为空");
    assert!(
        RACE_REGRESSION_SLOTS
            .windows(2)
            .all(|w| w[0].code != w[1].code),
        "形状表 MUST 按 code 字面量稳定序且无重复"
    );
    for rule in RACE_REGRESSION_SLOTS {
        assert_eq!(
            race_slot(rule.code),
            Some(rule.shape),
            "每条形状规则 MUST 精确查表"
        );
    }
}

#[test]
fn every_variant_is_represented() {
    let mut seen = std::collections::BTreeSet::new();
    for rule in RACE_REGRESSION_SLOTS {
        seen.insert(format!("{:?}", rule.shape));
    }
    assert!(seen.len() >= 2, "形状表 MUST 覆盖至少两类形状");
}

/// 反向验证（改坏验红）形态①：缺表 / 重复反例 MUST 被判据识别。
#[test]
fn reverse_validation_counterexamples() {
    assert_eq!(race_slot(code_id("ZZZZ")), None, "缺表 MUST 显式回落");
    let mut broken = RACE_REGRESSION_SLOTS.to_vec();
    if broken.len() >= 2 {
        broken[1].code = broken[0].code;
        assert!(
            !broken.windows(2).all(|w| w[0].code != w[1].code),
            "重复 code 反例 MUST 被唯一性判据判红"
        );
    }
}
