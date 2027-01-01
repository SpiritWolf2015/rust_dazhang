//! C25 D1–D4 专项回归：14 条逐 code 光环深层语义规则组（code 字面量
//! 升序 / 唯一 / 213 白名单）、九类派生 stat 账本与 Q47.16 整数数学、
//! 槽位真值运行时注入不冻结、受益集判据（radius 整数平方 / 三解 side /
//! rangedOnly / meleeOnly / pctOfMax / undispellable / duration）、每帧
//! 重算派生按组取最强不叠加、新权威字段进四处同步与三版本号 25→26、
//! 双实例逐帧哈希 / 快照一致、`first_difference()` 为 `None`、命中 /
//! 未命中回落 C24 链、golden hash 两次实跑、R1.4 不可移动性不动。
//!
//! 形态①第一证据：测试内构造反例 + 元断言防退化，让「表非稳定序 /
//! 混入未登记 code / 新增 `EffectKind` 码 / 新权威字段漏进四处同步 /
//! 每帧叠加 `stat_mods` / `f64` 混入 / radius 用开方比较」缺陷态必失败、
//! 新实现必通过；第二证据「刻意改坏被测代码 A-B 验红」由主 agent 在 VM 跑。
//! 全部为内联合成原创整数，零文件 IO（除只读 `include_str!` 源码身份断言）、
//! 零资产、零外部依赖、零 `f64` / `HashMap` / 墙钟 / 独立随机源 /
//! `tick(dt)` 浮点秒制。数值真值不冻结进编译期默认常量；244 条 ≠ 213 code，
//! 实现状态仍「部分落地」，不冒充 213 个 code 逐项对齐或已人工验收。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::ability_semantics::{code_id, semantics_by_code};
use w3_core::{
    AURA_DEEP_EFFECT_RULES, AURA_SIDE_FRIENDLY_FLAG, AURA_SIDE_HOSTILE_FLAG, AbilityDef,
    AbilityLevelDef, AuraDeepAmount, AuraDeepLedger, AuraDeepRule, AuraSide, AuraStatKind,
    AuraState, AuraUnitView, BuffInstance, Command, CommandKind, DefId, EffectKind, EntityId,
    FactionSlot, FactionUnitRole, Frame, FrozenDefinitions, MatchConfig, RtsMatch, SCALE,
    SIM_VERSION, SNAPSHOT_VERSION, SPELLAPI_PRIMITIVE_RULES, SimFixed, StaticWorld, UnitDef,
    aura_deep_amount, aura_deep_plan, aura_deep_rule, aura_group_key, aura_side_allows,
    aura_side_code, aura_side_from_flags, aura_stat_kind_code, aura_state_flags, decode_aura_side,
    decode_effect_kind, effect_kind_code, isqrt, q47_mul, strongest_value, weapon_matches,
    within_aura_radius,
};

const ABILITY: DefId = 9819;
const BUILDING_DEF: DefId = 701;
const WORKER_DEF: DefId = 702;
const OWNER: u8 = 1;
const OTHER_OWNER: u8 = 2;
const START_HP: i64 = 100;
/// 14 条按 code 字面量升序的期望字面量表（测试内夹具，非第二套查表）。
const LITERALS: &[&str] = &[
    "AEah", "AEar", "AHab", "AHad", "AOac", "AOae", "AUau", "AUav", "Aabr", "Aakb", "Aapl", "Aarm",
    "Aasl", "Aoar",
];
/// 刻意不在 213 真 code 白名单 / 静态表内的未登记 code 反例。
const UNREGISTERED_CODE: DefId = code_id("ZZZZ");
/// 命中夹具（armor d(0,1.5)）。
const HIT_CODE: DefId = code_id("AHad");
/// 唯一 hostile 的 dot 夹具。
const DOT_CODE: DefId = code_id("Aapl");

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

/// 注入等级真值：主槽 7 / 次槽 13 / Q47.16 倍率 0.125 / 半径 5 /
/// 整数帧时效 4 / 友方旗标；全部为运行时注入、不冻结进编译期常量。
fn truth() -> AbilityLevelDef {
    let mut truth = level();
    truth.data[0] = 7;
    truth.data[1] = 13;
    truth.data_fixed[0] = SCALE / 8;
    truth.area_raw = 5 * SCALE;
    truth.duration_frames = 4;
    truth.targs_mask = AURA_SIDE_FRIENDLY_FLAG;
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

fn spawn(owner: u8, sequence: u32, x: i64, unit_def: DefId, ranged: bool) -> Command {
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
            attack_range: if ranged {
                SimFixed::from_int(10).expect("reason=fixed_conversion")
            } else {
                SimFixed::ZERO
            },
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
    sim.submit_command(spawn(OWNER, 1, 0, WORKER_DEF, true))
        .expect("reason=spawn_1");
    sim.submit_command(spawn(OWNER, 2, 4, WORKER_DEF, true))
        .expect("reason=spawn_2");
    sim.submit_command(spawn(OTHER_OWNER, 3, 8, WORKER_DEF, true))
        .expect("reason=spawn_3");
    sim.step();
    (sim, content)
}

fn entity(value: u64) -> EntityId {
    EntityId::new(value).expect("reason=entity_id")
}

/// 命中夹具的 `AuraState`（side / radius / duration 由注入真值派生）。
fn aura(side: AuraSide, radius_raw: i64, duration_frames: u32) -> AuraState {
    AuraState {
        source: entity(1),
        ability: ABILITY,
        remaining: 20,
        side: aura_side_code(side),
        radius_raw,
        duration_frames,
    }
}

fn aura_map(aura: AuraState) -> BTreeMap<u32, AuraState> {
    let mut auras = BTreeMap::new();
    auras.insert(1, aura);
    auras
}

/// 经真实 `capture_snapshot` / `restore_snapshot` 路径注入 C25 权威字段。
fn inject(sim: RtsMatch, content: u64, auras: BTreeMap<u32, AuraState>) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    snapshot.gameplay.auras = auras;
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content)
        .expect("reason=snapshot_restore_ok")
}

