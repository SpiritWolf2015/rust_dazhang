//! 块九 R1.5 金矿结算产金 / R10.3 回血实际恢复生命的 CPU 确定性回归。
//!
//! 全部为合成 fixture（编译期原创整数），不读任何真实导出数据、不入库
//! （ADR 0001 / 0004）。注入路径：`FrozenDefinitions::with_melee_mechanisms`
//! 把 `MeleeMechanismsConstants.combat` 冻结进对局；**默认中性**
//! （两基数 0）时既有「金矿 / 回血只登记事实、不落权威资源与生命」
//! 行为逐字节一致，注入真值后两机制生效。
//!
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态通过、中性退化态必失败，
//! 元断言防「缺陷态必失败」退化成恒真。

use w3_core::{
    CombatConstants, Command, CommandKind, EntityId, Frame, FrozenDefinitions, GameplayCommand,
    GameplayCommandKind, MatchConfig, MeleeMechanismsConstants, RegenCondition, RtsMatch,
    SYNTHETIC_FACTION_MECHANICS, SimFixed, StaticWorld,
};

fn fixed(value: i64) -> SimFixed {
    SimFixed::from_int(value).expect("reason=bounded_fixed_value")
}

fn world() -> StaticWorld {
    StaticWorld::open_world(16, 16, SimFixed::ONE)
}

fn gold(sim: &RtsMatch) -> i64 {
    sim.capture_snapshot()
        .gameplay
        .players
        .get(&1)
        .map(|economy| economy.gold)
        .unwrap_or(0)
}

fn hp(sim: &RtsMatch, id: u64) -> i64 {
    sim.read_view()
        .entities
        .iter()
        .find(|entity| entity.id == id)
        .expect("reason=entity_exists")
        .hp
}

fn mine_combat() -> CombatConstants {
    CombatConstants {
        mine_gold_per_settle: 9,
        ..CombatConstants::default()
    }
}

fn regen_combat() -> CombatConstants {
    CombatConstants {
        regen_hp_per_tick: 5,
        ..CombatConstants::default()
    }
}

fn spawn(sim: &mut RtsMatch, player: u8, seq: u32, hit_points: i64) {
    sim.submit_command(Command::new(
        Frame::new(0),
        player,
        seq,
        CommandKind::Spawn {
            x: fixed(0),
            y: fixed(0),
            hp: hit_points,
            speed: fixed(3),
            attack_damage: 0,
            attack_range: fixed(1),
            unit_def: 0,
            facing: 0,
        },
    ))
    .expect("reason=valid_spawn");
}

// ---------------------------------------------------------------------------
// R1.5：诅咒 / 缠绕金矿结算产金
// ---------------------------------------------------------------------------

/// 注入短采集间隔让 `MineSettled` 事实在少量帧内稳定触发；金矿以
/// player 1 名下一个普通单位充当（既有 `HauntGoldMine` 命令面登记）。
fn mine_match(combat: CombatConstants) -> RtsMatch {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = combat;
    let mut faction = SYNTHETIC_FACTION_MECHANICS;
    faction.haunted_mine_interval = 2;
    let defs = FrozenDefinitions::empty()
        .with_faction_mechanics(faction)
        .with_melee_mechanisms(constants);
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    let mut sim = RtsMatch::create_with_definitions(config, world(), defs);
    spawn(&mut sim, 1, 1, 100);
    sim.step();
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        1,
        1,
        GameplayCommandKind::HauntGoldMine {
            mine: EntityId::new(1).unwrap(),
        },
    ))
    .expect("reason=valid_haunt_gold_mine");
    for _ in 0..6 {
        sim.step();
    }
    sim
}

#[test]
fn mine_settlement_credits_gold_when_injected() {
    assert!(
        gold(&mine_match(mine_combat())) > 0,
        "reason=mine_settlement_credits_gold"
    );
}

