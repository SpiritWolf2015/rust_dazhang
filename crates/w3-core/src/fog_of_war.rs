//! M3 迷雾 / 视野按玩家视角分槽的权威状态（R10.5 / 2026-12-18 拍板 / ADR 0002 §6-8）。
//!
//! 三态网格 / 当前可见集合 / 已探索层由 `w3-core` 唯一状态所有者持有，
//! 按 `PlayerId` 分槽落 `BTreeMap` 稳定键序；每帧固定工作量、按稳定
//! `EntityId` 顺序结算「先降级、再揭示、已探索层单调累积」。表现层 SHALL
//! 只经 owned 只读投影消费本派生，MUST NOT 另立第二套网格或反写权威状态
//! （R10.5 / §0.3 T3）。
//!
//! 网格边长 / 格跨度 / 昼夜视野半径是合成原创编译期整数 `[待核]` 常量，
//! MUST NOT 冻结进 `FrozenDefinitions` / `compute_defs_hash` / 快照头部
//! （ADR 0001 / ADR 0004 / §14）；昼夜相位来自既有权威 `DayNightClock`，
//! 不由墙钟 / 渲染帧率 / 表现层独立随机源派生。全部量为整数与 `i128`
//! 中间量，无 `f32` / `f64`、无 `HashMap` 迭代顺序。
//!
//! 本模块新增字段 MUST 与 `compute_state_hash()` / `capture_snapshot()` /
//! `restore_snapshot()` / `first_difference()` 四处同步，字段名清单见
//! [`FOG_HASHED_FIELDS`]。

use std::collections::{BTreeMap, BTreeSet};

use crate::entity::EntityId;
use crate::faction_mechanics::DayNightPhase;
use crate::fixed::SCALE;
use crate::state_hash::StateHasher;

/// 迷雾网格每边格数 `[待核]`；合成原创整数，非任何参考项目数值。
pub const FOG_GRID_SIDE: usize = 64;

/// 每个迷雾格覆盖的世界跨度（Q47.16 raw）`[待核]`；合成原创整数。
pub const FOG_CELL_SPAN_RAW: i64 = 4 * SCALE;

/// 网格世界半跨度（Q47.16 raw）；由格子数与格跨度纯整数派生，居中于世界原点。
pub const FOG_HALF_EXTENT_RAW: i64 = (FOG_GRID_SIDE as i64) * FOG_CELL_SPAN_RAW / 2;

/// 昼间视野半径（Q47.16 raw）`[待核]`；合成原创整数，非导出事实。
pub const FOG_SIGHT_DAY_RAW: i64 = 16 * SCALE;

/// 夜间视野半径（Q47.16 raw）`[待核]`；昼值更大（R10.1 / R10.2）。
pub const FOG_SIGHT_NIGHT_RAW: i64 = 7 * SCALE;

/// 本模块新增权威字段的独立诊断名清单（供四处同步元断言核对）。
pub const FOG_HASHED_FIELDS: &[&str] =
    &["fog_of_war_slots", "fog_of_war_cells", "fog_of_war_visible"];

/// 迷雾格三态：未探索 MASKED / 已探索 FOGGED / 当前可见 VISIBLE（R10.1）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FogCell {
    /// 从未进入过视野；地形与实体均不可呈现。
    #[default]
    Masked,
    /// 曾进入过视野、当前不在视野；地形底图保留，敌方变化不可见。
    Fogged,
    /// 当前在己方存活单位视野内；地形与实体按本帧只读视图呈现。
    Visible,
}

impl FogCell {
    /// 稳定单字节编码，供显式哈希 / 只读投影断言使用，不依赖枚举内存布局。
    pub const fn code(self) -> u8 {
        match self {
            Self::Masked => 0,
            Self::Fogged => 1,
            Self::Visible => 2,
        }
    }

    /// 由稳定字节码还原；未知码显式返回 `None`，不静默降级。
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Masked),
            1 => Some(Self::Fogged),
            2 => Some(Self::Visible),
            _ => None,
        }
    }

    /// 是否当前可见（R10.1）。
    pub const fn is_visible(self) -> bool {
        matches!(self, Self::Visible)
    }

    /// 是否「已探索但当前不可见」（FOGGED）。
    pub const fn is_fogged(self) -> bool {
        matches!(self, Self::Fogged)
    }

    /// 是否已探索（FOGGED / VISIBLE）；单调累积，MUST NOT 回退为 MASKED。
    pub const fn is_explored(self) -> bool {
        !matches!(self, Self::Masked)
    }
}

