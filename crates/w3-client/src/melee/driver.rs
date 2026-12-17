//! `MeleeDriver`：包装 `FixedStepClient`，注入 AI 外部命令与胜负检测
//! （design D1 / D3）。
//!
//! 本结构只经两个公开提交入口入队命令，不持有第二份对局状态；AI 脚本
//! 与「敌方主城消失 → `Leave`」检测都是装配层逻辑，`w3-core` 零改动。
//! 胜负由既有 `resolve_victory` 在内核既定帧阶段结算。
//!
//! 批次 A（change `p20-fnv-melee-rewrite`）：把「敌方主城 `EntityId`」与
//! 「AI 外部命令脚本」从 `MeleeSetup` 解耦为显式装配输入，建立 FNV 可玩
//! 对局的装配接缝；`from_real_match` 不依赖 12 个合成开局 ID，
//! `definitions()` 暴露当前对局 `FrozenDefinitions` 只读句柄作唯一查表源。

use w3_core::{
    EntityId, Event, Frame, FrozenDefinitions, GameplayCommand, GameplayCommandKind, Snapshot,
    WorldView,
};
use w3_render::FrameProducer;

use crate::accumulator::FrameAdvance;
use crate::app::{ClientError, StepDriver};
use crate::client::FixedStepClient;
use crate::input::ClientCommand;
use crate::melee::ai::AiScript;
use crate::melee::setup::{AI_PLAYER, MeleeSetup};

/// `Leave` 命令使用的高位序列，避免与 AI 脚本序列冲突。
const LEAVE_SEQUENCE: u32 = 1_000_000;

/// 本地一局 Melee 的 `StepDriver` 实现。
pub struct MeleeDriver {
    inner: FixedStepClient,
    ai_hall: u64,
    defeat_submitted: bool,
}

impl MeleeDriver {
    /// A 组合成夹具兼容入口：敌方主城 ID 由 `setup.ai_hall`（该 fixture
    /// 的开局摆放记录）给出，AI 命令由 `AiScript::new` 按冻结帧一次性生成。
    ///
    /// 签名与行为保持不变，`tests/melee_loop.rs` /
    /// `tests/melee_loop_stages.rs` 等 A 组夹具回归不退化
    /// （`decision-memo.md` C11）。
    pub fn new(inner: FixedStepClient, setup: &MeleeSetup, horizon_frames: u64) -> Self {
        let commands = AiScript::new(setup, horizon_frames).commands;
        Self::assemble(inner, setup.ai_hall.value(), commands)
    }

    /// FNV 可玩对局装配接缝（单路径 FNV，`decision-memo.md` C11 B 组）。
    ///
    /// `enemy_hall` MUST 由装配层按当前对局真实摆放派生——`EntityView`
    /// 无 `def_id` 字段、真实摆放 `Spawn` 恒为 `unit_def: 0`，故主城身份
    /// 只能在装配层按摆放记录确定，MUST NOT 硬编码 12 个合成开局 ID、
    /// MUST NOT 引用合成段常量。`ai_commands` 是外部
    /// 帧冻结命令脚本，全部带固定 `ExecuteFrame` / `PlayerId` / `Sequence`。
    /// 本入口不依赖 `MeleeSetup`，供 `create_real_match` 装配的可玩窗口使用。
    pub fn from_real_match(
        inner: FixedStepClient,
        enemy_hall: EntityId,
        ai_commands: Vec<GameplayCommand>,
    ) -> Self {
        Self::assemble(inner, enemy_hall.value(), ai_commands)
    }

    /// 当前对局 `FrozenDefinitions` 的只读句柄（D1 唯一查表源）。
    ///
    /// 从 `inner.sim()` 读取而非装配期另收参数，保证与权威对局同源、
    /// 物理上不可能混用两套定义（spec「空间混用被显式拒绝」Scenario）。
    /// 供下游 `AiScript` / 命令卡 / HUD 按分类登记查表。
    pub fn definitions(&self) -> &FrozenDefinitions {
        self.inner.sim().definitions()
    }

    /// 装配核心：全部 AI 外部命令在开局**一次性入队**，带固定的
    /// `ExecuteFrame` / `PlayerId` / `Sequence`，由内核按帧冻结执行
    /// （ADR 0002）。这样命令提交时机与 `advance_ticks` 的墙钟调用粒度
    /// 无关，不同刷新率 / 卡顿下逐帧状态哈希一致；重放注入同一脚本即可
    /// 复现。敌方主城 ID 由调用方按对局真实摆放派生后传入。
    fn assemble(
        inner: FixedStepClient,
        enemy_hall: u64,
        ai_commands: Vec<GameplayCommand>,
    ) -> Self {
        let mut driver = Self {
            inner,
            ai_hall: enemy_hall,
            defeat_submitted: false,
        };
        for command in ai_commands {
            if let Err(error) = driver.inner.submit_gameplay_command(command) {
                log::warn!(target: "w3_client", "ai command rejected: error={}", error);
            }
        }
        driver
    }

    /// 只读驱动句柄，供确定性验收读取状态哈希与快照。
    pub fn sim(&self) -> &w3_core::RtsMatch {
        self.inner.sim()
    }
}

impl StepDriver for MeleeDriver {
    fn advance_ticks(&mut self, elapsed_ticks: u64) -> FrameAdvance {
        let ai_hall = self.ai_hall;
        let mut defeat_submitted = self.defeat_submitted;
        // 每个逻辑帧 `step()` 之前检测敌方主城是否仍存活：一旦消失，按当前
        // 冻结帧号提交 `Leave`，由既有 `resolve_victory` 结算。逐帧检测避免
        // 一次推进多帧时把结算帧号绑定到墙钟调用粒度。
        let plan = self.inner.advance_with_hook(elapsed_ticks, |sim| {
            if defeat_submitted {
                return;
            }
            let view = sim.read_view();
            // 开局尚未执行 Spawn 时视图为空，不能据此判定主城被毁。
            if view.entities.is_empty() {
                return;
            }
            if view.entities.iter().any(|e| e.id == ai_hall && e.alive) {
                return;
            }
            let frame = Frame::new(view.tick.saturating_add(1));
            let command = GameplayCommand::new(
                frame,
                AI_PLAYER,
                LEAVE_SEQUENCE,
                GameplayCommandKind::Leave { player: AI_PLAYER },
            );
            if let Err(error) = sim.submit_gameplay_command(command) {
                log::warn!(target: "w3_client", "ai leave rejected: error={}", error);
            }
            defeat_submitted = true;
        });
        self.defeat_submitted = defeat_submitted;
        plan
    }

    fn enqueue(&mut self, command: ClientCommand) -> Result<(), ClientError> {
        StepDriver::enqueue(&mut self.inner, command)
    }

    fn authority_movability(&self, view: &WorldView) -> Option<crate::input::MovabilityMap> {
        crate::app::authority_movability(self.inner.sim(), view)
    }

    fn view(&self) -> WorldView {
        self.inner.sim().read_view()
    }

    fn snapshot(&self) -> Snapshot {
        self.inner.sim().capture_snapshot()
    }
}

impl FrameProducer for MeleeDriver {
    fn next_frame(&mut self) -> (WorldView, Vec<Event>) {
        FrameProducer::next_frame(&mut self.inner)
    }

    fn interpolation_alpha(&self) -> f32 {
        self.inner.alpha()
    }
}

#[cfg(test)]
#[path = "driver_tests.rs"]
mod tests;
