//! 按 `openwar3` 语义注册表用 Rust 重写的第一批落地回归。
//!
//! 全部为内联合成定义 / 合成整数，零文件 IO / 零资产（ADR 0001 2026-12-26
//! 修订：引擎自研逻辑代码中的 rawcode 分派键属 Original code、可入库）。

use w3_app::{definition_id, freeze_definitions};
use w3_core::{
    AbilityDef, AbilityLevelDef, EffectKind, FrozenDefinitions, WorldGameplayState,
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
    let effects = resolve_effects(&defs, &WorldGameplayState::default(), ability);
    assert!(!effects.is_empty(), "reason=semantics_append_effects");
    assert!(
        effects.iter().any(|effect| effect.amount == 200),
        "reason=data_a_value_is_consumed"
    );
    assert!(
        effects
            .iter()
            .any(|effect| effect.duration_frames == 12),
        "reason=duration_is_consumed"
    );
    assert!(effects.iter().any(|effect| effect.kind == EffectKind::Heal));
    // 元断言：语义码未登记时不追加效果，防止上一条恒真。
    let bare = defs_with(ability, 0, vec![level(200, 12, 0)]);
    assert!(resolve_effects(&bare, &WorldGameplayState::default(), ability).is_empty());
}

#[test]
fn summon_semantics_carry_unit_id_key() {
    let ability = 9002;
    let semantic = definition_id("code:AHwe");
    let unit_key = 4242;
    let defs = defs_with(ability, semantic, vec![level(3, 60, unit_key)]);
    let effects = resolve_effects(&defs, &WorldGameplayState::default(), ability);
    let summon = effects
        .iter()
        .find(|effect| effect.kind == EffectKind::SummonUnit)
        .expect("reason=water_elemental_is_summon_semantics");
    assert_eq!(summon.amount, i64::from(unit_key), "reason=unit_id_derived_key");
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
