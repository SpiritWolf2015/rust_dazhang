//! B2 真窗口生产入口回归：`freeze_classes` 显式承认采木资源点分类段。
//!
//! 夹具全部是**真实导出列名 / 目录形状 + 合成值**，不含任何本机导出真值
//! 或资产（ADR 0001 / 0004）。经 `inject_real_melee` 真实入口验证：有
//! `Units/DestructableData.yaml` 时分类段 ⊆ 冻结单位定义、两段恰好覆盖
//! `units()`；无类别表时逐字节回到旧 `units().len() == classified.len()`
//! 行为；并补形态①断言族反向验证、形态②相交反例与 env 门控真导出冒烟。

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use w3_app::{Injection, definition_id, real_melee::inject_real_melee};
use w3_content::{DoodadsFile, ParsedMap, TerrainHeightfield, UnitsFile};
use w3_core::{DefId, FactionSlot};

/// 合成树木资源点 ID（非导出真值）；类别由 `targType` 分类词驱动。
const TREE_ID: &str = "LTlt";
/// 合成 `UnitData.yaml` 的 `(unitID, race)` 行；分类域即本表主键集合。
const UNIT_ROWS: &[(&str, &str)] = &[
    ("htow", "human"),
    ("hpea", "human"),
    ("hfoo", "human"),
    ("ogre", "orc"),
    ("opeo", "orc"),
    ("unpl", "undead"),
    ("uaco", "undead"),
    ("ugho", "undead"),
    ("etol", "nightelf"),
    ("ewsp", "nightelf"),
    ("nfoo", "creeps"),
];
/// 12 张必需表中其余 8 张为空表即可经 `load_export_definitions` 真实入口。
const EMPTY_REQUIRED: &[&str] = &[
    "Units/UnitWeapons.yaml",
    "Units/ItemData.yaml",
    "Units/UpgradeData.yaml",
    "Units/AbilityBuffData.yaml",
    "Misc/MechanismValues.yaml",
    "Misc/UnitRoles.yaml",
    "Misc/ShopShelves.yaml",
    "Misc/UnitCombatTypes.yaml",
];
const EMPTY_TABLE: &str = "{\"records\":[]}";
/// 合成 `UnitBalance.yaml` 行：`isbldg` 是字符串分类列，`spd` 是定点真值列。
const BALANCE_ROWS: &str = r#"{"unitBalanceID":"htow","HP":1500,"spd":0,"isbldg":"1"},
{"unitBalanceID":"hpea","HP":220,"spd":2.5,"isbldg":"0"},
{"unitBalanceID":"hfoo","HP":420,"spd":2.5,"isbldg":"0"},
{"unitBalanceID":"ogre","HP":1500,"spd":0,"isbldg":"1"},
{"unitBalanceID":"opeo","HP":250,"spd":2.5,"isbldg":"0"},
{"unitBalanceID":"unpl","HP":1500,"spd":0,"isbldg":"1"},
{"unitBalanceID":"uaco","HP":230,"spd":2.5,"isbldg":"0"},
{"unitBalanceID":"ugho","HP":300,"spd":2.5,"isbldg":"0"},
{"unitBalanceID":"etol","HP":1500,"spd":2.5,"isbldg":"1"},
{"unitBalanceID":"ewsp","HP":200,"spd":2.5,"isbldg":"0"},
{"unitBalanceID":"nfoo","HP":300,"spd":2.5,"isbldg":"0"}"#;
/// 合成 `UnitAbilities.yaml` 行；`Aroo` 别名让 `etol` 成为可拔根建筑。
const ABILITY_ROWS: &str = r#"{"unitAbilID":"htow","abilList":"_"},
{"unitAbilID":"hpea","abilList":"_"},
{"unitAbilID":"hfoo","abilList":"Aatk"},
{"unitAbilID":"ogre","abilList":"_"},
{"unitAbilID":"opeo","abilList":"_"},
{"unitAbilID":"unpl","abilList":"_"},
{"unitAbilID":"uaco","abilList":"_"},
{"unitAbilID":"ugho","abilList":"_"},
{"unitAbilID":"etol","abilList":"Aroo"},
{"unitAbilID":"ewsp","abilList":"_"},
{"unitAbilID":"nfoo","abilList":"_"}"#;
const ABILITY_DATA: &str = r#"{"recordCount":2,"records":[
{"alias":"Aroo","code":"Aroo"},{"alias":"Aatk","code":"Aatk"}]}"#;
const DESTRUCTIBLES: &str = r#"{"recordCount":2,"records":[
{"DestructableID":"LTlt","targType":"tree","HP":50,"lumberRep":10},
{"DestructableID":"Zzzz","targType":"rock","HP":80,"lumberRep":0}]}"#;

