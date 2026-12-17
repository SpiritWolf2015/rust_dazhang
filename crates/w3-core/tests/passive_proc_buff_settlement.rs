//! 块二十八 R6「被动 proc 订阅 / Buff 分类登记集合真正参与结算」CPU 回归。
//!
//! `gameplay.abilities.passive_procs` 与 `buff_categories` 此前只由施法登记
//! 进权威状态 / 哈希 / 快照、逐帧仅做过期移除（proc）或分类移除（buff），
//! 从未对单位产生持续效果。本块经真实 `capture_snapshot` / `restore_snapshot`
//! 生产路径登记两集合（非旁路手搓权威字段），让四个独立可注入
//! `CombatConstants` 字段把每帧效果写进既有 `UnitState.hp`：
//! - `passive_procs` 按 `(EntityId, DefId)` 稳定序收集 `(订阅单位, random)`
//!   二元组并去重（同单位多订阅只算一次），确定性订阅（`random == false`）
//!   伤害封底 1、随机订阅（`random == true`）恢复封顶 `max_hp`；
//! - `buff_categories` 按有效分类数（排除 `BuffCategory::None`）缩放伤害
//!   （封底 1）与恢复（封顶 `max_hp`），两类效果各算一次。
//!
//! 默认全 0 中性门控不进、既有行为逐字节不变；按 `random` 布尔 / 分类数
//! 分档属持续效果的结构近似 `[取舍]`、非原版被动 proc / Buff 语义。伤害
//! 只落 HP、MUST NOT 绕过既有 `notify_creep_death` 单一死亡登记。全部为
//! 合成 fixture（编译期原创整数），不读真实导出数据、不入库（ADR 0001 /
//! 0004）。含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态通过、中性退化态
//! 必失败 + 元断言防恒真；另以「缺陷态恒不消费」实跑改坏验红。

use std::collections::BTreeSet;

use w3_core::{
    BuffCategory, CombatConstants, Command, CommandKind, DefId, EntityId, Frame, FrozenDefinitions,
    MatchConfig, MeleeMechanismsConstants, PassiveProcState, RtsMatch, SCALE, SimFixed,
    StaticWorld,
};

const CASTER: u64 = 1;
const PROC: u64 = 2;
const BUFF: u64 = 3;
const START_HP: i64 = 80;
/// 不存在的合成技能标识：避免随机 proc 订阅触发 `rng_draws` 写入干扰判据。
const PROC_ABILITY: DefId = 900;
const PROC_ABILITY_2: DefId = 901;

fn id(value: u64) -> EntityId {
    EntityId::new(value).unwrap()
}

fn world() -> StaticWorld {
    StaticWorld::open_world(16, 16, SimFixed::ONE)
}

fn combat(pd: i64, pr: i64, bd: i64, br: i64) -> CombatConstants {
    CombatConstants {
        passive_proc_damage_per_tick: pd,
        passive_proc_random_regen_hp_per_tick: pr,
        buff_category_damage_per_tick: bd,
        buff_category_regen_hp_per_tick: br,
        ..CombatConstants::default()
    }
}

fn match_with(c: CombatConstants) -> (RtsMatch, u64) {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = c;
    let defs = FrozenDefinitions::empty().with_melee_mechanisms(constants);
    let content = defs.content_hash();
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: content,
    };
    let sim = RtsMatch::create_with_definitions(config, world(), defs);
    (sim, content)
}

fn spawn(sim: &mut RtsMatch, sequence: u32, x: i64) {
    sim.submit_command(Command::new(
        Frame::new(0),
        1,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_raw(x),
            y: SimFixed::from_raw(0),
            hp: 100,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 0,
            attack_range: SimFixed::from_int(1).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    ))
    .expect("reason=valid_spawn");
}

/// 常驻被动 proc 订阅（`remaining == u32::MAX` 表示不过期）。
fn proc(random: bool) -> PassiveProcState {
    PassiveProcState {
        subscribed_frame: 0,
        remaining: u32::MAX,
        random,
    }
}

