# Spec Delta

## ADDED Requirements

### Requirement: 联机会话驱动复用同一 ClientApp 呈现管线

系统 SHALL 让 `NetSessionDriver<T: Transport>` 经既有 `StepDriver` 接缝接进 `ClientApp::new`，与本地 `FixedStepClient` 共用同一 `Scene` / `GpuContext` / `Camera` / `FrameProducer` 呈现管线，不出现第二套呈现代码与第二份 `RtsMatch` 权威状态；联机下唯一模拟推进点仍是 `w3_net::apply_frame`，`FrameAccumulator` 只作整数 tick → 帧预算换算（ADR 0002 §2-3 / ADR 0005 / R12.2）。

#### Scenario: 本地与联机呈现管线共用（ADR 0002 §5）

- **WHEN** 以 `NetSessionDriver` 装配 `ClientApp` 并与本地 `FixedStepClient` 装配对比
- **THEN** 两者经同一 `StepDriver::advance_ticks` / `view` / `snapshot` 接缝呈现；联机 `advance_ticks` 内绝不直接调用 `sim.step()`、每帧恰好一次 `apply_frame`；表现层状态不进权威状态 / 哈希 / 快照

#### Scenario: 既有 new 签名零退化（ADR 0002）

- **WHEN** 新增带冻结定义的装配入口后重跑 `tests/lockstep.rs` / `tests/rejoin_fallback.rs`
- **THEN** 既有 `NetSessionDriver::new` / `ClientApp::new` 签名行为不变、A 组集成夹具逐字节零退化
