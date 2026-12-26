//! C10 专项回归：AI 施法决策复用既有 `run_ai` 接缝的确定性判据。
//!
//! 形态①：测试内构造缺陷等价态 + 元断言防恒真；经 `submit_command` /
//! `submit_gameplay_command` / `step()` / `capture_snapshot()` /
//! `restore_snapshot()` / `compute_state_hash()` / `first_difference()`
//! 等生产入口，不旁路模拟权威状态（CODEBUDDY.md §5 / ADR 0002）。

use std::collections::BTreeMap;

use w3_core::ability_semantics::code_id;
use w3_core::{
    AbilityDef, AbilityLevelDef, Command, CommandKind, DefId, EntityId, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, RtsMatch, SimFixed, Snapshot, StateHasher,
    StaticWorld, WorldGameplayState,
};

const AI_PLAYER: u8 = 2;
const HUMAN_PLAYER: u8 = 1;
const ABILITY: DefId = 9201;
const AI_CAST_TASK_KEY_BASE: u32 = 0x4000_0000;
const DECISION_FRAME: u64 = 10;

fn level() -> AbilityLevelDef {
    let mut data = [0i64; 9];
    data[0] = 200;
    AbilityLevelDef {
        mana_cost: 0,
        cooldown_frames: 5,
        cast_frames: 0,
        duration_frames: 10,
        hero_duration_frames: 10,
        area_raw: 0,
        range_raw: 0,
        data,
        data_fixed: [0i64; 9],
        targs_mask: 0,
        unit_id: 0,
        buff_id: 0,
        effect_id: 0,
    }
}

/// 注入一个极性技能与其 MetaData 槽位，令 C10 条件效果在 AI 施法路径被消费。
fn definitions() -> FrozenDefinitions {
    let code = code_id("AHhb");
    let mut slots = BTreeMap::new();
    slots.insert((code, 0), 0x1234_5678_9abc_def0);
    FrozenDefinitions::new(
        Vec::new(),
        vec![(
            ABILITY,
            AbilityDef {
                mana_cost: 0,
                cooldown_frames: 5,
                cast_frames: 0,
                behavior: 0,
                effects: Vec::new(),
                semantic_code: code,
                levels: vec![level()],
            },
        )],
        Vec::new(),
        Vec::new(),
    )
    .expect("reason=definitions_valid")
    .with_ability_meta_slots(slots)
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

fn restore(snapshot: Snapshot, defs: &FrozenDefinitions) -> RtsMatch {
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), defs.content_hash())
        .expect("reason=restore_snapshot_ok")
}

/// 冻结开局 + `SetAi`，再把「已学技能」经 owned 快照注入权威运行态。
fn make(learned: bool) -> RtsMatch {
    let defs = definitions();
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: defs.content_hash(),
        },
        StaticWorld::default(),
        defs.clone(),
    );
    sim.submit_command(spawn(AI_PLAYER, 1, 0)).unwrap();
    sim.submit_command(spawn(HUMAN_PLAYER, 2, 4)).unwrap();
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(0),
        AI_PLAYER,
        1,
        GameplayCommandKind::SetAi { enabled: true },
    ))
    .unwrap();
    sim.step();
    let mut snapshot = sim.capture_snapshot();
    if learned {
        let caster = snapshot
            .positions
            .iter()
            .find(|record| record.owner == AI_PLAYER)
            .map(|record| EntityId::new(record.entity).expect("reason=entity_id"))
            .expect("reason=ai_unit_present");
        snapshot
            .gameplay
            .abilities
            .ability_levels
            .insert((caster, ABILITY), 1);
    }
    restore(snapshot, &defs)
}

fn advance(sim: &mut RtsMatch, frames: u64) {
    for _ in 0..frames {
        sim.step();
    }
}

/// 正式权威玩法运行态的 FNV-1a 编码（公开哈希入口）。
fn gameplay_hash(state: &WorldGameplayState) -> u64 {
    let mut hasher = StateHasher::new();
    state.hash(&mut hasher);
    hasher.finish()
}

fn decision_count(sim: &RtsMatch) -> u32 {
    sim.capture_snapshot()
        .gameplay
        .ai
        .pending_tasks
        .get(&AI_CAST_TASK_KEY_BASE)
        .copied()
        .unwrap_or(0)
}

