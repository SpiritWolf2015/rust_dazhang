//! M6 完整 JASS VM / 触发器整数解释层（R7.6 / R12.7 / ADR 0002 §1-8）。
//!
//! 本模块只承接「冻结脚本登记 → 整数域解释执行 → 数据驱动原生函数分派」：
//! 脚本字节、清单、四字符 rawcode、原版字段名与具体数值一律由运行时本机
//! 合法导出数据注入，不入库、不冻结进编译期常量（ADR 0001 / 0004）。
//! 登记段是 [`crate::gameplay::FrozenDefinitions`] 的**定义层内容**，
//! 经 `compute_defs_hash` 追加编码段进 `defs_hash` / `content_hash`
//! 快照头部；空段时既有字节链逐字节不变。
//!
//! 解释执行落在既有 30 Hz 帧阶段的 `run_ai` 接缝内，VM 自身是无状态
//! 纯函数式游标机：整数寄存器、`SimFixed` 同源的 `i64` 整数域、稳定
//! 触发序码（`BTreeMap` 键序）与稳定 `EntityId` 序，无墙钟、无 `f32` /
//! `f64`、无 `HashMap` 迭代顺序、无第二套随机流。执行游标、消费序列与
//! 决策项一律编码进既有 `AiState.pending_tasks` 稳定键序，因此天然
//! 四处同步进 `compute_state_hash()` / 快照 / 恢复 / `first_difference()`，
//! 本 change 零新增权威状态字段、不升三版本号（design D4）。
//!
//! 玩法动作只产出 [`GameplayCommandKind`] 值，由唯一状态所有者经既有
//! `validate_gameplay_command` + `apply_gameplay` 命令面与 `Settlement`
//! 结算；内部命令不入队、不注入重放、不进联机 `CommandBatch`。R7.6
//! 道具效果仍走 `EffectDef` 组合，VM MUST NOT 直接执行任意 JASS 技能。

use std::collections::BTreeMap;
use std::fmt;

use crate::entity::EntityId;
use crate::gameplay::{EffectDef, EffectKind, GameplayCommandKind};
use crate::state_hash::StateHasher;

/// 定义层脚本登记段的编码标签（合成原创整数常量，非原版数值）。
pub const JASS_SCRIPT_SCHEMA: u64 = 0x6a61_7373_5f76_6d31;

/// `AiState.pending_tasks` 保留键：VM 执行游标（代码地址）。
pub const JASS_CURSOR_KEY: u32 = 0;
/// `AiState.pending_tasks` 保留键：原生函数消费序列计数。
pub const JASS_SEQUENCE_KEY: u32 = 1;
/// `AiState.pending_tasks` 决策项键基址；触发序码 MUST 小于该基址。
pub const JASS_TASK_KEY_BASE: u32 = 0x0001_0000;
/// 单个决策帧的解释步数上限（固定工作量，整数帧确定性）。
pub const JASS_STEP_BUDGET: u32 = 16;
/// 整数寄存器数量。
pub const JASS_REGISTER_COUNT: usize = 4;

// 整数指令码：按码 `match` 数据驱动分派，MUST NOT 用名字白名单。
/// 装入立即数：`left` 为寄存器索引，`right` 为立即数。
pub const OP_CONST: u32 = 1;
/// 寄存器饱和加：`left` / `right` 为寄存器索引。
pub const OP_ADD: u32 = 2;
/// 条件求值：`target` 为条件码，`left` 为寄存器索引，`right` 为立即数。
pub const OP_TEST: u32 = 3;
/// 条件为假时跳转 `target` 地址。
pub const OP_JUMP_IF_FALSE: u32 = 4;
/// 按 `target` 的原生函数登记码投递一次调用。
pub const OP_CALL: u32 = 5;
/// 停机并落定执行游标。
pub const OP_HALT: u32 = 6;

