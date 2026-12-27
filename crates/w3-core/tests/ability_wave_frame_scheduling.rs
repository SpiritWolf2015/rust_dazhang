//! C17 D1–D3 专项回归：`ChainState` 波次预算真值驱动、30 Hz 整数帧整除
//! 逐帧调度闭环、槽位 DataB 优先与确定性契约。
//!
//! 形态①第一证据：测试内构造反例 + 元断言防退化，让旧合成常量预算、
//! 恒常量 / 每帧全额扣血、以及两处各读不同槽位（`data[1] != data[2]`）
//! 三缺陷态必失败、新实现必通过；第二证据「刻意改坏被测代码 A-B 验红」
//! 由主 agent 在 VM 跑（本文件只保证可失败）。
//!
//! 零新增权威运行态字段、不写 `crates/` 之外文件：全部为内联合成原创
//! 整数，不读真实导出数据 / 不入库（ADR 0001 / 0004），零 `f64` /
//! `HashMap` / 墙钟 / 独立随机源 / `tick(dt)` 浮点秒制。数值真值不冻结
//! 进编译期默认常量，golden hash 按新实现两次实跑复核同值；实现状态仍
//! 「部分落地」，不冒充 213 个 code 逐项对齐或已人工验收。

use std::collections::BTreeMap;

use w3_core::ability_semantics::code_id;
use w3_core::{
    AbilityDef, AbilityLevelDef, AbilitySystemConstants, CODE_ACTION_SLOTS, CastPolarity,
    ChainState, CombatConstants, Command, CommandKind, DefId, EffectDef, EffectKind, EntityId,
    Frame, FrozenDefinitions, GameplayCommand, GameplayCommandKind, MatchConfig,
    MeleeMechanismsConstants, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION, SimFixed, StaticWorld,
    WorldGameplayState, action_slots_by_code, chain_hop_count, chain_hop_frames,
    conditional_effects, decode_effect_kind, effect_kind_code, is_wave_frame, settled_wave_amount,
    wave_chain_field, wave_chain_frames, wave_field, wave_schedule,
};

const ABILITY: DefId = 9817;
const WORKER_DEF: DefId = 702;
const CASTER: u8 = 1;
const TARGET_OWNER: u8 = 2;
const START_HP: i64 = 100;
const WAVES: i64 = 4;
const DAMAGE_B: i64 = 9;
const DATA_C: i64 = 77;
const CAST_FRAMES: u32 = 3;
const EFFECT_FRAMES: u32 = 3;
const CONSTANT_TICK: i64 = 3;
const FALLBACK_RADIUS: i64 = 3 << 16;
/// `AOsh`：静态动作槽位表把 `EffectKind::Wave` 配到 slot 2，
/// 而 `wave_field()` 的激活态金额走 DataB（`data[1]`）。
const SLOT_CODE: DefId = code_id("AOsh");

/// 中性等级真值（全 0 为缺表 / 合成 fixture）。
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

/// 注入等级真值：DataA 波数 / DataB 每波金额 / DataC 反例 / Cast 间隔。
fn truth() -> AbilityLevelDef {
    let mut truth = level();
    truth.data[0] = WAVES;
    truth.data[1] = DAMAGE_B;
    truth.data[2] = DATA_C;
    truth.cast_frames = CAST_FRAMES;
    truth.duration_frames = EFFECT_FRAMES;
    truth
}

/// 形态①反例：C16 链的合成常量预算（旧实现）。
fn legacy_constant_budget() -> (u32, u32) {
    let constants: AbilitySystemConstants = w3_core::SYNTHETIC_ABILITY_SYSTEM_CONSTANTS;
    (constants.chain_bounces.max(1), constants.zone_frames.max(1))
}

/// 形态①反例：每帧恒常量扣血的旧实现（金额、门控都不消费真值）。
fn legacy_every_frame_hp(frames: u32) -> i64 {
    START_HP - CONSTANT_TICK * i64::from(frames)
}

fn unit_defs() -> Vec<(DefId, w3_core::UnitDef)> {
    vec![(
        WORKER_DEF,
        w3_core::UnitDef {
            hp: 100,
            mana: 0,
            speed_raw: 3 << 16,
            damage: 1,
            range_raw: 10 << 16,
            supply: 1,
            train_frames: 1,
        },
    )]
}

