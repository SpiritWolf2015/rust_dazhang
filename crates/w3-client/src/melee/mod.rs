//! 一局 1v1 Melee 对战的装配层（change `melee-playable-loop`）。
//!
//! 本模块只经 `w3-core` 既有公开 API 把玩法命令串成可玩闭环，**不新增任何
//! 权威状态**、不改动 `w3-core`（ADR 0002）。所有类型标签、AI 脚本与内容
//! 定义都是表现层 / 装配层数据，MUST NOT 进入 FNV-1a 状态哈希或
//! `SNAPSHOT_VERSION`（当前 30）定义的快照。

pub mod ai;
pub mod classic_opening;
pub mod closure_layout;
pub mod command_card;
pub mod command_card_targets;
pub mod defs;
pub mod driver;
pub mod lan_launch;
pub mod lan_replay;
pub mod lan_seats;
pub mod lan_setup;
pub mod lan_start;
pub mod random_race;
pub mod real_match;
pub mod setup;
pub mod start_locations;
pub mod truth_command_card;

pub use ai::AiScript;
pub use command_card::{
    ButtonDef, CARD_SLOTS, CardCommand, CardId, CardKind, CommandCard, CommandCatalog, GRID_HEIGHT,
    GRID_WIDTH, slot,
};
pub use defs::{
    CATEGORY_HERO, CATEGORY_RANGED, CATEGORY_SIEGE, ExportSource, Race, synthetic_definitions,
};
pub use driver::MeleeDriver;
pub use random_race::resolve_random_races;
pub use real_match::{RealMatch, create_real_match};
pub use setup::{
    AI_PLAYER, AiLayout, AiScriptTargets, EntityKind, LOCAL_PLAYER, MeleeSetup, synthetic_world,
};

#[cfg(test)]
#[path = "axis_alignment_tests.rs"]
mod axis_alignment_tests;
