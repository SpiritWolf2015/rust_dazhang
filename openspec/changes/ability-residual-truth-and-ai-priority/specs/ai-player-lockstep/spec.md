# Spec Delta

## ADDED Requirements

### Requirement: AI 施法确定性类别优先级

系统 SHALL 让 `run_ai_casting` 按技能动作组合派生的整数类别权重排序已学技能，再走既有法力 / 冷却 / 同源校验与友敌池目标选择；相关 ADR：0002 / 0003 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R12.7` / `R12.2` / `R12.4` 与 `S1` 为需求源，1.0 范围 S1–S6 不变。决策 MUST NOT 新增第二套 AI 决策源、旁路 `step()` 写入或权威运行态字段（§0.3 T5 / ADR 0002 §5）。

#### Scenario: 类别权重稳定排序（R12.7）

- **WHEN** AI 决策帧到达、席上存在多条已学技能（`ability_levels` 稳定键序）
- **THEN** 按纯函数从 `CODE_ACTION_SLOTS` / `ABILITY_SEMANTICS` 动作组合派生整数类别权重（召唤 > 治疗 / 增益 > 伤害 > 其它），以「权重降序 + 原 `ability_levels` 键序升序」稳定排序后遍历；权重为编译期常量、不进权威运行态 / 状态哈希 / 快照；`pending_tasks` 独立键基址 `0x4000_0000` 不变，键表示决策序属 `[取舍]` 并如实登记（验证见 `tasks.md` 4.1 / 4.2）

#### Scenario: 各端重算一致且退化态验红（R12.2 / R12.4 / ADR 0002）

- **WHEN** 联机两端以同一冻结开局定义与真人命令流推进 AI 席位，并刻意把排序改成不稳定顺序 / 漏接 `pending_tasks` / 把类别权重写进权威运行态
- **THEN** 各端 `run_ai` 重算逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致、`first_difference()` 为 `None`，联机命令帧流只承载真人命令、内部 `Cast` 不入队 / 回放；退化实现被专项回归（含形态①元断言与 A-B 改坏验红）拦截；零新增权威运行态字段、三版本号仍 24（验证见 `tasks.md` 4.2 / 5.1）

#### Scenario: 人工边界与不冒充验收（§10 / §14 第 5 条）

- **WHEN** 收尾核对人工清单与实现状态
- **THEN** 真窗口「真人 VS AI 打完一局 1v1 Melee」/ 同机双窗 / 跨机 LAN / CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过；CPU 判据 MUST NOT 冒充「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级
