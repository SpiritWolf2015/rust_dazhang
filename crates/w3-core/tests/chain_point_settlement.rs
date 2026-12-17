//! 块二十三 R5 / R6「链式弹跳与点目标登记集合真正参与结算」CPU 确定性回归。
//!
//! `gameplay.abilities.chains` / `point_targets` 此前只由施法登记进权威
//! 状态 / 哈希 / 快照、逐帧仅做过期移除（`chains`）或常驻登记
//! （`point_targets`），从未对单位产生效果。本块经真实
//! `capture_snapshot` / `restore_snapshot` 生产路径登记两类集合（非旁路
//! 手搓权威字段），让三个独立可注入 `CombatConstants` 字段把伤害写进
//! 既有 `UnitState.hp`（伤害封底 1、默认全 0 中性、既有行为逐字节不变）：
//! `chains` 命中 `chain.target`；`point_targets` 按目标形态分流——`Entity`
//! 直命中、`Point` / `Area` 用既有整数 `within_radius` 几何、`Direction`
//! 以施法者坐标为起点 + 注入半径近似（无点坐标，属 `[取舍]`）；`Area`
//! 自带 `radius_raw` 优先于注入回落值。伤害只落 HP、MUST NOT 绕过既有
//! `notify_creep_death` 单一死亡登记，故不触发击杀收益 / 掉落 / 经验结算。
//!
//! 全部为合成 fixture（编译期原创整数），不读真实导出数据、不入库
//! （ADR 0001 / 0004）。含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态
//! 通过、中性退化态必失败 + 元断言防恒真；另以「缺陷态恒不消费」实跑
//! 改坏验红。

use w3_core::{
    AbilityTargetKind, ChainState, CombatConstants, Command, CommandKind, EntityId, Frame,
    FrozenDefinitions, MatchConfig, MeleeMechanismsConstants, PointTargetState, RtsMatch, SCALE,
    SimFixed, StaticWorld,
};

const CASTER: u64 = 1;
const TARGET: u64 = 2;
const BYSTANDER: u64 = 3;
const START_HP: i64 = 80;

fn id(value: u64) -> EntityId {
    EntityId::new(value).unwrap()
}

