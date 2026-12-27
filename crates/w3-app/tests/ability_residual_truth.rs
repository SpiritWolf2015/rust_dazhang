//! C12 专项回归：MetaData 槽位声明驱动的全量真值消费。
//!
//! 全部为内联合成定义 / 合成整数，零文件 IO / 零资产（ADR 0001 2026-12-26
//! 修订：引擎自研逻辑代码中的 rawcode 分派键属 Original code、可入库）。

use std::collections::BTreeMap;

use w3_app::definition_id;
use w3_core::ability_semantics::semantics_by_code;
use w3_core::{
    AbilityDef, AbilityLevelDef, EffectDef, EffectKind, EntityId, FrozenDefinitions,
    SpellApiAction, WorldGameplayState, action_slots_by_code, conditional_effects, resolve_effects,
    spellapi_rules_by_code,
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

fn defs_with(code: &str, slots: &[u8], data: [i64; 9]) -> (FrozenDefinitions, DefId) {
    let ability = 9501;
    let semantic = definition_id(&format!("code:{code}"));
    let table: BTreeMap<(DefId, u8), u64> = slots
        .iter()
        .map(|&slot| ((semantic, slot), 0x1234_5678))
        .collect();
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
                levels: vec![level(data)],
            },
        )],
        Vec::new(),
        Vec::new(),
    )
    .expect("reason=definitions_valid");
    let defs = if table.is_empty() {
        defs
    } else {
        defs.with_ability_meta_slots(table)
    };
    (defs, ability)
}

fn hostile() -> w3_core::CastPolarity {
    w3_core::CastPolarity {
        ally: false,
        hostile: true,
        undead: false,
    }
}

/// C19 D2：`requestSummon`→`Summon` 规则命中后追加段的期望值（测试内夹具）。
///
/// `AHwe` 只有一条 `RequestSummon` / `Summon` 规则；无 C11 静态配对时
/// `spellapi_effects()` 回落 C9 `AbilitySemantic.value_slot = 0`，故金额取
/// `level.data[0]`、持续取 `level.duration_frames`（本文件 `level()` 为 12）。
/// [取舍] `SummonUnit` 是 C9 语义段 / 声明槽位首段的种类，不是 C19 追加段。
fn summon_append(code: DefId, amount: i64) -> EffectDef {
    let rules = spellapi_rules_by_code(code);
    assert_eq!(rules.len(), 1, "reason=one_c19_request_summon_rule");
    assert_eq!(rules[0].action, SpellApiAction::RequestSummon);
    assert_eq!(rules[0].primitive, EffectKind::Summon);
    assert!(
        action_slots_by_code(code).is_none(),
        "reason=no_static_pair"
    );
    assert_eq!(
        semantics_by_code(code)
            .expect("reason=c9_semantics_present")
            .value_slot,
        0,
        "reason=value_slot_zero"
    );
    EffectDef {
        kind: EffectKind::Summon,
        amount,
        duration_frames: 12,
    }
}

#[test]
fn declared_slots_produce_one_effect_each_with_kinds_fallback() {
    // AHwe 在 213 白名单、无 C11 静态配对；C9 kinds 为 [SummonUnit]。
    let code = definition_id("code:AHwe");
    assert!(
        action_slots_by_code(code).is_none(),
        "reason=no_static_pair"
    );
    assert!(
        semantics_by_code(code).is_some(),
        "reason=c9_semantics_present"
    );
    let mut data = [0i64; 9];
    data[0] = 11;
    data[1] = 22;
    data[2] = 33;
    let (defs, ability) = defs_with("AHwe", &[0, 1, 2], data);
    let effects = conditional_effects(
        &defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
        hostile(),
    );
    // C19 D2：`AHwe` 命中 `requestSummon`→`Summon`，`level()` 的
    // `cast_frames = 1` 激活 declared 门控，追加段 `Summon(11, 12)`
    // 排在声明槽位链之前；C11 无静态配对故回落 `value_slot = 0`。
    let appended = summon_append(code, 11);
    assert_eq!(
        effects.len(),
        4,
        "reason=c19_append_plus_one_effect_per_declared_slot"
    );
    assert_eq!(effects[0], appended, "reason=c19_summon_append_head");
    assert_eq!(effects[1].kind, EffectKind::SummonUnit);
    assert_eq!(effects[1].amount, 11);
    // 无静态配对、kinds 只有 1 项，后续槽位回落 BuffStat。
    assert_eq!(effects[2].kind, EffectKind::BuffStat);
    assert_eq!(effects[2].amount, 22);
    assert_eq!(effects[3].kind, EffectKind::BuffStat);
    assert_eq!(effects[3].amount, 33);
    assert!(effects.iter().all(|effect| effect.duration_frames == 12));
}

