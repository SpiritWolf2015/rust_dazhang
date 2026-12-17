//! 块三 R6.1 经验自动升级 / 等级上限 / R6.4 升级属性成长的 CPU 确定性回归。
//!
//! 复用 `creep_common` 夹具（合成原创整数、零文件 IO、零资产、ADR 0001 / 0004）：
//! 经真实 `SeedCreepCamp` → 击杀 → `settle_creep_deaths` 经验入账 →
//! `hero_tiers` 登记 → 整轮结算末尾的升级触发抬等级并施加成长。
//! 注入路径 `FrozenDefinitions::with_melee_mechanisms(CombatConstants)`，
//! **默认中性**（auto_level 关闭 / 无上限 / 成长 0）时既有行为逐字节一致。
//!
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态通过、中性退化态必失败，
//! 元断言防「缺陷态必失败」退化成恒真。

#[path = "creep_common/mod.rs"]
mod creep_common;

use w3_core::{
    CombatConstants, Command, CommandKind, EntityId, Frame, GameplayCommand, GameplayCommandKind,
    MatchConfig, MeleeMechanismsConstants, RtsMatch, SimFixed, StaticWorld,
};

const HERO: u64 = 1;

fn match_with(combat: CombatConstants) -> (RtsMatch, u64) {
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
    // 经真实快照 / 恢复生产路径把玩家单位标记为英雄（defs 注入随快照保留）。
    let sim = creep_common::with_hero(sim, content);
    (sim, content)
}

/// 返回 `(等级, max_hp, attack_damage)`，从只读快照派生。
fn hero(sim: &RtsMatch) -> (u32, i64, i64) {
    let snapshot = sim.capture_snapshot();
    let record = snapshot
        .positions
        .iter()
        .find(|record| record.entity == HERO)
        .expect("reason=hero_entity_exists");
    (
        record
            .gameplay
            .hero
            .expect("reason=hero_state_present")
            .level,
        record.max_hp,
        record.attack_damage,
    )
}

fn progression_combat() -> CombatConstants {
    CombatConstants {
        hero_auto_level: true,
        hero_level_cap: 10,
        hero_hp_per_level: 10,
        hero_damage_per_level: 3,
        hero_mana_per_level: 5,
        ..CombatConstants::default()
    }
}

#[test]
fn hero_auto_level_raises_level_and_applies_attribute_growth() {
    let (mut sim, _) = match_with(progression_combat());
    let before = hero(&sim);
    creep_common::kill_both_and_settle(&mut sim, 1);
    let after = hero(&sim);
    assert!(after.0 > before.0, "reason=experience_raises_hero_level");
    assert!(after.1 > before.1, "reason=level_up_grows_max_hp");
    assert!(after.2 > before.2, "reason=level_up_grows_attack_damage");
}

#[test]
fn hero_auto_level_default_neutral_keeps_existing_tier_behavior() {
    let (mut sim, _) = match_with(CombatConstants::default());
    creep_common::kill_both_and_settle(&mut sim, 1);
    let after = hero(&sim);
    // 默认中性保持 p18 既有「抬等级到档位」行为，但不施加属性成长 / 上限。
    assert!(after.0 > 1, "reason=neutral_keeps_existing_tier_leveling");
    assert_eq!(after.1, 100, "reason=neutral_has_no_attribute_growth");
    assert_eq!(after.2, 100, "reason=neutral_has_no_damage_growth");
}

#[test]
fn hero_level_cap_limits_level() {
    let combat = CombatConstants {
        hero_level_cap: 2,
        ..progression_combat()
    };
    let (mut sim, _) = match_with(combat);
    creep_common::kill_both_and_settle(&mut sim, 1);
    assert_eq!(hero(&sim).0, 2, "reason=level_cap_clamps_registered_tier");
}

