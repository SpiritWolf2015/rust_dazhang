//! C19 / C20 / C21 / C22 D1–D3 专项回归：244 条 / 188 code 规则组字面量稳定序与同 code
//! 连续段、五类新动作到既有 `EffectKind` 的映射、既有追加点双门控与
//! 槽位配对、命中 / 未命中回落 C18 链、内容身份 / 三版本号 / 双实例
//! 确定性、R1.4 不可移动性与 `compute_defs_hash` 布局。
//!
//! 形态①第一证据：测试内构造反例 + 元断言防退化，让「规则组非稳定序 /
//! 同 code 不连续」「双门控失效」「未登记 code 也追加」「槽位错配」四
//! 缺陷态必失败、新实现必通过；第二证据「刻意改坏被测代码 A-B 验红」
//! 由主 agent 在 VM 跑（本文件只保证可失败）。全部为内联合成原创整数，
//! 零文件 IO、零资产、零外部依赖、零 `f64` / `HashMap` / 墙钟 /
//! 独立随机源 / `tick(dt)` 浮点秒制、零新增权威运行态字段
//! （ADR 0001 / 0002 / 0004 / 0005）。数值真值不冻结进编译期默认常量，
//! golden hash 按新实现两次实跑复核同值；实现状态仍「部分落地」，
//! 不冒充 213 个 code 逐项对齐或已人工验收。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::ability_semantics::{ABILITY_SEMANTICS, code_id, semantics_by_code};
use w3_core::{
    AREA_WAVE_RULES, AbilityDef, AbilityLevelDef, CODE_ACTION_SLOTS, CastPolarity, CombatConstants,
    Command, CommandKind, DefId, EffectDef, EffectKind, EntityId, FactionSlot, FactionUnitRole,
    Frame, FrozenDefinitions, GameplayCommand, GameplayCommandKind, MatchConfig,
    MeleeMechanismsConstants, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION, SPELLAPI_PRIMITIVE_RULES,
    SimFixed, SpellApiAction, SpellApiPrimitiveRule, StaticWorld, UnitDef, WorldGameplayState,
    action_slots_by_code, conditional_effects, decode_effect_kind, effect_kind_code,
    resolve_effects, resolve_effects_with_semantics, spellapi_effects, spellapi_rule,
    spellapi_rules_by_code, wave_chain_field,
};

const ABILITY: DefId = 9819;
const BUILDING_DEF: DefId = 701;
const WORKER_DEF: DefId = 702;
const CASTER: u8 = 1;
const TARGET_OWNER: u8 = 2;
const START_HP: i64 = 100;
const CONSTANT_TICK: i64 = 3;
/// `AOsh`：C11 静态动作槽位表把 `EffectKind::Wave` 配到 slot 2。
const SLOT_CODE: DefId = code_id("AOsh");
/// 刻意不在 C9 的 213 真 code 白名单 / 规则组内的未登记 code 反例。
const UNREGISTERED_CODE: DefId = code_id("ZZZZ");

/// 上游 `openwar3@f66d2830` 的 213 真 code 键（`SPELL_HANDLERS` /
/// `KNOWN_ABILITIES`）+ 1 条用户 2026-12-31 拍板的独立 code 条目
/// （`ACbc`，上游无 handler 键）= 214；按 `CODEBUDDY.md §3` /
/// `UPSTREAM.md:38` Q10 只写定性结论、不写死可漂移计数为「已核」常数，
/// 改用相对表达，复核入口 `git diff --stat` / `--numstat` / `--shortstat`。
const UPSTREAM_REAL_CODE_KEYS: usize = 213;
const USER_PINNED_CODE_ENTRIES: usize = 1;
const EXPECTED_SEMANTICS_LEN: usize = UPSTREAM_REAL_CODE_KEYS + USER_PINNED_CODE_ENTRIES;

