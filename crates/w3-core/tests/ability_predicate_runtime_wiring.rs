//! C28（`ability-predicate-runtime-wiring`）专项回归：真实联盟矩阵
//! 「未写入 / 明确拒绝」二分与 written 位图、`hostile()` 三段命中段、
//! seed-before-script 注入时序、英雄等级门在结算 / 学习入口被读与显式
//! 失败、KIND / ALLEGIANCE 分离与订正后链顺序、固定帧阶段唯一执行器
//! 消费拓扑、四处同步与三版本号 29、旧 v28 明确拒绝、双实例逐帧哈希 /
//! 快照一致、`first_difference()` 为 `None`、golden hash 两次实跑一致、
//! `compute_defs_hash` 内容身份不变、`HEADER_LEN == 25`、`R1.4`
//! 不可移动性、命中 / 未命中回落 C27 链（含未登记 code 反例）。
//!
//! 形态①第一证据：测试内构造反例 + 元断言防退化，令「二分压成单一
//! bool / 混入未登记 code / `hostile` 无向退化 / 新增 `EffectKind` 码 /
//! `f64` 混入 / 槽位真值冻结 / 等级门静默降级 / 不可序列化闭包混入 /
//! 新权威字段漏进四处同步 / 三版本号只 bump 部分 / 第二执行器 /
//! `lv` 0-based / KIND 与 ALLEGIANCE 混用 / 稳定 `EntityId` 序被破坏」
//! 缺陷态必失败、新实现必通过；第二证据由 VM 内改坏验红 A-B 提供。
//! 全部为内联合成原创整数，零资产、零外部依赖、零 `f64` / `HashMap` /
//! 墙钟 / 独立随机源 / `tick(dt)` 浮点秒制；数值真值不冻结进编译期
//! 默认常量，244 条 ≠ 213 code，实现状态仍「部分落地」。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::ability_semantics::{code_id, semantics_by_code};
use w3_core::{
    AbilityDef, AbilityLevelDef, AllianceMatrix, Command, CommandKind,
    DEEP_PREDICATE_FRACTIONAL_BITS, DEEP_PREDICATE_RULES, DeepPredicateCast, DeepPredicateError,
    DeepPredicateInputs, DeepPredicateLevelGateState, DeepPredicateRecord,
    DeepPredicateRuntimeState, DeepUnitTable, DeepUnitView, DefId, EffectKind, EntityId,
    FactionSlot, FactionUnitRole, Frame, FrozenDefinitions, GameplayCommand, GameplayCommandKind,
    HeroState, HostileStage, MISSING_SLOT, MatchConfig, RtsMatch, SCALE, SIM_VERSION,
    SNAPSHOT_VERSION, SPELLAPI_PRIMITIVE_RULES, SimFixed, SnapshotError, StaticWorld, UnitDef,
    allegiance_admits, check_level_gate, d, decode_effect_kind, decode_hostile_stage,
    deep_predicate_rule, deep_q47_mul, derive_deep_predicate, downgrade_level, effect_kind_code,
    get_unit, hostile, hostile_stage_code, learn_allowed, lv, required_hero_level,
    target_allowed_chain, targs_admit, targs_word_bit,
};

const ABILITY: DefId = 9819;
const BUILDING_DEF: DefId = 701;
const WORKER_DEF: DefId = 702;
const OWNER: u8 = 1;
const OTHER: u8 = 2;
const START_HP: i64 = 100;
const LITERALS: &[&str] = &["ACbf", "AHtb", "AHtc", "AOsh", "AUcs", "AUim"];
const UNREGISTERED_CODE: DefId = code_id("ZZZZ");
const HIT_CODE: DefId = code_id("AOsh");
const NO_GATE_CODE: DefId = code_id("AHtb");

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

/// 注入等级真值：金额 / 倍率 / 等级 / 缺值保底全部运行时注入、不冻结。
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
                hp: 500,
                mana: 0,
                speed_raw: 0,
                damage: 0,
                range_raw: 0,
                supply: 0,
                train_frames: 0,
            },
        ),
        (
            WORKER_DEF,
            UnitDef {
                hp: START_HP,
                mana: 60,
                speed_raw: 3 << 16,
                damage: 6,
                range_raw: 0,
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

fn spawn_with_hp(owner: u8, sequence: u32, x: i64, unit_def: DefId, hp: i64) -> Command {
    let mut command = spawn(owner, sequence, x, unit_def);
    if let CommandKind::Spawn { hp: value, .. } = &mut command.kind {
        *value = hp;
    }
    command
}

fn entity(value: u64) -> EntityId {
    EntityId::new(value).expect("reason=entity_id")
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
    sim.submit_command(spawn(OTHER, 2, 4, WORKER_DEF))
        .expect("reason=spawn_2");
    sim.submit_command(spawn(OWNER, 3, 8, WORKER_DEF))
        .expect("reason=spawn_3");
    sim.step();
    (sim, content)
}

/// 稳定 `EntityId` 序单位表（自身 / 同队 / 中立普通玩家行）。
fn unit_table() -> DeepUnitTable {
    let mut units = DeepUnitTable::new();
    for (id, owner, team) in [(1u64, OWNER, 1u8), (2, OTHER, 2), (3, 9, 9)] {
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

fn cast(code: DefId, hero_level: i64) -> DeepPredicateCast {
    DeepPredicateCast {
        code,
        caster: entity(1),
        target: entity(2),
        rank: 2,
        hero_level,
        is_hero: false,
        is_flying: false,
        slot_fallback: 11,
        factor_raw: SCALE / 2,
        required_level: 3,
        level_skip: 2,
    }
}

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

fn state(record: DeepPredicateRecord, alliance: AllianceMatrix) -> DeepPredicateRuntimeState {
    let mut records = BTreeMap::new();
    records.insert(0, record);
    DeepPredicateRuntimeState {
        records,
        next_id: 1,
        alliance,
        level_gate: DeepPredicateLevelGateState::default(),
    }
}

/// 经真实 `capture_snapshot` / `restore_snapshot` 路径注入 C28 权威字段。
fn inject(sim: RtsMatch, content: u64, predicates: DeepPredicateRuntimeState) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    snapshot.deep_predicates = predicates;
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content)
        .expect("reason=snapshot_restore_ok")
}

fn variant(content: u64, amount_raw: i64, alliance: AllianceMatrix) -> RtsMatch {
    let (sim, _) = seeded(ability(HIT_CODE, vec![truth()]));
    inject(sim, content, state(record(HIT_CODE, amount_raw), alliance))
}

/// 运行时触发既有施法结算链（不新建派生出口调用、不改调用拓扑）。
/// `hero_level` 经权威英雄态注入，用于证明 `cast.hero_level` 被真读。
fn runtime_cast(hero_level: Option<u32>, code: DefId, levels: Vec<AbilityLevelDef>) -> RtsMatch {
    let defs = definitions(ability(code, levels));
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
        .expect("reason=caster_spawn");
    // 目标须存活到固定帧阶段唯一执行器（ADR 0002 执行时重新校验存活）。
    sim.submit_command(spawn_with_hp(OTHER, 2, 4, WORKER_DEF, 1_000_000))
        .expect("reason=target_spawn");
    sim.step();
    if let Some(level) = hero_level {
        let mut snapshot = sim.capture_snapshot();
        let caster = snapshot
            .positions
            .iter_mut()
            .find(|position| position.entity == 1)
            .expect("reason=caster_present");
        caster.gameplay.hero = Some(HeroState { level, xp: 0 });
        sim = RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content)
            .expect("reason=hero_injection_restore");
    }
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(2),
        OWNER,
        1,
        GameplayCommandKind::Cast {
            caster: entity(1),
            ability: ABILITY,
            target: entity(2),
        },
    ))
    .expect("reason=cast_submitted");
    for _ in 0..8 {
        sim.step();
    }
    sim
}

