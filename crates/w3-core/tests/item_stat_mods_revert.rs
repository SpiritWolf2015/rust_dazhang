//! 块三十六「道具属性修正回退」CPU 确定性回归。
//!
//! 块三十五打通了「道具真值注入 → 结算」，但登记了 `[取舍]`「获得/使用时
//! 一次性永久加成、不回退」（丢弃 / 售卖 / 移交源 / 死亡不回退）。本块
//! 在 `ItemInstanceState` 新增 `applied_damage_mod` / `applied_hp_mod`
//! 权威账本：应用时记实际生效值，失去持有时按账本经 `Settlement::
//! revert_stat_mod` 精确回退并清零，避免与科技 / 属性书共用的混合累加
//! 账本串账。
//!
//! **闭环范围**：丢弃 / 售卖 / 移交源三项回退；移交目标成对应用（仅
//! `Permanent`、消耗品留到使用时）。消耗品用完实例销毁属一次性永久加成、
//! 不回退；死亡经证据盘点确认语义自洽（道具移入 `death_bags` 未销毁、
//! 复活时 `unit.gameplay = death.gameplay` 把 `stat_mods` 与实例一并恢复），
//! 故不挂钩回退，不冒充缺陷。
//!
//! **四处同步 / 版本号**：账本进 `CreepCampState::hash`（逐实例显式编码）、
//! 快照（整体 `creep_camps` clone）、`first_difference`（新增
//! `creep_item_applied_mods` 独立诊断名）、`restore_snapshot`（整体 clone）；
//! 新增两个权威运行态字段联动三版本号 16→17（proto 线格式不动）。默认
//! 中性（无对齐定义 / 修正全 0 / 旧快照恢复实例账本 0）逐字节不变。
//! 全部 fixture 为合成原创整数 `[待核]`、不读真实导出数据、不入库
//! （ADR 0001 / 0004）。含 `CODEBUDDY.md §5` 形态①反向验证 + 元断言防退化。

use std::collections::BTreeSet;

use w3_core::{
    Command, CommandKind, DefId, EffectDef, EffectKind, EntityId, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, GroundItemState, ItemBag, ItemCategory, ItemDef,
    ItemInstanceState, MatchConfig, NeutralCategory, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION,
    ShopFixture, SimFixed, StaticWorld, synthetic_item_shop_definitions,
};

/// 主英雄（owner = 1，基础伤害 10）。
const HERO: u64 = 1;
/// 移交目标英雄（owner = 1）。
const ALLY: u64 = 2;
/// 地面物品实体 id。
const GROUND: u64 = 9_000_001;
/// 永久宝物实例 id。
const INSTANCE_P: u64 = 9_000_002;
/// 消耗品实例 id。
const INSTANCE_C: u64 = 9_000_003;
/// 整数空间（货架 / 实例）道具 DefId。
const ITEM_PERMANENT: DefId = 9501;
const ITEM_CONSUMABLE: DefId = 9502;
/// FNV 权威定义空间（内容层 `definition_id()`）道具 DefId。
const FNV_PERMANENT: DefId = 1_100_001;
const FNV_CONSUMABLE: DefId = 1_100_002;
/// 合成商店 id（`synthetic_item_shop_definitions` 默认 `shop_defs` 含 7）。
const SHOP: u32 = 7;

fn id(value: u64) -> EntityId {
    EntityId::new(value).unwrap()
}

fn world() -> StaticWorld {
    StaticWorld::open_world(16, 16, SimFixed::ONE)
}

fn no_op_effect() -> EffectDef {
    EffectDef {
        kind: EffectKind::Heal,
        amount: 0,
        duration_frames: 0,
    }
}

