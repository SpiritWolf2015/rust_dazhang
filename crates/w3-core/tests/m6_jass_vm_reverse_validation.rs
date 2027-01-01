//! M6 反向验证形态①：测试内构造缺陷等价态 + 元断言防恒真。
//!
//! 覆盖：消费顺序不稳定 / 随机流与决策态漏接哈希快照 / 触发事件重复投递 /
//! 名字白名单式退化分派 / 脚本决策注入联机命令帧流。同一批生产断言
//! 证明正式实现必通过、退化实现必失败（CODEBUDDY.md §5 / tasks 2.2）。

mod m6_common;
use m6_common::*;

use std::collections::BTreeMap;

use w3_core::{
    AiState, GameplayCommandKind, JassAction, JassScriptDefinitions, RtsMatch, Snapshot,
    StateHasher, StaticWorld, WorldGameplayState, jass_action_to_command, jass_consumed_orders,
    jass_record_decision, jass_task_key,
};

/// 退化消费序：把稳定键序倒过来（等价于按不稳定顺序抽取 / 分派）。
fn unstable_orders(tasks: &BTreeMap<u32, u32>) -> Vec<u32> {
    let mut reversed = jass_consumed_orders(tasks);
    reversed.reverse();
    reversed
}

/// 退化哈希：省略 `AiState.pending_tasks` 与目标值（等价于决策态漏接哈希）。
fn degenerate_ai_hash(ai: &AiState) -> u64 {
    let mut hasher = StateHasher::new();
    hasher.write_u8(u8::from(!ai.targets.is_empty()));
    hasher.write_u64(ai.next_decision_frame);
    hasher.write_u32(ai.decision_period);
    hasher.finish()
}

/// 正式权威玩法运行态的 FNV-1a 编码（公开哈希入口）。
fn formal_gameplay_hash(state: &WorldGameplayState) -> u64 {
    let mut hasher = StateHasher::new();
    state.hash(&mut hasher);
    hasher.finish()
}

/// 退化分派：所有行为码都返回同一个动作（等价于名字白名单 / 恒定分支）。
fn degenerate_dispatch(_behavior: u32) -> Option<GameplayCommandKind> {
    Some(GameplayCommandKind::SpawnWave { id: 1, period: 1 })
}

fn restore(snapshot: Snapshot, defs: &w3_core::FrozenDefinitions) -> RtsMatch {
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), defs.content_hash()).unwrap()
}

/// 缺陷态①：消费顺序改成不稳定顺序，稳定序断言必失败。
#[test]
fn reverse_validation_unstable_consumption_order_fails_the_same_assertion() {
    let defs = injected_defs();
    let mut sim = make(&defs);
    advance(&mut sim, 36);
    let formal = sim.jass_vm_view();
    assert_eq!(formal.consumed_orders, vec![1, 2, 3]);
    let tasks = &sim.capture_snapshot().gameplay.ai.pending_tasks;
    let degenerate = unstable_orders(tasks);
    assert_ne!(
        degenerate, formal.consumed_orders,
        "reason=unstable_order_differs"
    );
    // 元断言：倒序确实由同一批序码构成，不是凭空构造的空断言。
    assert_eq!(degenerate, vec![3, 2, 1]);
    let mut reversed_tasks = BTreeMap::new();
    for order in [6, 4, 2, 5, 3, 1] {
        jass_record_decision(&mut reversed_tasks, order, 10 * order, 1);
    }
    assert_eq!(jass_consumed_orders(&reversed_tasks), ORDERS.to_vec());
}

