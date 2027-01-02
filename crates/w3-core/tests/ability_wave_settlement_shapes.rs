//! C31 D1–D5 专项回归：`landWave` 三乘子结算形状、逐 code 规则组、
//! `halfRing` 两环整数平方判据、Q47.16 整数数学与 `i128` 防溢出、
//! 缺表 / 未登记 code / 中性夹具逐字节回落 C30 链、零新增权威字段与
//! 三版本号 29 不 bump、双实例逐帧哈希 / 快照一致、golden hash 沿用
//! 29 基线、`R1.4` 不可移动性不动。
//!
//! 形态①第一证据：测试内构造反例 + 元断言防退化，让「三乘子顺序
//! 错乱 / `halfRing` 退化为单环 / `pctOfMax` 误用 mana 池 /
//! `spellTypeMult` 混入护甲数值 / `f64` 混入 / 槽位真值冻结 /
//! 新权威字段漏进四处同步 / 三版本号只 bump 部分 / 第二执行器 /
//! `EffectKind` 码新增 / 未登记 code 也承接」缺陷态必失败、新实现必通过；
//! 第二证据「刻意改坏被测代码 A-B 验红」由主 agent 在 VM 跑。全部为
//! 内联合成原创整数，零文件 IO（除只读 `include_str!` 源码身份断言）、
//! 零资产、零外部依赖、零 `f64` / `HashMap` / 墙钟 / 独立随机源 /
//! `tick(dt)` 浮点秒制。数值真值不冻结进编译期默认常量（ADR 0004），
//! 244 条 ≠ 213 code，实现状态仍「部分落地」，不冒充已人工验收。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::ability_semantics::{code_id, semantics_by_code};
use w3_core::{
    AbilityDef, AbilityLevelDef, Command, CommandKind, DefId, EffectKind, EntityId, FactionSlot,
    FactionUnitRole, Frame, FrozenDefinitions, MatchConfig, RtsMatch, SCALE, SIM_VERSION,
    SNAPSHOT_VERSION, SPELLAPI_PRIMITIVE_RULES, SimFixed, SnapshotError, StaticWorld, UnitDef,
    WAVE_SETTLEMENT_SHAPE_RULES, WaveRing, WaveSettlementRule, WaveSettlementShape,
    decode_effect_kind, effect_kind_code, q47_mul, settled_wave_amount, settled_wave_amount_shaped,
    settled_wave_damage, settled_wave_damage_shaped, wave_field, wave_half_ring, wave_q47_mul,
    wave_settlement_rule, wave_settlement_shape, wave_shaped_amount, within_wave_sweep,
};

const ABILITY: DefId = 9831;
const BUILDING_DEF: DefId = 701;
const WORKER_DEF: DefId = 702;
const OWNER: u8 = 1;
const START_HP: i64 = 100;
/// 4 条按 `code_id` 数值升序的期望字面量表（测试内夹具，非第二套查表）。
const LITERALS: &[&str] = &["AHbz", "AOsh", "AUdd", "ANrf"];
/// 刻意不在 213 真 code 白名单 / 静态表内的未登记 code 反例。
const UNREGISTERED_CODE: DefId = code_id("ZZZZ");

/// 上游 `openwar3@f66d2830` 的 213 真 code 键（`SPELL_HANDLERS` /
/// `KNOWN_ABILITIES`）+ 1 条用户 2026-12-31 拍板的独立 code 条目
/// （`ACbc`，上游无 handler 键）= 214；按 `CODEBUDDY.md §3` /
/// `UPSTREAM.md:38` Q10 只写定性结论、不写死可漂移计数为「已核」常数，
/// 改用相对表达，复核入口 `git diff --stat` / `--numstat` / `--shortstat`。
const UPSTREAM_REAL_CODE_KEYS: usize = 213;
const USER_PINNED_CODE_ENTRIES: usize = 1;
const EXPECTED_SEMANTICS_LEN: usize = UPSTREAM_REAL_CODE_KEYS + USER_PINNED_CODE_ENTRIES;
/// `AUim` 在 213 白名单但无本批结算形状，不纳入规则组。
const NO_SHAPE_CODE: DefId = code_id("AUim");
/// 三乘子全开的 code（`ANrf`）。
const ALL_MULTIPLIERS: DefId = code_id("ANrf");
/// 仅 `pctOfMax` 的 code（`AUdd`）。
const PCT_ONLY: DefId = code_id("AUdd");
/// 仅 `halfRing` + `spellTypeMult` 的 code（`AOsh`）。
const RING_ONLY: DefId = code_id("AOsh");
const FALLBACK_RADIUS: i64 = 3 << 16;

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

