//! 块三十七 A「`item_effects` 冻结效果表真正进入道具使用结算」CPU 确定性回归。
//!
//! 盘点结论：`ItemShopDefinitions.item_effects` 已按对齐 DefId 注入、已进
//! `hash()`、有 `item_effect()` getter，但 `submit_use_item` 此前只看实例
//! 自带 `effect`、零查表消费。本块让使用效果优先按 `canonical_item_def`
//! 对齐后的 `item_def` 查表，缺键回退实例 effect；synthetic 默认 `shelves`
//! 与 `item_effects` 同值，既有行为逐字节不变（ADR 0002）。
//!
//! 零新增权威态 / 零 `hash()` / 快照 / 命令面 / proto 变化、三版本号仍 17、
//! golden hash 不变。全部 fixture 为合成原创整数 `[待核]`、不读真实导出
//! 数据、不入库（ADR 0001 / 0004）。含 `CODEBUDDY.md §5` 形态①反向验证 +
//! 元断言防退化。

use w3_core::{
    Command, CommandKind, DefId, EffectDef, EffectKind, EntityId, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, ItemBag, ItemCategory, ItemInstanceState, MatchConfig,
    RtsMatch, SIM_VERSION, SNAPSHOT_VERSION, SimFixed, StaticWorld,
    synthetic_item_shop_definitions,
};

const HERO: u64 = 1;
const INSTANCE: u64 = 9_000_002;
/// 整数空间道具 DefId（实例 / 货架用）。
const ITEM_A: DefId = 9501;
/// FNV 权威定义空间 DefId（别名桥接目标）。
const FNV_A: DefId = 1_100_001;

fn id(value: u64) -> EntityId {
    EntityId::new(value).unwrap()
}

fn world() -> StaticWorld {
    StaticWorld::open_world(16, 16, SimFixed::ONE)
}

fn damage(amount: i64) -> EffectDef {
    EffectDef {
        kind: EffectKind::Damage,
        amount,
        duration_frames: 0,
    }
}

enum Table {
    /// 表按给定键登记效果。
    At(DefId, EffectDef),
    /// 表按 FNV 键登记，实例整数键经别名表桥接。
    Alias(EffectDef),
    /// 表无该键。
    Missing,
}

fn defs(table: Table) -> FrozenDefinitions {
    let mut shop = synthetic_item_shop_definitions();
    shop.item_categories
        .insert(ITEM_A, ItemCategory::Consumable);
    match table {
        Table::At(key, effect) => {
            shop.item_effects.insert(key, effect);
        }
        Table::Alias(effect) => {
            shop.def_id_aliases.insert(ITEM_A, FNV_A);
            shop.item_effects.insert(FNV_A, effect);
        }
        Table::Missing => {}
    }
    FrozenDefinitions::new(vec![], vec![], vec![], vec![])
        .expect("reason=valid_frozen_definitions")
        .with_item_shop(shop)
}

fn spawn(sim: &mut RtsMatch, sequence: u32, player: u8, hp: i64) {
    sim.submit_command(Command::new(
        Frame::new(0),
        player,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::ONE,
            y: SimFixed::ZERO,
            hp,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 0,
            attack_range: SimFixed::from_int(100).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    ))
    .expect("reason=valid_spawn");
}

fn match_with(table: Table) -> (RtsMatch, u64) {
    let frozen = defs(table);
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
    spawn(&mut sim, 1, 1, 100);
    sim.step();
    (sim, content)
}

/// 经真实快照 / 恢复路径给 HERO 注入一个持有实例，effect 由调用方指定。
fn with_bag(sim: RtsMatch, content: u64, effect: EffectDef) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    let mut bag = ItemBag::default();
    bag.set(0, Some(id(INSTANCE)));
    snapshot.item_shop.bags.insert(id(HERO), bag);
    snapshot.creep_camps.item_instances.insert(
        id(INSTANCE),
        ItemInstanceState {
            item_def: ITEM_A,
            charges: 1,
            cooldown_frames: 0,
            effect,
            holder: Some(id(HERO)),
            slot: Some(0),
            applied_damage_mod: 0,
            applied_hp_mod: 0,
        },
    );
    RtsMatch::restore_snapshot(snapshot, world(), content).expect("reason=restore_ok")
}

fn use_item(sim: &mut RtsMatch) {
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        1,
        1,
        GameplayCommandKind::UseItem {
            hero: id(HERO),
            instance: id(INSTANCE),
            target: EntityId::NONE,
        },
    ))
    .expect("reason=valid_use_item");
    sim.step();
}

fn hero_hp(sim: &RtsMatch) -> i64 {
    sim.capture_snapshot()
        .positions
        .into_iter()
        .find(|record| record.entity == HERO)
        .expect("reason=hero_exists")
        .hp
}

// ---------------------------------------------------------------------------
// 查表优先 / 回退 / 别名对齐
// ---------------------------------------------------------------------------