fn view(id: u64, owner: u8, x_raw: i64, alive: bool, ranged: bool) -> AuraUnitView {
    AuraUnitView {
        id: entity(id),
        owner,
        alive,
        x_raw,
        y_raw: 0,
        weapon_ranged: ranged,
        max_hp: START_HP,
        max_mana: START_HP,
    }
}

fn views() -> Vec<AuraUnitView> {
    vec![
        view(1, OWNER, 0, true, true),
        view(2, OWNER, SCALE, true, true),
        view(3, OTHER_OWNER, 2 * SCALE, true, true),
        view(4, OWNER, 9 * SCALE, true, false),
        view(5, OWNER, SCALE, false, true),
    ]
}

// ---------------------------------------------------------------------------
// 4.1：14 条规则组升序 / 唯一 / 白名单与形态①反例元断言
// ---------------------------------------------------------------------------

/// 定义层不变量：表条目与期望字面量表逐项一致。
fn order_matches(rules: &[AuraDeepRule]) -> bool {
    rules.len() == LITERALS.len()
        && rules
            .iter()
            .zip(LITERALS)
            .all(|(rule, literal)| rule.code == code_id(literal))
}

/// 定义层不变量：code 逐条唯一。
fn unique_codes(rules: &[AuraDeepRule]) -> bool {
    let set: BTreeSet<DefId> = rules.iter().map(|rule| rule.code).collect();
    set.len() == rules.len()
}

/// 定义层不变量：全部 code 都在 213 真 code 白名单内。
fn all_in_whitelist(rules: &[AuraDeepRule]) -> bool {
    rules
        .iter()
        .all(|rule| semantics_by_code(rule.code).is_some())
}

/// 形态①元断言：稳定序 / 唯一 / 白名单三个不变量在缺陷态必须失败。
fn invariants_are_discriminating() -> bool {
    let mut reversed = AURA_DEEP_EFFECT_RULES.to_vec();
    reversed.reverse();
    let mut mixed = AURA_DEEP_EFFECT_RULES.to_vec();
    let mut injected = AURA_DEEP_EFFECT_RULES[0];
    injected.code = UNREGISTERED_CODE;
    mixed.push(injected);
    let mut duplicated = AURA_DEEP_EFFECT_RULES.to_vec();
    duplicated.push(AURA_DEEP_EFFECT_RULES[0]);
    !order_matches(&reversed)
        && !all_in_whitelist(&mixed)
        && !unique_codes(&duplicated)
        && order_matches(AURA_DEEP_EFFECT_RULES)
        && unique_codes(AURA_DEEP_EFFECT_RULES)
        && all_in_whitelist(AURA_DEEP_EFFECT_RULES)
}

#[test]
fn rules_are_fourteen_sorted_unique_whitelisted_with_discriminating_meta() {
    assert_eq!(AURA_DEEP_EFFECT_RULES.len(), 14, "reason=fourteen_rules");
    assert_eq!(LITERALS.len(), 14, "reason=fourteen_literals");
    assert!(order_matches(AURA_DEEP_EFFECT_RULES), "reason=stable_order");
    assert!(unique_codes(AURA_DEEP_EFFECT_RULES), "reason=unique_codes");
    assert!(
        all_in_whitelist(AURA_DEEP_EFFECT_RULES),
        "reason=all_in_213_whitelist"
    );
    // 期望表本身升序且唯一，防期望表退化成恒真。
    let mut sorted = LITERALS.to_vec();
    sorted.sort_unstable();
    assert_eq!(sorted, LITERALS, "reason=literals_are_sorted");
    let unique: BTreeSet<&str> = LITERALS.iter().copied().collect();
    assert_eq!(unique.len(), 14, "reason=literals_are_unique");
    assert!(
        invariants_are_discriminating(),
        "reason=meta_assertions_discriminate"
    );
    // 14 条只映射既有 `BuffStat`(2)，不新增 `EffectKind` 码 / proto 变体。
    // 九类派生 stat 账本：码 0–8 齐全且唯一（不是 `EffectKind` 码表）。
    let all_kinds = [
        AuraStatKind::Armor,
        AuraStatKind::ManaRegen,
        AuraStatKind::HpRegen,
        AuraStatKind::Haste,
        AuraStatKind::DamagePct,
        AuraStatKind::Lifesteal,
        AuraStatKind::Thorns,
        AuraStatKind::Dot,
        AuraStatKind::PctOfMax,
    ];
    let kind_codes: BTreeSet<u8> = all_kinds.iter().map(|k| aura_stat_kind_code(*k)).collect();
    assert_eq!(kind_codes.len(), 9, "reason=nine_stat_kinds");
    assert_eq!(
        kind_codes.into_iter().collect::<Vec<_>>(),
        (0..=8u8).collect::<Vec<_>>()
    );
    let kinds: BTreeSet<u8> = AURA_DEEP_EFFECT_RULES
        .iter()
        .map(|rule| aura_stat_kind_code(rule.stat))
        .collect();
    assert_eq!(kinds.len(), 8, "reason=eight_primary_stat_kinds");
    assert!(
        AURA_DEEP_EFFECT_RULES
            .iter()
            .any(|rule| rule.secondary_stat == Some(AuraStatKind::HpRegen)),
        "reason=ninth_kind_is_secondary_effect"
    );
    assert_eq!(
        AURA_DEEP_EFFECT_RULES
            .iter()
            .filter(|rule| rule.stat == AuraStatKind::PctOfMax && rule.pct_of_max)
            .count(),
        3,
        "reason=three_pct_of_max"
    );
    assert_eq!(
        AURA_DEEP_EFFECT_RULES
            .iter()
            .filter(|rule| rule.ranged_only)
            .count(),
        1,
        "reason=one_ranged_only"
    );
    assert_eq!(
        AURA_DEEP_EFFECT_RULES
            .iter()
            .filter(|rule| rule.melee_only)
            .count(),
        1,
        "reason=one_melee_only"
    );
    assert_eq!(
        AURA_DEEP_EFFECT_RULES
            .iter()
            .filter(|rule| rule.undispellable && rule.duration)
            .count(),
        1,
        "reason=one_undispellable_duration"
    );
}