// 触发事件码：由本帧权威运行态派生，无外部事件投递旁路。
/// 决策帧事件，恒匹配。
pub const EVENT_DECISION_FRAME: u32 = 1;
/// 目标席存在空闲实体。
pub const EVENT_IDLE_ENTITY: u32 = 2;
/// 存在敌对存活实体。
pub const EVENT_ENEMY_VISIBLE: u32 = 3;
/// 存在已登记营地野怪。
pub const EVENT_CREEP_CAMP: u32 = 4;
/// 至少两个活跃玩家条目。
pub const EVENT_PLAYERS_ACTIVE: u32 = 5;

// 条件码：全部整数判据，随机只读取既有 match-owned LCG 当前值。
/// 恒真。
pub const COND_ALWAYS: u32 = 1;
/// 主随机流当前值对模数取余达到阈值。
pub const COND_RNG_THRESHOLD: u32 = 2;
/// 执行游标达到阈值。
pub const COND_CURSOR_AT_LEAST: u32 = 3;
/// 消费序列达到阈值。
pub const COND_SEQUENCE_AT_LEAST: u32 = 4;
/// 目标席存在空闲实体。
pub const COND_HAS_IDLE: u32 = 5;
/// 存在敌对存活实体。
pub const COND_HAS_ENEMY: u32 = 6;
/// 存在已登记营地野怪。
pub const COND_HAS_CREEP: u32 = 7;

// R12.7 六类行为码：脚本决策按码分派到既有玩法命令面。
/// 建造（生产队列 / 建筑）。
pub const BEHAVIOR_BUILD: u32 = 1;
/// 训练（生产队列 / 单位）。
pub const BEHAVIOR_TRAIN: u32 = 2;
/// 进攻（波次登记与推进）。
pub const BEHAVIOR_ATTACK: u32 = 3;
/// 战斗（施法效果链）。
pub const BEHAVIOR_COMBAT: u32 = 4;
/// 清野（效果组合登记，R7.6 `EffectDef` 组合边界）。
pub const BEHAVIOR_CLEAR_CAMP: u32 = 5;
/// 结算（离席 → 胜负只结算一次）。
pub const BEHAVIOR_SETTLE: u32 = 6;

/// 六类行为码的稳定顺序（数据驱动分派与静态判据共用）。
pub const JASS_BEHAVIORS: [u32; 6] = [
    BEHAVIOR_BUILD,
    BEHAVIOR_TRAIN,
    BEHAVIOR_ATTACK,
    BEHAVIOR_COMBAT,
    BEHAVIOR_CLEAR_CAMP,
    BEHAVIOR_SETTLE,
];

/// 单条整数指令（代码地址 → 指令，`BTreeMap` 稳定键序）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct JassInstruction {
    pub opcode: u32,
    pub left: i64,
    pub right: i64,
    pub target: u32,
}

impl JassInstruction {
    /// 按码构造指令，便于装配层从本机导出登记表逐条投影。
    pub const fn new(opcode: u32, left: i64, right: i64, target: u32) -> Self {
        Self {
            opcode,
            left,
            right,
            target,
        }
    }
}

/// 原生函数登记项：`behavior` 为六类行为码，其余为数据驱动整数参数。
///
/// `argument` 承担 `DefId` / 波次 id / 玩家号 / 行为 id，`operand`
/// 承担周期 / 效果量 / 时长；真值 `[待核]` 由运行时本机导出注入，
/// MUST NOT 冻结原版字段名或数值进编译期常量（ADR 0001 / 0004）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct JassNative {
    pub behavior: u32,
    pub argument: i64,
    pub operand: i64,
}

impl JassNative {
    pub const fn new(behavior: u32, argument: i64, operand: i64) -> Self {
        Self {
            behavior,
            argument,
            operand,
        }
    }
}

