//! 块三十二 R6.4「属性书永久加成」CPU 确定性回归。
//!
//! 块四把三属性做成「按等级纯派生」、明确登记「三属性权威槽 / 属性书
//! 永久加成未承接」。本块经默认中性可注入的 `ItemShopDefinitions.tome_bonuses`
//! 登记（键为货架 / 实例 `item_def`，避开 FNV 定义哈希空间），复用既有
//! `UseItem` 命令面：使用后把三属性原始加成记入 `StatMods` 权威账本
//! （`bonus_str` / `bonus_agi` / `bonus_int`，进状态哈希 / 快照 /
//! `first_difference()`），力量 / 智力的换算增量与英雄升级同构、一次性
//! 落进既有权威字段（`max_hp` / `hp` / `attack_damage` / `mana` /
//! `max_mana`），敏捷 bonus 只登记、由护甲结算派生。默认空登记时既有
//! 道具使用行为逐字节不变（ADR 0002）。
//!
//! 零新增命令面 / proto；新增权威运行态字段按 ADR 0002 联动升
//! `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 到 15。全部
//! fixture 为合成原创整数 `[待核]`，不读真实导出数据、不入库
//! （ADR 0001 / 0004）。含 `CODEBUDDY.md §5` 形态①反向验证 + 元断言
//! 防退化，并做缺陷态改坏验红。

use w3_core::{
    CombatConstants, Command, CommandKind, DefId, EffectDef, EffectKind, EntityId, Frame,
    FrozenDefinitions, GameplayCommand, GameplayCommandKind, HeroState, ItemBag, ItemCategory,
    ItemInstanceState, MatchConfig, MeleeMechanismsConstants, RtsMatch, SIM_VERSION,
    SNAPSHOT_VERSION, SimFixed, StaticWorld, TomeBonus, synthetic_item_shop_definitions,
};

/// 持包英雄（owner = 1）。
const HERO: u64 = 1;
/// 攻击者（owner = 2），仅用于敏捷 bonus 的集成伤害验证。
const ATTACKER: u64 = 2;
/// 属性书 A 的道具定义 id（货架 / 实例 DefId 空间）。
const TOME_DEF: DefId = 9501;
/// 属性书 B 的道具定义 id（叠加用，独立冷却组）。
const TOME2_DEF: DefId = 9502;
/// 普通消耗品（无 tome_bonuses 登记，验证默认中性）。
const PLAIN_DEF: DefId = 9503;
const INSTANCE_A: u64 = 9_000_101;
const INSTANCE_B: u64 = 9_000_102;
const START_HP: i64 = 200;
const ATTACK_DAMAGE: i64 = 40;
/// 力量 2 / 敏捷 4 / 智力 3 的永久加成。
const TOME: TomeBonus = TomeBonus {
    bonus_str: 2,
    bonus_agi: 4,
    bonus_int: 3,
};

fn id(value: u64) -> EntityId {
    EntityId::new(value).unwrap()
}

fn world() -> StaticWorld {
    StaticWorld::open_world(16, 16, SimFixed::ONE)
}

/// 注入护甲 / 属性换算系数；`hero_agi_per_level` 保持默认 0，让等级派生
/// 敏捷恒 0、护甲差异完全由属性书 bonus_agi 决定。
fn coefficients() -> CombatConstants {
    CombatConstants {
        hp_per_str: 5,
        damage_per_str: 3,
        mana_per_int: 4,
        armor_per_agi: 3,
        armor_reduction_percent_per_point: 5,
        ..CombatConstants::default()
    }
}

