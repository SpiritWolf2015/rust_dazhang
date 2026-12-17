//! 块八 R11.1 摧毁对手全部建筑判胜 / R10.4 隐身目标免被攻击的 CPU 确定性回归。
//!
//! 全部为合成 fixture（编译期原创整数），不读任何真实导出数据、不入库
//! （ADR 0001 / 0004）。注入路径：`FrozenDefinitions::with_melee_mechanisms`
//! 把 `MeleeMechanismsConstants.combat` 冻结进对局；**默认中性**
//! （两开关关闭）时既有「仅剩一个活跃玩家判胜 / 隐身不影响结算」
//! 行为逐字节一致，注入真值后两机制生效。
//!
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态通过、中性退化态必失败，
//! 元断言防「缺陷态必失败」退化成恒真。

use w3_core::{
    CombatConstants, Command, CommandKind, DefId, EntityId, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, MeleeMechanismsConstants, RtsMatch,
    SimFixed, StaticWorld, UnitDef,
};

fn fixed(value: i64) -> SimFixed {
    SimFixed::from_int(value).expect("reason=bounded_fixed_value")
}

fn hp(sim: &RtsMatch, id: u64) -> i64 {
    sim.read_view()
        .entities
        .iter()
        .find(|entity| entity.id == id)
        .expect("reason=entity_exists")
        .hp
}

fn winner(sim: &RtsMatch) -> Option<u8> {
    sim.capture_snapshot().gameplay.victory.winner
}

fn stealth_combat() -> CombatConstants {
    CombatConstants {
        stealth_blocks_attacks: true,
        ..CombatConstants::default()
    }
}

fn victory_combat() -> CombatConstants {
    CombatConstants {
        victory_requires_buildings: true,
        ..CombatConstants::default()
    }
}

// ---------------------------------------------------------------------------
// R10.4：隐身目标免被攻击
// ---------------------------------------------------------------------------

/// 干净对局：id1（player 1，攻击者）/ id2（player 2，受击目标）。
/// `cloaked=true` 时在 frame 0 经既有 `SetStealth` 命令登记隐身。
fn duel_match(combat: CombatConstants, cloaked: bool) -> RtsMatch {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = combat;
    let defs = FrozenDefinitions::empty().with_melee_mechanisms(constants);
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    let mut sim = RtsMatch::create_with_definitions(
        config,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        defs,
    );
    sim.submit_command(Command::new(
        Frame::new(0),
        1,
        1,
        CommandKind::Spawn {
            x: fixed(0),
            y: fixed(0),
            hp: 200,
            speed: fixed(3),
            attack_damage: 40,
            attack_range: fixed(100),
            unit_def: 0,
            facing: 0,
        },
    ))
    .expect("reason=valid_attacker_spawn");
    sim.submit_command(Command::new(
        Frame::new(0),
        2,
        1,
        CommandKind::Spawn {
            x: fixed(1),
            y: fixed(0),
            hp: 200,
            speed: fixed(3),
            attack_damage: 0,
            attack_range: fixed(1),
            unit_def: 0,
            facing: 0,
        },
    ))
    .expect("reason=valid_target_spawn");
    if cloaked {
        sim.submit_gameplay_command(GameplayCommand::new(
            Frame::new(0),
            2,
            2,
            GameplayCommandKind::SetStealth {
                unit: EntityId::new(2).unwrap(),
                cloaked: true,
            },
        ))
        .expect("reason=valid_set_stealth");
    }
    sim.step();
    sim
}

fn stealth_duel(combat: CombatConstants) -> i64 {
    let mut sim = duel_match(combat, true);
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
    hp(&sim, 2)
}

#[test]
fn cloaked_target_is_not_attacked_when_injected() {
    assert_eq!(
        stealth_duel(stealth_combat()),
        200,
        "reason=cloaked_target_takes_no_damage"
    );
}

#[test]
fn stealth_default_neutral_still_attacks() {
    assert_eq!(
        stealth_duel(CombatConstants::default()),
        160,
        "reason=neutral_cloaked_target_takes_full_damage"
    );
}

/// 形态①不变量：正式注入态隐身目标 MUST 零掉血。
fn stealth_is_effective(value: i64) -> bool {
    value == 200
}

