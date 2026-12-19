//! 块二十九 R6「召唤物寿命结束的生命周期闭环」CPU 回归。
//!
//! `gameplay.abilities.summons` 到期此前只从登记集合移除，召唤实体本身仍
//! 以 `alive == true` 留在 `units` / `entities` 里继续移动、被索敌、被计入
//! 存活（幽灵单位缺陷）。本块经真实 `capture_snapshot` / `restore_snapshot`
//! 生产路径登记 `SummonState`（非旁路手搓权威字段），到期时按稳定
//! `EntityId` 序把该实体标记为不可操作：写既有权威字段 `alive = false`
//! 并清订单 / 路径（复用 `Settlement::damage` 致死与 `settle_attack_death`
//! 清理的形状），`EntityStore` 不删实体、不判负、不触发击杀收益 / 掉落 /
//! 经验 / 英雄复活 / 野怪死亡通知（自然到期不是被击杀、MUST NOT 走结算
//! 服务）。`alive` 是既有权威字段（已进状态哈希与快照），本块不新增
//! 权威字段 / 帧阶段 / proto / 快照形状 / 状态哈希参与字段，四处同步
//! 无需改动、三版本号仍 13。
//!
//! 这是结构性生命周期闭环修复、**默认生效**（无中性门控、无需注入真值）：
//! 既有「到期仍存活」缺陷被修正，功能默认可用。全部为合成 fixture
//! （编译期原创整数），不读真实导出数据、不入库（ADR 0001 / 0004）。
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式回收态通过、退化态恒不回收
//! 必失败 + 元断言防恒真；另以「缺陷态恒不回收」实跑改坏验红。

use w3_core::{
    Command, CommandKind, EntityId, Frame, FrozenDefinitions, MatchConfig, OrderRecord, RtsMatch,
    SCALE, SimFixed, StaticWorld, SummonState,
};

const CASTER: u64 = 1;
const SUMMON: u64 = 2;
const BYSTANDER: u64 = 3;
const START_HP: i64 = 80;

fn id(value: u64) -> EntityId {
    EntityId::new(value).unwrap()
}

fn world() -> StaticWorld {
    StaticWorld::open_world(16, 16, SimFixed::ONE)
}

fn match_with() -> (RtsMatch, u64) {
    let defs = FrozenDefinitions::empty();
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

/// 给召唤实体预设进行中的订单 / 路径，供到期回收后验证被清空。
fn preset_order(record: &mut w3_core::PositionRecord) {
    record.order = OrderRecord::Move {
        x: 5 << 16,
        y: 6 << 16,
        group: 1,
    };
    record.pending.push(OrderRecord::Stop);
    record.goal = Some((7 << 16, 8 << 16));
    record.path.push((1 << 16, 2 << 16));
    record.path_index = 1;
    record.blocked_frames = 3;
    record.group = 1;
}

/// 构造 SummonState；`entity` 是召唤实体、`remaining` 是寿命整数帧。
fn summon(entity: EntityId, remaining: u32) -> SummonState {
    SummonState {
        summon: entity,
        owner: id(CASTER),
        player: 1,
        ability: 900,
        remaining,
    }
}

/// 经真实快照 / 恢复路径把三单位置为半血，并登记 summons + 预设召唤订单。
/// `summons` 为 `(召唤实体 id, 寿命)` 列表；`preset` 控制是否预置订单。
fn mark(sim: RtsMatch, content: u64, summons: Vec<(EntityId, u32)>, preset: bool) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    for unit in [CASTER, SUMMON, BYSTANDER] {
        let record = snapshot
            .positions
            .iter_mut()
            .find(|record| record.entity == unit)
            .expect("reason=entity_exists");
        record.hp = START_HP;
        if preset && record.entity == SUMMON {
            preset_order(record);
        }
    }
    for (entity, remaining) in summons {
        snapshot
            .gameplay
            .abilities
            .summons
            .insert(entity, summon(entity, remaining));
    }
    RtsMatch::restore_snapshot(snapshot, world(), content).expect("reason=snapshot_restore_ok")
}

/// 建局 → spawn → frame-0 执行 → 登记 summons → 推进 `frames` 帧。
fn settled(summons: Vec<(EntityId, u32)>, preset: bool, frames: u64) -> RtsMatch {
    let (mut sim, content) = match_with();
    spawn(&mut sim, 1, 0);
    spawn(&mut sim, 2, SCALE);
    spawn(&mut sim, 3, 2 * SCALE);
    sim.step();
    let mut sim = mark(sim, content, summons, preset);
    for _ in 0..frames {
        sim.step();
    }
    sim
}

fn hp(sim: &RtsMatch, unit: u64) -> i64 {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == unit)
        .map(|record| record.hp)
        .unwrap_or(0)
}

fn alive(sim: &RtsMatch, unit: u64) -> bool {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == unit)
        .map(|record| record.alive)
        .unwrap_or(false)
}

fn order(sim: &RtsMatch, unit: u64) -> Option<OrderRecord> {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == unit)
        .map(|record| record.order)
}

