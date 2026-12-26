//! `ClosureLayout` 组 1 回归（`p22-melee-playable-closure`）：
//! 真实摆放派生 + 缺摆放显式失败 + `CODEBUDDY.md §5` 形态①反向验证。
//!
//! 全部为 A 组内联合成 fixture（零资产、CI 可复现，`decision-memo.md`
//! C11 白名单），不读本机导出数据；`FrozenDefinitions` 的键由
//! `w3_app::definition_id`（FNV-1a 32）生成，MUST NOT 把合成整数段常量
//! 当作可玩链路目标。坐标常量是导出单位，期望值与读回关联一律按
//! `COORDINATE_DIVISOR` 整数投影到玩法世界尺度（同源、不放宽判据）。

use std::collections::BTreeSet;

use w3_content::{ParsedMap, Position3, TerrainHeightfield, UnitPlacement};
use w3_core::{
    AbilityDef, Command, CommandKind, DefId, EntityId, EntityView, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, ItemDef, MatchConfig, RtsMatch, UnitDef, UpgradeDef,
};

use super::ClosureLayout;
use crate::accumulator::TICKS_PER_LOGIC_FRAME;
use crate::app::StepDriver;
use crate::client::FixedStepClient;
use crate::input::ClientCommand;
use crate::melee::lan_start::COORDINATE_DIVISOR;
use crate::melee::setup::{AI_PLAYER, LOCAL_PLAYER};
use crate::melee::{AiScript, MeleeDriver};

/// 本地 / AI 主城与农民、金矿、出生点、其它建筑的冻结坐标常量。
const LOCAL_HALL_X: f64 = 100.0;
const LOCAL_HALL_Y: f64 = 100.0;
const AI_HALL_X: f64 = 900.0;
const AI_HALL_Y: f64 = 900.0;
const AI_WORKER_X: [f64; 2] = [910.0, 920.0];
const MINE_X: f64 = 930.0;
const MINE_Y: f64 = 900.0;
/// 金矿属中立被动席位（`owner_to_player` 投影后仍非 1 / 2）。
const NEUTRAL_OWNER: i64 = 12;

fn placement(type_id: &str, owner: i64, x: f64, y: f64, creation_number: i64) -> UnitPlacement {
    UnitPlacement {
        type_id: type_id.to_string(),
        variation: 0,
        position: Position3 { x, y, z: 0.0 },
        angle: 0.0,
        owner,
        flags: 0,
        creation_number,
    }
}

/// 模拟真实导出 schema 的零资产摆放 fixture。
fn fixture_units() -> Vec<UnitPlacement> {
    vec![
        placement("htow", 1, LOCAL_HALL_X, LOCAL_HALL_Y, 1),
        placement("htow", 2, AI_HALL_X, AI_HALL_Y, 2),
        placement("hpea", 2, AI_WORKER_X[0], AI_HALL_Y, 3),
        placement("hpea", 2, AI_WORKER_X[1], AI_HALL_Y, 4),
        placement("hpea", 1, 110.0, 100.0, 5),
        placement("ngol", NEUTRAL_OWNER, MINE_X, MINE_Y, 6),
        placement("hbar", 1, 120.0, 100.0, 7),
        placement("sloc", 0, LOCAL_HALL_X, LOCAL_HALL_Y, 8),
    ]
}

fn fixture_map(units: Vec<UnitPlacement>) -> ParsedMap {
    ParsedMap {
        heightfield: TerrainHeightfield {
            tilepoint_width: 2,
            tilepoint_height: 2,
            map_width: 1,
            map_height: 1,
            center_offset: None,
            main_tileset: None,
            main_tileset_name: None,
            ground_tilesets: Vec::new(),
            cliff_tilesets: Vec::new(),
            tile_size: None,
            heights: vec![0.0; 4],
            ground_textures: Vec::new(),
            ground_variations: Vec::new(),
            cliff_textures: Vec::new(),
            cliff_variations: Vec::new(),
            layer_heights: Vec::new(),
            water_heights: Vec::new(),
            flags_packed: Vec::new(),
        },
        units,
        doodads: Vec::new(),
    }
}