/// 单个玩家视角的迷雾分槽权威状态（稳定 `PlayerId` 键序由外层保证）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FogSlot {
    /// 本槽所属玩家视角。
    pub player: u8,
    /// 三态网格（行优先、稳定顺序），已探索层在格内单调累积。
    pub cells: Vec<FogCell>,
    /// 本帧当前可见实体编号集合（稳定 `EntityId` 顺序）。
    pub visible: BTreeSet<EntityId>,
}

impl FogSlot {
    /// 新建空槽：网格初始全 MASKED，可见集合为空。
    pub fn new(player: u8) -> Self {
        Self {
            player,
            cells: vec![FogCell::Masked; FOG_GRID_SIDE * FOG_GRID_SIDE],
            visible: BTreeSet::new(),
        }
    }

    /// 每帧开头批量降级：VISIBLE → FOGGED；FOGGED 单调保留，绝不回退 MASKED。
    pub fn downgrade(&mut self) {
        for cell in &mut self.cells {
            if *cell == FogCell::Visible {
                *cell = FogCell::Fogged;
            }
        }
        self.visible.clear();
    }

    /// 世界坐标（Q47.16 raw）→ 行优先格索引；越界钳到边缘格，纯整数、确定性。
    pub fn cell_index(raw: i64) -> usize {
        let span = FOG_CELL_SPAN_RAW as i128;
        let half = FOG_HALF_EXTENT_RAW as i128;
        let shifted = (raw as i128) + half;
        let index = shifted.div_euclid(span);
        index.clamp(0, (FOG_GRID_SIDE - 1) as i128) as usize
    }

    /// 格中心的世界坐标（Q47.16 raw），用二倍坐标避免中点非整数，纯 `i128`。
    fn cell_center_raw(index: usize) -> i128 {
        let span = FOG_CELL_SPAN_RAW as i128;
        let half = FOG_HALF_EXTENT_RAW as i128;
        -half + (2 * index as i128 + 1) * span / 2
    }

    /// 查询世界坐标所在格的三态；只读、纯整数。
    pub fn cell_at(&self, x: i64, y: i64) -> FogCell {
        let gx = Self::cell_index(x);
        let gy = Self::cell_index(y);
        self.cells[gy * FOG_GRID_SIDE + gx]
    }

    /// 该世界坐标是否当前可见（R10.1）。
    pub fn is_visible(&self, x: i64, y: i64) -> bool {
        self.cell_at(x, y).is_visible()
    }

    /// 圆形揭示：把落在 `radius_raw` 半径内的格批量升为 VISIBLE。
    ///
    /// 稳定行优先遍历、`i128` 平方距离、无随机源、无 `f64`；MASKED 与
    /// FOGGED 都升为 VISIBLE，但永不再写回 MASKED（单调累积）。
    pub fn reveal_circle(&mut self, x: i64, y: i64, radius_raw: i64) {
        let span = FOG_CELL_SPAN_RAW as i128;
        let radius = radius_raw as i128;
        let radius_sq = radius * radius;
        let gx = Self::cell_index(x) as i128;
        let gy = Self::cell_index(y) as i128;
        let reach = radius.div_euclid(span) + 1;
        let side = FOG_GRID_SIDE as i128;
        for dy in -reach..=reach {
            let cy = gy + dy;
            if !(0..side).contains(&cy) {
                continue;
            }
            let center_y = Self::cell_center_raw(cy as usize);
            let ddy = center_y - y as i128;
            for dx in -reach..=reach {
                let cx = gx + dx;
                if !(0..side).contains(&cx) {
                    continue;
                }
                let center_x = Self::cell_center_raw(cx as usize);
                let ddx = center_x - x as i128;
                if ddx * ddx + ddy * ddy <= radius_sq {
                    self.cells[(cy * side + cx) as usize] = FogCell::Visible;
                }
            }
        }
    }
}

/// 按玩家视角分槽的迷雾 / 视野顶层权威状态（M3 / R10.5）。
///
/// 槽位集合保持稳定（玩家单位死亡后槽位不删除），每槽每帧固定工作量；
/// 四处同步进 FNV-1a 状态哈希 / `Snapshot` 顶层字段 /
/// `first_difference()` / `restore_snapshot()`（ADR 0002 §6-8）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct FogOfWarState {
    /// 玩家视角分槽（稳定 `PlayerId` 顺序）。
    pub slots: BTreeMap<u8, FogSlot>,
}

impl FogOfWarState {
    /// 指定玩家视角槽的只读借用；未创建返回 `None`。
    pub fn slot(&self, player: u8) -> Option<&FogSlot> {
        self.slots.get(&player)
    }

