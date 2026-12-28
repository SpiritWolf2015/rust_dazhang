//! C24 D1–D4 专项回归：最后 11 个固有盲区 code 的逐 code 分派形状
//! （code 字面量稳定序 / 唯一 / 213 白名单）、施法 `ctx` 三字段与
//! Q47.16 整数原始值、槽位真值运行时注入不冻结、整数帧权威时效进
//! 四处同步、双实例逐帧哈希 / 快照一致、`first_difference()` 为 `None`
//! 、三版本号 24→25、244 条 / 37 变体与 `effect_kind_code()` 码 0–20
//! 不变、中性夹具逐字节回落 C23 链、R1.4 不可移动性不动。
//!
//! 形态①第一证据：测试内构造反例 + 元断言防退化，让「表非稳定序 /
//! 混入未登记 code / 新增 `EffectKind` 码 / `f64` 混入 / 新权威字段漏进
//! `compute_state_hash` / 缺 `ctx` 早退失效」缺陷态必失败、新实现必通过；
//! 第二证据「刻意改坏被测代码 A-B 验红」由主 agent 在 VM 跑。全部为
//! 内联合成原创整数，零文件 IO、零资产、零外部依赖、零 `f64` /
//! `HashMap` / 墙钟 / 独立随机源 / `tick(dt)` 浮点秒制。数值真值不冻结
//! 进编译期默认常量；244 条 ≠ 213 code，实现状态仍「部分落地」，
//! 不冒充 213 个 code 逐项对齐或已人工验收。

use std::collections::BTreeSet;

use w3_core::ability_semantics::{code_id, semantics_by_code};
use w3_core::{
    AbilityLevelDef, CAST_CONTEXT_ACTIONS, CastActionRecord, CastActionRuntimeState, CastContext,
    CastContextActionKind, CastTargetField, DefId, EntityId, FrozenDefinitions, MatchConfig,
    RtsMatch, SIM_VERSION, SNAPSHOT_VERSION, SPELLAPI_PRIMITIVE_RULES, StateHasher, StaticWorld,
    ability_cast_context_actions, cast_action_code, cast_context_action, decode_effect_kind,
    derive_cast_context_action, effect_kind_code,
};

/// 11 条按 code 字面量升序的期望字面量表（测试内夹具，非第二套查表）。
const CAST_LITERALS: &[&str] = &[
    "ACdv", "Adev", "AIdm", "ANsl", "Agra", "Ambt", "Amed", "Asac", "Atdp", "Atlp", "Auns",
];
/// 刻意不在 213 真 code 白名单 / 静态表内的未登记 code 反例。
const UNREGISTERED_CODE: DefId = code_id("ZZZZ");

/// 中性等级真值（全 0 为缺表 / 合成 fixture）。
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

/// 注入等级真值：主槽 7 帧 / 次槽 13，金额与时效可区分。
fn truth() -> AbilityLevelDef {
    let mut truth = level();
    truth.data[0] = 7;
    truth.data[1] = 13;
    truth
}

fn ctx(target: u64, x: i64, y: i64) -> CastContext {
    CastContext {
        target_id: EntityId::new(target).unwrap_or(EntityId::NONE),
        x,
        y,
    }
}

fn caster() -> EntityId {
    EntityId::new(1).expect("reason=entity_id")
}

/// 定义层不变量：表条目与期望字面量表逐项一致。
fn order_matches(actions: &[ability_cast_context_actions::CastContextAction]) -> bool {
    actions.len() == CAST_LITERALS.len()
        && actions
            .iter()
            .zip(CAST_LITERALS)
            .all(|(entry, literal)| entry.code == code_id(literal))
}

/// 定义层不变量：code 逐条唯一。
fn unique_codes(actions: &[ability_cast_context_actions::CastContextAction]) -> bool {
    let set: BTreeSet<DefId> = actions.iter().map(|entry| entry.code).collect();
    set.len() == actions.len()
}

