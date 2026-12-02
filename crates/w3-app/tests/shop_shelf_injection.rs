//! 块十九 R7.3「商店货架清单解析与注入结构」的 CPU 确定性回归。
//!
//! 路径 A 拍板记录「结构决策 (a)」中最后一项可直接落地的整表注入通道：
//! 本机导出 `Misc/ShopShelves.json`（内容层自定义键、非导出真值字段名）→
//! `from_slk_tables` → `FrozenDefinitions.shop_shelves` →
//! `w3-app::freeze_definitions` 经既有 `with_item_shop` 注入内核商店定义。
//! 缺表时**不调用** `with_item_shop`，内核默认（空货架）逐字节不变；有表时
//! 货架清单真正替换 `shelves`、派生道具登记集合、并投影成权威库存初值
//! （`create_with_definitions` → `initialize_stock`）。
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
    EffectKind, FrozenDefinitions, ItemCategory, MatchConfig, RtsMatch, SimFixed, StaticWorld,
};

/// 两条合成原创货架行（列名为内容层自定义键，不冒充导出真值字段名）。
const SHELVES_JSON: &str = r#"{
  "records": [
    {"shelfID": 11, "shopID": 3, "itemDef": 9101, "category": 1, "price": 55, "sellPrice": 17,
     "stockMax": 4, "replenishFrames": 12, "unlockFrame": 0, "charges": 2, "cooldownFrames": 7,
     "cooldownGroup": 5, "effectKind": 1, "effectAmount": 23, "effectDuration": 0,
     "townPortal": 0, "usable": 1, "saleable": 1},
    {"shelfID": 12, "shopID": 3, "itemDef": 9102, "category": 2, "price": 88, "sellPrice": 31,
     "stockMax": 2, "replenishFrames": 20, "unlockFrame": 5, "charges": 1, "cooldownFrames": 9,
     "cooldownGroup": 6, "effectKind": 2, "effectAmount": 3, "effectDuration": 8,
     "townPortal": 1, "usable": 1, "saleable": 0}
  ]
}"#;

fn table(json: &str) -> SlkTable {
    serde_json::from_str(json).expect("reason=synthetic_slk_table_is_valid")
}

fn content_defs(shelves: Option<&SlkTable>) -> ContentDefs {
    from_slk_tables(&DefinitionTables {
        shop_shelves: shelves,
        ..DefinitionTables::default()
    })
    .expect("reason=from_slk_tables_ok")
}

fn freeze(shelves: Option<&SlkTable>) -> FrozenDefinitions {
    freeze_definitions(&content_defs(shelves)).expect("reason=freeze_definitions_ok")
}

fn match_with(defs: FrozenDefinitions) -> RtsMatch {
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    RtsMatch::create_with_definitions(config, StaticWorld::open_world(16, 16, SimFixed::ONE), defs)
}

fn shelves() -> SlkTable {
    table(SHELVES_JSON)
}

// ---------------------------------------------------------------------------
// 一、内容层解析（缺表 / 排序 / 重复 / 非法 id / 缺列回落）
// ---------------------------------------------------------------------------

#[test]
fn missing_shelves_table_yields_empty_rows() {
    assert!(
        content_defs(None).shop_shelves.is_empty(),
        "reason=missing_table_is_empty"
    );
}

#[test]
fn shelf_rows_are_sorted_by_shelf_id() {
    let rows = content_defs(Some(&shelves())).shop_shelves;
    let ids: Vec<i64> = rows.iter().map(|row| row.shelf_id).collect();
    assert_eq!(ids, vec![11, 12], "reason=stable_shelf_id_order");
    assert_eq!(rows[0].item_def, 9101, "reason=first_row_item");
    assert_eq!(rows[1].price, 88, "reason=second_row_price");
}

#[test]
fn duplicate_shelf_id_keeps_first_row() {
    let dup = table(
        r#"{"records":[
            {"shelfID": 21, "itemDef": 9301, "price": 41},
            {"shelfID": 21, "itemDef": 9302, "price": 99}
        ]}"#,
    );
    let rows = content_defs(Some(&dup)).shop_shelves;
    assert_eq!(rows.len(), 1, "reason=duplicate_is_merged");
    assert_eq!(rows[0].price, 41, "reason=keep_first_wins");
}