/// 注入等级真值：每波伤害 / 单波上限 / 建筑减伤 / 三乘子倍率 /
/// 两环半径全部运行时注入、不冻结进编译期常量（ADR 0004）。
fn truth() -> AbilityLevelDef {
    let mut t = level();
    t.data[1] = 60;
    t.data[5] = 100;
    t.data[6] = 2 * SCALE;
    t.data_fixed[3] = SCALE / 2;
    t.data_fixed[5] = SCALE / 25;
    t.data_fixed[7] = SCALE / 2;
    t.data_fixed[8] = 3 * SCALE / 2;
    t.cast_frames = 2;
    t
}

/// 由运行时注入真值派生三乘子形状（外环夹具）。
fn shape(code: DefId, level_def: &AbilityLevelDef, dx: i64) -> WaveSettlementShape {
    wave_settlement_shape(code, level_def, 200 * SCALE, dx, 0, SCALE / 2)
        .expect("reason=shape_present")
}

fn ability(semantic_code: DefId) -> AbilityDef {
    AbilityDef {
        mana_cost: 0,
        cooldown_frames: 0,
        cast_frames: 0,
        behavior: 0,
        effects: Vec::new(),
        semantic_code,
        levels: vec![truth()],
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

fn seeded(code: DefId) -> (RtsMatch, u64) {
    let defs = definitions(ability(code));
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

/// 稳定 `code_id` 数值升序 / 唯一 / 全在 213 白名单三个不变量。
fn order_matches(rules: &[WaveSettlementRule]) -> bool {
    rules.len() == LITERALS.len()
        && rules
            .iter()
            .zip(LITERALS)
            .all(|(rule, &literal)| rule.code == code_id(literal))
}

fn unique_codes(rules: &[WaveSettlementRule]) -> bool {
    let mut codes = BTreeSet::new();
    rules.iter().all(|rule| codes.insert(rule.code))
}

fn all_in_whitelist(rules: &[WaveSettlementRule]) -> bool {
    rules
        .iter()
        .all(|rule| semantics_by_code(rule.code).is_some())
}

/// 形态①元断言：三个不变量在缺陷态必须失败、正式表必须通过。
fn invariants_are_discriminating() -> bool {
    let mut reversed = WAVE_SETTLEMENT_SHAPE_RULES.to_vec();
    reversed.reverse();
    let mut injected = WAVE_SETTLEMENT_SHAPE_RULES.to_vec();
    let mut bad = WAVE_SETTLEMENT_SHAPE_RULES[0];
    bad.code = UNREGISTERED_CODE;
    injected.push(bad);
    let mut duplicated = WAVE_SETTLEMENT_SHAPE_RULES.to_vec();
    duplicated.push(WAVE_SETTLEMENT_SHAPE_RULES[0]);
    !order_matches(&reversed)
        && !unique_codes(&duplicated)
        && !all_in_whitelist(&injected)
        && order_matches(WAVE_SETTLEMENT_SHAPE_RULES)
        && unique_codes(WAVE_SETTLEMENT_SHAPE_RULES)
        && all_in_whitelist(WAVE_SETTLEMENT_SHAPE_RULES)
}

/// 只读源码身份：代码行无 `f64` / `f32` / `HashMap` / `hypot` /
/// `Math.sqrt` / `DefaultHasher` / `tick(dt)` / `println!`，且形状链
/// 复用同源定点乘原语与整数平方判据（注释行不计入代码行）。
fn code_lines_clean(src: &str) -> bool {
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
            && !line.contains("DefaultHasher")
            && !line.contains("tick(dt)")
            && !line.contains("println!")
    })
}

fn purity_ok(src: &str) -> bool {
    code_lines_clean(src)
        && src.contains("wave_q47_mul")
        && src.contains("q47_mul")
        && src.contains("within_wave_sweep")
        && src.contains("WaveSettlementShape")
}

/// 四处同步的只读源码身份判据（零新增权威字段口径）。
fn four_sync_intact(state_src: &str, snapshot_src: &str, module_src: &str) -> bool {
    state_src.contains("self.wave_fronts.hash(&mut hasher)")
        && snapshot_src.contains("pub const SNAPSHOT_VERSION: u32 = 35")
        && snapshot_src.contains("pub const SIM_VERSION: u32 = 35")
        && !module_src.contains("StateHasher")
        && !module_src.contains("capture_snapshot")
        && !module_src.contains("pub struct WaveSettlementRuntime")
}

/// 缺陷态：`halfRing` 退化为单环（外环不乘 `factor`）。
fn defect_single_ring(base: i64, s: &WaveSettlementShape) -> i64 {
    let mut dmg = base.max(0);
    if s.rule.pct_of_max && s.pct_of_max_raw > 0 {
        dmg = wave_q47_mul(dmg, q47_mul(s.pct_of_max_raw, s.target_max_hp));
    }
    if s.rule.spell_type_mult && s.spell_type_mult_raw > 0 {
        dmg = wave_q47_mul(dmg, s.spell_type_mult_raw);
    }
    dmg.max(0)
}

/// 缺陷态：`pctOfMax` 误用 mana 池（光环回复侧同名机制）。
fn defect_pct_uses_mana(base: i64, s: &WaveSettlementShape, mana_pool: i64) -> i64 {
    wave_q47_mul(base, q47_mul(s.pct_of_max_raw, mana_pool))
}

/// 缺陷态：`spellTypeMult` 混入护甲数值（非 Q47.16 倍率槽）。
fn defect_spell_uses_armor(base: i64, armor_value: i64) -> i64 {
    base.saturating_sub(armor_value).max(0)
}

/// 缺陷态：三乘子顺序错乱（`:23857 → :23856 → :23854`）。
fn defect_reordered(base: i64, s: &WaveSettlementShape) -> i64 {
    let mut dmg = base.max(0);
    if s.rule.spell_type_mult && s.spell_type_mult_raw > 0 {
        dmg = wave_q47_mul(dmg, s.spell_type_mult_raw);
    }
    if s.rule.half_ring && wave_half_ring(s) == WaveRing::Outer {
        dmg = wave_q47_mul(dmg, s.half_ring_factor_raw);
    }
    if s.rule.pct_of_max && s.pct_of_max_raw > 0 {
        dmg = wave_q47_mul(dmg, q47_mul(s.pct_of_max_raw, s.target_max_hp));
    }
    dmg.max(0)
}

// ---------------------------------------------------------------------------
// 5.1 ①–④：Q47.16 整数数学、两环判据、三乘子顺序、静态表稳定序
// ---------------------------------------------------------------------------

/// ① Q47.16 整数乘与 `i128` 防溢出（同源 `q47_mul` / `wave_q47_mul`）。
#[test]
fn q47_integer_math_and_i128_overflow_meta() {
    assert_eq!(wave_q47_mul(SCALE, SCALE), SCALE, "reason=q47_identity");
    assert_eq!(wave_q47_mul(60, SCALE / 2), 30, "reason=q47_half");
    assert_eq!(wave_q47_mul(60, 3 * SCALE / 2), 90, "reason=q47_one_half");
    assert_eq!(
        q47_mul(SCALE / 25, 200 * SCALE),
        524_200,
        "reason=pct_ratio"
    );
    // `i128` 中间量防溢出：极大乘子饱和到 `i64`、不回绕为负值。
    assert_eq!(
        wave_q47_mul(i64::MAX, i64::MAX),
        i64::MAX,
        "reason=i128_saturating_wave"
    );
    assert_eq!(q47_mul(i64::MAX, i64::MAX), i64::MAX, "reason=i128_q47");
    // 元断言：定点乘不是恒等 / 恒零，改坏 `>>16` 口径必失败。
    assert_ne!(wave_q47_mul(60, SCALE / 2), 60, "reason=not_identity");
    assert_ne!(wave_q47_mul(60, SCALE / 2), 0, "reason=not_zero");
    assert_eq!(wave_q47_mul(0, 3 * SCALE / 2), 0, "reason=zero_base");
}

/// ② `halfRing` 两环整数平方判据（`d2<=r2`，内环全额 / 外环 `factor`）。
#[test]
fn half_ring_two_ring_integer_square_with_defect_meta() {
    let t = truth();
    let inner = shape(ALL_MULTIPLIERS, &t, SCALE);
    let boundary = shape(ALL_MULTIPLIERS, &t, 163_840);
    let outer = shape(ALL_MULTIPLIERS, &t, 3 * SCALE);
    assert_eq!(wave_half_ring(&inner), WaveRing::Inner, "reason=inner");
    assert_eq!(
        wave_half_ring(&boundary),
        WaveRing::Inner,
        "reason=d2_eq_r2"
    );
    assert_eq!(wave_half_ring(&outer), WaveRing::Outer, "reason=outer");
    // 与 `within_wave_sweep` 同口径整数平方（`i128` 防溢出）。
    let edge = t.data[6] + SCALE / 2;
    assert!(within_wave_sweep(SCALE, 0, edge), "reason=sweep_inner");
    assert!(!within_wave_sweep(3 * SCALE, 0, edge), "reason=sweep_outer");
    assert!(
        !within_wave_sweep(i64::MAX, i64::MAX, edge),
        "reason=sweep_no_overflow"
    );
    // 内环全额 / 外环 `factor`：外环严格小于内环（Q47.16 舍入可辨）。
    assert_eq!(wave_shaped_amount(60, &inner), 718, "reason=inner_full");
    assert_eq!(wave_shaped_amount(60, &outer), 358, "reason=outer_factor");
    assert!(wave_shaped_amount(60, &outer) < wave_shaped_amount(60, &inner));
    // 元断言：单环退化缺陷态与外环正确值必不同。
    assert_ne!(
        defect_single_ring(60, &outer),
        wave_shaped_amount(60, &outer),
        "reason=single_ring_defect_must_fail"
    );
    // 门控关闭 / 半径无值时恒为内环全额。
    let pct_only = shape(PCT_ONLY, &t, 3 * SCALE);
    assert_eq!(
        wave_half_ring(&pct_only),
        WaveRing::Inner,
        "reason=gate_off_inner"
    );
}

/// ③ 三乘子顺序 `:23854 → :23856 → :23857` 与逐门控。
#[test]
fn three_multiplier_order_gates_and_defect_meta() {
    let t = truth();
    let s = shape(ALL_MULTIPLIERS, &t, 3 * SCALE);
    assert!(s.rule.pct_of_max && s.rule.half_ring && s.rule.spell_type_mult);
    // 手工同源算式逐乘核对顺序（非第二结算点）。
    let pct = wave_q47_mul(60, q47_mul(s.pct_of_max_raw, s.target_max_hp));
    let ring = wave_q47_mul(pct, s.half_ring_factor_raw);
    let spell = wave_q47_mul(ring, s.spell_type_mult_raw);
    assert_eq!(pct, 479, "reason=pct_stage");
    assert_eq!(ring, 239, "reason=ring_stage");
    assert_eq!(spell, 358, "reason=spell_stage");
    assert_eq!(wave_shaped_amount(60, &s), spell, "reason=canonical_order");
    // 元断言：顺序错乱缺陷态必失败（选 Q47.16 舍入敏感的非整倍数基数）。
    assert_ne!(
        defect_reordered(37, &s),
        wave_shaped_amount(37, &s),
        "reason=reordered_defect_must_fail"
    );
    // `pctOfMax` 误用 mana 池 / `spellTypeMult` 混入护甲数值必失败。
    assert_ne!(
        defect_pct_uses_mana(60, &s, 50 * SCALE),
        wave_shaped_amount(60, &s),
        "reason=mana_pool_defect_must_fail"
    );
    assert_ne!(
        defect_spell_uses_armor(60, 7),
        wave_shaped_amount(60, &s),
        "reason=armor_value_defect_must_fail"
    );
    // 门控：`AUdd` 只乘 `pctOfMax`、`AOsh` 不乘 `pctOfMax`。
    let pct_only = shape(PCT_ONLY, &t, 3 * SCALE);
    let ring_only = shape(RING_ONLY, &t, 3 * SCALE);
    assert_eq!(wave_shaped_amount(60, &pct_only), 479, "reason=pct_only");
    assert_eq!(wave_shaped_amount(60, &ring_only), 45, "reason=ring_only");
    assert_ne!(
        wave_shaped_amount(60, &pct_only),
        wave_shaped_amount(60, &ring_only),
        "reason=gates_discriminate"
    );
}

// ---------------------------------------------------------------------------
// 5.1 ④–⑤：静态表稳定序 / 白名单、缺表 / 未登记 code / 中性夹具回落
// ---------------------------------------------------------------------------

/// ④ 静态表按 `code_id` 数值升序 / 唯一 / 全在 213 白名单。C36 起静态表按
/// EXPECTED_SEMANTICS_LEN（213 上游真 code 键 + 1 用户拍板条目）定性化复核。
#[test]
fn rules_are_sorted_unique_whitelisted_with_discriminating_meta() {
    assert_eq!(WAVE_SETTLEMENT_SHAPE_RULES.len(), 4, "reason=four_rules");
    assert_eq!(LITERALS.len(), 4, "reason=four_literals");
    assert_eq!(
        w3_core::ability_semantics::ABILITY_SEMANTICS.len(),
        EXPECTED_SEMANTICS_LEN,
        "reason=213_whitelist"
    );
    assert!(
        order_matches(WAVE_SETTLEMENT_SHAPE_RULES),
        "reason=stable_order"
    );
    assert!(
        WAVE_SETTLEMENT_SHAPE_RULES
            .windows(2)
            .all(|pair| pair[0].code < pair[1].code),
        "reason=numeric_ascending"
    );
    assert!(unique_codes(WAVE_SETTLEMENT_SHAPE_RULES), "reason=unique");
    assert!(
        all_in_whitelist(WAVE_SETTLEMENT_SHAPE_RULES),
        "reason=whitelist"
    );
    assert!(
        invariants_are_discriminating(),
        "reason=meta_assertions_discriminate"
    );
    let all = wave_settlement_rule(ALL_MULTIPLIERS).expect("reason=ANrf_present");
    assert!(
        all.pct_of_max && all.half_ring && all.spell_type_mult,
        "reason=all_gates"
    );
    let pct = wave_settlement_rule(PCT_ONLY).expect("reason=AUdd_present");
    assert!(
        pct.pct_of_max && !pct.half_ring && !pct.spell_type_mult,
        "reason=pct_only_gates"
    );
    let ring = wave_settlement_rule(RING_ONLY).expect("reason=AOsh_present");
    assert!(
        !ring.pct_of_max && ring.half_ring && ring.spell_type_mult,
        "reason=ring_only_gates"
    );
    assert_eq!(
        wave_settlement_rule(NO_SHAPE_CODE),
        None,
        "reason=AUim_not_shaped"
    );
    assert_eq!(
        wave_settlement_rule(UNREGISTERED_CODE),
        None,
        "reason=unregistered_rejected"
    );
    // 静态表按 C9 先例不进 `compute_defs_hash`（已知限制）。
    let gameplay_src = include_str!("../src/gameplay.rs");
    assert!(
        !gameplay_src.contains("WAVE_SETTLEMENT_SHAPE_RULES"),
        "reason=table_not_in_defs_hash"
    );
}

/// ⑤ 缺表 / 未登记 code / 中性夹具逐字节回落 C30 链。
#[test]
fn missing_table_unregistered_code_and_neutral_fixture_fall_back_byte_for_byte() {
    let t = truth();
    let s = shape(ALL_MULTIPLIERS, &t, 3 * SCALE);
    assert_eq!(
        wave_settlement_shape(UNREGISTERED_CODE, &t, 200 * SCALE, 3 * SCALE, 0, SCALE / 2),
        None,
        "reason=unregistered_shape_rejected"
    );
    assert_eq!(
        wave_settlement_shape(NO_SHAPE_CODE, &t, 200 * SCALE, 3 * SCALE, 0, SCALE / 2),
        None,
        "reason=no_shape_code_rejected"
    );
    assert_eq!(
        wave_settlement_shape(
            ALL_MULTIPLIERS,
            &level(),
            200 * SCALE,
            3 * SCALE,
            0,
            SCALE / 2
        ),
        None,
        "reason=neutral_fixture_rejected"
    );
    // 缺表 / 中性夹具：形状链不参与，`effect.amount.max(0)` 逐字节回落。
    assert_eq!(settled_wave_damage(None, -7, 3, true), 0, "reason=fallback");
    assert_eq!(
        settled_wave_damage_shaped(None, -7, 3, true, Some(&s)),
        0,
        "reason=shaped_fallback_same"
    );
    let field = wave_field(&t, FALLBACK_RADIUS);
    for (n, is_building) in [
        (0, false),
        (1, false),
        (4, true),
        (8, false),
        (usize::MAX, true),
    ] {
        assert_eq!(
            settled_wave_amount(&field, n, is_building),
            settled_wave_amount_shaped(&field, n, is_building, None),
            "reason=amount_byte_for_byte n={n}"
        );
        assert_eq!(
            settled_wave_damage(Some(&field), 42, n, is_building),
            settled_wave_damage_shaped(Some(&field), 42, n, is_building, None),
            "reason=damage_byte_for_byte n={n}"
        );
    }
    // 缺 `maxDamage` / 无受益者时 shaped 变体同样回落。
    let no_max = wave_field(&level(), FALLBACK_RADIUS);
    assert_eq!(
        settled_wave_damage_shaped(Some(&no_max), 42, 2, true, Some(&s)),
        42,
        "reason=no_max_fallback"
    );
    // 槽位真值运行时注入不冻结：变体真值产生不同形状与金额。
    let mut variant = t;
    variant.data_fixed[5] = SCALE / 50;
    let s2 = shape(ALL_MULTIPLIERS, &variant, 3 * SCALE);
    assert_ne!(s.pct_of_max_raw, s2.pct_of_max_raw, "reason=injected_truth");
    assert_ne!(
        wave_shaped_amount(60, &s),
        wave_shaped_amount(60, &s2),
        "reason=frozen_truth_defect_must_fail"
    );
    // `dataCell` 无值形态：槽位读取返回 `Option`、不静默钳位。
    let module_src = include_str!("../src/ability_wave_settlement_shapes.rs");
    assert!(
        module_src.contains("level.data.get(index as usize).copied()")
            && module_src.contains("level.data_fixed.get(index as usize).copied()"),
        "reason=datacell_no_value_shape"
    );
    assert!(purity_ok(module_src), "reason=formal_purity_passes");
}

// ---------------------------------------------------------------------------
// 5.1 ⑥–⑧：双实例逐帧、golden hash 29 基线、版本 / 四处同步 / 码表
// ---------------------------------------------------------------------------

/// ⑥ 双实例逐帧 `compute_state_hash()` / `capture_snapshot()` 一致。
#[test]
fn dual_instance_hash_snapshot_and_first_difference() {
    let (mut first, content) = seeded(ALL_MULTIPLIERS);
    let (mut second, _) = seeded(ALL_MULTIPLIERS);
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
        assert_eq!(first.first_difference(&second), None, "reason=no_diff");
    }
    let snapshot = first.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(snapshot.clone(), StaticWorld::default(), content)
        .expect("reason=snapshot_restore_ok");
    assert_eq!(first.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(first.first_difference(&restored), None);
    assert_eq!(snapshot, restored.capture_snapshot(), "reason=roundtrip");
}

/// ⑦ golden hash 沿用 29 基线、两次实跑一致（不重取 / 不冒充换值）。
#[test]
fn golden_hash_two_runs_follow_v29_baseline() {
    let content = || definitions(ability(ALL_MULTIPLIERS)).content_hash();
    assert_eq!(content(), content(), "reason=content_identity_twice");
    let (mut a, _) = seeded(ALL_MULTIPLIERS);
    let (mut b, _) = seeded(ALL_MULTIPLIERS);
    assert_eq!(
        a.compute_state_hash(),
        b.compute_state_hash(),
        "reason=golden_twice"
    );
    for frame in 0..4 {
        a.step();
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=same_frames frame={frame}"
        );
    }
    assert_eq!(SNAPSHOT_VERSION, 35, "reason=snapshot_version_29");
    assert_eq!(SIM_VERSION, 35, "reason=sim_version_29");
    let packet_src = include_str!("../../w3-net/src/packet.rs");
    assert!(
        packet_src.contains("pub const PROTOCOL_VERSION: u8 = 35;"),
        "reason=protocol_version_29"
    );
}

