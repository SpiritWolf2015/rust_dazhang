//! 建筑放置与施工进度的权威运行态（v31，子 change `ai-build-placement-authority`）。
//!
//! 放置命令只带意图与整数格坐标，费用 / 施工时间 / 前置由权威侧按
//! [`crate::gameplay::FrozenDefinitions`] 的冻结真值推导；本模块只承载
//! **每帧权威运行态**，不持有冻结定义内容、不新增随机流 / 帧阶段。
//! 施工中的占位与已完工的占地全部落 `BTreeMap` / `BTreeSet` 稳定键序，
//! 显式小端编码进 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的
//! `Snapshot.gameplay` 整体克隆与恢复、以及 `first_difference()` 的
//! 独立诊断名四处同步（ADR 0002 §6-8 / `CODEBUDDY.md §5`）。
//! 坐标一律整数格 `(i32, i32)`，落地世界坐标由 `StaticWorld::cell_center`
//! 以 Q47.16 整数派生，绝不引入 `f32` / `f64` / 墙钟 / `HashMap` 迭代序。

use std::collections::{BTreeMap, BTreeSet};

use crate::entity::EntityId;
use crate::gameplay::DefId;
use crate::state_hash::StateHasher;

/// 本容器两条权威字段的稳定诊断名（反向验证按此清单逐一注入差异）。
pub const BUILD_PLACEMENT_HASHED_FIELDS: [&str; 2] =
    ["building_placements", "building_occupied_cells"];

/// 一处进行中的施工占位。
///
/// `remaining_frames` 是 30 Hz 整数帧剩余量（ADR 0002 §2），不为 0 时
/// 目标格尚未生成建筑实体、该格不得被第二次放置。`worker` 是发起放置的
/// 权威实体（来源追溯与「施工中生产者拒单」判据用），`unit_def` 是待建成
/// 建筑的冻结定义 ID。纯整数结构，可整体克隆进快照。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BuildingPlacement {
    /// 待建成建筑的冻结定义 ID。
    pub unit_def: DefId,
    /// 发起放置的工人实体。
    pub worker: EntityId,
    /// 放置所属玩家席位（完工实体的归属，不复用工人实体的可变 owner）。
    pub owner: u8,
    /// 目标整数格 X。
    pub cell_x: i32,
    /// 目标整数格 Y。
    pub cell_y: i32,
    /// 剩余施工整数帧数。
    pub remaining_frames: u64,
}

/// 建筑放置 / 施工进度权威运行态的唯一容器。
///
/// `active` 以目标格为稳定键（同一格同时最多一处施工），`occupied_cells`
/// 登记已完工建筑占用格；两者一起构成纯整数格的可放置性判据。默认空态
/// 仍以「显式长度 0」进入哈希链，中性夹具不改变帧阶段 / 命令排序。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct BuildingPlacementState {
    /// 目标整数格 → 进行中的施工占位（稳定 `(x, y)` 键序）。
    pub active: BTreeMap<(i32, i32), BuildingPlacement>,
    /// 已完工建筑占用的整数格（稳定 `(x, y)` 键序）。
    pub occupied_cells: BTreeSet<(i32, i32)>,
}

impl BuildingPlacementState {
    /// 两条字段显式小端编码进同一条 FNV-1a 链；漏接任一字段必验红。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.active.len() as u64);
        for (&(cell_x, cell_y), placement) in &self.active {
            hasher.write_i32(cell_x);
            hasher.write_i32(cell_y);
            hasher.write_u32(placement.unit_def);
            hasher.write_u64(placement.worker.value());
            hasher.write_u8(placement.owner);
            hasher.write_i32(placement.cell_x);
            hasher.write_i32(placement.cell_y);
            hasher.write_u64(placement.remaining_frames);
        }
        hasher.write_u64(self.occupied_cells.len() as u64);
        for &(cell_x, cell_y) in &self.occupied_cells {
            hasher.write_i32(cell_x);
            hasher.write_i32(cell_y);
        }
    }

    /// 按同一稳定顺序返回首个差异字段，便于 desync 定位。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.active != other.active {
            return Some("building_placements");
        }
        if self.occupied_cells != other.occupied_cells {
            return Some("building_occupied_cells");
        }
        None
    }
}
