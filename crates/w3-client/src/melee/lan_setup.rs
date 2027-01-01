//! 联机开局冻结命令夹具（P25 / v19，design D2 / D3 / p26 D1）。
//!
//! 从 `w3_app::inject_map_with_definitions` 的 [`Injection`] 取出摆放 `Spawn`
//! 命令，经 `SeatPlan` 只重映射确认为可玩槽的预放，与由两条合法 `sloc`
//! 原始槽升序派生出的双方开局主城 / 农民组成「开局一次性上行、带固定
//! `ExecuteFrame` / `PlayerId` / `Sequence`」的冻结帧 0 批。全部经
//! [`ClientSession::submit_input`] 上行同一 `CommandBatch`，由
//! `w3_net::apply_frame` 作为各端唯一模拟推进点执行。
//!
//! p26 起静态摆放改由冻结登记段在 `RtsMatch` 创建时各端本地派生，注入器在
//! 登记段非空时已清空 `injection.spawn_commands`，帧 0 批因此只剩开局实体
//! 与可玩预放；本装配层 MUST NOT 再为静态摆放产出 `Spawn`、本地静默注入
//! 或出现第二份命令来源（R12.2 / R12.4 / ADR 0005 §4）。
//!
//! 玩法段按 `MeleeConfig::ai_targets()` 的稳定席位序给每个 AI 目标发
//! 一条 `SetAi{enabled:true}`：真人对 AI（`human_count=1`）恰一条目标席（2）、
//! 零真人双 AI（`human_count=0`）恰两条（1 / 2）、双真人玩法段为空。
//! MUST NOT 本地静默 `submit_command` /
//! `submit_gameplay_command`、MUST NOT 把 `AiScript` 外部决策注入联机帧流、
//! MUST NOT 混入常规操作（R12.2 / R12.7 / ADR 0005 §4）。全部为装配层只读
//! 数据，不进权威状态 / 状态哈希 / 快照。
//!
//! 并列入口 `from_melee` 按 Melee 模式装配；旧入口 `from_injection` 与
//! `gameplay_is_only_set_ai()` 判据不变（p23 A 组夹具）。

use std::collections::BTreeSet;

use w3_app::Injection;
use w3_content::ParsedMap;
use w3_core::{Command, Frame, FrozenDefinitions, GameplayCommand, GameplayCommandKind};
use w3_net::{ClientSession, NetError, Transport};

use super::defs::Race;
use super::lan_seats::SeatPlan;
use super::lan_start::{
    melee_start_commands, melee_start_commands_with_races, validate_opening_placements,
};

/// AI 席位启用 `run_ai` 的序列；避开真实摆放 Spawn 的 `Sequence=index+1`。
pub(super) const SET_AI_SEQUENCE: u32 = 100_000;

/// 按稳定席位序给第 `index` 个 AI 目标派生 `Sequence`。
///
/// 单目标（1 真人）仍是 `SET_AI_SEQUENCE`，与既有形态逐字节不变；
/// 零真人双 AI 依次递增，保证两条 `SetAi` 的稳定排序键不冲突。
pub(super) fn set_ai_sequence(index: usize) -> u32 {
    SET_AI_SEQUENCE.saturating_add(index as u32)
}

/// 联机开局冻结命令夹具（两类命令同属一个上行 `CommandBatch`）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanOpening {
    /// 真实摆放 `Spawn` 命令（`Frame::new(0)`、稳定 `Sequence`）。
    pub commands: Vec<Command>,
    /// 开局玩法命令：每个 AI 目标恰有一条 `SetAi{enabled:true}`，双真人为空。
    pub gameplay: Vec<GameplayCommand>,
    /// 上行输入帧号；与 Spawn 命令的冻结帧号一致。
    pub frame: u64,
}

impl LanOpening {
    /// 从注入结果装配开局夹具；`ai_player` 是 AI 席位 PlayerId。
    ///
    /// `frame` MUST 与 `injection.spawn_commands` 的冻结帧号一致
    /// （`inject.rs:1276` 为 `Frame::new(0)`），否则 `apply_frame` 会按
    /// `FrameInPast` 显式拒绝、不静默丢弃。p23 A 组夹具入口保持不变。
    pub fn from_injection(injection: &Injection, ai_player: u8, frame: u64) -> Self {
        let gameplay = vec![GameplayCommand::new(
            Frame::new(frame),
            ai_player,
            SET_AI_SEQUENCE,
            GameplayCommandKind::SetAi { enabled: true },
        )];
        Self {
            commands: injection.spawn_commands.clone(),
            gameplay,
            frame,
        }
    }