fn movable_unit(speed: i64) -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 0,
        speed_raw: speed,
        damage: 10,
        range_raw: 0,
        supply: 1,
        train_frames: 10,
    }
}

fn immovable_unit() -> UnitDef {
    UnitDef {
        hp: 500,
        mana: 0,
        speed_raw: 0,
        damage: 0,
        range_raw: 0,
        supply: 0,
        train_frames: 0,
    }
}

/// 当前对局 FNV 定义集合：摆放 FourCC 经 `definition_id` 登记为单位键，
/// 另补可移动单位 / 技能 / 升级 / 物品，使后续 `AiScriptTargets` /
/// `CommandCardTargets` 的分类登记条件也成立（`C8` / `R1.4`）。
fn fnv_definitions() -> FrozenDefinitions {
    let mut units: Vec<(DefId, UnitDef)> = Vec::new();
    for (index, key) in ["htow", "hpea", "ngol", "hbar", "sloc"].iter().enumerate() {
        let unit = if index == 1 {
            movable_unit(2)
        } else {
            immovable_unit()
        };
        units.push((w3_app::definition_id(key), unit));
    }
    for index in 0..4 {
        units.push((
            w3_app::definition_id(&format!("closure.movable.{index}")),
            movable_unit(3 + index),
        ));
    }
    let abilities: Vec<(DefId, AbilityDef)> = ["closure.ability.a", "closure.ability.b"]
        .iter()
        .map(|key| {
            (
                w3_app::definition_id(key),
                AbilityDef {
                    semantic_code: 0,
                    levels: Vec::new(),
                    mana_cost: 10,
                    cooldown_frames: 60,
                    cast_frames: 5,
                    behavior: 0,
                    effects: Vec::new(),
                },
            )
        })
        .collect();
    let upgrades: Vec<(DefId, UpgradeDef)> = ["closure.upgrade.a", "closure.upgrade.b"]
        .iter()
        .map(|key| {
            (
                w3_app::definition_id(key),
                UpgradeDef {
                    damage_mod: 1,
                    hp_mod: 1,
                    research_frames: 30,
                },
            )
        })
        .collect();
    let items = vec![(
        w3_app::definition_id("closure.item.a"),
        ItemDef {
            hp_mod: 1,
            damage_mod: 1,
        },
    )];
    FrozenDefinitions::new(units, abilities, items, upgrades)
        .expect("closure layout tests: reason=fnv_definitions_valid")
}

/// 经真实生产装配路径提交 `Spawn` 并推进第 0 帧，返回带实体的对局。
///
/// `defs` 与 `sim.definitions()` 同源，保证 `entity_defs` 判据落在当前对局
/// 的 FNV 键集合内；`w3-core` / `w3-app` 零改动（`C8`）。
fn submitted_match(map: &ParsedMap, defs: &FrozenDefinitions) -> RtsMatch {
    let injection = w3_app::inject_map(map).expect("closure layout tests: reason=inject_valid");
    let config = MatchConfig {
        seed: 0x5eed,
        logic_fps: 30,
        content_hash: injection.content_hash,
    };
    let mut sim = RtsMatch::create_with_definitions(config, injection.world.clone(), defs.clone());
    for command in &injection.spawn_commands {
        sim.submit_command(*command)
            .expect("closure layout tests: reason=spawn_valid");
    }
    sim.step();
    sim
}

