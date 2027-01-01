//! app 层端到端注入测试：合成 fixture，不含任何真实导出数据。
//!
//! 步骤 B 追加：用**真实导出列名 + 合成整数值**验证
//! `load_table` → `from_slk_tables` → `freeze_definitions` → `CoreDefinitions`
//! 逐字段传递且内容哈希随值变化；并补一个本机导出目录存在时的只读冒烟
//! （路径由运行时环境变量给出，不写仓库、不打印任何真值）。
//!
//! p26 / 任务 2.5 注入衔接追加：静态摆放登记段的纯整数口径、内容身份变化、
//! 派生替换 `Spawn` 后的无双份创建与 v19 快照恢复、缺定义显式失败、
//! 无定义覆盖时的空表 fallback（全部合成 fixture、零资产）。

use w3_app::{
    InjectError, combine_content_hash, create_match, definition_id, freeze_definitions, freeze_f64,
    inject_map, inject_map_with_definitions,
};
use w3_content::{
    DefinitionTables, ParsedMap, SlkTable, TerrainHeightfield, UnitsFile, from_slk_tables,
};
use w3_core::{
    Command, CommandKind, EntityId, Frame, GridCell, RtsMatch, SNAPSHOT_VERSION, SimFixed,
};

fn synthetic_map() -> ParsedMap {
    let heightfield: TerrainHeightfield = serde_yml::from_str(
        r#"{
            "tilepointWidth": 3, "tilepointHeight": 3,
            "mapWidth": 2, "mapHeight": 2,
            "tileSize": 1, "centerOffset": {"x": 0, "y": 0},
            "heights": [0,0,0,0,1,1,0,0,0]
        }"#,
    )
    .unwrap();
    let units: UnitsFile = serde_yml::from_str(
        r#"{
            "count": 2,
            "units": [
                {"typeId":"AAAA","position":{"x":1.0,"y":1.0,"z":0.0},"owner":1},
                {"typeId":"BBBB","position":{"x":2.5,"y":0.5,"z":0.0},"owner":2}
            ]
        }"#,
    )
    .unwrap();
    ParsedMap {
        heightfield,
        units: units.units,
        doodads: Vec::new(),
    }
}

/// 形状与 Echo Isles 头部同量级：tileSize=128、centerOffset=(-8192,-6144)。
fn echo_isles_shape_map() -> ParsedMap {
    let heightfield: TerrainHeightfield = serde_yml::from_str(
        r#"{
            "tilepointWidth": 5, "tilepointHeight": 5,
            "mapWidth": 4, "mapHeight": 4,
            "tileSize": 128, "centerOffset": {"x": -8192, "y": -6144},
            "heights": [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]
        }"#,
    )
    .unwrap();
    let units: UnitsFile = serde_yml::from_str(
        r#"{
            "count": 1,
            "units": [{"typeId":"AAAA","position":{"x":-7936.0,"y":-5888.0,"z":0.0},"owner":1}]
        }"#,
    )
    .unwrap();
    ParsedMap {
        heightfield,
        units: units.units,
        doodads: Vec::new(),
    }
}

#[test]
fn inject_synthetic_map_and_run_frames() {
    let map = synthetic_map();
    let injection = inject_map(&map).unwrap();
    assert_eq!(injection.world.width(), 2);
    assert_eq!(injection.world.height(), 2);
    // 合成 fixture 的 tileSize=1 导出单位 → 1/64 玩法世界单位。
    assert_eq!(injection.world.cell_size(), SimFixed::from_raw(1024));
    assert_eq!(injection.spawn_commands.len(), 2);
    assert_eq!(injection.content_hash, injection.world.identity());

    let mut sim = create_match(&injection, 7);
    sim.step(); // 第 0 帧执行出生命令。
    let view = sim.read_view();
    assert_eq!(view.entities.len(), 2);
    // 导出坐标经 WORLD_COORDINATE_DIVISOR=64 整数投影到玩法世界尺度。
    assert_eq!(view.entities[0].x, freeze_f64(1.0).unwrap().raw() / 64);
    assert_eq!(view.entities[1].x, freeze_f64(2.5).unwrap().raw() / 64);

    // 注入的世界身份进入快照，恢复必须接受同一世界。
    let snapshot = sim.capture_snapshot();
    let restored =
        RtsMatch::restore_snapshot(snapshot, injection.world.clone(), injection.content_hash)
            .unwrap();
    assert_eq!(sim.compute_state_hash(), restored.compute_state_hash());
}

