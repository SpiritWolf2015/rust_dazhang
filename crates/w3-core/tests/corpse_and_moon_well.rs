//! 块十 R1.5 食尸回血 / R3.4·R10.3 月亮井恢复的 CPU 确定性回归。
//!
//! 全部为合成 fixture（编译期原创整数），不读任何真实导出数据、不入库
//! （ADR 0001 / 0004）。注入路径：`FrozenDefinitions::with_melee_mechanisms`
//! 把 `MeleeMechanismsConstants.combat` 冻结进对局；**默认中性**
//! （回血量 0 / 开关关闭）时既有「食尸只计数、月亮井只登记」行为
//! 逐字节一致，注入真值后两机制生效。
//!
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态通过、中性退化态必失败，
//! 元断言防「缺陷态必失败」退化成恒真。

use w3_core::{
    CombatConstants, Command, CommandKind, EntityId, Frame, FrozenDefinitions, GameplayCommand,
    GameplayCommandKind, MatchConfig, MeleeMechanismsConstants, RtsMatch, SimFixed, StaticWorld,
};

fn fixed(value: i64) -> SimFixed {
    SimFixed::from_int(value).expect("reason=bounded_fixed_value")
}

fn world() -> StaticWorld {
    StaticWorld::open_world(16, 16, SimFixed::ONE)
}

fn hp(sim: &RtsMatch, id: u64) -> i64 {
    sim.read_view()
        .entities
        .iter()
        .find(|entity| entity.id == id)
        .expect("reason=entity_exists")
        .hp
}

fn corpse_combat() -> CombatConstants {
    CombatConstants {
        corpse_consume_hp: 12,
        ..CombatConstants::default()
    }
}

fn moon_well_combat() -> CombatConstants {
    CombatConstants {
        moon_well_auto_restore: true,
        ..CombatConstants::default()
    }
}

fn defs_with(combat: CombatConstants) -> FrozenDefinitions {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = combat;
    FrozenDefinitions::empty().with_melee_mechanisms(constants)
}

fn match_with(combat: CombatConstants) -> RtsMatch {
    let defs = defs_with(combat);
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    RtsMatch::create_with_definitions(config, world(), defs)
}

fn spawn(sim: &mut RtsMatch, player: u8, seq: u32) {
    sim.submit_command(Command::new(
        Frame::new(0),
        player,
        seq,
        CommandKind::Spawn {
            x: fixed(0),
            y: fixed(0),
            hp: 100,
            speed: fixed(3),
            attack_damage: 0,
            attack_range: fixed(1),
            unit_def: 0,
            facing: 0,
        },
    ))
    .expect("reason=valid_spawn");
}

/// 经真实快照 / 恢复路径把指定单位生命压到 50（生命上限仍为 100）。
fn with_wounded(sim: RtsMatch, id: u64) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    let content = snapshot.content_hash;
    snapshot
        .positions
        .iter_mut()
        .find(|record| record.entity == id)
        .expect("reason=unit_record_exists")
        .hp = 50;
    RtsMatch::restore_snapshot(snapshot, world(), content).expect("reason=snapshot_restore_ok")
}

// ---------------------------------------------------------------------------
// R1.5：食尸回血
// ---------------------------------------------------------------------------

/// frame 0 装配 consumer（受伤至 50）；frame 1 登记并消费一具尸体。
fn corpse_match(combat: CombatConstants) -> RtsMatch {
    let mut sim = match_with(combat);
    spawn(&mut sim, 1, 1);
    sim.step();
    let mut sim = with_wounded(sim, 1);
    let corpse = EntityId::new(99).unwrap();
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        1,
        1,
        GameplayCommandKind::RaiseCorpse {
            corpse,
            decay_frames: 0,
        },
    ))
    .expect("reason=valid_raise_corpse");
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        1,
        2,
        GameplayCommandKind::ConsumeCorpse {
            consumer: EntityId::new(1).unwrap(),
            corpse,
        },
    ))
    .expect("reason=valid_consume_corpse");
    sim.step();
    sim
}

