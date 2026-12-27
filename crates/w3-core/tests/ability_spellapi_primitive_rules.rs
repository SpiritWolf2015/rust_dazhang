//! C18 D1–D3 专项回归：declared 门控回落定义层夹具、饱和触顶首帧命中、
//! `SpellApi` 逐 code 原语规则组稳定序与命中 / 未命中回落 C17 链、
//! 内容身份 / 三版本号 / 双实例确定性 / R1.4 不可移动性。
//!
//! 形态①第一证据：测试内构造反例 + 元断言防退化，让「无条件取
//! `data[1]`」「饱和首帧不命中」「未登记 code 也追加」三缺陷态必失败、
//! 新实现必通过；第二证据「刻意改坏被测代码 A-B 验红」由主 agent 在
//! VM 跑（本文件只保证可失败）。全部为内联合成原创整数，零文件 IO、
//! 零资产、零外部依赖、零 `f64` / `HashMap` / 墙钟 / 独立随机源 /
//! `tick(dt)` 浮点秒制、零新增权威运行态字段（ADR 0001 / 0002 / 0004）。
//! 数值真值不冻结进编译期默认常量，golden hash 按新实现两次实跑复核同值；
//! 实现状态仍「部分落地」，不冒充 213 个 code 逐项对齐或已人工验收。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::ability_semantics::code_id;
use w3_core::{
    AbilityDef, AbilityLevelDef, CastPolarity, ChainState, CombatConstants, Command, CommandKind,
    DefId, EffectDef, EffectKind, EntityId, FactionSlot, FactionUnitRole, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, MeleeMechanismsConstants, RtsMatch,
    SIM_VERSION, SNAPSHOT_VERSION, SPELLAPI_PRIMITIVE_RULES, SimFixed, SpellApiAction,
    SpellApiPrimitiveRule, StaticWorld, WorldGameplayState, conditional_effects,
    decode_effect_kind, effect_kind_code, is_wave_frame, resolve_effects,
    resolve_effects_with_semantics, spellapi_effects, spellapi_rule, spellapi_rules_by_code,
    wave_chain_field, wave_chain_frames, wave_field,
};

const ABILITY: DefId = 9819;
const BUILDING_DEF: DefId = 701;
const WORKER_DEF: DefId = 702;
const CASTER: u8 = 1;
const TARGET_OWNER: u8 = 2;
const START_HP: i64 = 100;
const CONSTANT_TICK: i64 = 3;
const FALLBACK_RADIUS: i64 = 3 << 16;
/// `AOsh`：静态动作槽位表把 `EffectKind::Wave` 配到 slot 2。
const SLOT_CODE: DefId = code_id("AOsh");
/// 刻意不在 C9 的 213 真 code 白名单 / 规则组内的未登记 code 反例。
const UNREGISTERED_CODE: DefId = code_id("ZZZZ");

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

/// 注入等级真值：DataA 波数 / DataB 每波金额 / DataC 区分性反例 / 间隔与持续。
fn truth() -> AbilityLevelDef {
    let mut truth = level();
    truth.data[0] = 4;
    truth.data[1] = 9;
    truth.data[2] = 77;
    truth.cast_frames = 3;
    truth.duration_frames = 6;
    truth
}