#[test]
fn ai_cast_decision_changes_authoritative_state() {
    let mut sim = make(true);
    advance(&mut sim, DECISION_FRAME);
    assert!(
        decision_count(&sim) > 0,
        "reason=decision_recorded_in_pending_tasks"
    );
    let snapshot = sim.capture_snapshot();
    assert!(
        !snapshot.ability_effect.compositions.is_empty(),
        "reason=cast_really_settled_effect_composition"
    );
    // 元断言：未学技能时 AI 不产生施法决策、只保留既有 Gather 回落。
    let mut bare = make(false);
    advance(&mut bare, DECISION_FRAME);
    assert_eq!(
        decision_count(&bare),
        0,
        "reason=no_learned_ability_no_cast"
    );
    assert!(
        bare.capture_snapshot()
            .ability_effect
            .compositions
            .is_empty()
    );
    assert_ne!(
        sim.compute_state_hash(),
        bare.compute_state_hash(),
        "reason=decision_state_is_distinguished"
    );
}

#[test]
fn two_endpoints_recompute_identically() {
    let mut first = make(true);
    let mut second = make(true);
    for _ in 0..DECISION_FRAME {
        first.step();
        second.step();
        assert_eq!(first.compute_state_hash(), second.compute_state_hash());
    }
    assert_eq!(first.capture_snapshot(), second.capture_snapshot());
    assert_eq!(first.first_difference(&second), None);
}

#[test]
fn internal_cast_does_not_enter_command_queue_or_replay() {
    let mut sim = make(true);
    advance(&mut sim, DECISION_FRAME);
    let snapshot = sim.capture_snapshot();
    assert!(
        snapshot
            .pending_commands
            .iter()
            .all(|command| !matches!(command.kind, CommandKind::Spawn { .. })
                || command.execute_frame.value() == 0),
        "reason=no_internal_spawn_commands"
    );
    assert!(
        snapshot
            .gameplay
            .commands
            .pending()
            .iter()
            .all(|command| !matches!(command.kind, GameplayCommandKind::Cast { .. })),
        "reason=internal_cast_not_queued"
    );
    // 元断言：真有一条外部 Cast 命令时该谓词必验红。
    let mut external = make(true);
    external
        .submit_gameplay_command(GameplayCommand::new(
            Frame::new(DECISION_FRAME + 1),
            AI_PLAYER,
            9,
            GameplayCommandKind::Cast {
                caster: EntityId::new(1).unwrap(),
                ability: ABILITY,
                target: EntityId::new(2).unwrap(),
            },
        ))
        .unwrap();
    let external_snapshot = external.capture_snapshot();
    assert!(
        external_snapshot
            .gameplay
            .commands
            .pending()
            .iter()
            .any(|command| matches!(command.kind, GameplayCommandKind::Cast { .. })),
        "reason=external_cast_is_observable"
    );
}

#[test]
fn snapshot_roundtrip_keeps_decision_state() {
    let mut sim = make(true);
    advance(&mut sim, DECISION_FRAME);
    let snapshot = sim.capture_snapshot();
    let mut restored = restore(snapshot.clone(), &definitions());
    assert_eq!(decision_count(&restored), decision_count(&sim));
    advance(&mut restored, 1);
    advance(&mut sim, 1);
    assert_eq!(sim.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(sim.first_difference(&restored), None);
}

#[test]
fn degenerate_pending_tasks_omission_is_detected() {
    let mut sim = make(true);
    advance(&mut sim, DECISION_FRAME);
    let snapshot = sim.capture_snapshot();
    let mut variant = snapshot.clone();
    variant
        .gameplay
        .ai
        .pending_tasks
        .remove(&AI_CAST_TASK_KEY_BASE);
    assert_ne!(
        gameplay_hash(&snapshot.gameplay),
        gameplay_hash(&variant.gameplay),
        "reason=pending_tasks_is_hashed"
    );
    assert_eq!(
        snapshot.gameplay.first_difference(&variant.gameplay),
        Some("ai_pending_tasks"),
        "reason=diagnosis_names_pending_tasks"
    );
    let formal = restore(snapshot, &definitions());
    let degenerate = restore(variant, &definitions());
    assert_ne!(formal.compute_state_hash(), degenerate.compute_state_hash());
    assert_eq!(
        formal.first_difference(&degenerate),
        Some("ai_pending_tasks")
    );
}