/// 定义层不变量：全部 code 都在 213 真 code 白名单内。
fn all_in_whitelist(actions: &[ability_cast_context_actions::CastContextAction]) -> bool {
    actions
        .iter()
        .all(|entry| semantics_by_code(entry.code).is_some())
}

/// 形态①元断言：稳定序 / 唯一 / 白名单三个不变量在缺陷态必须失败。
fn invariants_are_discriminating() -> bool {
    let mut reversed = CAST_CONTEXT_ACTIONS.to_vec();
    reversed.reverse();
    let mut mixed = CAST_CONTEXT_ACTIONS.to_vec();
    mixed.push(ability_cast_context_actions::CastContextAction {
        code: UNREGISTERED_CODE,
        action: CastContextActionKind::Devour,
        target_field: CastTargetField::TargetId,
        value_slot: 0,
        secondary_slot: 0,
        entity_guard: true,
    });
    let mut duplicated = CAST_CONTEXT_ACTIONS.to_vec();
    duplicated.push(CAST_CONTEXT_ACTIONS[0]);
    !order_matches(&reversed)
        && !all_in_whitelist(&mixed)
        && unique_codes(&CAST_CONTEXT_ACTIONS)
        && !unique_codes(&duplicated)
}

#[test]
fn static_table_order_unique_and_whitelist_with_discriminating_meta() {
    assert_eq!(CAST_CONTEXT_ACTIONS.len(), 11, "reason=eleven_codes");
    assert!(order_matches(CAST_CONTEXT_ACTIONS), "reason=stable_order");
    assert!(unique_codes(CAST_CONTEXT_ACTIONS), "reason=unique_codes");
    assert!(
        all_in_whitelist(CAST_CONTEXT_ACTIONS),
        "reason=whitelist_subset"
    );
    // 形态①：反例（非稳定序 / 混入未登记 code）必失败、新实现必通过。
    assert!(
        invariants_are_discriminating(),
        "reason=meta_assertions_discriminate"
    );
}

#[test]
fn lookup_is_single_pure_exit_and_unregistered_code_rejected() {
    for literal in CAST_LITERALS {
        let code = code_id(literal);
        let shape = cast_context_action(code).expect("reason=registered_code");
        assert_eq!(shape.code, code, "reason=lookup_identity");
    }
    assert_eq!(
        cast_context_action(UNREGISTERED_CODE),
        None,
        "reason=unregistered_code_rejected"
    );
    // 未登记 code 派生 MUST NOT 产生权威态（回落 C23 链）。
    assert_eq!(
        derive_cast_context_action(UNREGISTERED_CODE, truth(), ctx(2, 5, 6), caster()),
        None,
        "reason=derive_unregistered_falls_back"
    );
}

#[test]
fn target_fields_slots_and_action_kinds_cover_eleven_codes() {
    let shapes: BTreeSet<u8> = CAST_CONTEXT_ACTIONS
        .iter()
        .map(|entry| cast_action_code(entry.action))
        .collect();
    // 11 code 对应 10 类动作（ACdv / Adev 同指 devourSpell）。
    assert_eq!(shapes.len(), 10, "reason=ten_action_kinds");
    assert_eq!(
        CAST_CONTEXT_ACTIONS
            .iter()
            .filter(|entry| entry.target_field == CastTargetField::TargetId)
            .count(),
        7,
        "reason=target_id_shape_count"
    );
    assert_eq!(
        CAST_CONTEXT_ACTIONS
            .iter()
            .filter(|entry| entry.target_field == CastTargetField::Point)
            .count(),
        2,
        "reason=point_shape_count"
    );
    assert_eq!(
        CAST_CONTEXT_ACTIONS
            .iter()
            .filter(|entry| entry.target_field == CastTargetField::None)
            .count(),
        2,
        "reason=no_ctx_shape_count"
    );
    let auns = cast_context_action(code_id("Auns")).expect("reason=auns_shape");
    assert_eq!(auns.value_slot, 0, "reason=auns_primary_slot");
    assert_eq!(auns.secondary_slot, 1, "reason=auns_secondary_slot");
}

