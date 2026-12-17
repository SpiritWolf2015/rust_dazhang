//! 块七 R3.1 木材采集 / R3.3 并行采集工人数上限的 CPU 确定性回归。
//!
//! 全部为合成 fixture（编译期原创整数），不读任何真实导出数据、不入库
//! （ADR 0001 / 0004）。注入路径：`FrozenDefinitions::with_melee_mechanisms`
//! 把 `MeleeMechanismsConstants.combat` 冻结进对局；**默认中性**
//! （木材基数 0 / 上限 0 表示不限）时既有「只产黄金、每个采集者全额」
//! 行为逐字节一致，注入真值后两机制生效。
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

fn match_with(combat: CombatConstants) -> RtsMatch {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = combat;
    let defs = FrozenDefinitions::empty().with_melee_mechanisms(constants);
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    RtsMatch::create_with_definitions(config, StaticWorld::open_world(16, 16, SimFixed::ONE), defs)
}

/// frame 0 装配 `count` 个 player 1 单位（EntityId 1..=count）。
fn spawn_units(sim: &mut RtsMatch, count: u64) {
    for id in 1..=count {
        sim.submit_command(Command::new(
            Frame::new(0),
            1,
            id as u32,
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
    sim.step();
}

/// frame 1 按稳定 EntityId 顺序提交 `count` 个 `Gather` 命令并结算一帧。
fn gather_all(sim: &mut RtsMatch, count: u64) {
    for id in 1..=count {
        sim.submit_gameplay_command(GameplayCommand::new(
            Frame::new(1),
            1,
            id as u32,
            GameplayCommandKind::Gather {
                unit: EntityId::new(id).unwrap(),
                mine: EntityId::NONE,
            },
        ))
        .expect("reason=valid_gather");
    }
    sim.step();
}

fn gold(sim: &RtsMatch) -> i64 {
    sim.capture_snapshot()
        .gameplay
        .players
        .get(&1)
        .expect("reason=player_economy_exists")
        .gold
}

fn lumber(sim: &RtsMatch) -> i64 {
    sim.capture_snapshot()
        .gameplay
        .players
        .get(&1)
        .expect("reason=player_economy_exists")
        .lumber
}

fn lumber_combat() -> CombatConstants {
    CombatConstants {
        gather_lumber_base: 7,
        ..CombatConstants::default()
    }
}

fn cap_combat() -> CombatConstants {
    CombatConstants {
        gather_gold_base: 10,
        max_parallel_gatherers: 2,
        ..CombatConstants::default()
    }
}

#[test]
fn gather_credits_lumber_when_injected() {
    let mut sim = match_with(lumber_combat());
    spawn_units(&mut sim, 1);
    gather_all(&mut sim, 1);
    assert_eq!(lumber(&sim), 7, "reason=lumber_is_credited_on_gather");
    assert_eq!(gold(&sim), 1, "reason=gold_still_credited");
}

#[test]
fn gather_default_neutral_credits_no_lumber() {
    let mut sim = match_with(CombatConstants::default());
    spawn_units(&mut sim, 1);
    gather_all(&mut sim, 1);
    assert_eq!(lumber(&sim), 0, "reason=neutral_credits_no_lumber");
    assert_eq!(gold(&sim), 1, "reason=neutral_gold_is_unchanged");
}

#[test]
fn max_parallel_gatherers_caps_total_gain() {
    let mut capped = match_with(cap_combat());
    spawn_units(&mut capped, 4);
    gather_all(&mut capped, 4);
    // 前 2 个采集者各 10 金、后 2 个为 0 → 总收益封顶 20。
    assert_eq!(gold(&capped), 20, "reason=total_gain_is_capped");

    let mut unlimited = match_with(CombatConstants {
        gather_gold_base: 10,
        ..CombatConstants::default()
    });
    spawn_units(&mut unlimited, 4);
    gather_all(&mut unlimited, 4);
    assert_eq!(gold(&unlimited), 40, "reason=neutral_all_gatherers_earn");
}

#[test]
fn max_parallel_gatherers_caps_lumber_too() {
    let combat = CombatConstants {
        gather_lumber_base: 7,
        ..cap_combat()
    };
    let mut sim = match_with(combat);
    spawn_units(&mut sim, 4);
    gather_all(&mut sim, 4);
    assert_eq!(lumber(&sim), 14, "reason=lumber_gain_is_capped_too");
}

/// 形态①不变量：正式注入态 MUST 产出木材 7。
fn lumber_is_effective(value: i64) -> bool {
    value == 7
}

#[test]
fn reverse_validation_lumber_formal_passes_the_assertion() {
    let mut sim = match_with(lumber_combat());
    spawn_units(&mut sim, 1);
    gather_all(&mut sim, 1);
    assert!(
        lumber_is_effective(lumber(&sim)),
        "reason=formal_lumber_is_effective"
    );
}

#[test]
fn reverse_validation_lumber_neutral_degenerate_fails_the_same_assertion() {
    let mut formal = match_with(lumber_combat());
    spawn_units(&mut formal, 1);
    gather_all(&mut formal, 1);
    let mut degenerate = match_with(CombatConstants::default());
    spawn_units(&mut degenerate, 1);
    gather_all(&mut degenerate, 1);
    assert!(
        lumber_is_effective(lumber(&formal)),
        "reason=formal_still_passes"
    );
    assert!(
        !lumber_is_effective(lumber(&degenerate)),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        lumber(&formal),
        lumber(&degenerate),
        "reason=degenerate_must_differ_from_formal"
    );
}

/// 形态①不变量：正式注入态 4 个采集者总收益 MUST 封顶 20。
fn cap_is_effective(value: i64) -> bool {
    value == 20
}

#[test]
fn reverse_validation_cap_formal_passes_the_assertion() {
    let mut sim = match_with(cap_combat());
    spawn_units(&mut sim, 4);
    gather_all(&mut sim, 4);
    assert!(
        cap_is_effective(gold(&sim)),
        "reason=formal_cap_is_effective"
    );
}

#[test]
fn reverse_validation_cap_neutral_degenerate_fails_the_same_assertion() {
    let mut formal = match_with(cap_combat());
    spawn_units(&mut formal, 4);
    gather_all(&mut formal, 4);
    let mut degenerate = match_with(CombatConstants {
        gather_gold_base: 10,
        ..CombatConstants::default()
    });
    spawn_units(&mut degenerate, 4);
    gather_all(&mut degenerate, 4);
    assert!(
        cap_is_effective(gold(&formal)),
        "reason=formal_still_passes"
    );
    assert!(
        !cap_is_effective(gold(&degenerate)),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        gold(&formal),
        gold(&degenerate),
        "reason=degenerate_must_differ_from_formal"
    );
}

#[test]
fn gather_efficiency_is_deterministic_across_two_instances() {
    let combat = CombatConstants {
        gather_lumber_base: 7,
        ..cap_combat()
    };
    let mut a = match_with(combat.clone());
    let mut b = match_with(combat);
    spawn_units(&mut a, 4);
    spawn_units(&mut b, 4);
    let mut hashes = Vec::new();
    for frame in 1..8u64 {
        if frame == 1 {
            gather_all(&mut a, 4);
            gather_all(&mut b, 4);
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
fn gather_efficiency_snapshot_roundtrip_preserves_state() {
    let combat = CombatConstants {
        gather_lumber_base: 7,
        ..cap_combat()
    };
    let defs = {
        let mut constants = MeleeMechanismsConstants::default();
        constants.combat = combat;
        FrozenDefinitions::empty().with_melee_mechanisms(constants)
    };
    let content = defs.content_hash();
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: content,
    };
    let mut original = RtsMatch::create_with_definitions(
        config,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        defs,
    );
    spawn_units(&mut original, 4);
    gather_all(&mut original, 4);
    let snapshot = original.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .unwrap();
    assert_eq!(gold(&original), gold(&restored));
    assert_eq!(lumber(&original), lumber(&restored));
    assert_eq!(original.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(original.first_difference(&restored), None);
}

// ---------------------------------------------------------------------------
// 查漏补缺：R3.2 木材维护费（黄金 / 木材两套独立税率）
// ---------------------------------------------------------------------------

/// 让人口进入高维护费档（阈值 0），木材税率单独注入。
fn lumber_upkeep_combat(high_percent: i64) -> CombatConstants {
    CombatConstants {
        gather_lumber_base: 10,
        upkeep_low_threshold: 0,
        upkeep_high_threshold: 0,
        upkeep_lumber_high_percent: high_percent,
        ..CombatConstants::default()
    }
}

fn lumber_after_gather(combat: CombatConstants) -> i64 {
    let mut sim = match_with(combat);
    spawn_units(&mut sim, 1);
    gather_all(&mut sim, 1);
    lumber(&sim)
}

#[test]
fn lumber_upkeep_reduces_wood_when_injected() {
    assert_eq!(
        lumber_after_gather(lumber_upkeep_combat(50)),
        5,
        "reason=wood_is_scaled_by_its_own_tax_rate"
    );
}

#[test]
fn lumber_upkeep_default_neutral_keeps_full_wood() {
    assert_eq!(
        lumber_after_gather(lumber_upkeep_combat(100)),
        10,
        "reason=neutral_wood_tax_is_100_percent"
    );
}

#[test]
fn gold_and_lumber_tax_rates_are_independent() {
    let combat = CombatConstants {
        upkeep_low_threshold: 0,
        upkeep_high_threshold: 0,
        upkeep_high_percent: 30,
        upkeep_lumber_high_percent: 50,
        ..CombatConstants::default()
    };
    assert_eq!(combat.upkeep_percent(0), 30, "reason=gold_rate_is_30");
    assert_eq!(
        combat.upkeep_lumber_percent(0),
        50,
        "reason=lumber_rate_is_50"
    );
    assert_ne!(
        combat.upkeep_percent(0),
        combat.upkeep_lumber_percent(0),
        "reason=rates_must_not_be_shared"
    );
}

/// 形态①不变量：注入木材税率后木材收益 MUST 低于基准 10。
fn lumber_tax_is_reduced(value: i64) -> bool {
    value < 10
}

#[test]
fn reverse_validation_lumber_tax_formal_passes_the_assertion() {
    assert!(
        lumber_tax_is_reduced(lumber_after_gather(lumber_upkeep_combat(50))),
        "reason=formal_lumber_tax_is_effective"
    );
}

#[test]
fn reverse_validation_lumber_tax_neutral_degenerate_fails_the_same_assertion() {
    let formal = lumber_after_gather(lumber_upkeep_combat(50));
    let degenerate = lumber_after_gather(lumber_upkeep_combat(100));
    assert!(lumber_tax_is_reduced(formal), "reason=formal_still_passes");
    assert!(
        !lumber_tax_is_reduced(degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}
