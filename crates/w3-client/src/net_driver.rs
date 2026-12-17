//! 联机会话适配器（tasks 8.1–8.5、design D6、ADR 0005）。
//!
//! 把 `w3_net::ClientSession<T>` 适配成批次 B 定义的 [`StepDriver`] 接缝，
//! 从而与本地 [`FixedStepClient`] 共用同一 [`ClientApp`] / `Scene` /
//! `GpuContext` / `Camera` / `FrameProducer` 呈现管线，不出现第二套呈现
//! 代码，也不出现第二份 `RtsMatch` 权威状态。
//!
//! **双 `step()` 规避（批次 C 最高风险点，design D6）**：
//! - 本地模式：[`FixedStepClient::advance`] 由纯整数累加器换算出整数帧数，
//!   逐个调用**无参** `RtsMatch::step()`；
//! - 联机模式：本适配器**绝不直接调用 `sim.step()`**。唯一的模拟推进点是
//!   [`w3_net::apply_frame`]：它在**恰好一次**无参 `sim.step()` 之前，把一帧
//!   内的普通 `Command` 与玩法 `GameplayCommand` 按统一稳定键归并排序后
//!   全部提交，随后返回 `compute_state_hash()`，不新增第二个推进点。
//! - 联机下的 [`FrameAccumulator`] 只做整数 tick → 整数帧预算换算与表现层
//!   `alpha` 余数，MUST NOT 推进模拟。两条路径按 `StepDriver` 实现二选一，
//!   在任何一次 `advance_ticks` 中绝不叠加。
//!
//! 节拍隔离（ADR 0002 §2、design D6）：节拍源仍是 `ClientApp::about_to_wait`
//! 的 `HostClock` 整数 tick；网络包到达 / 抖动 / 重传 / 乱序 / 断线恢复
//! 只经 `poll()` 把权威帧命令排入就绪队列，MUST NOT 驱动累加器、改 `step()`
//! 次数或改命令排序。缺输入按帧边界等待（不按墙钟补帧、不无限阻塞），
//! `FrameScheduler` 超时语义不变，超时以英文结构化日志明确报告。
//!
//! 命令排序：`apply_frame` 内部按统一稳定键
//! `ExecuteFrame → PlayerId → Sequence → type_tag` 归并两类命令（固定
//! `type_tag`：`Simulation=0` / `Gameplay=1`，只作并列键的确定性判别）：
//! 普通命令经 `submit_command`、玩法命令经 `submit_gameplay_command`，两类
//! 队列各自的 `arrival` 在每个客户端一致。联机键鼠的普通命令与玩法命令
//! 都只经 `ClientSession::submit_input` 走上行广播，MUST NOT 本地静默
//! `submit_command` / `submit_gameplay_command`（否则两端命令流不一致 desync）。
//!
//! R12.5 客户端会话接线（块二十七）：本驱动另持有一个表现层只读
//! [`RejoinController`]，维护「正常对局 / 待补发 / 追帧 / 降级观战」生命周期。
//! 只有 `Active` 相位允许 `enqueue` 提交命令；断线 `request_resync()` 转入
//! 待补发、补发帧计划经 `plan_catch_up` 决策（无补发或落后过大显式降级为
//! 只读观战席位）、`apply_frame` 成功的帧经 `on_frame_applied` 推进游标并在
//! 追帧完成时恢复。降级 / 待补发 / 追帧期间的命令 MUST 显式以
//! `ClientError::ReadOnly` 拒绝，MUST NOT 静默本地代跑（ADR 0002 / 0005）。
//! 该控制器不持有 / 不写入 `RtsMatch`、不进状态哈希 / 快照。

use w3_core::{Event, FrozenDefinitions, MatchConfig, RtsMatch, Snapshot, StaticWorld, WorldView};
use w3_net::session::ApplyStatus;
use w3_net::{ClientSession, FrameCommands, NetError, Transport, apply_frame};
use w3_render::FrameProducer;

use crate::accumulator::{FrameAccumulator, FrameAdvance, LOGIC_FPS};
use crate::app::{ClientError, StepDriver};
use crate::input::ClientCommand;
use crate::rejoin::{CatchUpDecision, RejoinController};