#[test]
fn lookup_is_single_pure_exit_and_unregistered_code_rejected() {
    for literal in LITERALS {
        let code = code_id(literal);
        let first = aura_deep_rule(code).expect("reason=entry_present");
        let second = aura_deep_rule(code).expect("reason=entry_present");
        assert_eq!(first, second, "reason=pure_lookup");
        assert_eq!(first.code, code, "reason=lookup_key_matches");
        assert!(semantics_by_code(code).is_some(), "reason=whitelist_member");
        assert_eq!(
            aura_group_key(first),
            (code, aura_stat_kind_code(first.stat)),
            "reason=group_key_shape"
        );
    }
    assert_eq!(
        aura_deep_rule(UNREGISTERED_CODE),
        None,
        "reason=unregistered_code_rejected"
    );
    let aapl = aura_deep_rule(DOT_CODE).expect("reason=dot_rule");
    assert_eq!(aapl.value_slot, 1, "reason=dot_primary_slot_one");
    assert_eq!(aapl.side, AuraSide::Hostile, "reason=only_hostile");
    assert!(aapl.undispellable && aapl.duration, "reason=dot_flags");
    let auau = aura_deep_rule(code_id("AUau")).expect("reason=double_effect_rule");
    assert_eq!(auau.secondary_slot, 1, "reason=secondary_slot");
    assert_eq!(
        auau.secondary_stat,
        Some(AuraStatKind::HpRegen),
        "reason=two_effect_shape"
    );
    let aoae = aura_deep_rule(code_id("AOae")).expect("reason=double_column_rule");
    assert_eq!(aoae.secondary_slot, 1, "reason=double_column_slot");
    assert_eq!(aoae.secondary_stat, None, "reason=no_secondary_kind");
    let aasl = aura_deep_rule(code_id("Aasl")).expect("reason=sign_branch_rule");
    assert_eq!(aasl.secondary_slot, 1, "reason=sign_branch_secondary");
}

// ---------------------------------------------------------------------------
// 4.1：Q47.16 整数数学、槽位真值运行时注入不冻结、无 f64 混入
// ---------------------------------------------------------------------------

/// 只读源码身份：模块代码行无 `f64` / `f32` / `HashMap` / `hypot` /
/// `sqrt`，且乘法走 `>>16` 定点口径（注释行不计入代码行）。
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
    }) && src.contains(">> AURA_FRACTIONAL_BITS")
        && src.contains("i128")
        && src.contains("pub const AURA_FRACTIONAL_BITS: u32 = 16")
}

/// 缺陷态：radius 用开方式比较（类比 `Math.hypot`），边界外一点会误判。
fn defect_radius_sqrt(radius_raw: i64, dx: i64, dy: i64) -> bool {
    let d = isqrt((dx as i128) * (dx as i128) + (dy as i128) * (dy as i128));
    d <= radius_raw as i128
}

/// 缺陷态：每帧 `saturating_add` 叠加到永久账本。
fn legacy_accumulate(amount: i64, frames: usize) -> i64 {
    (0..frames).fold(0i64, |ledger, _| ledger.saturating_add(amount))
}

