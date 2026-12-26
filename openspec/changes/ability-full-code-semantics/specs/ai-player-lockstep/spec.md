# Spec Delta

## ADDED Requirements

### Requirement: AI 施法按技能语义选目标

系统 SHALL 让 `run_ai_casting` 按技能语义（友方治疗 / 增益 vs 敌方伤害）分离目标池，并以确定性整数评分选目标，复用既有 `SetAi` 目标校验、决策周期、`validate_gameplay_command` 同源校验与「内部命令不入队 / 不注入重放」口径；相关 ADR：0002 / 0003 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R12.7` / `R12.2` / `R12.4` 与 `S1` 为需求源，1.0 范围 S1–S6 不变。决策 MUST NOT 新增第二套 AI 决策源或绕过 `step()` 的旁路写入（§0.3 T5 / ADR 0002 §5）。

#### Scenario: 友敌池分离与整数评分（R12.7）

- **WHEN** AI 决策帧到达、席上存在已学技能（`ability_levels` 稳定键序），且 `ActionSlot` 表含 `Heal` / `BuffStat` 动作（友方类）或不含（敌对类）
- **THEN** 友方类从同席存活单位按整数 HP 比例（最低优先）、稳定 `EntityId` 序破平局选目标；敌对类从敌席存活单位按稳定 `EntityId` 序选目标；两类 MUST 经同一法力 / 冷却 / 实体合法性门控，产出的内部 `Cast` 命令与决策计数登记进既有 `AiState.pending_tasks`、不写回命令队列 / 回放（验证见 `tasks.md` 4.1 / 4.2）

#### Scenario: 各端重算一致且退化态验红（R12.2 / R12.4 / ADR 0002）

- **WHEN** 联机两端以同一冻结开局定义与真人命令流推进 AI 席位，并刻意把目标选择改成不稳定顺序 / 友敌池混用 / 漏接 `pending_tasks`
- **THEN** 各端 `run_ai` 重算逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致、`first_difference()` 为 `None`，联机命令帧流只承载真人命令；三类退化实现被专项回归（含形态①元断言与 A-B 改坏验红）拦截；零新增权威运行态字段、三版本号仍 24（验证见 `tasks.md` 4.2 / 5.1）

#### Scenario: 人工边界与不冒充验收（§10 / §14 第 5 条）

- **WHEN** 收尾核对人工清单与实现状态
- **THEN** 真窗口「真人 VS AI 打完一局 1v1 Melee」/ 同机双窗 / 跨机 LAN / CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过；CPU 判据 MUST NOT 冒充「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级
