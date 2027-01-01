//! `ai_multi_target_pass` 回归（同模块外置，守单文件代码预算）。
//!
//! 经既有 `create_with_definitions` / `submit_*` / `step()` / `capture_snapshot()`
//! 生产接缝验证 v30 多目标编排：稳定席位序、两席各被驱动、共享日程只推进
//! 一次、第三席不被全局扫描误伤；不旁路写权威状态、不新增随机流。

use super::*;
use std::collections::BTreeSet;

const FIRST: u8 = 1;
const SECOND: u8 = 2;
const THIRD: u8 = 3;
const ADVANCE_FRAMES: u64 = 25;
const NEUTRAL_PERIOD: u32 = 10;

fn spawn(owner: u8, sequence: u32, x: i64) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).unwrap(),
            y: SimFixed::from_int(0).unwrap(),
            hp: 100,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 10,
            attack_range: SimFixed::from_int(10).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    )
}

fn set_ai(player: u8, sequence: u32) -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(0),
        player,
        sequence,
        GameplayCommandKind::SetAi { enabled: true },
    )
}

/// 三席开局 + 按给定顺序提交若干 `SetAi`（未注入态走中性 `Gather` 回落）。
fn make(targets: &[u8]) -> RtsMatch {
    let frozen = FrozenDefinitions::empty();
    let config = MatchConfig {
        seed: 0x5eed,
        logic_fps: 30,
        content_hash: frozen.content_hash(),
    };
    let mut sim = RtsMatch::create_with_definitions(config, StaticWorld::default(), frozen.clone());
    for (index, owner) in [FIRST, SECOND, THIRD].into_iter().enumerate() {
        sim.submit_command(spawn(owner, index as u32 + 1, index as i64))
            .unwrap();
    }
    for (index, &player) in targets.iter().enumerate() {
        sim.submit_gameplay_command(set_ai(player, index as u32 + 1))
            .unwrap();
    }
    sim
}

fn advance(sim: &mut RtsMatch, frames: u64) {
    for _ in 0..frames {
        sim.step();
    }
}

/// 稳定席位序的 `gathered` 观测（既有权威字段，未注入中性回落真改）。
fn gathered(sim: &RtsMatch) -> Vec<(u8, i64)> {
    sim.capture_snapshot()
        .positions
        .iter()
        .map(|record| (record.owner, record.gameplay.gathered))
        .collect()
}

/// 两个目标席各自被驱动：插入逆序仍按 `BTreeSet` 升序决策，第三席不受影响。
#[test]
fn dual_targets_each_drive_their_own_idle_units() {
    let mut sim = make(&[SECOND, FIRST]);
    advance(&mut sim, ADVANCE_FRAMES);
    let snapshot = sim.capture_snapshot();
    assert_eq!(
        snapshot.gameplay.ai.targets,
        BTreeSet::from([FIRST, SECOND]),
        "reason=targets_are_sorted_and_idempotent"
    );
    assert_eq!(
        snapshot.gameplay.ai.decision_period, NEUTRAL_PERIOD,
        "reason=shared_period_is_neutral"
    );
    let rows = gathered(&sim);
    for player in [FIRST, SECOND] {
        assert!(
            rows.iter()
                .any(|&(owner, amount)| owner == player && amount > 0),
            "reason=every_target_is_driven player={player} rows={rows:?}"
        );
    }
    assert!(
        rows.iter()
            .all(|&(owner, amount)| owner != THIRD || amount == 0),
        "reason=no_global_scan player={THIRD} rows={rows:?}"
    );
}

/// 共享日程只推进一次：多目标的决策帧仍按单一中性周期对齐，不因目标数翻倍。
#[test]
fn shared_schedule_advances_once_per_decision_frame() {
    let mut dual = make(&[FIRST, SECOND]);
    let mut single = make(&[FIRST]);
    advance(&mut dual, ADVANCE_FRAMES);
    advance(&mut single, ADVANCE_FRAMES);
    let left = dual.capture_snapshot();
    let right = single.capture_snapshot();
    assert_eq!(
        left.gameplay.ai.next_decision_frame, right.gameplay.ai.next_decision_frame,
        "reason=schedule_is_shared_not_per_target"
    );
    assert_eq!(
        left.gameplay.ai.decision_period, right.gameplay.ai.decision_period,
        "reason=period_is_shared_not_per_target"
    );
    assert_eq!(
        left.gameplay.ai.first_difference(&right.gameplay.ai),
        Some("ai_targets"),
        "reason=independent_diagnosis_for_target_set"
    );
    assert_ne!(
        dual.compute_state_hash(),
        single.compute_state_hash(),
        "reason=second_target_changes_authoritative_hash"
    );
}
