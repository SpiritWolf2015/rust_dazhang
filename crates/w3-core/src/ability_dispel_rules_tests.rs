//! `ability_dispel_rules` 单元测试（同模块外置，守单文件代码预算）。

use super::*;

#[test]
fn dispel_tables_are_stable_and_dispatchable() {
    assert_eq!(DISPEL_CODES.len(), 5, "驱散族 MUST 为上游五个基 code");
    assert_eq!(DISPEL_CALL_SITES.len(), 8, "api.dispel 调用点 MUST 为 8 个");
    assert!(
        DISPEL_CODES.windows(2).all(|w| w[0] != w[1]),
        "驱散族 MUST 按 code 字面量稳定序且无重复"
    );
    assert!(
        DISPEL_CALL_SITES.windows(2).all(|w| w[0] != w[1]),
        "调用点表 MUST 按 code 字面量稳定序且无重复"
    );
    for code in DISPEL_CODES {
        assert!(is_dispel_code(code), "每个驱散族 code MUST 精确命中");
        assert!(is_dispel_call_site(code), "驱散族 code MUST 也是调用点");
    }
    for code in DISPEL_CALL_SITES {
        assert!(is_dispel_call_site(code), "每个调用点 MUST 精确命中");
    }
}

#[test]
fn survives_dispel_matches_upstream_four_kinds() {
    assert!(survives_dispel(DispelSurvivor::Undispellable));
    assert!(survives_dispel(DispelSurvivor::Aura));
    assert!(survives_dispel(DispelSurvivor::FrostSlowed));
    assert!(survives_dispel(DispelSurvivor::Stun));
    assert!(
        !survives_dispel(DispelSurvivor::UntilHealedSanctuary),
        "Sanctuary 成对眩晕 MUST 是唯一不存活例外"
    );
}

/// 反向验证（改坏验红）形态①：缺表 / 重复 / 例外反例 MUST 被判据识别。
#[test]
fn reverse_validation_counterexamples() {
    let absent = code_id("ZZZZ");
    assert!(!is_dispel_code(absent), "未知 code MUST 不命中驱散族");
    assert!(!is_dispel_call_site(absent), "未知 code MUST 不命中调用点");
    let mut broken = DISPEL_CODES;
    broken[1] = broken[0];
    assert!(
        !broken.windows(2).all(|w| w[0] != w[1]),
        "重复 code 反例 MUST 被唯一性判据判红"
    );
    assert_ne!(
        survives_dispel(DispelSurvivor::Stun),
        survives_dispel(DispelSurvivor::UntilHealedSanctuary),
        "眩晕与例外 MUST 有不同存活结论"
    );
}