/// `aligned = true`：items 表用 FNV 键 + 别名表桥接（块三十四对齐）；
/// `aligned = false`：无 items 表、无别名 → 默认中性。
/// 同时注入售卖校验所需的商店坐标 / 价格（不改变定义层哈希真值口径，
/// 全部为合成原创整数 `[待核]`）。
fn defs(aligned: bool) -> FrozenDefinitions {
    let mut shop = synthetic_item_shop_definitions();
    shop.item_categories
        .insert(ITEM_PERMANENT, ItemCategory::Permanent);
    shop.item_categories
        .insert(ITEM_CONSUMABLE, ItemCategory::Consumable);
    shop.shops.insert(
        SHOP,
        ShopFixture {
            shop: SHOP,
            x: SimFixed::ONE.raw(),
            y: 0,
            interact_radius_raw: 0,
            shelf_ids: BTreeSet::new(),
        },
    );
    shop.shop_defs.insert(SHOP);
    shop.item_sell_prices.insert(ITEM_PERMANENT, 50);
    shop.item_sell_prices.insert(ITEM_CONSUMABLE, 30);
    let items = if aligned {
        shop.def_id_aliases.insert(ITEM_PERMANENT, FNV_PERMANENT);
        shop.def_id_aliases.insert(ITEM_CONSUMABLE, FNV_CONSUMABLE);
        vec![
            (
                FNV_PERMANENT,
                ItemDef {
                    hp_mod: 20,
                    damage_mod: 5,
                },
            ),
            (
                FNV_CONSUMABLE,
                ItemDef {
                    hp_mod: 7,
                    damage_mod: 0,
                },
            ),
        ]
    } else {
        Vec::new()
    };
    FrozenDefinitions::new(vec![], vec![], items, vec![])
        .expect("reason=valid_frozen_definitions")
        .with_item_shop(shop)
}

fn spawn(sim: &mut RtsMatch, sequence: u32, player: u8, hp: i64, damage: i64) {
    sim.submit_command(Command::new(
        Frame::new(0),
        player,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::ONE,
            y: SimFixed::ZERO,
            hp,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: damage,
            attack_range: SimFixed::from_int(100).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    ))
    .expect("reason=valid_spawn");
}

/// frame-0 两个实体按 `PlayerId → Sequence` 稳定排序：
/// id1 = HERO(owner1) / id2 = ALLY(owner1)。
fn match_with(aligned: bool) -> (RtsMatch, u64) {
    let frozen = defs(aligned);
    let content = frozen.content_hash();
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 7,
            logic_fps: 30,
            content_hash: content,
        },
        world(),
        frozen,
    );
    spawn(&mut sim, 1, 1, 100, 10);
    spawn(&mut sim, 2, 1, 100, 0);
    sim.step();
    (sim, content)
}

/// 经真实快照 / 恢复路径注入一件无主地面物品（同点，拾取半径内）。
fn with_ground(sim: RtsMatch, content: u64, item_def: DefId, instance: u64) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    let pos = SimFixed::ONE.raw();
    snapshot.creep_camps.ground_items.insert(
        id(GROUND),
        GroundItemState {
            item_def,
            camp: 0,
            x: pos,
            y: 0,
            instance: id(instance),
        },
    );
    snapshot.creep_camps.item_instances.insert(
        id(instance),
        ItemInstanceState {
            item_def,
            charges: 1,
            cooldown_frames: 0,
            effect: no_op_effect(),
            holder: None,
            slot: None,
            applied_damage_mod: 0,
            applied_hp_mod: 0,
        },
    );
    snapshot
        .creep_camps
        .neutral
        .insert(id(GROUND), NeutralCategory::GroundItemOwnerless);
    RtsMatch::restore_snapshot(snapshot, world(), content).expect("reason=restore_ok")
}

/// 经真实快照 / 恢复路径给 HERO 注入六格背包与一个持有实例。
/// `ledger` 允许构造「账本已记账」的旧状态，用于 `first_difference` 诊断。
fn with_bag(
    sim: RtsMatch,
    content: u64,
    item_def: DefId,
    instance: u64,
    charges: u32,
    ledger: (i64, i64),
) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    let mut bag = ItemBag::default();
    bag.set(0, Some(id(instance)));
    snapshot.item_shop.bags.insert(id(HERO), bag);
    snapshot.creep_camps.item_instances.insert(
        id(instance),
        ItemInstanceState {
            item_def,
            charges,
            cooldown_frames: 0,
            effect: no_op_effect(),
            holder: Some(id(HERO)),
            slot: Some(0),
            applied_damage_mod: ledger.0,
            applied_hp_mod: ledger.1,
        },
    );
    RtsMatch::restore_snapshot(snapshot, world(), content).expect("reason=restore_ok")
}