/// 本地与联机共用的呈现管线驱动（联机实现）。
///
/// 持有唯一 `RtsMatch` 权威写入者；`ClientSession` 只编排输入命令与校验值，
/// 不持有模拟（见 `w3-net/src/session.rs` 契约）。`applied_trace` 是纯表现层
/// 诊断数据，MUST NOT 进入状态哈希或快照。
pub struct NetSessionDriver<T: Transport> {
    sim: RtsMatch,
    session: ClientSession<T>,
    accumulator: FrameAccumulator,
    applied_trace: Vec<(u64, u64)>,
    /// 已应用的权威帧命令流（回放 / 诊断用，与 `apply_frame` 同源）。
    /// 纯表现层诊断数据，MUST NOT 进入状态哈希 / 快照 / `first_difference()`。
    applied_frames: Vec<FrameCommands>,
    timeout_reported: bool,
    /// 连续 `apply_frame` 失败次数（v18 成功提交游标诊断，纯表现层）。
    apply_failures: u32,
    /// R12.5 客户端重连 / 降级生命周期（表现层只读，默认正常对局）。
    rejoin: RejoinController,
}

/// 同一帧允许的安全重试次数；超过即终止，不带部分入队的权威状态继续。
const MAX_APPLY_RETRIES: u32 = 1;

impl<T: Transport> NetSessionDriver<T> {
    /// 用冻结的 `logic_fps = 30` 创建本地权威状态，并接管一个联机会话。
    pub fn new(
        seed: u64,
        content_hash: u64,
        world: StaticWorld,
        session: ClientSession<T>,
    ) -> Self {
        let config = MatchConfig {
            seed,
            logic_fps: LOGIC_FPS,
            content_hash,
        };
        // 默认正常对局：本地玩家编号与起始帧取自会话游标（与 w3-net 同源）。
        let rejoin = RejoinController::new(session.player_id(), session.scheduler().next_frame());
        Self {
            sim: RtsMatch::create_with_world(config, world),
            session,
            accumulator: FrameAccumulator::new(),
            applied_trace: Vec::new(),
            applied_frames: Vec::new(),
            timeout_reported: false,
            apply_failures: 0,
            rejoin,
        }
    }

    /// 用真实导出冻结定义装配联机对局（`p23-lan-playable-window` 组 1 / design D2）。
    ///
    /// 与 [`Self::new`] 并列的新增装配入口：内部改用
    /// [`RtsMatch::create_with_definitions`] 注入 `StaticWorld` /
    /// `FrozenDefinitions` / `combine_content_hash` 产出的 `content_hash`，
    /// 使联机两端以相同冻结定义与相同开局命令夹具构造权威状态；`defs_hash`
    /// 与 `content_hash` 进快照头部校验（ADR 0002 §6-8 / ADR 0004）。
    /// 既有 `new` 的 `create_with_world` 路径逐字节不变，A 组
    /// `tests/lockstep.rs` / `tests/rejoin_fallback.rs` 零退化。
    /// 本入口只装配权威状态，不改变 `StepDriver` / `FrameProducer` 契约，
    /// 唯一模拟推进点仍是 `w3_net::apply_frame`（ADR 0005 §4）。
    pub fn with_definitions(
        seed: u64,
        content_hash: u64,
        world: StaticWorld,
        defs: FrozenDefinitions,
        session: ClientSession<T>,
    ) -> Self {
        let config = MatchConfig {
            seed,
            logic_fps: LOGIC_FPS,
            content_hash,
        };
        let rejoin = RejoinController::new(session.player_id(), session.scheduler().next_frame());
        Self {
            sim: RtsMatch::create_with_definitions(config, world, defs),
            session,
            accumulator: FrameAccumulator::new(),
            applied_trace: Vec::new(),
            applied_frames: Vec::new(),
            timeout_reported: false,
            apply_failures: 0,
            rejoin,
        }
    }

    /// 只读权威句柄（验收用）；类型系统只给出 `&RtsMatch`，无法写入字段。
    pub fn sim(&self) -> &RtsMatch {
        &self.sim
    }

    /// 只读会话句柄（校验值 / 调度器 / 重连游标诊断）。
    pub fn session(&self) -> &ClientSession<T> {
        &self.session
    }

    /// 可写会话句柄（供宿主注入权威帧包 / 发起重同步）。
    pub fn session_mut(&mut self) -> &mut ClientSession<T> {
        &mut self.session
    }

    /// 只读重连 / 降级生命周期句柄（验收用，表现层只读）。
    pub fn rejoin(&self) -> &RejoinController {
        &self.rejoin
    }