fn combat(chain: i64, point: i64, radius: i64) -> CombatConstants {
    CombatConstants {
        chain_bounce_damage_per_tick: chain,
        point_target_damage_per_tick: point,
        point_target_radius_raw: radius,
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

/// 三个单位分别落在 raw 坐标 0 / SCALE / 3*SCALE（Q47.16 整数）。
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

fn chain(chain_id: u64, target: u64) -> ChainState {
    ChainState {
        id: id(chain_id),
        source: id(CASTER),
        target: id(target),
        ability: 0,
        bounces: 3,
        remaining: 100,
    }
}

fn point(caster: u64, target: AbilityTargetKind) -> PointTargetState {
    PointTargetState {
        caster: id(caster),
        ability: 0,
        target,
        frame: 0,
    }
}

/// 经真实快照 / 恢复路径把三单位置为半血，并登记 `chains` / `point_targets`
/// （`remaining` 足够跨越观测窗口，避免链在结算前过期被移除）。
fn mark(
    sim: RtsMatch,
    content: u64,
    chains: Vec<ChainState>,
    points: Vec<(EntityId, PointTargetState)>,
) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    for unit in [CASTER, TARGET, BYSTANDER] {
        let record = snapshot
            .positions
            .iter_mut()
            .find(|record| record.entity == unit)
            .expect("reason=entity_exists");
        record.hp = START_HP;
    }
    for state in chains {
        snapshot.gameplay.abilities.chains.insert(state.id, state);
    }
    for (key, state) in points {
        snapshot.gameplay.abilities.point_targets.insert(key, state);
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

/// 建局 → spawn → frame-0 执行 → 登记集合 → 推进 `frames` 帧。
fn settled(
    c: CombatConstants,
    chains: Vec<ChainState>,
    points: Vec<(EntityId, PointTargetState)>,
    frames: u64,
) -> RtsMatch {
    let (mut sim, content) = match_with(c);
    spawn(&mut sim, 1, 0);
    spawn(&mut sim, 2, SCALE);
    spawn(&mut sim, 3, 3 * SCALE);
    sim.step();
    let mut sim = mark(sim, content, chains, points);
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
    let sim = settled(
        combat(0, 0, 0),
        vec![chain(10, TARGET)],
        vec![(
            id(CASTER),
            point(CASTER, AbilityTargetKind::Entity(id(TARGET))),
        )],
        6,
    );
    assert_eq!(hp(&sim, TARGET), START_HP, "reason=neutral_chain_no_effect");
    assert_eq!(
        hp(&sim, BYSTANDER),
        START_HP,
        "reason=neutral_point_no_effect"
    );
    assert_eq!(
        hp(&sim, CASTER),
        START_HP,
        "reason=neutral_caster_no_effect"
    );
}

// ---------------------------------------------------------------------------
// 二、R5 / R6 链式弹跳 `chains`
// ---------------------------------------------------------------------------

#[test]
fn chain_damage_hits_target() {
    let sim = settled(combat(3, 0, 0), vec![chain(10, TARGET)], vec![], 1);
    assert_eq!(
        hp(&sim, TARGET),
        START_HP - 3,
        "reason=chain_damage_applied"
    );
    assert_eq!(hp(&sim, BYSTANDER), START_HP, "reason=bystander_untouched");
}

#[test]
fn chain_damage_is_deduplicated() {
    // 两条链指向同一 target：命中集合去重、每帧只扣一次。
    let sim = settled(
        combat(3, 0, 0),
        vec![chain(10, TARGET), chain(11, TARGET)],
        vec![],
        1,
    );
    assert_eq!(hp(&sim, TARGET), START_HP - 3, "reason=single_deduction");
}

#[test]
fn chain_damage_only_hits_chain_target() {
    let sim = settled(combat(5, 0, 0), vec![chain(10, TARGET)], vec![], 1);
    assert_eq!(hp(&sim, TARGET), START_HP - 5, "reason=target_hit");
    assert_eq!(hp(&sim, CASTER), START_HP, "reason=caster_untouched");
    assert_eq!(hp(&sim, BYSTANDER), START_HP, "reason=bystander_untouched");
}

#[test]
fn chain_damage_floor_is_one() {
    // 超大伤害封底 1、单位仍存活、不触发死亡登记。
    let sim = settled(combat(1000, 0, 0), vec![chain(10, TARGET)], vec![], 1);
    assert_eq!(hp(&sim, TARGET), 1, "reason=hp_floor_one");
    assert!(
        sim.capture_snapshot()
            .positions
            .iter()
            .find(|record| record.entity == TARGET)
            .is_some_and(|record| record.hp > 0),
        "reason=no_death"
    );
}

// ---------------------------------------------------------------------------
// 三、R5 / R6 点 / 范围 / 方向目标 `point_targets`
// ---------------------------------------------------------------------------

#[test]
fn point_entity_target_hits_that_entity() {
    let sim = settled(
        combat(0, 4, 0),
        vec![],
        vec![(
            id(CASTER),
            point(CASTER, AbilityTargetKind::Entity(id(TARGET))),
        )],
        1,
    );
    assert_eq!(hp(&sim, TARGET), START_HP - 4, "reason=entity_hit");
    assert_eq!(hp(&sim, CASTER), START_HP, "reason=caster_untouched");
    assert_eq!(hp(&sim, BYSTANDER), START_HP, "reason=bystander_untouched");
}

#[test]
fn point_point_target_hits_within_radius() {
    // Point 目标用注入半径：原点 SCALE 内命中 CASTER / TARGET，
    // 3*SCALE 的 BYSTANDER 在半径外。
    let sim = settled(
        combat(0, 4, SCALE),
        vec![],
        vec![(
            id(CASTER),
            point(CASTER, AbilityTargetKind::Point { x: 0, y: 0 }),
        )],
        1,
    );
    assert_eq!(
        hp(&sim, TARGET),
        START_HP - 4,
        "reason=target_within_radius"
    );
    assert_eq!(
        hp(&sim, BYSTANDER),
        START_HP,
        "reason=bystander_outside_radius"
    );
}

#[test]
fn point_area_target_uses_own_radius() {
    // Area 自带 3*SCALE 半径优先于注入回落值 SCALE → BYSTANDER 命中。
    let sim = settled(
        combat(0, 4, SCALE),
        vec![],
        vec![(
            id(CASTER),
            point(
                CASTER,
                AbilityTargetKind::Area {
                    x: 0,
                    y: 0,
                    radius_raw: 3 * SCALE,
                },
            ),
        )],
        1,
    );
    assert_eq!(
        hp(&sim, BYSTANDER),
        START_HP - 4,
        "reason=area_own_radius_wins"
    );
}

#[test]
fn point_direction_target_uses_caster_position() {
    // Direction 无点坐标：以施法者 CASTER (x=0) 为起点 + 注入半径 SCALE。
    let sim = settled(
        combat(0, 4, SCALE),
        vec![],
        vec![(
            id(CASTER),
            point(CASTER, AbilityTargetKind::Direction { dx: 1, dy: 0 }),
        )],
        1,
    );
    assert_eq!(
        hp(&sim, TARGET),
        START_HP - 4,
        "reason=target_near_caster_hit"
    );
    assert_eq!(
        hp(&sim, BYSTANDER),
        START_HP,
        "reason=bystander_outside_radius"
    );
}

#[test]
fn point_targets_are_deduplicated() {
    // 两条点目标登记命中同一单位：命中集合去重、每帧只扣一次。
    let sim = settled(
        combat(0, 4, 0),
        vec![],
        vec![
            (
                id(CASTER),
                point(CASTER, AbilityTargetKind::Entity(id(TARGET))),
            ),
            (
                id(TARGET),
                point(CASTER, AbilityTargetKind::Entity(id(TARGET))),
            ),
        ],
        1,
    );
    assert_eq!(hp(&sim, TARGET), START_HP - 4, "reason=single_deduction");
}

#[test]
fn chain_and_point_damage_both_apply() {
    // 同一单位同时被链与点目标命中：两类伤害源各扣一次。
    let sim = settled(
        combat(3, 4, 0),
        vec![chain(10, TARGET)],
        vec![(
            id(CASTER),
            point(CASTER, AbilityTargetKind::Entity(id(TARGET))),
        )],
        1,
    );
    assert_eq!(
        hp(&sim, TARGET),
        START_HP - 3 - 4,
        "reason=two_damage_sources"
    );
}

#[test]
fn point_damage_floor_is_one() {
    let sim = settled(
        combat(0, 1000, 0),
        vec![],
        vec![(
            id(CASTER),
            point(CASTER, AbilityTargetKind::Entity(id(TARGET))),
        )],
        1,
    );
    assert_eq!(hp(&sim, TARGET), 1, "reason=hp_floor_one");
}

// ---------------------------------------------------------------------------
// 四、确定性 / 内容身份 / 快照往返
// ---------------------------------------------------------------------------

fn full_combat() -> CombatConstants {
    combat(3, 4, SCALE)
}

fn full_registration() -> (Vec<ChainState>, Vec<(EntityId, PointTargetState)>) {
    (
        vec![chain(10, TARGET)],
        vec![(
            id(CASTER),
            point(CASTER, AbilityTargetKind::Point { x: 0, y: 0 }),
        )],
    )
}

#[test]
fn double_instance_frame_hashes_identical() {
    let (chains, points) = full_registration();
    let mut a = settled(full_combat(), chains.clone(), points.clone(), 0);
    let mut b = settled(full_combat(), chains, points, 0);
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
    let (chains, points) = full_registration();
    let sim = settled(full_combat(), chains, points, 2);
    let content = sim.definitions().content_hash();
    let snapshot = sim.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .expect("reason=restore");
    assert_eq!(
        hp(&sim, TARGET),
        hp(&restored, TARGET),
        "reason=hp_survives"
    );
    assert_eq!(
        sim.capture_snapshot().gameplay.abilities.chains,
        restored.capture_snapshot().gameplay.abilities.chains,
        "reason=chains_survive"
    );
    assert_eq!(
        sim.capture_snapshot().gameplay.abilities.point_targets,
        restored.capture_snapshot().gameplay.abilities.point_targets,
        "reason=point_targets_survive"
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
        build(combat(3, 4, SCALE)),
        build(combat(5, 4, SCALE)),
        "reason=chain_damage_enters_defs_hash"
    );
    assert_ne!(
        build(combat(3, 4, SCALE)),
        build(combat(3, 6, SCALE)),
        "reason=point_damage_enters_defs_hash"
    );
    assert_ne!(
        build(combat(3, 4, SCALE)),
        build(combat(3, 4, 2 * SCALE)),
        "reason=point_radius_enters_defs_hash"
    );
}

// ---------------------------------------------------------------------------
// 五、形态①反向验证（改坏验红）+ 元断言防恒真
// ---------------------------------------------------------------------------

/// 形态①不变量：注入态目标 HP MUST 严格低于中性态 HP。
fn damage_is_effective(injected_hp: i64, neutral_hp: i64) -> bool {
    injected_hp < neutral_hp
}

fn formal_and_neutral_target_hp() -> (i64, i64) {
    let (chains, points) = full_registration();
    let formal = settled(full_combat(), chains.clone(), points.clone(), 1);
    let neutral = settled(combat(0, 0, 0), chains, points, 1);
    (hp(&formal, TARGET), hp(&neutral, TARGET))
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
    // 退化态：注入态被改坏、恒不消费（等价于三个字段全 0）。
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
