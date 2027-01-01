//! B1 装配层真实注入链回归：分类词 → 冻结类别 → 中立静态摆放 → 权威单位态。
//!
//! 全部为**真实导出列名 + 合成整数值**的夹具，不含任何本机导出真值 /
//! 资产（ADR 0001 / 0004）。覆盖四项：`load_export_definitions` 可选表接线、
//! 注入态身份变化、缺表 / 空类别表的中性回落、形态①反向验证（缺陷态在
//! 断言族上验红 + 元断言防退化）。

use std::collections::BTreeSet;

use w3_app::{
    Injection, combine_content_hash, create_match, definition_id, freeze_definitions, freeze_f64,
    inject_map_with_definitions,
};
use w3_content::{
    DefinitionTables, DoodadsFile, FrozenDefinitions as ContentDefinitions, ParsedMap, SlkTable,
    TerrainHeightfield, UnitsFile, from_slk_tables,
};
use w3_core::SimFixed;

/// 合成夹具 ID / 数值（非导出真值）；类别一律由 `targType` 分类词驱动，
/// 不按 fourcc / 名字白名单判定（R1.2 / R1.5）。
const UNIT_ID: &str = "AAAA";
const TREE_ID: &str = "LTlt";
const TREE_HP: i64 = 50;
const TREE_X: f64 = 2.0;
const TREE_Y: f64 = 1.5;
const NEUTRAL_PASSIVE_OWNER: u8 = 15;

/// 合成高度场 / 单位 / 装饰物，与 `inject_test.rs` 的 `synthetic_map` 同形状。
fn fixture_map(doodads: &[(&str, f64, f64)]) -> ParsedMap {
    let heightfield: TerrainHeightfield = serde_yml::from_str(
        r#"{
            "tilepointWidth": 3, "tilepointHeight": 3,
            "mapWidth": 2, "mapHeight": 2,
            "tileSize": 1, "centerOffset": {"x": 0, "y": 0},
            "heights": [0,0,0,0,1,1,0,0,0]
        }"#,
    )
    .unwrap();
    let units: UnitsFile = serde_yml::from_str(&format!(
        r#"{{"count":1,"units":[{{"typeId":"{UNIT_ID}","position":{{"x":1.0,"y":1.0,"z":0.0}},"owner":1}}]}}"#
    ))
    .unwrap();
    let records: Vec<String> = doodads
        .iter()
        .map(|(id, x, y)| {
            format!("{{\"id\":\"{id}\",\"position\":{{\"x\":{x},\"y\":{y},\"z\":0.0}}}}")
        })
        .collect();
    let file: DoodadsFile = serde_yml::from_str(&format!(
        "{{\"count\":{},\"doodads\":[{}]}}",
        doodads.len(),
        records.join(",")
    ))
    .unwrap();
    ParsedMap {
        heightfield,
        units: units.units,
        doodads: file.doodads,
    }
}

/// 合成 `Units/DestructableData.yaml` 形状表：真实列名 + 合成值。
fn destructible_table(rows: &[(&str, &str, i64, i64)]) -> SlkTable {
    let records: Vec<String> = rows
        .iter()
        .map(|(id, targ_type, hp, lumber_rep)| {
            format!(
                "{{\"DestructableID\":\"{id}\",\"targType\":\"{targ_type}\",\"HP\":{hp},\"lumberRep\":{lumber_rep}}}"
            )
        })
        .collect();
    serde_yml::from_str(&format!(
        r#"{{"columns":4,"rows":{},"headers":["DestructableID","targType","HP","lumberRep"],
             "recordCount":{},"records":[{}]}}"#,
        rows.len(),
        rows.len(),
        records.join(",")
    ))
    .unwrap()
}

/// 经 `from_slk_tables` 真实入口构造内容层冻结定义；`None` 模拟缺表。
fn content_definitions(destructibles: Option<&SlkTable>) -> ContentDefinitions {
    let units: SlkTable = serde_yml::from_str(&format!(
        r#"{{"recordCount":1,"records":[{{"unitID":"{UNIT_ID}","HP":100,"realM":20}}]}}"#
    ))
    .unwrap();
    from_slk_tables(&DefinitionTables {
        units: Some(&units),
        destructibles,
        ..Default::default()
    })
    .unwrap()
}