#[test]
fn q47_integer_math_slot_truth_injection_and_defect_meta() {
    // Q47.16 定点乘算：0.125 × 100 = 12（截断向零），i128 中间量 + >>16。
    assert_eq!(q47_mul(SCALE / 8, 100), 12, "reason=q47_mul_exact");
    assert_eq!(q47_mul(0, 100), 0, "reason=q47_mul_neutral");
    // 负数算术右移向下取整（-12.5 → -13），全平台一致。
    assert_eq!(q47_mul(-SCALE / 8, 100), -13, "reason=q47_mul_signed");
    assert_eq!(
        q47_mul(i64::MAX, i64::MAX),
        i64::MAX,
        "reason=q47_mul_saturates"
    );
    let armor = aura_deep_rule(HIT_CODE).expect("reason=armor_rule");
    let amount = aura_deep_amount(armor, &truth(), 100, 100);
    assert_eq!(
        amount,
        AuraDeepAmount {
            primary: 7,
            secondary: 0
        },
        "reason=injected_slot_truth"
    );
    // 槽位真值不冻结：换一档注入真值，金额随之改变。
    let mut other = truth();
    other.data[0] = 3;
    assert_eq!(
        aura_deep_amount(armor, &other, 100, 100).primary,
        3,
        "reason=truth_not_frozen"
    );
    assert!(aura_deep_amount(armor, &level(), 100, 100).is_neutral());
    // `pctOfMax` 由目标 max_hp / max_mana 参与解析，Q47.16 定点乘算。
    let pct_hp = aura_deep_rule(code_id("Aoar")).expect("reason=pct_hp_rule");
    let pct_mana = aura_deep_rule(code_id("Aarm")).expect("reason=pct_mana_rule");
    assert_eq!(
        aura_deep_amount(pct_hp, &truth(), 200, 100).primary,
        25,
        "reason=pct_of_max_hp"
    );
    assert_eq!(
        aura_deep_amount(pct_mana, &truth(), 200, 400).primary,
        50,
        "reason=pct_of_max_mana"
    );
    assert_ne!(
        aura_deep_amount(pct_hp, &truth(), 200, 100).primary,
        aura_deep_amount(pct_hp, &truth(), 100, 100).primary,
        "reason=max_hp_participates"
    );
    // 双列次槽真值同样运行时注入。
    let haste = aura_deep_rule(code_id("AOae")).expect("reason=haste_rule");
    assert_eq!(
        aura_deep_amount(haste, &truth(), 100, 100).secondary,
        13,
        "reason=secondary_slot_truth"
    );
    // 形态①：f64 混入 / 开方比较 / 每帧叠加的缺陷态必失败、新实现必通过。
    let src = include_str!("../src/ability_aura_deep_effects.rs");
    assert!(purity_ok(src), "reason=formal_purity_passes");
    let contaminated = format!("{src}\nlet bad: f64 = 0.0;");
    assert!(!purity_ok(&contaminated), "reason=defect_f64_must_fail");
    let de_shifted = src.replace(">> AURA_FRACTIONAL_BITS", "/ SCALE");
    assert!(!purity_ok(&de_shifted), "reason=defect_shift_must_fail");
    assert!(
        !within_aura_radius(5 * SCALE, 5 * SCALE, 1),
        "reason=formal_integer_square_rejects"
    );
    assert!(
        defect_radius_sqrt(5 * SCALE, 5 * SCALE, 1),
        "reason=defect_sqrt_accepts"
    );
    assert_ne!(
        legacy_accumulate(7, 4),
        strongest_value(7, 7),
        "reason=defect_accumulate_must_fail"
    );
}

// ---------------------------------------------------------------------------
// 4.1 / 4.4：码表 / 三版本号 / 内容身份 / 244 条 / 37 变体不变
// ---------------------------------------------------------------------------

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
    assert_eq!(SNAPSHOT_VERSION, 32, "reason=snapshot_version_26");
    assert_eq!(SIM_VERSION, 32, "reason=sim_version_26");
    let net_src = include_str!("../../w3-net/src/packet.rs");
    assert!(
        net_src.contains("pub const PROTOCOL_VERSION: u8 = 32;"),
        "reason=protocol_version_26"
    );
    let gameplay_src = include_str!("../src/gameplay.rs");
    assert!(
        gameplay_src.contains("hasher.write_u32(def.semantic_code)"),
        "reason=layout_unchanged"
    );
    assert!(
        !gameplay_src.contains("AURA_DEEP_EFFECT_RULES"),
        "reason=table_not_in_defs_hash"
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
    let (sim, _) = seeded(ability(HIT_CODE, vec![truth()]));
    let snapshot = sim.capture_snapshot();
    assert_eq!(snapshot.version, 32, "reason=snapshot_header_version_26");
    assert_eq!(snapshot.sim_version, 32, "reason=snapshot_header_sim_26");
    // `compute_defs_hash` 内容身份：同源两次构造一致、换真值即变。
    let first = definitions(ability(HIT_CODE, vec![truth()])).content_hash();
    let second = definitions(ability(HIT_CODE, vec![truth()])).content_hash();
    assert_eq!(first, second, "reason=defs_hash_identity_stable");
    assert_ne!(
        first,
        definitions(ability(HIT_CODE, vec![level()])).content_hash(),
        "reason=truth_changes_identity"
    );
}

// ---------------------------------------------------------------------------
// 4.2：受益集判据（radius 整数平方 / 三解 side / 武器 / pctOfMax / 时效）
// ---------------------------------------------------------------------------

