//! `ai-difficulty-injection` 回归测试（同模块外置，守单文件代码预算）。
//!
//! 全部经 `with_ai_difficulty` → `create_with_definitions` → `submit_*` →
//! `step()` → `capture_snapshot()` 生产接缝，不旁路写权威状态；覆盖冻结输入
//! 内容身份 / 两端同源、未注入中性回落逐字节不变、三档日程形状与形态①
//! 反例元断言（`CODEBUDDY.md §5` / ADR 0002 / ADR 0004 / R12.7）。

use super::*;
use crate::ai_difficulty_rules::{
    AiDifficulty, DIFFICULTY_RULES, MELEE_INSANE, MELEE_NEWBIE, MELEE_NORMAL, difficulty_code,
    difficulty_rule,
};

/// 既有 `SetAi` 的中性决策周期（整数帧）。
const NEUTRAL_PERIOD: u32 = 10;
/// 推进帧数：覆盖中性档两次决策（帧 10 / 20）并留出余量。
const ADVANCE_FRAMES: u64 = 25;
/// 三档按难度码升序。
const TIERS: [AiDifficulty; 3] = [
    AiDifficulty::Newbie,
    AiDifficulty::Normal,
    AiDifficulty::Insane,
];

fn defs(difficulty: Option<AiDifficulty>) -> FrozenDefinitions {
    match difficulty {
        Some(tier) => FrozenDefinitions::empty().with_ai_difficulty(tier),
        None => FrozenDefinitions::empty(),
    }
}

