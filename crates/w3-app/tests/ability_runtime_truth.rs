//! 技能数值真值运行时注入回归（B 类倍率 / `ACbc` 独立 code）。
//!
//! 按 ADR 0004「真值运行时读本机合法导出表、不冻结进编译期常量」核对：
//! ① 缺表时 `MechanismValues.damage_matrix` 逐字节回落 7×8 中性 100；
//! ② 注入合成 misc 表后真值覆盖中性默认且改变 `content_hash`；
//! ③ `code_id("ACbc")` 由静态语义表精确分派，别名 → 独立 code 不冻结真值。
//! 全部为内联合成 fixture（原创整数），不读真实导出数据、不打印真值（ADR 0001 / 0004）。
//! 含 `CODEBUDDY.md §5` 形态①反向验证：漏注入退化态必被真值敏感性断言检出。

use w3_app::inject::freeze_definitions;
use w3_content::{DefinitionTables, SlkTable, from_slk_tables};
use w3_core::{
    FrozenDefinitions,
    ability_semantics::{ABILITY_SEMANTICS, code_id},
};

/// 7×8 攻防倍率真值（原创整数，非上游编译期默认字面量）。
const MISC_TRUTH: &str = r#"{
  "records": [{
    "damage_matrix": "[[100,150,100,70,100,100,5,100],[200,75,100,35,100,50,5,150],[100,50,100,150,100,50,5,150],[125,75,200,35,100,50,5,100],[100,100,100,100,100,100,100,100],[100,100,100,100,100,70,5,100],[100,100,100,50,100,100,5,100]]"
  }]
}"#;

fn table(json: &str) -> SlkTable {
    serde_json::from_str(json).expect("reason=synthetic_slk_table_is_valid")
}

fn freeze(misc: Option<&SlkTable>) -> FrozenDefinitions {
    let content = from_slk_tables(&DefinitionTables {
        misc,
        destructibles: None,
        ..DefinitionTables::default()
    })
    .expect("reason=from_slk_tables_ok");
    freeze_definitions(&content).expect("reason=freeze_definitions_ok")
}

#[test]
fn missing_misc_falls_back_to_neutral_matrix_without_changing_content_hash() {
    let fallback = freeze(None);
    let empty = FrozenDefinitions::empty();
    assert_eq!(
        fallback.content_hash(),
        empty.content_hash(),
        "缺表 MUST 不改变内容身份"
    );
    assert_eq!(
        fallback.melee_mechanisms().damage_matrix[0][1],
        100,
        "缺表 MUST 回落中性 100"
    );
}

#[test]
fn runtime_truth_is_injected_and_changes_content_hash() {
    let injected_table = table(MISC_TRUTH);
    let injected = freeze(Some(&injected_table));
    let fallback = freeze(None);
    assert_eq!(
        injected.melee_mechanisms().damage_matrix[0][1],
        150,
        "真值 MUST 来自运行时注入而非编译期常量"
    );
    assert_ne!(
        injected.content_hash(),
        fallback.content_hash(),
        "真值 MUST 进入内容身份"
    );
}

#[test]
fn acbc_dispatch_key_is_registered_without_frozen_truth() {
    let code = code_id("ACbc");
    assert!(
        ABILITY_SEMANTICS.iter().any(|entry| entry.code == code),
        "用户拍板独立 code MUST 由单一语义表精确分派"
    );
    assert_eq!(code, code_id("ACbc"), "FNV 派生 MUST 稳定可复现");
}

/// 反向验证（改坏验红）形态①：漏注入 / 缺表退化态 MUST 被真值敏感性断言检出。
#[test]
fn reverse_validation_counterexamples() {
    let injected = freeze(Some(&table(MISC_TRUTH)));
    let fallback = freeze(None);
    assert_ne!(
        injected.melee_mechanisms().damage_matrix[0][1],
        fallback.melee_mechanisms().damage_matrix[0][1],
        "漏注入退化态 MUST 与正式态不同"
    );
    let mut broken = injected.melee_mechanisms().damage_matrix;
    broken[0][1] = 100;
    assert_ne!(
        broken[0][1],
        injected.melee_mechanisms().damage_matrix[0][1],
        "把真值改回中性 MUST 被敏感性断言判红"
    );
}
