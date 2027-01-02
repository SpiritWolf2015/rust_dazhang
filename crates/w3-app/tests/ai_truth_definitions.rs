//! AI 定义层真值接线回归（`ai-truth-definitions`）：内容层导出列 →
//! `w3-app::freeze_definitions` → `w3-core::FrozenDefinitions` 真值表 / 类别登记。
//!
//! 全部 fixture 为合成原创列名 + 原创整数，不读真实导出数据、不入库、
//! 不打印真值（ADR 0001 / 0004）。验证四件事：
//! ① 造价 / 人口 / 升级基础价逐项与导出列同源且同表重复构造逐字节一致；
//! ② `0xA2` 定义哈希尾段只在真值非空时追加，缺列中性回落逐字节不变；
//! ③ 英雄 / 主城由类别列派生，缺 `UnitRoles.yaml` 时祭坛 / 生产选项无源
//!    显式降级，tier 需求按真值缺列显式中性登记 T1（不臆造 T2/T3）；
//! ④ `CODEBUDDY.md §5` 形态①反向验证：漏注入 / 改坏真值的缺陷态必失败、
//!    正式态必通过，元断言防「缺陷态必失败」退化成恒真。

use std::collections::{BTreeMap, BTreeSet};

use w3_app::{combine_content_hash, definition_id, freeze_definitions};
use w3_content::{
    DefinitionTables, FrozenDefinitions as ContentDefinitions, SlkTable, from_slk_tables,
};
use w3_core::{
    FrozenDefinitions, SYNTHETIC_REVIVE_CONSTANTS, SYNTHETIC_TOWN_HALL_CONSTANTS, TownHallTier,
    UnitCostDef, UpgradeCostDef,
};

/// 合成 `UnitBalance`：两行单位，第一行四列造价 / 人口真值 + 主城分类词，
/// 第二行缺列（全 0）用于验证整表注入不伪造零值行。
const UNIT_BALANCE_JSON: &str = r#"{
  "records": [
    {"unitBalanceID":"U001","goldcost":135,"lumbercost":60,"fused":3,"fmade":8,
     "type":"TownHall,Mechanical"},
    {"unitBalanceID":"U002"}
  ]
}"#;

/// 合成 `UnitAbilities`：`heroAbilList` 分类列给第一行、第二行用占位哨兵。
const UNIT_ABILITIES_JSON: &str = r#"{
  "records": [
    {"unitAbilID":"U001","heroAbilList":"synthetic_hero_skill"},
    {"unitAbilID":"U002","heroAbilList":"_"}
  ]
}"#;

/// 合成 `UpgradeData`：`goldbase` / `lumberbase` 基础价。
const UPGRADE_JSON: &str = r#"{
  "records": [
    {"upgradeid":"G001","goldbase":100,"lumberbase":40,"timebase":30}
  ]
}"#;

/// 缺真值列 / 缺类别列的合成夹具（所有相关列缺席）。
const NEUTRAL_UNIT_JSON: &str = r#"{
  "records": [{"unitBalanceID":"U001"},{"unitBalanceID":"U002"}]
}"#;

fn table(json: &str) -> SlkTable {
    serde_json::from_str(json).expect("reason=synthetic_slk_table_is_valid")
}

/// 带完整真值列与类别列的冻结定义。
fn freeze_truth() -> FrozenDefinitions {
    let balance = table(UNIT_BALANCE_JSON);
    let abilities = table(UNIT_ABILITIES_JSON);
    let upgrades = table(UPGRADE_JSON);
    let content: ContentDefinitions = from_slk_tables(&DefinitionTables {
        unit_balance: Some(&balance),
        unit_abilities: Some(&abilities),
        upgrade_data: Some(&upgrades),
        destructibles: None,
        ..DefinitionTables::default()
    })
    .expect("reason=from_slk_tables_ok");
    freeze_definitions(&content).expect("reason=freeze_definitions_ok")
}

/// 缺列中性夹具；与 `FrozenDefinitions::empty()` 的哈希应逐字节一致。
fn freeze_neutral() -> FrozenDefinitions {
    let balance = table(NEUTRAL_UNIT_JSON);
    let content: ContentDefinitions = from_slk_tables(&DefinitionTables {
        unit_balance: Some(&balance),
        destructibles: None,
        ..DefinitionTables::default()
    })
    .expect("reason=from_slk_tables_ok");
    freeze_definitions(&content).expect("reason=freeze_definitions_ok")
}

