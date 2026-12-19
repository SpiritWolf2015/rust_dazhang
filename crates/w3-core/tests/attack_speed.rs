//! 块三十三 R6.4「攻速承接 + 攻击冷却权威字段」CPU 确定性回归。
//!
//! 块四把三属性做成按等级纯派生、块三十二承接属性书永久加成，均明确登记
//! 「攻速（`AgiAttackSpeedBonus`）未承接」。内核此前**无任何攻击间隔权威
//! 字段**、攻击每帧结算一次（30 Hz 即每秒 30 次）。本块新增 1 个权威
//! 运行态字段 `UnitGameplayState.attack_cooldown_frames`（默认 0），经
//! 默认中性可注入的 `CombatConstants.base_attack_interval_frames` /
//! `agi_attack_speed_percent_per_point` 把「每 N 个整数帧结算一次攻击」
//! 落地，敏捷（等级派生 `hero_attributes` + 属性书永久
//! `StatMods.bonus_agi`）按整数百分比缩短间隔。默认 `base = 0` 时门控
//! 短路、走原 `attacks` 引用零拷贝、既有逐帧结算逐字节不变（ADR 0002）。
//!
//! 新增权威运行态字段联动 `SNAPSHOT_VERSION` / `SIM_VERSION` /
//! `PROTOCOL_VERSION` 15→16。全部 fixture 为合成原创整数 `[待核]`，
//! 不读真实导出数据、不入库（ADR 0001 / 0004）。含 `CODEBUDDY.md §5`
//! 形态①反向验证 + 元断言防退化，两处接线分别改坏验红。

use w3_core::{
    CombatConstants, Command, CommandKind, EntityId, Frame, FrozenDefinitions, HeroState,
    MatchConfig, MeleeMechanismsConstants, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION, SimFixed,
    StaticWorld,
};

/// 攻击者（owner = 2，dmg = 10）。frame-0 两条 Spawn 按 `PlayerId` 优先
/// 稳定排序，player 1 的靶子先分配 id 1、player 2 的攻击者后分配 id 2。
const ATTACKER: u64 = 2;
/// 靶子（owner = 1），高血量便于观察多次攻击间隔。
const TARGET: u64 = 1;
const DAMAGE: i64 = 10;
const TARGET_HP: i64 = 10_000;

fn id(value: u64) -> EntityId {
    EntityId::new(value).unwrap()
}

fn world() -> StaticWorld {
    StaticWorld::open_world(16, 16, SimFixed::ONE)
}

fn defs(base: u32, percent: i64, agi_per_level: i64) -> FrozenDefinitions {
    let combat = CombatConstants {
        base_attack_interval_frames: base,
        agi_attack_speed_percent_per_point: percent,
        hero_agi_per_level: agi_per_level,
        ..CombatConstants::default()
    };
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = combat;
    FrozenDefinitions::empty().with_melee_mechanisms(constants)
}

fn spawn(sim: &mut RtsMatch, sequence: u32, player: u8, damage: i64) {
    sim.submit_command(Command::new(
        Frame::new(0),
        player,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::ONE,
            y: SimFixed::ZERO,
            hp: TARGET_HP,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: damage,
            attack_range: SimFixed::from_int(100).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    ))
    .expect("reason=valid_spawn");
}

/// frame-0 装配两个实体（id 1 攻击方 / id 2 靶子，敌对阵营）。
fn match_with(base: u32, percent: i64, agi_per_level: i64) -> (RtsMatch, u64) {
    let frozen = defs(base, percent, agi_per_level);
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
    spawn(&mut sim, 1, 2, DAMAGE);
    spawn(&mut sim, 2, 1, 0);
    sim.step();
    (sim, content)
}

/// frame 1..=frames 每帧提交一条 `Attack` 命令并推进一帧。
fn run_attacks(sim: &mut RtsMatch, frames: u64) {
    run_attacks_from(sim, 1, frames);
}

/// 从 `start` 起连续 `frames` 帧，每帧提交一条 `Attack` 命令并推进一帧。
fn run_attacks_from(sim: &mut RtsMatch, start: u64, frames: u64) {
    for frame in start..start + frames {
        sim.submit_command(Command::new(
            Frame::new(frame),
            2,
            100 + frame as u32,
            CommandKind::Attack {
                attacker: id(ATTACKER),
                target: id(TARGET),
            },
        ))
        .expect("reason=valid_attack");
        sim.step();
    }
}

fn record(sim: &RtsMatch, entity: u64) -> w3_core::PositionRecord {
    sim.capture_snapshot()
        .positions
        .into_iter()
        .find(|record| record.entity == entity)
        .expect("reason=entity_exists")
}

fn target_hp(sim: &RtsMatch) -> i64 {
    record(sim, TARGET).hp
}

