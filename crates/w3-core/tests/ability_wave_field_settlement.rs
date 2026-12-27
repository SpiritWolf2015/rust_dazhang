//! C15 D3 专项回归：`waveField` DataB / DataD / DataF 真值消费、`landWave`
//! 按受益者数均分、建筑减伤门控、30 Hz 整数帧、中性夹具回落与确定性契约。
//!
//! 形态①测试内反例元断言：均分不除以受益者数 / 建筑判定恒真 / 恒零
//! `WaveField` 的旧实现必失败、新实现必通过；VM 内「刻意改坏被测代码
//! A-B 验红」是第二证据（由主 agent 在 VM 跑，本文件只保证可失败）。
//! 全部为内联合成原创整数，零文件 IO、零资产、零外部依赖、零新增权威
//! 运行态字段；数值真值不冻结进编译期默认常量（ADR 0004）。

use std::collections::BTreeMap;

use w3_core::ability_semantics::code_id;
use w3_core::{
    AbilityDef, AbilityLevelDef, AbilityTargetKind, CastPolarity, Command, CommandKind, DefId,
    EffectDef, EffectKind, EntityId, FactionSlot, FactionUnitRole, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION,
    SimFixed, StaticWorld, WaveField, WorldGameplayState, conditional_effects, decode_effect_kind,
    effect_kind_code, settled_wave_amount, settled_wave_damage, wave_field, wave_radius_fallback,
    wave_schedule, zone_radius_raw,
};

const ABILITY: DefId = 9801;
const CASTER: u8 = 1;
const TARGET_OWNER: u8 = 2;
const BUILDING_DEF: DefId = 701;
const WORKER_DEF: DefId = 702;
const FALLBACK_RADIUS: i64 = 3 << 16;
const AREA_TRUTH: i64 = 9 << 16;
const HALF_RAW: i64 = 1 << 15;
const DAMAGE_B: i64 = 60;
const MAX_DAMAGE_F: i64 = 100;

/// 中性等级真值（全 0 为缺表 / C14 链夹具）。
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

/// 注入等级真值：DataA / DataB / DataC / DataE / DataF、DataD 的 Q47.16 raw。
fn truth(max_damage: i64, reduction_raw: i64) -> AbilityLevelDef {
    let mut truth = level();
    truth.data[0] = 3;
    truth.data[1] = DAMAGE_B;
    truth.data[2] = 7;
    truth.data[4] = 9;
    truth.data[5] = max_damage;
    truth.data_fixed[3] = reduction_raw;
    truth.cast_frames = 5;
    truth.duration_frames = 2;
    truth.area_raw = AREA_TRUTH;
    truth
}

fn unit_defs() -> Vec<(DefId, w3_core::UnitDef)> {
    let building = w3_core::UnitDef {
        hp: 100,
        mana: 0,
        speed_raw: 0,
        damage: 0,
        range_raw: 0,
        supply: 0,
        train_frames: 1,
    };
    let worker = w3_core::UnitDef {
        hp: 100,
        mana: 0,
        speed_raw: 3 << 16,
        damage: 1,
        range_raw: 10 << 16,
        supply: 1,
        train_frames: 1,
    };
    vec![(BUILDING_DEF, building), (WORKER_DEF, worker)]
}

fn role(is_building: bool) -> FactionUnitRole {
    FactionUnitRole {
        slot: FactionSlot::First,
        is_building,
        requires_blight: false,
        uprootable: false,
        is_worker: !is_building,
        is_undead: false,
    }
}

fn ability_def(effects: Vec<EffectDef>, levels: Vec<AbilityLevelDef>) -> AbilityDef {
    AbilityDef {
        mana_cost: 0,
        cooldown_frames: 0,
        cast_frames: 0,
        behavior: 0,
        effects,
        semantic_code: 0,
        levels,
    }
}

