## ADDED Requirements

### Requirement: 双 AI 开局批两条 `SetAi` 与房间路径接线

系统 SHALL 让冻结开局批在帧 0 一次性携带两条 `SetAi`（两条不同 `player_id`、稳定 `ExecuteFrame` / `PlayerId` / `Sequence`），`lan_launch` / `war3_lan` 房间路径 MUST 把这两条命令与已解析种族 / 难度 / seed 的冻结开局身份同源装配；未分配 / 中立目标 MUST NOT 开启、错席关闭 MUST NOT 清除他席，双真人形态 MUST NOT 发 `SetAi`。两条 `SetAi` MUST 沿用既有 `SetAi` 目标校验与 `validate_gameplay_command` 同源校验，MUST NOT 绕过 `step()` 旁路写入、MUST NOT 把 AI 决策作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流；多目标权威态的哈希 / 快照 / 恢复 / `first_difference()` 四处同步与 `SNAPSHOT_VERSION`（当前 29，本批由子 change 2 bump 30）由该子 change 承接。业务规则 `R12.7` / `R12.2` / `R12.4` / `R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`openwar3/docs/melee-ai.md:365-387`、`vera20k/src/net/lockstep.rs:454-484` 作只读对照。

#### Scenario: 两条 SetAi 稳定序与同源校验

- **WHEN** 以 `lan_launch` / `war3_lan` 房间路径装配双 AI 开局并读取帧 0 冻结批
- **THEN** 帧 0 MUST 只含两条 `SetAi`、两条 `player_id` 不同且按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序，经既有 `SetAi` 目标校验与 `validate_gameplay_command` 同源校验；未分配 / 中立目标 MUST NOT 开启、错席关闭 MUST NOT 清除他席（`R12.7` / `R12.4`）

#### Scenario: 决策源唯一与回放一致

- **WHEN** 两端以同一冻结开局批推进若干帧并回放同一命令序列
- **THEN** 各端 `run_ai` 重算两席、逐帧 `compute_state_hash()` 与 `capture_snapshot()` 相等、`first_difference()` 为 `None`；联机 `CommandBatch` / 回放字节 MUST 不含 AI 决策或脚本字节，双真人形态 MUST 无 AI 目标（§0.3 T5 / `R12.2`）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「两条 `SetAi` 同一 `player_id`」「顺序不稳定」「AI 决策注入 `CommandBatch`」「错席关闭清除他席」「绕过 `step()` 旁路写入」缺陷态
- **THEN** 对应回归 MUST 在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.4` / `R12.7`），证据可重现
