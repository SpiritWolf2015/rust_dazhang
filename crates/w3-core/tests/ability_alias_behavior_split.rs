//! C16 / D1 / D2 / D3 专项回归：单一查表 helper、alias 键优先与 code 键回落、
//! 共享 handler 组形状、双实例逐帧哈希 / 快照一致、EffectKind 码表与三版本
//! 号仍 24、golden hash 两次实跑一致、中性夹具逐字节回落 C15 链。
//!
//! 形态①测试内反例元断言：恒按语义码查表 / 回落取末个非空的旧实现必失败；
//! VM 内「刻意改坏被测代码 A-B 验红」是第二证据（由主 agent 在 VM 跑，
//! 本文件只保证可失败）。全部为内联合成原创整数，零文件 IO、零资产、
//! 零外部依赖、零新增权威运行态字段（ADR 0001 / 0002 / 0004）。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::ability_semantics::code_id;
use w3_core::{
    ABILITY_BEHAVIOR_BITS, AbilityDef, AbilityLevelDef, Command, CommandKind, DefId, EffectDef,
    EffectKind, EntityId, Frame, FrozenDefinitions, GameplayCommand, GameplayCommandKind,
    MatchConfig, RtsMatch, SHARED_HANDLER_FROST_ARMOR, SHARED_HANDLER_NONE, SHARED_HANDLER_SHAPES,
    SHARED_HANDLER_STORM_BOLT, SHARED_HANDLER_THUNDER_CLAP, SIM_VERSION, SNAPSHOT_VERSION,
    SimFixed, StaticWorld, WorldGameplayState, area_wave_rule, behavior_mask, declared_area_raw,
    decode_effect_kind, effect_kind_code, resolve_effects, resolve_effects_with_semantics,
    rule_active, shared_handler_shape, shared_handler_shape_active, shared_rule_shape,
};

const ABILITY_FIRST: DefId = 9601;
const ABILITY_LAST: DefId = 9602;
const ABILITY_FALLBACK: DefId = 9603;
/// 合成语义码，刻意不在 C9 语义白名单内，令效果链只含行为原语。
const CODE: DefId = 0xC0DE_0001;
/// alias 键掩码（SummonUnit | Channel）。
const MASK_ALIAS: u64 = (1 << 1) | (1 << 6);
/// code 回落键掩码（Damage | Reveal）。
const MASK_CODE: u64 = (1 << 0) | (1 << 3);

fn ability(code: DefId) -> AbilityDef {
    AbilityDef {
        mana_cost: 0,
        cooldown_frames: 0,
        cast_frames: 0,
        behavior: 0,
        effects: Vec::new(),
        semantic_code: code,
        levels: Vec::new(),
    }
}

fn definitions(behaviors: BTreeMap<DefId, u64>) -> FrozenDefinitions {
    let abilities = vec![
        (ABILITY_FIRST, ability(CODE)),
        (ABILITY_LAST, ability(CODE)),
        (ABILITY_FALLBACK, ability(CODE)),
    ];
    let defs = FrozenDefinitions::new(Vec::new(), abilities, Vec::new(), Vec::new())
        .expect("reason=definitions_valid");
    if behaviors.is_empty() {
        defs
    } else {
        defs.with_ability_behaviors(behaviors)
    }
}

fn alias_table() -> BTreeMap<DefId, u64> {
    BTreeMap::from([
        (ABILITY_FIRST, MASK_ALIAS),
        (ABILITY_LAST, MASK_CODE),
        (CODE, MASK_CODE),
    ])
}

fn kinds(defs: &FrozenDefinitions, ability: DefId) -> Vec<EffectKind> {
    resolve_effects(
        defs,
        &WorldGameplayState::default(),
        ability,
        EntityId::NONE,
    )
    .iter()
    .map(|effect| effect.kind)
    .collect()
}

/// 形态①反例：恒按语义码查表、不做 alias 优先的旧实现。
fn legacy_code_only(defs: &FrozenDefinitions, _ability: DefId, code: DefId) -> Option<u64> {
    defs.ability_behaviors().get(&code).copied()
}

/// 形态①反例：恒按语义码掩码追加原语的旧效果链。
fn legacy_code_only_kinds(defs: &FrozenDefinitions, code: DefId) -> Vec<EffectKind> {
    let mask = legacy_code_only(defs, 0, code).unwrap_or(0);
    ABILITY_BEHAVIOR_BITS
        .iter()
        .filter(|(bit, _)| mask & *bit != 0)
        .map(|(_, kind)| *kind)
        .collect()
}

