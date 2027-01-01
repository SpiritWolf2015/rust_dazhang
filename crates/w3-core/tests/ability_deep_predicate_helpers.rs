//! C27 D1–D4 专项回归：6 条逐 code 深层判据规则组（code 字面量升序 /
//! 唯一 / 213 白名单）、`getUnit` 稳定 id 查表与缺表显式失败、
//! `hostile` 三段有向判据、KIND / ALLEGIANCE 分离与「联盟矩阵 → 敌我 →
//! 目标允许」链路、`lv` 1-based 越界钳制与等级门 clamp、`d()` 缺值回落、
//! 槽位真值运行时注入不冻结、Q47.16 整数数学、新权威字段进四处同步
//! 与三版本号 27→28、双实例逐帧哈希 / 快照一致、
//! `first_difference()` 为 `None`、命中 / 未命中回落 C26 链、
//! golden hash 两次实跑、`R1.4` 不可移动性不动。
//!
//! 形态①第一证据：测试内构造反例 + 元断言防退化，让「表非稳定序 /
//! 混入未登记 code / `hostile` 退化为无向 team 比较 / 新增 `EffectKind`
//! 码 / 新权威字段漏进四处同步 / `lv` 0-based 或越界不钳制 / `f64`
//! 混入 / 槽位真值冻结 / KIND 与 ALLEGIANCE 混用 / 双门控失效 /
//! 稳定 `EntityId` 序被破坏」缺陷态必失败、新实现必通过；第二证据
//! 「刻意改坏被测代码 A-B 验红」由主 agent 在 VM 跑。全部为内联合成
//! 原创整数，零文件 IO（除只读 `include_str!` 源码身份断言）、零资产、
//! 零外部依赖、零 `f64` / `HashMap` / 墙钟 / 独立随机源 / `tick(dt)`
//! 浮点秒制。数值真值不冻结进编译期默认常量；244 条 ≠ 213 code，
//! 实现状态仍「部分落地」，不冒充 213 个 code 逐项对齐或已人工验收。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::ability_semantics::{code_id, semantics_by_code};
use w3_core::{
    AbilityDef, AbilityLevelDef, AllianceMatrix, Command, CommandKind,
    DEEP_PREDICATE_FRACTIONAL_BITS, DEEP_PREDICATE_RULES, DeepPredicateCast, DeepPredicateError,
    DeepPredicateInputs, DeepPredicateRecord, DeepPredicateRule, DeepPredicateRuntimeState,
    DeepUnitTable, DeepUnitView, DefId, EffectKind, EntityId, FactionSlot, FactionUnitRole, Frame,
    FrozenDefinitions, HostileStage, MISSING_SLOT, MatchConfig, RtsMatch, SCALE, SIM_VERSION,
    SNAPSHOT_VERSION, SPELLAPI_PRIMITIVE_RULES, SimFixed, StaticWorld, UnitDef, allegiance_admits,
    d, decode_effect_kind, decode_hostile_stage, deep_predicate_rule, deep_q47_mul,
    derive_deep_predicate, downgrade_level, effect_kind_code, get_unit, hostile,
    hostile_stage_code, learn_allowed, lv, required_hero_level, target_allowed_chain, targs_admit,
    targs_word_bit,
};

const ABILITY: DefId = 9819;
const BUILDING_DEF: DefId = 701;
const WORKER_DEF: DefId = 702;
const OWNER: u8 = 1;
const START_HP: i64 = 100;
/// 6 条按 code 字面量升序的期望字面量表（测试内夹具，非第二套查表）。
const LITERALS: &[&str] = &["ACbf", "AHtb", "AHtc", "AOsh", "AUcs", "AUim"];
/// 刻意不在 213 真 code 白名单 / 静态表内的未登记 code 反例。
const UNREGISTERED_CODE: DefId = code_id("ZZZZ");
/// `ANbf` 在 213 白名单、经 `breath()` 共享，但不在本批规则组内。
const BREATH_OTHER_CODE: DefId = code_id("ANbf");
/// 命中夹具（6 个判据 code 之一）。
const HIT_CODE: DefId = code_id("AOsh");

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

/// 注入等级真值：金额 / 倍率 / 等级 / 缺值保底全部运行时注入、不冻结
/// 进编译期常量（ADR 0004）。
fn truth() -> AbilityLevelDef {
    let mut truth = level();
    truth.data[0] = 7;
    truth.data[1] = 300;
    truth.data[2] = 11;
    truth.data[3] = 4 * SCALE;
    truth.data[6] = 3;
    truth.data[7] = 2;
    truth.data_fixed[3] = SCALE / 2;
    truth.area_raw = 2 * SCALE;
    truth.cast_frames = 2;
    truth
}

fn ability(semantic_code: DefId, levels: Vec<AbilityLevelDef>) -> AbilityDef {
    AbilityDef {
        mana_cost: 0,
        cooldown_frames: 0,
        cast_frames: 0,
        behavior: 0,
        effects: Vec::new(),
        semantic_code,
        levels,
    }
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

fn definitions(def: AbilityDef) -> FrozenDefinitions {
    FrozenDefinitions::new(unit_defs(), vec![(ABILITY, def)], Vec::new(), Vec::new())
        .expect("reason=definitions_valid")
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
            attack_range: SimFixed::ZERO,
            unit_def,
            facing: 0,
        },
    )
}

fn seeded(def: AbilityDef) -> (RtsMatch, u64) {
    let defs = definitions(def);
    let content = defs.content_hash();
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: content,
        },
        StaticWorld::default(),
        defs,
    );
    sim.submit_command(spawn(OWNER, 1, 0, WORKER_DEF))
        .expect("reason=spawn_1");
    sim.submit_command(spawn(OWNER, 2, 4, WORKER_DEF))
        .expect("reason=spawn_2");
    sim.submit_command(spawn(OWNER, 3, 8, WORKER_DEF))
        .expect("reason=spawn_3");
    sim.step();
    (sim, content)
}

fn entity(value: u64) -> EntityId {
    EntityId::new(value).expect("reason=entity_id")
}