fn defs(tome: Option<TomeBonus>) -> FrozenDefinitions {
    let mut shop = synthetic_item_shop_definitions();
    shop.item_categories
        .insert(TOME_DEF, ItemCategory::Consumable);
    shop.item_categories
        .insert(TOME2_DEF, ItemCategory::Consumable);
    shop.item_categories
        .insert(PLAIN_DEF, ItemCategory::Consumable);
    // 两本属性书分属不同共享冷却组，避免同帧互相置位导致第二次使用被拒。
    shop.item_cooldown_groups.insert(TOME_DEF, 1);
    shop.item_cooldown_groups.insert(TOME2_DEF, 2);
    shop.item_cooldown_groups.insert(PLAIN_DEF, 3);
    if let Some(bonus) = tome {
        shop.tome_bonuses.insert(TOME_DEF, TOME);
        shop.tome_bonuses.insert(TOME2_DEF, bonus);
    }
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = coefficients();
    FrozenDefinitions::empty()
        .with_item_shop(shop)
        .with_melee_mechanisms(constants)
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

/// 经真实 `capture_snapshot` → 改 public 字段 → `restore_snapshot` 生产路径
/// 把英雄标记为英雄（供护甲派生），并注入六格背包与道具实例。
fn inject(sim: RtsMatch, content: u64, instances: &[(u64, DefId)]) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    for record in &mut snapshot.positions {
        if record.entity == HERO {
            record.gameplay.hero = Some(HeroState { level: 1, xp: 0 });
        }
    }
    let mut bag = ItemBag::default();
    for (slot, &(instance_value, item_def)) in instances.iter().enumerate() {
        let instance = id(instance_value);
        bag.set(slot as u8, Some(instance));
        snapshot.creep_camps.item_instances.insert(
            instance,
            ItemInstanceState {
                item_def,
                charges: 1,
                cooldown_frames: 0,
                effect: EffectDef {
                    kind: EffectKind::Heal,
                    amount: 0,
                    duration_frames: 0,
                },
                holder: Some(id(HERO)),
                slot: Some(slot as u8),
                applied_damage_mod: 0,
                applied_hp_mod: 0,
            },
        );
    }
    snapshot.item_shop.bags.insert(id(HERO), bag);
    RtsMatch::restore_snapshot(snapshot, world(), content).expect("reason=snapshot_restore_ok")
}

fn base(tome: Option<TomeBonus>, instances: &[(u64, DefId)]) -> (RtsMatch, u64) {
    let frozen = defs(tome);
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
    spawn(&mut sim, 1, 1, START_HP, 0);
    spawn(&mut sim, 2, 2, START_HP, ATTACK_DAMAGE);
    sim.step();
    (inject(sim, content, instances), content)
}

fn use_item(sim: &mut RtsMatch, frame: u64, sequence: u32, instance: u64) {
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(frame),
        1,
        sequence,
        GameplayCommandKind::UseItem {
            hero: id(HERO),
            instance: id(instance),
            target: EntityId::NONE,
        },
    ))
    .expect("reason=valid_use_item");
    sim.step();
}

fn record(sim: &RtsMatch) -> w3_core::PositionRecord {
    sim.capture_snapshot()
        .positions
        .into_iter()
        .find(|record| record.entity == HERO)
        .expect("reason=hero_entity_exists")
}

fn bonuses(sim: &RtsMatch) -> (i64, i64, i64) {
    let mods = record(sim).gameplay.stat_mods;
    (mods.bonus_str, mods.bonus_agi, mods.bonus_int)
}

/// `(max_hp, hp, attack_damage, mana, max_mana)`。
fn vitals(sim: &RtsMatch) -> (i64, i64, i64, i64, i64) {
    let record = record(sim);
    (
        record.max_hp,
        record.hp,
        record.attack_damage,
        record.gameplay.mana,
        record.gameplay.max_mana,
    )
}

fn hp(sim: &RtsMatch, entity: u64) -> i64 {
    sim.capture_snapshot()
        .positions
        .into_iter()
        .find(|record| record.entity == entity)
        .expect("reason=entity_exists")
        .hp
}

fn attack_at_frame2(sim: &mut RtsMatch) {
    sim.submit_command(Command::new(
        Frame::new(2),
        2,
        1,
        CommandKind::Attack {
            attacker: id(ATTACKER),
            target: id(HERO),
        },
    ))
    .expect("reason=valid_attack");
    sim.step();
}

// ---------------------------------------------------------------------------
// 默认中性 / 未登记不触发
// ---------------------------------------------------------------------------

#[test]
fn missing_tome_registration_leaves_all_state_unchanged() {
    let (mut sim, _) = base(None, &[(INSTANCE_A, TOME_DEF)]);
    let before = vitals(&sim);
    use_item(&mut sim, 1, 1, INSTANCE_A);
    assert_eq!(bonuses(&sim), (0, 0, 0), "reason=no_bonus_slots_written");
    assert_eq!(vitals(&sim), before, "reason=vitals_byte_identical");
}

#[test]
fn plain_item_never_writes_bonus_slots() {
    // 有登记但用未登记的普通道具：同样不写三槽。
    let (mut sim, _) = base(Some(TOME), &[(INSTANCE_A, PLAIN_DEF)]);
    use_item(&mut sim, 1, 1, INSTANCE_A);
    assert_eq!(
        bonuses(&sim),
        (0, 0, 0),
        "reason=plain_item_has_no_tome_bonus"
    );
}

