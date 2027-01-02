//! 祭坛类别 / 生产选项真值注入回归（`ai-behavior-full-completion-milestone`
//! 第 10 项 EI 缺口 / ADR 0004）。
//!
//! 真值来源：`Misc/UnitRoles.yaml` 的 `isAltar` / `isProducer` / `trains` /
//! `builds` 列，由自研导出器从本机合法导出的 `*UnitFunc.txt` 的 `Trains=` /
//! `Builds=` 键派生；本文件夹具全是**合成原创列名 + 合成 ID / 整数**，不含
//! 本机导出真值 / 资产。
//!
//! 覆盖：① `isAltar` / `isProducer` + `trains` 经 `freeze_definitions*` 落到
//! `altar_defs` / `production_options`，`is_altar()` / `can_produce()` 查表命中，
//! `RowTarget::Altar` / `Producer` 能解析出 `DefId`；② 缺列 / 空表 / 全占位
//! 清单显式中性，与既有中性 `defs_hash` / `content_hash` 逐字节一致；
//! ③ `builds` 列只进 `build_options`、不进生产选项，占位哨兵与
//! `isTownHall` 同源核对列不伪造额外真值；④ 形态①反例元断言：旧「恒空表」
//! 实现 MUST 在同一断言族验红，正式态必通过；⑤ `builds` 建造菜单经两个
//! 冻结入口与端到端注入落到 `0xA5` 尾段，缺列 / 空表 / 全占位三种形态
//! `core == baseline`、`content_hash()` 逐字节一致、`0xA5` 不追加，并有
//! 「改回不注入 `build_options`」的缺陷态反例元断言；⑥ tier 需求链显式中性
//! T1 登记：`trains` / `builds` 真值列派生的 DefId 全部
//! `tier_requirement(def_id) == Some(T1)`，真值注入态（`upgrade_costs` 非空）
//! 满足 `w3-core` 第 7 项空链拒单门，缺列 / 空角色表仍空且逐字节不变，
//! 并有「把登记撤掉回空表」的缺陷态反例元断言与 A-B 验红。

use std::collections::{BTreeMap, BTreeSet};

use w3_app::inject::freeze_definitions_with_difficulty_bonuses;
use w3_app::{
    combine_content_hash, create_match, definition_id, freeze_definitions,
    inject_map_with_definitions,
};
use w3_content::{
    DefinitionTables, DoodadsFile, FrozenDefinitions as ContentDefinitions, ParsedMap, SlkTable,
    TerrainHeightfield, UnitsFile, from_slk_tables,
};
use w3_core::ai_build_array_rules::{BuildArrayRow, ProduceRoute, RowTarget, resolve_row_target};
use w3_core::ai_research_tier_rules::tier_chain_is_registered;
use w3_core::{
    DefId, FrozenDefinitions as CoreDefinitions, SYNTHETIC_REVIVE_CONSTANTS,
    SYNTHETIC_TOWN_HALL_CONSTANTS, StateHasher, TownHallTier,
};

/// 单一合成族别列映射到 `FactionSlot::First`（码 1），供 `RowTarget` 判据使用。
const RACE_CODE: u8 = 1;
/// 地图夹具的静态摆放单位身份（合成 ID，与 `UnitBalance` 同键）。
const UNIT_ID: &str = "ALT1";

/// 合成 `UnitBalance`：五个单位身份 + `HP` / 同源 `race` 列；无造价列，
/// 故 `0xA2` 尾段只由生产选项真值触发，便于验证「非空才注入」。
const UNIT_BALANCE_JSON: &str = r#"{
  "records": [
    {"unitBalanceID":"ALT1","HP":100,"race":"synthetic_race_a"},
    {"unitBalanceID":"BARR1","HP":100,"race":"synthetic_race_a"},
    {"unitBalanceID":"TOWN1","HP":100,"race":"synthetic_race_a"},
    {"unitBalanceID":"WORK1","HP":100,"race":"synthetic_race_a"},
    {"unitBalanceID":"MISS1","HP":100,"race":"synthetic_race_a"}
  ]
}"#;

/// 含 `type` 分类词的合成 `UnitBalance`（核对既有主城派生不被角色列改写）。
const UNIT_BALANCE_TOWN_HALL_JSON: &str = r#"{
  "records": [
    {"unitBalanceID":"ALT1","HP":100,"race":"synthetic_race_a"},
    {"unitBalanceID":"BARR1","HP":100,"race":"synthetic_race_a"},
    {"unitBalanceID":"TOWN1","HP":100,"race":"synthetic_race_a","type":"TownHall,Mechanical"},
    {"unitBalanceID":"WORK1","HP":100,"race":"synthetic_race_a"},
    {"unitBalanceID":"MISS1","HP":100,"race":"synthetic_race_a"}
  ]
}"#;

/// 合成 `Misc/UnitRoles.yaml`：祭坛兼生产者、普通生产者（清单带 `_` / `-`
/// 占位）、`isTownHall` 同源核对行、只有 `builds` 的工人行、缺 `trains` 行。
const ROLES_TRUTH_JSON: &str = r#"{
  "records": [
    {"unitID":"ALT1","isAltar":true,"isProducer":true,"isBuilding":true,
     "trains":"HERO1, HERO2"},
    {"unitID":"BARR1","isProducer":true,"isBuilding":true,"trains":"FOOT1,FOOT2,_,-"},
    {"unitID":"TOWN1","isTownHall":true,"isBuilding":true,"trains":""},
    {"unitID":"WORK1","builds":"ALT1,BARR1"},
    {"unitID":"MISS1","isProducer":true,"trains":""}
  ]
}"#;