/// 缺陷态②：决策态漏接哈希 / 快照，正式四处同步必能区分并诊断。
#[test]
fn reverse_validation_omitted_decision_fields_fail_the_same_assertion() {
    let defs = injected_defs();
    let mut sim = make(&defs);
    advance(&mut sim, 36);
    let snapshot = sim.capture_snapshot();
    let base = snapshot.gameplay.clone();
    let mut variant = base.clone();
    variant.ai.pending_tasks.remove(&jass_task_key(3));
    assert_eq!(
        degenerate_ai_hash(&base.ai),
        degenerate_ai_hash(&variant.ai),
        "reason=degenerate_hash_collides"
    );
    assert_ne!(
        formal_gameplay_hash(&base),
        formal_gameplay_hash(&variant),
        "reason=formal_hash_distinguishes_pending_tasks"
    );
    assert_eq!(
        base.first_difference(&variant),
        Some("ai_pending_tasks"),
        "reason=diagnosis_names_pending_tasks"
    );
    let mut changed = snapshot.clone();
    changed.gameplay = variant;
    let formal = restore(snapshot, &defs);
    let degenerate = restore(changed, &defs);
    assert_ne!(
        formal.compute_state_hash(),
        degenerate.compute_state_hash(),
        "reason=formal_match_hash_distinguishes_omission"
    );
    assert_eq!(
        formal.first_difference(&degenerate),
        Some("ai_pending_tasks"),
        "reason=formal_match_diagnosis"
    );
}

/// 缺陷态③：随机流漏接快照，正式 `rng` 编码与诊断必区分。
#[test]
fn reverse_validation_omitted_rng_stream_fails_the_same_assertion() {
    let defs = injected_defs();
    let mut sim = make(&defs);
    advance(&mut sim, 12);
    let snapshot = sim.capture_snapshot();
    let mut degenerate = snapshot.clone();
    degenerate.rng = snapshot.rng.wrapping_add(1);
    let formal = restore(snapshot, &defs);
    let dropped = restore(degenerate, &defs);
    assert_eq!(formal.first_difference(&dropped), Some("rng"));
    assert_ne!(formal.compute_state_hash(), dropped.compute_state_hash());
    // 元断言：退化态与正式态只差随机流，其它权威字段一致。
    assert_eq!(
        formal.capture_snapshot().gameplay,
        dropped.capture_snapshot().gameplay
    );
}

/// 缺陷态④：抹掉幂等哨兵导致触发事件重复投递 / 重复结算。
#[test]
fn reverse_validation_repeated_trigger_delivery_fails_the_same_assertion() {
    let defs = injected_defs();
    let mut original = make(&defs);
    advance(&mut original, 36);
    let snapshot = original.capture_snapshot();
    let formal = restore(snapshot.clone(), &defs);
    let mut degenerate_snapshot = snapshot;
    degenerate_snapshot
        .gameplay
        .ai
        .pending_tasks
        .remove(&jass_task_key(1));
    let degenerate = restore(degenerate_snapshot, &defs);
    assert_eq!(
        formal.first_difference(&degenerate),
        Some("ai_pending_tasks"),
        "reason=omitted_sentinel_is_diagnosed"
    );
    let mut formal_run = formal;
    let mut degenerate_run = degenerate;
    for _ in 0..34 {
        original.step();
        formal_run.step();
        degenerate_run.step();
    }
    assert_eq!(
        original.compute_state_hash(),
        formal_run.compute_state_hash(),
        "reason=formal_continues"
    );
    assert_ne!(
        original.compute_state_hash(),
        degenerate_run.compute_state_hash(),
        "reason=duplicate_delivery_must_diverge"
    );
    assert_eq!(formal_run.jass_vm_view().sequence, 6);
    // 元断言：重复投递真改权威状态（多一次建造生产），不只是哈希噪声。
    assert_ne!(
        formal_run.capture_snapshot().positions.len(),
        degenerate_run.capture_snapshot().positions.len(),
        "reason=duplicate_build_produced_extra"
    );
    assert_eq!(
        formal_run
            .capture_snapshot()
            .gameplay
            .ai
            .pending_tasks
            .get(&jass_task_key(1)),
        Some(&1)
    );
    assert_ne!(
        degenerate_run
            .capture_snapshot()
            .gameplay
            .ai
            .pending_tasks
            .get(&jass_task_key(1)),
        Some(&1),
        "reason=sentinel_reconsumed"
    );
    // 重复投递真改实体生成顺序，差异诊断按既有稳定字段序定位首个差异。
    assert!(
        degenerate_run.first_difference(&formal_run).is_some(),
        "reason=duplicate_delivery_diagnosed"
    );
    assert_eq!(formal_run.first_difference(&formal_run), None);
    assert_ne!(
        degenerate_run.capture_snapshot().gameplay.ai.pending_tasks,
        formal_run.capture_snapshot().gameplay.ai.pending_tasks,
        "reason=ledger_differs"
    );
}