fn config(frozen: &FrozenDefinitions) -> MatchConfig {
    MatchConfig {
        seed: 0x5eed,
        logic_fps: 30,
        content_hash: frozen.content_hash(),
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

/// 三席开局 + 单目标 `SetAi` 生产夹具（与 `p25_ai_target.rs` 同款）。
fn make_with(frozen: &FrozenDefinitions) -> RtsMatch {
    let mut sim =
        RtsMatch::create_with_definitions(config(frozen), StaticWorld::default(), frozen.clone());
    for (index, owner) in [1u8, 2, 3].into_iter().enumerate() {
        sim.submit_command(spawn(owner, index as u32 + 1, index as i64))
            .unwrap();
    }
    sim.submit_gameplay_command(set_ai(2, 1)).unwrap();
    sim
}

fn make(difficulty: Option<AiDifficulty>) -> RtsMatch {
    make_with(&defs(difficulty))
}

fn advance(sim: &mut RtsMatch, frames: u64) {
    for _ in 0..frames {
        sim.step();
    }
}

/// 稳定序观测：`run_ai` 内部 `Gather` 真改的既有权威字段。
fn gathered_by_owner(sim: &RtsMatch) -> Vec<(u64, u8, i64)> {
    sim.capture_snapshot()
        .positions
        .iter()
        .map(|record| (record.entity, record.owner, record.gameplay.gathered))
        .collect()
}

/// 判据：`[未注入, Newbie, Normal, Insane]` 四个内容身份两两不同。
fn identity_is_injection_sensitive(hashes: &[u64; 4]) -> bool {
    for i in 0..hashes.len() {
        for j in i + 1..hashes.len() {
            if hashes[i] == hashes[j] {
                return false;
            }
        }
    }
    true
}

/// 判据：按难度码升序周期严格递减、无重复，Normal 保持中性基准。
fn period_shape_is_stable(periods: &[u32; 3]) -> bool {
    periods[0] > periods[1]
        && periods[1] > periods[2]
        && periods[1] == NEUTRAL_PERIOD
        && periods.iter().all(|&period| period >= 1)
}

/// 判据：未注入态首帧日程与既有 `SetAi` 基线一致。
fn neutral_schedule_is_unchanged(period: u32, next_frame: u64) -> bool {
    period == NEUTRAL_PERIOD && next_frame == u64::from(NEUTRAL_PERIOD)
}

/// 缺陷态①：模拟「注入未进 `compute_defs_hash`」的构造路径，只克隆基线。
fn defect_injection_without_hash(
    base: &FrozenDefinitions,
    _difficulty: AiDifficulty,
) -> FrozenDefinitions {
    base.clone()
}

/// 缺陷态②：模拟日程不按难度码派生（三档同周期）。
fn defect_flat_periods() -> [u32; 3] {
    [NEUTRAL_PERIOD; 3]
}

/// 缺陷态②b：模拟日程错序。
fn defect_unordered_periods() -> [u32; 3] {
    [4, 12, 10]
}

/// 缺陷态③：模拟 `None` 态也被按 Insane 档改写日程。
fn defect_neutral_rewritten_period() -> u32 {
    4
}

/// 注入改 hash / 同档重复注入 / getter / 快照头两端同源（形态①）。
#[test]
fn injection_changes_content_hash_and_two_sides_agree() {
    let base = defs(None);
    assert_eq!(base.ai_difficulty(), None, "reason=neutral_getter");
    let mut hashes = [base.content_hash(); 4];
    let mut injected_defs = Vec::new();
    for (index, tier) in TIERS.iter().enumerate() {
        let injected = defs(Some(*tier));
        assert_eq!(
            injected.ai_difficulty(),
            Some(*tier),
            "reason=getter_round_trip"
        );
        // 同档重复注入：内容身份与整个定义结构逐字节一致。
        let repeat = defs(None).with_ai_difficulty(*tier);
        assert_eq!(
            repeat.content_hash(),
            injected.content_hash(),
            "reason=idempotent"
        );
        assert_eq!(repeat, injected, "reason=idempotent_defs");
        hashes[index + 1] = injected.content_hash();
        injected_defs.push(injected);
    }
    assert!(
        identity_is_injection_sensitive(&hashes),
        "reason=three_tiers_and_neutral_must_differ"
    );
    assert!(
        !identity_is_injection_sensitive(&[base.content_hash(); 4]),
        "reason=predicate_is_not_tautological"
    );

    for injected in &injected_defs {
        let left = make_with(injected);
        let right = make_with(injected);
        let a = left.capture_snapshot();
        let b = right.capture_snapshot();
        assert_eq!(
            a.defs_hash,
            injected.content_hash(),
            "reason=defs_hash_header"
        );
        assert_eq!(
            a.content_hash,
            injected.content_hash(),
            "reason=content_hash_header"
        );
        assert_eq!(a.defs_hash, b.defs_hash, "reason=two_sides_defs_hash");
        assert_eq!(
            a.content_hash, b.content_hash,
            "reason=two_sides_content_hash"
        );
        assert_eq!(a.defs, b.defs, "reason=two_sides_definitions");
        assert_eq!(a.version, SNAPSHOT_VERSION, "reason=no_version_bump");
        // 两端不一致由既有内容身份校验显式拒绝，不静默接受半初始化对局。
        assert_eq!(
            RtsMatch::restore_snapshot(a.clone(), StaticWorld::default(), base.content_hash())
                .err(),
            Some(SnapshotError::ContentMismatch),
            "reason=mismatched_content_identity_rejected"
        );
        let restored =
            RtsMatch::restore_snapshot(a, StaticWorld::default(), injected.content_hash()).unwrap();
        assert_eq!(
            restored.defs.ai_difficulty(),
            injected.ai_difficulty(),
            "reason=restored_frozen_input"
        );
    }
}

/// 未注入中性回落逐字节不变：空段、日程、中性 `Gather` 与双实例交错。
#[test]
fn neutral_fallback_is_byte_identical() {
    let neutral = defs(None);
    let default = FrozenDefinitions::default();
    let plain = FrozenDefinitions::new(Vec::new(), Vec::new(), Vec::new(), Vec::new()).unwrap();
    assert_eq!(neutral.ai_difficulty(), None, "reason=neutral_getter");
    assert_eq!(
        neutral.content_hash(),
        default.content_hash(),
        "reason=default_is_neutral"
    );
    assert_eq!(
        neutral.content_hash(),
        plain.content_hash(),
        "reason=empty_segment_adds_no_hash_bytes"
    );
    assert_eq!(plain, neutral, "reason=neutral_definitions_equal");

    let mut sim = make(None);
    let mut twin = make(None);
    advance(&mut sim, 1);
    advance(&mut twin, 1);
    let first = sim.capture_snapshot();
    assert_eq!(
        first.defs_hash,
        neutral.content_hash(),
        "reason=neutral_defs_hash"
    );
    assert_eq!(
        first.gameplay.ai.decision_period, NEUTRAL_PERIOD,
        "reason=legacy_period"
    );
    assert_eq!(
        first.gameplay.ai.targets.len(),
        1,
        "reason=single_ai_target"
    );
    assert!(first.gameplay.ai.targets.contains(&2));
    assert!(
        neutral_schedule_is_unchanged(
            first.gameplay.ai.decision_period,
            first.gameplay.ai.next_decision_frame
        ),
        "reason=legacy_first_schedule"
    );
    assert_eq!(
        first
            .gameplay
            .ai
            .first_difference(&twin.capture_snapshot().gameplay.ai),
        None,
        "reason=interleaved_first_frame"
    );

    advance(&mut sim, ADVANCE_FRAMES - 1);
    advance(&mut twin, ADVANCE_FRAMES - 1);
    let final_snap = sim.capture_snapshot();
    let twin_snap = twin.capture_snapshot();
    assert_eq!(
        final_snap.gameplay.ai.decision_period, NEUTRAL_PERIOD,
        "reason=period_unchanged_after_decisions"
    );
    assert_eq!(
        final_snap.gameplay.ai.next_decision_frame, 30,
        "reason=legacy_schedule_frames_10_20"
    );
    assert_eq!(
        final_snap.gameplay.ai, twin_snap.gameplay.ai,
        "reason=interleaved_ai_state"
    );
    assert_eq!(
        final_snap
            .gameplay
            .ai
            .first_difference(&twin_snap.gameplay.ai),
        None,
        "reason=no_first_difference"
    );
    // 中性回落仍走既有 `Gather` 语义，不产生脚本决策项、不新增旁路。
    let counts = gathered_by_owner(&sim);
    assert!(
        counts
            .iter()
            .any(|(_, owner, gathered)| *owner == 2 && *gathered > 0),
        "reason=neutral_gather_still_settles"
    );
    assert_eq!(
        counts,
        gathered_by_owner(&twin),
        "reason=interleaved_gathered"
    );
    assert!(
        final_snap.gameplay.ai.pending_tasks.is_empty(),
        "reason=no_script_decision_items"
    );
    assert_eq!(SNAPSHOT_VERSION, 30, "reason=no_snapshot_version_bump");
}

/// 三档日程按难度码稳定序、无重复，且可被 `first_difference()` 诊断。
#[test]
fn three_tier_schedule_shape_is_stable() {
    let mut periods = [0u32; 3];
    let mut next_frames = [0u64; 3];
    let mut snapshots = Vec::new();
    for (index, tier) in TIERS.iter().enumerate() {
        let mut sim = make(Some(*tier));
        advance(&mut sim, ADVANCE_FRAMES);
        let snapshot = sim.capture_snapshot();
        periods[index] = snapshot.gameplay.ai.decision_period;
        next_frames[index] = snapshot.gameplay.ai.next_decision_frame;
        let rule = difficulty_rule(difficulty_code(*tier)).expect("reason=row_must_exist");
        assert_eq!(rule.difficulty, *tier, "reason=rule_row_matches_tier");
        assert_eq!(rule.code, difficulty_code(*tier), "reason=code_round_trip");
        snapshots.push(snapshot);
    }
    assert!(
        period_shape_is_stable(&periods),
        "reason=fixed_state_must_pass_shape_predicate"
    );
    assert_eq!(
        periods[1], NEUTRAL_PERIOD,
        "reason=normal_keeps_legacy_period"
    );
    assert!(
        next_frames[0] > next_frames[1] && next_frames[1] > next_frames[2],
        "reason=schedule_order_follows_difficulty_code"
    );
    assert_eq!(DIFFICULTY_RULES.len(), 3, "reason=three_rows");
    assert!(
        DIFFICULTY_RULES.windows(2).all(|w| w[0].code < w[1].code),
        "reason=ascending_unique_codes"
    );
    assert_eq!(
        [MELEE_NEWBIE, MELEE_NORMAL, MELEE_INSANE],
        [1, 2, 3],
        "reason=upstream_codes"
    );
    for (a, b) in [(0usize, 1usize), (1, 2), (0, 2)] {
        let state_a = &snapshots[a].gameplay.ai;
        let state_b = &snapshots[b].gameplay.ai;
        assert_ne!(state_a, state_b, "reason=tiers_must_diverge");
        assert!(
            matches!(
                state_a.first_difference(state_b),
                Some("ai_next_decision_frame") | Some("ai_decision_period")
            ),
            "reason=first_difference_diagnoses_schedule"
        );
    }
}

/// 反向验证（改坏验红）形态①：注入未进 hash / 日程不稳定序 /
/// 未注入态被改写三类缺陷态必判红，修复态必判绿。
#[test]
fn reverse_validation_form_one_counterexamples() {
    let neutral = defs(None);
    // 缺陷态①：注入未进哈希。正式 builder 改变身份且 getter 为 Some，
    // 缺陷夹具既不改身份也不写字段，判据必判红。
    let fixed = neutral.clone().with_ai_difficulty(AiDifficulty::Insane);
    let defective = defect_injection_without_hash(&neutral, AiDifficulty::Insane);
    assert_ne!(
        fixed.content_hash(),
        neutral.content_hash(),
        "reason=injection_changes_identity"
    );
    assert_eq!(
        fixed.ai_difficulty(),
        Some(AiDifficulty::Insane),
        "reason=injection_writes_frozen_input"
    );
    assert_eq!(
        defective.content_hash(),
        neutral.content_hash(),
        "reason=defect_keeps_neutral_identity"
    );
    assert_eq!(
        defective.ai_difficulty(),
        None,
        "reason=defect_writes_no_field"
    );
    let defective_hashes = [neutral.content_hash(); 4];
    assert!(
        !identity_is_injection_sensitive(&defective_hashes),
        "reason=injection_not_hashed_defect_must_be_rejected"
    );
    let mut fixed_hashes = [neutral.content_hash(); 4];
    for (index, tier) in TIERS.iter().enumerate() {
        fixed_hashes[index + 1] = neutral.clone().with_ai_difficulty(*tier).content_hash();
    }
    assert!(
        identity_is_injection_sensitive(&fixed_hashes),
        "reason=fixed_state_must_pass_identity_predicate"
    );

    // 缺陷态②：日程不稳定序（同周期 / 错序）必判红，正式态判绿。
    let mut fixed_periods = [0u32; 3];
    for (index, tier) in TIERS.iter().enumerate() {
        let mut sim = make(Some(*tier));
        advance(&mut sim, ADVANCE_FRAMES);
        fixed_periods[index] = sim.capture_snapshot().gameplay.ai.decision_period;
    }
    let flat = defect_flat_periods();
    let unordered = defect_unordered_periods();
    assert_ne!(flat, fixed_periods, "reason=flat_defect_is_non_trivial");
    assert_ne!(
        unordered, fixed_periods,
        "reason=unordered_defect_is_non_trivial"
    );
    assert!(
        !period_shape_is_stable(&flat),
        "reason=flat_schedule_rejected"
    );
    assert!(
        !period_shape_is_stable(&unordered),
        "reason=unordered_schedule_rejected"
    );
    assert!(
        period_shape_is_stable(&fixed_periods),
        "reason=fixed_schedule_passes"
    );

    // 缺陷态③：未注入态被按 Insane 档改写必判红，正式态判绿。
    assert_ne!(
        defect_neutral_rewritten_period(),
        NEUTRAL_PERIOD,
        "reason=neutral_rewrite_defect_is_non_trivial"
    );
    assert!(
        !neutral_schedule_is_unchanged(defect_neutral_rewritten_period(), 10),
        "reason=neutral_rewrite_defect_rejected"
    );
    let mut sim = make(None);
    advance(&mut sim, 1);
    let snapshot = sim.capture_snapshot();
    assert_eq!(
        snapshot.defs.ai_difficulty(),
        None,
        "reason=defs_stay_neutral"
    );
    assert!(
        neutral_schedule_is_unchanged(
            snapshot.gameplay.ai.decision_period,
            snapshot.gameplay.ai.next_decision_frame
        ),
        "reason=fixed_neutral_schedule_passes"
    );
}
