//! M6 AI 六类行为闭环与真人 VS AI 一局 1v1 Melee 三路径 CPU 判据
//! （D3 / R12.7 / R11.1 / R11.4 / R12.4 / §0.3 T5 / ADR 0002 §6-8）。

mod m6_common;
use m6_common::*;

use w3_core::{JassRejection, JassWorldView, RtsMatch, StaticWorld};

/// 六类行为按稳定序码确定性产出，真改权威状态且只结算一次。
#[test]
fn six_jass_behaviors_close_the_loop_in_stable_order() {
    let defs = injected_defs();
    let mut a = make(&defs);
    let mut b = make(&defs);
    assert_interleaved_equal(&mut a, &mut b, 70);
    assert_eq!(a.first_difference(&b), None);
    let snap = a.capture_snapshot();

    // 建造 / 训练：生产队列完成后经既有 `complete_production` 生成实体。
    assert!(snap.positions.len() > 2, "reason=build_and_train_produced");
    // 进攻：波次登记并逐帧推进计数。
    let wave = snap.gameplay.waves.get(&WAVE_ID).expect("wave registered");
    assert_eq!(wave.period, WAVE_PERIOD as u32);
    assert!(wave.count > 0, "reason=wave_advanced");
    // 战斗：真人席实体生命真改（既有 `EffectDef` 组合 / `Settlement`）。
    let human = snap
        .positions
        .iter()
        .find(|record| record.owner == HUMAN)
        .unwrap();
    assert!(human.hp < 100, "reason=combat_damage_applied");
    // 清野：效果组合登记进权威行为目录。
    let behavior = snap.gameplay.behaviors.get(&BEHAVIOR_ID).unwrap();
    assert_eq!(behavior.extra_effect.amount, CLEAR_EFFECT);
    // 结算：胜负唯一且只结算一次。
    assert!(snap.gameplay.victory.resolved);
    assert_eq!(snap.gameplay.victory.winner, Some(HUMAN));
    assert_eq!(snap.gameplay.victory.resolved_frame, 61);
    // 六类决策各一次、内部命令不写回队列与联机命令帧流。
    let view = a.jass_vm_view();
    assert_eq!(view.consumed_orders, ORDERS.to_vec());
    assert_eq!(view.sequence, 6);
    assert!(snap.gameplay.commands.pending().is_empty());
    assert!(snap.pending_commands.is_empty());
    // 元断言防恒真：正式注入与中性回落的权威态可分辨。
    let mut neutral = make(&neutral_defs());
    advance(&mut neutral, 70);
    assert_ne!(a.compute_state_hash(), neutral.compute_state_hash());
    assert!(!neutral.capture_snapshot().gameplay.victory.resolved);
    assert_eq!(neutral.jass_vm_view().consumed_orders, Vec::<u32>::new());
}

/// 玩家仍有效命令占用的实体 MUST NOT 被脚本决策选为主实体（R11.4）。
///
/// 覆盖此前派生漏掉的 `LevelUpHero` 等携带 `EntityId` 变体：执行帧置于
/// 未来使命令留在 pending 队列，只读探测 MUST 因该实体被排除而显式拒单。
/// 元断言防恒真：未占用时同一探测成功且确实选中该实体。
#[test]
fn reserved_entity_by_pending_player_command_is_not_selected_by_vm() {
    let defs = injected_defs();
    let mut sim = make(&defs);
    advance(&mut sim, 1);
    let reserved = EntityId::new(2).unwrap();
    assert_eq!(
        sim.probe_jass_trigger(1).unwrap().entity,
        reserved,
        "reason=free_entity_selected"
    );
    sim.submit_gameplay_command(gp(
        20,
        ENEMY,
        9,
        GameplayCommandKind::LevelUpHero { hero: reserved },
    ))
    .unwrap();
    assert_eq!(
        sim.probe_jass_trigger(1),
        Err(JassRejection::EventNotMatched),
        "reason=reserved_entity_excluded_from_idle"
    );
    // 事件码语义的静态元断言：拒单来自「无空闲实体」而非未知码。
    let mut view = JassWorldView::default();
    view.idle = vec![reserved.value()];
    assert!(w3_core::jass_event_matches(EVENT_IDLE_ENTITY, &view).unwrap());
    assert!(!w3_core::jass_event_matches(EVENT_IDLE_ENTITY, &JassWorldView::default()).unwrap());
}

