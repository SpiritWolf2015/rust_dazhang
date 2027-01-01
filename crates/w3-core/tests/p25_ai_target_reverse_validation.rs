//! P25 批次 1（tasks 1.3）：改坏验红的缺陷态等价构造与元断言。
//!
//! 形态①：测试内构造「旧全局 AI 扫描」与「漏写目标的哈希 / 快照 / 恢复 /
//! 诊断」缺陷等价态，用同一个生产断言证明正式态通过、缺陷态必失败；
//! 并加元断言防退化（缺陷态 MUST 与正式态可分辨）。形态② A-B 对照
//! 由实施者临时改坏内核后跑同一批生产入口回归验红，命令输出见交付报告，
//! 不在仓库文档留痕。全部经 `submit_command` / `submit_gameplay_command` /
//! `step()` / `capture_snapshot()` / `restore_snapshot()` 生产接缝。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{
    AiState, Command, CommandKind, EntityId, Frame, FrozenDefinitions, GameplayCommand,
    GameplayCommandKind, MatchConfig, RtsMatch, SimFixed, Snapshot, StateHasher, StaticWorld,
    WorldGameplayState,
};

const NEUTRAL: u8 = 0;
const HUMAN: u8 = 1;
const ENEMY: u8 = 2;
const THIRD: u8 = 3;
const PERIOD: u64 = 10;

fn config(defs: &FrozenDefinitions) -> MatchConfig {
    MatchConfig {
        seed: 0x5eed,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    }
}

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

fn gp(frame: u64, player: u8, sequence: u32, kind: GameplayCommandKind) -> GameplayCommand {
    GameplayCommand::new(Frame::new(frame), player, sequence, kind)
}

fn seats() -> Vec<Command> {
    vec![
        spawn(HUMAN, 1, 0),
        spawn(ENEMY, 1, 1),
        spawn(THIRD, 1, 2),
        spawn(NEUTRAL, 1, 3),
    ]
}

fn make(commands: &[Command], gameplay: &[GameplayCommand]) -> RtsMatch {
    let defs = FrozenDefinitions::empty();
    let mut sim = RtsMatch::create_with_definitions(config(&defs), StaticWorld::default(), defs);
    for command in commands {
        sim.submit_command(*command).unwrap();
    }
    for command in gameplay {
        sim.submit_gameplay_command(*command).unwrap();
    }
    sim
}

fn advance(sim: &mut RtsMatch, frames: u64) {
    for _ in 0..frames {
        sim.step();
    }
}

fn counts_by_owner(sim: &RtsMatch) -> BTreeMap<u8, i64> {
    let mut counts = BTreeMap::new();
    for record in sim.capture_snapshot().positions {
        *counts.entry(record.owner).or_insert(0) += record.gameplay.gathered;
    }
    counts
}

/// 生产判据：只有目标席被 AI 决策操作，其它席（含真人 / 第三席 / 中立）保持空闲。
fn only_target_seat_is_gathered(sim: &RtsMatch, target: u8) -> bool {
    let counts = counts_by_owner(sim);
    counts.get(&target).copied().unwrap_or(0) > 0
        && [HUMAN, THIRD, NEUTRAL]
            .iter()
            .filter(|owner| **owner != target)
            .all(|owner| counts.get(owner).copied().unwrap_or(0) == 0)
}

/// 缺陷态等价：旧 `run_ai` 全局扫描等价于在决策帧为每个席的空闲实体
/// 投递同一条外部 `Gather` 命令（不经第二份权威状态、仍走生产入口）。
fn inject_global_scan(sim: &mut RtsMatch, frame: u64) {
    let mut sequence = 100;
    for record in sim.capture_snapshot().positions {
        if record.gameplay.gathered == 0 && record.alive {
            sim.submit_gameplay_command(gp(
                frame,
                record.owner,
                sequence,
                GameplayCommandKind::Gather {
                    unit: EntityId::new(record.entity).unwrap(),
                    mine: EntityId::NONE,
                },
            ))
            .unwrap();
            sequence += 1;
        }
    }
}

/// 缺陷态①：旧全局 AI 扫描在同一生产断言上验红。
#[test]
fn reverse_validation_global_scan_defect_fails_the_same_assertion() {
    let opening = [gp(
        0,
        ENEMY,
        1,
        GameplayCommandKind::SetAi { enabled: true },
    )];
    let mut formal = make(&seats(), &opening);
    advance(&mut formal, PERIOD + 1);
    assert!(
        only_target_seat_is_gathered(&formal, ENEMY),
        "reason=formal_only_target_seat"
    );

    let mut degenerate = make(&seats(), &opening);
    advance(&mut degenerate, PERIOD);
    inject_global_scan(&mut degenerate, PERIOD);
    degenerate.step();
    assert!(
        !only_target_seat_is_gathered(&degenerate, ENEMY),
        "reason=global_scan_defect_must_fail_the_formal_assertion"
    );
    // 元断言：缺陷态 MUST 与正式态可分辨，且缺陷态确实操作了非目标席。
    assert_ne!(
        formal.compute_state_hash(),
        degenerate.compute_state_hash(),
        "reason=defect_must_differ_from_formal"
    );
    let counts = counts_by_owner(&degenerate);
    assert!(
        counts.get(&HUMAN).copied().unwrap_or(0) > 0,
        "reason=human_seat_scanned"
    );
    assert!(
        counts.get(&NEUTRAL).copied().unwrap_or(0) > 0,
        "reason=neutral_seat_scanned"
    );
}