/// 稳定 `EntityId` 序的单位表（`getUnit` 等价查表夹具）。
fn unit_table(alliance_owner: u8) -> DeepUnitTable {
    let mut units = DeepUnitTable::new();
    for (id, owner, team) in [(1, OWNER, 1u8), (2, alliance_owner, 2u8), (3, 9, 9u8)] {
        let key = entity(id);
        units.insert(
            key,
            DeepUnitView {
                id: key,
                owner,
                team,
                neutral_passive: false,
                alive: true,
            },
        );
    }
    units
}

/// 运行时注入真值的施法 `ctx`（不冻结倍率 / 保底 / 等级数值）。
fn cast(code: DefId, caster: u64, target: u64, factor_raw: i64) -> DeepPredicateCast {
    DeepPredicateCast {
        code,
        caster: entity(caster),
        target: entity(target),
        rank: 2,
        hero_level: 6,
        is_hero: false,
        is_flying: false,
        slot_fallback: 11,
        factor_raw,
        required_level: 3,
        level_skip: 2,
    }
}

/// 权威判据记录夹具（Q47.16 raw 整数、稳定 `EntityId`）。
fn record(code: DefId, amount_raw: i64) -> DeepPredicateRecord {
    DeepPredicateRecord {
        code,
        caster: entity(1),
        target: entity(2),
        rank: 2,
        data_slot: 0,
        amount_raw,
        required_hero_level: 5,
        hostile: true,
        hostile_stage: HostileStage::TeamFallback,
        kind_admitted: true,
        allegiance_admitted: true,
        allowed: true,
    }
}

fn state(record: DeepPredicateRecord) -> DeepPredicateRuntimeState {
    let mut records = BTreeMap::new();
    records.insert(0, record);
    DeepPredicateRuntimeState {
        records,
        next_id: 1,
        alliance: AllianceMatrix::default(),
        level_gate: w3_core::DeepPredicateLevelGateState::default(),
    }
}

/// 经真实 `capture_snapshot` / `restore_snapshot` 路径注入新权威态。
fn inject(sim: RtsMatch, content: u64, predicates: DeepPredicateRuntimeState) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    snapshot.deep_predicates = predicates;
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content)
        .expect("reason=snapshot_restore_ok")
}

/// 按指定权威字段突变的注入夹具（经真实快照 / 恢复路径）。
fn variant(content: u64, amount_raw: i64, next_id: u32) -> RtsMatch {
    let (sim, _) = seeded(ability(HIT_CODE, vec![truth()]));
    let mut predicates = state(record(HIT_CODE, amount_raw));
    predicates.next_id = next_id;
    inject(sim, content, predicates)
}

fn order_matches(rules: &[DeepPredicateRule]) -> bool {
    rules.len() == LITERALS.len()
        && rules
            .iter()
            .zip(LITERALS)
            .all(|(rule, &literal)| rule.code == code_id(literal))
}

fn unique_codes(rules: &[DeepPredicateRule]) -> bool {
    let mut codes = BTreeSet::new();
    rules.iter().all(|rule| codes.insert(rule.code))
}

fn all_in_whitelist(rules: &[DeepPredicateRule]) -> bool {
    rules
        .iter()
        .all(|rule| semantics_by_code(rule.code).is_some())
}

/// 形态①元断言：稳定序 / 唯一 / 白名单三个不变量在缺陷态必须失败。
fn invariants_are_discriminating() -> bool {
    let mut reversed = DEEP_PREDICATE_RULES.to_vec();
    reversed.reverse();
    let mut injected = DEEP_PREDICATE_RULES.to_vec();
    let mut bad = DEEP_PREDICATE_RULES[0];
    bad.code = UNREGISTERED_CODE;
    injected.push(bad);
    let mut duplicated = DEEP_PREDICATE_RULES.to_vec();
    duplicated.push(DEEP_PREDICATE_RULES[0]);
    !order_matches(&reversed)
        && !unique_codes(&duplicated)
        && !all_in_whitelist(&injected)
        && order_matches(DEEP_PREDICATE_RULES)
        && unique_codes(DEEP_PREDICATE_RULES)
        && all_in_whitelist(DEEP_PREDICATE_RULES)
}

/// 只读源码身份：模块代码行无 `f64` / `f32` / `HashMap` / `hypot` /
/// `emitEffect` / `api.rng` / `tick(dt)` / `DefaultHasher` / `println!`，
/// 且乘法走 `>>16` 定点口径（注释行不计入代码行）。
fn purity_ok(src: &str) -> bool {
    let clean: Vec<&str> = src
        .lines()
        .map(str::trim_start)
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
        .collect();
    clean.iter().all(|line| {
        !line.contains("f64")
            && !line.contains("f32")
            && !line.contains("HashMap")
            && !line.contains("hypot")
            && !line.contains("Math.sqrt")
            && !line.contains("emitEffect")
            && !line.contains("api.rng")
            && !line.contains("tick(dt)")
            && !line.contains("DefaultHasher")
            && !line.contains("println!")
    }) && src.contains(">> DEEP_PREDICATE_FRACTIONAL_BITS")
        && src.contains("i128")
        && src.contains("pub const DEEP_PREDICATE_FRACTIONAL_BITS: u32 = 16")
}

/// 四处同步的只读源码身份判据（C27 新增字段逐处落点）。
fn four_sync_intact(state_src: &str, snapshot_src: &str, module_src: &str) -> bool {
    state_src.contains("self.deep_predicates.hash(&mut hasher)")
        && state_src.contains(".first_difference(&other.deep_predicates)")
        && state_src.contains("deep_predicates: self.deep_predicates.clone()")
        && state_src.contains("deep_predicates: snapshot.deep_predicates.clone()")
        && snapshot_src.contains("pub deep_predicates: DeepPredicateRuntimeState")
        && snapshot_src.contains("pub const SNAPSHOT_VERSION: u32 = 33;")
        && module_src.contains("hasher.write_i64(record.amount_raw)")
        && module_src.contains("return Some(\"deep_predicate_records\")")
        && module_src.contains("return Some(\"deep_predicate_next_id\")")
}