/// 缺陷态⑤：分派改成恒定分支等价于名字白名单，正式按码分派必区分。
#[test]
fn reverse_validation_constant_dispatch_fails_the_same_assertion() {
    let scripts: JassScriptDefinitions = script_defs();
    let mut formal_kinds = Vec::new();
    let mut degenerate_kinds = Vec::new();
    for &order in &ORDERS {
        let native = scripts.native(NATIVE_BASE + order).unwrap();
        let action = JassAction {
            order,
            behavior: native.behavior,
            argument: native.argument,
            operand: native.operand,
            entity: w3_core::EntityId::new(2).unwrap(),
            target: w3_core::EntityId::new(1).unwrap(),
        };
        formal_kinds.push(jass_action_to_command(&action));
        degenerate_kinds.push(degenerate_dispatch(native.behavior));
    }
    let unique_formal: std::collections::BTreeSet<String> = formal_kinds
        .iter()
        .map(|kind| format!("{kind:?}"))
        .collect();
    let unique_degenerate: std::collections::BTreeSet<String> = degenerate_kinds
        .iter()
        .map(|kind| format!("{kind:?}"))
        .collect();
    assert_eq!(unique_formal.len(), 6, "reason=six_distinct_commands");
    assert_eq!(
        unique_degenerate.len(),
        1,
        "reason=degenerate_collapses_all"
    );
    // 元断言：退化分派对未知行为码也返回动作，正式分派显式拒绝。
    assert!(degenerate_dispatch(999).is_some());
    assert_eq!(
        jass_action_to_command(&JassAction {
            order: 1,
            behavior: 999,
            argument: 1,
            operand: 1,
            entity: w3_core::EntityId::new(2).unwrap(),
            target: w3_core::EntityId::new(1).unwrap(),
        }),
        None,
        "reason=unknown_behavior_returns_none"
    );
}

/// 缺陷态⑥：把脚本决策注入联机命令帧流，正式内部命令面必保持干净。
#[test]
fn reverse_validation_injected_decision_frame_stream_fails_the_same_assertion() {
    let defs = injected_defs();
    let mut formal = make(&defs);
    let mut degenerate = make(&defs);
    advance(&mut formal, 1);
    advance(&mut degenerate, 1);
    // 退化态等价于「AI 决策写回队列 / 注入重放」：外部提交一条同形态命令。
    degenerate
        .submit_gameplay_command(gp(
            1,
            ENEMY,
            9,
            GameplayCommandKind::Train {
                producer: w3_core::EntityId::new(2).unwrap(),
                unit_def: BUILDING_DEF,
                is_building: true,
            },
        ))
        .unwrap();
    formal.step();
    degenerate.step();
    assert!(
        formal
            .capture_snapshot()
            .gameplay
            .commands
            .pending()
            .is_empty(),
        "reason=formal_internal_commands_are_not_queued"
    );
    assert!(
        !degenerate
            .capture_snapshot()
            .gameplay
            .commands
            .pending()
            .is_empty()
            || formal.capture_snapshot().gameplay != degenerate.capture_snapshot().gameplay,
        "reason=degenerate_command_stream_changes_authority"
    );
    assert_ne!(
        formal.compute_state_hash(),
        degenerate.compute_state_hash(),
        "reason=injected_decision_must_diverge"
    );
    assert!(formal.first_difference(&degenerate).is_some());
    // 正式路径推进到六类决策完成后仍不写回命令队列。
    advance(&mut formal, 69);
    assert!(
        formal
            .capture_snapshot()
            .gameplay
            .commands
            .pending()
            .is_empty()
    );
    assert!(formal.capture_snapshot().pending_commands.is_empty());
}