/// 触发器登记（事件 / 条件 / 原生函数登记码三段，稳定触发序码索引）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct JassTrigger {
    pub event: u32,
    pub condition: u32,
    /// 条件码的整数阈值（运行时由本机导出登记派生，`[待核]`）。
    pub bound: i64,
    pub native: u32,
}

impl JassTrigger {
    pub const fn new(event: u32, condition: u32, native: u32, bound: i64) -> Self {
        Self {
            event,
            condition,
            bound,
            native,
        }
    }
}

/// 冻结脚本登记段（定义层内容，非每帧权威运行态）。
///
/// `identity` 是内容层对运行时本机合法导出脚本派生的整数身份摘要，
/// 不是脚本字节；`triggers` 的键即稳定触发序码，值给出触发序码 →
/// 原生函数登记码的数据驱动映射。`entry_points` 是触发序码 → 入口
/// 代码地址，`instructions` 是代码地址 → 整数指令。全部 `BTreeMap`
/// 稳定键序，MUST NOT 使用 `HashMap` 或名字白名单。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct JassScriptDefinitions {
    pub identity: u64,
    pub natives: BTreeMap<u32, JassNative>,
    pub triggers: BTreeMap<u32, JassTrigger>,
    pub entry_points: BTreeMap<u32, u32>,
    pub instructions: BTreeMap<u32, JassInstruction>,
}

impl JassScriptDefinitions {
    /// 空段判定：`true` 时 `compute_defs_hash` 不追加任何字节。
    pub fn is_empty(&self) -> bool {
        self.identity == 0
            && self.natives.is_empty()
            && self.triggers.is_empty()
            && self.entry_points.is_empty()
            && self.instructions.is_empty()
    }

    /// 稳定触发序码序列（`BTreeMap` 键序）。
    pub fn trigger_orders(&self) -> Vec<u32> {
        self.triggers.keys().copied().collect()
    }

    /// 按登记码查原生函数（数据驱动，不存在名字特判）。
    pub fn native(&self, code: u32) -> Option<JassNative> {
        self.natives.get(&code).copied()
    }
}

/// 定义层哈希：脚本登记段按稳定键序显式小端编码。
///
/// 只在非空段时由 `compute_defs_hash` 追加调用；改任一登记条目
/// （身份 / 原生函数 / 触发器 / 入口 / 指令）即改变 `content_hash()`
/// 并进入快照头部，联机两端不一致由既有内容身份校验显式拒绝。
pub fn hash_jass_scripts(hasher: &mut StateHasher, defs: &JassScriptDefinitions) {
    hasher.write_u64(JASS_SCRIPT_SCHEMA);
    hasher.write_u64(defs.identity);
    hasher.write_u64(defs.natives.len() as u64);
    for (&code, native) in &defs.natives {
        hasher.write_u32(code);
        hasher.write_u32(native.behavior);
        hasher.write_i64(native.argument);
        hasher.write_i64(native.operand);
    }
    hasher.write_u64(defs.triggers.len() as u64);
    for (&order, trigger) in &defs.triggers {
        hasher.write_u32(order);
        hasher.write_u32(trigger.event);
        hasher.write_u32(trigger.condition);
        hasher.write_i64(trigger.bound);
        hasher.write_u32(trigger.native);
    }
    hasher.write_u64(defs.entry_points.len() as u64);
    for (&order, &address) in &defs.entry_points {
        hasher.write_u32(order);
        hasher.write_u32(address);
    }
    hasher.write_u64(defs.instructions.len() as u64);
    for (&address, instruction) in &defs.instructions {
        hasher.write_u32(address);
        hasher.write_u32(instruction.opcode);
        hasher.write_i64(instruction.left);
        hasher.write_i64(instruction.right);
        hasher.write_u32(instruction.target);
    }
}

