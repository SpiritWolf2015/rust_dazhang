# ai-jass-decisions Specification

## Purpose

定义 1.0 里程碑 M6「AI 六类行为」的确定性契约：在既有 `run_ai` / `AiState.pending_tasks` 接缝上以 JASS 脚本决策覆盖 R12.7 的建造 / 训练 / 进攻 / 战斗 / 清野 / 结算，各端重算、决策不进联机 `CommandBatch`，使真人 VS AI 打完一局 1v1 Melee 的验收线可执行（S1 / §0.3 T5 / R12.7）。

## Requirements

### Requirement: 六类行为脚本决策覆盖既有 AI 接缝

系统 SHALL 把 R12.7 六类行为（建造 / 训练 / 进攻 / 战斗 / 清野 / 结算）以运行时注入的 JASS 脚本决策接到既有 `run_ai`（`crates/w3-core/src/sim_match_world.rs:1405`）与 `AiState.pending_tasks`（`crates/w3-core/src/gameplay.rs:1703`）接缝上，复用既有 `SetAi` / `validate_gameplay_command` 命令面与决策周期 / 日程，MUST NOT 新增绕过 `step()` 的旁路写入或第二套 AI 决策源（R12.7 / R12.2 / §0.3 T5 / ADR 0002 §5）。决策 SHALL 按稳定 `EntityId` 顺序与整数帧推进，产出的内部玩法命令 MUST NOT 写回命令队列、MUST NOT 注入重放（R12.2 / R12.4）。六类行为 MUST 真改权威状态（生产队列 / 单位 / 经济 / 战斗 / 营地 / 胜负），非「只登记」；决策用到的定义与数值一律运行时读玩家本机合法导出数据、不入库（ADR 0001 路径 A / ADR 0004）。[已核：R12.7 六类行为与 §0.3 T5 已拍板口径；取舍：项目 `run_ai` 接缝]

#### Scenario: 六类行为闭环双实例逐帧一致（R12.7 / R11.1 / R12.4 / ADR 0002）

- **WHEN** 构造含六类行为的同一冻结开局与真人命令帧流，两台同源对局交错推进到可判定帧并逐帧比对
- **THEN** 生产队列 / 单位 / 资源 / 战斗 / 营地 / 胜负结果按稳定 `EntityId` 序确定性产出、只结算一次，双实例逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致、`first_difference()` 为 `None`；「缺任一类行为 / 只登记不改权威状态 / 决策写回命令队列」的退化实现令对应回归验红（R12.7 / R12.4 / ADR 0002 §5-8 / `CODEBUDDY.md §5`）

#### Scenario: 各端重算且决策不进联机命令帧流（R12.2 / R12.7 / §0.3 T5 / ADR 0005 §4）

- **WHEN** 联机两端以同一冻结开局定义与真人命令流推进 AI 席位，并核对 `CommandBatch` / 回放载荷与 `AiState` 权威态
- **THEN** 联机命令帧流只承载真人命令、不含 AI 决策或脚本字节，各端 `run_ai` 重算逐帧哈希一致、回放一致；AI 席位与真人席位仍对称、AI 命令 MUST NOT 覆盖仍有效的玩家命令（R12.2 / R12.7 / R11.4 / ADR 0005）

### Requirement: 权威决策态四处同步与诊断

脚本决策产生的权威运行态（决策日程 / 待处理任务 / 执行游标等）SHALL 全部落在确定性有序容器，按稳定键序同步进 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照、`restore_snapshot()` 与 `first_difference()` 四处（ADR 0002 §6-8 / `CODEBUDDY.md §5`）。新增权威状态字段 MUST 按 ADR 0002 §6-8 走三版本号 24→25 全套、旧版本明确拒绝、golden hash 按新实现连跑两次实跑重取；未新增权威字段时按 M1 第八块「内核零改动不 bump」先例不 bump（design D4）。MUST NOT 把脚本字节 / 触发器登记 / 表现层派生结果混进每帧 `compute_state_hash()` 运行态字段（ADR 0002 §5-6）。

#### Scenario: 快照往返与字段遗漏反向验证（R12.4 / ADR 0002 §6-8 / `CODEBUDDY.md §5`）

- **WHEN** 在帧 N 捕获含决策态的快照、恢复后从 N+1 继续，并刻意让某决策字段漏接哈希 / 快照或把决策顺序改成不稳定顺序
- **THEN** 恢复后逐帧哈希与原实例一致、决策不重复累计；退化实现被内容身份断言与 `first_difference()` 回归拦截、恢复后通过，并加测试内反例元断言防恒真（形态①）与 A-B 改坏验红对照输出（形态②，登记在 `decision-memo.md`）（R12.4 / ADR 0002 §4、§8）

#### Scenario: 版本契约与旧版本明确拒绝（ADR 0002 §7-8 / ADR 0005 §3）

- **WHEN** 在实施期新增权威字段后核对三版本号 / 全仓断言，并以旧 v24 快照、回放与网络包尝试恢复 / 解码
- **THEN** 三版本号全套同步、旧版本在解码 payload 前明确拒绝、golden hash 按新实现两次实跑重取且 `diff` 无差异、复核记录写入 `docs/decisions/0002-determinism.md`（ADR 0002 / M4 v24 先例）

### Requirement: 一局 1v1 Melee 闭环验收与人工边界

系统 SHALL 使「真人 VS AI 打完一局 1v1 Melee」在 CPU 判据层可执行：冻结开局真人命令流驱动 AI 席位六类行为，经既有 `resolve_victory` 只结算一次产生唯一胜负，回放逐帧重放与快照恢复的哈希一致（R11.1 / R11.4 / R11.5 / R12.4 / R12.6 / §0.3 T5 / S1）。`cargo test -p w3-core --test determinism -- --nocapture`、`cargo test --workspace --no-fail-fast`、`cargo fmt --all -- --check` MUST 全绿；`python tools/scripts/verify_all.py` 门禁与 CI 双平台由人工 / VM 执行（CODEBUDDY.md §5 / §10）。CPU 回归 / VM 门禁 MUST NOT 冒充「规则已完整实现 / 已人工验收」；真窗口 8.x 人工清单、同机双窗 / 真人对 AI / 跨机 LAN / 完整一局 / 像素与视觉对齐、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过，M7 统一清人工清单（里程碑 `:57` / ADR 0003 / §10）。[待核：真窗口人工验收与双平台逐字节比对属归人工 / VM 的制度性待核]

#### Scenario: 一局闭环与回放一致（R11.1 / R11.4 / R12.4 / R12.6）

- **WHEN** 以冻结真人命令流与注入 AI 脚本推进到胜负结算帧，并对比直接推进、快照恢复与回放重放三条路径
- **THEN** 胜负只结算一次且唯一、无重开残留，三条路径逐帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`；`determinism` 与工作区回归全绿（R11.5 / R12.4 / ADR 0002 §8）

#### Scenario: 人工清单如实登记（ADR 0003 / `CODEBUDDY.md §10`）

- **WHEN** 收尾核对 `decision-memo.md` 人工清单与 `git diff -- crates/w3-net/` / `w3net.proto`
- **THEN** 无 proto / 命令变体 / 帧阶段扩范围，人工验收项一律标「待人工 / 待 VM」、不标通过、不以 CPU 回归或离屏截图代签，远端同步由人工执行（ADR 0003 / §10）