#[test]
fn reverse_validation_stealth_formal_passes_the_assertion() {
    assert!(
        stealth_is_effective(stealth_duel(stealth_combat())),
        "reason=formal_stealth_is_effective"
    );
}

#[test]
fn reverse_validation_stealth_neutral_degenerate_fails_the_same_assertion() {
    let formal = stealth_duel(stealth_combat());
    let degenerate = stealth_duel(CombatConstants::default());
    assert!(stealth_is_effective(formal), "reason=formal_still_passes");
    assert!(
        !stealth_is_effective(degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}

// ---------------------------------------------------------------------------
// R11.1：摧毁对手全部建筑判胜
// ---------------------------------------------------------------------------

const BUILDING_DEF: DefId = 1;

/// 两活跃玩家对局：player 1 经 `Train` 造出一座 `speed_raw == 0` 的建筑，
/// player 2 只有普通单位、无建筑。`Gather` 同时为两玩家登记经济槽位。
fn victory_match(combat: CombatConstants) -> RtsMatch {
    let tower = UnitDef {
        hp: 200,
        mana: 0,
        speed_raw: 0,
        damage: 0,
        range_raw: 0,
        supply: 0,
        train_frames: 1,
    };
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = combat;
    let defs = FrozenDefinitions::new(
        vec![(BUILDING_DEF, tower)],
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .unwrap()
    .with_melee_mechanisms(constants);
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    let mut sim = RtsMatch::create_with_definitions(
        config,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        defs,
    );
    for (player, x) in [(1u8, 0i64), (2u8, 1i64)] {
        sim.submit_command(Command::new(
            Frame::new(0),
            player,
            1,
            CommandKind::Spawn {
                x: fixed(x),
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
    sim.step();
    for unit in [1u64, 2u64] {
        let player = unit as u8;
        sim.submit_gameplay_command(GameplayCommand::new(
            Frame::new(1),
            player,
            1,
            GameplayCommandKind::Gather {
                unit: EntityId::new(unit).unwrap(),
                mine: EntityId::NONE,
            },
        ))
        .expect("reason=valid_gather");
    }
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        1,
        2,
        GameplayCommandKind::Train {
            producer: EntityId::new(1).unwrap(),
            unit_def: BUILDING_DEF,
            is_building: true,
        },
    ))
    .expect("reason=valid_train");
    for _ in 0..6 {
        sim.step(); // frame 2 完成生产，之后 resolve_victory 逐帧判定
    }
    sim
}

#[test]
fn victory_requires_buildings_resolves_when_injected() {
    let sim = victory_match(victory_combat());
    assert_eq!(
        winner(&sim),
        Some(1),
        "reason=player_with_surviving_building_wins"
    );
}

#[test]
fn victory_default_neutral_does_not_resolve_on_buildings() {
    let sim = victory_match(CombatConstants::default());
    assert_eq!(
        winner(&sim),
        None,
        "reason=neutral_keeps_active_player_count_rule"
    );
}

/// 形态①不变量：正式注入态 MUST 判 player 1 胜。
fn victory_is_effective(value: Option<u8>) -> bool {
    value == Some(1)
}

#[test]
fn reverse_validation_victory_formal_passes_the_assertion() {
    assert!(
        victory_is_effective(winner(&victory_match(victory_combat()))),
        "reason=formal_victory_is_effective"
    );
}

#[test]
fn reverse_validation_victory_neutral_degenerate_fails_the_same_assertion() {
    let formal = winner(&victory_match(victory_combat()));
    let degenerate = winner(&victory_match(CombatConstants::default()));
    assert!(victory_is_effective(formal), "reason=formal_still_passes");
    assert!(
        !victory_is_effective(degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}

#[test]
fn victory_and_stealth_are_deterministic_across_two_instances() {
    let mut a = victory_match(victory_combat());
    let mut b = victory_match(victory_combat());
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
    assert_eq!(winner(&a), winner(&b));
}

#[test]
fn victory_snapshot_roundtrip_preserves_state() {
    let original = victory_match(victory_combat());
    let snapshot = original.capture_snapshot();
    let content = snapshot.content_hash;
    // 同一内容哈希 + 同一静态世界恢复（与建局同源）。
    let restored = RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .unwrap();
    assert_eq!(winner(&original), winner(&restored));
    assert_eq!(original.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(original.first_difference(&restored), None);
}