fn definitions(
    def: AbilityDef,
    roles: BTreeMap<DefId, FactionUnitRole>,
    slots: BTreeMap<(DefId, u8), u64>,
) -> FrozenDefinitions {
    FrozenDefinitions::new(unit_defs(), vec![(ABILITY, def)], Vec::new(), Vec::new())
        .expect("reason=definitions_valid")
        .with_faction_unit_roles(roles)
        .with_ability_meta_slots(slots)
}

/// 效果链先落 `Zone`（写入既有受益集），再由 `Wave` 结算伤害。
fn chain() -> Vec<EffectDef> {
    vec![
        EffectDef {
            kind: EffectKind::Zone,
            amount: 0,
            duration_frames: 1,
        },
        EffectDef {
            kind: EffectKind::Wave,
            amount: DAMAGE_B,
            duration_frames: 5,
        },
    ]
}

fn spawn(owner: u8, sequence: u32, x: i64, unit_def: DefId, speed: i64) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).expect("reason=fixed_conversion"),
            y: SimFixed::ZERO,
            hp: 100,
            speed: SimFixed::from_raw(speed),
            attack_damage: 1,
            attack_range: SimFixed::from_int(10).expect("reason=fixed_conversion"),
            unit_def,
            facing: 0,
        },
    )
}

fn cast(sim: &mut RtsMatch) {
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(0),
        CASTER,
        1,
        GameplayCommandKind::Cast {
            caster: EntityId::new(1).expect("reason=entity_id"),
            ability: ABILITY,
            target: EntityId::new(2).expect("reason=entity_id"),
        },
    ))
    .expect("reason=cast_rejected");
}

fn build(levels: Vec<AbilityLevelDef>, is_building_target: bool) -> RtsMatch {
    let mut roles = BTreeMap::new();
    if is_building_target {
        roles.insert(BUILDING_DEF, role(true));
    }
    let defs = definitions(ability_def(chain(), levels), roles, BTreeMap::new());
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: defs.content_hash(),
        },
        StaticWorld::default(),
        defs,
    );
    sim.submit_command(spawn(CASTER, 1, 0, WORKER_DEF, 3 << 16))
        .expect("reason=caster_spawn");
    // `CommandQueue::submit` 要求 Spawn 的正 speed，建筑不可移动性由
    // `FactionUnitRole.is_building` 与 `UnitDef.speed_raw == 0` 决定（R1.4）。
    let target_def = if is_building_target {
        BUILDING_DEF
    } else {
        WORKER_DEF
    };
    sim.submit_command(spawn(TARGET_OWNER, 2, 4, target_def, 3 << 16))
        .expect("reason=target_spawn");
    cast(&mut sim);
    sim
}

fn target_hp(sim: &RtsMatch) -> i64 {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == 2)
        .expect("reason=target_present")
        .hp
}

fn zone_remaining(sim: &RtsMatch) -> Vec<u32> {
    sim.capture_snapshot()
        .gameplay
        .abilities
        .zones
        .values()
        .map(|zone| zone.remaining)
        .collect()
}

/// 形态①反例：把均分 helper 改成不除以受益者数的旧实现。
fn legacy_no_split(field: &WaveField, _beneficiaries: usize) -> i64 {
    if field.max_damage_per_wave > 0 {
        field.max_damage_per_wave
    } else {
        field.damage_per_wave
    }
}

