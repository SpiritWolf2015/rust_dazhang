//! `melee-1-0-openwar3-parity` 第三 / 四批客户端只读回归（R4.1 / R6 / R7 / R10.1 / R13.1–R13.6）。
//!
//! 全部为原创合成整数 fixture，不开 GPU 窗口、不读本机导出资产；
//! 验证真值驱动命令卡、训练队列、英雄面板、地表混合与只读战斗反馈
//! 双刷新率（60 / 144 Hz）重放一致性及表现层哈希不变（ADR 0002）。

use std::collections::{BTreeMap, BTreeSet};

use w3_client::combat_feedback::CombatFeedbackView;
use w3_client::command_button_view::{derive_command_buttons, derive_training_progress};
use w3_client::hero_panel::derive_hero_panel;
use w3_client::hud::{HudAssets, HudModel, draw};
use w3_client::melee::command_card::{ButtonMeta, CardCommand, CardId, CommandCatalog};
use w3_client::melee::truth_command_card::ProductionCosts;
use w3_client::tileset_profile::{TilesetKind, derive_tileset_profile};
use w3_client::{FixedStepClient, ScreenMapper, ZH};
use w3_content::{CommandCardTruth, command_card_def_id};
use w3_core::{
    AuraState, BAG_SLOTS, DefId, EntityId, Event, EventKind, ProductionItem, SNAPSHOT_VERSION,
    Snapshot, StaticWorld, UnitGameplayState,
};

fn run_replay(ticks_per_frame: u64, frames: u64) -> Vec<(u64, u64)> {
    let mut client = FixedStepClient::new(0x5eed, 0xC0FFEE, StaticWorld::default());
    let mut observed = Vec::new();
    let mut last_tick = client.sim().read_view().tick;
    observed.push((last_tick, client.sim().compute_state_hash()));
    for _ in 0..frames {
        let advance = client.advance(ticks_per_frame);
        for _ in 0..advance.steps {
            last_tick += 1;
            observed.push((last_tick, client.sim().compute_state_hash()));
        }
    }
    observed
}

#[test]
fn dual_refresh_replay_matches_frame_numbers_and_state_hashes() {
    // 60 Hz: 720 / 60 = 12 ticks/frame；144 Hz: 720 / 144 = 5 ticks/frame。
    let at_60 = run_replay(12, 60);
    let at_144 = run_replay(5, 144);
    assert_eq!(at_60.len(), at_144.len(), "reason=identical_step_count");
    assert!(at_60.len() >= 30);
    assert_eq!(at_60, at_144, "reason=frame_by_frame_hash_identical");
}

fn record(entity: u64, def_id: DefId, hp: i64, mana: i64, hero: bool) -> w3_core::PositionRecord {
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
        gameplay: UnitGameplayState {
            mana,
            max_mana: 100,
            hero: hero.then_some(w3_core::HeroState { level: 2, xp: 50 }),
            ..Default::default()
        },
    }
}

