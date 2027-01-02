//! 只读战斗表现反馈投影单测（R6.1 / R6.4 / ADR 0002）。

use w3_core::{AuraState, CastRuntime, Event, EventKind, Snapshot};

use super::CombatFeedbackView;

#[test]
fn feedback_projects_auras_casts_and_hit_events_without_mutating_snapshot() {
    let mut snapshot = base_snapshot();
    snapshot.gameplay.auras.insert(
        1,
        AuraState {
            source: w3_core::EntityId::new(7).unwrap(),
            ability: 1234,
            remaining: 90,
            side: 0,
            radius_raw: 256 * 65536,
            duration_frames: 300,
        },
    );
    let mut position = w3_core::PositionRecord {
        entity: 7,
        def_id: 999,
        x: 0,
        y: 0,
        facing: 0,
        speed: 0,
        hp: 100,
        max_hp: 100,
        owner: 1,
        attack_damage: 0,
        attack_range: 0,
        turn_rate: 0,
        alive: true,
        order: w3_core::OrderRecord::Idle,
        pending: Vec::new(),
        goal: None,
        path: Vec::new(),
        path_index: 0,
        blocked_frames: 0,
        group: 0,
        gameplay: Default::default(),
    };
    position.gameplay.cast = Some(CastRuntime {
        ability: 4321,
        target: w3_core::EntityId::new(9).unwrap(),
        remaining_frames: 12,
        channel: false,
    });
    snapshot.positions.push(position);
    let events = vec![
        Event {
            frame: 1,
            sequence: 1,
            entity: 9,
            kind: EventKind::AttackHit,
        },
        Event {
            frame: 2,
            sequence: 2,
            entity: 7,
            kind: EventKind::ItemUsed,
        },
        // 重复投递同一事实事件不会改变投影之外的任何权威状态。
        Event {
            frame: 1,
            sequence: 1,
            entity: 9,
            kind: EventKind::AttackHit,
        },
    ];
    let before = snapshot.clone();
    let feedback = CombatFeedbackView::derive(&snapshot, &events);
    assert_eq!(snapshot, before, "reason=projection_read_only");
    assert_eq!(feedback.auras.len(), 1);
    assert_eq!(feedback.auras[0].source, 7);
    assert_eq!(feedback.auras[0].radius_world, 256.0);
    assert_eq!(feedback.projectiles.len(), 1);
    assert_eq!(feedback.projectiles[0].ability, 4321);
    assert_eq!(feedback.projectiles[0].target, 9);
    assert_eq!(feedback.hits.len(), 3);
    assert_eq!(feedback.event_count, 3);
    assert!(!feedback.is_empty());
    assert!(CombatFeedbackView::derive(&base_snapshot(), &[]).is_empty());
}

/// 合成只读快照基线（不自造权威字段，直接取空对局的只读快照拷贝）。
fn base_snapshot() -> Snapshot {
    crate::FixedStepClient::new(0x5eed, 0xC0FFEE, w3_core::StaticWorld::default())
        .sim()
        .capture_snapshot()
}