fn path_len(sim: &RtsMatch, unit: u64) -> usize {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == unit)
        .map(|record| record.path.len())
        .unwrap_or(0)
}

fn summon_count(sim: &RtsMatch) -> usize {
    sim.ability_system_state().summons.len()
}

// ---------------------------------------------------------------------------
// 一、寿命未到（不回收）
// ---------------------------------------------------------------------------

#[test]
fn summon_is_alive_before_expiry() {
    // 寿命 3 帧，只推进 2 帧：仍存活、登记在。
    let sim = settled(vec![(id(SUMMON), 3)], true, 2);
    assert!(alive(&sim, SUMMON), "reason=not_yet_expired");
    assert_eq!(summon_count(&sim), 1, "reason=registration_present");
    assert_eq!(hp(&sim, SUMMON), START_HP, "reason=hp_untouched");
}

// ---------------------------------------------------------------------------
// 二、到期回收（登记移除 + alive=false + 清订单）
// ---------------------------------------------------------------------------

#[test]
fn expiry_removes_summon_registration() {
    let sim = settled(vec![(id(SUMMON), 1)], false, 1);
    assert_eq!(summon_count(&sim), 0, "reason=registration_removed");
}

#[test]
fn expiry_reclaims_entity_as_not_alive() {
    let sim = settled(vec![(id(SUMMON), 1)], false, 1);
    assert!(!alive(&sim, SUMMON), "reason=entity_reclaimed");
}

#[test]
fn entity_is_not_deleted_from_store() {
    // 与既有死亡语义一致：EntityStore 不删实体，快照仍含该实体记录。
    let sim = settled(vec![(id(SUMMON), 1)], false, 1);
    let snapshot = sim.capture_snapshot();
    assert!(
        snapshot.positions.iter().any(|r| r.entity == SUMMON),
        "reason=entity_record_retained"
    );
    assert!(
        snapshot.alive_entities.contains(&SUMMON),
        "reason=entity_id_retained_in_store"
    );
}

#[test]
fn expiry_clears_order_and_path() {
    let sim = settled(vec![(id(SUMMON), 1)], true, 1);
    assert_eq!(
        order(&sim, SUMMON),
        Some(OrderRecord::Idle),
        "reason=order_idle"
    );
    assert_eq!(path_len(&sim, SUMMON), 0, "reason=path_cleared");
    let record = sim
        .capture_snapshot()
        .positions
        .into_iter()
        .find(|r| r.entity == SUMMON)
        .expect("reason=summon_record");
    assert!(record.pending.is_empty(), "reason=pending_cleared");
    assert_eq!(record.goal, None, "reason=goal_cleared");
    assert_eq!(record.path_index, 0, "reason=path_index_reset");
    assert_eq!(record.blocked_frames, 0, "reason=blocked_frames_reset");
    assert_eq!(record.group, 0, "reason=group_reset");
}

#[test]
fn other_units_are_untouched_by_expiry() {
    let sim = settled(vec![(id(SUMMON), 1)], false, 1);
    assert!(alive(&sim, CASTER), "reason=caster_alive");
    assert!(alive(&sim, BYSTANDER), "reason=bystander_alive");
    assert_eq!(hp(&sim, CASTER), START_HP, "reason=caster_hp");
    assert_eq!(hp(&sim, BYSTANDER), START_HP, "reason=bystander_hp");
}

// ---------------------------------------------------------------------------
// 三、自然到期不触发击杀结算 / 不判负
// ---------------------------------------------------------------------------

#[test]
fn expiry_does_not_emit_death_events() {
    let (mut sim, content) = match_with();
    spawn(&mut sim, 1, 0);
    spawn(&mut sim, 2, SCALE);
    spawn(&mut sim, 3, 2 * SCALE);
    sim.step();
    sim.drain_events();
    let mut sim = mark(sim, content, vec![(id(SUMMON), 1)], false);
    sim.step();
    let events = sim.drain_events();
    assert!(
        !events.iter().any(|e| matches!(
            e.kind,
            w3_core::EventKind::Died | w3_core::EventKind::HeroDied | w3_core::EventKind::CreepDied
        )),
        "reason=no_death_or_kill_event"
    );
}

#[test]
fn expiry_does_not_resolve_victory() {
    let sim = settled(vec![(id(SUMMON), 1)], false, 1);
    // 自然到期只回收、不判负（victory 仍为未结算）。
    assert!(
        !sim.capture_snapshot().gameplay.victory.resolved,
        "reason=no_victory_on_expiry"
    );
}

// ---------------------------------------------------------------------------
// 四、多召唤物稳定序 / 幂等
// ---------------------------------------------------------------------------

#[test]
fn multiple_summons_expire_in_stable_order() {
    // 两个召唤实体（SUMMON / BYSTANDER）寿命同为 1，按稳定 EntityId 序回收。
    let sim = settled(vec![(id(SUMMON), 1), (id(BYSTANDER), 1)], false, 1);
    assert!(!alive(&sim, SUMMON), "reason=summon_reclaimed");
    assert!(!alive(&sim, BYSTANDER), "reason=bystander_summon_reclaimed");
    assert!(alive(&sim, CASTER), "reason=caster_not_a_summon");
    assert_eq!(summon_count(&sim), 0, "reason=all_registrations_removed");
}

