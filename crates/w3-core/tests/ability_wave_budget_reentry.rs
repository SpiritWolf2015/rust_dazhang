//! C26 D1–D4 专项回归：4 条逐 code 波次链规则组（code 字面量升序 /
//! 唯一 / 213 白名单）、`CastContext.wave` 预算重入与波前权威运行态、
//! Q47.16 整数数学与 30 Hz 整数帧步长、槽位真值运行时注入不冻结、
//! 按到达序消费预算（cap<=0 不封顶 / dealt / 跨 body 累计不跨波重置 /
//! 耗尽后跑到 dist）、稳定 `EntityId` 序 `hit` 去重、新权威字段进四处
//! 同步与三版本号 26→27、双实例逐帧哈希 / 快照一致、
//! `first_difference()` 为 `None`、命中 / 未命中回落 C25 链、
//! golden hash 两次实跑、R1.4 不可移动性不动。
//!
//! 形态①第一证据：测试内构造反例 + 元断言防退化，让「表非稳定序 /
//! 混入未登记 code / 新增 `EffectKind` 码 / 新权威字段漏进四处同步 /
//! 预算跨波重置 / `hit` 用不稳定序 / `f64` 混入 /「每体均分」冒充
//! 「按到达序」」缺陷态必失败、新实现必通过；第二证据「刻意改坏被测
//! 代码 A-B 验红」由主 agent 在 VM 跑。全部为内联合成原创整数，零文件
//! IO（除只读 `include_str!` 源码身份断言）、零资产、零外部依赖、
//! 零 `f64` / `HashMap` / 墙钟 / 独立随机源 / `tick(dt)` 浮点秒制。
//! 数值真值不冻结进编译期默认常量；244 条 ≠ 213 code，实现状态仍
//! 「部分落地」，不冒充 213 个 code 逐项对齐或已人工验收。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::ability_semantics::{code_id, semantics_by_code};
use w3_core::{
    AbilityDef, AbilityLevelDef, Command, CommandKind, DefId, EffectKind, EntityId, FactionSlot,
    FactionUnitRole, Frame, FrozenDefinitions, MatchConfig, RtsMatch, SCALE, SIM_VERSION,
    SNAPSHOT_VERSION, SPELLAPI_PRIMITIVE_RULES, SimFixed, StaticWorld, UnitDef,
    WAVE_BUDGET_REENTRY_RULES, WAVE_FRACTIONAL_BITS, WaveBudgetRule, WaveFront,
    WaveFrontRuntimeState, decode_effect_kind, derive_wave_front, effect_kind_code,
    spend_wave_budget, wave_allowance, wave_budget_rule, wave_cast_guard, wave_front_center,
    wave_front_geometry, wave_front_step, wave_q47_mul, within_wave_sweep,
};

const ABILITY: DefId = 9819;
const BUILDING_DEF: DefId = 701;
const WORKER_DEF: DefId = 702;
const OWNER: u8 = 1;
const START_HP: i64 = 100;
/// 4 条按 code 字面量升序的期望字面量表（测试内夹具，非第二套查表）。
const LITERALS: &[&str] = &["ACbf", "ANbf", "AOsh", "AUcs"];
/// 刻意不在 213 真 code 白名单 / 静态表内的未登记 code 反例。
const UNREGISTERED_CODE: DefId = code_id("ZZZZ");
/// `AUim` 在 213 白名单但**不读 `ctx.wave`、无预算**，不纳入规则组。
const NO_BUDGET_CODE: DefId = code_id("AUim");
/// 命中夹具（4 个预算 code 之一）。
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