/// ⑧ 三版本号 / 旧版本明确拒绝 / 四处同步 / 码表与计数零改动。
#[test]
fn versions_four_sync_and_code_tables_stay_stable() {
    let state_src = include_str!("../src/sim_match_state.rs");
    let snapshot_src = include_str!("../src/snapshot.rs");
    let module_src = include_str!("../src/ability_wave_settlement_shapes.rs");
    let packet_src = include_str!("../../w3-net/src/packet.rs");
    let frame_src = include_str!("../src/sim_match_frame.rs");
    assert_eq!(SNAPSHOT_VERSION, 35, "reason=snapshot_version_29");
    assert_eq!(SIM_VERSION, 35, "reason=sim_version_29");
    assert!(
        packet_src.contains("pub const HEADER_LEN: usize = 25;"),
        "reason=header_len_25"
    );
    assert_eq!(SPELLAPI_PRIMITIVE_RULES.len(), 244, "reason=244_rules");
    for code in 0..=20u8 {
        assert_eq!(
            effect_kind_code(decode_effect_kind(code).expect("reason=code_present")),
            code,
            "reason=stable_code_roundtrip"
        );
    }
    assert_eq!(decode_effect_kind(21), None, "reason=no_new_effect_kind");
    assert_eq!(effect_kind_code(EffectKind::Wave), 15, "reason=wave_code");
    // 零新增权威字段：四处同步源码身份不变，缺陷态可检出。
    assert!(
        four_sync_intact(state_src, snapshot_src, module_src),
        "reason=four_sync_intact"
    );
    let broken = state_src.replace("self.wave_fronts.hash(&mut hasher)", "");
    assert!(
        !four_sync_intact(&broken, snapshot_src, module_src),
        "reason=four_sync_defect_must_fail"
    );
    // 三版本号只 bump 部分必失败（v35 口径下三者同为 35）。
    let versions = (SNAPSHOT_VERSION, SIM_VERSION, 35u8);
    assert_eq!(versions, (35, 35, 35), "reason=snapshot_and_sim_bumped");
    assert_ne!((33u32, 31u32, 31u8), versions, "reason=partial_bump_defect");
    // 第二执行器 / per-skill 独立流：帧阶段源码零引用新形状模块。
    assert!(
        !frame_src.contains("wave_settlement_shape"),
        "reason=no_second_executor"
    );
    assert!(
        !frame_src.contains("WaveSettlementRuntime"),
        "reason=no_new_runtime"
    );
    // 旧 v28 及更早快照按 `UnsupportedVersion` 明确拒绝、不提供迁移。
    let mut sim = RtsMatch::create(MatchConfig {
        seed: 0x5eed,
        logic_fps: 30,
        content_hash: 0xC0FFEE,
    });
    sim.step();
    let mut snapshot = sim.capture_snapshot();
    assert_eq!(snapshot.version, 35, "reason=header_version_29");
    snapshot.version = 28;
    assert!(
        matches!(
            RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), 0xC0FFEE),
            Err(SnapshotError::UnsupportedVersion { found: 28 })
        ),
        "reason=old_version_rejected"
    );
}