fn ability(effect: EffectDef, levels: Vec<AbilityLevelDef>, semantic_code: DefId) -> AbilityDef {
    AbilityDef {
        mana_cost: 0,
        cooldown_frames: 0,
        cast_frames: 0,
        behavior: 0,
        effects: vec![effect],
        semantic_code,
        levels,
    }
}

fn wave_effect() -> EffectDef {
    EffectDef {
        kind: EffectKind::Wave,
        amount: 0,
        duration_frames: EFFECT_FRAMES,
    }
}

fn bounce_effect() -> EffectDef {
    EffectDef {
        kind: EffectKind::ChainBounce,
        amount: 0,
        duration_frames: 5,
    }
}

fn slots(keys: &[u8]) -> BTreeMap<(DefId, u8), u64> {
    keys.iter()
        .map(|&slot| ((SLOT_CODE, slot), 0xabcd_1234))
        .collect()
}

fn definitions(
    def: AbilityDef,
    chain_tick: i64,
    meta_slots: BTreeMap<(DefId, u8), u64>,
) -> FrozenDefinitions {
    let mut mechanisms = MeleeMechanismsConstants::default();
    mechanisms.combat = CombatConstants {
        chain_bounce_damage_per_tick: chain_tick,
        ..CombatConstants::default()
    };
    FrozenDefinitions::new(unit_defs(), vec![(ABILITY, def)], Vec::new(), Vec::new())
        .expect("reason=definitions_valid")
        .with_melee_mechanisms(mechanisms)
        .with_ability_meta_slots(meta_slots)
}

fn spawn(owner: u8, sequence: u32, x: i64) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).expect("reason=fixed_conversion"),
            y: SimFixed::ZERO,
            hp: START_HP,
            speed: SimFixed::from_raw(3 << 16),
            attack_damage: 1,
            attack_range: SimFixed::from_int(10).expect("reason=fixed_conversion"),
            unit_def: WORKER_DEF,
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

/// 生产接缝：注入冻结定义 + 两单位 + 帧 0 施法（不推进帧）。
fn build(
    effect: EffectDef,
    levels: Vec<AbilityLevelDef>,
    chain_tick: i64,
    meta_slots: BTreeMap<(DefId, u8), u64>,
    semantic_code: DefId,
) -> RtsMatch {
    let defs = definitions(
        ability(effect, levels, semantic_code),
        chain_tick,
        meta_slots,
    );
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: defs.content_hash(),
        },
        StaticWorld::default(),
        defs,
    );
    sim.submit_command(spawn(CASTER, 1, 0))
        .expect("reason=caster_spawn");
    sim.submit_command(spawn(TARGET_OWNER, 2, 4))
        .expect("reason=target_spawn");
    cast(&mut sim);
    sim
}

fn hp(sim: &RtsMatch, entity: u64) -> i64 {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == entity)
        .expect("reason=entity_present")
        .hp
}

/// 稳定链 ID 序下的 `bounces` / `remaining` 预算。
fn budgets(sim: &RtsMatch) -> Vec<(u32, u32)> {
    sim.capture_snapshot()
        .gameplay
        .abilities
        .chains
        .values()
        .map(|chain| (chain.bounces, chain.remaining))
        .collect()
}

fn chain(chain_id: u64, target: u64, bounces: u32, remaining: u32) -> ChainState {
    ChainState {
        id: EntityId::new(chain_id).expect("reason=entity_id"),
        source: EntityId::new(1).expect("reason=entity_id"),
        target: EntityId::new(target).expect("reason=entity_id"),
        ability: ABILITY,
        bounces,
        remaining,
    }
}

/// 经真实快照 / 恢复路径登记多条链（非旁路手搓权威字段）。
fn mark(sim: RtsMatch, chains: Vec<ChainState>) -> RtsMatch {
    let content = sim.definitions().content_hash();
    let mut snapshot = sim.capture_snapshot();
    for state in chains {
        snapshot.gameplay.abilities.chains.insert(state.id, state);
    }
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content)
        .expect("reason=snapshot_restore_ok")
}