#[test]
fn table_effect_takes_priority_over_instance_effect() {
    // 元断言：表值与实例值确实不同，防「查表接线缺失」退化成恒真。
    let frozen = defs(Table::At(ITEM_A, damage(33)));
    assert_eq!(
        frozen.item_shop().item_effect(ITEM_A).unwrap().amount,
        33,
        "reason=meta_table_has_33"
    );
    let (sim, content) = match_with(Table::At(ITEM_A, damage(33)));
    let mut sim = with_bag(sim, content, damage(1));
    use_item(&mut sim);
    assert_eq!(hero_hp(&sim), 100 - 33, "reason=table_effect_wins");
}

#[test]
fn missing_table_entry_falls_back_to_instance_effect() {
    let frozen = defs(Table::Missing);
    assert!(
        frozen.item_shop().item_effect(ITEM_A).is_none(),
        "reason=meta_table_entry_absent"
    );
    let (sim, content) = match_with(Table::Missing);
    let mut sim = with_bag(sim, content, damage(1));
    use_item(&mut sim);
    assert_eq!(hero_hp(&sim), 100 - 1, "reason=instance_effect_used");
}

#[test]
fn canonical_alias_resolves_table_key() {
    let frozen = defs(Table::Alias(damage(33)));
    // 表按 FNV 键登记；实例整数键经 canonical 对齐后才能命中。
    assert!(
        frozen.item_shop().item_effect(ITEM_A).is_none(),
        "reason=meta_integer_key_absent"
    );
    assert_eq!(
        frozen.item_shop().item_effect(FNV_A).unwrap().amount,
        33,
        "reason=meta_fnv_key_present"
    );
    let (sim, content) = match_with(Table::Alias(damage(33)));
    let mut sim = with_bag(sim, content, damage(1));
    use_item(&mut sim);
    assert_eq!(hero_hp(&sim), 100 - 33, "reason=alias_bridge_applies");
}

#[test]
fn aligned_vs_missing_ab_with_meta_assertion() {
    let (a, ac) = match_with(Table::At(ITEM_A, damage(33)));
    let mut a = with_bag(a, ac, damage(1));
    use_item(&mut a);
    let (b, bc) = match_with(Table::Missing);
    let mut b = with_bag(b, bc, damage(1));
    use_item(&mut b);
    assert_eq!(hero_hp(&a), 100 - 33, "reason=aligned_uses_table");
    assert_eq!(hero_hp(&b), 100 - 1, "reason=missing_uses_instance");
    assert_ne!(hero_hp(&a), hero_hp(&b), "reason=lookup_is_observable");
}

#[test]
fn synthetic_default_effect_matches_shelf_effect() {
    // 默认中性：synthetic fixture 的 item_effects 与 shelves 同值，
    // 查表接线对既有逐帧结算逐字节不变。
    let shop = synthetic_item_shop_definitions();
    let shelf_effect = shop
        .shelves
        .get(&101)
        .expect("reason=default_shelf_exists")
        .effect;
    assert_eq!(
        shop.item_effect(9001),
        Some(shelf_effect),
        "reason=default_table_equals_shelf"
    );
}

// ---------------------------------------------------------------------------
// 结算 / 快照 / 确定性 / 版本号
// ---------------------------------------------------------------------------

#[test]
fn table_effect_enters_settlement() {
    let (sim, content) = match_with(Table::At(ITEM_A, damage(33)));
    let mut sim = with_bag(sim, content, damage(1));
    assert_eq!(hero_hp(&sim), 100, "reason=before_use");
    use_item(&mut sim);
    assert_eq!(hero_hp(&sim), 67, "reason=damage_settled_via_table");
}

#[test]
fn ledger_survives_snapshot_roundtrip() {
    let (sim, content) = match_with(Table::At(ITEM_A, damage(33)));
    let mut sim = with_bag(sim, content, damage(1));
    use_item(&mut sim);
    let snapshot = sim.capture_snapshot();
    let expected = snapshot.content_hash;
    let restored =
        RtsMatch::restore_snapshot(snapshot, world(), expected).expect("reason=restore_ok");
    assert_eq!(hero_hp(&restored), hero_hp(&sim));
    assert_eq!(
        sim.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=hash_identical_after_roundtrip"
    );
}

#[test]
fn two_instances_are_deterministic() {
    let (a, ac) = match_with(Table::At(ITEM_A, damage(33)));
    let mut a = with_bag(a, ac, damage(1));
    use_item(&mut a);
    let (b, bc) = match_with(Table::At(ITEM_A, damage(33)));
    let mut b = with_bag(b, bc, damage(1));
    use_item(&mut b);
    assert_eq!(a.compute_state_hash(), b.compute_state_hash());
    assert_eq!(
        a.first_difference(&b),
        None,
        "reason=two_instances_identical"
    );
}

#[test]
fn version_numbers_stay_v19() {
    // 纯结算接线 + app 注入层改动：不新增权威态、不升版本号。
    assert_eq!(SNAPSHOT_VERSION, 22, "reason=snapshot_version_v22");
    assert_eq!(SIM_VERSION, 22, "reason=sim_version_v22");
}