/// 类别表夹具：一行 `tree` 分类词 + 一行非树木分类词，验证分类词筛选。
fn tree_table() -> SlkTable {
    destructible_table(&[(TREE_ID, "tree", TREE_HP, 10), ("Zzzz", "rock", 80, 0)])
}

/// 注入态落地断言族：类别集合、单位定义、静态摆放、内容身份、权威单位态。
/// 缺陷态构造后 MUST 在本断言族上验红（形态①反向验证的 A-B 对照）。
fn assert_lumber_chain(injection: &Injection, map: &ParsedMap, tree_id: &str, hp: i64) {
    let def_id = definition_id(tree_id);
    assert_eq!(
        injection.definitions.lumber_resources(),
        &BTreeSet::from([def_id]),
        "reason=classification_word_only"
    );
    let unit = injection
        .definitions
        .units()
        .get(&def_id)
        .expect("reason=tree_unit_def_injected");
    assert_eq!(unit.hp, hp, "reason=hp_from_export_column");
    assert_eq!(unit.speed_raw, 0, "reason=resource_is_immovable");

    // doodads 段索引 = map.units.len() + position，中立被动席位、整数格。
    let index = map.units.len() as u32;
    let placement = injection
        .definitions
        .static_placements()
        .get(&index)
        .expect("reason=doodad_placement_in_same_registration_table");
    assert_eq!(placement.def_id, def_id);
    assert_eq!(placement.owner, NEUTRAL_PASSIVE_OWNER);
    let doodad = &map.doodads[0];
    let cell = injection.world.world_to_cell(
        SimFixed::from_raw(freeze_f64(doodad.position.x).unwrap().raw() / 64),
        SimFixed::from_raw(freeze_f64(doodad.position.y).unwrap().raw() / 64),
    );
    assert_eq!((placement.cell_x, placement.cell_y), (cell.x, cell.y));
    assert_eq!(
        injection.definitions.static_placements().len(),
        map.units.len() + 1
    );

    // 同源注入身份：`0xA3` 尾段与登记段都进 `defs_hash` / `content_hash`。
    assert_eq!(
        injection.content_hash,
        combine_content_hash(
            injection.world.identity(),
            injection.definitions.content_hash()
        )
    );
    let sim = create_match(injection, 7);
    assert!(sim.definitions().is_lumber_resource(def_id));
    let snapshot = sim.capture_snapshot();
    assert_eq!(snapshot.defs_hash, injection.definitions.content_hash());
    let tree = snapshot
        .positions
        .iter()
        .find(|position| position.def_id == def_id)
        .expect("reason=authoritative_tree_entity_derived");
    assert!(sim.definitions().is_lumber_resource(tree.def_id));
    assert_eq!(tree.speed, 0, "reason=authoritative_speed_is_zero");
    assert_eq!(tree.hp, hp);
    assert_eq!(tree.owner, NEUTRAL_PASSIVE_OWNER);
}

/// 真实注入链：分类表 → 冻结类别 → doodads 中立摆放 → 权威单位表。
#[test]
fn lumber_category_injection_reaches_real_match() {
    let map = fixture_map(&[(TREE_ID, TREE_X, TREE_Y), ("Zzzz", 0.5, 0.5)]);
    let table = tree_table();
    let defs = content_definitions(Some(&table));
    let injection = inject_map_with_definitions(&map, &defs).unwrap();
    assert_lumber_chain(&injection, &map, TREE_ID, TREE_HP);
    // 非树木分类词的行 / doodad 不进类别表与登记段。
    assert!(
        !injection
            .definitions
            .is_lumber_resource(definition_id("Zzzz"))
    );
    assert!(
        !injection
            .definitions
            .units()
            .contains_key(&definition_id("Zzzz"))
    );
    assert!(
        injection.spawn_commands.is_empty(),
        "reason=no_double_spawn"
    );
}

