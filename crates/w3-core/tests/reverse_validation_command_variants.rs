//! P19 三命令变体反向验证（改坏验红 / `CODEBUDDY.md §5` 形态①）。
//!
//! 形态①：**测试内构造缺陷态 + 元断言防退化**。每一类缺陷态都有一对断言：
//! 正式实现在同一不变量下必通过、退化实现必失败，并用 `assert_ne!` 元断言
//! 防止退化实现悄悄等价于正式实现（那样「缺陷态必失败」会退化成恒真）。
//!
//! 五类缺陷态：
//! ① `hash_order` 漏编 4 个新订单 tag（连真实 `StateHasher` 复刻编码）；
//! ② `order_record` / `order_from_record` 漏写 / 漏恢复（连真实
//!    `RtsMatch::restore_snapshot` / `compute_state_hash` / `first_difference`
//!    / `capture_snapshot`，篡改 Snapshot 的 order 构造退化态）；
//! ③ 巡逻到达退化为 `Idle` / `leg` 不翻转（连真实 `step()`）；
//! ④ R1.4 / 归属过滤失效、敌方单位误生成命令；
//! ⑤ 去掉旧 v11 明确拒绝（连真实 `RtsMatch::restore_snapshot`）。
//!
//! 全部数值为编译期合成原创整数 `[待核]`，零文件 IO、零资产、无 `f64`
//! （ADR 0001 / 0002 / 0004）。

use w3_core::{
    Command, CommandKind, EntityId, Frame, MatchConfig, OrderRecord, RtsMatch, SIM_VERSION,
    SNAPSHOT_VERSION, SimFixed, Snapshot, SnapshotError, StateHasher, StaticWorld,
};

const CONTENT: u64 = 0x19AB_CDEF;
const OLD_VERSION: u32 = 11;

fn config() -> MatchConfig {
    MatchConfig {
        seed: 0x19,
        logic_fps: 30,
        content_hash: CONTENT,
    }
}

fn sf(value: i64) -> SimFixed {
    SimFixed::from_int(value).unwrap()
}

/// 一个 Idle 单位的最小局，作为「仅订单不同」_pair 的基准态。
fn idle_match() -> RtsMatch {
    let mut sim = RtsMatch::create(config());
    sim.submit_command(Command::new(
        Frame::new(0),
        1,
        1,
        CommandKind::Spawn {
            x: sf(0),
            y: sf(0),
            hp: 100,
            speed: sf(3),
            attack_damage: 0,
            attack_range: sf(0),
            unit_def: 0,
            facing: 0,
        },
    ))
    .unwrap();
    sim.step(); // frame 0：装配 ID 1
    sim
}

// ---------------------------------------------------------------------------
// 缺陷态①：hash_order 漏编 4 个新订单 tag（连真实 StateHasher）
// ---------------------------------------------------------------------------

/// 正式实现：逐字复刻 `sim_match.rs::hash_order` 的 tag 与字段编码。
fn formal_order_hash(order: &OrderRecord) -> u64 {
    let mut hasher = StateHasher::new();
    match *order {
        OrderRecord::Idle => hasher.write_u8(0),
        OrderRecord::Stop => hasher.write_u8(1),
        OrderRecord::Move { x, y, group } => {
            hasher.write_u8(2);
            hasher.write_i64(x);
            hasher.write_i64(y);
            hasher.write_u32(group);
        }
        OrderRecord::Attack { target } => {
            hasher.write_u8(3);
            hasher.write_u64(target);
        }
        OrderRecord::HoldPosition => hasher.write_u8(4),
        OrderRecord::AttackMove { x, y, group } => {
            hasher.write_u8(5);
            hasher.write_i64(x);
            hasher.write_i64(y);
            hasher.write_u32(group);
        }
        OrderRecord::AttackMoveEngaged {
            x,
            y,
            group,
            target,
        } => {
            hasher.write_u8(6);
            hasher.write_i64(x);
            hasher.write_i64(y);
            hasher.write_u32(group);
            hasher.write_u64(target);
        }
        OrderRecord::Patrol {
            x,
            y,
            anchor_x,
            anchor_y,
            group,
            leg,
        } => {
            hasher.write_u8(7);
            hasher.write_i64(x);
            hasher.write_i64(y);
            hasher.write_i64(anchor_x);
            hasher.write_i64(anchor_y);
            hasher.write_u32(group);
            hasher.write_u8(u8::from(leg));
        }
    }
    hasher.finish()
}

