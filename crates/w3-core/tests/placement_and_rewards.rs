//! 块五 R4.6 建造占位校验 / R8.2 营地分级收益缩放的 CPU 确定性回归。
//!
//! 复用 `creep_common` 夹具（合成原创整数、零文件 IO、零资产，ADR 0001 / 0004）：
//! R8.2 经真实 `SeedCreepCamp` → 击杀 → `settle_creep_deaths` 结算路径，
//! R4.6 经既有 `Train { is_building: true }` 命令面 + 静态地形 / 动态占地。
//! 注入路径 `FrozenDefinitions::with_melee_mechanisms(CombatConstants)`，
//! **默认中性**（开关关闭 / 加成 0）时既有行为逐字节一致。
//!
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态通过、中性退化态必失败，
//! 元断言防「缺陷态必失败」退化成恒真。

#[path = "creep_common/mod.rs"]
mod creep_common;

use w3_core::{
    CombatConstants, Command, CommandKind, DefId, EntityId, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, MeleeMechanismsConstants, RtsMatch,
    SimFixed, StaticWorld, UnitDef,
};

// ---------------------------------------------------------------------------
// R4.6：建造占位校验
// ---------------------------------------------------------------------------

/// 合成建筑 DefId（非真值，测试 fixture）。
const BUILDING_DEF: DefId = 1;

