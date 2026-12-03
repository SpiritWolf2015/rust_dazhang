//! 技能 HUD 只读派生的合成字节样本回归（CI 可复现、零资产）。
//!
//! 每组正向断言配「改坏必红」元断言防退化（CODEBUDDY.md §5 形态①）：
//! 故意把 `level_req` / 冷却 / 施法者 / 施放帧改坏，断言派生结果随之变化，
//! 证明断言不是恒真、不是把字段读漏后仍能通过。

use super::*;
use w3_core::{AbilityCastRecord, AbilityCategory, AbilityRace, FactionSlot};

fn entity(value: u64) -> EntityId {
    EntityId::new(value).expect("reason=test_entity_nonzero")
}

fn entry(id: DefId, level_req: u8) -> AbilityCatalogEntry {
    AbilityCatalogEntry {
        id,
        faction: FactionSlot::First,
        race: AbilityRace::First,
        hero_slot: 0,
        category: if level_req >= 6 {
            AbilityCategory::HeroUltimate
        } else {
            AbilityCategory::HeroBasic
        },
        levels: 3,
        level_req,
        behavior_id: id + 1_000,
    }
}

fn cast(caster: EntityId, ability: DefId, frame: u64) -> AbilityCastRecord {
    AbilityCastRecord {
        caster,
        ability,
        category: 0,
        race: 0,
        frame,
    }
}

/// 三技能样本：普通技(level_req=1, 已学 2 级, 冷却 5)、大招(level_req=6,
/// 未学, 冷却 0)、第三个技能只在冷却表里(catalog 无条目, 默认 level_req=1)。
fn fixture() -> (
    AbilityRosterRuntimeState,
    Vec<AbilityCatalogEntry>,
    EntityId,
) {
    let caster = entity(7);
    let mut roster = AbilityRosterRuntimeState::default();
    roster.learned_levels.insert((caster, 20_001), 2);
    roster.cooldowns.insert((caster, 20_001), 5);
    roster.learned_levels.insert((caster, 20_002), 0);
    roster.cooldowns.insert((caster, 20_003), 9);
    roster.cast_records.insert(1, cast(caster, 20_001, 40));
    roster.cast_records.insert(2, cast(caster, 20_001, 55));
    roster.cast_records.insert(3, cast(entity(99), 20_001, 900));
    let catalog = vec![entry(20_001, 1), entry(20_002, 6)];
    (roster, catalog, caster)
}

#[test]
fn slots_are_derived_in_defid_order_with_all_fields() {
    let (roster, catalog, caster) = fixture();
    let model = AbilityHudModel::derive(&roster, &catalog, caster, 6);
    assert_eq!(model.caster, Some(caster), "reason=caster_matches");
    let ids: Vec<DefId> = model.slots.iter().map(|slot| slot.ability).collect();
    assert_eq!(
        ids,
        vec![20_001, 20_002, 20_003],
        "reason=stable_defid_order_and_union_of_learned_and_cooldown"
    );
    let basic = model.slots[0];
    assert_eq!(basic.learned_level, 2, "reason=learned_level");
    assert_eq!(basic.cooldown_remaining, 5, "reason=cooldown_remaining");
    assert_eq!(basic.level_req, 1, "reason=basic_level_req");
    assert!(basic.unlocked, "reason=basic_unlocked_at_hero_level_6");
    assert_eq!(basic.last_cast_frame, Some(55), "reason=latest_cast_frame");
    let ultimate = model.slots[1];
    assert_eq!(ultimate.level_req, 6, "reason=ultimate_level_req");
    assert_eq!(ultimate.learned_level, 0, "reason=ultimate_not_learned");
    assert_eq!(
        ultimate.cooldown_remaining, 0,
        "reason=ultimate_no_cooldown"
    );
    let unknown = model.slots[2];
    assert_eq!(unknown.level_req, 1, "reason=missing_catalog_defaults_to_1");
    assert_eq!(unknown.cooldown_remaining, 9, "reason=cooldown_only_slot");
    assert_eq!(unknown.last_cast_frame, None, "reason=no_cast_record");
}

#[test]
fn ultimate_is_locked_below_hero_level_six() {
    let (roster, catalog, caster) = fixture();
    let low = AbilityHudModel::derive(&roster, &catalog, caster, 5);
    let high = AbilityHudModel::derive(&roster, &catalog, caster, 6);
    assert!(
        !low.slots[1].unlocked,
        "reason=ultimate_locked_at_hero_level_5"
    );
    assert!(
        high.slots[1].unlocked,
        "reason=ultimate_unlocked_at_hero_level_6"
    );
    // 元断言防退化：把大招 level_req 改坏为 1，5 级时也必解锁，结果必不同。
    let mut broken = catalog.clone();
    broken[1].level_req = 1;
    let tampered = AbilityHudModel::derive(&roster, &broken, caster, 5);
    assert_ne!(
        low.slots[1].unlocked, tampered.slots[1].unlocked,
        "reason=level_req_must_not_be_ignored"
    );
}

#[test]
fn only_selected_caster_data_is_projected() {
    let (roster, catalog, caster) = fixture();
    let other = entity(99);
    let other_model = AbilityHudModel::derive(&roster, &catalog, other, 6);
    assert_eq!(other_model.caster, Some(other), "reason=other_caster");
    assert!(
        other_model.slots.is_empty(),
        "reason=other_caster_has_no_slots"
    );
    let model = AbilityHudModel::derive(&roster, &catalog, caster, 6);
    assert_eq!(
        model.slots[0].last_cast_frame,
        Some(55),
        "reason=foreign_cast_record_must_not_leak"
    );
    // 元断言防退化：把施放记录的施法者改坏成本方，最近帧必变成 900。
    let mut broken = roster.clone();
    broken.cast_records.get_mut(&3).unwrap().caster = caster;
    let tampered = AbilityHudModel::derive(&broken, &catalog, caster, 6);
    assert_ne!(
        model.slots[0].last_cast_frame, tampered.slots[0].last_cast_frame,
        "reason=caster_filter_must_not_be_ignored"
    );
}

#[test]
fn cooldown_tampering_changes_projection() {
    let (roster, catalog, caster) = fixture();
    let model = AbilityHudModel::derive(&roster, &catalog, caster, 6);
    assert_eq!(model.slots[0].cooldown_remaining, 5, "reason=cooldown");
    // 元断言防退化：冷却字段改坏，派生结果必变化。
    let mut broken = roster.clone();
    broken.cooldowns.insert((caster, 20_001), 0);
    let tampered = AbilityHudModel::derive(&broken, &catalog, caster, 6);
    assert_ne!(
        model.slots[0].cooldown_remaining, tampered.slots[0].cooldown_remaining,
        "reason=cooldown_must_not_be_ignored"
    );
}

#[test]
fn empty_roster_and_empty_projection_are_default() {
    let roster = AbilityRosterRuntimeState::default();
    let caster = entity(7);
    let model = AbilityHudModel::derive(&roster, &[], caster, 1);
    assert_eq!(model.caster, Some(caster), "reason=caster_kept");
    assert!(model.slots.is_empty(), "reason=no_slots");
    assert_eq!(
        AbilityHudModel::empty(),
        AbilityHudModel::default(),
        "reason=empty_equals_default"
    );
}
