//! 真值驱动命令卡的单测（D3 / R13.1–R13.3 / ADR 0002）。

use std::collections::{BTreeMap, BTreeSet};

use w3_content::{CommandCardTruth, command_card_def_id};
use w3_core::DefId;

use super::{
    ButtonSpec, ProductionCosts, icon_indices, label_from_icon, load_production_costs,
    place_buttons,
};
use crate::melee::command_card::{CARD_SLOTS, CardCommand, CardId, CardKind, CommandCatalog};
use crate::melee::defs::{HUMAN_PEASANT, HUMAN_TOWN_HALL, synthetic_definitions};

fn def(raw: &str) -> DefId {
    command_card_def_id(raw)
}

#[test]
fn buttonpos_conflict_displaces_without_overwriting_or_duplicates() {
    let specs = vec![
        ButtonSpec {
            def_id: 101,
            preferred: Some((1, 1)),
            hotkey: Some('q'),
            command: CardCommand::ShopItem { item_def: 101 },
            fallback_label: "A",
        },
        ButtonSpec {
            def_id: 102,
            preferred: Some((1, 1)),
            hotkey: Some('w'),
            command: CardCommand::ShopItem { item_def: 102 },
            fallback_label: "B",
        },
        ButtonSpec {
            def_id: 103,
            preferred: Some((1, 1)),
            hotkey: Some('e'),
            command: CardCommand::ShopItem { item_def: 103 },
            fallback_label: "C",
        },
    ];
    let (buttons, dropped) = place_buttons(&specs, "test");
    assert_eq!(dropped, 0);
    let slots: Vec<u8> = buttons.iter().flatten().map(|button| button.slot).collect();
    assert_eq!(slots.len(), 3);
    let unique: BTreeSet<u8> = slots.iter().copied().collect();
    assert_eq!(unique.len(), 3, "reason=no_duplicate_slots");
    assert_eq!(
        buttons[5].unwrap().def_id,
        101,
        "reason=first_keeps_preferred"
    );
    assert_eq!(buttons[6].unwrap().def_id, 102, "reason=second_displaced");
    assert_eq!(buttons[7].unwrap().def_id, 103, "reason=third_displaced");
}

#[test]
fn buttons_beyond_twelve_slots_are_dropped_explicitly() {
    let specs: Vec<ButtonSpec> = (0..15)
        .map(|index| ButtonSpec {
            def_id: 200 + index as DefId,
            preferred: Some((0, 0)),
            hotkey: None,
            command: CardCommand::ShopItem {
                item_def: 200 + index as DefId,
            },
            fallback_label: "Item",
        })
        .collect();
    let (buttons, dropped) = place_buttons(&specs, "overflow");
    assert_eq!(dropped, 3);
    assert_eq!(buttons.iter().flatten().count(), CARD_SLOTS);
    assert_eq!(buttons[0].unwrap().def_id, 200);
    assert_eq!(buttons[11].unwrap().def_id, 211);
}

