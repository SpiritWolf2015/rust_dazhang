//! C31 代码门 B1 修复专项：运行时三乘子形状接线经 `step()` /
//! `apply_ability_effect()` 结算链生效，缺表 / 未登记 code / 中性夹具
//! 逐字节回落 C30 链，且接线不引入不可确定性数据。
//!
//! 与 `ability_wave_settlement_shapes.rs` 的纯函数专项互补：本文件只走
//! 生产接缝（`submit_command` / `submit_gameplay_command` / `step()` /
//! 阶段 8 的 `advance_gameplay_timers()` 与阶段 11 唯一随机流提交 /
//! `apply_ability_effects()` → `apply_ability_effect()` →
//! `wave_settled_damage()`），不直调形状纯函数
//! 代替结算链；纯函数只用来给出同口径的期望金额。形态①第二证据
//! 「刻意去掉接线恒 `None` 必失败」在 VM 内 A-B 验红并留档 `/tmp`。
//!
//! 全部为内联合成原创整数夹具，零资产 / 零外部依赖 / 零 `f64` /
//! 零 `HashMap` / 零墙钟 / 零独立随机源 / 零新增权威运行态字段；
//! 三版本号 29 不 bump、不改 `sim_match_frame.rs` / 四处同步 /
//! `compute_defs_hash` / 四件套与规格门指纹。数值真值由测试注入、
//! 不冻结进编译期默认常量（ADR 0004）。

use std::collections::BTreeSet;

use w3_core::ability_semantics::code_id;
use w3_core::{
    AbilityDef, AbilityLevelDef, CombatConstants, Command, CommandKind, DefId, EffectDef,
    EffectKind, EntityId, Frame, FrozenDefinitions, GameplayCommand, GameplayCommandKind,
    MatchConfig, MeleeMechanismsConstants, RtsMatch, SCALE, SimFixed, StaticWorld, UnitDef,
    settled_wave_amount, settled_wave_amount_shaped, wave_field, wave_settlement_shape,
};

/// 三乘子全开的登记 code（`ANrf`），既作技能 `DefId` 又作形状分派键。
const SHAPE_CODE: DefId = code_id("ANrf");
/// 刻意不在 213 真 code 白名单 / 静态表内的未登记 code。
const UNREGISTERED_CODE: DefId = code_id("ZZZZ");
const WORKER_DEF: DefId = 702;
const START_HP: i64 = 10_000;
/// 与 `SYNTHETIC_ABILITY_SYSTEM_CONSTANTS.point_radius_raw` 同源的回退半径。
const POINT_RADIUS: i64 = 3 << 16;
/// 目标相对波心的整数横坐标（`SimFixed::from_int` 等价 Q47.16 raw）。
const TARGET_X: i64 = 4;
const DAMAGE_PER_WAVE: i64 = 60;
const MAX_DAMAGE_PER_WAVE: i64 = 100;

/// 中性等级真值（形状槽全 0 为缺表 / 合成夹具）。
fn level() -> AbilityLevelDef {
    AbilityLevelDef {
        mana_cost: 0,
        cooldown_frames: 0,
        cast_frames: 0,
        duration_frames: 0,
        hero_duration_frames: 0,
        area_raw: 0,
        range_raw: 0,
        data: [0i64; 9],
        data_fixed: [0i64; 9],
        targs_mask: 0,
        unit_id: 0,
        buff_id: 0,
        effect_id: 0,
    }
}

/// 注入等级真值：均分 / 上限 / 建筑减伤 / 预算帧保持不变，
/// `shaped` 为真时再注入三乘子与两环形状槽位真值（ADR 0004）。
fn truth(shaped: bool) -> AbilityLevelDef {
    let mut t = level();
    t.data[1] = DAMAGE_PER_WAVE;
    t.data[5] = MAX_DAMAGE_PER_WAVE;
    t.data_fixed[3] = SCALE / 2;
    t.cast_frames = 2;
    if shaped {
        t.data[6] = 2 * SCALE;
        t.data_fixed[5] = 10 * SCALE;
        t.data_fixed[7] = SCALE / 2;
        t.data_fixed[8] = 3 * SCALE / 2;
    }
    t
}

/// 效果链先落 `Zone`（写既有受益集与波心几何），再由 `Wave` 结算伤害。
fn chain() -> Vec<EffectDef> {
    vec![
        EffectDef {
            kind: EffectKind::Zone,
            amount: 0,
            duration_frames: 1,
        },
        EffectDef {
            kind: EffectKind::Wave,
            amount: DAMAGE_PER_WAVE,
            duration_frames: 5,
        },
    ]
}