fn act(sim: &mut RtsMatch, frame: u64, kind: GameplayCommandKind) {
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(frame),
        1,
        frame as u32,
        kind,
    ))
    .expect("reason=valid_gameplay_command");
    sim.step();
}

fn pickup(sim: &mut RtsMatch, frame: u64, ground_key: u64) {
    act(
        sim,
        frame,
        GameplayCommandKind::PickupGroundItem {
            hero: id(HERO),
            ground_item: id(ground_key),
        },
    );
}

fn drop_item(sim: &mut RtsMatch, frame: u64, instance: u64) {
    act(
        sim,
        frame,
        GameplayCommandKind::DropItem {
            hero: id(HERO),
            instance: id(instance),
        },
    );
}

fn sell_item(sim: &mut RtsMatch, frame: u64, instance: u64) {
    act(
        sim,
        frame,
        GameplayCommandKind::SellItem {
            hero: id(HERO),
            instance: id(instance),
            shop: SHOP,
        },
    );
}

fn use_item(sim: &mut RtsMatch, frame: u64, instance: u64) {
    act(
        sim,
        frame,
        GameplayCommandKind::UseItem {
            hero: id(HERO),
            instance: id(instance),
            target: EntityId::NONE,
        },
    );
}

fn transfer(sim: &mut RtsMatch, frame: u64, instance: u64) {
    act(
        sim,
        frame,
        GameplayCommandKind::TransferItem {
            from_hero: id(HERO),
            to_hero: id(ALLY),
            instance: id(instance),
        },
    );
}

fn mods_of(sim: &RtsMatch, entity: u64) -> (i64, i64) {
    let record = sim
        .capture_snapshot()
        .positions
        .into_iter()
        .find(|record| record.entity == entity)
        .expect("reason=entity_exists");
    (
        record.gameplay.stat_mods.damage,
        record.gameplay.stat_mods.max_hp,
    )
}

fn ledger(sim: &RtsMatch, instance: u64) -> (i64, i64) {
    sim.capture_snapshot()
        .creep_camps
        .item_instances
        .get(&id(instance))
        .map(|state| (state.applied_damage_mod, state.applied_hp_mod))
        .unwrap_or((0, 0))
}

fn instance_exists(sim: &RtsMatch, instance: u64) -> bool {
    sim.capture_snapshot()
        .creep_camps
        .item_instances
        .contains_key(&id(instance))
}

// ---------------------------------------------------------------------------
// 默认中性 / 形态①元断言
// ---------------------------------------------------------------------------

#[test]
fn neutral_definitions_never_write_or_revert() {
    assert!(
        defs(false).item_identity(ITEM_PERMANENT).is_none(),
        "reason=meta_neutral_has_no_definition"
    );
    let (sim, content) = match_with(false);
    let mut sim = with_ground(sim, content, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut sim, 1, GROUND);
    assert_eq!(mods_of(&sim, HERO), (0, 0), "reason=neutral_writes_nothing");
    assert_eq!(
        ledger(&sim, INSTANCE_P),
        (0, 0),
        "reason=neutral_ledger_empty"
    );
    // 中性实例账本为 0：丢弃 MUST NOT 误减 stat_mods。
    drop_item(&mut sim, 2, INSTANCE_P);
    assert_eq!(
        mods_of(&sim, HERO),
        (0, 0),
        "reason=neutral_drop_does_not_underflow"
    );
}

#[test]
fn aligned_vs_neutral_ab_with_meta_assertion() {
    assert_eq!(
        defs(true).item_identity(ITEM_PERMANENT).unwrap().hp_mod,
        20,
        "reason=meta_aligned_has_definition"
    );
    let (n, nc) = match_with(false);
    let mut n = with_ground(n, nc, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut n, 1, GROUND);
    let (a, ac) = match_with(true);
    let mut a = with_ground(a, ac, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut a, 1, GROUND);
    assert_eq!(mods_of(&n, HERO), (0, 0), "reason=neutral_writes_nothing");
    assert_eq!(
        mods_of(&a, HERO),
        (5, 20),
        "reason=aligned_writes_both_mods"
    );
    assert_eq!(
        ledger(&a, INSTANCE_P),
        (5, 20),
        "reason=aligned_records_ledger"
    );
    assert_ne!(
        mods_of(&n, HERO),
        mods_of(&a, HERO),
        "reason=injection_is_observable"
    );
}

