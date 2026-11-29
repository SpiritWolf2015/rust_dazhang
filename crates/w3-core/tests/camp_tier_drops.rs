//! 块十七 R8.2「营地等级 → 掉落梯度」的 CPU 确定性回归。
//!
//! 复用 `creep_common` 夹具（合成原创整数、零文件 IO、零资产，ADR 0001 / 0004）：
//! 掉落表有两个互斥 set（`SET_ALWAYS` / `SET_EXCLUSIVE`，键序 1 < 2），
//! 每个参与抽取的 set 恰登记一条 `RngDraw`。注入路径
//! `FrozenDefinitions::with_melee_mechanisms(CombatConstants)`，观测
//! `creep_camps().rng_draws` 的 `set` 集合与条数，验证营地 `tier` 真正
//! 决定参与抽取的互斥组数量（低档营地跳过高梯度组）。
//!
//! **默认中性**：`tier_drop_unlock_step == 0` 时 `tier_drop_set_limit`
//! 返回 `None`、所有 set 照常抽取，既有行为逐字节不变。数值一律 `[待核]`、
//! 运行时读本机合法导出数据、不入库（ADR 0001 / 0004）。
//!
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态通过、中性退化态必失败，
//! 元断言防「缺陷态必失败」退化成恒真。

mod creep_common;

use std::collections::{BTreeMap, BTreeSet};

use creep_common::*;
use w3_core::{
    CampScript, CombatConstants, FrozenDefinitions, MeleeMechanismsConstants, RtsMatch,
    StateHasher, StaticWorld,
};

/// 指定营地 `tier` 的冻结脚本（夹具 `scripts()` 固定 tier=1）。
fn scripts_with_tier(tier: u8) -> BTreeMap<u32, CampScript> {
    let mut map = scripts();
    if let Some(script) = map.get_mut(&CAMP_SCRIPT) {
        script.tier = tier;
    }
    map
}

/// 纯函数判据：指定步长 / 等级返回参与抽取的互斥组数量上限。
fn limit(step: i64, tier: u8) -> Option<usize> {
    CombatConstants {
        tier_drop_unlock_step: step,
        ..CombatConstants::default()
    }
    .tier_drop_set_limit(tier)
}

/// 构造带 R8.2 掉落梯度注入的对局，frame-0 装配营地、frame-1 只击杀
/// 一只野怪并完成结算（走真实 `submit_*` / `step()` 生产路径）。
fn settle_one_kill(tier: u8, step: i64) -> RtsMatch {
    let mut mechanisms = MeleeMechanismsConstants::default();
    mechanisms.combat.tier_drop_unlock_step = step;
    let frozen = FrozenDefinitions::new(vec![(CREEP_DEF, creep_unit())], vec![], vec![], vec![])
        .unwrap()
        .with_creep_camps(constants(), scripts_with_tier(tier), tables(), categories())
        .with_melee_mechanisms(mechanisms);
    let mut sim =
        RtsMatch::create_with_definitions(config(&frozen), StaticWorld::default(), frozen);
    sim.submit_command(spawn(HOME_X, HOME_Y, 100, 100)).unwrap();
    sim.submit_gameplay_command(seed_camp(0, CAMP_ID, CAMP_SCRIPT))
        .unwrap();
    sim.step(); // frame 0：装配营地与玩家单位
    attack(&mut sim, 1, 1, creep_ids()[0].value(), 1);
    sim.step(); // frame 1：击杀一只野怪 → 掉落结算
    sim
}

/// 本次结算参与抽取的互斥组 `set_id` 集合。
fn draw_sets(sim: &RtsMatch) -> BTreeSet<u32> {
    sim.creep_camps()
        .rng_draws
        .values()
        .map(|draw| draw.set)
        .collect()
}

fn draw_count(sim: &RtsMatch) -> usize {
    sim.creep_camps().rng_draws.len()
}

// ---------------------------------------------------------------------------
// 一、纯函数折算（定义层常量 → 参与抽取的互斥组数量上限）
// ---------------------------------------------------------------------------

#[test]
fn pure_limit_zero_step_is_neutral_for_every_tier() {
    for tier in [0u8, 1, 2, 3, 255] {
        assert_eq!(limit(0, tier), None, "reason=zero_step_never_limits");
    }
}

#[test]
fn pure_limit_negative_step_is_neutral() {
    assert_eq!(limit(-5, 3), None, "reason=negative_step_is_neutral");
}

#[test]
fn pure_limit_scales_with_tier() {
    assert_eq!(limit(1, 1), Some(1), "reason=tier1_unlocks_one_set");
    assert_eq!(limit(1, 2), Some(2), "reason=tier2_unlocks_two_sets");
    assert_eq!(limit(1, 3), Some(3), "reason=tier3_unlocks_three_sets");
}

#[test]
fn pure_limit_step_multiplies_tier() {
    assert_eq!(limit(2, 1), Some(2), "reason=step2_tier1_is_two");
    assert_eq!(limit(3, 2), Some(6), "reason=step3_tier2_is_six");
}

#[test]
fn pure_limit_large_step_is_bounded_and_deterministic() {
    let first = limit(i64::MAX, 255);
    let second = limit(i64::MAX, 255);
    assert_eq!(first, second, "reason=pure_function_is_deterministic");
    assert_eq!(first, Some(u32::MAX as usize), "reason=clamped_to_u32_max");
}

// ---------------------------------------------------------------------------
// 二、默认中性逐字节不变 / 注入后掉落梯度真正参与结算
// ---------------------------------------------------------------------------

