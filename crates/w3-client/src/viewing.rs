//! 回放观看会话的只读表现层状态（R12.3 变速 / 多视角、R12.5 观战席位）。
//!
//! 用户 2026-11-30 拍板把「变速与多视角（R12.3 后半句）、观战 / 断线重连
//! （R12.5）」纳入 1.0。本模块承接块二十五 `w3-app::Replay` 的回放观看侧，
//! 落地其中三个**纯表现层只读**状态机：回放变速、多视角观看席位、观战席位
//! 登记。断线重连的网络层 `w3_net::ReconnectController` 已完整；客户端会话
//! 接线与中途加入降级契约由块二十七 `crate::rejoin` 承接（`NetSessionDriver`
//! 的只读门 / 追帧接线），本模块只提供观看侧状态、不重复网络层能力。
//!
//! 全部状态都是表现层专属，`ViewingSession` 不持有 / 不写入 `RtsMatch`，
//! 只产出 [`FrameAdvance`] 呈现计划，MUST NOT 进入 FNV-1a 状态哈希或
//! `SNAPSHOT_VERSION`（当前 19）定义的快照（ADR 0002 §2、§5）。
//! 变速是**回放观看**的呈现节奏缩放，MUST NOT 作用于联机 lockstep 对局：
//! 联机各端逐帧帧号与命令 MUST 保持一致，不得因观看侧倍率改变权威推进
//! （ADR 0002 §3 / ADR 0005）。
//!
//! 全部用整数节拍运算，无 `f32` / `f64` 时间参数（插值 `alpha` 只来自既有
//! 累加器余数）、无墙钟、无 `HashMap` 迭代；相同整数节拍序列必然产出相同
//! 的逻辑帧计划（ADR 0002 §1-4）。倍率缩放用整数分子 / 分母与显式余量，
//! 半速档不会因整除丢帧。

use std::collections::BTreeSet;

use crate::accumulator::{FrameAccumulator, FrameAdvance};

/// 回放播放倍率档位（合成占位，不冒充原版具体档位 / 数值）。
///
/// 每档以整数 `(分子, 分母)` 表达节拍缩放：暂停 `0/1`、半速 `1/2`、
/// 常速 `1/1`、双倍 `2/1`、四倍 `4/1`。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaybackSpeed {
    Paused,
    Half,
    Normal,
    Double,
    Quadruple,
}

impl PlaybackSpeed {
    /// 整数分子（暂停为 0）。
    pub const fn numerator(self) -> u64 {
        match self {
            Self::Paused => 0,
            Self::Half | Self::Normal => 1,
            Self::Double => 2,
            Self::Quadruple => 4,
        }
    }

    /// 整数分母（恒 > 0）。
    pub const fn denominator(self) -> u64 {
        match self {
            Self::Half => 2,
            _ => 1,
        }
    }

    /// 是否暂停（暂停档不推进累加器、也不改缩放余量）。
    pub const fn is_paused(self) -> bool {
        matches!(self, Self::Paused)
    }

    /// 按倍率缩放整数节拍；`carry` 为上次整除余量，调用方负责回写。
    /// 用 `u128` 中间量防 `u64` 溢出，结果钳到 `u64::MAX`。
    pub fn scale_ticks(self, elapsed_ticks: u64, carry: u64) -> (u64, u64) {
        let denominator = self.denominator();
        let scaled = u128::from(elapsed_ticks) * u128::from(self.numerator()) + u128::from(carry);
        let whole = scaled / u128::from(denominator);
        let remainder = scaled % u128::from(denominator);
        let capped = whole.min(u128::from(u64::MAX)) as u64;
        (capped, remainder as u64)
    }
}

impl Default for PlaybackSpeed {
    fn default() -> Self {
        Self::Normal
    }
}

/// 多视角观看席位（稳定 `u8` 序号，表现层只读）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewSeat {
    /// 可观看的席位集合（有序去重，来自装配层登记、非导出真值）。
    players: Vec<u8>,
    /// 当前视角在 `players` 中的下标；空集合时为 0 且 `current()` 返回 `None`。
    cursor: usize,
}

impl ViewSeat {
    /// 由席位集合构造（排序去重、取首个席位为初始视角）。
    pub fn new(players: impl IntoIterator<Item = u8>) -> Self {
        let set: BTreeSet<u8> = players.into_iter().collect();
        let players: Vec<u8> = set.into_iter().collect();
        Self { players, cursor: 0 }
    }

    /// 当前观看席位；无可观看席位时 `None`。
    pub fn current(&self) -> Option<u8> {
        self.players.get(self.cursor).copied()
    }