    /// 按 Melee 模式装配帧 0 批（P25 / D2 / D3 生产入口）。
    ///
    /// `parsed` 与 `defs` 是两端同源的冻结输入；`ai_target` 只取自
    /// `MeleeConfig::ai_target()`，即真人对 AI 时唯一 AI 目标席（2），双真人
    /// 为 `None`。`sloc` 只作元数据，只有确认为可玩槽的预放重映射，中立保留
    /// 原归属；`Sequence` 撞既有段 / 冻结帧号不一致 / 摆放批校验失败 MUST
    /// 显式返回英文 `key=value` 错误，不静默降级。`inject_map` 已在冻结边界
    /// 投影到玩法世界尺度，装配层只校验不再二次投影（ADR 0004 §1，见
    /// `lan_start.rs`）。
    pub fn from_melee(
        injection: &Injection,
        parsed: &ParsedMap,
        defs: &FrozenDefinitions,
        ai_target: Option<u8>,
        frame: u64,
    ) -> Result<Self, String> {
        // 既有入口保持默认人族开局键，逐字节不变（p23 / p26 回归基线）。
        let commands = melee_start_commands(parsed, defs)?;
        let targets = ai_target.into_iter().collect::<Vec<u8>>();
        Self::from_start_commands(injection, parsed, defs, &targets, frame, commands)
    }

    /// 按房间权威槽位的席 1 / 席 2 选族装配帧 0 批（v19 之后的按族入口）。
    ///
    /// `races` / `handicaps` 按席位序给出，两端由同一份房间槽位快照派生，
    /// 故帧 0 批与 Ready 摘要同源；只换 `unit_def` 与开局 `Spawn` 的权威
    /// 血量初值，坐标 / 序号 / 数量 / 玩法段全部复用 `from_start_commands`
    /// 的同一装配口径（ADR 0005 §4 / ADR 0002）。
    pub fn from_melee_with_races(
        injection: &Injection,
        parsed: &ParsedMap,
        defs: &FrozenDefinitions,
        ai_target: Option<u8>,
        frame: u64,
        races: &[Race; 2],
        handicaps: &[u8; 2],
    ) -> Result<Self, String> {
        let commands = melee_start_commands_with_races(parsed, defs, races, handicaps)?;
        let targets = ai_target.into_iter().collect::<Vec<u8>>();
        Self::from_start_commands(injection, parsed, defs, &targets, frame, commands)
    }

    /// 两类开局命令的唯一装配体；`commands` 由调用方按同一冻结口径给出。
    pub(super) fn from_start_commands(
        injection: &Injection,
        parsed: &ParsedMap,
        defs: &FrozenDefinitions,
        ai_targets: &[u8],
        frame: u64,
        start_commands: Vec<Command>,
    ) -> Result<Self, String> {
        // 登记段非空即代表内核已在创建路径派生静态摆放；此时注入器的摆放
        // 命令必须为空，否则出现「派生 + Spawn」双份创建来源，显式拒绝。
        let registered = defs.static_placements().len();
        if registered != 0 && !injection.spawn_commands.is_empty() {
            return Err(format!(
                "lan_setup: reason=derived_placements_duplicate_spawn_source registered={registered} spawns={}",
                injection.spawn_commands.len()
            ));
        }
        let plan = SeatPlan::from_map(parsed, defs)
            .map_err(|error| format!("lan_setup: reason=seat_plan_failed detail={error}"))?;
        let real_placements = plan.remap_spawns(&injection.spawn_commands, parsed)?;
        // 注入摆放批已在冻结边界投影到玩法世界尺度；只校验口径、不再
        // 二次投影，保证真实摆放与新增开局单位同处静态世界空间。
        let mut commands = validate_opening_placements(&real_placements)?;
        commands.extend(start_commands);
        // 冻结角色表的稳定席位序：每个 AI 目标一条 `SetAi`，帧号恒为开局帧，
        // `Sequence` 按序递增。AI 决策仍由各端 `run_ai` 重算，MUST NOT
        // 作为命令混进本批（R12.7 / ADR 0005 §4）。
        let gameplay = ai_targets
            .iter()
            .enumerate()
            .map(|(index, &target)| {
                GameplayCommand::new(
                    Frame::new(frame),
                    target,
                    set_ai_sequence(index),
                    GameplayCommandKind::SetAi { enabled: true },
                )
            })
            .collect::<Vec<_>>();
        let mut seen = BTreeSet::new();
        for command in commands.iter() {
            if command.execute_frame.value() != frame {
                return Err(format!(
                    "lan_setup: reason=opening_frame_mismatch command_frame={} frame={frame}",
                    command.execute_frame.value()
                ));
            }
            if !seen.insert((command.player_id, command.sequence)) {
                return Err(format!(
                    "lan_setup: reason=sequence_collision player={} sequence={}",
                    command.player_id, command.sequence
                ));
            }
        }
        for command in &gameplay {
            if !seen.insert((command.player_id, command.sequence)) {
                return Err(format!(
                    "lan_setup: reason=gameplay_sequence_collision player={} sequence={}",
                    command.player_id, command.sequence
                ));
            }
        }
        Ok(Self {
            commands,
            gameplay,
            frame,
        })
    }