/// 三单位、无施法命令的干净对局（供多条链注入与稳定 `EntityId` 序判据）。
fn plain_match(chain_tick: i64, levels: Vec<AbilityLevelDef>) -> RtsMatch {
    let defs = definitions(
        ability(wave_effect(), levels, 0),
        chain_tick,
        BTreeMap::new(),
    );
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: defs.content_hash(),
        },
        StaticWorld::default(),
        defs,
    );
    sim.submit_command(spawn(CASTER, 1, 0))
        .expect("reason=caster_spawn");
    sim.submit_command(spawn(TARGET_OWNER, 2, SCALE_X))
        .expect("reason=target_spawn");
    sim.submit_command(spawn(TARGET_OWNER, 3, 2 * SCALE_X))
        .expect("reason=bystander_spawn");
    sim.step();
    sim
}

const SCALE_X: i64 = 4;

/// 槽位专项用空基础效果链，避免 `def.effects` 自带 Wave 段干扰断言。
fn slot_ability(levels: Vec<AbilityLevelDef>) -> AbilityDef {
    AbilityDef {
        effects: Vec::new(),
        ..ability(wave_effect(), levels, SLOT_CODE)
    }
}

fn polarity() -> CastPolarity {
    CastPolarity {
        ally: false,
        hostile: true,
        undead: false,
    }
}

/// 2.3 / 4.1：`Wave` 链预算由 `wave_field()` 波数 / 间隔真值派生，
/// 含合成常量旧实现的反例元断言。
#[test]
fn wave_chain_budget_uses_wave_field_truth() {
    let mut sim = build(
        wave_effect(),
        vec![truth()],
        CONSTANT_TICK,
        BTreeMap::new(),
        0,
    );
    sim.step();
    // 帧 0 创建预算 (4, 12)，8g 递减一帧后为 (4, 11)。
    assert_eq!(
        budgets(&sim),
        vec![(4, 11)],
        "reason=truth_budget_frame_clock"
    );
    let field = wave_chain_field(Some(&truth()), FALLBACK_RADIUS).expect("reason=truth_present");
    assert_eq!(
        (field.waves, field.interval_frames),
        wave_schedule(&truth())
    );
    assert_eq!((field.waves, field.interval_frames), (4, 3));
    assert_eq!(wave_chain_frames(&field, EFFECT_FRAMES), (4, 12));
    // 形态①元断言：C16 合成常量预算 (3, 12) 不能冒充真值波数。
    assert_ne!((4, 12), legacy_constant_budget(), "reason=bounces_is_real");
    // 变体真值产生不同预算，恒真 / 硬编码必失败。
    let mut variant = truth();
    variant.data[0] = 6;
    variant.cast_frames = 2;
    let variant_field = wave_chain_field(Some(&variant), FALLBACK_RADIUS).expect("reason=variant");
    assert_eq!(wave_chain_frames(&variant_field, EFFECT_FRAMES), (6, 18));
    assert_ne!(
        wave_chain_frames(&field, EFFECT_FRAMES),
        wave_chain_frames(&variant_field, EFFECT_FRAMES),
        "reason=truth_matters"
    );
    let mut variant_sim = build(
        wave_effect(),
        vec![variant],
        CONSTANT_TICK,
        BTreeMap::new(),
        0,
    );
    variant_sim.step();
    assert_eq!(
        budgets(&variant_sim),
        vec![(6, 17)],
        "reason=variant_production"
    );
}