/// 分类域的权威 `DefId` 集合，与 `UnitData.yaml` 夹具同源，防断言族退化。
fn classified_ids() -> BTreeSet<DefId> {
    UNIT_ROWS.iter().map(|(id, _)| definition_id(id)).collect()
}

fn unit_data(overlap: bool) -> String {
    let rows: Vec<String> = UNIT_ROWS
        .iter()
        .map(|(id, race)| format!(r#"{{"unitID":"{id}","race":"{race}"}}"#))
        .chain(overlap.then(|| format!(r#"{{"unitID":"{TREE_ID}","race":"human"}}"#)))
        .collect();
    format!(
        r#"{{"recordCount":{},"records":[{}]}}"#,
        rows.len(),
        rows.join(",")
    )
}

fn unit_balance(overlap: bool) -> String {
    let extra = if overlap {
        format!(r#",{{"unitBalanceID":"{TREE_ID}","HP":50,"spd":0,"isbldg":"0"}}"#)
    } else {
        String::new()
    };
    format!(
        r#"{{"recordCount":{},"records":[{BALANCE_ROWS}{extra}]}}"#,
        UNIT_ROWS.len() + usize::from(overlap)
    )
}

fn unit_abilities(overlap: bool) -> String {
    let extra = if overlap {
        format!(r#",{{"unitAbilID":"{TREE_ID}","abilList":"_"}}"#)
    } else {
        String::new()
    };
    format!(
        r#"{{"recordCount":{},"records":[{ABILITY_ROWS}{extra}]}}"#,
        UNIT_ROWS.len() + usize::from(overlap)
    )
}

/// 写一份真实形状的合成导出包到临时目录（不写仓库）。
/// `lumber` 控制可选 `Units/DestructableData.yaml`；`overlap` 把树木 ID
/// 同时登记进 `UnitData.yaml` / 两张补充表，用于构造两段相交的反例。
fn fixture_dir(tag: &str, lumber: bool, overlap: bool) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("w3_b2_real_melee_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("Units")).unwrap();
    fs::create_dir_all(dir.join("Misc")).unwrap();
    for &relative in EMPTY_REQUIRED {
        fs::write(dir.join(relative), EMPTY_TABLE.as_bytes()).unwrap();
    }
    fs::write(dir.join("Units/UnitData.yaml"), unit_data(overlap)).unwrap();
    fs::write(dir.join("Units/UnitBalance.yaml"), unit_balance(overlap)).unwrap();
    fs::write(
        dir.join("Units/UnitAbilities.yaml"),
        unit_abilities(overlap),
    )
    .unwrap();
    fs::write(dir.join("Units/AbilityData.yaml"), ABILITY_DATA.as_bytes()).unwrap();
    if lumber {
        fs::write(
            dir.join("Units/DestructableData.yaml"),
            DESTRUCTIBLES.as_bytes(),
        )
        .unwrap();
    }
    dir
}

/// 最小 `ParsedMap`：一条普通单位摆放 + 一条命中树木类别的 doodad。
fn fixture_map() -> ParsedMap {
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
        r#"{"count":1,"units":[
            {"typeId":"hfoo","position":{"x":1.0,"y":1.0,"z":0.0},"owner":1}]}"#,
    )
    .unwrap();
    let doodads: DoodadsFile = serde_yml::from_str(
        r#"{"count":1,"doodads":[
            {"id":"LTlt","position":{"x":1.5,"y":1.5,"z":0.0}}]}"#,
    )
    .unwrap();
    ParsedMap {
        heightfield,
        units: units.units,
        doodads: doodads.doodads,
    }
}

/// 落地断言族：分类段 ⊆ 冻结单位定义、两段恰好覆盖 `units()`、四族开局 /
/// 建筑 / 拔根 / 工人分类不变、机制真值不变。缺陷态 MUST 在本族上验红。
fn assert_class_family(injection: &Injection, with_lumber: bool) {
    let defs = &injection.definitions;
    let lumber = defs.lumber_resources();
    let unit_ids: BTreeSet<DefId> = defs.units().keys().copied().collect();
    let classified = classified_ids();
    assert!(
        lumber.is_subset(&unit_ids),
        "reason=lumber_subset_of_frozen_units"
    );
    assert!(
        classified.is_disjoint(lumber),
        "reason=classified_and_lumber_are_disjoint"
    );
    assert_eq!(
        defs.units().len(),
        classified.len().saturating_add(lumber.len()),
        "reason=frozen_units_are_exactly_two_segments"
    );
    if with_lumber {
        assert_eq!(
            lumber,
            &BTreeSet::from([definition_id(TREE_ID)]),
            "reason=lumber_category_from_targ_type"
        );
        let tree = defs.units().get(&definition_id(TREE_ID)).unwrap();
        assert_eq!(tree.speed_raw, 0, "reason=resource_is_immovable");
        // 资源点不在 `race` 分类域内，不引入中性 `FactionUnitRole` 新语义。
        assert!(
            defs.faction_unit_roles()
                .get(&definition_id(TREE_ID))
                .is_none(),
            "reason=no_synthetic_role_for_lumber"
        );
    } else {
        assert!(lumber.is_empty(), "reason=no_category_table_is_neutral");
        assert_eq!(
            defs.units().len(),
            classified.len(),
            "reason=legacy_class_count_unchanged"
        );
    }

    let roles = defs.faction_unit_roles();
    assert_eq!(
        roles.get(&definition_id("htow")).unwrap().slot,
        FactionSlot::First
    );
    assert_eq!(
        roles.get(&definition_id("ogre")).unwrap().slot,
        FactionSlot::Second
    );
    assert_eq!(
        roles.get(&definition_id("unpl")).unwrap().slot,
        FactionSlot::Third
    );
    assert_eq!(
        roles.get(&definition_id("etol")).unwrap().slot,
        FactionSlot::Fourth
    );
    assert_eq!(
        roles.get(&definition_id("nfoo")).unwrap().slot,
        FactionSlot::Neutral
    );
    assert!(roles.get(&definition_id("htow")).unwrap().is_building);
    assert!(!roles.get(&definition_id("hpea")).unwrap().is_building);
    assert!(roles.get(&definition_id("etol")).unwrap().uprootable);
    assert!(!roles.get(&definition_id("ogre")).unwrap().uprootable);
    assert!(roles.get(&definition_id("hpea")).unwrap().is_worker);
    assert!(!roles.get(&definition_id("ugho")).unwrap().is_worker);
    assert_eq!(defs.melee_mechanisms().player_teams, [0; 2]);
    assert!(defs.melee_mechanisms().combat.rooted_ancients_block_move);
    assert_eq!(
        injection.content_hash,
        w3_app::combine_content_hash(injection.world.identity(), defs.content_hash()),
        "reason=same_source_content_identity"
    );
}

/// 有类别表时真窗口生产入口成功：采木分类段是 `classified` 之外的合法段。
#[test]
fn inject_real_melee_admits_lumber_category_segment() {
    let map = fixture_map();
    let dir = fixture_dir("present", true, false);
    let injection = inject_real_melee(&map, &dir, [0; 2])
        .unwrap_or_else(|error| panic!("reason=real_melee_injection_failed error={error}"));
    assert_class_family(&injection, true);
    // B1 兼容：命中的 doodad 仍登记为中立被动摆放，不双份创建。
    assert_eq!(
        injection.definitions.static_placements().len(),
        2,
        "reason=unit_and_doodad_placements"
    );
    assert!(
        injection.spawn_commands.is_empty(),
        "reason=no_double_spawn"
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// 无类别表时逐字节回到旧行为：`lumber_resources()` 为空、
/// `units().len() == classified.len()`，且与「类别表全非 tree」同身份。
#[test]
fn inject_real_melee_without_category_table_keeps_legacy_behavior() {
    let map = fixture_map();
    let dir = fixture_dir("absent", false, false);
    let injection = inject_real_melee(&map, &dir, [0; 2])
        .unwrap_or_else(|error| panic!("reason=real_melee_injection_failed error={error}"));
    assert_class_family(&injection, false);
    // 类别表存在但无 tree 分类词：与缺表逐字节一致，不追加 `0xA3` 段。
    let rock_dir = fixture_dir("rock", false, false);
    fs::write(
        rock_dir.join("Units/DestructableData.yaml"),
        r#"{"recordCount":1,"records":[
            {"DestructableID":"LTlt","targType":"rock","HP":50,"lumberRep":0}]}"#,
    )
    .unwrap();
    let rock = inject_real_melee(&map, &rock_dir, [0; 2])
        .unwrap_or_else(|error| panic!("reason=real_melee_injection_failed error={error}"));
    assert_class_family(&rock, false);
    assert_eq!(injection.content_hash, rock.content_hash);
    assert_eq!(
        injection.definitions.content_hash(),
        rock.definitions.content_hash()
    );
    assert_eq!(
        injection.definitions.static_placements(),
        rock.definitions.static_placements()
    );
    fs::remove_dir_all(&dir).unwrap();
    fs::remove_dir_all(&rock_dir).unwrap();
}

/// 形态①反向验证：缺陷态（缺类别表的中性回落）MUST 在「有类别表」
/// 断言族上验红；元断言证明缺陷态确为显式中性，不是别处巧合。
#[test]
fn defect_state_fails_lumber_segment_assertions() {
    let map = fixture_map();
    let dir = fixture_dir("defect", false, false);
    let defect = inject_real_melee(&map, &dir, [0; 2])
        .unwrap_or_else(|error| panic!("reason=real_melee_injection_failed error={error}"));
    assert_class_family(&defect, false);
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        assert_class_family(&defect, true)
    }));
    assert!(
        outcome.is_err(),
        "reason=defect_state_must_fail_assertion_family"
    );
    assert!(defect.definitions.lumber_resources().is_empty());
    assert_eq!(
        defect.definitions.static_placements().len(),
        1,
        "reason=doodad_not_registered_without_category"
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// 形态②相交反例：树木 ID 同时登记进 `UnitData.yaml` 时两段相交，
/// 修复态 MUST 显式报 `unclassified_frozen_units`；旧单计数判据会放行
/// （`units().len() == classified.len()`），证明新判据没有放宽分类约束。
#[test]
fn overlapping_lumber_and_unit_data_is_rejected() {
    let map = fixture_map();
    let dir = fixture_dir("overlap", true, true);
    let error = inject_real_melee(&map, &dir, [0; 2])
        .err()
        .expect("reason=overlap_must_fail");
    assert_eq!(error, "melee definitions: reason=unclassified_frozen_units");
    fs::remove_dir_all(&dir).unwrap();
}

/// 本机真导出目录存在时的只读冒烟：表目录由 `W3_SLK_EXPORT_DIR`、地图目录
/// 由 `W3_EI_MAP_DIR` 给出（gitignored 本机路径，绝不入库）。缺目录 / 缺必需
/// 表 / 地图不可解析时如实跳过、不假装执行；断言只检查聚合性质，不打印
/// 任何导出真值 / 具体条目。
#[test]
fn real_export_dir_inject_real_melee_smoke_when_present() {
    let Ok(tables) = std::env::var("W3_SLK_EXPORT_DIR") else {
        return;
    };
    let Ok(map_dir) = std::env::var("W3_EI_MAP_DIR") else {
        return;
    };
    let tables = Path::new(&tables);
    let map_dir = Path::new(&map_dir);
    if !tables.is_dir() || !map_dir.is_dir() {
        return;
    }
    match w3_app::load_export_definitions(tables) {
        Ok(_) => {}
        Err(error) if error.contains("missing required export table") => return,
        Err(error) => panic!("reason=read_only_export_load_failed error={error}"),
    }
    let Ok(map) = w3_content::load_map(map_dir) else {
        return;
    };
    let injection = inject_real_melee(&map, tables, [0; 2])
        .unwrap_or_else(|error| panic!("reason=real_melee_injection_failed error={error}"));
    assert!(
        !injection.definitions.lumber_resources().is_empty(),
        "reason=real_export_lumber_category_nonempty"
    );
    let unit_ids: BTreeSet<DefId> = injection.definitions.units().keys().copied().collect();
    assert!(
        injection
            .definitions
            .lumber_resources()
            .is_subset(&unit_ids),
        "reason=real_export_lumber_subset_of_frozen_units"
    );
    assert_ne!(
        injection.definitions.content_hash(),
        0,
        "reason=real_export_definitions_hashed"
    );
}