/// 缺列：只有 `unitID` 主键，六列真值全缺席。
const ROLES_MISSING_JSON: &str = r#"{
  "records": [{"unitID":"ALT1"},{"unitID":"BARR1"},{"unitID":"WORK1"}]
}"#;

/// 全占位清单 / 缺标志列：不得登记「无可训练单位的生产者」。
const ROLES_PLACEHOLDER_JSON: &str = r#"{
  "records": [
    {"unitID":"ALT1","isProducer":true,"trains":"_,-,  "},
    {"unitID":"BARR1","trains":"FOOT1"},
    {"unitID":"WORK1","isProducer":false,"trains":""}
  ]
}"#;

/// 空角色表。
const ROLES_EMPTY_JSON: &str = r#"{"records": []}"#;

/// 建造菜单全占位清单 / 空 `builds` 列：不得登记「无建造菜单的工人」。
const ROLES_BUILD_PLACEHOLDER_JSON: &str = r#"{
  "records": [
    {"unitID":"WORK1","builds":"_,-,  "},
    {"unitID":"ALT1","builds":""}
  ]
}"#;

/// 与 `ROLES_TRUTH_JSON` 同源但去掉 `builds` 列的夹具，用于把「改回不
/// 注入 `build_options`」的缺陷态投影成可 A-B 比对的真实冻结入口结果。
const ROLES_TRUTH_NO_BUILDS_JSON: &str = r#"{
  "records": [
    {"unitID":"ALT1","isAltar":true,"isProducer":true,"isBuilding":true,
     "trains":"HERO1, HERO2"},
    {"unitID":"BARR1","isProducer":true,"isBuilding":true,"trains":"FOOT1,FOOT2,_,-"},
    {"unitID":"TOWN1","isTownHall":true,"isBuilding":true,"trains":""},
    {"unitID":"WORK1"},
    {"unitID":"MISS1","isProducer":true,"trains":""}
  ]
}"#;

/// 合成 `UpgradeData`：给一档非零基础价，使 `upgrade_costs` 非空，复现
/// EI 真值注入态（第 7 项空链拒单门在此态生效）；不含 tier 码列。
const UPGRADE_TRUTH_JSON: &str = r#"{
  "records": [{"upgradeid":"UPG1","goldbase":100,"lumberbase":40}]
}"#;

fn table(json: &str) -> SlkTable {
    serde_json::from_str(json).expect("reason=synthetic_slk_table_is_valid")
}

/// 合成 `ParsedMap`：一张单位、无装饰物，与既有注入测试夹具同形状。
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
    let units: UnitsFile = serde_yml::from_str(&format!(
        r#"{{"count":1,"units":[{{"typeId":"{UNIT_ID}","position":{{"x":1.0,"y":1.0,"z":0.0}},"owner":1}}]}}"#
    ))
    .unwrap();
    let doodads: DoodadsFile = serde_yml::from_str(r#"{"count":0,"doodads":[]}"#).unwrap();
    ParsedMap {
        heightfield,
        units: units.units,
        doodads: doodads.doodads,
    }
}

/// 由可选角色表构造内容层冻结定义（单位表固定）。
fn content(roles: Option<&SlkTable>, balance: &SlkTable) -> ContentDefinitions {
    from_slk_tables(&DefinitionTables {
        unit_balance: Some(balance),
        unit_roles: roles,
        ..DefinitionTables::default()
    })
    .expect("reason=from_slk_tables_ok")
}

/// 带 `UpgradeData` 真值列的同源夹具：复现 EI 真值注入态。
fn content_with_upgrade(roles: Option<&SlkTable>, balance: &SlkTable) -> ContentDefinitions {
    from_slk_tables(&DefinitionTables {
        unit_balance: Some(balance),
        unit_roles: roles,
        upgrade_data: Some(&table(UPGRADE_TRUTH_JSON)),
        ..DefinitionTables::default()
    })
    .expect("reason=from_slk_tables_ok")
}

fn balance() -> SlkTable {
    table(UNIT_BALANCE_JSON)
}

fn truth_content() -> ContentDefinitions {
    content(Some(&table(ROLES_TRUTH_JSON)), &balance())
}

fn neutral_content() -> ContentDefinitions {
    content(None, &balance())
}

/// 直接从夹具真值列重建期望生产选项表（独立于 `build_production_options`，
/// 使「与导出列同源」成为可证伪断言而非自证）。
fn expected_options() -> BTreeMap<DefId, BTreeSet<DefId>> {
    BTreeMap::from([
        (
            definition_id("ALT1"),
            BTreeSet::from([definition_id("HERO1"), definition_id("HERO2")]),
        ),
        (
            definition_id("BARR1"),
            BTreeSet::from([definition_id("FOOT1"), definition_id("FOOT2")]),
        ),
    ])
}

/// 直接从夹具 `builds` 真值列重建期望建造菜单表（独立于
/// `build_build_options`，使「与导出列同源」成为可证伪断言而非自证）。
fn expected_build_options() -> BTreeMap<DefId, BTreeSet<DefId>> {
    BTreeMap::from([(
        definition_id("WORK1"),
        BTreeSet::from([definition_id("ALT1"), definition_id("BARR1")]),
    )])
}

