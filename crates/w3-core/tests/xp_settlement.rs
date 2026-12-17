//! 块十二 R6.1 / R6.5 三类经验机制真正参与入账的 CPU 确定性回归。
//!
//! 复用 `creep_common` 夹具（合成原创整数、零文件 IO、零资产、ADR 0001 / 0004）：
//! 经真实 `SeedCreepCamp` → 击杀 → `settle_creep_deaths`，把 p18 只登记进
//! `xp_settlements` 的三类机制（R6.1 建筑击杀开关 / 召唤物折减因子、
//! R6.5 按英雄等级分档递减因子）接线进 `HeroState.xp` 实际入账。英雄 /
//! 召唤物登记均经真实快照 / 恢复生产路径，非旁路手搓权威字段。
//!
//! 两个独立可注入 `CombatConstants` 开关，默认中性（关闭）时既有
//! 「`total` 均分 + 统一首档因子」路径逐字节不变、p17 锁定语义不受影响。
//!
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态通过、中性退化态必失败，
//! 元断言防「缺陷态必失败」退化成恒真。

#[path = "creep_common/mod.rs"]
mod creep_common;

use w3_core::{
    CombatConstants, Command, CommandKind, EntityId, Frame, HeroState, MatchConfig,
    MeleeMechanismsConstants, RtsMatch, SimFixed, StaticWorld, SummonState,
};

/// 注入「机制调整后经验池作为入账基数」（R6.1 召唤物折减参与结算）。
fn gate_combat() -> CombatConstants {
    CombatConstants {
        xp_settlement_gate: true,
        ..CombatConstants::default()
    }
}

/// 注入「按英雄等级分档因子乘入各自 share」（R6.5 分档参与结算）。
fn tier_combat() -> CombatConstants {
    CombatConstants {
        xp_per_hero_tier_factor: true,
        ..CombatConstants::default()
    }
}

fn spawn_unit(sim: &mut RtsMatch, sequence: u32, x: i64, hp: i64, damage: i64) {
    sim.submit_command(Command::new(
        Frame::new(0),
        creep_common::PLAYER,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_raw(x),
            y: SimFixed::from_raw(creep_common::HOME_Y),
            hp,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: damage,
            attack_range: SimFixed::from_int(100).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    ))
    .expect("reason=valid_spawn");
}

/// 经真实 `capture_snapshot` / `restore_snapshot` 把指定单位标为英雄（可带
/// 不同等级），并按需把击杀者登记进 `summons`（召唤物折减机制输入）。
fn mark_heroes(
    sim: RtsMatch,
    content: u64,
    levels: &[(u64, u32)],
    summon: Option<u64>,
) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    for &(id, level) in levels {
        let record = snapshot
            .positions
            .iter_mut()
            .find(|record| record.entity == id)
            .expect("reason=hero_entity_exists");
        record.gameplay.hero = Some(HeroState { level, xp: 0 });
    }
    if let Some(killer) = summon {
        snapshot.gameplay.abilities.summons.insert(
            EntityId::new(killer).unwrap(),
            SummonState {
                summon: EntityId::new(killer).unwrap(),
                owner: EntityId::new(killer).unwrap(),
                player: creep_common::PLAYER,
                ability: 0,
                remaining: u32::MAX,
            },
        );
    }
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content)
        .expect("reason=snapshot_restore_ok")
}

/// 建局：`levels` 给每个英雄的 `(实体 id, 等级)`（id 按 1..N 顺序装配），
/// 全部落在分摊半径内；返回 `(sim, 野怪实体 id, content_hash)`。
fn setup(
    combat: CombatConstants,
    levels: &[(u64, u32)],
    summon: Option<u64>,
) -> (RtsMatch, Vec<u64>, u64) {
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
    let hero_ids: Vec<u64> = levels.iter().map(|&(id, _)| id).collect();
    for index in 0..levels.len() {
        let x = creep_common::HOME_X + (index as i64) * creep_common::SCALE;
        spawn_unit(&mut sim, (index + 1) as u32, x, 1000, 100);
    }
    sim.submit_gameplay_command(creep_common::seed_camp(
        0,
        creep_common::CAMP_ID,
        creep_common::CAMP_SCRIPT,
    ))
    .expect("reason=valid_seed_camp");
    sim.step();
    let sim = mark_heroes(sim, content, levels, summon);
    let all: Vec<u64> = sim
        .read_view()
        .entities
        .iter()
        .map(|view| view.id)
        .collect();
    let creep_ids: Vec<u64> = all
        .into_iter()
        .filter(|id| !hero_ids.contains(id))
        .collect();
    (sim, creep_ids, content)
}