/// 按冻结坐标 + owner 从真实读回视图中定位唯一实体。
///
/// 期望值按 `COORDINATE_DIVISOR` 整数投影到玩法世界尺度，与
/// `inject_map` 的冻结边界及 `ClosureLayout::associate` 同源。
fn entity_at(view: &[EntityView], x: f64, y: f64, owner: u8) -> EntityId {
    let fx = w3_app::freeze_f64(x).expect("bounded fixture x").raw() / COORDINATE_DIVISOR;
    let fy = w3_app::freeze_f64(y).expect("bounded fixture y").raw() / COORDINATE_DIVISOR;
    let entity = view
        .iter()
        .find(|entity| entity.x == fx && entity.y == fy && entity.owner == owner)
        .expect("closure layout tests: reason=fixture_entity_present");
    EntityId::new(entity.id).expect("closure layout tests: reason=positive_entity_id")
}

/// 形态①判据：布局内全部实体 ID 必须落在**正式态**真实读回的实体集合内。
fn layout_entities_are_real(layout: &ClosureLayout, view: &[EntityView]) -> bool {
    let ids: BTreeSet<u64> = view.iter().map(|entity| entity.id).collect();
    let mut used = vec![
        layout.ai_hall.value(),
        layout.ai_mine.value(),
        layout.local_hall.value(),
        layout.enemy_hall.value(),
    ];
    used.extend(layout.ai_peasants.iter().map(|id| id.value()));
    used.iter().all(|id| ids.contains(id))
}

/// 席位投影与 `w3_app::inject_map` 的 Spawn 命令同源（消除装配层复制
/// `owner_to_player` 的口径漂移风险，`critic` 代码门 R3）。
#[test]
fn owner_projection_matches_inject_spawn_players() {
    let map = fixture_map(fixture_units());
    let injection = w3_app::inject_map(&map).expect("closure layout tests: reason=inject_valid");
    assert_eq!(injection.spawn_commands.len(), map.units.len());
    for (unit, command) in map.units.iter().zip(&injection.spawn_commands) {
        assert_eq!(
            command.player_id,
            super::owner_to_player(unit.owner),
            "reason=owner_projection_must_match_inject type_id={}",
            unit.type_id
        );
    }
}

#[test]
fn layout_is_derived_from_real_placements() {
    let map = fixture_map(fixture_units());
    let sim = submitted_match(&map, &fnv_definitions());
    let view = sim.read_view();
    let layout = ClosureLayout::derive(&map, &view.entities, sim.definitions())
        .expect("closure layout tests: reason=derive_valid");

    assert_eq!(
        layout.local_hall,
        entity_at(&view.entities, LOCAL_HALL_X, LOCAL_HALL_Y, LOCAL_PLAYER)
    );
    assert_eq!(
        layout.ai_hall,
        entity_at(&view.entities, AI_HALL_X, AI_HALL_Y, AI_PLAYER)
    );
    assert_eq!(layout.enemy_hall, layout.ai_hall);
    let expected_workers: BTreeSet<u64> = AI_WORKER_X
        .iter()
        .map(|&x| entity_at(&view.entities, x, AI_HALL_Y, AI_PLAYER).value())
        .collect();
    let actual_workers: BTreeSet<u64> = layout.ai_peasants.iter().map(|id| id.value()).collect();
    assert_eq!(actual_workers, expected_workers);
    assert_eq!(
        layout.ai_mine,
        entity_at(&view.entities, MINE_X, MINE_Y, NEUTRAL_OWNER as u8)
    );

    // `entity_defs` 落在当前对局 FNV 单位键集合内、键为 `EntityView.id` 的 u64。
    let unit_keys: BTreeSet<DefId> = sim.definitions().units().keys().copied().collect();
    let entity_ids: BTreeSet<u64> = view.entities.iter().map(|entity| entity.id).collect();
    assert!(!layout.entity_defs.is_empty());
    for (id, def_id) in &layout.entity_defs {
        assert!(entity_ids.contains(id));
        assert!(unit_keys.contains(def_id));
    }
    // 双实例布局一致（无随机源 / 无墙钟依赖）。
    let again = ClosureLayout::derive(&map, &view.entities, sim.definitions())
        .expect("closure layout tests: reason=derive_valid");
    assert_eq!(layout, again);
    // `into_ai_layout` 投影不出错、四类实体与布局同源。
    let ai_layout = layout.clone().into_ai_layout();
    assert_eq!(ai_layout.ai_hall, layout.ai_hall);
    assert_eq!(ai_layout.ai_peasants, layout.ai_peasants);
    assert_eq!(ai_layout.ai_mine, layout.ai_mine);
    assert_eq!(ai_layout.local_hall, layout.local_hall);
}