/// 直接从夹具 `trains` / `builds` 真值列重建期望 tier 需求链（独立于
/// `build_truth_categories`，使「与导出列同源」成为可证伪断言而非自证）：
/// `HERO1/HERO2` 出自祭坛 `trains`，`FOOT1/FOOT2` 出自兵营 `trains`，
/// `ALT1/BARR1` 出自工人 `builds`；`TOWN1` 缺两列、`_`/`-` 占位不登记。
fn expected_tier_requirements() -> BTreeMap<DefId, TownHallTier> {
    ["HERO1", "HERO2", "FOOT1", "FOOT2", "ALT1", "BARR1"]
        .into_iter()
        .map(|id| (definition_id(id), TownHallTier::T1))
        .collect()
}

fn expected_altars() -> BTreeSet<DefId> {
    BTreeSet::from([definition_id("ALT1")])
}

/// 合成建造行（`RowTarget` 语义选择器 + 既有四分派形状）。
fn row(target: RowTarget) -> BuildArrayRow {
    BuildArrayRow {
        code: 1,
        route: ProduceRoute::Place,
        target,
        rank: 3,
        minimum_owned: 0,
    }
}

/// 正式态断言族：类别 / 生产选项查表命中、`0xA2` 尾段改变身份、EI 建造
/// 行的祭坛 / 生产者目标解析出 `DefId`。缺陷态 MUST 在本族验红。
fn assert_truth_chain(
    core: &CoreDefinitions,
    options: &BTreeMap<DefId, BTreeSet<DefId>>,
    altars: &BTreeSet<DefId>,
    neutral_hash: u64,
) {
    assert_eq!(core.altar_defs(), altars, "reason=altar_defs_same_source");
    for &id in altars {
        assert!(core.is_altar(id), "reason=is_altar_lookup");
    }
    assert_eq!(
        core.production_options(),
        options,
        "reason=production_options_same_source"
    );
    for (&producer, units) in options {
        assert_eq!(
            core.produced_units(producer),
            Some(units),
            "reason=produced_units_lookup"
        );
        for &unit in units {
            assert!(
                core.can_produce(producer, unit),
                "reason=can_produce_lookup"
            );
        }
    }
    assert_ne!(
        core.content_hash(),
        neutral_hash,
        "reason=0xA2_and_0xA5_tails_change_defs_hash"
    );
    assert_eq!(
        resolve_row_target(core, row(RowTarget::Altar), RACE_CODE),
        Some(definition_id("ALT1")),
        "reason=altar_row_resolves"
    );
    assert_eq!(
        resolve_row_target(core, row(RowTarget::Producer), RACE_CODE),
        Some(definition_id("BARR1")),
        "reason=producer_row_resolves"
    );
}

/// 建造菜单正式态断言族：`build_options` 与 `builds` 列同源、`0xA5`
/// 尾段改变身份、建造只查 `can_build` 且不误命中 `can_produce`。
/// 旧「不注入 `build_options`」缺陷态 MUST 在本族验红。
fn assert_build_truth_chain(
    core: &CoreDefinitions,
    options: &BTreeMap<DefId, BTreeSet<DefId>>,
    neutral_hash: u64,
) {
    assert_eq!(
        core.build_options(),
        options,
        "reason=build_options_same_source"
    );
    for (&worker, buildings) in options {
        assert_eq!(
            core.buildable_units(worker),
            Some(buildings),
            "reason=buildable_units_lookup"
        );
        for &building in buildings {
            assert!(core.can_build(worker, building), "reason=can_build_lookup");
            assert!(
                !core.can_produce(worker, building),
                "reason=builds_menu_must_not_hit_trains_table"
            );
        }
        // 建造菜单不含 `Trains=` 清单里的可训练单位，两表分工固定。
        assert!(!core.can_build(worker, definition_id("FOOT1")));
    }
    assert_ne!(
        core.content_hash(),
        neutral_hash,
        "reason=0xA5_tail_changes_defs_hash"
    );
    assert_ne!(
        core.production_options(),
        options,
        "reason=builds_and_trains_are_distinct_tables"
    );
}

/// `w3-core::ai_hero_training_rules::tier_ok` 的公开 API 等价判据：真值
/// 注入态（`upgrade_costs` 非空）空需求链显式拒单；否则按登记值比较 tier。
fn tier_ok_equivalent(defs: &CoreDefinitions, tier: TownHallTier, def_id: DefId) -> bool {
    if !defs.upgrade_costs().is_empty() && defs.tier_requirements().is_empty() {
        return false;
    }
    defs.tier_requirement(def_id)
        .is_none_or(|required| required <= tier)
}

