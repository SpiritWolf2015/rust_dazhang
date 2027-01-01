//! `ai_decision_pass` 回归测试（同模块外置，守单文件代码预算）。
//!
//! 全部经 `with_ai_difficulty` → `create_with_definitions` → `submit_*` →
//! `step()` → `capture_snapshot()` 生产接缝，不旁路写权威状态；覆盖注入态
//! 三档稳定序 / 双实例逐帧一致、未注入态中性 `Gather` 回落逐字节不变与
//! 形态①反例元断言（`CODEBUDDY.md §5` / ADR 0002 / ADR 0004 / R12.7）。

use super::*;
use crate::ai_difficulty_rules::MELEE_NORMAL;
use crate::gameplay::GameplayCommandQueue;

/// 推进帧数：覆盖三档多次决策日程与波次周期。
const ADVANCE_FRAMES: u64 = 35;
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

/// 三席开局 + 单目标 `SetAi` 生产夹具（与前序注入测试同款）。
fn make(difficulty: Option<AiDifficulty>) -> RtsMatch {
    let frozen = defs(difficulty);
    let mut sim =
        RtsMatch::create_with_definitions(config(&frozen), StaticWorld::default(), frozen);
    for (index, owner) in [1u8, 2, 3].into_iter().enumerate() {
        sim.submit_command(spawn(owner, index as u32 + 1, index as i64))
            .unwrap();
    }
    sim.submit_gameplay_command(set_ai(2, 1)).unwrap();
    sim
}

fn advance(sim: &mut RtsMatch, frames: u64) {
    for _ in 0..frames {
        sim.step();
    }
}

/// 纯函数编排夹具：稳定 `EntityId` / `DefId` 序，不依赖真实导出表。
fn fixture_view() -> DecisionView {
    DecisionView {
        idle: (1..=8)
            .map(|value| EntityId::new(value).expect("reason=positive_entity_id"))
            .collect(),
        producers: vec![
            EntityId::new(1).expect("reason=positive_entity_id"),
            EntityId::new(2).expect("reason=positive_entity_id"),
        ],
        unit_defs: vec![101, 102],
        upgrade_defs: vec![201, 202],
        // v32：冻结定义层判据筛出的真实树木资源点（稳定 `EntityId` 序）。
        lumber_trees: vec![
            EntityId::new(90).expect("reason=positive_entity_id"),
            EntityId::new(91).expect("reason=positive_entity_id"),
        ],
        wave_id: 1,
    }
}

/// 稳定序判据：pass 序号非降、无未知变体、全部为内部命令。
fn pass_order_is_stable(commands: &[GameplayCommand]) -> bool {
    commands
        .iter()
        .map(|command| pass_tag(&command.kind))
        .collect::<Vec<u8>>()
        .windows(2)
        .all(|w| w[0] != 0 && w[1] != 0 && w[0] <= w[1])
        && commands.iter().all(|command| {
            command.arrival() == 0 && command.sequence == 0 && pass_tag(&command.kind) != 0
        })
}

/// 队列判据：决策 MUST NOT 写回命令队列 / 注入帧流。
fn queue_is_clean(pending: &[GameplayCommand]) -> bool {
    pending.is_empty()
}

/// 未注入态判据：身份中性、中性 10 帧日程、中性 `Gather` 仍在结算。
fn neutral_is_unchanged(
    getter: Option<AiDifficulty>,
    defs_hash: u64,
    neutral_hash: u64,
    period: u32,
    next_frame: u64,
) -> bool {
    getter.is_none() && defs_hash == neutral_hash && period == 10 && next_frame == 10
}