/// 击杀一只野怪并让同帧结算完成（每只野怪由 `death_processed` 保证只结算一次）。
fn settle_one_kill(sim: &mut RtsMatch, killer: u64, creep: u64) {
    sim.submit_command(Command::new(
        Frame::new(1),
        creep_common::PLAYER,
        1,
        CommandKind::Attack {
            attacker: EntityId::new(killer).unwrap(),
            target: EntityId::new(creep).unwrap(),
        },
    ))
    .expect("reason=valid_attack");
    sim.step();
}

fn hero_xp(sim: &RtsMatch, id: u64) -> i64 {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == id)
        .expect("reason=hero_entity_exists")
        .gameplay
        .hero
        .expect("reason=hero_state_present")
        .xp
}

/// 跑一局并返回各英雄结算后的经验（按 `levels` 顺序）。
fn xp_vector(combat: CombatConstants, levels: &[(u64, u32)], summon: Option<u64>) -> Vec<i64> {
    let (mut sim, creep_ids, _) = setup(combat, levels, summon);
    settle_one_kill(&mut sim, levels[0].0, creep_ids[0]);
    levels.iter().map(|&(id, _)| hero_xp(&sim, id)).collect()
}

// ---------------------------------------------------------------------------
// R6.5：按英雄等级分档递减因子真正乘入各自 share
// ---------------------------------------------------------------------------

#[test]
fn per_hero_tier_factor_gives_unequal_shares_when_injected() {
    // 1 级英雄分档因子 100、3 级英雄分档因子 60（合成 `[待核]` 表）。
    let xp = xp_vector(tier_combat(), &[(1, 1), (2, 3)], None);
    assert!(xp[0] > xp[1], "reason=higher_level_hero_gets_less_xp");
    assert!(xp[1] > 0, "reason=both_heroes_are_credited");
}

#[test]
fn default_neutral_keeps_even_shares() {
    // 中性态保持 p17 锁定「集合内均分」：不同等级英雄拿到相同 share。
    let xp = xp_vector(CombatConstants::default(), &[(1, 1), (2, 3)], None);
    assert_eq!(xp[0], xp[1], "reason=neutral_even_split");
    assert!(xp[0] > 0, "reason=neutral_credits_experience");
}

#[test]
fn level_one_hero_share_is_unchanged_by_tier_switch() {
    // 1 级英雄分档因子恰为 100，注入开关不改变其 share（只改变高等级英雄）。
    let neutral = xp_vector(CombatConstants::default(), &[(1, 1), (2, 3)], None);
    let injected = xp_vector(tier_combat(), &[(1, 1), (2, 3)], None);
    assert_eq!(injected[0], neutral[0], "reason=level_one_factor_is_100");
    assert!(injected[1] < neutral[1], "reason=level_three_is_reduced");
}

// ---------------------------------------------------------------------------
// R6.1：机制调整后经验池（召唤物折减）真正作为入账基数
// ---------------------------------------------------------------------------

#[test]
fn settlement_gate_halves_summon_kill_xp() {
    // 击杀者登记为召唤物：`adjusted_xp_total` 按折减因子 50% 缩放；
    // 注入 gate 后经验池改用该登记值，单英雄单野怪下恰为中性态一半。
    let gated = xp_vector(gate_combat(), &[(1, 1)], Some(1))[0];
    let neutral = xp_vector(CombatConstants::default(), &[(1, 1)], Some(1))[0];
    assert!(neutral > 0, "reason=neutral_credits_full_pool");
    assert_eq!(
        gated,
        neutral / 2,
        "reason=summon_factor_halves_credited_xp"
    );
}

#[test]
fn settlement_gate_neutral_ignores_summon_registration() {
    // 中性态召唤物登记只影响 `xp_settlements` 登记、不参与既有入账路径。
    let with_summon = xp_vector(CombatConstants::default(), &[(1, 1)], Some(1))[0];
    let without_summon = xp_vector(CombatConstants::default(), &[(1, 1)], None)[0];
    assert_eq!(
        with_summon, without_summon,
        "reason=neutral_ignores_summon_registration"
    );
}

#[test]
fn settlement_gate_is_noop_for_non_summon_kill() {
    // 如实登记边界：非召唤物击杀时 `adjusted_xp_total` 与既有 `total`
    // 数值相同，gate 开启不产生差异（机制池真值未偏离既有经验池）。
    let gated = xp_vector(gate_combat(), &[(1, 1)], None)[0];
    let neutral = xp_vector(CombatConstants::default(), &[(1, 1)], None)[0];
    assert_eq!(
        gated, neutral,
        "reason=adjusted_pool_equals_total_without_summon"
    );
}