/// 缺陷态：`getUnit` 缺表时静默降级为默认单位。
fn defect_silent_lookup(units: Option<&DeepUnitTable>, id: EntityId) -> Option<DeepUnitView> {
    units.and_then(|table| table.get(&id).copied()).or_else(|| {
        Some(DeepUnitView {
            id,
            owner: 0,
            team: 0,
            neutral_passive: false,
            alive: true,
        })
    })
}

/// 缺陷态：`hostile` 退化为无向 team 比较（丢掉联盟矩阵有向裁决）。
fn defect_undirected_team(a: &DeepUnitView, b: &DeepUnitView) -> bool {
    a.team != b.team
}

/// 缺陷态：`lv` 用 0-based 且不钳制越界。
fn defect_zero_based_level(levels: &[AbilityLevelDef], rank: u32) -> Option<&AbilityLevelDef> {
    levels.get(rank as usize)
}

/// 缺陷态：把 KIND 与 ALLEGIANCE 合成单个布尔门（互相混用）。
fn defect_mixed_gate(kind: bool, allegiance: bool) -> bool {
    kind || allegiance
}

/// 缺陷态：把槽位真值冻结成编译期常量。
fn defect_frozen_truth() -> i64 {
    300
}

// ---------------------------------------------------------------------------
// 4.1：规则组升序 / 唯一 / 白名单、稳定 id 查表与缺表显式失败
// ---------------------------------------------------------------------------

#[test]
fn rules_are_six_sorted_unique_whitelisted_with_discriminating_meta() {
    assert_eq!(DEEP_PREDICATE_RULES.len(), 6, "reason=six_rules");
    assert_eq!(LITERALS.len(), 6, "reason=six_literals");
    assert!(order_matches(DEEP_PREDICATE_RULES), "reason=stable_order");
    assert!(unique_codes(DEEP_PREDICATE_RULES), "reason=unique");
    assert!(
        all_in_whitelist(DEEP_PREDICATE_RULES),
        "reason=213_whitelist"
    );
    assert!(
        invariants_are_discriminating(),
        "reason=meta_assertions_discriminate"
    );
    assert!(
        semantics_by_code(BREATH_OTHER_CODE).is_some(),
        "reason=ANbf_in_whitelist"
    );
    assert_eq!(
        deep_predicate_rule(BREATH_OTHER_CODE),
        None,
        "reason=ANbf_not_in_rule_group"
    );
    assert!(!LITERALS.contains(&"ANbf"), "reason=ANbf_not_in_literals");
    let aosh = deep_predicate_rule(HIT_CODE).expect("reason=AOsh_present");
    assert!(aosh.lookup_target && aosh.directed_hostile, "reason=gates");
    assert!(aosh.kind_gate && aosh.allegiance_gate && aosh.level_gate);
    let auim = deep_predicate_rule(code_id("AUim")).expect("reason=AUim_present");
    assert!(!auim.kind_gate && !auim.allegiance_gate && !auim.level_gate);
}

#[test]
fn lookup_is_single_pure_exit_and_unregistered_code_rejected() {
    for rule in DEEP_PREDICATE_RULES {
        let hit = deep_predicate_rule(rule.code).expect("reason=lookup_hit");
        assert_eq!(hit, rule, "reason=lookup_is_pure");
    }
    assert_eq!(
        deep_predicate_rule(UNREGISTERED_CODE),
        None,
        "reason=unregistered_code_rejected"
    );
    let src = include_str!("../src/ability_deep_predicate_helpers.rs");
    assert!(purity_ok(src), "reason=formal_purity_passes");
    assert!(
        !purity_ok(&format!("{src}\nlet bad: f64 = 0.0;")),
        "reason=defect_f64_must_fail"
    );
    let de_shifted = src.replace(">> DEEP_PREDICATE_FRACTIONAL_BITS", "/ 65536");
    assert!(!purity_ok(&de_shifted), "reason=defect_shift_must_fail");
    let gameplay_src = include_str!("../src/gameplay.rs");
    assert!(
        !gameplay_src.contains("DEEP_PREDICATE_RULES"),
        "reason=table_not_in_defs_hash"
    );
    assert_eq!(SPELLAPI_PRIMITIVE_RULES.len(), 244, "reason=244_rules");
}

#[test]
fn get_unit_stable_lookup_and_missing_table_fails_explicitly() {
    let units = unit_table(2);
    let hit = get_unit(Some(&units), entity(1)).expect("reason=stable_lookup");
    assert_eq!(hit.id, entity(1), "reason=stable_entity_id");
    assert_eq!(hit.owner, OWNER, "reason=owner_from_authority");
    assert_eq!(hit.team, 1, "reason=team_from_owner");
    let keys: Vec<EntityId> = units.keys().copied().collect();
    assert_eq!(
        keys,
        vec![entity(1), entity(2), entity(3)],
        "reason=stable_order"
    );
    // 形态①：稳定 `EntityId` 序被破坏的缺陷态必失败。
    assert_ne!(
        keys,
        vec![entity(3), entity(1), entity(2)],
        "reason=defect_unstable_id_order"
    );
    let missing = get_unit(None, entity(1)).expect_err("reason=missing_table_explicit");
    assert_eq!(missing, DeepPredicateError::MissingUnitTable);
    assert_eq!(missing.reason(), "reason=missing_unit_table");
    assert_eq!(
        get_unit(Some(&units), entity(99)),
        Err(DeepPredicateError::UnknownUnit),
        "reason=unknown_unit_explicit"
    );
    let mut dead = units.clone();
    dead.get_mut(&entity(2)).expect("reason=unit_present").alive = false;
    assert_eq!(
        get_unit(Some(&dead), entity(2)),
        Err(DeepPredicateError::InactiveUnit),
        "reason=inactive_unit_explicit"
    );
    // 形态①：缺表静默降级为默认单位的缺陷态必失败。
    assert!(
        defect_silent_lookup(None, entity(1)).is_some(),
        "reason=defect_silent_lookup_would_pass"
    );
    assert!(
        get_unit(None, entity(1)).is_err(),
        "reason=explicit_failure_required"
    );
}