fn cooldown(sim: &RtsMatch) -> u32 {
    record(sim, ATTACKER).gameplay.attack_cooldown_frames
}

/// 经真实快照 / 恢复生产路径注入 attacker 的只读权威态改动。
fn with_attacker_state(
    sim: RtsMatch,
    content: u64,
    mutate: impl FnOnce(&mut w3_core::UnitGameplayState),
) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    let record = snapshot
        .positions
        .iter_mut()
        .find(|record| record.entity == ATTACKER)
        .expect("reason=attacker_exists");
    mutate(&mut record.gameplay);
    RtsMatch::restore_snapshot(snapshot, world(), content).expect("reason=snapshot_restore_ok")
}

// ---------------------------------------------------------------------------
// 默认中性 / 门控短路
// ---------------------------------------------------------------------------

#[test]
fn default_neutral_attacks_every_frame_and_never_writes_cooldown() {
    let (mut sim, _) = match_with(0, 0, 0);
    run_attacks(&mut sim, 9);
    assert_eq!(
        target_hp(&sim),
        TARGET_HP - DAMAGE * 9,
        "reason=neutral_attacks_nine_times_in_nine_frames"
    );
    assert_eq!(cooldown(&sim), 0, "reason=neutral_cooldown_stays_zero");
    // 新增常量全 0 时定义身份与未注入内核默认一致（哈希布局不因取默认值变化）。
    assert_eq!(
        defs(0, 0, 0).content_hash(),
        FrozenDefinitions::empty().content_hash(),
        "reason=neutral_definitions_are_identical"
    );
}

#[test]
fn injected_base_gates_to_every_third_frame() {
    let (mut sim, _) = match_with(3, 0, 0);
    run_attacks(&mut sim, 9);
    // frame 1 / 4 / 7 命中，共 3 次。
    assert_eq!(
        target_hp(&sim),
        TARGET_HP - DAMAGE * 3,
        "reason=interval_three_means_three_attacks"
    );
}

#[test]
fn cooldown_counts_down_between_attacks() {
    let (mut sim, _) = match_with(3, 0, 0);
    run_attacks_from(&mut sim, 1, 1);
    assert_eq!(
        cooldown(&sim),
        2,
        "reason=cooldown_set_to_interval_minus_one"
    );
    let hp_after_first = target_hp(&sim);
    run_attacks_from(&mut sim, 2, 1); // frame 2：递减到 1、跳过
    assert_eq!(cooldown(&sim), 1, "reason=cooldown_decrements_each_frame");
    assert_eq!(
        target_hp(&sim),
        hp_after_first,
        "reason=no_attack_while_cooling"
    );
    run_attacks_from(&mut sim, 3, 1); // frame 3：递减到 0、跳过
    assert_eq!(cooldown(&sim), 0, "reason=cooldown_reaches_zero");
    assert_eq!(target_hp(&sim), hp_after_first, "reason=still_no_attack");
    run_attacks_from(&mut sim, 4, 1); // frame 4：再次攻击
    assert_eq!(cooldown(&sim), 2, "reason=cooldown_reset_after_attack");
    assert_eq!(
        target_hp(&sim),
        hp_after_first - DAMAGE,
        "reason=attack_resumes_after_interval"
    );
}

// ---------------------------------------------------------------------------
// 敏捷缩短间隔：形态①纯函数 + 元断言 + 集成（权威态 bonus_agi / 等级派生）
// ---------------------------------------------------------------------------

#[test]
fn attack_interval_pure_function_with_meta_assertion() {
    let combat = CombatConstants {
        base_attack_interval_frames: 4,
        agi_attack_speed_percent_per_point: 50,
        ..CombatConstants::default()
    };
    // 元断言：percent = 0 时恒返回 base，防「缺陷态必失败」退化成恒真，
    // 也防中性行为被改坏。
    let neutral = CombatConstants {
        base_attack_interval_frames: 4,
        agi_attack_speed_percent_per_point: 0,
        ..CombatConstants::default()
    };
    assert_eq!(
        neutral.attack_interval(5),
        4,
        "reason=zero_percent_equals_base_interval"
    );
    // 敏捷 2 × percent 50 = 100% → denom 200 → interval = 4*100/200 = 2。
    assert_eq!(
        combat.attack_interval(2),
        2,
        "reason=agility_shortens_interval"
    );
    assert!(
        combat.attack_interval(2) < combat.attack_interval(0),
        "reason=injected_agility_strictly_shortens"
    );
    // base = 0 恒 0（门控关闭），极端敏捷也封顶到 1 帧、不出现 0 帧。
    let disabled = CombatConstants {
        base_attack_interval_frames: 0,
        agi_attack_speed_percent_per_point: 50,
        ..CombatConstants::default()
    };
    assert_eq!(
        disabled.attack_interval(9),
        0,
        "reason=disabled_base_returns_zero"
    );
    assert_eq!(
        combat.attack_interval(1000),
        1,
        "reason=interval_is_capped_at_one_frame"
    );
}