/// `wave_field()` 消费 DataB / DataD / DataF 与区域半径真值。
#[test]
fn wave_field_consumes_data_b_d_f_and_area_truth() {
    let truth = truth(MAX_DAMAGE_F, HALF_RAW);
    let field = wave_field(&truth, FALLBACK_RADIUS);
    assert_eq!(field.damage_per_wave, DAMAGE_B, "reason=datab_consumed");
    assert_eq!(
        field.building_reduction_raw, HALF_RAW,
        "reason=datad_consumed"
    );
    assert_eq!(
        field.max_damage_per_wave, MAX_DAMAGE_F,
        "reason=dataf_consumed"
    );
    assert_eq!(field.radius_raw, AREA_TRUTH, "reason=area_truth_consumed");
    // 反例元断言：DataC / DataE 未被误当成 DataB / DataD / DataF；
    // 恒零 `WaveField` 结构会使下列断言全部失败。
    assert_ne!(
        field.damage_per_wave, truth.data[2],
        "reason=datac_not_damage"
    );
    assert_ne!(field.building_reduction_raw, 0, "reason=not_zero_datad");
    assert_ne!(field.max_damage_per_wave, truth.data[4], "reason=not_dote");
    assert_ne!(
        field,
        WaveField {
            waves: 0,
            interval_frames: 0,
            damage_per_wave: 0,
            building_reduction_raw: 0,
            max_damage_per_wave: 0,
            radius_raw: 0,
        },
        "reason=not_zero_struct"
    );
    let mut variant = truth;
    variant.data[1] = 11;
    variant.data[5] = 12;
    variant.data_fixed[3] = 13;
    variant.area_raw = 0;
    variant.range_raw = 0;
    let other = wave_field(&variant, FALLBACK_RADIUS);
    assert_ne!(field, other, "reason=truth_is_real");
    assert_eq!(other.radius_raw, FALLBACK_RADIUS, "reason=fallback_radius");
    // 与 C13/C14 区域半径链同源，点目标半径优先口径不变。
    assert_eq!(
        zone_radius_raw(
            AbilityTargetKind::Entity(EntityId::NONE),
            Some(&truth),
            FALLBACK_RADIUS
        ),
        field.radius_raw,
        "reason=same_radius_chain"
    );
    assert_eq!(
        wave_radius_fallback(Some(&truth), FALLBACK_RADIUS),
        AREA_TRUTH,
        "reason=declared_area_wins"
    );
    assert_eq!(
        wave_radius_fallback(Some(&variant), FALLBACK_RADIUS),
        FALLBACK_RADIUS,
        "reason=variant_fallback"
    );
    assert_eq!(
        wave_radius_fallback(None, FALLBACK_RADIUS),
        FALLBACK_RADIUS,
        "reason=missing_level_fallback"
    );
}

/// 波数 / 间隔同源 `wave_schedule()`，30 Hz 整数帧且可区分保底。
#[test]
fn wave_field_schedule_is_integer_frame_and_single_source() {
    let truth = truth(MAX_DAMAGE_F, 0);
    let field = wave_field(&truth, FALLBACK_RADIUS);
    assert_eq!((field.waves, field.interval_frames), wave_schedule(&truth));
    assert_eq!(
        (field.waves, field.interval_frames),
        (3, 5),
        "reason=explicit_truth"
    );
    assert!(field.interval_frames >= 1, "reason=integer_frame_floor");
    let mut budget = truth;
    budget.data[0] = 99;
    budget.cast_frames = 8;
    let budget_field = wave_field(&budget, FALLBACK_RADIUS);
    assert_eq!(
        (budget_field.waves, budget_field.interval_frames),
        (16, 8),
        "reason=engine_budget_clamp"
    );
    let neutral = wave_field(&level(), FALLBACK_RADIUS);
    assert_eq!(
        (neutral.waves, neutral.interval_frames),
        (6, 1),
        "reason=fallback"
    );
    // 元断言：保底 6 / 1 不是恒真结果，改坏 `wave_field()` 必失败。
    assert_ne!(field.waves, neutral.waves, "reason=not_six_identity");
    assert_ne!(
        field.interval_frames, neutral.interval_frames,
        "reason=not_one_identity"
    );
    assert_eq!(
        chain()[1].duration_frames,
        5,
        "reason=effect_duration_integer_frames"
    );
}

