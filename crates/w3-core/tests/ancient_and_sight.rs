//! 块十一 R1.2 扎根古树不可移动 / R5.6 视线阻挡影响攻击的 CPU 确定性回归。
//!
//! 全部为合成 fixture（编译期原创整数），不读任何真实导出数据、不入库
//! （ADR 0001 / 0004）。注入路径：`FrozenDefinitions::with_melee_mechanisms`
//! 把 `MeleeMechanismsConstants.combat` 冻结进对局；**默认中性**
//! （开关关闭 / 半径 0）时既有行为逐字节一致，注入真值后两机制生效。
//!
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态通过、中性退化态必失败，
//! 元断言防「缺陷态必失败」退化成恒真。

use std::collections::BTreeMap;

use w3_core::{
    CombatConstants, Command, CommandKind, EntityId, FactionSlot, FactionUnitRole, Frame,
    FrozenDefinitions, GameplayCommand, GameplayCommandKind, MatchConfig, MeleeMechanismsConstants,
    RtsMatch, SCALE, SimFixed, StaticWorld,
};

const ANCIENT_DEF: u32 = 7;

fn fixed(value: i64) -> SimFixed {
    SimFixed::from_int(value).expect("reason=bounded_fixed_value")
}

fn world() -> StaticWorld {
    StaticWorld::open_world(16, 16, SimFixed::ONE)
}

fn defs_with(combat: CombatConstants) -> FrozenDefinitions {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = combat;
    FrozenDefinitions::empty()
        .with_faction_unit_roles(BTreeMap::from([(
            ANCIENT_DEF,
            FactionUnitRole {
                slot: FactionSlot::Fourth,
                is_building: true,
                requires_blight: false,
                uprootable: true,
                is_worker: false,
                is_undead: false,
            },
        )]))
        .with_melee_mechanisms(constants)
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

fn spawn(
    sim: &mut RtsMatch,
    player: u8,
    seq: u32,
    x: i64,
    y: i64,
    hp: i64,
    damage: i64,
    range: i64,
    unit_def: u32,
) {
    sim.submit_command(Command::new(
        Frame::new(0),
        player,
        seq,
        CommandKind::Spawn {
            x: SimFixed::from_raw(x),
            y: SimFixed::from_raw(y),
            hp,
            speed: fixed(3),
            attack_damage: damage,
            attack_range: fixed(range),
            unit_def,
            facing: 0,
        },
    ))
    .expect("reason=valid_spawn");
}

fn x_of(sim: &RtsMatch, id: u64) -> i64 {
    sim.read_view()
        .entities
        .iter()
        .find(|entity| entity.id == id)
        .expect("reason=entity_exists")
        .x
}

fn hp(sim: &RtsMatch, id: u64) -> i64 {
    sim.read_view()
        .entities
        .iter()
        .find(|entity| entity.id == id)
        .expect("reason=entity_exists")
        .hp
}

fn rooted_combat() -> CombatConstants {
    CombatConstants {
        rooted_ancients_block_move: true,
        ..CombatConstants::default()
    }
}

fn sight_combat() -> CombatConstants {
    CombatConstants {
        sight_blocker_radius_raw: SCALE,
        ..CombatConstants::default()
    }
}

// ---------------------------------------------------------------------------
// R1.2：扎根古树 MUST NOT 响应 Move
// ---------------------------------------------------------------------------

/// frame 0 装配单位并登记扎根 / 拔根状态；frame 1 提交 `Move` 到 (8,0)，
/// 推进若干帧观察权威横坐标是否改变。
fn ancient_match(combat: CombatConstants, rooted: bool) -> RtsMatch {
    let mut sim = match_with(combat);
    spawn(&mut sim, 1, 1, 0, 0, 100, 0, 1, ANCIENT_DEF);
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(0),
        1,
        2,
        GameplayCommandKind::SetAncientRoot {
            ancient: EntityId::new(1).unwrap(),
            rooted,
        },
    ))
    .expect("reason=valid_set_ancient_root");
    sim.step();
    sim.submit_command(Command::new(
        Frame::new(1),
        1,
        1,
        CommandKind::Move {
            entity: EntityId::new(1).unwrap(),
            x: fixed(8),
            y: fixed(0),
            group: 0,
            append: false,
        },
    ))
    .expect("reason=valid_move");
    for _ in 0..8 {
        sim.step();
    }
    sim
}

#[test]
fn rooted_ancient_does_not_move_when_injected() {
    assert_eq!(
        x_of(&ancient_match(rooted_combat(), true), 1),
        0,
        "reason=rooted_ancient_blocks_move"
    );
}