#[test]
fn authoritative_bonus_agi_shortens_settled_interval() {
    let (sim, content) = match_with(4, 50, 0);
    let mut sim = with_attacker_state(sim, content, |gameplay| {
        gameplay.stat_mods.bonus_agi = 2;
    });
    run_attacks(&mut sim, 8);
    // interval = 2 → frame 1 / 3 / 5 / 7 命中，共 4 次。
    assert_eq!(
        target_hp(&sim),
        TARGET_HP - DAMAGE * 4,
        "reason=bonus_agi_doubles_attack_rate"
    );
    // 无 bonus 对照：interval = 4 → frame 1 / 5 命中，共 2 次。
    let (mut neutral, _) = match_with(4, 50, 0);
    run_attacks(&mut neutral, 8);
    assert_eq!(
        target_hp(&neutral),
        TARGET_HP - DAMAGE * 2,
        "reason=without_bonus_agi_interval_stays_four"
    );
}

#[test]
fn hero_level_derived_agility_shortens_settled_interval() {
    let (sim, content) = match_with(4, 50, 2);
    let mut sim = with_attacker_state(sim, content, |gameplay| {
        gameplay.hero = Some(HeroState { level: 1, xp: 0 });
    });
    run_attacks(&mut sim, 8);
    // 1 级 × hero_agi_per_level 2 = 敏捷 2 → interval 2 → 4 次。
    assert_eq!(
        target_hp(&sim),
        TARGET_HP - DAMAGE * 4,
        "reason=level_derived_agility_shortens_interval"
    );
}

// ---------------------------------------------------------------------------
// 四处同步 / 确定性 / 快照 / 内容身份 / 版本号
// ---------------------------------------------------------------------------

#[test]
fn cooldown_enters_state_hash_and_first_difference() {
    let (mut sim, content) = match_with(3, 0, 0);
    run_attacks(&mut sim, 1);
    assert_eq!(cooldown(&sim), 2, "reason=cooldown_is_nonzero");
    // 同 defs / 同命令历史 A-B 对照：只改权威冷却值。
    let mut altered = sim.capture_snapshot();
    for record in &mut altered.positions {
        if record.entity == ATTACKER {
            record.gameplay.attack_cooldown_frames = 1;
        }
    }
    let other = RtsMatch::restore_snapshot(altered, world(), content).expect("reason=restore_ok");
    assert_ne!(
        sim.compute_state_hash(),
        other.compute_state_hash(),
        "reason=cooldown_enters_state_hash"
    );
    assert_eq!(
        sim.first_difference(&other),
        Some("units"),
        "reason=first_difference_detects_cooldown"
    );
}

#[test]
fn snapshot_roundtrip_preserves_cooldown() {
    let (mut sim, _) = match_with(3, 0, 0);
    run_attacks(&mut sim, 1);
    let snapshot = sim.capture_snapshot();
    let expected = snapshot.content_hash;
    let restored = RtsMatch::restore_snapshot(snapshot, world(), expected)
        .expect("reason=snapshot_restore_ok");
    assert_eq!(
        cooldown(&restored),
        cooldown(&sim),
        "reason=cooldown_survives_roundtrip"
    );
    assert_eq!(
        sim.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=hash_identical_after_roundtrip"
    );
}

#[test]
fn two_instances_are_deterministic() {
    let (mut a, _) = match_with(3, 50, 0);
    let (mut b, _) = match_with(3, 50, 0);
    run_attacks(&mut a, 9);
    run_attacks(&mut b, 9);
    assert_eq!(
        a.compute_state_hash(),
        b.compute_state_hash(),
        "reason=two_instances_same_hash"
    );
    assert_eq!(
        a.first_difference(&b),
        None,
        "reason=two_instances_identical"
    );
}

#[test]
fn attack_speed_constants_change_content_identity() {
    assert_ne!(
        defs(3, 0, 0).content_hash(),
        defs(0, 0, 0).content_hash(),
        "reason=base_interval_enters_defs_hash"
    );
    assert_ne!(
        defs(3, 50, 0).content_hash(),
        defs(3, 0, 0).content_hash(),
        "reason=agi_percent_enters_defs_hash"
    );
}

#[test]
fn version_numbers_report_v19() {
    assert_eq!(SNAPSHOT_VERSION, 21, "reason=snapshot_version_20");
    assert_eq!(SIM_VERSION, 21, "reason=sim_version_19");
}