/// 缺陷态：4 个新订单变体的编码被漏掉，统一坍缩成 `Idle` 的 tag 0。
fn degenerate_order_hash_omit_new_variants(order: &OrderRecord) -> u64 {
    let mut hasher = StateHasher::new();
    match *order {
        OrderRecord::HoldPosition
        | OrderRecord::AttackMove { .. }
        | OrderRecord::AttackMoveEngaged { .. }
        | OrderRecord::Patrol { .. }
        | OrderRecord::Idle => hasher.write_u8(0),
        OrderRecord::Stop => hasher.write_u8(1),
        OrderRecord::Move { x, y, group } => {
            hasher.write_u8(2);
            hasher.write_i64(x);
            hasher.write_i64(y);
            hasher.write_u32(group);
        }
        OrderRecord::Attack { target } => {
            hasher.write_u8(3);
            hasher.write_u64(target);
        }
    }
    hasher.finish()
}

fn new_orders() -> Vec<(&'static str, OrderRecord)> {
    vec![
        ("hold", OrderRecord::HoldPosition),
        (
            "attack_move",
            OrderRecord::AttackMove {
                x: sf(9).raw(),
                y: 0,
                group: 0,
            },
        ),
        (
            "engaged",
            OrderRecord::AttackMoveEngaged {
                x: sf(9).raw(),
                y: 0,
                group: 0,
                target: 2,
            },
        ),
        (
            "patrol",
            OrderRecord::Patrol {
                x: sf(9).raw(),
                y: 0,
                anchor_x: 0,
                anchor_y: 0,
                group: 0,
                leg: true,
            },
        ),
    ]
}

/// 不变量：4 个新订单 MUST 彼此可分辨、且都不同于 `Idle`。
fn formal_orders_are_distinct() -> bool {
    let mut seen = vec![formal_order_hash(&OrderRecord::Idle)];
    for (_, order) in new_orders() {
        let hash = formal_order_hash(&order);
        if seen.contains(&hash) {
            return false;
        }
        seen.push(hash);
    }
    true
}

#[test]
fn reverse_validation_hash_order_formal_passes_the_assertion() {
    assert!(
        formal_orders_are_distinct(),
        "reason=formal_hash_distinguishes_all_new_order_variants"
    );
    let idle = formal_order_hash(&OrderRecord::Idle);
    for (name, order) in new_orders() {
        assert_ne!(
            formal_order_hash(&order),
            idle,
            "reason={name}_formal_hash_differs_from_idle"
        );
    }
}

#[test]
fn reverse_validation_hash_order_degenerate_fails_the_same_assertion() {
    assert!(
        formal_orders_are_distinct(),
        "reason=formal_still_distinguishes_new_variants"
    );
    // 退化态：4 个新变体哈希全部碰撞成 Idle。
    let idle = degenerate_order_hash_omit_new_variants(&OrderRecord::Idle);
    for (name, order) in new_orders() {
        assert_eq!(
            degenerate_order_hash_omit_new_variants(&order),
            idle,
            "reason={name}_degenerate_hash_collides_with_idle"
        );
        // 元断言：退化编码 MUST 与正式编码可分辨，防恒真。
        assert_ne!(
            degenerate_order_hash_omit_new_variants(&order),
            formal_order_hash(&order),
            "reason={name}_degenerate_must_differ_from_formal"
        );
    }
}

// ---------------------------------------------------------------------------
// 缺陷态②：order_record / order_from_record 漏写 / 漏恢复（连真实 API）
// ---------------------------------------------------------------------------

/// 把基准局的单位订单篡改成 `replacement`，再走真实 `restore_snapshot`
/// 构造「订单记录写错 / 恢复漏掉」的退化态。
fn restore_with_rewritten_order(sim: &RtsMatch, replacement: OrderRecord) -> (RtsMatch, Snapshot) {
    let mut snapshot = sim.capture_snapshot();
    let record = snapshot
        .positions
        .iter_mut()
        .find(|p| p.entity == 1)
        .expect("reason=entity_1_present");
    record.order = replacement;
    let restored = RtsMatch::restore_snapshot(
        snapshot.clone(),
        StaticWorld::default(),
        config().content_hash,
    )
    .expect("reason=rewritten_order_snapshot_is_restorable");
    (restored, snapshot)
}

