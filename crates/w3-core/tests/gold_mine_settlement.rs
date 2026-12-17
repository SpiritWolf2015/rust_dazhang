//! 块二十一「金矿玩法大块」R3.3 单矿上限 + R1.5 储量/耗尽的 CPU 确定性回归。
//!
//! 路径 A (b) 拍板形状：`Gather` 命令面新增 `mine` 目标，权威状态新增
//! 金矿剩余储量 / 采集单位→金矿绑定，按单个金矿分组统计活跃采集者
//! （超过注入上限 0 收益）、按注入每帧量扣减储量（耗尽不再产金）。
//! 默认 `gold_mine_max_workers = 0` 或 `mine == EntityId::NONE` 时回落
//! 既有全局近似、既有行为逐字节不变（ADR 0001 / 0004）。
//!
//! 全部为合成原创整数 fixture，不读任何真实导出数据、不入库。
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态通过、中性退化态必失败，
//! 元断言防「缺陷态必失败」退化成恒真。

use w3_core::{
    CombatConstants, Command, CommandKind, EntityId, Frame, FrozenDefinitions, GameplayCommand,
    GameplayCommandKind, MatchConfig, MeleeMechanismsConstants, RtsMatch, SimFixed, StaticWorld,
};

const MINE: u64 = 900;
const OTHER_MINE: u64 = 901;

fn fixed(value: i64) -> SimFixed {
    SimFixed::from_int(value).expect("reason=bounded_fixed_value")
}