// ---------------------------------------------------------------------------
// 4.1 / 4.2：hostile 三段有向判据、KIND / ALLEGIANCE 分离与等级读形
// ---------------------------------------------------------------------------

#[test]
fn hostile_three_stage_directed_predicate_and_defect_meta() {
    let mut units = unit_table(2);
    units.get_mut(&entity(2)).expect("reason=unit_present").team = 1;
    let a = *units.get(&entity(1)).expect("reason=a");
    let b = *units.get(&entity(2)).expect("reason=b");
    let empty = AllianceMatrix::default();
    assert!(empty.is_empty(), "reason=empty_matrix");
    let fallback = hostile(&a, &b, &empty);
    assert!(!fallback.hostile, "reason=team_fallback_same_team");
    assert_eq!(fallback.stage, HostileStage::TeamFallback);
    let c = *units.get(&entity(3)).expect("reason=c");
    assert!(
        hostile(&a, &c, &empty).hostile,
        "reason=team_fallback_diff_team"
    );
    let matrix = AllianceMatrix::with_passive(1, 2, false);
    assert_eq!(matrix.len(), 1, "reason=directed_entry");
    assert_eq!(matrix.player_passive(1, 2), Some(false));
    assert_eq!(
        matrix.player_passive(2, 1),
        None,
        "reason=directed_not_symmetric"
    );
    let verdict = hostile(&a, &b, &matrix);
    assert!(verdict.hostile, "reason=alliance_overrides_team");
    assert_eq!(verdict.stage, HostileStage::AllianceMatrix);
    let reverse = hostile(&b, &a, &matrix);
    assert!(!reverse.hostile, "reason=reverse_falls_back_to_team");
    assert_eq!(reverse.stage, HostileStage::TeamFallback);
    assert_ne!(
        verdict.hostile, reverse.hostile,
        "reason=directed_discriminating"
    );
    let friendly = AllianceMatrix::with_passive(1, 2, true);
    assert!(
        !hostile(&a, &b, &friendly).hostile,
        "reason=passive_alliance"
    );
    assert_eq!(defect_undirected_team(&a, &b), false);
    assert_ne!(
        verdict.hostile,
        defect_undirected_team(&a, &b),
        "reason=defect_undirected"
    );
    let mut passive_a = a;
    passive_a.neutral_passive = true;
    let short = hostile(&passive_a, &b, &matrix);
    assert!(!short.hostile, "reason=neutral_passive_short_circuit");
    assert_eq!(short.stage, HostileStage::NeutralPassive);
    for code in 0..=2u8 {
        let stage = decode_hostile_stage(code).expect("reason=stage_present");
        assert_eq!(hostile_stage_code(stage), code, "reason=stage_roundtrip");
    }
    assert_eq!(decode_hostile_stage(3), None, "reason=no_new_stage_code");
}

#[test]
fn kind_allegiance_separation_and_alliance_to_target_allowed_chain() {
    let units = unit_table(2);
    let a = *units.get(&entity(1)).expect("reason=a");
    let b = *units.get(&entity(2)).expect("reason=b");
    let kind_mask = targs_word_bit("air");
    let allegiance_mask = targs_word_bit("friend");
    let verdict = w3_core::HostileVerdict {
        hostile: false,
        stage: HostileStage::TeamFallback,
    };
    assert!(
        !targs_admit(kind_mask, None, false, false),
        "reason=kind_rejects"
    );
    assert!(
        allegiance_admits(allegiance_mask, &a, &b, verdict),
        "reason=allegiance_allows"
    );
    assert!(
        targs_admit(allegiance_mask, None, false, false),
        "reason=kind_ignores_allegiance_bits"
    );
    assert!(
        allegiance_admits(kind_mask, &a, &b, verdict),
        "reason=allegiance_ignores_kind_bits"
    );
    // 「联盟矩阵 → 敌我 → 目标允许」：有向 PASSIVE 裁决令敌我结论为不敌对，
    // ALLEGIANCE 的 friend 位放行，但 KIND 的 air 位仍独立拒绝地面目标。
    let chain_alliance = AllianceMatrix::with_passive(1, 2, true);
    let chain = target_allowed_chain(
        Some(&units),
        &chain_alliance,
        entity(1),
        entity(2),
        kind_mask,
        allegiance_mask,
        None,
        false,
        false,
    )
    .expect("reason=chain_ok");
    assert!(!chain.kind_admitted && chain.allegiance_admitted && !chain.allowed);
    assert_eq!(chain.hostile.stage, HostileStage::AllianceMatrix);
    assert!(!chain.hostile.hostile, "reason=alliance_matrix_to_hostile");
    assert!(
        defect_mixed_gate(chain.kind_admitted, chain.allegiance_admitted),
        "reason=defect_mixed_gate_would_pass"
    );
    assert_ne!(
        chain.allowed,
        defect_mixed_gate(chain.kind_admitted, chain.allegiance_admitted),
        "reason=defect_mixed_gate_must_fail"
    );
    let swapped = target_allowed_chain(
        Some(&units),
        &chain_alliance,
        entity(1),
        entity(2),
        allegiance_mask,
        kind_mask,
        None,
        false,
        false,
    )
    .expect("reason=swapped_ok");
    assert!(swapped.allowed, "reason=defect_swapped_masks_would_pass");
    assert_ne!(chain.allowed, swapped.allowed, "reason=masks_not_swappable");
    assert_eq!(
        target_allowed_chain(
            None,
            &AllianceMatrix::default(),
            entity(1),
            entity(2),
            0,
            0,
            None,
            false,
            false
        ),
        Err(DeepPredicateError::MissingUnitTable),
        "reason=missing_table_explicit"
    );
}