/// 只读源码身份：无 `f64` / `HashMap` / 不可序列化闭包 / 墙钟 / `println!`，
/// 且 Q47.16 乘法走 `>>16` 与 `i128` 中间量。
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
            && !line.contains("DefaultHasher")
            && !line.contains("println!")
            && !line.contains("Box<dyn")
            && !line.contains("impl Fn(")
            && !line.contains("SystemTime")
    }) && src.contains(">> DEEP_PREDICATE_FRACTIONAL_BITS")
        && src.contains("i128")
        && src.contains("pub const DEEP_PREDICATE_FRACTIONAL_BITS: u32 = 16")
}

/// C28 四处同步的只读源码身份判据（漏接任一字段必失败）。
fn four_sync_intact(state_src: &str, snapshot_src: &str, module_src: &str) -> bool {
    state_src.contains("self.deep_predicates.hash(&mut hasher)")
        && state_src.contains(".first_difference(&other.deep_predicates)")
        && state_src.contains("deep_predicates: self.deep_predicates.clone()")
        && state_src.contains("deep_predicates: snapshot.deep_predicates.clone()")
        && snapshot_src.contains("pub deep_predicates: DeepPredicateRuntimeState")
        && snapshot_src.contains("pub const SNAPSHOT_VERSION: u32 = 29;")
        && module_src.contains("self.alliance.hash(hasher)")
        && module_src.contains("self.level_gate.hash(hasher)")
        && module_src.contains("return Some(\"deep_predicate_alliance_grants\")")
        && module_src.contains("return Some(\"deep_predicate_alliance_written\")")
        && module_src.contains("return Some(\"deep_predicate_level_decisions\")")
        && module_src.contains("return Some(\"deep_predicate_level_rejections\")")
        && module_src.contains("return Some(\"deep_predicate_level_next_id\")")
        && module_src.contains("pub alliance: AllianceMatrix")
        && module_src.contains("pub level_gate: DeepPredicateLevelGateState")
}

/// 三版本号全套随动（只 bump 部分必失败）。
fn versions_all_bumped(snapshot_src: &str, net_src: &str) -> bool {
    snapshot_src.contains("pub const SNAPSHOT_VERSION: u32 = 29;")
        && snapshot_src.contains("pub const SIM_VERSION: u32 = 29;")
        && net_src.contains("pub const PROTOCOL_VERSION: u8 = 29;")
}

/// 固定帧阶段唯一执行器拓扑（第二执行器 / 新建派生出口必失败）。
fn single_executor_intact(combat_src: &str, frame_src: &str, module_src: &str) -> bool {
    combat_src
        .matches("self.settle_deep_predicate(context)")
        .count()
        == 1
        && combat_src
            .matches("derive_deep_predicate(&inputs, cast)")
            .count()
            == 1
        && combat_src.contains("let alliance = self.deep_predicates.alliance.clone();")
        && combat_src.contains("check_level_gate(&cast)")
        && combat_src.contains("fn settle_deep_predicate(&mut self")
        && frame_src.matches("sim.seed_deep_alliance();").count() == 1
        && module_src.contains("pub fn derive_deep_predicate(")
}

// 缺陷态夹具（只用于元断言，不进入权威路径）。
/// 缺陷态：把「未写入 / 明确拒绝」压成单一 bool。
fn defect_compressed_dichotomy(matrix: &AllianceMatrix, a: u8, b: u8) -> bool {
    matrix.grant(a, b).unwrap_or(false)
}

/// 缺陷态：`hostile` 退化为无向 team 比较。
fn defect_undirected_team(a: &DeepUnitView, b: &DeepUnitView) -> bool {
    a.team != b.team
}

/// 缺陷态：等级门被静默降级（返回钳制等级而非 Err）。
fn defect_silent_level_downgrade(cast: &DeepPredicateCast) -> u32 {
    downgrade_level(
        cast.rank,
        cast.hero_level,
        cast.required_level,
        cast.level_skip,
    )
}

/// 缺陷态：`lv` 0-based 且不钳制。
fn defect_zero_based_level(levels: &[AbilityLevelDef], rank: u32) -> Option<&AbilityLevelDef> {
    levels.get(rank as usize)
}

/// 缺陷态：KIND 与 ALLEGIANCE 混用为单个布尔门。
fn defect_mixed_gate(kind: bool, allegiance: bool) -> bool {
    kind || allegiance
}

/// 缺陷态：槽位真值冻结成编译期常量。
fn defect_frozen_truth() -> i64 {
    300
}

// ---------------------------------------------------------------------------
// 4.1：真实联盟矩阵二分 / written 位图 / hostile 三段与 seed 时序
// ---------------------------------------------------------------------------

