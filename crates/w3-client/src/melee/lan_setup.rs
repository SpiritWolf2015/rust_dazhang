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

use w3_app::Injection;
use w3_core::{Command, Frame, GameplayCommand, GameplayCommandKind};
use w3_net::{ClientSession, NetError, Transport};

/// AI 席位启用 `run_ai` 的序列；避开真实摆放 Spawn 的 `Sequence=index+1`。
const SET_AI_SEQUENCE: u32 = 100_000;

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