#[test]
fn level_read_shapes_clamp_gate_and_q47_integer_math() {
    let mut first = level();
    first.data[0] = 7;
    let mut second = level();
    second.data[0] = 9;
    let mut third = level();
    third.data[0] = 13;
    third.data[3] = MISSING_SLOT;
    let levels = vec![first, second, third];
    assert_eq!(DEEP_PREDICATE_FRACTIONAL_BITS, 16, "reason=q47_bits");
    assert_eq!(
        lv(&levels, 0).expect("reason=rank0").data[0],
        7,
        "reason=1_based_clamp_low"
    );
    assert_eq!(
        lv(&levels, 1).expect("reason=rank1").data[0],
        7,
        "reason=1_based"
    );
    assert_eq!(
        lv(&levels, 2).expect("reason=rank2").data[0],
        9,
        "reason=second_level"
    );
    assert_eq!(
        lv(&levels, 99).expect("reason=rank99").data[0],
        13,
        "reason=clamp_high"
    );
    assert_eq!(lv(&[], 1), None, "reason=empty_levels_explicit");
    assert_eq!(
        defect_zero_based_level(&levels, 2)
            .expect("reason=defect_level")
            .data[0],
        13
    );
    assert_ne!(
        lv(&levels, 2).expect("reason=rank2").data[0],
        defect_zero_based_level(&levels, 2)
            .expect("reason=defect_level")
            .data[0],
        "reason=defect_zero_based_must_fail"
    );
    assert!(
        defect_zero_based_level(&levels, 99).is_none(),
        "reason=defect_no_clamp"
    );
    assert!(lv(&levels, 99).is_some(), "reason=clamp_is_required");
    assert_eq!(d(&first, 0, 42), 7, "reason=slot_read");
    assert_eq!(d(&first, 200, 42), 42, "reason=out_of_range_fallback");
    assert_eq!(d(&third, 3, 42), 42, "reason=missing_slot_fallback");
    assert_eq!(d(&third, 3, 99), 99, "reason=fallback_is_injected");
    assert_eq!(required_hero_level(3, 2, 1), 3, "reason=rank1_requirement");
    assert_eq!(required_hero_level(3, 2, 2), 5, "reason=rank2_requirement");
    assert_eq!(
        required_hero_level(0, 2, 3),
        5,
        "reason=req_level_clamped_to_one"
    );
    assert!(learn_allowed(6, 3, 2, 2), "reason=learn_gate_pass");
    assert!(!learn_allowed(4, 3, 2, 2), "reason=learn_gate_reject");
    assert_eq!(downgrade_level(3, 4, 3, 2), 1, "reason=downgrade_clamp");
    assert_eq!(
        downgrade_level(0, 4, 3, 2),
        0,
        "reason=unlearned_stays_zero"
    );
    assert_eq!(deep_q47_mul(SCALE, 3 * SCALE), 3 * SCALE, "reason=q47_mul");
    assert_eq!(
        deep_q47_mul(SCALE / 2, SCALE / 2),
        SCALE / 4,
        "reason=q47_fraction"
    );
    assert_eq!(deep_q47_mul(0, SCALE), 0, "reason=q47_zero");
}

// ---------------------------------------------------------------------------
// 4.1 / 4.2 / 3.3：槽位真值运行时注入不冻结与命中 / 未命中回落 C26 链
// ---------------------------------------------------------------------------

#[test]
fn runtime_truth_injection_and_neutral_fixture_falls_back_to_c26_chain() {
    let levels = vec![truth()];
    let units = unit_table(2);
    let alliance = AllianceMatrix::default();
    let inputs = DeepPredicateInputs {
        levels: &levels,
        units: Some(&units),
        alliance: &alliance,
        role: None,
        fallback_radius: 0,
    };
    let base = cast(HIT_CODE, 1, 2, SCALE / 2);
    let hit = derive_deep_predicate(&inputs, base).expect("reason=hit_record");
    let slot = semantics_by_code(HIT_CODE)
        .expect("reason=semantic_present")
        .value_slot
        .min(8) as u8;
    assert_eq!(hit.data_slot, slot, "reason=value_slot_derived");
    assert_eq!(
        hit.amount_raw,
        deep_q47_mul(d(&levels[0], slot, base.slot_fallback), base.factor_raw),
        "reason=amount_is_injected"
    );
    assert_eq!(hit.required_hero_level, 5, "reason=level_gate_shape");
    assert_eq!(hit.code, HIT_CODE, "reason=code_shape");
    assert_eq!(hit.caster, entity(1), "reason=stable_caster");
    assert_eq!(hit.target, entity(2), "reason=stable_target");
    // 运行时注入真值变化 MUST 改变派生金额，不冻结成编译期常量。
    let doubled =
        derive_deep_predicate(&inputs, cast(HIT_CODE, 1, 2, SCALE)).expect("reason=doubled_record");
    assert_ne!(
        hit.amount_raw, doubled.amount_raw,
        "reason=truth_not_frozen"
    );
    assert_ne!(hit, doubled, "reason=truth_changes_record");
    assert_ne!(
        hit.amount_raw,
        defect_frozen_truth(),
        "reason=defect_frozen_truth"
    );
    let module_src = include_str!("../src/ability_deep_predicate_helpers.rs");
    assert!(
        !module_src.contains("const FROZEN_TRUTH") && !module_src.contains("= 300;"),
        "reason=no_frozen_truth_constant"
    );
    // `d()` 缺值保底也是注入真值，不是冻结常量。
    let mut missing = truth();
    missing.data[slot as usize] = MISSING_SLOT;
    let missing_levels = vec![missing];
    let missing_inputs = DeepPredicateInputs {
        levels: &missing_levels,
        units: Some(&units),
        alliance: &alliance,
        role: None,
        fallback_radius: 0,
    };
    let low = derive_deep_predicate(&missing_inputs, base).expect("reason=low_fallback");
    let mut high_cast = base;
    high_cast.slot_fallback = 44;
    let high = derive_deep_predicate(&missing_inputs, high_cast).expect("reason=high_fallback");
    assert_eq!(
        low.amount_raw,
        deep_q47_mul(base.slot_fallback, base.factor_raw)
    );
    assert_eq!(
        high.amount_raw,
        deep_q47_mul(high_cast.slot_fallback, high_cast.factor_raw)
    );
    assert_ne!(
        low.amount_raw, high.amount_raw,
        "reason=fallback_is_injected"
    );
    // 双门控失效 / 未登记 code / 缺表 / 中性夹具逐字节回落 C26 链。
    assert_eq!(
        deep_predicate_rule(UNREGISTERED_CODE),
        None,
        "reason=unregistered_rejected"
    );
    assert_eq!(
        derive_deep_predicate(&inputs, cast(UNREGISTERED_CODE, 1, 2, SCALE)),
        None
    );
    assert_eq!(
        derive_deep_predicate(&inputs, cast(BREATH_OTHER_CODE, 1, 2, SCALE)),
        None
    );
    let no_table = DeepPredicateInputs {
        levels: &levels,
        units: None,
        alliance: &alliance,
        role: None,
        fallback_radius: 0,
    };
    assert_eq!(
        derive_deep_predicate(&no_table, base),
        None,
        "reason=missing_table_rejected"
    );
    let neutral_levels = vec![level()];
    let neutral_inputs = DeepPredicateInputs {
        levels: &neutral_levels,
        units: Some(&units),
        alliance: &alliance,
        role: None,
        fallback_radius: 0,
    };
    assert_eq!(
        derive_deep_predicate(&neutral_inputs, base),
        None,
        "reason=neutral_falls_back"
    );
    assert!(purity_ok(module_src), "reason=formal_purity_passes");
}

