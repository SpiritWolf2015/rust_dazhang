//! `ai_captain_state_rules` 同模块外置回归（守单文件代码预算）。
//!
//! 只测纯函数规则：四态迁移 / 整数帧时钟 / 六级 ladder 稳定短路序 /
//! `bypassFog` 只读知识门，全部合成原创整数夹具、无权威状态写入。

use super::*;
use crate::ai_captain_rules::{TARGET_LADDER, TargetStep};
use crate::ai_insane_rules::KNOWLEDGE_QUESTIONS;

fn candidate(player: u8, entity: u64, def_id: DefId) -> LadderCandidate {
    LadderCandidate {
        player,
        entity: EntityId::new(entity).expect("reason=positive_entity_id"),
        def_id,
        camp: 0,
        visible: true,
        tower_protected: false,
    }
}

#[test]
fn four_phases_and_integer_frame_clocks_are_stable() {
    assert_eq!(CAPTAIN_PHASES.len(), 4, "reason=four_captain_phases");
    assert_eq!(
        CAPTAIN_PHASES
            .iter()
            .map(|phase| phase.code())
            .collect::<Vec<_>>(),
        vec![1, 2, 3, 4],
        "reason=stable_phase_codes"
    );
    assert_eq!(CaptainPhase::from_code(5), None, "reason=unknown_code");
    assert_eq!(
        phase_clock(3).map(|rule| rule.phase),
        Some(CaptainPhase::Attack)
    );
    assert_eq!(phase_clock(9), None, "reason=unknown_clock_code");
    assert_eq!(
        phase_frames(CaptainPhase::Held),
        30,
        "reason=30hz_integer_frames"
    );
    assert_eq!(
        phase_frames(CaptainPhase::Assemble),
        5,
        "reason=divide_by_six"
    );
    assert!(phase_frames(CaptainPhase::Attack) > phase_frames(CaptainPhase::Retreat));
    assert!(
        CAPTAIN_PHASE_CLOCKS
            .windows(2)
            .all(|w| w[0].code < w[1].code && w[0].divisor > 0),
        "reason=clock_table_is_stable"
    );
}

#[test]
fn wave_due_is_integer_frame_only_and_unknown_tier_is_explicit() {
    let defs = FrozenDefinitions::empty();
    // Newbie 首波延迟 7200 帧：秒数 / 浮点 dt 不得进入本判据。
    assert_eq!(first_wave_frames(&defs, AiDifficulty::Newbie), Some(7200));
    assert!(
        !captain_wave_due(7199, AiDifficulty::Newbie, &defs),
        "reason=first_wave_gate"
    );
    assert!(
        captain_wave_due(7200, AiDifficulty::Newbie, &defs),
        "reason=first_wave_due"
    );
    assert!(
        !captain_wave_due(7201, AiDifficulty::Newbie, &defs),
        "reason=gap_not_elapsed"
    );
    // Normal / Insane 用 30 Hz 攻击周期整数帧：0 / 30 / 60 到期，其余帧不复算。
    for difficulty in [AiDifficulty::Normal, AiDifficulty::Insane] {
        assert!(captain_wave_due(0, difficulty, &defs));
        assert!(captain_wave_due(30, difficulty, &defs));
        assert!(captain_wave_due(60, difficulty, &defs));
        assert!(
            !captain_wave_due(2, difficulty, &defs),
            "reason=no_float_dt"
        );
        assert!(
            !captain_wave_due(31, difficulty, &defs),
            "reason=no_wall_clock"
        );
    }
}

#[test]
fn phase_transitions_follow_the_four_state_machine() {
    assert_eq!(
        next_phase(CaptainPhase::Held, false, true, false),
        CaptainPhase::Held
    );
    assert_eq!(
        next_phase(CaptainPhase::Held, true, true, false),
        CaptainPhase::Assemble
    );
    assert_eq!(
        next_phase(CaptainPhase::Assemble, true, true, false),
        CaptainPhase::Attack
    );
    assert_eq!(
        next_phase(CaptainPhase::Assemble, true, false, false),
        CaptainPhase::Retreat
    );
    assert_eq!(
        next_phase(CaptainPhase::Attack, true, true, false),
        CaptainPhase::Attack
    );
    assert_eq!(
        next_phase(CaptainPhase::Attack, true, true, true),
        CaptainPhase::Retreat
    );
    assert_eq!(
        next_phase(CaptainPhase::Retreat, true, true, false),
        CaptainPhase::Held
    );
}

