//! M6 触发器事件 / 条件 / 动作闭环、显式拒单、双实例交错与快照恢复
//! CPU 判据（D2 / R12.7 / R7.6 / ADR 0002 §6-8）。

mod m6_common;
use m6_common::*;

use w3_core::{
    JassInstruction, JassRejection, JassTrigger, JassWorldView, RtsMatch, StaticWorld,
    jass_plan_action,
};

/// 合法事件按稳定触发序码分派、真改权威状态，内部命令不入队。
#[test]
fn legal_trigger_dispatch_changes_authority_without_command_injection() {
    let defs = injected_defs();
    let mut sim = make(&defs);
    advance(&mut sim, 1);
    let plan = sim.probe_jass_trigger(1).unwrap();
    assert_eq!(plan.order, 1);
    assert_eq!(plan.behavior, BEHAVIOR_BUILD);
    assert_eq!(plan.argument, BUILDING_DEF as i64);
    assert_eq!(plan.cursor, 15);
    assert_eq!(plan.calls, vec![NATIVE_BASE + 1]);
    assert_eq!(sim.jass_vm_view().consumed_orders, Vec::<u32>::new());

    advance(&mut sim, 10);
    let snapshot = sim.capture_snapshot();
    assert_eq!(sim.jass_vm_view().consumed_orders, vec![1]);
    assert_eq!(sim.jass_vm_view().sequence, 1);
    assert_eq!(sim.jass_vm_view().cursor, 15);
    let enemy = snapshot
        .positions
        .iter()
        .find(|record| record.owner == ENEMY)
        .unwrap();
    assert_eq!(enemy.gameplay.production.len(), 1, "reason=build_enqueued");
    assert_eq!(enemy.gameplay.production[0].unit_def, BUILDING_DEF);
    assert!(enemy.gameplay.production[0].is_building);
    assert!(
        snapshot.gameplay.commands.pending().is_empty(),
        "reason=no_internal_command_in_queue"
    );
    assert!(
        snapshot.pending_commands.is_empty(),
        "reason=no_network_command"
    );
    // 元断言：探测是只读的，未推进执行游标 / 消费序列。
    assert_eq!(sim.probe_jass_trigger(1).unwrap().sequence, 1);
}

/// 非法事件 / 条件未满足 / 无目标 / 错配原生函数显式拒单且不改权威状态。
#[test]
fn invalid_events_no_target_and_native_mismatch_are_rejected_without_writes() {
    let mut unknown_event = script_defs();
    unknown_event
        .triggers
        .insert(1, JassTrigger::new(99, COND_ALWAYS, NATIVE_BASE + 1, 0));
    let unknown_event_defs = base_defs().with_jass_scripts(unknown_event);
    let mut sim = make(&unknown_event_defs);
    advance(&mut sim, 1);
    assert_eq!(
        sim.probe_jass_trigger(1),
        Err(JassRejection::UnknownEvent(99)),
        "reason=unknown_event"
    );

    let mut inactive = script_defs();
    inactive.triggers.insert(
        1,
        JassTrigger::new(EVENT_PLAYERS_ACTIVE, COND_ALWAYS, NATIVE_BASE + 1, 0),
    );
    let mut inactive_sim = make(&base_defs().with_jass_scripts(inactive));
    advance(&mut inactive_sim, 1);
    assert_eq!(
        inactive_sim.probe_jass_trigger(1),
        Err(JassRejection::EventNotMatched),
        "reason=event_not_matched"
    );

    let mut mismatch = script_defs();
    mismatch
        .instructions
        .insert(13, JassInstruction::new(OP_CALL, 0, 0, NATIVE_BASE + 2));
    let mut mismatch_sim = make(&base_defs().with_jass_scripts(mismatch));
    advance(&mut mismatch_sim, 1);
    assert_eq!(
        mismatch_sim.probe_jass_trigger(1),
        Err(JassRejection::NativeMismatch {
            expected: NATIVE_BASE + 1,
            found: NATIVE_BASE + 2,
        }),
        "reason=native_mismatch"
    );
    assert_eq!(
        jass_plan_action(
            &script_defs(),
            NATIVE_BASE + 1,
            1,
            &JassWorldView::default()
        ),
        Err(JassRejection::NoTarget),
        "reason=no_target"
    );
    assert_eq!(
        jass_plan_action(&script_defs(), 999, 1, &JassWorldView::default()),
        Err(JassRejection::NativeNotRegistered(999)),
        "reason=native_not_registered"
    );

    // 退化登记推进到决策帧后都不改玩法权威态、不落决策项。
    let mismatch_defs = base_defs().with_jass_scripts({
        let mut scripts = script_defs();
        scripts
            .instructions
            .insert(13, JassInstruction::new(OP_CALL, 0, 0, NATIVE_BASE + 2));
        scripts
    });
    for defs in [unknown_event_defs, mismatch_defs] {
        let mut broken = make(&defs);
        let before = broken.capture_snapshot();
        advance(&mut broken, 12);
        let after = broken.capture_snapshot();
        // 失效的序码 1 不落决策项、探测仍显式拒单；后续合法序码照常按稳定序推进。
        assert!(
            !broken.jass_vm_view().consumed_orders.contains(&1),
            "reason=invalid_order_not_consumed"
        );
        assert!(
            broken.probe_jass_trigger(1).is_err(),
            "reason=still_rejected"
        );
        assert!(
            after.gameplay.commands.pending().is_empty(),
            "reason=no_command_injection"
        );
        assert_eq!(before.gameplay.behaviors, after.gameplay.behaviors);
        assert_eq!(before.gameplay.waves, after.gameplay.waves);
        assert_eq!(before.gameplay.victory, after.gameplay.victory);
        // 元断言：两台退化实现确实各自推进了后续合法序码，不是零写空断言。
        assert_eq!(broken.jass_vm_view().consumed_orders, vec![2]);
    }
}

