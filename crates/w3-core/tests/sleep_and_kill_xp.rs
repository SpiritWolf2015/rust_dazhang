//! 块六 R8.4 野怪夜间睡眠抑制索敌 / R6.1 击杀敌方单位经验的 CPU 确定性回归。
//!
//! 复用 `creep_common` 夹具（合成原创整数、零文件 IO、零资产，ADR 0001 / 0004）：
//! R8.4 经真实 `SeedCreepCamp` → `SetCreepSleep` 登记 → 昼夜结算帧末产出
//! `sleeping_creeps` → `run_creep_ai` 下一帧消费；R6.1 经真实 `Attack` →
//! `resolve_attacks` → `settle_attack_death` 经验入账。注入路径
//! `FrozenDefinitions::with_melee_mechanisms(CombatConstants)`，**默认中性**
//! （开关关闭 / 基础经验 0）时既有行为逐字节一致。
//!
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态通过、中性退化态必失败，
//! 元断言防「缺陷态必失败」退化成恒真。

#[path = "creep_common/mod.rs"]
mod creep_common;

use w3_core::{
    CombatConstants, Command, CommandKind, EntityId, Frame, GameplayCommand, GameplayCommandKind,
    MatchConfig, MeleeMechanismsConstants, NEUTRAL_OWNER, RtsMatch, SYNTHETIC_FACTION_MECHANICS,
    SimFixed, StaticWorld,
};

const PLAYER_UNIT: u64 = 1;

fn sleep_combat() -> CombatConstants {
    CombatConstants {
        creep_sleep_blocks_attacks: true,
        ..CombatConstants::default()
    }
}

fn kill_xp_combat() -> CombatConstants {
    CombatConstants {
        kill_unit_xp: 25,
        ..CombatConstants::default()
    }
}

fn hp(sim: &RtsMatch, id: u64) -> i64 {
    sim.read_view()
        .entities
        .iter()
        .find(|entity| entity.id == id)
        .expect("reason=entity_exists")
        .hp
}

fn hero_xp(sim: &RtsMatch) -> i64 {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == PLAYER_UNIT)
        .expect("reason=hero_entity_exists")
        .gameplay
        .hero
        .expect("reason=hero_state_present")
        .xp
}

// ---------------------------------------------------------------------------
// R8.4：野怪夜间睡眠抑制主动索敌 / 攻击
// ---------------------------------------------------------------------------

/// 建局：注入短白昼 / 长夜晚让对局稳定进入夜间，并登记两只野怪夜间睡眠。
/// 玩家单位高生命值、无主动攻击，只作野怪索敌目标。
fn night_match(combat: CombatConstants) -> RtsMatch {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = combat;
    let mut faction = SYNTHETIC_FACTION_MECHANICS;
    faction.day_frames = 1;
    faction.night_frames = 100_000;
    let frozen = creep_common::defs()
        .with_faction_mechanics(faction)
        .with_melee_mechanisms(constants);
    let content = frozen.content_hash();
    let config = MatchConfig {
        seed: creep_common::SEED,
        logic_fps: 30,
        content_hash: content,
    };
    let mut sim = RtsMatch::create_with_definitions(config, StaticWorld::default(), frozen);
    sim.submit_command(creep_common::spawn(
        creep_common::HOME_X,
        creep_common::HOME_Y,
        1000,
        0,
    ))
    .expect("reason=valid_player_spawn");
    sim.submit_gameplay_command(creep_common::seed_camp(
        0,
        creep_common::CAMP_ID,
        creep_common::CAMP_SCRIPT,
    ))
    .expect("reason=valid_seed_camp");
    for (index, creep) in creep_common::creep_ids().iter().enumerate() {
        sim.submit_gameplay_command(GameplayCommand::new(
            Frame::new(0),
            NEUTRAL_OWNER,
            (index + 2) as u32,
            GameplayCommandKind::SetCreepSleep {
                creep: *creep,
                sleeps_at_night: true,
            },
        ))
        .expect("reason=valid_set_creep_sleep");
    }
    sim
}

