//! 块二四个已核 Melee 机制的 CPU 确定性回归（R3.2 / R5.4 / R5.6 / R4.5）。
//!
//! 全部为合成 fixture（编译期原创整数），不读任何真实导出数据、不入库
//! （ADR 0001 / 0004）。注入路径：`FrozenDefinitions::with_melee_mechanisms`
//! 把 `MeleeMechanismsConstants.combat` 冻结进对局；默认中性时四个机制
//! 不改变既有行为，注入真值后逐个生效。
//!
//! 含 `CODEBUDDY.md §5` 形态①反向验证：缺陷态（漏注入 / 中性）MUST 失败
//! 同一断言、正式态 MUST 通过，元断言防「缺陷态必失败」退化成恒真。

use w3_core::{
    AttackMode, CombatConstants, Command, CommandKind, EntityId, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, MeleeMechanismsConstants, RtsMatch, SCALE,
    SimFixed, StaticWorld, UnitDef,
};

fn fixed(value: i64) -> SimFixed {
    SimFixed::from_int(value).expect("reason=bounded_fixed_value")
}

fn defs_with_combat(combat: CombatConstants) -> FrozenDefinitions {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = combat;
    FrozenDefinitions::empty().with_melee_mechanisms(constants)
}

fn match_with(combat: CombatConstants) -> RtsMatch {
    let defs = defs_with_combat(combat);
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    RtsMatch::create_with_definitions(config, StaticWorld::open_world(16, 16, SimFixed::ONE), defs)
}

#[allow(clippy::too_many_arguments)]
fn spawn(
    sim: &mut RtsMatch,
    frame: u64,
    player: u8,
    seq: u32,
    x: i64,
    y: i64,
    hp: i64,
    speed: i64,
    damage: i64,
    range: i64,
) {
    sim.submit_command(Command::new(
        Frame::new(frame),
        player,
        seq,
        CommandKind::Spawn {
            x: fixed(x),
            y: fixed(y),
            hp,
            speed: fixed(speed),
            attack_damage: damage,
            attack_range: fixed(range),
            unit_def: 0,
            facing: 0,
        },
    ))
    .expect("reason=valid_spawn");
}

fn hp(sim: &RtsMatch, id: u64) -> i64 {
    sim.read_view()
        .entities
        .iter()
        .find(|e| e.id == id)
        .expect("reason=entity_exists")
        .hp
}

fn x_of(sim: &RtsMatch, id: u64) -> i64 {
    sim.read_view()
        .entities
        .iter()
        .find(|e| e.id == id)
        .expect("reason=entity_exists")
        .x
}

fn attack(sim: &mut RtsMatch, frame: u64, player: u8, seq: u32, from: u64, to: u64) {
    sim.submit_command(Command::new(
        Frame::new(frame),
        player,
        seq,
        CommandKind::Attack {
            attacker: EntityId::new(from).unwrap(),
            target: EntityId::new(to).unwrap(),
        },
    ))
    .expect("reason=valid_attack");
}

/// R5.4 溅射脚本：attacker(id1,owner1) / primary(id2,owner2) /
/// secondary(id3,owner2) 同处一地附近，frame1 一次 Attack。
fn splash_script(sim: &mut RtsMatch) {
    spawn(sim, 0, 1, 1, 0, 0, 200, 3, 100, 100);
    spawn(sim, 0, 2, 1, 1, 0, 200, 3, 0, 100);
    spawn(sim, 0, 2, 2, 2, 0, 200, 3, 0, 100);
    sim.step(); // frame 0 装配
    attack(sim, 1, 1, 2, 1, 2);
    sim.step(); // frame 1 结算
}

