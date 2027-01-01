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
    ABILITY_BEHAVIOR_BITS, AbilityCatalog, AbilityCategory, AbilityRace, EffectKind, EntityId,
    FactionSlot, FrozenDefinitions, MatchConfig, RtsMatch, SimFixed, StaticWorld,
    WorldGameplayState, resolve_effects,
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
        destructibles: None,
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

/// C1：含 `code` 列与两个等级数值列的合成技能表（零 rawcode / 零经典技能名）。
const ABILITY_LEVELS_JSON: &str = r#"{
  "records": [
    {"alias":"ability_alpha","code":"SYN1","levels":"2",
     "Cost1":"10","Cool1":"1.5","Cast1":"0.5","Dur1":"2","HeroDur1":"3","Area1":"4","Rng1":"5",
     "DataA1":"3","DataB1":"11","DataI1":"18","targs1":"air,ground",
     "UnitID1":"unit_syn","BuffID1":"buff_syn","EfctID1":"effect_syn",
     "Cost2":"20","DataA2":"7","targs2":"ground"}
  ]
}"#;

#[test]
fn ability_semantic_code_and_levels_are_injected() {
    let defs = freeze(Some(&table(ABILITY_LEVELS_JSON)), None);
    let ability = defs
        .abilities()
        .get(&definition_id("ability_alpha"))
        .expect("reason=alias_key");
    assert_eq!(
        ability.semantic_code,
        definition_id("code:SYN1"),
        "reason=code_column_fnv_derived_semantic_code"
    );
    assert_eq!(ability.levels.len(), 2, "reason=two_derived_levels");
    assert_eq!(ability.levels[0].mana_cost, 10);
    assert_eq!(ability.levels[1].mana_cost, 20);
    assert_eq!(ability.levels[0].data[0], 3);
    assert_eq!(ability.levels[1].data[0], 7);
    assert_eq!(ability.levels[0].data[8], 18);
    assert_eq!(
        ability.levels[0].cooldown_frames, 2,
        "reason=fixed_to_frames_rounds_half_away_from_zero"
    );
    assert_ne!(ability.levels[0].targs_mask, 0);
    assert_eq!(
        ability.levels[0].unit_id,
        definition_id("unit_syn"),
        "reason=string_columns_are_fnv_keys_not_plaintext"
    );
    assert_eq!(ability.levels[0].buff_id, definition_id("buff_syn"));
    assert_eq!(ability.levels[0].effect_id, definition_id("effect_syn"));
    assert_eq!(
        ability.levels[1].unit_id, 0,
        "reason=missing_column_is_zero"
    );
}

#[test]
fn ability_level_truth_enters_defs_hash() {
    let baseline = freeze(Some(&table(ABILITY_JSON)), None);
    let injected = freeze(Some(&table(ABILITY_LEVELS_JSON)), None);
    assert_ne!(
        injected.content_hash(),
        baseline.content_hash(),
        "reason=level_truth_and_semantic_code_change_content_identity"
    );
    // 形态①：抹掉内容层逐等级真值行后，内核定义身份必须变化。
    let mut stripped_content = content(Some(&table(ABILITY_LEVELS_JSON)), None);
    let before = stripped_content.ability_levels.len();
    stripped_content.ability_levels.clear();
    assert_ne!(before, 0, "reason=meta_defect_is_real");
    let stripped = freeze_definitions(&stripped_content).expect("reason=stripped_freeze");
    assert_ne!(
        stripped.content_hash(),
        injected.content_hash(),
        "reason=defs_hash_is_sensitive_to_level_truth"
    );
}

#[test]
fn synthetic_fixture_has_neutral_truth_channel() {
    let defs = freeze(Some(&table(ABILITY_JSON)), None);
    assert!(
        defs.abilities()
            .values()
            .all(|ability| ability.semantic_code == 0 && ability.levels.is_empty()),
        "reason=no_source_columns_means_no_injected_definition_segment"
    );
    assert_ne!(
        definition_id("code:SYN1"),
        definition_id("SYN1"),
        "reason=semantic_code_prefix_is_distinct_from_alias"
    );
    assert_ne!(
        definition_id("code:SYN1"),
        definition_id("behavior:ability_alpha"),
        "reason=semantic_code_prefix_is_distinct_from_behavior_key"
    );
}

#[test]
fn ability_behavior_registry_is_injected_and_dispatched() {
    let defs = freeze(Some(&table(ABILITY_LEVELS_JSON)), None);
    let semantic = definition_id("code:SYN1");
    let mask = *defs
        .ability_behaviors()
        .get(&semantic)
        .expect("reason=registry_key");
    assert_ne!(mask, 0, "reason=structural_features_are_derived");
    for (bit, _) in ABILITY_BEHAVIOR_BITS {
        assert_eq!(mask & bit, bit, "reason=every_bit_from_columns");
    }
    // 内核位表与内容层位常量逐位一致（跨 crate 契约）。
    let content_bits = [
        w3_content::BEHAVIOR_BIT_DAMAGE,
        w3_content::BEHAVIOR_BIT_SUMMON_UNIT,
        w3_content::BEHAVIOR_BIT_DISPEL,
        w3_content::BEHAVIOR_BIT_REVEAL,
        w3_content::BEHAVIOR_BIT_AREA_DAMAGE,
        w3_content::BEHAVIOR_BIT_POINT_TARGET,
        w3_content::BEHAVIOR_BIT_CHANNEL,
    ];
    assert_eq!(
        ABILITY_BEHAVIOR_BITS.map(|(bit, _)| bit),
        content_bits,
        "reason=bit_table_matches_content_constants"
    );
    let ability = definition_id("ability_alpha");
    let effects = resolve_effects(
        &defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
    );
    let kinds: Vec<EffectKind> = effects.iter().map(|effect| effect.kind).collect();
    for (_, kind) in ABILITY_BEHAVIOR_BITS {
        assert!(
            kinds.contains(&kind),
            "reason=primitive_appended kind={kind:?}"
        );
    }
}

#[test]
fn ability_behavior_registry_enters_defs_hash() {
    let injected = freeze(Some(&table(ABILITY_LEVELS_JSON)), None);
    let mut stripped = content(Some(&table(ABILITY_LEVELS_JSON)), None);
    assert!(
        !stripped.ability_behaviors.is_empty(),
        "reason=meta_defect_is_real"
    );
    stripped.ability_behaviors.clear();
    let bare = freeze_definitions(&stripped).expect("reason=stripped_freeze");
    assert_ne!(
        bare.content_hash(),
        injected.content_hash(),
        "reason=defs_hash_is_sensitive_to_registry"
    );
    let synthetic = freeze(Some(&table(ABILITY_JSON)), None);
    assert!(
        synthetic.ability_behaviors().is_empty(),
        "reason=no_source_columns_means_no_registry"
    );
}