#[test]
fn unit_and_upgrade_costs_match_export_columns_and_are_stable() {
    let defs = freeze_truth();
    let unit = definition_id("U001");
    let second_unit = definition_id("U002");
    assert_eq!(
        defs.unit_cost(unit),
        Some(UnitCostDef {
            gold_cost: 135,
            lumber_cost: 60,
            food_used: 3,
            food_made: 8,
        }),
        "reason=unit_cost_columns_are_frozen_field_by_field"
    );
    // 整表注入：同表内缺列行按内容层显式 0 登记，不静默丢弃、不伪造数值。
    assert_eq!(
        defs.unit_cost(second_unit),
        Some(UnitCostDef::default()),
        "reason=zero_row_is_registered_without_fabrication"
    );
    assert_eq!(
        defs.unit_cost(definition_id("unknown")),
        None,
        "reason=unregistered_def_id_returns_none"
    );
    assert_eq!(
        defs.upgrade_cost(definition_id("G001")),
        Some(UpgradeCostDef {
            gold_cost_base: 100,
            lumber_cost_base: 40,
            required_tier: None,
        }),
        "reason=upgrade_base_costs_are_frozen_and_tier_is_not_fabricated"
    );
    // 本夹具无 `UnitRoles.yaml` 的 `isProducer` / `trains` 列：生产选项
    // 保持空表显式中性（真值列由运行时本机导出表注入，ADR 0004）。
    assert!(
        defs.production_options().is_empty(),
        "reason=missing_producer_trains_columns"
    );
    assert_eq!(defs.produced_units(unit), None, "reason=unknown_producer");
    assert!(
        !defs.can_produce(unit, second_unit),
        "reason=no_fake_option"
    );

    // 同表重复构造逐字节一致；非空表才追加 `0xA2` 段：把单位造价表
    // 显式清空后其余定义不变，哈希 MUST 如实回落。
    assert_eq!(
        defs.content_hash(),
        freeze_truth().content_hash(),
        "reason=same_table_reconstruction_is_byte_identical"
    );
    assert_ne!(
        defs.content_hash(),
        defs.clone().with_unit_costs(BTreeMap::new()).content_hash(),
        "reason=truth_tail_changes_defs_hash"
    );
    // `combine_content_hash` 用的是内核 `defs_hash`（不是内容层 content_hash）。
    assert_eq!(
        combine_content_hash(7, defs.content_hash()),
        combine_content_hash(7, freeze_truth().content_hash()),
        "reason=combined_content_hash_uses_core_defs_hash"
    );
}

#[test]
fn missing_truth_columns_fall_back_to_neutral_tables() {
    let defs = freeze_neutral();
    assert!(defs.unit_costs().is_empty(), "reason=missing_cost_columns");
    assert!(
        defs.upgrade_costs().is_empty(),
        "reason=missing_upgrade_columns"
    );
    assert!(
        defs.production_options().is_empty(),
        "reason=missing_production_columns"
    );
    assert!(defs.hero_defs().is_empty(), "reason=missing_hero_column");
    assert!(defs.altar_defs().is_empty(), "reason=missing_altar_column");
    assert!(
        defs.town_hall_defs().is_empty(),
        "reason=missing_town_hall_column"
    );
    assert!(
        defs.tier_requirements().is_empty(),
        "reason=missing_tier_requirement_column"
    );
    // 三张真值表全空时 `0xA2` 段不追加：用空表 builder 重算哈希，
    // 字节链 MUST 逐字节不变（既有合成夹具中性路径）。
    let rebuilt = defs
        .clone()
        .with_unit_costs(BTreeMap::new())
        .with_upgrade_costs(BTreeMap::new())
        .with_production_options(BTreeMap::new());
    assert_eq!(
        defs.content_hash(),
        rebuilt.content_hash(),
        "reason=missing_columns_leave_byte_chain_unchanged"
    );
    assert_eq!(
        freeze_definitions(&ContentDefinitions::default())
            .expect("reason=neutral_freeze_ok")
            .content_hash(),
        FrozenDefinitions::empty().content_hash(),
        "reason=empty_content_definitions_are_neutral"
    );
}

#[test]
fn category_truth_comes_from_export_classification_columns() {
    let defs = freeze_truth();
    let unit = definition_id("U001");
    let second_unit = definition_id("U002");
    assert!(defs.is_hero(unit), "reason=hero_abil_list_column");
    assert!(defs.hero_defs().contains(&unit), "reason=hero_registered");
    assert!(!defs.is_hero(second_unit), "reason=placeholder_ignored");
    assert!(defs.is_town_hall(unit), "reason=type_column_token");
    assert!(
        defs.town_hall_defs().contains(&unit),
        "reason=town_hall_registered"
    );
    // 本夹具无 `isAltar` 列：祭坛集合空表显式中性。
    assert!(!defs.is_altar(unit), "reason=no_altar_column");
    assert!(defs.altar_defs().is_empty(), "reason=altar_degraded");
    // 本机合法导出表无 T2/T3 门槛真值列，但有 `heroAbilList` 英雄类别列：
    // tier 需求是「真值缺列时的显式无门槛中性登记」，把英雄 DefId 登记为
    // T1，不臆造经典 T2/T3 门槛（ADR 0004）。
    assert_eq!(
        defs.tier_requirement(unit),
        Some(TownHallTier::T1),
        "reason=hero_column_registers_explicit_no_threshold"
    );
    assert_eq!(
        defs.tier_requirements(),
        &BTreeMap::from([(unit, TownHallTier::T1)]),
        "reason=tier_requirements_from_hero_column"
    );
    assert_eq!(
        defs.tier_requirement(second_unit),
        None,
        "reason=placeholder_hero_column_is_not_registered"
    );
    // 走 with_hero_revive / with_town_hall_upgrade 时常量沿用已注入值，
    // 不因类别登记覆盖机制数值段的真值。
    assert_eq!(defs.revive_constants(), &SYNTHETIC_REVIVE_CONSTANTS);
    assert_eq!(defs.town_hall_constants(), &SYNTHETIC_TOWN_HALL_CONSTANTS);
    // 移除类别登记（其余定义不变）后哈希 MUST 如实变化：类别真值确实
    // 经既有 builder 进入定义哈希，而非只改了 getter 的形状表。
    let stripped = defs
        .clone()
        .with_hero_revive(SYNTHETIC_REVIVE_CONSTANTS, BTreeSet::new(), BTreeSet::new())
        .with_town_hall_upgrade(
            SYNTHETIC_TOWN_HALL_CONSTANTS,
            BTreeSet::new(),
            BTreeMap::new(),
        );
    assert_ne!(
        defs.content_hash(),
        stripped.content_hash(),
        "reason=category_registration_enters_defs_hash"
    );
    assert_ne!(
        freeze_neutral().hero_defs().len(),
        defs.hero_defs().len(),
        "reason=neutral_fixture_has_no_hero_column"
    );
}