/// 类别表变化即改变 `defs_hash` / `content_hash`（同源注入身份）；分类词
/// 改成非 tree 时类别集合为空、身份回落到未接线基线。
#[test]
fn category_table_changes_same_source_identity() {
    let map = fixture_map(&[(TREE_ID, TREE_X, TREE_Y)]);
    let neutral = content_definitions(None);
    let baseline = inject_map_with_definitions(&map, &neutral).unwrap();
    let table = tree_table();
    let defs = content_definitions(Some(&table));
    let injection = inject_map_with_definitions(&map, &defs).unwrap();
    assert_ne!(
        injection.definitions.content_hash(),
        baseline.definitions.content_hash(),
        "reason=0xA3_tail_changes_defs_hash"
    );
    assert_ne!(injection.content_hash, baseline.content_hash);
    // `with_lumber_resources` 在 builder 链末尾、组合内容身份之前完成。
    assert_eq!(
        injection.definitions.content_hash(),
        freeze_definitions(&defs)
            .unwrap()
            .with_static_placements(injection.definitions.static_placements().clone())
            .content_hash()
    );
    let rock = destructible_table(&[(TREE_ID, "rock", TREE_HP, 10)]);
    let other = inject_map_with_definitions(&map, &content_definitions(Some(&rock))).unwrap();
    assert!(other.definitions.lumber_resources().is_empty());
    assert_eq!(other.content_hash, baseline.content_hash);
    assert_eq!(
        other.definitions.content_hash(),
        baseline.definitions.content_hash()
    );
    // HP 真值变化同样进定义哈希（不冻结编译期真值）。
    let changed = destructible_table(&[(TREE_ID, "tree", TREE_HP + 1, 10)]);
    let changed_injection =
        inject_map_with_definitions(&map, &content_definitions(Some(&changed))).unwrap();
    assert_ne!(
        changed_injection.definitions.content_hash(),
        injection.definitions.content_hash()
    );
}

/// 缺表 / 空类别表显式中性：`lumber_resources` 为空、登记段只有 `map.units`
/// 段、`content_hash` 与「未接线（同地图去掉 doodads）」逐字节一致。
#[test]
fn missing_and_empty_category_tables_are_byte_identical_neutral() {
    let map = fixture_map(&[(TREE_ID, TREE_X, TREE_Y), ("Zzzz", 0.5, 0.5)]);
    let mut no_doodads = map.clone();
    no_doodads.doodads.clear();
    let neutral_defs = content_definitions(None);
    let baseline = inject_map_with_definitions(&no_doodads, &neutral_defs).unwrap();
    let injection = inject_map_with_definitions(&map, &neutral_defs).unwrap();
    assert!(injection.definitions.lumber_resources().is_empty());
    assert_eq!(
        injection.definitions.static_placements().len(),
        map.units.len()
    );
    assert_eq!(injection.content_hash, baseline.content_hash);
    assert_eq!(
        injection.definitions.content_hash(),
        baseline.definitions.content_hash()
    );
    assert_eq!(
        injection.definitions.static_placements(),
        baseline.definitions.static_placements()
    );
    // 空 `0xA3` 段不追加字节：显式调用空 builder 哈希逐字节不变。
    let core = freeze_definitions(&neutral_defs).unwrap();
    assert_eq!(
        core.content_hash(),
        core.clone()
            .with_lumber_resources(BTreeSet::new())
            .content_hash()
    );
    // 类别表存在但无 tree 分类词：同样逐字节中性回落。
    let rock = destructible_table(&[(TREE_ID, "rock", TREE_HP, 10)]);
    let empty = inject_map_with_definitions(&map, &content_definitions(Some(&rock))).unwrap();
    assert!(empty.definitions.lumber_resources().is_empty());
    assert_eq!(empty.content_hash, baseline.content_hash);
    assert_eq!(empty.definitions.static_placements().len(), map.units.len());
}

/// 分类词而非 ID 白名单：把 `tree` 分类词挂到另一个 ID 上，该 ID 即成为
/// 资源点并被 doodads 段登记；原 ID 不因名字被认作树木。
#[test]
fn classification_word_not_id_whitelist_drives_category() {
    let other = "QTre";
    let table = destructible_table(&[(other, "tree", 55, 7)]);
    let defs = content_definitions(Some(&table));
    let core = freeze_definitions(&defs).unwrap();
    assert!(core.is_lumber_resource(definition_id(other)));
    assert!(!core.is_lumber_resource(definition_id(TREE_ID)));
    let map = fixture_map(&[(other, TREE_X, TREE_Y)]);
    let injection = inject_map_with_definitions(&map, &defs).unwrap();
    assert_lumber_chain(&injection, &map, other, 55);
}

