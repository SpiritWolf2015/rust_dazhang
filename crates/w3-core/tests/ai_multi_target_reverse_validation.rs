//! v30 多 AI 目标权威态的改坏验红回归（子 change 2 / 8，形态①反例元断言）。
//!
//! 针对「第二个 AI 目标漏接 `compute_state_hash()` / 快照 / 恢复 /
//! `first_difference()` 任一处」构造缺陷等价态：退化哈希 / 退化诊断只编码
//! 首目标，退化快照 / 退化恢复抹掉第二目标，用同一批生产断言证明正式态
//! 通过、缺陷态必失败，并加元断言防退化（`CODEBUDDY.md §5`）。
//!
//! 全部经 `create_with_definitions` / `submit_*` / `step()` /
//! `capture_snapshot()` / `restore_snapshot()` / `compute_state_hash()` /
//! `first_difference()` 公共入口，不旁路写权威状态、不访问私有 API；
//! 不新增权威运行态字段、不新增第二套随机流、不按墙钟补帧
//! （ADR 0002 / R12.4 / R12.7）。形态② A-B 对照由实施者在 VM 临时改坏
//! 内核后跑同一批入口验红，命令输出见交付报告。

use std::collections::BTreeMap;

use w3_core::{
    AiState, Command, CommandKind, Frame, FrozenDefinitions, GameplayCommand, GameplayCommandKind,
    MatchConfig, RtsMatch, SimFixed, Snapshot, StateHasher, StaticWorld, WorldGameplayState,
};

const FIRST_AI: u8 = 1;
const SECOND_AI: u8 = 2;
const OBSERVER: u8 = 3;
const PERIOD: u64 = 10;
const ADVANCE_FRAMES: u64 = 25;
/// 双目标形态的两条外部 `SetAi` 到达序号基线。
const EXTERNAL_GAMEPLAY_ARRIVALS: u64 = 2;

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

fn set_ai(player: u8, sequence: u32) -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(0),
        player,
        sequence,
        GameplayCommandKind::SetAi { enabled: true },
    )
}

/// 三席开局 + 两条 `SetAi`（逆序提交，验证到达序号冻结与稳定排序）。
fn make() -> RtsMatch {
    let defs = FrozenDefinitions::empty();
    let mut sim =
        RtsMatch::create_with_definitions(config(&defs), StaticWorld::default(), defs.clone());
    for (index, owner) in [FIRST_AI, SECOND_AI, OBSERVER].into_iter().enumerate() {
        sim.submit_command(spawn(owner, index as u32 + 1, index as i64))
            .unwrap();
    }
    sim.submit_gameplay_command(set_ai(SECOND_AI, 1)).unwrap();
    sim.submit_gameplay_command(set_ai(FIRST_AI, 2)).unwrap();
    sim
}

fn advance(sim: &mut RtsMatch, frames: u64) {
    for _ in 0..frames {
        sim.step();
    }
}

fn restore(snapshot: Snapshot) -> RtsMatch {
    RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::default(),
        FrozenDefinitions::empty().content_hash(),
    )
    .expect("reason=restore_snapshot_ok")
}

/// 稳定序观测：中性 `Gather` 真改的既有权威字段按席位汇总。
fn gathered_by_owner(sim: &RtsMatch) -> BTreeMap<u8, i64> {
    let mut counts = BTreeMap::new();
    for record in sim.capture_snapshot().positions {
        *counts.entry(record.owner).or_insert(0) += record.gameplay.gathered;
    }
    counts
}

/// 正式权威玩法运行态的 FNV-1a 编码（公开哈希入口）。
fn formal_gameplay_hash(state: &WorldGameplayState) -> u64 {
    let mut hasher = StateHasher::new();
    state.hash(&mut hasher);
    hasher.finish()
}

/// 退化哈希：只编码首个目标（等价于内核哈希漏接第二个目标）。
/// 与 `AiState::first_difference` 的字段顺序一致，仅目标段被退化。
fn degenerate_ai_hash(ai: &AiState) -> u64 {
    let mut hasher = StateHasher::new();
    match ai.ai_target() {
        Some(player) => {
            hasher.write_u8(1);
            hasher.write_u8(player);
        }
        None => hasher.write_u8(0),
    }
    hasher.write_u64(ai.next_decision_frame);
    hasher.write_u32(ai.decision_period);
    hasher.write_u64(ai.pending_tasks.len() as u64);
    for (&id, &remaining) in &ai.pending_tasks {
        hasher.write_u32(id);
        hasher.write_u32(remaining);
    }
    hasher.finish()
}