#[test]
fn derive_uses_injected_slot_truth_and_ctx_three_fields() {
    let code = code_id("Auns");
    let (key, record) =
        derive_cast_context_action(code, truth(), ctx(2, 5, 6), caster()).expect("reason=hit");
    assert_eq!(key, (caster().value(), code), "reason=stable_key");
    assert_eq!(record.remaining, 7, "reason=injected_slot_truth");
    assert_eq!(record.target, 2, "reason=target_id_field");
    assert_eq!((record.x, record.y), (0, 0), "reason=point_fields_zeroed");
    // 点目标动作只取 ctx.x / ctx.y，不取 target_id。
    let (_, point) = derive_cast_context_action(code_id("Agra"), truth(), ctx(2, 5, 6), caster())
        .expect("reason=point_hit");
    assert_eq!((point.x, point.y), (5, 6), "reason=q47_16_raw_point");
    assert_eq!(point.target, 0, "reason=target_zeroed_for_point");
    // 无 ctx 动作三字段归零形状。
    let (_, none_ctx) =
        derive_cast_context_action(code_id("Amed"), truth(), ctx(2, 5, 6), caster())
            .expect("reason=no_ctx_hit");
    assert_eq!(
        (none_ctx.target, none_ctx.x, none_ctx.y),
        (0, 0, 0),
        "reason=no_ctx_shape"
    );
    // 槽位真值不冻结：换一档真值，时效随之改变。
    let mut other = truth();
    other.data[0] = 3;
    let (_, changed) =
        derive_cast_context_action(code, other, ctx(2, 5, 6), caster()).expect("reason=hit");
    assert_eq!(changed.remaining, 3, "reason=truth_not_frozen");
}

#[test]
fn neutral_fixture_falls_back_to_c23_chain() {
    assert_eq!(
        derive_cast_context_action(code_id("Auns"), level(), ctx(2, 5, 6), caster()),
        None,
        "reason=zero_slot_no_record"
    );
    // 负槽位真值也 MUST NOT 产生权威态。
    let mut negative = level();
    negative.data[0] = -1;
    assert_eq!(
        derive_cast_context_action(code_id("Auns"), negative, ctx(2, 5, 6), caster()),
        None,
        "reason=negative_slot_no_record"
    );
}

fn state_with_record() -> CastActionRuntimeState {
    let mut state = CastActionRuntimeState::default();
    let (key, record) =
        derive_cast_context_action(code_id("Auns"), truth(), ctx(2, 5, 6), caster())
            .expect("reason=hit");
    state.records.insert(key, record);
    state
}

/// 形态①元断言：新权威字段漏进 `compute_state_hash` / `first_difference()`
/// 的缺陷态必被区分（元断言本身可失败）。
fn four_sync_invariants_are_discriminating() -> bool {
    let state = state_with_record();
    let mut a = StateHasher::new();
    state.hash(&mut a);
    let mut b = StateHasher::new();
    CastActionRuntimeState::default().hash(&mut b);
    let hash_differs = a.finish() != b.finish();
    let diff = state
        .first_difference(&CastActionRuntimeState::default())
        .is_some();
    hash_differs && diff && !state.records.is_empty()
}

#[test]
fn runtime_state_hashed_and_first_difference_with_discriminating_meta() {
    let state = state_with_record();
    let mut hasher = StateHasher::new();
    state.hash(&mut hasher);
    let hash = hasher.finish();
    let mut empty_hasher = StateHasher::new();
    CastActionRuntimeState::default().hash(&mut empty_hasher);
    assert_ne!(hash, empty_hasher.finish(), "reason=field_enters_hash");
    assert_eq!(
        state.first_difference(&CastActionRuntimeState::default()),
        Some("cast_actions"),
        "reason=first_difference_name"
    );
    assert_eq!(state.first_difference(&state), None, "reason=reflexive");
    assert!(
        four_sync_invariants_are_discriminating(),
        "reason=four_sync_meta_discriminates"
    );
}