#[test]
fn default_neutral_all_sets_participate_for_every_tier() {
    // 步长 0 中性：无论营地等级，两个互斥组都照常抽取（既有行为不变）。
    for tier in [1u8, 2, 3] {
        let sim = settle_one_kill(tier, 0);
        assert_eq!(
            draw_sets(&sim),
            [SET_ALWAYS, SET_EXCLUSIVE].into_iter().collect(),
            "reason=neutral_keeps_all_sets"
        );
        assert_eq!(draw_count(&sim), 2, "reason=neutral_two_draws");
    }
}

#[test]
fn injected_low_tier_skips_high_gradient_set() {
    // 步长 1、tier=1：只取键序最前的 1 个组（SET_ALWAYS），跳过
    // 高梯度组 SET_EXCLUSIVE，其随机码不消费、不登记 RngDraw、不掉落。
    let sim = settle_one_kill(1, 1);
    assert_eq!(
        draw_sets(&sim),
        [SET_ALWAYS].into_iter().collect(),
        "reason=tier1_only_unlocks_first_set"
    );
    assert_eq!(draw_count(&sim), 1, "reason=tier1_one_draw");
}

#[test]
fn injected_high_tier_unlocks_all_sets() {
    // 步长 1、tier=2：解锁两个组，两个组都参与抽取。
    let sim = settle_one_kill(2, 1);
    assert_eq!(
        draw_sets(&sim),
        [SET_ALWAYS, SET_EXCLUSIVE].into_iter().collect(),
        "reason=tier2_unlocks_both_sets"
    );
    assert_eq!(draw_count(&sim), 2, "reason=tier2_two_draws");
}

#[test]
fn injected_step_multiplies_tier_unlock() {
    // 步长 2、tier=1：解锁 2 个组（等价于 tier=2, step=1）。
    let sim = settle_one_kill(1, 2);
    assert_eq!(draw_count(&sim), 2, "reason=step2_tier1_unlocks_two");
}

#[test]
fn injected_gradient_changes_drop_reward_count() {
    // 掉落收益登记随梯度变化：tier=1 只 1 件、tier=2 全 2 件。
    let low = settle_one_kill(1, 1).creep_camps();
    let high = settle_one_kill(2, 1).creep_camps();
    let low_drops: usize = low.kill_rewards.values().map(|r| r.drops.len()).sum();
    let high_drops: usize = high.kill_rewards.values().map(|r| r.drops.len()).sum();
    assert_eq!(low_drops, 1, "reason=low_tier_drops_one_item");
    assert_eq!(high_drops, 2, "reason=high_tier_drops_two_items");
}

// ---------------------------------------------------------------------------
// 三、确定性 / 快照 / 内容身份
// ---------------------------------------------------------------------------

#[test]
fn double_instance_frame_hashes_are_identical() {
    let mut a = settle_one_kill(2, 1);
    let mut b = settle_one_kill(2, 1);
    for _ in 0..8 {
        a.step();
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=identical_defs_and_commands"
        );
        assert_eq!(a.first_difference(&b), None, "reason=no_state_divergence");
    }
}

#[test]
fn snapshot_roundtrip_preserves_drop_gradient() {
    let sim = settle_one_kill(1, 1);
    let content = sim.definitions().content_hash();
    let snapshot = sim.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content).unwrap();
    assert_eq!(
        draw_sets(&sim),
        draw_sets(&restored),
        "reason=draw_sets_survive_roundtrip"
    );
    assert_eq!(
        sim.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=hash_survives_roundtrip"
    );
    assert_eq!(
        sim.first_difference(&restored),
        None,
        "reason=no_divergence"
    );
}

#[test]
fn content_hash_is_sensitive_to_unlock_step() {
    let build = |step: i64| {
        let mut mechanisms = MeleeMechanismsConstants::default();
        mechanisms.combat.tier_drop_unlock_step = step;
        FrozenDefinitions::new(vec![], vec![], vec![], vec![])
            .unwrap()
            .with_melee_mechanisms(mechanisms)
    };
    assert_ne!(
        build(0).content_hash(),
        build(1).content_hash(),
        "reason=step_enters_defs_hash"
    );
}

#[test]
fn constants_hash_is_sensitive_to_unlock_step() {
    let hash = |step: i64| {
        let combat = CombatConstants {
            tier_drop_unlock_step: step,
            ..CombatConstants::default()
        };
        let mut hasher = StateHasher::new();
        combat.hash(&mut hasher);
        hasher.finish()
    };
    assert_ne!(hash(0), hash(1), "reason=step_changes_combat_hash");
}

// ---------------------------------------------------------------------------
// 四、形态①反向验证（改坏验红）+ 元断言防恒真
// ---------------------------------------------------------------------------

/// 形态①不变量：注入掉落梯度后，低档营地 MUST 跳过至少一个高梯度组。
fn gradient_is_effective(sets: BTreeSet<u32>) -> bool {
    sets.len() < 2 && !sets.contains(&SET_EXCLUSIVE)
}

#[test]
fn reverse_validation_formal_passes_the_assertion() {
    assert!(
        gradient_is_effective(draw_sets(&settle_one_kill(1, 1))),
        "reason=formal_injection_is_effective"
    );
}

#[test]
fn reverse_validation_neutral_degenerate_fails_with_meta_assertion() {
    let formal = draw_sets(&settle_one_kill(1, 1));
    let degenerate = draw_sets(&settle_one_kill(1, 0));
    assert!(
        gradient_is_effective(formal.clone()),
        "reason=formal_still_passes"
    );
    assert!(
        !gradient_is_effective(degenerate.clone()),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}