#[test]
fn injection_is_deterministic() {
    let a = inject_map(&synthetic_map()).unwrap();
    let b = inject_map(&synthetic_map()).unwrap();
    assert_eq!(a.content_hash, b.content_hash);
    assert_eq!(a.spawn_commands, b.spawn_commands);
}

#[test]
fn invalid_heightfield_is_rejected() {
    let mut map = synthetic_map();
    map.heightfield.heights.truncate(2);
    assert!(inject_map(&map).is_err());
}

#[test]
fn echo_isles_header_drives_cell_size_and_origin() {
    let injection = inject_map(&echo_isles_shape_map()).unwrap();
    assert_eq!(injection.world.width(), 4);
    assert_eq!(injection.world.height(), 4);
    // `StaticWorld` 与帧 0 命令 / 相机 / 地形同用玩法世界尺度（导出值 /64）。
    assert_eq!(
        injection.world.cell_size(),
        SimFixed::from_raw(freeze_f64(128.0).unwrap().raw() / 64)
    );
    assert_eq!(
        injection.world.origin().0,
        SimFixed::from_raw(freeze_f64(-8192.0).unwrap().raw() / 64)
    );
    assert_eq!(
        injection.world.origin().1,
        SimFixed::from_raw(freeze_f64(-6144.0).unwrap().raw() / 64)
    );
    assert_eq!(injection.spawn_commands.len(), 1);

    let mut sim = create_match(&injection, 7);
    sim.step();
    let view = sim.read_view();
    assert_eq!(view.entities.len(), 1);
    // 单位世界坐标原样冻结；(x - origin)/cell_size = 256/128 = 2 → 格 (2,2)。
    let cell = injection.world.world_to_cell(
        SimFixed::from_raw(view.entities[0].x),
        SimFixed::from_raw(view.entities[0].y),
    );
    assert_eq!(cell, GridCell::new(2, 2));
}

#[test]
fn injected_world_movement_is_deterministic() {
    let injection = inject_map(&echo_isles_shape_map()).unwrap();
    let mut a = create_match(&injection, 7);
    let mut b = create_match(&injection, 7);
    // 目标为格 (3,3) 中心：origin + (3*128+64, 3*128+64)。
    let command = Command::new(
        Frame::new(1),
        1,
        2,
        CommandKind::Move {
            entity: EntityId::new(1).unwrap(),
            x: freeze_f64(-7744.0).unwrap(),
            y: freeze_f64(-5696.0).unwrap(),
            group: 0,
            append: false,
        },
    );
    a.submit_command(command).unwrap();
    b.submit_command(command).unwrap();
    // 第 0 帧执行出生，之后才可取到单位视图。
    a.step();
    b.step();
    let before = a.read_view().entities[0].x;
    for frame in 0..30 {
        a.step();
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "frame {frame} diverged on the injected world"
        );
    }
    let after = a.read_view();
    assert_eq!(after, b.read_view());
    assert_ne!(
        after.entities[0].x, before,
        "unit must actually move on the injected world"
    );
}

#[test]
fn non_positive_tile_size_is_rejected() {
    let mut map = synthetic_map();
    map.heightfield.tile_size = Some(0.0);
    assert!(matches!(
        inject_map(&map),
        Err(w3_app::InjectError::InvalidCellSize)
    ));
}