/// 触发器 / VM 显式拒单原因（错误文本一律英文且结构化）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JassRejection {
    MissingTrigger,
    InvalidTriggerOrder,
    UnknownEvent(u32),
    EventNotMatched,
    UnknownCondition(u32),
    ConditionNotMet,
    MissingEntry,
    UnknownInstruction(u32),
    InstructionBudget,
    NativeNotRegistered(u32),
    NativeMismatch { expected: u32, found: u32 },
    UnknownBehavior(u32),
    NoTarget,
}

impl fmt::Display for JassRejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::MissingTrigger => f.write_str("reason=jass_missing_trigger"),
            Self::InvalidTriggerOrder => f.write_str("reason=jass_invalid_trigger_order"),
            Self::UnknownEvent(code) => write!(f, "reason=jass_unknown_event code={code}"),
            Self::EventNotMatched => f.write_str("reason=jass_event_not_matched"),
            Self::UnknownCondition(code) => {
                write!(f, "reason=jass_unknown_condition code={code}")
            }
            Self::ConditionNotMet => f.write_str("reason=jass_condition_not_met"),
            Self::MissingEntry => f.write_str("reason=jass_missing_entry"),
            Self::UnknownInstruction(opcode) => {
                write!(f, "reason=jass_unknown_instruction opcode={opcode}")
            }
            Self::InstructionBudget => f.write_str("reason=jass_instruction_budget"),
            Self::NativeNotRegistered(code) => {
                write!(f, "reason=jass_native_not_registered code={code}")
            }
            Self::NativeMismatch { expected, found } => write!(
                f,
                "reason=jass_native_mismatch expected={expected} found={found}"
            ),
            Self::UnknownBehavior(code) => {
                write!(f, "reason=jass_unknown_behavior code={code}")
            }
            Self::NoTarget => f.write_str("reason=jass_no_target"),
        }
    }
}

impl std::error::Error for JassRejection {}

/// 只读整数世界投影：由唯一状态所有者在 `run_ai` 内派生，不含引用。
///
/// 三个 `Vec<u64>` 全是稳定 `EntityId` 顺序，VM 只按序取首个实体，
/// 不扫描 `HashMap`、不读墙钟、不读渲染帧率。`rng` 是既有 match-owned
/// 主 LCG 当前值（只读取、不推进、不新增消费序列）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct JassWorldView {
    pub frame: u64,
    pub rng: u64,
    pub target_player: u8,
    pub active_players: u32,
    pub idle: Vec<u64>,
    pub enemies: Vec<u64>,
    pub creeps: Vec<u64>,
    pub cursor: u32,
    pub sequence: u32,
}

impl JassWorldView {
    /// 按稳定序取首个实体，缺失即 `NoTarget` 显式拒单。
    fn first(list: &[u64]) -> Result<EntityId, JassRejection> {
        list.first()
            .and_then(|&value| EntityId::new(value))
            .ok_or(JassRejection::NoTarget)
    }
}

/// 事件码求值（纯派生，未知码显式拒绝而非静默放行）。
pub fn jass_event_matches(code: u32, view: &JassWorldView) -> Result<bool, JassRejection> {
    Ok(match code {
        EVENT_DECISION_FRAME => true,
        EVENT_IDLE_ENTITY => !view.idle.is_empty(),
        EVENT_ENEMY_VISIBLE => !view.enemies.is_empty(),
        EVENT_CREEP_CAMP => !view.creeps.is_empty(),
        EVENT_PLAYERS_ACTIVE => view.active_players >= 2,
        _ => return Err(JassRejection::UnknownEvent(code)),
    })
}

/// 条件码求值（整数域；随机只读主 LCG 当前值）。
pub fn jass_condition_matches(
    code: u32,
    value: i64,
    bound: i64,
    view: &JassWorldView,
) -> Result<bool, JassRejection> {
    Ok(match code {
        COND_ALWAYS => true,
        COND_RNG_THRESHOLD => {
            let modulus = bound.max(1) as u64;
            (view.rng % modulus) >= value.max(0) as u64
        }
        COND_CURSOR_AT_LEAST => u64::from(view.cursor) >= bound.max(0) as u64,
        COND_SEQUENCE_AT_LEAST => u64::from(view.sequence) >= bound.max(0) as u64,
        COND_HAS_IDLE => !view.idle.is_empty(),
        COND_HAS_ENEMY => !view.enemies.is_empty(),
        COND_HAS_CREEP => !view.creeps.is_empty(),
        _ => return Err(JassRejection::UnknownCondition(code)),
    })
}