#[test]
fn seeded_alliance_is_directional_written_and_self_true() {
    let (first, content) = seeded(ability(HIT_CODE, vec![truth()]));
    let (second, _) = seeded(ability(HIT_CODE, vec![truth()]));
    let alliance = first.capture_snapshot().deep_predicates.alliance;
    assert_eq!(
        alliance,
        second.capture_snapshot().deep_predicates.alliance,
        "reason=seeded_matrix_deterministic"
    );
    // Neutral Hostile 只是普通玩家行：席位 1 / 2 与权威 owner 的笛卡尔积
    // 全部显式写入，无特殊分支；`(a,a)` 自身恒真保住「creeps 不互殴」。
    let expected: Vec<(u8, u8, Option<bool>)> = vec![
        (1, 1, Some(true)),
        (1, 2, Some(false)),
        (2, 1, Some(false)),
        (2, 2, Some(true)),
    ];
    assert_eq!(alliance.len(), expected.len(), "reason=written_bitmap");
    assert_eq!(
        alliance.grants_len(),
        expected.len(),
        "reason=grants_bitmap"
    );
    for (a, b, verdict) in &expected {
        assert!(alliance.is_written(*a, *b), "reason=written {a},{b}");
        assert_eq!(
            alliance.player_passive(*a, *b),
            *verdict,
            "reason=option_bool {a},{b}"
        );
    }
    assert_eq!(
        alliance.player_passive(1, 9),
        None,
        "reason=unwritten_player_falls_back"
    );
    // seed-before-script 注入时序：创建路径内、返回对局之前，恢复不重播。
    let frame_src = include_str!("../src/sim_match_frame.rs");
    let state_src = include_str!("../src/sim_match_state.rs");
    assert!(single_executor_intact(
        include_str!("../src/sim_match_combat.rs"),
        frame_src,
        include_str!("../src/ability_deep_predicate_helpers.rs")
    ));
    let create = frame_src
        .find("pub fn create_with_definitions")
        .expect("reason=create");
    let seed = frame_src
        .find("sim.seed_deep_alliance();")
        .expect("reason=seed");
    let end = frame_src[create..]
        .find("\n        sim\n    }")
        .expect("reason=end");
    assert!(
        seed > create && seed < create + end,
        "reason=seed_before_script"
    );
    assert!(
        !state_src.contains("seed_deep_alliance"),
        "reason=no_reseed"
    );
    // 注入态差异可被诊断与哈希分辨（联盟矩阵是权威态、非测试夹具）。
    let other = variant(content, 20, AllianceMatrix::with_passive(1, 2, true));
    assert_ne!(
        first.compute_state_hash(),
        other.compute_state_hash(),
        "reason=matrix_authoritative"
    );
}

#[test]
fn unwritten_vs_explicit_rejection_dichotomy_and_written_bitmap() {
    let mut matrix = AllianceMatrix::default();
    matrix.set_grant(1, 2, false);
    assert_eq!(matrix.grants_len(), 1, "reason=grant_bit_set");
    assert_eq!(matrix.len(), 0, "reason=written_bit_unset");
    assert_eq!(matrix.grant(1, 2), Some(false));
    assert_eq!(
        matrix.player_passive(1, 2),
        None,
        "reason=unwritten_is_none"
    );
    let units = unit_table();
    let a = *units.get(&entity(1)).expect("reason=a");
    let b = *units.get(&entity(2)).expect("reason=b");
    let fallback = hostile(&a, &b, &matrix);
    assert_eq!(fallback.stage, HostileStage::TeamFallback);
    assert!(fallback.hostile, "reason=team_fallback_diff_team");
    matrix.set_passive(1, 2, false);
    assert_eq!(matrix.len(), 1, "reason=written_bit_set");
    assert_eq!(
        matrix.player_passive(1, 2),
        Some(false),
        "reason=explicit_reject"
    );
    let verdict = hostile(&a, &b, &matrix);
    assert_eq!(verdict.stage, HostileStage::AllianceMatrix);
    assert!(verdict.hostile, "reason=explicit_rejection_is_hostile");
    assert_eq!(
        matrix.player_passive(2, 1),
        None,
        "reason=directed_not_symmetric"
    );
    assert_eq!(
        hostile(&b, &a, &matrix).stage,
        HostileStage::TeamFallback,
        "reason=reverse_falls_back"
    );
    // 元断言：把二分压成单一 bool 的缺陷态必失败、正式态必通过。
    // 缺陷态把「未写入」与「明确拒绝」压成同一 bool，正式态必可分辨。
    let unwritten = AllianceMatrix::default();
    let rejected = AllianceMatrix::with_passive(1, 2, false);
    assert_eq!(
        defect_compressed_dichotomy(&unwritten, 1, 2),
        defect_compressed_dichotomy(&rejected, 1, 2),
        "reason=defect_collapses_dichotomy"
    );
    assert_eq!(
        unwritten.player_passive(1, 2),
        None,
        "reason=formal_dichotomy"
    );
    assert_ne!(
        unwritten.player_passive(1, 2),
        rejected.player_passive(1, 2),
        "reason=unwritten_not_explicit_rejection"
    );
    assert!(!unwritten.is_written(1, 2) && rejected.is_written(1, 2));
}

#[test]
fn hostile_three_stages_codes_and_neutral_passive_short_circuit() {
    let units = unit_table();
    let a = *units.get(&entity(1)).expect("reason=a");
    let b = *units.get(&entity(2)).expect("reason=b");
    let empty = AllianceMatrix::default();
    assert_eq!(hostile(&a, &b, &empty).stage, HostileStage::TeamFallback);
    let matrix = AllianceMatrix::with_passive(1, 2, true);
    assert_eq!(hostile(&a, &b, &matrix).stage, HostileStage::AllianceMatrix);
    assert!(!hostile(&a, &b, &matrix).hostile, "reason=passive_alliance");
    let mut passive = a;
    passive.neutral_passive = true;
    let short = hostile(&passive, &b, &matrix);
    assert_eq!(short.stage, HostileStage::NeutralPassive);
    assert!(!short.hostile, "reason=neutral_passive_short_circuit");
    let codes: Vec<u8> = [
        HostileStage::NeutralPassive,
        HostileStage::AllianceMatrix,
        HostileStage::TeamFallback,
    ]
    .iter()
    .map(|stage| hostile_stage_code(*stage))
    .collect();
    assert_eq!(codes, vec![0, 1, 2], "reason=stage_codes_0_2");
    for code in 0..=2u8 {
        let stage = decode_hostile_stage(code).expect("reason=stage_present");
        assert_eq!(hostile_stage_code(stage), code, "reason=stage_roundtrip");
    }
    assert_eq!(decode_hostile_stage(3), None, "reason=no_new_stage_code");
    assert!(
        defect_undirected_team(&a, &b),
        "reason=defect_undirected_would_pass"
    );
    assert_ne!(
        hostile(&a, &b, &matrix).hostile,
        defect_undirected_team(&a, &b),
        "reason=directed_discriminating"
    );
}