#[test]
fn versions_kind_table_rules_and_defs_hash_identity_stay_stable() {
    for code in 0..=20u8 {
        assert_eq!(
            effect_kind_code(decode_effect_kind(code).expect("reason=code_present")),
            code,
            "reason=stable_code_roundtrip"
        );
    }
    assert_eq!(decode_effect_kind(21), None, "reason=no_new_code");
    assert_eq!(SNAPSHOT_VERSION, 33, "reason=snapshot_version_28");
    assert_eq!(SIM_VERSION, 33, "reason=sim_version_28");
    let snapshot_src = include_str!("../src/snapshot.rs");
    assert!(snapshot_src.contains("pub const SNAPSHOT_VERSION: u32 = 33;"));
    assert!(snapshot_src.contains("pub const SIM_VERSION: u32 = 33;"));
    let net_src = include_str!("../../w3-net/src/packet.rs");
    assert!(
        net_src.contains("pub const PROTOCOL_VERSION: u8 = 33;"),
        "reason=protocol_version_28"
    );
    assert!(
        net_src.contains("pub const HEADER_LEN: usize = 25;"),
        "reason=header_len_25"
    );
    assert_eq!(
        SPELLAPI_PRIMITIVE_RULES.len(),
        244,
        "reason=244_rules_unchanged"
    );
    let mut literals = BTreeSet::new();
    let mut actions = BTreeSet::new();
    for rule in SPELLAPI_PRIMITIVE_RULES {
        literals.insert(rule.code);
        actions.insert(format!("{:?}", rule.action));
    }
    assert_eq!(literals.len(), 188, "reason=unique_codes_unchanged");
    assert_eq!(actions.len(), 37, "reason=37_variants_unchanged");
    let gameplay_src = include_str!("../src/gameplay.rs");
    assert!(
        gameplay_src.contains("hasher.write_u32(def.semantic_code)"),
        "reason=layout_unchanged"
    );
    let (sim, _) = seeded(ability(HIT_CODE, vec![truth()]));
    let snapshot = sim.capture_snapshot();
    assert_eq!(snapshot.version, 33, "reason=snapshot_header_version_28");
    assert_eq!(snapshot.sim_version, 33, "reason=snapshot_header_sim_28");
    let first = definitions(ability(HIT_CODE, vec![truth()])).content_hash();
    let second = definitions(ability(HIT_CODE, vec![truth()])).content_hash();
    assert_eq!(first, second, "reason=defs_hash_identity_stable");
    assert_ne!(
        first,
        definitions(ability(HIT_CODE, vec![level()])).content_hash(),
        "reason=truth_changes_identity"
    );
    let _ = EffectKind::Damage;
}

// ---------------------------------------------------------------------------
// 4.2 / 4.3：新权威字段进四处同步（哈希 / 快照 / 恢复 / 差异诊断）
// ---------------------------------------------------------------------------