// ---------------------------------------------------------------------------
// 属性书应用：三权威槽 + 力量 / 智力换算增量
// ---------------------------------------------------------------------------

#[test]
fn tome_writes_three_authoritative_bonus_slots() {
    let (mut sim, _) = base(Some(TOME), &[(INSTANCE_A, TOME_DEF)]);
    use_item(&mut sim, 1, 1, INSTANCE_A);
    assert_eq!(bonuses(&sim), (2, 4, 3), "reason=three_bonus_slots_written");
}

#[test]
fn strength_grows_max_hp_hp_and_attack_damage() {
    let (mut sim, _) = base(Some(TOME), &[(INSTANCE_A, TOME_DEF)]);
    let before = vitals(&sim);
    use_item(&mut sim, 1, 1, INSTANCE_A);
    let after = vitals(&sim);
    // 力量 2 × hp_per_str 5 = 10；力量 2 × damage_per_str 3 = 6。
    assert_eq!(after.0 - before.0, 10, "reason=str_raises_max_hp");
    assert_eq!(after.1 - before.1, 10, "reason=str_raises_current_hp");
    assert_eq!(after.2 - before.2, 6, "reason=str_raises_attack_damage");
}

#[test]
fn intelligence_grows_mana_and_max_mana() {
    let (mut sim, _) = base(Some(TOME), &[(INSTANCE_A, TOME_DEF)]);
    let before = vitals(&sim);
    use_item(&mut sim, 1, 1, INSTANCE_A);
    let after = vitals(&sim);
    // 智力 3 × mana_per_int 4 = 12。
    assert_eq!(after.3 - before.3, 12, "reason=int_raises_mana");
    assert_eq!(after.4 - before.4, 12, "reason=int_raises_max_mana");
}

#[test]
fn two_tomes_stack_permanently() {
    let (mut sim, _) = base(
        Some(TOME),
        &[(INSTANCE_A, TOME_DEF), (INSTANCE_B, TOME2_DEF)],
    );
    // frame 1 / frame 2 两次使用（不同实例、不同冷却组），三槽各累加两份。
    use_item(&mut sim, 1, 1, INSTANCE_A);
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(2),
        1,
        2,
        GameplayCommandKind::UseItem {
            hero: id(HERO),
            instance: id(INSTANCE_B),
            target: EntityId::NONE,
        },
    ))
    .expect("reason=valid_second_use_item");
    sim.step();
    assert_eq!(bonuses(&sim), (4, 8, 6), "reason=two_tomes_stack_in_slots");
}

#[test]
fn consumable_instance_is_removed_after_use() {
    let (mut sim, _) = base(Some(TOME), &[(INSTANCE_A, TOME_DEF)]);
    use_item(&mut sim, 1, 1, INSTANCE_A);
    assert!(
        !sim.capture_snapshot()
            .creep_camps
            .item_instances
            .contains_key(&id(INSTANCE_A)),
        "reason=consumable_charges_exhausted_instance_removed"
    );
}

// ---------------------------------------------------------------------------
// 敏捷 bonus → 护甲减伤（形态①纯函数 + 元断言 + 集成伤害）
// ---------------------------------------------------------------------------

#[test]
fn armor_ratio_from_bonus_pure_function_with_meta_assertion() {
    let combat = coefficients();
    // 元断言：bonus_agi = 0 必须与既有 `armor_damage_ratio` 逐字节一致，
    // 防止「缺陷态必失败」退化成恒真，也防止中性行为被改坏。
    assert_eq!(
        combat.armor_damage_ratio_with_bonus(1, 0),
        combat.armor_damage_ratio(1),
        "reason=zero_bonus_equals_existing_armor_ratio"
    );
    // level=1 派生敏捷恒 0 → ratio 100；bonus_agi=4 → 护甲 12 → 减伤 60% → 40。
    assert_eq!(
        combat.armor_damage_ratio(1),
        100,
        "reason=level_alone_is_neutral"
    );
    assert_eq!(
        combat.armor_damage_ratio_with_bonus(1, 4),
        40,
        "reason=agility_bonus_reduces_damage_ratio"
    );
    assert!(
        combat.armor_damage_ratio_with_bonus(1, 4) < combat.armor_damage_ratio(1),
        "reason=injected_bonus_strictly_reduces_ratio"
    );
}