#[test]
fn non_positive_shelf_id_rows_are_skipped() {
    let mixed = table(
        r#"{"records":[
            {"shelfID": 0, "itemDef": 9301},
            {"shelfID": -3, "itemDef": 9302},
            {"shelfID": 24, "itemDef": 9303, "price": 7}
        ]}"#,
    );
    let rows = content_defs(Some(&mixed)).shop_shelves;
    assert_eq!(rows.len(), 1, "reason=invalid_ids_skipped");
    assert_eq!(rows[0].shelf_id, 24, "reason=only_positive_id_remains");
}

#[test]
fn shelf_row_missing_columns_falls_back_to_neutral_defaults() {
    let sparse = table(r#"{"records":[{"shelfID": 31}]}"#);
    let rows = content_defs(Some(&sparse)).shop_shelves;
    assert_eq!(rows.len(), 1, "reason=sparse_row_parses");
    let row = &rows[0];
    assert_eq!(row.item_def, 0, "reason=item_def_default_zero");
    assert_eq!(row.price, 0, "reason=price_default_zero");
    assert!(!row.usable, "reason=usable_default_false");
    assert!(!row.town_portal, "reason=town_portal_default_false");
}

// ---------------------------------------------------------------------------
// 二、app 层整表注入（默认不变 / shelves 替换 / 派生集合 / 内容身份）
// ---------------------------------------------------------------------------

#[test]
fn missing_shelves_table_keeps_default_item_shop_and_content_hash() {
    let fallback = freeze(None);
    assert!(
        fallback.item_shop().shelves.is_empty(),
        "reason=no_with_item_shop_call_when_table_absent"
    );
    assert_eq!(
        fallback.content_hash(),
        FrozenDefinitions::empty().content_hash(),
        "reason=missing_table_must_not_change_defs_hash"
    );
}

#[test]
fn injected_shelves_replace_definition_shelves() {
    let defs = freeze(Some(&shelves()));
    let shop = defs.item_shop();
    assert_eq!(shop.shelves.len(), 2, "reason=two_injected_shelves");

    let a = shop.shelf(11).expect("reason=shelf_11_exists");
    assert_eq!(a.item_def, 9101, "reason=shelf_11_item");
    assert_eq!(
        a.category,
        ItemCategory::Consumable,
        "reason=shelf_11_category"
    );
    assert_eq!(a.price, 55, "reason=shelf_11_price");
    assert_eq!(a.sell_price, 17, "reason=shelf_11_sell_price");
    assert_eq!(a.stock_max, 4, "reason=shelf_11_stock_max");
    assert_eq!(a.replenish_interval_frames, 12, "reason=shelf_11_replenish");
    assert_eq!(a.charges, 2, "reason=shelf_11_charges");
    assert_eq!(a.cooldown_group, 5, "reason=shelf_11_cooldown_group");
    assert_eq!(
        a.effect.kind,
        EffectKind::Heal,
        "reason=shelf_11_effect_kind"
    );
    assert_eq!(a.effect.amount, 23, "reason=shelf_11_effect_amount");
    assert!(a.usable, "reason=shelf_11_usable");
    assert!(a.saleable, "reason=shelf_11_saleable");
    assert!(!a.town_portal, "reason=shelf_11_not_portal");

    let b = shop.shelf(12).expect("reason=shelf_12_exists");
    assert_eq!(b.item_def, 9102, "reason=shelf_12_item");
    assert_eq!(
        b.category,
        ItemCategory::Permanent,
        "reason=shelf_12_category"
    );
    assert_eq!(b.unlock_frame, 5, "reason=shelf_12_unlock_frame");
    assert_eq!(
        b.effect.kind,
        EffectKind::BuffStat,
        "reason=shelf_12_effect_kind"
    );
    assert_eq!(
        b.effect.duration_frames, 8,
        "reason=shelf_12_effect_duration"
    );
    assert!(b.town_portal, "reason=shelf_12_is_portal");
    assert!(!b.saleable, "reason=shelf_12_not_saleable");
}

#[test]
fn derived_registration_collections_follow_injected_shelves() {
    let shop = freeze(Some(&shelves())).item_shop().clone();
    assert_eq!(
        shop.item_category(9102),
        Some(ItemCategory::Permanent),
        "reason=category_derived"
    );
    assert_eq!(
        shop.item_effect(9101).map(|effect| effect.amount),
        Some(23),
        "reason=effect_derived"
    );
    assert_eq!(
        shop.item_sell_price(9101),
        Some(17),
        "reason=sell_price_derived"
    );
    assert_eq!(
        shop.item_cooldown_group(9102),
        6,
        "reason=cooldown_group_derived"
    );
    assert!(shop.is_town_portal_item(9102), "reason=portal_item_derived");
    assert!(
        !shop.is_town_portal_item(9101),
        "reason=non_portal_not_registered"
    );
    assert!(shop.is_shop_def(3), "reason=shop_def_derived");
    assert_eq!(
        shop.shop(3).map(|fixture| fixture.shelf_ids.len()),
        Some(2),
        "reason=shop_shelf_ids_derived"
    );
}

#[test]
fn injected_shelves_change_content_hash() {
    assert_ne!(
        freeze(Some(&shelves())).content_hash(),
        freeze(None).content_hash(),
        "reason=injected_shelves_enter_defs_hash"
    );
}

#[test]
fn content_hash_is_sensitive_to_shelf_values() {
    let alt = SHELVES_JSON.replace("\"price\": 55", "\"price\": 56");
    assert_ne!(
        freeze(Some(&shelves())).content_hash(),
        freeze(Some(&table(&alt))).content_hash(),
        "reason=shelf_price_enters_defs_hash"
    );
}

// ---------------------------------------------------------------------------
// 三、权威初值 / 确定性（库存投影 / 双实例哈希 / 快照往返）
// ---------------------------------------------------------------------------

#[test]
fn injected_shelves_initialize_authoritative_stock() {
    let sim = match_with(freeze(Some(&shelves())));
    let stock = sim.item_shop_state().stock;
    assert_eq!(
        stock.get(&11),
        Some(&4),
        "reason=shelf_11_stock_from_injected_max"
    );
    assert_eq!(
        stock.get(&12),
        Some(&2),
        "reason=shelf_12_stock_from_injected_max"
    );
    assert_eq!(stock.len(), 2, "reason=no_synthetic_shelves_leaked");
}

#[test]
fn default_shelves_leave_stock_empty() {
    let sim = match_with(freeze(None));
    assert!(
        sim.item_shop_state().stock.is_empty(),
        "reason=default_has_no_shelves"
    );
}

#[test]
fn double_instance_frame_hashes_are_identical() {
    let mut a = match_with(freeze(Some(&shelves())));
    let mut b = match_with(freeze(Some(&shelves())));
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
fn snapshot_roundtrip_preserves_injected_stock() {
    let mut sim = match_with(freeze(Some(&shelves())));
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
        sim.item_shop_state().stock,
        restored.item_shop_state().stock,
        "reason=stock_survives_roundtrip"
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

/// 形态①不变量：注入表给出货架时，权威库存 MUST 非空且与缺表态可分辨。
fn injection_is_effective(stock_len: usize, content_hash: u64, default_hash: u64) -> bool {
    stock_len > 0 && content_hash != default_hash
}

#[test]
fn reverse_validation_formal_passes_the_assertion() {
    let formal = match_with(freeze(Some(&shelves())));
    assert!(
        injection_is_effective(
            formal.item_shop_state().stock.len(),
            formal.definitions().content_hash(),
            FrozenDefinitions::empty().content_hash(),
        ),
        "reason=formal_injection_is_effective"
    );
}

#[test]
fn reverse_validation_degenerate_fails_with_meta_assertion() {
    let formal = match_with(freeze(Some(&shelves())));
    let formal_state = (
        formal.item_shop_state().stock.len(),
        formal.definitions().content_hash(),
    );
    // 退化态：缺表（等价于注入代码被改坏、恒不调用 `with_item_shop`）。
    let degenerate = match_with(freeze(None));
    let degenerate_state = (
        degenerate.item_shop_state().stock.len(),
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

// ---------------------------------------------------------------------------
// 块三十二 R6.4：属性书三列整表注入链路
// ---------------------------------------------------------------------------

/// 属性书三列（`tomeStr` / `tomeAgi` / `tomeInt`）经内容层 `ShopShelfRow`
/// 解析 → `w3-app::build_item_shop_definitions` → 内核
/// `ItemShopDefinitions.tome_bonuses`；缺列 / 全 0 不登记、默认中性逐字节不变。
#[test]
fn tome_columns_flow_into_core_tome_bonuses() {
    let with_tome = r#"{"records":[
      {"shelfID": 21, "shopID": 3, "itemDef": 9601, "category": 1,
       "tomeStr": 2, "tomeAgi": 4, "tomeInt": 3},
      {"shelfID": 22, "shopID": 3, "itemDef": 9602, "category": 1}
    ]}"#;
    let without_tome = r#"{"records":[
      {"shelfID": 21, "shopID": 3, "itemDef": 9601, "category": 1},
      {"shelfID": 22, "shopID": 3, "itemDef": 9602, "category": 1}
    ]}"#;

    let injected = freeze(Some(&table(with_tome)));
    let shop = injected.item_shop();
    let bonus = shop
        .tome_bonus(9601)
        .expect("reason=tome_columns_registered");
    assert_eq!(
        (bonus.bonus_str, bonus.bonus_agi, bonus.bonus_int),
        (2, 4, 3),
        "reason=three_tome_columns_mapped"
    );
    assert_eq!(
        shop.tome_bonus(9602),
        None,
        "reason=zero_columns_not_registered"
    );

    // 缺省三列 → 空登记 → 内容身份不同（进 `compute_defs_hash`）。
    let neutral = freeze(Some(&table(without_tome)));
    assert_eq!(
        neutral.item_shop().tome_bonus(9601),
        None,
        "reason=missing_columns_fall_back_to_empty"
    );
    assert_ne!(
        injected.content_hash(),
        neutral.content_hash(),
        "reason=tome_bonuses_enter_defs_hash"
    );
}

// ---------------------------------------------------------------------------
// 块三十四：两套 DefId 空间对齐闭环
// ---------------------------------------------------------------------------

/// 构造多表注入的内核冻结定义（内容层 → app 冻结边界）。
fn freeze_tables(tables: &DefinitionTables<'_>) -> FrozenDefinitions {
    let content = from_slk_tables(tables).expect("reason=from_slk_tables_ok");
    freeze_definitions(&content).expect("reason=freeze_definitions_ok")
}

#[test]
fn string_item_id_aligns_shelf_to_fnv_definition_space() {
    let fnv = definition_id("I001");
    // 货架行给出 `itemID` String 主键列（与 ItemData.itemID 同源）。
    let shelves = table(
        r#"{"records":[
      {"shelfID": 31, "shopID": 3, "itemDef": 9101, "itemID": "I001", "category": 1}
    ]}"#,
    );
    let items = table(r#"{"records":[{"itemID":"I001","HP":25}]}"#);
    let defs = freeze_tables(&DefinitionTables {
        items: Some(&items),
        shop_shelves: Some(&shelves),
        ..DefinitionTables::default()
    });
    // 货架 / 登记集合键统一到 FNV 权威定义空间（与 defs.items() 同空间）。
    assert_eq!(
        defs.item_shop().shelf(31).unwrap().item_def,
        fnv,
        "reason=string_item_id_aligns_shelf_to_fnv"
    );
    assert!(
        defs.item_shop().item_category(fnv).is_some(),
        "reason=registration_collections_share_fnv_key"
    );
    assert!(
        defs.items().get(&fnv).is_some(),
        "reason=item_definition_key_is_fnv"
    );
    assert!(
        defs.item_identity(fnv).is_some(),
        "reason=item_identity_hits_definition_by_settlement_key"
    );
    // 整数 9101 未登记别名时仍是另一空间、查不到定义（默认中性）。
    assert!(
        defs.item_identity(9101).is_none(),
        "reason=unbridged_integer_space_does_not_hit_definition"
    );
}