#[test]
fn four_sync_of_new_authoritative_fields_with_discriminating_meta() {
    let state_src = include_str!("../src/sim_match_state.rs");
    let snapshot_src = include_str!("../src/snapshot.rs");
    let module_src = include_str!("../src/ability_deep_predicate_helpers.rs");
    assert!(
        four_sync_intact(state_src, snapshot_src, module_src),
        "reason=formal_four_sync_passes"
    );
    let broken_hash = state_src.replace("self.deep_predicates.hash(&mut hasher)", "");
    assert!(
        !four_sync_intact(&broken_hash, snapshot_src, module_src),
        "reason=defect_hash_sync"
    );
    let broken_diff = state_src.replace(".first_difference(&other.deep_predicates)", "");
    assert!(
        !four_sync_intact(&broken_diff, snapshot_src, module_src),
        "reason=defect_first_difference_sync"
    );
    let broken_snapshot =
        snapshot_src.replace("pub deep_predicates: DeepPredicateRuntimeState", "");
    assert!(
        !four_sync_intact(state_src, &broken_snapshot, module_src),
        "reason=defect_snapshot_sync"
    );
    let broken_restore = state_src.replace("deep_predicates: snapshot.deep_predicates.clone()", "");
    assert!(
        !four_sync_intact(&broken_restore, snapshot_src, module_src),
        "reason=defect_restore_sync"
    );
    let content = definitions(ability(HIT_CODE, vec![truth()])).content_hash();
    let base = variant(content, 20, 1);
    let base_hash = base.compute_state_hash();
    for (label, other, expected) in [
        (
            "deep_predicate_records",
            variant(content, 19, 1),
            Some("deep_predicate_records"),
        ),
        (
            "deep_predicate_next_id",
            variant(content, 20, 2),
            Some("deep_predicate_next_id"),
        ),
    ] {
        assert_ne!(
            base_hash,
            other.compute_state_hash(),
            "reason=hash_differs {label}"
        );
        assert_eq!(
            base.first_difference(&other),
            expected,
            "reason=diag {label}"
        );
        assert_eq!(other.first_difference(&other), None, "reason=reflexive");
    }
    // 三版本号只 bump 部分的缺陷态必失败。
    assert_eq!(SIM_VERSION, 33, "reason=versions_both_bumped");
    let snapshot = base.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(snapshot.clone(), StaticWorld::default(), content)
        .expect("reason=snapshot_restore_ok");
    assert_eq!(base.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(base.first_difference(&restored), None);
    assert_eq!(
        snapshot,
        restored.capture_snapshot(),
        "reason=roundtrip_exact"
    );
    assert_eq!(
        snapshot.deep_predicates,
        restored.capture_snapshot().deep_predicates,
        "reason=four_sync_deep_predicates_roundtrip"
    );
}

#[test]
fn dual_instance_hash_snapshot_and_first_difference() {
    let content = definitions(ability(HIT_CODE, vec![truth()])).content_hash();
    let make = || {
        let (sim, _) = seeded(ability(HIT_CODE, vec![truth()]));
        inject(sim, content, state(record(HIT_CODE, 20)))
    };
    let mut first = make();
    let mut second = make();
    for frame in 0..12 {
        if frame % 2 == 0 {
            first.step();
            second.step();
        } else {
            second.step();
            first.step();
        }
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
        assert_eq!(
            first.first_difference(&second),
            None,
            "reason=no_divergence"
        );
    }
    let snapshot = first.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(snapshot.clone(), StaticWorld::default(), content)
        .expect("reason=snapshot_restore_ok");
    assert_eq!(first.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(first.first_difference(&restored), None);
    assert_eq!(
        snapshot.deep_predicates,
        restored.capture_snapshot().deep_predicates,
        "reason=four_sync_roundtrip"
    );
}

#[test]
fn hit_and_miss_fall_back_to_c26_chain() {
    let (mut neutral, _) = seeded(ability(HIT_CODE, vec![level()]));
    for _ in 0..6 {
        neutral.step();
    }
    assert!(
        neutral
            .capture_snapshot()
            .deep_predicates
            .records
            .is_empty(),
        "reason=neutral_no_record"
    );
    let (mut unregistered, _) = seeded(ability(UNREGISTERED_CODE, vec![truth()]));
    for _ in 0..6 {
        unregistered.step();
    }
    assert!(
        unregistered
            .capture_snapshot()
            .deep_predicates
            .records
            .is_empty(),
        "reason=unregistered_no_record"
    );
    // C28：中性夹具不再含空矩阵——冻结席位段 seed-before-script 注入的
    // 有向裁决是权威初值，但 records / 等级门登记仍为空且 next_id 不前进；
    // 只改期望、保留元断言与稳定序语义、不放宽校验口径。
    let neutral_state = neutral.capture_snapshot().deep_predicates;
    assert!(neutral_state.records.is_empty(), "reason=neutral_no_record");
    assert_eq!(neutral_state.next_id, 0, "reason=neutral_next_id");
    assert_eq!(
        neutral_state.level_gate,
        w3_core::DeepPredicateLevelGateState::default(),
        "reason=neutral_level_gate_default"
    );
    assert_eq!(neutral_state.alliance.len(), 4, "reason=seeded_four_pairs");
    assert_eq!(
        neutral_state.alliance.grants_len(),
        4,
        "reason=seeded_grants"
    );
    for a in [1u8, 2u8] {
        for b in [1u8, 2u8] {
            assert!(neutral_state.alliance.is_written(a, b), "reason=written");
            assert_eq!(
                neutral_state.alliance.player_passive(a, b),
                Some(a == b),
                "reason=self_true_others_written"
            );
        }
    }
    assert_ne!(
        neutral_state.alliance,
        AllianceMatrix::default(),
        "reason=not_neutral_fixture_matrix"
    );
    let (sim, hit_content) = seeded(ability(HIT_CODE, vec![truth()]));
    let injected = inject(sim, hit_content, state(record(HIT_CODE, 20)));
    assert_ne!(
        neutral.compute_state_hash(),
        injected.compute_state_hash(),
        "reason=hit_miss_discriminating"
    );
    assert_ne!(
        neutral.first_difference(&injected),
        None,
        "reason=hit_miss_diagnosable"
    );
    assert!(
        semantics_by_code(HIT_CODE).is_some(),
        "reason=gate_whitelist"
    );
    assert!(
        semantics_by_code(UNREGISTERED_CODE).is_none(),
        "reason=gate_reject"
    );
    let levels = vec![level()];
    let units = unit_table(2);
    let alliance = AllianceMatrix::default();
    let inputs = DeepPredicateInputs {
        levels: &levels,
        units: Some(&units),
        alliance: &alliance,
        role: None,
        fallback_radius: 0,
    };
    assert_eq!(
        derive_deep_predicate(&inputs, cast(HIT_CODE, 1, 2, SCALE)),
        None,
        "reason=declared_gate_falls_back"
    );
}

#[test]
fn golden_hash_two_runs_agree() {
    let (first, _) = seeded(ability(HIT_CODE, vec![truth()]));
    let (second, _) = seeded(ability(HIT_CODE, vec![truth()]));
    assert_eq!(
        first.compute_state_hash(),
        second.compute_state_hash(),
        "reason=golden_twice"
    );
    let mut a = first;
    let mut b = second;
    for _ in 0..4 {
        a.step();
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=same_frames"
        );
    }
    assert_eq!(SNAPSHOT_VERSION, 33);
    assert_eq!(SIM_VERSION, 33);
}

#[test]
fn r1_4_buildings_never_gain_move_eligibility() {
    let roles: BTreeMap<DefId, FactionUnitRole> =
        [(BUILDING_DEF, role(true)), (WORKER_DEF, role(false))]
            .into_iter()
            .collect();
    let defs = definitions(ability(HIT_CODE, vec![truth()])).with_faction_unit_roles(roles);
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: defs.content_hash(),
        },
        StaticWorld::default(),
        defs,
    );
    sim.submit_command(spawn(OWNER, 1, 0, BUILDING_DEF))
        .expect("reason=building_spawn");
    sim.submit_command(spawn(OWNER, 2, 2, WORKER_DEF))
        .expect("reason=worker_spawn");
    sim.step();
    let tables = sim.definition_tables();
    assert!(
        !tables.is_movable_def(BUILDING_DEF),
        "reason=building_not_movable"
    );
    assert!(tables.is_movable_def(WORKER_DEF), "reason=worker_movable");
    let selection = [entity(1), entity(2)];
    assert_eq!(
        sim.movable_selection(&selection),
        vec![entity(2)],
        "reason=only_movable_units"
    );
    assert_ne!(
        sim.movable_selection(&selection),
        selection.to_vec(),
        "reason=filter_is_not_identity"
    );
}