#[test]
fn presentation_views_hud_draw_and_duplicate_events_keep_hash_and_snapshot_v35() {
    let mut client = FixedStepClient::new(0x5eed, 0xC0FFEE, StaticWorld::default());
    let mut snapshot = base_snapshot();
    snapshot.defs = w3_client::melee::defs::synthetic_definitions();
    let hall = command_card_def_id("htow");
    let hero = command_card_def_id("hpal");
    let mut hall_record = record(1, hall, 1000, 0, false);
    hall_record.gameplay.production = vec![
        ProductionItem {
            unit_def: command_card_def_id("hpea"),
            remaining_frames: 90,
            is_building: false,
        },
        ProductionItem {
            unit_def: command_card_def_id("hpea"),
            remaining_frames: 270,
            is_building: false,
        },
    ];
    let mut hero_record = record(2, hero, 85, 40, true);
    hero_record.gameplay.mana = 40;
    snapshot.positions.push(hall_record);
    snapshot.positions.push(hero_record);
    let ability = command_card_def_id("AHab");
    let item = command_card_def_id("potion");
    snapshot
        .ability_roster
        .learned_levels
        .insert((EntityId::new(2).unwrap(), ability), 1);
    snapshot.item_shop.bags.insert(
        EntityId::new(2).unwrap(),
        w3_core::ItemBag {
            slots: [
                Some(EntityId::new(90).unwrap()),
                None,
                None,
                None,
                None,
                None,
            ],
        },
    );
    snapshot.creep_camps.item_instances.insert(
        EntityId::new(90).unwrap(),
        w3_core::ItemInstanceState {
            item_def: item,
            charges: 2,
            cooldown_frames: 0,
            effect: w3_core::EffectDef {
                kind: w3_core::EffectKind::Damage,
                amount: 0,
                duration_frames: 0,
            },
            holder: Some(EntityId::new(2).unwrap()),
            slot: Some(0),
            applied_damage_mod: 0,
            applied_hp_mod: 0,
        },
    );
    snapshot.gameplay.auras.insert(
        1,
        AuraState {
            source: EntityId::new(2).unwrap(),
            ability,
            remaining: 60,
            side: 0,
            radius_raw: 128 * 65536,
            duration_frames: 120,
        },
    );

    let mut truth = CommandCardTruth::default();
    truth
        .producer_trains
        .entry(hall)
        .or_default()
        .insert(command_card_def_id("hpea"));
    truth.icon_paths.insert(
        command_card_def_id("hpea"),
        "ReplaceableTextures/CommandButtons/BTNPeasant".into(),
    );
    truth.icon_paths.insert(
        hero,
        "ReplaceableTextures/CommandButtons/BTNHeroPaladin".into(),
    );
    truth
        .icon_paths
        .insert(item, "ReplaceableTextures/CommandButtons/BTNPotion".into());
    truth.icon_paths.insert(
        ability,
        "ReplaceableTextures/CommandButtons/BTNHolyLight".into(),
    );
    let mut costs = ProductionCosts::default();
    costs.unit_gold.insert(command_card_def_id("hpea"), 50);
    let mut catalog =
        CommandCatalog::from_truth(&snapshot.defs, &truth, &costs).expect("truth catalog");
    catalog = catalog.with_button_meta(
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
    let indices = w3_client::melee::truth_command_card::icon_indices(&truth);
    let view = w3_core::WorldView {
        tick: 1,
        rng: 0,
        entities: vec![
            w3_core::EntityView {
                id: 1,
                x: 0,
                y: 0,
                facing: 0,
                speed: 0,
                hp: 1000,
                owner: 1,
                alive: true,
                has_target: false,
            },
            w3_core::EntityView {
                id: 2,
                x: 0,
                y: 0,
                facing: 0,
                speed: 3 * w3_core::SCALE,
                hp: 85,
                owner: 1,
                alive: true,
                has_target: false,
            },
        ],
    };
    let events = vec![
        Event {
            frame: 1,
            sequence: 1,
            entity: 2,
            kind: EventKind::AttackHit,
        },
        Event {
            frame: 1,
            sequence: 1,
            entity: 2,
            kind: EventKind::AttackHit,
        },
    ];
    let mapper = ScreenMapper::new(1280.0, 720.0, 256.0, [0.0, 0.0], 1.0);
    let hash_before = client.sim().compute_state_hash();
    let snapshot_before = client.sim().capture_snapshot();

    let selection = BTreeSet::from([1u64]);
    let model = HudModel::collect(&view, &snapshot, &selection, &events, &mapper, 1)
        .with_entity_defs(BTreeMap::from([(1, hall), (2, hero)]))
        .with_catalog(catalog.clone())
        .with_presentation_views(&snapshot, &events, &ZH, indices.clone());
    let card = model.command_card.as_ref().expect("hall card");
    let buttons = derive_command_buttons(card, &catalog, &snapshot, &selection, 1, &ZH, &indices);
    assert!(
        buttons.iter().flatten().any(|button| {
            matches!(button.command, CardCommand::TrainUnit { unit_def, .. } if unit_def == command_card_def_id("hpea"))
        }),
        "reason=town_hall_trains_peasant"
    );
    let training = derive_training_progress(&snapshot, &selection, &catalog, &ZH, &indices)
        .expect("training progress");
    assert_eq!(training.queue.len(), 2);
    assert!(training.label.contains("3s"));
    let hero_selection = BTreeSet::from([2u64]);
    let hero_panel =
        derive_hero_panel(&snapshot, &hero_selection, &catalog, &indices).expect("hero panel");
    assert_eq!(hero_panel.hp, 85);
    assert_eq!(hero_panel.mana, 40);
    assert_eq!(hero_panel.inventory.len(), BAG_SLOTS);
    assert_eq!(hero_panel.inventory[0].quantity, 2);
    assert!(derive_hero_panel(&snapshot, &selection, &catalog, &indices).is_none());
    let feedback = CombatFeedbackView::derive(&snapshot, &events);
    assert_eq!(feedback.auras.len(), 1);
    assert_eq!(feedback.hits.len(), 2);

    // HUD 绘制 + 事件重复投递 + 相机参数变化均不触碰权威状态。
    let ctx = egui::Context::default();
    ctx.run_pass(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 720.0),
            )),
            ..Default::default()
        },
        |ctx| draw(ctx, &model, &ZH, HudAssets::degraded()),
    )
    .drop_without_applying_deltas();
    assert_eq!(client.sim().compute_state_hash(), hash_before);
    assert_eq!(client.sim().capture_snapshot(), snapshot_before);
    assert_eq!(snapshot_before.version, SNAPSHOT_VERSION);
    assert_eq!(snapshot_before.version, 35);
    let _ = CardId::Main;
}