#[test]
fn slk_definitions_are_injected_and_settle_in_a_real_match() {
    use w3_app::{combine_content_hash, definition_id, inject_map_with_definitions};
    use w3_content::{DefinitionTables, SlkTable, from_slk_tables};
    use w3_core::{GameplayCommand, GameplayCommandKind};

    // 合成 SLK 表（不含任何真实导出数据）。
    let units: SlkTable = serde_yml::from_str(
        r#"{
            "columns": 2, "rows": 1, "headers": ["unitID", "hitPoints"],
            "recordCount": 1,
            "records": [{"unitID": "H001", "hitPoints": 100, "manaPoints": 20}]
        }"#,
    )
    .unwrap();
    let abilities: SlkTable = serde_yml::from_str(
        r#"{
            "columns": 3, "rows": 1, "headers": ["abilityID", "manaCost", "cooldown"],
            "recordCount": 1,
            "records": [{"abilityID": "A001", "manaCost": 5, "cooldown": 2}]
        }"#,
    )
    .unwrap();
    let content_defs = from_slk_tables(&DefinitionTables {
        units: Some(&units),
        abilities: Some(&abilities),
        destructibles: None,
        ..Default::default()
    })
    .unwrap();

    let injection = inject_map_with_definitions(&synthetic_map(), &content_defs).unwrap();
    let expected = combine_content_hash(
        injection.world.identity(),
        injection.definitions.content_hash(),
    );
    assert_eq!(injection.content_hash, expected);
    assert_eq!(injection.definitions.units().len(), 1);
    assert_eq!(injection.definitions.abilities().len(), 1);

    let mut sim = create_match(&injection, 7);
    sim.step(); // 第 0 帧出生。
    let before = sim.capture_snapshot();
    // 冻结定义的内容哈希进入快照头，且定义确实来自 SLK 转换。
    assert_eq!(before.defs_hash, injection.definitions.content_hash());
    assert_eq!(before.defs.abilities().len(), 1);
    assert_eq!(sim.definitions().content_hash(), before.defs_hash);

    // 注入的技能在真实对局中可结算：施法后目标生命下降。
    let ability = definition_id("A001");
    let cast = GameplayCommand::new(
        Frame::new(1),
        1,
        1,
        GameplayCommandKind::Cast {
            caster: EntityId::new(1).unwrap(),
            ability,
            target: EntityId::new(2).unwrap(),
        },
    );
    sim.submit_gameplay_command(cast).unwrap();
    sim.step(); // 第 1 帧执行施法。
    let after = sim.capture_snapshot();
    let target = after.positions.iter().find(|p| p.entity == 2).unwrap();
    assert!(target.hp < 100, "injected ability must settle damage");

    // 快照往返：内容身份同时锚定地图与定义，恢复逐帧哈希一致。
    let mut restored =
        RtsMatch::restore_snapshot(after, injection.world.clone(), injection.content_hash).unwrap();
    assert_eq!(sim.compute_state_hash(), restored.compute_state_hash());
    sim.step();
    restored.step();
    assert_eq!(sim.compute_state_hash(), restored.compute_state_hash());

    // 换一套内容定义（内容哈希变化）必须被恢复拒绝。
    let other_defs = from_slk_tables(&DefinitionTables {
        units: Some(&units),
        destructibles: None,
        ..Default::default()
    })
    .unwrap();
    let other_injection = inject_map_with_definitions(&synthetic_map(), &other_defs).unwrap();
    assert_ne!(other_injection.content_hash, injection.content_hash);
    let mismatched = sim.capture_snapshot();
    assert!(
        RtsMatch::restore_snapshot(
            mismatched,
            injection.world.clone(),
            other_injection.content_hash,
        )
        .is_err()
    );
}

// ---------------------------------------------------------------------------
// 步骤 B：真实列名（合成值）逐字段传递 + 内容哈希敏感性
// ---------------------------------------------------------------------------

/// 合成 SLK 表用**真实导出列名**，但所有值都是合成整数，不含任何导出真值。
/// 经 `load_table` 真实入口读入（写 OS 临时目录，不写仓库）。
fn write_temp_table(name: &str, json: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("w3_app_step_b_{name}.yaml"));
    std::fs::write(&path, json.as_bytes()).expect("write synthetic temp table");
    path
}

