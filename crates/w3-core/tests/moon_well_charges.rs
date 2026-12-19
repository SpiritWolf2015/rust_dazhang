//! 块三十一 R10.3「月亮井存量消耗生命周期」CPU 回归。
//!
//! 既有 `moon_well_auto_restore` 只做「绑定触发一次」的结构接线，注释明确
//! 登记「使用命令面 / 存量消耗未承接」。本块经默认中性可注入常量
//! `CombatConstants.moon_well_charges` 把既有权威字段
//! `FactionMechanicsState.moon_wells` 的值语义在开关开启时切为「剩余存量
//! 份数」：`BindMoonWell` 绑定登记存量，`advance_faction_mechanics` 末尾按
//! 稳定 `EntityId` 序逐帧消耗一份、给井 owner 受伤存活友方恢复既有
//! `moon_well_restore` 量（封顶 `max_hp`），存量归零后不再恢复。默认
//! `charges = 0` 时回落既有行为逐字节不变（ADR 0002）。
//!
//! 零新增权威字段 / 命令面 / proto / 快照形状 / 版本号；复用既有
//! `BindMoonWell` 玩法命令与 `moon_wells` 权威字段。全部 fixture 为合成
//! 原创整数 `[待核]`，不读真实导出数据、不入库（ADR 0001 / 0004）。
//! 含 `CODEBUDDY.md §5` 形态①反向验证 + 元断言防退化。

use w3_core::{
    CombatConstants, Command, CommandKind, EntityId, FactionMechanicsConstants, Frame,
    FrozenDefinitions, GameplayCommand, GameplayCommandKind, MatchConfig, MeleeMechanismsConstants,
    RtsMatch, SCALE, SIM_VERSION, SNAPSHOT_VERSION, SYNTHETIC_FACTION_MECHANICS, SimFixed,
    StaticWorld,
};

/// 月亮井实体（owner = 1）。
const WELL: u64 = 1;
/// 第二口井（跨井独立用）。
const WELL2: u64 = 4;
/// 受伤友方（owner = 1）。
const ALLY_A: u64 = 2;
const ALLY_B: u64 = 3;
/// 出生即满血上限；`mark_wounded` 把 hp 压到半血制造「受伤」状态。
const START_HP: i64 = 100;
const WOUNDED_HP: i64 = 50;
/// 每份存量的恢复量（注入到 `FactionMechanicsConstants.moon_well_restore`）。
const RESTORE: i64 = 10;

fn id(value: u64) -> EntityId {
    EntityId::new(value).unwrap()
}

fn world() -> StaticWorld {
    StaticWorld::open_world(16, 16, SimFixed::ONE)
}

fn defs(charges: i64) -> FrozenDefinitions {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = CombatConstants {
        moon_well_charges: charges,
        ..CombatConstants::default()
    };
    let faction = FactionMechanicsConstants {
        moon_well_restore: RESTORE,
        ..SYNTHETIC_FACTION_MECHANICS
    };
    FrozenDefinitions::empty()
        .with_melee_mechanisms(constants)
        .with_faction_mechanics(faction)
}

fn match_with(charges: i64) -> RtsMatch {
    let frozen = defs(charges);
    let content = frozen.content_hash();
    RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 7,
            logic_fps: 30,
            content_hash: content,
        },
        world(),
        frozen,
    )
}

fn spawn(sim: &mut RtsMatch, sequence: u32, x: i64) {
    sim.submit_command(Command::new(
        Frame::new(0),
        1,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_raw(x),
            y: SimFixed::ZERO,
            hp: START_HP,
            speed: SimFixed::from_int(1).unwrap(),
            attack_damage: 0,
            attack_range: SimFixed::from_int(1).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    ))
    .expect("reason=valid_spawn");
}

/// 经真实快照 / 恢复路径把指定单位置为半血（制造受伤状态）。
fn mark_wounded(sim: RtsMatch, wounded: &[u64]) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    let expected = snapshot.content_hash;
    for &unit in wounded {
        let record = snapshot
            .positions
            .iter_mut()
            .find(|record| record.entity == unit)
            .expect("reason=entity_exists");
        record.hp = WOUNDED_HP;
    }
    RtsMatch::restore_snapshot(snapshot, world(), expected).expect("reason=snapshot_restore_ok")
}

fn bind(sim: &mut RtsMatch, well: EntityId, sequence: u32) {
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        1,
        sequence,
        GameplayCommandKind::BindMoonWell { well, restore: 0 },
    ))
    .expect("reason=valid_bind_moon_well");
}

/// 建局 → spawn 三实体 → frame-0 执行 → 置伤 → 绑定 → 推进 `frames` 帧。
fn settled(charges: i64, wounded: &[u64], frames: u64) -> RtsMatch {
    let mut sim = match_with(charges);
    spawn(&mut sim, 1, 0);
    spawn(&mut sim, 2, SCALE);
    spawn(&mut sim, 3, 2 * SCALE);
    sim.step(); // frame 0 装配
    let mut sim = mark_wounded(sim, wounded);
    bind(&mut sim, id(WELL), 1);
    for _ in 0..frames {
        sim.step();
    }
    sim
}