#[test]
fn static_pair_takes_priority_over_kinds_order() {
    // AHtc 静态配对 (0,2,3)；声明 0/1/2/3，slot1 走 kinds 顺序回落。
    let code = definition_id("code:AHtc");
    assert!(action_slots_by_code(code).is_some());
    let mut data = [0i64; 9];
    data[0] = 100;
    data[1] = 7;
    data[2] = 50;
    data[3] = 25;
    let (defs, ability) = defs_with("AHtc", &[0, 1, 2, 3], data);
    let effects = conditional_effects(
        &defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
        hostile(),
    );
    // C21：`AHtc` 别名引用键展开 `thunderClap` 后新增 2 条规则，追加段在
    // 链首（Damage 配对 slot 0、BuffStat 配对首个 slot 2），其后为原 4 段
    // 声明槽位 / kinds 回落链；逐下标断言不平移元断言、不放宽口径。
    assert_eq!(effects.len(), 6, "reason=declared_slots_plus_extra");
    assert_eq!(effects[0].kind, EffectKind::Damage);
    assert_eq!(effects[0].amount, 100, "reason=c21_append_slot_zero");
    assert_eq!(effects[1].kind, EffectKind::BuffStat);
    assert_eq!(effects[1].amount, 50, "reason=c21_append_slot_two");
    assert_eq!(effects[2].kind, EffectKind::Damage);
    assert_eq!(effects[2].amount, 100);
    assert_eq!(effects[3].kind, EffectKind::BuffStat);
    assert_eq!(effects[3].amount, 7);
    assert_eq!(effects[4].kind, EffectKind::BuffStat);
    assert_eq!(effects[4].amount, 50);
    assert_eq!(effects[5].kind, EffectKind::BuffStat);
    assert_eq!(effects[5].amount, 25);
}

#[test]
fn c10_rule_with_partial_slots_still_falls_back_to_c9() {
    // C11 代码门 R2 口径：AOcl 命中 C10 规则（需 0/1/2），只声明 0
    // 时 MUST 回落 C9 基础链，不得因 D1 的声明遍历落到全量表。
    let mut data = [0i64; 9];
    data[0] = 85;
    data[1] = 4;
    let (defs, ability) = defs_with("AOcl", &[0], data);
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
        ),
        "reason=c9_base_chain_bytewise"
    );
    // 元断言：C9 基础链仍为一对 `amount == 4` 的效果，C20 追加段按 slot 0
    // 派生为 `Damage(85)`；全量表若被误用会给出单条 `Damage(85)`。
    assert_eq!(effects.len(), 3);
    assert!(effects[..2].iter().all(|effect| effect.amount == 4));
    assert_eq!(effects[2].kind, EffectKind::Damage);
    assert_eq!(effects[2].amount, 85, "reason=c20_append_slot_zero");
}

#[test]
fn unregistered_code_and_neutral_fixture_fall_back() {
    let (defs, ability) = defs_with("ZZZZ", &[0], [0i64; 9]);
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
    // 无 MetaData 声明的合成夹具逐字节回落。
    let (bare, ability2) = defs_with("AHwe", &[], [0i64; 9]);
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
        )
    );
}

#[test]
fn declared_slots_are_stably_ordered() {
    // 声明集合按 (DefId, slot) 稳定键序给出，效果链顺序与声明顺序一致；
    // C19 追加段排在该声明链之前，不混入稳定键序判据。
    let code = definition_id("code:AHwe");
    let mut data = [0i64; 9];
    data[5] = 55;
    data[0] = 10;
    let (defs, ability) = defs_with("AHwe", &[5, 0], data);
    let effects = conditional_effects(
        &defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
        hostile(),
    );
    let appended = summon_append(code, 10);
    assert_eq!(
        effects.len(),
        3,
        "reason=c19_append_plus_two_declared_slots"
    );
    assert_eq!(effects[0], appended, "reason=c19_summon_append_head");
    assert_eq!(effects[1].kind, EffectKind::SummonUnit, "reason=slot0_kind");
    assert_eq!(effects[1].amount, 10, "reason=slot0_first");
    assert_eq!(effects[2].kind, EffectKind::BuffStat, "reason=slot5_kind");
    assert_eq!(effects[2].amount, 55, "reason=slot5_second");
    assert_ne!(
        effects[1].amount, effects[2].amount,
        "reason=stable_order_is_not_constant"
    );
}