#[test]
fn missing_required_placements_fail_explicitly() {
    let units = fixture_units();
    let cases: Vec<(&str, Vec<UnitPlacement>, &str)> = vec![
        (
            "ai_hall",
            units
                .iter()
                .filter(|u| u.type_id != "htow" || u.owner != 2)
                .cloned()
                .collect(),
            "town_halls_not_distinguishable",
        ),
        (
            "ai_workers",
            units
                .iter()
                .filter(|u| u.type_id != "hpea" || u.owner != 2)
                .cloned()
                .collect(),
            "missing_ai_workers",
        ),
        (
            "gold_mine",
            units
                .iter()
                .filter(|u| u.type_id != "ngol")
                .cloned()
                .collect(),
            "missing_gold_mine",
        ),
    ];
    for (name, units, reason) in cases {
        let map = fixture_map(units);
        let sim = submitted_match(&map, &fnv_definitions());
        let view = sim.read_view();
        let error = ClosureLayout::derive(&map, &view.entities, sim.definitions())
            .err()
            .unwrap_or_else(|| panic!("closure layout tests: reason=must_fail name={name}"));
        assert!(error.contains(reason), "name={name} error={error}");
    }

    // 双方主城不可区分：两个主城同席位。
    let mut same_owner = fixture_units();
    same_owner[1].owner = 1;
    let map = fixture_map(same_owner);
    let sim = submitted_match(&map, &fnv_definitions());
    let view = sim.read_view();
    let error = ClosureLayout::derive(&map, &view.entities, sim.definitions())
        .err()
        .expect("closure layout tests: reason=same_owner_must_fail");
    assert!(
        error.contains("town_halls_not_distinguishable"),
        "error={error}"
    );
}

#[test]
fn defect_state_fails_real_entity_criterion() {
    let map = fixture_map(fixture_units());
    let sim = submitted_match(&map, &fnv_definitions());
    let view = sim.read_view();
    let formal = ClosureLayout::derive(&map, &view.entities, sim.definitions())
        .expect("closure layout tests: reason=derive_valid");
    assert!(layout_entities_are_real(&formal, &view.entities));

    // 缺陷态：把 AI 主城 / AI 农民对应的读回实体 ID 换成合成整数段常量
    // （p20 B 组已清零的段），经同一生产装配路径 `derive` 注入同一判据。
    const SYNTHETIC: [u64; 3] = [9001, 9002, 9003];
    let real_ids: BTreeSet<u64> = view.entities.iter().map(|entity| entity.id).collect();
    for id in SYNTHETIC {
        assert!(
            !real_ids.contains(&id),
            "reason=criterion_must_not_be_tautological id={id}"
        );
    }
    let mut defect_view = view.entities.clone();
    let targets = [
        (AI_HALL_X, AI_HALL_Y, AI_PLAYER),
        (AI_WORKER_X[0], AI_HALL_Y, AI_PLAYER),
        (AI_WORKER_X[1], AI_HALL_Y, AI_PLAYER),
    ];
    for ((x, y, owner), synthetic) in targets.iter().zip(SYNTHETIC) {
        let id = entity_at(&view.entities, *x, *y, *owner).value();
        let entity = defect_view
            .iter_mut()
            .find(|entity| entity.id == id)
            .expect("closure layout tests: reason=defect_target_present");
        entity.id = synthetic;
    }
    let defect = ClosureLayout::derive(&map, &defect_view, sim.definitions())
        .expect("closure layout tests: reason=defect_derive_structurally_valid");
    // 同一判据在缺陷态必失败、正式态必通过（元断言防恒真）。
    assert!(
        !layout_entities_are_real(&defect, &view.entities),
        "reason=defect_state_must_fail_real_entity_criterion"
    );
    assert!(layout_entities_are_real(&formal, &view.entities));
}

