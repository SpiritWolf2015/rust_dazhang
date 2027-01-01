//! C10 专项回归：`useSpecific` 字段语义、定义层内容身份与逐 code 条件逻辑。
//!
//! 全部为内联合成定义 / 合成整数，零文件 IO / 零资产（ADR 0001 2026-12-26
//! 修订：引擎自研逻辑代码中的 rawcode 分派键属 Original code、可入库）。

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use w3_app::{definition_id, freeze_definitions};
use w3_content::metadata::{MetaData, field_tag};
use w3_content::{AbilityMetaSlotRow, DefinitionTables, SlkTable, from_slk_tables};
use w3_core::{
    AbilityDef, AbilityLevelDef, BehaviorSpec, CONDITIONAL_RULES, CastPolarity, EffectDef,
    EffectKind, EntityId, FrozenDefinitions, SCALE, SpellApiAction, WorldGameplayState,
    ability_semantics, action_slots_by_code, conditional_effects, conditional_rule,
    resolve_effects, spellapi_rules_by_code,
};

type DefId = u32;

fn meta_row(
    id: &str,
    field: &str,
    data: i64,
    use_specific: &str,
    not_specific: &str,
    display: &str,
) -> BTreeMap<String, Value> {
    let mut row = BTreeMap::new();
    row.insert("ID".to_string(), json!(id));
    row.insert("field".to_string(), json!(field));
    row.insert("data".to_string(), json!(data));
    row.insert("useSpecific".to_string(), json!(use_specific));
    row.insert("notSpecific".to_string(), json!(not_specific));
    row.insert("displayName".to_string(), json!(display));
    row.insert("type".to_string(), json!("unreal"));
    row
}

