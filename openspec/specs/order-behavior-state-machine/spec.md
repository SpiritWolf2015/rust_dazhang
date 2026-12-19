# order-behavior-state-machine Specification

## Purpose

本规范定义订单执行器归属校验与 `COrder → CBehavior` 逐帧行为状态机的确定性契约，保证联机两端在相同命令序列下相位、行为与状态哈希一致。

## Requirements

### Requirement: 订单执行器归属校验

每条玩家命令 SHALL 在 `submit_command` 与目标帧执行时各经一次订单执行器归属校验：存活、在场、归属、可行动性（含眩晕 / 中立登记）与可移动性资格；接收 MUST NOT 等同于执行成功，校验失败 MUST NOT 留下部分权威状态变更，且 MUST NOT 用单位名白名单替代定义层资格（R1.3 / R1.4 / R13.6 / ADR 0002）。

#### Scenario: 不可移动实体不进入 Move 行为

- **WHEN** 框选含金矿 / 树木 / 主基地等建筑与资源点的编队并下达群体 `Move`（R1.4 / R13）
- **THEN** 只为可移动单位生成命令、不可移动者不改变位置且不影响其余单位落点分配；执行帧二次校验仍拒绝越权订单，失败不写入部分状态（R1.4 / R13.6；验证：`cargo test -p w3-core` 的 R1.4 回归 + 反向验证）

#### Scenario: 越权订单显式失败

- **WHEN** 目标帧到来时单位已死亡 / 易主 / 处于眩晕，订单仍位于队列
- **THEN** 该订单被丢弃且唯一状态所有者不产生部分变更，双实例 `compute_state_hash()` 与 `first_difference()` 一致（R1.3 / ADR 0002；验证：双实例逐帧哈希回归）

### Requirement: 逐帧行为状态机

系统 SHALL 在既有 30 Hz 整数帧内以「订单归属校验 → 目标解析 → `BehaviorBegin` → `BehaviorUpdate` → 帧递增」固定相位序列推进 `COrder → CBehavior` 逐帧状态机；当前行为与订单队列 MUST 为权威状态，按稳定 `EntityId` 顺序结算，行为切换只由 `w3-core` 唯一状态所有者写入，表现层 MUST NOT 反写（R1.3 / R13 / R5 / ADR 0002）。

#### Scenario: 相位序列与稳定顺序

- **WHEN** 两个实例在同一帧收到相同命令批并按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序执行（R13 / ADR 0002）
- **THEN** 相位序列与 `ORDER_SKELETON_PHASES` 一致、无 delta / 墙钟 / 渲染帧率 / `f32` / `f64`，行为切换按稳定 `EntityId` 序发生，逐帧状态哈希一致（R13；验证：`cargo test -p w3-core --test determinism -- --nocapture`）

#### Scenario: 行为状态进入哈希与快照

- **WHEN** 当前行为 / 订单队列发生切换并分别执行 `compute_state_hash()`、`capture_snapshot()` / `restore_snapshot()`、`first_difference()`
- **THEN** 新增权威字段同时进入四处同步，恢复后逐帧哈希与原实例一致，旧版本快照在解码 payload 前明确拒绝（R1.3 / R13 / ADR 0002；验证：快照往返 + golden hash 重取 + `determinism` 全绿）

### Requirement: 行为状态机回归反向验证

涉及 `w3-core` 权威状态 / 帧序 / 命令排序 / 状态哈希 / 快照的新增回归 MUST 证明缺陷态失败、修复态通过；仅「全绿」MUST NOT 视为完成（`CODEBUDDY.md §5` 形态① / ②）。

#### Scenario: 缺陷态必失败

- **WHEN** 刻意改坏被测代码（如去掉执行帧二次校验、把行为切换改成不稳定顺序、或让某字段漏进哈希）
- **THEN** 对应回归测试必失败、恢复后必通过，并保留命令输出或测试内反例元断言防恒真（R13 / ADR 0002；验证：A-B 对照输出 + 元断言）