#[test]
fn both_switches_compose() {
    // 两开关同开：召唤物折减压低经验池，等级分档再让两英雄 share 不同。
    let combat = CombatConstants {
        xp_settlement_gate: true,
        xp_per_hero_tier_factor: true,
        ..CombatConstants::default()
    };
    let composed = xp_vector(combat, &[(1, 1), (2, 3)], Some(1));
    let neutral = xp_vector(CombatConstants::default(), &[(1, 1), (2, 3)], Some(1));
    assert!(composed[0] > composed[1], "reason=tier_factor_still_splits");
    assert!(composed[0] > 0, "reason=both_heroes_are_credited");
    assert!(composed[0] < neutral[0], "reason=gate_reduces_the_pool");
}

// ---------------------------------------------------------------------------
// 形态①反向验证（正式态通过 / 中性退化态必失败 / 元断言防恒真）
// ---------------------------------------------------------------------------

/// 点 B 不变量：注入分档开关后不同等级英雄 MUST 拿到不同经验。
fn tier_is_effective(xp: &[i64]) -> bool {
    xp.len() == 2 && xp[0] > xp[1] && xp[1] > 0
}

#[test]
fn reverse_validation_tier_formal_passes_the_assertion() {
    assert!(
        tier_is_effective(&xp_vector(tier_combat(), &[(1, 1), (2, 3)], None)),
        "reason=formal_tier_is_effective"
    );
}

#[test]
fn reverse_validation_tier_neutral_degenerate_fails_the_same_assertion() {
    let formal = xp_vector(tier_combat(), &[(1, 1), (2, 3)], None);
    let degenerate = xp_vector(CombatConstants::default(), &[(1, 1), (2, 3)], None);
    assert!(tier_is_effective(&formal), "reason=formal_still_passes");
    assert!(
        !tier_is_effective(&degenerate),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}

/// 点 A 不变量：注入 gate + 召唤物击杀 MUST 让入账经验低于中性态。
fn gate_is_effective(gated: i64, neutral: i64) -> bool {
    neutral > 0 && gated < neutral
}

#[test]
fn reverse_validation_gate_formal_passes_the_assertion() {
    let gated = xp_vector(gate_combat(), &[(1, 1)], Some(1))[0];
    let neutral = xp_vector(CombatConstants::default(), &[(1, 1)], Some(1))[0];
    assert!(
        gate_is_effective(gated, neutral),
        "reason=formal_gate_is_effective"
    );
}

#[test]
fn reverse_validation_gate_neutral_degenerate_fails_the_same_assertion() {
    let formal_gated = xp_vector(gate_combat(), &[(1, 1)], Some(1))[0];
    let neutral = xp_vector(CombatConstants::default(), &[(1, 1)], Some(1))[0];
    // 退化态：把 gate 关闭再跑一次，与中性基准比较，必不满足不变量。
    let degenerate = xp_vector(CombatConstants::default(), &[(1, 1)], Some(1))[0];
    assert!(
        gate_is_effective(formal_gated, neutral),
        "reason=formal_still_passes"
    );
    assert!(
        !gate_is_effective(degenerate, neutral),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal_gated, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}

// ---------------------------------------------------------------------------
// 确定性 / 快照 / 内容身份
// ---------------------------------------------------------------------------

#[test]
fn xp_settlement_is_deterministic_across_two_instances() {
    let (mut a, creep_ids_a, _) = setup(tier_combat(), &[(1, 1), (2, 3)], None);
    let (mut b, creep_ids_b, _) = setup(tier_combat(), &[(1, 1), (2, 3)], None);
    settle_one_kill(&mut a, 1, creep_ids_a[0]);
    settle_one_kill(&mut b, 1, creep_ids_b[0]);
    let mut hashes = Vec::new();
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
        hashes.push(a.compute_state_hash());
    }
    assert!(
        hashes.windows(2).any(|pair| pair[0] != pair[1]),
        "reason=simulation_actually_advanced"
    );
    assert_eq!(hero_xp(&a, 1), hero_xp(&b, 1));
}

#[test]
fn xp_settlement_snapshot_roundtrip_preserves_state() {
    let (mut original, creep_ids, content) = setup(gate_combat(), &[(1, 1), (2, 3)], Some(1));
    settle_one_kill(&mut original, 1, creep_ids[0]);
    let snapshot = original.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content)
        .expect("reason=snapshot_restore_ok");
    assert_eq!(hero_xp(&original, 1), hero_xp(&restored, 1));
    assert_eq!(hero_xp(&original, 2), hero_xp(&restored, 2));
    assert_eq!(original.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(original.first_difference(&restored), None);
}

#[test]
fn injection_changes_content_hash() {
    let (_, _, formal_content) = setup(tier_combat(), &[(1, 1)], None);
    let (_, _, neutral_content) = setup(CombatConstants::default(), &[(1, 1)], None);
    assert_ne!(
        formal_content, neutral_content,
        "reason=xp_constants_enter_defs_hash"
    );
}

// ---------------------------------------------------------------------------
// 查漏补缺：R6.5 建筑击杀开关 / 召唤物折减因子改为可注入
// ---------------------------------------------------------------------------

/// 经真实快照 / 恢复把击杀者设为不可移动实体（运行时建筑判据
/// `speed == 0`），供 `killer_is_building` 门控验红。
fn with_building_killer(sim: RtsMatch, content: u64, killer: u64) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    let record = snapshot
        .positions
        .iter_mut()
        .find(|record| record.entity == killer)
        .expect("reason=entity_exists");
    record.speed = 0;
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content)
        .expect("reason=snapshot_restore_ok")
}

