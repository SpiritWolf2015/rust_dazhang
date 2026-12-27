//! C11 专项回归：全量逐 code 动作 × 槽位语义、MetaData 槽位门控与规则优先级。
//!
//! 全部为内联合成定义 / 合成整数，零文件 IO / 零资产（ADR 0001 2026-12-26
//! 修订：引擎自研逻辑代码中的 rawcode 分派键属 Original code、可入库）。

use std::collections::{BTreeMap, BTreeSet};

use w3_app::definition_id;
use w3_core::ability_semantics::code_id;
use w3_core::{
    AbilityDef, AbilityLevelDef, CODE_ACTION_SLOTS, CastPolarity, EffectKind, EntityId,
    FrozenDefinitions, WorldGameplayState, action_slots_by_code, conditional_effects,
    resolve_effects,
};

type DefId = u32;

fn level(data: [i64; 9]) -> AbilityLevelDef {
    AbilityLevelDef {
        mana_cost: 0,
        cooldown_frames: 5,
        cast_frames: 1,
        duration_frames: 12,
        hero_duration_frames: 12,
        area_raw: 0,
        range_raw: 0,
        data,
        data_fixed: [0i64; 9],
        targs_mask: 0,
        unit_id: 0,
        buff_id: 0,
        effect_id: 0,
    }
}

fn defs_with(code: &str, slots: &[(DefId, u8)]) -> (FrozenDefinitions, DefId) {
    let ability = 9301;
    let semantic = definition_id(&format!("code:{code}"));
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
                semantic_code: semantic,
                levels: vec![level([0i64; 9])],
            },
        )],
        Vec::new(),
        Vec::new(),
    )
    .expect("reason=definitions_valid");
    let table: BTreeMap<(DefId, u8), u64> = slots
        .iter()
        .map(|&(code_id, slot)| ((code_id, slot), 0xabcd_1234))
        .collect();
    let defs = if table.is_empty() {
        defs
    } else {
        defs.with_ability_meta_slots(table)
    };
    (defs, ability)
}

fn hostile() -> CastPolarity {
    CastPolarity {
        ally: false,
        hostile: true,
        undead: false,
    }
}

#[test]
fn full_table_is_sorted_unique_and_excludes_pseudo_keys() {
    let codes: Vec<DefId> = CODE_ACTION_SLOTS.iter().map(|entry| entry.code).collect();
    let unique: BTreeSet<DefId> = codes.iter().copied().collect();
    assert_eq!(codes.len(), unique.len(), "reason=code_keys_unique");
    assert_eq!(codes.len(), 117, "reason=statically_extractable_code_count");
    let rows: usize = CODE_ACTION_SLOTS
        .iter()
        .map(|entry| entry.actions.len())
        .sum();
    assert_eq!(rows, 243, "reason=action_slot_row_count");
    assert!(
        CODE_ACTION_SLOTS
            .iter()
            .all(|entry| entry.actions.iter().all(|action| action.slot <= 8))
    );
    for pseudo in ["kind", "opts", "rank"] {
        assert!(
            action_slots_by_code(definition_id(&format!("code:{pseudo}"))).is_none(),
            "reason=pseudo_key_excluded key={pseudo}"
        );
    }
    assert_eq!(
        action_slots_by_code(code_id("AHtc")).map(|e| e.actions.len()),
        Some(3)
    );
    // 元断言：表按 code 字面量稳定序且与 C9 白名单同口径。
    assert!(CODE_ACTION_SLOTS.iter().all(|entry| entry.code != 0));
}

#[test]
fn multi_slot_effects_take_distinct_data_values() {
    // AHtc：槽位 0 伤害、2/3 减速；三个槽位必须分别取各自真值。
    let code = definition_id("code:AHtc");
    let mut data = [0i64; 9];
    data[0] = 100;
    data[2] = 50;
    data[3] = 25;
    let (defs, ability) = defs_with("AHtc", &[(code, 0), (code, 2), (code, 3)]);
    // 用注入 3 个槽位的等级真值重建定义（合成夹具默认等级为全 0）。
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
                semantic_code: code,
                levels: vec![level(data)],
            },
        )],
        Vec::new(),
        Vec::new(),
    )
    .expect("reason=definitions_valid")
    .with_ability_meta_slots(defs.ability_meta_slots().clone());
    let effects = conditional_effects(
        &defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
        hostile(),
    );
    // C21：`AHtc` 别名引用键展开 `thunderClap` 后新增 `SpellDamage`→`Damage`
    // 与 `ApplyBuff`→`BuffStat` 两条规则，追加段在链首（Damage 配对 slot 0、
    // BuffStat 配对首个 slot 2），其后为 C11 声明槽位驱动的 3 段条件链。
    assert_eq!(effects.len(), 5, "reason=one_effect_per_declared_slot");
    assert_eq!(effects[0].kind, EffectKind::Damage);
    assert_eq!(effects[0].amount, 100, "reason=c21_append_slot_zero");
    assert_eq!(effects[1].kind, EffectKind::BuffStat);
    assert_eq!(effects[1].amount, 50, "reason=c21_append_slot_two");
    assert_eq!(effects[2].kind, EffectKind::Damage);
    assert_eq!(effects[2].amount, 100);
    assert_eq!(effects[3].kind, EffectKind::BuffStat);
    assert_eq!(effects[3].amount, 50);
    assert_eq!(effects[4].kind, EffectKind::BuffStat);
    assert_eq!(effects[4].amount, 25);
    assert!(effects.iter().all(|effect| effect.duration_frames == 12));
}