/// 退化哈希：省略 `AiState.targets` 的编码（等价于内核哈希漏写目标集合）。
fn degenerate_ai_hash(ai: &AiState) -> u64 {
    let mut hasher = StateHasher::new();
    hasher.write_u64(ai.next_decision_frame);
    hasher.write_u32(ai.decision_period);
    hasher.write_u64(ai.pending_tasks.len() as u64);
    for (&id, &remaining) in &ai.pending_tasks {
        hasher.write_u32(id);
        hasher.write_u32(remaining);
    }
    hasher.finish()
}

/// 只差目标值的两份权威玩法运行态。
fn pair_with_distinct_target() -> (WorldGameplayState, WorldGameplayState) {
    let mut sim = make(
        &seats(),
        &[gp(
            0,
            ENEMY,
            1,
            GameplayCommandKind::SetAi { enabled: true },
        )],
    );
    advance(&mut sim, 3);
    let base = sim.capture_snapshot().gameplay;
    let mut variant = base.clone();
    variant.ai.targets = BTreeSet::from([HUMAN]);
    (base, variant)
}

fn restore_gameplay(snapshot: &Snapshot, gameplay: WorldGameplayState) -> RtsMatch {
    let mut changed = snapshot.clone();
    changed.gameplay = gameplay;
    RtsMatch::restore_snapshot(changed, StaticWorld::default(), snapshot.content_hash).unwrap()
}

/// 正式权威玩法运行态的 FNV-1a 编码（公开哈希入口）。
fn formal_gameplay_hash(state: &WorldGameplayState) -> u64 {
    let mut hasher = StateHasher::new();
    state.hash(&mut hasher);
    hasher.finish()
}

/// 缺陷态②：漏写目标的哈希。退化哈希把只差目标的两状态折叠为同值，
/// 正式 `compute_state_hash()` MUST 能区分（同一生产断言验红）。
#[test]
fn reverse_validation_omitted_target_hash_fails_the_same_assertion() {
    let (base, variant) = pair_with_distinct_target();
    assert_eq!(
        degenerate_ai_hash(&base.ai),
        degenerate_ai_hash(&variant.ai),
        "reason=degenerate_hash_collides_without_target"
    );
    let snap = make(&seats(), &[]).capture_snapshot();
    let formal_base = restore_gameplay(&snap, base.clone());
    let formal_variant = restore_gameplay(&snap, variant.clone());
    assert_ne!(
        formal_base.compute_state_hash(),
        formal_variant.compute_state_hash(),
        "reason=formal_hash_distinguishes_target"
    );
    // 元断言：漏写目标时哈希不再报告该差异。
    assert_eq!(
        formal_base.first_difference(&formal_variant),
        Some("ai_targets"),
        "reason=formal_diagnosis_names_target"
    );
    assert_eq!(base.ai.first_difference(&variant.ai), Some("ai_targets"));
    assert_ne!(
        formal_gameplay_hash(&base),
        formal_gameplay_hash(&variant),
        "reason=formal_encoding_distinguishes_target"
    );
}

/// 缺陷态③：漏写目标的快照。抹掉 `Snapshot.gameplay.ai` 等价于
/// `capture_snapshot` 漏写目标，恢复后不能区分「有 AI 目标」的状态。
#[test]
fn reverse_validation_omitted_target_snapshot_fails_the_same_assertion() {
    let opening = [gp(
        0,
        ENEMY,
        1,
        GameplayCommandKind::SetAi { enabled: true },
    )];
    let mut sim = make(&seats(), &opening);
    advance(&mut sim, PERIOD + 1);
    let formal = sim.capture_snapshot();
    assert_eq!(
        formal.gameplay.ai.targets,
        BTreeSet::from([ENEMY]),
        "reason=formal_snapshot_has_target"
    );
    assert_eq!(
        formal.gameplay.ai.next_decision_frame,
        PERIOD * 2,
        "reason=formal_snapshot_has_schedule"
    );
    let mut degenerate = formal.clone();
    degenerate.gameplay.ai = AiState::default();
    assert_ne!(
        formal.gameplay.ai, degenerate.gameplay.ai,
        "reason=omitted_snapshot_must_differ"
    );
    let restored_formal = RtsMatch::restore_snapshot(
        formal,
        StaticWorld::default(),
        config(&FrozenDefinitions::empty()).content_hash,
    )
    .unwrap();
    let restored_degenerate = RtsMatch::restore_snapshot(
        degenerate,
        StaticWorld::default(),
        config(&FrozenDefinitions::empty()).content_hash,
    )
    .unwrap();
    assert_eq!(
        restored_formal.capture_snapshot().gameplay.ai.targets,
        BTreeSet::from([ENEMY]),
        "reason=formal_restore_keeps_target"
    );
    assert_eq!(
        restored_degenerate.capture_snapshot().gameplay.ai.targets,
        BTreeSet::new(),
        "reason=omitted_snapshot_loses_target"
    );
    assert_ne!(
        restored_formal.compute_state_hash(),
        restored_degenerate.compute_state_hash(),
        "reason=formal_state_distinguishes_omitted_snapshot"
    );
    assert_eq!(
        restored_formal.first_difference(&restored_degenerate),
        Some("ai_targets"),
        "reason=diagnosis_names_omitted_target"
    );
}

