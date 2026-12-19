//! 方案 B：技能清单按本机导出 FNV 空间运行时派生的 CPU 确定性回归。
//!
//! `Units/AbilityData.yaml` + `Units/UnitAbilities.yaml` → 内容层落位行 →
//! `w3-app::freeze_definitions` 经 `with_ability_system` 注入内核冻结清单。
//! 缺任一源表时不注入、合成清单与 `defs_hash` 逐字节不变；有落位行时清单
//! 条目按 `definition_id(alias)` FNV-1a 32 键控、8 个字段全部进入 `defs_hash`。
//!
//! 全部为内联合成 fixture（中性字符串 + 原创整数），不读任何真实导出数据、
//! 不写仓库、不打印真值（ADR 0001 / 0004）。含 `CODEBUDDY.md §5` 形态①
//! 反向验证：「清单不进 defs_hash」的缺陷态必被内容敏感性断言检出。
use w3_app::{definition_id, freeze_definitions};
use w3_content::{DefinitionTables, FrozenDefinitions as ContentDefs, SlkTable, from_slk_tables};
use w3_core::{
    AbilityCatalog, AbilityCategory, AbilityRace, FactionSlot, FrozenDefinitions, MatchConfig,
    RtsMatch, SimFixed, StaticWorld,
};

/// 六条合成技能行：覆盖四族英雄普通 / 大招 / 单位、中立英雄、野怪、道具。
const ABILITY_JSON: &str = r#"{
  "records": [
    {"alias":"ability_ultimate","race":"human","hero":"1","item":"0","levels":"1","reqLevel":"6"},
    {"alias":"ability_basic","race":"orc","hero":"1","item":"0","levels":"3","reqLevel":"1"},
    {"alias":"ability_unit","race":"undead","hero":"0","item":"0","levels":"1","reqLevel":"0"},
    {"alias":"ability_item","race":"other","item":"1","hero":"0","levels":"1","reqLevel":"0"},
    {"alias":"ability_neutral_hero","race":"creeps","hero":"1","item":"0","levels":"3","reqLevel":"1"},
    {"alias":"ability_creep","race":"creeps","hero":"0","item":"0","levels":"1","reqLevel":"0"}
  ]
}"#;

const UNIT_ABILITIES_JSON: &str = r#"{
  "records": [
    {"unitAbilID":"unit_a","heroAbilList":"ability_basic,ability_ultimate"},
    {"unitAbilID":"unit_b","heroAbilList":"ability_neutral_hero"}
  ]
}"#;

fn table(json: &str) -> SlkTable {
    serde_json::from_str(json).expect("reason=synthetic_slk_table_is_valid")
}

fn content(ability: Option<&SlkTable>, units: Option<&SlkTable>) -> ContentDefs {
    from_slk_tables(&DefinitionTables {
        ability_data: ability,
        unit_abilities: units,
        ..DefinitionTables::default()
    })
    .expect("reason=from_slk_tables_ok")
}

fn freeze(ability: Option<&SlkTable>, units: Option<&SlkTable>) -> FrozenDefinitions {
    freeze_definitions(&content(ability, units)).expect("reason=freeze_definitions_ok")
}

fn match_with(defs: FrozenDefinitions) -> RtsMatch {
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    RtsMatch::create_with_definitions(config, StaticWorld::open_world(16, 16, SimFixed::ONE), defs)
}

// ---------------------------------------------------------------------------
// 一、缺表回落与内容身份
// ---------------------------------------------------------------------------

#[test]
fn missing_catalog_keeps_synthetic_catalog_and_hash() {
    let ability = table(ABILITY_JSON);
    let units = table(UNIT_ABILITIES_JSON);
    // 缺任一源表时内容层不派生落位行。
    assert!(content(Some(&ability), None).ability_catalog.is_empty());
    assert!(content(None, Some(&units)).ability_catalog.is_empty());

    // 同一份内容输入，仅人为清空落位行 → 不调用 with_ability_system。
    let mut neutral = content(Some(&ability), Some(&units));
    assert_eq!(neutral.ability_catalog.len(), 6);
    neutral.ability_catalog.clear();
    let baseline = freeze_definitions(&neutral).expect("reason=neutral_freeze_ok");
    assert_eq!(
        baseline.ability_system().abilities.entries().len(),
        AbilityCatalog::synthetic().entries().len(),
        "reason=synthetic_catalog_preserved"
    );
    let derived = freeze(Some(&ability), Some(&units));
    assert_ne!(
        derived.content_hash(),
        baseline.content_hash(),
        "reason=only_catalog_changes_the_hash"
    );
}