fn evidence_xp(combat: CombatConstants, building: bool, summon: Option<u64>) -> i64 {
    let (sim, creep_ids, content) = setup(combat, &[(1, 1)], summon);
    let mut sim = if building {
        with_building_killer(sim, content, 1)
    } else {
        sim
    };
    settle_one_kill(&mut sim, 1, creep_ids[0]);
    hero_xp(&sim, 1)
}

fn gate_baseline() -> CombatConstants {
    CombatConstants {
        xp_settlement_gate: true,
        ..CombatConstants::default()
    }
}

#[test]
fn injected_summon_factor_scales_kill_xp() {
    let combat = CombatConstants {
        summon_kill_xp_factor: 25,
        ..gate_baseline()
    };
    let reduced = evidence_xp(combat, false, Some(1));
    let full = evidence_xp(gate_baseline(), false, Some(1));
    assert!(full > 0, "reason=baseline_summon_kill_credits_xp");
    assert!(reduced < full, "reason=injected_factor_reduces_xp");
}

#[test]
fn injected_building_kill_switch_blocks_xp() {
    let combat = CombatConstants {
        building_kill_xp_switch: 0,
        ..gate_baseline()
    };
    assert_eq!(
        evidence_xp(combat, true, None),
        0,
        "reason=building_kill_gives_no_xp_when_switch_is_zero"
    );
    assert!(
        evidence_xp(gate_baseline(), true, None) > 0,
        "reason=default_switch_keeps_existing_behavior"
    );
}

#[test]
fn default_neutral_keeps_compiled_constant_values() {
    // 默认注入值与既有编译期合成中性值一致 → 既有行为逐字节不变。
    let neutral = CombatConstants::default();
    assert_eq!(neutral.building_kill_xp_switch, 1, "reason=switch_is_1");
    assert_eq!(neutral.summon_kill_xp_factor, 50, "reason=factor_is_50");
    assert_eq!(neutral.upkeep_lumber_low_percent, 100, "reason=wood_low");
    assert_eq!(neutral.upkeep_lumber_high_percent, 100, "reason=wood_high");
}

/// 形态①不变量：注入折减因子 MUST 让召唤物击杀经验低于基准。
fn summon_factor_is_effective(reduced: i64, full: i64) -> bool {
    full > 0 && reduced < full
}

#[test]
fn reverse_validation_summon_factor_formal_passes_the_assertion() {
    let combat = CombatConstants {
        summon_kill_xp_factor: 25,
        ..gate_baseline()
    };
    assert!(
        summon_factor_is_effective(
            evidence_xp(combat, false, Some(1)),
            evidence_xp(gate_baseline(), false, Some(1))
        ),
        "reason=formal_summon_factor_is_effective"
    );
}

#[test]
fn reverse_validation_summon_factor_neutral_degenerate_fails_the_same_assertion() {
    let combat = CombatConstants {
        summon_kill_xp_factor: 25,
        ..gate_baseline()
    };
    let formal = evidence_xp(combat, false, Some(1));
    let full = evidence_xp(gate_baseline(), false, Some(1));
    // 退化态：两次都取基准因子，必不满足不变量。
    let degenerate = evidence_xp(gate_baseline(), false, Some(1));
    assert!(
        summon_factor_is_effective(formal, full),
        "reason=formal_still_passes"
    );
    assert!(
        !summon_factor_is_effective(degenerate, full),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}