/// 2.1：`ChainBounce` 链预算由 C10 `Chain` 目标数与效果段整数帧派生。
#[test]
fn chain_bounce_budget_uses_c10_datab_and_duration() {
    let mut bounce_level = truth();
    bounce_level.data[1] = 4;
    let mut sim = build(
        bounce_effect(),
        vec![bounce_level],
        CONSTANT_TICK,
        BTreeMap::new(),
        0,
    );
    sim.step();
    assert_eq!(
        budgets(&sim),
        vec![(4, 19)],
        "reason=hop_budget_frame_clock"
    );
    assert_eq!(chain_hop_count(Some(&bounce_level)), Some(4));
    assert_eq!(chain_hop_frames(4, 5), (4, 20));
    assert_ne!(
        (4, 20),
        legacy_constant_budget(),
        "reason=hop_truth_is_real"
    );
    let mut no_truth = build(
        bounce_effect(),
        Vec::new(),
        CONSTANT_TICK,
        BTreeMap::new(),
        0,
    );
    no_truth.step();
    assert_eq!(budgets(&no_truth), vec![(3, 11)], "reason=c16_fallback");
    assert_eq!(chain_hop_count(None), None);
}

/// 2.2 / 3.3：缺表 / 全 0 合成 fixture 逐字节回落 C16 链。
#[test]
fn missing_levels_and_synthetic_fixture_fall_back_to_c16_chain() {
    let mut missing = build(wave_effect(), Vec::new(), CONSTANT_TICK, BTreeMap::new(), 0);
    let mut zero = build(
        wave_effect(),
        vec![level()],
        CONSTANT_TICK,
        BTreeMap::new(),
        0,
    );
    for _ in 0..2 {
        missing.step();
        zero.step();
    }
    assert_eq!(budgets(&missing), vec![(3, 10)], "reason=c16_budget");
    assert_eq!(
        budgets(&zero),
        budgets(&missing),
        "reason=byte_exact_fallback"
    );
    assert_eq!(hp(&missing, 2), START_HP - 2 * CONSTANT_TICK);
    assert_eq!(hp(&zero, 2), hp(&missing, 2), "reason=same_hp");
    assert_eq!(
        missing.capture_snapshot().gameplay.abilities.chains,
        zero.capture_snapshot().gameplay.abilities.chains,
        "reason=same_chains"
    );
    assert_eq!(wave_chain_field(None, FALLBACK_RADIUS), None);
    assert_eq!(wave_chain_field(Some(&level()), FALLBACK_RADIUS), None);
    let mut truthful = build(
        wave_effect(),
        vec![truth()],
        CONSTANT_TICK,
        BTreeMap::new(),
        0,
    );
    for _ in 0..2 {
        truthful.step();
    }
    assert_ne!(hp(&truthful, 2), hp(&missing, 2), "reason=truth_is_real");
    assert_ne!(
        budgets(&truthful),
        budgets(&missing),
        "reason=budget_is_real"
    );
}

/// 3.1：`is_wave_frame()` 的 30 Hz 整数帧整除判定与稳定 `EntityId` 序。
#[test]
fn is_wave_frame_integer_divisibility_and_stable_entity_order() {
    let mut chains = BTreeMap::new();
    chains.insert(EntityId::new(12).unwrap(), chain(12, 4, 4, 0));
    chains.insert(EntityId::new(10).unwrap(), chain(10, 2, 4, 12));
    chains.insert(EntityId::new(11).unwrap(), chain(11, 3, 4, 11));
    let keys: Vec<u64> = chains.keys().map(|id| id.value()).collect();
    assert_eq!(keys, vec![10, 11, 12], "reason=stable_entity_id_order");
    let frames: Vec<bool> = chains.values().map(is_wave_frame).collect();
    assert_eq!(frames, vec![true, false, false], "reason=integer_division");
    let wave_frames = (1..=12u32)
        .filter(|&remaining| is_wave_frame(&chain(10, 2, 4, remaining)))
        .count();
    assert_eq!(wave_frames, 3, "reason=evenly_mapped_waves");
    assert!(wave_frames <= 4, "reason=waves_within_budget");
    assert!(
        !is_wave_frame(&chain(10, 2, 4, 0)),
        "reason=no_zero_remaining"
    );
    assert!(
        !is_wave_frame(&chain(10, 2, 0, 12)),
        "reason=no_zero_bounces"
    );
    // 元断言：整除关系随 bounces 变化，恒真 / 恒假旧实现必失败。
    assert!(is_wave_frame(&chain(10, 2, 3, 12)));
    assert!(!is_wave_frame(&chain(10, 2, 5, 12)));
    assert_ne!(
        is_wave_frame(&chain(10, 2, 4, 12)),
        is_wave_frame(&chain(10, 2, 5, 12)),
        "reason=bounces_matters"
    );
}