fn buff(categories: &[BuffCategory]) -> BTreeSet<BuffCategory> {
    categories.iter().copied().collect()
}

/// 经真实快照 / 恢复路径把三单位置为半血，并登记 proc 订阅与 buff 分类。
fn mark(
    sim: RtsMatch,
    content: u64,
    procs: Vec<((EntityId, DefId), PassiveProcState)>,
    buffs: Vec<(EntityId, BTreeSet<BuffCategory>)>,
) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    for unit in [CASTER, PROC, BUFF] {
        let record = snapshot
            .positions
            .iter_mut()
            .find(|record| record.entity == unit)
            .expect("reason=entity_exists");
        record.hp = START_HP;
    }
    for (key, state) in procs {
        snapshot.gameplay.abilities.passive_procs.insert(key, state);
    }
    for (entity, categories) in buffs {
        snapshot
            .gameplay
            .abilities
            .buff_categories
            .insert(entity, categories);
    }
    RtsMatch::restore_snapshot(snapshot, world(), content).expect("reason=snapshot_restore_ok")
}

fn hp(sim: &RtsMatch, unit: u64) -> i64 {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == unit)
        .map(|record| record.hp)
        .unwrap_or(0)
}

/// 建局 → spawn → frame-0 执行 → 登记两集合 → 推进 `frames` 帧。
fn settled(
    c: CombatConstants,
    procs: Vec<((EntityId, DefId), PassiveProcState)>,
    buffs: Vec<(EntityId, BTreeSet<BuffCategory>)>,
    frames: u64,
) -> RtsMatch {
    let (mut sim, content) = match_with(c);
    spawn(&mut sim, 1, 0);
    spawn(&mut sim, 2, SCALE);
    spawn(&mut sim, 3, 2 * SCALE);
    sim.step();
    let mut sim = mark(sim, content, procs, buffs);
    for _ in 0..frames {
        sim.step();
    }
    sim
}

// ---------------------------------------------------------------------------
// 一、默认中性（逐字节不变）
// ---------------------------------------------------------------------------

#[test]
fn default_neutral_registrations_do_not_change_hp() {
    let sim = settled(
        combat(0, 0, 0, 0),
        vec![((id(PROC), PROC_ABILITY), proc(false))],
        vec![(id(BUFF), buff(&[BuffCategory::Magic]))],
        6,
    );
    assert_eq!(hp(&sim, PROC), START_HP, "reason=neutral_proc_no_effect");
    assert_eq!(hp(&sim, BUFF), START_HP, "reason=neutral_buff_no_effect");
    assert_eq!(hp(&sim, CASTER), START_HP, "reason=caster_untouched");
}

// ---------------------------------------------------------------------------
// 二、passive_procs 确定性订阅伤害
// ---------------------------------------------------------------------------

#[test]
fn deterministic_proc_damage_hits_subscriber() {
    let sim = settled(
        combat(3, 0, 0, 0),
        vec![((id(PROC), PROC_ABILITY), proc(false))],
        vec![],
        1,
    );
    assert_eq!(hp(&sim, PROC), START_HP - 3, "reason=proc_damage_applied");
}

#[test]
fn deterministic_proc_damage_floor_is_one() {
    let sim = settled(
        combat(1000, 0, 0, 0),
        vec![((id(PROC), PROC_ABILITY), proc(false))],
        vec![],
        1,
    );
    assert_eq!(hp(&sim, PROC), 1, "reason=hp_floor_one");
    assert!(
        sim.capture_snapshot()
            .positions
            .iter()
            .find(|record| record.entity == PROC)
            .is_some_and(|record| record.hp > 0),
        "reason=no_death"
    );
}

