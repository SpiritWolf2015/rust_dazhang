//! 块十三 R7.1 / R6 光环受益集真正参与结算的 CPU 确定性回归。
//!
//! `gameplay.abilities.aura_beneficiaries` 此前只由施法登记进权威状态 /
//! 哈希 / 快照、从未被结算消费。本块经真实 `capture_snapshot` /
//! `restore_snapshot` 生产路径登记光环受益集（非旁路手搓权威字段），
//! 让两个独立可注入 `CombatConstants` 开关把可注入恢复量写进既有
//! `UnitState.hp` / `UnitGameplayState.mana` 并各自封顶。
//!
//! 全部为合成 fixture（编译期原创整数），不读真实导出数据、不入库
//! （ADR 0001 / 0004）。**默认中性**（两个开关全 0）时既有行为逐字节
//! 一致；注入真值后光环受益单位逐帧恢复。
//!
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态通过、中性退化态必失败，
//! 元断言防「缺陷态必失败」退化成恒真。

use w3_core::{
    AuraBeneficiarySet, CombatConstants, Command, CommandKind, EntityId, Frame, FrozenDefinitions,
    MatchConfig, MeleeMechanismsConstants, RtsMatch, SCALE, SimFixed, StaticWorld,
};

const CASTER: u64 = 1;
const BENEFICIARY: u64 = 2;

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

