//! 块十四 R5 / R6 区域状态真正参与结算的 CPU 确定性回归。
//!
//! `gameplay.abilities.zones` 此前只由施法登记进权威状态 / 哈希 / 快照、
//! 逐帧仅做过期移除，从未对受益单位产生持续效果。本块经真实
//! `capture_snapshot` / `restore_snapshot` 生产路径登记区域状态（非旁路
//! 手搓权威字段），让两个独立可注入 `CombatConstants` 字段把伤害 / 恢复
//! 量写进既有 `UnitState.hp`（伤害封底 1、恢复封顶 `max_hp`）。
//!
//! 全部为合成 fixture（编译期原创整数），不读真实导出数据、不入库
//! （ADR 0001 / 0004）。**默认中性**（两个字段全 0）时既有行为逐字节
//! 一致；注入真值后区域受益单位逐帧变化。
//!
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态通过、中性退化态必失败，
//! 元断言防「缺陷态必失败」退化成恒真。

use w3_core::{
    CombatConstants, Command, CommandKind, EntityId, Frame, FrozenDefinitions, MatchConfig,
    MeleeMechanismsConstants, RtsMatch, SCALE, SimFixed, StaticWorld, ZoneState,
};

const CASTER: u64 = 1;
const BENEFICIARY: u64 = 2;
const START_HP: i64 = 80;

fn defs_with(combat: CombatConstants) -> FrozenDefinitions {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = combat;
    FrozenDefinitions::empty().with_melee_mechanisms(constants)
}

fn match_with(combat: CombatConstants) -> (RtsMatch, u64) {
    let defs = defs_with(combat);
    let content = defs.content_hash();
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: content,
    };
    let sim = RtsMatch::create_with_definitions(
        config,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        defs,
    );
    (sim, content)
}

fn spawn(sim: &mut RtsMatch, sequence: u32, x: i64) {
    sim.submit_command(Command::new(
        Frame::new(0),
        1,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_raw(x),
            y: SimFixed::from_raw(0),
            hp: 100,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 0,
            attack_range: SimFixed::from_int(1).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    ))
    .expect("reason=valid_spawn");
}

/// 经真实快照 / 恢复路径把两个单位置为半血，并按开关登记 `zones`
/// （受益集只含 `BENEFICIARY`，`CASTER` 不在其中；`remaining` 足够跨越
/// 观测窗口，避免区域在结算前过期被移除）。
fn mark_zone(sim: RtsMatch, content: u64, with_zone: bool) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    for id in [CASTER, BENEFICIARY] {
        let record = snapshot
            .positions
            .iter_mut()
            .find(|record| record.entity == id)
            .expect("reason=entity_exists");
        record.hp = START_HP;
    }
    if with_zone {
        snapshot.gameplay.abilities.zones.insert(
            EntityId::new(1).unwrap(),
            ZoneState {
                id: EntityId::new(1).unwrap(),
                source: EntityId::new(CASTER).unwrap(),
                ability: 0,
                owner: 1,
                x: 0,
                y: 0,
                radius_raw: SCALE,
                remaining: 100,
                beneficiaries: [EntityId::new(BENEFICIARY).unwrap()].into_iter().collect(),
            },
        );
    }
    RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .expect("reason=snapshot_restore_ok")
}

/// 建局并推进 6 帧；返回 `(sim, content_hash)`。
fn zone_match(combat: CombatConstants, with_zone: bool) -> (RtsMatch, u64) {
    let (mut sim, content) = match_with(combat);
    spawn(&mut sim, 1, 0);
    spawn(&mut sim, 2, SCALE);
    sim.step();
    let mut sim = mark_zone(sim, content, with_zone);
    for _ in 0..6 {
        sim.step();
    }
    (sim, content)
}

/// 从只读快照取单位生命值。
fn hp(sim: &RtsMatch, id: u64) -> i64 {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == id)
        .expect("reason=entity_exists")
        .hp
}

fn damage_combat() -> CombatConstants {
    CombatConstants {
        zone_damage_per_tick: 6,
        ..CombatConstants::default()
    }
}

fn regen_combat() -> CombatConstants {
    CombatConstants {
        zone_regen_hp_per_tick: 3,
        ..CombatConstants::default()
    }
}

fn both_combat() -> CombatConstants {
    CombatConstants {
        zone_damage_per_tick: 6,
        zone_regen_hp_per_tick: 3,
        ..CombatConstants::default()
    }
}

// ---------------------------------------------------------------------------
// R5 / R6：区域受益单位持续伤害 / 恢复
// ---------------------------------------------------------------------------

#[test]
fn zone_damage_takes_effect_when_injected() {
    let (sim, _) = zone_match(damage_combat(), true);
    assert_eq!(
        hp(&sim, BENEFICIARY),
        START_HP - 6 * 6,
        "reason=six_ticks_of_six_zone_damage"
    );
}

#[test]
fn zone_regen_takes_effect_when_injected() {
    let (sim, _) = zone_match(regen_combat(), true);
    assert_eq!(
        hp(&sim, BENEFICIARY),
        START_HP + 6 * 3,
        "reason=six_ticks_of_three_zone_regen"
    );
}

#[test]
fn default_neutral_keeps_hp() {
    let (sim, _) = zone_match(CombatConstants::default(), true);
    assert_eq!(
        hp(&sim, BENEFICIARY),
        START_HP,
        "reason=neutral_does_not_consume_zones"
    );
}

