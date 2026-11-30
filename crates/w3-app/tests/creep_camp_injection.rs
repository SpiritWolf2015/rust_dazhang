//! 块二十「野怪营地整表注入」的 CPU 确定性回归。
//!
//! 路径 A 拍板记录「结构决策 (a)」最后一项大结构：本机导出
//! `Misc/CampScripts.json` / `Misc/DropTables.json` /
//! `Misc/NeutralCategories.json`（内容层自定义键、非导出真值字段名）→
//! `from_slk_tables` → `FrozenDefinitions` 三段 → `w3-app::freeze_definitions`
//! 经既有 `with_creep_camps` 注入内核冻结营地脚本 / 掉落表 / 中立类别。
//! 缺表时三张表为空向量、build 结果为空 `BTreeMap`（与既有传参等价），
//! 内核默认逐字节不变；有表时三张表真正决定 `camp_scripts` / `drop_tables`
//! / `neutral_categories`，并经 `SeedCreepCamp` 真正驱动营地装配。
//!
//! 全部为合成 fixture（内容层自定义键 + 原创整数），不读任何真实导出数据、
//! 不入库、不打印真值（ADR 0001 / 0004）。注入值一律 `[待核]`、运行时读
//! 本机合法导出数据、不冻结原版真值。
//!
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态通过、中性退化态必失败，
//! 元断言防「缺陷态必失败」退化成恒真。

use w3_app::inject::{definition_id, freeze_definitions};
use w3_content::{DefinitionTables, FrozenDefinitions as ContentDefs, SlkTable, from_slk_tables};
use w3_core::{
    EffectKind, Frame, FrozenDefinitions, GameplayCommand, GameplayCommandKind, MatchConfig,
    NEUTRAL_OWNER, NeutralCategory, RtsMatch, SimFixed, StaticWorld,
};

/// 合成单位表：供 `SeedCreepCamp` 的 `defs.units().get()` 校验命中。
const UNITS_JSON: &str = r#"{"records":[
    {"unitID":"creep_a","Name":"Synthetic Creep A","hitPoints":80,"speed":2,"damage":5}
]}"#;

/// 合成掉落表条目表：表 201 的两个互斥组、三个道具条目。
const DROP_TABLES_JSON: &str = r#"{"records":[
    {"tableID":201,"setID":1,"itemDef":9301,"weight":7,"effectKind":1,"effectAmount":21,"effectDuration":0},
    {"tableID":201,"setID":1,"itemDef":9302,"weight":3,"effectKind":2,"effectAmount":2,"effectDuration":8},
    {"tableID":201,"setID":2,"itemDef":9303,"weight":5,"effectKind":0,"effectAmount":9,"effectDuration":0}
]}"#;

fn table(json: &str) -> SlkTable {
    serde_json::from_str(json).expect("reason=synthetic_slk_table_is_valid")
}

fn creep_def() -> u32 {
    definition_id("creep_a")
}

fn camp_scripts_json(def_id: u32) -> String {
    format!(
        r#"{{"records":[{{"campID":101,"tier":2,"xp":37,"gold":19,"homeX":131072,"homeY":196608,"dropTable":201,"creepDefs":"{def_id}"}}]}}"#
    )
}

fn neutral_categories_json(def_id: u32) -> String {
    format!(
        r#"{{"records":[{{"defID":{def_id},"category":1}},{{"defID":9301,"category":2}},{{"defID":9999,"category":77}}]}}"#
    )
}

fn content_defs(
    camps: Option<&SlkTable>,
    drops: Option<&SlkTable>,
    cats: Option<&SlkTable>,
) -> ContentDefs {
    from_slk_tables(&DefinitionTables {
        camp_scripts: camps,
        drop_tables: drops,
        neutral_categories: cats,
        ..DefinitionTables::default()
    })
    .expect("reason=from_slk_tables_ok")
}

fn freeze(
    camps: Option<&SlkTable>,
    drops: Option<&SlkTable>,
    cats: Option<&SlkTable>,
) -> FrozenDefinitions {
    freeze_definitions(&content_defs(camps, drops, cats)).expect("reason=freeze_definitions_ok")
}

/// 完整三表 + 合成单位表注入（端到端 `SeedCreepCamp` 用）。
fn freeze_full() -> FrozenDefinitions {
    let units = table(UNITS_JSON);
    let camps = table(&camp_scripts_json(creep_def()));
    let drops = table(DROP_TABLES_JSON);
    let cats = table(&neutral_categories_json(creep_def()));
    let content = from_slk_tables(&DefinitionTables {
        units: Some(&units),
        camp_scripts: Some(&camps),
        drop_tables: Some(&drops),
        neutral_categories: Some(&cats),
        ..DefinitionTables::default()
    })
    .expect("reason=from_slk_tables_ok");
    freeze_definitions(&content).expect("reason=freeze_definitions_ok")
}

