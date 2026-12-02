//! 块三十四「两套 DefId 空间对齐」CPU 确定性回归。
//!
//! 块三十 / 三十二均如实登记「client 分段 DefId 与 app FNV DefId」/
//! 「货架 `item_def` 与 `defs.items()` FNV 定义空间」两套空间是否对齐属
//! 真值注入生效前提。本块在冻结定义层新增 `ItemShopDefinitions.
//! def_id_aliases` 桥接表（整数 `item_def` → FNV 权威定义 `DefId`）与
//! `FrozenDefinitions::item_identity`，让「道具定义」与「道具结算」两个
//! 身份归一：按结算用的 `item_def` 即可查到 `defs.items()` 的冻结定义。
//! 默认空表时 `canonical_item_def` 恒返回原值、既有行为逐字节不变
//! （ADR 0002）。
//!
//! 纯冻结定义层改动：无新增权威运行态字段 / 命令面 / proto / 快照
//! 形状变化，三版本号仍 16（不升）；`ItemShopDefinitions::hash` 新增
//! 编码段使 `defs_hash` / golden hash 布局必变。全部 fixture 为合成
//! 原创整数 `[待核]`、不读真实导出数据、不入库（ADR 0001 / 0004）。
//! 含 `CODEBUDDY.md §5` 形态①反向验证 + 元断言防退化，两处接线分别
//! 改坏验红。

use std::collections::BTreeMap;

use w3_core::{
    DefId, FrozenDefinitions, ItemDef, MatchConfig, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION,
    SimFixed, StaticWorld, synthetic_item_shop_definitions,
};

/// 整数空间（货架 / 道具实例 / 掉落表 / client 分段）用的合成 DefId。
const INTEGER_DEF: DefId = 9101;
/// FNV 权威定义空间（内容层 `definition_id()`）用的合成 DefId。
const FNV_DEF: DefId = 3_735_928_559;
/// 未登记的第三个 DefId。
const OTHER_DEF: DefId = 9999;

fn world() -> StaticWorld {
    StaticWorld::open_world(16, 16, SimFixed::ONE)
}

/// 含一件道具定义的冻结定义集合（键为 FNV 空间）。
fn defs(aliases: BTreeMap<DefId, DefId>) -> FrozenDefinitions {
    let item = ItemDef {
        hp_mod: 25,
        damage_mod: 3,
    };
    FrozenDefinitions::new(vec![], vec![], vec![(FNV_DEF, item)], vec![])
        .expect("reason=valid_frozen_definitions")
        .with_item_def_aliases(aliases)
}

fn aliases() -> BTreeMap<DefId, DefId> {
    BTreeMap::from([(INTEGER_DEF, FNV_DEF)])
}

fn match_with(aliases_map: BTreeMap<DefId, DefId>) -> RtsMatch {
    let frozen = defs(aliases_map);
    let content = frozen.content_hash();
    RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 7,
            logic_fps: 30,
            content_hash: content,
        },
        world(),
        frozen,
    )
}

// ---------------------------------------------------------------------------
// 默认中性 / 门控短路
// ---------------------------------------------------------------------------

#[test]
fn empty_alias_table_is_byte_identical() {
    let no_call = FrozenDefinitions::new(vec![], vec![], vec![], vec![])
        .expect("reason=valid_frozen_definitions");
    let empty = no_call.clone().with_item_def_aliases(BTreeMap::new());
    assert_eq!(
        no_call.content_hash(),
        empty.content_hash(),
        "reason=empty_alias_table_does_not_change_defs_hash"
    );
    assert_eq!(
        empty.item_shop().canonical_item_def(INTEGER_DEF),
        INTEGER_DEF,
        "reason=empty_table_keeps_original_def_id"
    );
    assert!(
        empty.item_shop().def_id_aliases.is_empty(),
        "reason=default_alias_table_is_empty"
    );
}

// ---------------------------------------------------------------------------
// 形态①纯函数 + 元断言
// ---------------------------------------------------------------------------

#[test]
fn canonical_resolution_pure_function_with_meta_assertion() {
    let mut shop = synthetic_item_shop_definitions();
    // 元断言：空表恒原值，防「缺陷态必失败」退化成恒真、也防中性行为被改坏。
    assert_eq!(
        shop.canonical_item_def(INTEGER_DEF),
        INTEGER_DEF,
        "reason=empty_table_is_identity"
    );
    assert_ne!(INTEGER_DEF, FNV_DEF, "reason=two_spaces_are_distinct");
    shop.def_id_aliases.insert(INTEGER_DEF, FNV_DEF);
    assert_eq!(
        shop.canonical_item_def(INTEGER_DEF),
        FNV_DEF,
        "reason=registered_alias_resolves_to_fnv"
    );
    assert_eq!(
        shop.canonical_item_def(OTHER_DEF),
        OTHER_DEF,
        "reason=unregistered_alias_keeps_original"
    );
}

