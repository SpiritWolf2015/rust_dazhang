//! 块三十五「道具定义属性修正真正进入结算」CPU 确定性回归。
//!
//! 块三十四闭环了「两套 DefId 空间对齐」：`FrozenDefinitions::
//! item_identity()` 可按结算用的 `item_def` 查到 FNV 空间的 `ItemDef`。
//! 但 `ItemDef.hp_mod` / `damage_mod` 此前**无任何结算消费点**（仅进
//! `defs_hash` / 装配），`Settlement::apply_stat_mod` 只在 `apply_upgrade`
//! （科技）被调用。本块让道具定义的修正沿 `item_identity()` 经结算服务
//! 落到持有英雄的既有权威态 `stat_mods.damage` / `stat_mods.max_hp`
//! （攻击结算 / 治疗封顶已消费这两字段），打通「真值注入 → 结算」。
//!
//! **落点（类别互斥、无重复）**：永久宝物
//! （`ItemCategory::Permanent`）在拾取 / 购买完成获得时应用；消耗品
//! （`ItemCategory::Consumable`，含属性书）在 `submit_use_item` 使用时
//! 应用（与 `tome_bonus` 同位置）。丢弃 / 售卖 / 移交源 / 死亡不回退、
//! 属登记 `[取舍]`「获得/使用时一次性永久加成」，与块三十二属性书同款。
//!
//! **零新增权威态字段 / 零版本号变化 / golden hash 不变**：复用块三十二
//! 已完成四处同步的 `stat_mods`，不改任何 `hash()` / 快照形状，
//! 三版本号仍 16。默认中性（无对齐定义或修正全 0）逐字节不变
//! （ADR 0002）。全部 fixture 为合成原创整数 `[待核]`、不读真实导出
//! 数据、不入库（ADR 0001 / 0004）。含 `CODEBUDDY.md §5` 形态①反向
//! 验证 + 元断言防退化，两处接线分别改坏验红。

use w3_core::{
    Command, CommandKind, DefId, EffectDef, EffectKind, EntityId, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, GroundItemState, ItemBag, ItemCategory, ItemDef,
    ItemInstanceState, ItemShopDefinitions, MatchConfig, NeutralCategory, RtsMatch, SIM_VERSION,
    SNAPSHOT_VERSION, SimFixed, StaticWorld, synthetic_item_shop_definitions,
};

/// 持包 / 攻击英雄（owner = 1，基础伤害 10）。
const HERO: u64 = 1;
/// 靶子（owner = 2）。
const TARGET: u64 = 2;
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

fn id(value: u64) -> EntityId {
    EntityId::new(value).unwrap()
}

fn world() -> StaticWorld {
    StaticWorld::open_world(16, 16, SimFixed::ONE)
}

fn base_shop() -> ItemShopDefinitions {
    let mut shop = synthetic_item_shop_definitions();
    shop.item_categories
        .insert(ITEM_PERMANENT, ItemCategory::Permanent);
    shop.item_categories
        .insert(ITEM_CONSUMABLE, ItemCategory::Consumable);
    shop
}

/// `aligned = true`：items 表用 FNV 键 + 别名表桥接（块三十四对齐）；
/// `aligned = false`：无 items 表、无别名 → 默认中性。
fn defs(aligned: bool) -> FrozenDefinitions {
    let mut shop = base_shop();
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

/// frame-0 装配两个实体（player 1 先执行 → id 1 = HERO；player 2 → id 2）。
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
    spawn(&mut sim, 2, 2, 1000, 0);
    sim.step();
    (sim, content)
}

fn no_op_effect() -> EffectDef {
    EffectDef {
        kind: EffectKind::Heal,
        amount: 0,
        duration_frames: 0,
    }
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
fn with_bag(sim: RtsMatch, content: u64, item_def: DefId, instance: u64) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    let mut bag = ItemBag::default();
    bag.set(0, Some(id(instance)));
    snapshot.item_shop.bags.insert(id(HERO), bag);
    snapshot.creep_camps.item_instances.insert(
        id(instance),
        ItemInstanceState {
            item_def,
            charges: 1,
            cooldown_frames: 0,
            effect: no_op_effect(),
            holder: Some(id(HERO)),
            slot: Some(0),
            applied_damage_mod: 0,
            applied_hp_mod: 0,
        },
    );
    RtsMatch::restore_snapshot(snapshot, world(), content).expect("reason=restore_ok")
}

fn pickup(sim: &mut RtsMatch) {
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        1,
        1,
        GameplayCommandKind::PickupGroundItem {
            hero: id(HERO),
            ground_item: id(GROUND),
        },
    ))
    .expect("reason=valid_pickup");
    sim.step();
}

fn use_item(sim: &mut RtsMatch, instance: u64) {
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        1,
        1,
        GameplayCommandKind::UseItem {
            hero: id(HERO),
            instance: id(instance),
            target: EntityId::NONE,
        },
    ))
    .expect("reason=valid_use_item");
    sim.step();
}

fn hero_mods(sim: &RtsMatch) -> (i64, i64) {
    let record = sim
        .capture_snapshot()
        .positions
        .into_iter()
        .find(|record| record.entity == HERO)
        .expect("reason=hero_exists");
    (
        record.gameplay.stat_mods.damage,
        record.gameplay.stat_mods.max_hp,
    )
}

fn target_hp(sim: &RtsMatch) -> i64 {
    sim.capture_snapshot()
        .positions
        .into_iter()
        .find(|record| record.entity == TARGET)
        .expect("reason=target_exists")
        .hp
}

// ---------------------------------------------------------------------------
// 默认中性 / 形态①元断言
// ---------------------------------------------------------------------------