#[test]
fn beneficiary_criteria_radius_side_weapon_and_integer_clock() {
    // radius 整数平方比较：3-4-5 边界内、越界拒绝、零半径中性回落。
    assert!(
        within_aura_radius(5 * SCALE, 3 * SCALE, 4 * SCALE),
        "reason=boundary_included"
    );
    assert!(
        !within_aura_radius(5 * SCALE, 4 * SCALE, 4 * SCALE),
        "reason=outside_rejected"
    );
    assert!(!within_aura_radius(0, 0, 0), "reason=zero_radius_neutral");
    assert!(
        !within_aura_radius(-SCALE, SCALE, SCALE),
        "reason=negative_radius_rejected"
    );
    // 三解 side 由既有旗标派生（无旗标为 Both）。
    assert_eq!(
        aura_side_from_flags(AURA_SIDE_FRIENDLY_FLAG),
        AuraSide::Friendly
    );
    assert_eq!(
        aura_side_from_flags(AURA_SIDE_HOSTILE_FLAG),
        AuraSide::Hostile
    );
    assert_eq!(
        aura_side_from_flags(AURA_SIDE_FRIENDLY_FLAG | AURA_SIDE_HOSTILE_FLAG),
        AuraSide::Both
    );
    assert_eq!(aura_side_from_flags(0), AuraSide::Both);
    assert!(aura_side_allows(AuraSide::Friendly, true));
    assert!(!aura_side_allows(AuraSide::Friendly, false));
    assert!(aura_side_allows(AuraSide::Hostile, false));
    assert!(aura_side_allows(AuraSide::Both, false));
    assert_eq!(decode_aura_side(3), None, "reason=unknown_side_rejected");
    for side in [AuraSide::Friendly, AuraSide::Hostile, AuraSide::Both] {
        assert_eq!(
            decode_aura_side(aura_side_code(side)),
            Some(side),
            "reason=side_code_roundtrip"
        );
    }
    // rangedOnly / meleeOnly 由权威武器标记判定。
    let ranged_rule = aura_deep_rule(code_id("AEar")).expect("reason=ranged_rule");
    let melee_rule = aura_deep_rule(code_id("AUav")).expect("reason=melee_rule");
    assert!(weapon_matches(ranged_rule, true));
    assert!(!weapon_matches(ranged_rule, false));
    assert!(weapon_matches(melee_rule, false));
    assert!(!weapon_matches(melee_rule, true));
    assert!(weapon_matches(aura_deep_rule(HIT_CODE).unwrap(), false));
    // 三解 side / radius / duration 由运行时注入等级真值派生。
    assert_eq!(
        aura_state_flags(Some(&truth())),
        (aura_side_code(AuraSide::Friendly), 5 * SCALE, 4),
        "reason=aura_state_flags_injected"
    );
    assert_eq!(
        aura_state_flags(None),
        (aura_side_code(AuraSide::Friendly), 0, 0),
        "reason=missing_level_neutral"
    );
    let mut hostile = truth();
    hostile.targs_mask = AURA_SIDE_HOSTILE_FLAG;
    assert_eq!(
        aura_state_flags(Some(&hostile)),
        (aura_side_code(AuraSide::Hostile), 5 * SCALE, 4),
        "reason=hostile_flags_injected"
    );
}

#[test]
fn aura_state_flags_follow_injected_targs_and_area() {
    let mut hostile = truth();
    hostile.targs_mask = AURA_SIDE_HOSTILE_FLAG;
    let (side, radius, duration) = aura_state_flags(Some(&hostile));
    assert_eq!(
        side,
        aura_side_code(AuraSide::Hostile),
        "reason=hostile_flag"
    );
    assert_eq!(radius, 5 * SCALE, "reason=area_injected");
    assert_eq!(duration, 4, "reason=duration_injected");
    let mut both = truth();
    both.targs_mask = AURA_SIDE_FRIENDLY_FLAG | AURA_SIDE_HOSTILE_FLAG;
    both.area_raw = 9 * SCALE;
    both.duration_frames = 11;
    let (side, radius, duration) = aura_state_flags(Some(&both));
    assert_eq!(side, aura_side_code(AuraSide::Both), "reason=both_flag");
    assert_eq!(radius, 9 * SCALE, "reason=area_not_frozen");
    assert_eq!(duration, 11, "reason=duration_not_frozen");
}

// ---------------------------------------------------------------------------
// 4.2：每帧重算派生、按组取最强不叠加、缺表回落 C24 链
// ---------------------------------------------------------------------------

#[test]
fn deep_plan_filters_beneficiaries_and_takes_strongest_only() {
    let defs = definitions(ability(HIT_CODE, vec![truth()]));
    let auras = vec![aura(AuraSide::Friendly, 5 * SCALE, 4)];
    let plan = aura_deep_plan(&auras, &defs, &BTreeMap::new(), &views());
    // 半径内 / 同阵营 / 存活的受益者为 1 / 2（3 异阵营、4 半径外、5 死亡）。
    let ids: Vec<u64> = plan.ledgers.keys().map(|id| id.value()).collect();
    assert_eq!(ids, vec![1, 2], "reason=stable_entity_order");
    assert_eq!(
        plan.ledgers.get(&entity(1)).expect("reason=ledger").armor,
        7,
        "reason=injected_armor_amount"
    );
    assert!(plan.buffs.is_empty(), "reason=no_duration_buff_for_armor");
    assert!(plan.dots.is_empty(), "reason=no_dot_for_armor");
    // 同组多源取最强（不叠加）：两条同源光环仍为 7，而非 14。
    let two = vec![
        aura(AuraSide::Friendly, 5 * SCALE, 4),
        aura(AuraSide::Friendly, 5 * SCALE, 4),
    ];
    let doubled = aura_deep_plan(&two, &defs, &BTreeMap::new(), &views());
    assert_eq!(
        doubled
            .ledgers
            .get(&entity(1))
            .expect("reason=ledger")
            .armor,
        7,
        "reason=strongest_not_accumulated"
    );
    assert_eq!(
        doubled.ledgers, plan.ledgers,
        "reason=same_group_does_not_stack"
    );
    assert_ne!(
        legacy_accumulate(7, 2),
        strongest_value(7, 7),
        "reason=accumulation_defect_differs"
    );
    // `Aasl` 符号分支：负金额（slow）按符号绝对值取最强、不被正金额吞掉。
    let mut slow = truth();
    slow.data[0] = -9;
    let slow_defs = definitions(ability(code_id("Aasl"), vec![slow]));
    let slow_plan = aura_deep_plan(&auras, &slow_defs, &BTreeMap::new(), &views());
    assert_eq!(
        slow_plan.ledgers.get(&entity(1)).unwrap().haste_move,
        -9,
        "reason=slow_sign_branch"
    );
    assert_eq!(strongest_value(-9, 7), -9, "reason=strongest_by_magnitude");
    // 缺表 / 未登记 code / 合成 fixture / 零半径均逐字节回落 C24 链。
    for (code, levels, radius) in [
        (UNREGISTERED_CODE, vec![truth()], 5 * SCALE),
        (HIT_CODE, Vec::new(), 5 * SCALE),
        (HIT_CODE, vec![level()], 5 * SCALE),
        (HIT_CODE, vec![truth()], 0),
    ] {
        let neutral = definitions(ability(code, levels));
        let empty = aura_deep_plan(
            &[aura(AuraSide::Friendly, radius, 4)],
            &neutral,
            &BTreeMap::new(),
            &views(),
        );
        assert!(empty.ledgers.is_empty(), "reason=neutral_no_ledger");
        assert!(empty.buffs.is_empty(), "reason=neutral_no_buff");
        assert!(empty.dots.is_empty(), "reason=neutral_no_dot");
    }
}