/// 组 2.3 入口接线回归用的 AI 冻结帧规划窗口（与 `examples/melee.rs` 同量级）。
const ENTRY_HORIZON_FRAMES: u64 = 30 * 60 * 30;

/// 当前对局 FNV 定义空间的全部键（单位 / 技能 / 升级 / 物品并集）。
fn definition_keys(defs: &FrozenDefinitions) -> BTreeSet<DefId> {
    defs.units()
        .keys()
        .chain(defs.abilities().keys())
        .chain(defs.upgrades().keys())
        .chain(defs.items().keys())
        .copied()
        .collect()
}

/// 命令携带的定义目标（训练 / 技能 / 升级），不含实体 ID / 帧号。
fn command_def_targets(kind: &GameplayCommandKind) -> Vec<DefId> {
    match kind {
        GameplayCommandKind::Train { unit_def, .. } => vec![*unit_def],
        GameplayCommandKind::Cast { ability, .. } => vec![*ability],
        GameplayCommandKind::Research { upgrade } => vec![*upgrade],
        _ => Vec::new(),
    }
}

/// 命令携带的实体目标（全部应来自真实摆放读回的视图）。
fn command_entity_ids(kind: &GameplayCommandKind) -> Vec<EntityId> {
    match kind {
        GameplayCommandKind::Gather { unit, mine } => vec![*unit, *mine],
        GameplayCommandKind::Train { producer, .. } => vec![*producer],
        GameplayCommandKind::Cast { caster, target, .. } => vec![*caster, *target],
        _ => Vec::new(),
    }
}

/// 组 2 装配产物：与 `examples/melee.rs` 同链路的对局 / 布局 / AI 命令脚本。
fn entry_assembly() -> (RtsMatch, ClosureLayout, Vec<w3_core::GameplayCommand>) {
    let map = fixture_map(fixture_units());
    let sim = submitted_match(&map, &fnv_definitions());
    let view = sim.read_view();
    let layout = ClosureLayout::derive(&map, &view.entities, sim.definitions())
        .expect("closure layout tests: reason=derive_valid");
    let commands = AiScript::from_definitions(
        sim.definitions(),
        layout.clone().into_ai_layout(),
        ENTRY_HORIZON_FRAMES,
    )
    .expect("closure layout tests: reason=ai_script_valid")
    .commands;
    (sim, layout, commands)
}

#[test]
fn entry_ai_commands_hit_same_definitions_and_fixed_tuples() {
    let (sim, _, commands) = entry_assembly();
    let view = sim.read_view();
    let keys = definition_keys(sim.definitions());
    let entity_ids: BTreeSet<u64> = view.entities.iter().map(|entity| entity.id).collect();
    assert!(!commands.is_empty());

    let mut tuples = BTreeSet::new();
    let mut set_ai_count = 0;
    let mut def_target_count = 0;
    for command in &commands {
        assert_eq!(command.player_id, AI_PLAYER);
        let tuple = (
            command.execute_frame.value(),
            command.player_id,
            command.sequence,
        );
        assert!(tuples.insert(tuple), "reason=duplicate_frozen_tuple");
        if let GameplayCommandKind::SetAi { enabled } = command.kind {
            assert!(!enabled);
            set_ai_count += 1;
        }
        for def_id in command_def_targets(&command.kind) {
            assert!(
                keys.contains(&def_id),
                "reason=def_target_out_of_current_definitions def_id={def_id}"
            );
            def_target_count += 1;
        }
        for id in command_entity_ids(&command.kind) {
            assert!(
                entity_ids.contains(&id.value()),
                "reason=entity_target_out_of_real_view id={}",
                id.value()
            );
        }
    }
    // `SetAi{false}` 单一命令源；帧冻结四元组固定且脚本本身已按稳定序。
    assert_eq!(set_ai_count, 1, "reason=single_set_ai_source");
    assert!(def_target_count > 0);
    let mut sorted = commands.clone();
    sorted.sort_by_key(|command| {
        (
            command.execute_frame.value(),
            command.player_id,
            command.sequence,
        )
    });
    assert_eq!(commands, sorted);
}

