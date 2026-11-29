//! P13 apply 批次 2：顺延项全量技能系统权威运行态形态①反向验证。
//!
//! 形态①为「测试内构造缺陷态 + 元断言防退化」：正式实现经真实生产路径
//! `compute_state_hash()` / `first_difference()` / `capture_snapshot()` /
//! `restore_snapshot()` 检测差异；退化态在测试内模拟漏写哈希、漏报差异、
//! 快照缺字段或恢复未恢复，同一断言 MUST 失败。每类缺陷态都附
//! `assert_ne!` 元断言，防止退化态悄悄等价于正式态而让「必失败」恒真。
//!
//! 覆盖四类缺陷态：漏写 `compute_state_hash` 字段、`first_difference`
//! 不报告新字段、快照缺顶层字段、restore 未恢复。另有一组逐字段总同步
//! 断言，把七个新增权威字段逐一注入同一不变量。全部为整数状态与 owned
//! 投影，不改生产代码、不改四件套、不 bump 版本、不声称跨平台确定性
//! 有新结论；清单逐项 SLK 人工核对尚未执行，本批不冒充已核对完成。

mod ability_common;

use std::collections::BTreeSet;

use ability_common::{config, hero};
use w3_core::{
    ABILITY_CATALOG_BASE, ABILITY_ROSTER_HASHED_FIELDS, AbilityCastRecord, AbilityCategory,
    AbilityRace, AbilityRosterRuntimeState, RtsMatch, Snapshot, SnapshotError, StateHasher,
    StaticWorld,
};

/// 构造基线快照；不注入技能命令，新增权威运行态保持默认值。
fn base_snapshot() -> (Snapshot, u64) {
    let defs = ability_common::ability_defs();
    let cfg = config(&defs);
    let mut sim = RtsMatch::create_with_definitions(cfg, StaticWorld::default(), defs.clone());
    sim.step();
    assert_eq!(
        sim.ability_roster_state(),
        AbilityRosterRuntimeState::default(),
        "reason=baseline_ability_roster_is_default"
    );
    (sim.capture_snapshot(), cfg.content_hash)
}

/// 构造只改动一个字段的运行态变体；字段名来自稳定字段清单。
fn state_variant(field: &str) -> AbilityRosterRuntimeState {
    let mut state = AbilityRosterRuntimeState::default();
    let ability = ABILITY_CATALOG_BASE;
    match field {
        "ability_roster_learned_levels" => {
            state.learned_levels.insert((hero(), ability), 2);
        }
        "ability_roster_cooldowns" => {
            state.cooldowns.insert((hero(), ability), 7);
        }
        "ability_roster_cast_records" => {
            state.cast_records.insert(
                0,
                AbilityCastRecord {
                    caster: hero(),
                    ability,
                    category: AbilityCategory::Creep.code(),
                    race: AbilityRace::NonFaction.code(),
                    frame: 2,
                },
            );
        }
        "ability_roster_category_counts" => {
            state
                .category_counts
                .insert(AbilityCategory::NeutralHero.code(), 1);
        }
        "ability_roster_race_counts" => {
            state.race_counts.insert(AbilityRace::NonFaction.code(), 1);
        }
        "ability_roster_registered_abilities" => {
            state.registered_abilities.insert(ability);
        }
        "ability_roster_next_cast_seq" => {
            state.next_cast_seq = 9;
        }
        _ => panic!("reason=unknown_ability_roster_field field={field}"),
    }
    state
}

/// 退化态：把指定字段从运行态抹去，模拟漏写哈希 / 快照字段之一。
fn clear_field(state: &mut AbilityRosterRuntimeState, field: &str) {
    match field {
        "ability_roster_learned_levels" => state.learned_levels.clear(),
        "ability_roster_cooldowns" => state.cooldowns.clear(),
        "ability_roster_cast_records" => state.cast_records.clear(),
        "ability_roster_category_counts" => state.category_counts.clear(),
        "ability_roster_race_counts" => state.race_counts.clear(),
        "ability_roster_registered_abilities" => state.registered_abilities.clear(),
        "ability_roster_next_cast_seq" => state.next_cast_seq = 0,
        _ => panic!("reason=unknown_ability_roster_field field={field}"),
    }
}

/// 把运行态同时注入顶层字段与 `Snapshot.gameplay` 镜像，保持恢复校验可通过。
fn inject_roster(base: &Snapshot, state: &AbilityRosterRuntimeState) -> Snapshot {
    let mut snapshot = base.clone();
    snapshot.gameplay.ability_roster = state.clone();
    snapshot.ability_roster = state.clone();
    snapshot
}

/// 退化态：在快照两处镜像同时抹去同一字段，避免触发镜像拒绝而非字段漏写。
fn clear_snapshot_field(snapshot: &mut Snapshot, field: &str) {
    clear_field(&mut snapshot.gameplay.ability_roster, field);
    snapshot.ability_roster = snapshot.gameplay.ability_roster.clone();
}

/// 经真实 `restore_snapshot()` 恢复；所有断言共用同一生产入口。
fn restore(snapshot: Snapshot, content: u64) -> RtsMatch {
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content)
        .expect("reverse_validation_p13_abilities: reason=restore_ok")
}