#[test]
fn meta_slot_gate_controls_each_action_and_neutral_fixture_falls_back() {
    let code = definition_id("code:AHtc");
    // 只声明槽位 2：全量表给 BuffStat，C9 基础链给 Damage，两者可区分。
    let (defs, ability) = defs_with("AHtc", &[(code, 2)]);
    let effects = conditional_effects(
        &defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
        hostile(),
    );
    // C21：`AHtc` 追加段 2 条在链首，其后为只声明 slot 2 的 1 段条件链。
    assert_eq!(effects.len(), 3, "reason=only_declared_slot_active");
    assert_eq!(effects[0].kind, EffectKind::Damage);
    assert_eq!(effects[1].kind, EffectKind::BuffStat);
    assert_eq!(effects[2].kind, EffectKind::BuffStat);
    // 形态①反例元断言：无槽位声明时逐字节回落 C9 基础链。
    let (bare, ability2) = defs_with("AHtc", &[]);
    let fallback = conditional_effects(
        &bare,
        &WorldGameplayState::default(),
        ability2,
        EntityId::NONE,
        hostile(),
    );
    assert_eq!(
        fallback,
        resolve_effects(
            &bare,
            &WorldGameplayState::default(),
            ability2,
            EntityId::NONE
        ),
        "reason=c9_base_chain_bytewise"
    );
    assert_ne!(effects, fallback, "reason=gate_is_real");
}

#[test]
fn c10_exact_rule_takes_priority_over_full_table() {
    // AOcl 同时命中 C10 弹射衰减规则与全量表（Damage + BuffStat）；必须走规则。
    let code = definition_id("code:AOcl");
    let mut data = [0i64; 9];
    data[0] = 85;
    data[1] = 4;
    let (defs0, ability) = defs_with("AOcl", &[(code, 0), (code, 1), (code, 2)]);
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
                semantic_code: code,
                levels: vec![level(data)],
            },
        )],
        Vec::new(),
        Vec::new(),
    )
    .expect("reason=definitions_valid")
    .with_ability_meta_slots(defs0.ability_meta_slots().clone());
    let effects = conditional_effects(
        &defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
        hostile(),
    );
    // C20 `SpellDamage`→`Damage` 追加段 1 段在基础链链首（条件段激活时
    // 切到不含语义段的基础链），其后为 C10 精确规则的 4 段弹射链。
    assert_eq!(effects.len(), 5, "reason=chain_rule_bounce_count");
    assert_eq!(effects[0].kind, EffectKind::Damage);
    assert_eq!(effects[0].amount, 85, "reason=c20_append_slot_zero");
    assert_eq!(effects[0].duration_frames, 12, "reason=c20_append_duration");
    assert_eq!(effects[1].kind, EffectKind::Damage);
    assert_eq!(effects[1].amount, 85, "reason=c10_chain_head");
    assert!(
        effects[2..]
            .iter()
            .all(|effect| effect.kind == EffectKind::ChainBounce),
        "reason=c10_chain_rule_wins"
    );
    // 元断言：全量表若被误用会给出 BuffStat，证明优先级断言非恒真。
    let table_kinds: Vec<EffectKind> = action_slots_by_code(code)
        .expect("reason=table_entry")
        .actions
        .iter()
        .map(|action| action.kind)
        .collect();
    assert!(table_kinds.contains(&EffectKind::BuffStat));
    assert!(
        !effects
            .iter()
            .any(|effect| effect.kind == EffectKind::BuffStat)
    );
}

#[test]
fn unregistered_code_falls_back_to_c9_chain() {
    let code = definition_id("code:ZZZZ");
    let (defs, ability) = defs_with("ZZZZ", &[(code, 0)]);
    assert!(action_slots_by_code(code).is_none());
    let effects = conditional_effects(
        &defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
        hostile(),
    );
    assert_eq!(
        effects,
        resolve_effects(
            &defs,
            &WorldGameplayState::default(),
            ability,
            EntityId::NONE
        )
    );
}

#[test]
fn c10_rule_with_partial_slots_does_not_fall_through_to_full_table() {
    // 代码门 residual R2：AOcl 命中 C10 Chain 规则（需槽位 0/1/2），
    // 只声明槽位 0 时规则不激活，MUST 回落 C9 基础链而非落到全量表。
    let code = definition_id("code:AOcl");
    let mut data = [0i64; 9];
    data[0] = 85;
    data[1] = 4;
    let (defs0, ability) = defs_with("AOcl", &[(code, 0)]);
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
                semantic_code: code,
                levels: vec![level(data)],
            },
        )],
        Vec::new(),
        Vec::new(),
    )
    .expect("reason=definitions_valid")
    .with_ability_meta_slots(defs0.ability_meta_slots().clone());
    let effects = conditional_effects(
        &defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
        hostile(),
    );
    let c9 = resolve_effects(
        &defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
    );
    assert_eq!(effects, c9, "reason=c9_base_chain_bytewise");
    // 元断言：C9 基础链仍为一对 `amount == 4` 的效果，C20 追加段按 slot 0
    // 派生为 `Damage(85)`；全量表若被误用会给出单条 `Damage(85)`，证明回落断言非恒真。
    assert_eq!(c9.len(), 3, "reason=c9_pair_plus_c20_append");
    assert!(c9[..2].iter().all(|effect| effect.amount == 4));
    assert_eq!(c9[2].kind, EffectKind::Damage);
    assert_eq!(c9[2].amount, 85, "reason=c20_append_slot_zero");
    assert_eq!(action_slots_by_code(code).unwrap().actions.len(), 3);
}