fn level() -> AbilityLevelDef {
    AbilityLevelDef {
        mana_cost: 0,
        cooldown_frames: 0,
        cast_frames: 0,
        duration_frames: 0,
        hero_duration_frames: 0,
        area_raw: 0,
        range_raw: 0,
        data: [0i64; 9],
        data_fixed: [0i64; 9],
        targs_mask: 0,
        unit_id: 0,
        buff_id: 0,
        effect_id: 0,
    }
}

fn truth_level() -> AbilityLevelDef {
    let mut truth = level();
    truth.area_raw = 9 << 16;
    truth.targs_mask = 1;
    truth.data[0] = 3;
    truth.cast_frames = 5;
    truth
}

/// 单一 helper：alias 键优先、code 键回落、缺表返回 `None`。
#[test]
fn behavior_mask_prefers_alias_key_and_falls_back_to_code_key() {
    let defs = definitions(alias_table());
    assert_ne!(MASK_ALIAS, MASK_CODE, "reason=masks_are_distinct");
    assert_eq!(
        behavior_mask(&defs, ABILITY_FIRST, CODE),
        Some(MASK_ALIAS),
        "reason=alias_key_wins"
    );
    assert_eq!(
        behavior_mask(&defs, ABILITY_LAST, CODE),
        Some(MASK_CODE),
        "reason=second_alias_key"
    );
    assert_eq!(
        behavior_mask(&defs, ABILITY_FALLBACK, CODE),
        Some(MASK_CODE),
        "reason=code_key_fallback"
    );
    assert_eq!(behavior_mask(&defs, ABILITY_FALLBACK, 0), None);
    assert_eq!(behavior_mask(&defs, 9999, 0), None, "reason=missing_table");
    // 反例元断言：恒按语义码查表的旧实现必与 alias 优先结果不同。
    assert_ne!(
        behavior_mask(&defs, ABILITY_FIRST, CODE),
        legacy_code_only(&defs, ABILITY_FIRST, CODE),
        "reason=code_only_defect_rejected"
    );
    assert_eq!(
        legacy_code_only(&defs, ABILITY_FIRST, CODE),
        Some(MASK_CODE),
        "reason=legacy_defect_is_real"
    );
    // 两处查表共用单一 helper，源码里不得出现第二套判定口径。
    let conditional_src = include_str!("../src/ability_conditional.rs");
    assert_eq!(
        conditional_src.matches("defs.ability_behaviors()").count(),
        2,
        "reason=single_lookup_helper"
    );
}

/// 效果链经单一 helper 追加原语，按 `ABILITY_BEHAVIOR_BITS` 稳定位序。
#[test]
fn effect_chain_uses_single_helper_and_stable_bit_order() {
    let defs = definitions(alias_table());
    let first = kinds(&defs, ABILITY_FIRST);
    let fallback = kinds(&defs, ABILITY_FALLBACK);
    assert_eq!(first, vec![EffectKind::SummonUnit, EffectKind::Channel]);
    assert_eq!(fallback, vec![EffectKind::Damage, EffectKind::Reveal]);
    assert_ne!(first, fallback, "reason=distinct_chains");
    // 反例元断言：恒按语义码查表的旧实现无法产出 alias 侧链。
    assert_ne!(
        first,
        legacy_code_only_kinds(&defs, CODE),
        "reason=alias_priority"
    );
    assert_eq!(
        fallback,
        legacy_code_only_kinds(&defs, CODE),
        "reason=fallback_chain"
    );
    // 稳定位序：手工按位表展开与 helper 链逐项一致。
    let expected: Vec<EffectDef> = ABILITY_BEHAVIOR_BITS
        .iter()
        .filter(|(bit, _)| MASK_ALIAS & *bit != 0)
        .map(|(_, kind)| EffectDef {
            kind: *kind,
            amount: 0,
            duration_frames: 0,
        })
        .collect();
    let world = WorldGameplayState::default();
    assert_eq!(
        resolve_effects_with_semantics(&defs, &world, ABILITY_FIRST, EntityId::NONE, true),
        expected,
        "reason=stable_bit_order"
    );
    assert_eq!(
        resolve_effects_with_semantics(&defs, &world, ABILITY_FIRST, EntityId::NONE, false),
        expected,
        "reason=both_exits_share_helper"
    );
}