/// C10 条件效果链的金额 / 波数 / 间隔改由同一 `WaveField` 真值派生。
///
/// C21 追加段在链首：按 C20 先例逐下标断言新增段，条件段紧随其后。
#[test]
fn conditional_wave_chain_uses_field_truth() {
    let code = code_id("AHbz");
    let truth = truth(MAX_DAMAGE_F, 0);
    let slots: BTreeMap<(DefId, u8), u64> = [(code, 0), (code, 1)]
        .into_iter()
        .map(|(key, slot)| ((key, slot), 0xabcd_1234))
        .collect();
    let def = AbilityDef {
        semantic_code: code,
        ..ability_def(Vec::new(), vec![truth])
    };
    let defs = definitions(def, BTreeMap::new(), slots.clone());
    let effects = conditional_effects(
        &defs,
        &WorldGameplayState::default(),
        ABILITY,
        EntityId::NONE,
        CastPolarity {
            ally: false,
            hostile: true,
            undead: false,
        },
    );
    let field = wave_field(&truth, FALLBACK_RADIUS);
    // C21 追加段在链首、按 C20 先例逐下标断言新增段：`spellapi_effects()`
    // 派生 1 段 `Wave`（`data[0]` 金额 / `level.duration_frames`），
    // 其后 `field.waves` 段才是 C10 条件段（DataB / `interval_frames`）。
    assert_eq!(
        effects.len(),
        field.waves + 1,
        "reason=c21_head_plus_wave_count_single_source"
    );
    assert_eq!(
        effects[0],
        EffectDef {
            kind: EffectKind::Wave,
            amount: truth.data[0],
            duration_frames: truth.duration_frames,
        },
        "reason=c21_head_kind_amount_duration"
    );
    let waves = &effects[1..];
    assert_eq!(waves.len(), field.waves, "reason=wave_count_single_source");
    assert!(
        waves.iter().all(|effect| effect.kind == EffectKind::Wave
            && effect.amount == field.damage_per_wave
            && effect.duration_frames == field.interval_frames),
        "reason=amount_and_interval_single_source"
    );
    // 元断言：链首追加段与 C10 条件段金额 / 间隔互异，分段断言非恒真。
    assert_ne!(
        effects[0].amount, field.damage_per_wave,
        "reason=head_is_not_datab"
    );
    assert_ne!(
        effects[0].duration_frames, field.interval_frames,
        "reason=head_is_not_interval"
    );
    // 反例元断言：真值变化产生不同链，硬编码金额 / 恒零结构必失败。
    let mut variant = truth;
    variant.data[1] = 7;
    let other = definitions(
        AbilityDef {
            semantic_code: code,
            ..ability_def(Vec::new(), vec![variant])
        },
        BTreeMap::new(),
        slots,
    );
    let variant_effects = conditional_effects(
        &other,
        &WorldGameplayState::default(),
        ABILITY,
        EntityId::NONE,
        CastPolarity {
            ally: false,
            hostile: true,
            undead: false,
        },
    );
    // C21 追加段在链首、按 C20 先例逐下标断言新增段：链首仍取 `data[0]`
    // 与 `level.duration_frames`，`data[1]` 真值落在第 2 段起的 C10 条件段；
    // 全链 `all` / `len` 按「基础链 + 追加段」分段适配，不恒真化。
    assert_ne!(effects, variant_effects, "reason=amount_is_real");
    assert_eq!(
        variant_effects.len(),
        field.waves + 1,
        "reason=variant_same_chain_shape"
    );
    assert_eq!(
        variant_effects[0], effects[0],
        "reason=c21_head_unchanged_by_datab"
    );
    assert_eq!(variant_effects[1].amount, 7, "reason=variant_amount");
    let variant_waves = &variant_effects[1..];
    assert_eq!(
        variant_waves.len(),
        field.waves,
        "reason=variant_wave_count"
    );
    assert!(
        variant_waves
            .iter()
            .all(|effect| effect.kind == EffectKind::Wave
                && effect.amount == 7
                && effect.duration_frames == field.interval_frames),
        "reason=variant_waves_use_changed_truth"
    );
    assert_ne!(waves, variant_waves, "reason=wave_truth_is_real");
    // 30 Hz 整数帧：条件段 `duration_frames` 即 `interval_frames`，无秒制。
    assert_eq!(effects[1].duration_frames, 5, "reason=integer_frames");
    assert_eq!(
        effects[1].duration_frames, field.interval_frames,
        "reason=interval_single_source"
    );
}

