//! `ClosureLayout` 组 1 回归（`p22-melee-playable-closure`）：
//! 真实摆放派生 + 缺摆放显式失败 + `CODEBUDDY.md §5` 形态①反向验证。
//!
//! 全部为 A 组内联合成 fixture（零资产、CI 可复现，`decision-memo.md`
//! C11 白名单），不读本机导出数据；`FrozenDefinitions` 的键由
//! `w3_app::definition_id`（FNV-1a 32）生成，MUST NOT 把合成整数段常量
//! 当作可玩链路目标。

use std::collections::BTreeSet;

use w3_content::{ParsedMap, Position3, TerrainHeightfield, UnitPlacement};
use w3_core::{
    AbilityDef, DefId, EntityId, EntityView, FrozenDefinitions, ItemDef, MatchConfig, RtsMatch,
    UnitDef, UpgradeDef,
};

use super::ClosureLayout;
use crate::melee::setup::{AI_PLAYER, LOCAL_PLAYER};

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
fn entity_at(view: &[EntityView], x: f64, y: f64, owner: u8) -> EntityId {
    let fx = w3_app::freeze_f64(x).expect("bounded fixture x").raw();
    let fy = w3_app::freeze_f64(y).expect("bounded fixture y").raw();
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
