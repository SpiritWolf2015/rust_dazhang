//! C12 专项回归：`ChainBounce` 原语消费效果链携带的逐跳真值。
//!
//! 经 `submit_command` / `submit_gameplay_command` / `step()` / `capture_snapshot()`
//! 生产接缝，形态①反例元断言防恒真（CODEBUDDY.md §5 / ADR 0002）。

use w3_core::{
    AbilityDef, Command, CommandKind, EffectDef, EffectKind, EntityId, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, RtsMatch, SimFixed, StaticWorld,
};

const CASTER: u8 = 1;
const TARGET_OWNER: u8 = 2;
const ABILITY: u32 = 9601;
const BOUNCE_AMOUNT: i64 = 37;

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

fn defs_with_bounce(amount: i64) -> FrozenDefinitions {
    FrozenDefinitions::new(
        Vec::new(),
        vec![(
            ABILITY,
            AbilityDef {
                mana_cost: 0,
                cooldown_frames: 0,
                cast_frames: 0,
                behavior: 0,
                effects: vec![EffectDef {
                    kind: EffectKind::ChainBounce,
                    amount,
                    duration_frames: 10,
                }],
                semantic_code: 0,
                levels: Vec::new(),
            },
        )],
        Vec::new(),
        Vec::new(),
    )
    .expect("reason=definitions_valid")
}

fn make(amount: i64) -> RtsMatch {
    let defs = defs_with_bounce(amount);
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: defs.content_hash(),
        },
        StaticWorld::default(),
        defs,
    );
    sim.submit_command(spawn(CASTER, 1, 0, 100)).unwrap();
    sim.submit_command(spawn(TARGET_OWNER, 2, 4, 100)).unwrap();
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(0),
        CASTER,
        1,
        GameplayCommandKind::Cast {
            caster: EntityId::new(1).unwrap(),
            ability: ABILITY,
            target: EntityId::new(2).unwrap(),
        },
    ))
    .unwrap();
    sim
}

fn target_hp(sim: &RtsMatch) -> i64 {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == 2)
        .expect("reason=target_present")
        .hp
}

#[test]
fn chain_bounce_settles_the_amount_it_carries() {
    let mut sim = make(BOUNCE_AMOUNT);
    sim.step();
    assert_eq!(
        target_hp(&sim),
        100 - BOUNCE_AMOUNT,
        "reason=bounce_amount_consumed"
    );
    // 形态①反例元断言：换成另一个真值应得到不同 HP，证明上一条非恒真。
    let mut other = make(9);
    other.step();
    assert_eq!(target_hp(&other), 100 - 9);
    assert_ne!(target_hp(&sim), target_hp(&other), "reason=amount_is_real");
    // 元断言：合成常量 5 不能冒充 37 的结算结果。
    assert_ne!(target_hp(&sim), 100 - 5, "reason=not_synthetic_constant");
}