/// 整数域解释执行机（每帧新建、无运行期热更新、无独立随机流）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct JassVm {
    pub registers: [i64; JASS_REGISTER_COUNT],
    pub cursor: u32,
    pub steps: u32,
    pub flag: bool,
    pub calls: Vec<u32>,
}

impl JassVm {
    /// 由权威执行游标恢复解释器；寄存器每帧从零起，不携带隐藏状态。
    pub fn from_cursor(cursor: u32) -> Self {
        Self {
            registers: [0; JASS_REGISTER_COUNT],
            cursor,
            steps: 0,
            flag: false,
            calls: Vec::new(),
        }
    }

    fn register(&self, index: i64) -> Result<usize, JassRejection> {
        usize::try_from(index)
            .ok()
            .filter(|index| *index < JASS_REGISTER_COUNT)
            .ok_or(JassRejection::UnknownInstruction(index as u32))
    }

    /// 从 `cursor` 起按固定步数预算执行，返回登记码调用序列。
    ///
    /// 指令按代码地址稳定查表；未知码 / 越界步数显式拒单，
    /// MUST NOT 静默回落或按脚本名分支。返回的 `cursor` 即落定后的
    /// 执行游标，写入既有 `AiState.pending_tasks` 保留键。
    pub fn run(
        &mut self,
        defs: &JassScriptDefinitions,
        view: &JassWorldView,
        budget: u32,
    ) -> Result<Vec<u32>, JassRejection> {
        let mut next = Some(self.cursor);
        while let Some(address) = next {
            if self.steps >= budget {
                return Err(JassRejection::InstructionBudget);
            }
            self.steps = self.steps.saturating_add(1);
            let Some(&instruction) = defs.instructions.get(&address) else {
                return Err(JassRejection::UnknownInstruction(address));
            };
            self.cursor = address;
            next = Some(address.saturating_add(1));
            match instruction.opcode {
                OP_CONST => {
                    let index = self.register(instruction.left)?;
                    self.registers[index] = instruction.right;
                }
                OP_ADD => {
                    let left = self.register(instruction.left)?;
                    let right = self.register(instruction.right)?;
                    self.registers[left] =
                        self.registers[left].saturating_add(self.registers[right]);
                }
                OP_TEST => {
                    let index = self.register(instruction.left)?;
                    self.flag = jass_condition_matches(
                        instruction.target,
                        self.registers[index],
                        instruction.right,
                        view,
                    )?;
                }
                OP_JUMP_IF_FALSE => {
                    if !self.flag {
                        next = Some(instruction.target);
                    }
                }
                OP_CALL => {
                    if !defs.natives.contains_key(&instruction.target) {
                        return Err(JassRejection::NativeNotRegistered(instruction.target));
                    }
                    self.calls.push(instruction.target);
                }
                OP_HALT => {
                    self.cursor = address.saturating_add(1);
                    next = None;
                }
                _ => return Err(JassRejection::UnknownInstruction(instruction.opcode)),
            }
        }
        Ok(self.calls.clone())
    }
}

/// 单个脚本动作（纯数据，由唯一状态所有者转成玩法命令）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct JassAction {
    pub order: u32,
    pub behavior: u32,
    pub argument: i64,
    pub operand: i64,
    pub entity: EntityId,
    pub target: EntityId,
}

