//! 帧边界命令编排。
//!
//! 客户端只按 relay 的权威帧命令集推进；乱序到达先按帧号缓存，再按
//! `(execute_frame, player_id, sequence)` 稳定排序后**依序**提交，
//! 使本地分配的 `Command.arrival` 在每个客户端一致（ADR 0002）。
//! relay 侧在收齐或超时后关闭帧，未提交玩家视为空输入，不无限等待。
//!
//! [`FrameScheduler`] 承接 `GameTurnManager` / `QueuedMessage` 的「按帧 /
//! turn 排队、本地追到才放行」语义：只按连续整数帧号放行、已取出的帧
//! 去重不重放，放行由 [`crate::session::ClientSession::pop_ready`] 交给
//! 唯一推进接缝 `apply_frame`；不引入 delta、墙钟、渲染帧率或浮点数值，
//! 逻辑 tick 驱动重传仍由 [`crate::reliable`] 承担。
//!
//! 自 `PROTOCOL_VERSION = 3` 起一帧同时含普通 `Command` 与玩法
//! `GameplayCommand`：两类命令是两条独立队列、各自独立 `arrival`，
//! 由统一归并视图 [`FrameInput`] 按 `(execute_frame, player_id,
//! sequence, type_tag)` 稳定排序（固定 `type_tag`：`Simulation=0` /
//! `Gameplay=1`），在**恰好一次**无参 `RtsMatch::step()` 之前全部提交。
//! 统一键只用于规范化归并顺序，不改变各类队列内部 `arrival` 语义。
//!
//! `PROTOCOL_VERSION = 4` 在玩法线格式 oneof 追加 `ReviveHero` /
//! `CancelRevive` 两个变体，`PROTOCOL_VERSION = 5` 再只追加
//! `UpgradeTownHall` 一个变体，`PROTOCOL_VERSION = 6` 再只追加
//! `SeedCreepCamp` 一个系统级变体（tag 36）；`PROTOCOL_VERSION = 7`
//! 再只追加 9 个 P8.5d 物品 / 商店 / 回城变体（tag 37–45）；帧编排、
//! 稳定排序键、依序提交与「恰好一次 `step()`」推进点一律不变，新增命令
//! 种类不造成双推进、不绕过同源校验（ADR 0005 §3）。
//! `PROTOCOL_VERSION = 9`（P11）只在玩法 oneof 追加 5 个施法命令变体
//! （tag 59–63），帧编排、稳定排序键、依序提交与「恰好一次 `step()`」
//! 推进点仍一律不变，新命令同样不造成双推进、不绕过同源校验。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{Command, CommandError, GameplayCommand, GameplayCommandError, RtsMatch};

use crate::error::NetError;
use crate::packet::FrameCommands;

/// 缺失输入的默认等待上限（逻辑 tick）。
pub const DEFAULT_INPUT_TIMEOUT_FRAMES: u64 = 2;

/// 统一稳定键中普通模拟命令的固定判别值（平台无关常量）。
pub const TYPE_TAG_SIMULATION: u8 = 0;
/// 统一稳定键中玩法命令的固定判别值（平台无关常量）。
pub const TYPE_TAG_GAMEPLAY: u8 = 1;

