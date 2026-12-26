//! M6 CPU 回归公共夹具（仅合成原创整数 `[待核]`，零文件 IO / 零资产）。
//!
//! 模拟「运行时本机合法导出脚本 → 分层查表 → `with_jass_scripts` 注入」
//! 的结果；所有触发序码 / 代码地址 / 登记码 / 参数都是合成整数，
//! MUST NOT 冒充原版脚本清单 / 四字符 rawcode / 字段名 / 具体数值
//! （ADR 0001 / 0004 / §14 第 2 条）。

#![allow(dead_code, unused_imports)]

use std::collections::BTreeMap;

pub use w3_core::{
    AbilityDef, BEHAVIOR_ATTACK, BEHAVIOR_BUILD, BEHAVIOR_CLEAR_CAMP, BEHAVIOR_COMBAT,
    BEHAVIOR_SETTLE, BEHAVIOR_TRAIN, COND_ALWAYS, COND_CURSOR_AT_LEAST, COND_HAS_ENEMY,
    COND_HAS_IDLE, Command, CommandKind, EVENT_DECISION_FRAME, EVENT_ENEMY_VISIBLE,
    EVENT_IDLE_ENTITY, EVENT_PLAYERS_ACTIVE, EffectDef, EffectKind, EntityId, Frame,
    FrozenDefinitions, GameplayCommand, GameplayCommandKind, JassInstruction, JassNative,
    JassScriptDefinitions, JassTrigger, MatchConfig, OP_CALL, OP_CONST, OP_HALT, OP_JUMP_IF_FALSE,
    OP_TEST, RtsMatch, SimFixed, StaticWorld, UnitDef,
};

pub const SEED: u64 = 0x5eed;
pub const HUMAN: u8 = 1;
pub const ENEMY: u8 = 2;
pub const PERIOD: u64 = 10;
/// 六类行为各自的稳定触发序码（1..=6）。
pub const ORDERS: [u32; 6] = [1, 2, 3, 4, 5, 6];
/// 原生函数登记码基址（登记码 = 基址 + 触发序码）。
pub const NATIVE_BASE: u32 = 100;
/// 代码地址步长（入口 = 序码 × 步长）。
pub const ADDRESS_STEP: u32 = 10;
/// 合成单位 / 技能 / 波次 / 行为登记 id。
pub const BUILDING_DEF: u32 = 11;
pub const UNIT_DEF: u32 = 12;
pub const ABILITY_DEF: u32 = 21;
pub const WAVE_ID: u32 = 31;
pub const WAVE_PERIOD: i64 = 4;
pub const BEHAVIOR_ID: u32 = 41;
pub const CLEAR_EFFECT: i64 = 25;

pub fn config(defs: &FrozenDefinitions) -> MatchConfig {
    MatchConfig {
        seed: SEED,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    }
}