#[test]
fn corpse_consumption_restores_hp_when_injected() {
    assert_eq!(
        hp(&corpse_match(corpse_combat()), 1),
        62,
        "reason=corpse_consumption_heals_consumer"
    );
}

#[test]
fn corpse_default_neutral_keeps_hp() {
    assert_eq!(
        hp(&corpse_match(CombatConstants::default()), 1),
        50,
        "reason=neutral_corpse_only_counts"
    );
}

/// 形态①不变量：正式注入态食尸 MUST 让生命高于 50。
fn corpse_is_effective(value: i64) -> bool {
    value > 50
}

#[test]
fn reverse_validation_corpse_formal_passes_the_assertion() {
    assert!(
        corpse_is_effective(hp(&corpse_match(corpse_combat()), 1)),
        "reason=formal_corpse_is_effective"
    );
}

#[test]
fn reverse_validation_corpse_neutral_degenerate_fails_the_same_assertion() {
    let formal = hp(&corpse_match(corpse_combat()), 1);
    let degenerate = hp(&corpse_match(CombatConstants::default()), 1);
    assert!(corpse_is_effective(formal), "reason=formal_still_passes");
    assert!(
        !corpse_is_effective(degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}

// ---------------------------------------------------------------------------
// R3.4 / R10.3：月亮井恢复
// ---------------------------------------------------------------------------

/// frame 0 装配月亮井（id1）与同主友方单位（id2，受伤至 50）；
/// frame 1 经既有 `BindMoonWell` 命令登记恢复量 30。
fn moon_well_match(combat: CombatConstants) -> RtsMatch {
    let mut sim = match_with(combat);
    spawn(&mut sim, 1, 1);
    spawn(&mut sim, 1, 2);
    sim.step();
    let mut sim = with_wounded(sim, 2);
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        1,
        1,
        GameplayCommandKind::BindMoonWell {
            well: EntityId::new(1).unwrap(),
            restore: 30,
        },
    ))
    .expect("reason=valid_bind_moon_well");
    sim.step();
    sim
}

#[test]
fn moon_well_restores_allies_when_injected() {
    assert_eq!(
        hp(&moon_well_match(moon_well_combat()), 2),
        80,
        "reason=moon_well_restores_friendly_unit"
    );
}

#[test]
fn moon_well_default_neutral_keeps_hp() {
    assert_eq!(
        hp(&moon_well_match(CombatConstants::default()), 2),
        50,
        "reason=neutral_moon_well_only_registers"
    );
}

/// 形态①不变量：正式注入态月亮井 MUST 让友方生命高于 50。
fn moon_well_is_effective(value: i64) -> bool {
    value > 50
}

#[test]
fn reverse_validation_moon_well_formal_passes_the_assertion() {
    assert!(
        moon_well_is_effective(hp(&moon_well_match(moon_well_combat()), 2)),
        "reason=formal_moon_well_is_effective"
    );
}

#[test]
fn reverse_validation_moon_well_neutral_degenerate_fails_the_same_assertion() {
    let formal = hp(&moon_well_match(moon_well_combat()), 2);
    let degenerate = hp(&moon_well_match(CombatConstants::default()), 2);
    assert!(moon_well_is_effective(formal), "reason=formal_still_passes");
    assert!(
        !moon_well_is_effective(degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}

#[test]
fn corpse_and_moon_well_are_deterministic_across_two_instances() {
    let mut a = corpse_match(corpse_combat());
    let mut b = corpse_match(corpse_combat());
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
    }
    assert_eq!(hp(&a, 1), hp(&b, 1));
}

#[test]
fn moon_well_snapshot_roundtrip_preserves_state() {
    let original = moon_well_match(moon_well_combat());
    let snapshot = original.capture_snapshot();
    let content = snapshot.content_hash;
    let restored =
        RtsMatch::restore_snapshot(snapshot, world(), content).expect("reason=snapshot_restore_ok");
    assert_eq!(hp(&original, 2), hp(&restored, 2));
    assert_eq!(original.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(original.first_difference(&restored), None);
}
