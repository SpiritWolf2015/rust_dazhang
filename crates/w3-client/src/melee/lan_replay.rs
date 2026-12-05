//! 联机回放装配夹具（`p23-lan-playable-window` 组 3 / design D5）。
//!
//! 从 `NetSessionDriver::applied_frames()`（与 `w3_net::apply_frame` 同源的
//! 权威帧命令流）构造 `w3_app::Replay`，不新建第二份命令真值源。
//! `Replay` 只含整数命令与 `defs_hash` / `content_hash`，MUST NOT 含导出
//! 数据 / 资产（S2 / R12.4 / ADR 0001）。

use w3_app::Replay;
use w3_net::Transport;

use crate::net_driver::NetSessionDriver;

/// 由联机驱动已应用的权威帧命令流构造回放。
///
/// `defs_hash` 取当前对局 `FrozenDefinitions::content_hash()`，
/// `content_hash` 取快照头部（`MatchConfig.content_hash`，
/// 与 `injection.content_hash` 同源），帧流严格递增由 `Replay::encode`
/// 校验（R12.4）。纯装配层只读投影，不进权威状态 / 哈希 / 快照。
pub fn replay_from_driver<T: Transport>(driver: &NetSessionDriver<T>) -> Replay {
    Replay::new(
        driver.sim().definitions().content_hash(),
        driver.sim().capture_snapshot().content_hash,
        driver.applied_frames().to_vec(),
    )
}

#[cfg(test)]
#[path = "lan_replay_tests.rs"]
mod tests;