/// 只读探测结果（owned 投影，不写权威状态）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct JassActionPlan {
    pub order: u32,
    pub behavior: u32,
    pub argument: i64,
    pub operand: i64,
    pub entity: EntityId,
    pub target: EntityId,
    pub cursor: u32,
    pub sequence: u32,
    pub calls: Vec<u32>,
}

/// 只读 VM 视图（owned 拷贝，供表现层 / 诊断消费）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct JassVmView {
    pub identity: u64,
    pub cursor: u32,
    pub sequence: u32,
    pub consumed_orders: Vec<u32>,
    pub trigger_count: u32,
    pub native_count: u32,
    pub instruction_count: u32,
}

/// 按登记码 + 稳定 `EntityId` 序生成动作；缺目标 / 错配行为码显式拒单。
pub fn jass_plan_action(
    defs: &JassScriptDefinitions,
    native_code: u32,
    order: u32,
    view: &JassWorldView,
) -> Result<JassAction, JassRejection> {
    let native = defs
        .native(native_code)
        .ok_or(JassRejection::NativeNotRegistered(native_code))?;
    if !JASS_BEHAVIORS.contains(&native.behavior) {
        return Err(JassRejection::UnknownBehavior(native.behavior));
    }
    let (entity, target) = match native.behavior {
        BEHAVIOR_BUILD | BEHAVIOR_TRAIN => (JassWorldView::first(&view.idle)?, EntityId::NONE),
        BEHAVIOR_ATTACK => (JassWorldView::first(&view.idle)?, EntityId::NONE),
        BEHAVIOR_COMBAT => (
            JassWorldView::first(&view.idle)?,
            JassWorldView::first(&view.enemies)?,
        ),
        // 清野决策登记 `EffectDef` 组合效果；营地野怪目标可选，
        // 缺营地时仍按稳定序登记效果组合（R7.6 / R12.7）。
        BEHAVIOR_CLEAR_CAMP => (
            JassWorldView::first(&view.idle)?,
            view.creeps
                .first()
                .and_then(|&value| EntityId::new(value))
                .unwrap_or(EntityId::NONE),
        ),
        BEHAVIOR_SETTLE => (EntityId::NONE, EntityId::NONE),
        _ => return Err(JassRejection::UnknownBehavior(native.behavior)),
    };
    Ok(JassAction {
        order,
        behavior: native.behavior,
        argument: native.argument,
        operand: native.operand,
        entity,
        target,
    })
}

/// 数据驱动分派：六类行为码 → 既有 `GameplayCommandKind`。
///
/// 只产出命令值，实际执行仍走 `validate_gameplay_command` +
/// `apply_gameplay` 命令面与 `Settlement` 单一所有者；未知码返回
/// `None`，MUST NOT 用脚本名 / rawcode / 名字白名单特判。
pub fn jass_action_to_command(action: &JassAction) -> Option<GameplayCommandKind> {
    Some(match action.behavior {
        BEHAVIOR_BUILD => GameplayCommandKind::Train {
            producer: action.entity,
            unit_def: action.argument.max(0) as u32,
            is_building: true,
        },
        BEHAVIOR_TRAIN => GameplayCommandKind::Train {
            producer: action.entity,
            unit_def: action.argument.max(0) as u32,
            is_building: false,
        },
        BEHAVIOR_ATTACK => GameplayCommandKind::SpawnWave {
            id: action.argument.max(0) as u32,
            period: action.operand.max(1) as u32,
        },
        BEHAVIOR_COMBAT => GameplayCommandKind::Cast {
            caster: action.entity,
            ability: action.argument.max(0) as u32,
            target: action.target,
        },
        BEHAVIOR_CLEAR_CAMP => GameplayCommandKind::RegisterBehavior {
            id: action.argument.max(0) as u32,
            effect: EffectDef {
                kind: EffectKind::Damage,
                amount: action.operand,
                duration_frames: 0,
            },
        },
        BEHAVIOR_SETTLE => GameplayCommandKind::Leave {
            player: action.argument.clamp(0, u8::MAX as i64) as u8,
        },
        _ => return None,
    })
}