#[test]
fn reverse_validation_order_record_formal_passes_four_way_sync() {
    let base = idle_match();
    let base_hash = base.compute_state_hash();
    let base_snapshot = base.capture_snapshot();
    for (name, order) in new_orders() {
        let (degraded, injected) = restore_with_rewritten_order(&base, order);
        // 元断言：篡改确实发生、且缺陷态可恢复（非碰巧被拒绝）。
        assert_ne!(
            injected.positions[0].order, base_snapshot.positions[0].order,
            "reason={name}_injection_actually_changed_the_order"
        );
        // ① hash_order：订单 MUST 进入 FNV-1a 状态哈希。
        assert_ne!(
            degraded.compute_state_hash(),
            base_hash,
            "reason={name}_order_enters_state_hash"
        );
        // ② first_difference：订单差异 MUST 被诊断为 units。
        assert_eq!(
            base.first_difference(&degraded),
            Some("units"),
            "reason={name}_order_enters_first_difference"
        );
        // ③ order_record / order_from_record：快照往返 MUST 保真。
        assert_eq!(
            degraded.capture_snapshot().positions[0].order,
            order,
            "reason={name}_order_survives_snapshot_roundtrip"
        );
        assert_ne!(
            degraded.capture_snapshot(),
            base_snapshot,
            "reason={name}_order_enters_snapshot"
        );
    }
}

#[test]
fn reverse_validation_order_record_degenerate_fails_the_same_assertion() {
    let base = idle_match();
    let base_hash = base.compute_state_hash();
    // 缺陷态：order_record 把新订单一律写成 Idle（等价于「漏写新变体」）。
    // 走同一个真实恢复路径，注入 Idle 而不是新订单，证明「哈希不会变化」。
    let (degenerate, injected) = restore_with_rewritten_order(&base, OrderRecord::Idle);
    assert_eq!(
        injected.positions[0].order,
        OrderRecord::Idle,
        "reason=degenerate_injection_is_idle"
    );
    assert_eq!(
        degenerate.compute_state_hash(),
        base_hash,
        "reason=idle_order_does_not_change_the_hash"
    );
    assert_eq!(base.first_difference(&degenerate), None);
    // 元断言：正式态（任一新订单）与退化态 MUST 可分辨。
    let (formal, _) = restore_with_rewritten_order(&base, OrderRecord::HoldPosition);
    assert_ne!(
        formal.compute_state_hash(),
        degenerate.compute_state_hash(),
        "reason=formal_and_degenerate_states_must_be_distinguishable"
    );
}

// ---------------------------------------------------------------------------
// 缺陷态③：巡逻到达退化为 Idle / leg 不翻转（连真实 step）
// ---------------------------------------------------------------------------

/// 正式：到达后订单仍是 `Patrol` 且 `leg` 翻转。
fn formal_finish_patrol(order: OrderRecord) -> OrderRecord {
    match order {
        OrderRecord::Patrol {
            x,
            y,
            anchor_x,
            anchor_y,
            group,
            leg,
        } => OrderRecord::Patrol {
            x,
            y,
            anchor_x,
            anchor_y,
            group,
            leg: !leg,
        },
        other => other,
    }
}

/// 缺陷态：`finish_order` 漏掉巡逻分支，退化成普通到达 → `Idle`。
fn degenerate_finish_patrol(order: OrderRecord) -> OrderRecord {
    match order {
        OrderRecord::Patrol { .. } => OrderRecord::Idle,
        other => other,
    }
}

fn patrol_leg() -> OrderRecord {
    OrderRecord::Patrol {
        x: sf(3).raw(),
        y: 0,
        anchor_x: 0,
        anchor_y: 0,
        group: 0,
        leg: true,
    }
}

#[test]
fn reverse_validation_patrol_leg_formal_passes_the_assertion() {
    let formal = formal_finish_patrol(patrol_leg());
    assert!(matches!(formal, OrderRecord::Patrol { leg: false, .. }));
    // 生产实现：真实 step() 跑到巡逻到达后，订单 MUST 始终是 Patrol。
    let mut sim = RtsMatch::create(config());
    sim.submit_command(Command::new(
        Frame::new(0),
        1,
        1,
        CommandKind::Spawn {
            x: sf(0),
            y: sf(0),
            hp: 100,
            speed: sf(3),
            attack_damage: 0,
            attack_range: sf(0),
            unit_def: 0,
            facing: 0,
        },
    ))
    .unwrap();
    sim.submit_command(Command::new(
        Frame::new(1),
        1,
        2,
        CommandKind::Patrol {
            entity: EntityId::new(1).unwrap(),
            x: sf(3),
            y: sf(0),
            group: 0,
            append: false,
        },
    ))
    .unwrap();
    sim.step(); // frame 0：装配单位
    sim.step(); // frame 1：巡逻订单生效（此前仍是 Idle，不纳入判定）
    for _ in 0..600 {
        sim.step();
        let order = sim.capture_snapshot().positions[0].order;
        assert!(
            matches!(order, OrderRecord::Patrol { .. }),
            "reason=production_patrol_must_not_degrade_to_idle"
        );
    }
}