/// 3.2 / 4.1：每跳金额按 `wave_field()` DataB 真值，`data[1] != data[2]` 区分性反例。
#[test]
fn truth_hop_amount_uses_data_b_not_data_c() {
    assert_ne!(DAMAGE_B, DATA_C, "reason=distinguishable_fixture");
    let field = wave_field(&truth(), FALLBACK_RADIUS);
    assert_eq!(
        field.damage_per_wave, DAMAGE_B,
        "reason=datab_single_source"
    );
    assert_eq!(settled_wave_amount(&field, 0, false), DAMAGE_B);
    let mut sim = build(
        wave_effect(),
        vec![truth()],
        CONSTANT_TICK,
        BTreeMap::new(),
        0,
    );
    sim.step();
    assert_eq!(hp(&sim, 2), START_HP - DAMAGE_B, "reason=datab_hop_amount");
    assert_ne!(
        hp(&sim, 2),
        START_HP - CONSTANT_TICK,
        "reason=not_constant_tick"
    );
    assert_ne!(
        hp(&sim, 2),
        START_HP - DATA_C,
        "reason=not_datac_or_chainfrom"
    );
    assert_eq!(hp(&sim, 1), START_HP, "reason=caster_untouched");
    let mut variant = truth();
    variant.data[1] = 5;
    let mut variant_sim = build(
        wave_effect(),
        vec![variant],
        CONSTANT_TICK,
        BTreeMap::new(),
        0,
    );
    variant_sim.step();
    assert_eq!(hp(&variant_sim, 2), START_HP - 5, "reason=variant_datab");
    assert_ne!(hp(&sim, 2), hp(&variant_sim, 2), "reason=amount_is_real");
}

/// 3.3：只在整除命中帧扣血，无真值 MUST 回落注入常量（C16 链）。
#[test]
fn wave_frames_gate_constant_damage_and_constant_fallback() {
    let mut truthful = build(
        wave_effect(),
        vec![truth()],
        CONSTANT_TICK,
        BTreeMap::new(),
        0,
    );
    let mut neutral = build(wave_effect(), Vec::new(), CONSTANT_TICK, BTreeMap::new(), 0);
    truthful.step();
    neutral.step();
    assert_eq!(
        hp(&truthful, 2),
        START_HP - DAMAGE_B,
        "reason=frame_zero_wave"
    );
    assert_eq!(
        hp(&neutral, 2),
        START_HP - CONSTANT_TICK,
        "reason=fallback_tick"
    );
    for _ in 0..3 {
        truthful.step();
        neutral.step();
    }
    assert_eq!(
        hp(&truthful, 2),
        START_HP - DAMAGE_B,
        "reason=non_wave_frames_closed"
    );
    assert_eq!(
        hp(&neutral, 2),
        START_HP - 4 * CONSTANT_TICK,
        "reason=fallback_every_frame"
    );
    truthful.step();
    neutral.step();
    assert_eq!(
        hp(&truthful, 2),
        START_HP - 2 * DAMAGE_B,
        "reason=second_wave_frame"
    );
    assert_eq!(hp(&neutral, 2), START_HP - 5 * CONSTANT_TICK);
    // 形态①元断言：每帧恒常量扣血旧实现（85）与新实现（82）必不同。
    assert_eq!(legacy_every_frame_hp(5), 85);
    assert_ne!(
        hp(&truthful, 2),
        legacy_every_frame_hp(5),
        "reason=gate_is_real"
    );
    assert_eq!(
        budgets(&truthful),
        vec![(4, 7)],
        "reason=integer_frame_clock"
    );
    assert_eq!(budgets(&neutral), vec![(3, 7)], "reason=c16_frame_clock");
}