fn match_with(defs: FrozenDefinitions) -> RtsMatch {
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    RtsMatch::create_with_definitions(config, StaticWorld::open_world(16, 16, SimFixed::ONE), defs)
}

fn seed(sim: &mut RtsMatch, camp: u32, script: u32) {
    // 与 `creep_common::seeded_match` 同口径：frame 0 命令在首次 step() 执行。
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(0),
        NEUTRAL_OWNER,
        1,
        GameplayCommandKind::SeedCreepCamp { camp, script },
    ))
    .expect("reason=valid_seed_command");
    sim.step();
}

// ---------------------------------------------------------------------------
// 一、内容层解析（缺表 / 排序 / 重复 / 非法 id / 缺列回落）
// ---------------------------------------------------------------------------

#[test]
fn missing_tables_yield_empty_rows() {
    let defs = content_defs(None, None, None);
    assert!(defs.camp_scripts.is_empty(), "reason=no_camp_scripts");
    assert!(defs.drop_tables.is_empty(), "reason=no_drop_tables");
    assert!(
        defs.neutral_categories.is_empty(),
        "reason=no_neutral_categories"
    );
}

#[test]
fn camp_script_rows_sorted_and_parsed() {
    let json = r#"{"records":[
        {"campID":9,"tier":3,"xp":50,"gold":25,"homeX":1,"homeY":2,"dropTable":7,"creepDefs":"11,12"},
        {"campID":4,"tier":1,"xp":10,"gold":5,"homeX":3,"homeY":4,"dropTable":8,"creepDefs":"13"}
    ]}"#;
    let rows = content_defs(Some(&table(json)), None, None).camp_scripts;
    let ids: Vec<i64> = rows.iter().map(|row| row.camp_id).collect();
    assert_eq!(ids, vec![4, 9], "reason=stable_camp_id_order");
    assert_eq!(rows[1].creep_defs, "11,12", "reason=creep_defs_string");
    assert_eq!(rows[0].drop_table, 8, "reason=first_row_drop_table");
}

#[test]
fn camp_script_duplicate_and_invalid_id() {
    let json = r#"{"records":[
        {"campID":0,"tier":1},
        {"campID":-2,"tier":1},
        {"campID":21,"tier":1,"xp":41,"creepDefs":"1"},
        {"campID":21,"tier":2,"xp":99,"creepDefs":"2"}
    ]}"#;
    let rows = content_defs(Some(&table(json)), None, None).camp_scripts;
    assert_eq!(rows.len(), 1, "reason=invalid_ids_skipped_and_dup_merged");
    assert_eq!(rows[0].xp, 41, "reason=keep_first_wins");
}

#[test]
fn drop_table_rows_sorted_by_composite_key() {
    let rows = content_defs(None, Some(&table(DROP_TABLES_JSON)), None).drop_tables;
    let keys: Vec<(i64, i64, i64)> = rows
        .iter()
        .map(|row| (row.table_id, row.set_id, row.item_def))
        .collect();
    assert_eq!(
        keys,
        vec![(201, 1, 9301), (201, 1, 9302), (201, 2, 9303)],
        "reason=stable_composite_key_order"
    );
    assert_eq!(rows[0].weight, 7, "reason=first_row_weight");
}

#[test]
fn drop_table_invalid_rows_skipped_and_duplicate_keep_first() {
    let json = r#"{"records":[
        {"tableID":0,"setID":1,"itemDef":9301,"weight":7},
        {"tableID":5,"setID":1,"itemDef":0,"weight":7},
        {"tableID":5,"setID":1,"itemDef":9401,"weight":4},
        {"tableID":5,"setID":1,"itemDef":9401,"weight":99}
    ]}"#;
    let rows = content_defs(None, Some(&table(json)), None).drop_tables;
    assert_eq!(rows.len(), 1, "reason=invalid_rows_skipped_and_dup_merged");
    assert_eq!(rows[0].weight, 4, "reason=keep_first_wins");
}

#[test]
fn neutral_category_rows_sorted_and_keep_first() {
    let json = r#"{"records":[
        {"defID":0,"category":1},
        {"defID":8,"category":2},
        {"defID":8,"category":1},
        {"defID":3,"category":1}
    ]}"#;
    let rows = content_defs(None, None, Some(&table(json))).neutral_categories;
    let ids: Vec<i64> = rows.iter().map(|row| row.def_id).collect();
    assert_eq!(ids, vec![3, 8], "reason=stable_def_id_order");
    assert_eq!(rows[1].category, 2, "reason=keep_first_wins");
}