#[test]
fn map_tileset_profiles_switch_grass_and_snow_layers() {
    let table = w3_content::load_table(std::path::Path::new(
        "local_data/tables/TerrainArt/Terrain.yaml",
    ));
    if let Ok(table) = table {
        let summer = derive_tileset_profile(
            &w3_content::TerrainHeightfield {
                tilepoint_width: 2,
                tilepoint_height: 2,
                map_width: 1,
                map_height: 1,
                center_offset: None,
                main_tileset: Some("L".into()),
                main_tileset_name: Some("Lordaeron Summer".into()),
                ground_tilesets: ["Ldrt", "Ldro", "Ldrg", "Lrok", "Lgrs", "Lgrd"]
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
                cliff_tilesets: vec![],
                tile_size: Some(128.0),
                heights: vec![0.0; 4],
                ground_textures: vec![0; 4],
                ground_variations: vec![0; 4],
                cliff_textures: vec![],
                cliff_variations: vec![],
                layer_heights: vec![0; 4],
                water_heights: vec![],
                flags_packed: vec![],
            },
            Some(&table),
        );
        assert_eq!(summer.kind(), TilesetKind::Grass);
        assert_eq!(summer.layers[0], "Lords_Dirt.png");
        assert_eq!(summer.layers[4], "Lords_Grass.png");
    }
    // 离线无本机导出表时仍按稳定中性模板派生，不冒充已核对资产。
    let hf = w3_content::TerrainHeightfield {
        tilepoint_width: 2,
        tilepoint_height: 2,
        map_width: 1,
        map_height: 1,
        center_offset: None,
        main_tileset: Some("Q".into()),
        main_tileset_name: Some("Lordaeron Winter".into()),
        ground_tilesets: vec![],
        cliff_tilesets: vec![],
        tile_size: Some(128.0),
        heights: vec![0.0; 4],
        ground_textures: vec![0; 4],
        ground_variations: vec![0; 4],
        cliff_textures: vec![],
        cliff_variations: vec![],
        layer_heights: vec![0; 4],
        water_heights: vec![],
        flags_packed: vec![],
    };
    let snow = derive_tileset_profile(&hf, None);
    assert_eq!(snow.kind(), TilesetKind::Snow);
    assert_eq!(snow.layers.len(), 6);
    assert_ne!(
        snow.layers,
        derive_tileset_profile(
            &w3_content::TerrainHeightfield {
                main_tileset_name: Some("Lordaeron Summer".into()),
                ..hf
            },
            None,
        )
        .layers
    );
}

/// 合成只读快照基线（不自造权威字段，直接取空对局的只读快照拷贝）。
fn base_snapshot() -> Snapshot {
    w3_client::FixedStepClient::new(0x5eed, 0xC0FFEE, w3_core::StaticWorld::default())
        .sim()
        .capture_snapshot()
}