/// D2：共享 handler 组形状按 `code_id` 稳定序、真值门控、不进内容身份。
#[test]
fn shared_handler_shapes_are_ordered_grouped_and_truth_gated() {
    let literals = ["ACtb", "ACtc", "AUfu", "AHtc", "AHtb", "AUfa"];
    assert_eq!(
        SHARED_HANDLER_SHAPES.len(),
        literals.len(),
        "reason=shape_count"
    );
    assert!(
        SHARED_HANDLER_SHAPES
            .windows(2)
            .all(|pair| pair[0].code < pair[1].code),
        "reason=code_id_stable_order"
    );
    let mut codes = BTreeSet::new();
    let mut groups = BTreeSet::new();
    let truth = truth_level();
    for (literal, shape) in literals.iter().zip(SHARED_HANDLER_SHAPES.iter()) {
        assert_eq!(shape.code, code_id(literal), "reason=code_id_derived");
        assert!(codes.insert(shape.code), "reason=no_duplicate_code");
        groups.insert(shape.group);
        assert_ne!(shape.group, SHARED_HANDLER_NONE, "reason=shared_group_only");
        assert_eq!(shape.group_size, 2, "reason=group_size");
        let rule = area_wave_rule(shape.code).expect("reason=rule_present");
        assert_eq!(shape.aim_from_targs, rule.targeting, "reason=targs_shape");
        assert_eq!(shape.aim_from_area, rule.area, "reason=area_shape");
        assert_eq!(shape.wave_field, rule.wave_field, "reason=wave_shape");
        assert_eq!(
            shared_rule_shape(shape.code)
                .expect("reason=combined_shape")
                .1
                .shared_handler_group,
            shape.group,
            "reason=same_rule_truth_shape"
        );
        assert_eq!(
            SHARED_HANDLER_SHAPES
                .iter()
                .filter(|other| other.group == shape.group)
                .count(),
            shape.group_size,
            "reason=group_size_is_real"
        );
        // 只在既有定义层真值可用时激活；缺表 / 中性夹具回落 C15 链。
        assert!(
            !shared_handler_shape_active(shape, None),
            "reason=missing_level"
        );
        assert!(
            !shared_handler_shape_active(shape, Some(&level())),
            "reason=neutral_level"
        );
        assert!(
            shared_handler_shape_active(shape, Some(&truth)),
            "reason=truth_activates"
        );
        assert_eq!(
            shared_handler_shape_active(shape, Some(&truth)),
            rule_active(rule, Some(&truth)),
            "reason=same_gate_as_rule_active"
        );
    }
    assert_eq!(
        groups,
        BTreeSet::from([
            SHARED_HANDLER_STORM_BOLT,
            SHARED_HANDLER_THUNDER_CLAP,
            SHARED_HANDLER_FROST_ARMOR,
        ]),
        "reason=three_shared_groups"
    );
    assert!(
        declared_area_raw(Some(&truth)).is_some(),
        "reason=truth_is_real"
    );
    assert!(
        shared_handler_shape(code_id("AHbz")).is_none(),
        "reason=no_shared_binding"
    );
    assert!(
        shared_handler_shape(0).is_none(),
        "reason=unregistered_code"
    );
    let gameplay_src = include_str!("../src/gameplay.rs");
    assert!(
        !gameplay_src.contains("SHARED_HANDLER_SHAPES"),
        "reason=shape_not_hashed"
    );
    assert!(
        !gameplay_src.contains("ability_targeting"),
        "reason=no_targeting_in_defs_hash"
    );
}

fn spawn(owner: u8, sequence: u32, x: i64) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).expect("reason=fixed_conversion"),
            y: SimFixed::ZERO,
            hp: 100,
            speed: SimFixed::from_raw(3 << 16),
            attack_damage: 1,
            attack_range: SimFixed::from_int(10).expect("reason=fixed_conversion"),
            unit_def: 0,
            facing: 0,
        },
    )
}