#[test]
fn real_unit_columns_flow_load_table_to_core_definitions() {
    use w3_app::{definition_id, freeze_definitions};
    use w3_content::{DefinitionTables, load_table};

    let balance = write_temp_table(
        "unit_balance",
        r#"{"recordCount":1,"records":[
            {"unitBalanceID":"U001","HP":420,"realM":150,"spd":2.5,"goldcost":135,
             "bldtm":20,"fused":3,"regenHP":0.25}
        ]}"#,
    );
    let weapons = write_temp_table(
        "unit_weapons",
        r#"{"recordCount":1,"records":[
            {"unitWeapID":"U001","avgdmg1":18.5,"rangeN1":4,"dice1":2,"sides1":6,
             "cool1":1.5,"acquire":6}
        ]}"#,
    );
    let data = write_temp_table(
        "unit_data",
        r#"{"recordCount":1,"records":[{"unitID":"U001","race":"synthetic"}]}"#,
    );
    let abils = write_temp_table(
        "unit_abilities",
        r#"{"recordCount":1,"records":[{"unitAbilID":"U001","abilList":"S001 S002"}]}"#,
    );
    let balance_table = load_table(&balance).unwrap();
    let weapons_table = load_table(&weapons).unwrap();
    let data_table = load_table(&data).unwrap();
    let abils_table = load_table(&abils).unwrap();
    for path in [&balance, &weapons, &data, &abils] {
        let _ = std::fs::remove_file(path);
    }

    let content = w3_content::from_slk_tables(&DefinitionTables {
        unit_data: Some(&data_table),
        unit_balance: Some(&balance_table),
        unit_weapons: Some(&weapons_table),
        unit_abilities: Some(&abils_table),
        destructibles: None,
        ..Default::default()
    })
    .unwrap();
    let content_hash_a = content.content_hash();
    let core = freeze_definitions(&content).unwrap();
    let core_hash_a = core.content_hash();
    let id = definition_id("U001");
    let unit = core.units().get(&id).unwrap();

    // 逐字段：内容层定点 / 整数 → 内核冻结字段（全整数，无 f64）。
    assert_eq!(unit.hp, 420);
    assert_eq!(unit.mana, 150);
    assert_eq!(unit.speed_raw, 5 * 65536 / 2);
    assert_eq!(unit.damage, 19); // fixed_to_int(round(18.5)) = 19
    assert_eq!(unit.range_raw, 4 * 65536);
    assert_eq!(unit.supply, 3);
    assert_eq!(unit.train_frames, 20);

    // 内容哈希随注入值变化（内容层与内核层都应改变）。
    let mut changed = content.clone();
    changed.units[0].max_hp = 421;
    changed.units[0].avg_damage += 65536;
    assert_ne!(changed.content_hash(), content_hash_a);
    assert_ne!(
        freeze_definitions(&changed).unwrap().content_hash(),
        core_hash_a
    );
}

#[test]
fn real_ability_item_upgrade_columns_flow_to_core_definitions() {
    use w3_app::{definition_id, freeze_definitions};
    use w3_content::{DefinitionTables, SlkTable};

    let ability_data: SlkTable = serde_yml::from_str(
        r#"{"recordCount":1,"records":[
            {"alias":"A001","code":"X000","hero":1,"levels":3,"Cost1":25,"Cool1":1.5,
             "Cast1":0.5,"Dur1":2,"DataA1":40,"DataB1":7}
        ]}"#,
    )
    .unwrap();
    let item_data: SlkTable = serde_yml::from_str(
        r#"{"recordCount":1,"records":[
            {"itemID":"I001","class":"permanent","Level":2,"uses":3,"goldcost":175,
             "HP":12,"sellable":1,"perishable":0}
        ]}"#,
    )
    .unwrap();
    let upgrade_data: SlkTable = serde_yml::from_str(
        r#"{"recordCount":1,"records":[
            {"upgradeid":"G001","maxlevel":3,"goldbase":100,"timebase":30,
             "base1":5,"mod1":2}
        ]}"#,
    )
    .unwrap();
    let content = w3_content::from_slk_tables(&DefinitionTables {
        ability_data: Some(&ability_data),
        item_data: Some(&item_data),
        upgrade_data: Some(&upgrade_data),
        destructibles: None,
        ..Default::default()
    })
    .unwrap();
    let core = freeze_definitions(&content).unwrap();

    let ability = core.abilities().get(&definition_id("A001")).unwrap();
    assert_eq!(ability.mana_cost, 25);
    assert_eq!(ability.cooldown_frames, 2); // round(1.5)
    assert_eq!(ability.cast_frames, 1); // round(0.5) = 1（half away from zero）
    assert_eq!(ability.effects.len(), 2);
    assert_eq!(ability.effects[0].amount, 40);
    assert_eq!(ability.effects[1].amount, 7);
    assert_eq!(ability.effects[0].duration_frames, 2);

    let item = core.items().get(&definition_id("I001")).unwrap();
    assert_eq!(item.hp_mod, 12);
    assert_eq!(item.damage_mod, 0);

    let upgrade = core.upgrades().get(&definition_id("G001")).unwrap();
    assert_eq!(upgrade.damage_mod, 5);
    assert_eq!(upgrade.hp_mod, 2);
    assert_eq!(upgrade.research_frames, 30);
}