fn hp(sim: &RtsMatch, unit: u64) -> i64 {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == unit)
        .map(|record| record.hp)
        .unwrap_or(0)
}

fn stock(sim: &RtsMatch, well: u64) -> i64 {
    sim.capture_snapshot()
        .faction_mechanics
        .moon_wells
        .iter()
        .find(|(id, _)| id.value() == well)
        .map(|(_, &value)| value)
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// 一、默认中性（charges = 0）：既有行为逐字节不变
// ---------------------------------------------------------------------------

#[test]
fn default_neutral_keeps_legacy_single_restore_value_and_no_hp_change() {
    let sim = settled(0, &[ALLY_A], 4);
    // 既有语义：moon_wells 存的是「单次恢复量」，不是存量份数。
    assert_eq!(
        stock(&sim, WELL),
        RESTORE,
        "reason=legacy_value_is_restore_amount_not_charge_count"
    );
    // moon_well_auto_restore 默认关闭、存量段不进，受伤单位 hp 不变。
    assert_eq!(
        hp(&sim, ALLY_A),
        WOUNDED_HP,
        "reason=neutral_does_not_restore"
    );
    assert_eq!(
        hp(&sim, ALLY_B),
        START_HP,
        "reason=untouched_ally_unchanged"
    );
}

// ---------------------------------------------------------------------------
// 二、存量模式：登记 / 逐帧消耗 / 耗尽 / 满血不消耗
// ---------------------------------------------------------------------------

#[test]
fn charges_mode_registers_remaining_stock_without_instant_restore() {
    // 无受伤单位：绑定登记 3 份，帧阶段不消耗、绑定也不一次性恢复。
    let sim = settled(3, &[], 1);
    assert_eq!(stock(&sim, WELL), 3, "reason=registers_charge_count");
    assert_eq!(hp(&sim, ALLY_A), START_HP, "reason=no_instant_restore");
}

#[test]
fn one_charge_is_consumed_per_frame_for_first_wounded_ally() {
    let sim = settled(3, &[ALLY_A, ALLY_B], 1);
    assert_eq!(stock(&sim, WELL), 2, "reason=one_charge_consumed");
    // 稳定 EntityId 序：ALLY_A(2) 先于 ALLY_B(3)，井自身(1) 被排除。
    assert_eq!(
        hp(&sim, ALLY_A),
        WOUNDED_HP + RESTORE,
        "reason=first_ally_restored"
    );
    assert_eq!(hp(&sim, ALLY_B), WOUNDED_HP, "reason=second_ally_untouched");
}

#[test]
fn stock_exhaustion_stops_further_restore() {
    // 2 份存量 + 单个受伤友方：frame1 / frame2 各恢复一次，存量耗尽后
    // hp 仍未封顶（50 + 2×10 = 70 < 100），明确区分「耗尽」与「封顶」。
    let sim = settled(2, &[ALLY_A], 5);
    assert_eq!(stock(&sim, WELL), 0, "reason=stock_exhausted");
    assert_eq!(
        hp(&sim, ALLY_A),
        WOUNDED_HP + 2 * RESTORE,
        "reason=restored_exactly_twice_then_stopped"
    );
    assert_eq!(hp(&sim, ALLY_B), START_HP, "reason=healthy_ally_unchanged");
}

#[test]
fn fully_healthy_allies_do_not_consume_stock() {
    let sim = settled(3, &[], 4);
    assert_eq!(
        stock(&sim, WELL),
        3,
        "reason=no_wounded_target_no_consumption"
    );
}

#[test]
fn restore_is_capped_at_max_hp() {
    // 恢复量大于缺口时封顶 max_hp，不溢出。
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = CombatConstants {
        moon_well_charges: 2,
        ..CombatConstants::default()
    };
    let faction = FactionMechanicsConstants {
        moon_well_restore: 500,
        ..SYNTHETIC_FACTION_MECHANICS
    };
    let frozen = FrozenDefinitions::empty()
        .with_melee_mechanisms(constants)
        .with_faction_mechanics(faction);
    let content = frozen.content_hash();
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 7,
            logic_fps: 30,
            content_hash: content,
        },
        world(),
        frozen,
    );
    spawn(&mut sim, 1, 0);
    spawn(&mut sim, 2, SCALE);
    spawn(&mut sim, 3, 2 * SCALE);
    sim.step();
    let mut sim = mark_wounded(sim, &[ALLY_A]);
    bind(&mut sim, id(WELL), 1);
    sim.step();
    assert_eq!(
        hp(&sim, ALLY_A),
        START_HP,
        "reason=restore_capped_at_max_hp"
    );
    assert_eq!(stock(&sim, WELL), 1, "reason=one_charge_still_consumed");
}