#[test]
fn agility_bonus_in_authoritative_slot_reduces_settled_damage() {
    // 只注入 bonus_agi（不改 hp / attack_damage），让伤害差异纯粹来自护甲。
    let (mut with_bonus, content) = base(None, &[]);
    let mut snapshot = with_bonus.capture_snapshot();
    for record in &mut snapshot.positions {
        if record.entity == HERO {
            record.gameplay.stat_mods.bonus_agi = 4;
        }
    }
    with_bonus = RtsMatch::restore_snapshot(snapshot, world(), content).expect("reason=restore_ok");

    let (mut without, _) = base(None, &[]);
    // 两边对称推进空帧到 frame 1，再在 frame 2 提交同一攻击。
    with_bonus.step();
    without.step();
    attack_at_frame2(&mut with_bonus);
    attack_at_frame2(&mut without);
    // 40 基础伤害：中性 40 → hp 160；bonus_agi 护甲 ratio 40 → 16 → hp 184。
    assert_eq!(
        hp(&without, HERO),
        START_HP - 40,
        "reason=neutral_full_damage"
    );
    assert_eq!(
        hp(&with_bonus, HERO),
        START_HP - 16,
        "reason=bonus_reduces_settled_damage"
    );
    assert!(
        hp(&with_bonus, HERO) > hp(&without, HERO),
        "reason=agility_bonus_strictly_protects_hero"
    );
}

// ---------------------------------------------------------------------------
// 四处同步 / 确定性 / 快照 / 内容身份 / 版本号
// ---------------------------------------------------------------------------

#[test]
fn two_instances_are_deterministic() {
    let (mut a, _) = base(Some(TOME), &[(INSTANCE_A, TOME_DEF)]);
    let (mut b, _) = base(Some(TOME), &[(INSTANCE_A, TOME_DEF)]);
    use_item(&mut a, 1, 1, INSTANCE_A);
    use_item(&mut b, 1, 1, INSTANCE_A);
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
fn first_difference_detects_bonus_slots() {
    let (mut sim, content) = base(Some(TOME), &[(INSTANCE_A, TOME_DEF)]);
    use_item(&mut sim, 1, 1, INSTANCE_A);
    // 同 defs / 同命令历史的 A-B 对照：只把权威账本 `bonus_str` 改 1，
    // `first_difference` 必须定位到 units（靠 `UnitState` derive PartialEq），
    // 证明三 bonus 槽确实进入差异诊断（ADR 0002 四处同步之一）。
    let mut altered = sim.capture_snapshot();
    for record in &mut altered.positions {
        if record.entity == HERO {
            record.gameplay.stat_mods.bonus_str += 1;
        }
    }
    let other = RtsMatch::restore_snapshot(altered, world(), content).expect("reason=restore_ok");
    assert_eq!(
        sim.first_difference(&other),
        Some("units"),
        "reason=first_difference_detects_bonus_slots"
    );
}

#[test]
fn snapshot_roundtrip_preserves_bonus_slots_and_vitals() {
    let (mut sim, _) = base(Some(TOME), &[(INSTANCE_A, TOME_DEF)]);
    use_item(&mut sim, 1, 1, INSTANCE_A);
    let snapshot = sim.capture_snapshot();
    let expected = snapshot.content_hash;
    let restored = RtsMatch::restore_snapshot(snapshot, world(), expected)
        .expect("reason=snapshot_restore_ok");
    assert_eq!(
        bonuses(&restored),
        bonuses(&sim),
        "reason=bonus_slots_survive_roundtrip"
    );
    assert_eq!(
        vitals(&restored),
        vitals(&sim),
        "reason=vitals_survive_roundtrip"
    );
    assert_eq!(
        sim.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=hash_identical_after_roundtrip"
    );
}

#[test]
fn tome_definition_changes_content_identity() {
    let registered = defs(Some(TOME));
    let missing = defs(None);
    assert_ne!(
        registered.content_hash(),
        missing.content_hash(),
        "reason=tome_bonuses_enter_defs_hash"
    );
}

#[test]
fn version_numbers_report_v19() {
    assert_eq!(SNAPSHOT_VERSION, 23, "reason=snapshot_version_23");
    assert_eq!(SIM_VERSION, 23, "reason=sim_version_23");
}