    /// 并列兼容入口：等价于 `from_melee(..., Some(ai_player), frame)`。
    ///
    /// 保留 p23 A 组装配回归的调用签名，仍由 `uplink()` 经同一个
    /// `submit_input` 上行（R12.2 / R12.7 / ADR 0005 §4）。
    pub fn from_injection_with_melee_start(
        injection: &Injection,
        parsed: &ParsedMap,
        defs: &FrozenDefinitions,
        ai_player: u8,
        frame: u64,
    ) -> Result<Self, String> {
        Self::from_melee(injection, parsed, defs, Some(ai_player), frame)
    }

    /// 经 `submit_input` 一次性上行同一 `CommandBatch`（唯一合法注入路径）。
    pub fn uplink<T: Transport>(&self, session: &mut ClientSession<T>) -> Result<(), NetError> {
        session.submit_input(self.frame, &self.commands, &self.gameplay)
    }

    /// p23 判据：开局玩法命令只有 `SetAi{enabled:true}`，无任何 `AiScript`
    /// 风格的训练 / 施法 / 研发 / 离席决策命令（R12.7 / 被否台账 R1 / R2）。
    pub fn gameplay_is_only_set_ai(&self) -> bool {
        self.gameplay.len() == 1
            && matches!(
                self.gameplay[0].kind,
                GameplayCommandKind::SetAi { enabled: true }
            )
    }

    /// 判据：玩法段与 `MeleeConfig::ai_target()` 逐项一致。
    ///
    /// 真人对 AI 恰有一条以目标席为外层 `player_id` 的 `SetAi{enabled:true}`；
    /// 双真人无任何开局玩法命令（R12.7 / D5）。
    /// 多 AI 目标另见 [`LanOpening::gameplay_matches_ai_targets`]。
    pub fn gameplay_matches_ai_target(&self, ai_target: Option<u8>, frame: u64) -> bool {
        match ai_target {
            None => self.gameplay.is_empty(),
            Some(target) => {
                self.gameplay.len() == 1
                    && self.gameplay[0].player_id == target
                    && self.gameplay[0].execute_frame == Frame::new(frame)
                    && self.gameplay[0].sequence == SET_AI_SEQUENCE
                    && matches!(
                        self.gameplay[0].kind,
                        GameplayCommandKind::SetAi { enabled: true }
                    )
            }
        }
    }

    /// 判据：玩法段与 `MeleeConfig::ai_targets()` 的稳定席位序逐项一致。
    ///
    /// 每个 AI 目标恰有一条 `SetAi{enabled:true}`（帧 0、按序递增的
    /// `Sequence`、不同外层 `player_id`）；零目标时玩法段为空。
    pub fn gameplay_matches_ai_targets(&self, ai_targets: &[u8], frame: u64) -> bool {
        self.gameplay.len() == ai_targets.len()
            && self.gameplay.iter().zip(ai_targets.iter()).enumerate().all(
                |(index, (command, &target))| {
                    command.player_id == target
                        && command.execute_frame == Frame::new(frame)
                        && command.sequence == set_ai_sequence(index)
                        && matches!(
                            command.kind,
                            GameplayCommandKind::SetAi { enabled: true }
                        )
                },
            )
    }

    /// canonical 帧 0 批字节（供 `MeleeOpening` / Ready 摘要与单包预算核对）。
    pub fn canonical_batch(&self) -> Result<Vec<u8>, NetError> {
        w3_net::melee::canonical_opening_batch(&self.commands, &self.gameplay)
    }

    /// 以 canonical 稳定排序经同一个 `submit_input` 上行帧 0 批。
    ///
    /// Relay 封存前会把解码出的两类命令重新 canonical 化并与包 payload
    /// 逐字节比较（D3 / ADR 0005 §3），故上行字节必须与 `canonical_batch()`
    /// 同源；排序只改变提交次序的表示，不改冻结帧号 / `PlayerId` /
    /// `Sequence`、不改命令内容、不引入第二个命令制作入口。
    pub fn uplink_canonical<T: Transport>(
        &self,
        session: &mut ClientSession<T>,
    ) -> Result<(), NetError> {
        let mut commands = self.commands.clone();
        let mut gameplay = self.gameplay.clone();
        w3_net::stabilize(&mut commands);
        w3_net::stabilize_gameplay(&mut gameplay);
        session.submit_input(self.frame, &commands, &gameplay)
    }
}

#[cfg(test)]
#[path = "lan_setup_tests.rs"]
mod tests;