#[test]
fn rooted_default_neutral_moves() {
    assert!(
        x_of(&ancient_match(CombatConstants::default(), true), 1) > 0,
        "reason=neutral_root_does_not_block_move"
    );
}

#[test]
fn uprooted_ancient_moves_when_injected() {
    assert!(
        x_of(&ancient_match(rooted_combat(), false), 1) > 0,
        "reason=uprooted_ancient_is_movable"
    );
}

/// 形态①不变量：正式注入态扎根单位 MUST 停在原点。
fn rooted_is_effective(value: i64) -> bool {
    value == 0
}

#[test]
fn reverse_validation_rooted_formal_passes_the_assertion() {
    assert!(
        rooted_is_effective(x_of(&ancient_match(rooted_combat(), true), 1)),
        "reason=formal_rooted_is_effective"
    );
}

#[test]
fn reverse_validation_rooted_neutral_degenerate_fails_the_same_assertion() {
    let formal = x_of(&ancient_match(rooted_combat(), true), 1);
    let degenerate = x_of(&ancient_match(CombatConstants::default(), true), 1);
    assert!(rooted_is_effective(formal), "reason=formal_still_passes");
    assert!(
        !rooted_is_effective(degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}

// ---------------------------------------------------------------------------
// R5.6：视线阻挡影响攻击
// ---------------------------------------------------------------------------

/// attacker(0,0) / target(10,0) / blocker(5,0) 三点共线；登记 blocker 为
/// 视线阻挡后 frame 1 提交一次 `Attack`，观察目标生命值是否下降。
fn sight_match(combat: CombatConstants, with_blocker: bool) -> RtsMatch {
    let mut sim = match_with(combat);
    spawn(&mut sim, 1, 1, 0, 0, 200, 40, 100, 0);
    spawn(&mut sim, 2, 1, 10 * SCALE, 0, 200, 0, 1, 0);
    spawn(&mut sim, 2, 2, 5 * SCALE, 0, 100, 0, 1, 0);
    if with_blocker {
        sim.submit_gameplay_command(GameplayCommand::new(
            Frame::new(0),
            2,
            3,
            GameplayCommandKind::MarkSightBlocker {
                blocker: EntityId::new(3).unwrap(),
                blocking: true,
            },
        ))
        .expect("reason=valid_mark_sight_blocker");
    }
    sim.step();
    sim.submit_command(Command::new(
        Frame::new(1),
        1,
        1,
        CommandKind::Attack {
            attacker: EntityId::new(1).unwrap(),
            target: EntityId::new(2).unwrap(),
        },
    ))
    .expect("reason=valid_attack");
    sim.step();
    sim
}

#[test]
fn sight_blocker_prevents_attack_when_injected() {
    assert_eq!(
        hp(&sight_match(sight_combat(), true), 2),
        200,
        "reason=sight_blocker_blocks_attack"
    );
}

#[test]
fn sight_default_neutral_attacks() {
    assert_eq!(
        hp(&sight_match(CombatConstants::default(), true), 2),
        160,
        "reason=neutral_sight_does_not_block"
    );
}

#[test]
fn no_blocker_does_not_prevent_attack() {
    assert_eq!(
        hp(&sight_match(sight_combat(), false), 2),
        160,
        "reason=injected_sight_needs_a_registered_blocker"
    );
}

/// 形态①不变量：正式注入态有阻挡实体时目标 MUST 零掉血。
fn sight_is_effective(value: i64) -> bool {
    value == 200
}

#[test]
fn reverse_validation_sight_formal_passes_the_assertion() {
    assert!(
        sight_is_effective(hp(&sight_match(sight_combat(), true), 2)),
        "reason=formal_sight_is_effective"
    );
}

#[test]
fn reverse_validation_sight_neutral_degenerate_fails_the_same_assertion() {
    let formal = hp(&sight_match(sight_combat(), true), 2);
    let degenerate = hp(&sight_match(CombatConstants::default(), true), 2);
    assert!(sight_is_effective(formal), "reason=formal_still_passes");
    assert!(
        !sight_is_effective(degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}

#[test]
fn ancient_and_sight_are_deterministic_across_two_instances() {
    let mut a = sight_match(sight_combat(), true);
    let mut b = sight_match(sight_combat(), true);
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
    assert_eq!(hp(&a, 2), hp(&b, 2));
}

#[test]
fn sight_snapshot_roundtrip_preserves_state() {
    let original = sight_match(sight_combat(), true);
    let snapshot = original.capture_snapshot();
    let content = snapshot.content_hash;
    let restored =
        RtsMatch::restore_snapshot(snapshot, world(), content).expect("reason=snapshot_restore_ok");
    assert_eq!(hp(&original, 2), hp(&restored, 2));
    assert_eq!(original.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(original.first_difference(&restored), None);
}