/// 本机导出目录存在时的只读冒烟：路径由运行时环境变量 `W3_SLK_EXPORT_DIR`
/// 给出（来自 gitignored 本机路径，绝不入库）。未提供时如实跳过、不假装执行。
/// 断言只检查聚合性质，绝不打印任何导出真值 / 具体条目。
#[test]
fn local_export_dir_loads_read_only_when_present() {
    let Ok(dir) = std::env::var("W3_SLK_EXPORT_DIR") else {
        return;
    };
    let path = std::path::Path::new(&dir);
    if !path.exists() {
        return;
    }
    // 块三十八：本机导出包若缺必需表，加载显式报错；可选冒烟如实跳过、
    // 不假装执行、也不把报错误判为成功。
    let defs = match w3_app::load_export_definitions(path) {
        Ok(defs) => defs,
        Err(error) if error.contains("missing required export table") => return,
        Err(error) => panic!("read-only export load failed: {error}"),
    };
    let core = w3_app::freeze_definitions(&defs).expect("freeze must succeed");
    // 只校验链路可用、哈希非零、且真值确实进入内核定义（不输出任何导出数值）。
    assert_ne!(defs.content_hash(), 0);
    assert_ne!(core.content_hash(), 0);
    assert!(!defs.units.is_empty());
    // 至少部分单位带非默认生命 / 伤害 / 速度，证明真实列值参与了冻结，
    // 而不是全部取 0 默认（不打印具体值）。
    let non_default_units = core
        .units()
        .values()
        .filter(|unit| unit.hp > 0 || unit.damage > 0 || unit.speed_raw > 0)
        .count();
    assert!(
        non_default_units > 0,
        "reason=real_slk_values_reach_core_definitions"
    );
    let non_default_abilities = core
        .abilities()
        .values()
        .filter(|ability| ability.mana_cost > 0 || !ability.effects.is_empty())
        .count();
    assert!(
        non_default_abilities > 0,
        "reason=real_ability_values_reach_core_definitions"
    );
}

// ---------------------------------------------------------------------------
// p26 / 任务 2.5 注入衔接：静态摆放登记段（合成 fixture、零资产）
// ---------------------------------------------------------------------------

/// 合成 SLK 单位表：真实导出列名 + 合成整数值，不含任何导出真值。
fn unit_definitions(rows: &[(&str, i64)]) -> w3_content::FrozenDefinitions {
    let records: Vec<String> = rows
        .iter()
        .map(|(id, hp)| format!("{{\"unitID\":\"{id}\",\"HP\":{hp},\"realM\":20}}"))
        .collect();
    let table: SlkTable = serde_yml::from_str(&format!(
        "{{\"recordCount\":{},\"records\":[{}]}}",
        rows.len(),
        records.join(",")
    ))
    .unwrap();
    from_slk_tables(&DefinitionTables {
        units: Some(&table),
        destructibles: None,
        ..Default::default()
    })
    .unwrap()
}

/// 合成摆放：`(typeId, x, y, owner)`，与 `synthetic_map` 共用高度场。
fn placements_map(rows: &[(&str, f64, f64, i64)]) -> ParsedMap {
    let records: Vec<String> = rows
        .iter()
        .map(|(id, x, y, owner)| {
            format!(
                "{{\"typeId\":\"{id}\",\"position\":{{\"x\":{x},\"y\":{y},\"z\":0.0}},\"owner\":{owner}}}"
            )
        })
        .collect();
    let units: UnitsFile = serde_yml::from_str(&format!(
        "{{\"count\":{},\"units\":[{}]}}",
        rows.len(),
        records.join(",")
    ))
    .unwrap();
    let mut map = synthetic_map();
    map.units = units.units;
    map
}

