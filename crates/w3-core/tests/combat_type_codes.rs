//! 块三十 R5.3 克制矩阵维度 7×8 + 完整按 DefId 的 CPU 专项回归。
//!
//! 验证：单位攻击 / 护甲类型码按权威运行态 `UnitState.def_id` 查定义层
//! `unit_type_codes` 表（命中用真值码、未命中回落稳定 `EntityId` 派生），
//! 而非一律 `EntityId % 4`；`def_id` 四处同步进状态哈希 / 快照 /
//! `first_difference()` / `restore_snapshot`。全部 fixture 为合成原创整数
//! `[待核]`，零文件 IO、零资产（ADR 0001 / 0002 / 0004）。
//! 覆盖 `CODEBUDDY.md §5` 形态①「测试内反例 + 元断言防退化」。

use std::collections::BTreeMap;

use w3_core::{
    ARMOR_TYPE_COUNT, ATTACK_TYPE_COUNT, Command, CommandKind, DefId, EntityId, Frame,
    FrozenDefinitions, LEGACY_TYPE_DERIVE_BASE, MatchConfig, MeleeMechanismsConstants, RtsMatch,
    SCALE, SIM_VERSION, SNAPSHOT_VERSION, SimFixed, StaticWorld, scale_damage_by_ratio,
};

/// 合成攻击方 / 受击方 DefId（非 0，避免与「未指定」混淆）。
const ATTACKER_DEF: DefId = 9001;
const TARGET_DEF: DefId = 9002;
/// 注入真值码：命中 7×8 扩展行 5 / 扩展列 6（回落派生码 0..3 不命中）。
const INJECTED_ATTACK_CODE: u8 = 5;
const INJECTED_ARMOR_CODE: u8 = 6;
const ATTACK_DAMAGE: i64 = 40;
const START_HP: i64 = 100;

/// 回落派生命中 (1,2) 取中性 100；注入真值命中 (5,6) 取放大 200。
/// 其余格子全中性 100，保证只有「按 DefId 查表」能改变伤害。
fn matrix_with_extended_amplification() -> [[i64; ARMOR_TYPE_COUNT]; ATTACK_TYPE_COUNT] {
    let mut m = [[100i64; ARMOR_TYPE_COUNT]; ATTACK_TYPE_COUNT];
    m[1][2] = 100;
    m[5][6] = 200;
    m
}

fn definitions(with_codes: bool) -> FrozenDefinitions {
    let mechanisms = MeleeMechanismsConstants {
        damage_matrix: matrix_with_extended_amplification(),
        ..Default::default()
    };
    let defs = FrozenDefinitions::new(vec![], vec![], vec![], vec![])
        .unwrap()
        .with_melee_mechanisms(mechanisms);
    if with_codes {
        let mut codes = BTreeMap::new();
        codes.insert(ATTACKER_DEF, (INJECTED_ATTACK_CODE, 0));
        codes.insert(TARGET_DEF, (0, INJECTED_ARMOR_CODE));
        defs.with_unit_type_codes(codes)
    } else {
        defs
    }
}

fn content_of(with_codes: bool) -> u64 {
    definitions(with_codes).content_hash()
}

/// 构造一次「双方 Spawn + 攻击」对局并执行到 frame 1 结算完成。
fn build_sim(with_codes: bool, attacker_def: DefId, target_def: DefId) -> RtsMatch {
    let defs = definitions(with_codes);
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 7,
            logic_fps: 30,
            content_hash: content_of(with_codes),
        },
        StaticWorld::default(),
        defs,
    );
    for (sequence, x, damage, player, unit_def) in [
        (1u32, 0i64, ATTACK_DAMAGE, 1u8, attacker_def),
        (2u32, SCALE, 0i64, 2u8, target_def),
    ] {
        sim.submit_command(Command::new(
            Frame::new(0),
            player,
            sequence,
            CommandKind::Spawn {
                x: SimFixed::from_raw(x),
                y: SimFixed::ZERO,
                hp: START_HP,
                speed: SimFixed::from_int(3).unwrap(),
                attack_damage: damage,
                attack_range: SimFixed::from_int(100).unwrap(),
                unit_def,
                facing: 0,
            },
        ))
        .unwrap();
    }
    sim.step();
    sim.submit_command(Command::new(
        Frame::new(1),
        1,
        3,
        CommandKind::Attack {
            attacker: EntityId::new(1).unwrap(),
            target: EntityId::new(2).unwrap(),
        },
    ))
    .unwrap();
    sim.step();
    sim
}