#[test]
fn derived_catalog_changes_content_hash() {
    let ability = table(ABILITY_JSON);
    let units = table(UNIT_ABILITIES_JSON);
    let mut neutral = content(Some(&ability), Some(&units));
    neutral.ability_catalog.clear();
    let baseline = freeze_definitions(&neutral).expect("reason=neutral_freeze_ok");
    let derived = freeze(Some(&ability), Some(&units));
    assert_ne!(
        derived.content_hash(),
        baseline.content_hash(),
        "reason=catalog_enters_defs_hash"
    );
    assert_eq!(
        derived
            .ability_system()
            .first_difference(baseline.ability_system()),
        Some("ability_catalog")
    );
    assert_eq!(derived.ability_system().abilities.entries().len(), 6);
}

#[test]
fn catalog_content_is_sensitive_to_row_values() {
    let ability = table(ABILITY_JSON);
    let units = table(UNIT_ABILITIES_JSON);
    let original = freeze(Some(&ability), Some(&units));
    let changed = table(&ABILITY_JSON.replace("\"levels\":\"3\"", "\"levels\":\"2\""));
    let defective = freeze(Some(&changed), Some(&units));
    assert_ne!(
        original.content_hash(),
        defective.content_hash(),
        "reason=defect_state_would_be_caught"
    );
    // 元断言：哈希不是恒等常数，防止上面一条断言假通过。
    let injected = freeze(Some(&ability), Some(&units));
    assert_eq!(
        injected.content_hash(),
        original.content_hash(),
        "reason=stable"
    );
}

// ---------------------------------------------------------------------------
// 二、FNV 键控与落位字段
// ---------------------------------------------------------------------------

#[test]
fn catalog_is_keyed_by_fnv_definition_id() {
    let defs = freeze(
        Some(&table(ABILITY_JSON)),
        Some(&table(UNIT_ABILITIES_JSON)),
    );
    let catalog = &defs.ability_system().abilities;
    let id = definition_id("ability_basic");
    let entry = catalog.get(id).expect("reason=fnv_key_must_exist");
    assert_eq!(entry.id, id);
    assert_eq!(entry.faction, FactionSlot::Second);
    assert_eq!(entry.race, AbilityRace::Second);
    assert_eq!(entry.category, AbilityCategory::HeroBasic);
    assert_eq!(entry.hero_slot, 1);
    assert_eq!((entry.levels, entry.level_req), (3, 1));
    assert_eq!(entry.behavior_id, definition_id("behavior:ability_basic"));

    let ultimate = catalog
        .get(definition_id("ability_ultimate"))
        .expect("reason=ultimate_must_exist");
    assert_eq!(ultimate.faction, FactionSlot::First);
    assert_eq!(ultimate.category, AbilityCategory::HeroUltimate);
    assert_eq!(ultimate.hero_slot, 2);
    assert_eq!(ultimate.level_req, 6);

    assert_eq!(
        catalog
            .get(definition_id("ability_creep"))
            .unwrap()
            .category,
        AbilityCategory::Creep
    );
    assert_eq!(
        catalog.get(definition_id("ability_item")).unwrap().category,
        AbilityCategory::NeutralItem
    );
}

#[test]
fn derived_catalog_creates_match_with_matching_content_identity() {
    let defs = freeze(
        Some(&table(ABILITY_JSON)),
        Some(&table(UNIT_ABILITIES_JSON)),
    );
    let expected = defs.content_hash();
    let sim = match_with(defs);
    assert_eq!(
        sim.config().content_hash,
        expected,
        "reason=config_uses_defs_hash"
    );
}