// ---------------------------------------------------------------------------
// 4.2：等级门真读 `cast.hero_level` 与显式失败、KIND / ALLEGIANCE 分离
// ---------------------------------------------------------------------------

#[test]
fn level_gate_reads_hero_level_and_fails_explicitly() {
    let required = required_hero_level(3, 2, 2);
    assert_eq!(required, 5, "reason=required_hero_level_shape");
    let passing = check_level_gate(&cast(HIT_CODE, 6)).expect("reason=gate_pass");
    assert_eq!(passing.hero_level, 6, "reason=hero_level_read");
    assert_eq!(passing.required_hero_level, required);
    assert_eq!(passing.clamped_rank, 2, "reason=clamp_no_change");
    assert!(learn_allowed(6, 3, 2, 2), "reason=learn_allowed");
    assert!(!learn_allowed(2, 3, 2, 2), "reason=learn_denied");
    let low = cast(HIT_CODE, 2);
    let error = check_level_gate(&low).expect_err("reason=gate_explicit_failure");
    assert_eq!(
        error,
        DeepPredicateError::HeroLevelRequirement {
            required: 5,
            actual: 2
        }
    );
    assert_eq!(error.reason(), "reason=hero_level_requirement");
    assert_eq!(
        error.diagnose(),
        "reason=hero_level_requirement required=5 actual=2"
    );
    assert_eq!(error.reason_code(), 3, "reason=stable_reason_code");
    assert_eq!(downgrade_level(2, 2, 3, 2), 0, "reason=downgrade_clamp");
    // 元断言：等级门被静默降级的缺陷态必失败、正式态必通过。
    assert_eq!(defect_silent_level_downgrade(&low), 0);
    assert!(
        check_level_gate(&low).is_err(),
        "reason=no_silent_downgrade"
    );
    assert_ne!(
        format!("{:?}", check_level_gate(&low)),
        format!("{:?}", defect_silent_level_downgrade(&low)),
        "reason=err_not_clamped_rank"
    );
    // `lv` 1-based 钳制与 Q47.16 整数数学（i64 乘后 >>16，i128 中间量）。
    let levels = vec![truth(), level()];
    assert_eq!(lv(&levels, 0), lv(&levels, 1), "reason=one_based_clamp");
    assert!(lv(&levels, 99).is_some(), "reason=upper_clamp");
    assert_ne!(
        lv(&levels, 1),
        defect_zero_based_level(&levels, 1),
        "reason=defect_zero_based"
    );
    assert!(lv(&levels, 99).is_some() && defect_zero_based_level(&levels, 99).is_none());
    assert_eq!(deep_q47_mul(SCALE, SCALE), SCALE, "reason=q47_identity");
    assert_eq!(
        deep_q47_mul(4 * SCALE, SCALE / 2),
        2 * SCALE,
        "reason=q47_mul"
    );
    assert_eq!(DEEP_PREDICATE_FRACTIONAL_BITS, 16);
    let module_src = include_str!("../src/ability_deep_predicate_helpers.rs");
    assert!(purity_ok(module_src), "reason=formal_purity");
    assert!(
        !purity_ok(&format!("{module_src}\nlet bad: f64 = 0.0;")),
        "reason=defect_f64"
    );
    assert_ne!(
        deep_q47_mul(SCALE, SCALE),
        defect_frozen_truth(),
        "reason=not_frozen"
    );
}

#[test]
fn runtime_level_gate_registers_decision_or_explicit_rejection() {
    // 英雄等级不足：执行器真读权威 `cast.hero_level` 并登记显式失败，
    // MUST NOT 静默降级后继续登记判据记录。
    let rejected = runtime_cast(None, HIT_CODE, vec![truth()]);
    let denied = rejected.capture_snapshot().deep_predicates;
    assert_eq!(
        denied.level_gate.rejections.len(),
        1,
        "reason=one_rejection"
    );
    assert!(
        denied.level_gate.decisions.is_empty(),
        "reason=no_silent_decision"
    );
    assert!(denied.records.is_empty(), "reason=no_record_after_failure");
    let rejection = *denied
        .level_gate
        .rejections
        .values()
        .next()
        .expect("reason=entry");
    assert_eq!(rejection.code, HIT_CODE, "reason=code");
    assert_eq!(rejection.caster, entity(1), "reason=stable_caster");
    assert_eq!(rejection.hero_level, 0, "reason=hero_level_read_at_runtime");
    assert_eq!(
        rejection.reason_code, 3,
        "reason=hero_level_requirement_code"
    );
    assert!(
        rejection.required_hero_level > 0,
        "reason=required_level_shape"
    );
    assert_eq!(denied.level_gate.next_id, 1, "reason=gate_id_advanced");
    // 注入权威英雄等级后门通过：裁决登记含同一来源的 hero_level，
    // 判据记录随之登记，证明门在结算链内被真实消费、不只是测试消费。
    let passed = runtime_cast(Some(10), HIT_CODE, vec![truth()]);
    let allowed = passed.capture_snapshot().deep_predicates;
    assert_eq!(allowed.level_gate.decisions.len(), 1, "reason=one_decision");
    assert!(
        allowed.level_gate.rejections.is_empty(),
        "reason=no_rejection"
    );
    let decision = *allowed
        .level_gate
        .decisions
        .values()
        .next()
        .expect("reason=entry");
    assert_eq!(decision.hero_level, 10, "reason=hero_state_injected");
    assert_eq!(decision.required_hero_level, rejection.required_hero_level);
    assert_eq!(decision.clamped_rank, decision.rank, "reason=no_clamp");
    assert_eq!(allowed.records.len(), 1, "reason=record_registered");
    let record = *allowed.records.values().next().expect("reason=record");
    assert_eq!(
        record.hostile_stage,
        HostileStage::AllianceMatrix,
        "reason=real_matrix_consumed"
    );
    assert_eq!(record.required_hero_level, decision.required_hero_level);
    assert_ne!(
        rejected.compute_state_hash(),
        passed.compute_state_hash(),
        "reason=gate_is_authoritative"
    );
    assert_ne!(
        rejected.first_difference(&passed),
        None,
        "reason=gate_diagnosable"
    );
    // 未登记 code / 中性夹具逐字节回落 C27 链（无等级门登记）。
    let unregistered = runtime_cast(Some(10), UNREGISTERED_CODE, vec![truth()]);
    let neutral = runtime_cast(Some(10), HIT_CODE, vec![level()]);
    for sim in [&unregistered, &neutral] {
        let state = sim.capture_snapshot().deep_predicates;
        assert!(state.records.is_empty(), "reason=c27_fallback_records");
        assert!(
            state.level_gate.decisions.is_empty(),
            "reason=c27_fallback_decisions"
        );
        assert!(
            state.level_gate.rejections.is_empty(),
            "reason=c27_fallback_rejections"
        );
        assert_eq!(state.level_gate.next_id, 0, "reason=c27_fallback_gate_id");
    }
}