#[test]
fn truth_catalog_trains_peasant_from_town_hall_and_builds_from_worker() {
    let defs = synthetic_definitions();
    let hall = def("htow");
    let worker = def("hpea");
    let footman = def("hfoo");
    let farm = def("hhou");
    let mut truth = CommandCardTruth::default();
    truth
        .producer_trains
        .entry(hall)
        .or_default()
        .insert(worker);
    truth
        .producer_trains
        .entry(def("hbar"))
        .or_default()
        .insert(footman);
    truth.worker_builds.entry(worker).or_default().insert(farm);
    truth.button_positions.insert(worker, (1, 0));
    truth.hotkeys.insert(worker, "e".to_owned());
    truth.icon_paths.insert(
        worker,
        "ReplaceableTextures/CommandButtons/BTNPeasant".to_owned(),
    );
    truth.icon_paths.insert(
        farm,
        "ReplaceableTextures/CommandButtons/BTNFarm".to_owned(),
    );
    let mut costs = ProductionCosts::default();
    costs.unit_gold.insert(worker, 50);
    costs.unit_lumber.insert(farm, 20);

    let catalog = CommandCatalog::from_truth(&defs, &truth, &costs).expect("truth catalog");
    assert_eq!(catalog.kind_of(hall), CardKind::Producer);
    assert_eq!(catalog.kind_of(worker), CardKind::Worker);
    let hall_card = catalog.card_for_def(hall, CardId::Main);
    let peasant_button = hall_card
        .filled()
        .into_iter()
        .find(|button| {
            matches!(
                button.command,
                CardCommand::TrainUnit { unit_def, .. } if unit_def == worker
            )
        })
        .expect("town hall trains worker from truth");
    assert_eq!(peasant_button.slot, 1, "reason=buttonpos_slot_1_0");
    assert_eq!(peasant_button.hotkey, 'e');
    let meta = catalog.button_meta(worker).expect("worker meta");
    assert_eq!(meta.gold_cost, 50);
    assert_eq!(meta.label, "Peasant");
    assert_eq!(
        meta.icon_path.as_deref(),
        Some("ReplaceableTextures/CommandButtons/BTNPeasant")
    );
    let build_card = catalog.card_for_def(worker, CardId::Build);
    assert!(
        build_card.filled().iter().any(|button| {
            matches!(
                button.command,
                CardCommand::TrainUnit { unit_def, is_building: true } if unit_def == farm
            )
        }),
        "reason=worker_builds_from_truth"
    );
    let _ = (HUMAN_PEASANT, HUMAN_TOWN_HALL);
}

#[test]
fn shop_card_never_maps_item_to_gather() {
    let catalog = CommandCatalog::standard();
    let shop = catalog.card(CardId::Shop);
    let actions = catalog.key_actions(CardId::Shop);
    assert_eq!(
        actions.get(&'g'),
        Some(&CardCommand::ShopItem { item_def: 0 })
    );
    assert!(
        !shop
            .filled()
            .iter()
            .any(|button| button.command == CardCommand::Gather),
        "reason=shop_item_not_gather"
    );
}

#[test]
fn icon_indices_and_label_are_stable_and_explicit() {
    let mut truth = CommandCardTruth::default();
    truth.icon_paths.insert(
        def("hpea"),
        "ReplaceableTextures/CommandButtons/BTNPeasant".into(),
    );
    truth.icon_paths.insert(
        def("hhou"),
        "ReplaceableTextures/CommandButtons/BTNFarm".into(),
    );
    truth.icon_paths.insert(
        def("hfoo"),
        "ReplaceableTextures/CommandButtons/BTNFootman".into(),
    );
    let indices = icon_indices(&truth);
    assert_eq!(indices.len(), 3);
    assert_eq!(indices["ReplaceableTextures/CommandButtons/BTNFarm"], 0);
    assert_eq!(indices["ReplaceableTextures/CommandButtons/BTNFootman"], 1);
    assert_eq!(indices["ReplaceableTextures/CommandButtons/BTNPeasant"], 2);
    assert_eq!(label_from_icon(Some("A/B/BTNFootman"), "Unit"), "Footman");
    assert_eq!(label_from_icon(None, "Unit"), "Unit");
    // 目录为空时图标索引仍为空，不臆造纹理。
    assert!(icon_indices(&CommandCardTruth::default()).is_empty());
}

#[test]
fn load_production_costs_returns_neutral_when_table_missing() {
    let costs = load_production_costs(std::path::Path::new("no_such_slk_dir"));
    assert!(costs.unit_gold.is_empty());
    assert!(costs.unit_lumber.is_empty());
    assert!(costs.ability_mana.is_empty());
    let empty: BTreeMap<DefId, i64> = BTreeMap::new();
    assert_eq!(costs.unit_gold, empty);
}
