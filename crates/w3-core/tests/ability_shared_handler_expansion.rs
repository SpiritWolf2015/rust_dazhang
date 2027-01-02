//! C21 / C22 D1–D3 专项回归：共享 helper 与剩余单处动作展开后的 244 条 /
//! 188 code 规则组 code 字面量稳定序与同 code 连续段、52 / 23 条新规则分别映射
//! 既有 7 种 `EffectKind`、既有追加点双门控与槽位配对、命中 / 未命中
//! （含未登记 code 反例）回落 C20 链、`compute_defs_hash` 内容身份 /
//! 三版本号 / golden hash 两次实跑、双实例逐帧确定性、R1.4 不可移动性。
//!
//! 形态①第一证据：测试内构造反例 + 元断言防退化，让「规则组非稳定序 /
//! 同 code 不连续」「52 条末尾追加而非合并」「helper 展开混入未登记 code /
//! 新动作变体」「新增 `EffectKind` 码」「`replenishPulse` 宽口径混入」
//! 「双门控失效 / 未登记 code 也追加」「槽位错配」缺陷态必失败、新实现
//! 必通过；第二证据「刻意改坏被测代码 A-B 验红」由主 agent 在 VM 跑
//! （本文件只保证可失败）。全部为内联合成原创整数，零文件 IO（除只读
//! `include_str!` 源码身份断言）、零资产、零外部依赖、零 `f64` /
//! `HashMap` / 墙钟 / 独立随机源 / `tick(dt)` 浮点秒制、零新增权威
//! 运行态字段（ADR 0001 / 0002 / 0004 / 0005）。数值真值不冻结进编译期
//! 默认常量；实现状态仍「部分落地」，不冒充 213 个 code 逐项对齐或
//! 已人工验收，剩 25 code 与 48 code 三类归属如实登记。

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
/// `AOsh`：C11 静态动作槽位表把 `EffectKind::Wave` 配到 slot 2（C20 既有碰撞点）。
const SLOT_CODE: DefId = code_id("AOsh");
/// `ACtc`：C21 别名引用键 `thunderClap` 展开，且 `CODE_ACTION_SLOTS` 有槽位真值。
const NEW_SLOT_CODE: DefId = code_id("ACtc");
/// 刻意不在 C9 的 213 真 code 白名单 / 规则组内的未登记 code 反例。
const UNREGISTERED_CODE: DefId = code_id("ZZZZ");
/// 白名单内但无规则的固有盲区 code（`devourSpell` 别名键）。
const REGISTERED_NO_RULE: DefId = code_id("Adev");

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

/// 244 条规则按 code 字面量稳定序的期望字面量表（测试内夹具，非第二套查表）。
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