    /// 可写重连 / 降级生命周期句柄（供宿主配置阈值 / 复位 / 推进追帧）。
    pub fn rejoin_mut(&mut self) -> &mut RejoinController {
        &mut self.rejoin
    }

    /// 由补发帧号序列制定追帧计划（宿主收到 `ResyncReplay` 后调用）。
    /// 无补发或落后过大时显式降级为只读观战席位、后续命令被拒绝。
    pub fn plan_catch_up(&mut self, frame_numbers: &[u64]) -> CatchUpDecision {
        self.rejoin.plan_catch_up(frame_numbers)
    }

    /// 已应用的冻结帧 `(frame, compute_state_hash())` 序列（表现层诊断）。
    pub fn applied_trace(&self) -> &[(u64, u64)] {
        &self.applied_trace
    }

    /// 已应用的权威帧命令流（`Replay` 的唯一命令真值源，与 `apply_frame` 同源）。
    /// 纯表现层诊断数据，MUST NOT 进入状态哈希 / 快照。
    pub fn applied_frames(&self) -> &[FrameCommands] {
        &self.applied_frames
    }

    /// 当前表现层插值系数，只来自累加器余数。
    pub fn alpha(&self) -> f32 {
        self.accumulator.alpha()
    }

    /// v18 应用提交状态（诊断 / 验收用；取出 / 入队 / ACK 都不冒充成功提交）。
    pub fn apply_status(&self) -> ApplyStatus {
        self.session.apply_status()
    }

    /// 已绑定的本席（Melee Welcome）；普通联机夹具返回 `None`。
    ///
    /// 驱动 / 恢复相位的身份只从会话的 Welcome 绑定读取，不从 CLI 标签、
    /// 构造期捕获值或包到达顺序派生（P25 / D1 / D4）。
    pub fn bound_seat(&self) -> Option<u8> {
        self.session
            .melee()
            .and_then(w3_net::melee::MeleeSeatBinding::seat)
    }

    /// 断线恢复：由宿主在 `FrameScheduler` 超时后显式调用。
    /// 只发重连包，MUST NOT 驱动累加器或改变 `step()` 次数。
    pub fn request_resync(&mut self) -> Result<(), NetError> {
        let result = self.session.request_resync();
        if result.is_ok() {
            // 发包成功后才把客户端生命周期转入待补发，避免失败态误锁命令。
            self.rejoin
                .note_timeout(self.session.scheduler().next_frame());
        }
        if let Err(error) = &result {
            log::warn!(target: "w3_client", "resync request failed: error={}", error);
        }
        self.timeout_reported = false;
        result
    }

    /// 轮询网络（只把权威帧命令排入就绪队列，不推进模拟）。
    fn poll_network(&mut self) {
        if let Err(error) = self.session.poll() {
            log::warn!(target: "w3_client", "network poll failed: error={}", error);
        }
    }

