//! 联机回放装配（`p23-lan-playable-window` 组 3 / design D5）。
//!
//! 从 `NetSessionDriver::applied_frames()`（与 `w3_net::apply_frame` 同源的
//! 权威帧命令流，只含驱动真正成功应用的外部批、含唯一实际帧 0）构造
//! `w3_app::Replay`，不新建第二份命令真值源、不录入 AI 内部决策。
//! 回放 v3 头部另存冻结 `seed`（取自 `driver.sim()` 的权威 `MatchConfig`），
//! `Replay` 只含整数命令与 `defs_hash` / `content_hash` / `seed`，MUST NOT
//! 含导出数据 / 资产（S2 / R12.4 / ADR 0001）。

use w3_app::{Replay, ReplayError, apply_replay};
use w3_core::RtsMatch;
use w3_net::{FrameCommands, Transport};

use crate::net_driver::NetSessionDriver;

/// 由联机驱动已应用的权威帧命令流构造回放。
///
/// `defs_hash` 取当前对局 `FrozenDefinitions::content_hash()`，
/// `content_hash` 取快照头部（`MatchConfig.content_hash`，
/// 与 `injection.content_hash` 同源），`seed` 取 `driver.sim().config().seed`
/// 的权威冻结配置（不另造字段），帧流严格递增由 `Replay::encode`
/// 校验（R12.4）。纯装配层只读投影，不进权威状态 / 哈希 / 快照。
pub fn replay_from_driver<T: Transport>(driver: &NetSessionDriver<T>) -> Replay {
    Replay::new(
        driver.sim().definitions().content_hash(),
        driver.sim().capture_snapshot().content_hash,
        driver.sim().config().seed,
        driver.applied_frames().to_vec(),
    )
}

/// 向独立装配的联机对局应用已解码录像；不读取新局参数，也不重造开局。
///
/// 调用方负责按冻结定义、地图和对局种子装配目标，而不是用录像头创建目标。
/// 检查点在成功应用每个原始帧批后收到只读状态。
pub fn apply_lan_replay(
    target: &mut RtsMatch,
    replay: &Replay,
    checkpoint: impl FnMut(&FrameCommands, &RtsMatch, u64),
) -> Result<(), ReplayError> {
    apply_replay(target, replay, checkpoint)
}

#[cfg(test)]
#[path = "lan_replay_tests.rs"]
mod tests;