/// 注入态三档决策命令按稳定序产出，双实例逐帧哈希 / 快照一致。
#[test]
fn injected_tiers_emit_stable_commands_and_twins_agree() {
    assert_eq!(DECISION_PASS_ORDER.len(), 6, "reason=six_stable_passes");
    assert_eq!(
        DECISION_PASS_ORDER[0], "economy_repair",
        "reason=repair_first"
    );
    assert_eq!(DECISION_PASS_ORDER[5], "casting", "reason=casting_last");
    assert!(
        casting_pass_is_legality_first(),
        "reason=legality_gate_first"
    );
    let view = fixture_view();
    let mut counts = Vec::new();
    for tier in TIERS {
        let frozen = defs(Some(tier));
        let frame = Frame::new(0);
        let left = decision_commands(&frozen, frame, 2, &view);
        let right = decision_commands(&frozen, frame, 2, &view);
        assert_eq!(left, right, "reason=pure_function_is_deterministic");
        assert!(!left.is_empty(), "reason=injected_tier_must_emit_commands");
        assert!(
            pass_order_is_stable(&left),
            "reason=pass_order_must_be_stable"
        );
        assert!(
            left.iter()
                .all(|command| command.player_id == 2 && command.execute_frame == frame),
            "reason=internal_commands_are_frozen_to_target_and_frame"
        );
        counts.push(left.len());

        let mut a = make(Some(tier));
        let mut b = make(Some(tier));
        for _ in 0..ADVANCE_FRAMES {
            a.step();
            b.step();
            assert_eq!(
                a.compute_state_hash(),
                b.compute_state_hash(),
                "reason=interleaved_state_hash_must_agree"
            );
        }
        let snap_a = a.capture_snapshot();
        let snap_b = b.capture_snapshot();
        assert_eq!(snap_a, snap_b, "reason=interleaved_snapshot_must_agree");
        assert_eq!(
            snap_a.defs_hash,
            frozen.content_hash(),
            "reason=defs_hash_header_is_injection_sensitive"
        );
        assert_eq!(snap_a.version, SNAPSHOT_VERSION, "reason=no_version_bump");
        assert!(
            snap_a.gameplay.commands.pending().is_empty(),
            "reason=decisions_must_not_write_back_to_command_queue"
        );
        assert_eq!(
            snap_a.gameplay.ai.first_difference(&snap_b.gameplay.ai),
            None,
            "reason=no_first_difference_between_twins"
        );
    }
    assert!(
        counts[0] < counts[1] && counts[1] < counts[2],
        "reason=three_tiers_must_differ_by_shape_tables"
    );
    assert_eq!(
        difficulty_rule(MELEE_NORMAL).map(|rule| rule.max_upgrade_rank),
        Some(2),
        "reason=normal_is_the_middle_baseline"
    );
}

/// 未注入态整条路径不存在：中性 `Gather` 回落与 golden hash 口径逐字节不变。
#[test]
fn neutral_fallback_is_byte_identical() {
    let frozen = defs(None);
    let view = fixture_view();
    assert_eq!(frozen.ai_difficulty(), None, "reason=neutral_getter");
    assert!(
        decision_commands(&frozen, Frame::new(0), 2, &view).is_empty(),
        "reason=none_state_has_no_decision_commands"
    );
    let mut neutral = make(None);
    assert!(
        !run_decision_pass(&mut neutral, Frame::new(0), 2),
        "reason=none_state_does_not_take_over_the_frame"
    );
    let mut left = make(None);
    let mut right = make(None);
    advance(&mut left, 1);
    advance(&mut right, 1);
    let first = left.capture_snapshot();
    assert!(
        neutral_is_unchanged(
            frozen.ai_difficulty(),
            first.defs_hash,
            frozen.content_hash(),
            first.gameplay.ai.decision_period,
            first.gameplay.ai.next_decision_frame,
        ),
        "reason=legacy_schedule_and_identity_must_hold"
    );
    advance(&mut left, ADVANCE_FRAMES - 1);
    advance(&mut right, ADVANCE_FRAMES - 1);
    let snap_a = left.capture_snapshot();
    let snap_b = right.capture_snapshot();
    assert_eq!(snap_a, snap_b, "reason=interleaved_neutral_snapshot");
    assert_eq!(snap_a.defs_hash, frozen.content_hash(), "reason=defs_hash");
    assert_eq!(snap_a.version, SNAPSHOT_VERSION, "reason=no_version_bump");
    assert_eq!(SNAPSHOT_VERSION, 32, "reason=version_stays_29");
    assert!(
        snap_a.gameplay.ai.pending_tasks.is_empty(),
        "reason=no_script_decision_items"
    );
    assert!(
        snap_a.gameplay.commands.pending().is_empty(),
        "reason=neutral_queue_stays_clean"
    );
    let gathered: Vec<(u64, i64)> = snap_a
        .positions
        .iter()
        .map(|record| (record.entity, record.gameplay.gathered))
        .collect();
    assert!(
        gathered.iter().any(|(_, count)| *count > 0),
        "reason=neutral_gather_still_settles"
    );
}