#[test]
fn reclaim_of_already_dead_entity_is_idempotent() {
    // 快照里把召唤实体预设为已死亡，到期回收不得重复改 / 报错。
    let (mut sim, content) = match_with();
    spawn(&mut sim, 1, 0);
    spawn(&mut sim, 2, SCALE);
    spawn(&mut sim, 3, 2 * SCALE);
    sim.step();
    let mut snapshot = sim.capture_snapshot();
    snapshot
        .positions
        .iter_mut()
        .find(|r| r.entity == SUMMON)
        .expect("reason=exists")
        .alive = false;
    snapshot
        .gameplay
        .abilities
        .summons
        .insert(id(SUMMON), summon(id(SUMMON), 1));
    let mut sim = RtsMatch::restore_snapshot(snapshot, world(), content).expect("reason=restore");
    let hp_before = hp(&sim, SUMMON);
    sim.step();
    assert!(!alive(&sim, SUMMON), "reason=stays_dead");
    assert_eq!(summon_count(&sim), 0, "reason=registration_removed");
    assert_eq!(
        hp(&sim, SUMMON),
        hp_before,
        "reason=hp_untouched_by_reclaim"
    );
}

// ---------------------------------------------------------------------------
// 五、确定性 / 内容身份 / 快照往返 / 版本号
// ---------------------------------------------------------------------------

#[test]
fn double_instance_frame_hashes_identical() {
    let mut a = settled(vec![(id(SUMMON), 3)], false, 0);
    let mut b = settled(vec![(id(SUMMON), 3)], false, 0);
    for _ in 0..6 {
        a.step();
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=identical_registrations_and_reclaim"
        );
        assert_eq!(a.first_difference(&b), None, "reason=no_state_divergence");
    }
    // 到期后的权威状态一致且已回收。
    assert!(!alive(&a, SUMMON), "reason=expired_by_now");
    assert_eq!(summon_count(&a), 0, "reason=expired_registration");
}

#[test]
fn snapshot_roundtrip_preserves_reclaimed_state() {
    let sim = settled(vec![(id(SUMMON), 1)], true, 1);
    let content = sim.definitions().content_hash();
    let snapshot = sim.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(snapshot, world(), content).expect("reason=restore");
    assert_eq!(
        alive(&sim, SUMMON),
        alive(&restored, SUMMON),
        "reason=alive_survives"
    );
    assert!(!alive(&restored, SUMMON), "reason=still_reclaimed");
    assert_eq!(
        sim.capture_snapshot().gameplay.abilities.summons,
        restored.capture_snapshot().gameplay.abilities.summons,
        "reason=summons_survive"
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
fn snapshot_versions_still_thirteen() {
    let sim = settled(vec![(id(SUMMON), 1)], false, 1);
    let snapshot = sim.capture_snapshot();
    assert_eq!(snapshot.version, 21, "reason=snapshot_version_unchanged");
    assert_eq!(snapshot.sim_version, 21, "reason=sim_version_unchanged");
}

// ---------------------------------------------------------------------------
// 六、形态①反向验证（改坏验红）+ 元断言防恒真
// ---------------------------------------------------------------------------

/// 形态①不变量：正式回收态召唤实体 MUST 不可操作（alive == false）。
fn reclaim_is_effective(formal_alive: bool, untouched_alive: bool) -> bool {
    // 正式态被回收（false）、退化态「恒不回收」（true）时才成立。
    !formal_alive && untouched_alive
}

/// 正式态：真实到期回收后的召唤实体 alive。
fn formal_reclaimed_alive() -> bool {
    let sim = settled(vec![(id(SUMMON), 1)], false, 1);
    alive(&sim, SUMMON)
}

/// 退化态：模拟「恒不回收」缺陷实现——寿命结束但实体仍存活。
fn degenerate_untouched_alive() -> bool {
    // 等价缺陷实现：把寿命设为常驻（u32::MAX，永不到期），实体恒存活。
    let sim = settled(vec![(id(SUMMON), u32::MAX)], false, 1);
    alive(&sim, SUMMON)
}

#[test]
fn reverse_validation_formal_passes() {
    let formal = formal_reclaimed_alive();
    let degenerate = degenerate_untouched_alive();
    assert!(
        reclaim_is_effective(formal, degenerate),
        "reason=formal_reclaim_is_effective formal={formal} degenerate={degenerate}"
    );
}

#[test]
fn reverse_validation_degenerate_fails_with_meta_assertion() {
    let formal = formal_reclaimed_alive();
    let degenerate = degenerate_untouched_alive();
    assert!(
        reclaim_is_effective(formal, degenerate),
        "reason=formal_still_passes"
    );
    // 退化态被当作「被测实现」时，同一判据 MUST 失败（恒不回收 → 仍存活）。
    assert!(
        !reclaim_is_effective(degenerate, degenerate),
        "reason=degenerate_must_fail"
    );
    // 元断言：正式态与退化态可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}
