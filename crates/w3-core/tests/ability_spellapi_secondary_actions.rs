//! C20 / C21 / C22 D1–D3 专项回归：244 条 / 188 code 规则组字面量稳定序与同 code 连续段、
//! 8 类次主要动作映射到既有 5 种 `EffectKind`、4 处 (code, primitive)
//! 重复的多条同 kind 效果稳定序、既有追加点双门控与槽位配对、命中 /
//! 未命中回落 C19 链、内容身份 / 三版本号 / 双实例确定性、R1.4
//! 不可移动性与 `compute_defs_hash` 布局。
//!
//! 形态①第一证据：测试内构造反例 + 元断言防退化，让「规则组非稳定序 /
//! 同 code 不连续」「8 变体映射错配 / 新增码表」「宽口径 59 条混入」
//! 「双门控失效 / 未登记 code 也追加」「槽位错配」「4 处重复被去重」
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
    AbilityDef, AbilityLevelDef, CODE_ACTION_SLOTS, CastPolarity, CombatConstants, Command,
    CommandKind, DefId, EffectDef, EffectKind, EntityId, FactionSlot, FactionUnitRole, Frame,
    FrozenDefinitions, GameplayCommand, GameplayCommandKind, MatchConfig, MeleeMechanismsConstants,
    RtsMatch, SIM_VERSION, SNAPSHOT_VERSION, SPELLAPI_PRIMITIVE_RULES, SimFixed, SpellApiAction,
    SpellApiPrimitiveRule, StaticWorld, UnitDef, WorldGameplayState, action_slots_by_code,
    conditional_effects, decode_effect_kind, effect_kind_code, resolve_effects,
    resolve_effects_with_semantics, spellapi_effects, spellapi_rule, spellapi_rules_by_code,
    wave_chain_field,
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
/// 上游 213 真 code 键中未被 188 条规则组 code 覆盖的剩余数（25）；
/// 加 1 用户拍板独立 code 条目后为 26，同样按 Q10 用相对表达登记。
const UPSTREAM_REMAINING_CODES: usize = 25;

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

/// 注入等级真值：DataA / DataB / DataC 区分性反例、间隔与持续。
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

/// 形态①反例：宽口径 59 条把对象外共享 helper 的 `claimCorpses` 误归 `Apxf`。
fn wide_scope_defect() -> Vec<SpellApiPrimitiveRule> {
    let mut rules = SPELLAPI_PRIMITIVE_RULES.to_vec();
    let index = rules
        .iter()
        .rposition(|rule| rule.code == code_id("Apxf"))
        .expect("reason=apxf_present")
        + 1;
    rules.insert(
        index,
        SpellApiPrimitiveRule {
            code: code_id("Apxf"),
            action: SpellApiAction::ClaimCorpses,
            primitive: EffectKind::Resurrect,
        },
    );
    rules
}

/// C20 的 8 类动作标志（其余 10 类属 C18 / C19）。
fn is_c20_action(action: SpellApiAction) -> bool {
    matches!(
        action,
        SpellApiAction::SpellDamage
            | SpellApiAction::MorphToggle
            | SpellApiAction::EmitLightning
            | SpellApiAction::KillUnit
            | SpellApiAction::ClaimCorpses
            | SpellApiAction::HexUnit
            | SpellApiAction::RevealArea
            | SpellApiAction::ChangeOwner
    )
}

fn c20_codes() -> BTreeSet<DefId> {
    SPELLAPI_PRIMITIVE_RULES
        .iter()
        .filter(|rule| is_c20_action(rule.action))
        .map(|rule| rule.code)
        .collect()
}

fn c19_codes() -> BTreeSet<DefId> {
    SPELLAPI_PRIMITIVE_RULES
        .iter()
        .filter(|rule| !is_c20_action(rule.action))
        .map(|rule| rule.code)
        .collect()
}