/// `maxDamage` 按受益者数均分，含「不除以受益者数」反例与溢出防回绕。
#[test]
fn max_damage_is_split_by_beneficiary_count() {
    let field = wave_field(&truth(MAX_DAMAGE_F, 0), FALLBACK_RADIUS);
    assert_eq!(
        settled_wave_amount(&field, 4, false),
        25,
        "reason=four_way_split"
    );
    assert_eq!(
        settled_wave_amount(&field, 2, false),
        50,
        "reason=two_way_split"
    );
    assert_eq!(
        settled_wave_amount(&field, 1, false),
        DAMAGE_B,
        "reason=no_split_needed"
    );
    assert_eq!(
        settled_wave_amount(&field, 0, false),
        DAMAGE_B,
        "reason=zero_beneficiaries"
    );
    assert_ne!(
        settled_wave_amount(&field, 4, false),
        legacy_no_split(&field, 4),
        "reason=division_is_not_identity"
    );
    // 元断言：受益者数变化必改变均分结果，旧实现恒返回上限必失败。
    assert_ne!(
        settled_wave_amount(&field, 2, false),
        settled_wave_amount(&field, 4, false),
        "reason=count_matters"
    );
    // 极端真值用 i128 中间量，不回绕、不 panic，结果仍在 [0, i64::MAX]。
    let mut huge = field;
    huge.damage_per_wave = i64::MAX;
    huge.max_damage_per_wave = i64::MAX;
    let settled = settled_wave_amount(&huge, usize::MAX, false);
    assert!((0..=i64::MAX).contains(&settled), "reason=no_overflow_wrap");
    let no_max = wave_field(&truth(0, 0), FALLBACK_RADIUS);
    assert_eq!(
        settled_wave_amount(&no_max, 4, false),
        DAMAGE_B,
        "reason=no_max_damage"
    );
}

/// `buildingReduction > 0` 门控与非建筑不受影响（critic residual 2）。
#[test]
fn building_reduction_gate_only_for_positive_raw_and_buildings() {
    let zero = wave_field(&truth(MAX_DAMAGE_F, 0), FALLBACK_RADIUS);
    let half = wave_field(&truth(MAX_DAMAGE_F, HALF_RAW), FALLBACK_RADIUS);
    // `data_fixed[3] == 0` 时 MUST 无条件不乘，中性 / 缺表夹具逐字节回落。
    assert_eq!(
        settled_wave_amount(&zero, 2, true),
        50,
        "reason=raw_zero_no_multiply"
    );
    assert_eq!(
        settled_wave_amount(&zero, 2, true),
        settled_wave_amount(&zero, 2, false),
        "reason=raw_zero_gate_closed"
    );
    assert_ne!(
        settled_wave_amount(&zero, 2, true),
        0,
        "reason=not_zero_multiply"
    );
    // 定点乘只对建筑生效（Q47.16 的 0.5 乘 50 得 25）。
    assert_eq!(
        settled_wave_amount(&half, 2, true),
        25,
        "reason=building_half"
    );
    assert_eq!(
        settled_wave_amount(&half, 2, false),
        50,
        "reason=non_building_full"
    );
    assert_ne!(
        settled_wave_amount(&half, 2, true),
        settled_wave_amount(&half, 2, false),
        "reason=building_gate_is_real"
    );
    // 反例元断言：把建筑判定改成恒真的旧实现必失败。
    assert_ne!(
        settled_wave_amount(&half, 2, true),
        settled_wave_amount(&zero, 2, false),
        "reason=reduction_is_real"
    );
    assert_eq!(
        SimFixed::from_raw(HALF_RAW).raw(),
        HALF_RAW,
        "reason=q16_raw"
    );
}