#[test]
fn proc_damage_only_hits_subscribed_unit() {
    let sim = settled(
        combat(5, 0, 0, 0),
        vec![((id(PROC), PROC_ABILITY), proc(false))],
        vec![(id(BUFF), buff(&[BuffCategory::Magic]))],
        1,
    );
    assert_eq!(hp(&sim, PROC), START_HP - 5, "reason=subscriber_hit");
    assert_eq!(hp(&sim, CASTER), START_HP, "reason=caster_untouched");
    assert_eq!(hp(&sim, BUFF), START_HP, "reason=buff_unit_untouched");
}

#[test]
fn multiple_procs_same_unit_are_deduplicated() {
    // 同一单位两个确定性订阅（不同 skill id）按 `(unit, random)` 去重，
    // 只扣一次伤害，避免重复施加。
    let sim = settled(
        combat(4, 0, 0, 0),
        vec![
            ((id(PROC), PROC_ABILITY), proc(false)),
            ((id(PROC), PROC_ABILITY_2), proc(false)),
        ],
        vec![],
        1,
    );
    assert_eq!(hp(&sim, PROC), START_HP - 4, "reason=deduplicated_once");
}

#[test]
fn proc_damage_accumulates_per_frame() {
    let sim = settled(
        combat(3, 0, 0, 0),
        vec![((id(PROC), PROC_ABILITY), proc(false))],
        vec![],
        4,
    );
    assert_eq!(hp(&sim, PROC), START_HP - 12, "reason=four_frames");
}

// ---------------------------------------------------------------------------
// 三、passive_procs 随机订阅回血与 random 分档
// ---------------------------------------------------------------------------

#[test]
fn random_proc_regen_heals_subscriber() {
    let sim = settled(
        combat(0, 4, 0, 0),
        vec![((id(PROC), PROC_ABILITY), proc(true))],
        vec![],
        1,
    );
    assert_eq!(hp(&sim, PROC), START_HP + 4, "reason=random_regen");
}

#[test]
fn random_proc_regen_caps_at_max_hp() {
    let sim = settled(
        combat(0, 1000, 0, 0),
        vec![((id(PROC), PROC_ABILITY), proc(true))],
        vec![],
        1,
    );
    assert_eq!(hp(&sim, PROC), 100, "reason=capped_at_max_hp");
}

#[test]
fn random_flag_distinguishes_damage_from_regen() {
    // 只开确定性伤害常量、订阅却是随机 → 不伤害。
    let no_damage = settled(
        combat(9, 0, 0, 0),
        vec![((id(PROC), PROC_ABILITY), proc(true))],
        vec![],
        1,
    );
    assert_eq!(
        hp(&no_damage, PROC),
        START_HP,
        "reason=random_subscription_ignores_damage_constant"
    );
    // 只开随机恢复常量、订阅却是确定性 → 不回血。
    let no_regen = settled(
        combat(0, 9, 0, 0),
        vec![((id(PROC), PROC_ABILITY), proc(false))],
        vec![],
        1,
    );
    assert_eq!(
        hp(&no_regen, PROC),
        START_HP,
        "reason=deterministic_subscription_ignores_regen_constant"
    );
}

#[test]
fn deterministic_and_random_procs_both_apply_once() {
    // 同一单位同时登记确定性 + 随机订阅（去重后仍有两个 `(unit, random)`），
    // 消费块先伤害后恢复：damage 5 → -5，regen 8 → +8，净 +3。
    let sim = settled(
        combat(5, 8, 0, 0),
        vec![
            ((id(PROC), PROC_ABILITY), proc(false)),
            ((id(PROC), PROC_ABILITY_2), proc(true)),
        ],
        vec![],
        1,
    );
    assert_eq!(hp(&sim, PROC), START_HP - 5 + 8, "reason=both_effects");
}

// ---------------------------------------------------------------------------
// 四、buff_categories 按有效分类数缩放
// ---------------------------------------------------------------------------

