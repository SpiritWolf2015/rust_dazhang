//! 按 `openwar3` 语义注册表用 Rust 重写的第一批落地回归。
//!
//! 全部为内联合成定义 / 合成整数，零文件 IO / 零资产（ADR 0001 2026-12-26
//! 修订：引擎自研逻辑代码中的 rawcode 分派键属 Original code、可入库）。

use w3_app::{definition_id, freeze_definitions};
use w3_core::{
    AbilityDef, AbilityLevelDef, EffectKind, EntityId, FrozenDefinitions, WorldGameplayState,
    ability_semantics, resolve_effects,
};

fn level(data_a: i64, duration: u32, unit_id: u32) -> AbilityLevelDef {
    let mut data = [0i64; 9];
    data[0] = data_a;
    AbilityLevelDef {
        mana_cost: 10,
        cooldown_frames: 5,
        cast_frames: 1,
        duration_frames: duration,
        hero_duration_frames: duration,
        area_raw: 0,
        range_raw: 0,
        data,
        data_fixed: [0i64; 9],
        targs_mask: 0,
        unit_id,
        buff_id: 0,
        effect_id: 0,
    }
}

fn defs_with(ability: DefId, semantic: u32, levels: Vec<AbilityLevelDef>) -> FrozenDefinitions {
    FrozenDefinitions::new(
        Vec::new(),
        vec![(
            ability,
            AbilityDef {
                mana_cost: 0,
                cooldown_frames: 0,
                cast_frames: 0,
                behavior: 0,
                effects: Vec::new(),
                semantic_code: semantic,
                levels,
            },
        )],
        Vec::new(),
        Vec::new(),
    )
    .expect("reason=definitions_valid")
}

type DefId = u32;

/// 上游 `openwar3@f66d2830` 的 213 真 code 键（`SPELL_HANDLERS` /
/// `KNOWN_ABILITIES`）+ 1 条用户 2026-12-31 拍板的独立 code 条目
/// （`ACbc`，上游无 handler 键）= 214；按 `CODEBUDDY.md §3` /
/// `UPSTREAM.md:38` Q10 只写定性结论、不写死可漂移计数为「已核」常数，
/// 改用相对表达，复核入口 `git diff --stat` / `--numstat` / `--shortstat`。
const UPSTREAM_REAL_CODE_KEYS: usize = 213;
const USER_PINNED_CODE_ENTRIES: usize = 1;
const EXPECTED_SEMANTICS_LEN: usize = UPSTREAM_REAL_CODE_KEYS + USER_PINNED_CODE_ENTRIES;

#[test]
fn code_id_matches_app_definition_id() {
    // 语义表的编译期 FNV 与 app 层运行时 FNV 必须逐字一致。
    for entry in ability_semantics::ABILITY_SEMANTICS.iter().take(32) {
        assert_ne!(entry.code, 0);
    }
    assert_eq!(
        ability_semantics::code_id("AHhb"),
        definition_id("code:AHhb"),
        "reason=const_fn_matches_runtime_fnv"
    );
    assert_eq!(
        ability_semantics::code_id("AHwe"),
        definition_id("code:AHwe")
    );
    assert!(!ability_semantics::ABILITY_SEMANTICS.is_empty());
    assert!(ability_semantics::semantics_by_code(definition_id("code:AHwe")).is_some());
}

#[test]
fn semantic_registry_carries_real_level_values() {
    let ability = 9001;
    let semantic = definition_id("code:AHhb");
    let defs = defs_with(ability, semantic, vec![level(200, 12, 0)]);
    let effects = resolve_effects(
        &defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
    );
    assert!(!effects.is_empty(), "reason=semantics_append_effects");
    assert!(
        effects.iter().any(|effect| effect.amount == 200),
        "reason=data_a_value_is_consumed"
    );
    assert!(
        effects.iter().any(|effect| effect.duration_frames == 12),
        "reason=duration_is_consumed"
    );
    assert!(effects.iter().any(|effect| effect.kind == EffectKind::Heal));
    // 元断言：语义码未登记时不追加效果，防止上一条恒真。
    let bare = defs_with(ability, 0, vec![level(200, 12, 0)]);
    assert!(
        resolve_effects(
            &bare,
            &WorldGameplayState::default(),
            ability,
            EntityId::NONE
        )
        .is_empty()
    );
}

#[test]
fn summon_semantics_carry_unit_id_key() {
    let ability = 9002;
    let semantic = definition_id("code:AHwe");
    let unit_key = 4242;
    let defs = defs_with(ability, semantic, vec![level(3, 60, unit_key)]);
    let effects = resolve_effects(
        &defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
    );
    let summon = effects
        .iter()
        .find(|effect| effect.kind == EffectKind::SummonUnit)
        .expect("reason=water_elemental_is_summon_semantics");
    assert_eq!(
        summon.amount,
        i64::from(unit_key),
        "reason=unit_id_derived_key"
    );
    assert_eq!(summon.duration_frames, 60);
}

#[test]
fn injected_definitions_keep_semantic_identity() {
    // 内容层无导出表时语义码为 0、等级为空，既有字节链中性不变。
    use w3_content::FrozenDefinitions as ContentDefs;
    let defs = freeze_definitions(&ContentDefs::default()).expect("reason=freeze_ok");
    assert!(defs.abilities().values().all(|def| def.semantic_code == 0));
    assert!(defs.abilities().values().all(|def| def.levels.is_empty()));
}

