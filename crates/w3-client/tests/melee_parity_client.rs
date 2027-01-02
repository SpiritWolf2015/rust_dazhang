//! `melee-1-0-openwar3-parity` 第一 / 二批客户端 CPU 回归（R1.4 / R3.2 / R3.3 / R10.5 / R13.5）。
//!
//! 全部为原创合成整数 fixture，不开 GPU 窗口、不读本机导出资产；
//! 覆盖右键金矿 / 树木采集命令生成、R1.4 可移动性过滤、顶栏字段与
//! 只读快照一致、小地图遮罩 / 标记同源以及「全场紫点」移除。
//! 所有 HUD / 选中 / 相机 / 菜单状态均属表现层，MUST NOT 进权威状态哈希 / 快照。

use std::collections::{BTreeMap, BTreeSet};

use w3_client::hud::{MinimapMarkerKind, draw};
use w3_client::{
    ASCII, CardKind, ClientCommand, CommandCatalog, FogGrid, HeroPortrait, HudAssets, HudModel,
    InputAction, InputState, LEAD_FRAMES, LOCAL_PLAYER, MovabilityMap, ResourceTargets,
    ScreenMapper, TopMenu, UpkeepTier, clock_minute_of_day, derive_upkeep_tier, draw_with_layout,
    format_clock, overlay_opacity,
};
use w3_core::{
    Command, CommandKind, DefId, EntityId, FactionSlot, FactionUnitRole, Frame, FrozenDefinitions,
    GameplayCommandKind, HeroState, MatchConfig, OpeningEconomyDef, RtsMatch, SCALE,
    SNAPSHOT_VERSION, SimFixed, Snapshot, StaticWorld, UnitCostDef, UnitDef, WorldView,
};

const SEED: u64 = 0x5eed;
const WORKER_DEF: DefId = 1;
const HALL_DEF: DefId = 2;
const TREE_DEF: DefId = 4;
const ENEMY_DEF: DefId = 5;
const HERO_DEF: DefId = 6;

// 帧 0 命令按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序：
// 中立席(0)先生成金矿 / 树，再是席 1 工人 / 主城 / 英雄，最后席 2 敌方。
const ID_MINE: u64 = 1;
const ID_TREE: u64 = 2;
const ID_WORKER: u64 = 3;
const ID_HALL: u64 = 4;
const ID_HERO: u64 = 5;
const ID_ENEMY: u64 = 6;

/// 金矿定义按导出类型词 `ngol` 派生（与 `ResourceTargets::from_snapshot` 同源）。
fn mine_def() -> DefId {
    w3_app::definition_id("ngol")
}

/// 合成定义层：包含工人 / 主城 / 金矿 / 树木 / 敌方 / 英雄与 R3.2 维护费真值段。
fn test_defs(worker_food: i64) -> FrozenDefinitions {
    let units = vec![
        (
            WORKER_DEF,
            UnitDef {
                hp: 60,
                mana: 0,
                speed_raw: 3 * SCALE,
                damage: 2,
                range_raw: SCALE,
                supply: worker_food,
                train_frames: 10,
            },
        ),
        (
            HALL_DEF,
            UnitDef {
                hp: 1000,
                mana: 0,
                speed_raw: 0,
                damage: 0,
                range_raw: 0,
                supply: 0,
                train_frames: 20,
            },
        ),
        (
            mine_def(),
            UnitDef {
                hp: 500,
                mana: 0,
                speed_raw: 0,
                damage: 0,
                range_raw: 0,
                supply: 0,
                train_frames: 0,
            },
        ),
        (
            TREE_DEF,
            UnitDef {
                hp: 100,
                mana: 0,
                speed_raw: 0,
                damage: 0,
                range_raw: 0,
                supply: 0,
                train_frames: 0,
            },
        ),
        (
            ENEMY_DEF,
            UnitDef {
                hp: 60,
                mana: 0,
                speed_raw: 2 * SCALE,
                damage: 2,
                range_raw: SCALE,
                supply: 0,
                train_frames: 0,
            },
        ),
        (
            HERO_DEF,
            UnitDef {
                hp: 300,
                mana: 200,
                speed_raw: 3 * SCALE,
                damage: 8,
                range_raw: SCALE,
                supply: 0,
                train_frames: 0,
            },
        ),
    ];
    let role = |is_building: bool, is_worker: bool| FactionUnitRole {
        slot: FactionSlot::First,
        is_building,
        requires_blight: false,
        uprootable: false,
        is_worker,
        is_undead: false,
    };
    FrozenDefinitions::new(units, Vec::new(), Vec::new(), Vec::new())
        .expect("reason=synthetic_definitions_valid")
        .with_faction_unit_roles(BTreeMap::from([
            (WORKER_DEF, role(false, true)),
            (HALL_DEF, role(true, false)),
            (mine_def(), role(true, false)),
            (TREE_DEF, role(true, false)),
            (ENEMY_DEF, role(false, false)),
            (HERO_DEF, role(false, false)),
        ]))
        .with_lumber_resources(BTreeSet::from([TREE_DEF]))
        .with_unit_costs(BTreeMap::from([
            (
                WORKER_DEF,
                UnitCostDef {
                    gold_cost: 50,
                    lumber_cost: 0,
                    food_used: worker_food,
                    food_made: 0,
                },
            ),
            (
                HALL_DEF,
                UnitCostDef {
                    gold_cost: 0,
                    lumber_cost: 0,
                    food_used: 0,
                    food_made: 100,
                },
            ),
        ]))
        .with_opening_economy(OpeningEconomyDef {
            gold: Some(500),
            lumber: Some(150),
            upkeep_tax_percent: Some([0, 30, 60]),
            upkeep_thresholds: Some([(40, 70), (50, 80), (90, 100)]),
            upkeep_row_index: Some(0),
        })
}