/// 饱和触顶真值：`saturating_mul` 令 `remaining == u32::MAX`。
fn saturated() -> AbilityLevelDef {
    let mut level = truth();
    level.cast_frames = u32::MAX;
    level.duration_frames = 3;
    level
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

fn ability(
    effects: Vec<EffectDef>,
    semantic_code: DefId,
    levels: Vec<AbilityLevelDef>,
) -> AbilityDef {
    AbilityDef {
        mana_cost: 0,
        cooldown_frames: 0,
        cast_frames: 0,
        behavior: 0,
        effects,
        semantic_code,
        levels,
    }
}

fn definitions(
    def: AbilityDef,
    roles: BTreeMap<DefId, FactionUnitRole>,
    slots: BTreeMap<(DefId, u8), u64>,
    chain_tick: i64,
) -> FrozenDefinitions {
    let mut mechanisms = MeleeMechanismsConstants::default();
    mechanisms.combat = CombatConstants {
        chain_bounce_damage_per_tick: chain_tick,
        ..CombatConstants::default()
    };
    FrozenDefinitions::new(unit_defs(), vec![(ABILITY, def)], Vec::new(), Vec::new())
        .expect("reason=definitions_valid")
        .with_melee_mechanisms(mechanisms)
        .with_faction_unit_roles(roles)
        .with_ability_meta_slots(slots)
}

fn slots(code: DefId, keys: &[u8]) -> BTreeMap<(DefId, u8), u64> {
    keys.iter()
        .map(|&slot| ((code, slot), 0xabcd_1234))
        .collect()
}

fn spawn(owner: u8, sequence: u32, x: i64, unit_def: DefId) -> Command {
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

/// 生产接缝：注入冻结定义 + 两单位 + 帧 0 施法（不推进帧）。
fn build(
    effect: EffectDef,
    levels: Vec<AbilityLevelDef>,
    semantic_code: DefId,
    meta_slots: BTreeMap<(DefId, u8), u64>,
) -> RtsMatch {
    let defs = definitions(
        ability(vec![effect], semantic_code, levels),
        BTreeMap::new(),
        meta_slots,
        CONSTANT_TICK,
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
    sim.submit_command(spawn(CASTER, 1, 0, WORKER_DEF))
        .expect("reason=caster_spawn");
    sim.submit_command(spawn(TARGET_OWNER, 2, 4, WORKER_DEF))
        .expect("reason=target_spawn");
    cast(&mut sim);
    sim
}

fn wave_effect() -> EffectDef {
    EffectDef {
        kind: EffectKind::Wave,
        amount: 0,
        duration_frames: 3,
    }
}

fn hp(sim: &RtsMatch, entity: u64) -> i64 {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == entity)
        .expect("reason=entity_present")
        .hp
}

fn polarity() -> CastPolarity {
    CastPolarity {
        ally: false,
        hostile: true,
        undead: false,
    }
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

/// 形态①反例：无条件取 `wave_field()` 的 DataB（C17 residual ③ 旧实现）。
fn legacy_unconditional_datab(level: &AbilityLevelDef) -> i64 {
    wave_field(level, 0).damage_per_wave
}

/// 形态①反例：触顶态不承保首帧的纯整除判定（C17 residual ④ 旧实现）。
fn legacy_integer_division_only(chain: &ChainState) -> bool {
    let bounces = u64::from(chain.bounces);
    let remaining = u64::from(chain.remaining);
    bounces > 0 && remaining > 0 && remaining % bounces == 0
}

/// 形态①反例：未登记 code 也无条件追加一段的旧实现。
fn legacy_always_append(level: &AbilityLevelDef) -> Vec<EffectDef> {
    vec![EffectDef {
        kind: EffectKind::Dispel,
        amount: level.data[2],
        duration_frames: level.duration_frames,
    }]
}

/// 2.1 / 4.1：declared 门控未激活逐字节回落 C16 槽位口径，
/// `data[2]≠0` 区分性反例与激活态 DataB 优先不退化。
#[test]
fn declared_gate_falls_back_to_slot_amount_for_definition_fixture() {
    let mut fixture = level();
    fixture.data[2] = 77;
    assert_ne!(fixture.data[2], 0, "reason=distinguishable_fixture");
    assert_eq!(wave_chain_field(Some(&fixture), FALLBACK_RADIUS), None);
    let defs = definitions(
        ability(Vec::new(), SLOT_CODE, vec![fixture]),
        BTreeMap::new(),
        slots(SLOT_CODE, &[2]),
        CONSTANT_TICK,
    );
    let effects = conditional_effects(
        &defs,
        &WorldGameplayState::default(),
        ABILITY,
        EntityId::NONE,
        polarity(),
    );
    let waves: Vec<&EffectDef> = effects
        .iter()
        .filter(|effect| effect.kind == EffectKind::Wave)
        .collect();
    assert_eq!(waves.len(), 1, "reason=one_wave_segment");
    assert_eq!(waves[0].amount, fixture.data[2], "reason=c16_slot_fallback");
    assert_ne!(waves[0].amount, 0, "reason=definition_amount_not_zeroed");
    // 形态①元断言：无条件取 DataB 的旧实现返回 0，与新实现必不同。
    assert_eq!(legacy_unconditional_datab(&fixture), 0);
    assert_ne!(
        waves[0].amount,
        legacy_unconditional_datab(&fixture),
        "reason=declared_gate_is_real"
    );
    // 激活态仍保持 C17 DataB 优先 [取舍] 单一金额源，不退化。
    let mut active = fixture;
    active.data[1] = 60;
    assert!(wave_chain_field(Some(&active), FALLBACK_RADIUS).is_some());
    let active_defs = definitions(
        ability(Vec::new(), SLOT_CODE, vec![active]),
        BTreeMap::new(),
        slots(SLOT_CODE, &[2]),
        CONSTANT_TICK,
    );
    let active_effects = conditional_effects(
        &active_defs,
        &WorldGameplayState::default(),
        ABILITY,
        EntityId::NONE,
        polarity(),
    );
    // C19 D2：`AOsh` 命中 `launchWave` 规则后追加一段 Wave（slot 2 真值），
    // C17 的 DataB 优先金额源仍由条件段表达，故 Wave 段共两段。
    let active_waves: Vec<&EffectDef> = active_effects
        .iter()
        .filter(|effect| effect.kind == EffectKind::Wave)
        .collect();
    assert_eq!(active_waves.len(), 2, "reason=c19_append_present");
    let active_wave = active_waves
        .iter()
        .find(|effect| effect.amount == wave_field(&active, 0).damage_per_wave)
        .expect("reason=active_datab_wave_present");
    assert_eq!(active_wave.amount, 60, "reason=c17_datab_priority_kept");
    assert_ne!(active_wave.amount, fixture.data[2], "reason=truth_is_real");
    assert_eq!(
        active_wave.amount,
        wave_field(&active, 0).damage_per_wave,
        "reason=single_amount_source"
    );
    assert!(
        active_waves
            .iter()
            .any(|effect| effect.amount == fixture.data[2]),
        "reason=c19_slot_pairing"
    );
}

/// 2.2 / 4.1：饱和触顶 `u32::MAX` 首帧命中且波次仍落地，
/// 常规整除判据与中性夹具逐字节回落 C17 链。
#[test]
fn saturated_u32_max_first_frame_hits_and_wave_lands() {
    let saturated_chain = chain(10, 2, 4, u32::MAX);
    assert!(
        is_wave_frame(&saturated_chain),
        "reason=saturated_first_frame"
    );
    assert!(
        !legacy_integer_division_only(&saturated_chain),
        "reason=legacy_misses_saturated_frame"
    );
    // 形态①元断言：旧整除判定与新实现必不同，恒定判据必失败。
    assert_ne!(
        is_wave_frame(&saturated_chain),
        legacy_integer_division_only(&saturated_chain),
        "reason=saturation_gate_is_real"
    );
    assert!(
        !is_wave_frame(&chain(10, 2, 4, u32::MAX - 1)),
        "reason=only_saturated_first_frame"
    );
    assert!(
        is_wave_frame(&chain(10, 2, 4, 12)),
        "reason=regular_divisibility"
    );
    assert!(
        !is_wave_frame(&chain(10, 2, 4, 11)),
        "reason=regular_non_wave_frame"
    );
    assert!(
        !is_wave_frame(&chain(10, 2, 0, u32::MAX)),
        "reason=no_division_by_zero"
    );
    assert!(
        !is_wave_frame(&chain(10, 2, 4, 0)),
        "reason=no_zero_remaining"
    );
    // 生产接缝：饱和预算派生 + 首帧承保令 DataB 金额仍落地。
    let field = wave_chain_field(Some(&saturated()), FALLBACK_RADIUS)
        .expect("reason=saturated_truth_present");
    assert_eq!(wave_chain_frames(&field, 3), (4, u32::MAX));
    let mut sim = build(wave_effect(), vec![saturated()], 0, BTreeMap::new());
    sim.step();
    assert_eq!(hp(&sim, 2), START_HP - 9, "reason=saturated_wave_lands");
    assert_ne!(hp(&sim, 2), START_HP, "reason=not_legacy_no_hit");
}

/// 3.1 / 4.2：C22 扩充后的规则组 244 条按 code 字面量稳定序、
/// 37 类动作分布、`Adtn` 四类动作 4 条、只映射既有 `EffectKind` 码（0–20）。
#[test]
fn spellapi_rules_are_code_id_stable_and_only_use_existing_effect_kinds() {
    // C22 D1：C18 的 16 条、C19 的 95 条、C20 的 58 条、C21 的 52 条与 C22 的 23 条合并为 244 条，
    // 仍按 code 字面量稳定序、同 code 内按 `effect_kind_code` 升序。
    let literals = [
        "AAns", "ACbf", "ACbf", "ACbf", "ACtb", "ACtb", "ACtc", "ACtc", "AEbl", "AEer", "AEfk",
        "AEfn", "AEim", "AEmb", "AEmb", "AEmb", "AEme", "AEsf", "AEsf", "AEsh", "AEsh", "AEst",
        "AEsv", "AEtq", "AEtq", "AHav", "AHbn", "AHbz", "AHdr", "AHdr", "AHds", "AHfs", "AHhb",
        "AHhb", "AHmt", "AHpx", "AHre", "AHtb", "AHtb", "AHtc", "AHtc", "AHwe", "AIco", "AIda",
        "AIda", "AIdc", "AIdc", "AIdi", "AIdi", "AIfa", "AIfs", "AIil", "AImo", "AIpm", "AIpv",
        "AIre", "AIrv", "AIsa", "AIsh", "AIsp", "AIta", "AItb", "AIvi", "AIwb", "ANab", "ANbf",
        "ANbf", "ANbf", "ANbr", "ANch", "ANcr", "ANcs", "ANdc", "ANdh", "ANdo", "ANdp", "ANef",
        "ANfb", "ANfb", "ANfd", "ANfd", "ANfl", "ANfl", "ANhs", "ANht", "ANin", "ANlm", "ANmo",
        "ANmr", "ANms", "ANpa", "ANrc", "ANrf", "ANrg", "ANse", "ANsg", "ANsi", "ANso", "ANsq",
        "ANst", "ANsu", "ANsw", "ANsy", "ANtm", "ANto", "ANvc", "ANwm", "AOcl", "AOeq", "AOeq",
        "AOfs", "AOhw", "AOhx", "AOmi", "AOsf", "AOsh", "AOsh", "AOvd", "AOwd", "AOwk", "AOws",
        "AOws", "AOww", "AOww", "AUan", "AUcb", "AUcb", "AUcs", "AUcs", "AUdc", "AUdc", "AUdd",
        "AUdp", "AUdp", "AUdr", "AUfa", "AUfn", "AUfn", "AUfu", "AUim", "AUim", "AUim", "AUin",
        "AUls", "AUsl", "Aabs", "Aabs", "Aadm", "Aadm", "Aami", "Aams", "Aast", "Aave", "Ablo",
        "Abrf", "Absk", "Abur", "Acan", "Acan", "Aclf", "Acmg", "Acoa", "Acoh", "Acoi", "Acpf",
        "Acri", "Acrs", "Acyc", "Adch", "Adch", "Adec", "Adis", "Adis", "Adtn", "Adtn", "Adtn",
        "Adtn", "Advm", "Advm", "Advm", "Aeat", "Aens", "Aent", "Aesn", "Aeye", "Afae", "Afla",
        "Afzy", "Ahea", "Ahwd", "Ainf", "Aivs", "Alsh", "Amel", "Amfl", "Amic", "Amil", "Amls",
        "Amls", "Andt", "Anhe", "Ansp", "Aosl", "Aply", "Apos", "Aprg", "Aprg", "Aprg", "Aps2",
        "Apsh", "Apxf", "Apxf", "Apxf", "Arai", "Arai", "Arav", "Arej", "Aroa", "Aroo", "Arpb",
        "Arpl", "Arpm", "Asds", "Asds", "Ashm", "Ashm", "Ashs", "Ashs", "Aslo", "Aspl", "Aspl",
        "Asps", "Asps", "Asta", "Aste", "Aste", "Astn", "Atau", "Auco", "Auco", "Auhf", "Avng",
        "Avng", "Aweb",
    ];
    assert_eq!(SPELLAPI_PRIMITIVE_RULES.len(), 244, "reason=rule_count_244");
    assert_eq!(SPELLAPI_PRIMITIVE_RULES.len(), literals.len());
    for (index, (literal, rule)) in literals
        .iter()
        .zip(SPELLAPI_PRIMITIVE_RULES.iter())
        .enumerate()
    {
        assert_eq!(
            rule.code,
            code_id(literal),
            "reason=code_id_stable index={index}"
        );
    }
    let unique: BTreeSet<DefId> = SPELLAPI_PRIMITIVE_RULES
        .iter()
        .map(|rule| rule.code)
        .collect();
    assert_eq!(unique.len(), 188, "reason=multi_action_rules_share_codes");
    let count = |action| {
        SPELLAPI_PRIMITIVE_RULES
            .iter()
            .filter(|rule| rule.action == action)
            .count()
    };
    assert_eq!(count(SpellApiAction::Dispel), 8, "reason=dispel_eight");
    assert_eq!(
        count(SpellApiAction::EndBuffGroup),
        2,
        "reason=end_buff_two"
    );
    assert_eq!(count(SpellApiAction::BurnMana), 4, "reason=burn_mana_four");
    assert_eq!(count(SpellApiAction::HoldPosition), 1, "reason=hold_one");
    assert_eq!(
        count(SpellApiAction::DismissSummons),
        1,
        "reason=dismiss_one"
    );
    for rule in SPELLAPI_PRIMITIVE_RULES {
        let code = effect_kind_code(rule.primitive);
        assert!(code <= 20, "reason=no_new_effect_kind_code");
        assert_eq!(
            decode_effect_kind(code),
            Some(rule.primitive),
            "reason=stable_code_roundtrip"
        );
    }
    // C20 后 `Adtn` 有 `BurnMana` / `KillUnit` / `SpellDamage` / `Dispel` 四条，
    // 同 `Damage` 原语按 action 名稳定序、码 0 先于码 13。
    let adtn = spellapi_rules_by_code(code_id("Adtn"));
    assert_eq!(adtn.len(), 4, "reason=adtn_four_rules");
    assert_eq!(adtn[0].action, SpellApiAction::BurnMana);
    assert_eq!(adtn[0].primitive, EffectKind::Damage, "reason=damage_first");
    assert_eq!(adtn[1].action, SpellApiAction::KillUnit);
    assert_eq!(
        adtn[1].primitive,
        EffectKind::Damage,
        "reason=damage_second"
    );
    assert_eq!(adtn[2].action, SpellApiAction::SpellDamage);
    assert_eq!(adtn[2].primitive, EffectKind::Damage, "reason=damage_third");
    assert_eq!(adtn[3].action, SpellApiAction::Dispel);
    assert_eq!(adtn[3].primitive, EffectKind::Dispel, "reason=dispel_last");
    // C20 `SpellDamage` / `Damage`(码 0) 插到 `AIdc` 段首，首条查表随之改变。
    let rule: SpellApiPrimitiveRule = *spellapi_rule(code_id("AIdc")).expect("reason=rule_present");
    assert_eq!(rule.action, SpellApiAction::SpellDamage);
    assert_eq!(rule.primitive, EffectKind::Damage, "reason=damage_mapping");
    let a_idc = spellapi_rules_by_code(code_id("AIdc"));
    assert_eq!(a_idc.len(), 2, "reason=a_idc_two_rules");
    assert_eq!(a_idc[1].primitive, EffectKind::Dispel);
    assert!(
        spellapi_rule(UNREGISTERED_CODE).is_none(),
        "reason=unregistered_miss"
    );
    assert!(spellapi_rules_by_code(UNREGISTERED_CODE).is_empty());
}

/// 3.2 / 4.2：命中按 `def.semantic_code` 追加 `EffectDef`，
/// 金额 / 持续由 `CODE_ACTION_SLOTS` 真值可表达部分派生。
#[test]
fn spellapi_hit_appends_effect_defs_from_action_slot_truth() {
    let truth = truth();
    let single = spellapi_effects(code_id("AIdc"), truth);
    // C20：`AIdc` 段首新增 `SpellDamage`→`Damage`(码 0) 取 slot 1 真值，
    // 第 2 段 `Dispel` 无同 kind 配对、回落 C9 `value_slot = 2`。
    assert_eq!(single.len(), 2, "reason=c20_two_appended_segments");
    assert_eq!(
        single[0],
        EffectDef {
            kind: EffectKind::Damage,
            amount: truth.data[1],
            duration_frames: truth.duration_frames,
        },
        "reason=c20_action_slot_one"
    );
    assert_eq!(
        single[1],
        EffectDef {
            kind: EffectKind::Dispel,
            amount: truth.data[2],
            duration_frames: truth.duration_frames,
        },
        "reason=c9_value_slot_fallback"
    );
    let defs = definitions(
        ability(Vec::new(), code_id("AIdc"), vec![truth]),
        BTreeMap::new(),
        BTreeMap::new(),
        CONSTANT_TICK,
    );
    let chained = resolve_effects_with_semantics(
        &defs,
        &WorldGameplayState::default(),
        ABILITY,
        EntityId::NONE,
        false,
    );
    assert_eq!(chained, single, "reason=existing_append_point");
    // 真值变化必改变追加段，恒零 / 恒常量旧实现必失败。
    let mut variant = truth;
    variant.data[2] = 13;
    variant.duration_frames = 2;
    assert_ne!(
        spellapi_effects(code_id("AIdc"), variant),
        single,
        "reason=truth_is_real"
    );
    let adtn = spellapi_effects(code_id("Adtn"), truth);
    assert_eq!(adtn.len(), 4, "reason=adtn_four_appended");
    assert_eq!(adtn[0].kind, EffectKind::Damage, "reason=burn_mana_damage");
    assert_eq!(adtn[1].kind, EffectKind::Damage, "reason=kill_unit_damage");
    assert_eq!(
        adtn[2].kind,
        EffectKind::Damage,
        "reason=spell_damage_damage"
    );
    assert_eq!(adtn[3].kind, EffectKind::Dispel, "reason=dispel_primitive");
    assert_eq!(adtn[0].amount, truth.data[0], "reason=c11_action_slot");
    assert_eq!(adtn[1].amount, truth.data[0], "reason=c20_damage_same_slot");
    assert_eq!(adtn[2].amount, truth.data[0], "reason=c20_damage_same_slot");
    assert_eq!(adtn[3].amount, truth.data[0], "reason=c9_value_slot");
    assert!(
        adtn.iter()
            .all(|effect| effect.duration_frames == truth.duration_frames),
        "reason=duration_from_level"
    );
}

/// 3.3 / 4.2：缺表 / 未登记 code / 合成 fixture 逐字节回落 C17 链，
/// 形态①元断言让「未登记 code 也追加」的旧实现必失败。
#[test]
fn missing_unregistered_and_synthetic_fixtures_fall_back_to_c17_chain() {
    let truth = truth();
    assert!(spellapi_effects(UNREGISTERED_CODE, truth).is_empty());
    assert!(
        spellapi_effects(code_id("AIdc"), level()).is_empty(),
        "reason=synthetic_fixture"
    );
    // 形态①元断言：缺陷态会追加一段、新实现必为空。
    assert!(
        !legacy_always_append(&truth).is_empty(),
        "reason=legacy_is_nonempty"
    );
    assert_ne!(
        spellapi_effects(UNREGISTERED_CODE, truth),
        legacy_always_append(&truth),
        "reason=unregistered_no_append"
    );
    let base = definitions(
        ability(Vec::new(), 0, vec![truth]),
        BTreeMap::new(),
        BTreeMap::new(),
        CONSTANT_TICK,
    );
    let unregistered = definitions(
        ability(Vec::new(), UNREGISTERED_CODE, vec![truth]),
        BTreeMap::new(),
        BTreeMap::new(),
        CONSTANT_TICK,
    );
    let missing = definitions(
        ability(Vec::new(), code_id("AIdc"), Vec::new()),
        BTreeMap::new(),
        BTreeMap::new(),
        CONSTANT_TICK,
    );
    let world = WorldGameplayState::default();
    let c17_chain = conditional_effects(&base, &world, ABILITY, EntityId::NONE, polarity());
    assert_eq!(
        conditional_effects(&unregistered, &world, ABILITY, EntityId::NONE, polarity()),
        c17_chain,
        "reason=unregistered_byte_exact"
    );
    // 缺表时 C9 语义段仍按既有口径追加零值段，故与 `resolve_effects()`
    // 的 C17 链逐字节对比，证明本批追加点未激活。
    assert_eq!(
        conditional_effects(&missing, &world, ABILITY, EntityId::NONE, polarity()),
        resolve_effects(&missing, &world, ABILITY, EntityId::NONE),
        "reason=missing_levels_byte_exact"
    );
    assert!(
        resolve_effects_with_semantics(&missing, &world, ABILITY, EntityId::NONE, false).is_empty(),
        "reason=missing_levels_no_spellapi_append"
    );
    assert_eq!(
        resolve_effects(&base, &world, ABILITY, EntityId::NONE),
        c17_chain,
        "reason=resolve_chain_unchanged"
    );
}

/// 4.3 / 4.4：`EffectKind` 码表 / 三版本号仍 24、golden hash 两次实跑一致、
/// 静态表按 C9 先例不进 `compute_defs_hash`、内容身份不变。
#[test]
fn effect_kind_table_versions_and_defs_hash_identity_stay_stable() {
    for code in 0..=20u8 {
        assert_eq!(
            effect_kind_code(decode_effect_kind(code).expect("reason=code_present")),
            code,
            "reason=stable_code_roundtrip"
        );
    }
    assert_eq!(decode_effect_kind(21), None, "reason=no_new_code");
    assert_eq!(
        effect_kind_code(EffectKind::Dispel),
        13,
        "reason=dispel_code_13"
    );
    assert_eq!(
        effect_kind_code(EffectKind::Wave),
        15,
        "reason=wave_code_15"
    );
    assert_eq!(SNAPSHOT_VERSION, 24, "reason=snapshot_version_24");
    assert_eq!(SIM_VERSION, 24, "reason=sim_version_24");
    let snapshot = build(wave_effect(), vec![truth()], 0, BTreeMap::new()).capture_snapshot();
    assert_eq!(snapshot.version, 24, "reason=snapshot_header_version_24");
    assert_eq!(snapshot.sim_version, 24, "reason=snapshot_header_sim_24");
    let gameplay_src = include_str!("../src/gameplay.rs");
    assert!(
        !gameplay_src.contains("SPELLAPI_PRIMITIVE_RULES"),
        "reason=rules_not_hashed"
    );
    assert!(
        !gameplay_src.contains("ability_spellapi_rules"),
        "reason=module_not_hashed"
    );
    assert!(
        gameplay_src.contains("hasher.write_u32(def.semantic_code)"),
        "reason=layout_unchanged"
    );
    let build_defs = || {
        definitions(
            ability(Vec::new(), code_id("Adtn"), vec![truth()]),
            BTreeMap::new(),
            BTreeMap::new(),
            CONSTANT_TICK,
        )
    };
    assert_eq!(
        build_defs().content_hash(),
        build_defs().content_hash(),
        "reason=golden_twice"
    );
    let changed = definitions(
        ability(Vec::new(), code_id("Adtn"), vec![level()]),
        BTreeMap::new(),
        BTreeMap::new(),
        CONSTANT_TICK,
    );
    assert_ne!(
        build_defs().content_hash(),
        changed.content_hash(),
        "reason=truth_changes_identity"
    );
}

/// 4.3：双实例逐帧状态哈希 / 快照一致、`first_difference()` 为 `None`。
#[test]
fn dual_instance_hash_and_snapshot_stay_deterministic() {
    let mut first = build(
        wave_effect(),
        vec![truth()],
        code_id("AIdc"),
        BTreeMap::new(),
    );
    let mut second = build(
        wave_effect(),
        vec![truth()],
        code_id("AIdc"),
        BTreeMap::new(),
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

/// 3.3 / 4.3：R1.4 建筑 / 资源点 MUST NOT 获得 `Move` 资格，
/// 框选含建筑时只为可移动单位生成 `Move`。
#[test]
fn buildings_never_gain_move_eligibility_r1_4() {
    let roles: BTreeMap<DefId, FactionUnitRole> =
        [(BUILDING_DEF, role(true)), (WORKER_DEF, role(false))]
            .into_iter()
            .collect();
    let defs = definitions(
        ability(Vec::new(), code_id("Adtn"), vec![truth()]),
        roles,
        BTreeMap::new(),
        CONSTANT_TICK,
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
    // `CommandQueue::submit` 要求 Spawn 的正 speed，建筑不可移动性由
    // `FactionUnitRole.is_building` 与 `UnitDef.speed_raw == 0` 决定（R1.4）。
    sim.submit_command(spawn(CASTER, 1, 0, BUILDING_DEF))
        .expect("reason=building_spawn");
    sim.submit_command(spawn(CASTER, 2, 2, WORKER_DEF))
        .expect("reason=worker_spawn");
    sim.step();
    let tables = sim.definition_tables();
    assert!(
        !tables.is_movable_def(BUILDING_DEF),
        "reason=building_not_movable"
    );
    assert!(tables.is_movable_def(WORKER_DEF), "reason=worker_movable");
    let selection = [
        EntityId::new(1).expect("reason=id"),
        EntityId::new(2).expect("reason=id"),
    ];
    assert_eq!(
        sim.movable_selection(&selection),
        vec![EntityId::new(2).expect("reason=id")],
        "reason=only_movable_units"
    );
    assert_ne!(
        sim.movable_selection(&selection),
        selection.to_vec(),
        "reason=filter_is_not_identity"
    );
}

/// 4.4：形态①第一证据汇总——无条件取 `data[1]` / 饱和首帧不命中 /
/// 未登记 code 也追加三缺陷态与新实现均可区分。
#[test]
fn reverse_assertions_cover_three_defect_states() {
    let mut fixture = level();
    fixture.data[2] = 77;
    assert_ne!(
        fixture.data[2],
        legacy_unconditional_datab(&fixture),
        "reason=defect_state_1"
    );
    let saturated_chain = chain(10, 2, 4, u32::MAX);
    assert_ne!(
        is_wave_frame(&saturated_chain),
        legacy_integer_division_only(&saturated_chain),
        "reason=defect_state_2"
    );
    let truth = truth();
    assert_ne!(
        spellapi_effects(UNREGISTERED_CODE, truth),
        legacy_always_append(&truth),
        "reason=defect_state_3"
    );
    assert_ne!(
        spellapi_effects(code_id("AIdc"), truth),
        spellapi_effects(code_id("Adtn"), truth),
        "reason=registered_code_matters"
    );
    assert!(
        spellapi_effects(code_id("AIdc"), truth)
            .iter()
            .all(|effect| effect.kind != EffectKind::Wave),
        "reason=c2_code_table_untouched"
    );
}
