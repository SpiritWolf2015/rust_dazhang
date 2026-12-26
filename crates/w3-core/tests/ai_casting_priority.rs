//! C12 专项回归：AI 施法确定性类别优先级。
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
/// 键序（DefId 升序）与类别权重刻意相反：0 / 1 / 2 / 3。
const OTHER_ABILITY: u32 = 9602;
const DAMAGE_ABILITY: u32 = 9603;
const HEAL_ABILITY: u32 = 9604;
const SUMMON_ABILITY: u32 = 9605;
const DECISION_FRAME: u64 = 10;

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

fn definitions() -> FrozenDefinitions {
    let def = |semantic_code| AbilityDef {
        mana_cost: 0,
        cooldown_frames: 0,
        cast_frames: 0,
        behavior: 0,
        effects: vec![EffectDef {
            kind: EffectKind::ChainBounce,
            amount: 1,
            duration_frames: 1,
        }],
        semantic_code,
        levels: Vec::new(),
    };
    FrozenDefinitions::new(
        Vec::new(),
        vec![
            (OTHER_ABILITY, def(0)),
            (DAMAGE_ABILITY, def(code_id("AHtb"))),
            (HEAL_ABILITY, def(code_id("AOhw"))),
            (SUMMON_ABILITY, def(code_id("AHwe"))),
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

fn make() -> RtsMatch {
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
    sim.submit_command(spawn(AI_PLAYER, 2, 2)).unwrap();
    sim.submit_command(spawn(HUMAN_PLAYER, 3, 4)).unwrap();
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
    for ability in [OTHER_ABILITY, DAMAGE_ABILITY, HEAL_ABILITY, SUMMON_ABILITY] {
        snapshot
            .gameplay
            .abilities
            .ability_levels
            .insert((caster, ability), 1);
    }
    restore(snapshot, &defs)
}

fn advance(sim: &mut RtsMatch, frames: u64) {
    for _ in 0..frames {
        sim.step();
    }
}

/// `chains` 的 BTreeMap 键按 `next_chain_id` 递增，即 AI 施放顺序。
fn cast_order(sim: &RtsMatch) -> Vec<u32> {
    sim.capture_snapshot()
        .gameplay
        .abilities
        .chains
        .values()
        .map(|chain| chain.ability)
        .collect()
}

#[test]
fn higher_priority_spells_are_cast_first() {
    let mut sim = make();
    advance(&mut sim, DECISION_FRAME);
    let mut order = cast_order(&sim);
    // AOhw 的 C9 语义段也含 ChainBounce，同一施法会登记两条相邻记录；
    // 连续去重后即为施放顺序。
    order.dedup();
    assert_eq!(
        order,
        vec![SUMMON_ABILITY, HEAL_ABILITY, DAMAGE_ABILITY, OTHER_ABILITY],
        "reason=weight_desc_then_stable_key_order"
    );
    // 元断言：4 个能力都真的施放了，防止上一条恒真。
    assert_eq!(order.len(), 4);
}

#[test]
fn both_endpoints_recompute_identically() {
    let mut first = make();
    let mut second = make();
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
    let mut sim = make();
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