/// 3.1：多链命中集合稳定 `EntityId` 序与去重（真实快照 / 恢复生产接缝）。
#[test]
fn chain_consumer_keeps_stable_entity_order_and_dedup() {
    let mut sim = mark(
        plain_match(CONSTANT_TICK, Vec::new()),
        vec![chain(11, 3, 4, 12), chain(10, 2, 4, 12)],
    );
    sim.step();
    assert_eq!(hp(&sim, 2), START_HP - CONSTANT_TICK, "reason=target_hit");
    assert_eq!(
        hp(&sim, 3),
        START_HP - CONSTANT_TICK,
        "reason=bystander_hit"
    );
    assert_eq!(hp(&sim, 1), START_HP, "reason=caster_untouched");
    let ids: Vec<u64> = sim
        .capture_snapshot()
        .gameplay
        .abilities
        .chains
        .keys()
        .map(|id| id.value())
        .collect();
    assert_eq!(ids, vec![10, 11], "reason=stable_chain_id_order");
    let mut dedup = mark(
        plain_match(CONSTANT_TICK, Vec::new()),
        vec![chain(10, 2, 4, 12), chain(11, 2, 4, 12)],
    );
    dedup.step();
    assert_eq!(
        hp(&dedup, 2),
        START_HP - CONSTANT_TICK,
        "reason=single_deduction"
    );
}

/// 4.1：槽位 Wave 金额与 `wave_field()` DataB 统一（静态槽位表逐字节不动）。
#[test]
fn code_slot_wave_amount_uses_datab_priority() {
    let mut slot_level = level();
    slot_level.data[0] = 6;
    slot_level.data[1] = 60;
    slot_level.data[2] = 7;
    assert_ne!(
        slot_level.data[1], slot_level.data[2],
        "reason=distinguishable"
    );
    let defs = definitions(
        slot_ability(vec![slot_level]),
        CONSTANT_TICK,
        slots(&[0, 1, 2]),
    );
    let effects = conditional_effects(
        &defs,
        &WorldGameplayState::default(),
        ABILITY,
        EntityId::NONE,
        polarity(),
    );
    // C19 D2：`AOsh` 命中 `launchWave` 规则追加一段 Wave（slot 2 真值），
    // C11 槽位声明的 DataB 优先三段口径不变，故 Wave 段共两段。
    let waves: Vec<&EffectDef> = effects
        .iter()
        .filter(|effect| effect.kind == EffectKind::Wave)
        .collect();
    assert_eq!(waves.len(), 2, "reason=c19_append_present");
    let datab_wave = waves
        .iter()
        .find(|effect| effect.amount == wave_field(&slot_level, 0).damage_per_wave)
        .expect("reason=datab_wave_present");
    assert_eq!(datab_wave.amount, 60, "reason=datab_priority");
    assert_ne!(
        datab_wave.amount, slot_level.data[2],
        "reason=not_slot_two_or_datac"
    );
    assert_eq!(
        wave_field(&slot_level, 0).damage_per_wave,
        datab_wave.amount
    );
    assert!(
        waves
            .iter()
            .any(|effect| effect.amount == slot_level.data[2]),
        "reason=c19_slot_pairing"
    );
    let entry = action_slots_by_code(SLOT_CODE).expect("reason=static_entry_present");
    assert!(
        entry
            .actions
            .iter()
            .any(|action| action.kind == EffectKind::Wave && action.slot == 2),
        "reason=static_slot_unchanged"
    );
    assert!(!CODE_ACTION_SLOTS.is_empty(), "reason=static_table_present");
    let mut variant = slot_level;
    variant.data[1] = 13;
    let variant_defs = definitions(
        slot_ability(vec![variant]),
        CONSTANT_TICK,
        slots(&[0, 1, 2]),
    );
    let variant_effects = conditional_effects(
        &variant_defs,
        &WorldGameplayState::default(),
        ABILITY,
        EntityId::NONE,
        polarity(),
    );
    let variant_waves: Vec<&EffectDef> = variant_effects
        .iter()
        .filter(|effect| effect.kind == EffectKind::Wave)
        .collect();
    assert_eq!(variant_waves.len(), 2, "reason=c19_append_present_variant");
    assert!(
        variant_waves.iter().any(|effect| effect.amount == 13),
        "reason=variant_datab"
    );
    assert_ne!(effects, variant_effects, "reason=amount_is_real");
    // `chainFrom` 的 DataC 是另一 code 语义（AOcl 为 Chain 规则），不混用。
    assert!(
        w3_core::conditional_rule(code_id("AOcl")).is_some(),
        "reason=chain_rule_distinct"
    );
}