fn splash_combat() -> CombatConstants {
    CombatConstants {
        attack_modes: [
            AttackMode::Normal,
            AttackMode::Splash,
            AttackMode::Normal,
            AttackMode::Normal,
            // 块三十维度 7：新增攻击类型码 4..6 取中性 Normal。
            AttackMode::Normal,
            AttackMode::Normal,
            AttackMode::Normal,
        ],
        splash_radius_raw: 10 * SCALE,
        splash_falloff_percent: 50,
        ..CombatConstants::default()
    }
}

#[test]
fn splash_damage_hits_nearby_enemy_when_injected() {
    let mut sim = match_with(splash_combat());
    splash_script(&mut sim);
    assert_eq!(hp(&sim, 2), 100, "reason=primary_takes_full_damage");
    assert_eq!(hp(&sim, 3), 150, "reason=secondary_takes_half_splash");
}

#[test]
fn splash_default_neutral_does_not_hit_secondary() {
    let mut sim = match_with(CombatConstants::default());
    splash_script(&mut sim);
    assert_eq!(hp(&sim, 2), 100, "reason=primary_takes_full_damage");
    assert_eq!(hp(&sim, 3), 200, "reason=neutral_has_no_splash");
}

/// 形态①不变量：正式注入态 MUST 让副目标掉血、中性态 MUST 不掉血。
fn splash_is_effective(sim: &RtsMatch) -> bool {
    hp(sim, 2) == 100 && hp(sim, 3) == 150
}

#[test]
fn reverse_validation_splash_formal_passes_the_assertion() {
    let mut sim = match_with(splash_combat());
    splash_script(&mut sim);
    assert!(
        splash_is_effective(&sim),
        "reason=formal_splash_is_effective"
    );
}

#[test]
fn reverse_validation_splash_omitted_injection_fails_the_same_assertion() {
    let mut formal = match_with(splash_combat());
    splash_script(&mut formal);
    let mut degenerate = match_with(CombatConstants::default());
    splash_script(&mut degenerate);
    assert!(splash_is_effective(&formal), "reason=formal_still_passes");
    assert!(
        !splash_is_effective(&degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        hp(&formal, 3),
        hp(&degenerate, 3),
        "reason=degenerate_must_differ_from_formal"
    );
}

#[test]
fn bounce_damage_decrements_across_stable_target_order() {
    let combat = CombatConstants {
        attack_modes: [
            AttackMode::Normal,
            AttackMode::Bounce,
            AttackMode::Normal,
            AttackMode::Normal,
            // 块三十维度 7：新增攻击类型码 4..6 取中性 Normal。
            AttackMode::Normal,
            AttackMode::Normal,
            AttackMode::Normal,
        ],
        splash_radius_raw: 10 * SCALE,
        bounce_targets: 2,
        bounce_falloff_percent: 50,
        ..CombatConstants::default()
    };
    let mut sim = match_with(combat);
    spawn(&mut sim, 0, 1, 1, 0, 0, 200, 3, 100, 100);
    spawn(&mut sim, 0, 2, 1, 1, 0, 200, 3, 0, 100);
    spawn(&mut sim, 0, 2, 2, 2, 0, 200, 3, 0, 100);
    spawn(&mut sim, 0, 2, 3, 3, 0, 200, 3, 0, 100);
    sim.step();
    attack(&mut sim, 1, 1, 2, 1, 2);
    sim.step();
    assert_eq!(hp(&sim, 2), 100, "reason=primary_takes_full_damage");
    assert_eq!(hp(&sim, 3), 150, "reason=first_bounce_half");
    assert_eq!(hp(&sim, 4), 175, "reason=second_bounce_quarter");
}

fn gather_script(sim: &mut RtsMatch) {
    spawn(sim, 0, 1, 1, 0, 0, 100, 3, 0, 0);
    sim.step(); // frame 0 装配
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        1,
        1,
        GameplayCommandKind::Gather {
            unit: EntityId::new(1).unwrap(),
            mine: EntityId::NONE,
        },
    ))
    .expect("reason=valid_gather");
    sim.step(); // frame 1 执行 gather
}