fn ability(level: AbilityLevelDef) -> AbilityDef {
    AbilityDef {
        mana_cost: 0,
        cooldown_frames: 0,
        cast_frames: 0,
        behavior: 0,
        effects: chain(),
        // 语义码留中性，避免激活 `conditional_effects()` 的额外效果链；
        // 形状分派只认 `ability` 这个 `DefId`（`wave_settlement_rule()` 双门控）。
        semantic_code: 0,
        levels: vec![level],
    }
}

fn unit_defs() -> Vec<(DefId, UnitDef)> {
    vec![(
        WORKER_DEF,
        UnitDef {
            hp: START_HP,
            mana: 0,
            speed_raw: 3 << 16,
            damage: 1,
            range_raw: 10 << 16,
            supply: 1,
            train_frames: 1,
        },
    )]
}

fn definitions(code: DefId, level: AbilityLevelDef, chain_tick: i64) -> FrozenDefinitions {
    let mut mechanisms = MeleeMechanismsConstants::default();
    mechanisms.combat = CombatConstants {
        chain_bounce_damage_per_tick: chain_tick,
        ..CombatConstants::default()
    };
    FrozenDefinitions::new(
        unit_defs(),
        vec![(code, ability(level))],
        Vec::new(),
        Vec::new(),
    )
    .expect("reason=definitions_valid")
    .with_melee_mechanisms(mechanisms)
}

fn spawn(owner: u8, sequence: u32, x: i64) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).expect("reason=fixed_conversion"),
            y: SimFixed::ZERO,
            hp: START_HP,
            speed: SimFixed::from_raw(3 << 16),
            attack_damage: 1,
            attack_range: SimFixed::ZERO,
            unit_def: WORKER_DEF,
            facing: 0,
        },
    )
}

/// 生产接缝：注入冻结定义 + 两单位 + 帧 0 实体目标施法（不推进帧）。
fn build(code: DefId, shaped: bool, chain_tick: i64) -> RtsMatch {
    let defs = definitions(code, truth(shaped), chain_tick);
    let content = defs.content_hash();
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: content,
        },
        StaticWorld::default(),
        defs,
    );
    sim.submit_command(spawn(1, 1, 0))
        .expect("reason=caster_spawn");
    sim.submit_command(spawn(2, 2, TARGET_X))
        .expect("reason=target_spawn");
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(0),
        1,
        1,
        GameplayCommandKind::Cast {
            caster: EntityId::new(1).expect("reason=entity_id"),
            ability: code,
            target: EntityId::new(2).expect("reason=entity_id"),
        },
    ))
    .expect("reason=cast_rejected");
    sim
}

fn target_hp(sim: &RtsMatch) -> i64 {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == 2)
        .expect("reason=target_present")
        .hp
}

/// 从帧提交后的权威快照按生产同源口径取波心几何、目标生命与受益者数。
/// `Zone` 在同帧效果链中先于 `Wave` 写入，故此处读数与结算时同值。
fn settlement_inputs(sim: &RtsMatch) -> (i64, i64, i64, i64, usize) {
    let snapshot = sim.capture_snapshot();
    let zone = snapshot
        .gameplay
        .abilities
        .zones
        .values()
        .next()
        .expect("reason=zone_present");
    let target = snapshot
        .positions
        .iter()
        .find(|record| record.entity == 2)
        .expect("reason=target_present");
    let beneficiaries: BTreeSet<EntityId> = snapshot
        .gameplay
        .abilities
        .zones
        .values()
        .flat_map(|zone| zone.beneficiaries.iter().copied())
        .collect();
    (
        target.max_hp,
        target.x.saturating_sub(zone.x),
        target.y.saturating_sub(zone.y),
        zone.radius_raw,
        beneficiaries.len(),
    )
}

/// 接线源码身份：主 / 第二消费点都调 shaped 变体且形状派生只落在
/// 既有结算 helper 内，`sim_match_frame.rs` 仍不含形状模块引用。
fn wiring_ok(combat_src: &str, items_src: &str, frame_src: &str) -> bool {
    combat_src.contains("settled_wave_damage_shaped(")
        && combat_src.contains("wave_settlement_shape(")
        && combat_src.contains("pub(super) fn wave_center(")
        && combat_src.contains("shape.as_ref()")
        && items_src.contains("settled_wave_amount_shaped(")
        && items_src.contains("wave_settlement_shape(")
        && items_src.contains("shape.as_ref()")
        && !frame_src.contains("wave_settlement_shape")
}

