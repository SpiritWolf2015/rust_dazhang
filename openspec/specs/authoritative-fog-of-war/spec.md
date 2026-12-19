# authoritative-fog-of-war Specification

## Purpose

本 capability 定义迷雾 / 视野网格作为 `w3-core` 按玩家视角分槽的权威状态契约，以及表现层只读消费该派生、不另立第二套网格的边界，保障联机两端与回放逐帧一致。

## Requirements

### Requirement: 迷雾权威态按玩家视角分槽

迷雾 / 视野网格 / 已探索层 SHALL 为 `w3-core` 唯一状态所有者持有的**权威状态**，按玩家视角（`PlayerId`）分槽、槽位顺序稳定；每帧按固定工作量与稳定 `EntityId` 顺序结算揭示 / 降级 / 已探索层单调累积，MUST NOT 引入 `f32` / `f64` / 墙钟 / 渲染帧率 / 独立随机源（R10.1 / R10.5 / ADR 0002 §2-3）。表现层 SHALL 只读消费权威派生，MUST NOT 另立第二套网格或反写权威状态（R10.5 / §0.3 T3 / 2026-12-18 拍板行）。

#### Scenario: 多视角分槽逐帧确定

- **WHEN** 多个玩家视角同帧推进揭示 / 降级，并与另一实例以相同命令序列交错推进（R10.1 / R10.5 / R13）
- **THEN** 各槽三态网格与已探索层按稳定顺序结算、双实例逐帧 `compute_state_hash()` 与 `first_difference()` 一致，分槽字段变化必改变状态哈希 / 快照内容身份（R10.5 / ADR 0002；验证：`cargo test -p w3-core --test determinism` + 双实例逐帧哈希回归）

#### Scenario: 表现层只读消费不另立网格

- **WHEN** 连续重绘迷雾 HUD / 小地图 / 雾遮罩并与权威态实例比对（R10.1 / R10.5 / R13.6）
- **THEN** 表现层只经只读投影取得权威派生、无 `RtsMatch` 字段写入路径、点击与相机操作 MUST NOT 生成权威命令，逐帧哈希 / 快照字节一致（R10.5 / R13.6 / ADR 0002 §5；验证：`crates/w3-render/tests/isolation.rs` 隔离回归 + 反向验证）；含建筑 / 资源点的选中集合 MUST NOT 生成 `Move`（R1.1 / R1.4）

### Requirement: 迷雾权威态四处同步与版本全套

新增迷雾权威态字段 MUST 同时进入 FNV-1a `compute_state_hash()`、由 `SNAPSHOT_VERSION` 定义的 `capture_snapshot()` / `restore_snapshot()` 与 `first_difference()` 四处同步，并 bump `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 三版本号、旧版本快照 / 回放 / 网络包明确拒绝、golden hash 按新实现连跑两次实跑重取（不沿用旧值）（R10.5 / ADR 0002 §6-8 / ADR 0005 §3）。

#### Scenario: 快照往返与旧版本拒绝

- **WHEN** 在迷雾权威态发生切换的帧边界分别执行四处同步、恢复并注入旧版本快照 / 包（R10.5 / ADR 0002）
- **THEN** 恢复后逐帧哈希与原实例一致、`first_difference()` 能定位迷雾分槽字段差异，旧版本按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移（R10.5 / ADR 0002 §7；验证：快照往返 + 旧版本拒绝回归 + golden hash 重取 + `determinism` 全绿）

### Requirement: 迷雾权威态回归反向验证

涉及迷雾权威态 / 分槽 / 哈希 / 快照的新增回归 MUST 证明缺陷态失败、修复态通过；仅「全绿」MUST NOT 视为完成（`CODEBUDDY.md §5` 形态① / ②）。

#### Scenario: 缺陷态必失败

- **WHEN** 刻意改坏被测代码（如让分槽字段漏进哈希 / 快照、把揭示顺序改成不稳定顺序）
- **THEN** 内容身份敏感性与 `first_difference()` 回归必失败、恢复后必通过，并保留命令输出或测试内反例元断言防恒真（R10.5 / ADR 0002；验证：A-B 对照输出 + 元断言）