/// 条件阈值由冻结登记驱动：不满足即拒单，不进入解释执行。
#[test]
fn condition_threshold_is_definition_driven_and_rejects_without_vm_execution() {
    let mut scripts = script_defs();
    scripts.triggers.insert(
        1,
        JassTrigger::new(
            EVENT_IDLE_ENTITY,
            COND_CURSOR_AT_LEAST,
            NATIVE_BASE + 1,
            999,
        ),
    );
    let defs = base_defs().with_jass_scripts(scripts);
    let mut sim = make(&defs);
    advance(&mut sim, 1);
    assert_eq!(
        sim.probe_jass_trigger(1),
        Err(JassRejection::ConditionNotMet),
        "reason=threshold_not_met"
    );
    advance(&mut sim, 11);
    assert_eq!(
        sim.probe_jass_trigger(1),
        Err(JassRejection::ConditionNotMet)
    );
    assert!(!sim.jass_vm_view().consumed_orders.contains(&1));
    // 元断言：拒单后其它合法序码仍按稳定序推进，不是整局停摆的空断言。
    assert_eq!(sim.jass_vm_view().consumed_orders, vec![2]);
}

/// 同 seed 可复现、不同 seed 权威态可分辨（既有主 LCG，无第二套随机流）。
#[test]
fn same_seed_reproduces_vm_decisions_and_changed_seed_diverges() {
    let defs = injected_defs();
    let mut a = make(&defs);
    let mut b = make(&defs);
    assert_interleaved_equal(&mut a, &mut b, 36);
    let mut variant = w3_core::RtsMatch::create_with_definitions(
        w3_core::MatchConfig {
            seed: SEED ^ 1,
            logic_fps: 30,
            content_hash: defs.content_hash(),
        },
        w3_core::StaticWorld::default(),
        defs.clone(),
    );
    for command in seats() {
        variant.submit_command(command).unwrap();
    }
    for command in opening() {
        variant.submit_gameplay_command(command).unwrap();
    }
    advance(&mut variant, 36);
    assert_ne!(a.compute_state_hash(), variant.compute_state_hash());
    assert!(a.first_difference(&variant).is_some());
    // 元断言：决策消费序列相同（决策不依赖第二套随机流），差异在主随机流。
    assert_eq!(
        a.jass_vm_view().consumed_orders,
        variant.jass_vm_view().consumed_orders
    );
    assert_eq!(a.jass_vm_view().sequence, variant.jass_vm_view().sequence);
}

/// 表现层只读投影：owned VM 视图 / `read_view` / `drain_events` 不反写权威态。
#[test]
fn readonly_vm_and_world_projections_never_change_authoritative_hash() {
    let defs = injected_defs();
    let mut sim = make(&defs);
    advance(&mut sim, 12);
    let before = sim.compute_state_hash();
    let mut vm = sim.jass_vm_view();
    vm.cursor = 999;
    vm.sequence = 999;
    vm.consumed_orders.clear();
    let mut world = sim.read_view();
    world.tick = 999;
    let events = sim.drain_events();
    assert!(!events.is_empty(), "reason=events_exist");
    assert_eq!(sim.compute_state_hash(), before, "reason=no_writeback");
    assert_eq!(sim.jass_vm_view().cursor, 15);
    assert_eq!(sim.first_difference(&sim), None);
}

/// 双实例交错逐帧哈希 / 快照一致，帧 N 恢复后从 N+1 继续无重复消费。
#[test]
fn interleaved_instances_and_snapshot_resume_share_one_consumption_sequence() {
    let defs = injected_defs();
    let mut a = make(&defs);
    let mut b = make(&defs);
    assert_interleaved_equal(&mut a, &mut b, 36);
    assert_eq!(a.first_difference(&b), None);
    let view = a.jass_vm_view();
    assert_eq!(view.consumed_orders, vec![1, 2, 3]);
    assert_eq!(view.sequence, 3);
    assert_eq!(view.cursor, 35);

    let snap = a.capture_snapshot();
    let mut restored =
        RtsMatch::restore_snapshot(snap.clone(), StaticWorld::default(), defs.content_hash())
            .unwrap();
    assert_eq!(restored.jass_vm_view(), view);
    for frame in 36..70 {
        a.step();
        restored.step();
        assert_eq!(
            a.compute_state_hash(),
            restored.compute_state_hash(),
            "reason=frame_{frame}"
        );
        assert_eq!(a.capture_snapshot(), restored.capture_snapshot());
        assert_eq!(a.first_difference(&restored), None);
    }
    let final_view = a.jass_vm_view();
    assert_eq!(final_view.consumed_orders, ORDERS.to_vec());
    assert_eq!(final_view.sequence, 6);
    assert_eq!(final_view.consumed_orders.len() as u32, final_view.sequence);
    // 元断言：消费序列确实随时间推进，不是恒 0 的恒真断言。
    assert_ne!(final_view.sequence, view.sequence);
    assert_ne!(final_view.cursor, view.cursor);
}