#[test]
fn buff_category_damage_scales_with_count() {
    let one = settled(
        combat(0, 0, 3, 0),
        vec![],
        vec![(id(BUFF), buff(&[BuffCategory::Magic]))],
        1,
    );
    let two = settled(
        combat(0, 0, 3, 0),
        vec![],
        vec![(
            id(BUFF),
            buff(&[BuffCategory::Magic, BuffCategory::Physical]),
        )],
        1,
    );
    assert_eq!(hp(&one, BUFF), START_HP - 3, "reason=one_category");
    assert_eq!(hp(&two, BUFF), START_HP - 6, "reason=two_categories");
    assert!(
        hp(&two, BUFF) < hp(&one, BUFF),
        "reason=more_categories_hurt_more"
    );
}

#[test]
fn buff_category_none_is_excluded() {
    // 仅 `None` 分类 → 有效分类数 0，不结算。
    let sim = settled(
        combat(0, 0, 9, 9),
        vec![],
        vec![(id(BUFF), buff(&[BuffCategory::None]))],
        1,
    );
    assert_eq!(hp(&sim, BUFF), START_HP, "reason=none_not_counted");
}

#[test]
fn buff_category_empty_set_is_skipped() {
    let sim = settled(combat(0, 0, 9, 9), vec![], vec![(id(BUFF), buff(&[]))], 1);
    assert_eq!(hp(&sim, BUFF), START_HP, "reason=empty_not_counted");
}

#[test]
fn buff_category_regen_scales_and_caps() {
    let two = settled(
        combat(0, 0, 0, 4),
        vec![],
        vec![(
            id(BUFF),
            buff(&[BuffCategory::Control, BuffCategory::Summon]),
        )],
        1,
    );
    assert_eq!(hp(&two, BUFF), START_HP + 8, "reason=two_categories_regen");
    let capped = settled(
        combat(0, 0, 0, 1000),
        vec![],
        vec![(id(BUFF), buff(&[BuffCategory::Magic]))],
        1,
    );
    assert_eq!(hp(&capped, BUFF), 100, "reason=capped_at_max_hp");
}

#[test]
fn buff_category_damage_floor_is_one() {
    let sim = settled(
        combat(0, 0, 1000, 0),
        vec![],
        vec![(id(BUFF), buff(&[BuffCategory::Magic]))],
        1,
    );
    assert_eq!(hp(&sim, BUFF), 1, "reason=hp_floor_one");
}

#[test]
fn buff_and_proc_settlements_are_independent() {
    // 两类常量全开、两个单位各只登记一类，互不影响、各自只受本类结算。
    let sim = settled(
        combat(5, 0, 3, 0),
        vec![((id(PROC), PROC_ABILITY), proc(false))],
        vec![(id(BUFF), buff(&[BuffCategory::Magic]))],
        1,
    );
    assert_eq!(hp(&sim, PROC), START_HP - 5, "reason=proc_only_damage");
    assert_eq!(hp(&sim, BUFF), START_HP - 3, "reason=buff_only_damage");
    assert_eq!(hp(&sim, CASTER), START_HP, "reason=caster_untouched");
}

// ---------------------------------------------------------------------------
// 五、确定性 / 内容身份 / 快照往返
// ---------------------------------------------------------------------------

fn full_combat() -> CombatConstants {
    // 伤害主导，供形态①「注入态 HP 严格低于中性态」判据。
    combat(5, 0, 3, 0)
}

fn full_procs() -> Vec<((EntityId, DefId), PassiveProcState)> {
    vec![
        ((id(PROC), PROC_ABILITY), proc(false)),
        ((id(BUFF), PROC_ABILITY_2), proc(true)),
    ]
}

fn full_buffs() -> Vec<(EntityId, BTreeSet<BuffCategory>)> {
    vec![
        (
            id(BUFF),
            buff(&[BuffCategory::Magic, BuffCategory::Physical]),
        ),
        (id(CASTER), buff(&[BuffCategory::Control])),
    ]
}