#[test]
fn reverse_validation_patrol_leg_degenerate_fails_the_same_assertion() {
    let formal = formal_finish_patrol(patrol_leg());
    let degenerate = degenerate_finish_patrol(patrol_leg());
    assert!(matches!(formal, OrderRecord::Patrol { leg: false, .. }));
    assert_eq!(
        degenerate,
        OrderRecord::Idle,
        "reason=degenerate_finish_degrades_to_idle"
    );
    // 元断言：正式 / 退化 MUST 可分辨。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_finish_must_differ_from_formal"
    );
}

// ---------------------------------------------------------------------------
// 缺陷态④：R1.4 / 归属过滤失效、敌方单位误生成命令
// ---------------------------------------------------------------------------

#[test]
fn reverse_validation_enemy_command_filter_formal_and_degenerate_differ() {
    let mut sim = RtsMatch::create(config());
    for (player, seq, x) in [(1, 1, 0), (2, 2, 2)] {
        sim.submit_command(Command::new(
            Frame::new(0),
            player,
            seq,
            CommandKind::Spawn {
                x: sf(x),
                y: sf(0),
                hp: 100,
                speed: sf(3),
                attack_damage: 0,
                attack_range: sf(0),
                unit_def: 0,
                facing: 0,
            },
        ))
        .unwrap();
    }
    for seq in 2..5 {
        sim.submit_command(Command::new(
            Frame::new(1),
            1,
            seq,
            CommandKind::HoldPosition {
                entity: EntityId::new(2).unwrap(),
            },
        ))
        .unwrap();
    }
    for _ in 0..4 {
        sim.step();
    }
    // 正式：敌方单位（owner 2）MUST NOT 收到 player 1 的命令，保持 Idle。
    let formal = sim.capture_snapshot().positions[1].order;
    assert_eq!(formal, OrderRecord::Idle);
    // 缺陷态：过滤失效会误把敌方单位设成 HoldPosition。
    let degenerate = OrderRecord::HoldPosition;
    // 元断言：正式 / 退化 MUST 可分辨。
    assert_ne!(
        formal, degenerate,
        "reason=enemy_command_must_be_filtered_not_generated"
    );
}

// ---------------------------------------------------------------------------
// 缺陷态⑤：去掉旧 v11 明确拒绝（连真实 RtsMatch::restore_snapshot）
// ---------------------------------------------------------------------------

fn version_gate_rejects_v11(sim: &RtsMatch, gate_enabled: bool) -> bool {
    let mut old = sim.capture_snapshot();
    old.version = OLD_VERSION;
    if !gate_enabled {
        old.version = SNAPSHOT_VERSION;
    }
    let version_rejected = matches!(
        RtsMatch::restore_snapshot(old, StaticWorld::default(), config().content_hash),
        Err(SnapshotError::UnsupportedVersion { found: OLD_VERSION })
    );
    let mut old_sim = sim.capture_snapshot();
    old_sim.sim_version = OLD_VERSION;
    if !gate_enabled {
        old_sim.sim_version = SIM_VERSION;
    }
    let sim_rejected = matches!(
        RtsMatch::restore_snapshot(old_sim, StaticWorld::default(), config().content_hash),
        Err(SnapshotError::SimVersionMismatch {
            found: OLD_VERSION,
            expected: SIM_VERSION,
        })
    );
    version_rejected && sim_rejected && SNAPSHOT_VERSION == 19 && SIM_VERSION == 19
}

#[test]
fn reverse_validation_old_v11_reject_formal_passes_the_assertion() {
    let sim = idle_match();
    assert!(
        version_gate_rejects_v11(&sim, true),
        "reason=formal_old_v11_explicitly_rejected"
    );
}

#[test]
fn reverse_validation_old_v11_reject_degenerate_fails_the_same_assertion() {
    let sim = idle_match();
    assert!(
        version_gate_rejects_v11(&sim, true),
        "reason=formal_still_rejects_v11"
    );
    assert!(
        !version_gate_rejects_v11(&sim, false),
        "reason=degenerate_silently_accepts_v11_fails_same_assertion"
    );
    // 元断言：退化态的恢复确实成功（证明闸门被去掉而非碰巧拒绝）。
    let mut upgraded = sim.capture_snapshot();
    upgraded.version = SNAPSHOT_VERSION;
    upgraded.sim_version = SIM_VERSION;
    assert!(
        RtsMatch::restore_snapshot(upgraded, StaticWorld::default(), config().content_hash).is_ok(),
        "reason=degenerate_v11_restore_ok_after_silent_upgrade"
    );
}