/// 推进到夜晚稳定后，再取一段夜晚窗口内的玩家单位生命下降量。
fn night_hp_drop(combat: CombatConstants) -> i64 {
    let mut sim = night_match(combat);
    for _ in 0..6 {
        sim.step(); // 第 1 帧末切夜，帧末结算产出 sleeping_creeps
    }
    let start = hp(&sim, PLAYER_UNIT);
    for _ in 0..6 {
        sim.step();
    }
    start.saturating_sub(hp(&sim, PLAYER_UNIT))
}

#[test]
fn creep_sleep_blocks_attacks_when_injected() {
    assert_eq!(
        night_hp_drop(sleep_combat()),
        0,
        "reason=sleeping_creeps_stop_attacking"
    );
}

#[test]
fn creep_sleep_default_neutral_keeps_attacking() {
    assert!(
        night_hp_drop(CombatConstants::default()) > 0,
        "reason=neutral_creeps_keep_attacking_at_night"
    );
}

/// 形态①不变量：正式注入态夜晚窗口内 MUST 零掉血。
fn sleep_is_effective(drop: i64) -> bool {
    drop == 0
}

#[test]
fn reverse_validation_sleep_formal_passes_the_assertion() {
    assert!(
        sleep_is_effective(night_hp_drop(sleep_combat())),
        "reason=formal_sleep_is_effective"
    );
}