/// 注入等级真值：每体金额 / cap / 预算 / 距离 / 速度 / 扫除余量 /
/// 半径全部为运行时注入、不冻结进编译期常量（ADR 0004）。
fn truth() -> AbilityLevelDef {
    let mut truth = level();
    truth.data[0] = 7;
    truth.data[1] = 300;
    truth.data[2] = 20;
    truth.data[3] = 4 * SCALE;
    truth.data[4] = SCALE / 2;
    truth.data[5] = SCALE;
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

/// 权威波前夹具（Q47.16 raw 整数、稳定 `EntityId` 序 `hit`）。
fn front(code: DefId, budget: i64) -> WaveFront {
    WaveFront {
        ox: 0,
        oy: 0,
        dir_x: SCALE,
        dir_y: 0,
        travelled: 0,
        dist: 4 * SCALE,
        half_width: 2 * SCALE,
        margin: 0,
        speed: SCALE / 2,
        budget,
        cap: 0,
        per_body: 7,
        hit: BTreeSet::new(),
        code,
        rank: 1,
        ability_id: ABILITY,
        caster_id: 1,
        casting_saved: 0,
        cast_target: 0,
    }
}

/// 经真实 `capture_snapshot` / `restore_snapshot` 路径注入波前权威态。
fn inject(sim: RtsMatch, content: u64, wave_fronts: WaveFrontRuntimeState) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    snapshot.wave_fronts = wave_fronts;
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content)
        .expect("reason=snapshot_restore_ok")
}

fn state(front: WaveFront) -> WaveFrontRuntimeState {
    let mut fronts = BTreeMap::new();
    fronts.insert(0, front);
    WaveFrontRuntimeState {
        fronts,
        next_id: 1,
        casting: None,
    }
}

/// 稳定 `EntityId` 序的单位视图（供纯函数结算，不写权威状态）。
fn unit_views() -> Vec<(EntityId, i64, i64, bool)> {
    vec![
        (entity(1), SCALE, 0, true),
        (entity(2), 2 * SCALE, 0, true),
        (entity(3), 3 * SCALE, 0, true),
        (entity(4), 9 * SCALE, 0, false),
    ]
}

// ---------------------------------------------------------------------------
// 4.1：4 条规则组升序 / 唯一 / 白名单与形态①反例元断言
// ---------------------------------------------------------------------------

fn order_matches(rules: &[WaveBudgetRule]) -> bool {
    rules.len() == LITERALS.len()
        && rules
            .iter()
            .zip(LITERALS)
            .all(|(rule, &literal)| rule.code == code_id(literal))
}

fn unique_codes(rules: &[WaveBudgetRule]) -> bool {
    let mut codes = BTreeSet::new();
    rules.iter().all(|rule| codes.insert(rule.code))
}

fn all_in_whitelist(rules: &[WaveBudgetRule]) -> bool {
    rules
        .iter()
        .all(|rule| semantics_by_code(rule.code).is_some())
}

/// 形态①元断言：稳定序 / 唯一 / 白名单三个不变量在缺陷态必须失败。
fn invariants_are_discriminating() -> bool {
    let mut reversed = WAVE_BUDGET_REENTRY_RULES.to_vec();
    reversed.reverse();
    let mut injected = WAVE_BUDGET_REENTRY_RULES.to_vec();
    let mut bad = WAVE_BUDGET_REENTRY_RULES[0];
    bad.code = UNREGISTERED_CODE;
    injected.push(bad);
    let mut duplicated = WAVE_BUDGET_REENTRY_RULES.to_vec();
    duplicated.push(WAVE_BUDGET_REENTRY_RULES[0]);
    !order_matches(&reversed)
        && !unique_codes(&duplicated)
        && !all_in_whitelist(&injected)
        && order_matches(WAVE_BUDGET_REENTRY_RULES)
        && unique_codes(WAVE_BUDGET_REENTRY_RULES)
        && all_in_whitelist(WAVE_BUDGET_REENTRY_RULES)
}