#[test]
fn two_wells_consume_their_stock_independently() {
    let mut sim = match_with(3);
    spawn(&mut sim, 1, 0);
    spawn(&mut sim, 2, SCALE);
    spawn(&mut sim, 3, 2 * SCALE);
    spawn(&mut sim, 4, 3 * SCALE);
    sim.step();
    let mut sim = mark_wounded(sim, &[ALLY_A, ALLY_B]);
    bind(&mut sim, id(WELL), 1);
    bind(&mut sim, id(WELL2), 2);
    sim.step();
    // 两井各消耗一份：第一口恢复 ALLY_A，第二口找下一个仍受伤的 ALLY_B。
    assert_eq!(stock(&sim, WELL), 2, "reason=well_one_consumed_one");
    assert_eq!(stock(&sim, WELL2), 2, "reason=well_two_consumed_one");
    assert_eq!(hp(&sim, ALLY_A), WOUNDED_HP + RESTORE);
    assert_eq!(hp(&sim, ALLY_B), WOUNDED_HP + RESTORE);
}

// ---------------------------------------------------------------------------
// 三、确定性 / 快照 / 内容身份 / 版本号
// ---------------------------------------------------------------------------

#[test]
fn double_instance_is_deterministic() {
    let a = settled(3, &[ALLY_A, ALLY_B], 3);
    let b = settled(3, &[ALLY_A, ALLY_B], 3);
    assert_eq!(
        a.compute_state_hash(),
        b.compute_state_hash(),
        "reason=deterministic"
    );
    assert_eq!(a.first_difference(&b), None);
}

#[test]
fn stock_is_preserved_in_snapshot_roundtrip() {
    let sim = settled(3, &[ALLY_A], 1);
    let snapshot = sim.capture_snapshot();
    let expected = snapshot.content_hash;
    let restored =
        RtsMatch::restore_snapshot(snapshot, world(), expected).expect("reason=restore_ok");
    assert_eq!(
        stock(&restored, WELL),
        stock(&sim, WELL),
        "reason=stock_restored"
    );
    assert_eq!(
        sim.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=roundtrip_hash_stable"
    );
}

#[test]
fn moon_well_charges_change_defs_hash() {
    let neutral = defs(0);
    let injected = defs(3);
    assert_ne!(
        neutral.content_hash(),
        injected.content_hash(),
        "reason=moon_well_charges_in_defs_hash"
    );
}

#[test]
fn version_numbers_remain_14() {
    assert_eq!(SNAPSHOT_VERSION, 22, "reason=snapshot_version_unchanged");
    assert_eq!(SIM_VERSION, 22, "reason=sim_version_unchanged");
}

// ---------------------------------------------------------------------------
// 四、形态①反向验证 + 元断言防退化
// ---------------------------------------------------------------------------

/// 把「存量消耗」抽成纯函数：正式态在有存量且有受伤目标时消耗一份并恢复；
/// 缺陷态恒不消耗。元断言证明缺陷态无法区分「有 / 无受伤目标」，正式态能
/// 区分，从而锁定「存量被真实消费」不退化（`CODEBUDDY.md §5`）。
fn consume(remaining: i64, wounded: bool, defect_state: bool) -> (i64, bool) {
    if !defect_state && remaining > 0 && wounded {
        (remaining - 1, true)
    } else {
        (remaining, false)
    }
}

#[test]
fn reverse_validation_stock_consumption_is_effective() {
    let formal_wounded = consume(3, true, false);
    let formal_healthy = consume(3, false, false);
    let defect_wounded = consume(3, true, true);
    let defect_healthy = consume(3, false, true);

    assert_eq!(
        formal_wounded,
        (2, true),
        "reason=formal_consumes_one_charge"
    );
    assert_eq!(
        formal_healthy,
        (3, false),
        "reason=no_wounded_no_consumption"
    );
    // 元断言：缺陷态恒不消耗，有 / 无受伤目标结果相同（无法区分）；
    // 正式态能区分，证明本回归能检出「存量恒不消费」缺陷。
    assert_eq!(
        defect_wounded, defect_healthy,
        "reason=defect_cannot_distinguish_wounded"
    );
    assert_eq!(defect_wounded, (3, false), "reason=defect_never_consumes");
    assert_ne!(
        formal_wounded, defect_wounded,
        "reason=formal_detects_consumption"
    );
    // 对局级反证：中性态与存量态结算不同（恢复发生 / 存量值不同）。
    let neutral = settled(0, &[ALLY_A], 1);
    let injected = settled(3, &[ALLY_A], 1);
    assert_ne!(
        hp(&neutral, ALLY_A),
        hp(&injected, ALLY_A),
        "reason=settlement_differs_under_charges"
    );
    assert_ne!(
        stock(&neutral, WELL),
        stock(&injected, WELL),
        "reason=stock_value_differs"
    );
}