/// tier 需求正式态断言族：与 `trains` / `builds` 真值列同源、全部 T1
/// 显式中性、无臆造 T2/T3、主城与占位不登记、需求链非空才改变身份。
/// 「把登记撤掉回空表」的缺陷态 MUST 在本族验红。
fn assert_tier_chain(
    core: &CoreDefinitions,
    expected: &BTreeMap<DefId, TownHallTier>,
    neutral_hash: u64,
) {
    assert_eq!(
        core.tier_requirements(),
        expected,
        "reason=tier_chain_same_source"
    );
    assert!(
        tier_chain_is_registered(core),
        "reason=tier_chain_is_registered"
    );
    for &id in expected.keys() {
        assert_eq!(
            core.tier_requirement(id),
            Some(TownHallTier::T1),
            "reason=explicit_no_threshold_registration"
        );
    }
    assert!(
        core.tier_requirements()
            .values()
            .all(|&tier| tier == TownHallTier::T1),
        "reason=no_fabricated_t2_t3_thresholds"
    );
    assert_eq!(
        core.tier_requirement(definition_id("TOWN1")),
        None,
        "reason=town_hall_defs_are_not_registered"
    );
    assert_eq!(
        core.tier_requirement(definition_id("_")),
        None,
        "reason=placeholder_tokens_are_not_registered"
    );
    assert_eq!(
        core.tier_requirement(definition_id("-")),
        None,
        "reason=placeholder_tokens_are_not_registered"
    );
    assert_ne!(
        core.content_hash(),
        neutral_hash,
        "reason=non_empty_tier_chain_changes_defs_hash"
    );
}

/// 旧「恒空 tier 需求链」实现的等价投影：只撤掉本批新增的显式中性 T1
/// 登记，其余冻结定义原样保留，供既有形态①缺陷态 A-B 比对继续使用。
fn old_empty_tier_chain(core: &CoreDefinitions) -> CoreDefinitions {
    core.clone().with_town_hall_upgrade(
        SYNTHETIC_TOWN_HALL_CONSTANTS,
        core.town_hall_defs().clone(),
        BTreeMap::new(),
    )
}

/// 真值列经 `freeze_definitions*` 落到冻结定义与端到端内容身份。
#[test]
fn unit_roles_truth_reaches_frozen_definitions() {
    let content = truth_content();
    let baseline = freeze_definitions(&neutral_content()).unwrap();
    assert!(baseline.altar_defs().is_empty());
    assert!(baseline.production_options().is_empty());
    assert!(baseline.build_options().is_empty());

    let options = expected_options();
    let altars = expected_altars();
    let formal = freeze_definitions(&content).unwrap();
    assert_truth_chain(&formal, &options, &altars, baseline.content_hash());
    assert_eq!(formal.build_options(), &expected_build_options());

    // 可选难度倍率入口与同一 builder 链同源；同表重复构造逐字节一致。
    assert_eq!(
        freeze_definitions_with_difficulty_bonuses(&content, &[]).unwrap(),
        formal,
        "reason=optional_entry_shares_builder_chain"
    );
    assert_eq!(
        freeze_definitions(&truth_content()).unwrap(),
        formal,
        "reason=same_table_reconstruction_is_byte_identical"
    );

    // 端到端：注入定义、组合内容身份、快照 `defs_hash` 同源。
    let injection = inject_map_with_definitions(&fixture_map(), &content).unwrap();
    assert_eq!(injection.definitions.altar_defs(), &altars);
    assert_eq!(injection.definitions.production_options(), &options);
    assert_eq!(
        injection.definitions.build_options(),
        &expected_build_options()
    );
    assert_eq!(
        injection.content_hash,
        combine_content_hash(
            injection.world.identity(),
            injection.definitions.content_hash()
        ),
        "reason=content_hash_same_source"
    );
    let sim = create_match(&injection, 7);
    assert_eq!(
        sim.definitions().production_options(),
        &options,
        "reason=match_definitions_same_source"
    );
    assert_eq!(
        sim.capture_snapshot().defs_hash,
        injection.definitions.content_hash(),
        "reason=snapshot_defs_hash_same_source"
    );
}

/// 缺列 / 空表 / 全占位清单显式中性：整表为空，与既有中性 `defs_hash` /
/// `content_hash` 逐字节一致，`RowTarget` 解析不出目标。
#[test]
fn missing_and_empty_truth_tables_are_byte_identical_neutral() {
    let baseline = freeze_definitions(&neutral_content()).unwrap();
    let empty_roles = table(ROLES_EMPTY_JSON);
    let missing = table(ROLES_MISSING_JSON);
    let placeholders = table(ROLES_PLACEHOLDER_JSON);
    let roles_variants = [
        None,
        Some(&empty_roles),
        Some(&missing),
        Some(&placeholders),
    ];
    for roles in roles_variants {
        let core = freeze_definitions(&content(roles, &balance())).unwrap();
        assert!(core.altar_defs().is_empty(), "reason=missing_altar_column");
        assert!(
            core.production_options().is_empty(),
            "reason=missing_producer_trains_columns"
        );
        assert_eq!(
            core.produced_units(definition_id("BARR1")),
            None,
            "reason=unregistered_producer"
        );
        assert!(!core.can_produce(definition_id("BARR1"), definition_id("FOOT1")));
        assert_eq!(
            core, baseline,
            "reason=neutral_definitions_are_byte_identical"
        );
        assert_eq!(
            core.content_hash(),
            baseline.content_hash(),
            "reason=defs_hash_byte_identical"
        );
        assert_eq!(
            resolve_row_target(&core, row(RowTarget::Altar), RACE_CODE),
            None,
            "reason=no_altar_target_without_truth"
        );
        assert_eq!(
            resolve_row_target(&core, row(RowTarget::Producer), RACE_CODE),
            None,
            "reason=no_producer_target_without_truth"
        );
    }

    // 空表不追加 `0xA2` 尾段：显式调用空 builder 哈希逐字节不变。
    assert_eq!(
        baseline.content_hash(),
        baseline
            .clone()
            .with_production_options(BTreeMap::new())
            .content_hash(),
        "reason=empty_builder_does_not_append_tail"
    );

    // 端到端中性注入与无角色表入口逐字节一致。
    let neutral =
        inject_map_with_definitions(&fixture_map(), &content(Some(&missing), &balance())).unwrap();
    let unwired = inject_map_with_definitions(&fixture_map(), &neutral_content()).unwrap();
    assert_eq!(neutral.definitions, unwired.definitions);
    assert_eq!(neutral.content_hash, unwired.content_hash);
    assert_eq!(neutral.spawn_commands, unwired.spawn_commands);
}