/// 经真实快照 / 恢复路径把两个单位置为「受伤 / 缺蓝」，并按开关登记
/// `aura_beneficiaries`（受益集只含 `BENEFICIARY`，`CASTER` 不在其中）。
fn mark_aura(sim: RtsMatch, content: u64, with_aura: bool) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    for id in [CASTER, BENEFICIARY] {
        let record = snapshot
            .positions
            .iter_mut()
            .find(|record| record.entity == id)
            .expect("reason=entity_exists");
        record.hp = 50;
        record.gameplay.mana = 0;
        record.gameplay.max_mana = 100;
    }
    if with_aura {
        snapshot.gameplay.abilities.aura_beneficiaries.insert(
            EntityId::new(CASTER).unwrap(),
            AuraBeneficiarySet {
                source: EntityId::new(CASTER).unwrap(),
                ability: 0,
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
fn aura_match(combat: CombatConstants, with_aura: bool) -> (RtsMatch, u64) {
    let (mut sim, content) = match_with(combat);
    spawn(&mut sim, 1, 0);
    spawn(&mut sim, 2, SCALE);
    sim.step();
    let mut sim = mark_aura(sim, content, with_aura);
    for _ in 0..6 {
        sim.step();
    }
    (sim, content)
}

/// 从只读快照取 `(生命, 法力)`。
fn vitals(sim: &RtsMatch, id: u64) -> (i64, i64) {
    let snapshot = sim.capture_snapshot();
    let record = snapshot
        .positions
        .iter()
        .find(|record| record.entity == id)
        .expect("reason=entity_exists");
    (record.hp, record.gameplay.mana)
}

fn hp_combat() -> CombatConstants {
    CombatConstants {
        aura_regen_hp_per_tick: 5,
        ..CombatConstants::default()
    }
}

fn mana_combat() -> CombatConstants {
    CombatConstants {
        aura_regen_mana_per_tick: 4,
        ..CombatConstants::default()
    }
}

fn both_combat() -> CombatConstants {
    CombatConstants {
        aura_regen_hp_per_tick: 5,
        aura_regen_mana_per_tick: 4,
        ..CombatConstants::default()
    }
}

// ---------------------------------------------------------------------------
// R7.1 / R6：光环受益单位回血 / 回法力
// ---------------------------------------------------------------------------

#[test]
fn aura_hp_regen_takes_effect_when_injected() {
    let (sim, _) = aura_match(hp_combat(), true);
    let (hp, mana) = vitals(&sim, BENEFICIARY);
    assert_eq!(hp, 80, "reason=six_ticks_of_five_hp_regen");
    assert_eq!(mana, 0, "reason=hp_switch_does_not_touch_mana");
}

#[test]
fn aura_mana_regen_takes_effect_when_injected() {
    let (sim, _) = aura_match(mana_combat(), true);
    let (hp, mana) = vitals(&sim, BENEFICIARY);
    assert_eq!(mana, 24, "reason=six_ticks_of_four_mana_regen");
    assert_eq!(hp, 50, "reason=mana_switch_does_not_touch_hp");
}

#[test]
fn default_neutral_keeps_hp_and_mana() {
    let (sim, _) = aura_match(CombatConstants::default(), true);
    assert_eq!(
        vitals(&sim, BENEFICIARY),
        (50, 0),
        "reason=neutral_does_not_consume_aura_beneficiaries"
    );
}

#[test]
fn aura_hp_regen_is_capped_at_max_hp() {
    let combat = CombatConstants {
        aura_regen_hp_per_tick: 1000,
        ..CombatConstants::default()
    };
    let (sim, _) = aura_match(combat, true);
    assert_eq!(
        vitals(&sim, BENEFICIARY).0,
        100,
        "reason=hp_regen_is_capped_at_max_hp"
    );
}

#[test]
fn aura_mana_regen_is_capped_at_max_mana() {
    let combat = CombatConstants {
        aura_regen_mana_per_tick: 1000,
        ..CombatConstants::default()
    };
    let (sim, _) = aura_match(combat, true);
    assert_eq!(
        vitals(&sim, BENEFICIARY).1,
        100,
        "reason=mana_regen_is_capped_at_max_mana"
    );
}

#[test]
fn aura_requires_registered_beneficiary() {
    // 注入开启但未登记光环受益集：受益单位 MUST NOT 被恢复。
    let (sim, _) = aura_match(both_combat(), false);
    assert_eq!(
        vitals(&sim, BENEFICIARY),
        (50, 0),
        "reason=injection_needs_a_registered_beneficiary"
    );
}

#[test]
fn non_beneficiary_is_not_healed() {
    // 施法者（光环集 key）不在 `beneficiaries` 集合内，MUST NOT 被恢复。
    let (sim, _) = aura_match(both_combat(), true);
    assert_eq!(
        vitals(&sim, CASTER),
        (50, 0),
        "reason=only_registered_beneficiaries_are_healed"
    );
    assert_eq!(
        vitals(&sim, BENEFICIARY),
        (80, 24),
        "reason=beneficiary_is_healed_by_both_switches"
    );
}

#[test]
fn both_switches_compose() {
    let (sim, _) = aura_match(both_combat(), true);
    assert_eq!(
        vitals(&sim, BENEFICIARY),
        (80, 24),
        "reason=hp_and_mana_regen_compose_independently"
    );
}

// ---------------------------------------------------------------------------
// 形态①反向验证（正式态通过 / 中性退化态必失败 / 元断言防恒真）
// ---------------------------------------------------------------------------

/// 点 A 不变量：注入回血开关后受益单位生命 MUST 高于初始 50。
fn hp_is_effective(value: i64) -> bool {
    value > 50
}

fn hp_of(combat: CombatConstants, with_aura: bool) -> i64 {
    vitals(&aura_match(combat, with_aura).0, BENEFICIARY).0
}

fn mana_of(combat: CombatConstants, with_aura: bool) -> i64 {
    vitals(&aura_match(combat, with_aura).0, BENEFICIARY).1
}

#[test]
fn reverse_validation_hp_formal_passes_the_assertion() {
    assert!(
        hp_is_effective(hp_of(hp_combat(), true)),
        "reason=formal_hp_regen_is_effective"
    );
}

#[test]
fn reverse_validation_hp_neutral_degenerate_fails_the_same_assertion() {
    let formal = hp_of(hp_combat(), true);
    let degenerate = hp_of(CombatConstants::default(), true);
    assert!(hp_is_effective(formal), "reason=formal_still_passes");
    assert!(
        !hp_is_effective(degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}

/// 点 B 不变量：注入回法力开关后受益单位法力 MUST 高于初始 0。
fn mana_is_effective(value: i64) -> bool {
    value > 0
}

#[test]
fn reverse_validation_mana_formal_passes_the_assertion() {
    assert!(
        mana_is_effective(mana_of(mana_combat(), true)),
        "reason=formal_mana_regen_is_effective"
    );
}

#[test]
fn reverse_validation_mana_neutral_degenerate_fails_the_same_assertion() {
    let formal = mana_of(mana_combat(), true);
    let degenerate = mana_of(CombatConstants::default(), true);
    assert!(mana_is_effective(formal), "reason=formal_still_passes");
    assert!(
        !mana_is_effective(degenerate),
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
fn aura_effects_are_deterministic_across_two_instances() {
    let (mut a, _) = aura_match(both_combat(), true);
    let (mut b, _) = aura_match(both_combat(), true);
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
    assert_eq!(vitals(&a, BENEFICIARY), vitals(&b, BENEFICIARY));
}

#[test]
fn aura_snapshot_roundtrip_preserves_state() {
    let (original, content) = aura_match(both_combat(), true);
    let snapshot = original.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .expect("reason=snapshot_restore_ok");
    assert_eq!(
        vitals(&original, BENEFICIARY),
        vitals(&restored, BENEFICIARY)
    );
    assert_eq!(original.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(original.first_difference(&restored), None);
}

#[test]
fn injection_changes_content_hash() {
    let (_, formal_content) = aura_match(both_combat(), true);
    let (_, neutral_content) = aura_match(CombatConstants::default(), true);
    assert_ne!(
        formal_content, neutral_content,
        "reason=aura_constants_enter_defs_hash"
    );
}
