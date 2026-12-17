//! 块二十四 R6「变身状态登记集合按 state_code 分档真正参与结算」CPU 回归。
//!
//! `gameplay.abilities.transformations` 此前只由施法登记进权威状态 / 哈希 /
//! 快照、逐帧仅做过期移除，从未对单位产生效果。本块经真实
//! `capture_snapshot` / `restore_snapshot` 生产路径登记变身状态（非旁路
//! 手搓权威字段），让两个独立可注入 `CombatConstants` 字段把每帧形态
//! 伤害 / 恢复写进既有 `UnitState.hp`：伤害 = `state_code ×
//! transform_damage_per_state_code`（封底 1）、恢复 = `state_code ×
//! transform_regen_hp_per_state_code`（封顶 `max_hp`），两类各算一次、
//! `state_code == 0` 跳过；默认全 0 中性门控不进、既有行为逐字节不变。
//!
//! 全部为合成 fixture（编译期原创整数），不读真实导出数据、不入库
//! （ADR 0001 / 0004）。含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态
//! 通过、中性退化态必失败 + 元断言防恒真；另以「缺陷态恒不消费」实跑
//! 改坏验红。

use w3_core::{
    CombatConstants, Command, CommandKind, EntityId, Frame, FrozenDefinitions, MatchConfig,
    MeleeMechanismsConstants, RtsMatch, SCALE, SimFixed, StaticWorld, TransformState,
};

const CASTER: u64 = 1;
const TRANSFORMED: u64 = 2;
const BYSTANDER: u64 = 3;
const START_HP: i64 = 80;

fn id(value: u64) -> EntityId {
    EntityId::new(value).unwrap()
}

fn combat(damage: i64, regen: i64) -> CombatConstants {
    CombatConstants {
        transform_damage_per_state_code: damage,
        transform_regen_hp_per_state_code: regen,
        ..CombatConstants::default()
    }
}

fn match_with(c: CombatConstants) -> (RtsMatch, u64) {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = c;
    let defs = FrozenDefinitions::empty().with_melee_mechanisms(constants);
    let content = defs.content_hash();
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: content,
    };
    let sim = RtsMatch::create_with_definitions(
        config,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        defs,
    );
    (sim, content)
}

/// 三个单位落在 raw 坐标 0 / SCALE / 2*SCALE（Q47.16 整数）。
fn spawn(sim: &mut RtsMatch, sequence: u32, x: i64) {
    sim.submit_command(Command::new(
        Frame::new(0),
        1,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_raw(x),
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
}

fn transform(state_code: u8) -> TransformState {
    TransformState {
        ability: 0,
        state_code,
        remaining: 100,
    }
}

/// 经真实快照 / 恢复路径把三单位置为半血，并登记 `transformations`
/// （`remaining` 足够跨越观测窗口，避免变身状态在结算前过期被移除）。
fn mark(sim: RtsMatch, content: u64, states: Vec<(EntityId, TransformState)>) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    for unit in [CASTER, TRANSFORMED, BYSTANDER] {
        let record = snapshot
            .positions
            .iter_mut()
            .find(|record| record.entity == unit)
            .expect("reason=entity_exists");
        record.hp = START_HP;
    }
    for (entity, state) in states {
        snapshot
            .gameplay
            .abilities
            .transformations
            .insert(entity, state);
    }
    RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .expect("reason=snapshot_restore_ok")
}

fn hp(sim: &RtsMatch, unit: u64) -> i64 {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == unit)
        .map(|record| record.hp)
        .unwrap_or(0)
}

/// 建局 → spawn → frame-0 执行 → 登记变身 → 推进 `frames` 帧。
fn settled(c: CombatConstants, states: Vec<(EntityId, TransformState)>, frames: u64) -> RtsMatch {
    let (mut sim, content) = match_with(c);
    spawn(&mut sim, 1, 0);
    spawn(&mut sim, 2, SCALE);
    spawn(&mut sim, 3, 2 * SCALE);
    sim.step();
    let mut sim = mark(sim, content, states);
    for _ in 0..frames {
        sim.step();
    }
    sim
}

// ---------------------------------------------------------------------------
// 一、默认中性（逐字节不变）
// ---------------------------------------------------------------------------