/// C21 的 52 条 (code, action, primitive) 规则（按最终合并序，测试内夹具）。
const NEW_RULES: &[(&str, SpellApiAction, EffectKind)] = &[
    ("ACbf", SpellApiAction::SpellDamage, EffectKind::Damage),
    ("ACbf", SpellApiAction::ApplyBuff, EffectKind::BuffStat),
    ("ACbf", SpellApiAction::LaunchWave, EffectKind::Wave),
    ("ACtb", SpellApiAction::SpellDamage, EffectKind::Damage),
    ("ACtb", SpellApiAction::ApplyBuff, EffectKind::BuffStat),
    ("ACtc", SpellApiAction::SpellDamage, EffectKind::Damage),
    ("ACtc", SpellApiAction::ApplyBuff, EffectKind::BuffStat),
    ("AEst", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("AEsv", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("AHbz", SpellApiAction::AddSpellField, EffectKind::Wave),
    ("AHpx", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("AHre", SpellApiAction::ClaimCorpses, EffectKind::Resurrect),
    ("AHtb", SpellApiAction::SpellDamage, EffectKind::Damage),
    ("AHtb", SpellApiAction::ApplyBuff, EffectKind::BuffStat),
    ("AHtc", SpellApiAction::SpellDamage, EffectKind::Damage),
    ("AHtc", SpellApiAction::ApplyBuff, EffectKind::BuffStat),
    ("AIfa", SpellApiAction::RevealArea, EffectKind::Reveal),
    ("AIfs", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("AImo", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("AIpm", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("AIsh", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("AIta", SpellApiAction::RevealArea, EffectKind::Reveal),
    ("ANbf", SpellApiAction::SpellDamage, EffectKind::Damage),
    ("ANbf", SpellApiAction::ApplyBuff, EffectKind::BuffStat),
    ("ANbf", SpellApiAction::LaunchWave, EffectKind::Wave),
    ("ANlm", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("ANrf", SpellApiAction::AddSpellField, EffectKind::Wave),
    ("ANsg", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("ANsq", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("ANsw", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("ANto", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("ANwm", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("AOfs", SpellApiAction::RevealArea, EffectKind::Reveal),
    ("AOwd", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("AUan", SpellApiAction::ClaimCorpses, EffectKind::Resurrect),
    ("AUcb", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("AUcb", SpellApiAction::ClaimCorpses, EffectKind::Resurrect),
    ("AUfa", SpellApiAction::ApplyBuff, EffectKind::BuffStat),
    ("AUfu", SpellApiAction::ApplyBuff, EffectKind::BuffStat),
    ("Aeye", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("Afla", SpellApiAction::RevealArea, EffectKind::Reveal),
    ("Ahwd", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("Andt", SpellApiAction::RevealArea, EffectKind::Reveal),
    ("Aosl", SpellApiAction::ApplyBuff, EffectKind::BuffStat),
    ("Arai", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("Arai", SpellApiAction::ClaimCorpses, EffectKind::Resurrect),
    ("Arpl", SpellApiAction::SpellHeal, EffectKind::Heal),
    ("Arpm", SpellApiAction::SpellHeal, EffectKind::Heal),
    ("Aslo", SpellApiAction::ApplyBuff, EffectKind::BuffStat),
    ("Asta", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("Avng", SpellApiAction::RequestSummon, EffectKind::Summon),
    ("Avng", SpellApiAction::ClaimCorpses, EffectKind::Resurrect),
];

/// C18 / C19 / C20 的 18 变体加 C22 的 19 变体，共 37 变体。
const KNOWN_ACTIONS: [SpellApiAction; 37] = [
    SpellApiAction::Dispel,
    SpellApiAction::EndBuffGroup,
    SpellApiAction::BurnMana,
    SpellApiAction::HoldPosition,
    SpellApiAction::DismissSummons,
    SpellApiAction::ApplyBuff,
    SpellApiAction::SpellHeal,
    SpellApiAction::AddSpellField,
    SpellApiAction::LaunchWave,
    SpellApiAction::RequestSummon,
    SpellApiAction::SpellDamage,
    SpellApiAction::MorphToggle,
    SpellApiAction::EmitLightning,
    SpellApiAction::KillUnit,
    SpellApiAction::ClaimCorpses,
    SpellApiAction::HexUnit,
    SpellApiAction::RevealArea,
    SpellApiAction::ChangeOwner,
    SpellApiAction::Teleport,
    SpellApiAction::MassTeleport,
    SpellApiAction::Transmute,
    SpellApiAction::MirrorImage,
    SpellApiAction::CreateIllusion,
    SpellApiAction::ToggleImmolation,
    SpellApiAction::ToggleRoot,
    SpellApiAction::ToggleSpiritForm,
    SpellApiAction::Couple,
    SpellApiAction::Decouple,
    SpellApiAction::CallToArms,
    SpellApiAction::Taunt,
    SpellApiAction::Voodoo,
    SpellApiAction::Inferno,
    SpellApiAction::StartFactory,
    SpellApiAction::EntangleMine,
    SpellApiAction::ChargePlayer,
    SpellApiAction::ManaFlare,
    SpellApiAction::RevealEnemyStructures,
];

/// 14 个对象外 `AURA_BUFFS` 条目（无 handler、`applyAuras` 每帧驱动）。
const AURA_BUFF_CODES: &[&str] = &[
    "AEah", "AEar", "AHab", "AHad", "AOac", "AOae", "AUau", "AUav", "Aabr", "Aakb", "Aapl", "Aarm",
    "Aasl", "Aoar",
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
fn legacy_fixed_slot_zero(level: &AbilityLevelDef, code: DefId) -> Vec<EffectDef> {
    spellapi_rules_by_code(code)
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

/// 52 条期望规则展开为 (code, action, primitive) 三元组。
fn expected_new_rules() -> Vec<(DefId, SpellApiAction, EffectKind)> {
    NEW_RULES
        .iter()
        .map(|&(literal, action, primitive)| (code_id(literal), action, primitive))
        .collect()
}

fn expected_pair(rule: &SpellApiPrimitiveRule) -> Option<EffectKind> {
    expected_new_rules()
        .iter()
        .find(|(code, action, _)| *code == rule.code && *action == rule.action)
        .map(|(_, _, primitive)| *primitive)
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

/// 定义层不变量：所有 code 都在 213 真 code 白名单内。
fn all_in_whitelist(rules: &[SpellApiPrimitiveRule]) -> bool {
    rules
        .iter()
        .all(|rule| semantics_by_code(rule.code).is_some())
}

/// 定义层不变量：52 条新规则逐条命中且只映射到既有 7 种 `EffectKind`。
fn new_rules_present_and_mapped(rules: &[SpellApiPrimitiveRule]) -> bool {
    let expected = expected_new_rules();
    let hits: Vec<&SpellApiPrimitiveRule> = rules
        .iter()
        .filter(|rule| expected_pair(rule).is_some())
        .collect();
    hits.len() == 52
        && hits
            .iter()
            .all(|rule| rule.primitive == expected_pair(rule).expect("reason=pair_present"))
        && expected.iter().all(|(code, action, primitive)| {
            rules.iter().any(|rule| {
                rule.code == *code && rule.action == *action && rule.primitive == *primitive
            })
        })
}

/// 定义层不变量：`Arpl` / `Arpm` 的 `replenishPulse` 定义体只有 `spellHeal` 1 条/code。
fn replenish_scope_ok(rules: &[SpellApiPrimitiveRule]) -> bool {
    ["Arpl", "Arpm"].iter().all(|literal| {
        let segment: Vec<&SpellApiPrimitiveRule> = rules
            .iter()
            .filter(|rule| rule.code == code_id(literal))
            .collect();
        segment.len() == 1
            && segment[0].action == SpellApiAction::SpellHeal
            && segment[0].primitive == EffectKind::Heal
    })
}

/// 定义层不变量：动作变体名集合恰为 37 类，无第 38 变体。
fn no_new_action_variant(names: &BTreeSet<String>) -> bool {
    let expected: BTreeSet<String> = KNOWN_ACTIONS
        .iter()
        .map(|action| format!("{:?}", action))
        .collect();
    names.len() == 37 && *names == expected
}

/// 定义层不变量：码表仍是 C2 的 0–20，不存在第 22 个码。
fn no_new_kind_code(codes: &[u8]) -> bool {
    codes
        .iter()
        .all(|&code| code <= 20 && decode_effect_kind(code).is_some())
        && decode_effect_kind(21).is_none()
}

/// 形态①反例：把 52 条新规则末尾追加而非按 code 字面量合并。
fn tail_appended_defect() -> Vec<SpellApiPrimitiveRule> {
    let mut retained: Vec<SpellApiPrimitiveRule> = SPELLAPI_PRIMITIVE_RULES
        .iter()
        .copied()
        .filter(|rule| expected_pair(rule).is_none())
        .collect();
    let appended: Vec<SpellApiPrimitiveRule> = SPELLAPI_PRIMITIVE_RULES
        .iter()
        .copied()
        .filter(|rule| expected_pair(rule).is_some())
        .collect();
    retained.extend(appended);
    retained
}

/// 形态①反例：helper 展开混入未登记 code。
fn unregistered_injected_defect() -> Vec<SpellApiPrimitiveRule> {
    let mut rules = SPELLAPI_PRIMITIVE_RULES.to_vec();
    rules.push(SpellApiPrimitiveRule {
        code: UNREGISTERED_CODE,
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    });
    rules
}

/// 形态①反例：`replenishPulse` 宽口径把后随常量动作混入 `Arpl`。
fn wide_replenish_defect() -> Vec<SpellApiPrimitiveRule> {
    let mut rules = SPELLAPI_PRIMITIVE_RULES.to_vec();
    let index = rules
        .iter()
        .rposition(|rule| rule.code == code_id("Arpl"))
        .expect("reason=arpl_present")
        + 1;
    rules.insert(
        index,
        SpellApiPrimitiveRule {
            code: code_id("Arpl"),
            action: SpellApiAction::ApplyBuff,
            primitive: EffectKind::BuffStat,
        },
    );
    rules.insert(
        index + 1,
        SpellApiPrimitiveRule {
            code: code_id("Arpl"),
            action: SpellApiAction::SpellDamage,
            primitive: EffectKind::Damage,
        },
    );
    rules
}

/// 4.1：244 条 / 188 code 的 code 字面量稳定序、同 code 连续段与段内
/// 稳定序，含形态①反例元断言防退化。
#[test]
fn rules_are_244_code_literal_stable_grouped_and_counted() {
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
    // 形态①元断言：52 条末尾追加（而非合并）即使同 code 仍连续也必被拒绝。
    let tail = tail_appended_defect();
    assert_eq!(tail.len(), 244, "reason=tail_defect_same_count");
    assert!(grouped(&tail), "reason=tail_defect_is_grouped");
    assert!(
        !order_matches(&tail, LITERALS),
        "reason=defect_tail_append_rejected"
    );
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
    assert!(
        order_matches(SPELLAPI_PRIMITIVE_RULES, LITERALS)
            && grouped(SPELLAPI_PRIMITIVE_RULES)
            && primitive_byte_order(SPELLAPI_PRIMITIVE_RULES)
            && action_name_order(SPELLAPI_PRIMITIVE_RULES),
        "reason=new_implementation_passes"
    );
}

/// 4.1：52 条新规则的动作分布、只映射既有 7 种 `EffectKind`，
/// `effect_kind_code()` 与 C2 码 0–20 逐字节不动、37 变体齐备。
#[test]
fn fifty_two_new_rules_map_only_to_existing_seven_effect_kinds() {
    assert_eq!(NEW_RULES.len(), 52, "reason=fixture_52");
    assert!(new_rules_present_and_mapped(SPELLAPI_PRIMITIVE_RULES));
    assert_eq!(
        NEW_RULES
            .iter()
            .filter(|(_, action, _)| *action == SpellApiAction::RequestSummon)
            .count(),
        20,
        "reason=request_summon_20"
    );
    for (action, expected) in [
        (SpellApiAction::ApplyBuff, 10usize),
        (SpellApiAction::SpellDamage, 6),
        (SpellApiAction::ClaimCorpses, 5),
        (SpellApiAction::RevealArea, 5),
        (SpellApiAction::AddSpellField, 2),
        (SpellApiAction::LaunchWave, 2),
        (SpellApiAction::SpellHeal, 2),
    ] {
        assert_eq!(
            NEW_RULES.iter().filter(|(_, a, _)| *a == action).count(),
            expected,
            "reason=action_distribution"
        );
    }
    let kinds: BTreeSet<u8> = NEW_RULES
        .iter()
        .map(|(_, _, primitive)| effect_kind_code(*primitive))
        .collect();
    assert_eq!(
        kinds.into_iter().collect::<Vec<u8>>(),
        vec![0, 1, 2, 5, 15, 16, 18],
        "reason=seven_existing_kind_codes"
    );
    // `WAVE_FIELDS` 命中的 `AHbz` / `ANrf` 取 `Wave`；20 个新召唤 code 全取 `Summon`。
    for literal in ["AHbz", "ANrf"] {
        let segment = spellapi_rules_by_code(code_id(literal));
        assert_eq!(segment.len(), 1, "reason=one_wave_field_rule");
        assert_eq!(segment[0].action, SpellApiAction::AddSpellField);
        assert_eq!(segment[0].primitive, EffectKind::Wave);
    }
    let summons: Vec<&SpellApiPrimitiveRule> = SPELLAPI_PRIMITIVE_RULES
        .iter()
        .filter(|rule| expected_pair(rule) == Some(EffectKind::Summon))
        .collect();
    assert_eq!(summons.len(), 20, "reason=twenty_new_summon_rules");
    assert!(
        summons
            .iter()
            .all(|rule| rule.action == SpellApiAction::RequestSummon)
    );
    assert!(
        summons.iter().all(|rule| {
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
    assert!(replenish_scope_ok(SPELLAPI_PRIMITIVE_RULES));
    let names: BTreeSet<String> = SPELLAPI_PRIMITIVE_RULES
        .iter()
        .map(|rule| format!("{:?}", rule.action))
        .collect();
    assert_eq!(names.len(), 37, "reason=thirty_seven_action_variants");
    assert!(no_new_action_variant(&names));
    let all_codes: Vec<u8> = (0..=20u8).collect();
    assert!(no_new_kind_code(&all_codes), "reason=c2_code_table_stable");
    for rule in SPELLAPI_PRIMITIVE_RULES {
        assert_eq!(
            decode_effect_kind(effect_kind_code(rule.primitive)),
            Some(rule.primitive)
        );
    }
    // 形态①元断言：新增码表 / 映射错配 / 新动作变体 / 宽口径混入的缺陷态必失败。
    assert!(!no_new_kind_code(&[21]), "reason=defect_new_code_rejected");
    let mut wrong = SPELLAPI_PRIMITIVE_RULES.to_vec();
    let index = wrong
        .iter()
        .position(|rule| {
            rule.code == code_id("AUcb") && rule.action == SpellApiAction::ClaimCorpses
        })
        .expect("reason=aucb_claim_corpses_present");
    wrong[index].primitive = EffectKind::AreaDamage;
    assert!(
        !new_rules_present_and_mapped(&wrong),
        "reason=defect_mapping_rejected"
    );
    let mut extra_variant = names.clone();
    extra_variant.insert("DevourSpell".to_string());
    assert!(
        !no_new_action_variant(&extra_variant),
        "reason=defect_new_action_variant_rejected"
    );
    let wide = wide_replenish_defect();
    assert_eq!(wide.len(), 246, "reason=wide_scope_two_extra_rules");
    assert!(
        !replenish_scope_ok(&wide),
        "reason=defect_wide_replenish_rejected"
    );
    assert!(
        new_rules_present_and_mapped(SPELLAPI_PRIMITIVE_RULES)
            && replenish_scope_ok(SPELLAPI_PRIMITIVE_RULES)
            && no_new_action_variant(&names)
            && no_new_kind_code(&all_codes),
        "reason=new_implementation_passes"
    );
}

/// 4.1 / 4.4：41 个新 code 与既有 147 code（124 C20 链 + 23 C22 code）不相交、
/// 全在 213 白名单内；剩 25 code 与 48 code 三类归属如实登记。C36 起静态表按
/// EXPECTED_SEMANTICS_LEN（213 上游真 code 键 + 1 用户拍板条目）定性化复核。
#[test]
fn helper_and_alias_codes_are_new_whitelisted_and_blind_spots_registered() {
    assert_eq!(
        ABILITY_SEMANTICS.len(),
        EXPECTED_SEMANTICS_LEN,
        "reason=whitelist_213"
    );
    assert_eq!(CODE_ACTION_SLOTS.len(), 117, "reason=slot_table_117");
    let new_codes: BTreeSet<DefId> = NEW_RULES
        .iter()
        .map(|&(literal, _, _)| code_id(literal))
        .collect();
    let all: BTreeSet<DefId> = SPELLAPI_PRIMITIVE_RULES
        .iter()
        .map(|rule| rule.code)
        .collect();
    let old: BTreeSet<DefId> = SPELLAPI_PRIMITIVE_RULES
        .iter()
        .filter(|rule| expected_pair(rule).is_none())
        .map(|rule| rule.code)
        .collect();
    assert_eq!(new_codes.len(), 41, "reason=forty_one_new_codes");
    assert_eq!(old.len(), 147, "reason=earlier_chain_147_codes");
    assert_eq!(all.len(), 188, "reason=merged_188_codes");
    assert_eq!(new_codes.intersection(&old).count(), 0, "reason=disjoint");
    assert_eq!(new_codes.difference(&old).count(), 41, "reason=all_new");
    assert!(all_in_whitelist(SPELLAPI_PRIMITIVE_RULES));
    // 剩余 code 数按 Q10 定性化：上游剩余 25 + 1 用户拍板独立条目 = 26，
    // 不写死可漂移的 26 为「已核」常数。
    assert_eq!(
        ABILITY_SEMANTICS.len() - all.len(),
        UPSTREAM_REMAINING_CODES + USER_PINNED_CODE_ENTRIES,
        "reason=remaining_25"
    );
    let with_slots = new_codes
        .iter()
        .filter(|&&code| action_slots_by_code(code).is_some())
        .count();
    assert_eq!(with_slots, 12, "reason=slot_truth_12");
    assert_eq!(new_codes.len() - with_slots, 29, "reason=no_slot_truth_29");
    let rest: BTreeSet<DefId> = ABILITY_SEMANTICS
        .iter()
        .filter(|semantic| !all.contains(&semantic.code))
        .map(|semantic| semantic.code)
        .collect();
    // rest 与剩余 code 同口径，随静态表定性化同步为 25 + 1 = 26。
    assert_eq!(
        rest.len(),
        UPSTREAM_REMAINING_CODES + USER_PINNED_CODE_ENTRIES,
        "reason=rest_25"
    );
    assert_eq!(
        rest.iter()
            .filter(|&&code| action_slots_by_code(code).is_some())
            .count(),
        15,
        "reason=rest_slot_truth_15"
    );
    // 14 个 `AURA_BUFFS` 条目已由定义层机制承接、无规则组条目。
    assert_eq!(AURA_BUFF_CODES.len(), 14, "reason=aura_buffs_14");
    for literal in AURA_BUFF_CODES {
        let code = code_id(literal);
        assert!(semantics_by_code(code).is_some(), "reason=aura_whitelisted");
        assert!(rest.contains(&code), "reason=aura_in_rest");
        assert!(
            spellapi_rules_by_code(code).is_empty(),
            "reason=aura_no_rule"
        );
        assert!(
            spellapi_effects(code, truth()).is_empty(),
            "reason=aura_no_append"
        );
    }
    // 2 个 `devourSpell` 别名键与其余固有盲区 code 不承接。
    for literal in ["Adev", "ACdv"] {
        let code = code_id(literal);
        assert!(semantics_by_code(code).is_some());
        assert!(spellapi_rules_by_code(code).is_empty());
    }
    assert!(
        all.len() < ABILITY_SEMANTICS.len(),
        "reason=partial_coverage"
    );
    // 形态①元断言：helper 展开混入未登记 code 的缺陷态必被拒绝。
    let injected = unregistered_injected_defect();
    assert_eq!(injected.len(), 245, "reason=defect_one_extra_rule");
    assert!(
        !all_in_whitelist(&injected),
        "reason=defect_unregistered_rejected"
    );
    assert!(semantics_by_code(UNREGISTERED_CODE).is_none());
    assert!(all_in_whitelist(SPELLAPI_PRIMITIVE_RULES));
}

/// 4.2：既有追加点双门控与槽位配对，含 C21 新 code `ACtc` 命中段与
/// slot 错配 / 双门控失效反例元断言。
#[test]
fn spellapi_effects_double_gate_and_slot_pairing() {
    let truth = truth();
    assert!(
        wave_chain_field(Some(&truth), 0).is_some(),
        "reason=declared_gate_on"
    );
    assert!(semantics_by_code(NEW_SLOT_CODE).is_some());
    let paired = action_slots_by_code(NEW_SLOT_CODE)
        .expect("reason=slot_entry_present")
        .actions
        .iter()
        .find(|action| action.kind == EffectKind::BuffStat)
        .expect("reason=buffstat_slot_present")
        .slot;
    assert_eq!(paired, 2, "reason=buffstat_slot_two");
    let hit = spellapi_effects(NEW_SLOT_CODE, truth);
    assert_eq!(hit.len(), 2, "reason=c21_two_appended_segments");
    assert_eq!(
        hit[0],
        EffectDef {
            kind: EffectKind::Damage,
            amount: truth.data[0],
            duration_frames: truth.duration_frames,
        },
        "reason=damage_slot_zero"
    );
    assert_eq!(
        hit[1],
        EffectDef {
            kind: EffectKind::BuffStat,
            amount: truth.data[2],
            duration_frames: truth.duration_frames,
        },
        "reason=slot_pairing_and_duration_from_level"
    );
    let defs = definitions(
        ability(Vec::new(), NEW_SLOT_CODE, vec![truth]),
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
    // 无同 kind 配对时回落 C9 `AbilitySemantic.value_slot`：C21 的 `AHbz` 取 `Wave`。
    let wave_code = code_id("AHbz");
    assert_eq!(
        action_slots_by_code(wave_code),
        None,
        "reason=no_static_pair"
    );
    let value_slot = semantics_by_code(wave_code)
        .expect("reason=semantic_present")
        .value_slot;
    assert_eq!(value_slot, 0, "reason=value_slot_zero_truth");
    let wave = spellapi_effects(wave_code, truth);
    assert_eq!(wave.len(), 1, "reason=one_wave_field_append");
    assert_eq!(wave[0].kind, EffectKind::Wave);
    assert_eq!(wave[0].amount, truth.data[value_slot]);
    // C20 既有 `AOsh` 碰撞点语义不变（slot 2 真值）。
    let c20 = spellapi_effects(SLOT_CODE, truth);
    assert_eq!(c20.len(), 2, "reason=c20_chain_unchanged");
    assert_eq!(c20[1].kind, EffectKind::Wave);
    assert_eq!(c20[1].amount, truth.data[2]);
    // 形态①元断言：槽位错配旧实现与新实现必可区分。
    let legacy = legacy_fixed_slot_zero(&truth, NEW_SLOT_CODE);
    assert_eq!(legacy[1].amount, truth.data[0]);
    assert_ne!(hit, legacy, "reason=slot_pairing_is_real");
    assert_ne!(truth.data[0], truth.data[2], "reason=slots_distinguishable");
    // 双门控失效 / 未登记 code 也追加的旧实现必可区分。
    assert!(!legacy_always_append(&truth).is_empty());
    assert_ne!(
        spellapi_effects(UNREGISTERED_CODE, truth),
        legacy_always_append(&truth)
    );
    assert_ne!(
        spellapi_effects(NEW_SLOT_CODE, level()),
        legacy_always_append(&truth)
    );
    let mut variant = truth;
    variant.data[2] = 13;
    variant.duration_frames = 2;
    assert_ne!(
        spellapi_effects(NEW_SLOT_CODE, variant),
        hit,
        "reason=truth_is_real"
    );
}

/// 4.2：缺表 / 未登记 code / 白名单内无规则 code / 合成 fixture
/// 逐字节回落 C20 链；含双门控失效与未登记 code 追加的反例元断言。
#[test]
fn hit_and_miss_fall_back_to_c20_chain() {
    let truth = truth();
    assert!(spellapi_effects(UNREGISTERED_CODE, truth).is_empty());
    assert!(spellapi_effects(REGISTERED_NO_RULE, truth).is_empty());
    assert!(
        spellapi_effects(NEW_SLOT_CODE, level()).is_empty(),
        "reason=declared_gate_off"
    );
    assert_eq!(wave_chain_field(Some(&level()), 0), None);
    assert!(semantics_by_code(REGISTERED_NO_RULE).is_some());
    assert!(spellapi_rule(REGISTERED_NO_RULE).is_none());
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
        ability(Vec::new(), NEW_SLOT_CODE, Vec::new()),
        BTreeMap::new(),
        BTreeMap::new(),
    );
    let world = WorldGameplayState::default();
    let c20_chain = conditional_effects(&base, &world, ABILITY, EntityId::NONE, polarity());
    assert_eq!(
        conditional_effects(&unregistered, &world, ABILITY, EntityId::NONE, polarity()),
        c20_chain,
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
        c20_chain
    );
    assert_ne!(
        spellapi_effects(UNREGISTERED_CODE, truth),
        legacy_always_append(&truth),
        "reason=unregistered_no_append"
    );
    assert_ne!(
        spellapi_effects(NEW_SLOT_CODE, level()),
        legacy_always_append(&truth),
        "reason=declared_gate_is_real"
    );
    assert_ne!(
        spellapi_effects(NEW_SLOT_CODE, truth),
        spellapi_effects(SLOT_CODE, truth),
        "reason=registered_code_matters"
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
    assert_eq!(SNAPSHOT_VERSION, 35, "reason=snapshot_version_26");
    assert_eq!(SIM_VERSION, 35, "reason=sim_version_26");
    let snapshot = build(wave_effect(), vec![truth()], 0, BTreeMap::new()).capture_snapshot();
    assert_eq!(snapshot.version, 35, "reason=snapshot_header_version_26");
    assert_eq!(snapshot.sim_version, 35, "reason=snapshot_header_sim_26");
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
            ability(Vec::new(), NEW_SLOT_CODE, vec![truth()]),
            BTreeMap::new(),
            BTreeMap::new(),
        )
    };
    let first_run = build_defs().content_hash();
    let second_run = build_defs().content_hash();
    assert_eq!(first_run, second_run, "reason=golden_twice");
    let changed = definitions(
        ability(Vec::new(), NEW_SLOT_CODE, vec![level()]),
        BTreeMap::new(),
        BTreeMap::new(),
    );
    assert_ne!(
        first_run,
        changed.content_hash(),
        "reason=truth_changes_identity"
    );
    let other_code = definitions(
        ability(Vec::new(), SLOT_CODE, vec![truth()]),
        BTreeMap::new(),
        BTreeMap::new(),
    );
    assert_ne!(
        first_run,
        other_code.content_hash(),
        "reason=code_changes_identity"
    );
    assert_eq!(SNAPSHOT_VERSION, 35);
    assert_eq!(SIM_VERSION, 35);
}

/// 4.3：含 C21 新规则命中的施法帧下双实例逐帧状态哈希 / 快照一致、
/// `first_difference()` 为 `None`。
#[test]
fn dual_instance_hash_and_snapshot_stay_deterministic() {
    let mut first = build(wave_effect(), vec![truth()], NEW_SLOT_CODE, BTreeMap::new());
    let mut second = build(wave_effect(), vec![truth()], NEW_SLOT_CODE, BTreeMap::new());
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
        ability(Vec::new(), NEW_SLOT_CODE, vec![truth()]),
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

/// 4.4 / 5.2：形态①第一证据汇总——非稳定序 / 同 code 不连续、
/// 末尾追加、helper 展开混入未登记 code / 新动作变体、新增码表、
/// `replenishPulse` 宽口径、双门控失效 / 未登记 code 也追加、槽位错配
/// 缺陷态必失败、新实现必通过。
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
    // 缺陷态 ②：52 条末尾追加而非按 code 字面量合并。
    let tail = tail_appended_defect();
    assert_eq!(tail.len(), 244);
    assert!(grouped(&tail));
    assert!(
        !order_matches(&tail, LITERALS),
        "reason=defect_state_2_tail"
    );
    // 缺陷态 ③：helper 展开混入未登记 code / 新动作变体。
    let injected = unregistered_injected_defect();
    assert!(!all_in_whitelist(&injected), "reason=defect_state_3_inject");
    assert_eq!(semantics_by_code(UNREGISTERED_CODE), None);
    let names: BTreeSet<String> = SPELLAPI_PRIMITIVE_RULES
        .iter()
        .map(|rule| format!("{:?}", rule.action))
        .collect();
    let mut extra = names.clone();
    extra.insert("DevourSpell".to_string());
    assert!(
        !no_new_action_variant(&extra),
        "reason=defect_state_3_variant"
    );
    assert!(no_new_action_variant(&names));
    // 缺陷态 ④：新增 `EffectKind` 码 / 映射错配 / `replenishPulse` 宽口径。
    assert!(!no_new_kind_code(&[21]), "reason=defect_state_4_code");
    let mut wrong = SPELLAPI_PRIMITIVE_RULES.to_vec();
    let index = wrong
        .iter()
        .position(|rule| rule.code == code_id("AIfa"))
        .expect("reason=aifa_present");
    wrong[index].primitive = EffectKind::AreaDamage;
    assert!(
        !new_rules_present_and_mapped(&wrong),
        "reason=defect_state_4_mapping"
    );
    assert!(
        !replenish_scope_ok(&wide_replenish_defect()),
        "reason=defect_state_4_wide"
    );
    assert!(new_rules_present_and_mapped(SPELLAPI_PRIMITIVE_RULES));
    assert!(replenish_scope_ok(SPELLAPI_PRIMITIVE_RULES));
    // 缺陷态 ⑤：双门控失效 / 未登记 code 也追加。
    assert!(!legacy_always_append(&truth).is_empty());
    assert!(
        spellapi_effects(UNREGISTERED_CODE, truth).is_empty(),
        "reason=defect_state_5_unreg"
    );
    assert!(
        spellapi_effects(NEW_SLOT_CODE, level()).is_empty(),
        "reason=defect_state_5_gate"
    );
    assert_ne!(
        spellapi_effects(UNREGISTERED_CODE, truth),
        legacy_always_append(&truth)
    );
    assert_ne!(
        spellapi_effects(NEW_SLOT_CODE, level()),
        legacy_always_append(&truth)
    );
    // 缺陷态 ⑥：槽位错配（恒取 slot 0）。
    assert_ne!(
        spellapi_effects(NEW_SLOT_CODE, truth),
        legacy_fixed_slot_zero(&truth, NEW_SLOT_CODE),
        "reason=defect_state_6"
    );
    assert_eq!(
        legacy_fixed_slot_zero(&truth, NEW_SLOT_CODE)[1].amount,
        truth.data[0]
    );
    assert_eq!(
        spellapi_effects(NEW_SLOT_CODE, truth)[1].amount,
        truth.data[2]
    );
    assert_ne!(
        spellapi_effects(NEW_SLOT_CODE, truth),
        spellapi_effects(code_id("AIdc"), truth),
        "reason=registered_code_matters"
    );
    assert!(
        spellapi_effects(code_id("AIdc"), truth)
            .iter()
            .all(|effect| effect.kind != EffectKind::Wave)
    );
}