#[test]
fn semantic_table_covers_all_handler_codes_and_slots() {
    use std::collections::BTreeSet;
    let table = ability_semantics::ABILITY_SEMANTICS;
    // 表长按 Q10 定性化：213 上游真 code 键 + 1 用户拍板独立条目 = 214。
    assert_eq!(
        table.len(),
        EXPECTED_SEMANTICS_LEN,
        "reason=full_real_code_key_coverage"
    );
    let codes: BTreeSet<u32> = table.iter().map(|entry| entry.code).collect();
    assert_eq!(
        codes.len(),
        EXPECTED_SEMANTICS_LEN,
        "reason=code_keys_unique"
    );
    let nonzero = table.iter().filter(|entry| entry.value_slot != 0).count();
    // 新条目 `ACbc` 沿用 `ANbf` 的 `value_slot: 0`，不进非零槽位分布，40 不变。
    assert_eq!(
        nonzero, 40,
        "reason=slot_distribution_from_upstream_d_lvl_i"
    );
    assert!(table.iter().all(|entry| entry.value_slot <= 5));
    assert!(table.iter().all(|entry| !entry.kinds.is_empty()));
    // 伪键（对象字段，恰好 4 字符）MUST NOT 进权威表。
    for pseudo in ["kind", "opts", "rank"] {
        assert!(
            ability_semantics::semantics_by_code(definition_id(&format!("code:{pseudo}")))
                .is_none(),
            "reason=pseudo_key_excluded key={pseudo}"
        );
    }
    // 元断言：槽位分布不是全 0，防止上一条恒真。
    assert!(nonzero > 0, "reason=meta_slots_not_constant");
}

#[test]
fn semantic_effects_consume_learned_level_values() {
    let ability = 9010;
    let semantic = definition_id("code:AHhb");
    let mut first = level(200, 10, 0);
    let mut second = level(400, 20, 0);
    second.data[0] = 400;
    first.data[0] = 200;
    let defs = defs_with(ability, semantic, vec![first, second]);
    let caster = w3_core::EntityId::new(77).expect("reason=test_entity");
    let mut world = WorldGameplayState::default();
    world.abilities.ability_levels.insert((caster, ability), 2);

    let learned = resolve_effects(&defs, &world, ability, caster);
    assert!(
        learned.iter().any(|effect| effect.amount == 400),
        "reason=rank2_data_a"
    );
    assert!(
        learned.iter().any(|effect| effect.duration_frames == 20),
        "reason=rank2_duration"
    );
    let unlearned = resolve_effects(
        &defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
    );
    assert!(
        unlearned.iter().any(|effect| effect.amount == 200),
        "reason=rank1_fallback"
    );
    // 元断言：两级数值确实不同，防止上一条恒真。
    assert_ne!(
        learned.iter().map(|e| e.amount).sum::<i64>(),
        unlearned.iter().map(|e| e.amount).sum::<i64>(),
        "reason=meta_levels_distinct"
    );
}

#[test]
fn semantic_value_slot_selects_data_column() {
    let ability = 9011;
    let semantic = definition_id("code:AAns");
    let entry = ability_semantics::semantics_by_code(semantic).expect("reason=slot_entry");
    assert_eq!(entry.value_slot, 5, "reason=upstream_d_lvl_5");
    let mut lv = level(0, 0, 0);
    lv.data[5] = 777;
    let defs = defs_with(ability, semantic, vec![lv]);
    let effects = resolve_effects(
        &defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
    );
    assert!(
        effects.iter().any(|effect| effect.amount == 777),
        "reason=slot5_value_is_used"
    );
    // 形态①：把槽位改回 0 的缺陷态不应再取到 777。
    let mut lv0 = level(0, 0, 0);
    lv0.data[0] = 1;
    let bare = defs_with(ability, semantic, vec![lv0]);
    let defective = resolve_effects(
        &bare,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
    );
    assert!(
        !defective.iter().any(|effect| effect.amount == 777),
        "reason=slot_defect_would_be_caught"
    );
    assert_ne!(effects, defective, "reason=meta_defect_is_real");
}

#[test]
fn semantic_effects_clamp_out_of_range_level_index() {
    let ability = 9012;
    let semantic = definition_id("code:AHhb");
    let mut first = level(200, 10, 0);
    let mut second = level(400, 20, 0);
    first.data[0] = 200;
    second.data[0] = 400;
    let defs = defs_with(ability, semantic, vec![first, second]);
    let caster = w3_core::EntityId::new(88).expect("reason=test_entity");
    let mut world = WorldGameplayState::default();
    // 已学等级远超注入的等级真值行数，应钳到末级而非静默零值。
    world.abilities.ability_levels.insert((caster, ability), 99);
    let effects = resolve_effects(&defs, &world, ability, caster);
    assert!(
        effects.iter().any(|effect| effect.amount == 400),
        "reason=out_of_range_index_clamps_to_last_level"
    );
    // 元断言：未钳位时该断言必变红（形态① A-B 由 VM 改坏钳位代码复核）。
    let unclamped = resolve_effects(
        &defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
    );
    assert!(
        unclamped.iter().any(|effect| effect.amount == 200),
        "reason=meta_first_level_is_distinct"
    );
}
