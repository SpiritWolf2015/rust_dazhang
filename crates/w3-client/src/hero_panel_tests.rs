//! 英雄面板与独立六格背包的只读派生单测（R6 / R7 / R13.1 / R13.5）。

use std::collections::{BTreeMap, BTreeSet};

use w3_content::command_card_def_id;
use w3_core::{BAG_SLOTS, DefId, EntityId, Snapshot};

use super::{MAX_HERO_ABILITIES, derive_hero_panel};
use crate::command_button_view::ButtonDisableReason;
use crate::melee::command_card::{ButtonMeta, CommandCatalog};
use crate::melee::defs::{HUMAN_HERO, HUMAN_PEASANT, synthetic_definitions};

fn position_record(
    entity: u64,
    def_id: DefId,
    hp: i64,
    mana: i64,
    hero: bool,
) -> w3_core::PositionRecord {
    w3_core::PositionRecord {
        entity,
        def_id,
        x: 0,
        y: 0,
        facing: 0,
        speed: 3 * w3_core::SCALE,
        hp,
        max_hp: 100,
        owner: 1,
        attack_damage: 10,
        attack_range: 0,
        turn_rate: 100,
        alive: true,
        order: w3_core::OrderRecord::Idle,
        pending: Vec::new(),
        goal: None,
        path: Vec::new(),
        path_index: 0,
        blocked_frames: 0,
        group: 0,
        gameplay: w3_core::UnitGameplayState {
            mana,
            max_mana: 100,
            hero: hero.then_some(w3_core::HeroState { level: 3, xp: 120 }),
            ..Default::default()
        },
    }
}

fn setup_snapshot() -> (Snapshot, CommandCatalog, BTreeMap<String, usize>) {
    let mut snapshot = base_snapshot();
    snapshot.defs = synthetic_definitions();
    snapshot
        .positions
        .push(position_record(7, HUMAN_HERO, 80, 40, true));
    snapshot
        .positions
        .push(position_record(8, HUMAN_PEASANT, 60, 0, false));
    let hero = EntityId::new(7).expect("hero id");
    let ability = command_card_def_id("AHab");
    let item = command_card_def_id("potion");
    snapshot
        .ability_roster
        .learned_levels
        .insert((hero, ability), 2);
    snapshot.item_shop.bags.insert(
        hero,
        w3_core::ItemBag {
            slots: [
                Some(EntityId::new(100).unwrap()),
                None,
                None,
                None,
                None,
                None,
            ],
        },
    );
    snapshot.creep_camps.item_instances.insert(
        EntityId::new(100).unwrap(),
        w3_core::ItemInstanceState {
            item_def: item,
            charges: 3,
            cooldown_frames: 0,
            effect: w3_core::EffectDef {
                kind: w3_core::EffectKind::Damage,
                amount: 0,
                duration_frames: 0,
            },
            holder: Some(hero),
            slot: Some(0),
            applied_damage_mod: 0,
            applied_hp_mod: 0,
        },
    );
    let mut catalog = CommandCatalog::from_definitions(&snapshot.defs).expect("catalog");
    catalog.button_meta.insert(
        HUMAN_HERO,
        ButtonMeta {
            icon_path: Some("ReplaceableTextures/CommandButtons/BTNHeroPaladin".into()),
            label: "Paladin".into(),
            tooltip: "Paladin".into(),
            gold_cost: 0,
            lumber_cost: 0,
            mana_cost: 0,
        },
    );
    catalog.button_meta.insert(
        ability,
        ButtonMeta {
            icon_path: Some("ReplaceableTextures/CommandButtons/BTNHolyLight".into()),
            label: "Holy Light".into(),
            tooltip: "Holy Light".into(),
            gold_cost: 0,
            lumber_cost: 0,
            mana_cost: 65,
        },
    );
    catalog.button_meta.insert(
        item,
        ButtonMeta {
            icon_path: Some("ReplaceableTextures/CommandButtons/BTNPotion".into()),
            label: "Potion".into(),
            tooltip: "Potion".into(),
            gold_cost: 0,
            lumber_cost: 0,
            mana_cost: 0,
        },
    );
    let indices = BTreeMap::from([
        (
            "ReplaceableTextures/CommandButtons/BTNHeroPaladin".to_owned(),
            0usize,
        ),
        (
            "ReplaceableTextures/CommandButtons/BTNHolyLight".to_owned(),
            1usize,
        ),
        (
            "ReplaceableTextures/CommandButtons/BTNPotion".to_owned(),
            2usize,
        ),
    ]);
    (snapshot, catalog, indices)
}

#[test]
fn hero_panel_has_portrait_dual_bars_level_abilities_and_six_slot_inventory() {
    let (snapshot, catalog, indices) = setup_snapshot();
    let panel = derive_hero_panel(&snapshot, &BTreeSet::from([7u64]), &catalog, &indices)
        .expect("hero panel");
    assert_eq!(panel.hero, 7);
    assert_eq!(panel.level, 3);
    assert_eq!((panel.hp, panel.max_hp), (80, 100));
    assert_eq!((panel.mana, panel.max_mana), (40, 100));
    assert_eq!(panel.portrait_icon_index, Some(0));
    assert_eq!(panel.abilities.len(), 1);
    assert!(panel.abilities.len() <= MAX_HERO_ABILITIES);
    assert_eq!(panel.abilities[0].learned_level, 2);
    assert_eq!(panel.abilities[0].icon_index, Some(1));
    assert_eq!(
        panel.abilities[0].disabled,
        Some(ButtonDisableReason::InsufficientMana)
    );
    assert_eq!(panel.inventory.len(), BAG_SLOTS);
    assert_eq!(panel.inventory[0].instance, Some(100));
    assert_eq!(panel.inventory[0].icon_index, Some(2));
    assert_eq!(panel.inventory[0].quantity, 3);
    assert!(
        panel.inventory[1..]
            .iter()
            .all(|slot| slot.instance.is_none())
    );
}

#[test]
fn non_hero_never_renders_hero_panel_or_inventory_slots() {
    let (snapshot, catalog, indices) = setup_snapshot();
    assert!(
        derive_hero_panel(&snapshot, &BTreeSet::from([8u64]), &catalog, &indices).is_none(),
        "reason=peasant_has_no_inventory"
    );
    assert!(
        derive_hero_panel(&snapshot, &BTreeSet::new(), &catalog, &indices).is_none(),
        "reason=empty_selection_has_no_inventory"
    );
    // 英雄面板派生纯只读，不改变权威快照。
    let _ = derive_hero_panel(&snapshot, &BTreeSet::from([7u64]), &catalog, &indices);
    assert_eq!(snapshot.positions.len(), 2);
}

/// 合成只读快照基线（不自造权威字段，直接取空对局的只读快照拷贝）。
fn base_snapshot() -> Snapshot {
    crate::FixedStepClient::new(0x5eed, 0xC0FFEE, w3_core::StaticWorld::default())
        .sim()
        .capture_snapshot()
}