/// 列纪律：`builds` 只进建造菜单、不进生产选项，占位哨兵被过滤、
/// `isProducer` 但缺 `trains` 的行跳过；`isTownHall` 只是同源核对列，
/// 不另造主城集合。
#[test]
fn builds_placeholders_and_same_source_columns_do_not_fabricate_truth() {
    let core = freeze_definitions(&truth_content()).unwrap();
    let barracks = definition_id("BARR1");
    assert_eq!(
        core.produced_units(barracks),
        Some(&BTreeSet::from([
            definition_id("FOOT1"),
            definition_id("FOOT2")
        ])),
        "reason=placeholder_tokens_are_filtered"
    );
    assert!(!core.can_produce(barracks, definition_id("_")));
    assert!(!core.can_produce(barracks, definition_id("-")));
    assert_eq!(
        core.produced_units(definition_id("WORK1")),
        None,
        "reason=builds_column_is_not_production_options"
    );
    assert!(!core.can_produce(definition_id("WORK1"), definition_id("ALT1")));
    // `builds` 单独进建造菜单：工人可建祭坛 / 兵营，占位清单不登记键。
    assert_eq!(core.build_options(), &expected_build_options());
    assert!(core.can_build(definition_id("WORK1"), barracks));
    assert!(core.can_build(definition_id("WORK1"), definition_id("ALT1")));
    assert!(!core.can_build(definition_id("WORK1"), definition_id("_")));
    assert!(!core.can_build(definition_id("WORK1"), definition_id("-")));
    assert_eq!(
        core.produced_units(definition_id("MISS1")),
        None,
        "reason=producer_without_trains_is_skipped"
    );
    assert!(
        !core.is_altar(barracks),
        "reason=only_altar_rows_are_altars"
    );
    // tier 需求是「真值缺列时的显式无门槛中性登记」：键来自 trains /
    // builds 真值列，值恒 T1；不臆造经典 T2/T3 门槛真值。
    assert_eq!(core.tier_requirements(), &expected_tier_requirements());
    assert!(
        core.tier_requirements()
            .values()
            .all(|&tier| tier == TownHallTier::T1),
        "reason=tier_stays_explicitly_neutral"
    );

    // 角色表 `isTownHall` 与 `UnitBalance.type` 同源：仅有前者时主城集合仍空。
    assert!(core.town_hall_defs().is_empty());
    assert!(!core.is_town_hall(definition_id("TOWN1")));
    // 给出 `type` 分类词时既有派生照常生效，且祭坛 / 生产者真值不受影响。
    let classified = content(
        Some(&table(ROLES_TRUTH_JSON)),
        &table(UNIT_BALANCE_TOWN_HALL_JSON),
    );
    let with_town_hall = freeze_definitions(&classified).unwrap();
    assert!(with_town_hall.is_town_hall(definition_id("TOWN1")));
    assert_eq!(with_town_hall.altar_defs(), &expected_altars());
    assert_eq!(with_town_hall.production_options(), &expected_options());
    assert_eq!(
        resolve_row_target(&with_town_hall, row(RowTarget::Producer), RACE_CODE),
        Some(barracks),
        "reason=producer_selector_excludes_town_hall"
    );
}

/// 形态①反向验证：旧「恒空 `altar_defs` / `production_options`」实现 MUST
/// 在正式态断言族上验红；元断言证明缺陷态确为显式中性且与正式态可分辨，
/// 防「缺陷态必失败」退化成恒真。
#[test]
fn defect_state_fails_production_and_altar_chain_assertions() {
    let content = truth_content();
    let baseline = freeze_definitions(&neutral_content()).unwrap();
    let formal = freeze_definitions(&content).unwrap();
    let options = expected_options();
    let altars = expected_altars();
    assert_truth_chain(&formal, &options, &altars, baseline.content_hash());

    // 缺陷态：旧恒空实现的等价投影（类别 builder 传空祭坛集合 +
    // 生产选项恒空表 + 建造菜单恒空表 + 恒空 tier 需求链），其余冻结
    // 定义与正式态一致。
    let defective = old_empty_tier_chain(
        &formal
            .clone()
            .with_hero_revive(
                SYNTHETIC_REVIVE_CONSTANTS,
                BTreeSet::new(),
                formal.hero_defs().clone(),
            )
            .with_production_options(BTreeMap::new())
            .with_build_options(BTreeMap::new()),
    );
    assert!(defective.altar_defs().is_empty());
    assert!(defective.production_options().is_empty());
    assert!(defective.build_options().is_empty());
    assert!(defective.tier_requirements().is_empty());
    assert_eq!(defective, baseline, "reason=old_implementation_is_neutral");
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        assert_truth_chain(&defective, &options, &altars, baseline.content_hash())
    }));
    assert!(
        outcome.is_err(),
        "reason=old_always_empty_injection_must_fail_assertions"
    );

    // 元断言：正式态与缺陷态可分辨，缺陷态确实解析不出 EI 建造目标。
    assert_ne!(formal.content_hash(), defective.content_hash());
    assert_ne!(formal.altar_defs(), defective.altar_defs());
    assert_ne!(formal.production_options(), defective.production_options());
    assert_eq!(
        resolve_row_target(&defective, row(RowTarget::Altar), RACE_CODE),
        None
    );
    assert_eq!(
        resolve_row_target(&defective, row(RowTarget::Producer), RACE_CODE),
        None
    );
}