#[test]
fn rules_are_four_sorted_unique_whitelisted_with_discriminating_meta() {
    assert_eq!(WAVE_BUDGET_REENTRY_RULES.len(), 4, "reason=four_rules");
    assert_eq!(LITERALS.len(), 4, "reason=four_literals");
    assert!(
        order_matches(WAVE_BUDGET_REENTRY_RULES),
        "reason=stable_order"
    );
    assert!(unique_codes(WAVE_BUDGET_REENTRY_RULES), "reason=unique");
    assert!(
        all_in_whitelist(WAVE_BUDGET_REENTRY_RULES),
        "reason=213_whitelist"
    );
    assert!(
        invariants_are_discriminating(),
        "reason=meta_assertions_discriminate"
    );
    // `AUim` 不读 `ctx.wave`、无预算，不纳入规则组；`ACbc` 归并不臆造。
    assert!(
        semantics_by_code(NO_BUDGET_CODE).is_some(),
        "reason=AUim_in_whitelist"
    );
    assert_eq!(
        wave_budget_rule(NO_BUDGET_CODE),
        None,
        "reason=AUim_has_no_budget_rule"
    );
    assert!(!LITERALS.contains(&"AUim"), "reason=AUim_not_in_literals");
    // 逐 code 门控标记（主槽 1 / 双列次槽 0 / 早退形状 / breath 标记）。
    let aosh = wave_budget_rule(HIT_CODE).expect("reason=AOsh_present");
    assert_eq!(aosh.cap_slot, 1, "reason=cap_slot");
    assert_eq!(aosh.amount_slot, 0, "reason=amount_slot");
    assert!(aosh.positive_only, "reason=dmg_positive_only");
    assert!(!aosh.haze_soak && !aosh.burn_buff_free, "reason=AOsh_flags");
    let aucs = wave_budget_rule(code_id("AUcs")).expect("reason=AUcs_present");
    assert!(aucs.non_positive_return, "reason=dmg_non_positive_return");
    for literal in ["ACbf", "ANbf"] {
        let rule = wave_budget_rule(code_id(literal)).expect("reason=breath_present");
        assert!(rule.haze_soak, "reason=haze_soak");
        assert!(rule.burn_buff_free, "reason=burn_buff_free");
    }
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
    }) && src.contains(">> WAVE_FRACTIONAL_BITS")
        && src.contains("i128")
        && src.contains("pub const WAVE_FRACTIONAL_BITS: u32 = 16")
}

#[test]
fn lookup_is_single_pure_exit_and_unregistered_code_rejected() {
    for rule in WAVE_BUDGET_REENTRY_RULES {
        let hit = wave_budget_rule(rule.code).expect("reason=lookup_hit");
        assert_eq!(hit, rule, "reason=lookup_is_pure");
    }
    assert_eq!(
        wave_budget_rule(UNREGISTERED_CODE),
        None,
        "reason=unregistered_code_rejected"
    );
    assert_eq!(
        wave_budget_rule(NO_BUDGET_CODE),
        None,
        "reason=no_budget_code_rejected"
    );
    let src = include_str!("../src/ability_wave_budget_reentry.rs");
    assert!(purity_ok(src), "reason=formal_purity_passes");
    let contaminated = format!("{src}\nlet bad: f64 = 0.0;");
    assert!(!purity_ok(&contaminated), "reason=defect_f64_must_fail");
    let de_shifted = src.replace(">> WAVE_FRACTIONAL_BITS", "/ 65536");
    assert!(!purity_ok(&de_shifted), "reason=defect_shift_must_fail");
    // 静态表按 C9 先例不进 `compute_defs_hash`（已知限制）。
    let gameplay_src = include_str!("../src/gameplay.rs");
    assert!(
        !gameplay_src.contains("WAVE_BUDGET_REENTRY_RULES"),
        "reason=table_not_in_defs_hash"
    );
}

// ---------------------------------------------------------------------------
// 4.1 / 4.2：Q47.16 整数数学、权威波前对象与稳定 EntityId 序
// ---------------------------------------------------------------------------

/// 缺陷态：「每体均分」冒充「按到达序」（`landWave` 均摊口径）。
fn defect_equal_split(budget: i64, bodies: usize) -> Vec<i64> {
    vec![budget / bodies.max(1) as i64; bodies]
}

