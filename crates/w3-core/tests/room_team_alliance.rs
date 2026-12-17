//! 房间队伍归属冻结常量段的权威结算 CPU 回归（合成 fixture、零资产）。
//!
//! `MeleeMechanismsConstants.player_teams` 由联机装配层把房间权威槽位冻结
//! 进定义层内容，经 `compute_defs_hash` 进 `defs_hash` / `content_hash`，
//! 权威结算的胜负判定（R11.1 / R11.4）与自动索敌（R8.1）只读消费。
//! 默认 `[0, 0]` 使每名玩家自成阵营，既有行为逐字节不变（ADR 0002）。
//!
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态通过、独立阵营退化态
//! 必失败，且带元断言防「缺陷态必失败」退化成恒真。

use w3_core::{
    CombatConstants, Command, CommandKind, DefId, EntityId, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, MeleeMechanismsConstants, RtsMatch, SCALE,
    SimFixed, StaticWorld, UnitDef,
};

fn fixed(value: i64) -> SimFixed {
    SimFixed::from_int(value).expect("reason=bounded_fixed_value")
}

fn definitions(teams: [u8; 2], combat: CombatConstants) -> FrozenDefinitions {
    let mechanisms = MeleeMechanismsConstants {
        player_teams: teams,
        combat,
        ..MeleeMechanismsConstants::default()
    };
    FrozenDefinitions::empty().with_melee_mechanisms(mechanisms)
}

fn match_with(teams: [u8; 2], combat: CombatConstants) -> RtsMatch {
    let defs = definitions(teams, combat);
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    RtsMatch::create_with_definitions(config, StaticWorld::open_world(16, 16, SimFixed::ONE), defs)
}

fn spawn(sim: &mut RtsMatch, player: u8, sequence: u32, x: i64, speed: i64, damage: i64) {
    sim.submit_command(Command::new(
        Frame::new(0),
        player,
        sequence,
        CommandKind::Spawn {
            x: fixed(x),
            y: fixed(0),
            hp: 200,
            speed: fixed(speed),
            attack_damage: damage,
            attack_range: fixed(10),
            unit_def: 0,
            facing: 0,
        },
    ))
    .expect("reason=valid_spawn");
}

fn winner(sim: &RtsMatch) -> Option<u8> {
    sim.capture_snapshot().gameplay.victory.winner
}

fn hp(sim: &RtsMatch, id: u64) -> i64 {
    sim.read_view()
        .entities
        .iter()
        .find(|entity| entity.id == id)
        .expect("reason=entity_exists")
        .hp
}

/// 队伍段 MUST 进 `content_hash`（改任一队伍编号即改变内容身份），
/// 且独立阵营与同队、不同队三者可分辨（元断言防恒真）。
#[test]
fn player_teams_enter_definitions_identity() {
    let solo = definitions([0, 0], CombatConstants::default()).content_hash();
    let allied = definitions([1, 1], CombatConstants::default()).content_hash();
    let opposed = definitions([1, 2], CombatConstants::default()).content_hash();
    assert_ne!(solo, allied, "reason=default_must_differ_from_allied");
    assert_ne!(allied, opposed, "reason=allied_must_differ_from_opposed");
    assert_ne!(solo, opposed, "reason=default_must_differ_from_opposed");
    let constants = definitions([1, 1], CombatConstants::default());
    assert_eq!(constants.melee_mechanisms().player_teams, [1, 1]);
    assert_eq!(constants.melee_mechanisms().alliance_key(1), 1);
    assert_eq!(constants.melee_mechanisms().alliance_key(2), 1);
    assert!(constants.melee_mechanisms().are_allies(1, 2));
    assert!(
        !definitions([0, 0], CombatConstants::default())
            .melee_mechanisms()
            .are_allies(1, 2)
    );
}

/// 两活跃玩家（开关关闭、都无建筑被摧毁）：同队共享胜负立即判胜，
/// 独立阵营沿用既有「仅剩一个活跃玩家」口径不判胜。
fn victory_match(teams: [u8; 2]) -> RtsMatch {
    let mut sim = match_with(teams, CombatConstants::default());
    spawn(&mut sim, 1, 1, 0, 3, 0);
    spawn(&mut sim, 2, 1, 1, 3, 0);
    sim.step();
    for unit in [1u64, 2u64] {
        sim.submit_gameplay_command(GameplayCommand::new(
            Frame::new(1),
            unit as u8,
            1,
            GameplayCommandKind::Gather {
                unit: EntityId::new(unit).unwrap(),
                mine: EntityId::NONE,
            },
        ))
        .expect("reason=valid_gather");
    }
    for _ in 0..3 {
        sim.step();
    }
    sim
}