/// 形态①：`builds` 真值列经两个冻结入口落到 `build_options`，祭坛 / 兵营
/// 建造命中而训练表不误命中；端到端内容身份与快照 `defs_hash` 同源。
#[test]
fn unit_roles_builds_reaches_frozen_definitions() {
    let content = truth_content();
    let baseline = freeze_definitions(&neutral_content()).unwrap();
    assert!(baseline.build_options().is_empty());
    let options = expected_build_options();
    let formal = freeze_definitions(&content).unwrap();
    assert_build_truth_chain(&formal, &options, baseline.content_hash());

    let worker = definition_id("WORK1");
    assert!(formal.can_build(worker, definition_id("ALT1")));
    assert!(formal.can_build(worker, definition_id("BARR1")));
    assert!(!formal.can_build(worker, definition_id("MISS1")));
    assert!(!formal.can_produce(worker, definition_id("ALT1")));
    assert!(!formal.can_produce(worker, definition_id("BARR1")));

    // 可选难度倍率入口与同一 builder 链同源；同表重复构造逐字节一致。
    assert_eq!(
        freeze_definitions_with_difficulty_bonuses(&content, &[]).unwrap(),
        formal,
        "reason=optional_entry_shares_builder_chain"
    );
    assert_eq!(
        freeze_definitions(&truth_content()).unwrap(),
        formal,
        "reason=same_table_reconstruction_is_byte_identical"
    );

    // 端到端：注入定义、组合内容身份、对局定义与快照 `defs_hash` 同源。
    let injection = inject_map_with_definitions(&fixture_map(), &content).unwrap();
    assert_eq!(injection.definitions.build_options(), &options);
    assert_eq!(
        injection.content_hash,
        combine_content_hash(
            injection.world.identity(),
            injection.definitions.content_hash()
        ),
        "reason=content_hash_same_source"
    );
    let sim = create_match(&injection, 7);
    assert_eq!(
        sim.definitions().build_options(),
        &options,
        "reason=match_definitions_same_source"
    );
    assert_eq!(
        sim.capture_snapshot().defs_hash,
        injection.definitions.content_hash(),
        "reason=snapshot_defs_hash_same_source"
    );
}

/// 缺列 / 空表 / 全占位清单三种形态显式中性：`core == baseline`、
/// `content_hash()` 逐字节一致、`0xA5` 尾段不追加。
#[test]
fn missing_and_empty_build_tables_are_byte_identical_neutral() {
    let baseline = freeze_definitions(&neutral_content()).unwrap();
    let empty_roles = table(ROLES_EMPTY_JSON);
    let missing = table(ROLES_MISSING_JSON);
    let placeholders = table(ROLES_BUILD_PLACEHOLDER_JSON);
    let roles_variants = [
        None,
        Some(&empty_roles),
        Some(&missing),
        Some(&placeholders),
    ];
    for roles in roles_variants {
        let core = freeze_definitions(&content(roles, &balance())).unwrap();
        assert!(
            core.build_options().is_empty(),
            "reason=missing_builds_column"
        );
        assert_eq!(
            core.buildable_units(definition_id("WORK1")),
            None,
            "reason=unregistered_worker"
        );
        assert!(!core.can_build(definition_id("WORK1"), definition_id("ALT1")));
        assert_eq!(
            core, baseline,
            "reason=neutral_definitions_are_byte_identical"
        );
        assert_eq!(
            core.content_hash(),
            baseline.content_hash(),
            "reason=defs_hash_byte_identical"
        );
    }

    // 空表不追加 `0xA5` 尾段：显式调用空 builder 哈希逐字节不变。
    assert_eq!(
        baseline.clone().with_build_options(BTreeMap::new()),
        baseline,
        "reason=empty_builder_is_identity"
    );
    assert_eq!(
        baseline.content_hash(),
        baseline
            .clone()
            .with_build_options(BTreeMap::new())
            .content_hash(),
        "reason=empty_builder_does_not_append_tail"
    );
    // 元断言：真写入 `0xA5` tag 字节必改变 FNV-1a 结果；中性形态哈希
    // 逐字节一致即证明该段未追加，而非恰好抵消。
    let mut tagged = StateHasher::new();
    tagged.write_u8(0xA5);
    assert_ne!(
        tagged.finish(),
        StateHasher::new().finish(),
        "reason=0xA5_tag_is_not_a_no_op"
    );
}