/// 实体屏幕包围盒：右键拾取与 HUD 点选共用同一组逻辑坐标。
fn entity_boxes() -> BTreeMap<u64, ([f64; 2], [f64; 2])> {
    BTreeMap::from([
        (ID_WORKER, ([100.0, 100.0], [140.0, 140.0])),
        (ID_HALL, ([200.0, 100.0], [260.0, 160.0])),
        (ID_MINE, ([300.0, 100.0], [360.0, 160.0])),
        (ID_TREE, ([400.0, 100.0], [440.0, 140.0])),
        (ID_ENEMY, ([500.0, 100.0], [540.0, 140.0])),
        (ID_HERO, ([600.0, 100.0], [640.0, 140.0])),
    ])
}

fn mapper() -> ScreenMapper {
    ScreenMapper::new(1280.0, 720.0, 256.0, [0.0, 0.0], 1.0).with_entity_boxes(entity_boxes())
}

/// 帧 0 生成全部合成实体并推进一帧，返回权威只读视图与快照。
fn spawn_world(defs: &FrozenDefinitions) -> (RtsMatch, WorldView, Snapshot) {
    let config = MatchConfig {
        seed: SEED,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    let mut sim = RtsMatch::create_with_definitions(config, StaticWorld::default(), defs.clone());
    // 权威 `Spawn` 校验要求 speed > 0；不可移动建筑按既有 `MeleeSetup` 口径
    // 以 1 raw 生成，可移动性由冻结定义 `FactionUnitRole::is_building` 判定。
    let spawns = [
        (ID_MINE, 0u8, -100, 0, mine_def(), 1, 500),
        (ID_TREE, 0, -20, 40, TREE_DEF, 1, 100),
        (ID_WORKER, 1, -40, 0, WORKER_DEF, 3 * SCALE, 60),
        (ID_HALL, 1, -60, 0, HALL_DEF, 1, 1000),
        (ID_HERO, 1, -50, 20, HERO_DEF, 3 * SCALE, 300),
        (ID_ENEMY, 2, 60, 0, ENEMY_DEF, 2 * SCALE, 60),
    ];
    for (seq, (_, owner, x, y, unit_def, speed, hp)) in spawns.iter().enumerate() {
        let command = Command::new(
            Frame::ZERO,
            *owner,
            seq as u32 + 1,
            CommandKind::Spawn {
                x: SimFixed::from_int(*x).expect("reason=fixed_x"),
                y: SimFixed::from_int(*y).expect("reason=fixed_y"),
                hp: *hp,
                speed: SimFixed::from_raw(*speed),
                attack_damage: 0,
                attack_range: SimFixed::from_raw(SCALE),
                unit_def: *unit_def,
                facing: 0,
            },
        );
        sim.submit_command(command).expect("reason=spawn_rejected");
    }
    sim.step();
    let view = sim.read_view();
    let snapshot = sim.capture_snapshot();
    assert_eq!(view.entities.len(), 6, "reason=all_entities_spawned");
    (sim, view, snapshot)
}

/// 递归收集一帧 egui 输出中的全部文本（含浮窗子形状），仅供 HUD 文案断言。
fn collect_text(shapes: &[egui::epaint::ClippedShape]) -> String {
    fn visit(shape: &egui::Shape, out: &mut String) {
        match shape {
            egui::Shape::Vec(children) => {
                for child in children {
                    visit(child, out);
                }
            }
            egui::Shape::Text(text) => {
                out.push_str(text.galley.text());
                out.push('\n');
            }
            _ => {}
        }
    }
    let mut out = String::new();
    for clipped in shapes {
        visit(&clipped.shape, &mut out);
    }
    out
}

/// 装配期输入状态：注入定义关联、命令卡目录与只读资源点集合。
fn input_from_snapshot(snapshot: &Snapshot) -> InputState {
    let entity_defs = snapshot
        .positions
        .iter()
        .map(|position| (position.entity, position.def_id))
        .collect::<BTreeMap<_, _>>();
    let catalog = CommandCatalog::from_cards(
        BTreeMap::new(),
        BTreeMap::from([
            (WORKER_DEF, CardKind::Worker),
            (HALL_DEF, CardKind::Producer),
        ]),
    );
    InputState::new(LOCAL_PLAYER)
        .with_entity_defs(entity_defs)
        .with_catalog(catalog)
        .with_local_mine(EntityId::new(ID_MINE).expect("reason=mine_id"))
        .with_resource_targets(ResourceTargets::from_snapshot(snapshot))
}

fn assert_gather_command(
    commands: &[ClientCommand],
    expected_unit: u64,
    expected_target: u64,
    is_lumber: bool,
    tick: u64,
) {
    assert_eq!(commands.len(), 1, "reason=exactly_one_resource_command");
    let ClientCommand::Gameplay(command) = &commands[0] else {
        panic!("reason=resource_command_must_be_gameplay");
    };
    assert_eq!(command.execute_frame, Frame::new(tick + LEAD_FRAMES));
    assert_eq!(command.player_id, LOCAL_PLAYER);
    assert!(command.sequence > 0, "reason=stable_sequence_assigned");
    match (&command.kind, is_lumber) {
        (GameplayCommandKind::Gather { unit, mine }, false) => {
            assert_eq!(unit.value(), expected_unit);
            assert_eq!(mine.value(), expected_target);
        }
        (GameplayCommandKind::HarvestLumber { worker, tree }, true) => {
            assert_eq!(worker.value(), expected_unit);
            assert_eq!(tree.value(), expected_target);
        }
        (GameplayCommandKind::Gather { .. } | GameplayCommandKind::HarvestLumber { .. }, _) => {
            panic!("reason=wrong_resource_command_kind");
        }
        _ => panic!("reason=unexpected_command_kind"),
    }
}

#[test]
fn right_click_gold_mine_and_tree_emit_resource_orders_only() {
    let defs = test_defs(1);
    let (sim, view, snapshot) = spawn_world(&defs);
    let targets = ResourceTargets::from_snapshot(&snapshot);
    assert_eq!(
        targets.mines,
        BTreeSet::from([ID_MINE]),
        "reason=mine_from_snapshot"
    );
    assert_eq!(
        targets.trees,
        BTreeSet::from([ID_TREE]),
        "reason=tree_from_snapshot"
    );
    let hash_before = sim.compute_state_hash();
    let snapshot_before = sim.capture_snapshot();

    let mut input = input_from_snapshot(&snapshot);
    let map = MovabilityMap::new();
    input.set_selection(BTreeSet::from([ID_WORKER]));
    let gold = input
        .apply(
            InputAction::ContextAction([330.0, 130.0]),
            &view,
            &mapper(),
            &[],
            &map,
        )
        .expect("reason=gold_right_click");
    assert_gather_command(&gold, ID_WORKER, ID_MINE, false, view.tick);

    let lumber = input
        .apply(
            InputAction::ContextAction([420.0, 120.0]),
            &view,
            &mapper(),
            &[],
            &map,
        )
        .expect("reason=tree_right_click");
    assert_gather_command(&lumber, ID_WORKER, ID_TREE, true, view.tick);

    // 选中集合 / 右键输入纯表现层，不推进模拟、不改哈希 / 快照。
    assert_eq!(
        sim.compute_state_hash(),
        hash_before,
        "reason=hash_unchanged"
    );
    assert_eq!(
        sim.capture_snapshot(),
        snapshot_before,
        "reason=snapshot_unchanged"
    );
    assert_eq!(snapshot_before.version, SNAPSHOT_VERSION);
    assert_eq!(snapshot_before.defs_hash, defs.content_hash());
}

#[test]
fn r1_4_box_selection_filters_immovable_entities_from_move() {
    let defs = test_defs(1);
    let (sim, view, snapshot) = spawn_world(&defs);
    let hash_before = sim.compute_state_hash();
    let mut input = input_from_snapshot(&snapshot);
    let entity_defs = snapshot
        .positions
        .iter()
        .map(|position| (position.entity, position.def_id))
        .collect();
    let map = w3_client::derive_movability(&defs, &entity_defs);
    // 框选含工人、主城、金矿、树木、英雄和敌方：只有可移动实体可生成地面命令。
    input
        .apply(
            InputAction::SelectStart([0.0, 0.0]),
            &view,
            &mapper(),
            &[],
            &map,
        )
        .expect("reason=select_start");
    input
        .apply(
            InputAction::SelectEnd([1280.0, 720.0]),
            &view,
            &mapper(),
            &[],
            &map,
        )
        .expect("reason=select_end");
    let moves = input
        .apply(
            InputAction::ContextAction([900.0, 400.0]),
            &view,
            &mapper(),
            &[],
            &map,
        )
        .expect("reason=ground_right_click");
    let mut moved_ids = Vec::new();
    for command in moves {
        let ClientCommand::Simulation(sim_command) = command else {
            panic!("reason=ground_command_must_be_simulation");
        };
        assert!(
            !matches!(sim_command.kind, CommandKind::Attack { .. }),
            "reason=ground_command_only"
        );
        if let CommandKind::Move { entity, .. } = sim_command.kind {
            moved_ids.push(entity.value());
        }
    }
    assert_eq!(
        moved_ids,
        vec![ID_WORKER, ID_HERO],
        "reason=only_movable_own_entities_receive_move r1_4"
    );
    assert!(
        !moved_ids.contains(&ID_ENEMY),
        "reason=enemy_not_selectable"
    );
    assert!(!moved_ids.contains(&ID_HALL), "reason=town_hall_immovable");
    assert!(!moved_ids.contains(&ID_MINE), "reason=gold_mine_immovable");
    assert!(!moved_ids.contains(&ID_TREE), "reason=tree_immovable");

    // 全选不可移动实体右键资源点：不生成 Move，显式置反馈位。
    input.set_selection(BTreeSet::from([ID_HALL, ID_MINE, ID_TREE]));
    let empty = input
        .apply(
            InputAction::ContextAction([330.0, 130.0]),
            &view,
            &mapper(),
            &[],
            &map,
        )
        .expect("reason=immovable_right_click_no_error");
    assert!(
        empty.is_empty(),
        "reason=no_command_for_immovable_selection"
    );
    assert!(input.no_movable_target(), "reason=immovable_feedback_flag");
    assert_eq!(
        sim.compute_state_hash(),
        hash_before,
        "reason=hash_unchanged"
    );
}

#[test]
fn top_bar_fields_and_hero_column_match_snapshot_without_hash_change() {
    let defs = test_defs(40);
    let mut sim = spawn_world(&defs).0;
    for _ in 0..90 {
        sim.step();
    }
    let view = sim.read_view();
    let mut snapshot = sim.capture_snapshot();
    let hash_before = sim.compute_state_hash();
    let snapshot_before = snapshot.clone();
    assert_eq!(snapshot.version, SNAPSHOT_VERSION);

    // 英雄头像列数据来自只读快照（此处拷贝一份 owned 快照补英雄运行态，
    // 不反写模拟）。
    let (hero_hp, hero_max_hp) = {
        let hero_position = snapshot
            .positions
            .iter_mut()
            .find(|position| position.entity == ID_HERO)
            .expect("reason=hero_position_exists");
        hero_position.gameplay.hero = Some(HeroState { level: 5, xp: 100 });
        hero_position.gameplay.mana = 120;
        hero_position.gameplay.max_mana = 200;
        (hero_position.hp, hero_position.max_hp.max(1))
    };
    // 帧 0 真值初始化只投影静态摆放；本夹具用运行期 Spawn 建场，故在 owned
    // 快照拷贝上镜像开局经济真值以验证 HUD 只读投影（不反写权威模拟）。
    {
        let economy = snapshot.gameplay.players.entry(LOCAL_PLAYER).or_default();
        economy.gold = 500;
        economy.lumber = 150;
        economy.supply_used = 40;
        economy.supply_cap = 100;
    }

    let economy = snapshot
        .gameplay
        .players
        .get(&LOCAL_PLAYER)
        .expect("reason=local_economy_exists")
        .clone();
    assert_eq!(economy.gold, 500, "reason=opening_gold_truth");
    assert_eq!(economy.lumber, 150, "reason=opening_lumber_truth");
    assert_eq!(economy.supply_used, 40, "reason=worker_food_projection");
    assert_eq!(economy.supply_cap, 100, "reason=town_hall_food_projection");

    let mut fog = FogGrid::new(LOCAL_PLAYER);
    fog.observe(&view, &snapshot, &[], &BTreeMap::new(), LOCAL_PLAYER);
    let model = HudModel::collect_with_fog(
        &view,
        &snapshot,
        &BTreeSet::from([ID_HERO]),
        &[],
        &mapper(),
        LOCAL_PLAYER,
        &fog,
    );
    assert_eq!(model.tick, snapshot.tick);
    assert_eq!(model.gold, economy.gold);
    assert_eq!(model.lumber, economy.lumber);
    assert_eq!(model.supply_used, economy.supply_used);
    assert_eq!(model.supply_cap, economy.supply_cap);
    assert_eq!(model.day_night, snapshot.faction_mechanics.day_night.phase);
    assert_eq!(
        model.day_night_elapsed_frames,
        snapshot.faction_mechanics.day_night.elapsed_frames
    );
    assert_eq!(
        model.day_night_cycles,
        snapshot.faction_mechanics.day_night.cycles
    );
    assert_eq!(
        model.upkeep_tier,
        derive_upkeep_tier(&snapshot.defs, economy.supply_used)
    );
    assert_eq!(model.upkeep_tier, UpkeepTier::Low, "reason=low_upkeep_tier");
    let expected_minute = clock_minute_of_day(
        snapshot.faction_mechanics.day_night.phase,
        snapshot.faction_mechanics.day_night.elapsed_frames,
    );
    assert_eq!(expected_minute, 109, "reason=clock_from_day_night_snapshot");
    assert_eq!(
        clock_minute_of_day(model.day_night, model.day_night_elapsed_frames),
        expected_minute
    );
    assert_eq!(format_clock(expected_minute), "01:49");
    assert_eq!(
        model.heroes,
        vec![HeroPortrait {
            id: ID_HERO,
            def_id: 6,
            owner: LOCAL_PLAYER,
            level: 5,
            hp: hero_hp,
            max_hp: hero_max_hp,
            mana: 120,
            max_mana: 200,
            selected: true,
        }]
    );

    // 顶栏按钮文案 / 时钟 / 维护费档位 / 英雄等级全部上屏；点击返回只读面板交互。
    let ctx = egui::Context::default();
    let layout = w3_client::fdf_layout::FdfLayout::degraded("test");
    let frame = |events: Vec<egui::Event>| egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1280.0, 720.0),
        )),
        events,
        ..Default::default()
    };
    let paint = |ctx: &egui::Context, out: &mut w3_client::HudInteraction| {
        draw_with_layout(ctx, &model, &ASCII, HudAssets::text_only(), &layout);
        *out = w3_client::HudInteraction::default();
    };
    let mut interaction = w3_client::HudInteraction::default();
    let output = ctx.run_pass(frame(Vec::new()), |ctx| {
        interaction = draw_with_layout(ctx, &model, &ASCII, HudAssets::text_only(), &layout);
    });
    let text = collect_text(&output.shapes);
    for label in [
        "Quests",
        "Menu(F10)",
        "Allies(F11)",
        "Chat(F12)",
        "Low Upkeep",
        "01:49",
        "500",
        "150",
        "40/100",
    ] {
        assert!(
            text.contains(label),
            "reason=top_bar_label_missing label={label}"
        );
    }
    output.drop_without_applying_deltas();
    assert_eq!(
        sim.compute_state_hash(),
        hash_before,
        "reason=hash_unchanged"
    );
    assert_eq!(
        sim.capture_snapshot(),
        snapshot_before,
        "reason=snapshot_unchanged"
    );

    let click_at = |point: egui::Pos2| -> w3_client::HudInteraction {
        let mut result = w3_client::HudInteraction::default();
        for pressed in [true, false] {
            let events = vec![
                egui::Event::PointerMoved(point),
                egui::Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ];
            ctx.run_pass(frame(events), |ctx| {
                result = draw_with_layout(ctx, &model, &ASCII, HudAssets::text_only(), &layout);
            })
            .drop_without_applying_deltas();
        }
        result
    };
    assert_eq!(interaction.top_menu, None, "reason=no_menu_without_click");
    let quests_click = click_at(egui::pos2(34.0, 14.4));
    assert_eq!(
        quests_click.top_menu,
        Some(TopMenu::Quests),
        "reason=quests_button_click"
    );
    let hero_click = click_at(egui::pos2(38.0, 75.0));
    assert_eq!(
        hero_click.hero_select,
        Some(ID_HERO),
        "reason=hero_portrait_single_select"
    );

    // F10 打开只读菜单面板，不改变权威状态 / 快照。
    let key_output = ctx.run_pass(
        frame(vec![egui::Event::Key {
            key: egui::Key::F10,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]),
        |ctx| paint(ctx, &mut interaction),
    );
    assert!(
        collect_text(&key_output.shapes).contains("Menu (read-only)"),
        "reason=f10_read_only_menu_opened"
    );
    key_output.drop_without_applying_deltas();
    assert_eq!(
        sim.compute_state_hash(),
        hash_before,
        "reason=hash_unchanged"
    );
    assert_eq!(
        sim.capture_snapshot(),
        snapshot_before,
        "reason=snapshot_unchanged"
    );
}