fn placement_fixture() -> (ParsedMap, w3_content::FrozenDefinitions) {
    (
        placements_map(&[
            ("AAAA", 1.0, 1.0, 1),
            ("BBBB", 2.5, 0.5, 2),
            ("sloc", 0.5, 0.5, 0),
        ]),
        unit_definitions(&[("AAAA", 100), ("BBBB", 120)]),
    )
}

/// 登记段是纯整数：DefId 复用 `definition_id`、格坐标经 `world_to_cell`、
/// owner 与 `owner_to_player` 同源、索引按 `map.units` 稳定枚举顺序。
#[test]
fn static_placements_are_registered_as_pure_integers() {
    let (map, defs) = placement_fixture();
    let injection = inject_map_with_definitions(&map, &defs).unwrap();
    let table = injection.definitions.static_placements();
    assert_eq!(table.len(), 2, "reason=two_derived_placements");
    let first = table.get(&0).expect("reason=index_0_registered");
    assert_eq!(first.def_id, definition_id("AAAA"));
    assert_eq!(first.owner, 1);
    let cell = injection.world.world_to_cell(
        SimFixed::from_raw(freeze_f64(1.0).unwrap().raw() / 64),
        SimFixed::from_raw(freeze_f64(1.0).unwrap().raw() / 64),
    );
    assert_eq!((first.cell_x, first.cell_y), (cell.x, cell.y));
    let second = table.get(&1).expect("reason=index_1_registered");
    assert_eq!(second.def_id, definition_id("BBBB"));
    assert_eq!(second.owner, 2);
    let cell = injection.world.world_to_cell(
        SimFixed::from_raw(freeze_f64(2.5).unwrap().raw() / 64),
        SimFixed::from_raw(freeze_f64(0.5).unwrap().raw() / 64),
    );
    assert_eq!((second.cell_x, second.cell_y), (cell.x, cell.y));
    assert!(!table.contains_key(&2), "reason=start_location_is_metadata");
    assert!(
        injection.spawn_commands.is_empty(),
        "reason=no_double_spawn_source"
    );
    assert_eq!(
        injection.content_hash,
        combine_content_hash(
            injection.world.identity(),
            injection.definitions.content_hash()
        ),
        "reason=same_source_content_identity"
    );
    assert_ne!(
        injection.definitions.content_hash(),
        freeze_definitions(&defs).unwrap().content_hash(),
        "reason=registration_changes_defs_hash"
    );
}