// ---------------------------------------------------------------------------
// 丢弃 / 售卖 / 移交：回退闭环
// ---------------------------------------------------------------------------

#[test]
fn pickup_records_ledger_and_stat_mods() {
    let (sim, content) = match_with(true);
    let mut sim = with_ground(sim, content, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut sim, 1, GROUND);
    assert_eq!(mods_of(&sim, HERO), (5, 20));
    assert_eq!(ledger(&sim, INSTANCE_P), (5, 20));
}

#[test]
fn drop_reverts_and_clears_ledger() {
    let (sim, content) = match_with(true);
    let mut sim = with_ground(sim, content, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut sim, 1, GROUND);
    drop_item(&mut sim, 2, INSTANCE_P);
    assert_eq!(mods_of(&sim, HERO), (0, 0), "reason=drop_reverts_stat_mods");
    assert_eq!(
        ledger(&sim, INSTANCE_P),
        (0, 0),
        "reason=drop_clears_ledger"
    );
    assert!(
        instance_exists(&sim, INSTANCE_P),
        "reason=drop_keeps_instance"
    );
}

#[test]
fn drop_then_repickup_reapplies_once() {
    let (sim, content) = match_with(true);
    let mut sim = with_ground(sim, content, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut sim, 1, GROUND);
    drop_item(&mut sim, 2, INSTANCE_P);
    assert_eq!(
        mods_of(&sim, HERO),
        (0, 0),
        "reason=drop_reverted_before_repickup"
    );
    // 丢弃后地面物品的 key 变为实例 id（`submit_drop` 用 instance_id 登记）。
    pickup(&mut sim, 3, INSTANCE_P);
    assert_eq!(
        mods_of(&sim, HERO),
        (5, 20),
        "reason=repickup_reapplies_exactly_once"
    );
    assert_eq!(ledger(&sim, INSTANCE_P), (5, 20));
}

#[test]
fn sell_reverts_before_instance_destroy() {
    let (sim, content) = match_with(true);
    let mut sim = with_ground(sim, content, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut sim, 1, GROUND);
    sell_item(&mut sim, 2, INSTANCE_P);
    assert_eq!(mods_of(&sim, HERO), (0, 0), "reason=sell_reverts_stat_mods");
    assert!(
        !instance_exists(&sim, INSTANCE_P),
        "reason=sell_destroys_instance"
    );
}

#[test]
fn transfer_pairs_source_revert_with_target_apply() {
    let (sim, content) = match_with(true);
    let mut sim = with_ground(sim, content, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut sim, 1, GROUND);
    transfer(&mut sim, 2, INSTANCE_P);
    assert_eq!(
        mods_of(&sim, HERO),
        (0, 0),
        "reason=transfer_source_reverted"
    );
    assert_eq!(
        mods_of(&sim, ALLY),
        (5, 20),
        "reason=transfer_target_applied"
    );
    assert_eq!(
        ledger(&sim, INSTANCE_P),
        (5, 20),
        "reason=ledger_follows_instance_identity"
    );
}

#[test]
fn transfer_consumable_does_not_early_apply() {
    let (sim, content) = match_with(true);
    let mut sim = with_bag(sim, content, ITEM_CONSUMABLE, INSTANCE_C, 1, (0, 0));
    transfer(&mut sim, 1, INSTANCE_C);
    assert_eq!(mods_of(&sim, HERO), (0, 0));
    assert_eq!(
        mods_of(&sim, ALLY),
        (0, 0),
        "reason=consumable_not_early_applied_on_transfer"
    );
    assert_eq!(ledger(&sim, INSTANCE_C), (0, 0));
}

