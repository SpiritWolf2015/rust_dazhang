# 派生权威状态与版本 19 快照增量

## MODIFIED Requirements

### Requirement: State hashing and snapshot

系统 SHALL 用显式小端字节编码与稳定 `EntityId` 顺序计算全状态哈希；快照 SHALL 是帧 N 提交完成后的完整状态，头部含冻结定义的内容哈希；版本、`sim_version` 或内容哈希不匹配 MUST 被拒绝。静态摆放身份派生所新增的权威状态（派生实体、存活归属与稳定生成顺序）MUST 同步进入 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION`（19）定义的快照、快照恢复与 `first_difference()`；`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 由 18 升为 19、`REPLAY_VERSION` 由 2 升为 3，旧版 MUST 显式拒绝。30 Hz 整数帧、`ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、Q47.16、既有随机流与单位 / 命令 / AI 等既有权威字段不变（R12.4 / R12.7 / ADR 0002 §6-8 / ADR 0004 / ADR 0005）。

#### Scenario: 双实例一致性

- **WHEN** 两个联机端点以同一冻结定义 / 内容身份 / seed 派生静态摆放，再喂相同真人命令帧流并交错推进、AI 席位各端由 `run_ai` 重算
- **THEN** 每帧 `compute_state_hash()` 相等、`first_difference()` 返回 `None`，派生实体集合与归属逐帧一致，命令排序键 / 30 Hz 整数帧 / 稳定 `EntityId` 顺序 / FNV-1a 不变（R12.2 / R12.4 / R12.7 / ADR 0002 §2-§8）

#### Scenario: 快照往返

- **WHEN** 在帧 N 捕获 v19 快照（含派生状态与 `AiState`）、销毁实例、恢复后跑到帧 M，并以同一命令序列回放
- **THEN** 与未中断直接跑到帧 M 的实例逐帧哈希一致、派生实体不重复创建、`run_ai` 按 `next_decision_frame` 整数帧周期续算、每帧只消费一次主 LCG（R12.4 / ADR 0002 §4 / §6-8）

#### Scenario: 恢复不重复施放

- **WHEN** 从含有进行中施法与 Buff、派生静态摆放且 AI 席位 `run_ai` 已登记的 v19 快照恢复
- **THEN** 不重新扣费、不重新触发出生副作用、不重复派生实体、不再次施放技能、不重复注入内部 AI 命令，AI 决策状态与原始对局逐帧一致（R12.4 / R12.7 / ADR 0002 §5 / §7）

#### Scenario: 零新增权威状态字段与反向验证（ADR 0002 §8 / Q1 / CODEBUDDY.md §5）

- **WHEN** 缺陷路径漏掉派生状态的 `compute_state_hash` / `Snapshot` 顶层 / `first_difference()` / `restore_snapshot` 之一，或沿用 v18 版本号 / 旧 golden hash 不改（R12.4 / R12.7）
- **THEN** `cargo test -p w3-core --test determinism` 对应反例断言在缺陷态失败、正式态通过；正式态四处同步且 golden 按 v19 权威契约如实重取，不以旧 golden 固定新状态模型。历史标题「零新增权威状态字段与反向验证」仅作归档合并身份键，行为以本场景正文为准

#### Scenario: 派生身份分叉被拒绝（R12.4 / R12.7 / ADR 0002 §6-8）

- **WHEN** 两台对局只差 `defs_hash` / `content_hash` / seed 之一却尝试互为快照恢复源，或快照头的内容哈希与派生输入不符
- **THEN** 恢复以英文明确拒绝、不静默回退为默认静态世界；派生状态与内容身份绑定进入诊断，不产生可静默分叉的权威状态