#[test]
fn neutral_definitions_leave_stat_mods_unchanged() {
    let (sim, content) = match_with(false);
    let mut sim = with_ground(sim, content, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut sim);
    assert_eq!(
        hero_mods(&sim),
        (0, 0),
        "reason=missing_item_identity_does_not_write_stat_mods"
    );
}

#[test]
fn aligned_vs_neutral_ab_with_meta_assertion() {
    // 元断言：中性态 item_identity 返回 None、对齐态返回定义，
    // 防「缺陷态必失败」退化成恒真。
    assert!(
        defs(false).item_identity(ITEM_PERMANENT).is_none(),
        "reason=meta_neutral_has_no_definition"
    );
    assert_eq!(
        defs(true).item_identity(ITEM_PERMANENT).unwrap().hp_mod,
        20,
        "reason=meta_aligned_has_definition"
    );
    // A-B 对照：同样拾取，中性不写、对齐写入。
    let (n, nc) = match_with(false);
    let mut n = with_ground(n, nc, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut n);
    let (a, ac) = match_with(true);
    let mut a = with_ground(a, ac, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut a);
    assert_eq!(hero_mods(&n), (0, 0), "reason=neutral_writes_nothing");
    assert_eq!(hero_mods(&a), (5, 20), "reason=aligned_writes_both_mods");
    assert_ne!(
        hero_mods(&n),
        hero_mods(&a),
        "reason=injection_is_observable"
    );
}

// ---------------------------------------------------------------------------
// 拾取 / 使用：类别互斥落地
// ---------------------------------------------------------------------------

#[test]
fn pickup_permanent_item_applies_stat_mods() {
    let (sim, content) = match_with(true);
    let mut sim = with_ground(sim, content, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut sim);
    assert_eq!(
        hero_mods(&sim),
        (5, 20),
        "reason=permanent_item_hp_and_damage_mods_applied_on_pickup"
    );
}

#[test]
fn use_consumable_item_applies_stat_mods() {
    let (sim, content) = match_with(true);
    let mut sim = with_bag(sim, content, ITEM_CONSUMABLE, INSTANCE_C);
    use_item(&mut sim, INSTANCE_C);
    assert_eq!(
        hero_mods(&sim),
        (0, 7),
        "reason=consumable_item_hp_mod_applied_on_use"
    );
}

#[test]
fn category_mutex_prevents_double_application() {
    // 永久宝物走「使用」路径：category != Consumable → 不应用。
    let (sim, content) = match_with(true);
    let mut sim = with_bag(sim, content, ITEM_PERMANENT, INSTANCE_P);
    use_item(&mut sim, INSTANCE_P);
    assert_eq!(
        hero_mods(&sim),
        (0, 0),
        "reason=permanent_item_not_applied_on_use"
    );
    // 消耗品走「拾取」路径：category != Permanent → 不应用。
    let (sim2, content2) = match_with(true);
    let mut sim2 = with_ground(sim2, content2, ITEM_CONSUMABLE, INSTANCE_C);
    pickup(&mut sim2);
    assert_eq!(
        hero_mods(&sim2),
        (0, 0),
        "reason=consumable_item_not_applied_on_pickup"
    );
}

#[test]
fn applied_damage_mod_enters_attack_settlement() {
    let (sim, content) = match_with(true);
    let mut sim = with_ground(sim, content, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut sim);
    // 攻击结算读 `attack_damage + stat_mods.damage` = 10 + 5 = 15。
    sim.submit_command(Command::new(
        Frame::new(2),
        1,
        1,
        CommandKind::Attack {
            attacker: id(HERO),
            target: id(TARGET),
        },
    ))
    .expect("reason=valid_attack");
    sim.step();
    assert_eq!(
        target_hp(&sim),
        1000 - 15,
        "reason=damage_mod_reaches_settled_damage"
    );
    // 中性对照：无定义时伤害仍为基础 10。
    let (mut neutral, nc) = match_with(false);
    neutral = with_ground(neutral, nc, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut neutral);
    neutral
        .submit_command(Command::new(
            Frame::new(2),
            1,
            1,
            CommandKind::Attack {
                attacker: id(HERO),
                target: id(TARGET),
            },
        ))
        .expect("reason=valid_attack");
    neutral.step();
    assert_eq!(
        target_hp(&neutral),
        1000 - 10,
        "reason=neutral_keeps_base_damage"
    );
}

// ---------------------------------------------------------------------------
// 四处同步 / 确定性 / 快照 / 版本号
// ---------------------------------------------------------------------------

#[test]
fn stat_mods_survive_snapshot_roundtrip() {
    let (sim, content) = match_with(true);
    let mut sim = with_ground(sim, content, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut sim);
    let snapshot = sim.capture_snapshot();
    let expected = snapshot.content_hash;
    let restored =
        RtsMatch::restore_snapshot(snapshot, world(), expected).expect("reason=restore_ok");
    assert_eq!(
        hero_mods(&restored),
        hero_mods(&sim),
        "reason=stat_mods_survive_roundtrip"
    );
    assert_eq!(
        sim.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=hash_identical_after_roundtrip"
    );
}

#[test]
fn two_instances_are_deterministic() {
    let (a, ac) = match_with(true);
    let (b, bc) = match_with(true);
    let mut a = with_ground(a, ac, ITEM_PERMANENT, INSTANCE_P);
    let mut b = with_ground(b, bc, ITEM_PERMANENT, INSTANCE_P);
    pickup(&mut a);
    pickup(&mut b);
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
fn version_numbers_stay_v19() {
    // 纯结算接线、复用既有 stat_mods：不新增权威态、不升版本号。
    assert_eq!(SNAPSHOT_VERSION, 23, "reason=snapshot_version_stays_23");
    assert_eq!(SIM_VERSION, 23, "reason=sim_version_stays_23");
}