/// 退化诊断：跳过 `ai.targets`（等价于 `first_difference()` 漏接目标集合）。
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

/// 只差第二个目标的两份权威玩法运行态（同一生产快照的 owned 拷贝）。
fn pair_with_distinct_second_target() -> (WorldGameplayState, WorldGameplayState) {
    let mut sim = make();
    advance(&mut sim, 3);
    let base = sim.capture_snapshot().gameplay;
    let mut variant = base.clone();
    variant.ai.targets.remove(&SECOND_AI);
    (base, variant)
}

fn restore_gameplay(snapshot: &Snapshot, gameplay: WorldGameplayState) -> RtsMatch {
    let mut changed = snapshot.clone();
    changed.gameplay = gameplay;
    restore(changed)
}

/// 缺陷态①：哈希 / 诊断漏接第二个目标。退化哈希与退化诊断把只差
/// 第二目标的两状态折叠，正式入口 MUST 区分并返回独立诊断名。
#[test]
fn omitted_second_target_hash_and_diagnosis_fail_the_same_assertion() {
    let (base, variant) = pair_with_distinct_second_target();
    assert_eq!(
        degenerate_ai_hash(&base.ai),
        degenerate_ai_hash(&variant.ai),
        "reason=degenerate_hash_collides_without_second_target"
    );
    assert_eq!(
        degenerate_first_difference(&base, &variant),
        None,
        "reason=degenerate_diagnosis_misses_second_target"
    );
    assert_ne!(
        formal_gameplay_hash(&base),
        formal_gameplay_hash(&variant),
        "reason=formal_encoding_distinguishes_second_target"
    );
    assert_eq!(
        base.first_difference(&variant),
        Some("ai_targets"),
        "reason=independent_diagnosis_names_targets"
    );
    assert_eq!(base.ai.first_difference(&variant.ai), Some("ai_targets"));
    let snapshot = make().capture_snapshot();
    let formal_base = restore_gameplay(&snapshot, base);
    let formal_variant = restore_gameplay(&snapshot, variant);
    assert_ne!(
        formal_base.compute_state_hash(),
        formal_variant.compute_state_hash(),
        "reason=formal_state_hash_distinguishes_second_target"
    );
    assert_eq!(
        formal_base.first_difference(&formal_variant),
        Some("ai_targets"),
        "reason=formal_diagnosis_names_targets"
    );
}

/// 缺陷态②：快照漏写第二个目标，恢复后 MUST 分叉且不再驱动该席。
#[test]
fn omitted_second_target_snapshot_and_restore_fail_the_same_assertion() {
    let mut formal = make();
    advance(&mut formal, ADVANCE_FRAMES);
    let snapshot = formal.capture_snapshot();
    assert_eq!(snapshot.gameplay.ai.targets.len(), 2, "reason=two_targets");
    assert_eq!(
        snapshot.gameplay.commands.next_arrival(),
        EXTERNAL_GAMEPLAY_ARRIVALS,
        "reason=no_internal_command_submitted"
    );
    let formal_counts = gathered_by_owner(&formal);
    assert!(
        formal_counts.get(&FIRST_AI).copied().unwrap_or(0) > 0
            && formal_counts.get(&SECOND_AI).copied().unwrap_or(0) > 0,
        "reason=both_targets_recomputed counts={formal_counts:?}"
    );

    let mut degenerate_snapshot = snapshot.clone();
    degenerate_snapshot.gameplay.ai.targets.remove(&SECOND_AI);
    assert_ne!(
        snapshot.gameplay.ai, degenerate_snapshot.gameplay.ai,
        "reason=omitted_snapshot_must_differ"
    );
    let mut restored_formal = restore(snapshot.clone());
    let mut restored_degenerate = restore(degenerate_snapshot);
    assert_eq!(
        restored_formal.first_difference(&restored_degenerate),
        Some("ai_targets"),
        "reason=diagnosis_names_omitted_second_target"
    );
    assert_ne!(
        restored_formal.compute_state_hash(),
        restored_degenerate.compute_state_hash(),
        "reason=formal_state_distinguishes_omitted_snapshot"
    );
    assert_eq!(
        restored_formal.capture_snapshot(),
        snapshot,
        "reason=formal_restore_is_byte_identical"
    );

    // 续跑：抹掉第二目标的实例 MUST 不再驱动该席，正式恢复仍与全量重放同源。
    let mut replay = make();
    advance(&mut replay, ADVANCE_FRAMES + PERIOD + 1);
    advance(&mut restored_formal, PERIOD + 1);
    advance(&mut restored_degenerate, PERIOD + 1);
    assert_eq!(
        replay.compute_state_hash(),
        restored_formal.compute_state_hash(),
        "reason=formal_restore_continues"
    );
    assert_ne!(
        replay.compute_state_hash(),
        restored_degenerate.compute_state_hash(),
        "reason=omitted_restore_must_diverge"
    );
    assert_eq!(
        gathered_by_owner(&restored_degenerate)
            .get(&SECOND_AI)
            .copied()
            .unwrap_or(0),
        formal_counts.get(&SECOND_AI).copied().unwrap_or(0),
        "reason=omitted_target_has_no_new_decision"
    );
}

