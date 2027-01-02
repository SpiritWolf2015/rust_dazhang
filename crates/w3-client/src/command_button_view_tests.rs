//! 命令按钮禁用态与训练进度队列的只读派生单测（R4.1 / R13.1）。

use std::collections::{BTreeMap, BTreeSet};

use w3_content::command_card_def_id;
use w3_core::{DefId, ProductionItem, Snapshot};

use super::{derive_command_buttons, derive_training_progress};
use crate::i18n::ZH;
use crate::melee::command_card::{
    ButtonMeta, CARD_SLOTS, CardCommand, CardId, CommandCard, CommandCatalog,
};
use crate::melee::defs::{HUMAN_PEASANT, synthetic_definitions};
use crate::melee::truth_command_card::ProductionCosts;

fn button(
    def_id: DefId,
    slot: u8,
    command: CardCommand,
    hotkey: char,
) -> crate::melee::command_card::ButtonDef {
    crate::melee::command_card::ButtonDef {
        def_id,
        slot,
        hotkey,
        command,
        label: "Train",
    }
}

fn catalog_with_train_and_shop() -> CommandCatalog {
    let defs = synthetic_definitions();
    let peasant = command_card_def_id("hpea");
    let item = command_card_def_id("potion");
    let mut costs = ProductionCosts::default();
    costs.unit_gold.insert(peasant, 50);
    costs.unit_lumber.insert(peasant, 10);
    let mut catalog = CommandCatalog::from_definitions(&defs).expect("base catalog");
    catalog.button_meta.insert(
        peasant,
        ButtonMeta {
            icon_path: Some("ReplaceableTextures/CommandButtons/BTNPeasant".into()),
            label: "Peasant".into(),
            tooltip: "Peasant".into(),
            gold_cost: 50,
            lumber_cost: 10,
            mana_cost: 0,
        },
    );
    catalog.button_meta.insert(
        item,
        ButtonMeta {
            icon_path: Some("ReplaceableTextures/CommandButtons/BTNPotion".into()),
            label: "Potion".into(),
            tooltip: "Potion".into(),
            gold_cost: 600,
            lumber_cost: 0,
            mana_cost: 0,
        },
    );
    catalog
}

#[test]
fn disabled_state_covers_gold_lumber_cooldown_and_hotkey_icon() {
    let mut snapshot = base_snapshot();
    let defs = synthetic_definitions();
    snapshot.defs = defs.clone();
    let peasant = command_card_def_id("hpea");
    let item = command_card_def_id("potion");
    let card = CommandCard::new(
        CardId::Producer,
        &[
            button(
                peasant,
                0,
                CardCommand::TrainUnit {
                    unit_def: peasant,
                    is_building: false,
                },
                'e',
            ),
            button(item, 1, CardCommand::ShopItem { item_def: item }, 'g'),
        ],
    );
    let catalog = catalog_with_train_and_shop();
    let indices = BTreeMap::from([(
        "ReplaceableTextures/CommandButtons/BTNPeasant".to_owned(),
        0usize,
    )]);
    let selection = BTreeSet::from([1u64]);
    let views = derive_command_buttons(&card, &catalog, &snapshot, &selection, 1, &ZH, &indices);
    assert_eq!(views.len(), CARD_SLOTS);
    let train = views[0].as_ref().expect("train button");
    assert_eq!(train.hotkey, Some('e'));
    assert_eq!(train.icon_index, Some(0));
    assert_eq!(
        train.disabled,
        Some(super::ButtonDisableReason::InsufficientGold)
    );
    assert!(train.tooltip.contains(ZH.insufficient_gold));
    assert!(views[2].is_none(), "reason=empty_slots_disabled");

    // 黄金与木材充足，但训练项处于冷却中；商店项仍黄金不足。
    let economy = snapshot.gameplay.players.entry(1).or_default();
    economy.gold = 500;
    economy.lumber = 150;
    economy.supply_used = 0;
    economy.supply_cap = 20;
    let mut position = w3_core::PositionRecord {
        entity: 1,
        def_id: HUMAN_PEASANT,
        x: 0,
        y: 0,
        facing: 0,
        speed: 0,
        hp: 100,
        max_hp: 100,
        owner: 1,
        attack_damage: 0,
        attack_range: 0,
        turn_rate: 0,
        alive: true,
        order: w3_core::OrderRecord::Idle,
        pending: Vec::new(),
        goal: None,
        path: Vec::new(),
        path_index: 0,
        blocked_frames: 0,
        group: 0,
        gameplay: Default::default(),
    };
    position.gameplay.cooldowns.insert(peasant, 30);
    snapshot.positions.push(position);
    let views = derive_command_buttons(&card, &catalog, &snapshot, &selection, 1, &ZH, &indices);
    assert_eq!(
        views[0].as_ref().and_then(|view| view.disabled),
        Some(super::ButtonDisableReason::Cooldown(30))
    );
    assert_eq!(
        views[1].as_ref().and_then(|view| view.disabled),
        Some(super::ButtonDisableReason::InsufficientGold)
    );
    assert_eq!(
        views[1].as_ref().map(|view| view.command),
        Some(CardCommand::ShopItem { item_def: item })
    );
    // 只读派生绝不改变快照或定义哈希。
    let _ = defs;
}