fn meta_table() -> SlkTable {
    let records = vec![
        meta_row(
            "Hbz1",
            "Data",
            1,
            "AHbz,ACbz,ANrf,ACrf",
            "",
            "WESTRING_AEVAL_HBZ1",
        ),
        meta_row(
            "Hbz2",
            "Data",
            2,
            "AHbz,ACbz,ANrf,ACrf",
            "",
            "WESTRING_AEVAL_HBZ2",
        ),
        meta_row("Ocl1", "Data", 1, "AOcl,AOhw", "", "WESTRING_AEVAL_OCL1"),
        meta_row("Ocl2", "Data", 2, "AOcl,AOhw", "", "WESTRING_AEVAL_OCL2"),
        meta_row("Ocl3", "Data", 3, "AOcl,AOhw", "", "WESTRING_AEVAL_OCL3"),
        meta_row("Hhb1", "Data", 1, "AHhb", "", "WESTRING_AEVAL_HHB1"),
        meta_row("acdn", "Cool", 0, "", "", "WESTRING_AEVAL_ACDN"),
        meta_row("Blk1", "Data", 1, "", "AHhb", "WESTRING_AEVAL_BLK1"),
    ];
    SlkTable {
        source: Some("Units/AbilityMetaData.slk".to_string()),
        columns: 7,
        rows: records.len(),
        headers: vec![
            "ID",
            "field",
            "data",
            "useSpecific",
            "notSpecific",
            "displayName",
            "type",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        record_count: records.len(),
        records,
    }
}

fn level(data: [i64; 9], data_fixed: [i64; 9], cast_frames: u32) -> AbilityLevelDef {
    AbilityLevelDef {
        mana_cost: 0,
        cooldown_frames: 5,
        cast_frames,
        duration_frames: 10,
        hero_duration_frames: 10,
        area_raw: 0,
        range_raw: 0,
        data,
        data_fixed,
        targs_mask: 0,
        unit_id: 0,
        buff_id: 0,
        effect_id: 0,
    }
}

fn defs_with(
    ability: DefId,
    code: &str,
    levels: Vec<AbilityLevelDef>,
    slots: &[(DefId, u8)],
) -> FrozenDefinitions {
    let defs = FrozenDefinitions::new(
        Vec::new(),
        vec![(
            ability,
            AbilityDef {
                mana_cost: 0,
                cooldown_frames: 0,
                cast_frames: 0,
                behavior: 0,
                effects: Vec::new(),
                semantic_code: definition_id(&format!("code:{code}")),
                levels,
            },
        )],
        Vec::new(),
        Vec::new(),
    )
    .expect("reason=definitions_valid");
    let table: BTreeMap<(DefId, u8), u64> = slots
        .iter()
        .map(|&(code_id, slot)| ((code_id, slot), field_tag("tag")))
        .collect();
    if table.is_empty() {
        defs
    } else {
        defs.with_ability_meta_slots(table)
    }
}

fn polarity(ally: bool, hostile: bool, undead: bool) -> CastPolarity {
    CastPolarity {
        ally,
        hostile,
        undead,
    }
}

/// C19 / C20 D2：`spellDamage`→`Damage` 与 `spellHeal`→`Heal` 规则命中后
/// 追加段的期望值（测试内夹具，按 `primitive` 码序稳定排列）。
///
/// 规则组登记两条：`SpellDamage` / `Damage`（C20）在前、`SpellHeal` / `Heal`
/// （C19）在后；C11 静态配对把 `Heal` 绑到 slot 0，`Damage` 无同 `kind` 配对
/// 回落 C9 `value_slot`（同为 0），故金额均取 `level.data[0]`、持续取
/// `level.duration_frames`；追加点在 `resolve_effects_with_semantics()` 链尾、
/// `conditional_effects()` 的条件段之前，不形成第二套查表口径。
fn spellapi_appends(code: DefId, amount: i64, duration_frames: u32) -> [EffectDef; 2] {
    let rules = spellapi_rules_by_code(code);
    assert_eq!(rules.len(), 2, "reason=c19_spellheal_plus_c20_spell_damage");
    assert_eq!(rules[0].action, SpellApiAction::SpellDamage);
    assert_eq!(rules[0].primitive, EffectKind::Damage);
    assert_eq!(rules[1].action, SpellApiAction::SpellHeal);
    assert_eq!(rules[1].primitive, EffectKind::Heal);
    let pair = action_slots_by_code(code).expect("reason=static_slot_present");
    assert_eq!(pair.actions.len(), 1, "reason=one_static_slot");
    assert_eq!(pair.actions[0].kind, EffectKind::Heal);
    assert_eq!(pair.actions[0].slot, 0, "reason=heal_slot_zero");
    [
        EffectDef {
            kind: EffectKind::Damage,
            amount,
            duration_frames,
        },
        EffectDef {
            kind: EffectKind::Heal,
            amount,
            duration_frames,
        },
    ]
}

#[test]
fn metadata_use_specific_routes_fields_and_slots() {
    let meta = MetaData::from_table(&meta_table()).expect("reason=meta_parse_ok");
    assert!(meta.field_belongs_to("AHbz", "Hbz1"));
    assert!(
        meta.field_belongs_to("ahbz", "Hbz1"),
        "reason=case_insensitive"
    );
    assert!(!meta.field_belongs_to("AOcl", "Hbz1"));
    assert!(
        meta.field_belongs_to("AHhb", "acdn"),
        "reason=generic_field"
    );
    assert!(
        !meta.field_belongs_to("AHhb", "Blk1"),
        "reason=not_specific"
    );
    assert!(!meta.field_belongs_to("missing", "Hbz1"));
    let slots = meta.data_slots();
    assert!(!slots.is_empty());
    assert!(
        slots
            .iter()
            .any(|slot| slot.code == "AHbz" && slot.slot == 0)
    );
    assert!(
        slots
            .iter()
            .any(|slot| slot.code == "AOcl" && slot.slot == 2)
    );
    assert!(slots.iter().all(|slot| slot.slot <= 8));
    assert_eq!(
        slots
            .iter()
            .find(|s| s.code == "AHbz" && s.slot == 0)
            .unwrap()
            .tag,
        field_tag("WESTRING_AEVAL_HBZ1")
    );
    // 元断言：不同本地化键产生不同标签，防止标签恒 0。
    assert_ne!(field_tag("A"), field_tag("B"), "reason=tag_not_constant");
}

#[test]
fn from_slk_tables_derives_meta_slot_rows() {
    let table = meta_table();
    let defs = from_slk_tables(&DefinitionTables {
        ability_meta: Some(&table),
        destructibles: None,
        ..DefinitionTables::default()
    })
    .expect("reason=from_slk_tables_ok");
    assert!(!defs.ability_meta_slots.is_empty());
    assert!(
        defs.ability_meta_slots
            .iter()
            .any(|row| row.code == "AHbz" && row.slot == 0)
    );
    assert!(defs.ability_meta_slots.iter().all(|row| row.slot <= 8));
    let codes: BTreeSet<&str> = defs
        .ability_meta_slots
        .iter()
        .map(|row| row.code.as_str())
        .collect();
    assert!(
        codes.contains("AHbz") && codes.contains("AOcl") && codes.contains("AHhb"),
        "reason=stable_code_set"
    );
    // 缺表时槽位规格为空，既有字节链不变。
    let bare = from_slk_tables(&DefinitionTables::default()).expect("reason=bare_ok");
    assert!(bare.ability_meta_slots.is_empty());
}

#[test]
fn injected_meta_slots_change_definition_identity() {
    let code = definition_id("code:AHbz");
    let bare = defs_with(9001, "AHbz", vec![level([0; 9], [0; 9], 0)], &[]);
    let injected = defs_with(
        9001,
        "AHbz",
        vec![level([0; 9], [0; 9], 0)],
        &[(code, 0), (code, 1)],
    );
    assert_ne!(
        bare.content_hash(),
        injected.content_hash(),
        "reason=content_identity"
    );
    assert!(injected.has_meta_slot(code, 0));
    assert!(!injected.has_meta_slot(code, 2));
    assert_eq!(injected.ability_meta_slots().len(), 2);
}

#[test]
fn freeze_definitions_injects_meta_slots_from_content_rows() {
    use w3_content::FrozenDefinitions as ContentDefs;
    let code = definition_id("code:AHbz");
    let mut content = ContentDefs::default();
    content.ability_meta_slots = vec![AbilityMetaSlotRow {
        code: "AHbz".to_string(),
        slot: 0,
        tag: field_tag("WESTRING_AEVAL_HBZ1"),
        type_code: 2,
    }];
    let defs = freeze_definitions(&content).expect("reason=freeze_ok");
    assert!(
        defs.has_meta_slot(code, 0),
        "reason=code_id_matches_runtime_fnv"
    );
    assert_eq!(code, ability_semantics::code_id("AHbz"));
    // 元断言：缺行不注入、既有内容身份不变。
    let bare = freeze_definitions(&ContentDefs::default()).expect("reason=freeze_bare_ok");
    assert!(!bare.has_meta_slot(code, 0));
    assert_ne!(bare.content_hash(), defs.content_hash());
}

#[test]
fn conditional_rules_are_sorted_unique_and_slot_gated() {
    let codes: Vec<DefId> = CONDITIONAL_RULES.iter().map(|(code, _)| *code).collect();
    let unique: BTreeSet<DefId> = codes.iter().copied().collect();
    assert_eq!(codes.len(), unique.len(), "reason=rule_keys_unique");
    assert_eq!(codes.len(), 6, "reason=three_rule_families_six_codes");
    assert_eq!(
        conditional_rule(definition_id("code:AHhb")).map(|r| r.slots()),
        Some(&[0u8][..])
    );
    assert_eq!(
        conditional_rule(definition_id("code:AOcl")).map(|r| r.slots()),
        Some(&[0u8, 1, 2][..])
    );
    assert!(conditional_rule(0).is_none());
}

#[test]
fn polarity_half_damage_and_reverse() {
    let ability = 9101;
    let code = definition_id("code:AHhb");
    let mut data = [0i64; 9];
    data[0] = 200;
    let defs = defs_with(ability, "AHhb", vec![level(data, [0; 9], 0)], &[(code, 0)]);
    let world = WorldGameplayState::default();
    // C19 / C20 D2：`AHhb` 命中 `spellDamage`→`Damage` 与 `spellHeal`→`Heal`，
    // `data[0] = 200` 激活 declared 门控，追加段 `Damage(200, 10)` /
    // `Heal(200, 10)` 按 `primitive` 码序排在 C10 条件段之前（行为尾段之后）。
    let appended = spellapi_appends(code, 200, 10);

    let heal = conditional_effects(
        &defs,
        &world,
        ability,
        EntityId::NONE,
        polarity(true, false, false),
    );
    assert_eq!(heal.len(), 3, "reason=ally_living_heals_only");
    assert_eq!(heal[0], appended[0], "reason=c20_spell_damage_append_head");
    assert_eq!(heal[1], appended[1], "reason=c19_spellheal_append_head");
    assert_eq!(heal[2].kind, EffectKind::Heal);
    assert_eq!(heal[2].amount, 200, "reason=ally_living_heals_only");

    let damage = conditional_effects(
        &defs,
        &world,
        ability,
        EntityId::NONE,
        polarity(false, true, true),
    );
    assert_eq!(damage.len(), 3, "reason=hostile_undead_half_damage_only");
    assert_eq!(
        damage[0], appended[0],
        "reason=c20_spell_damage_append_head"
    );
    assert_eq!(damage[1], appended[1], "reason=c19_spellheal_append_head");
    assert_eq!(damage[2].kind, EffectKind::Damage);
    assert_eq!(damage[2].amount, 100, "reason=integer_half");

    let invalid = conditional_effects(
        &defs,
        &world,
        ability,
        EntityId::NONE,
        polarity(true, false, true),
    );
    assert_eq!(invalid.len(), 2, "reason=ally_undead_not_admitted");
    assert_eq!(invalid[0], appended[0], "reason=c20_append_only");
    assert_eq!(invalid[1], appended[1], "reason=c19_append_only");
    assert_eq!(
        invalid
            .iter()
            .filter(|effect| effect.kind == EffectKind::Damage)
            .count(),
        1,
        "reason=ally_undead_only_c20_append_damage"
    );

    // 形态①反例元断言：MetaData 未声明槽位时逐字节回落 C9 基础链 + C19/C20 追加段。
    let bare = defs_with(ability, "AHhb", vec![level(data, [0; 9], 0)], &[]);
    let fallback = conditional_effects(
        &bare,
        &world,
        ability,
        EntityId::NONE,
        polarity(false, true, true),
    );
    assert_eq!(
        fallback.len(),
        4,
        "reason=c9_damage_and_heal_chain_with_c19_c20_appends"
    );
    assert_eq!(
        fallback[0].kind,
        EffectKind::Damage,
        "reason=c9_semantic_damage"
    );
    assert_eq!(fallback[0].amount, 200, "reason=c9_semantic_amount");
    assert_eq!(
        fallback[1].kind,
        EffectKind::Heal,
        "reason=c9_semantic_heal"
    );
    assert_eq!(fallback[1].amount, 200, "reason=c9_semantic_amount");
    assert_eq!(fallback[2], appended[0], "reason=c20_append_tail");
    assert_eq!(fallback[3], appended[1], "reason=c19_append_tail");
    assert_ne!(fallback, damage, "reason=slot_gate_is_real");
}

#[test]
fn reverse_polarity_heals_undead_and_half_damages_living() {
    let ability = 9102;
    let code = definition_id("code:AUdc");
    let mut data = [0i64; 9];
    data[0] = 400;
    let defs = defs_with(ability, "AUdc", vec![level(data, [0; 9], 0)], &[(code, 0)]);
    let world = WorldGameplayState::default();
    // C19 / C20 D2：`AUdc` 命中 `spellDamage`→`Damage` 与 `spellHeal`→`Heal`，
    // 追加段 `Damage(400, 10)` / `Heal(400, 10)` 在条件段之前。
    let appended = spellapi_appends(code, 400, 10);
    let heal = conditional_effects(
        &defs,
        &world,
        ability,
        EntityId::NONE,
        polarity(true, false, true),
    );
    assert_eq!(heal.len(), 3, "reason=reverse_polarity_heals_undead");
    assert_eq!(heal[0], appended[0], "reason=c20_spell_damage_append_head");
    assert_eq!(heal[1], appended[1], "reason=c19_spellheal_append_head");
    assert_eq!(heal[2].kind, EffectKind::Heal);
    assert_eq!(heal[2].amount, 400);
    let damage = conditional_effects(
        &defs,
        &world,
        ability,
        EntityId::NONE,
        polarity(false, true, false),
    );
    assert_eq!(
        damage.len(),
        3,
        "reason=reverse_polarity_half_damages_living"
    );
    assert_eq!(
        damage[0], appended[0],
        "reason=c20_spell_damage_append_head"
    );
    assert_eq!(damage[1], appended[1], "reason=c19_spellheal_append_head");
    assert_eq!(damage[2].kind, EffectKind::Damage);
    assert_eq!(damage[2].amount, 200);
}

#[test]
fn wave_rule_emits_one_effect_per_wave() {
    let ability = 9103;
    let code = definition_id("code:AHbz");
    let mut data = [0i64; 9];
    data[0] = 6;
    data[1] = 30;
    let defs = defs_with(
        ability,
        "AHbz",
        vec![level(data, [0; 9], 30)],
        &[(code, 0), (code, 1)],
    );
    let effects = conditional_effects(
        &defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
        polarity(false, true, false),
    );
    // C21：`AHbz` 展开 `waveField` helper 后新增 1 条 `AddSpellField`→`Wave`
    // 规则，追加段在链首（无 `CODE_ACTION_SLOTS` 配对、回落 `value_slot=0`
    // 取 `data[0]=6`），其后为 C10 条件段的 6 段波次（金额 `data[1]=30`）。
    assert_eq!(effects.len(), 7, "reason=data_a_wave_count");
    assert_eq!(effects[0].kind, EffectKind::Wave);
    assert_eq!(effects[0].amount, 6, "reason=c21_append_slot_zero");
    assert_eq!(effects[0].duration_frames, 10, "reason=c21_append_duration");
    assert!(
        effects[1..]
            .iter()
            .all(|effect| effect.kind == EffectKind::Wave)
    );
    assert!(effects[1..].iter().all(|effect| effect.amount == 30));
    assert!(
        effects[1..]
            .iter()
            .all(|effect| effect.duration_frames == 30)
    );
    // 元断言：少声明一个槽位则规则不激活、回落 C9 单波链。
    let partial = defs_with(ability, "AHbz", vec![level(data, [0; 9], 30)], &[(code, 0)]);
    let fallback = conditional_effects(
        &partial,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
        polarity(false, true, false),
    );
    // C21 追加段在 C10 规则不激活时同样保留：追加段 + C9 单波链。
    assert_eq!(
        fallback.len(),
        2,
        "reason=c9_single_wave_chain_with_c21_append"
    );
    assert_eq!(fallback[0].kind, EffectKind::Wave);
    assert_eq!(fallback[0].amount, 6, "reason=c21_append_slot_zero");
    assert_eq!(fallback[1].kind, EffectKind::Wave);
}

#[test]
fn chain_rule_decays_each_hop_with_fixed_point_math() {
    let ability = 9104;
    let code = definition_id("code:AOcl");
    let mut data = [0i64; 9];
    data[0] = 85;
    data[1] = 4;
    let mut data_fixed = [0i64; 9];
    data_fixed[2] = SCALE * 15 / 100; // 0.15 的 Q47.16 raw
    let defs = defs_with(
        ability,
        "AOcl",
        vec![level(data, data_fixed, 0)],
        &[(code, 0), (code, 1), (code, 2)],
    );
    let effects = conditional_effects(
        &defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
        polarity(false, true, false),
    );
    // C20 `SpellDamage`→`Damage` 追加段 1 段在基础链链首（条件段激活时
    // 切到不含语义段的基础链），其后为 C10 精确规则的 4 段弹射链。
    assert_eq!(effects.len(), 5, "reason=data_b_bounce_count");
    assert_eq!(effects[0].kind, EffectKind::Damage);
    assert_eq!(effects[0].amount, 85, "reason=c20_append_slot_zero");
    assert_eq!(effects[0].duration_frames, 10, "reason=c20_append_duration");
    assert_eq!(effects[1].kind, EffectKind::Damage);
    assert_eq!(effects[1].amount, 85, "reason=c10_chain_head");
    assert!(
        effects[2..]
            .iter()
            .all(|effect| effect.kind == EffectKind::ChainBounce)
    );
    let amounts: Vec<i64> = effects.iter().map(|effect| effect.amount).collect();
    assert!(
        amounts[1..].windows(2).all(|pair| pair[0] > pair[1]),
        "reason=decay_per_hop"
    );
    assert_eq!(
        amounts[2],
        85 * (SCALE - SCALE * 15 / 100) / SCALE,
        "reason=fixed_math"
    );
    // 形态①反例元断言：衰减为 0 时各跳相等，证明衰减真被消费。
    let flat = defs_with(
        ability,
        "AOcl",
        vec![level(data, [0; 9], 0)],
        &[(code, 0), (code, 1), (code, 2)],
    );
    let flat_amounts: Vec<i64> = conditional_effects(
        &flat,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
        polarity(false, true, false),
    )
    .iter()
    .map(|effect| effect.amount)
    .collect();
    assert!(
        flat_amounts.windows(2).all(|pair| pair[0] == pair[1]),
        "reason=no_decay_is_flat"
    );
    assert_ne!(amounts, flat_amounts, "reason=decay_is_real");
}

#[test]
fn conditional_chain_keeps_behavior_tail_effects() {
    // 代码门 residual 4：`def.behavior != 0` 时行为尾段在语义段之后追加，
    // 条件效果链 MUST NOT 按「语义段在链尾」的位置假设把尾段截断掉。
    let ability = 9105;
    let code = definition_id("code:AHhb");
    let mut data = [0i64; 9];
    data[0] = 200;
    let mut slots = BTreeMap::new();
    slots.insert((code, 0), field_tag("tag"));
    let defs = FrozenDefinitions::new(
        Vec::new(),
        vec![(
            ability,
            AbilityDef {
                mana_cost: 0,
                cooldown_frames: 0,
                cast_frames: 0,
                behavior: 999,
                effects: Vec::new(),
                semantic_code: code,
                levels: vec![level(data, [0; 9], 0)],
            },
        )],
        Vec::new(),
        Vec::new(),
    )
    .expect("reason=definitions_valid")
    .with_ability_meta_slots(slots);
    let mut world = WorldGameplayState::default();
    world.behaviors.insert(
        999,
        BehaviorSpec {
            id: 999,
            extra_effect: EffectDef {
                kind: EffectKind::Stun,
                amount: 7,
                duration_frames: 3,
            },
        },
    );
    // C19 / C20 D2：`AHhb` 命中 `spellDamage`→`Damage` 与 `spellHeal`→`Heal`
    // 两条规则，追加段按 `primitive` 码序在行为尾段之后、C10 条件段之前；
    // `base` 的语义段 / 行为尾段 / 追加段位置如实断言。
    let appended = spellapi_appends(code, 200, 10);
    let effects = conditional_effects(
        &defs,
        &world,
        ability,
        EntityId::NONE,
        polarity(true, false, false),
    );
    assert_eq!(
        effects.len(),
        4,
        "reason=c19_c20_appends_plus_tail_and_conditional"
    );
    assert_eq!(
        effects[0].kind,
        EffectKind::Stun,
        "reason=behavior_tail_first"
    );
    assert_eq!(effects[0].amount, 7, "reason=behavior_tail_preserved");
    assert_eq!(
        effects[1], appended[0],
        "reason=c20_append_after_behavior_tail"
    );
    assert_eq!(
        effects[2], appended[1],
        "reason=c19_append_after_behavior_tail"
    );
    assert_eq!(
        effects[3].kind,
        EffectKind::Heal,
        "reason=conditional_segment_present"
    );
    assert_eq!(effects[3].amount, 200, "reason=conditional_segment_present");
    assert!(
        effects
            .iter()
            .any(|effect| effect.kind == EffectKind::Heal && effect.amount == 200),
        "reason=conditional_segment_present"
    );
    assert!(
        effects
            .iter()
            .any(|effect| effect.kind == EffectKind::Stun && effect.amount == 7),
        "reason=behavior_tail_preserved"
    );
    // 元断言：基础链确实带行为尾段，证明上一条不是恒真。
    let base = resolve_effects(&defs, &world, ability, EntityId::NONE);
    assert!(base.iter().any(|effect| effect.kind == EffectKind::Stun));
    assert_eq!(
        base.len(),
        5,
        "reason=semantic_pair_plus_behavior_tail_plus_c19_c20_appends"
    );
    assert_eq!(
        base[0].kind,
        EffectKind::Damage,
        "reason=c9_semantic_damage"
    );
    assert_eq!(base[0].amount, 200, "reason=c9_semantic_amount");
    assert_eq!(base[1].kind, EffectKind::Heal, "reason=c9_semantic_heal");
    assert_eq!(base[1].amount, 200, "reason=c9_semantic_amount");
    assert_eq!(
        base[2].kind,
        EffectKind::Stun,
        "reason=behavior_tail_preserved"
    );
    assert_eq!(base[2].amount, 7, "reason=behavior_tail_preserved");
    assert_eq!(base[3], appended[0], "reason=c20_append_tail");
    assert_eq!(base[4], appended[1], "reason=c19_append_tail");
}
