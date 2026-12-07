# deterministic-simulation Specification

## Purpose
本规范定义确定性模拟内核的权威契约：权威状态一律用 `SimFixed`（Q47.16）整数运算，禁止 `f32` / `f64` 进入权威状态、快照与状态哈希；以整数帧推进且帧率冻结，到期命令按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序；用 FNV-1a 与稳定 `EntityId` 顺序计算全状态哈希，快照为帧提交后的完整状态且头部含内容哈希，版本或内容哈希不匹配须拒绝恢复，守住 ADR 0002 确定性契约。

> 相关 ADR：ADR 0002（确定性契约）、ADR 0004（冻结坐标与定点单位）。

## Requirements

### Requirement: Fixed-point arithmetic in authoritative state

所有权威模拟状态 SHALL 使用 `SimFixed`（i64 上的 Q47.16）整数运算；乘除 SHALL 使用 i128 中间量；溢出与除零 MUST 显式返回错误而非静默回绕。`f32` / `f64` MUST NOT 进入权威状态、快照或状态哈希。

#### Scenario: 重复运算位级一致

- **WHEN** 对同一对 `SimFixed` 值重复执行 `checked_mul` / `checked_div`
- **THEN** 每次得到完全相同的 raw i64，且结果不依赖宿主平台或 CPU

#### Scenario: 溢出被拒绝

- **WHEN** 对接近 `i64::MAX` 的值加一
- **THEN** 返回 `FixedError::Overflow`，不产生回绕后的状态

### Requirement: Integer logic frames

模拟 SHALL 以整数帧推进；`step()` MUST NOT 接受 delta、墙钟或渲染帧率；对局创建后 `logic_fps` MUST 冻结不变。

#### Scenario: 固定步长

- **WHEN** 连续调用 `step()` 任意次数
- **THEN** 帧号每次恰好加一，且状态哈希按同一序列演进

### Requirement: Stable command ordering

每帧到期的命令 SHALL 按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序后执行；提交时 MUST 冻结到达序号；执行时 MUST 重新校验实体存活与归属。

#### Scenario: 乱序提交

- **WHEN** 以任意顺序提交同一帧的多条命令
- **THEN** `freeze_frame` 返回的顺序恒由四元组排序键决定，与到达顺序无关

### Requirement: State hashing and snapshot

系统 SHALL 用显式小端字节编码与稳定 `EntityId` 顺序计算全状态哈希；快照 SHALL 是帧 N 提交完成后的完整状态，头部含冻结定义的内容哈希；版本、`sim_version` 或内容哈希不匹配 MUST 被拒绝。静态摆放身份派生所新增的权威状态（派生实体、存活归属与稳定生成顺序）MUST 同步进入 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION`（19）定义的快照、快照恢复与 `first_difference()`；`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 由 18 升为 19、`REPLAY_VERSION` 由 2 升为 3，旧版 MUST 显式拒绝。30 Hz 整数帧、`ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、Q47.16、既有随机流与单位 / 命令 / AI 等既有权威字段不变（R12.4 / R12.7 / ADR 0002 §6-8 / ADR 0004 / ADR 0005）。

> 身份键说明（随归档并入主 spec）：历史 `### Requirement:` / `#### Scenario:` 标题作 OpenSpec 归档合并身份键、字面保留不代表本 change 的行为断言；行为口径一律以各 Scenario 的 THEN 与本 requirement 新正文为准（参照主 `openspec/specs/gameplay-systems/spec.md:10` 与本 change `design.md` Context 末「MODIFIED delta 的身份键说明」）。本 change 只修订本条 Requirement，`deterministic-simulation` 其余 3 条 Requirement 不变。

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