/// 一帧内两类命令的统一归并视图。
///
/// 仅用于规范化归并顺序：`type_tag` 是固定常量，作为 `(execute_frame,
/// player_id, sequence)` 完全相同两条命令的确定性 tiebreaker，避免依赖
/// 不确定遍历（如 `HashMap`）。两类命令仍分别经 `submit_command` /
/// `submit_gameplay_command` 提交到各自独立队列，互不共享 `arrival`。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameInput<'a> {
    /// 普通模拟命令（`Simulation`，`type_tag = 0`）。
    Simulation(&'a Command),
    /// 玩法命令（`Gameplay`，`type_tag = 1`）。
    Gameplay(&'a GameplayCommand),
}

impl FrameInput<'_> {
    /// 固定类型判别值；不依赖哈希或运行期值。
    pub const fn type_tag(&self) -> u8 {
        match self {
            FrameInput::Simulation(_) => TYPE_TAG_SIMULATION,
            FrameInput::Gameplay(_) => TYPE_TAG_GAMEPLAY,
        }
    }

    /// 统一稳定键 `(execute_frame, player_id, sequence, type_tag)`。
    pub fn stable_key(&self) -> (u64, u8, u32, u8) {
        match *self {
            FrameInput::Simulation(command) => (
                command.execute_frame.value(),
                command.player_id,
                command.sequence,
                TYPE_TAG_SIMULATION,
            ),
            FrameInput::Gameplay(command) => (
                command.execute_frame.value(),
                command.player_id,
                command.sequence,
                TYPE_TAG_GAMEPLAY,
            ),
        }
    }
}

/// 按稳定键排序普通命令；`arrival` 不参与（由本地依序提交时分配）。
/// 该排序键语义保持原样（`ExecuteFrame → PlayerId → Sequence`）。
pub fn stabilize(commands: &mut [Command]) {
    commands.sort_by_key(|command| {
        (
            command.execute_frame.value(),
            command.player_id,
            command.sequence,
        )
    });
}

/// 按与普通命令相同的稳定键排序玩法命令；玩法队列 `arrival` 独立、
/// 不参与排序键。
pub fn stabilize_gameplay(gameplay: &mut [GameplayCommand]) {
    gameplay.sort_by_key(|command| {
        (
            command.execute_frame.value(),
            command.player_id,
            command.sequence,
        )
    });
}

/// 按 `(execute_frame, player_id, sequence, type_tag)` 稳定排序两类命令的归并视图。
/// `sort_by_key` 是稳定排序，相同键保持输入相对顺序，归并序列可复现。
pub fn stabilize_frame_inputs(inputs: &mut [FrameInput<'_>]) {
    inputs.sort_by_key(FrameInput::stable_key);
}

/// 把一帧的两类命令应用到对局：统一稳定键归并 → 依序全部提交 →
/// **恰好一次**无参 `sim.step()` → 返回 `compute_state_hash()`。
///
/// 普通命令经 `submit_command`、玩法命令经 `submit_gameplay_command`
/// （内部走 `validate_gameplay_command`，与玩家 / AI 同源校验）提交；
/// 任一提交失败显式返回 `NetError`，不跳过、不静默降级、不额外推进。
pub fn apply_frame(
    sim: &mut RtsMatch,
    commands: &[Command],
    gameplay: &[GameplayCommand],
) -> Result<u64, NetError> {
    let mut inputs: Vec<FrameInput<'_>> = commands
        .iter()
        .map(FrameInput::Simulation)
        .chain(gameplay.iter().map(FrameInput::Gameplay))
        .collect();
    stabilize_frame_inputs(&mut inputs);

    for input in inputs {
        match input {
            FrameInput::Simulation(command) => {
                if let Err(error) = sim.submit_command(*command) {
                    let current = sim.read_view().tick;
                    if matches!(error, CommandError::FrameInPast) {
                        return Err(NetError::FrameInPast {
                            frame: command.execute_frame.value(),
                            current,
                        });
                    }
                    return Err(NetError::Session(format!(
                        "command rejected: error={error:?} frame={} player={}",
                        command.execute_frame.value(),
                        command.player_id
                    )));
                }
            }
            FrameInput::Gameplay(command) => {
                if let Err(error) = sim.submit_gameplay_command(*command) {
                    let current = sim.read_view().tick;
                    if matches!(error, GameplayCommandError::FrameInPast) {
                        return Err(NetError::FrameInPast {
                            frame: command.execute_frame.value(),
                            current,
                        });
                    }
                    return Err(NetError::Session(format!(
                        "gameplay command rejected: error={error:?} frame={} player={}",
                        command.execute_frame.value(),
                        command.player_id
                    )));
                }
            }
        }
    }
    sim.step();
    Ok(sim.compute_state_hash())
}

/// 客户端侧的帧调度结果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FrameStep {
    /// 本帧命令已就绪（两类命令均已稳定排序）。
    Ready {
        frame: u64,
        commands: Vec<Command>,
        gameplay: Vec<GameplayCommand>,
    },
    /// 仍缺该帧输入；`waited` 为累计等待 tick。
    Waiting { frame: u64, waited: u64 },
}