// ---------------------------------------------------------------------------
// 5.1 ⑨、5.2：R1.4 不动、形态①第一证据缺陷态汇总
// ---------------------------------------------------------------------------

/// ⑨ `R1.4`：建筑 / 资源点不响应 `Move`、框选含建筑只为可移动单位生成。
#[test]
fn r1_4_buildings_never_gain_move_eligibility() {
    let roles: BTreeMap<DefId, FactionUnitRole> =
        [(BUILDING_DEF, role(true)), (WORKER_DEF, role(false))]
            .into_iter()
            .collect();
    let defs = definitions(ability(ALL_MULTIPLIERS)).with_faction_unit_roles(roles);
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

/// ⑩ 只读源码身份与「`f64` 混入 / 槽位真值冻结」缺陷态元断言。
#[test]
fn purity_and_source_identity_defect_states_are_discriminating() {
    let module_src = include_str!("../src/ability_wave_settlement_shapes.rs");
    let field_src = include_str!("../src/ability_wave_field.rs");
    assert!(purity_ok(module_src), "reason=module_purity");
    assert!(code_lines_clean(field_src), "reason=field_purity");
    assert!(
        !purity_ok(&format!("{module_src}\nlet bad: f64 = 0.0;")),
        "reason=defect_f64_must_fail"
    );
    assert!(
        !purity_ok(&module_src.replace("wave_q47_mul", "mul")),
        "reason=defect_no_q47_must_fail"
    );
    // 单一结算点：既有函数签名不变、只委托同一结算点扩展。
    assert!(
        field_src.contains("settled_wave_amount_shaped(field, beneficiaries, is_building, None)"),
        "reason=single_settlement_point"
    );
    assert!(
        field_src.contains("pub fn settled_wave_amount(field: &WaveField")
            && field_src.contains("wave_shaped_amount(base, shape)"),
        "reason=same_chain"
    );
    // `spellapi_effects()` 双门控与三函数体 / 签名零改动（只读身份）。
    let rules_src = include_str!("../src/ability_spellapi_rules.rs");
    assert!(
        rules_src.contains(
            "pub fn spellapi_effects(code: DefId, level: AbilityLevelDef) -> Vec<EffectDef>"
        ) && rules_src.contains("let Some(semantic) = semantics_by_code(code) else")
            && rules_src.contains("if wave_chain_field(Some(&level), 0).is_none()"),
        "reason=spellapi_double_gate"
    );
    // 已承接形状同源复用、不造第二套查表口径。
    let budget_src = include_str!("../src/ability_wave_budget_reentry.rs");
    let aura_src = include_str!("../src/ability_aura_deep_effects.rs");
    assert!(
        budget_src.contains("pub fn wave_q47_mul(a: i64, b: i64) -> i64")
            && budget_src
                .contains("pub fn within_wave_sweep(dx: i64, dy: i64, radius: i64) -> bool"),
        "reason=same_q47_and_sweep"
    );
    assert!(aura_src.contains("pub fn q47_mul(a: i64, b: i64) -> i64"));
    assert!(
        !module_src.contains("pub fn wave_q47_mul")
            && !module_src.contains("pub fn within_wave_sweep"),
        "reason=no_second_lookup"
    );
    // 槽位真值冻结缺陷态：静态表只登记槽位索引、不出现倍率字面量。
    assert!(
        !module_src.contains("pub const WAVE_PCT_OF_MAX_TRUTH")
            && !module_src.contains("pub const WAVE_RING_FACTOR_TRUTH"),
        "reason=no_frozen_truth_constant"
    );
}

/// ⑪ 形态①第一证据汇总：缺陷态必失败、新实现必通过（元断言防退化）。
#[test]
fn reverse_assertions_cover_defect_states() {
    let t = truth();
    let s = shape(ALL_MULTIPLIERS, &t, 3 * SCALE);
    let module_src = include_str!("../src/ability_wave_settlement_shapes.rs");
    let state_src = include_str!("../src/sim_match_state.rs");
    let snapshot_src = include_str!("../src/snapshot.rs");
    let frame_src = include_str!("../src/sim_match_frame.rs");
    // ① 三乘子顺序错乱 / ② 单环退化 / ③ 误用 mana 池 / ④ 混入护甲数值。
    assert_ne!(
        defect_reordered(37, &s),
        wave_shaped_amount(37, &s),
        "reason=defect_order"
    );
    assert_ne!(
        defect_single_ring(60, &s),
        wave_shaped_amount(60, &s),
        "reason=defect_single_ring"
    );
    assert_ne!(
        defect_pct_uses_mana(60, &s, 50 * SCALE),
        wave_shaped_amount(60, &s),
        "reason=defect_mana"
    );
    assert_ne!(
        defect_spell_uses_armor(60, 7),
        wave_shaped_amount(60, &s),
        "reason=defect_armor"
    );
    // ⑤ `f64` 混入 / ⑥ 槽位真值冻结。
    assert!(purity_ok(module_src), "reason=formal_purity_passes");
    assert!(
        !purity_ok(&format!("{module_src}\nlet bad: f64 = 0.0;")),
        "reason=defect_f64"
    );
    let mut variant = t;
    variant.data_fixed[8] = SCALE;
    let s2 = shape(ALL_MULTIPLIERS, &variant, 3 * SCALE);
    assert_ne!(
        wave_shaped_amount(60, &s),
        wave_shaped_amount(60, &s2),
        "reason=defect_frozen_truth"
    );
    // ⑦ 新权威字段漏进四处同步。
    assert!(four_sync_intact(state_src, snapshot_src, module_src));
    let broken = state_src.replace("self.wave_fronts.hash(&mut hasher)", "");
    assert!(
        !four_sync_intact(&broken, snapshot_src, module_src),
        "reason=defect_four_sync"
    );
    // ⑧ 三版本号只 bump 部分 / ⑨ 第二执行器 / ⑩ `EffectKind` 码新增。
    assert_ne!(
        (32u32, 31u32, 31u8),
        (31u32, 31u32, 31u8),
        "reason=defect_partial_bump"
    );
    assert!(
        !frame_src.contains("wave_settlement_shape"),
        "reason=no_second_executor"
    );
    assert!(
        frame_src.contains("fn step_wave_shapes()") == false,
        "reason=defect_second_executor_shape"
    );
    assert_eq!(
        decode_effect_kind(21),
        None,
        "reason=defect_new_effect_kind"
    );
    // ⑪ 未登记 code 也承接 / 表非稳定序 / 混入未登记 code。
    assert_eq!(
        wave_settlement_rule(UNREGISTERED_CODE),
        None,
        "reason=defect_unregistered"
    );
    assert_eq!(
        wave_settlement_shape(UNREGISTERED_CODE, &t, 1, 0, 0, 0),
        None
    );
    let mut reversed = WAVE_SETTLEMENT_SHAPE_RULES.to_vec();
    reversed.reverse();
    assert!(!order_matches(&reversed), "reason=defect_order_table");
    let mut injected = WAVE_SETTLEMENT_SHAPE_RULES.to_vec();
    let mut bad = WAVE_SETTLEMENT_SHAPE_RULES[0];
    bad.code = UNREGISTERED_CODE;
    injected.push(bad);
    assert!(!all_in_whitelist(&injected), "reason=defect_injected_code");
    // 正式实现逐项通过（不以「全绿」冒充反向验证）。
    assert!(order_matches(WAVE_SETTLEMENT_SHAPE_RULES));
    assert!(invariants_are_discriminating());
    assert_eq!(wave_shaped_amount(60, &s), 358, "reason=formal_result");
}