/// 内核创建时派生静态摆放，本地夹具不再提交 `Spawn`：实体数不翻倍，
/// 派生坐标是格中心、v19 快照头绑定登记后的 `defs_hash` 且可恢复。
#[test]
fn static_placement_derivation_replaces_spawn_commands() {
    let (map, defs) = placement_fixture();
    let injection = inject_map_with_definitions(&map, &defs).unwrap();
    let mut sim = create_match(&injection, 7);
    assert_eq!(
        sim.static_placement_state().entity_ids,
        vec![1, 2],
        "reason=stable_derivation_order"
    );
    let view = sim.read_view();
    assert_eq!(view.entities.len(), 2, "reason=no_double_creation");
    let center = injection.world.cell_center(GridCell::new(1, 1));
    assert_eq!(view.entities[0].x, center.0.raw());
    assert_eq!(view.entities[0].y, center.1.raw());
    sim.step();
    assert_eq!(sim.read_view().entities.len(), 2, "reason=no_late_spawns");
    let snapshot = sim.capture_snapshot();
    assert_eq!(snapshot.version, SNAPSHOT_VERSION, "reason=snapshot_v25");
    assert_eq!(
        snapshot.defs_hash,
        injection.definitions.content_hash(),
        "reason=defs_hash_is_same_source_identity"
    );
    assert_eq!(snapshot.defs.static_placements().len(), 2);
    let restored =
        RtsMatch::restore_snapshot(snapshot, injection.world.clone(), injection.content_hash)
            .expect("reason=restore_valid");
    assert_eq!(sim.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(sim.first_difference(&restored), None);
}

/// 两端同一份导出数据得到同一登记段与内容身份；改任一摆放坐标即改变
/// `defs_hash` / `content_hash`（Ready 摘要绑定项不变）。
#[test]
fn static_placement_identity_is_same_source_and_coordinate_sensitive() {
    let (map, defs) = placement_fixture();
    let a = inject_map_with_definitions(&map, &defs).unwrap();
    let b = inject_map_with_definitions(&map, &defs).unwrap();
    assert_eq!(a.content_hash, b.content_hash);
    assert_eq!(
        a.definitions.static_placements(),
        b.definitions.static_placements()
    );
    let mut moved = map.clone();
    moved.units[1].position.y = 3.5;
    let c = inject_map_with_definitions(&moved, &defs).unwrap();
    assert_ne!(c.definitions.content_hash(), a.definitions.content_hash());
    assert_ne!(c.content_hash, a.content_hash);
}

/// 已有可解析摆放时，缺冻结单位定义 MUST 显式失败，不静默登记 `DefId=0`。
#[test]
fn static_placement_unknown_def_fails_explicitly() {
    let (_, defs) = placement_fixture();
    let map = placements_map(&[("AAAA", 1.0, 1.0, 1), ("ZZZZ", 2.0, 2.0, 2)]);
    let error = inject_map_with_definitions(&map, &defs)
        .err()
        .expect("reason=unknown_def_must_fail");
    assert_eq!(
        error,
        InjectError::StaticPlacementUnknownDef {
            index: 1,
            def_id: definition_id("ZZZZ"),
        }
    );
}

/// 冻结单位定义生命非正时显式失败（内核派生会以结构化原因 panic）。
#[test]
fn static_placement_invalid_hp_fails_explicitly() {
    let map = placements_map(&[("AAAA", 1.0, 1.0, 1), ("BBBB", 2.0, 2.0, 2)]);
    let defs = unit_definitions(&[("AAAA", 100), ("BBBB", 0)]);
    let error = inject_map_with_definitions(&map, &defs)
        .err()
        .expect("reason=invalid_hp_must_fail");
    assert_eq!(
        error,
        InjectError::StaticPlacementInvalidHp {
            index: 1,
            def_id: definition_id("BBBB"),
            hp: 0,
        }
    );
}

/// 无本机定义覆盖时登记段为空：既有 `Spawn` 批与本地夹具逐字节不变。
#[test]
fn empty_definitions_keep_legacy_spawn_path() {
    let defs = from_slk_tables(&DefinitionTables::default()).unwrap();
    let injection = inject_map_with_definitions(&synthetic_map(), &defs).unwrap();
    assert!(injection.definitions.static_placements().is_empty());
    assert_eq!(injection.spawn_commands.len(), 2);
    let mut sim = create_match(&injection, 7);
    sim.step();
    assert_eq!(sim.read_view().entities.len(), 2, "reason=legacy_spawns");
}

/// 元数据合并层：可选加载 `Units/UnitMetaData.yaml` 并解析字段 ID 映射。
#[test]
fn unit_metadata_is_optional_and_resolves_field_ids() {
    let dir = std::env::temp_dir().join(format!("w3_unit_metadata_{}", std::process::id()));
    let units = dir.join("Units");
    std::fs::create_dir_all(&units).unwrap();
    // 缺表中性。
    assert!(w3_app::load_unit_metadata(&dir).unwrap().is_none());
    let path = units.join("UnitMetaData.yaml");
    std::fs::write(
        &path,
        "source: \"Units/UnitMetaData.slk\"\ncolumns: 0\nrows: 1\nheaders: []\nrecordCount: 1\nrecords:\n  - \"ID\": \"ureq\"\n    \"field\": \"Requires\"\n    \"slk\": \"Profile\"\n",
    )
    .unwrap();
    let meta = w3_app::load_unit_metadata(&dir)
        .unwrap()
        .expect("reason=metadata_present");
    assert_eq!(meta.field("ureq"), Some("Requires"));
    assert!(meta.requirement_fields().is_empty());
    // 非法表显式报错，不静默降级。
    std::fs::write(
        &path,
        "recordCount: 1\nrecords:\n  - \"field\": \"Requires\"\n",
    )
    .unwrap();
    assert!(
        w3_app::load_unit_metadata(&dir).is_err(),
        "reason=bad_metadata_must_fail"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