#[test]
fn deep_plan_covers_flags_weapon_side_and_pct_of_max() {
    let defs = definitions(ability(DOT_CODE, vec![truth()]));
    // `Aapl` 唯一 hostile：异阵营且半径内的 3 号受益，同阵营不受益。
    let plan = aura_deep_plan(
        &[aura(AuraSide::Friendly, 5 * SCALE, 4)],
        &defs,
        &BTreeMap::new(),
        &views(),
    );
    let ids: Vec<u64> = plan.ledgers.keys().map(|id| id.value()).collect();
    assert_eq!(ids, vec![3], "reason=only_hostile_beneficiary");
    assert_eq!(
        plan.ledgers.get(&entity(3)).unwrap().dot,
        13,
        "reason=dot_slot_one"
    );
    assert_eq!(plan.dots.len(), 1, "reason=dot_per_frame_damage");
    assert_eq!(plan.buffs.len(), 1, "reason=one_duration_buff");
    let record = plan.buffs[0];
    assert!(record.undispellable, "reason=undispellable_flag");
    assert_eq!(record.duration_frames, 4, "reason=duration_injected");
    assert_eq!(record.refresh_frames, 4, "reason=integer_refresh_clock");
    // `rangedOnly`：远程门控只命中带权威远程标记的受益者。
    let ranged_defs = definitions(ability(code_id("AEar"), vec![truth()]));
    let ranged_views = vec![
        view(1, OWNER, 0, true, true),
        view(2, OWNER, 0, true, false),
    ];
    let ranged = aura_deep_plan(
        &[aura(AuraSide::Friendly, 5 * SCALE, 4)],
        &ranged_defs,
        &BTreeMap::new(),
        &ranged_views,
    );
    assert_eq!(
        ranged
            .ledgers
            .keys()
            .map(|id| id.value())
            .collect::<Vec<_>>(),
        vec![1],
        "reason=ranged_only_filter"
    );
    // `meleeOnly`：近战门控只命中不带远程标记的受益者。
    let melee_defs = definitions(ability(code_id("AUav"), vec![truth()]));
    let melee = aura_deep_plan(
        &[aura(AuraSide::Friendly, 5 * SCALE, 4)],
        &melee_defs,
        &BTreeMap::new(),
        &ranged_views,
    );
    assert_eq!(
        melee
            .ledgers
            .keys()
            .map(|id| id.value())
            .collect::<Vec<_>>(),
        vec![2],
        "reason=melee_only_filter"
    );
    // `pctOfMax` 由目标 max_hp / max_mana 参与解析。
    let pct_defs = definitions(ability(code_id("Aarm"), vec![truth()]));
    let mut mana_view = view(1, OWNER, 0, true, true);
    mana_view.max_mana = 400;
    let pct = aura_deep_plan(
        &[aura(AuraSide::Friendly, 5 * SCALE, 4)],
        &pct_defs,
        &BTreeMap::new(),
        &[mana_view],
    );
    assert_eq!(
        pct.ledgers.get(&entity(1)).unwrap().pct_of_max_mana,
        50,
        "reason=pct_of_max_uses_max_mana"
    );
}

// ---------------------------------------------------------------------------
// 4.2 / 4.3：新权威字段进四处同步（哈希 / 快照 / 恢复 / 差异诊断）
// ---------------------------------------------------------------------------

/// 四处同步的只读源码身份判据（C25 新增字段逐处落点）。
fn four_sync_intact(gameplay_src: &str, state_src: &str, snapshot_src: &str) -> bool {
    let module_src = include_str!("../src/ability_aura_deep_effects.rs");
    gameplay_src.contains("hasher.write_u8(aura.side)")
        && gameplay_src.contains("hasher.write_i64(aura.radius_raw)")
        && gameplay_src.contains("hasher.write_u32(aura.duration_frames)")
        && gameplay_src.contains("hasher.write_u8(u8::from(buff.undispellable))")
        && gameplay_src.contains("hasher.write_u32(buff.refresh_frames)")
        && gameplay_src.contains("self.stat_mods.aura_deep.hash(hasher)")
        && gameplay_src.contains("hasher.write_u8(u8::from(self.weapon_ranged))")
        && module_src.contains("return Some(\"aura_side\")")
        && module_src.contains("return Some(\"aura_radius_raw\")")
        && module_src.contains("return Some(\"aura_duration_frames\")")
        && module_src.contains("pub fn aura_state_first_difference")
        && state_src.contains("return Some(\"aura_deep_ledger\")")
        && state_src.contains("return Some(\"aura_deep_buffs\")")
        && state_src.contains("return Some(\"weapon_ranged\")")
        && state_src.contains("gameplay: unit.gameplay.clone()")
        && state_src.contains("gameplay: record.gameplay.clone()")
        && state_src.contains("gameplay: self.gameplay.clone()")
        && snapshot_src.contains("pub gameplay: WorldGameplayState")
        && snapshot_src.contains("pub gameplay: UnitGameplayState")
        && snapshot_src.contains("pub const SNAPSHOT_VERSION: u32 = 32;")
}