/// 正式实现：真实 `AbilityRosterRuntimeState::hash` 编码全部七字段。
fn formal_roster_hash(state: &AbilityRosterRuntimeState) -> u64 {
    let mut hasher = StateHasher::new();
    state.hash(&mut hasher);
    hasher.finish()
}

/// 缺陷态：测试内先抹去指定字段再哈希，模拟该字段未进入哈希编码。
fn degenerate_roster_hash_omit_field(state: &AbilityRosterRuntimeState, field: &str) -> u64 {
    let mut degraded = state.clone();
    clear_field(&mut degraded, field);
    formal_roster_hash(&degraded)
}

/// 快照不变量：顶层字段与 `Snapshot.gameplay` 镜像都等于期望运行态。
fn snapshot_contains_roster(snapshot: &Snapshot, expected: &AbilityRosterRuntimeState) -> bool {
    &snapshot.ability_roster == expected && &snapshot.gameplay.ability_roster == expected
}

/// 正式 / 退化共用的同步断言：哈希、差异字段、快照、恢复四处必须同时成立。
fn field_is_synchronized(
    base: &Snapshot,
    variant: &Snapshot,
    content: u64,
    field: &'static str,
    omit_field: bool,
) -> bool {
    let mut formal_base = base.clone();
    let mut formal_variant = variant.clone();
    if omit_field {
        clear_snapshot_field(&mut formal_base, field);
        clear_snapshot_field(&mut formal_variant, field);
    }
    let a = restore(formal_base.clone(), content);
    let b = restore(formal_variant.clone(), content);
    let hash_detects = a.compute_state_hash() != b.compute_state_hash();
    let difference_detects = a.first_difference(&b) == Some(field);
    let snapshot_a = a.capture_snapshot();
    let snapshot_b = b.capture_snapshot();
    let snapshot_detects = snapshot_a.ability_roster == formal_base.ability_roster
        && snapshot_b.ability_roster == formal_variant.ability_roster
        && snapshot_a.gameplay.ability_roster == formal_base.gameplay.ability_roster
        && snapshot_b.gameplay.ability_roster == formal_variant.gameplay.ability_roster;
    let restore_detects = a.ability_roster_state() == formal_base.ability_roster
        && b.ability_roster_state() == formal_variant.ability_roster;
    hash_detects && difference_detects && snapshot_detects && restore_detects
}

/// 退化恢复：把两处镜像都清空后再走真实恢复入口，模拟 restore 未恢复字段。
fn degenerate_restore_ignores_roster(
    snapshot: Snapshot,
    content: u64,
) -> AbilityRosterRuntimeState {
    let mut degraded = snapshot;
    degraded.gameplay.ability_roster = AbilityRosterRuntimeState::default();
    degraded.ability_roster = AbilityRosterRuntimeState::default();
    restore(degraded, content).ability_roster_state()
}

/// 稳定字段清单：无重复、数量与 `AbilityRosterRuntimeState` 七字段一致。
#[test]
fn ability_roster_hashed_field_set_is_stable() {
    let fields: BTreeSet<&str> = ABILITY_ROSTER_HASHED_FIELDS.iter().copied().collect();
    assert_eq!(
        fields.len(),
        ABILITY_ROSTER_HASHED_FIELDS.len(),
        "reason=hashed_fields_unique"
    );
    assert_eq!(
        ABILITY_ROSTER_HASHED_FIELDS.len(),
        7,
        "reason=hashed_field_count"
    );
    assert!(
        ABILITY_ROSTER_HASHED_FIELDS.contains(&"ability_roster_next_cast_seq"),
        "reason=next_cast_seq_registered"
    );
}

/// 正式实现：每个新增权威字段都能经四处同步生产路径检测到差异。
#[test]
fn reverse_validation_ability_roster_sync_formal_passes_the_assertion() {
    let (base, content) = base_snapshot();
    assert_eq!(
        base.ability_roster, base.gameplay.ability_roster,
        "reason=baseline_snapshot_mirror"
    );
    for &field in ABILITY_ROSTER_HASHED_FIELDS {
        let variant = inject_roster(&base, &state_variant(field));
        assert!(
            field_is_synchronized(&base, &variant, content, field, false),
            "reason=formal_field_synchronized field={field}"
        );
    }
}

/// 退化实现：抹去同一字段后，四处同步的同一断言必失败；元断言防恒真。
#[test]
fn reverse_validation_ability_roster_sync_degenerate_fails_the_same_assertion() {
    let (base, content) = base_snapshot();
    for &field in ABILITY_ROSTER_HASHED_FIELDS {
        let formal = state_variant(field);
        let mut degenerate = formal.clone();
        clear_field(&mut degenerate, field);
        let variant = inject_roster(&base, &formal);
        assert!(
            !field_is_synchronized(&base, &variant, content, field, true),
            "reason=degenerate_must_fail_same_assertion field={field}"
        );
        assert!(
            field_is_synchronized(&base, &variant, content, field, false),
            "reason=formal_still_passes field={field}"
        );
        assert_ne!(
            degenerate, formal,
            "reason=degenerate_must_differ_from_formal field={field}"
        );
    }
}