// ---------------------------------------------------------------------------
// ① `step()` → 阶段 11 → `wave_settled_damage()` 的 Some 生效与 None 回落
// ---------------------------------------------------------------------------

/// ① 结算链专项：`Some(shape)` 在真实 `step()` 链生效；中性夹具
/// （`shape=None`）与 C30 链（`settled_wave_amount()`）逐字节一致。
#[test]
fn step_chain_some_shape_takes_effect_and_none_falls_back_to_c30() {
    let mut active = build(SHAPE_CODE, true, 0);
    let mut neutral = build(SHAPE_CODE, false, 0);
    // 固定帧阶段链：阶段 8 的 `advance_gameplay_timers()` 消费施法效果链，
    // 阶段 11 恰好提交一次主 LCG；先施法再交错推进同一帧。
    neutral.step();
    active.step();
    let (max_hp, dx, dy, radius, beneficiaries) = settlement_inputs(&active);
    assert_eq!(max_hp, START_HP, "reason=target_max_hp_same_as_vitals");
    assert_eq!(dx, TARGET_X * SCALE, "reason=q47_integer_dx");
    assert_eq!(dy, 0, "reason=q47_integer_dy");
    assert_eq!(radius, POINT_RADIUS, "reason=zone_radius_same_source");
    assert!(beneficiaries > 0, "reason=beneficiaries_present");
    // 同口径期望金额：`field` 与生产 helper 同样取 `wave_field(level, 回退半径)`，
    // 形状与生产 helper 同样由 `wave_settlement_shape` 派生（不直调代替结算链）。
    let field = wave_field(&truth(true), POINT_RADIUS);
    let shape = wave_settlement_shape(SHAPE_CODE, &truth(true), max_hp, dx, dy, radius)
        .expect("reason=shape_present");
    let shaped = settled_wave_amount_shaped(&field, beneficiaries, false, Some(&shape));
    let fallback = settled_wave_amount_shaped(&field, beneficiaries, false, None);
    assert_eq!(
        fallback,
        settled_wave_amount(&field, beneficiaries, false),
        "reason=c30_chain"
    );
    assert_ne!(shaped, fallback, "reason=shape_is_discriminating");
    assert_eq!(
        target_hp(&active),
        START_HP - shaped,
        "reason=some_shape_effective"
    );
    assert_eq!(
        target_hp(&neutral),
        START_HP - fallback,
        "reason=none_byte_for_byte"
    );
    assert_ne!(
        target_hp(&active),
        target_hp(&neutral),
        "reason=chain_differs"
    );
    assert_ne!(
        active.compute_state_hash(),
        neutral.compute_state_hash(),
        "reason=hash_differs"
    );
    assert_ne!(
        active.first_difference(&neutral),
        None,
        "reason=first_diff_detects"
    );
}

/// ② 未登记 code / 中性夹具两种「无值」形态都逐字节回落 C30 链。
#[test]
fn step_chain_unregistered_code_and_neutral_fixture_fall_back() {
    assert_eq!(
        wave_settlement_shape(
            UNREGISTERED_CODE,
            &truth(true),
            START_HP,
            0,
            0,
            POINT_RADIUS
        ),
        None,
        "reason=unregistered_shape_rejected"
    );
    assert_eq!(
        wave_settlement_shape(SHAPE_CODE, &level(), START_HP, 0, 0, POINT_RADIUS),
        None,
        "reason=neutral_fixture_rejected"
    );
    let mut unregistered = build(UNREGISTERED_CODE, true, 0);
    let mut neutral = build(SHAPE_CODE, false, 0);
    unregistered.step();
    neutral.step();
    assert_eq!(
        target_hp(&unregistered),
        target_hp(&neutral),
        "reason=both_fall_back_byte_for_byte"
    );
    let (_, _, _, _, beneficiaries) = settlement_inputs(&neutral);
    let field = wave_field(&truth(false), POINT_RADIUS);
    assert_eq!(
        target_hp(&neutral),
        START_HP - settled_wave_amount(&field, beneficiaries, false),
        "reason=c30_chain_amount"
    );
}

// ---------------------------------------------------------------------------
// ③ 源码身份元断言（形态①第一证据补强）与 ④ 确定性回归
// ---------------------------------------------------------------------------