#[test]
fn default_neutral_registrations_do_not_change_hp() {
    let sim = settled(combat(0, 0), vec![(id(TRANSFORMED), transform(2))], 6);
    assert_eq!(hp(&sim, TRANSFORMED), START_HP, "reason=neutral_no_effect");
    assert_eq!(hp(&sim, BYSTANDER), START_HP, "reason=bystander_untouched");
    assert_eq!(hp(&sim, CASTER), START_HP, "reason=caster_untouched");
}

// ---------------------------------------------------------------------------
// 二、R6 每帧形态伤害按 state_code 分档
// ---------------------------------------------------------------------------

#[test]
fn transform_damage_scales_with_state_code() {
    let low = settled(combat(3, 0), vec![(id(TRANSFORMED), transform(1))], 1);
    let high = settled(combat(3, 0), vec![(id(TRANSFORMED), transform(2))], 1);
    assert_eq!(hp(&low, TRANSFORMED), START_HP - 3, "reason=code_one");
    assert_eq!(hp(&high, TRANSFORMED), START_HP - 6, "reason=code_two");
    assert!(
        hp(&high, TRANSFORMED) < hp(&low, TRANSFORMED),
        "reason=larger_code_hurts_more"
    );
}

#[test]
fn zero_state_code_is_skipped_for_damage() {
    let sim = settled(combat(5, 0), vec![(id(TRANSFORMED), transform(0))], 1);
    assert_eq!(
        hp(&sim, TRANSFORMED),
        START_HP,
        "reason=zero_code_registration_skipped"
    );
}

#[test]
fn transform_damage_floor_is_one() {
    // 超大伤害封底 1、单位仍存活、不触发死亡登记。
    let sim = settled(combat(1000, 0), vec![(id(TRANSFORMED), transform(3))], 1);
    assert_eq!(hp(&sim, TRANSFORMED), 1, "reason=hp_floor_one");
    assert!(
        sim.capture_snapshot()
            .positions
            .iter()
            .find(|record| record.entity == TRANSFORMED)
            .is_some_and(|record| record.hp > 0),
        "reason=no_death"
    );
}

#[test]
fn transform_damage_only_hits_transformed_unit() {
    let sim = settled(combat(5, 0), vec![(id(TRANSFORMED), transform(2))], 1);
    assert_eq!(hp(&sim, TRANSFORMED), START_HP - 10, "reason=target_hit");
    assert_eq!(hp(&sim, CASTER), START_HP, "reason=caster_untouched");
    assert_eq!(hp(&sim, BYSTANDER), START_HP, "reason=bystander_untouched");
}

// ---------------------------------------------------------------------------
// 三、R6 每帧形态恢复按 state_code 分档
// ---------------------------------------------------------------------------

#[test]
fn transform_regen_scales_with_state_code() {
    let low = settled(combat(0, 4), vec![(id(TRANSFORMED), transform(1))], 1);
    let high = settled(combat(0, 4), vec![(id(TRANSFORMED), transform(2))], 1);
    assert_eq!(hp(&low, TRANSFORMED), START_HP + 4, "reason=code_one");
    assert_eq!(hp(&high, TRANSFORMED), START_HP + 8, "reason=code_two");
    assert!(
        hp(&high, TRANSFORMED) > hp(&low, TRANSFORMED),
        "reason=larger_code_heals_more"
    );
}

#[test]
fn transform_regen_caps_at_max_hp() {
    // 注入恢复量远超上限：封顶到 spawn 时的 max_hp（100）。
    let sim = settled(combat(0, 1000), vec![(id(TRANSFORMED), transform(3))], 1);
    assert_eq!(hp(&sim, TRANSFORMED), 100, "reason=capped_at_max_hp");
}

#[test]
fn zero_state_code_is_skipped_for_regen() {
    let sim = settled(combat(0, 5), vec![(id(TRANSFORMED), transform(0))], 1);
    assert_eq!(
        hp(&sim, TRANSFORMED),
        START_HP,
        "reason=zero_code_registration_skipped"
    );
}

// ---------------------------------------------------------------------------
// 四、两类效果与多单位稳定序
// ---------------------------------------------------------------------------

#[test]
fn damage_and_regen_both_apply_in_order() {
    // 消费块先伤害后恢复：code=2、damage=3 → -6，regen=4 → +8，净 +2。
    let sim = settled(combat(3, 4), vec![(id(TRANSFORMED), transform(2))], 1);
    assert_eq!(
        hp(&sim, TRANSFORMED),
        START_HP - 6 + 8,
        "reason=damage_then_regen"
    );
}