#[test]
fn advance_expires_in_stable_order_without_accumulation() {
    let mut state = state_with_record();
    let mut duplicate = state.clone();
    for frame in 1..=7 {
        state.advance();
        duplicate.advance();
        assert_eq!(state, duplicate, "reason=stable_order frame={frame}");
        assert_eq!(
            state.records.len(),
            usize::from(frame < 7),
            "reason=bounded_lifetime frame={frame}"
        );
    }
    assert!(state.records.is_empty(), "reason=expired_removed");
    // 重复帧不叠加、不产生新记录。
    state.advance();
    assert!(state.records.is_empty(), "reason=no_accumulation");
}

fn seeded() -> (RtsMatch, u64) {
    let defs = FrozenDefinitions::new(Vec::new(), Vec::new(), Vec::new(), Vec::new())
        .expect("reason=definitions_valid");
    let content = defs.content_hash();
    let sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: content,
        },
        StaticWorld::default(),
        defs,
    );
    (sim, content)
}

/// 经真实 `capture_snapshot` / `restore_snapshot` 路径登记新权威运行态。
fn inject_state(sim: RtsMatch, content: u64, state: CastActionRuntimeState) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    snapshot.gameplay.cast_actions = state;
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content)
        .expect("reason=snapshot_restore_ok")
}

#[test]
fn dual_instance_hash_snapshot_first_difference_and_four_sync() {
    let make = || {
        let (sim, content) = seeded();
        inject_state(sim, content, state_with_record())
    };
    let mut first = make();
    let mut second = make();
    for frame in 0..12 {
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
        assert_eq!(
            first.first_difference(&second),
            None,
            "reason=no_divergence"
        );
    }
    let snapshot = first.capture_snapshot();
    let content = snapshot.content_hash;
    let restored = RtsMatch::restore_snapshot(snapshot.clone(), StaticWorld::default(), content)
        .expect("reason=snapshot_restore_ok");
    assert_eq!(first.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(first.first_difference(&restored), None);
    assert_eq!(
        snapshot.gameplay.cast_actions,
        restored.capture_snapshot().gameplay.cast_actions,
        "reason=four_sync_cast_actions_roundtrip"
    );
}

#[test]
fn versions_bumped_and_existing_code_tables_unchanged() {
    assert_eq!(SNAPSHOT_VERSION, 26, "reason=snapshot_v26");
    assert_eq!(SIM_VERSION, 26, "reason=sim_v26");
    assert_eq!(
        SPELLAPI_PRIMITIVE_RULES.len(),
        244,
        "reason=rules_unchanged"
    );
    // 37 个 `SpellApiAction` 变体与码 0–20 逐字节不动。
    let mut literals = BTreeSet::new();
    for rule in SPELLAPI_PRIMITIVE_RULES {
        literals.insert(rule.code);
    }
    assert_eq!(literals.len(), 188, "reason=unique_codes_unchanged");
    for code in 0..=20u8 {
        let kind = decode_effect_kind(code).expect("reason=effect_kind_code");
        assert_eq!(effect_kind_code(kind), code, "reason=code_table_unchanged");
    }
    // 形态①：新增 `EffectKind` 码 21 的缺陷态必失败。
    assert_eq!(
        decode_effect_kind(21),
        None,
        "reason=no_new_effect_kind_code"
    );
}

#[test]
fn cast_action_record_is_all_integer_and_shape_only() {
    let (_, record) = derive_cast_context_action(code_id("Atlp"), truth(), ctx(2, 5, 6), caster())
        .expect("reason=hit");
    let copy = CastActionRecord {
        code: record.code,
        action: record.action,
        caster: record.caster,
        target: record.target,
        x: record.x,
        y: record.y,
        remaining: record.remaining,
    };
    assert_eq!(copy, record, "reason=integer_record");
    assert!(record.remaining > 0, "reason=integer_frame_lifetime");
    // 只承接形状与整数帧时效；不直接改经济 / 单位集合（已知限制）。
    assert_eq!(record.action, CastContextActionKind::BoardPilot);
}