fn build(behaviors: BTreeMap<DefId, u64>) -> RtsMatch {
    let defs = definitions(behaviors);
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: defs.content_hash(),
        },
        StaticWorld::default(),
        defs,
    );
    sim.submit_command(spawn(1, 1, 0))
        .expect("reason=caster_spawn");
    sim.submit_command(spawn(2, 2, 4))
        .expect("reason=target_spawn");
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(0),
        1,
        1,
        GameplayCommandKind::Cast {
            caster: EntityId::new(1).expect("reason=entity_id"),
            ability: ABILITY_FIRST,
            target: EntityId::new(2).expect("reason=entity_id"),
        },
    ))
    .expect("reason=cast_rejected");
    sim
}

/// 双实例逐帧 `compute_state_hash()` / `capture_snapshot()` 一致。
#[test]
fn dual_instance_hash_and_snapshot_stay_deterministic() {
    let mut first = build(alias_table());
    let mut second = build(alias_table());
    for frame in 0..12 {
        first.step();
        second.step();
        assert_eq!(
            first.compute_state_hash(),
            second.compute_state_hash(),
            "reason=dual_instance_hash frame={frame}"
        );
        assert_eq!(
            first.capture_snapshot(),
            second.capture_snapshot(),
            "reason=dual_instance_snapshot frame={frame}"
        );
    }
    assert_eq!(
        first.first_difference(&second),
        None,
        "reason=no_first_difference"
    );
    // 元断言：键空间变化改变内容身份与效果链，状态哈希不是恒真常量。
    let mut legacy = build(BTreeMap::from([(CODE, MASK_CODE)]));
    let mut variant = build(alias_table());
    legacy.step();
    variant.step();
    assert_ne!(
        legacy.compute_state_hash(),
        variant.compute_state_hash(),
        "reason=content_identity_is_hashed"
    );
}

/// `EffectKind` 码表 / 三版本号仍 24 / golden hash 两次实跑一致。
#[test]
fn effect_kind_table_versions_and_golden_twice() {
    for code in 0..=20u8 {
        assert_eq!(
            effect_kind_code(decode_effect_kind(code).expect("reason=code_present")),
            code,
            "reason=stable_code_roundtrip"
        );
    }
    assert_eq!(decode_effect_kind(21), None, "reason=no_new_code");
    assert_eq!(SNAPSHOT_VERSION, 24, "reason=snapshot_version_24");
    assert_eq!(SIM_VERSION, 24, "reason=sim_version_24");
    let snapshot = build(alias_table()).capture_snapshot();
    assert_eq!(snapshot.version, 24, "reason=snapshot_header_version_24");
    assert_eq!(snapshot.sim_version, 24, "reason=snapshot_header_sim_24");
    // golden hash 两次实跑一致，按新实现如实重取、不沿用旧值。
    assert_eq!(
        definitions(alias_table()).content_hash(),
        definitions(alias_table()).content_hash(),
        "reason=golden_twice"
    );
    let tail = include_str!("../src/gameplay_meta_slots.rs");
    assert!(tail.contains("hasher.write_u64(behaviors.len() as u64)"));
    assert!(tail.contains("hasher.write_u32(semantic_code)"));
    assert!(tail.contains("hasher.write_u64(mask)"));
}

/// 缺表 / 中性夹具逐字节回落 C15 链，且真值态可区分。
#[test]
fn neutral_and_missing_table_fall_back_to_c15_chain() {
    let bare = definitions(BTreeMap::new());
    let world = WorldGameplayState::default();
    assert!(bare.ability_behaviors().is_empty(), "reason=no_segment");
    assert_eq!(behavior_mask(&bare, ABILITY_FIRST, CODE), None);
    assert!(
        kinds(&bare, ABILITY_FIRST).is_empty(),
        "reason=no_primitive"
    );
    assert_eq!(
        resolve_effects_with_semantics(&bare, &world, ABILITY_FIRST, EntityId::NONE, false),
        Vec::new(),
        "reason=byte_exact_c15_chain"
    );
    let injected = definitions(alias_table());
    assert_ne!(
        bare.content_hash(),
        injected.content_hash(),
        "reason=truth_is_real"
    );
    assert_eq!(
        bare.content_hash(),
        definitions(BTreeMap::new()).content_hash(),
        "reason=neutral_keeps_baseline"
    );
    // 中性夹具双实例仍逐帧一致。
    let mut first = build(BTreeMap::new());
    let mut second = build(BTreeMap::new());
    for _ in 0..4 {
        first.step();
        second.step();
        assert_eq!(first.compute_state_hash(), second.compute_state_hash());
        assert_eq!(first.capture_snapshot(), second.capture_snapshot());
    }
}