/// 元断言集合：四类缺陷态非空、非平凡、必红；修复态必绿。
#[test]
fn counterexample_set_is_nontrivial_and_red_while_formal_is_green() {
    let (base, variant) = pair_with_distinct_second_target();
    let mut formal = make();
    advance(&mut formal, ADVANCE_FRAMES);
    let snapshot = formal.capture_snapshot();
    let mut dropped = snapshot.clone();
    dropped.gameplay.ai.targets.remove(&SECOND_AI);
    let degenerate = restore(dropped.clone());
    let counterexamples: Vec<(&'static str, bool, bool)> = vec![
        (
            "hash_omits_second_target",
            degenerate_ai_hash(&base.ai) == degenerate_ai_hash(&variant.ai)
                && formal_gameplay_hash(&base) != formal_gameplay_hash(&variant),
            degenerate_ai_hash(&base.ai) != degenerate_ai_hash(&variant.ai),
        ),
        (
            "diagnosis_omits_targets",
            degenerate_first_difference(&base, &variant).is_none()
                && base.first_difference(&variant) == Some("ai_targets"),
            degenerate_first_difference(&base, &variant) == Some("ai_targets"),
        ),
        (
            "snapshot_omits_second_target",
            snapshot.gameplay.ai.targets.len() == 2 && dropped.gameplay.ai.targets.len() == 1,
            snapshot == dropped,
        ),
        (
            "restore_omits_second_target",
            degenerate.capture_snapshot().gameplay.ai.targets.len() == 1,
            formal.first_difference(&degenerate).is_none(),
        ),
    ];
    assert_eq!(counterexamples.len(), 4, "reason=counterexample_complete");
    for (name, nontrivial, passes) in &counterexamples {
        assert!(*nontrivial, "reason=defect_must_be_non_trivial name={name}");
        assert!(!*passes, "reason=defect_must_be_red name={name}");
    }
    // 修复态：双实例交错逐帧哈希 / 快照 / 差异诊断一致，帧流干净。
    let mut left = make();
    let mut right = make();
    for frame in 0..ADVANCE_FRAMES {
        if frame % 2 == 0 {
            left.step();
            right.step();
        } else {
            right.step();
            left.step();
        }
        assert_eq!(
            left.compute_state_hash(),
            right.compute_state_hash(),
            "reason=interleaved_hash frame={frame}"
        );
        assert_eq!(
            left.first_difference(&right),
            None,
            "reason=no_difference frame={frame}"
        );
        assert_eq!(
            left.capture_snapshot(),
            right.capture_snapshot(),
            "reason=interleaved_snapshot frame={frame}"
        );
    }
    let clean = left.capture_snapshot();
    assert!(clean.pending_commands.is_empty());
    assert!(clean.gameplay.commands.pending().is_empty());
    assert_eq!(
        clean.gameplay.commands.next_arrival(),
        EXTERNAL_GAMEPLAY_ARRIVALS
    );
    assert_eq!(
        left.first_difference(&restore(clean.clone())),
        None,
        "reason=roundtrip_no_difference"
    );
}