    /// 取（或稳定插入）指定玩家视角槽，由唯一状态所有者调用。
    pub fn slot_mut(&mut self, player: u8) -> &mut FogSlot {
        self.slots
            .entry(player)
            .or_insert_with(|| FogSlot::new(player))
    }

    /// 每逻辑帧结算一次：先降级全部槽，再按稳定 `EntityId` 顺序揭示，
    /// 最后重算当前可见实体集合。
    ///
    /// `units` 为 `(实体、x、y、owner)` 四元组且 MUST 已按稳定 `EntityId`
    /// 顺序排列、只含存活单位；`phase` 来自既有权威昼夜时钟。全天输入为
    /// 整数与冻结常量，无墙钟 / 渲染帧率 / 独立随机源（ADR 0002 §2-3）。
    pub fn settle_frame(&mut self, units: &[(EntityId, i64, i64, u8)], phase: DayNightPhase) {
        let players: BTreeSet<u8> = units.iter().map(|&(_, _, _, owner)| owner).collect();
        for player in players {
            self.slot_mut(player);
        }
        for slot in self.slots.values_mut() {
            slot.downgrade();
        }
        let radius = match phase {
            DayNightPhase::Night => FOG_SIGHT_NIGHT_RAW,
            DayNightPhase::Day => FOG_SIGHT_DAY_RAW,
        };
        for player in self.slots.keys().copied().collect::<Vec<u8>>() {
            let Some(slot) = self.slots.get_mut(&player) else {
                continue;
            };
            for &(_, x, y, owner) in units {
                if owner == player {
                    slot.reveal_circle(x, y, radius);
                }
            }
            for &(id, x, y, _) in units {
                if slot.is_visible(x, y) {
                    slot.visible.insert(id);
                }
            }
        }
    }

    /// 显式 FNV-1a 编码，字段顺序与 `first_difference()` 一致。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.slots.len() as u64);
        for (&player, slot) in &self.slots {
            hasher.write_u8(player);
            hasher.write_u64(slot.cells.len() as u64);
            for &cell in &slot.cells {
                hasher.write_u8(cell.code());
            }
            hasher.write_u64(slot.visible.len() as u64);
            for id in &slot.visible {
                hasher.write_u64(id.value());
            }
        }
    }

    /// 按稳定顺序返回首个差异的独立诊断名。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.slots.keys().collect::<Vec<_>>() != other.slots.keys().collect::<Vec<_>>() {
            return Some("fog_of_war_slots");
        }
        for (&player, slot) in &self.slots {
            let Some(peer) = other.slots.get(&player) else {
                return Some("fog_of_war_slots");
            };
            if slot.player != peer.player || slot.cells != peer.cells {
                return Some("fog_of_war_cells");
            }
            if slot.visible != peer.visible {
                return Some("fog_of_war_visible");
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_state_codes_are_stable() {
        assert_eq!(FogCell::Masked.code(), 0);
        assert_eq!(FogCell::Fogged.code(), 1);
        assert_eq!(FogCell::Visible.code(), 2);
        assert_eq!(FogCell::from_code(1), Some(FogCell::Fogged));
        assert_eq!(FogCell::from_code(3), None);
        assert!(!FogCell::Masked.is_explored());
        assert!(FogCell::Fogged.is_explored());
        assert!(FogCell::Visible.is_explored());
    }

    #[test]
    fn settle_frame_downgrades_then_reveals_with_stable_slots() {
        let a = EntityId::new(1).unwrap();
        let b = EntityId::new(2).unwrap();
        let mut state = FogOfWarState::default();
        let units = vec![(a, 0, 0, 1), (b, 40 * SCALE, 0, 2)];
        state.settle_frame(&units, DayNightPhase::Day);
        assert_eq!(state.slots.len(), 2, "reason=two_player_slots");
        assert!(state.slot(1).unwrap().is_visible(0, 0));
        assert!(!state.slot(1).unwrap().is_visible(40 * SCALE, 0));
        let explored = state
            .slot(1)
            .unwrap()
            .cells
            .iter()
            .filter(|c| c.is_explored())
            .count();
        state.settle_frame(&[(a, 40 * SCALE, 0, 1)], DayNightPhase::Day);
        let after = state
            .slot(1)
            .unwrap()
            .cells
            .iter()
            .filter(|c| c.is_explored())
            .count();
        assert!(after >= explored, "reason=explored_layer_is_monotonic");
        assert!(state.slot(1).unwrap().cell_at(0, 0).is_fogged());
    }
}