#[test]
fn explicit_level_up_respects_cap_and_grows_attributes() {
    let combat = CombatConstants {
        hero_auto_level: false,
        hero_level_cap: 3,
        hero_hp_per_level: 10,
        hero_damage_per_level: 3,
        ..CombatConstants::default()
    };
    let (mut sim, _) = match_with(combat);
    // 连提 5 次显式命令：等级上限 3 只允许从 1 升 2 次，成长只施加 2 次。
    for sequence in 1..=5u32 {
        sim.submit_gameplay_command(GameplayCommand::new(
            Frame::new(1),
            creep_common::PLAYER,
            sequence,
            GameplayCommandKind::LevelUpHero {
                hero: EntityId::new(HERO).unwrap(),
            },
        ))
        .expect("reason=valid_level_up_command");
    }
    sim.step();
    let after = hero(&sim);
    assert_eq!(after.0, 3, "reason=explicit_level_up_stops_at_cap");
    assert_eq!(after.1, 120, "reason=two_levels_of_hp_growth");
    assert_eq!(after.2, 106, "reason=two_levels_of_damage_growth");
}

/// 形态①不变量：正式注入态 MUST 抬等级并施加属性成长，中性态
/// MUST 保持 p18 既有抬档（不成长）。
fn progression_is_effective(sim: &RtsMatch) -> bool {
    let (level, max_hp, damage) = hero(sim);
    level > 1 && max_hp > 100 && damage > 100
}

#[test]
fn reverse_validation_formal_passes_the_assertion() {
    let (mut sim, _) = match_with(progression_combat());
    creep_common::kill_both_and_settle(&mut sim, 1);
    assert!(
        progression_is_effective(&sim),
        "reason=formal_progression_is_effective"
    );
}