#[test]
fn entry_driver_definitions_are_same_source() {
    let (sim, layout, commands) = entry_assembly();
    let expected = sim.definitions().clone();
    let driver = MeleeDriver::from_real_match(
        FixedStepClient::from_match(sim),
        layout.enemy_hall,
        commands,
    );
    assert_eq!(driver.definitions(), &expected);
    assert_eq!(driver.definitions().content_hash(), expected.content_hash());
    // 装配后权威对局仍可读只读视图，实体身份与布局同源。
    let view = driver.sim().read_view();
    let ids: BTreeSet<u64> = view.entities.iter().map(|entity| entity.id).collect();
    assert!(ids.contains(&layout.ai_hall.value()));
    assert!(ids.contains(&layout.local_hall.value()));
}

/// 唯一可玩入口的源码级接线断言（辅助判据；主判据为上述真实 CPU 回归）。
const MELEE_SRC: &str = include_str!("../../examples/melee.rs");

#[test]
fn entry_melee_example_is_wired_to_driver_and_entity_defs() {
    assert!(MELEE_SRC.contains("MeleeDriver::from_real_match("));
    assert!(MELEE_SRC.contains("AiScript::from_definitions("));
    assert!(MELEE_SRC.contains(".with_entity_defs(layout.entity_defs)"));
    assert!(!MELEE_SRC.contains("let driver = FixedStepClient::from_match("));
    // 元断言：通用步进客户端仍作为 `MeleeDriver` 的 inner 存在、判据非恒真。
    assert!(MELEE_SRC.contains("FixedStepClient::from_match(sim),"));
    assert_eq!(
        MELEE_SRC.matches(".with_entity_defs(").count(),
        1,
        "reason=single_assembly_layer_injection"
    );
}

/// 组 3 闭环专用冻结帧规划窗口（末尾 `Leave` 在约 302 帧，闭环在其前完成）。
const LOOP_HORIZON_FRAMES: u64 = 300;
/// 本地攻击者摆放（贴近 AI 主城、远离 AI 农民，保证 `Attack` 短窗口命中）。
const LOCAL_ATTACKERS: [(f64, f64); 3] = [(895.0, 895.0), (890.0, 895.0), (895.0, 890.0)];

/// 组 3 闭环 fixture：把本地农民替换为 3 个贴近 AI 主城的攻击者。
fn close_combat_units() -> Vec<UnitPlacement> {
    let mut units: Vec<UnitPlacement> = fixture_units()
        .into_iter()
        .filter(|unit| !(unit.type_id == "hpea" && unit.owner == 1))
        .collect();
    for (index, (x, y)) in LOCAL_ATTACKERS.iter().enumerate() {
        units.push(placement("hpea", 1, *x, *y, 20 + index as i64));
    }
    units
}

/// 与 `examples/melee.rs` 同链路装配闭环对局（返回 driver + 布局）。
fn loop_assembly() -> (MeleeDriver, ClosureLayout) {
    let map = fixture_map(close_combat_units());
    let sim = submitted_match(&map, &fnv_definitions());
    let view = sim.read_view();
    let layout = ClosureLayout::derive(&map, &view.entities, sim.definitions())
        .expect("closure layout tests: reason=derive_valid");
    let commands = AiScript::from_definitions(
        sim.definitions(),
        layout.clone().into_ai_layout(),
        LOOP_HORIZON_FRAMES,
    )
    .expect("closure layout tests: reason=ai_script_valid")
    .commands;
    let driver = MeleeDriver::from_real_match(
        FixedStepClient::from_match(sim),
        layout.enemy_hall,
        commands,
    );
    (driver, layout)
}