#[test]
fn mine_default_neutral_credits_no_gold() {
    assert_eq!(
        gold(&mine_match(CombatConstants::default())),
        0,
        "reason=neutral_mine_only_registers_facts"
    );
}

/// 形态①不变量：正式注入态金矿结算 MUST 产出黄金。
fn mine_is_effective(value: i64) -> bool {
    value > 0
}

#[test]
fn reverse_validation_mine_formal_passes_the_assertion() {
    assert!(
        mine_is_effective(gold(&mine_match(mine_combat()))),
        "reason=formal_mine_is_effective"
    );
}

#[test]
fn reverse_validation_mine_neutral_degenerate_fails_the_same_assertion() {
    let formal = gold(&mine_match(mine_combat()));
    let degenerate = gold(&mine_match(CombatConstants::default()));
    assert!(mine_is_effective(formal), "reason=formal_still_passes");
    assert!(
        !mine_is_effective(degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}

// ---------------------------------------------------------------------------
// R10.3：回血条件实际恢复生命
// ---------------------------------------------------------------------------

/// 经真实快照 / 恢复路径把单位生命压到 50（生命上限仍为 100），再以
/// `RegenCondition::Always` 登记回血条件，观察权威生命值是否真恢复。
fn regen_match(combat: CombatConstants) -> RtsMatch {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = combat;
    let defs = FrozenDefinitions::empty().with_melee_mechanisms(constants);
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    let mut sim = RtsMatch::create_with_definitions(config, world(), defs);
    spawn(&mut sim, 1, 1, 100);
    sim.step();
    let mut snapshot = sim.capture_snapshot();
    let content = snapshot.content_hash;
    snapshot
        .positions
        .iter_mut()
        .find(|record| record.entity == 1)
        .expect("reason=unit_record_exists")
        .hp = 50;
    let mut sim =
        RtsMatch::restore_snapshot(snapshot, world(), content).expect("reason=snapshot_restore_ok");
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        1,
        1,
        GameplayCommandKind::SetRegenCondition {
            unit: EntityId::new(1).unwrap(),
            condition: RegenCondition::Always,
        },
    ))
    .expect("reason=valid_set_regen_condition");
    for _ in 0..6 {
        sim.step();
    }
    sim
}

#[test]
fn regen_restores_hp_when_injected() {
    let value = hp(&regen_match(regen_combat()), 1);
    assert!(value > 50, "reason=regen_restores_hp");
    assert!(value <= 100, "reason=regen_is_capped_at_max_hp");
}

#[test]
fn regen_default_neutral_keeps_hp() {
    assert_eq!(
        hp(&regen_match(CombatConstants::default()), 1),
        50,
        "reason=neutral_regen_only_registers_facts"
    );
}

/// 形态①不变量：正式注入态回血 MUST 让生命高于 50。
fn regen_is_effective(value: i64) -> bool {
    value > 50
}

#[test]
fn reverse_validation_regen_formal_passes_the_assertion() {
    assert!(
        regen_is_effective(hp(&regen_match(regen_combat()), 1)),
        "reason=formal_regen_is_effective"
    );
}

#[test]
fn reverse_validation_regen_neutral_degenerate_fails_the_same_assertion() {
    let formal = hp(&regen_match(regen_combat()), 1);
    let degenerate = hp(&regen_match(CombatConstants::default()), 1);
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

#[test]
fn mine_and_regen_are_deterministic_across_two_instances() {
    let mut a = mine_match(mine_combat());
    let mut b = mine_match(mine_combat());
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
    assert_eq!(gold(&a), gold(&b));
}

#[test]
fn regen_snapshot_roundtrip_preserves_state() {
    let original = regen_match(regen_combat());
    let snapshot = original.capture_snapshot();
    let content = snapshot.content_hash;
    let restored =
        RtsMatch::restore_snapshot(snapshot, world(), content).expect("reason=snapshot_restore_ok");
    assert_eq!(hp(&original, 1), hp(&restored, 1));
    assert_eq!(original.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(original.first_difference(&restored), None);
}