/// 4.2：双实例逐帧状态哈希 / 快照一致、`first_difference()` 为 `None`。
#[test]
fn dual_instance_hash_and_snapshot_stay_deterministic() {
    let mut first = build(
        wave_effect(),
        vec![truth()],
        CONSTANT_TICK,
        BTreeMap::new(),
        0,
    );
    let mut second = build(
        wave_effect(),
        vec![truth()],
        CONSTANT_TICK,
        BTreeMap::new(),
        0,
    );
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
        "reason=no_divergence"
    );
    assert_eq!(hp(&first, 2), hp(&second, 2), "reason=settled_hp_matches");
}

/// 4.3：`EffectKind` 码表 / 三版本号仍 24，golden hash 两次实跑一致。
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
    assert_eq!(SNAPSHOT_VERSION, 24, "reason=snapshot_version_24");
    assert_eq!(SIM_VERSION, 24, "reason=sim_version_24");
    let snapshot = build(
        wave_effect(),
        vec![truth()],
        CONSTANT_TICK,
        BTreeMap::new(),
        0,
    )
    .capture_snapshot();
    assert_eq!(snapshot.version, 24, "reason=snapshot_header_version_24");
    assert_eq!(snapshot.sim_version, 24, "reason=snapshot_header_sim_24");
    let build_defs = || {
        definitions(
            ability(wave_effect(), vec![truth()], 0),
            CONSTANT_TICK,
            BTreeMap::new(),
        )
    };
    assert_eq!(
        build_defs().content_hash(),
        build_defs().content_hash(),
        "reason=golden_twice"
    );
    // 编译期静态结构按 C9 先例不进 `compute_defs_hash`，登记为已知限制。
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

/// 4.3：四处同步不变——快照往返后哈希 / 差异定位 / 链运行态一致。
#[test]
fn snapshot_roundtrip_keeps_four_sync_points() {
    let mut sim = build(
        wave_effect(),
        vec![truth()],
        CONSTANT_TICK,
        BTreeMap::new(),
        0,
    );
    for _ in 0..3 {
        sim.step();
    }
    let content = sim.definitions().content_hash();
    let restored =
        RtsMatch::restore_snapshot(sim.capture_snapshot(), StaticWorld::default(), content)
            .expect("reason=restore_ok");
    assert_eq!(
        sim.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=hash_sync"
    );
    assert_eq!(
        sim.first_difference(&restored),
        None,
        "reason=first_difference_sync"
    );
    assert_eq!(budgets(&sim), budgets(&restored), "reason=chain_state_sync");
    assert_eq!(hp(&sim, 2), hp(&restored, 2), "reason=hp_sync");
    assert_eq!(
        sim.capture_snapshot().gameplay.abilities.chains,
        restored.capture_snapshot().gameplay.abilities.chains,
        "reason=snapshot_sync"
    );
}

/// 2.1：`u32` 饱和预算不回绕 / 不 panic，上界 `u32::MAX`。
#[test]
fn budget_arithmetic_saturates_at_u32_max() {
    let mut huge = truth();
    huge.cast_frames = u32::MAX;
    let field = wave_chain_field(Some(&huge), FALLBACK_RADIUS).expect("reason=truth_present");
    assert_eq!(wave_chain_frames(&field, u32::MAX), (4, u32::MAX));
    assert_eq!(chain_hop_frames(4, u32::MAX), (4, u32::MAX));
    assert_eq!(chain_hop_frames(0, 0), (1, 1));
    // C18 D1：饱和触顶 `u32::MAX` 由显式首帧条件承保（residual ④ 消解），
    // 常规整除判定仍为纯整数、不产生除零；按新实现复核该边界断言。
    assert!(
        is_wave_frame(&chain(10, 2, 4, u32::MAX)),
        "reason=saturated_first_frame_hit"
    );
    assert!(
        !is_wave_frame(&chain(10, 2, 0, u32::MAX)),
        "reason=no_zero_bounces_no_division_by_zero"
    );
}