#[test]
fn zone_damage_is_floored_at_one() {
    // 大额伤害 MUST 封底 1，避免绕过既有 `notify_creep_death` 单一死亡
    // 登记（不触发击杀收益 / 掉落 / 经验结算，属结构接线）。
    let combat = CombatConstants {
        zone_damage_per_tick: 1000,
        ..CombatConstants::default()
    };
    let (sim, _) = zone_match(combat, true);
    assert_eq!(hp(&sim, BENEFICIARY), 1, "reason=zone_damage_floor_is_one");
}

#[test]
fn zone_regen_is_capped_at_max_hp() {
    let combat = CombatConstants {
        zone_regen_hp_per_tick: 1000,
        ..CombatConstants::default()
    };
    let (sim, _) = zone_match(combat, true);
    assert_eq!(
        hp(&sim, BENEFICIARY),
        100,
        "reason=zone_regen_caps_at_max_hp"
    );
}

#[test]
fn zone_requires_registered_zone() {
    // 注入开启但未登记区域状态：受益单位 MUST NOT 被改变。
    let (sim, _) = zone_match(both_combat(), false);
    assert_eq!(
        hp(&sim, BENEFICIARY),
        START_HP,
        "reason=injection_needs_a_registered_zone"
    );
}

#[test]
fn non_beneficiary_is_not_affected() {
    // 施法者（区域 source）不在 `beneficiaries` 集合内，MUST NOT 被改变。
    let (sim, _) = zone_match(both_combat(), true);
    assert_eq!(
        hp(&sim, CASTER),
        START_HP,
        "reason=only_registered_beneficiaries_are_affected"
    );
    assert_eq!(
        hp(&sim, BENEFICIARY),
        START_HP - 6 * 6 + 6 * 3,
        "reason=beneficiary_sees_net_damage_and_regen"
    );
}

#[test]
fn both_switches_compose() {
    // 每帧先扣 6 再回 3（净 -3），6 帧后净 -18。
    let (sim, _) = zone_match(both_combat(), true);
    assert_eq!(
        hp(&sim, BENEFICIARY),
        START_HP - 18,
        "reason=damage_and_regen_compose_per_tick"
    );
}

// ---------------------------------------------------------------------------
// 形态①反向验证（正式态通过 / 中性退化态必失败 / 元断言防恒真）
// ---------------------------------------------------------------------------

/// 点 A 不变量：注入伤害字段后受益单位生命 MUST 低于初始 80。
fn damage_is_effective(value: i64) -> bool {
    value < START_HP
}

/// 点 B 不变量：注入恢复字段后受益单位生命 MUST 高于初始 80。
fn regen_is_effective(value: i64) -> bool {
    value > START_HP
}

fn hp_of(combat: CombatConstants, with_zone: bool) -> i64 {
    hp(&zone_match(combat, with_zone).0, BENEFICIARY)
}

#[test]
fn reverse_validation_damage_formal_passes_the_assertion() {
    assert!(
        damage_is_effective(hp_of(damage_combat(), true)),
        "reason=formal_zone_damage_is_effective"
    );
}

#[test]
fn reverse_validation_damage_neutral_degenerate_fails_the_same_assertion() {
    let formal = hp_of(damage_combat(), true);
    let degenerate = hp_of(CombatConstants::default(), true);
    assert!(damage_is_effective(formal), "reason=formal_still_passes");
    assert!(
        !damage_is_effective(degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}

#[test]
fn reverse_validation_regen_formal_passes_the_assertion() {
    assert!(
        regen_is_effective(hp_of(regen_combat(), true)),
        "reason=formal_zone_regen_is_effective"
    );
}

#[test]
fn reverse_validation_regen_neutral_degenerate_fails_the_same_assertion() {
    let formal = hp_of(regen_combat(), true);
    let degenerate = hp_of(CombatConstants::default(), true);
    assert!(regen_is_effective(formal), "reason=formal_still_passes");
    assert!(
        !regen_is_effective(degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}

// ---------------------------------------------------------------------------
// 确定性 / 快照 / 内容身份
// ---------------------------------------------------------------------------

#[test]
fn zone_effects_are_deterministic_across_two_instances() {
    let (mut a, _) = zone_match(both_combat(), true);
    let (mut b, _) = zone_match(both_combat(), true);
    let mut hashes = Vec::new();
    for frame in 0..8u64 {
        if frame % 2 == 0 {
            a.step();
            b.step();
        } else {
            b.step();
            a.step();
        }
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=frame_{frame}_diverged_at_{:?}",
            a.first_difference(&b)
        );
        assert_eq!(a.first_difference(&b), None);
        hashes.push(a.compute_state_hash());
    }
    assert!(
        hashes.windows(2).any(|pair| pair[0] != pair[1]),
        "reason=simulation_actually_advanced"
    );
    assert_eq!(hp(&a, BENEFICIARY), hp(&b, BENEFICIARY));
}

#[test]
fn zone_snapshot_roundtrip_preserves_state() {
    let (original, content) = zone_match(both_combat(), true);
    let snapshot = original.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .expect("reason=snapshot_restore_ok");
    assert_eq!(hp(&original, BENEFICIARY), hp(&restored, BENEFICIARY));
    assert_eq!(original.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(original.first_difference(&restored), None);
}

#[test]
fn injection_changes_content_hash() {
    let (_, formal_content) = zone_match(both_combat(), true);
    let (_, neutral_content) = zone_match(CombatConstants::default(), true);
    assert_ne!(
        formal_content, neutral_content,
        "reason=zone_constants_enter_defs_hash"
    );
}
