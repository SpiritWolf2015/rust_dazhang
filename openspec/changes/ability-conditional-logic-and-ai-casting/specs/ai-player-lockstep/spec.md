# Spec Delta

## ADDED Requirements

### Requirement: AI 施法决策复用既有 `run_ai` 接缝

系统 SHALL 在既有 `run_ai` / `AiState.pending_tasks` 接缝上为 AI 席位已学技能做确定性施法决策，复用 `SetAi` 目标校验、决策周期、`validate_gameplay_command` 同源校验与「内部命令不入队 / 不注入重放」口径；相关 ADR：0002 / 0003 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R12.7` / `R12.2` / `R12.4` 与 `S1` 为需求源，1.0 范围 S1–S6 不变。决策 MUST NOT 新增第二套 AI 决策源或绕过 `step()` 的旁路写入（§0.3 T5 / ADR 0002 §5）。

#### Scenario: 决策按稳定序产出且真改权威状态（R12.7 / R12.2）

- **WHEN** AI 决策帧到达、席上存在已学技能（`ability_levels` 稳定键序）与合法目标（稳定 `EntityId` 序），且同一可用性检查（法力 / 冷却 / 实体合法性）通过
- **THEN** 经 `GameplayCommandKind::Cast` 与 `apply_gameplay` 在 `step()` 内产生真实施法效果，决策计数登记进既有 `AiState.pending_tasks` 稳定键序、不新增权威状态字段；MUST NOT 把内部施法命令写回命令队列或注入回放；注入 JASS 脚本时仍由既有脚本决策、本路径逐字节不变（验证见 `tasks.md` 4.1 / 4.2）

#### Scenario: 各端重算逐帧一致且退化态验红（R12.4 / ADR 0002）

- **WHEN** 联机两端以同一冻结开局定义与真人命令流推进 AI 席位，并刻意把决策顺序改成不稳定顺序 / 把内部命令塞进帧批 / 漏接 `pending_tasks`
- **THEN** 联机命令帧流只承载真人命令、各端 `run_ai` 重算逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致、`first_difference()` 为 `None`；三类退化实现被专项回归（含形态①反例元断言）拦截；零新增权威运行态字段、三版本号仍 24（验证见 `tasks.md` 4.2）

#### Scenario: 人工边界与不冒充验收（§10 / §14 第 5 条）

- **WHEN** 收尾核对人工清单与实现状态
- **THEN** 真窗口「真人 VS AI 打完一局 1v1 Melee」/ 同机双窗 / 跨机 LAN / CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过；CPU 判据与 VM 门禁 MUST NOT 冒充「规则已完整实现 / 已人工验收」；实现状态仍按 `WC3-MELEE-RULES.md` 附录三态判定为「部分落地」、不升级