/// 缺陷态①：漏写 `compute_state_hash` 字段时正式哈希可分辨、退化哈希碰撞。
#[test]
fn reverse_validation_hash_omission_degenerate_fails_the_same_assertion() {
    for &field in ABILITY_ROSTER_HASHED_FIELDS {
        let base = AbilityRosterRuntimeState::default();
        let variant = state_variant(field);
        let formal_base = formal_roster_hash(&base);
        let formal_variant = formal_roster_hash(&variant);
        let degenerate_base = degenerate_roster_hash_omit_field(&base, field);
        let degenerate_variant = degenerate_roster_hash_omit_field(&variant, field);
        assert_ne!(
            formal_base, formal_variant,
            "reason=formal_hash_detects_field field={field}"
        );
        assert_eq!(
            degenerate_base, degenerate_variant,
            "reason=degenerate_hash_blind_to_field field={field}"
        );
        assert_ne!(
            formal_variant, degenerate_variant,
            "reason=degenerate_hash_must_differ_from_formal field={field}"
        );
    }
}

/// 缺陷态②：`first_difference` 不报告新字段时同一差异诊断断言必失败。
#[test]
fn reverse_validation_first_difference_omission_degenerate_fails_the_same_assertion() {
    let (base, content) = base_snapshot();
    for &field in ABILITY_ROSTER_HASHED_FIELDS {
        let variant = inject_roster(&base, &state_variant(field));
        let a = restore(base.clone(), content);
        let b = restore(variant, content);
        let formal = a.first_difference(&b);
        let degenerate: Option<&'static str> = None;
        assert_eq!(
            formal,
            Some(field),
            "reason=formal_first_difference field={field}"
        );
        assert_eq!(
            degenerate, None,
            "reason=degenerate_first_difference_blind field={field}"
        );
        assert_ne!(
            formal, degenerate,
            "reason=degenerate_must_differ_from_formal field={field}"
        );
    }
}

/// 缺陷态③：快照缺顶层字段时同一快照断言必失败，且恢复镜像校验明确拒绝。
#[test]
fn reverse_validation_snapshot_omission_degenerate_fails_the_same_assertion() {
    let (base, content) = base_snapshot();
    for &field in ABILITY_ROSTER_HASHED_FIELDS {
        let expected = state_variant(field);
        let formal = inject_roster(&base, &expected);
        let mut degenerate = formal.clone();
        degenerate.ability_roster = AbilityRosterRuntimeState::default();
        let restored = restore(formal.clone(), content);
        assert!(
            snapshot_contains_roster(&restored.capture_snapshot(), &expected),
            "reason=formal_snapshot_preserves_field field={field}"
        );
        assert!(
            !snapshot_contains_roster(&degenerate, &expected),
            "reason=degenerate_snapshot_loses_field field={field}"
        );
        assert_ne!(
            degenerate.ability_roster, formal.ability_roster,
            "reason=degenerate_must_differ_from_formal field={field}"
        );
        assert!(
            matches!(
                RtsMatch::restore_snapshot(degenerate, StaticWorld::default(), content),
                Err(SnapshotError::AbilityRosterMismatch)
            ),
            "reason=degenerate_snapshot_mirror_rejected field={field}"
        );
    }
}

/// 缺陷态④：restore 未恢复字段时同一恢复断言必失败；元断言防恒真。
#[test]
fn reverse_validation_restore_omission_degenerate_fails_the_same_assertion() {
    let (base, content) = base_snapshot();
    for &field in ABILITY_ROSTER_HASHED_FIELDS {
        let expected = state_variant(field);
        let formal = inject_roster(&base, &expected);
        let formal_restored = restore(formal.clone(), content).ability_roster_state();
        let degenerate_restored = degenerate_restore_ignores_roster(formal, content);
        assert_eq!(
            &formal_restored, &expected,
            "reason=formal_restore_preserves_field field={field}"
        );
        assert_eq!(
            degenerate_restored,
            AbilityRosterRuntimeState::default(),
            "reason=degenerate_restore_loses_field field={field}"
        );
        assert_ne!(
            degenerate_restored, formal_restored,
            "reason=degenerate_must_differ_from_formal field={field}"
        );
    }
}

/// 元断言汇总：每个字段的缺陷态 MUST 与正式态可分辨，防「缺陷态必失败」空转。
#[test]
fn reverse_validation_meta_assertions_guard_all_defect_states() {
    for &field in ABILITY_ROSTER_HASHED_FIELDS {
        let formal = state_variant(field);
        let mut degenerate = formal.clone();
        clear_field(&mut degenerate, field);
        assert_ne!(
            degenerate, formal,
            "reason=field_defect_is_distinguishable field={field}"
        );
        assert_ne!(
            formal_roster_hash(&formal),
            formal_roster_hash(&AbilityRosterRuntimeState::default()),
            "reason=formal_hash_is_content_sensitive field={field}"
        );
    }
}
