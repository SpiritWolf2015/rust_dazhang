//! R12.5 客户端断线重连会话接线与中途加入降级契约（纯表现层只读状态机）。
//!
//! 用户 2026-11-30 拍板把「变速与多视角（R12.3 后半句）、观战 / 断线重连
//! （R12.5）」纳入 1.0。块二十六已落地 `viewing` 三个只读观看状态机，并如实
//! 标注「断线重连客户端会话接线 / 中途加入降级契约属后续块」；本模块承接该
//! 边界，补齐客户端侧的会话生命周期与降级决策。
//!
//! 分工：`w3_net::ReconnectController` 负责网络层「补发帧去重 / 游标推进」，
//! `ClientSession` 负责包的收发与本帧应用；本模块**不重复**这些能力，只维护
//! 客户端会话的**生命周期相位**与**降级契约**：何时允许提交命令、何时降级
//! 为只读观战席位。断线重连 MUST 复用 `w3-net` 既有命令面，MUST NOT 旁路写
//! 权威状态（ADR 0001 / 0004 / 0005）。
//!
//! **降级契约**：中途加入者若拿不到补发帧流（`ReplayUnavailable`），或落后帧
//! 数超过装配层配置的合成阈值（`GapTooLarge`），显式降级为 `DegradedSpectator`
//! ——登记为观战席位、且 `allows_input()` 为 `false`。只读席位提交的普通 /
//! 玩法命令 MUST 由 `NetSessionDriver::enqueue` 显式拒绝（`ClientError::ReadOnly`），
//! MUST NOT 静默本地 `submit_command` / `submit_gameplay_command`（否则两端命令
//! 流不一致导致 desync）。降级后相位为终态，只有 `reset()` 能回到正常对局。
//! 迷雾已探索层等表现层派生不因本模块臆造为「已核」（app.rs 的 Q7 已知限制）。
//!
//! 全部状态表现层专属，本模块不持有 / 不写入 `RtsMatch`，MUST NOT 进入
//! FNV-1a 状态哈希或 `SNAPSHOT_VERSION`（当前 18）定义的快照（ADR 0002 §2、§5）。
//! 全部整数帧号运算、无墙钟 / 无 `f32` / `f64` / 无 `HashMap` 迭代；相同的
//! 事件序列必然产出相同的相位与游标（ADR 0002 §1-4）。阈值一律合成原创整数
//! `[待核]`、不冒充原版数值、不入库（ADR 0001 / 0004）。

use crate::viewing::SpectatorRegistry;

/// 客户端会话生命周期相位（表现层只读）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RejoinPhase {
    /// 正常对局，唯一允许提交命令的相位。
    Active,
    /// 断线，已发起 / 待补发帧流。
    AwaitingResync,
    /// 正在按补发帧流追帧重放。
    CatchingUp,
    /// 降级为只读观战席位（终态，须 `reset()` 恢复）。
    DegradedSpectator,
}

/// 降级原因（诊断用，不进权威状态）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DegradeReason {
    /// 中途加入 / 重连拿不到任何补发帧。
    ReplayUnavailable,
    /// 待追帧数超过装配层配置阈值。
    GapTooLarge,
}

/// 追帧计划决策（由 `plan_catch_up` 返回，供宿主装配）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatchUpDecision {
    /// 进入追帧，`frames` 为待补发帧数。
    Replay { frames: usize },
    /// 显式降级为只读观战席位。
    Degraded(DegradeReason),
}

/// 客户端断线重连 / 中途加入降级控制器（表现层只读、确定性）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RejoinController {
    player_id: u8,
    phase: RejoinPhase,
    /// 下一个待应用的帧号；补发帧流中小于此值的帧一律过滤。
    next_frame: u64,
    /// 追帧目标帧号（`CatchingUp` 期间有效）。
    catch_up_target: u64,
    /// 允许追帧的最大帧数（合成中性阈值，`new` 为 `u64::MAX` 即不因差距降级）。
    max_catchup_frames: u64,
    degrade_reason: Option<DegradeReason>,
    /// 降级席位登记（组合 `viewing` 既有观战状态，不参与命令）。
    spectators: SpectatorRegistry,
}

impl RejoinController {
    /// 构造正常对局控制器；默认阈值 `u64::MAX`（中性：不因落后帧数降级，
    /// 仅无补发帧流时降级），既有活跃对局行为不变。
    pub fn new(player_id: u8, start_frame: u64) -> Self {
        Self::with_max_catchup_frames(player_id, start_frame, u64::MAX)
    }

    /// 由装配层显式配置合成阈值构造（供中途加入降级策略 / 回归使用）。
    pub fn with_max_catchup_frames(
        player_id: u8,
        start_frame: u64,
        max_catchup_frames: u64,
    ) -> Self {
        Self {
            player_id,
            phase: RejoinPhase::Active,
            next_frame: start_frame,
            catch_up_target: start_frame,
            max_catchup_frames,
            degrade_reason: None,
            spectators: SpectatorRegistry::default(),
        }
    }