/// 触发序码 → 决策项稳定键。
pub const fn jass_task_key(order: u32) -> u32 {
    JASS_TASK_KEY_BASE.wrapping_add(order)
}

/// 从既有 `AiState.pending_tasks` 读执行游标。
pub fn jass_cursor(tasks: &BTreeMap<u32, u32>) -> u32 {
    tasks.get(&JASS_CURSOR_KEY).copied().unwrap_or(0)
}

/// 从既有 `AiState.pending_tasks` 读消费序列。
pub fn jass_sequence(tasks: &BTreeMap<u32, u32>) -> u32 {
    tasks.get(&JASS_SEQUENCE_KEY).copied().unwrap_or(0)
}

/// 已消费触发序码（稳定键序；跳过三个保留键）。
pub fn jass_consumed_orders(tasks: &BTreeMap<u32, u32>) -> Vec<u32> {
    tasks
        .keys()
        .copied()
        .filter(|key| *key >= JASS_TASK_KEY_BASE)
        .map(|key| key.wrapping_sub(JASS_TASK_KEY_BASE))
        .collect()
}

/// 登记一次决策消费（只在既有 `AiState.pending_tasks` 上写）。
///
/// 决策项键兼作幂等哨兵：同一触发序码重复投递 MUST NOT 再登记，
/// 快照恢复后从 N+1 继续不重复消费 / 不重复执行。
pub fn jass_record_decision(tasks: &mut BTreeMap<u32, u32>, order: u32, cursor: u32, calls: u32) {
    let sequence = jass_sequence(tasks).saturating_add(calls);
    tasks.insert(JASS_CURSOR_KEY, cursor);
    tasks.insert(JASS_SEQUENCE_KEY, sequence);
    tasks.insert(jass_task_key(order), sequence);
}

/// 按稳定触发序码求值一个触发器：事件 → 条件 → VM 解释执行 → 调用序列。
///
/// 纯函数、不写权威状态；任一环节非法 / 无目标 / 错配都以
/// `JassRejection` 显式拒单，调用方据此跳过且不落任何部分写入。
pub fn jass_evaluate_trigger(
    defs: &JassScriptDefinitions,
    order: u32,
    view: &JassWorldView,
) -> Result<(Vec<u32>, JassVm), JassRejection> {
    if order >= JASS_TASK_KEY_BASE {
        return Err(JassRejection::InvalidTriggerOrder);
    }
    let trigger = defs
        .triggers
        .get(&order)
        .copied()
        .ok_or(JassRejection::MissingTrigger)?;
    if !jass_event_matches(trigger.event, view)? {
        return Err(JassRejection::EventNotMatched);
    }
    // 事件 / 条件 / 动作三段：条件先按冻结阈值与权威执行游标求值，
    // 不满足即显式拒单，不进入解释执行、不落任何部分写入。
    if !jass_condition_matches(trigger.condition, view.cursor as i64, trigger.bound, view)? {
        return Err(JassRejection::ConditionNotMet);
    }
    let entry = defs
        .entry_points
        .get(&order)
        .copied()
        .ok_or(JassRejection::MissingEntry)?;
    let mut vm = JassVm::from_cursor(entry);
    let calls = vm.run(defs, view, JASS_STEP_BUDGET)?;
    // 触发序码 → 原生函数登记码的错配显式拒单；每次决策恰好一次调用，
    // 保证按稳定序「只结算一次」且重复投递不产生第二个动作。
    if calls.len() != 1 || calls[0] != trigger.native {
        return Err(JassRejection::NativeMismatch {
            expected: trigger.native,
            found: calls.first().copied().unwrap_or(u32::MAX),
        });
    }
    Ok((calls, vm))
}