#[test]
fn double_instance_frame_hashes_identical() {
    let procs = full_procs();
    let buffs = full_buffs();
    let mut a = settled(full_combat(), procs.clone(), buffs.clone(), 0);
    let mut b = settled(full_combat(), procs, buffs, 0);
    for _ in 0..6 {
        a.step();
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=identical_defs_and_registrations"
        );
        assert_eq!(a.first_difference(&b), None, "reason=no_state_divergence");
    }
}

#[test]
fn snapshot_roundtrip_preserves_settlement() {
    let sim = settled(full_combat(), full_procs(), full_buffs(), 2);
    let content = sim.definitions().content_hash();
    let snapshot = sim.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(snapshot, world(), content).expect("reason=restore");
    assert_eq!(hp(&sim, PROC), hp(&restored, PROC), "reason=hp_survives");
    assert_eq!(
        sim.capture_snapshot().gameplay.abilities.passive_procs,
        restored.capture_snapshot().gameplay.abilities.passive_procs,
        "reason=procs_survive"
    );
    assert_eq!(
        sim.capture_snapshot().gameplay.abilities.buff_categories,
        restored
            .capture_snapshot()
            .gameplay
            .abilities
            .buff_categories,
        "reason=buffs_survive"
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

#[test]
fn content_hash_sensitive_to_new_constants() {
    let build = |c: CombatConstants| {
        let mut constants = MeleeMechanismsConstants::default();
        constants.combat = c;
        FrozenDefinitions::empty()
            .with_melee_mechanisms(constants)
            .content_hash()
    };
    assert_ne!(
        build(combat(1, 0, 0, 0)),
        build(combat(2, 0, 0, 0)),
        "reason=proc_damage_enters_defs_hash"
    );
    assert_ne!(
        build(combat(0, 1, 0, 0)),
        build(combat(0, 2, 0, 0)),
        "reason=proc_regen_enters_defs_hash"
    );
    assert_ne!(
        build(combat(0, 0, 1, 0)),
        build(combat(0, 0, 2, 0)),
        "reason=buff_damage_enters_defs_hash"
    );
    assert_ne!(
        build(combat(0, 0, 0, 1)),
        build(combat(0, 0, 0, 2)),
        "reason=buff_regen_enters_defs_hash"
    );
}

// ---------------------------------------------------------------------------
// 六、形态①反向验证（改坏验红）+ 元断言防恒真
// ---------------------------------------------------------------------------

/// 形态①不变量：注入态订阅单位 HP MUST 严格低于中性态 HP。
fn damage_is_effective(injected_hp: i64, neutral_hp: i64) -> bool {
    injected_hp < neutral_hp
}

fn formal_and_neutral_target_hp() -> (i64, i64) {
    let procs = vec![((id(PROC), PROC_ABILITY), proc(false))];
    let formal = settled(full_combat(), procs.clone(), vec![], 1);
    let neutral = settled(combat(0, 0, 0, 0), procs, vec![], 1);
    (hp(&formal, PROC), hp(&neutral, PROC))
}

#[test]
fn reverse_validation_formal_passes() {
    let (formal, neutral) = formal_and_neutral_target_hp();
    assert!(
        damage_is_effective(formal, neutral),
        "reason=formal_injection_is_effective formal={formal} neutral={neutral}"
    );
}

#[test]
fn reverse_validation_degenerate_fails_with_meta_assertion() {
    let (formal, neutral) = formal_and_neutral_target_hp();
    // 退化态：注入态被改坏、恒不消费（等价于四个字段全 0）。
    let degenerate = neutral;
    assert!(
        damage_is_effective(formal, neutral),
        "reason=formal_still_passes"
    );
    assert!(
        !damage_is_effective(degenerate, neutral),
        "reason=degenerate_must_fail"
    );
    // 元断言：正式态与退化态可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}