/// 244 条规则按 code 字面量稳定序的期望字面量表（C21 展开共享 helper 与
/// 对象内别名引用键、C22 承接剩余单处动作后，测试内夹具，非第二套查表）。
const LITERALS: &[&str] = &[
    "AAns", "ACbf", "ACbf", "ACbf", "ACtb", "ACtb", "ACtc", "ACtc", "AEbl", "AEer", "AEfk", "AEfn",
    "AEim", "AEmb", "AEmb", "AEmb", "AEme", "AEsf", "AEsf", "AEsh", "AEsh", "AEst", "AEsv", "AEtq",
    "AEtq", "AHav", "AHbn", "AHbz", "AHdr", "AHdr", "AHds", "AHfs", "AHhb", "AHhb", "AHmt", "AHpx",
    "AHre", "AHtb", "AHtb", "AHtc", "AHtc", "AHwe", "AIco", "AIda", "AIda", "AIdc", "AIdc", "AIdi",
    "AIdi", "AIfa", "AIfs", "AIil", "AImo", "AIpm", "AIpv", "AIre", "AIrv", "AIsa", "AIsh", "AIsp",
    "AIta", "AItb", "AIvi", "AIwb", "ANab", "ANbf", "ANbf", "ANbf", "ANbr", "ANch", "ANcr", "ANcs",
    "ANdc", "ANdh", "ANdo", "ANdp", "ANef", "ANfb", "ANfb", "ANfd", "ANfd", "ANfl", "ANfl", "ANhs",
    "ANht", "ANin", "ANlm", "ANmo", "ANmr", "ANms", "ANpa", "ANrc", "ANrf", "ANrg", "ANse", "ANsg",
    "ANsi", "ANso", "ANsq", "ANst", "ANsu", "ANsw", "ANsy", "ANtm", "ANto", "ANvc", "ANwm", "AOcl",
    "AOeq", "AOeq", "AOfs", "AOhw", "AOhx", "AOmi", "AOsf", "AOsh", "AOsh", "AOvd", "AOwd", "AOwk",
    "AOws", "AOws", "AOww", "AOww", "AUan", "AUcb", "AUcb", "AUcs", "AUcs", "AUdc", "AUdc", "AUdd",
    "AUdp", "AUdp", "AUdr", "AUfa", "AUfn", "AUfn", "AUfu", "AUim", "AUim", "AUim", "AUin", "AUls",
    "AUsl", "Aabs", "Aabs", "Aadm", "Aadm", "Aami", "Aams", "Aast", "Aave", "Ablo", "Abrf", "Absk",
    "Abur", "Acan", "Acan", "Aclf", "Acmg", "Acoa", "Acoh", "Acoi", "Acpf", "Acri", "Acrs", "Acyc",
    "Adch", "Adch", "Adec", "Adis", "Adis", "Adtn", "Adtn", "Adtn", "Adtn", "Advm", "Advm", "Advm",
    "Aeat", "Aens", "Aent", "Aesn", "Aeye", "Afae", "Afla", "Afzy", "Ahea", "Ahwd", "Ainf", "Aivs",
    "Alsh", "Amel", "Amfl", "Amic", "Amil", "Amls", "Amls", "Andt", "Anhe", "Ansp", "Aosl", "Aply",
    "Apos", "Aprg", "Aprg", "Aprg", "Aps2", "Apsh", "Apxf", "Apxf", "Apxf", "Arai", "Arai", "Arav",
    "Arej", "Aroa", "Aroo", "Arpb", "Arpl", "Arpm", "Asds", "Asds", "Ashm", "Ashm", "Ashs", "Ashs",
    "Aslo", "Aspl", "Aspl", "Asps", "Asps", "Asta", "Aste", "Aste", "Astn", "Atau", "Auco", "Auco",
    "Auhf", "Avng", "Avng", "Aweb",
];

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