/// 客户端帧调度器：按帧号排序、去重，避免重放重复执行。
/// 承接按帧 / turn 排队、本地追到才放行的语义，放行源只有整数帧号。
pub struct FrameScheduler {
    next_frame: u64,
    buffered: BTreeMap<u64, FrameCommands>,
    /// 已取出待应用 / 已成功应用的帧（重放不重复执行）。
    taken: BTreeMap<u64, FrameCommands>,
    /// 下一个允许 `commit_applied` 的帧号；重放 / 乱序确认据此拒绝。
    next_expected_commit_frame: u64,
    waited: u64,
    pub timeout_frames: u64,
}

impl FrameScheduler {
    pub fn new(start_frame: u64, timeout_frames: u64) -> Self {
        Self {
            next_frame: start_frame,
            buffered: BTreeMap::new(),
            taken: BTreeMap::new(),
            next_expected_commit_frame: start_frame,
            waited: 0,
            timeout_frames: timeout_frames.max(1),
        }
    }

    pub fn next_frame(&self) -> u64 {
        self.next_frame
    }

    /// 已缓存但尚未取出的帧号（升序只读诊断）；不推进任何游标。
    pub fn buffered_frames(&self) -> Vec<u64> {
        self.buffered.keys().copied().collect()
    }

    /// 把下一帧基准前移到 `frame`（中途加入 / relay 已推进时对齐）。
    /// 只前进不后退，避免重放已应用帧。
    pub fn rebase(&mut self, frame: u64) {
        if frame > self.next_frame {
            // 普通入口的中途加入对齐：只有在途应用帧为空时才同步应用游标；
            // 有未成功应用帧时保留游标，避免把失败帧静默跳过。
            if self.taken.is_empty() {
                self.next_expected_commit_frame = frame;
            }
            self.next_frame = frame;
            self.buffered.retain(|candidate, _| *candidate >= frame);
            self.waited = 0;
        }
    }

    /// 缓存来自 relay 的权威帧命令集；两类命令分别稳定排序，
    /// 到达顺序不决定执行顺序。已应用过的帧直接忽略（重放不重复执行）。
    pub fn offer(&mut self, frames: impl IntoIterator<Item = FrameCommands>) {
        for mut frame in frames {
            if self.taken.contains_key(&frame.frame) || frame.frame < self.next_frame {
                continue;
            }
            stabilize(&mut frame.commands);
            stabilize_gameplay(&mut frame.gameplay);
            self.buffered.insert(frame.frame, frame);
        }
    }

    /// 取出下一帧权威命令集（只推进调度游标，不累计等待、不确认应用）；
    /// 供网络收包路径使用。取出后仍可从 [`Self::taken_frame`] 安全重试。
    /// 只在 `buffered` 命中连续整数帧号 `next_frame` 时放行，缺帧不跳号、
    /// 不按到达顺序、不读墙钟或 delta。
    pub fn take_ready(&mut self) -> Option<FrameCommands> {
        let mut frame = self.buffered.remove(&self.next_frame)?;
        let ready_frame = self.next_frame;
        self.next_frame += 1;
        self.waited = 0;
        frame.frame = ready_frame;
        self.taken.insert(ready_frame, frame.clone());
        Some(frame)
    }

    /// 首个已取出但尚未成功应用的帧；没有在途应用帧时返回 `None`。
    /// 普通入口 rebase 跳过的空洞不当作未提交帧。
    pub fn next_applied_frame(&self) -> Option<u64> {
        self.taken.keys().next().copied()
    }