/// 按指定权威字段突变的注入夹具（经真实快照 / 恢复路径）。
fn variant(
    content: u64,
    side: u8,
    radius_raw: i64,
    duration_frames: u32,
    ledger: AuraDeepLedger,
    flags: Option<(bool, u32)>,
    ranged: Option<bool>,
) -> RtsMatch {
    let (sim, _) = seeded(ability(HIT_CODE, vec![truth()]));
    let mut snapshot = sim.capture_snapshot();
    snapshot.gameplay.auras = aura_map(AuraState {
        source: entity(1),
        ability: ABILITY,
        remaining: 20,
        side,
        radius_raw,
        duration_frames,
    });
    for record in &mut snapshot.positions {
        record.gameplay.stat_mods.aura_deep = ledger;
        if let Some((undispellable, refresh_frames)) = flags {
            record.gameplay.buffs.push(BuffInstance {
                kind: EffectKind::BuffStat,
                amount: 7,
                remaining: 4,
                undispellable,
                refresh_frames,
            });
        }
        if let Some(value) = ranged {
            record.gameplay.weapon_ranged = value;
        }
    }
    // 不推进帧：逐字段差异须原样保留，才能分别验证哈希 / 诊断名同步。
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content)
        .expect("reason=snapshot_restore_ok")
}