fn unit_defs() -> Vec<(DefId, UnitDef)> {
    vec![
        (
            BUILDING_DEF,
            UnitDef {
                hp: 100,
                mana: 0,
                speed_raw: 0,
                damage: 0,
                range_raw: 0,
                supply: 0,
                train_frames: 1,
            },
        ),
        (
            WORKER_DEF,
            UnitDef {
                hp: 100,
                mana: 0,
                speed_raw: 3 << 16,
                damage: 1,
                range_raw: 10 << 16,
                supply: 1,
                train_frames: 1,
            },
        ),
    ]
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
) -> FrozenDefinitions {
    let mut mechanisms = MeleeMechanismsConstants::default();
    mechanisms.combat = CombatConstants {
        chain_bounce_damage_per_tick: CONSTANT_TICK,
        ..CombatConstants::default()
    };
    FrozenDefinitions::new(unit_defs(), vec![(ABILITY, def)], Vec::new(), Vec::new())
        .expect("reason=definitions_valid")
        .with_melee_mechanisms(mechanisms)
        .with_faction_unit_roles(roles)
        .with_ability_meta_slots(slots)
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

/// 形态①反例：槽位错配（恒取 slot 0）的旧实现，仅作元断言、不作查表出口。
fn legacy_fixed_slot_zero(level: &AbilityLevelDef) -> Vec<EffectDef> {
    spellapi_rules_by_code(SLOT_CODE)
        .iter()
        .map(|rule| EffectDef {
            kind: rule.primitive,
            amount: level.data[0],
            duration_frames: level.duration_frames,
        })
        .collect()
}

/// 形态①反例：双门控失效 / 未登记 code 也无条件追加一段的旧实现。
fn legacy_always_append(level: &AbilityLevelDef) -> Vec<EffectDef> {
    vec![EffectDef {
        kind: EffectKind::Dispel,
        amount: level.data[2],
        duration_frames: level.duration_frames,
    }]
}

/// 定义层不变量：规则组与期望字面量表逐项一致且字面量本身升序。
fn order_matches(rules: &[SpellApiPrimitiveRule], literals: &[&str]) -> bool {
    rules.len() == literals.len()
        && literals.windows(2).all(|pair| pair[0] <= pair[1])
        && rules
            .iter()
            .zip(literals)
            .all(|(rule, &literal)| rule.code == code_id(literal))
}

/// 定义层不变量：同 code 只出现一段（连续段查表前提）。
fn grouped(rules: &[SpellApiPrimitiveRule]) -> bool {
    let mut seen: BTreeSet<DefId> = BTreeSet::new();
    for (index, rule) in rules.iter().enumerate() {
        if index > 0 && rules[index - 1].code == rule.code {
            continue;
        }
        if !seen.insert(rule.code) {
            return false;
        }
    }
    true
}

/// 定义层不变量：同 code 段内按 `primitive` 稳定字节序登记。
fn primitive_byte_order(rules: &[SpellApiPrimitiveRule]) -> bool {
    rules.windows(2).all(|pair| {
        pair[0].code != pair[1].code
            || effect_kind_code(pair[0].primitive) <= effect_kind_code(pair[1].primitive)
    })
}

/// 2.1 / 4.1：244 条规则按 code 字面量稳定序、188 个不同 code、
/// 同 code 多动作相邻连续段，含形态①反例元断言防退化。
#[test]
fn rules_are_code_literal_stable_and_grouped() {
    assert_eq!(SPELLAPI_PRIMITIVE_RULES.len(), 244, "reason=rule_count_244");
    let unique: BTreeSet<DefId> = SPELLAPI_PRIMITIVE_RULES
        .iter()
        .map(|rule| rule.code)
        .collect();
    assert_eq!(unique.len(), 188, "reason=unique_code_count_188");
    assert!(
        order_matches(SPELLAPI_PRIMITIVE_RULES, LITERALS),
        "reason=stable_literal_order"
    );
    assert!(
        grouped(SPELLAPI_PRIMITIVE_RULES),
        "reason=contiguous_segments"
    );
    assert!(
        primitive_byte_order(SPELLAPI_PRIMITIVE_RULES),
        "reason=primitive_byte_order"
    );
    for &code in &unique {
        let segment = spellapi_rules_by_code(code);
        let expected = SPELLAPI_PRIMITIVE_RULES
            .iter()
            .filter(|rule| rule.code == code)
            .count();
        assert_eq!(segment.len(), expected, "reason=continuous_lookup");
        assert!(segment.iter().all(|rule| rule.code == code));
    }
    assert!(spellapi_rules_by_code(UNREGISTERED_CODE).is_empty());
    // 形态①元断言：非稳定序 / 同 code 不连续的缺陷态必被拒绝。
    let mut broken = SPELLAPI_PRIMITIVE_RULES.to_vec();
    broken.swap(60, 80);
    assert!(
        !order_matches(&broken, LITERALS),
        "reason=defect_order_rejected"
    );
    assert!(!grouped(&broken), "reason=defect_grouping_rejected");
    assert!(
        order_matches(SPELLAPI_PRIMITIVE_RULES, LITERALS) && grouped(SPELLAPI_PRIMITIVE_RULES),
        "reason=new_implementation_passes"
    );
}

/// 2.2 / 4.1：五类新动作只映射到既有码表（C2 码 0–20），
/// [取舍] `Wave` / `SummonUnit` 的择一条件与 C18 五类动作分布不退化。
#[test]
fn five_new_actions_map_only_to_existing_effect_kinds() {
    let count = |action| {
        SPELLAPI_PRIMITIVE_RULES
            .iter()
            .filter(|rule| rule.action == action)
            .count()
    };
    assert_eq!(count(SpellApiAction::ApplyBuff), 72, "reason=apply_buff_72");
    assert_eq!(count(SpellApiAction::SpellHeal), 13, "reason=spell_heal_13");
    assert_eq!(count(SpellApiAction::AddSpellField), 17, "reason=field_17");
    assert_eq!(count(SpellApiAction::LaunchWave), 5, "reason=launch_wave_5");
    assert_eq!(count(SpellApiAction::RequestSummon), 24, "reason=summon_24");
    assert_eq!(count(SpellApiAction::Dispel), 8, "reason=c18_dispel_8");
    assert_eq!(count(SpellApiAction::EndBuffGroup), 2, "reason=c18_end_2");
    assert_eq!(count(SpellApiAction::BurnMana), 4, "reason=c18_burn_4");
    assert_eq!(count(SpellApiAction::HoldPosition), 1, "reason=c18_hold_1");
    assert_eq!(
        count(SpellApiAction::DismissSummons),
        1,
        "reason=c18_dismiss_1"
    );
    let mapping_ok = SPELLAPI_PRIMITIVE_RULES
        .iter()
        .all(|rule| match rule.action {
            SpellApiAction::ApplyBuff => rule.primitive == EffectKind::BuffStat,
            SpellApiAction::SpellHeal => rule.primitive == EffectKind::Heal,
            SpellApiAction::AddSpellField => {
                rule.primitive == EffectKind::Zone || rule.primitive == EffectKind::Wave
            }
            SpellApiAction::LaunchWave => rule.primitive == EffectKind::Wave,
            SpellApiAction::RequestSummon => {
                rule.primitive == EffectKind::Summon || rule.primitive == EffectKind::SummonUnit
            }
            _ => true,
        });
    assert!(mapping_ok, "reason=action_to_existing_primitive");
    for rule in SPELLAPI_PRIMITIVE_RULES {
        let code = effect_kind_code(rule.primitive);
        assert!(code <= 20, "reason=no_new_effect_kind_code");
        assert_eq!(decode_effect_kind(code), Some(rule.primitive));
    }
    // C21：`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中的 2 个 `addSpellField` 取 `Wave`，
    // 其余 15 个仍取 `Zone`；逐下标断言新增段、不新增 `EffectKind` 码。
    let wave_codes: BTreeSet<DefId> = AREA_WAVE_RULES.iter().map(|rule| rule.code).collect();
    assert!(
        wave_codes.contains(&code_id("AHbz")),
        "reason=wave_field_ahbz"
    );
    assert!(
        wave_codes.contains(&code_id("ANrf")),
        "reason=wave_field_anrf"
    );
    let fields: Vec<&SpellApiPrimitiveRule> = SPELLAPI_PRIMITIVE_RULES
        .iter()
        .filter(|rule| rule.action == SpellApiAction::AddSpellField)
        .collect();
    assert_eq!(fields.len(), 17, "reason=seventeen_add_spell_field");
    assert!(
        fields.iter().all(|rule| {
            if wave_codes.contains(&rule.code) {
                rule.primitive == EffectKind::Wave
            } else {
                rule.primitive == EffectKind::Zone
            }
        }),
        "reason=wave_field_hit_takes_wave"
    );
    assert_eq!(
        fields
            .iter()
            .filter(|rule| rule.primitive == EffectKind::Wave)
            .count(),
        2,
        "reason=two_wave_field_hits"
    );
    // `requestSummon` 只按 `CODE_ACTION_SLOTS` 的 `SummonUnit` 槽位真值择码 17。
    let summons: Vec<&SpellApiPrimitiveRule> = SPELLAPI_PRIMITIVE_RULES
        .iter()
        .filter(|rule| rule.action == SpellApiAction::RequestSummon)
        .collect();
    assert_eq!(summons.len(), 24, "reason=twenty_four_summon_rules");
    let unit_summon: Vec<&SpellApiPrimitiveRule> = summons
        .iter()
        .copied()
        .filter(|rule| rule.primitive == EffectKind::SummonUnit)
        .collect();
    assert_eq!(unit_summon.len(), 1, "reason=one_summon_unit");
    // C21 的 20 个新 `requestSummon` code 均无 `SummonUnit` 槽位真值 → 一律 `Summon`。
    assert_eq!(
        summons
            .iter()
            .filter(|rule| rule.primitive == EffectKind::Summon)
            .count(),
        23,
        "reason=twenty_three_summon"
    );
    assert!(
        summons
            .iter()
            .filter(|rule| rule.primitive == EffectKind::Summon)
            .all(|rule| {
                action_slots_by_code(rule.code)
                    .map(|entry| {
                        entry
                            .actions
                            .iter()
                            .all(|slot| slot.kind != EffectKind::SummonUnit)
                    })
                    .unwrap_or(true)
            }),
        "reason=no_summon_unit_slot_truth"
    );
    assert_eq!(
        unit_summon[0].code,
        code_id("AEfn"),
        "reason=aefn_summon_unit"
    );
    assert!(
        action_slots_by_code(code_id("AEfn"))
            .expect("reason=slot_entry_present")
            .actions
            .iter()
            .any(|action| action.kind == EffectKind::SummonUnit),
        "reason=slot_truth_is_real"
    );
    assert_eq!(
        effect_kind_code(EffectKind::BuffStat),
        2,
        "reason=buffstat_2"
    );
    assert_eq!(effect_kind_code(EffectKind::Heal), 1, "reason=heal_1");
    assert_eq!(effect_kind_code(EffectKind::Zone), 4, "reason=zone_4");
    assert_eq!(effect_kind_code(EffectKind::Wave), 15, "reason=wave_15");
    assert_eq!(effect_kind_code(EffectKind::Summon), 5, "reason=summon_5");
    assert_eq!(
        effect_kind_code(EffectKind::SummonUnit),
        17,
        "reason=summon_unit_17"
    );
}

/// 2.1 / 4.1：C18 重叠 code 保留原动作条目并与新条目相邻成段；
/// 仍为 2 条的 4 个重叠 code 走双条目断言，C20 后扩到 3 条 / 4 条
/// 的多动作 code 逐下标断言新增段，连续段查表一次给出。
#[test]
fn overlap_codes_keep_c18_entries_and_new_multi_action_codes_are_segmented() {
    let overlaps: &[(&str, SpellApiAction, EffectKind, SpellApiAction, EffectKind)] = &[
        (
            "AEsf",
            SpellApiAction::AddSpellField,
            EffectKind::Zone,
            SpellApiAction::EndBuffGroup,
            EffectKind::RemoveBuffCategory,
        ),
        (
            "AEtq",
            SpellApiAction::AddSpellField,
            EffectKind::Zone,
            SpellApiAction::EndBuffGroup,
            EffectKind::RemoveBuffCategory,
        ),
        (
            "Aabs",
            SpellApiAction::SpellHeal,
            EffectKind::Heal,
            SpellApiAction::BurnMana,
            EffectKind::Damage,
        ),
        (
            "Ashm",
            SpellApiAction::ApplyBuff,
            EffectKind::BuffStat,
            SpellApiAction::HoldPosition,
            EffectKind::Transform,
        ),
    ];
    for &(literal, new_action, new_kind, old_action, old_kind) in overlaps {
        let segment = spellapi_rules_by_code(code_id(literal));
        assert_eq!(segment.len(), 2, "reason=overlap_two_rules");
        assert!(
            segment
                .iter()
                .any(|rule| rule.action == new_action && rule.primitive == new_kind),
            "reason=new_entry_present"
        );
        assert!(
            segment
                .iter()
                .any(|rule| rule.action == old_action && rule.primitive == old_kind),
            "reason=c18_entry_preserved"
        );
        assert_eq!(
            spellapi_rule(code_id(literal)).map(|rule| rule.primitive),
            Some(segment[0].primitive),
            "reason=first_rule_lookup"
        );
    }
    // C20 新增 `SpellDamage` / `Damage` 段按 `effect_kind_code` 升序插到段首。
    let three: &[(&str, SpellApiAction, EffectKind, SpellApiAction, EffectKind)] = &[
        (
            "Advm",
            SpellApiAction::SpellDamage,
            EffectKind::Damage,
            SpellApiAction::SpellHeal,
            EffectKind::Heal,
        ),
        (
            "Aprg",
            SpellApiAction::SpellDamage,
            EffectKind::Damage,
            SpellApiAction::ApplyBuff,
            EffectKind::BuffStat,
        ),
    ];
    for &(literal, new_action, new_kind, old_action, old_kind) in three {
        let segment = spellapi_rules_by_code(code_id(literal));
        assert_eq!(segment.len(), 3, "reason=c20_three_rules");
        assert_eq!(segment[0].action, new_action, "reason=c20_head_action");
        assert_eq!(segment[0].primitive, new_kind, "reason=c20_head_kind");
        assert!(
            segment
                .iter()
                .any(|rule| rule.action == old_action && rule.primitive == old_kind),
            "reason=c19_entry_preserved"
        );
        assert!(
            primitive_byte_order(segment),
            "reason=segment_primitive_order"
        );
    }
    for &(literal, expected) in &[
        ("AIda", 2usize),
        ("AOeq", 2usize),
        ("AOww", 2usize),
        ("AUim", 3usize),
        ("Apxf", 3usize),
    ] {
        let segment = spellapi_rules_by_code(code_id(literal));
        assert_eq!(segment.len(), expected, "reason=multi_action_segment");
        assert!(
            primitive_byte_order(segment),
            "reason=segment_primitive_order"
        );
    }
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
    assert!(primitive_byte_order(adtn), "reason=adtn_stable_order");
    assert!(spellapi_rule(UNREGISTERED_CODE).is_none());
}

/// 3.1 / 4.2：既有追加点双门控与槽位配对，含 slot 错配反例元断言。
#[test]
fn spellapi_effects_double_gate_and_slot_pairing() {
    let truth = truth();
    assert!(
        wave_chain_field(Some(&truth), 0).is_some(),
        "reason=declared_gate_on"
    );
    assert!(
        semantics_by_code(SLOT_CODE).is_some(),
        "reason=whitelist_hit"
    );
    let paired = action_slots_by_code(SLOT_CODE)
        .expect("reason=slot_entry_present")
        .actions
        .iter()
        .find(|action| action.kind == EffectKind::Wave)
        .expect("reason=wave_slot_present")
        .slot;
    assert_eq!(paired, 2, "reason=wave_slot_two");
    let hit = spellapi_effects(SLOT_CODE, truth);
    // C20：`AOsh` 段首新增 `SpellDamage`→`Damage`(码 0)，按槽位真值取 slot 0。
    assert_eq!(hit.len(), 2, "reason=c20_two_appended_segments");
    assert_eq!(
        hit[0],
        EffectDef {
            kind: EffectKind::Damage,
            amount: truth.data[0],
            duration_frames: truth.duration_frames,
        },
        "reason=c20_damage_slot_zero"
    );
    assert_eq!(
        hit[1],
        EffectDef {
            kind: EffectKind::Wave,
            amount: truth.data[2],
            duration_frames: truth.duration_frames,
        },
        "reason=slot_pairing_and_duration_from_level"
    );
    let defs = definitions(
        ability(Vec::new(), SLOT_CODE, vec![truth]),
        BTreeMap::new(),
        BTreeMap::new(),
    );
    assert_eq!(
        resolve_effects_with_semantics(
            &defs,
            &WorldGameplayState::default(),
            ABILITY,
            EntityId::NONE,
            false
        ),
        hit,
        "reason=existing_append_point"
    );
    // 无同 kind 配对时回落 C9 `AbilitySemantic.value_slot`；
    // C20 后 `AIdc` 段首是 `SpellDamage`→`Damage`(slot 1)，第 2 段才是 `Dispel`。
    let fallback_code = code_id("AIdc");
    let value_slot = semantics_by_code(fallback_code)
        .expect("reason=semantic_present")
        .value_slot;
    assert_eq!(value_slot, 2, "reason=value_slot_truth");
    let fallback = spellapi_effects(fallback_code, truth);
    assert_eq!(fallback.len(), 2, "reason=c20_two_fallback_segments");
    assert_eq!(fallback[0].kind, EffectKind::Damage);
    assert_eq!(fallback[0].amount, truth.data[1], "reason=damage_slot_one");
    assert_eq!(fallback[1].kind, EffectKind::Dispel);
    assert_eq!(fallback[1].amount, truth.data[value_slot]);
    // 同 code 两动作按稳定段派生两段。
    let multi = spellapi_effects(code_id("AIda"), truth);
    assert_eq!(multi.len(), 2, "reason=two_appended_segments");
    assert_eq!(multi[0].kind, EffectKind::Heal, "reason=heal_first");
    assert_eq!(
        multi[1].kind,
        EffectKind::BuffStat,
        "reason=buffstat_second"
    );
    // 形态①元断言：槽位错配旧实现与新实现必可区分。
    assert_eq!(legacy_fixed_slot_zero(&truth)[0].amount, truth.data[0]);
    assert_ne!(
        hit,
        legacy_fixed_slot_zero(&truth),
        "reason=slot_pairing_is_real"
    );
    // 双门控失效 / 未登记 code 也追加的旧实现必可区分。
    assert!(
        !legacy_always_append(&truth).is_empty(),
        "reason=legacy_nonempty"
    );
    assert_ne!(
        spellapi_effects(UNREGISTERED_CODE, truth),
        legacy_always_append(&truth)
    );
    assert_ne!(
        spellapi_effects(SLOT_CODE, level()),
        legacy_always_append(&truth)
    );
    // 真值变化必改变追加段，恒常量旧实现必失败。
    let mut variant = truth;
    variant.data[2] = 13;
    variant.duration_frames = 2;
    assert_ne!(
        spellapi_effects(SLOT_CODE, variant),
        hit,
        "reason=truth_is_real"
    );
}

/// 3.2 / 4.2：缺表 / 未登记 code / 白名单内无规则 code / 合成 fixture
/// 逐字节回落 C18 链；含双门控失效与未登记 code 追加的反例元断言。
#[test]
fn missing_unregistered_and_synthetic_fixtures_fall_back_to_c18_chain() {
    let truth = truth();
    assert!(spellapi_effects(UNREGISTERED_CODE, truth).is_empty());
    assert!(
        spellapi_effects(SLOT_CODE, level()).is_empty(),
        "reason=declared_gate_off"
    );
    assert_eq!(wave_chain_field(Some(&level()), 0), None);
    let registered_no_rule = code_id("Adev");
    assert!(
        semantics_by_code(registered_no_rule).is_some(),
        "reason=whitelist_member"
    );
    assert!(
        spellapi_rule(registered_no_rule).is_none(),
        "reason=no_rule"
    );
    assert!(
        spellapi_effects(registered_no_rule, truth).is_empty(),
        "reason=no_rule_no_append"
    );
    let base = definitions(
        ability(Vec::new(), 0, vec![truth]),
        BTreeMap::new(),
        BTreeMap::new(),
    );
    let unregistered = definitions(
        ability(Vec::new(), UNREGISTERED_CODE, vec![truth]),
        BTreeMap::new(),
        BTreeMap::new(),
    );
    let missing = definitions(
        ability(Vec::new(), SLOT_CODE, Vec::new()),
        BTreeMap::new(),
        BTreeMap::new(),
    );
    let world = WorldGameplayState::default();
    let c18_chain = conditional_effects(&base, &world, ABILITY, EntityId::NONE, polarity());
    assert_eq!(
        conditional_effects(&unregistered, &world, ABILITY, EntityId::NONE, polarity()),
        c18_chain,
        "reason=unregistered_byte_exact"
    );
    assert_eq!(
        conditional_effects(&missing, &world, ABILITY, EntityId::NONE, polarity()),
        resolve_effects(&missing, &world, ABILITY, EntityId::NONE),
        "reason=missing_levels_byte_exact"
    );
    assert!(
        resolve_effects_with_semantics(&missing, &world, ABILITY, EntityId::NONE, false).is_empty(),
        "reason=missing_levels_no_append"
    );
    assert_eq!(
        resolve_effects(&base, &world, ABILITY, EntityId::NONE),
        c18_chain
    );
    assert_ne!(
        spellapi_effects(UNREGISTERED_CODE, truth),
        legacy_always_append(&truth),
        "reason=unregistered_no_append"
    );
    assert_ne!(
        spellapi_effects(SLOT_CODE, level()),
        legacy_always_append(&truth),
        "reason=declared_gate_is_real"
    );
}

/// 4.3 / 4.4：`EffectKind` 码表 / 三版本号 25、golden hash 两次实跑一致、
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
    assert_eq!(SNAPSHOT_VERSION, 32, "reason=snapshot_version_26");
    assert_eq!(SIM_VERSION, 32, "reason=sim_version_26");
    let snapshot = build(wave_effect(), vec![truth()], 0, BTreeMap::new()).capture_snapshot();
    assert_eq!(snapshot.version, 32, "reason=snapshot_header_version_26");
    assert_eq!(snapshot.sim_version, 32, "reason=snapshot_header_sim_26");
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
        !gameplay_src.contains("ability_spellapi_actions"),
        "reason=no_new_module_hashed"
    );
    assert!(
        gameplay_src.contains("hasher.write_u32(def.semantic_code)"),
        "reason=layout_unchanged"
    );
    let build_defs = || {
        definitions(
            ability(Vec::new(), SLOT_CODE, vec![truth()]),
            BTreeMap::new(),
            BTreeMap::new(),
        )
    };
    assert_eq!(
        build_defs().content_hash(),
        build_defs().content_hash(),
        "reason=golden_twice"
    );
    let changed = definitions(
        ability(Vec::new(), SLOT_CODE, vec![level()]),
        BTreeMap::new(),
        BTreeMap::new(),
    );
    assert_ne!(
        build_defs().content_hash(),
        changed.content_hash(),
        "reason=truth_changes_identity"
    );
    assert_eq!(
        SPELLAPI_PRIMITIVE_RULES.len(),
        244,
        "reason=table_not_in_identity"
    );
}