/// 结算点门控：缺表 / 无 `maxDamage` / 无受益者回落 `effect.amount.max(0)`。
#[test]
fn settled_wave_damage_falls_back_for_neutral_and_missing_table() {
    let field = wave_field(&truth(MAX_DAMAGE_F, HALF_RAW), FALLBACK_RADIUS);
    assert_eq!(
        settled_wave_damage(None, -7, 3, true),
        0,
        "reason=negative_clamped"
    );
    assert_eq!(
        settled_wave_damage(None, 42, 3, true),
        42,
        "reason=missing_level"
    );
    let zero = wave_field(&truth(0, 0), FALLBACK_RADIUS);
    assert_eq!(
        settled_wave_damage(Some(&zero), 42, 3, true),
        42,
        "reason=no_max_damage"
    );
    assert_eq!(
        settled_wave_damage(Some(&field), 42, 0, true),
        42,
        "reason=no_beneficiaries"
    );
    assert_eq!(
        settled_wave_damage(Some(&field), 42, 2, false),
        50,
        "reason=split_active"
    );
    assert_eq!(
        settled_wave_damage(Some(&field), 42, 2, true),
        25,
        "reason=reduction_active"
    );
    // 元断言：激活态与回落态可区分，恒回落或恒激活的旧实现必失败。
    assert_ne!(
        settled_wave_damage(Some(&field), 42, 2, false),
        settled_wave_damage(Some(&zero), 42, 2, false),
        "reason=gate_is_real"
    );
}

/// 生产接缝：`Zone` 写入受益集后 `Wave` 均分结算，反例元断言防退化。
#[test]
fn production_zone_then_wave_splits_by_zone_beneficiaries() {
    let mut sim = build(vec![truth(MAX_DAMAGE_F, 0)], false);
    sim.step();
    assert_eq!(target_hp(&sim), 50, "reason=max_damage_split_by_two");
    // 形态①反例：不除以受益者数 / 不门控 `maxDamage` 均得 40 或 0。
    assert_ne!(
        target_hp(&sim),
        100 - DAMAGE_B,
        "reason=division_not_identity"
    );
    assert_ne!(target_hp(&sim), 0, "reason=cap_not_applied_whole");
    let mut no_max = build(vec![truth(0, 0)], false);
    no_max.step();
    assert_eq!(target_hp(&no_max), 100 - DAMAGE_B, "reason=c14_fallback");
    let mut missing = build(Vec::new(), false);
    missing.step();
    assert_eq!(
        target_hp(&missing),
        100 - DAMAGE_B,
        "reason=missing_table_fallback"
    );
    assert_eq!(
        target_hp(&missing),
        target_hp(&no_max),
        "reason=neutral_byte_exact"
    );
    // 受益集与整数帧剩余量都来自既有权威运行态。
    assert_eq!(zone_remaining(&sim).len(), 1, "reason=one_zone");
    assert_eq!(
        zone_remaining(&sim)[0],
        11,
        "reason=integer_frame_remaining"
    );
}

/// 生产接缝：建筑减伤仅作用建筑，R1.4 可移动性不受本结算影响。
#[test]
fn production_building_reduction_only_affects_buildings() {
    let mut building = build(vec![truth(MAX_DAMAGE_F, HALF_RAW)], true);
    building.step();
    assert_eq!(target_hp(&building), 75, "reason=building_reduced_to_25");
    let mut worker = build(vec![truth(MAX_DAMAGE_F, HALF_RAW)], false);
    worker.step();
    assert_eq!(target_hp(&worker), 50, "reason=non_building_full");
    let mut zero = build(vec![truth(MAX_DAMAGE_F, 0)], true);
    zero.step();
    assert_eq!(target_hp(&zero), 50, "reason=raw_zero_neutral_for_building");
    assert_ne!(
        target_hp(&building),
        target_hp(&zero),
        "reason=gate_is_real"
    );
    // 元断言：把建筑判定改成恒真会让 worker 侧断言由 50 变 25 而失败。
    assert_ne!(
        target_hp(&building),
        target_hp(&worker),
        "reason=classification_is_real"
    );
}