/// 缺陷态④：漏写目标的恢复。恢复前抹掉 AI 目标等价于
/// `restore_snapshot` 漏写目标，导致决策日程丢失、AI 不再决策。
#[test]
fn reverse_validation_omitted_target_restore_fails_the_same_assertion() {
    let opening = [gp(
        0,
        ENEMY,
        1,
        GameplayCommandKind::SetAi { enabled: true },
    )];
    let mut original = make(&seats(), &opening);
    advance(&mut original, 12);
    let snapshot = original.capture_snapshot();
    let formal = RtsMatch::restore_snapshot(
        snapshot.clone(),
        StaticWorld::default(),
        config(&FrozenDefinitions::empty()).content_hash,
    )
    .unwrap();
    let mut dropped = snapshot;
    dropped.gameplay.ai.targets.clear();
    let degenerate = RtsMatch::restore_snapshot(
        dropped,
        StaticWorld::default(),
        config(&FrozenDefinitions::empty()).content_hash,
    )
    .unwrap();
    assert_eq!(formal.first_difference(&degenerate), Some("ai_targets"));
    let mut formal_run = formal;
    let mut degenerate_run = degenerate;
    advance(&mut original, PERIOD + 1);
    advance(&mut formal_run, PERIOD + 1);
    advance(&mut degenerate_run, PERIOD + 1);
    assert_eq!(
        original.compute_state_hash(),
        formal_run.compute_state_hash(),
        "reason=formal_restore_continues"
    );
    assert_ne!(
        original.compute_state_hash(),
        degenerate_run.compute_state_hash(),
        "reason=omitted_restore_must_diverge"
    );
    assert_eq!(
        counts_by_owner(&formal_run).get(&ENEMY).copied(),
        Some(2),
        "reason=formal_no_repeated_decision"
    );
    assert_eq!(
        counts_by_owner(&degenerate_run).get(&ENEMY).copied(),
        Some(1),
        "reason=omitted_restore_has_no_new_decision"
    );
}

/// 退化诊断：跳过 `AiState.target`（等价于 `first_difference` 漏写目标）。
fn degenerate_first_difference(
    a: &WorldGameplayState,
    b: &WorldGameplayState,
) -> Option<&'static str> {
    if a.ai.next_decision_frame != b.ai.next_decision_frame {
        return Some("ai_next_decision_frame");
    }
    if a.ai.decision_period != b.ai.decision_period {
        return Some("ai_decision_period");
    }
    if a.ai.pending_tasks != b.ai.pending_tasks {
        return Some("ai_pending_tasks");
    }
    None
}

/// 缺陷态⑤：漏写目标的诊断。退化诊断把只差目标的两状态报为无差异，
/// 正式 `first_difference()` MUST 返回独立诊断名（同一断言验红）。
#[test]
fn reverse_validation_omitted_target_diagnosis_fails_the_same_assertion() {
    let (base, variant) = pair_with_distinct_target();
    assert_eq!(
        degenerate_first_difference(&base, &variant),
        None,
        "reason=degenerate_diagnosis_misses_target"
    );
    assert_eq!(base.first_difference(&variant), Some("ai_targets"));
    assert_eq!(base.ai.first_difference(&variant.ai), Some("ai_targets"));
    // 退化诊断仍能报告日程，正式诊断也独立覆盖日程（元断言防退化）。
    let mut scheduled = base.clone();
    scheduled.ai.next_decision_frame += 1;
    assert_eq!(
        degenerate_first_difference(&base, &scheduled),
        Some("ai_next_decision_frame")
    );
    assert_eq!(
        base.first_difference(&scheduled),
        Some("ai_next_decision_frame"),
        "reason=schedule_has_independent_diagnosis"
    );
}