/// 4.3：含新规则命中的施法帧下双实例逐帧状态哈希 / 快照一致、
/// `first_difference()` 为 `None`。
#[test]
fn dual_instance_hash_and_snapshot_stay_deterministic() {
    let mut first = build(wave_effect(), vec![truth()], SLOT_CODE, BTreeMap::new());
    let mut second = build(wave_effect(), vec![truth()], SLOT_CODE, BTreeMap::new());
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

/// 3.2 / 4.3：R1.4 建筑 / 资源点 MUST NOT 获得 `Move` 资格，
/// 框选含建筑时只为可移动单位生成 `Move`。
#[test]
fn buildings_never_gain_move_eligibility_r1_4() {
    let roles: BTreeMap<DefId, FactionUnitRole> =
        [(BUILDING_DEF, role(true)), (WORKER_DEF, role(false))]
            .into_iter()
            .collect();
    let defs = definitions(
        ability(Vec::new(), SLOT_CODE, vec![truth()]),
        roles,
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

/// 4.4：形态①第一证据汇总——非稳定序 / 同 code 不连续、双门控失效、
/// 未登记 code 也追加、槽位错配四缺陷态与新实现均可区分。
#[test]
fn reverse_assertions_cover_four_defect_states() {
    let mut broken = SPELLAPI_PRIMITIVE_RULES.to_vec();
    broken.swap(60, 80);
    assert!(order_matches(SPELLAPI_PRIMITIVE_RULES, LITERALS));
    assert!(grouped(SPELLAPI_PRIMITIVE_RULES));
    assert!(
        !order_matches(&broken, LITERALS),
        "reason=defect_state_1_order"
    );
    assert!(!grouped(&broken), "reason=defect_state_1_grouping");
    let truth = truth();
    assert!(
        spellapi_effects(UNREGISTERED_CODE, truth).is_empty(),
        "reason=defect_state_3"
    );
    assert!(
        spellapi_effects(SLOT_CODE, level()).is_empty(),
        "reason=defect_state_2"
    );
    assert!(!legacy_always_append(&truth).is_empty());
    assert_ne!(
        spellapi_effects(UNREGISTERED_CODE, truth),
        legacy_always_append(&truth)
    );
    assert_ne!(
        spellapi_effects(SLOT_CODE, level()),
        legacy_always_append(&truth)
    );
    assert_ne!(
        spellapi_effects(SLOT_CODE, truth),
        legacy_fixed_slot_zero(&truth),
        "reason=defect_state_4"
    );
    assert_ne!(
        spellapi_effects(SLOT_CODE, truth),
        spellapi_effects(code_id("AIdc"), truth),
        "reason=registered_code_matters"
    );
    assert!(
        spellapi_effects(code_id("AIdc"), truth)
            .iter()
            .all(|effect| effect.kind != EffectKind::Wave)
    );
}

/// 4.3 / 4.4：124 个新 code 全在 213 真 code 白名单内、80 个有槽位真值；
/// 如实登记「部分落地」，不冒充 213 个 code 逐项对齐。C36 起静态表按
/// EXPECTED_SEMANTICS_LEN（213 上游真 code 键 + 1 用户拍板条目）定性化复核。
#[test]
fn new_codes_are_in_whitelist_and_use_existing_slot_truth() {
    assert_eq!(
        ABILITY_SEMANTICS.len(),
        EXPECTED_SEMANTICS_LEN,
        "reason=whitelist_213"
    );
    assert_eq!(CODE_ACTION_SLOTS.len(), 117, "reason=slot_table_117");
    assert_eq!(AREA_WAVE_RULES.len(), 9, "reason=area_wave_rules_9");
    let new_codes: BTreeSet<DefId> = SPELLAPI_PRIMITIVE_RULES
        .iter()
        .filter(|rule| {
            matches!(
                rule.action,
                SpellApiAction::ApplyBuff
                    | SpellApiAction::SpellHeal
                    | SpellApiAction::AddSpellField
                    | SpellApiAction::LaunchWave
                    | SpellApiAction::RequestSummon
            )
        })
        .map(|rule| rule.code)
        .collect();
    assert_eq!(new_codes.len(), 124, "reason=new_code_count_124");
    assert!(
        new_codes
            .iter()
            .all(|&code| semantics_by_code(code).is_some()),
        "reason=all_in_whitelist"
    );
    let with_slots = new_codes
        .iter()
        .filter(|&&code| action_slots_by_code(code).is_some())
        .count();
    assert_eq!(with_slots, 80, "reason=slot_truth_count_80");
    assert!(semantics_by_code(UNREGISTERED_CODE).is_none());
    assert!(
        new_codes.len() < ABILITY_SEMANTICS.len(),
        "reason=partial_coverage"
    );
}