/// 缺表 / 中性夹具逐字节回落 C14 链，且真值态可区分。
#[test]
fn neutral_fixture_falls_back_to_c14_chain() {
    let mut neutral = build(Vec::new(), false);
    let mut zero_truth = build(vec![level()], false);
    neutral.step();
    zero_truth.step();
    assert_eq!(target_hp(&neutral), 40, "reason=effect_amount");
    assert_eq!(target_hp(&zero_truth), 40, "reason=zero_truth_amount");
    assert_eq!(zone_remaining(&neutral).len(), 1, "reason=zone_present");
    assert_eq!(
        zone_remaining(&neutral),
        zone_remaining(&zero_truth),
        "reason=same_frames"
    );
    let snapshot = neutral.capture_snapshot();
    let radii: Vec<i64> = snapshot
        .gameplay
        .abilities
        .zones
        .values()
        .map(|zone| zone.radius_raw)
        .collect();
    assert_eq!(radii, vec![FALLBACK_RADIUS], "reason=c14_radius_fallback");
    let mut truth_sim = build(vec![truth(MAX_DAMAGE_F, 0)], false);
    truth_sim.step();
    assert_ne!(
        target_hp(&truth_sim),
        target_hp(&neutral),
        "reason=truth_is_real"
    );
    assert_eq!(
        zone_remaining(&truth_sim)[0],
        11,
        "reason=integer_frame_remaining"
    );
}

/// 双实例逐帧状态哈希 / 快照一致，逐帧剩余量为 30 Hz 整数帧。
#[test]
fn dual_instance_hash_and_snapshot_stay_deterministic() {
    let mut first = build(vec![truth(MAX_DAMAGE_F, HALF_RAW)], true);
    let mut second = build(vec![truth(MAX_DAMAGE_F, HALF_RAW)], true);
    let mut previous = zone_remaining(&first);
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
        let remaining = zone_remaining(&first);
        if !previous.is_empty() && !remaining.is_empty() {
            assert_eq!(
                remaining[0],
                previous[0].saturating_sub(1),
                "reason=integer_frame_decrement frame={frame}"
            );
        }
        previous = remaining;
    }
    assert_eq!(
        first.first_difference(&second),
        None,
        "reason=no_first_difference"
    );
    assert_eq!(
        target_hp(&first),
        target_hp(&second),
        "reason=settled_hp_matches"
    );
}

/// `EffectKind` 码表 / 三版本号仍 24，golden 内容身份两次实跑一致。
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
    assert_eq!(
        effect_kind_code(EffectKind::Wave),
        15,
        "reason=wave_code_15"
    );
    assert_eq!(
        effect_kind_code(EffectKind::AreaDamage),
        14,
        "reason=area_code_14"
    );
    assert_eq!(SNAPSHOT_VERSION, 24, "reason=snapshot_version_24");
    assert_eq!(SIM_VERSION, 24, "reason=sim_version_24");
    // 第三版本号在 ADR 0005 线格式侧，`w3-core` 无该常量；快照头部两列同为 24。
    let snapshot = build(vec![truth(MAX_DAMAGE_F, 0)], false).capture_snapshot();
    assert_eq!(snapshot.version, 24, "reason=snapshot_header_version_24");
    assert_eq!(snapshot.sim_version, 24, "reason=snapshot_header_sim_24");
    // golden hash 两次实跑一致：同定义构造两次内容身份不变；固定脚本为
    // 中性夹具时可能同值（`0xaf2ac97d2437a5dc`），按新实现两次实跑复核。
    let build_defs = || {
        definitions(
            ability_def(chain(), vec![truth(MAX_DAMAGE_F, 0)]),
            BTreeMap::new(),
            BTreeMap::new(),
        )
    };
    assert_eq!(
        build_defs().content_hash(),
        build_defs().content_hash(),
        "reason=golden_twice"
    );
    let gameplay_src = include_str!("../src/gameplay.rs");
    assert!(
        !gameplay_src.contains("ability_wave_field"),
        "reason=wave_field_not_hashed"
    );
    assert!(
        gameplay_src.contains("level.data_fixed"),
        "reason=layout_unchanged"
    );
}