/// 由只读世界投影与权威 `pending_tasks` 组装 owned VM 视图。
pub fn jass_vm_view(defs: &JassScriptDefinitions, tasks: &BTreeMap<u32, u32>) -> JassVmView {
    JassVmView {
        identity: defs.identity,
        cursor: jass_cursor(tasks),
        sequence: jass_sequence(tasks),
        consumed_orders: jass_consumed_orders(tasks),
        trigger_count: defs.triggers.len() as u32,
        native_count: defs.natives.len() as u32,
        instruction_count: defs.instructions.len() as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 最小登记段：一个触发器、一条调用指令、一条停机指令。
    fn minimal(native_code: u32, behavior: u32) -> JassScriptDefinitions {
        let mut defs = JassScriptDefinitions::default();
        defs.identity = 7;
        defs.natives
            .insert(native_code, JassNative::new(behavior, 3, 5));
        defs.triggers.insert(
            1,
            JassTrigger::new(EVENT_DECISION_FRAME, COND_ALWAYS, native_code, 0),
        );
        defs.entry_points.insert(1, 10);
        defs.instructions
            .insert(10, JassInstruction::new(OP_CALL, 0, 0, native_code));
        defs.instructions
            .insert(11, JassInstruction::new(OP_HALT, 0, 0, 0));
        defs
    }

    #[test]
    fn empty_segment_has_no_encoding_and_interpreter_is_code_driven() {
        let mut empty = StateHasher::new();
        hash_jass_scripts(&mut empty, &JassScriptDefinitions::default());
        assert_ne!(empty.finish(), StateHasher::new().finish());
        let defs = minimal(2, BEHAVIOR_COMBAT);
        let view = JassWorldView {
            idle: vec![1],
            enemies: vec![2],
            ..JassWorldView::default()
        };
        let (calls, vm) = jass_evaluate_trigger(&defs, 1, &view).unwrap();
        assert_eq!(calls, vec![2]);
        assert_eq!(vm.cursor, 12);
        let action = jass_plan_action(&defs, 2, 1, &view).unwrap();
        assert!(matches!(
            jass_action_to_command(&action),
            Some(GameplayCommandKind::Cast { .. })
        ));
        assert_eq!(
            jass_action_to_command(&JassAction {
                behavior: 99,
                ..action
            }),
            None
        );
    }

    #[test]
    fn unknown_codes_and_missing_targets_are_explicit_rejections() {
        let defs = minimal(2, BEHAVIOR_COMBAT);
        let empty_view = JassWorldView::default();
        assert_eq!(
            jass_event_matches(99, &empty_view),
            Err(JassRejection::UnknownEvent(99))
        );
        assert_eq!(
            jass_condition_matches(99, 0, 0, &empty_view),
            Err(JassRejection::UnknownCondition(99))
        );
        assert_eq!(
            jass_plan_action(&defs, 2, 1, &empty_view),
            Err(JassRejection::NoTarget)
        );
        assert_eq!(
            jass_plan_action(&defs, 99, 1, &empty_view),
            Err(JassRejection::NativeNotRegistered(99))
        );
        let mut broken = minimal(2, 77);
        broken.natives.insert(2, JassNative::new(77, 3, 5));
        assert_eq!(
            jass_plan_action(&broken, 2, 1, &empty_view),
            Err(JassRejection::UnknownBehavior(77))
        );
    }

    #[test]
    fn task_ledger_is_stable_and_idempotent() {
        let mut tasks = BTreeMap::new();
        jass_record_decision(&mut tasks, 9, 12, 1);
        jass_record_decision(&mut tasks, 3, 13, 2);
        assert_eq!(jass_consumed_orders(&tasks), vec![3, 9]);
        assert_eq!(jass_cursor(&tasks), 13);
        assert_eq!(jass_sequence(&tasks), 3);
        let view = jass_vm_view(&minimal(2, BEHAVIOR_COMBAT), &tasks);
        assert_eq!(view.identity, 7);
        assert_eq!(view.consumed_orders, vec![3, 9]);
    }
}