/// 形态①不变量：同队注入态 MUST 判席 1 胜。
fn allied_victory_is_effective(value: Option<u8>) -> bool {
    value == Some(1)
}

#[test]
fn reverse_validation_allied_victory_formal_passes_the_assertion() {
    assert!(
        allied_victory_is_effective(winner(&victory_match([1, 1]))),
        "reason=formal_allied_victory_is_effective"
    );
}

#[test]
fn reverse_validation_allied_victory_solo_degenerate_fails_the_same_assertion() {
    let formal = winner(&victory_match([1, 1]));
    let degenerate = winner(&victory_match([0, 0]));
    assert!(
        allied_victory_is_effective(formal),
        "reason=formal_still_passes"
    );
    assert!(
        !allied_victory_is_effective(degenerate),
        "reason=solo_degenerate_must_fail"
    );
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}

/// 防御塔定义：`speed_raw == 0`（建筑）且有伤害，经 `Train` 生产。
/// `Spawn` 命令面要求 `speed > 0`，故塔只能走既有生产路径。
const TOWER_DEF: DefId = 9;

/// 防御塔自动索敌：席 1 的塔与席 2 的目标相邻，注入
/// `defense_auto_engage` 后每帧经 `nearest_enemy` 产出攻击对。
fn defense_match(teams: [u8; 2]) -> RtsMatch {
    let combat = CombatConstants {
        defense_auto_engage: true,
        defense_acquisition_range_raw: 10 * SCALE,
        ..CombatConstants::default()
    };
    let mechanisms = MeleeMechanismsConstants {
        player_teams: teams,
        combat,
        ..MeleeMechanismsConstants::default()
    };
    let tower = UnitDef {
        hp: 200,
        mana: 0,
        speed_raw: 0,
        damage: 40,
        range_raw: fixed(10).raw(),
        supply: 0,
        train_frames: 1,
    };
    let defs = FrozenDefinitions::new(vec![(TOWER_DEF, tower)], Vec::new(), Vec::new(), Vec::new())
        .unwrap()
        .with_melee_mechanisms(mechanisms);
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
    spawn(&mut sim, 1, 1, 0, 3, 0); // 生产者（席 1）
    spawn(&mut sim, 2, 1, 1, 3, 0); // 目标（席 2）
    sim.step();
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        1,
        1,
        GameplayCommandKind::Train {
            producer: EntityId::new(1).unwrap(),
            unit_def: TOWER_DEF,
            is_building: true,
        },
    ))
    .expect("reason=valid_train");
    for _ in 0..6 {
        sim.step();
    }
    sim
}

/// 形态①不变量：同队注入态目标 MUST 零掉血（友军不索敌）。
fn friendly_fire_is_blocked(value: i64) -> bool {
    value == 200
}

#[test]
fn reverse_validation_allied_defense_formal_passes_the_assertion() {
    assert!(
        friendly_fire_is_blocked(hp(&defense_match([1, 1]), 2)),
        "reason=formal_allied_defense_blocks_fire"
    );
}

#[test]
fn reverse_validation_allied_defense_solo_degenerate_fails_the_same_assertion() {
    let formal = hp(&defense_match([1, 1]), 2);
    let degenerate = hp(&defense_match([0, 0]), 2);
    assert!(
        friendly_fire_is_blocked(formal),
        "reason=formal_still_passes"
    );
    assert!(
        !friendly_fire_is_blocked(degenerate),
        "reason=solo_degenerate_must_take_damage"
    );
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}

/// 不同队伍编号（1 / 2）保持敌对：既有结算逐字节一致。
#[test]
fn opposed_teams_keep_hostile_behavior() {
    assert_eq!(winner(&victory_match([1, 2])), None);
    assert_eq!(hp(&defense_match([1, 2]), 2), hp(&defense_match([0, 0]), 2));
}