/// 反向验证（改坏验红）形态①：决策写回队列 / 顺序不稳定 /
/// 未注入态被改写三类缺陷态必判红，修复态必判绿。
#[test]
fn reverse_validation_form_one_counterexamples() {
    let frozen = defs(Some(AiDifficulty::Insane));
    let view = fixture_view();
    let fixed = decision_commands(&frozen, Frame::new(0), 2, &view);
    assert!(pass_order_is_stable(&fixed), "reason=fixed_state_must_pass");

    // 缺陷态①：决策命令被写回命令队列（进 CommandBatch / 回放字节）。
    let mut queue = GameplayCommandQueue::new();
    queue
        .submit(*fixed.first().expect("reason=fixed_commands_non_empty"))
        .expect("reason=valid_internal_command");
    assert!(
        !queue_is_clean(queue.pending()),
        "reason=queue_writeback_defect_must_be_non_trivial"
    );
    assert!(
        !queue_is_clean(queue.pending()) && fixed.iter().all(|command| command.arrival() == 0),
        "reason=internal_commands_must_stay_out_of_the_queue"
    );
    let mut twin = make(Some(AiDifficulty::Insane));
    advance(&mut twin, ADVANCE_FRAMES);
    let snapshot = twin.capture_snapshot();
    assert!(
        queue_is_clean(snapshot.gameplay.commands.pending()),
        "reason=fixed_state_queue_is_clean"
    );

    // 缺陷态②：pass 顺序不稳定（反转命令序列）。
    let mut reversed = fixed.clone();
    reversed.reverse();
    assert_ne!(reversed, fixed, "reason=reversal_defect_is_non_trivial");
    assert!(
        !pass_order_is_stable(&reversed),
        "reason=unstable_order_defect_must_be_rejected"
    );
    assert_eq!(
        DECISION_PASS_ORDER[1], "economy_harvest",
        "reason=stable_table"
    );

    // 缺陷态③：未注入态被按 Insane 档改写（身份 / 日程 / 中性回落）。
    let neutral = defs(None);
    let defect_rewritten = neutral.clone().with_ai_difficulty(AiDifficulty::Insane);
    assert_ne!(
        defect_rewritten.content_hash(),
        neutral.content_hash(),
        "reason=neutral_rewrite_defect_is_non_trivial"
    );
    assert_eq!(
        defect_rewritten.ai_difficulty(),
        Some(AiDifficulty::Insane),
        "reason=defect_fixture_must_actually_rewrite"
    );
    let mut plain = make(None);
    advance(&mut plain, 1);
    let first = plain.capture_snapshot();
    assert!(
        neutral_is_unchanged(
            neutral.ai_difficulty(),
            first.defs_hash,
            neutral.content_hash(),
            first.gameplay.ai.decision_period,
            first.gameplay.ai.next_decision_frame,
        ),
        "reason=fixed_neutral_state_must_pass"
    );
    assert!(
        !neutral_is_unchanged(
            defect_rewritten.ai_difficulty(),
            defect_rewritten.content_hash(),
            neutral.content_hash(),
            4,
            4,
        ),
        "reason=neutral_rewrite_defect_must_be_rejected"
    );
}