#[test]
fn reverse_validation_sleep_neutral_degenerate_fails_the_same_assertion() {
    let formal = night_hp_drop(sleep_combat());
    let degenerate = night_hp_drop(CombatConstants::default());
    assert!(sleep_is_effective(formal), "reason=formal_still_passes");
    assert!(
        !sleep_is_effective(degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}

#[test]
fn creep_sleep_is_deterministic_across_two_instances() {
    let mut a = night_match(sleep_combat());
    let mut b = night_match(sleep_combat());
    let mut hashes = Vec::new();
    for frame in 0..12u64 {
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

// ---------------------------------------------------------------------------
// R6.1：击杀敌方（非野怪）单位经验授予
// ---------------------------------------------------------------------------

/// 干净对局：id1（player 1，经快照恢复标记为英雄）/ id2（player 2，普通单位）。
fn duel_match(combat: CombatConstants) -> (RtsMatch, u64) {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = combat;
    let frozen = creep_common::defs().with_melee_mechanisms(constants);
    let content = frozen.content_hash();
    let config = MatchConfig {
        seed: creep_common::SEED,
        logic_fps: 30,
        content_hash: content,
    };
    let mut sim = RtsMatch::create_with_definitions(config, StaticWorld::default(), frozen);
    sim.submit_command(creep_common::spawn(
        creep_common::HOME_X,
        creep_common::HOME_Y,
        100,
        100,
    ))
    .expect("reason=valid_hero_spawn");
    sim.submit_command(Command::new(
        Frame::new(0),
        creep_common::OTHER_PLAYER,
        1,
        CommandKind::Spawn {
            x: SimFixed::from_raw(creep_common::HOME_X),
            y: SimFixed::from_raw(creep_common::HOME_Y),
            hp: 30,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 0,
            attack_range: SimFixed::from_int(100).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    ))
    .expect("reason=valid_target_spawn");
    sim.step();
    let sim = creep_common::with_hero(sim, content);
    (sim, content)
}

fn kill_xp_of(combat: CombatConstants) -> i64 {
    let (mut sim, _) = duel_match(combat);
    sim.submit_command(Command::new(
        Frame::new(1),
        creep_common::PLAYER,
        1,
        CommandKind::Attack {
            attacker: EntityId::new(PLAYER_UNIT).unwrap(),
            target: EntityId::new(2).unwrap(),
        },
    ))
    .expect("reason=valid_attack");
    sim.step();
    hero_xp(&sim)
}

#[test]
fn kill_unit_xp_is_credited_when_injected() {
    assert_eq!(
        kill_xp_of(kill_xp_combat()),
        25,
        "reason=kill_credits_base_xp_to_killer_hero"
    );
}

#[test]
fn kill_unit_xp_default_neutral_keeps_zero() {
    assert_eq!(
        kill_xp_of(CombatConstants::default()),
        0,
        "reason=neutral_credits_no_kill_xp"
    );
}

/// 击杀野怪 MUST NOT 重复授予 `kill_unit_xp`（经验由 `settle_creep_deaths`
/// 单独结算）。注入 / 中性两态的英雄经验必须逐字节相等。
fn creep_kill_xp(combat: CombatConstants) -> i64 {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = combat;
    let frozen = creep_common::defs().with_melee_mechanisms(constants);
    let content = frozen.content_hash();
    let config = MatchConfig {
        seed: creep_common::SEED,
        logic_fps: 30,
        content_hash: content,
    };
    let mut sim = RtsMatch::create_with_definitions(config, StaticWorld::default(), frozen);
    sim.submit_command(creep_common::spawn(
        creep_common::HOME_X,
        creep_common::HOME_Y,
        100,
        100,
    ))
    .expect("reason=valid_spawn");
    sim.submit_gameplay_command(creep_common::seed_camp(
        0,
        creep_common::CAMP_ID,
        creep_common::CAMP_SCRIPT,
    ))
    .expect("reason=valid_seed_camp");
    sim.step();
    let mut sim = creep_common::with_hero(sim, content);
    creep_common::kill_both_and_settle(&mut sim, 1);
    hero_xp(&sim)
}

#[test]
fn creep_kill_does_not_double_credit_kill_unit_xp() {
    assert_eq!(
        creep_kill_xp(kill_xp_combat()),
        creep_kill_xp(CombatConstants::default()),
        "reason=creep_xp_is_only_settled_by_creep_deaths"
    );
}

/// 形态①不变量：正式注入态击杀敌方单位 MUST 授予经验。
fn kill_xp_is_effective(xp: i64) -> bool {
    xp == 25
}

#[test]
fn reverse_validation_kill_xp_formal_passes_the_assertion() {
    assert!(
        kill_xp_is_effective(kill_xp_of(kill_xp_combat())),
        "reason=formal_kill_xp_is_effective"
    );
}

#[test]
fn reverse_validation_kill_xp_neutral_degenerate_fails_the_same_assertion() {
    let formal = kill_xp_of(kill_xp_combat());
    let degenerate = kill_xp_of(CombatConstants::default());
    assert!(kill_xp_is_effective(formal), "reason=formal_still_passes");
    assert!(
        !kill_xp_is_effective(degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}

#[test]
fn kill_unit_xp_is_deterministic_across_two_instances() {
    let (mut a, _) = duel_match(kill_xp_combat());
    let (mut b, _) = duel_match(kill_xp_combat());
    for sim in [&mut a, &mut b] {
        sim.submit_command(Command::new(
            Frame::new(1),
            creep_common::PLAYER,
            1,
            CommandKind::Attack {
                attacker: EntityId::new(PLAYER_UNIT).unwrap(),
                target: EntityId::new(2).unwrap(),
            },
        ))
        .expect("reason=valid_attack");
    }
    for _ in 0..6 {
        a.step();
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=diverged_at_{:?}",
            a.first_difference(&b)
        );
        assert_eq!(a.first_difference(&b), None);
    }
    assert_eq!(hero_xp(&a), hero_xp(&b));
}

#[test]
fn kill_unit_xp_snapshot_roundtrip_preserves_state() {
    let (mut original, content) = duel_match(kill_xp_combat());
    original
        .submit_command(Command::new(
            Frame::new(1),
            creep_common::PLAYER,
            1,
            CommandKind::Attack {
                attacker: EntityId::new(PLAYER_UNIT).unwrap(),
                target: EntityId::new(2).unwrap(),
            },
        ))
        .expect("reason=valid_attack");
    original.step();
    let snapshot = original.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content).unwrap();
    assert_eq!(hero_xp(&original), hero_xp(&restored));
    assert_eq!(original.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(original.first_difference(&restored), None);
}