pub fn spawn(owner: u8, sequence: u32, x: i64) -> Command {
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

pub fn gp(frame: u64, player: u8, sequence: u32, kind: GameplayCommandKind) -> GameplayCommand {
    GameplayCommand::new(Frame::new(frame), player, sequence, kind)
}

pub fn seats() -> Vec<Command> {
    vec![spawn(HUMAN, 1, 0), spawn(ENEMY, 1, 1)]
}

/// 真人命令流：`SetAi` 启用敌席 AI，真人一次采集建立活跃经济条目。
pub fn opening() -> Vec<GameplayCommand> {
    vec![
        gp(0, ENEMY, 1, GameplayCommandKind::SetAi { enabled: true }),
        gp(
            0,
            HUMAN,
            1,
            GameplayCommandKind::Gather {
                unit: EntityId::new(1).unwrap(),
                mine: EntityId::NONE,
            },
        ),
    ]
}

/// 冻结单位 / 技能定义（合成原创整数，无脚本登记）。
pub fn base_defs() -> FrozenDefinitions {
    let unit = UnitDef {
        hp: 80,
        mana: 0,
        speed_raw: SimFixed::from_int(2).unwrap().raw(),
        damage: 5,
        range_raw: SimFixed::from_int(1).unwrap().raw(),
        supply: 1,
        train_frames: 3,
    };
    let ability = AbilityDef {
        semantic_code: 0,
        levels: Vec::new(),
        mana_cost: 0,
        cooldown_frames: 0,
        cast_frames: 0,
        behavior: 0,
        effects: vec![EffectDef {
            kind: EffectKind::Damage,
            amount: 30,
            duration_frames: 0,
        }],
    };
    FrozenDefinitions::new(
        vec![(BUILDING_DEF, unit), (UNIT_DEF, unit)],
        vec![(ABILITY_DEF, ability)],
        vec![],
        vec![],
    )
    .unwrap()
}

/// 六类行为的原生函数登记表（按登记码稳定键序）。
pub fn natives() -> BTreeMap<u32, JassNative> {
    let entries = [
        JassNative::new(BEHAVIOR_BUILD, BUILDING_DEF as i64, 0),
        JassNative::new(BEHAVIOR_TRAIN, UNIT_DEF as i64, 0),
        JassNative::new(BEHAVIOR_ATTACK, WAVE_ID as i64, WAVE_PERIOD),
        JassNative::new(BEHAVIOR_COMBAT, ABILITY_DEF as i64, 0),
        JassNative::new(BEHAVIOR_CLEAR_CAMP, BEHAVIOR_ID as i64, CLEAR_EFFECT),
        JassNative::new(BEHAVIOR_SETTLE, ENEMY as i64, 0),
    ];
    ORDERS
        .iter()
        .zip(entries)
        .map(|(&order, native)| (NATIVE_BASE + order, native))
        .collect()
}

/// 六类行为的事件 / 条件 / 原生函数登记码三段。
pub fn triggers() -> BTreeMap<u32, JassTrigger> {
    let rows = [
        (EVENT_IDLE_ENTITY, COND_HAS_IDLE),
        (EVENT_DECISION_FRAME, COND_ALWAYS),
        (EVENT_DECISION_FRAME, COND_CURSOR_AT_LEAST),
        (EVENT_ENEMY_VISIBLE, COND_HAS_ENEMY),
        (EVENT_DECISION_FRAME, COND_ALWAYS),
        (EVENT_DECISION_FRAME, COND_ALWAYS),
    ];
    ORDERS
        .iter()
        .zip(rows)
        .map(|(&order, (event, condition))| {
            (
                order,
                JassTrigger::new(event, condition, NATIVE_BASE + order, 0),
            )
        })
        .collect()
}

/// 每个触发序码一条五步整数指令链（装数 / 条件 / 跳转 / 原生调用 / 停机）。
pub fn script_defs() -> JassScriptDefinitions {
    let mut defs = JassScriptDefinitions::default();
    defs.identity = 0x6d36_5f6a_6173_7331;
    defs.natives = natives();
    defs.triggers = triggers();
    for &order in &ORDERS {
        let base = order * ADDRESS_STEP;
        defs.entry_points.insert(order, base);
        defs.instructions
            .insert(base, JassInstruction::new(OP_CONST, 0, i64::from(order), 0));
        defs.instructions
            .insert(base + 1, JassInstruction::new(OP_TEST, 0, 0, COND_ALWAYS));
        defs.instructions.insert(
            base + 2,
            JassInstruction::new(OP_JUMP_IF_FALSE, 0, 0, base + 4),
        );
        defs.instructions.insert(
            base + 3,
            JassInstruction::new(OP_CALL, 0, 0, NATIVE_BASE + order),
        );
        defs.instructions
            .insert(base + 4, JassInstruction::new(OP_HALT, 0, 0, 0));
    }
    defs
}

pub fn injected_defs() -> FrozenDefinitions {
    base_defs().with_jass_scripts(script_defs())
}

pub fn neutral_defs() -> FrozenDefinitions {
    base_defs()
}

pub fn make(defs: &FrozenDefinitions) -> RtsMatch {
    let mut sim =
        RtsMatch::create_with_definitions(config(defs), StaticWorld::default(), defs.clone());
    for command in seats() {
        sim.submit_command(command).unwrap();
    }
    for command in opening() {
        sim.submit_gameplay_command(command).unwrap();
    }
    sim
}

pub fn advance(sim: &mut RtsMatch, frames: u64) {
    for _ in 0..frames {
        sim.step();
    }
}

/// 逐帧交错推进两台对局并核对哈希 / 快照 / 差异诊断。
pub fn assert_interleaved_equal(a: &mut RtsMatch, b: &mut RtsMatch, frames: u64) {
    for frame in 0..frames {
        if frame % 2 == 0 {
            a.step();
            b.step();
        } else {
            b.step();
            a.step();
        }
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=frame_{frame}"
        );
        assert_eq!(a.first_difference(&b), None, "reason=diagnosis_{frame}");
        assert_eq!(
            a.capture_snapshot(),
            b.capture_snapshot(),
            "reason=snapshot_{frame}"
        );
    }
}
