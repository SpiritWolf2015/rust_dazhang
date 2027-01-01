# Spec Delta

## ADDED Requirements

### Requirement: 三档差异与四族策略查表（ai-difficulty-behavior / R12.7 / R10.5）

系统 SHALL 让简单 / 中等 / 令人发狂三档 AI 按「脚本守卫 + 只读引擎特权」分层产生真实行为差异，并按席位真实族码查四族策略表；Easy MUST 缩短建造表 / 只升 1 级 / 跳过塔与二英雄 / 延迟首波，Insane MUST 在 deposit 结算体现倍率并把 `bypassFog` 只作 `R10.5` 权威迷雾分槽的只读知识门。倍率与波次帧 `[待核]` 按 ADR 0004 运行时注入、不得冻结编译期常量或反写迷雾权威态。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R12.2` / `R10.5` / `R4.1` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 三档差异可观测

- **WHEN** 同一冻结开局分别以 Easy / Normal / Insane 推进相同帧数
- **THEN** 建造表长度 / 升级上限 / 塔与二英雄 / 首波帧 / 存款收益 MUST 呈现三档差异且各自两个同源实例逐帧哈希一致（R12.7 / ADR 0002）

#### Scenario: 迷雾权威态与四族查表

- **WHEN** Insane 读取敌方扩张可见性，或四族席位按真实族码查表
- **THEN** `bypassFog` MUST 只读消费 `R10.5` 分槽、不反写 `RtsMatch` / 不另立第二套网格；四族策略 MUST 按冻结族码精确查表、不靠白名单（`WC3-MELEE-RULES.md:231`）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 把三档倍率冻结成编译期常量、让 `bypassFog` 改写迷雾网格，或用 `PlusProfile` 数值冒充经典真值
- **THEN** 形态①反例元断言 MUST 在缺陷态失败、修复态通过，证明三档分层与只读知识门不可绕过（`CODEBUDDY.md §5`）