#[test]
fn minimap_mask_and_markers_come_from_same_snapshot() {
    let defs = test_defs(1);
    let (sim, view, mut snapshot) = spawn_world(&defs);
    // 在 owned 快照拷贝上构造混合可见格（纯只读投影来源，不改权威模拟）：
    // 全部资源点所在区域可见，角落保留未探索遮罩以核对三态透明度。
    let slot = snapshot.fog_of_war.slot_mut(LOCAL_PLAYER);
    for (index, cell) in slot.cells.iter_mut().enumerate() {
        let gx = index % w3_client::FOG_GRID_SIDE;
        let gy = index / w3_client::FOG_GRID_SIDE;
        *cell = if gx >= 56 && gy >= 56 {
            w3_client::FogCell::Masked
        } else if gx >= 48 && gy >= 48 {
            w3_client::FogCell::Fogged
        } else {
            w3_client::FogCell::Visible
        };
    }
    let mut fog = FogGrid::new(LOCAL_PLAYER);
    fog.observe(&view, &snapshot, &[], &BTreeMap::new(), LOCAL_PLAYER);
    let model = HudModel::collect_with_fog(
        &view,
        &snapshot,
        &BTreeSet::new(),
        &[],
        &mapper(),
        LOCAL_PLAYER,
        &fog,
    );
    let hash_before = sim.compute_state_hash();
    let overlay = model.minimap.fog.expect("reason=fog_overlay_present");
    let slot = snapshot
        .fog_of_war
        .slot(LOCAL_PLAYER)
        .expect("reason=local_fog_slot");
    let extent = mapper().world_span as f32;
    let flip = w3_client::minimap_raster::north_up_axis_flip(extent).unwrap_or(false);
    let side = overlay.grid;
    assert_eq!(side, w3_client::FOG_GRID_SIDE);
    assert_eq!(overlay.opacities.len(), slot.cells.len());
    for gy in 0..side {
        let src = if flip { side - 1 - gy } else { gy };
        for gx in 0..side {
            assert_eq!(
                overlay.opacities[gy * side + gx],
                overlay_opacity(slot.cells[src * side + gx]),
                "reason=fog_opacity_matches_authoritative_cell"
            );
        }
    }
    let expected_markers = [
        (ID_MINE, MinimapMarkerKind::GoldMine),
        (ID_TREE, MinimapMarkerKind::Tree),
        (ID_HALL, MinimapMarkerKind::Building),
    ];
    for (entity, kind) in expected_markers {
        let position = snapshot
            .positions
            .iter()
            .find(|position| position.entity == entity)
            .expect("reason=snapshot_position_exists");
        let nx =
            w3_client::minimap_raster::presentation_x(position.x as f64 / SCALE as f64, extent);
        let ny =
            w3_client::minimap_raster::presentation_y(position.y as f64 / SCALE as f64, extent);
        assert!(
            model.minimap.markers.iter().any(|marker| {
                marker.kind == kind
                    && (marker.nx - nx).abs() < 1.0e-5
                    && (marker.ny - ny).abs() < 1.0e-5
            }),
            "reason=marker_matches_snapshot_position entity={entity} kind={kind:?}"
        );
    }
    assert!(
        model
            .minimap
            .markers
            .iter()
            .all(|marker| { (0.0..=1.0).contains(&marker.nx) && (0.0..=1.0).contains(&marker.ny) }),
        "reason=markers_normalized"
    );
    assert_eq!(
        sim.compute_state_hash(),
        hash_before,
        "reason=hash_unchanged"
    );
}