fn mine_combat(max_workers: i64, initial: i64, per_tick: i64) -> CombatConstants {
    CombatConstants {
        gold_mine_initial: initial,
        gold_mine_max_workers: max_workers,
        gold_mine_per_tick: per_tick,
        ..CombatConstants::default()
    }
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

/// frame 0 装配 `count` 个玩家 1 单位（EntityId 1..=count）。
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

/// 指定帧提交一批 `Gather { unit, mine }` 并结算一帧。
fn gather_at(sim: &mut RtsMatch, frame: u64, units: &[u64], mine: EntityId) {
    for (index, &id) in units.iter().enumerate() {
        sim.submit_gameplay_command(GameplayCommand::new(
            Frame::new(frame),
            1,
            (index + 1) as u32,
            GameplayCommandKind::Gather {
                unit: EntityId::new(id).unwrap(),
                mine,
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
        .map(|economy| economy.gold)
        .unwrap_or(0)
}

fn mine(mining: u64) -> EntityId {
    EntityId::new(mining).unwrap()
}

/// 端到端：注入常量 → spawn → 一帧单矿采集 → 返回黄金。
fn gold_after_gather(combat: CombatConstants, units: &[u64], target: EntityId) -> i64 {
    let mut sim = match_with(combat);
    spawn_units(&mut sim, units.len() as u64);
    gather_at(&mut sim, 1, units, target);
    gold(&sim)
}

// ---------------------------------------------------------------------------
// 一、默认中性回落（逐字节不变）
// ---------------------------------------------------------------------------

#[test]
fn default_neutral_ignores_mine_target_and_matches_legacy() {
    // max_workers=0：即便命令带 mine，也回落既有全局近似（每人 1 金）。
    let with_mine = gold_after_gather(mine_combat(0, 100, 0), &[1, 2, 3], mine(MINE));
    let no_mine = gold_after_gather(mine_combat(0, 100, 0), &[1, 2, 3], EntityId::NONE);
    assert_eq!(with_mine, 3, "reason=legacy_gather_per_worker");
    assert_eq!(
        with_mine, no_mine,
        "reason=mine_target_ignored_when_disabled"
    );
}

#[test]
fn injected_cap_without_mine_target_still_falls_back() {
    // 常量已注入但命令未指定 mine：仍回落既有全局近似。
    let formal = gold_after_gather(mine_combat(2, 100, 0), &[1, 2, 3], mine(MINE));
    let legacy = gold_after_gather(mine_combat(2, 100, 0), &[1, 2, 3], EntityId::NONE);
    assert_eq!(formal, 2, "reason=cap_active_only_with_mine");
    assert_eq!(legacy, 3, "reason=no_mine_uses_legacy_path");
}

// ---------------------------------------------------------------------------
// 二、R3.3 单个金矿工人上限
// ---------------------------------------------------------------------------

#[test]
fn single_mine_worker_cap_limits_gain() {
    // 3 个工人采同一矿、上限 2：只有稳定序前 2 个产金。
    assert_eq!(
        gold_after_gather(mine_combat(2, 100, 0), &[1, 2, 3], mine(MINE)),
        2,
        "reason=two_of_three_earn"
    );
}

#[test]
fn two_mines_have_independent_caps() {
    // 两个矿各有独立上限，互不挤占名额。
    let mut sim = match_with(mine_combat(2, 100, 0));
    spawn_units(&mut sim, 4);
    gather_at(&mut sim, 1, &[1, 2], mine(MINE));
    gather_at(&mut sim, 2, &[3, 4], mine(OTHER_MINE));
    assert_eq!(gold(&sim), 4, "reason=each_mine_has_own_cap");
}

#[test]
fn over_cap_worker_earns_zero_but_still_binds() {
    let mut sim = match_with(mine_combat(1, 100, 0));
    spawn_units(&mut sim, 2);
    gather_at(&mut sim, 1, &[1, 2], mine(MINE));
    assert_eq!(gold(&sim), 1, "reason=only_first_worker_earns");
}

#[test]
fn repeated_gather_command_is_idempotent_for_worker_binding() {
    // 同一工人重复投递同一矿不重复占用名额、不重复扣储量。
    let mut sim = match_with(mine_combat(1, 10, 3));
    spawn_units(&mut sim, 1);
    gather_at(&mut sim, 1, &[1], mine(MINE));
    gather_at(&mut sim, 2, &[1], mine(MINE));
    assert_eq!(gold(&sim), 6, "reason=two_ticks_of_three");
    let state = sim.capture_snapshot().melee_mechanisms;
    assert_eq!(
        state.gold_mine_workers.len(),
        1,
        "reason=single_binding_entry"
    );
}

// ---------------------------------------------------------------------------
// 三、R1.5 储量耗尽
// ---------------------------------------------------------------------------

#[test]
fn gold_mine_depletes_and_stops_producing() {
    // 初值 5、每帧 3：5→2→0，第三帧起不再产金（最后一帧只给剩余 2）。
    let mut sim = match_with(mine_combat(1, 5, 3));
    spawn_units(&mut sim, 1);
    gather_at(&mut sim, 1, &[1], mine(MINE));
    gather_at(&mut sim, 2, &[1], mine(MINE));
    gather_at(&mut sim, 3, &[1], mine(MINE));
    assert_eq!(gold(&sim), 5, "reason=total_capped_by_initial_reserve");
    let state = sim.capture_snapshot().melee_mechanisms;
    assert_eq!(
        state.gold_mine_remaining.get(&EntityId::new(MINE).unwrap()),
        Some(&0),
        "reason=reserve_exhausted"
    );
}

#[test]
fn separate_mines_have_separate_reserves() {
    let mut sim = match_with(mine_combat(1, 4, 5));
    spawn_units(&mut sim, 2);
    gather_at(&mut sim, 1, &[1], mine(MINE));
    gather_at(&mut sim, 2, &[2], mine(OTHER_MINE));
    assert_eq!(gold(&sim), 8, "reason=each_mine_starts_from_initial");
}

#[test]
fn zero_initial_reserve_produces_nothing() {
    assert_eq!(
        gold_after_gather(mine_combat(2, 0, 0), &[1], mine(MINE)),
        0,
        "reason=empty_mine_produces_nothing"
    );
}

// ---------------------------------------------------------------------------
// 四、内容身份 / 确定性
// ---------------------------------------------------------------------------

#[test]
fn content_hash_is_sensitive_to_gold_mine_constants() {
    let build = |combat: CombatConstants| {
        let mut constants = MeleeMechanismsConstants::default();
        constants.combat = combat;
        FrozenDefinitions::empty()
            .with_melee_mechanisms(constants)
            .content_hash()
    };
    assert_ne!(
        build(mine_combat(2, 100, 0)),
        build(mine_combat(3, 100, 0)),
        "reason=max_workers_enters_defs_hash"
    );
    assert_ne!(
        build(mine_combat(2, 100, 0)),
        build(mine_combat(2, 101, 0)),
        "reason=initial_reserve_enters_defs_hash"
    );
}

#[test]
fn double_instance_frame_hashes_are_identical() {
    let mut a = match_with(mine_combat(2, 100, 3));
    let mut b = match_with(mine_combat(2, 100, 3));
    spawn_units(&mut a, 3);
    spawn_units(&mut b, 3);
    gather_at(&mut a, 1, &[1, 2, 3], mine(MINE));
    gather_at(&mut b, 1, &[1, 2, 3], mine(MINE));
    for _ in 0..6 {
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
fn snapshot_roundtrip_preserves_gold_mine_state() {
    let mut sim = match_with(mine_combat(2, 50, 3));
    spawn_units(&mut sim, 3);
    gather_at(&mut sim, 1, &[1, 2, 3], mine(MINE));
    let content = sim.definitions().content_hash();
    let snapshot = sim.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .unwrap();
    assert_eq!(
        gold(&sim),
        gold(&restored),
        "reason=gold_survives_roundtrip"
    );
    assert_eq!(
        sim.capture_snapshot().melee_mechanisms.gold_mine_remaining,
        restored
            .capture_snapshot()
            .melee_mechanisms
            .gold_mine_remaining,
        "reason=reserve_survives_roundtrip"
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

// ---------------------------------------------------------------------------
// 五、形态①反向验证（改坏验红）+ 元断言防恒真
// ---------------------------------------------------------------------------

/// 形态①不变量：启用单矿上限 + 带 mine 时，3 工人采同矿 MUST 少于
/// 回落态的 3 金（上限 2 只放行 2 人）。
fn per_mine_cap_is_effective(formal_gold: i64, legacy_gold: i64) -> bool {
    formal_gold < legacy_gold
}

#[test]
fn reverse_validation_formal_passes_the_assertion() {
    let formal = gold_after_gather(mine_combat(2, 100, 0), &[1, 2, 3], mine(MINE));
    let legacy = gold_after_gather(mine_combat(0, 100, 0), &[1, 2, 3], mine(MINE));
    assert!(
        per_mine_cap_is_effective(formal, legacy),
        "reason=formal_cap_is_effective"
    );
}

#[test]
fn reverse_validation_degenerate_fails_with_meta_assertion() {
    let formal = gold_after_gather(mine_combat(2, 100, 0), &[1, 2, 3], mine(MINE));
    // 退化态：注入代码被改坏、恒回落既有全局近似（等价于 max_workers=0）。
    let degenerate = gold_after_gather(mine_combat(0, 100, 0), &[1, 2, 3], mine(MINE));
    let legacy = gold_after_gather(mine_combat(0, 100, 0), &[1, 2, 3], EntityId::NONE);
    assert!(
        per_mine_cap_is_effective(formal, legacy),
        "reason=formal_still_passes"
    );
    assert!(
        !per_mine_cap_is_effective(degenerate, legacy),
        "reason=degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}