fn submit_simulation<P: StepDriver>(
    driver: &mut P,
    player: u8,
    sequence: u32,
    frame: u64,
    kind: CommandKind,
) {
    driver
        .enqueue(ClientCommand::Simulation(Command::new(
            Frame::new(frame),
            player,
            sequence,
            kind,
        )))
        .expect("closure layout tests: reason=simulation_command_rejected");
}

fn submit_gameplay<P: StepDriver>(
    driver: &mut P,
    player: u8,
    sequence: u32,
    frame: u64,
    kind: GameplayCommandKind,
) {
    driver
        .enqueue(ClientCommand::Gameplay(GameplayCommand::new(
            Frame::new(frame),
            player,
            sequence,
            kind,
        )))
        .expect("closure layout tests: reason=gameplay_command_rejected");
}

/// 完整一局脚本（正式态 / 双实例 / 缺陷态共用同一装配与推进路径）。
///
/// 每帧推进后以只读句柄回调 `observe`，供 `MeleeDriver` 逐帧采集
/// `compute_state_hash()`；泛型 `P: StepDriver` 让「入口回退为通用步进客户端」
/// 的缺陷态能注入完全相同的脚本与判据（tasks 3.2）。
fn play_one_match<P: StepDriver, F: FnMut(&P)>(
    driver: &mut P,
    layout: &ClosureLayout,
    mut observe: F,
) {
    fn step<P: StepDriver, F: FnMut(&P)>(driver: &mut P, frames: u64, observe: &mut F) {
        for _ in 0..frames {
            driver.advance_ticks(TICKS_PER_LOGIC_FRAME);
            observe(&*driver);
        }
    }

    let view = driver.view();
    let worker = entity_at(
        &view.entities,
        LOCAL_ATTACKERS[0].0,
        LOCAL_ATTACKERS[0].1,
        LOCAL_PLAYER,
    );
    let mut sequence = 10_000u32;
    let mut frame = view.tick + 1;

    // 1) 开局布置（spawn 已在装配期执行）+ 采集：本地 Gather 登记席位并产金。
    for _ in 0..4 {
        submit_gameplay(
            driver,
            LOCAL_PLAYER,
            sequence,
            frame,
            GameplayCommandKind::Gather {
                unit: worker,
                mine: layout.ai_mine,
            },
        );
        sequence += 1;
        frame += 1;
    }
    step(driver, 8, &mut observe);

    // 2) 建造 / 训练：本地主城按当前对局 FNV 键提交训练命令。
    frame = driver.view().tick + 1;
    submit_gameplay(
        driver,
        LOCAL_PLAYER,
        sequence,
        frame,
        GameplayCommandKind::Train {
            producer: layout.local_hall,
            unit_def: w3_app::definition_id("closure.movable.0"),
            is_building: false,
        },
    );
    sequence += 1;
    step(driver, 40, &mut observe);

    // 3) AI 对手行动：推进越过首个决策周期（60 帧），AI 帧冻结脚本执行
    //    （正式态的席位登记证据由闭环测试单独断言，缺陷态无 AI 脚本不受此约束）。
    step(driver, 20, &mut observe);

    // 4) 摧毁敌方主城：本地攻击者轮转提交既有 `Attack` 命令面。
    let attack_start = driver.view().tick + 1;
    for offset in 0..60 {
        let (x, y) = LOCAL_ATTACKERS[offset as usize % LOCAL_ATTACKERS.len()];
        let attacker = entity_at(&driver.view().entities, x, y, LOCAL_PLAYER);
        submit_simulation(
            driver,
            LOCAL_PLAYER,
            sequence,
            attack_start + offset,
            CommandKind::Attack {
                attacker,
                target: layout.ai_hall,
            },
        );
        sequence += 1;
    }
    step(driver, 120, &mut observe);

    // 5) 胜负结算后继续推进，复核只结算一次（resolved_frame 不变）。
    step(driver, 20, &mut observe);
}