/// 次实体同样 MUST NOT 被脚本决策选为主实体（R11.4 字段级口径）。
///
/// `Gather { unit, mine }` 的 `mine` 恰为目标席空闲实体，占用复核
/// MUST 取全部 `EntityId` 字段而非只取主实体，否则仍有效的玩家命令
/// 会被 VM 下发的决策覆盖。
#[test]
fn reserved_secondary_entity_by_pending_command_is_not_selected_by_vm() {
    let defs = injected_defs();
    let mut sim = make(&defs);
    advance(&mut sim, 1);
    let reserved = EntityId::new(2).unwrap();
    assert_eq!(sim.probe_jass_trigger(1).unwrap().entity, reserved);
    sim.submit_gameplay_command(gp(
        20,
        ENEMY,
        9,
        GameplayCommandKind::Gather {
            unit: EntityId::new(1).unwrap(),
            mine: reserved,
        },
    ))
    .unwrap();
    assert_eq!(
        sim.probe_jass_trigger(1),
        Err(JassRejection::EventNotMatched),
        "reason=reserved_secondary_entity_excluded_from_idle"
    );
}

/// 直接推进 / 快照恢复 / 回放重放三条路径逐帧哈希与快照相等。
#[test]
fn melee_1v1_direct_snapshot_and_replay_paths_agree_frame_by_frame() {
    let defs = injected_defs();
    let mut direct = make(&defs);
    // 回放路径：由帧 0 快照恢复后重放其中已冻结的外部真人命令流，
    // 不重复投递命令、不注入 AI 决策。
    let frame_zero = direct.capture_snapshot();
    let mut replay = RtsMatch::restore_snapshot(
        frame_zero.clone(),
        StaticWorld::default(),
        defs.content_hash(),
    )
    .unwrap();
    assert_eq!(
        replay.capture_snapshot().pending_commands,
        frame_zero.pending_commands,
        "reason=replay_uses_frozen_command_stream"
    );
    let mut restored: Option<RtsMatch> = None;
    for frame in 0..70 {
        if frame == 35 {
            let snapshot = direct.capture_snapshot();
            assert_eq!(replay.capture_snapshot(), snapshot, "reason=replay_at_N");
            restored = Some(
                RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), defs.content_hash())
                    .unwrap(),
            );
        }
        direct.step();
        replay.step();
        if let Some(sim) = restored.as_mut() {
            sim.step();
        }
        assert_eq!(
            direct.compute_state_hash(),
            replay.compute_state_hash(),
            "reason=replay_frame_{frame}"
        );
        assert_eq!(direct.capture_snapshot(), replay.capture_snapshot());
        assert_eq!(direct.first_difference(&replay), None);
        if let Some(sim) = restored.as_ref() {
            assert_eq!(
                direct.compute_state_hash(),
                sim.compute_state_hash(),
                "reason=restored_frame_{frame}"
            );
            assert_eq!(direct.capture_snapshot(), sim.capture_snapshot());
            assert_eq!(direct.first_difference(sim), None);
        }
    }
    let final_snapshot = direct.capture_snapshot();
    assert!(final_snapshot.gameplay.victory.resolved);
    assert_eq!(final_snapshot.gameplay.victory.winner, Some(HUMAN));
    assert_eq!(final_snapshot.gameplay.victory.resolved_frame, 61);
    assert_eq!(direct.jass_vm_view().sequence, 6);
    assert_eq!(replay.jass_vm_view().sequence, 6);
    assert_eq!(restored.unwrap().jass_vm_view().sequence, 6);
}