fn upkeep_combat() -> CombatConstants {
    CombatConstants {
        gather_gold_base: 10,
        upkeep_low_threshold: 0,
        upkeep_high_threshold: i64::MAX,
        upkeep_low_percent: 50,
        upkeep_high_percent: 100,
        ..CombatConstants::default()
    }
}

#[test]
fn upkeep_reduces_gather_gain_when_injected() {
    let mut sim = match_with(upkeep_combat());
    gather_script(&mut sim);
    assert_eq!(
        sim.player_resources(1),
        Some((5, 0)),
        "reason=upkeep_halves_gather_gain"
    );
}

#[test]
fn upkeep_default_neutral_keeps_gather_gain_one() {
    let mut sim = match_with(CombatConstants::default());
    gather_script(&mut sim);
    assert_eq!(
        sim.player_resources(1),
        Some((1, 0)),
        "reason=neutral_gather_gain_is_one"
    );
}

/// R5.6 空中单位：第 3 列整列动态占地把地面单位挡住，注入 flying 后穿越。
fn flying_script(sim: &mut RtsMatch) {
    spawn(sim, 0, 1, 1, 0, 0, 100, 3, 0, 0);
    sim.step(); // frame 0 装配
    // frame 1：封 x=3 整列（y=0..16），并命令单位移动到 (8,0)。
    sim.submit_command(Command::new(
        Frame::new(1),
        1,
        2,
        CommandKind::SetObstacle {
            id: 1,
            x: 3,
            y: 0,
            w: 1,
            h: 16,
        },
    ))
    .unwrap();
    sim.submit_command(Command::new(
        Frame::new(1),
        1,
        3,
        CommandKind::Move {
            entity: EntityId::new(1).unwrap(),
            x: fixed(8),
            y: fixed(0),
            group: 0,
            append: false,
        },
    ))
    .unwrap();
    for _ in 0..200 {
        sim.step();
    }
}

#[test]
fn flying_unit_crosses_obstacles_while_ground_unit_is_blocked() {
    let combat = CombatConstants {
        // 块三十维度 7：新增攻击类型码 4..6 取中性 false（回落派生不命中）。
        flying_by_attack_type: [false, true, false, false, false, false, false],
        ..CombatConstants::default()
    };
    let mut air = match_with(combat);
    flying_script(&mut air);
    let mut ground = match_with(CombatConstants::default());
    flying_script(&mut ground);
    // 空中单位直线穿越，地面单位被整列障碍挡住、x 明显落后。
    assert!(
        x_of(&air, 1) > x_of(&ground, 1),
        "reason=flying_crosses_wall_ground_does_not"
    );
    assert!(
        x_of(&air, 1) >= 7 * SCALE,
        "reason=flying_reaches_goal air_x={} ground_x={} scale={}",
        x_of(&air, 1),
        x_of(&ground, 1),
        SCALE
    );
}

/// R4.5 防御建筑：经既有 `Train { is_building: true }` 生产一个 speed=0
/// 且有攻击力的塔（id3），敌人 id2 在塔索敌 / 攻击半径内。
fn defense_defs(combat: CombatConstants) -> RtsMatch {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = combat;
    let tower_def = UnitDef {
        hp: 200,
        mana: 0,
        speed_raw: 0,
        damage: 10,
        range_raw: fixed(10).raw(),
        supply: 0,
        train_frames: 2,
    };
    let defs = FrozenDefinitions::new(vec![(1, tower_def)], Vec::new(), Vec::new(), Vec::new())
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
    spawn(&mut sim, 0, 1, 1, 0, 0, 100, 3, 0, 0);
    spawn(&mut sim, 0, 2, 1, 2, 0, 200, 3, 0, 0);
    sim.step(); // frame 0 装配（id1=producer / id2=enemy）
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        1,
        1,
        GameplayCommandKind::Train {
            producer: EntityId::new(1).unwrap(),
            unit_def: 1,
            is_building: true,
        },
    ))
    .unwrap();
    for _ in 0..3 {
        sim.step(); // frame 1 入队 / frame 2 递减 / frame 3 完成，塔=id3
    }
    sim
}