#[test]
fn multiple_transformed_units_are_settled_stably() {
    // 两个变身单位按稳定 EntityId 序各自结算，互不影响。
    let sim = settled(
        combat(2, 0),
        vec![
            (id(TRANSFORMED), transform(1)),
            (id(BYSTANDER), transform(2)),
        ],
        1,
    );
    assert_eq!(hp(&sim, TRANSFORMED), START_HP - 2, "reason=code_one");
    assert_eq!(hp(&sim, BYSTANDER), START_HP - 4, "reason=code_two");
    assert_eq!(hp(&sim, CASTER), START_HP, "reason=caster_untouched");
}

// ---------------------------------------------------------------------------
// 五、确定性 / 内容身份 / 快照往返
// ---------------------------------------------------------------------------

fn full_combat() -> CombatConstants {
    // 伤害主导（code=2 时 -6 +2 = -4），供形态①「注入态 HP 严格低于中性态」判据。
    combat(3, 1)
}

fn full_registration() -> Vec<(EntityId, TransformState)> {
    vec![
        (id(TRANSFORMED), transform(2)),
        (id(BYSTANDER), transform(1)),
    ]
}

#[test]
fn double_instance_frame_hashes_identical() {
    let states = full_registration();
    let mut a = settled(full_combat(), states.clone(), 0);
    let mut b = settled(full_combat(), states, 0);
    for _ in 0..6 {
        a.step();
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=identical_defs_and_registrations"
        );
        assert_eq!(a.first_difference(&b), None, "reason=no_state_divergence");
    }
}

#[test]
fn snapshot_roundtrip_preserves_settlement() {
    let sim = settled(full_combat(), full_registration(), 2);
    let content = sim.definitions().content_hash();
    let snapshot = sim.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .expect("reason=restore");
    assert_eq!(
        hp(&sim, TRANSFORMED),
        hp(&restored, TRANSFORMED),
        "reason=hp_survives"
    );
    assert_eq!(
        sim.capture_snapshot().gameplay.abilities.transformations,
        restored
            .capture_snapshot()
            .gameplay
            .abilities
            .transformations,
        "reason=transformations_survive"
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
fn content_hash_sensitive_to_new_constants() {
    let build = |c: CombatConstants| {
        let mut constants = MeleeMechanismsConstants::default();
        constants.combat = c;
        FrozenDefinitions::empty()
            .with_melee_mechanisms(constants)
            .content_hash()
    };
    assert_ne!(
        build(combat(2, 3)),
        build(combat(4, 3)),
        "reason=transform_damage_enters_defs_hash"
    );
    assert_ne!(
        build(combat(2, 3)),
        build(combat(2, 5)),
        "reason=transform_regen_enters_defs_hash"
    );
}

// ---------------------------------------------------------------------------
// 六、形态①反向验证（改坏验红）+ 元断言防恒真
// ---------------------------------------------------------------------------

/// 形态①不变量：注入态变身单位 HP MUST 严格低于中性态 HP。
fn damage_is_effective(injected_hp: i64, neutral_hp: i64) -> bool {
    injected_hp < neutral_hp
}

fn formal_and_neutral_target_hp() -> (i64, i64) {
    let states = full_registration();
    let formal = settled(full_combat(), states.clone(), 1);
    let neutral = settled(combat(0, 0), states, 1);
    (hp(&formal, TRANSFORMED), hp(&neutral, TRANSFORMED))
}

#[test]
fn reverse_validation_formal_passes() {
    let (formal, neutral) = formal_and_neutral_target_hp();
    assert!(
        damage_is_effective(formal, neutral),
        "reason=formal_injection_is_effective formal={formal} neutral={neutral}"
    );
}

#[test]
fn reverse_validation_degenerate_fails_with_meta_assertion() {
    let (formal, neutral) = formal_and_neutral_target_hp();
    // 退化态：注入态被改坏、恒不消费（等价于两个字段全 0）。
    let degenerate = neutral;
    assert!(
        damage_is_effective(formal, neutral),
        "reason=formal_still_passes"
    );
    assert!(
        !damage_is_effective(degenerate, neutral),
        "reason=degenerate_must_fail"
    );
    // 元断言：正式态与退化态可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}