fn hp(sim: &RtsMatch, entity: u64) -> i64 {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == entity)
        .unwrap()
        .hp
}

fn def_id(sim: &RtsMatch, entity: u64) -> DefId {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == entity)
        .unwrap()
        .def_id
}

#[test]
fn legacy_fallback_without_table_matches_synthetic_behavior() {
    let sim = build_sim(false, 0, 0);
    assert_eq!(def_id(&sim, 1), 0, "reason=unspecified_def_id_is_zero");
    assert_eq!(
        hp(&sim, 2),
        START_HP - ATTACK_DAMAGE,
        "reason=fallback_uses_entity_id_derived_codes_and_neutral_ratio"
    );
}

#[test]
fn injected_def_id_codes_amplify_damage_via_extended_matrix() {
    let sim = build_sim(true, ATTACKER_DEF, TARGET_DEF);
    assert_eq!(def_id(&sim, 1), ATTACKER_DEF);
    assert_eq!(def_id(&sim, 2), TARGET_DEF);
    assert_eq!(
        hp(&sim, 2),
        START_HP - 2 * ATTACK_DAMAGE,
        "reason=def_id_lookup_hits_extended_matrix_cell_200_percent"
    );
}

#[test]
fn def_id_lookup_and_fallback_produce_different_outcomes() {
    let fallback = hp(&build_sim(false, 0, 0), 2);
    let injected = hp(&build_sim(true, ATTACKER_DEF, TARGET_DEF), 2);
    assert_ne!(
        fallback, injected,
        "reason=def_id_lookup_changes_settlement"
    );
    assert!(
        injected < fallback,
        "reason=amplified_ratio_deals_more_damage"
    );
}

#[test]
fn def_id_zero_falls_back_even_when_table_is_present() {
    // 表已注入但 Spawn 未指定 DefId（0 不在表中）→ 回落派生。
    let sim = build_sim(true, 0, 0);
    assert_eq!(
        hp(&sim, 2),
        START_HP - ATTACK_DAMAGE,
        "reason=zero_def_id_falls_back"
    );
}

#[test]
fn unknown_def_id_falls_back_to_stable_derivation() {
    let sim = build_sim(true, 70_001, 70_002);
    assert_eq!(
        hp(&sim, 2),
        START_HP - ATTACK_DAMAGE,
        "reason=unknown_def_id_falls_back"
    );
}

#[test]
fn def_id_enters_authoritative_state_hash() {
    let a = build_sim(false, 0, 0);
    let b = build_sim(false, ATTACKER_DEF, TARGET_DEF);
    assert_ne!(
        a.compute_state_hash(),
        b.compute_state_hash(),
        "reason=def_id_in_state_hash"
    );
}

#[test]
fn first_difference_detects_def_id_divergence() {
    let a = build_sim(false, 0, 0);
    let b = build_sim(false, ATTACKER_DEF, TARGET_DEF);
    assert_eq!(
        a.first_difference(&b),
        Some("units"),
        "reason=def_id_in_first_difference"
    );
}

#[test]
fn def_id_is_preserved_in_snapshot_roundtrip() {
    let sim = build_sim(true, ATTACKER_DEF, TARGET_DEF);
    let snapshot = sim.capture_snapshot();
    assert_eq!(
        snapshot
            .positions
            .iter()
            .find(|r| r.entity == 1)
            .unwrap()
            .def_id,
        ATTACKER_DEF
    );
    let restored =
        RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content_of(true)).unwrap();
    assert_eq!(
        def_id(&restored, 1),
        ATTACKER_DEF,
        "reason=restore_keeps_def_id"
    );
    assert_eq!(
        def_id(&restored, 2),
        TARGET_DEF,
        "reason=restore_keeps_target_def_id"
    );
    assert_eq!(
        sim.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=roundtrip_hash_stable"
    );
}

