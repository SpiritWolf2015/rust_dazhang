//! C11 专项回归：AI 施法按技能语义分离友敌池、整数 HP 比例评分选目标。
//!
//! 形态①：测试内构造缺陷等价态 + 元断言防恒真；经 `submit_command` /
//! `submit_gameplay_command` / `step()` / `capture_snapshot()` /
//! `restore_snapshot()` / `compute_state_hash()` 生产接缝（CODEBUDDY.md §5）。

use w3_core::ability_semantics::code_id;
use w3_core::{
    AbilityDef, Command, CommandKind, EffectDef, EffectKind, EntityId, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, RtsMatch, SimFixed, Snapshot, StaticWorld,
};

const AI_PLAYER: u8 = 2;
const HUMAN_PLAYER: u8 = 1;
const FRIENDLY_ABILITY: u32 = 9402;
const HOSTILE_ABILITY: u32 = 9403;
const DECISION_FRAME: u64 = 10;

fn spawn(owner: u8, sequence: u32, x: i64, hp: i64) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).unwrap(),
            y: SimFixed::from_int(0).unwrap(),
            hp,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 10,
            attack_range: SimFixed::from_int(10).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    )
}

fn definitions() -> FrozenDefinitions {
    let wave = || EffectDef {
        kind: EffectKind::Wave,
        amount: 1,
        duration_frames: 1,
    };
    let def = |semantic_code| AbilityDef {
        mana_cost: 0,
        cooldown_frames: 0,
        cast_frames: 0,
        behavior: 0,
        effects: vec![wave()],
        semantic_code,
        levels: Vec::new(),
    };
    FrozenDefinitions::new(
        Vec::new(),
        vec![
            (FRIENDLY_ABILITY, def(code_id("AOhw"))),
            (HOSTILE_ABILITY, def(code_id("AHtb"))),
        ],
        Vec::new(),
        Vec::new(),
    )
    .expect("reason=definitions_valid")
}

fn restore(snapshot: Snapshot, defs: &FrozenDefinitions) -> RtsMatch {
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), defs.content_hash())
        .expect("reason=restore_snapshot_ok")
}

/// 冻结开局 + `SetAi`，再经 owned 快照注入「已学技能」与不同 HP 的友方单位。
fn make(ability: u32) -> RtsMatch {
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
    sim.submit_command(spawn(AI_PLAYER, 1, 0, 100)).unwrap();
    sim.submit_command(spawn(AI_PLAYER, 2, 2, 30)).unwrap();
    sim.submit_command(spawn(HUMAN_PLAYER, 3, 4, 100)).unwrap();
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(0),
        AI_PLAYER,
        1,
        GameplayCommandKind::SetAi { enabled: true },
    ))
    .unwrap();
    sim.step();
    let mut snapshot = sim.capture_snapshot();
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
        .insert((caster, ability), 1);
    // 制造明确缺血状态：entity 2 缺血 90%，entity 3 满血；友方池应优先 2。
    for record in &mut snapshot.positions {
        if record.entity == 2 {
            record.hp = 10;
            record.max_hp = 100;
        } else if record.entity == 3 {
            record.hp = 100;
            record.max_hp = 100;
        }
    }
    restore(snapshot, &defs)
}

fn advance(sim: &mut RtsMatch, frames: u64) {
    for _ in 0..frames {
        sim.step();
    }
}

/// 效果链 `Wave` 分支登记的链接目标即本次 AI 施法选中的实体。
fn cast_target(sim: &RtsMatch) -> EntityId {
    sim.capture_snapshot()
        .gameplay
        .abilities
        .chains
        .values()
        .next()
        .expect("reason=wave_chain_registered")
        .target
}

#[test]
fn friendly_spell_targets_lowest_hp_ally() {
    let mut sim = make(FRIENDLY_ABILITY);
    advance(&mut sim, DECISION_FRAME);
    // 同席单位 2 (缺血 90%) 与 3 (满血)，最缺血的 2 应被选中。
    assert_eq!(
        cast_target(&sim),
        EntityId::new(2).unwrap(),
        "reason=lowest_hp_ally_chosen"
    );
    // 元断言：同席两单位 HP 确实不同，防止评分恒真。
    let positions = sim.capture_snapshot().positions;
    let hp2 = positions.iter().find(|r| r.entity == 2).unwrap().hp;
    let hp3 = positions.iter().find(|r| r.entity == 3).unwrap().hp;
    assert!(hp2 < hp3, "reason=ally_hp_distinct");
}

#[test]
fn hostile_spell_targets_enemy_seat() {
    let mut sim = make(HOSTILE_ABILITY);
    advance(&mut sim, DECISION_FRAME);
    // 命令按 `player_id` 排序后 entity 1 归真人席、2/3 归 AI 席。
    assert_eq!(
        cast_target(&sim),
        EntityId::new(1).unwrap(),
        "reason=enemy_seat_chosen"
    );
}

#[test]
fn both_endpoints_recompute_identically() {
    let mut first = make(FRIENDLY_ABILITY);
    let mut second = make(FRIENDLY_ABILITY);
    for _ in 0..DECISION_FRAME {
        first.step();
        second.step();
        assert_eq!(first.compute_state_hash(), second.compute_state_hash());
    }
    assert_eq!(first.capture_snapshot(), second.capture_snapshot());
    assert_eq!(first.first_difference(&second), None);
}

#[test]
fn degenerate_pending_tasks_omission_is_detected() {
    let mut sim = make(HOSTILE_ABILITY);
    advance(&mut sim, DECISION_FRAME);
    let snapshot = sim.capture_snapshot();
    let mut variant = snapshot.clone();
    variant.gameplay.ai.pending_tasks.remove(&0x4000_0000);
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