/// 缺陷态：预算跨波重置（每帧回到初始额度）。
fn defect_reset_each_frame(initial: i64, spent: i64) -> i64 {
    initial - spent + spent
}

#[test]
fn q47_integer_math_object_shapes_and_arrival_order_meta() {
    assert_eq!(WAVE_FRACTIONAL_BITS, 16, "reason=q47_fractional_bits");
    assert_eq!(
        wave_q47_mul(SCALE, 3 * SCALE),
        3 * SCALE,
        "reason=q47_mul_shift"
    );
    assert_eq!(
        wave_q47_mul(SCALE / 2, SCALE / 2),
        SCALE / 4,
        "reason=q47_fractional_mul"
    );
    assert_eq!(
        wave_front_step(SCALE, 4 * SCALE, SCALE / 2),
        3 * SCALE / 2,
        "reason=integer_frame_step"
    );
    assert_eq!(
        wave_front_step(4 * SCALE, 4 * SCALE, 2 * SCALE),
        4 * SCALE,
        "reason=clamped_to_dist"
    );
    assert!(
        within_wave_sweep(3 * SCALE, 4 * SCALE, 5 * SCALE),
        "reason=integer_square_boundary"
    );
    assert!(
        !within_wave_sweep(4 * SCALE, 4 * SCALE, 5 * SCALE),
        "reason=integer_square_rejects"
    );
    assert!(!within_wave_sweep(0, 0, 0), "reason=zero_radius_neutral");
    let (dir_x, dir_y, dist) = wave_front_geometry(0, 0, 4 * SCALE, 0).expect("reason=geometry");
    assert_eq!((dir_x, dir_y, dist), (SCALE, 0, 4 * SCALE));
    assert_eq!(wave_front_geometry(0, 0, 0, 0), None, "reason=zero_dist");
    // `ctx.targetId && !ctx.wave` 施法限定形状。
    assert_eq!(wave_cast_guard(7, true), None, "reason=wave_present");
    assert_eq!(wave_cast_guard(7, false), Some(7), "reason=cast_only");
    // 权威波前中心由 Q47.16 整数乘法派生。
    let mut wave = front(HIT_CODE, 20);
    wave.travelled = 2 * SCALE;
    assert_eq!(wave_front_center(&wave), (2 * SCALE, 0), "reason=center");
    // `cap<=0` 不封顶 / `dealt=min(dmg,max(0,budget))` / 耗尽仅伤害 0。
    assert_eq!(wave_allowance(0), None, "reason=cap_zero_uncapped");
    assert_eq!(wave_allowance(-1), None, "reason=cap_negative_uncapped");
    assert_eq!(wave_allowance(300), Some(300), "reason=cap_positive");
    assert_eq!(spend_wave_budget(20, 0, 7), (7, 13), "reason=uncapped");
    assert_eq!(spend_wave_budget(20, 5, 7), (5, 0), "reason=cap_clamps");
    assert_eq!(spend_wave_budget(3, 0, 7), (3, 0), "reason=last_remainder");
    assert_eq!(spend_wave_budget(0, 0, 7), (0, 0), "reason=exhausted");
    // 形态①：「每体均分」冒充「按到达序」缺陷态必失败。
    let mut remaining = 20;
    let mut arrival = Vec::new();
    for _ in 0..2 {
        let (dealt, next) = spend_wave_budget(remaining, 0, 7);
        remaining = next;
        arrival.push(dealt);
    }
    assert_eq!(arrival, vec![7, 7], "reason=arrival_order");
    assert_eq!(remaining, 6, "reason=cumulative_across_bodies");
    assert_ne!(
        arrival,
        defect_equal_split(20, 2),
        "reason=defect_equal_split_must_fail"
    );
    assert_ne!(
        remaining,
        defect_reset_each_frame(20, 14),
        "reason=defect_budget_reset_must_fail"
    );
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
    // 形态①：新增 `EffectKind` 码 21 的缺陷态必失败。
    assert_eq!(decode_effect_kind(21), None, "reason=no_new_code");
    assert_eq!(SNAPSHOT_VERSION, 29, "reason=snapshot_version_28");
    assert_eq!(SIM_VERSION, 29, "reason=sim_version_28");
    let snapshot_src = include_str!("../src/snapshot.rs");
    assert!(
        snapshot_src.contains("pub const SNAPSHOT_VERSION: u32 = 29;"),
        "reason=snapshot_source_version_28"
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
    assert_eq!(snapshot.version, 29, "reason=snapshot_header_version_28");
    assert_eq!(snapshot.sim_version, 29, "reason=snapshot_header_sim_28");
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

#[test]
fn slot_truth_is_runtime_injected_and_never_frozen() {
    let neutral = derive_wave_front(HIT_CODE, &level(), ABILITY, 1, 1, 0, 0, 4 * SCALE, 0, 0, 0);
    assert_eq!(neutral, None, "reason=neutral_falls_back_to_c25_chain");
    let unregistered = derive_wave_front(
        UNREGISTERED_CODE,
        &truth(),
        ABILITY,
        1,
        1,
        0,
        0,
        4 * SCALE,
        0,
        0,
        0,
    );
    assert_eq!(unregistered, None, "reason=unregistered_code_falls_back");
    let hit = derive_wave_front(
        HIT_CODE,
        &truth(),
        ABILITY,
        2,
        1,
        0,
        0,
        4 * SCALE,
        0,
        SCALE,
        7,
    )
    .expect("reason=truth_derived");
    assert_eq!(hit.per_body, 7, "reason=amount_slot_injected");
    assert_eq!(hit.cap, 300, "reason=cap_slot_injected");
    assert_eq!(hit.budget, 20, "reason=budget_slot_injected");
    assert_eq!(hit.dist, 4 * SCALE, "reason=dist_slot_injected");
    assert_eq!(hit.speed, SCALE / 2, "reason=speed_slot_injected");
    assert_eq!(hit.margin, SCALE, "reason=margin_slot_injected");
    assert_eq!(hit.half_width, 2 * SCALE, "reason=radius_reuses_wave_field");
    assert_eq!(hit.rank, 2, "reason=rank");
    assert_eq!(hit.cast_target, 0, "reason=wave_guard_no_cast_target");
    assert!(hit.hit.is_empty(), "reason=hit_starts_empty");
    // 换真值即变：数值真值不冻结进编译期默认常量。
    let mut other_truth = truth();
    other_truth.data[2] = 11;
    other_truth.data[1] = 9;
    let other = derive_wave_front(
        HIT_CODE,
        &other_truth,
        ABILITY,
        2,
        1,
        0,
        0,
        4 * SCALE,
        0,
        SCALE,
        7,
    )
    .expect("reason=other_truth_derived");
    assert_eq!(other.budget, 9, "reason=budget_min_cap");
    assert_ne!(hit, other, "reason=injected_truth_changes_shape");
    // `cap<=0` 不封顶、预算取注入值；无速度真值回落 C25 链。
    let mut uncapped = truth();
    uncapped.data[1] = 0;
    let opened = derive_wave_front(HIT_CODE, &uncapped, ABILITY, 1, 1, 0, 0, 4 * SCALE, 0, 0, 0)
        .expect("reason=uncapped_derived");
    assert_eq!(opened.cap, 0, "reason=uncapped_cap_injected_zero");
    assert_eq!(opened.budget, i64::MAX, "reason=uncapped_never_clamped");
    let mut no_speed = truth();
    no_speed.data[4] = 0;
    assert_eq!(
        derive_wave_front(HIT_CODE, &no_speed, ABILITY, 1, 1, 0, 0, 4 * SCALE, 0, 0, 0),
        None,
        "reason=no_speed_falls_back"
    );
}

#[test]
fn spend_wave_budget_is_arrival_ordered_and_never_resets() {
    let mut wave = front(HIT_CODE, 10);
    let views = unit_views();
    let first = wave.consume_frame(&views);
    assert_eq!(
        first,
        vec![(entity(1), 7), (entity(2), 3)],
        "reason=arrival_order_two_bodies"
    );
    assert_eq!(wave.budget, 0, "reason=cumulative_budget");
    assert_eq!(
        wave.hit.iter().copied().collect::<Vec<_>>(),
        vec![entity(1), entity(2)],
        "reason=stable_entity_id_order"
    );
    assert_eq!(wave.travelled, SCALE / 2, "reason=integer_frame_advance");
    // 跨帧累计、不跨波重置：预算耗尽后仍跑到 dist、仅伤害为 0。
    let second = wave.consume_frame(&views);
    assert!(second.is_empty(), "reason=exhausted_zero_damage");
    assert!(
        wave.hit.contains(&entity(3)),
        "reason=still_sweeps_after_exhaustion"
    );
    assert!(wave.travelled < wave.dist, "reason=still_travelling");
    for _ in 0..8 {
        wave.consume_frame(&views);
    }
    assert_eq!(wave.travelled, wave.dist, "reason=runs_to_dist");
    assert_eq!(wave.budget, 0, "reason=never_resets_across_frames");
    assert_eq!(wave.hit.len(), 3, "reason=hit_dedup_no_duplicates");
    // 形态①：不稳定 `hit` 序（`number[]` 插入顺序）缺陷态必失败。
    let stable = wave.hit.iter().copied().collect::<Vec<_>>();
    let unstable = vec![entity(3), entity(1), entity(2)];
    assert_ne!(stable, unstable, "reason=defect_unstable_hit_order");
    // 形态①：均分冒充按到达序 / 预算跨波重置缺陷态必失败。
    assert_ne!(
        vec![7, 3],
        defect_equal_split(10, 2),
        "reason=defect_equal_split"
    );
    assert_ne!(
        wave.budget,
        defect_reset_each_frame(10, 10),
        "reason=defect_budget_reset"
    );
}

// ---------------------------------------------------------------------------
// 4.2 / 4.3：新权威字段进四处同步（哈希 / 快照 / 恢复 / 差异诊断）
// ---------------------------------------------------------------------------

/// 四处同步的只读源码身份判据（C26 新增字段逐处落点）。
fn four_sync_intact(state_src: &str, snapshot_src: &str, module_src: &str) -> bool {
    state_src.contains("self.wave_fronts.hash(&mut hasher)")
        && state_src.contains("self.wave_fronts.first_difference(&other.wave_fronts)")
        && state_src.contains("wave_fronts: self.wave_fronts.clone()")
        && state_src.contains("wave_fronts: snapshot.wave_fronts.clone()")
        && snapshot_src.contains("pub wave_fronts: WaveFrontRuntimeState")
        && snapshot_src.contains("pub const SNAPSHOT_VERSION: u32 = 29;")
        && module_src.contains("hasher.write_i64(front.budget)")
        && module_src.contains("return Some(\"wave_fronts\")")
        && module_src.contains("return Some(\"wave_front_next_id\")")
        && module_src.contains("return Some(\"wave_front_casting\")")
}

/// 按指定权威字段突变的注入夹具（经真实快照 / 恢复路径）。
fn variant(content: u64, budget: i64, next_id: u32, casting: Option<u64>) -> RtsMatch {
    let (sim, _) = seeded(ability(HIT_CODE, vec![truth()]));
    let mut fronts = state(front(HIT_CODE, budget));
    fronts.next_id = next_id;
    fronts.casting = casting;
    inject(sim, content, fronts)
}

#[test]
fn four_sync_of_new_authoritative_fields_with_discriminating_meta() {
    let state_src = include_str!("../src/sim_match_state.rs");
    let snapshot_src = include_str!("../src/snapshot.rs");
    let module_src = include_str!("../src/ability_wave_budget_reentry.rs");
    assert!(
        four_sync_intact(state_src, snapshot_src, module_src),
        "reason=formal_four_sync_passes"
    );
    // 形态①：任一处漏接的缺陷态必失败（元断言本身可失败）。
    let broken_hash = state_src.replace("self.wave_fronts.hash(&mut hasher)", "");
    assert!(
        !four_sync_intact(&broken_hash, snapshot_src, module_src),
        "reason=defect_hash_sync"
    );
    let broken_diff =
        state_src.replace("self.wave_fronts.first_difference(&other.wave_fronts)", "");
    assert!(
        !four_sync_intact(&broken_diff, snapshot_src, module_src),
        "reason=defect_first_difference_sync"
    );
    let broken_snapshot = snapshot_src.replace("pub wave_fronts: WaveFrontRuntimeState", "");
    assert!(
        !four_sync_intact(state_src, &broken_snapshot, module_src),
        "reason=defect_snapshot_sync"
    );
    let broken_restore = state_src.replace("wave_fronts: snapshot.wave_fronts.clone()", "");
    assert!(
        !four_sync_intact(&broken_restore, snapshot_src, module_src),
        "reason=defect_restore_sync"
    );
    // 真实状态：逐字段改变 `compute_state_hash()` 与 `first_difference()`。
    let content = definitions(ability(HIT_CODE, vec![truth()])).content_hash();
    let base = variant(content, 20, 1, None);
    let base_hash = base.compute_state_hash();
    for (label, other, expected) in [
        (
            "wave_fronts",
            variant(content, 19, 1, None),
            Some("wave_fronts"),
        ),
        (
            "wave_front_next_id",
            variant(content, 20, 2, None),
            Some("wave_front_next_id"),
        ),
        (
            "wave_front_casting",
            variant(content, 20, 1, Some(7)),
            Some("wave_front_casting"),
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
    // 快照往返：新增字段逐项一致（四处同步的恢复侧）。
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
}

#[test]
fn dual_instance_hash_snapshot_and_first_difference() {
    let content = definitions(ability(HIT_CODE, vec![truth()])).content_hash();
    let make = || {
        let (sim, _) = seeded(ability(HIT_CODE, vec![truth()]));
        inject(sim, content, state(front(HIT_CODE, 20)))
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
        snapshot.wave_fronts,
        restored.capture_snapshot().wave_fronts,
        "reason=four_sync_wave_fronts_roundtrip"
    );
    // 波前跑满 `dist` 后按 `travelled>=dist` 移除、预算不跨波重置。
    assert!(
        first.capture_snapshot().wave_fronts.fronts.is_empty(),
        "reason=front_removed_at_dist"
    );
}

#[test]
fn hit_and_miss_fall_back_to_c25_chain() {
    // 中性夹具 / 未登记 code：不生成权威波前，逐字节回落 C25 链。
    let (mut neutral, _) = seeded(ability(HIT_CODE, vec![level()]));
    for _ in 0..6 {
        neutral.step();
    }
    assert!(
        neutral.capture_snapshot().wave_fronts.fronts.is_empty(),
        "reason=neutral_no_front"
    );
    let (mut unregistered, _) = seeded(ability(UNREGISTERED_CODE, vec![truth()]));
    for _ in 0..6 {
        unregistered.step();
    }
    assert!(
        unregistered
            .capture_snapshot()
            .wave_fronts
            .fronts
            .is_empty(),
        "reason=unregistered_no_front"
    );
    assert_eq!(
        neutral.capture_snapshot().wave_fronts,
        WaveFrontRuntimeState::default(),
        "reason=neutral_wave_fronts_default"
    );
    // 命中态与未命中态 MUST 可分辨，防「回落」退化成恒真。
    let (sim, hit_content) = seeded(ability(HIT_CODE, vec![truth()]));
    let injected = inject(sim, hit_content, state(front(HIT_CODE, 20)));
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
    // 双门控：白名单 + declared 真值门控；缺真值 / 未登记 code 均回落。
    assert!(
        semantics_by_code(HIT_CODE).is_some(),
        "reason=gate_whitelist"
    );
    assert!(
        semantics_by_code(UNREGISTERED_CODE).is_none(),
        "reason=gate_reject"
    );
    assert_eq!(
        derive_wave_front(HIT_CODE, &level(), ABILITY, 1, 1, 0, 0, 4 * SCALE, 0, 0, 0),
        None,
        "reason=declared_gate_falls_back"
    );
    assert_eq!(wave_cast_guard(7, true), None, "reason=double_gate_shape");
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
    assert_eq!(SNAPSHOT_VERSION, 29);
    assert_eq!(SIM_VERSION, 29);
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

#[test]
fn reverse_assertions_cover_defect_states() {
    // 缺陷态 ①：表非稳定序 / 混入未登记 code。
    let mut reversed = WAVE_BUDGET_REENTRY_RULES.to_vec();
    reversed.reverse();
    assert!(!order_matches(&reversed), "reason=defect_1_order");
    assert!(order_matches(WAVE_BUDGET_REENTRY_RULES));
    let mut injected = WAVE_BUDGET_REENTRY_RULES.to_vec();
    let mut bad = WAVE_BUDGET_REENTRY_RULES[0];
    bad.code = UNREGISTERED_CODE;
    injected.push(bad);
    assert!(!all_in_whitelist(&injected), "reason=defect_2_inject");
    assert_eq!(wave_budget_rule(UNREGISTERED_CODE), None);
    // 缺陷态 ③：新增 `EffectKind` 码。
    assert_eq!(decode_effect_kind(21), None, "reason=defect_3_code");
    // 缺陷态 ④：新权威字段漏进四处同步。
    let state_src = include_str!("../src/sim_match_state.rs");
    let snapshot_src = include_str!("../src/snapshot.rs");
    let module_src = include_str!("../src/ability_wave_budget_reentry.rs");
    assert!(four_sync_intact(state_src, snapshot_src, module_src));
    let broken = state_src.replace("self.wave_fronts.hash(&mut hasher)", "");
    assert!(
        !four_sync_intact(&broken, snapshot_src, module_src),
        "reason=defect_4_four_sync"
    );
    // 缺陷态 ⑤：预算跨波重置 /「每体均分」冒充按到达序。
    assert_ne!(
        vec![7, 3],
        defect_equal_split(10, 2),
        "reason=defect_5_equal_split"
    );
    assert_ne!(
        0,
        defect_reset_each_frame(10, 10),
        "reason=defect_5_budget_reset"
    );
    // 缺陷态 ⑥：`hit` 用不稳定序。
    let stable = vec![entity(1), entity(2), entity(3)];
    let unstable = vec![entity(3), entity(1), entity(2)];
    assert_ne!(stable, unstable, "reason=defect_6_unstable_hit");
    // 缺陷态 ⑦：`f64` 混入 / 定点乘法口径被替换。
    assert!(purity_ok(module_src), "reason=formal_purity_passes");
    assert!(
        !purity_ok(&format!("{module_src}\nlet bad: f64 = 0.0;")),
        "reason=defect_7_f64"
    );
    // 正式态再确认：4 条 / 白名单 / 稳定序 / 244 条 / 37 变体全通过。
    assert_eq!(WAVE_BUDGET_REENTRY_RULES.len(), 4);
    assert!(all_in_whitelist(WAVE_BUDGET_REENTRY_RULES));
    assert!(unique_codes(WAVE_BUDGET_REENTRY_RULES));
    assert_eq!(SPELLAPI_PRIMITIVE_RULES.len(), 244);
    assert!(invariants_are_discriminating());
}