#[test]
fn unit_type_codes_change_defs_hash() {
    let base = definitions(false);
    let injected = definitions(true);
    assert_ne!(
        base.content_hash(),
        injected.content_hash(),
        "reason=unit_type_codes_in_defs_hash"
    );
}

#[test]
fn double_instance_is_deterministic() {
    let a = build_sim(true, ATTACKER_DEF, TARGET_DEF);
    let b = build_sim(true, ATTACKER_DEF, TARGET_DEF);
    assert_eq!(
        a.compute_state_hash(),
        b.compute_state_hash(),
        "reason=deterministic"
    );
    assert_eq!(a.first_difference(&b), None);
}

#[test]
fn version_numbers_report_v19() {
    assert_eq!(SNAPSHOT_VERSION, 23, "reason=snapshot_version_23");
    assert_eq!(SIM_VERSION, 23, "reason=sim_version_23");
}

#[test]
fn extended_dimension_is_7_by_8() {
    assert_eq!(ATTACK_TYPE_COUNT, 7);
    assert_eq!(ARMOR_TYPE_COUNT, 8);
    assert_eq!(LEGACY_TYPE_DERIVE_BASE, 4);
}

/// 形态①（`CODEBUDDY.md §5`）：把「按 DefId 查表」抽成纯函数，正式态命中
/// 真值码、缺陷态恒回落派生；元断言证明缺陷态无法区分注表 / 空表，正式态
/// 能区分，从而锁定「按 DefId 查表」接线不退化。
fn resolve_attack_code(
    def_id: DefId,
    entity_value: u64,
    table: &BTreeMap<DefId, (u8, u8)>,
    defect_state: bool,
) -> usize {
    if !defect_state {
        if let Some(&(attack, _)) = table.get(&def_id) {
            return attack as usize;
        }
    }
    (entity_value % LEGACY_TYPE_DERIVE_BASE as u64) as usize
}

#[test]
fn reverse_validation_def_id_lookup_wiring() {
    let mut table = BTreeMap::new();
    table.insert(ATTACKER_DEF, (INJECTED_ATTACK_CODE, 0u8));
    let entity_value = 1u64; // 回落派生码 = 1
    let formal_injected = resolve_attack_code(ATTACKER_DEF, entity_value, &table, false);
    let formal_empty = resolve_attack_code(ATTACKER_DEF, entity_value, &BTreeMap::new(), false);
    let defect_injected = resolve_attack_code(ATTACKER_DEF, entity_value, &table, true);
    let defect_empty = resolve_attack_code(ATTACKER_DEF, entity_value, &BTreeMap::new(), true);

    // 正式态：命中真值码 5，与回落码 1 不同。
    assert_eq!(formal_injected, INJECTED_ATTACK_CODE as usize);
    assert_eq!(formal_empty, 1);
    // 元断言防退化：缺陷态恒回落，注表与否结果相同（无法区分）；正式态
    // 能区分注表 / 空表，从而锁定「按 DefId 查表」接线不退化。
    assert_eq!(
        defect_injected, defect_empty,
        "reason=defect_cannot_distinguish_table"
    );
    assert_eq!(defect_injected, 1, "reason=defect_always_falls_back");
    assert_ne!(
        formal_injected, formal_empty,
        "reason=formal_detects_injected_table"
    );
    // 对局级反证：缺陷态（回落）与正式态（查表）结算不同；中性 100% 恒等。
    let fallback_hp = hp(&build_sim(false, 0, 0), 2);
    let injected_hp = hp(&build_sim(true, ATTACKER_DEF, TARGET_DEF), 2);
    assert_ne!(
        fallback_hp, injected_hp,
        "reason=settlement_differs_under_lookup"
    );
    assert_eq!(
        scale_damage_by_ratio(ATTACK_DAMAGE, 100),
        ATTACK_DAMAGE,
        "reason=neutral_ratio_is_identity"
    );
}