/// 形态①反向验证：把接线改回「不注入 `build_options`」的旧实现投影
/// MUST 在建造菜单正式态断言族上验红；元断言证明缺陷态确为显式中性、
/// 且与正式态可分辨，防「缺陷态必失败」退化成恒真。
#[test]
fn defect_state_fails_build_options_chain_assertions() {
    let truth = truth_content();
    let baseline = freeze_definitions(&neutral_content()).unwrap();
    let formal = freeze_definitions(&truth).unwrap();
    let options = expected_build_options();
    assert_build_truth_chain(&formal, &options, baseline.content_hash());

    // 缺陷态：旧「不注入 `build_options`」实现的等价投影（同时撤掉由
    // `builds` 列派生的 tier 中性登记，回到旧恒空需求链口径）；与「去掉
    // `builds` 列」的夹具经同一冻结入口逐字节一致，故 A-B 可分辨。
    let defective = old_empty_tier_chain(&formal.clone().with_build_options(BTreeMap::new()));
    let no_builds = old_empty_tier_chain(
        &freeze_definitions(&content(
            Some(&table(ROLES_TRUTH_NO_BUILDS_JSON)),
            &balance(),
        ))
        .unwrap(),
    );
    assert_eq!(
        defective, no_builds,
        "reason=unwired_chain_equals_missing_builds_column"
    );
    assert!(defective.build_options().is_empty());
    assert_eq!(defective.buildable_units(definition_id("WORK1")), None);
    assert_eq!(defective.production_options(), formal.production_options());
    assert_eq!(defective.altar_defs(), formal.altar_defs());
    assert_ne!(
        defective, baseline,
        "reason=other_truth_tables_stay_injected"
    );

    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        assert_build_truth_chain(&defective, &options, baseline.content_hash())
    }));
    assert!(
        outcome.is_err(),
        "reason=old_always_empty_build_injection_must_fail_assertions"
    );

    // 元断言：正式态与缺陷态可分辨，缺陷态确实查不出可建造建筑。
    assert_ne!(formal.content_hash(), defective.content_hash());
    assert_ne!(formal.build_options(), defective.build_options());
    assert_ne!(formal, defective);
    assert!(!defective.can_build(definition_id("WORK1"), definition_id("ALT1")));
    assert!(!defective.can_build(definition_id("WORK1"), definition_id("BARR1")));
}

/// tier 需求链显式中性 T1 登记：两个冻结入口同源、端到端内容身份同源、
/// EI 真值注入态满足 `w3-core` 第 7 项空链拒单门。
#[test]
fn tier_requirements_are_derived_from_trains_and_builds_columns() {
    let baseline = freeze_definitions(&neutral_content()).unwrap();
    assert!(baseline.tier_requirements().is_empty());
    let expected = expected_tier_requirements();
    let formal = freeze_definitions(&truth_content()).unwrap();
    assert_tier_chain(&formal, &expected, baseline.content_hash());

    // 可选难度倍率入口与同一 builder 链同源；同表重复构造逐字节一致。
    assert_eq!(
        freeze_definitions_with_difficulty_bonuses(&truth_content(), &[]).unwrap(),
        formal,
        "reason=optional_entry_shares_builder_chain"
    );
    assert_eq!(
        freeze_definitions(&truth_content()).unwrap(),
        formal,
        "reason=same_table_reconstruction_is_byte_identical"
    );

    // 主城 `type` 分类词变体：主城集合照常派生，需求链键仍只来自两真值列。
    let classified = content(
        Some(&table(ROLES_TRUTH_JSON)),
        &table(UNIT_BALANCE_TOWN_HALL_JSON),
    );
    let with_town_hall = freeze_definitions(&classified).unwrap();
    assert!(with_town_hall.is_town_hall(definition_id("TOWN1")));
    assert_eq!(with_town_hall.tier_requirements(), &expected);
    assert_ne!(with_town_hall.content_hash(), formal.content_hash());

    // EI 真值注入态：`upgrade_costs` 非空 + `tier_requirements` 非空，
    // tier_ok 等价判据对英雄 / 步兵候选在 T1 成立（空链拒单门不再误判）。
    let truth_upgrade = content_with_upgrade(Some(&table(ROLES_TRUTH_JSON)), &balance());
    let injected = freeze_definitions(&truth_upgrade).unwrap();
    assert!(
        !injected.upgrade_costs().is_empty(),
        "reason=upgrade_costs_injected"
    );
    assert!(
        !injected.tier_requirements().is_empty(),
        "reason=tier_chain_injected"
    );
    assert_eq!(injected.tier_requirements(), &expected);
    for id in ["HERO1", "HERO2", "FOOT1", "FOOT2"] {
        assert!(
            tier_ok_equivalent(&injected, TownHallTier::T1, definition_id(id)),
            "reason=tier_ok_reject_gate_passes"
        );
    }
    // 端到端：注入定义、组合内容身份、对局定义与快照 defs_hash 同源。
    let injection = inject_map_with_definitions(&fixture_map(), &truth_upgrade).unwrap();
    assert_eq!(injection.definitions.tier_requirements(), &expected);
    assert_eq!(
        injection.content_hash,
        combine_content_hash(
            injection.world.identity(),
            injection.definitions.content_hash()
        ),
        "reason=content_hash_same_source"
    );
    let sim = create_match(&injection, 7);
    assert_eq!(
        sim.definitions().tier_requirements(),
        &expected,
        "reason=match_definitions_same_source"
    );
    assert_eq!(
        sim.capture_snapshot().defs_hash,
        injection.definitions.content_hash(),
        "reason=snapshot_defs_hash_same_source"
    );
}

