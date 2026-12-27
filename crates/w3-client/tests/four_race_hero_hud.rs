//! C4：四族英雄技能 HUD 只读投影的分域判据。
//!
//! 全部为内联合成权威态与合成清单条目，零文件 IO / 零资产 / 零真值。
//! 表现层只读派生 MUST NOT 反写权威状态、不进状态哈希 / 快照。

use w3_client::AbilityHudModel;
use w3_core::{
    AbilityCatalogEntry, AbilityCategory, AbilityRace, AbilityRosterRuntimeState, EntityId,
    FactionSlot, SYNTHETIC_ABILITY_CATALOG,
};

fn entity(value: u64) -> EntityId {
    EntityId::new(value).expect("reason=test_entity_nonzero")
}

#[test]
fn hero_hud_projects_learned_levels_and_ultimate_unlock() {
    let caster = entity(7);
    let mut roster = AbilityRosterRuntimeState::default();
    let catalog: Vec<AbilityCatalogEntry> = SYNTHETIC_ABILITY_CATALOG.to_vec();
    let basic = catalog
        .iter()
        .copied()
        .find(|entry| {
            entry.faction == FactionSlot::First && entry.category == AbilityCategory::HeroBasic
        })
        .expect("reason=basic_entry");
    let ultimate = catalog
        .iter()
        .copied()
        .find(|entry| {
            entry.faction == FactionSlot::First && entry.category == AbilityCategory::HeroUltimate
        })
        .expect("reason=ultimate_entry");
    roster.learned_levels.insert((caster, basic.id), 2);
    roster.learned_levels.insert((caster, ultimate.id), 1);
    roster.cooldowns.insert((caster, basic.id), 5);

    let low = AbilityHudModel::derive(&roster, &catalog, caster, 5);
    assert_eq!(low.caster, Some(caster));
    assert_eq!(low.slots.len(), 2, "reason=learned_and_cooling_slots");
    let basic_slot = low
        .slots
        .iter()
        .find(|slot| slot.ability == basic.id)
        .unwrap();
    assert_eq!(basic_slot.learned_level, 2);
    assert_eq!(basic_slot.cooldown_remaining, 5);
    assert!(basic_slot.unlocked, "reason=basic_is_unlocked_before_six");
    let ult_slot = low
        .slots
        .iter()
        .find(|slot| slot.ability == ultimate.id)
        .unwrap();
    assert!(!ult_slot.unlocked, "reason=ultimate_locked_before_six");

    let high = AbilityHudModel::derive(&roster, &catalog, caster, 6);
    let high_ult = high
        .slots
        .iter()
        .find(|slot| slot.ability == ultimate.id)
        .unwrap();
    assert!(high_ult.unlocked, "reason=ultimate_unlocked_at_six");
    // 元断言：英雄等级确实改变了解锁投影，防止上面断言恒真。
    assert_ne!(low, high, "reason=meta_level_changes_projection");
}

#[test]
fn hero_hud_is_empty_for_unselected_or_unlearned_caster() {
    let catalog: Vec<AbilityCatalogEntry> = SYNTHETIC_ABILITY_CATALOG.to_vec();
    let roster = AbilityRosterRuntimeState::default();
    let empty = AbilityHudModel::empty();
    assert_eq!(empty.caster, None);
    assert!(empty.slots.is_empty());
    let derived = AbilityHudModel::derive(&roster, &catalog, entity(9), 10);
    assert!(
        derived.slots.is_empty(),
        "reason=no_learned_or_cooling_abilities"
    );
    // 元断言：清单非空，防止上一条因空清单恒真。
    assert!(!catalog.is_empty(), "reason=meta_catalog_not_empty");
    assert!(catalog.iter().any(|entry| entry.race == AbilityRace::First));
}