/// 形态①反向验证：缺陷态（分类词写成非 tree，等价「漏调
/// `with_lumber_resources`」的空类别表）MUST 在同一断言族上验红；
/// 元断言证明缺陷态确为显式中性，不是靠别处巧合让断言失败。
#[test]
fn defect_state_fails_lumber_chain_assertions() {
    let map = fixture_map(&[(TREE_ID, TREE_X, TREE_Y)]);
    let table = tree_table();
    let defs = content_definitions(Some(&table));
    let good = inject_map_with_definitions(&map, &defs).unwrap();
    assert_lumber_chain(&good, &map, TREE_ID, TREE_HP);

    let mut defect_defs = defs.clone();
    defect_defs
        .destructibles
        .iter_mut()
        .find(|row| row.id == TREE_ID)
        .expect("reason=tree_row_in_fixture")
        .targ_type = "rock".to_string();
    let defect = inject_map_with_definitions(&map, &defect_defs).unwrap();
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        assert_lumber_chain(&defect, &map, TREE_ID, TREE_HP)
    }));
    assert!(
        outcome.is_err(),
        "reason=defect_state_must_fail_assertion_family"
    );
    assert!(defect.definitions.lumber_resources().is_empty());
    assert_eq!(
        defect.definitions.static_placements().len(),
        map.units.len()
    );
    assert!(
        !defect
            .definitions
            .units()
            .contains_key(&definition_id(TREE_ID))
    );
}

/// `load_export_definitions` 的可选表接线：16 张必需表就位时，缺
/// `Units/DestructableData.yaml` 不报错且类别为空；写入该表（真实导出
/// 列名 + 合成值、临时目录、不入库）后类别与冻结单位定义如实落地。
#[test]
fn load_export_definitions_optional_destructible_table_is_wired() {
    use std::fs;

    const REQUIRED: &[&str] = &[
        "Units/UnitData.yaml",
        "Units/UnitBalance.yaml",
        "Units/UnitWeapons.yaml",
        "Units/UnitAbilities.yaml",
        "Units/AbilityData.yaml",
        "Units/ItemData.yaml",
        "Units/UpgradeData.yaml",
        "Units/AbilityBuffData.yaml",
        "Misc/MechanismValues.yaml",
        "Misc/UnitRoles.yaml",
        "Misc/ShopShelves.yaml",
        "Misc/UnitCombatTypes.yaml",
    ];
    let dir = std::env::temp_dir().join(format!("w3_b1_destructibles_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("Units")).unwrap();
    fs::create_dir_all(dir.join("Misc")).unwrap();
    for &relative in REQUIRED {
        fs::write(dir.join(relative), b"{\"records\":[]}").unwrap();
    }
    let absent = w3_app::load_export_definitions(&dir).unwrap();
    assert!(absent.destructibles.is_empty());
    assert!(
        freeze_definitions(&absent)
            .unwrap()
            .lumber_resources()
            .is_empty()
    );

    fs::write(
        dir.join("Units/DestructableData.yaml"),
        r#"recordCount: 2
records:
  - "DestructableID": "LTlt"
    "targType": "tree"
    "HP": 50
    "lumberRep": 10
  - "DestructableID": "Zzzz"
    "targType": "rock"
    "HP": 80
    "lumberRep": 0
"#,
    )
    .unwrap();
    let present = w3_app::load_export_definitions(&dir).unwrap();
    assert_eq!(present.destructibles.len(), 2);
    let core = freeze_definitions(&present).unwrap();
    assert_eq!(
        core.lumber_resources(),
        &BTreeSet::from([definition_id(TREE_ID)])
    );
    let unit = core.units().get(&definition_id(TREE_ID)).unwrap();
    assert_eq!(unit.hp, TREE_HP);
    assert_eq!(unit.speed_raw, 0);
    fs::remove_dir_all(&dir).unwrap();
}