/// 缺列 / 空表 / 全占位清单三种形态：tier 需求链仍空、`core == baseline`、
/// `content_hash()` 逐字节不变；真值注入态空链拒单门如实生效。
#[test]
fn missing_and_empty_roles_leave_tier_chain_byte_identical_neutral() {
    let baseline = freeze_definitions(&neutral_content()).unwrap();
    assert!(baseline.tier_requirements().is_empty());
    let empty_roles = table(ROLES_EMPTY_JSON);
    let missing = table(ROLES_MISSING_JSON);
    let placeholders = table(ROLES_PLACEHOLDER_JSON);
    let build_placeholders = table(ROLES_BUILD_PLACEHOLDER_JSON);
    let roles_variants = [
        None,
        Some(&empty_roles),
        Some(&missing),
        Some(&placeholders),
        Some(&build_placeholders),
    ];
    for roles in roles_variants {
        let core = freeze_definitions(&content(roles, &balance())).unwrap();
        assert!(
            core.tier_requirements().is_empty(),
            "reason=missing_or_placeholder_columns"
        );
        assert_eq!(core.tier_requirement(definition_id("FOOT1")), None);
        assert_eq!(
            core, baseline,
            "reason=neutral_definitions_are_byte_identical"
        );
        assert_eq!(
            core.content_hash(),
            baseline.content_hash(),
            "reason=defs_hash_byte_identical"
        );
        // 带 UpgradeData 的缺列态：upgrade_costs 非空但需求链仍空，
        // 空链拒单门如实生效，不静默降级成恒 true。
        let with_upgrade = freeze_definitions(&content_with_upgrade(roles, &balance())).unwrap();
        assert!(!with_upgrade.upgrade_costs().is_empty());
        assert!(with_upgrade.tier_requirements().is_empty());
        assert!(!tier_ok_equivalent(
            &with_upgrade,
            TownHallTier::T1,
            definition_id("FOOT1")
        ));
    }
    // 空 builder 不改变既有中性身份与哈希（既有门控保持的等价证明）。
    assert_eq!(
        baseline.clone().with_town_hall_upgrade(
            SYNTHETIC_TOWN_HALL_CONSTANTS,
            BTreeSet::new(),
            BTreeMap::new(),
        ),
        baseline,
        "reason=empty_builder_is_identity"
    );
    assert_eq!(
        baseline.content_hash(),
        baseline
            .clone()
            .with_town_hall_upgrade(
                SYNTHETIC_TOWN_HALL_CONSTANTS,
                BTreeSet::new(),
                BTreeMap::new(),
            )
            .content_hash(),
        "reason=empty_builder_does_not_append_tail"
    );
}

/// 形态①反向验证：把 tier 登记撤掉回空表（旧 `BTreeMap::new()` 实现的
/// 等价投影）MUST 在正式态断言族与 tier_ok 等价判据上验红；元断言证明
/// 缺陷态确为空链且与正式态可分辨，防「缺陷态必失败」退化成恒真。
#[test]
fn defect_state_fails_tier_requirements_chain_assertions() {
    let baseline = freeze_definitions(&neutral_content()).unwrap();
    let truth_upgrade = content_with_upgrade(Some(&table(ROLES_TRUTH_JSON)), &balance());
    let formal = freeze_definitions(&truth_upgrade).unwrap();
    let expected = expected_tier_requirements();
    assert_tier_chain(&formal, &expected, baseline.content_hash());
    assert!(tier_ok_equivalent(
        &formal,
        TownHallTier::T1,
        definition_id("FOOT1")
    ));

    // 缺陷态：只撤掉 tier 登记，其余冻结定义（含非空 upgrade_costs、
    // 祭坛 / 生产选项 / 建造菜单真值）与正式态逐项一致。
    let defective = formal.clone().with_town_hall_upgrade(
        SYNTHETIC_TOWN_HALL_CONSTANTS,
        formal.town_hall_defs().clone(),
        BTreeMap::new(),
    );
    assert!(defective.tier_requirements().is_empty());
    assert!(!tier_chain_is_registered(&defective));
    assert_eq!(defective.production_options(), formal.production_options());
    assert_eq!(defective.altar_defs(), formal.altar_defs());
    assert_eq!(defective.build_options(), formal.build_options());
    assert_eq!(defective.upgrade_costs(), formal.upgrade_costs());
    assert_ne!(
        defective, baseline,
        "reason=other_truth_tables_stay_injected"
    );
    assert!(!tier_ok_equivalent(
        &defective,
        TownHallTier::T1,
        definition_id("FOOT1")
    ));
    assert!(!tier_ok_equivalent(
        &defective,
        TownHallTier::T1,
        definition_id("HERO1")
    ));

    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        assert_tier_chain(&defective, &expected, baseline.content_hash())
    }));
    assert!(
        outcome.is_err(),
        "reason=old_always_empty_tier_injection_must_fail_assertions"
    );

    // 元断言：正式态与缺陷态可分辨，缺陷态确实查不出任何登记值。
    assert_ne!(formal.content_hash(), defective.content_hash());
    assert_ne!(formal.tier_requirements(), defective.tier_requirements());
    assert_ne!(formal, defective);
    assert_eq!(defective.tier_requirement(definition_id("FOOT1")), None);
    assert_eq!(defective.tier_requirement(definition_id("HERO1")), None);
}