#[test]
fn reverse_validation_neutral_degenerate_fails_the_same_assertion() {
    let (mut formal, _) = match_with(progression_combat());
    creep_common::kill_both_and_settle(&mut formal, 1);
    let (mut degenerate, _) = match_with(CombatConstants::default());
    creep_common::kill_both_and_settle(&mut degenerate, 1);
    assert!(
        progression_is_effective(&formal),
        "reason=formal_still_passes"
    );
    assert!(
        !progression_is_effective(&degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        hero(&formal),
        hero(&degenerate),
        "reason=degenerate_must_differ_from_formal"
    );
}

#[test]
fn hero_progression_is_deterministic_across_two_instances() {
    let (mut a, _) = match_with(progression_combat());
    let (mut b, _) = match_with(progression_combat());
    let mut hashes = Vec::new();
    for frame in 1..8u64 {
        if frame == 1 {
            creep_common::kill_both_and_settle(&mut a, 1);
            creep_common::kill_both_and_settle(&mut b, 1);
        } else if frame % 2 == 0 {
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

#[test]
fn snapshot_roundtrip_preserves_progression_state() {
    let (mut original, content) = match_with(progression_combat());
    creep_common::kill_both_and_settle(&mut original, 1);
    let snapshot = original.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content).unwrap();
    assert_eq!(hero(&original), hero(&restored));
    assert_eq!(original.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(original.first_difference(&restored), None);
}

#[test]
fn progression_injection_changes_content_hash() {
    let (_, formal_content) = match_with(progression_combat());
    let (_, neutral_content) = match_with(CombatConstants::default());
    assert_ne!(
        formal_content, neutral_content,
        "reason=hero_constants_enter_defs_hash"
    );
}

// ---------------------------------------------------------------------------
// 块四：R6.4 三属性派生 / 护甲减伤
// ---------------------------------------------------------------------------

/// 英雄（id1）作为受击目标、普通单位（id2）作为攻击者的干净对局；
/// 经 `with_hero` 真实快照 / 恢复路径把 id1 标记为 1 级英雄。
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
    sim.submit_command(Command::new(
        Frame::new(0),
        1,
        1,
        CommandKind::Spawn {
            x: SimFixed::from_raw(0),
            y: SimFixed::from_raw(0),
            hp: 200,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 40,
            attack_range: SimFixed::from_int(100).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    ))
    .expect("reason=valid_hero_spawn");
    sim.submit_command(Command::new(
        Frame::new(0),
        2,
        1,
        CommandKind::Spawn {
            x: SimFixed::from_raw(creep_common::SCALE),
            y: SimFixed::from_raw(0),
            hp: 200,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 40,
            attack_range: SimFixed::from_int(100).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    ))
    .expect("reason=valid_attacker_spawn");
    sim.step();
    let sim = creep_common::with_hero(sim, content);
    (sim, content)
}

fn hero_hp(sim: &RtsMatch) -> i64 {
    sim.read_view()
        .entities
        .iter()
        .find(|entity| entity.id == HERO)
        .expect("reason=hero_entity_exists")
        .hp
}

fn hero_mana(sim: &RtsMatch) -> i64 {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == HERO)
        .expect("reason=hero_entity_exists")
        .gameplay
        .mana
}

/// 一次确定性攻击后的英雄最终生命值。
fn run_duel(combat: CombatConstants) -> i64 {
    let (mut sim, _) = duel_match(combat);
    sim.submit_command(Command::new(
        Frame::new(1),
        2,
        1,
        CommandKind::Attack {
            attacker: EntityId::new(2).unwrap(),
            target: EntityId::new(HERO).unwrap(),
        },
    ))
    .expect("reason=valid_attack");
    sim.step();
    hero_hp(&sim)
}

fn armor_combat() -> CombatConstants {
    CombatConstants {
        hero_agi_per_level: 2,
        armor_per_agi: 3,
        armor_reduction_percent_per_point: 5,
        ..CombatConstants::default()
    }
}

#[test]
fn armor_reduction_lowers_damage_against_hero() {
    // 1 级敏捷 = 1×2 = 2 → 护甲 = 2×3 = 6 → 减伤 = 6×5 = 30% → 伤害 ×70%。
    // 40 点基础伤害 → 28；中性态无减伤 → 40。
    assert_eq!(
        run_duel(armor_combat()),
        172,
        "reason=agility_derived_armor_reduces_incoming_damage"
    );
    assert_eq!(
        run_duel(CombatConstants::default()),
        160,
        "reason=neutral_takes_full_damage"
    );
}

#[test]
fn armor_reduction_is_capped_at_eighty_percent() {
    let combat = CombatConstants {
        hero_agi_per_level: 100,
        armor_per_agi: 100,
        armor_reduction_percent_per_point: 100,
        ..CombatConstants::default()
    };
    // 极端注入 MUST 封顶 80%（40 × 20% = 8），不出现免伤 / 负伤害。
    assert_eq!(run_duel(combat), 192, "reason=armor_reduction_is_capped");
}

#[test]
fn armor_reduction_does_not_apply_to_non_hero_targets() {
    // 反向让英雄打非英雄目标：护甲派生只作用于英雄目标，不受影响。
    let (mut sim, _) = duel_match(armor_combat());
    sim.submit_command(Command::new(
        Frame::new(1),
        1,
        1,
        CommandKind::Attack {
            attacker: EntityId::new(HERO).unwrap(),
            target: EntityId::new(2).unwrap(),
        },
    ))
    .unwrap();
    sim.step();
    let attacker_hp = sim
        .read_view()
        .entities
        .iter()
        .find(|entity| entity.id == 2)
        .unwrap()
        .hp;
    assert_eq!(attacker_hp, 160, "reason=non_hero_target_takes_full_damage");
}

fn attribute_combat() -> CombatConstants {
    CombatConstants {
        hero_auto_level: true,
        hero_level_cap: 10,
        hero_str_per_level: 2,
        hero_int_per_level: 3,
        hp_per_str: 5,
        mana_per_int: 4,
        ..CombatConstants::default()
    }
}

#[test]
fn attribute_growth_adds_hp_and_mana_on_level_up() {
    let (mut sim, _) = match_with(attribute_combat());
    let before_hp = hero(&sim).1;
    let before_mana = hero_mana(&sim);
    creep_common::kill_both_and_settle(&mut sim, 1);
    let levels = hero(&sim).0 - 1;
    assert!(levels > 0, "reason=hero_actually_leveled");
    // 每级力量 2 × hp_per_str 5 = 10、智力 3 × mana_per_int 4 = 12。
    assert_eq!(
        hero(&sim).1 - before_hp,
        i64::from(levels) * 10,
        "reason=strength_grows_max_hp_per_level"
    );
    assert_eq!(
        hero_mana(&sim) - before_mana,
        i64::from(levels) * 12,
        "reason=intelligence_grows_mana_per_level"
    );
}

/// 形态①不变量：注入护甲 MUST 让英雄比中性态少掉血。
fn armor_is_effective(injected_hp: i64, neutral_hp: i64) -> bool {
    injected_hp > neutral_hp
}

#[test]
fn reverse_validation_armor_formal_passes_the_assertion() {
    assert!(
        armor_is_effective(
            run_duel(armor_combat()),
            run_duel(CombatConstants::default())
        ),
        "reason=formal_armor_is_effective"
    );
}

#[test]
fn reverse_validation_armor_neutral_degenerate_fails_the_same_assertion() {
    let neutral_hp = run_duel(CombatConstants::default());
    let degenerate_hp = run_duel(CombatConstants::default());
    let formal_hp = run_duel(armor_combat());
    assert!(
        armor_is_effective(formal_hp, neutral_hp),
        "reason=formal_still_passes"
    );
    assert!(
        !armor_is_effective(degenerate_hp, neutral_hp),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal_hp, degenerate_hp,
        "reason=degenerate_must_differ_from_formal"
    );
}

#[test]
fn armor_reduction_is_deterministic_across_two_instances() {
    let mut a = duel_match(armor_combat()).0;
    let mut b = duel_match(armor_combat()).0;
    for sim in [&mut a, &mut b] {
        sim.submit_command(Command::new(
            Frame::new(1),
            2,
            1,
            CommandKind::Attack {
                attacker: EntityId::new(2).unwrap(),
                target: EntityId::new(HERO).unwrap(),
            },
        ))
        .unwrap();
    }
    for _ in 0..6 {
        a.step();
        b.step();
        assert_eq!(a.compute_state_hash(), b.compute_state_hash());
        assert_eq!(a.first_difference(&b), None);
    }
    assert_eq!(hero_hp(&a), hero_hp(&b));
}

// ---------------------------------------------------------------------------
// 块十五：R6.4 力量→攻击换算（按反编译证据补齐可注入通道）
// ---------------------------------------------------------------------------

fn strength_damage_combat() -> CombatConstants {
    CombatConstants {
        hero_auto_level: true,
        hero_level_cap: 10,
        hero_str_per_level: 2,
        damage_per_str: 3,
        ..CombatConstants::default()
    }
}

fn strength_neutral_combat() -> CombatConstants {
    CombatConstants {
        hero_auto_level: true,
        hero_level_cap: 10,
        hero_str_per_level: 2,
        ..CombatConstants::default()
    }
}

/// 返回 `(攻击伤害累计增量, 升级次数)`。
fn attack_after_levels(combat: CombatConstants) -> (i64, u32) {
    let (mut sim, _) = match_with(combat);
    let before = hero(&sim).2;
    creep_common::kill_both_and_settle(&mut sim, 1);
    let (level, _, damage) = hero(&sim);
    (damage - before, level - 1)
}

#[test]
fn strength_to_damage_conversion_grows_attack_on_level_up() {
    let (gain, levels) = attack_after_levels(strength_damage_combat());
    assert!(levels > 0, "reason=hero_actually_leveled");
    // 每级力量 2 × damage_per_str 3 = 6，攻击伤害按等级累加。
    assert_eq!(
        gain,
        i64::from(levels) * 6,
        "reason=strength_grows_attack_damage"
    );
}

#[test]
fn strength_to_damage_default_neutral_keeps_attack() {
    let (gain, levels) = attack_after_levels(strength_neutral_combat());
    assert!(levels > 0, "reason=hero_actually_leveled");
    assert_eq!(gain, 0, "reason=neutral_has_no_damage_conversion");
}

/// 形态①不变量：注入力量换算后攻击 MUST 随升级增长。
fn strength_damage_is_effective(gain: i64) -> bool {
    gain > 0
}

#[test]
fn reverse_validation_strength_damage_formal_passes_the_assertion() {
    assert!(
        strength_damage_is_effective(attack_after_levels(strength_damage_combat()).0),
        "reason=formal_strength_damage_is_effective"
    );
}

#[test]
fn reverse_validation_strength_damage_neutral_degenerate_fails_the_same_assertion() {
    let formal = attack_after_levels(strength_damage_combat()).0;
    let degenerate = attack_after_levels(strength_neutral_combat()).0;
    assert!(
        strength_damage_is_effective(formal),
        "reason=formal_still_passes"
    );
    assert!(
        !strength_damage_is_effective(degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}