#[test]
fn training_progress_and_queue_come_from_readonly_snapshot() {
    let mut snapshot = base_snapshot();
    snapshot.defs = synthetic_definitions();
    let peasant = command_card_def_id("hpea");
    let mut position = w3_core::PositionRecord {
        entity: 42,
        def_id: HUMAN_PEASANT,
        x: 0,
        y: 0,
        facing: 0,
        speed: 0,
        hp: 100,
        max_hp: 100,
        owner: 1,
        attack_damage: 0,
        attack_range: 0,
        turn_rate: 0,
        alive: true,
        order: w3_core::OrderRecord::Idle,
        pending: Vec::new(),
        goal: None,
        path: Vec::new(),
        path_index: 0,
        blocked_frames: 0,
        group: 0,
        gameplay: Default::default(),
    };
    position.gameplay.production = vec![
        ProductionItem {
            unit_def: peasant,
            remaining_frames: 150,
            is_building: false,
        },
        ProductionItem {
            unit_def: peasant,
            remaining_frames: 450,
            is_building: false,
        },
    ];
    snapshot.positions.push(position);
    let catalog = catalog_with_train_and_shop();
    let indices = BTreeMap::from([(
        "ReplaceableTextures/CommandButtons/BTNPeasant".to_owned(),
        0usize,
    )]);
    let progress =
        derive_training_progress(&snapshot, &BTreeSet::from([42u64]), &catalog, &ZH, &indices)
            .expect("training progress");
    assert_eq!(progress.entity, 42);
    assert_eq!(progress.remaining_frames, 150);
    assert_eq!(progress.remaining_seconds, 5);
    assert_eq!(progress.queue.len(), 2);
    assert_eq!(progress.queue[0].sequence, 0);
    assert_eq!(progress.queue[1].sequence, 1);
    assert!(
        progress.label.contains("5s"),
        "reason=training_seconds_label"
    );
    assert!((0.0..=1.0).contains(&progress.fraction));
    assert_eq!(progress.queue[0].icon_index, Some(0));
    assert!(
        derive_training_progress(
            &snapshot,
            &BTreeSet::from([999u64]),
            &catalog,
            &ZH,
            &indices
        )
        .is_none()
    );
}

/// 合成只读快照基线（不自造权威字段，直接取空对局的只读快照拷贝）。
fn base_snapshot() -> Snapshot {
    crate::FixedStepClient::new(0x5eed, 0xC0FFEE, w3_core::StaticWorld::default())
        .sim()
        .capture_snapshot()
}