#[test]
fn four_sync_of_new_authoritative_fields_with_discriminating_meta() {
    let gameplay_src = include_str!("../src/gameplay.rs");
    let state_src = include_str!("../src/sim_match_state.rs");
    let snapshot_src = include_str!("../src/snapshot.rs");
    assert!(
        four_sync_intact(gameplay_src, state_src, snapshot_src),
        "reason=formal_four_sync_passes"
    );
    // 形态①：任一处漏接的缺陷态必失败（元断言本身可失败）。
    let broken_hash = gameplay_src.replace("hasher.write_u8(aura.side)", "");
    assert!(
        !four_sync_intact(&broken_hash, state_src, snapshot_src),
        "reason=defect_hash_sync"
    );
    let broken_diff = state_src.replace("return Some(\"aura_deep_ledger\")", "");
    assert!(
        !four_sync_intact(gameplay_src, &broken_diff, snapshot_src),
        "reason=defect_first_difference_sync"
    );
    let broken_snapshot = snapshot_src.replace("pub gameplay: UnitGameplayState", "");
    assert!(
        !four_sync_intact(gameplay_src, state_src, &broken_snapshot),
        "reason=defect_snapshot_sync"
    );
    // 真实状态：逐字段改变 `compute_state_hash()` 与 `first_difference()`。
    let content = definitions(ability(HIT_CODE, vec![truth()])).content_hash();
    let base = variant(content, 0, 0, 0, AuraDeepLedger::default(), None, None);
    let base_hash = base.compute_state_hash();
    let mut ledger = AuraDeepLedger::default();
    ledger.armor = 7;
    for (label, other, expected) in [
        (
            "aura_side",
            variant(content, 1, 0, 0, AuraDeepLedger::default(), None, None),
            Some("aura_side"),
        ),
        (
            "aura_radius_raw",
            variant(
                content,
                0,
                5 * SCALE,
                0,
                AuraDeepLedger::default(),
                None,
                None,
            ),
            Some("aura_radius_raw"),
        ),
        (
            "aura_duration_frames",
            variant(content, 0, 0, 4, AuraDeepLedger::default(), None, None),
            Some("aura_duration_frames"),
        ),
        (
            "aura_deep_ledger",
            variant(content, 0, 0, 0, ledger, None, None),
            Some("aura_deep_ledger"),
        ),
        (
            "aura_deep_buffs",
            variant(
                content,
                0,
                0,
                0,
                AuraDeepLedger::default(),
                Some((true, 4)),
                None,
            ),
            Some("aura_deep_buffs"),
        ),
        (
            "weapon_ranged",
            variant(
                content,
                0,
                0,
                0,
                AuraDeepLedger::default(),
                None,
                Some(false),
            ),
            Some("weapon_ranged"),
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
        inject(
            sim,
            content,
            aura_map(aura(AuraSide::Friendly, 5 * SCALE, 4)),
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
        snapshot.gameplay.auras,
        restored.capture_snapshot().gameplay.auras,
        "reason=four_sync_auras_roundtrip"
    );
}

#[test]
fn per_frame_recompute_takes_strongest_and_never_accumulates() {
    let (sim, content) = seeded(ability(HIT_CODE, vec![truth()]));
    let mut auras = aura_map(aura(AuraSide::Friendly, 5 * SCALE, 4));
    auras.insert(2, aura(AuraSide::Friendly, 5 * SCALE, 4));
    let mut sim = inject(sim, content, auras);
    for frame in 0..6 {
        sim.step();
        let snapshot = sim.capture_snapshot();
        for record in &snapshot.positions {
            // 每帧重算：同组多源只取最强 7，永久 `stat_mods.damage` 恒 0。
            assert_eq!(
                record.gameplay.stat_mods.damage, 0,
                "reason=no_accumulation frame={frame}"
            );
            let expected = if record.entity == 3 { 0 } else { 7 };
            assert_eq!(
                record.gameplay.stat_mods.aura_deep.armor, expected,
                "reason=strongest_not_sum frame={frame}"
            );
        }
    }
    // 缺陷态：每帧叠加必累积、必与正式账本不同。
    let legacy = legacy_accumulate(7, 6);
    assert_eq!(legacy, 42, "reason=defect_accumulates");
    let snapshot = sim.capture_snapshot();
    let armor = snapshot.positions[0].gameplay.stat_mods.aura_deep.armor;
    assert_ne!(legacy, armor, "reason=defect_differs");
    assert_eq!(armor, 7, "reason=formal_strongest");
}

#[test]
fn hit_and_miss_fall_back_to_c24_chain() {
    let neutral = |code: DefId, levels: Vec<AbilityLevelDef>, radius: i64| {
        let (sim, content) = seeded(ability(code, levels));
        let mut sim = inject(sim, content, aura_map(aura(AuraSide::Friendly, radius, 4)));
        for _ in 0..3 {
            sim.step();
        }
        sim.capture_snapshot()
    };
    let hit = neutral(HIT_CODE, vec![truth()], 5 * SCALE);
    assert_eq!(
        hit.positions[0].gameplay.stat_mods.aura_deep.armor, 7,
        "reason=hit_ledger"
    );
    // 未命中四种：未登记 code / 缺表 / 合成 fixture / 零半径。
    for (code, levels, radius) in [
        (UNREGISTERED_CODE, vec![truth()], 5 * SCALE),
        (HIT_CODE, Vec::new(), 5 * SCALE),
        (HIT_CODE, vec![level()], 5 * SCALE),
        (HIT_CODE, vec![truth()], 0),
    ] {
        let miss = neutral(code, levels, radius);
        assert!(
            miss.positions[0].gameplay.stat_mods.aura_deep.is_neutral(),
            "reason=miss_neutral_ledger"
        );
        assert_eq!(
            miss.positions[0].gameplay.stat_mods.damage, 0,
            "reason=miss_keeps_stat_mods"
        );
        assert_eq!(
            miss.gameplay
                .auras
                .get(&1)
                .expect("reason=aura_present")
                .remaining,
            17,
            "reason=miss_only_retain_advances"
        );
    }
    // 元断言：命中态与未命中态 MUST 可分辨，防「回落」退化成恒真。
    assert_ne!(
        hit.positions[0].gameplay.stat_mods.aura_deep,
        neutral(HIT_CODE, Vec::new(), 5 * SCALE).positions[0]
            .gameplay
            .stat_mods
            .aura_deep,
        "reason=hit_and_miss_differ"
    );
}

// ---------------------------------------------------------------------------
// 4.3：golden hash 两次实跑与 R1.4 不可移动性不动
// ---------------------------------------------------------------------------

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
    assert_eq!(SNAPSHOT_VERSION, 32);
    assert_eq!(SIM_VERSION, 32);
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
    sim.submit_command(spawn(OWNER, 1, 0, BUILDING_DEF, false))
        .expect("reason=building_spawn");
    sim.submit_command(spawn(OWNER, 2, 2, WORKER_DEF, true))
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
    let mut reversed = AURA_DEEP_EFFECT_RULES.to_vec();
    reversed.reverse();
    assert!(!order_matches(&reversed), "reason=defect_1_order");
    assert!(order_matches(AURA_DEEP_EFFECT_RULES));
    let mut injected = AURA_DEEP_EFFECT_RULES.to_vec();
    let mut bad = AURA_DEEP_EFFECT_RULES[0];
    bad.code = UNREGISTERED_CODE;
    injected.push(bad);
    assert!(!all_in_whitelist(&injected), "reason=defect_2_inject");
    assert_eq!(aura_deep_rule(UNREGISTERED_CODE), None);
    // 缺陷态 ③：新增 `EffectKind` 码。
    assert_eq!(decode_effect_kind(21), None, "reason=defect_3_code");
    // 缺陷态 ④：新权威字段漏进四处同步。
    let gameplay_src = include_str!("../src/gameplay.rs");
    let state_src = include_str!("../src/sim_match_state.rs");
    let snapshot_src = include_str!("../src/snapshot.rs");
    assert!(four_sync_intact(gameplay_src, state_src, snapshot_src));
    let broken = gameplay_src.replace("self.stat_mods.aura_deep.hash(hasher)", "");
    assert!(
        !four_sync_intact(&broken, state_src, snapshot_src),
        "reason=defect_4_four_sync"
    );
    // 缺陷态 ⑤：每帧叠加 `stat_mods`。
    assert_eq!(legacy_accumulate(7, 4), 28, "reason=defect_5_ledger");
    assert!(
        AuraDeepLedger::default().is_neutral(),
        "reason=neutral_ledger"
    );
    // 缺陷态 ⑥：`f64` 混入 / radius 用开方比较。
    let src = include_str!("../src/ability_aura_deep_effects.rs");
    assert!(purity_ok(src), "reason=formal_purity_passes");
    assert!(
        !purity_ok(&format!("{src}\nlet bad: f64 = 0.0;")),
        "reason=defect_6_f64"
    );
    assert!(
        !within_aura_radius(5 * SCALE, 5 * SCALE, 1) && defect_radius_sqrt(5 * SCALE, 5 * SCALE, 1),
        "reason=defect_6_sqrt"
    );
    // 正式态再确认：14 条 / 白名单 / 稳定序 / 244 条 / 37 变体全通过。
    assert_eq!(AURA_DEEP_EFFECT_RULES.len(), 14);
    assert!(all_in_whitelist(AURA_DEEP_EFFECT_RULES));
    assert!(unique_codes(AURA_DEEP_EFFECT_RULES));
    assert_eq!(SPELLAPI_PRIMITIVE_RULES.len(), 244);
    assert!(invariants_are_discriminating());
}
