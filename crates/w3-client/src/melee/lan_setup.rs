//! 联机开局冻结命令夹具（`p23-lan-playable-window` 组 2 / design D3）。
//!
//! 从 `w3_app::inject_map_with_definitions` 的 [`Injection`] 取出真实摆放
//! `Spawn` 命令，与 AI 席位 `SetAi{enabled:true}` 组成「开局一次性上行、带
//! 固定 `ExecuteFrame` / `PlayerId` / `Sequence`」的两类命令夹具，全部经
//! [`ClientSession::submit_input`] 上行同一 `CommandBatch`，由
//! `w3_net::apply_frame` 作为各端唯一模拟推进点执行。
//!
//! MUST NOT 本地静默 `submit_command` / `submit_gameplay_command`、MUST NOT
//! 把 `AiScript` 外部命令注入联机帧流、不做双模式（R12.2 / R12.7 /
//! ADR 0005 §4）。全部为装配层只读数据，不进权威状态 / 状态哈希 / 快照。
//!
//! 新增并列入口 `from_injection_with_melee_start`：从 `sloc` 起始点派生双方
//! 开局主城 / 农民（`lan_start.rs`），并对**全部**开局 Spawn 命令做装配层
//! 呈现对齐投影（`raw/64`），使动态单位与静态地形 / 相机 / 鼠标同源
//! （`real_map.rs:40-44` / `scene.rs:20`）。旧入口 `from_injection` 与
//! `gameplay_is_only_set_ai()` 判据不变（p23 A 组夹具）。

use std::collections::BTreeSet;

use w3_app::Injection;
use w3_content::ParsedMap;
use w3_core::{Command, Frame, FrozenDefinitions, GameplayCommand, GameplayCommandKind};
use w3_net::{ClientSession, NetError, Transport};

use super::lan_start::{melee_start_commands, project_spawn_coordinates};

/// AI 席位启用 `run_ai` 的序列；避开真实摆放 Spawn 的 `Sequence=index+1`。
pub(super) const SET_AI_SEQUENCE: u32 = 100_000;

/// 联机开局冻结命令夹具（两类命令同属一个上行 `CommandBatch`）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanOpening {
    /// 真实摆放 `Spawn` 命令（`Frame::new(0)`、稳定 `Sequence`）。
    pub commands: Vec<Command>,
    /// AI 席位 `SetAi{enabled:true}`，启用 `w3-core` 既有 `run_ai`。
    pub gameplay: Vec<GameplayCommand>,
    /// 上行输入帧号；与 Spawn 命令的冻结帧号一致。
    pub frame: u64,
}

impl LanOpening {
    /// 从注入结果装配开局夹具；`ai_player` 是 AI 席位 PlayerId。
    ///
    /// `frame` MUST 与 `injection.spawn_commands` 的冻结帧号一致
    /// （`inject.rs:1276` 为 `Frame::new(0)`），否则 `apply_frame` 会按
    /// `FrameInPast` 显式拒绝、不静默丢弃。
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

    /// 并列新增：装配 Melee 开局单位并对全部开局 Spawn 做呈现对齐投影。
    ///
    /// `parsed` 是两端同源的 `ParsedMap`（提供 `sloc` 起始点），`defs` 是
    /// 当前对局 `FrozenDefinitions`（`unit_def` 的 FNV 键集合）。开局命令
    /// 只追加到 `self.commands`，仍由 `uplink()` 经同一个 `submit_input`
    /// 上行（R12.2 / R12.7 / ADR 0005 §4）；`gameplay` 仍只有 `SetAi`。
    /// `Sequence` 撞既有段 / 冻结帧号不一致 / 投影失败 MUST 显式返回英文
    /// `key=value` 错误，不静默降级。投影口径与 `inject_map` 1:1 冻结语义
    /// 不同，属装配层呈现对齐（ADR 0004 §1 口径差异，见 `lan_start.rs`）。
    pub fn from_injection_with_melee_start(
        injection: &Injection,
        parsed: &ParsedMap,
        defs: &FrozenDefinitions,
        ai_player: u8,
        frame: u64,
    ) -> Result<Self, String> {
        let mut opening = Self::from_injection(injection, ai_player, frame);
        let start = melee_start_commands(parsed, defs)?;
        // 真实摆放 Spawn 与新开局单位统一投影到静态世界空间，避免新旧两组
        // 命令落在两个坐标空间（否则画面里仍只有静态树 / 中立野怪）。
        opening.commands = project_spawn_coordinates(&opening.commands)?;

        let mut seen = BTreeSet::new();
        for command in opening.commands.iter().chain(start.iter()) {
            if command.execute_frame.value() != frame {
                return Err(format!(
                    "lan_start: reason=opening_frame_mismatch command_frame={} frame={frame}",
                    command.execute_frame.value()
                ));
            }
            if !seen.insert((command.player_id, command.sequence)) {
                return Err(format!(
                    "lan_start: reason=sequence_collision player={} sequence={}",
                    command.player_id, command.sequence
                ));
            }
        }
        opening.commands.extend(start);
        Ok(opening)
    }

    /// 经 `submit_input` 一次性上行同一 `CommandBatch`（唯一合法注入路径）。
    pub fn uplink<T: Transport>(&self, session: &mut ClientSession<T>) -> Result<(), NetError> {
        session.submit_input(self.frame, &self.commands, &self.gameplay)
    }

    /// 判据：开局玩法命令只有 `SetAi{enabled:true}`，无任何 `AiScript`
    /// 风格的训练 / 施法 / 研发 / 离席决策命令（R12.7 / 被否台账 R1 / R2）。
    pub fn gameplay_is_only_set_ai(&self) -> bool {
        self.gameplay.len() == 1
            && matches!(
                self.gameplay[0].kind,
                GameplayCommandKind::SetAi { enabled: true }
            )
    }
}

#[cfg(test)]
#[path = "lan_setup_tests.rs"]
mod tests;