fn building_defs(combat: CombatConstants) -> (FrozenDefinitions, u64) {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = combat;
    let tower = UnitDef {
        hp: 200,
        mana: 0,
        speed_raw: 0,
        damage: 0,
        range_raw: 0,
        supply: 0,
        train_frames: 1,
    };
    let frozen = FrozenDefinitions::new(
        vec![(BUILDING_DEF, tower)],
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .unwrap()
    .with_melee_mechanisms(constants);
    let content = frozen.content_hash();
    (frozen, content)
}

/// 建局：producer 位于格 (0,0)。`unwalkable=true` 时用全阻挡静态世界让
/// (0,0) 不可走；否则用默认开放世界（供动态占地用例叠加 `SetObstacle`）。
fn placement_match(combat: CombatConstants, unwalkable: bool) -> RtsMatch {
    let (frozen, content) = building_defs(combat);
    let world = if unwalkable {
        StaticWorld::new(
            16,
            16,
            SimFixed::ONE,
            (SimFixed::ZERO, SimFixed::ZERO),
            vec![true; 16 * 16],
            Vec::new(),
        )
    } else {
        StaticWorld::default()
    };
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: content,
    };
    let mut sim = RtsMatch::create_with_definitions(config, world, frozen);
    sim.submit_command(Command::new(
        Frame::new(0),
        1,
        1,
        CommandKind::Spawn {
            x: SimFixed::from_raw(0),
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
    sim.step(); // frame 0 装配 producer
    sim
}

fn train(sim: &mut RtsMatch, frame: u64) {
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(frame),
        1,
        1,
        GameplayCommandKind::Train {
            producer: EntityId::new(1).unwrap(),
            unit_def: BUILDING_DEF,
            is_building: true,
        },
    ))
    .expect("reason=valid_train");
    sim.step();
}

fn rejection_count(sim: &RtsMatch) -> u32 {
    sim.neutral_building_state()
        .placement_rejections
        .get(&BUILDING_DEF)
        .copied()
        .unwrap_or(0)
}

fn building_count(sim: &RtsMatch) -> usize {
    sim.capture_snapshot()
        .positions
        .iter()
        .filter(|record| record.speed == 0)
        .count()
}

fn placement_combat() -> CombatConstants {
    CombatConstants {
        build_placement_check: true,
        ..CombatConstants::default()
    }
}

#[test]
fn build_placement_check_rejects_unwalkable_terrain_when_injected() {
    let mut sim = placement_match(placement_combat(), true);
    train(&mut sim, 1);
    assert_eq!(
        rejection_count(&sim),
        1,
        "reason=unwalkable_terrain_rejects_production"
    );
    for _ in 0..3 {
        sim.step();
    }
    assert_eq!(
        building_count(&sim),
        0,
        "reason=no_building_produced_on_rejection"
    );
}

#[test]
fn build_placement_check_rejects_dynamic_obstacle_when_injected() {
    let mut sim = placement_match(placement_combat(), false);
    // frame 1 封住 (0,0) 格，frame 2 提交 Train，确保 obstacles 已生效。
    sim.submit_command(Command::new(
        Frame::new(1),
        1,
        2,
        CommandKind::SetObstacle {
            id: 1,
            x: 0,
            y: 0,
            w: 1,
            h: 1,
        },
    ))
    .expect("reason=valid_set_obstacle");
    sim.step(); // frame 1 登记动态占地
    train(&mut sim, 2); // frame 2 校验
    assert_eq!(
        rejection_count(&sim),
        1,
        "reason=dynamic_obstacle_rejects_production"
    );
}

#[test]
fn build_placement_default_neutral_keeps_existing_behavior() {
    // 中性态（开关关闭）沿用既有腐地-only 行为：全阻挡地形仍允许生产。
    let mut sim = placement_match(CombatConstants::default(), true);
    train(&mut sim, 1);
    assert_eq!(
        rejection_count(&sim),
        0,
        "reason=neutral_keeps_blight_only_behavior"
    );
    for _ in 0..3 {
        sim.step();
    }
    assert!(
        building_count(&sim) >= 1,
        "reason=neutral_really_produces_building"
    );
}

/// 形态①不变量：正式注入态 MUST 真拒绝生产且不产出建筑。
fn placement_is_effective(sim: &RtsMatch) -> bool {
    rejection_count(sim) == 1 && building_count(sim) == 0
}

#[test]
fn reverse_validation_placement_formal_passes_the_assertion() {
    let mut sim = placement_match(placement_combat(), true);
    train(&mut sim, 1);
    assert!(
        placement_is_effective(&sim),
        "reason=formal_placement_is_effective"
    );
}

#[test]
fn reverse_validation_placement_neutral_degenerate_fails_the_same_assertion() {
    let mut formal = placement_match(placement_combat(), true);
    train(&mut formal, 1);
    let mut degenerate = placement_match(CombatConstants::default(), true);
    train(&mut degenerate, 1);
    assert!(
        placement_is_effective(&formal),
        "reason=formal_still_passes"
    );
    assert!(
        !placement_is_effective(&degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        rejection_count(&formal),
        rejection_count(&degenerate),
        "reason=degenerate_must_differ_from_formal"
    );
}

#[test]
fn build_placement_is_deterministic_across_two_instances() {
    let mut a = placement_match(placement_combat(), true);
    let mut b = placement_match(placement_combat(), true);
    let mut hashes = Vec::new();
    for frame in 1..8u64 {
        if frame == 1 {
            train(&mut a, 1);
            train(&mut b, 1);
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

// ---------------------------------------------------------------------------
// R8.2：营地分级收益缩放
// ---------------------------------------------------------------------------

/// 自定义 `CampScript.tier` 的冻结定义（其余沿用 `creep_common` 夹具）。
/// `tier` 编入 `compute_defs_hash`，不同档位对应不同内容哈希。
fn tier_defs(tier: u8) -> FrozenDefinitions {
    let mut scripts = creep_common::scripts();
    if let Some(script) = scripts.get_mut(&creep_common::CAMP_SCRIPT) {
        script.tier = tier;
    }
    FrozenDefinitions::new(
        vec![(creep_common::CREEP_DEF, creep_common::creep_unit())],
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .unwrap()
    .with_creep_camps(
        creep_common::constants(),
        scripts,
        creep_common::tables(),
        creep_common::categories(),
    )
}

fn reward_match(combat: CombatConstants, tier: u8) -> (RtsMatch, u64) {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = combat;
    let frozen = tier_defs(tier).with_melee_mechanisms(constants);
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
    // 经真实快照 / 恢复生产路径把玩家单位标记为英雄（经验入账前提）。
    let sim = creep_common::with_hero(sim, content);
    (sim, content)
}

/// 汇总击杀结算的金币与经验入账（稳定顺序求和）。
fn rewards(sim: &RtsMatch) -> (i64, i64) {
    let state = sim.creep_camps();
    let gold: i64 = state.kill_rewards.values().map(|reward| reward.gold).sum();
    let xp: i64 = state
        .kill_rewards
        .values()
        .flat_map(|reward| reward.xp_credited.values().copied())
        .sum();
    (gold, xp)
}

fn tier_combat() -> CombatConstants {
    CombatConstants {
        tier_xp_percent: 20,
        tier_gold_percent: 20,
        ..CombatConstants::default()
    }
}

#[test]
fn tier_reward_pure_function_scales_per_tier() {
    // tier=1 基准档不加成；tier=3 每档 +20% → 倍率 140%。
    assert_eq!(tier_combat().tier_reward(1, 24, 12), (24, 12));
    assert_eq!(tier_combat().tier_reward(3, 24, 12), (33, 16));
    // 中性态（加成 0）任意档位恒返回原值，逐字节不变。
    assert_eq!(
        CombatConstants::default().tier_reward(3, 24, 12),
        (24, 12),
        "reason=neutral_keeps_base_values"
    );
}

#[test]
fn camp_tier_scales_xp_and_gold_when_injected() {
    let (mut formal, _) = reward_match(tier_combat(), 3);
    creep_common::kill_both_and_settle(&mut formal, 1);
    let (mut neutral, _) = reward_match(CombatConstants::default(), 3);
    creep_common::kill_both_and_settle(&mut neutral, 1);
    let (formal_gold, formal_xp) = rewards(&formal);
    let (neutral_gold, neutral_xp) = rewards(&neutral);
    // 两只野怪、每只 gold 12 → 中性 24；tier=3 每只 12×140%=16 → 32。
    assert_eq!(formal_gold, 32, "reason=tier3_scales_gold_from_24_to_32");
    assert_eq!(neutral_gold, 24, "reason=neutral_gold_is_unchanged");
    assert!(
        formal_xp > neutral_xp,
        "reason=tier3_scales_xp_above_neutral"
    );
}

#[test]
fn camp_tier_default_neutral_keeps_base_rewards() {
    let (mut sim, _) = reward_match(CombatConstants::default(), 3);
    creep_common::kill_both_and_settle(&mut sim, 1);
    let (gold, _) = rewards(&sim);
    assert_eq!(gold, 24, "reason=neutral_keeps_base_gold");
}

#[test]
fn camp_tier_one_baseline_receives_no_bonus() {
    // 注入加成但营地 tier=1（基准档）：MUST NOT 无条件加成，证明 tier 真参与。
    let (mut sim, _) = reward_match(tier_combat(), 1);
    creep_common::kill_both_and_settle(&mut sim, 1);
    let (gold, _) = rewards(&sim);
    assert_eq!(gold, 24, "reason=tier1_is_neutral_baseline");
}

/// 形态①不变量：正式注入态（tier=3 + 加成）MUST 把金币缩放到 32。
fn reward_is_effective(sim: &RtsMatch) -> bool {
    rewards(sim).0 == 32
}

#[test]
fn reverse_validation_reward_formal_passes_the_assertion() {
    let (mut sim, _) = reward_match(tier_combat(), 3);
    creep_common::kill_both_and_settle(&mut sim, 1);
    assert!(
        reward_is_effective(&sim),
        "reason=formal_reward_is_effective"
    );
}

#[test]
fn reverse_validation_reward_neutral_degenerate_fails_the_same_assertion() {
    let (mut formal, _) = reward_match(tier_combat(), 3);
    creep_common::kill_both_and_settle(&mut formal, 1);
    let (mut degenerate, _) = reward_match(CombatConstants::default(), 3);
    creep_common::kill_both_and_settle(&mut degenerate, 1);
    assert!(reward_is_effective(&formal), "reason=formal_still_passes");
    assert!(
        !reward_is_effective(&degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        rewards(&formal),
        rewards(&degenerate),
        "reason=degenerate_must_differ_from_formal"
    );
}

#[test]
fn camp_tier_reward_is_deterministic_across_two_instances() {
    let (mut a, _) = reward_match(tier_combat(), 3);
    let (mut b, _) = reward_match(tier_combat(), 3);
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
fn camp_tier_reward_snapshot_roundtrip_preserves_state() {
    let (mut original, content) = reward_match(tier_combat(), 3);
    creep_common::kill_both_and_settle(&mut original, 1);
    let snapshot = original.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content).unwrap();
    assert_eq!(rewards(&original), rewards(&restored));
    assert_eq!(original.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(original.first_difference(&restored), None);
}