#[test]
fn category_registration_does_not_override_injected_constants() {
    const MISC_JSON: &str = r#"{
      "records": [{"revive_gold_base":111,"town_hall_tier2_gold":333}]
    }"#;
    let balance = table(UNIT_BALANCE_JSON);
    let abilities = table(UNIT_ABILITIES_JSON);
    let misc = table(MISC_JSON);
    let content: ContentDefinitions = from_slk_tables(&DefinitionTables {
        unit_balance: Some(&balance),
        unit_abilities: Some(&abilities),
        misc: Some(&misc),
        destructibles: None,
        ..DefinitionTables::default()
    })
    .expect("reason=from_slk_tables_ok");
    let defs = freeze_definitions(&content).expect("reason=freeze_definitions_ok");
    // 类别登记走 with_hero_revive / with_town_hall_upgrade 时沿用已由
    // with_injected_constants 注入的 misc 真值，不回落合成常量。
    assert_eq!(
        defs.revive_constants().gold_base,
        111,
        "reason=revive_constant_not_overridden"
    );
    assert_eq!(
        defs.town_hall_constants().tier2_gold,
        333,
        "reason=town_hall_constant_not_overridden"
    );
    assert_eq!(defs.hero_defs().len(), 1, "reason=hero_still_registered");
    assert_eq!(
        defs.town_hall_defs().len(),
        1,
        "reason=town_hall_still_registered"
    );
}

/// 形态①不变量：正式态 MUST 同时满足「gold_cost 真值同源 + 哈希非空段」。
fn truth_freeze_is_effective(defs: &FrozenDefinitions, omitted_hash: u64, unit: u32) -> bool {
    defs.unit_cost(unit)
        .is_some_and(|cost| cost.gold_cost == 135)
        && defs.content_hash() != omitted_hash
}

#[test]
fn reverse_validation_omitted_or_broken_gold_cost_fails_the_same_assertion() {
    let formal = freeze_truth();
    let unit = definition_id("U001");
    // 缺陷态 A：模拟把 `with_unit_costs` 从 builder 链刻意移除（空表）。
    let omitted = formal.clone().with_unit_costs(BTreeMap::new());
    let omitted_hash = omitted.content_hash();
    assert!(
        truth_freeze_is_effective(&formal, omitted_hash, unit),
        "reason=formal_injection_is_effective"
    );
    assert!(
        !truth_freeze_is_effective(&omitted, omitted_hash, unit),
        "reason=omitted_unit_costs_must_fail"
    );
    assert!(
        omitted.unit_costs().is_empty(),
        "reason=omitted_injection_collapses_to_empty_table"
    );

    // 缺陷态 B：模拟改坏真值编码值（gold_cost 被写坏）。
    let mut broken = formal.unit_costs().clone();
    broken.insert(
        unit,
        UnitCostDef {
            gold_cost: 0,
            ..UnitCostDef::default()
        },
    );
    let defective = formal.clone().with_unit_costs(broken);
    assert!(
        !truth_freeze_is_effective(&defective, omitted_hash, unit),
        "reason=broken_gold_cost_must_fail"
    );

    // 元断言：正式态与两种缺陷态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal.content_hash(),
        omitted.content_hash(),
        "reason=omitted_state_is_distinguishable"
    );
    assert_ne!(
        formal.content_hash(),
        defective.content_hash(),
        "reason=broken_state_is_distinguishable"
    );
    assert_ne!(
        formal
            .unit_cost(unit)
            .expect("reason=formal_cost")
            .gold_cost,
        defective
            .unit_cost(unit)
            .expect("reason=defective_cost")
            .gold_cost,
        "reason=gold_cost_values_differ"
    );
}