    /// 按整数帧预算消费已冻结帧；**唯一**的模拟推进点。
    ///
    /// 每个预算帧恰好对应一个 `pop_ready()` 冻结帧，经 `apply_frame` 完成
    /// 「两类命令统一稳定键归并 → 全部 `submit_command` /
    /// `submit_gameplay_command` → 恰好一次无参 `step()`」。
    /// 缺输入时本帧不推进（按帧边界等待），不按墙钟补帧、不无限阻塞。
    fn consume_ready_frames(&mut self, budget: u32) {
        for _ in 0..budget {
            let Some(frame) = self.session.pop_ready() else {
                break;
            };
            match apply_frame(&mut self.sim, &frame.commands, &frame.gameplay) {
                Ok(hash) => {
                    // v18：只在 `apply_frame` 成功后确认提交游标；ACK / 入队 /
                    // `pop_ready()` 都不冒充应用（D4）。确认失败即终止该局，
                    // 不能在部分入队的权威状态上继续。
                    if let Err(error) = self.session.confirm_applied(frame.frame) {
                        log::error!(
                            target: "w3_client",
                            "apply confirmation failed: frame={} error={}",
                            frame.frame,
                            error,
                        );
                        let reason = format!(
                            "reason=confirm_applied_failed frame={} error={error}",
                            frame.frame
                        );
                        if let Err(terminated) = self.session.terminate_apply(&reason) {
                            log::warn!(
                                target: "w3_client",
                                "apply termination failed: frame={} error={}",
                                frame.frame,
                                terminated,
                            );
                        }
                        break;
                    }
                    self.apply_failures = 0;
                    // ADR 0005：逐帧上报状态哈希（`apply_frame` 返回的正是
                    // `compute_state_hash()`），不传输游戏状态。
                    if let Err(error) = self.session.report_checksum(frame.frame, hash) {
                        log::warn!(
                            target: "w3_client",
                            "checksum report failed: frame={} error={}",
                            frame.frame,
                            error,
                        );
                    }
                    // 只把实际成功应用的帧记入诊断 / 回放真值源。
                    self.applied_trace.push((frame.frame, hash));
                    self.applied_frames.push(frame.clone());
                    // 追帧生命周期：成功应用的帧推进只读游标，达到目标时恢复 Active。
                    self.rejoin.on_frame_applied(frame.frame);
                }
                Err(error) => {
                    // 显式失败：以英文结构化日志报告两类命令数，MUST NOT 静默跳过该帧。
                    log::warn!(
                        target: "w3_client",
                        "lockstep frame rejected: frame={} commands={} gameplay={} error={}",
                        frame.frame,
                        frame.commands.len(),
                        frame.gameplay.len(),
                        error,
                    );
                    let reason = format!(
                        "reason=apply_frame_failed frame={} commands={} gameplay={} error={error}",
                        frame.frame,
                        frame.commands.len(),
                        frame.gameplay.len(),
                    );
                    if let Err(failure) = self.session.fail_apply(frame.frame, &reason) {
                        log::error!(
                            target: "w3_client",
                            "apply failure registration failed: frame={} error={}",
                            frame.frame,
                            failure,
                        );
                    }
                    self.apply_failures = self.apply_failures.saturating_add(1);
                    // 只有能从最后成功状态安全重试才恢复；否则明确终止并诊断
                    // （D4：不能在部分入队的权威状态上继续）。
                    if self.apply_failures > MAX_APPLY_RETRIES {
                        let reason = format!(
                            "reason=unsafe_apply_retry frame={} failures={}",
                            frame.frame, self.apply_failures
                        );
                        if let Err(terminated) = self.session.terminate_apply(&reason) {
                            log::warn!(
                                target: "w3_client",
                                "apply termination failed: frame={} error={}",
                                frame.frame,
                                terminated,
                            );
                        }
                    } else if let Err(recover) = self.session.recover_apply() {
                        log::error!(
                            target: "w3_client",
                            "apply recovery failed: frame={} error={}",
                            frame.frame,
                            recover,
                        );
                    }
                    break;
                }
            }
        }
    }

    /// 构造期尚未收到 Welcome 时，绑定后把只读重连生命周期对齐本席。
    ///
    /// 只在正常对局且尚无成功应用帧时生效；`RejoinController::reset` 不改变
    /// 权威状态、不改帧序 / 命令排序，重复 Welcome 得到同一席位时不调用。
    fn sync_bound_seat(&mut self) {
        let Some(seat) = self.bound_seat() else {
            return;
        };
        if self.rejoin.phase() == crate::rejoin::RejoinPhase::Active
            && self.applied_frames.is_empty()
            && self.rejoin.player_id() != seat
        {
            self.rejoin
                .reset(seat, self.session.scheduler().next_frame());
        }
    }

    /// 推进网络内部 tick（重传 / 缺帧超时），不触碰 `RtsMatch`。
    fn tick_network(&mut self) {
        match self.session.tick() {
            Ok(true) => {
                if !self.timeout_reported {
                    log::warn!(
                        target: "w3_client",
                        "frame input timeout: frame={} action=request_resync",
                        self.session.scheduler().next_frame(),
                    );
                    self.timeout_reported = true;
                }
            }
            Ok(false) => self.timeout_reported = false,
            Err(error) => {
                log::warn!(target: "w3_client", "network tick failed: error={}", error);
            }
        }
    }
}

impl<T: Transport> FrameProducer for NetSessionDriver<T> {
    /// 只交出当前只读视图与事件拷贝，MUST NOT 推进模拟。
    fn next_frame(&mut self) -> (WorldView, Vec<Event>) {
        (self.sim.read_view(), self.sim.drain_events())
    }

    /// 表现层插值系数，只来自固定累加器的整数余数。
    fn interpolation_alpha(&self) -> f32 {
        self.accumulator.alpha()
    }
}