/// 「一局可打完」判据：胜负已结算、胜者为本地席位、结算帧 > 0。
fn one_match_is_playable<P: StepDriver>(driver: &mut P, layout: &ClosureLayout) -> bool {
    play_one_match(driver, layout, |_| {});
    let victory = driver.snapshot().gameplay.victory;
    victory.resolved && victory.winner == Some(LOCAL_PLAYER) && victory.resolved_frame > 0
}

#[test]
fn closure_loop_plays_one_match_to_single_victory() {
    let (mut driver, layout) = loop_assembly();
    let mut hashes = Vec::new();
    play_one_match(&mut driver, &layout, |d| {
        hashes.push(d.sim().compute_state_hash());
    });
    assert!(!hashes.is_empty(), "reason=frame_hashes_recorded");
    let snapshot = driver.snapshot();
    let victory = snapshot.gameplay.victory;
    assert!(victory.resolved, "reason=match_victory_resolved");
    assert!(
        snapshot.gameplay.players.contains_key(&AI_PLAYER),
        "reason=ai_opponent_commands_executed"
    );
    assert_eq!(victory.winner, Some(LOCAL_PLAYER));
    assert!(victory.resolved_frame > 0, "reason=victory_frame_recorded");
    assert!(
        snapshot.gameplay.players[&LOCAL_PLAYER].gold > 1,
        "reason=gathering_produced_gold"
    );
    // 只结算一次且按稳定顺序：再推进 30 帧后结算状态逐字不变。
    let before = victory;
    for _ in 0..30 {
        driver.advance_ticks(TICKS_PER_LOGIC_FRAME);
    }
    assert_eq!(
        driver.snapshot().gameplay.victory,
        before,
        "reason=victory_must_resolve_once"
    );
}

#[test]
fn closure_loop_two_instances_match_frame_by_frame() {
    let (mut first, first_layout) = loop_assembly();
    let (mut second, second_layout) = loop_assembly();
    assert_eq!(first_layout, second_layout);
    let mut first_hashes = Vec::new();
    let mut second_hashes = Vec::new();
    play_one_match(&mut first, &first_layout, |d| {
        first_hashes.push(d.sim().compute_state_hash());
    });
    play_one_match(&mut second, &second_layout, |d| {
        second_hashes.push(d.sim().compute_state_hash());
    });
    assert_eq!(first_hashes.len(), second_hashes.len());
    assert_eq!(first_hashes, second_hashes, "reason=frame_hashes_match");
    assert_eq!(
        first.sim().first_difference(second.sim()),
        None,
        "reason=no_state_difference"
    );
    assert_eq!(
        first.snapshot().gameplay.victory,
        second.snapshot().gameplay.victory
    );
}

#[test]
fn closure_loop_defect_state_fails_playability_criterion() {
    let (mut formal, layout) = loop_assembly();
    // 元断言：正式态确实提交了非空 AI 帧冻结脚本、判据非恒真。
    let ai_commands = AiScript::from_definitions(
        formal.definitions(),
        layout.clone().into_ai_layout(),
        LOOP_HORIZON_FRAMES,
    )
    .expect("closure layout tests: reason=ai_script_valid")
    .commands;
    assert!(
        !ai_commands.is_empty(),
        "reason=formal_state_has_ai_commands"
    );
    assert!(one_match_is_playable(&mut formal, &layout));

    // 缺陷态：同一 fixture 装配但入口回退为通用 `FixedStepClient::from_match`、
    // 不提交任何 AI 外部命令脚本，经同一装配与推进路径注入同一判据。
    let map = fixture_map(close_combat_units());
    let sim = submitted_match(&map, &fnv_definitions());
    let mut defect = FixedStepClient::from_match(sim);
    assert!(
        !one_match_is_playable(&mut defect, &layout),
        "reason=defect_state_without_ai_script_must_not_finish_a_match"
    );
    assert!(!defect.snapshot().gameplay.victory.resolved);
}