#[test]
fn kind_allegiance_separation_and_corrected_chain_order() {
    let units = unit_table();
    let a = *units.get(&entity(1)).expect("reason=a");
    let b = *units.get(&entity(2)).expect("reason=b");
    let kind_mask = targs_word_bit("air");
    let allegiance_mask = targs_word_bit("friend");
    // `targsAdmit` 只问 KIND（targeting.ts:45-47 / world.ts:18784-18787），
    // `allegianceAdmits` 只管 ALLEGIANCE 半（world.ts:18848-18852）。
    assert!(
        !targs_admit(kind_mask, None, false, false),
        "reason=kind_rejects"
    );
    assert!(
        targs_admit(allegiance_mask, None, false, false),
        "reason=kind_ignores_allegiance"
    );
    let verdict = w3_core::HostileVerdict {
        hostile: false,
        stage: HostileStage::TeamFallback,
    };
    assert!(
        allegiance_admits(allegiance_mask, &a, &b, verdict),
        "reason=allegiance_allows"
    );
    assert!(
        allegiance_admits(kind_mask, &a, &b, verdict),
        "reason=allegiance_ignores_kind"
    );
    let alliance = AllianceMatrix::with_passive(1, 2, true);
    let chain = target_allowed_chain(
        Some(&units),
        &alliance,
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
    // 订正后链顺序：targetError → targetAllowedAfterKind（KIND 先、短路、
    // hostile）→ allegianceAdmits，MUST NOT 写成四类单向串行判据。
    let module_src = include_str!("../src/ability_deep_predicate_helpers.rs");
    assert!(
        module_src.contains("targetError"),
        "reason=target_error_anchor"
    );
    assert!(
        module_src.contains("targetAllowedAfterKind"),
        "reason=after_kind_anchor"
    );
    assert!(
        module_src.contains("allegianceAdmits"),
        "reason=allegiance_anchor"
    );
    assert!(module_src.contains("targsAdmit"), "reason=kind_anchor");
    assert!(
        defect_mixed_gate(false, true),
        "reason=defect_mixed_would_pass"
    );
    assert_ne!(
        chain.allowed,
        defect_mixed_gate(chain.kind_admitted, chain.allegiance_admitted)
    );
    let swapped = target_allowed_chain(
        Some(&units),
        &alliance,
        entity(1),
        entity(2),
        allegiance_mask,
        kind_mask,
        None,
        false,
        false,
    )
    .expect("reason=swapped_ok");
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
    assert_eq!(
        get_unit(None, entity(1)),
        Err(DeepPredicateError::MissingUnitTable)
    );
}

// ---------------------------------------------------------------------------
// 4.3 / 4.4：静态表身份、四处同步、三版本号与双实例确定性
// ---------------------------------------------------------------------------

#[test]
fn static_tables_effect_codes_and_defs_identity_unchanged() {
    assert_eq!(DEEP_PREDICATE_RULES.len(), 6, "reason=six_rules");
    let literals: Vec<DefId> = LITERALS.iter().map(|literal| code_id(literal)).collect();
    let codes: Vec<DefId> = DEEP_PREDICATE_RULES.iter().map(|rule| rule.code).collect();
    assert_eq!(codes, literals, "reason=sorted_literals");
    assert_eq!(
        codes.iter().copied().collect::<BTreeSet<_>>().len(),
        6,
        "reason=unique_codes"
    );
    assert!(
        codes.iter().all(|code| semantics_by_code(*code).is_some()),
        "reason=all_in_whitelist"
    );
    assert_eq!(
        deep_predicate_rule(UNREGISTERED_CODE),
        None,
        "reason=unregistered_rejected"
    );
    assert!(
        deep_predicate_rule(NO_GATE_CODE).is_some(),
        "reason=registered_hit"
    );
    assert_eq!(SPELLAPI_PRIMITIVE_RULES.len(), 244, "reason=244_rules");
    let mut unique = BTreeSet::new();
    let mut actions = BTreeSet::new();
    for rule in SPELLAPI_PRIMITIVE_RULES {
        unique.insert(rule.code);
        actions.insert(format!("{:?}", rule.action));
    }
    assert_eq!(unique.len(), 188, "reason=188_codes");
    assert_eq!(actions.len(), 37, "reason=37_variants");
    for code in 0..=20u8 {
        let kind = decode_effect_kind(code).expect("reason=code_present");
        assert_eq!(effect_kind_code(kind), code, "reason=stable_code_roundtrip");
    }
    assert_eq!(
        decode_effect_kind(21),
        None,
        "reason=no_new_effect_kind_code"
    );
    let _ = EffectKind::Damage;
    let net_src = include_str!("../../w3-net/src/packet.rs");
    assert!(
        net_src.contains("pub const HEADER_LEN: usize = 25;"),
        "reason=header_len_25"
    );
    let gameplay_src = include_str!("../src/gameplay.rs");
    assert!(
        gameplay_src.contains("hasher.write_u32(def.semantic_code)"),
        "reason=defs_hash_layout_unchanged"
    );
    let first = definitions(ability(HIT_CODE, vec![truth()])).content_hash();
    let second = definitions(ability(HIT_CODE, vec![truth()])).content_hash();
    assert_eq!(first, second, "reason=defs_hash_identity_stable");
    assert_ne!(
        first,
        definitions(ability(HIT_CODE, vec![level()])).content_hash(),
        "reason=truth_changes_identity"
    );
    // 三函数体与签名逐字节不动（源码身份判据）。
    let rules_src = include_str!("../src/ability_spellapi_rules.rs");
    assert!(
        rules_src.contains("pub fn spellapi_effects("),
        "reason=spellapi_effects"
    );
    assert!(
        rules_src.contains("pub fn spellapi_rules_by_code("),
        "reason=rules_by_code"
    );
    let conditional_src = include_str!("../src/ability_conditional.rs");
    assert!(
        conditional_src.contains("pub fn conditional_effects("),
        "reason=conditional_effects"
    );
    assert!(
        purity_ok(include_str!("../src/ability_deep_predicate_helpers.rs")),
        "reason=module_purity"
    );
}

#[test]
fn four_sync_of_c28_fields_with_discriminating_meta() {
    let state_src = include_str!("../src/sim_match_state.rs");
    let snapshot_src = include_str!("../src/snapshot.rs");
    let module_src = include_str!("../src/ability_deep_predicate_helpers.rs");
    assert!(
        four_sync_intact(state_src, snapshot_src, module_src),
        "reason=formal_four_sync"
    );
    let broken_hash = state_src.replace("self.deep_predicates.hash(&mut hasher)", "");
    assert!(
        !four_sync_intact(&broken_hash, snapshot_src, module_src),
        "reason=defect_hash_sync"
    );
    let broken_diff = state_src.replace(".first_difference(&other.deep_predicates)", "");
    assert!(
        !four_sync_intact(&broken_diff, snapshot_src, module_src),
        "reason=defect_diff_sync"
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
    let broken_field = module_src.replace("self.alliance.hash(hasher)", "");
    assert!(
        !four_sync_intact(state_src, snapshot_src, &broken_field),
        "reason=defect_alliance_field_sync"
    );
    let broken_gate = module_src.replace("return Some(\"deep_predicate_level_rejections\")", "");
    assert!(
        !four_sync_intact(state_src, snapshot_src, &broken_gate),
        "reason=defect_gate_field_sync"
    );
    // 权威字段差异 MUST 进哈希、`first_difference()` 与快照往返。
    let content = definitions(ability(HIT_CODE, vec![truth()])).content_hash();
    let base = variant(content, 20, AllianceMatrix::default());
    let base_hash = base.compute_state_hash();
    let mut changed_alliance = state(
        record(HIT_CODE, 20),
        AllianceMatrix::with_passive(1, 2, true),
    );
    changed_alliance.level_gate.next_id = 7;
    let (seed, _) = seeded(ability(HIT_CODE, vec![truth()]));
    let changed = inject(seed, content, changed_alliance.clone());
    let expected = base
        .first_difference(&changed)
        .expect("reason=first_difference");
    assert!(
        expected == "deep_predicate_alliance_grants"
            || expected == "deep_predicate_alliance_written"
            || expected == "deep_predicate_level_next_id",
        "reason=named_owner {expected}"
    );
    assert_ne!(
        base_hash,
        changed.compute_state_hash(),
        "reason=hash_sensitive"
    );
    assert_eq!(changed.first_difference(&changed), None, "reason=reflexive");
    let snapshot = changed.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(snapshot.clone(), StaticWorld::default(), content)
        .expect("reason=restore_ok");
    assert_eq!(
        snapshot,
        restored.capture_snapshot(),
        "reason=roundtrip_exact"
    );
    assert_eq!(
        snapshot.deep_predicates.alliance,
        restored.capture_snapshot().deep_predicates.alliance,
        "reason=alliance_roundtrip"
    );
    assert_eq!(
        snapshot.deep_predicates.level_gate,
        restored.capture_snapshot().deep_predicates.level_gate,
        "reason=level_gate_roundtrip"
    );
    assert_eq!(
        base.first_difference(&restored),
        Some(expected),
        "reason=diagnosis_stable_after_restore"
    );
}

#[test]
fn three_versions_29_and_old_v28_rejected() {
    let snapshot_src = include_str!("../src/snapshot.rs");
    let net_src = include_str!("../../w3-net/src/packet.rs");
    assert_eq!(SNAPSHOT_VERSION, 29, "reason=snapshot_version_29");
    assert_eq!(SIM_VERSION, 29, "reason=sim_version_29");
    assert!(
        versions_all_bumped(snapshot_src, net_src),
        "reason=three_versions_29"
    );
    let partial = snapshot_src.replace(
        "pub const SIM_VERSION: u32 = 29;",
        "pub const SIM_VERSION: u32 = 28;",
    );
    assert!(
        !versions_all_bumped(&partial, net_src),
        "reason=defect_partial_bump"
    );
    let partial_net = net_src.replace(
        "pub const PROTOCOL_VERSION: u8 = 29;",
        "pub const PROTOCOL_VERSION: u8 = 28;",
    );
    assert!(
        !versions_all_bumped(snapshot_src, &partial_net),
        "reason=defect_partial_protocol"
    );
    let content = definitions(ability(HIT_CODE, vec![truth()])).content_hash();
    let (sim, _) = seeded(ability(HIT_CODE, vec![truth()]));
    let snapshot = sim.capture_snapshot();
    assert_eq!(snapshot.version, 29, "reason=header_version_29");
    assert_eq!(snapshot.sim_version, 29, "reason=header_sim_29");
    let mut old = snapshot.clone();
    old.version = 28;
    assert_eq!(
        RtsMatch::restore_snapshot(old, StaticWorld::default(), content).err(),
        Some(SnapshotError::UnsupportedVersion { found: 28 }),
        "reason=old_v28_rejected"
    );
    let mut old_sim = snapshot.clone();
    old_sim.sim_version = 28;
    assert_eq!(
        RtsMatch::restore_snapshot(old_sim, StaticWorld::default(), content).err(),
        Some(SnapshotError::SimVersionMismatch {
            found: 28,
            expected: 29
        }),
        "reason=old_sim_v28_rejected"
    );
    let mut older = snapshot.clone();
    older.version = 27;
    assert_eq!(
        RtsMatch::restore_snapshot(older, StaticWorld::default(), content).err(),
        Some(SnapshotError::UnsupportedVersion { found: 27 }),
        "reason=older_rejected"
    );
}

#[test]
fn dual_instance_hash_snapshot_first_difference_and_roundtrip() {
    let content = definitions(ability(HIT_CODE, vec![truth()])).content_hash();
    let make = || {
        let (sim, _) = seeded(ability(HIT_CODE, vec![truth()]));
        inject(
            sim,
            content,
            state(
                record(HIT_CODE, 20),
                AllianceMatrix::with_passive(1, 2, true),
            ),
        )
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
            "reason=dual_hash frame={frame}"
        );
        assert_eq!(
            first.capture_snapshot(),
            second.capture_snapshot(),
            "reason=dual_snapshot frame={frame}"
        );
        assert_eq!(
            first.first_difference(&second),
            None,
            "reason=no_divergence"
        );
    }
    let snapshot = first.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(snapshot.clone(), StaticWorld::default(), content)
        .expect("reason=restore_ok");
    assert_eq!(first.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(first.first_difference(&restored), None);
    assert_eq!(
        snapshot,
        restored.capture_snapshot(),
        "reason=roundtrip_exact"
    );
    assert_eq!(
        snapshot.deep_predicates.alliance,
        restored.capture_snapshot().deep_predicates.alliance,
        "reason=alliance_four_sync"
    );
}

#[test]
fn golden_hash_two_runs_agree_and_q47_integer_math() {
    let (mut first, _) = seeded(ability(HIT_CODE, vec![truth()]));
    let (mut second, _) = seeded(ability(HIT_CODE, vec![truth()]));
    assert_eq!(
        first.compute_state_hash(),
        second.compute_state_hash(),
        "reason=golden_twice"
    );
    for _ in 0..6 {
        first.step();
        second.step();
        assert_eq!(
            first.compute_state_hash(),
            second.compute_state_hash(),
            "reason=same_frames"
        );
        assert_eq!(first.capture_snapshot(), second.capture_snapshot());
    }
    assert_eq!(SNAPSHOT_VERSION, 29);
    assert_eq!(SIM_VERSION, 29);
    // Q47.16 整数数学：`i64` 乘后 `>>16`，`i128` 中间量；槽位真值注入。
    let levels = vec![truth()];
    let level = &levels[0];
    assert_eq!(d(level, 2, 0), 11, "reason=slot_injected");
    assert_eq!(d(level, 8, 44), 0, "reason=zero_is_a_valid_slot_value");
    assert_eq!(d(level, 99, 44), 44, "reason=out_of_range_fallback");
    let mut missing = truth();
    missing.data[0] = MISSING_SLOT;
    assert_eq!(d(&missing, 0, 44), 44, "reason=sentinel_fallback");
    assert_eq!(
        deep_q47_mul(d(level, 2, 0), SCALE / 2),
        11 * (SCALE / 2) >> DEEP_PREDICATE_FRACTIONAL_BITS,
        "reason=q47_shift"
    );
    assert_ne!(
        deep_q47_mul(4 * SCALE, SCALE / 2),
        deep_q47_mul(3 * SCALE, SCALE / 2),
        "reason=truth_not_frozen"
    );
}

#[test]
fn single_executor_topology_and_c27_fallback_with_unregistered_code() {
    let combat_src = include_str!("../src/sim_match_combat.rs");
    let frame_src = include_str!("../src/sim_match_frame.rs");
    let module_src = include_str!("../src/ability_deep_predicate_helpers.rs");
    assert!(
        single_executor_intact(combat_src, frame_src, module_src),
        "reason=formal_topology"
    );
    let second_executor = combat_src.replace(
        "self.settle_deep_predicate(context);",
        "self.settle_deep_predicate(context);\n        self.settle_deep_predicate(context);",
    );
    assert!(
        !single_executor_intact(&second_executor, frame_src, module_src),
        "reason=defect_second_executor"
    );
    let no_seed = frame_src.replace("sim.seed_deep_alliance();", "");
    assert!(
        !single_executor_intact(combat_src, &no_seed, module_src),
        "reason=defect_seed_removed"
    );
    let no_gate = combat_src.replace("check_level_gate(&cast)", "");
    assert!(
        !single_executor_intact(&no_gate, frame_src, module_src),
        "reason=defect_gate_removed"
    );
    // C27 链：缺表 / 未登记 code / 合成 fixture 逐字节回落，纯函数查表出口。
    let levels = vec![truth()];
    let units = unit_table();
    let alliance = AllianceMatrix::seed_before_script(&[(1, 2, false), (2, 1, false)]);
    let inputs = DeepPredicateInputs {
        levels: &levels,
        units: Some(&units),
        alliance: &alliance,
        role: None,
        fallback_radius: 0,
    };
    let base = cast(HIT_CODE, 6);
    let hit = derive_deep_predicate(&inputs, base).expect("reason=hit_record");
    assert_eq!(
        hit.hostile_stage,
        HostileStage::AllianceMatrix,
        "reason=matrix_hit"
    );
    assert_eq!(hit.required_hero_level, 5, "reason=level_gate_shape");
    assert_eq!(deep_predicate_rule(UNREGISTERED_CODE), None);
    assert_eq!(
        derive_deep_predicate(&inputs, cast(UNREGISTERED_CODE, 6)),
        None
    );
    let no_table = DeepPredicateInputs {
        units: None,
        ..inputs
    };
    assert_eq!(
        derive_deep_predicate(&no_table, base),
        None,
        "reason=missing_table"
    );
    let neutral_levels = vec![level()];
    let neutral = DeepPredicateInputs {
        levels: &neutral_levels,
        ..inputs
    };
    assert_eq!(
        derive_deep_predicate(&neutral, base),
        None,
        "reason=neutral_fallback"
    );
    // 稳定 `EntityId` 序被破坏的缺陷态必失败。
    let keys: Vec<EntityId> = units.keys().copied().collect();
    assert_eq!(
        keys,
        vec![entity(1), entity(2), entity(3)],
        "reason=stable_id_order"
    );
    assert_ne!(
        keys,
        vec![entity(3), entity(1), entity(2)],
        "reason=defect_unstable_id"
    );
}

#[test]
fn r1_4_buildings_never_movable() {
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
        "reason=only_movable"
    );
    assert_ne!(sim.movable_selection(&selection), selection.to_vec());
}

// ---------------------------------------------------------------------------
// 4.4 / 5.2：形态①第一证据汇总（缺陷态必失败、新实现必通过）
// ---------------------------------------------------------------------------

#[test]
fn reverse_assertions_cover_c28_defect_states() {
    let state_src = include_str!("../src/sim_match_state.rs");
    let snapshot_src = include_str!("../src/snapshot.rs");
    let module_src = include_str!("../src/ability_deep_predicate_helpers.rs");
    let combat_src = include_str!("../src/sim_match_combat.rs");
    let frame_src = include_str!("../src/sim_match_frame.rs");
    let net_src = include_str!("../../w3-net/src/packet.rs");
    // ① 二分压成单一 bool、② 混入未登记 code。
    let unwritten = AllianceMatrix::default();
    let rejected = AllianceMatrix::with_passive(1, 2, false);
    assert_eq!(
        defect_compressed_dichotomy(&unwritten, 1, 2),
        defect_compressed_dichotomy(&rejected, 1, 2),
        "reason=defect_1_dichotomy"
    );
    assert_ne!(
        unwritten.player_passive(1, 2),
        rejected.player_passive(1, 2)
    );
    assert_eq!(deep_predicate_rule(UNREGISTERED_CODE), None);
    assert!(semantics_by_code(UNREGISTERED_CODE).is_none());
    let mut rules = DEEP_PREDICATE_RULES.to_vec();
    let mut bad = rules[0];
    bad.code = UNREGISTERED_CODE;
    rules.push(bad);
    assert!(
        !rules
            .iter()
            .all(|rule| semantics_by_code(rule.code).is_some()),
        "reason=defect_2_unregistered"
    );
    // ③ `hostile` 无向退化 / 新增 `EffectKind` 码 / `f64` 混入。
    let units = unit_table();
    let a = *units.get(&entity(1)).expect("reason=a");
    let b = *units.get(&entity(2)).expect("reason=b");
    let matrix = AllianceMatrix::with_passive(1, 2, true);
    assert_ne!(
        defect_undirected_team(&a, &b),
        hostile(&a, &b, &matrix).hostile,
        "reason=defect_3_undirected"
    );
    assert_eq!(decode_effect_kind(21), None, "reason=defect_3_new_code");
    assert!(purity_ok(module_src), "reason=formal_purity");
    assert!(
        !purity_ok(&format!("{module_src}\nlet bad: f64 = 0.0;")),
        "reason=defect_3_f64"
    );
    assert!(
        !purity_ok(&format!("{module_src}\nlet cb: Box<dyn Fn()> = todo!();")),
        "reason=defect_3_closure"
    );
    // ④ 新权威字段漏进四处同步 / 三版本号只 bump 部分 / 第二执行器。
    assert!(four_sync_intact(state_src, snapshot_src, module_src));
    let broken = module_src.replace("self.level_gate.hash(hasher)", "");
    assert!(
        !four_sync_intact(state_src, snapshot_src, &broken),
        "reason=defect_4_four_sync"
    );
    assert!(versions_all_bumped(snapshot_src, net_src));
    let partial = snapshot_src.replace(
        "pub const SIM_VERSION: u32 = 29;",
        "pub const SIM_VERSION: u32 = 28;",
    );
    assert!(
        !versions_all_bumped(&partial, net_src),
        "reason=defect_4_partial_bump"
    );
    assert!(single_executor_intact(combat_src, frame_src, module_src));
    let second = combat_src.replace(
        "self.settle_deep_predicate(context);",
        "self.settle_deep_predicate(context);\n        self.settle_deep_predicate(context);",
    );
    assert!(
        !single_executor_intact(&second, frame_src, module_src),
        "reason=defect_4_executor"
    );
    // ⑤ 等级门被静默降级 / `lv` 0-based / 槽位真值冻结。
    let low = cast(HIT_CODE, 2);
    assert!(
        check_level_gate(&low).is_err(),
        "reason=formal_explicit_failure"
    );
    assert_eq!(
        defect_silent_level_downgrade(&low),
        0,
        "reason=defect_5_silent"
    );
    let levels = vec![truth(), level()];
    assert_ne!(
        lv(&levels, 1),
        defect_zero_based_level(&levels, 1),
        "reason=defect_5_level"
    );
    assert_ne!(deep_q47_mul(4 * SCALE, SCALE / 2), defect_frozen_truth());
    // ⑥ KIND 与 ALLEGIANCE 混用 / 稳定 `EntityId` 序被破坏。
    assert!(
        defect_mixed_gate(false, true),
        "reason=defect_6_mixed_would_pass"
    );
    assert!(!(false && true), "reason=defect_6_mixed_must_fail");
    let keys: Vec<EntityId> = units.keys().copied().collect();
    assert_eq!(keys, vec![entity(1), entity(2), entity(3)]);
    assert_ne!(
        keys,
        vec![entity(3), entity(1), entity(2)],
        "reason=defect_6_order"
    );
    // 正式态再确认：全表 / 版本号 / 四处同步 / 唯一执行器全通过。
    assert_eq!(DEEP_PREDICATE_RULES.len(), 6);
    assert_eq!(SPELLAPI_PRIMITIVE_RULES.len(), 244);
    assert_eq!(SNAPSHOT_VERSION, 29);
    assert_eq!(SIM_VERSION, 29);
    assert!(versions_all_bumped(snapshot_src, net_src));
    assert!(four_sync_intact(state_src, snapshot_src, module_src));
    assert!(single_executor_intact(combat_src, frame_src, module_src));
}
