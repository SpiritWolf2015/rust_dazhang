# Spec Delta

## MODIFIED Requirements

### Requirement: 完整 JASS VM + 触发器作为 AI 决策器内部形态（2026-12-18 用户拍板 / R12.7 / §0.3 T5 / S1）

完整 JASS VM + 触发器 SHALL 纳入 1.0 并由 M6 承接：AI 决策器内部形态为 JASS 脚本解释，覆盖 R12.7 六类行为（建造 / 训练 / 进攻 / 战斗 / 清野 / 结算）。脚本 MUST 运行时读玩家本机合法客户端导出、不入库、不复制 AGPLv3 代码（ADR 0001 / 0003 第七次修订）。执行 MUST 落在 30 Hz 整数帧、`SimFixed` Q47.16、稳定 `EntityId` 序内，MUST NOT 引入墙钟 / 浮点权威态 / 第二大状态所有者；脚本身份经 `compute_defs_hash` 进 `defs_hash` / `content_hash` 快照头部，缺源脚本时中性回落且既有行为逐字节不变（ADR 0004）。触发器事件 / 条件 / 动作与原生函数子集 SHALL 按稳定触发序数据驱动分派、MUST NOT 用脚本名 / rawcode 白名单（OCP / DIP / R7.6）。§0.3 T5 已拍板的各端 `run_ai` 重算、决策不进联机 `CommandBatch`、AI 席位由冻结开局命令指定三口径不变（`WC3-MELEE-RULES.md:59,251`）。R7.6 道具效果专门边界不变：道具 abilList / 效果继续走 `EffectDef` 组合与 `Settlement` 单一所有者、MUST NOT 由 VM 直接执行任意 JASS 技能。[已核：2026-12-18 用户拍板与 §0.3 T5 三口径；待核：脚本清单与原生函数子集条目数，运行时读本机导出数据核对消除]

#### Scenario: JASS 脚本决策各端重算一致且不出命令帧

- **WHEN** 两台同源对局以同一冻结开局与真人命令流推进，AI 席位启用 JASS 脚本决策并覆盖六类行为
- **THEN** 各端 `run_ai` 重算逐帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`、联机 `CommandBatch` 不含任何 AI 决策或脚本字节、脚本只在运行期从本机合法导出读取且仓库无脚本 / 资产入库；缺陷态（脚本决策注入权威批或墙钟参与）对应回归验红

#### Scenario: M6 VM 与触发器闭环、零资产与内容身份（R7.6 / R12.4 / ADR 0001 / 0004）

- **WHEN** 以注入脚本与合成回落分别构造对局，触发事件 / 条件 / 动作并在帧 N 捕获含 VM 执行状态的快照、恢复后继续到帧 M
- **THEN** 合法事件按稳定序分派到动作且真改权威状态、非法 / 错配显式拒单，双实例交错逐帧哈希与快照一致、`first_difference()` 为 `None`，快照恢复从 N+1 继续无重复执行；注入值只改变运行时派生结果、仓库零脚本 / MPQ 派生表 / 四字符 rawcode / 原版字段名，中性回落与原行为逐字节一致（R12.4 / §14 / ADR 0002 §6-8 / `CODEBUDDY.md §5` 形态① / ②）

### Requirement: 范围边界与后续承接（S1 / R12.7 / §0.3 T5 / N1–N6）

本期 SHALL 只交付「最小接合」；AI 全量行为（建造 / 训练 / 进攻 / 战斗 / 清野 / 结算）已由 2026-12-18 用户拍板纳入 1.0 并由 M6 的 `jass-vm-triggers` / `ai-jass-decisions` capability 承接，MUST NOT 继续登记为「后续 change / 已知限制」；C 类边界（`R3.5` / `R5.5` / `R11.3` / `R12.5` / `R13.1` / `R13.5` / `R13.7`）仍按 §14 第 2 条回到人拍板、MUST NOT 静默纳入，N1–N6 MUST NOT 纳入、不静默窄化用户 2026-11-14 已拍板的 1.0 范围（S1 / S2 / R12.7 / §0.3 T5）。JASS VM 能力 MUST NOT 解读为开放 N3 自定义地图 / N4 剧情战役形态，两者边界重评如实登记为待拍板（ADR 0003 第七次修订 `docs/decisions/0003-scope.md:190`）。

#### Scenario: 范围边界如实登记（P3 已拍板 / §14 第 2 条）

- **WHEN** 核对本期 capabilities / tasks 的交付范围与 1.0 范围张力
- **THEN** 本期只含 AI 席位接合 + 打完一局 + 逐帧 / 回放一致；AI 全量行为、C 类边界、N1–N6、联机底座重做均登记为后续 change / 不做、不冒充已实现、不静默改活文档（P3 已拍板 / §14 第 2 条 / S1 / S2 / N1 / R12.7）

#### Scenario: 本地 AiScript 夹具归位（N1 / R12.7 / Q3）

- **WHEN** 本地 `melee` 窗口开发夹具运行既有 16 组合回归
- **THEN** `AiScript`（`SetAi{enabled:false}`）保留为开发夹具、不列 1.0 验收线、既有 16 组合回归不改动；联机 session 与本地夹具 `SetAi` 二值互斥、不双重发命令（P2 已拍板 / Q3 推荐 / N1 / R12.7 / `ai.rs:188-217,238,556`）

#### Scenario: M6 承接后范围与人工清单核对（S1 / R12.7 / §0.3 T5 / ADR 0003）

- **WHEN** 收尾核对 M6 capabilities、`decision-memo.md` 人工清单与 `git diff -- crates/w3-net/` / `w3net.proto`
- **THEN** AI 六类行为已由 M6 承接、C 类边界与 N1–N6 未被静默纳入、§0.3 T5 三口径不变、无 proto / 命令变体 / 帧阶段扩范围；真窗口 8.x / 完整一局 1v1 Melee 人工验收 / CI 双平台 / 双平台 golden hash 比对一律「待人工 / 待 VM」、不标通过，M7 统一清人工清单（里程碑 `:57` / `CODEBUDDY.md §10`）