/// ③ 接线源码身份元断言：刻意去掉接线（恒 `None`）的缺陷态必失败，
/// 正式实现必通过；`sim_match_frame.rs` 仍零引用形状模块。
#[test]
fn runtime_wiring_source_identity_defect_state_is_discriminating() {
    let combat_src = include_str!("../src/sim_match_combat.rs");
    let items_src = include_str!("../src/sim_match_items_faction.rs");
    let frame_src = include_str!("../src/sim_match_frame.rs");
    assert!(
        wiring_ok(combat_src, items_src, frame_src),
        "reason=wiring_present"
    );
    let broken_combat = combat_src.replace("shape.as_ref()", "None");
    assert!(
        !wiring_ok(&broken_combat, items_src, frame_src),
        "reason=defect_constant_none_must_fail"
    );
    let broken_items = items_src.replace("shape.as_ref()", "None");
    assert!(
        !wiring_ok(combat_src, &broken_items, frame_src),
        "reason=defect_hop_constant_none_must_fail"
    );
    let broken_frame = format!("{frame_src}\nfn step_wave_shapes() {{ wave_settlement_shape(); }}");
    assert!(
        !wiring_ok(combat_src, items_src, &broken_frame),
        "reason=defect_second_executor_must_fail"
    );
    // 波心几何只由既有 `ZoneState` 稳定 `EntityId` 序派生，不引第二套口径。
    assert!(
        combat_src
            .contains("zones\n        .values()\n        .find(|zone| zone.ability == ability)")
            && combat_src.contains("saturating_sub(center_x)")
            && combat_src.contains("saturating_sub(center_y)"),
        "reason=stable_entity_order_geometry"
    );
}

/// ④ 双实例交错 `step()` 逐帧哈希 / 快照一致、`first_difference()` 为
/// `None`、快照往返一致：接线只读既有权威态，不引入不可确定性数据。
#[test]
fn step_chain_dual_instance_snapshot_roundtrip_stays_deterministic() {
    let defs = definitions(SHAPE_CODE, truth(true), 0);
    let content = defs.content_hash();
    let (mut first, _) = (build(SHAPE_CODE, true, 0), content);
    let (mut second, _) = (build(SHAPE_CODE, true, 0), content);
    for frame in 0..8 {
        if frame % 2 == 0 {
            first.step();
            second.step();
        } else {
            second.step();
            first.step();
        }
        assert_eq!(
            first.compute_state_hash(),
            second.compute_state_hash(),
            "reason=dual_instance_hash frame={frame}"
        );
        assert_eq!(
            first.capture_snapshot(),
            second.capture_snapshot(),
            "reason=dual_instance_snapshot frame={frame}"
        );
        assert_eq!(first.first_difference(&second), None, "reason=no_diff");
    }
    let snapshot = first.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(snapshot.clone(), StaticWorld::default(), content)
        .expect("reason=snapshot_restore_ok");
    assert_eq!(first.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(snapshot, restored.capture_snapshot(), "reason=roundtrip");
    assert_eq!(first.first_difference(&restored), None);
}

/// ⑤ 第二消费点 `wave_hop_amount()` 接线在链式弹跳帧阶段生效：
/// 注入 `chain_bounce_damage_per_tick` 激活既有 `chains` 扣血路径，
/// 形状侧与中性夹具侧金额不同；同口径期望由 shaped 变体给出。
#[test]
fn wave_hop_amount_runtime_wiring_takes_effect() {
    let mut shaped = build(SHAPE_CODE, true, 1);
    let mut neutral = build(SHAPE_CODE, false, 1);
    shaped.step();
    neutral.step();
    let (max_hp, dx, dy, radius, beneficiaries) = settlement_inputs(&shaped);
    let field = wave_field(&truth(true), POINT_RADIUS);
    let shape = wave_settlement_shape(SHAPE_CODE, &truth(true), max_hp, dx, dy, radius)
        .expect("reason=shape_present");
    assert_ne!(
        settled_wave_amount_shaped(&field, beneficiaries, false, Some(&shape)),
        settled_wave_amount_shaped(&field, beneficiaries, false, None),
        "reason=hop_shape_is_discriminating"
    );
    assert_ne!(
        target_hp(&shaped),
        target_hp(&neutral),
        "reason=hop_chain_differs"
    );
    assert_ne!(
        shaped.compute_state_hash(),
        neutral.compute_state_hash(),
        "reason=hop_hash_differs"
    );
    assert_ne!(
        shaped.first_difference(&neutral),
        None,
        "reason=hop_first_diff_detects"
    );
}