#[test]
fn six_level_ladder_short_circuits_in_stable_order() {
    assert_eq!(CAPTAIN_LADDER_LEVELS, 6, "reason=six_levels");
    assert_eq!(TARGET_LADDER.len(), 7, "reason=six_plus_fallback");
    assert!(
        target_ladder().windows(2).all(|w| w[0].code < w[1].code),
        "reason=ladder_order_is_stable"
    );
    let mut buckets = LadderBuckets::default();
    // 同一层两个候选逆序输入：稳定序 MUST 选 (player, entity) 最小者。
    buckets.deny_expansion = stable_candidates(vec![
        candidate(2, 70, 9),
        candidate(2, 60, 9),
        candidate(1, 80, 9),
    ]);
    buckets.base_fallback = stable_candidates(vec![candidate(3, 90, 11)]);
    let knowledge = LadderKnowledge::default();
    let pick = pick_target(&buckets, &knowledge).expect("reason=second_level_hit");
    assert_eq!(pick.step_code, 2, "reason=deny_expansion_step");
    assert_eq!(pick.ladder, TargetLadder::DenyExpansion);
    assert_eq!(pick.candidate.player, 1, "reason=stable_player_order");
    assert_eq!(
        pick.candidate.entity.value(),
        80,
        "reason=stable_entity_order"
    );
    // 六层全空只剩兜底项时才回落第 7 项。
    let mut empty = LadderBuckets::default();
    empty.base_fallback = buckets.base_fallback.clone();
    let fallback = pick_target(&empty, &knowledge).expect("reason=fallback_hit");
    assert_eq!(fallback.step_code, 7, "reason=base_fallback_is_last");
    assert!(
        pick_target(&LadderBuckets::default(), &knowledge).is_none(),
        "reason=explicit_none"
    );
    // 单层放行判据由知识门精确查表，不写散落 if 链。
    let probe = TargetStep {
        code: 3,
        ladder: TargetLadder::BaseAssault,
    };
    assert!(!step_admitted(&probe, &knowledge));
    assert!(step_admitted(
        &probe,
        &LadderKnowledge {
            daylight: true,
            ..knowledge
        }
    ));
}

#[test]
fn bypass_fog_is_a_read_only_knowledge_gate_for_two_questions() {
    assert_eq!(KNOWLEDGE_QUESTIONS.len(), 2, "reason=two_questions_only");
    for &question in KNOWLEDGE_QUESTIONS {
        assert!(bypass_fog_admits(AiDifficulty::Insane, question));
        assert!(!bypass_fog_admits(AiDifficulty::Newbie, question));
        assert!(!bypass_fog_admits(AiDifficulty::Normal, question));
    }
    let mut hidden = candidate(2, 40, 9);
    hidden.visible = false;
    let mut knowledge = LadderKnowledge::default();
    assert!(
        !expansion_is_known(&hidden, &knowledge),
        "reason=fog_blocks_unknown"
    );
    knowledge.bypass_fog = true;
    assert!(
        expansion_is_known(&hidden, &knowledge),
        "reason=insane_knows_expansion"
    );
    hidden.tower_protected = true;
    assert!(
        !expansion_is_known(&hidden, &knowledge),
        "reason=insane_knows_tower_and_avoid_it"
    );
    // 知识门只放宽扩张两问，主基地 / 野怪营地不受门控。
    let mut buckets = LadderBuckets::default();
    buckets.base_fallback = stable_candidates(vec![candidate(3, 90, 11)]);
    assert_eq!(
        pick_target(&buckets, &LadderKnowledge::default()).map(|pick| pick.step_code),
        Some(7),
        "reason=map_known_data_is_not_gated"
    );
}