impl<T: Transport> StepDriver for NetSessionDriver<T> {
    /// 按整数 tick 换算帧预算并消费就绪帧。
    ///
    /// 本地模式由累加器直接 `step()`；本联机实现**不**调用 `step()`，
    /// 把推进完全交给 [`w3_net::apply_frame`]。累加器只产出一个整数帧
    /// 预算与表现层 `alpha`，二者绝不叠加。
    fn advance_ticks(&mut self, elapsed_ticks: u64) -> FrameAdvance {
        // 0) Welcome 绑定身份前不捕获标签；绑定后仅同步一次驱动 / 恢复
        //    相位的 `player_id`，重复 Welcome 不 rebase、不清游标（D1 / D4）。
        self.sync_bound_seat();
        // 1) 纯整数累加器：tick → 帧预算 + 表现层 alpha（不推进模拟）。
        let plan = self.accumulator.advance(elapsed_ticks);
        // 2) 网络包到达只填充就绪队列，MUST NOT 驱动累加器或改帧序。
        self.poll_network();
        // 3) 帧预算 → 已冻结帧 → apply_frame（唯一模拟推进点，内部一次 step）。
        self.consume_ready_frames(plan.steps);
        // 4) 网络 tick（重传 / 超时），不触碰 RtsMatch。
        self.tick_network();
        plan
    }

    /// 联机键鼠的普通命令与玩法命令都只走 `ClientSession::submit_input`
    /// 上行广播（同一 `CommandBatch` 的两类子批），MUST NOT 本地静默
    /// `submit_command` / `submit_gameplay_command`（否则两端命令流不一致
    /// 导致 desync，ADR 0002）。上行失败以英文结构化日志明确报告并显式
    /// 返回 `ClientError`，不静默降级、不本地代跑。
    fn enqueue(&mut self, command: ClientCommand) -> Result<(), ClientError> {
        // R12.5 只读门：待补发 / 追帧 / 降级观战席位 MUST 显式拒绝命令，
        // 绝不静默本地代跑（否则两端命令流不一致导致 desync）。
        if !self.rejoin.allows_input() {
            log::warn!(
                target: "w3_client",
                "input rejected in read-only session: phase={:?} player={}",
                self.rejoin.phase(),
                self.rejoin.player_id(),
            );
            return Err(ClientError::ReadOnly);
        }
        // v18 Melee：输入身份 MUST 是本席，包帧 MUST 等于命令 `ExecuteFrame`；
        // 不从敌方 / 中立 / CLI 标签派生可发命令主体（D2 / D4 / R13.6）。
        let command_seat = match &command {
            ClientCommand::Simulation(value) => value.player_id,
            ClientCommand::Gameplay(value) => value.player_id,
        };
        if let Some(seat) = self.bound_seat() {
            if command_seat != seat {
                log::warn!(
                    target: "w3_client",
                    "input identity mismatch: bound_seat={} command_player={} action=reject",
                    seat,
                    command_seat,
                );
                return Err(ClientError::Network);
            }
        }
        match command {
            ClientCommand::Simulation(command) => {
                let frame = command.execute_frame.value();
                match self.session.submit_input(frame, &[command], &[]) {
                    Ok(()) => Ok(()),
                    Err(error) => {
                        log::warn!(
                            target: "w3_client",
                            "input uplink failed: frame={} player={} error={}",
                            frame,
                            command.player_id,
                            error,
                        );
                        Err(ClientError::Network)
                    }
                }
            }
            ClientCommand::Gameplay(command) => {
                // 玩法命令只经上行广播进入权威帧批，MUST NOT 本地静默
                // `submit_gameplay_command`（否则两端命令流不一致导致 desync）。
                let frame = command.execute_frame.value();
                match self.session.submit_input(frame, &[], &[command]) {
                    Ok(()) => Ok(()),
                    Err(error) => {
                        log::warn!(
                            target: "w3_client",
                            "gameplay input uplink failed: frame={} player={} error={}",
                            frame,
                            command.player_id,
                            error,
                        );
                        Err(ClientError::Network)
                    }
                }
            }
        }
    }

    fn authority_movability(&self, view: &WorldView) -> Option<crate::input::MovabilityMap> {
        crate::app::authority_movability(&self.sim, view)
    }

    fn view(&self) -> WorldView {
        self.sim.read_view()
    }

    fn snapshot(&self) -> Snapshot {
        self.sim.capture_snapshot()
    }

    fn bound_seat(&self) -> Option<u8> {
        NetSessionDriver::bound_seat(self)
    }
}

#[cfg(test)]
#[path = "net_driver_tests.rs"]
mod tests;