    /// 已取出但尚未成功应用的冻结帧批（按帧号保留，供安全重试）。
    pub fn taken_frame(&self, frame: u64) -> Option<FrameCommands> {
        self.taken.get(&frame).cloned()
    }

    /// 只在 `apply_frame` 成功后追加已应用命令记录并推进应用游标。
    /// 重复确认 / 乱序确认显式失败，不以 ACK、入队或 pop 成功冒充应用。
    pub fn commit_applied(&mut self, frame: u64) -> Result<(), NetError> {
        if self.next_expected_commit_frame != frame || self.taken.remove(&frame).is_none() {
            return Err(NetError::Session(format!(
                "invalid apply commit: frame={frame} next_applied={:?} expected_commit={} scheduled={}",
                self.next_applied_frame(),
                self.next_expected_commit_frame,
                self.next_frame
            )));
        }
        self.next_expected_commit_frame = frame.saturating_add(1);
        if self.taken.is_empty() {
            // rebase 跳过的空洞不是待提交帧，游标对齐到调度基准。
            self.next_expected_commit_frame = self.next_frame;
        }
        Ok(())
    }

    /// 累计一次缺帧等待（由确定性逻辑 tick 驱动，不读墙钟）。
    pub fn note_wait(&mut self) {
        self.waited += 1;
    }

    /// 尝试取帧；缺失则累计等待。
    pub fn poll(&mut self) -> FrameStep {
        if let Some(FrameCommands {
            frame,
            commands,
            gameplay,
        }) = self.take_ready()
        {
            return FrameStep::Ready {
                frame,
                commands,
                gameplay,
            };
        }
        self.note_wait();
        FrameStep::Waiting {
            frame: self.next_frame,
            waited: self.waited,
        }
    }

    pub fn has_timed_out(&self) -> bool {
        self.waited >= self.timeout_frames
    }
}

/// 单玩家本帧提交的两类命令（装配器内部缓存）。
#[derive(Clone, Debug, Default)]
struct PlayerInput {
    commands: Vec<Command>,
    gameplay: Vec<GameplayCommand>,
}

/// relay 侧的帧装配器：收集各玩家输入，收齐或超时后产出该帧权威命令集。
pub struct FrameAssembler {
    frame: u64,
    inputs: BTreeMap<u8, PlayerInput>,
    expected_players: BTreeSet<u8>,
    waited: u64,
    pub timeout_ticks: u64,
}

impl FrameAssembler {
    pub fn new(start_frame: u64, expected_players: &[u8], timeout_ticks: u64) -> Self {
        Self {
            frame: start_frame,
            inputs: BTreeMap::new(),
            expected_players: expected_players.iter().copied().collect(),
            waited: 0,
            timeout_ticks: timeout_ticks.max(1),
        }
    }

    pub fn current_frame(&self) -> u64 {
        self.frame
    }

    /// 记录某玩家本帧提交的两类命令（同一玩家重复提交会覆盖，取最后一次）。
    pub fn submit(&mut self, player: u8, commands: Vec<Command>, gameplay: Vec<GameplayCommand>) {
        self.inputs
            .insert(player, PlayerInput { commands, gameplay });
    }