#[test]
fn sparse_rows_fall_back_to_neutral_defaults() {
    let camps = r#"{"records":[{"campID":31}]}"#;
    let drops = r#"{"records":[{"tableID":41,"itemDef":9401}]}"#;
    let cats = r#"{"records":[{"defID":51}]}"#;
    let defs = content_defs(Some(&table(camps)), Some(&table(drops)), Some(&table(cats)));
    assert_eq!(defs.camp_scripts[0].tier, 0, "reason=camp_tier_default");
    assert!(
        defs.camp_scripts[0].creep_defs.is_empty(),
        "reason=creep_defs_default"
    );
    assert_eq!(defs.drop_tables[0].weight, 0, "reason=weight_default");
    assert_eq!(
        defs.neutral_categories[0].category, 0,
        "reason=category_default"
    );
}

// ---------------------------------------------------------------------------
// 二、app 层整表注入（默认不变 / 三段替换 / 内容身份）
// ---------------------------------------------------------------------------

#[test]
fn missing_tables_keep_default_defs_and_content_hash() {
    let defs = freeze(None, None, None);
    assert!(defs.camp_scripts().is_empty(), "reason=empty_camp_scripts");
    assert!(defs.drop_tables().is_empty(), "reason=empty_drop_tables");
    assert!(
        defs.neutral_categories().is_empty(),
        "reason=empty_neutral_categories"
    );
    assert_eq!(
        defs.content_hash(),
        FrozenDefinitions::empty().content_hash(),
        "reason=missing_tables_must_not_change_defs_hash"
    );
}

#[test]
fn injected_camp_scripts_replace_definitions() {
    let camps = table(&camp_scripts_json(creep_def()));
    let defs = freeze(Some(&camps), None, None);
    let script = defs
        .camp_script(101)
        .expect("reason=camp_script_101_exists");
    assert_eq!(script.tier, 2, "reason=tier_from_row");
    assert_eq!(script.xp, 37, "reason=xp_from_row");
    assert_eq!(script.gold, 19, "reason=gold_from_row");
    assert_eq!(script.home_x, 131072, "reason=home_x_from_row");
    assert_eq!(script.drop_table, 201, "reason=drop_table_from_row");
    assert_eq!(
        script.creep_defs,
        vec![creep_def()],
        "reason=creep_defs_parsed"
    );
}

#[test]
fn injected_drop_tables_replace_definitions() {
    let drops = table(DROP_TABLES_JSON);
    let defs = freeze(None, Some(&drops), None);
    let table = defs.drop_table(201).expect("reason=drop_table_201_exists");
    assert_eq!(table.sets.len(), 2, "reason=two_exclusive_sets");
    let set_one = table.sets.get(&1).expect("reason=set_1_exists");
    assert_eq!(set_one.entries.len(), 2, "reason=set_1_two_entries");
    assert_eq!(set_one.entries.get(&9301), Some(&7), "reason=weight_9301");
    assert_eq!(set_one.entries.get(&9302), Some(&3), "reason=weight_9302");
    assert_eq!(set_one.total_weight(), 10, "reason=total_weight");
    assert_eq!(
        table.effects.get(&9301).map(|effect| effect.kind),
        Some(EffectKind::Heal),
        "reason=effect_kind_heal"
    );
    assert_eq!(
        table
            .effects
            .get(&9302)
            .map(|effect| effect.duration_frames),
        Some(8),
        "reason=effect_duration"
    );
    assert_eq!(
        table.effects.get(&9303).map(|effect| effect.amount),
        Some(9),
        "reason=effect_amount"
    );
}

#[test]
fn injected_neutral_categories_replace_definitions() {
    let cats = table(&neutral_categories_json(creep_def()));
    let defs = freeze(None, None, Some(&cats));
    assert_eq!(
        defs.neutral_categories().get(&creep_def()),
        Some(&NeutralCategory::CreepHostile),
        "reason=creep_hostile_code_1"
    );
    assert_eq!(
        defs.neutral_categories().get(&9301),
        Some(&NeutralCategory::GroundItemOwnerless),
        "reason=ground_item_code_2"
    );
    assert!(
        !defs.neutral_categories().contains_key(&9999),
        "reason=invalid_code_skipped"
    );
    assert_eq!(
        defs.neutral_categories().len(),
        2,
        "reason=only_valid_codes"
    );
}

#[test]
fn injected_tables_change_content_hash() {
    // 不掺入 units 表，隔离出三张营地表的 defs_hash 贡献，避免「有单位定义」
    // 掩盖注入被改坏的情况。
    let camps = table(&camp_scripts_json(creep_def()));
    let drops = table(DROP_TABLES_JSON);
    let cats = table(&neutral_categories_json(creep_def()));
    assert_ne!(
        freeze(Some(&camps), Some(&drops), Some(&cats)).content_hash(),
        freeze(None, None, None).content_hash(),
        "reason=injected_tables_enter_defs_hash"
    );
}