fn defense_combat() -> CombatConstants {
    CombatConstants {
        defense_auto_engage: true,
        defense_acquisition_range_raw: 10 * SCALE,
        ..CombatConstants::default()
    }
}

#[test]
fn defense_building_auto_engages_when_injected() {
    let mut sim = defense_defs(defense_combat());
    for _ in 0..5 {
        sim.step();
    }
    assert!(
        hp(&sim, 2) < 200,
        "reason=injected_defense_tower_auto_attacks"
    );
}

#[test]
fn defense_building_neutral_does_not_auto_engage() {
    let mut sim = defense_defs(CombatConstants::default());
    for _ in 0..5 {
        sim.step();
    }
    assert_eq!(
        hp(&sim, 2),
        200,
        "reason=neutral_defense_tower_does_not_attack"
    );
}

#[test]
fn combat_mechanics_are_deterministic_across_two_instances() {
    let mut a = match_with(splash_combat());
    let mut b = match_with(splash_combat());
    let mut hashes = Vec::new();
    for frame in 0..12u64 {
        if frame == 0 {
            spawn(&mut a, 0, 1, 1, 0, 0, 200, 3, 100, 100);
            spawn(&mut a, 0, 2, 1, 1, 0, 200, 3, 0, 100);
            spawn(&mut a, 0, 2, 2, 2, 0, 200, 3, 0, 100);
            spawn(&mut b, 0, 1, 1, 0, 0, 200, 3, 100, 100);
            spawn(&mut b, 0, 2, 1, 1, 0, 200, 3, 0, 100);
            spawn(&mut b, 0, 2, 2, 2, 0, 200, 3, 0, 100);
        }
        if frame == 1 {
            attack(&mut a, 1, 1, 2, 1, 2);
            attack(&mut b, 1, 1, 2, 1, 2);
        }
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
}

/// 汇总形态①反向验证：三处「注入生效 / 中性退化」MUST 可分辨，
/// 元断言防「缺陷态必失败」退化成恒真。
#[test]
fn reverse_validation_all_three_injections_formal_vs_neutral_differ() {
    let mut splash_formal = match_with(splash_combat());
    splash_script(&mut splash_formal);
    let mut splash_neutral = match_with(CombatConstants::default());
    splash_script(&mut splash_neutral);

    let mut upkeep_formal = match_with(upkeep_combat());
    gather_script(&mut upkeep_formal);
    let mut upkeep_neutral = match_with(CombatConstants::default());
    gather_script(&mut upkeep_neutral);

    let mut defense_formal = defense_defs(defense_combat());
    for _ in 0..5 {
        defense_formal.step();
    }
    let mut defense_neutral = defense_defs(CombatConstants::default());
    for _ in 0..5 {
        defense_neutral.step();
    }

    assert!(splash_is_effective(&splash_formal), "reason=splash_formal");
    assert!(
        !splash_is_effective(&splash_neutral),
        "reason=splash_neutral_must_fail"
    );
    assert_eq!(upkeep_formal.player_resources(1), Some((5, 0)));
    assert_eq!(upkeep_neutral.player_resources(1), Some((1, 0)));
    assert!(hp(&defense_formal, 2) < 200, "reason=defense_formal");
    assert_eq!(
        hp(&defense_neutral, 2),
        200,
        "reason=defense_neutral_must_fail"
    );

    // 元断言：三者正式态与中性态 MUST 各自可分辨。
    assert_ne!(hp(&splash_formal, 3), hp(&splash_neutral, 3));
    assert_ne!(
        upkeep_formal.player_resources(1),
        upkeep_neutral.player_resources(1)
    );
    assert_ne!(hp(&defense_formal, 2), hp(&defense_neutral, 2));
}