    /// 当前相位（只读）。
    pub fn phase(&self) -> RejoinPhase {
        self.phase
    }

    /// 本地玩家编号（只读）。
    pub fn player_id(&self) -> u8 {
        self.player_id
    }

    /// 下一个待应用帧号（只读）。
    pub fn next_frame(&self) -> u64 {
        self.next_frame
    }

    /// 追帧目标帧号（只读诊断用）。
    pub fn catch_up_target(&self) -> u64 {
        self.catch_up_target
    }

    /// 允许追帧的最大帧数（只读）。
    pub fn max_catchup_frames(&self) -> u64 {
        self.max_catchup_frames
    }

    /// 配置允许追帧的最大帧数（合成阈值，装配层调用）。
    pub fn set_max_catchup_frames(&mut self, max_catchup_frames: u64) {
        self.max_catchup_frames = max_catchup_frames;
    }

    /// 降级原因（只读；未降级为 `None`）。
    pub fn degrade_reason(&self) -> Option<DegradeReason> {
        self.degrade_reason
    }

    /// 降级观战席位登记（只读）。
    pub fn spectators(&self) -> &SpectatorRegistry {
        &self.spectators
    }

    /// 是否允许提交命令：只有 `Active` 相位允许，其余（待补发 / 追帧 / 降级）
    /// 一律拒绝，避免未对齐帧号或只读席位污染 lockstep 命令流。
    pub fn allows_input(&self) -> bool {
        self.phase == RejoinPhase::Active
    }

    /// 是否已降级为只读观战席位。
    pub fn is_spectator(&self) -> bool {
        self.phase == RejoinPhase::DegradedSpectator
    }

    /// 记录缺帧超时：仅 `Active` 相位转入 `AwaitingResync` 并返回 `true`
    /// （调用方据此发起 `w3_net` 重连请求）；重复超时不重复触发、不重复发包。
    pub fn note_timeout(&mut self, frame: u64) -> bool {
        if self.phase != RejoinPhase::Active {
            return false;
        }
        self.next_frame = frame;
        self.phase = RejoinPhase::AwaitingResync;
        true
    }

    /// 由补发帧号序列制定追帧计划。
    ///
    /// 过滤已应用帧（`< next_frame`）；无有效帧或帧数超过阈值则显式降级，
    /// 否则转入 `CatchingUp` 并记录目标帧号。降级为终态，后续调用保持降级，
    /// 只有 `reset()` 能恢复。不写权威状态、不改帧序。
    pub fn plan_catch_up(&mut self, frame_numbers: &[u64]) -> CatchUpDecision {
        if self.phase == RejoinPhase::DegradedSpectator {
            return CatchUpDecision::Degraded(
                self.degrade_reason
                    .unwrap_or(DegradeReason::ReplayUnavailable),
            );
        }
        let pending: Vec<u64> = frame_numbers
            .iter()
            .copied()
            .filter(|&frame| frame >= self.next_frame)
            .collect();
        if pending.is_empty() {
            self.degrade(DegradeReason::ReplayUnavailable);
            return CatchUpDecision::Degraded(DegradeReason::ReplayUnavailable);
        }
        if (pending.len() as u64) > self.max_catchup_frames {
            self.degrade(DegradeReason::GapTooLarge);
            return CatchUpDecision::Degraded(DegradeReason::GapTooLarge);
        }
        let target = pending.iter().copied().max().expect("pending non-empty");
        self.catch_up_target = target;
        self.phase = RejoinPhase::CatchingUp;
        CatchUpDecision::Replay {
            frames: pending.len(),
        }
    }

    /// 标记某帧已成功应用并推进游标；`CatchingUp` 且达到目标帧时恢复
    /// `Active`。由 `NetSessionDriver` 在 `apply_frame` 成功后接线调用。
    pub fn on_frame_applied(&mut self, frame: u64) {
        self.next_frame = self.next_frame.max(frame.saturating_add(1));
        if self.phase == RejoinPhase::CatchingUp && frame >= self.catch_up_target {
            self.phase = RejoinPhase::Active;
        }
    }

    /// 显式完成追帧（宿主在补发帧流消费完毕后调用）。
    pub fn finish_catch_up(&mut self) {
        if self.phase == RejoinPhase::CatchingUp {
            self.phase = RejoinPhase::Active;
        }
    }

    /// 复位到新对局的正常相位（保留装配层阈值配置）；清空降级原因与观战登记。
    pub fn reset(&mut self, player_id: u8, start_frame: u64) {
        self.player_id = player_id;
        self.phase = RejoinPhase::Active;
        self.next_frame = start_frame;
        self.catch_up_target = start_frame;
        self.degrade_reason = None;
        self.spectators = SpectatorRegistry::default();
    }

    /// 降级为只读观战席位并登记本地席位（内部唯一降级入口）。
    fn degrade(&mut self, reason: DegradeReason) {
        self.phase = RejoinPhase::DegradedSpectator;
        self.degrade_reason = Some(reason);
        self.spectators.register(self.player_id);
    }
}