#[test]
fn team_color_dots_are_limited_to_selected_grouped_or_debug_units() {
    let defs = test_defs(1);
    let (sim, view, _snapshot) = spawn_world(&defs);
    let units = view
        .entities
        .iter()
        .map(|entity| w3_client::hud::HudUnit {
            id: entity.id,
            def_id: 0,
            hp: entity.hp,
            attack: 0,
            armor: 0,
            max_hp: entity.hp.max(1),
            mana: 0,
            max_mana: 0,
            hero_level: None,
            visible: true,
            owner: entity.owner,
            alive: entity.alive,
            selected: entity.id == ID_WORKER,
            screen: [entity.id as f32 * 60.0 + 100.0, 300.0],
            bounds_min: [entity.id as f32 * 60.0 + 90.0, 280.0],
            bounds_max: [entity.id as f32 * 60.0 + 110.0, 320.0],
            world: [0.0, 0.0],
        })
        .collect();
    let hash_before = sim.compute_state_hash();
    let mut model = HudModel::collect(
        &view,
        &sim.capture_snapshot(),
        &BTreeSet::from([ID_WORKER]),
        &[],
        &mapper(),
        LOCAL_PLAYER,
    );
    model.units = units;

    let ctx = egui::Context::default();
    let raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1280.0, 720.0),
        )),
        ..Default::default()
    };
    let dots_at = |model: &HudModel| -> Vec<(f32, f32)> {
        let mut positions = Vec::new();
        for _ in 0..2 {
            positions.clear();
            let output = ctx.run_pass(raw.clone(), |ctx| {
                draw(ctx, model, &ASCII, HudAssets::text_only())
            });
            for clipped in &output.shapes {
                if let egui::Shape::Circle(circle) = &clipped.shape {
                    if (circle.radius - 2.5).abs() < 0.01 && (circle.center.y - 300.0).abs() < 0.01
                    {
                        positions.push((circle.center.x, circle.center.y));
                    }
                }
            }
            output.drop_without_applying_deltas();
        }
        positions
    };
    let default_dots = dots_at(&model);
    assert_eq!(
        default_dots.len(),
        1,
        "reason=only_selected_unit_gets_team_dot"
    );
    assert!(
        (default_dots[0].0 - (ID_WORKER as f32 * 60.0 + 100.0)).abs() < 0.01,
        "reason=selected_dot_position"
    );

    let grouped = model.clone().with_grouped_ids(BTreeSet::from([ID_HALL]));
    assert_eq!(
        dots_at(&grouped).len(),
        2,
        "reason=grouped_unit_gets_team_dot"
    );
    let debug = model.with_debug_team_dots(true);
    assert_eq!(dots_at(&debug).len(), 6, "reason=debug_shows_all_dots");
    assert_eq!(
        sim.compute_state_hash(),
        hash_before,
        "reason=hash_unchanged"
    );
}
