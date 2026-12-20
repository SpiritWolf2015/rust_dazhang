//! War3 风格前置菜单（主菜单 → 局域网大厅 → 新建 / 加入 → 房间）。
//!
//! 全部为表现层 / 会话层状态：不持有 `RtsMatch`、不进 FNV-1a 状态哈希 /
//! 快照、不改 `PROTOCOL_VERSION`；房间发现是独立 UDP 广播，不进 lockstep
//! 帧流（ADR 0002 / ADR 0005）。菜单结束后把 [`state::LaunchConfig`] 交给
//! 联机装配入口，UI 文案走 [`crate::i18n`]（中文 / 缺源 ASCII 回落，不进日志）。

pub mod discovery;
pub mod map_identity;
pub mod session;
pub mod skin;
pub mod state;
pub mod ui;
pub mod window;

pub use map_identity::{MapIdentity, compute_identity, directory_digest, verify_identity};
pub use state::{
    COUNTDOWN_SECONDS, DEFAULT_BIND, DEFAULT_DEFS_DIR, DEFAULT_GAME_NAME, DEFAULT_MAP_DIR,
    DEFAULT_MAP_NAME, DEFAULT_PLAYER_NAME, DEFAULT_RELAY, GameSpeed, Handicap, LanRoom,
    LaunchConfig, MapOptions, MenuAction, MenuOutcome, MenuScreen, MenuState, ObserverMode,
    PlayerColor, ROOM_SLOTS, ResourceLevel, RoomSettings, RoomSlot, SlotKind,
};
pub use window::run_menu;

#[cfg(test)]
#[path = "discovery_tests.rs"]
mod discovery_tests;
#[cfg(test)]
#[path = "session_tests.rs"]
mod session_tests;
#[cfg(test)]
#[path = "state_tests.rs"]
mod state_tests;