    /// 推进一个逻辑 tick；收齐全部玩家或超时则关闭并产出该帧。
    /// 两类命令分别按稳定键排序，使各队列的 `arrival` 在两端一致。
    pub fn tick(&mut self) -> Option<FrameCommands> {
        let complete = self
            .expected_players
            .iter()
            .all(|player| self.inputs.contains_key(player));
        self.waited += 1;
        if !complete && self.waited < self.timeout_ticks {
            return None;
        }
        let mut commands = Vec::new();
        let mut gameplay = Vec::new();
        for (_, mut input) in std::mem::take(&mut self.inputs) {
            commands.append(&mut input.commands);
            gameplay.append(&mut input.gameplay);
        }
        stabilize(&mut commands);
        stabilize_gameplay(&mut gameplay);
        let produced = FrameCommands {
            frame: self.frame,
            commands,
            gameplay,
        };
        self.frame += 1;
        self.waited = 0;
        Some(produced)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3_core::{
        CommandKind, EntityId, Frame, GameplayCommandKind, MatchConfig, SimFixed, StaticWorld,
    };

    fn command(frame: u64, player: u8, sequence: u32) -> Command {
        Command::new(Frame::new(frame), player, sequence, CommandKind::Noop)
    }

    fn gameplay(frame: u64, player: u8, sequence: u32) -> GameplayCommand {
        GameplayCommand::new(
            Frame::new(frame),
            player,
            sequence,
            GameplayCommandKind::SetAi { enabled: false },
        )
    }

    fn frame_commands(frame: u64, commands: Vec<Command>) -> FrameCommands {
        FrameCommands {
            frame,
            commands,
            gameplay: vec![],
        }
    }

    fn new_match() -> RtsMatch {
        RtsMatch::create_with_world(
            MatchConfig::default(),
            StaticWorld::open_world(8, 8, SimFixed::from_int(4).unwrap()),
        )
    }

    #[test]
    fn stabilize_uses_frame_player_sequence_key() {
        let mut commands = vec![
            command(2, 1, 9),
            command(1, 3, 1),
            command(1, 1, 5),
            command(1, 1, 2),
        ];
        stabilize(&mut commands);
        let keys: Vec<_> = commands
            .iter()
            .map(|c| (c.execute_frame.value(), c.player_id, c.sequence))
            .collect();
        assert_eq!(keys, vec![(1, 1, 2), (1, 1, 5), (1, 3, 1), (2, 1, 9)]);
    }

    #[test]
    fn stabilize_gameplay_uses_the_same_stable_key() {
        let mut gameplay_cmds = vec![
            gameplay(2, 1, 9),
            gameplay(1, 3, 1),
            gameplay(1, 1, 5),
            gameplay(1, 1, 2),
        ];
        stabilize_gameplay(&mut gameplay_cmds);
        let keys: Vec<_> = gameplay_cmds
            .iter()
            .map(|g| (g.execute_frame.value(), g.player_id, g.sequence))
            .collect();
        assert_eq!(keys, vec![(1, 1, 2), (1, 1, 5), (1, 3, 1), (2, 1, 9)]);
    }

    #[test]
    fn frame_input_stable_key_uses_fixed_type_tag() {
        assert_eq!(TYPE_TAG_SIMULATION, 0);
        assert_eq!(TYPE_TAG_GAMEPLAY, 1);
        let c = command(1, 1, 1);
        let g = gameplay(1, 1, 1);
        // 同 (frame, player, sequence)：Simulation(0) 必须排在 Gameplay(1) 前。
        let mut inputs = vec![FrameInput::Gameplay(&g), FrameInput::Simulation(&c)];
        stabilize_frame_inputs(&mut inputs);
        assert!(matches!(inputs[0], FrameInput::Simulation(_)));
        assert!(matches!(inputs[1], FrameInput::Gameplay(_)));
        assert_eq!(inputs[0].stable_key(), (1, 1, 1, TYPE_TAG_SIMULATION));
        assert_eq!(inputs[1].stable_key(), (1, 1, 1, TYPE_TAG_GAMEPLAY));
        // 稳定键按 frame 优先，frame 小的永远在前。
        let c0 = command(0, 9, 9);
        let mut mixed = vec![FrameInput::Gameplay(&g), FrameInput::Simulation(&c0)];
        stabilize_frame_inputs(&mut mixed);
        assert_eq!(mixed[0].stable_key().0, 0);
        assert_eq!(mixed[1].stable_key().0, 1);
    }

    #[test]
    fn scheduler_applies_frames_in_order_and_ignores_replays() {
        let mut scheduler = FrameScheduler::new(1, 2);
        // 故意先给帧 2，再给帧 1。
        scheduler.offer([frame_commands(2, vec![command(2, 1, 1)])]);
        assert!(scheduler.take_ready().is_none());
        scheduler.offer([frame_commands(1, vec![command(1, 2, 1)])]);
        assert_eq!(
            scheduler.take_ready(),
            Some(frame_commands(1, vec![command(1, 2, 1)]))
        );
        assert_eq!(
            scheduler.take_ready(),
            Some(frame_commands(2, vec![command(2, 1, 1)]))
        );
        // 重放已应用的帧不会再次产出。
        scheduler.offer([frame_commands(1, vec![command(1, 2, 1)])]);
        assert!(scheduler.take_ready().is_none());
        assert_eq!(scheduler.next_frame(), 3);
    }

    #[test]
    fn rebase_never_skips_an_unapplied_frame() {
        let mut scheduler = FrameScheduler::new(0, 2);
        scheduler.offer([frame_commands(0, vec![command(0, 1, 1)])]);
        assert_eq!(scheduler.take_ready().unwrap().frame, 0);
        // 帧 0 已取出但尚未成功应用：中途加入的 rebase 不得跳过该帧。
        scheduler.rebase(5);
        assert_eq!(scheduler.next_frame(), 5);
        assert_eq!(scheduler.next_applied_frame(), Some(0));
        assert!(matches!(
            scheduler.commit_applied(5),
            Err(NetError::Session(_))
        ));
        scheduler.commit_applied(0).unwrap();
        assert_eq!(scheduler.next_applied_frame(), None);

        // 无在途应用帧时，普通入口的 rebase 可安全对齐两个游标。
        let mut clean = FrameScheduler::new(0, 2);
        clean.rebase(7);
        assert_eq!(clean.next_frame(), 7);
        assert_eq!(clean.next_applied_frame(), None);
    }

    #[test]
    fn scheduler_buffers_both_command_types_and_skips_replays() {
        let mut scheduler = FrameScheduler::new(0, 2);
        let frame = FrameCommands {
            frame: 0,
            commands: vec![command(0, 2, 2), command(0, 1, 1)],
            gameplay: vec![gameplay(0, 2, 8), gameplay(0, 1, 7)],
        };
        scheduler.offer([frame]);
        let ready = scheduler.take_ready().unwrap();
        // 两类命令分别稳定排序，到达顺序不决定执行顺序。
        assert_eq!(ready.commands[0].player_id, 1);
        assert_eq!(ready.gameplay[0].player_id, 1);
        // 重放（含玩法命令）不重复执行。
        scheduler.offer([FrameCommands {
            frame: 0,
            commands: vec![command(0, 1, 1)],
            gameplay: vec![gameplay(0, 1, 7)],
        }]);
        assert!(scheduler.take_ready().is_none(), "replay must not repeat");
    }

    #[test]
    fn missing_input_times_out_deterministically() {
        let mut scheduler = FrameScheduler::new(1, 2);
        assert!(!scheduler.has_timed_out());
        assert!(matches!(
            scheduler.poll(),
            FrameStep::Waiting { waited: 1, .. }
        ));
        assert!(matches!(
            scheduler.poll(),
            FrameStep::Waiting { waited: 2, .. }
        ));
        assert!(scheduler.has_timed_out());
    }

    #[test]
    fn poll_returns_frame_number_with_ready_commands() {
        let mut scheduler = FrameScheduler::new(4, 2);
        scheduler.offer([frame_commands(4, vec![command(4, 1, 1)])]);
        assert_eq!(
            scheduler.poll(),
            FrameStep::Ready {
                frame: 4,
                commands: vec![command(4, 1, 1)],
                gameplay: vec![],
            }
        );
    }

    #[test]
    fn apply_frame_is_deterministic_across_instances() {
        let spawn = Command::new(
            Frame::new(0),
            0,
            1,
            CommandKind::Spawn {
                x: SimFixed::from_raw(65536),
                y: SimFixed::from_raw(65536),
                hp: 100,
                speed: SimFixed::from_raw(196608),
                attack_damage: 10,
                attack_range: SimFixed::from_raw(655360),
                unit_def: 0,
                facing: 0,
            },
        );
        // 乱序到达的两类命令。
        let commands = vec![command(2, 1, 5), spawn, command(1, 0, 3)];
        let gameplay_cmds = vec![gameplay(2, 1, 6), gameplay(1, 0, 4)];
        let mut a = new_match();
        let mut b = new_match();
        let hash_a = apply_frame(&mut a, &commands, &gameplay_cmds).unwrap();
        let hash_b = apply_frame(&mut b, &commands, &gameplay_cmds).unwrap();
        assert_eq!(hash_a, hash_b);
        assert_eq!(a.read_view(), b.read_view());
        assert_eq!(a.first_difference(&b), None);
    }

    #[test]
    fn apply_frame_submits_both_types_before_exactly_one_step() {
        let mut sim = new_match();
        let before = sim.read_view().tick;
        let commands = vec![command(0, 1, 1)];
        let gameplay_cmds = vec![gameplay(0, 1, 2)];
        let hash = apply_frame(&mut sim, &commands, &gameplay_cmds).unwrap();
        assert_eq!(sim.read_view().tick, before + 1, "exactly one step");
        assert_eq!(hash, sim.compute_state_hash());
        // 与只含普通命令的基线哈希不同，证明玩法命令确实进入权威提交路径。
        let mut baseline = new_match();
        let baseline_hash = apply_frame(&mut baseline, &commands, &[]).unwrap();
        assert_ne!(hash, baseline_hash, "gameplay commands must be submitted");
    }

    #[test]
    fn apply_frame_rejects_gameplay_frame_in_past() {
        let mut sim = new_match();
        sim.step();
        let current = sim.read_view().tick;
        let past = vec![gameplay(0, 1, 1)];
        assert!(matches!(
            apply_frame(&mut sim, &[], &past),
            Err(NetError::FrameInPast { .. })
        ));
        assert_eq!(sim.read_view().tick, current, "rejection must not step");
    }

    #[test]
    fn apply_frame_rejects_gameplay_invalid_entity() {
        let mut sim = new_match();
        let before = sim.read_view().tick;
        let invalid = GameplayCommand::new(
            Frame::new(0),
            1,
            1,
            GameplayCommandKind::Gather {
                unit: EntityId::NONE,
                mine: EntityId::NONE,
            },
        );
        assert!(matches!(
            apply_frame(&mut sim, &[], &[invalid]),
            Err(NetError::Session(_))
        ));
        assert_eq!(sim.read_view().tick, before, "rejection must not step");
    }

    #[test]
    fn assembler_closes_frame_on_timeout_with_missing_player() {
        let mut assembler = FrameAssembler::new(0, &[1, 2], 2);
        assembler.submit(1, vec![command(0, 1, 1)], vec![]);
        assert!(assembler.tick().is_none());
        // 玩家 2 始终没提交；超时后按空输入关闭帧 0。
        let produced = assembler.tick().unwrap();
        assert_eq!(produced.frame, 0);
        assert_eq!(produced.commands.len(), 1);
        assert!(produced.gameplay.is_empty());
        assert_eq!(assembler.current_frame(), 1);
    }

    #[test]
    fn assembler_closes_immediately_when_all_players_submitted() {
        let mut assembler = FrameAssembler::new(5, &[1, 2], 10);
        assembler.submit(2, vec![command(5, 2, 1)], vec![]);
        assembler.submit(1, vec![command(5, 1, 1)], vec![]);
        let produced = assembler.tick().unwrap();
        assert_eq!(produced.frame, 5);
        // 稳定排序：player 1 在前。
        assert_eq!(produced.commands[0].player_id, 1);
        assert_eq!(assembler.current_frame(), 6);
    }

    #[test]
    fn assembler_merges_both_command_types_in_stable_order() {
        let mut assembler = FrameAssembler::new(5, &[1, 2], 10);
        assembler.submit(
            2,
            vec![command(5, 2, 1)],
            vec![gameplay(5, 2, 2), gameplay(5, 2, 0)],
        );
        assembler.submit(1, vec![command(5, 1, 1)], vec![gameplay(5, 1, 3)]);
        let produced = assembler.tick().unwrap();
        assert_eq!(produced.commands.len(), 2);
        assert_eq!(produced.gameplay.len(), 3);
        // 两类命令各自按 (execute_frame, player_id, sequence) 稳定排序。
        let gameplay_keys: Vec<_> = produced
            .gameplay
            .iter()
            .map(|g| (g.player_id, g.sequence))
            .collect();
        assert_eq!(gameplay_keys, vec![(1, 3), (2, 0), (2, 2)]);
        assert_eq!(assembler.current_frame(), 6);
    }

    /// 缺陷态反例：以跳帧模拟 delta / 墙钟驱动排队，破坏连续整数帧序列。
    fn delta_driven_release(frames: &[u64]) -> Vec<u64> {
        frames.iter().copied().filter(|&frame| frame != 1).collect()
    }

    fn consecutive_sequence(start: u64, count: u64) -> Vec<u64> {
        (start..start + count).collect()
    }

    /// 1.5 / 客户端排队语义：只按连续整数帧放行、重放不重复执行，
    /// 判据能检出「引入 delta / 墙钟跳帧」的缺陷态（元断言防恒真）。
    #[test]
    fn scheduler_releases_only_consecutive_integer_frames_without_delta() {
        let mut scheduler = FrameScheduler::new(0, 2);
        // 乱序到达：先给帧 3 / 2 / 1，帧 0 缺失时不得放行。
        scheduler.offer([frame_commands(3, vec![command(3, 1, 1)])]);
        scheduler.offer([frame_commands(2, vec![command(2, 1, 1)])]);
        scheduler.offer([frame_commands(1, vec![command(1, 1, 1)])]);
        assert_eq!(scheduler.buffered_frames(), vec![1, 2, 3]);
        assert!(scheduler.take_ready().is_none(), "gap must not advance");
        assert_eq!(scheduler.next_frame(), 0);

        scheduler.offer([frame_commands(0, vec![command(0, 1, 1)])]);
        let mut released = Vec::new();
        while let Some(frame) = scheduler.take_ready() {
            released.push(frame.frame);
        }
        assert_eq!(released, consecutive_sequence(0, 4));
        assert_eq!(scheduler.next_frame(), 4);
        // 重放已取出帧不重复执行。
        scheduler.offer([frame_commands(2, vec![command(2, 1, 1)])]);
        assert!(scheduler.take_ready().is_none(), "replay must not repeat");

        // 元断言：delta / 墙钟式跳帧反例必须被连续帧判据检出。
        let degenerate = delta_driven_release(&released);
        assert_ne!(degenerate, released, "criterion must detect delta skip");
        assert_eq!(degenerate, vec![0, 2, 3]);
        assert_eq!(released, consecutive_sequence(0, 4));
    }

    /// 1.3 / 命令排序不被服务器到达顺序覆盖：稳定键与元断言反例。
    #[test]
    fn arrival_order_does_not_override_stable_command_order() {
        let mut commands = vec![command(1, 2, 1), command(1, 1, 9), command(1, 1, 2)];
        let arrival_order = commands.clone();
        stabilize(&mut commands);
        let keys: Vec<_> = commands
            .iter()
            .map(|c| (c.execute_frame.value(), c.player_id, c.sequence))
            .collect();
        assert_eq!(keys, vec![(1, 1, 2), (1, 1, 9), (1, 2, 1)]);
        // 缺陷态反例：按到达顺序覆盖稳定排序键。
        let overridden: Vec<_> = commands.iter().rev().cloned().collect();
        let overridden_keys: Vec<_> = overridden
            .iter()
            .map(|c| (c.execute_frame.value(), c.player_id, c.sequence))
            .collect();
        assert_ne!(
            overridden_keys, keys,
            "criterion must detect arrival override"
        );
        assert_ne!(arrival_order, commands);
    }
}