#[test]
fn consumable_use_keeps_permanent_bonus() {
    let (sim, content) = match_with(true);
    let mut sim = with_bag(sim, content, ITEM_CONSUMABLE, INSTANCE_C, 1, (0, 0));
    use_item(&mut sim, 1, INSTANCE_C);
    assert_eq!(mods_of(&sim, HERO), (0, 7), "reason=use_applies_hp_mod");
    assert!(
        !instance_exists(&sim, INSTANCE_C),
        "reason=consumable_instance_destroyed"
    );
    // 一次性永久加成、不回退（道具已消耗、无失去持有路径）。
    assert_eq!(mods_of(&sim, HERO), (0, 7), "reason=bonus_is_permanent");
}

#[test]
fn ledger_is_idempotent_on_second_apply() {
    // 充能 2 的消耗品使用两次：第二次使用 MUST NOT 重复累加（账本非 0 幂等跳过）。
    let (sim, content) = match_with(true);
    let mut sim = with_bag(sim, content, ITEM_CONSUMABLE, INSTANCE_C, 2, (0, 0));
    use_item(&mut sim, 1, INSTANCE_C);
    assert_eq!(mods_of(&sim, HERO), (0, 7));
    assert_eq!(ledger(&sim, INSTANCE_C), (0, 7));
    use_item(&mut sim, 2, INSTANCE_C);
    assert_eq!(
        mods_of(&sim, HERO),
        (0, 7),
        "reason=second_use_does_not_double_apply"
    );
}

// ---------------------------------------------------------------------------
// 四处同步 / 确定性 / 快照 / 版本号
// ---------------------------------------------------------------------------

#[test]
fn ledger_survives_snapshot_roundtrip() {
    let (sim, content) = match_with(true);
    let mut sim = with_ground(sim, content, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut sim, 1, GROUND);
    let snapshot = sim.capture_snapshot();
    let expected = snapshot.content_hash;
    let restored =
        RtsMatch::restore_snapshot(snapshot, world(), expected).expect("reason=restore_ok");
    assert_eq!(mods_of(&restored, HERO), mods_of(&sim, HERO));
    assert_eq!(ledger(&restored, INSTANCE_P), ledger(&sim, INSTANCE_P));
    assert_eq!(
        sim.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=hash_identical_after_roundtrip"
    );
}

#[test]
fn first_difference_locates_applied_mods() {
    let (a, ac) = match_with(true);
    let a = with_bag(a, ac, ITEM_PERMANENT, INSTANCE_P, 1, (0, 0));
    let (b, bc) = match_with(true);
    let b = with_bag(b, bc, ITEM_PERMANENT, INSTANCE_P, 1, (5, 20));
    assert_eq!(
        a.first_difference(&b),
        Some("creep_item_applied_mods"),
        "reason=ledger_has_independent_diagnostic_name"
    );
}

#[test]
fn two_instances_are_deterministic() {
    let (a, ac) = match_with(true);
    let mut a = with_ground(a, ac, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut a, 1, GROUND);
    let (b, bc) = match_with(true);
    let mut b = with_ground(b, bc, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut b, 1, GROUND);
    assert_eq!(a.compute_state_hash(), b.compute_state_hash());
    assert_eq!(
        a.first_difference(&b),
        None,
        "reason=two_instances_identical"
    );
}

#[test]
fn hash_includes_applied_mods() {
    let (a, ac) = match_with(true);
    let a = with_bag(a, ac, ITEM_PERMANENT, INSTANCE_P, 1, (0, 0));
    let (b, bc) = match_with(true);
    let b = with_bag(b, bc, ITEM_PERMANENT, INSTANCE_P, 1, (5, 20));
    assert_ne!(
        a.compute_state_hash(),
        b.compute_state_hash(),
        "reason=ledger_enters_state_hash"
    );
}

#[test]
fn version_numbers_are_v19() {
    // 新增两个权威运行态字段联动三版本号 16→17（PROTOCOL_VERSION 由 w3-net 侧断言）。
    assert_eq!(SNAPSHOT_VERSION, 20, "reason=snapshot_version_v19");
    assert_eq!(SIM_VERSION, 20, "reason=sim_version_v19");
}