#[test]
fn def_id_alias_bridges_integer_space_to_fnv() {
    let fnv = definition_id("I001");
    let items = table(r#"{"records":[{"itemID":"I001","HP":25}]}"#);
    let aliases = table(r#"{"records":[{"defID":9101,"defKey":"I001"}]}"#);
    let defs = freeze_tables(&DefinitionTables {
        items: Some(&items),
        item_def_aliases: Some(&aliases),
        ..DefinitionTables::default()
    });
    assert_eq!(
        defs.item_shop().canonical_item_def(9101),
        fnv,
        "reason=alias_bridges_integer_to_fnv"
    );
    assert_eq!(
        defs.item_shop().canonical_item_def(9999),
        9999,
        "reason=unregistered_alias_keeps_original"
    );
    // 闭环：按结算用的整数 item_def 也能查到 FNV 空间的道具定义。
    assert!(
        defs.item_identity(9101).is_some(),
        "reason=item_identity_bridges_integer_settlement_key"
    );
    assert_eq!(
        defs.item_identity(9101),
        defs.item_identity(fnv),
        "reason=both_spaces_resolve_to_same_item_def"
    );
}

#[test]
fn alias_bridge_applies_to_all_integer_keyed_tables() {
    let fnv = definition_id("U001");
    let aliases = table(r#"{"records":[{"defID":9101,"defKey":"U001"}]}"#);
    let codes = table(r#"{"records":[{"unitDef":9101,"attackType":2,"armorType":3}]}"#);
    let drops = table(r#"{"records":[{"tableID":1,"setID":1,"itemDef":9101,"weight":5}]}"#);
    let camps = table(r#"{"records":[{"campID":1,"creepDefs":"9101"}]}"#);
    let defs = freeze_tables(&DefinitionTables {
        item_def_aliases: Some(&aliases),
        unit_combat_types: Some(&codes),
        drop_tables: Some(&drops),
        camp_scripts: Some(&camps),
        ..DefinitionTables::default()
    });
    // 单位类型码表：整数 9101 经别名桥接到 FNV。
    assert_eq!(
        defs.combat_type_codes(fnv),
        Some((2, 3)),
        "reason=unit_type_codes_key_bridged_to_fnv"
    );
    assert_eq!(
        defs.combat_type_codes(9101),
        None,
        "reason=integer_key_no_longer_registered_after_bridge"
    );
    // 掉落表条目键也桥接。
    let drop = defs.drop_tables().get(&1).unwrap();
    assert!(
        drop.sets.get(&1).unwrap().entries.contains_key(&fnv),
        "reason=drop_table_key_bridged_to_fnv"
    );
    // 营地脚本 creep_defs 也桥接。
    assert_eq!(
        defs.camp_scripts().get(&1).unwrap().creep_defs,
        vec![fnv],
        "reason=camp_script_creep_defs_bridged_to_fnv"
    );
}

#[test]
fn missing_alignment_tables_fall_back_to_neutral() {
    // 既无 String 主键列、又无别名表：整数空间原样、行为逐字节不变。
    let shelves = table(
        r#"{"records":[
      {"shelfID": 31, "shopID": 3, "itemDef": 9101, "category": 1}
    ]}"#,
    );
    let defs = freeze_tables(&DefinitionTables {
        shop_shelves: Some(&shelves),
        ..DefinitionTables::default()
    });
    assert_eq!(
        defs.item_shop().shelf(31).unwrap().item_def,
        9101,
        "reason=missing_string_key_falls_back_to_integer"
    );
    assert_eq!(
        defs.item_shop().canonical_item_def(9101),
        9101,
        "reason=empty_alias_table_keeps_original"
    );
    assert!(
        defs.item_shop().def_id_aliases.is_empty(),
        "reason=default_alias_table_is_empty"
    );
    // 内容身份对照：注入别名表后 defs_hash 改变。
    let aliases = table(r#"{"records":[{"defID":9101,"defKey":"I001"}]}"#);
    let aligned = freeze_tables(&DefinitionTables {
        shop_shelves: Some(&shelves),
        item_def_aliases: Some(&aliases),
        ..DefinitionTables::default()
    });
    assert_ne!(
        defs.content_hash(),
        aligned.content_hash(),
        "reason=alias_injection_changes_defs_hash"
    );
}
