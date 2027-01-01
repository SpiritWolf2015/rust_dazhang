//! captain 编组 / 进攻 / 撤退的权威运行态（v33，子 change `ai-captain-and-waves`）。
//!
//! 本模块只承载**每帧权威运行态**：全整数、稳定 `PlayerId` / `EntityId`
//! 键序（`BTreeMap` / `BTreeSet`），无 `f32` / `f64`、无墙钟、无
//! `HashMap` 迭代序，不新增随机流 / 帧阶段 / 命令排序键。作业推进挂在既有
//! `advance_gameplay_timers` 阶段 8 末尾（见 `sim_match_captain.rs`），
//! 决策由 `ai_decision_pass.rs` 的六段稳定 pass 经既有内部接缝产出，
//! MUST NOT 进联机 `CommandBatch` / 回放字节。
//!
//! 四处同步：显式小端编码进 [`hash`]（由 `WorldGameplayState::hash` 接入
//! FNV-1a 状态哈希）、由 `SNAPSHOT_VERSION` 定义的 `Snapshot.gameplay`
//! 整体克隆与 `restore_snapshot()` 整体恢复、以及 [`CaptainState::first_difference`]
//! 的独立诊断名（ADR 0002 §6-8 / `CODEBUDDY.md §5`）。漏接任一字段
//! MUST 在形态①反向验证中验红。

use std::collections::{BTreeMap, BTreeSet};

use crate::ai_captain_state_rules::CaptainPhase;
use crate::entity::EntityId;
use crate::state_hash::StateHasher;

/// 本容器权威字段的独立诊断名清单（反向验证按此清单逐一注入差异）。
pub const CAPTAIN_HASHED_FIELDS: [&str; 9] = [
    "captain_groups",
    "captain_phases",
    "captain_targets",
    "captain_ladder_step",
    "captain_members",
    "captain_rally",
    "captain_frames",
    "captain_waves",
    "captain_retreats",
];

/// 单个 AI 席位的 captain 编组权威状态。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CaptainGroup {
    /// 该组所属 AI 席位（与 `BTreeMap` 键一致）。
    pub player: u8,
    /// captain 四态机当前相位（显式 `code()` 编码）。
    pub phase: CaptainPhase,
    /// 六级 ladder 选出的当前目标；`None` 表示阶梯未命中。
    pub target: Option<EntityId>,
    /// 命中的稳定阶梯码（0 表示未命中）。
    pub ladder_step: u8,
    /// 编组成员（稳定 `EntityId` 序，只含可移动实体，R1.4）。
    pub members: BTreeSet<EntityId>,
    /// 编组 / 撤退归巢落点（Q47.16 raw）。
    pub rally_x: i64,
    pub rally_y: i64,
    /// 当前相位剩余 30 Hz 整数帧数。
    pub remaining_frames: u64,
    /// 已出动波次计数（整数，替代 `SpawnWave` 计数器）。
    pub waves: u64,
    /// 已撤退次数（整数）。
    pub retreats: u64,
}

impl CaptainGroup {
    /// 新建空编组（默认 Held 相位、稳定空集合）。
    pub fn new(player: u8, rally_x: i64, rally_y: i64) -> Self {
        Self {
            player,
            phase: CaptainPhase::Held,
            target: None,
            ladder_step: 0,
            members: BTreeSet::new(),
            rally_x,
            rally_y,
            remaining_frames: 0,
            waves: 0,
            retreats: 0,
        }
    }
}

/// captain 权威运行态的唯一容器（按稳定 `PlayerId` 键序）。
///
/// 默认空态仍以显式长度 0 进入哈希链，故中性夹具（未注入 AI / 无
/// `SetAi`）逐帧状态不产生任何编组订单，只改变编码布局。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct CaptainState {
    /// AI 席位 → captain 编组（稳定 `PlayerId` 顺序）。
    pub groups: BTreeMap<u8, CaptainGroup>,
}

impl CaptainState {
    /// 全部字段显式小端编码进同一条 FNV-1a 链；字段顺序与
    /// [`CaptainState::first_difference`] 一致，漏接任一字段 MUST 验红。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.groups.len() as u64);
        for (&player, group) in &self.groups {
            hasher.write_u8(player);
            hasher.write_u8(group.phase.code());
            // `Option` 必须带 tag，区分 `None` 与 `Some(0)`。
            match group.target {
                Some(target) => {
                    hasher.write_u8(1);
                    hasher.write_u64(target.value());
                }
                None => hasher.write_u8(0),
            }
            hasher.write_u8(group.ladder_step);
            hasher.write_u64(group.members.len() as u64);
            for member in &group.members {
                hasher.write_u64(member.value());
            }
            hasher.write_i64(group.rally_x);
            hasher.write_i64(group.rally_y);
            hasher.write_u64(group.remaining_frames);
            hasher.write_u64(group.waves);
            hasher.write_u64(group.retreats);
        }
    }

    /// 按同一稳定顺序返回首个差异的独立诊断名，便于 desync 定位。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.groups.keys().collect::<Vec<_>>() != other.groups.keys().collect::<Vec<_>>() {
            return Some("captain_groups");
        }
        for (&player, group) in &self.groups {
            let Some(peer) = other.groups.get(&player) else {
                return Some("captain_groups");
            };
            if group.player != peer.player || group.phase != peer.phase {
                return Some("captain_phases");
            }
            if group.target != peer.target {
                return Some("captain_targets");
            }
            if group.ladder_step != peer.ladder_step {
                return Some("captain_ladder_step");
            }
            if group.members != peer.members {
                return Some("captain_members");
            }
            if group.rally_x != peer.rally_x || group.rally_y != peer.rally_y {
                return Some("captain_rally");
            }
            if group.remaining_frames != peer.remaining_frames {
                return Some("captain_frames");
            }
            if group.waves != peer.waves {
                return Some("captain_waves");
            }
            if group.retreats != peer.retreats {
                return Some("captain_retreats");
            }
        }
        None
    }
}