    /// 可观看席位（稳定序，只读）。
    pub fn players(&self) -> &[u8] {
        &self.players
    }

    /// 切换到指定席位；席位不存在 MUST NOT 静默改视角，返回 `false`。
    pub fn switch(&mut self, player: u8) -> bool {
        match self.players.iter().position(|&seat| seat == player) {
            Some(index) => {
                self.cursor = index;
                true
            }
            None => false,
        }
    }

    /// 按稳定序轮转视角；空集合为 no-op。
    pub fn cycle(&mut self) {
        if !self.players.is_empty() {
            self.cursor = (self.cursor + 1) % self.players.len();
        }
    }
}

impl Default for ViewSeat {
    fn default() -> Self {
        Self::new([])
    }
}

/// 观战席位登记（不参与命令、只读观看，表现层专属）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpectatorRegistry {
    seats: BTreeSet<u8>,
}

impl SpectatorRegistry {
    /// 登记一个观战席位；重复登记返回 `false`、不新增条目。
    pub fn register(&mut self, player: u8) -> bool {
        self.seats.insert(player)
    }

    /// 撤销观战席位；未登记返回 `false`。
    pub fn unregister(&mut self, player: u8) -> bool {
        self.seats.remove(&player)
    }

    /// 是否观战席位。
    pub fn is_spectator(&self, player: u8) -> bool {
        self.seats.contains(&player)
    }

    /// 观战席位集合（稳定序，只读）。
    pub fn seats(&self) -> &BTreeSet<u8> {
        &self.seats
    }

    /// 已登记观战席位数。
    pub fn len(&self) -> usize {
        self.seats.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.seats.is_empty()
    }
}

/// 回放观看会话：组合既有整数帧累加器与三个只读状态。
///
/// 只产出 [`FrameAdvance`] 呈现计划，不推进 `RtsMatch`、不写权威状态；
/// 相同 `(elapsed_ticks 序列, 倍率)` 必然产出相同计划。
#[derive(Clone, Debug)]
pub struct ViewingSession {
    accumulator: FrameAccumulator,
    speed: PlaybackSpeed,
    /// 倍率缩放的整除余量（纯整数、确定性）。
    scale_carry: u64,
    view: ViewSeat,
    spectators: SpectatorRegistry,
}

impl ViewingSession {
    /// 由可观看席位集合构造；默认常速、无观战席位、零累加余量。
    pub fn new(players: impl IntoIterator<Item = u8>) -> Self {
        Self {
            accumulator: FrameAccumulator::new(),
            speed: PlaybackSpeed::Normal,
            scale_carry: 0,
            view: ViewSeat::new(players),
            spectators: SpectatorRegistry::default(),
        }
    }

    /// 喂入整数节拍，按当前倍率缩放后交既有累加器换算为呈现计划。
    /// 暂停档不推进累加器、不改缩放余量，`steps` 恒 0。
    pub fn advance(&mut self, elapsed_ticks: u64) -> FrameAdvance {
        if self.speed.is_paused() {
            return FrameAdvance {
                steps: 0,
                alpha: self.accumulator.alpha(),
                dropped_ticks: 0,
            };
        }
        let (scaled, carry) = self.speed.scale_ticks(elapsed_ticks, self.scale_carry);
        self.scale_carry = carry;
        self.accumulator.advance(scaled)
    }

    /// 设置播放倍率（切换不清空累加余量 / 缩放余量，保证确定性连续）。
    pub fn set_speed(&mut self, speed: PlaybackSpeed) {
        self.speed = speed;
    }

    /// 当前播放倍率（只读）。
    pub fn speed(&self) -> PlaybackSpeed {
        self.speed
    }

    /// 当前倍率缩放余量（只读诊断用）。
    pub fn scale_carry(&self) -> u64 {
        self.scale_carry
    }

    /// 当前观看视角（只读）。
    pub fn view(&self) -> &ViewSeat {
        &self.view
    }

    /// 可变借用观看视角，供切换 / 轮转视角。
    pub fn view_mut(&mut self) -> &mut ViewSeat {
        &mut self.view
    }

    /// 观战席位登记（只读）。
    pub fn spectators(&self) -> &SpectatorRegistry {
        &self.spectators
    }

    /// 可变借用观战席位登记，供登记 / 撤销。
    pub fn spectators_mut(&mut self) -> &mut SpectatorRegistry {
        &mut self.spectators
    }

    /// 当前整数节拍余数（只读诊断用）。
    pub fn pending_ticks(&self) -> u64 {
        self.accumulator.pending_ticks()
    }
}

impl Default for ViewingSession {
    fn default() -> Self {
        Self::new([])
    }
}