// ---------------------------------------------------------------------------
// 闭环：按结算 item_def 查到 defs.items() 的道具定义
// ---------------------------------------------------------------------------

#[test]
fn alias_closes_two_space_gap_for_item_identity() {
    let unaligned = defs(BTreeMap::new());
    // 未对齐：整数空间查不到 FNV 空间的道具定义。
    assert!(
        unaligned.item_identity(INTEGER_DEF).is_none(),
        "reason=unbridged_integer_space_has_no_definition"
    );
    assert!(
        unaligned.item_identity(FNV_DEF).is_some(),
        "reason=fnv_space_hits_definition"
    );

    let aligned = defs(aliases());
    assert_eq!(
        aligned.item_shop().canonical_item_def(INTEGER_DEF),
        FNV_DEF,
        "reason=alias_registered"
    );
    // 闭环：整数空间与 FNV 空间解析到同一份冻结道具定义。
    assert!(
        aligned.item_identity(INTEGER_DEF).is_some(),
        "reason=integer_settlement_key_hits_definition"
    );
    assert_eq!(
        aligned.item_identity(INTEGER_DEF),
        aligned.item_identity(FNV_DEF),
        "reason=both_spaces_resolve_to_same_item_def"
    );
    assert_eq!(
        aligned.item_identity(INTEGER_DEF).unwrap().hp_mod,
        25,
        "reason=resolved_definition_carries_injected_hp_mod"
    );
}

#[test]
fn alias_table_enters_defs_hash_and_content_identity() {
    let empty = defs(BTreeMap::new());
    let aligned = defs(aliases());
    assert_ne!(
        empty.content_hash(),
        aligned.content_hash(),
        "reason=alias_table_enters_defs_hash"
    );
    // 别名目标变化同样改变定义身份（值也进 hash）。
    let other = defs(BTreeMap::from([(INTEGER_DEF, OTHER_DEF)]));
    assert_ne!(
        aligned.content_hash(),
        other.content_hash(),
        "reason=alias_value_enters_defs_hash"
    );
}

#[test]
fn version_numbers_stay_v16() {
    // 纯冻结定义层改动：不新增权威运行态字段、不升三版本号。
    assert_eq!(SNAPSHOT_VERSION, 16, "reason=snapshot_version_stays_16");
    assert_eq!(SIM_VERSION, 16, "reason=sim_version_stays_16");
}

// ---------------------------------------------------------------------------
// 快照往返 / 确定性 / 四处同步
// ---------------------------------------------------------------------------

#[test]
fn snapshot_roundtrip_preserves_alias_table() {
    let sim = match_with(aliases());
    let snapshot = sim.capture_snapshot();
    let expected = snapshot.content_hash;
    assert_eq!(
        snapshot.defs.item_shop().canonical_item_def(INTEGER_DEF),
        FNV_DEF,
        "reason=alias_table_is_in_snapshot_defs"
    );
    let restored =
        RtsMatch::restore_snapshot(snapshot, world(), expected).expect("reason=restore_ok");
    assert_eq!(
        restored
            .capture_snapshot()
            .defs
            .item_shop()
            .canonical_item_def(INTEGER_DEF),
        FNV_DEF,
        "reason=alias_table_survives_roundtrip"
    );
    assert_eq!(
        sim.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=hash_identical_after_roundtrip"
    );
}

#[test]
fn two_instances_are_deterministic() {
    let a = match_with(aliases());
    let b = match_with(aliases());
    assert_eq!(
        a.compute_state_hash(),
        b.compute_state_hash(),
        "reason=two_instances_same_hash"
    );
    assert_eq!(
        a.first_difference(&b),
        None,
        "reason=two_instances_identical"
    );
}

#[test]
fn alias_table_is_definition_identity_not_runtime_state() {
    // 别名表进 `defs_hash` / `content_hash` 快照头与状态哈希头（ADR 0002），
    // 但不新增权威运行态字段：差异诊断首先定位到 `content_hash`，
    // 而非 units / world 等运行态字段。
    let a = match_with(BTreeMap::new());
    let b = match_with(aliases());
    assert_ne!(
        a.compute_state_hash(),
        b.compute_state_hash(),
        "reason=alias_table_changes_content_identity_in_state_hash"
    );
    assert_eq!(
        a.first_difference(&b),
        Some("content_hash"),
        "reason=first_difference_locates_definition_identity_not_units"
    );
}