fn count_action(action: SpellApiAction) -> usize {
    SPELLAPI_PRIMITIVE_RULES
        .iter()
        .filter(|rule| rule.action == action)
        .count()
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

/// 定义层不变量：同 code 段内按 `primitive` 的 `effect_kind_code` 升序登记。
fn primitive_byte_order(rules: &[SpellApiPrimitiveRule]) -> bool {
    rules.windows(2).all(|pair| {
        pair[0].code != pair[1].code
            || effect_kind_code(pair[0].primitive) <= effect_kind_code(pair[1].primitive)
    })
}

/// 定义层不变量：同 code 同 primitive 的条目按 action 名稳定序登记。
fn action_name_order(rules: &[SpellApiPrimitiveRule]) -> bool {
    rules.windows(2).all(|pair| {
        pair[0].code != pair[1].code
            || effect_kind_code(pair[0].primitive) != effect_kind_code(pair[1].primitive)
            || format!("{:?}", pair[0].action) <= format!("{:?}", pair[1].action)
    })
}

/// 定义层不变量：8 类新动作只映射到既有 5 种 `EffectKind`。
fn new_action_mapping_ok(rules: &[SpellApiPrimitiveRule]) -> bool {
    rules.iter().all(|rule| match rule.action {
        SpellApiAction::SpellDamage | SpellApiAction::KillUnit => {
            rule.primitive == EffectKind::Damage
        }
        SpellApiAction::MorphToggle | SpellApiAction::HexUnit | SpellApiAction::ChangeOwner => {
            rule.primitive == EffectKind::Transform
        }
        SpellApiAction::EmitLightning => rule.primitive == EffectKind::ChainBounce,
        SpellApiAction::RevealArea => rule.primitive == EffectKind::Reveal,
        SpellApiAction::ClaimCorpses => rule.primitive == EffectKind::Resurrect,
        _ => true,
    })
}

/// 定义层不变量：码表仍是 C2 的 0–20，不存在第 22 个码。
fn no_new_kind_code(codes: &[u8]) -> bool {
    codes
        .iter()
        .all(|&code| code <= 20 && decode_effect_kind(code).is_some())
        && decode_effect_kind(21).is_none()
}

/// 2.1 / 4.1：244 条规则 / 188 个 unique code 的 code 字面量稳定序、
/// 同 code 连续段与段内稳定序，含形态①反例元断言防退化。
#[test]
fn rules_are_code_literal_stable_grouped_and_counted() {
    assert_eq!(SPELLAPI_PRIMITIVE_RULES.len(), 244, "reason=rule_count_244");
    assert_eq!(LITERALS.len(), 244, "reason=literal_count_244");
    let unique: BTreeSet<DefId> = SPELLAPI_PRIMITIVE_RULES
        .iter()
        .map(|rule| rule.code)
        .collect();
    assert_eq!(unique.len(), 188, "reason=unique_code_count_188");
    assert!(order_matches(SPELLAPI_PRIMITIVE_RULES, LITERALS));
    assert!(grouped(SPELLAPI_PRIMITIVE_RULES));
    assert!(primitive_byte_order(SPELLAPI_PRIMITIVE_RULES));
    assert!(action_name_order(SPELLAPI_PRIMITIVE_RULES));
    for &code in &unique {
        let segment = spellapi_rules_by_code(code);
        let expected = SPELLAPI_PRIMITIVE_RULES
            .iter()
            .filter(|rule| rule.code == code)
            .count();
        assert_eq!(segment.len(), expected, "reason=continuous_lookup");
        assert!(segment.iter().all(|rule| rule.code == code));
        assert_eq!(
            spellapi_rule(code).map(|rule| rule.primitive),
            Some(segment[0].primitive)
        );
    }
    assert!(spellapi_rules_by_code(UNREGISTERED_CODE).is_empty());
    assert!(spellapi_rule(UNREGISTERED_CODE).is_none());
    // 形态①元断言：非稳定序 / 同 code 不连续的缺陷态必被拒绝。
    let mut broken = SPELLAPI_PRIMITIVE_RULES.to_vec();
    broken.swap(60, 80);
    assert!(
        !order_matches(&broken, LITERALS),
        "reason=defect_order_rejected"
    );
    assert!(!grouped(&broken), "reason=defect_grouping_rejected");
    // 形态①元断言：同 code 同 primitive 段内 action 名错序也必被拒绝。
    let mut misordered = SPELLAPI_PRIMITIVE_RULES.to_vec();
    let kill = misordered
        .iter()
        .position(|rule| rule.code == code_id("Adtn") && rule.action == SpellApiAction::KillUnit)
        .expect("reason=adtn_kill_unit_present");
    misordered.swap(kill, kill + 1);
    assert!(order_matches(&misordered, LITERALS));
    assert!(grouped(&misordered));
    assert!(primitive_byte_order(&misordered));
    assert!(
        !action_name_order(&misordered),
        "reason=defect_action_name_order_rejected"
    );
    // 形态①元断言：宽口径 59 条混入只改变条目数、不改变稳定序，也必须被拒绝。
    let wide = wide_scope_defect();
    assert_eq!(wide.len(), 245, "reason=wide_scope_extra_rule");
    assert!(grouped(&wide), "reason=wide_scope_is_ordered_defect");
    assert!(
        !order_matches(&wide, LITERALS),
        "reason=defect_wide_scope_rejected"
    );
    assert_eq!(
        wide.iter()
            .filter(|rule| rule.action == SpellApiAction::ClaimCorpses)
            .count(),
        9,
        "reason=wide_scope_nine_claim_corpses"
    );
    assert_eq!(
        count_action(SpellApiAction::ClaimCorpses),
        8,
        "reason=strict_scope_eight_claim_corpses"
    );
    assert!(
        SPELLAPI_PRIMITIVE_RULES
            .iter()
            .all(|rule| !(rule.code == code_id("Apxf")
                && rule.action == SpellApiAction::ClaimCorpses)),
        "reason=no_helper_attribution"
    );
    assert!(
        order_matches(SPELLAPI_PRIMITIVE_RULES, LITERALS)
            && grouped(SPELLAPI_PRIMITIVE_RULES)
            && primitive_byte_order(SPELLAPI_PRIMITIVE_RULES)
            && action_name_order(SPELLAPI_PRIMITIVE_RULES),
        "reason=new_implementation_passes"
    );
}

/// 2.2 / 4.1：8 变体按上游 code 数登记、只映射到既有 5 个码，
/// `effect_kind_code()` 与 C2 码 0–20 逐字节不动。
#[test]
fn eight_new_actions_map_only_to_existing_five_effect_kinds() {
    assert_eq!(count_action(SpellApiAction::SpellDamage), 31);
    assert_eq!(count_action(SpellApiAction::MorphToggle), 9);
    assert_eq!(count_action(SpellApiAction::EmitLightning), 7);
    assert_eq!(count_action(SpellApiAction::KillUnit), 5);
    assert_eq!(count_action(SpellApiAction::ClaimCorpses), 8);
    assert_eq!(count_action(SpellApiAction::HexUnit), 3);
    assert_eq!(count_action(SpellApiAction::RevealArea), 8);
    assert_eq!(count_action(SpellApiAction::ChangeOwner), 3);
    let new_total = [
        SpellApiAction::SpellDamage,
        SpellApiAction::MorphToggle,
        SpellApiAction::EmitLightning,
        SpellApiAction::KillUnit,
        SpellApiAction::ClaimCorpses,
        SpellApiAction::HexUnit,
        SpellApiAction::RevealArea,
        SpellApiAction::ChangeOwner,
    ]
    .iter()
    .map(|&action| count_action(action))
    .sum::<usize>();
    assert_eq!(new_total, 74, "reason=strict_scope_74_rules");
    assert_eq!(
        SPELLAPI_PRIMITIVE_RULES.len() - new_total,
        170,
        "reason=earlier_chain_170_rules"
    );
    assert!(new_action_mapping_ok(SPELLAPI_PRIMITIVE_RULES));
    for rule in SPELLAPI_PRIMITIVE_RULES {
        let code = effect_kind_code(rule.primitive);
        assert!(code <= 20, "reason=no_new_effect_kind_code");
        assert_eq!(decode_effect_kind(code), Some(rule.primitive));
    }
    assert_eq!(effect_kind_code(EffectKind::Damage), 0);
    assert_eq!(effect_kind_code(EffectKind::Transform), 8);
    assert_eq!(effect_kind_code(EffectKind::ChainBounce), 11);
    assert_eq!(effect_kind_code(EffectKind::Reveal), 16);
    assert_eq!(effect_kind_code(EffectKind::Resurrect), 18);
    let all_codes: Vec<u8> = (0..=20u8).collect();
    assert!(no_new_kind_code(&all_codes), "reason=c2_code_table_stable");
    // 形态①元断言：8 变体映射错配 / 新增码表的缺陷态必失败。
    let mut wrong = SPELLAPI_PRIMITIVE_RULES.to_vec();
    let index = wrong
        .iter()
        .position(|rule| rule.action == SpellApiAction::SpellDamage)
        .expect("reason=spell_damage_present");
    wrong[index].primitive = EffectKind::AreaDamage;
    assert!(
        !new_action_mapping_ok(&wrong),
        "reason=defect_mapping_rejected"
    );
    assert!(!no_new_kind_code(&[21]), "reason=defect_new_code_rejected");
    assert!(
        new_action_mapping_ok(SPELLAPI_PRIMITIVE_RULES) && no_new_kind_code(&all_codes),
        "reason=new_implementation_passes"
    );
}

/// 2.2 / 4.2：4 处 (code, primitive) 重复按稳定序产出多条同 kind 效果，
/// 派生链语义不变、不做合并去重。
#[test]
fn four_duplicate_code_primitive_pairs_keep_stable_effect_order() {
    let truth = truth();
    let aemb = spellapi_rules_by_code(code_id("AEmb"));
    assert_eq!(aemb.len(), 3, "reason=aemb_three_rules");
    assert_eq!(aemb[0].action, SpellApiAction::BurnMana);
    assert_eq!(aemb[1].action, SpellApiAction::SpellDamage);
    assert_eq!(aemb[2].action, SpellApiAction::EmitLightning);
    assert_eq!(aemb[0].primitive, EffectKind::Damage);
    assert_eq!(aemb[1].primitive, EffectKind::Damage);
    assert_eq!(aemb[2].primitive, EffectKind::ChainBounce);
    assert_eq!(
        spellapi_effects(code_id("AEmb"), truth),
        vec![
            EffectDef {
                kind: EffectKind::Damage,
                amount: truth.data[0],
                duration_frames: truth.duration_frames,
            },
            EffectDef {
                kind: EffectKind::Damage,
                amount: truth.data[0],
                duration_frames: truth.duration_frames,
            },
            EffectDef {
                kind: EffectKind::ChainBounce,
                amount: truth.data[0],
                duration_frames: truth.duration_frames,
            },
        ],
        "reason=aemb_stable_effects"
    );
    let adtn = spellapi_effects(code_id("Adtn"), truth);
    assert_eq!(adtn.len(), 4, "reason=adtn_four_effects");
    assert_eq!(adtn[0].kind, EffectKind::Damage);
    assert_eq!(adtn[1].kind, EffectKind::Damage);
    assert_eq!(adtn[2].kind, EffectKind::Damage);
    assert_eq!(adtn[3].kind, EffectKind::Dispel);
    assert!(adtn.iter().take(3).all(|e| e.amount == truth.data[0]));
    assert_eq!(adtn[3].amount, truth.data[0]);
    let asds = spellapi_effects(code_id("Asds"), truth);
    assert_eq!(asds.len(), 2, "reason=asds_two_effects");
    assert!(asds.iter().all(|e| e.kind == EffectKind::Damage));
    assert!(asds.iter().all(|e| e.amount == truth.data[0]));
    let auco = spellapi_effects(code_id("Auco"), truth);
    assert_eq!(auco.len(), 2, "reason=auco_two_effects");
    assert!(auco.iter().all(|e| e.kind == EffectKind::Damage));
    assert!(auco.iter().all(|e| e.amount == truth.data[1]));
    assert!(
        auco.iter()
            .all(|e| e.duration_frames == truth.duration_frames)
    );
    // 形态①元断言：把 4 处重复合并去重的旧实现必可区分。
    let mut dedup = auco.clone();
    dedup.dedup();
    assert_eq!(dedup.len(), 1, "reason=dedup_defect_shrinks");
    assert_ne!(auco, dedup, "reason=no_dedup_in_derivation");
    let mut variant = truth;
    variant.data[1] = 13;
    assert_ne!(
        spellapi_effects(code_id("Auco"), variant),
        auco,
        "reason=truth_is_real"
    );
}

/// 3.1 / 4.2：既有追加点双门控与槽位配对，含 slot 错配 / 双门控失效
/// 反例元断言；`AOsh` 命中后 `Damage` 与 `Wave` 两段按稳定序派生。
#[test]
fn spellapi_effects_double_gate_and_slot_pairing() {
    let truth = truth();
    assert!(
        wave_chain_field(Some(&truth), 0).is_some(),
        "reason=declared_gate_on"
    );
    assert!(semantics_by_code(SLOT_CODE).is_some());
    let paired = action_slots_by_code(SLOT_CODE)
        .expect("reason=slot_entry_present")
        .actions
        .iter()
        .find(|action| action.kind == EffectKind::Wave)
        .expect("reason=wave_slot_present")
        .slot;
    assert_eq!(paired, 2, "reason=wave_slot_two");
    let hit = spellapi_effects(SLOT_CODE, truth);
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
    // 无同 kind 配对时回落 C9 `AbilitySemantic.value_slot`。
    let fallback_code = code_id("AIdc");
    let value_slot = semantics_by_code(fallback_code)
        .expect("reason=semantic_present")
        .value_slot;
    assert_eq!(value_slot, 2, "reason=value_slot_truth");
    let fallback = spellapi_effects(fallback_code, truth);
    assert_eq!(fallback.len(), 2);
    assert_eq!(fallback[0].kind, EffectKind::Damage);
    assert_eq!(fallback[0].amount, truth.data[1]);
    assert_eq!(fallback[1].kind, EffectKind::Dispel);
    assert_eq!(fallback[1].amount, truth.data[value_slot]);
    // 形态①元断言：槽位错配旧实现与新实现必可区分。
    assert_eq!(legacy_fixed_slot_zero(&truth)[0].amount, truth.data[0]);
    assert_ne!(
        hit,
        legacy_fixed_slot_zero(&truth),
        "reason=slot_pairing_is_real"
    );
    // 双门控失效 / 未登记 code 也追加的旧实现必可区分。
    assert!(!legacy_always_append(&truth).is_empty());
    assert_ne!(
        spellapi_effects(UNREGISTERED_CODE, truth),
        legacy_always_append(&truth)
    );
    assert_ne!(
        spellapi_effects(SLOT_CODE, level()),
        legacy_always_append(&truth)
    );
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
/// 逐字节回落 C19 链；含双门控失效与未登记 code 追加的反例元断言。
#[test]
fn hit_and_miss_fall_back_to_c19_chain() {
    let truth = truth();
    assert!(spellapi_effects(UNREGISTERED_CODE, truth).is_empty());
    assert!(
        spellapi_effects(SLOT_CODE, level()).is_empty(),
        "reason=declared_gate_off"
    );
    assert_eq!(wave_chain_field(Some(&level()), 0), None);
    let registered_no_rule = code_id("Adev");
    assert!(semantics_by_code(registered_no_rule).is_some());
    assert!(spellapi_rule(registered_no_rule).is_none());
    assert!(spellapi_effects(registered_no_rule, truth).is_empty());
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
    let c19_chain = conditional_effects(&base, &world, ABILITY, EntityId::NONE, polarity());
    assert_eq!(
        conditional_effects(&unregistered, &world, ABILITY, EntityId::NONE, polarity()),
        c19_chain,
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
        c19_chain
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

/// 4.3 / 4.4：`EffectKind` 码表 / 三版本号 25、静态表按 C9 先例
/// 不进 `compute_defs_hash`、内容身份不变。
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
    assert_eq!(SNAPSHOT_VERSION, 31, "reason=snapshot_version_26");
    assert_eq!(SIM_VERSION, 31, "reason=sim_version_26");
    let snapshot = build(wave_effect(), vec![truth()], 0, BTreeMap::new()).capture_snapshot();
    assert_eq!(snapshot.version, 31, "reason=snapshot_header_version_26");
    assert_eq!(snapshot.sim_version, 31, "reason=snapshot_header_sim_26");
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
    assert_eq!(
        SPELLAPI_PRIMITIVE_RULES.len(),
        244,
        "reason=table_not_in_identity"
    );
}

/// 4.3：golden hash 按新实现两次实跑复核同值，真值变化必改变内容身份。
#[test]
fn golden_hash_two_runs_agree_and_truth_changes_identity() {
    let build_defs = || {
        definitions(
            ability(Vec::new(), code_id("Auco"), vec![truth()]),
            BTreeMap::new(),
            BTreeMap::new(),
        )
    };
    let first_run = build_defs().content_hash();
    let second_run = build_defs().content_hash();
    assert_eq!(first_run, second_run, "reason=golden_twice");
    let changed = definitions(
        ability(Vec::new(), code_id("Auco"), vec![level()]),
        BTreeMap::new(),
        BTreeMap::new(),
    );
    assert_ne!(
        first_run,
        changed.content_hash(),
        "reason=truth_changes_identity"
    );
    assert_eq!(SNAPSHOT_VERSION, 31);
    assert_eq!(SIM_VERSION, 31);
}

/// 4.3：含新规则命中的施法帧下双实例逐帧状态哈希 / 快照一致、
/// `first_difference()` 为 `None`。
#[test]
fn dual_instance_hash_and_snapshot_stay_deterministic() {
    let mut first = build(
        wave_effect(),
        vec![truth()],
        code_id("Auco"),
        BTreeMap::new(),
    );
    let mut second = build(
        wave_effect(),
        vec![truth()],
        code_id("Auco"),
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

/// 4.3 / 4.4：68 个 C20 动作 code 全在 213 真 code 白名单内、
/// 37 个有槽位真值 / 31 个无、36 个与既有代码重叠 / 32 个新 code，
/// 合并后剩余 25 个 code 未覆盖；如实登记「部分落地」。C36 起静态表按
/// EXPECTED_SEMANTICS_LEN（213 上游真 code 键 + 1 用户拍板条目）定性化复核。
#[test]
fn new_codes_are_in_whitelist_and_use_existing_slot_truth() {
    assert_eq!(
        ABILITY_SEMANTICS.len(),
        EXPECTED_SEMANTICS_LEN,
        "reason=whitelist_213"
    );
    assert_eq!(CODE_ACTION_SLOTS.len(), 117, "reason=slot_table_117");
    let c20 = c20_codes();
    let c19 = c19_codes();
    let all: BTreeSet<DefId> = SPELLAPI_PRIMITIVE_RULES
        .iter()
        .map(|rule| rule.code)
        .collect();
    assert_eq!(c20.len(), 68, "reason=c20_code_count_68");
    assert_eq!(c19.len(), 156, "reason=earlier_code_count_156");
    assert_eq!(all.len(), 188, "reason=merged_code_count_188");
    assert_eq!(c20.intersection(&c19).count(), 36, "reason=overlap_36");
    assert_eq!(c20.difference(&c19).count(), 32, "reason=new_only_32");
    // 剩余 code 数按 Q10 定性化：上游剩余 25 + 1 用户拍板独立条目 = 26，
    // 不写死可漂移的 26 为「已核」常数。
    assert_eq!(
        ABILITY_SEMANTICS.len() - all.len(),
        UPSTREAM_REMAINING_CODES + USER_PINNED_CODE_ENTRIES,
        "reason=remaining_25"
    );
    assert!(
        all.iter().all(|&code| semantics_by_code(code).is_some()),
        "reason=all_in_whitelist"
    );
    let with_slots = c20
        .iter()
        .filter(|&&code| action_slots_by_code(code).is_some())
        .count();
    assert_eq!(with_slots, 37, "reason=slot_truth_count_37");
    assert_eq!(c20.len() - with_slots, 31, "reason=no_slot_truth_count_31");
    assert!(semantics_by_code(UNREGISTERED_CODE).is_none());
    assert!(
        all.len() < ABILITY_SEMANTICS.len(),
        "reason=partial_coverage"
    );
}

/// 4.4 / 5.2：形态①第一证据汇总——非稳定序 / 同 code 不连续、
/// 宽口径 59 条混入、8 变体映射错配 / 新增码表、双门控失效、
/// 未登记 code 也追加、槽位错配、4 处重复去重八缺陷态必失败。
#[test]
fn reverse_assertions_cover_defect_states() {
    let truth = truth();
    // 缺陷态 ①：规则组非稳定序 / 同 code 不连续。
    let mut broken = SPELLAPI_PRIMITIVE_RULES.to_vec();
    broken.swap(60, 80);
    assert!(order_matches(SPELLAPI_PRIMITIVE_RULES, LITERALS));
    assert!(grouped(SPELLAPI_PRIMITIVE_RULES));
    assert!(
        !order_matches(&broken, LITERALS),
        "reason=defect_state_1_order"
    );
    assert!(!grouped(&broken), "reason=defect_state_1_grouping");
    // 缺陷态 ②：宽口径 59 条混入 `Apxf` 的 `claimCorpses`。
    let wide = wide_scope_defect();
    assert_eq!(wide.len(), 245);
    assert!(grouped(&wide));
    assert!(
        !order_matches(&wide, LITERALS),
        "reason=defect_state_2_wide_scope"
    );
    // 缺陷态 ③：8 变体映射错配 / 新增码表。
    let mut wrong = SPELLAPI_PRIMITIVE_RULES.to_vec();
    let index = wrong
        .iter()
        .position(|rule| rule.action == SpellApiAction::RevealArea)
        .expect("reason=reveal_area_present");
    wrong[index].primitive = EffectKind::AreaDamage;
    assert!(!new_action_mapping_ok(&wrong), "reason=defect_state_3");
    assert!(!no_new_kind_code(&[21]), "reason=defect_new_code");
    assert!(new_action_mapping_ok(SPELLAPI_PRIMITIVE_RULES));
    // 缺陷态 ④：双门控失效 / 未登记 code 也追加。
    assert!(!legacy_always_append(&truth).is_empty());
    assert!(
        spellapi_effects(UNREGISTERED_CODE, truth).is_empty(),
        "reason=defect_state_4_unregister"
    );
    assert!(
        spellapi_effects(SLOT_CODE, level()).is_empty(),
        "reason=defect_state_4_gate"
    );
    assert_ne!(
        spellapi_effects(UNREGISTERED_CODE, truth),
        legacy_always_append(&truth)
    );
    assert_ne!(
        spellapi_effects(SLOT_CODE, level()),
        legacy_always_append(&truth)
    );
    // 缺陷态 ⑤：槽位错配（恒取 slot 0）。
    assert_ne!(
        spellapi_effects(SLOT_CODE, truth),
        legacy_fixed_slot_zero(&truth),
        "reason=defect_state_5"
    );
    assert_eq!(legacy_fixed_slot_zero(&truth)[1].amount, truth.data[0]);
    assert_eq!(spellapi_effects(SLOT_CODE, truth)[1].amount, truth.data[2]);
    assert_ne!(truth.data[0], truth.data[2], "reason=slots_distinguishable");
    // 缺陷态 ⑥：4 处 (code, primitive) 重复被合并去重。
    let mut dedup = spellapi_effects(code_id("Auco"), truth);
    dedup.dedup();
    assert_eq!(dedup.len(), 1);
    assert_ne!(
        spellapi_effects(code_id("Auco"), truth),
        dedup,
        "reason=defect_state_6"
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