#[test]
fn content_hash_sensitive_to_camp_script_value() {
    let base = camp_scripts_json(creep_def());
    let alt = base.replace("\"xp\":37", "\"xp\":38");
    let drops = table(DROP_TABLES_JSON);
    let cats = table(&neutral_categories_json(creep_def()));
    let a = table(&base);
    let b = table(&alt);
    assert_ne!(
        freeze(Some(&a), Some(&drops), Some(&cats)).content_hash(),
        freeze(Some(&b), Some(&drops), Some(&cats)).content_hash(),
        "reason=camp_script_xp_enters_defs_hash"
    );
}

// ---------------------------------------------------------------------------
// 三、端到端 / 确定性（SeedCreepCamp 装配 / 双实例哈希 / 快照往返）
// ---------------------------------------------------------------------------

#[test]
fn seed_creep_camp_uses_injected_script() {
    let mut sim = match_with(freeze_full());
    seed(&mut sim, 5, 101);
    let camps = sim.creep_camps().camps;
    assert_eq!(camps.len(), 1, "reason=camp_seeded_from_injected_script");
    let state = camps.get(&5).expect("reason=camp_5_exists");
    assert_eq!(state.tier, 2, "reason=tier_projected_from_script");
    assert_eq!(state.home_x, 131072, "reason=home_x_projected");
    assert_eq!(
        sim.creep_camps().creeps.len(),
        1,
        "reason=one_creep_from_creep_defs"
    );
}

#[test]
fn missing_tables_leave_seed_camp_no_op() {
    let mut sim = match_with(freeze(None, None, None));
    seed(&mut sim, 5, 101);
    assert!(
        sim.creep_camps().camps.is_empty(),
        "reason=no_script_means_no_camp"
    );
}

#[test]
fn double_instance_frame_hashes_are_identical() {
    let mut a = match_with(freeze_full());
    let mut b = match_with(freeze_full());
    seed(&mut a, 5, 101);
    seed(&mut b, 5, 101);
    for _ in 0..8 {
        a.step();
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=identical_defs_and_commands"
        );
        assert_eq!(a.first_difference(&b), None, "reason=no_state_divergence");
    }
}

#[test]
fn snapshot_roundtrip_preserves_injected_camps() {
    let mut sim = match_with(freeze_full());
    seed(&mut sim, 5, 101);
    for _ in 0..3 {
        sim.step();
    }
    let content = sim.definitions().content_hash();
    let snapshot = sim.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .unwrap();
    assert_eq!(
        sim.creep_camps().camps,
        restored.creep_camps().camps,
        "reason=camps_survive_roundtrip"
    );
    assert_eq!(
        sim.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=hash_survives_roundtrip"
    );
    assert_eq!(
        sim.first_difference(&restored),
        None,
        "reason=no_divergence"
    );
}

// ---------------------------------------------------------------------------
// 四、形态①反向验证（改坏验红）+ 元断言防恒真
// ---------------------------------------------------------------------------

/// 形态①不变量：三张注入表给出脚本时，`SeedCreepCamp` MUST 装配出营地，
/// 且注入态 `content_hash` MUST 与缺表态可分辨。
fn injection_is_effective(camp_count: usize, content_hash: u64, default_hash: u64) -> bool {
    camp_count > 0 && content_hash != default_hash
}

#[test]
fn reverse_validation_formal_passes_the_assertion() {
    let mut sim = match_with(freeze_full());
    seed(&mut sim, 5, 101);
    assert!(
        injection_is_effective(
            sim.creep_camps().camps.len(),
            sim.definitions().content_hash(),
            FrozenDefinitions::empty().content_hash(),
        ),
        "reason=formal_injection_is_effective"
    );
}

#[test]
fn reverse_validation_degenerate_fails_with_meta_assertion() {
    let mut formal = match_with(freeze_full());
    seed(&mut formal, 5, 101);
    let formal_state = (
        formal.creep_camps().camps.len(),
        formal.definitions().content_hash(),
    );
    // 退化态：缺表（等价于注入代码被改坏、恒传空 BTreeMap）。
    let mut degenerate = match_with(freeze(None, None, None));
    seed(&mut degenerate, 5, 101);
    let degenerate_state = (
        degenerate.creep_camps().camps.len(),
        degenerate.definitions().content_hash(),
    );
    let default_hash = FrozenDefinitions::empty().content_hash();
    assert!(
        injection_is_effective(formal_state.0, formal_state.1, default_hash),
        "reason=formal_still_passes"
    );
    assert!(
        !injection_is_effective(degenerate_state.0, degenerate_state.1, default_hash),
        "reason=degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal_state, degenerate_state,
        "reason=degenerate_must_differ_from_formal"
    );
}