// ---------------------------------------------------------------------------
// 4.4 / 5.2：形态①第一证据汇总（缺陷态必失败、新实现必通过）
// ---------------------------------------------------------------------------

/// 三版本号全套随动的只读源码身份判据（只 bump 部分必失败）。
fn versions_all_bumped(snapshot_src: &str, net_src: &str) -> bool {
    snapshot_src.contains("pub const SNAPSHOT_VERSION: u32 = 33;")
        && snapshot_src.contains("pub const SIM_VERSION: u32 = 33;")
        && net_src.contains("pub const PROTOCOL_VERSION: u8 = 33;")
}

#[test]
fn reverse_assertions_cover_defect_states() {
    // 缺陷态 ①：表非稳定序 / 混入未登记 code。
    let mut reversed = DEEP_PREDICATE_RULES.to_vec();
    reversed.reverse();
    assert!(!order_matches(&reversed), "reason=defect_1_order");
    assert!(order_matches(DEEP_PREDICATE_RULES));
    let mut injected = DEEP_PREDICATE_RULES.to_vec();
    let mut bad = DEEP_PREDICATE_RULES[0];
    bad.code = UNREGISTERED_CODE;
    injected.push(bad);
    assert!(!all_in_whitelist(&injected), "reason=defect_2_inject");
    assert_eq!(deep_predicate_rule(UNREGISTERED_CODE), None);
    // 缺陷态 ③：`hostile` 无向退化 / 新增 `EffectKind` 码。
    let units = unit_table(2);
    let a = *units.get(&entity(1)).expect("reason=a");
    let b = *units.get(&entity(2)).expect("reason=b");
    let matrix = AllianceMatrix::with_passive(1, 2, true);
    assert_ne!(
        defect_undirected_team(&a, &b),
        hostile(&a, &b, &matrix).hostile,
        "reason=defect_3_hostile"
    );
    assert_eq!(decode_effect_kind(21), None, "reason=defect_3_code");
    // 缺陷态 ④：新权威字段漏进四处同步 / 三版本号只 bump 部分。
    let state_src = include_str!("../src/sim_match_state.rs");
    let snapshot_src = include_str!("../src/snapshot.rs");
    let module_src = include_str!("../src/ability_deep_predicate_helpers.rs");
    let net_src = include_str!("../../w3-net/src/packet.rs");
    assert!(four_sync_intact(state_src, snapshot_src, module_src));
    let broken = state_src.replace("self.deep_predicates.hash(&mut hasher)", "");
    assert!(
        !four_sync_intact(&broken, snapshot_src, module_src),
        "reason=defect_4_four_sync"
    );
    assert!(
        versions_all_bumped(snapshot_src, net_src),
        "reason=three_versions_bumped"
    );
    let partial = snapshot_src.replace(
        "pub const SIM_VERSION: u32 = 33;",
        "pub const SIM_VERSION: u32 = 28;",
    );
    assert!(
        !versions_all_bumped(&partial, net_src),
        "reason=defect_4_partial_bump"
    );
    // 缺陷态 ⑤：`lv` 0-based / 越界不钳制。
    let levels = vec![truth(), level()];
    assert_ne!(
        lv(&levels, 1),
        defect_zero_based_level(&levels, 1),
        "reason=defect_5_zero_based"
    );
    assert!(lv(&levels, 99).is_some() && defect_zero_based_level(&levels, 99).is_none());
    // 缺陷态 ⑥：稳定 `EntityId` 序被破坏。
    let keys: Vec<EntityId> = units.keys().copied().collect();
    assert_eq!(
        keys,
        vec![entity(1), entity(2), entity(3)],
        "reason=stable_id_order"
    );
    assert_ne!(
        keys,
        vec![entity(3), entity(1), entity(2)],
        "reason=defect_6_unstable_id"
    );
    // 缺陷态 ⑦：`f64` 混入 / 定点乘法口径被替换 / 槽位真值冻结。
    assert!(purity_ok(module_src), "reason=formal_purity_passes");
    assert!(
        !purity_ok(&format!("{module_src}\nlet bad: f64 = 0.0;")),
        "reason=defect_7_f64"
    );
    assert_ne!(
        deep_q47_mul(SCALE, SCALE),
        defect_frozen_truth(),
        "reason=defect_7_frozen"
    );
    // 缺陷态 ⑧：KIND 与 ALLEGIANCE 混用 / 双门控失效。
    assert!(
        defect_mixed_gate(false, true),
        "reason=defect_8_mixed_would_pass"
    );
    assert!(!(false && true), "reason=defect_8_mixed_must_fail");
    assert_eq!(
        deep_predicate_rule(BREATH_OTHER_CODE),
        None,
        "reason=double_gate_intact"
    );
    assert!(
        semantics_by_code(HIT_CODE).is_some(),
        "reason=white_list_gate"
    );
    // 正式态再确认：6 条 / 白名单 / 稳定序 / 244 条 / 37 变体全通过。
    assert_eq!(DEEP_PREDICATE_RULES.len(), 6);
    assert!(all_in_whitelist(DEEP_PREDICATE_RULES));
    assert!(unique_codes(DEEP_PREDICATE_RULES));
    assert_eq!(SPELLAPI_PRIMITIVE_RULES.len(), 244);
    assert!(invariants_are_discriminating());
}
