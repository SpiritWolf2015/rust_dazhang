# Spec Delta

## ADDED Requirements

### Requirement: EI 实跑可观测行为链验收（ai-ei-behavior-verification / R12.7 / S1）

系统 SHALL 在 EI 地图实跑中呈现完整 AI 行为链：农民造出祭坛 / 兵营、建筑完工后出英雄和步兵、工人分去采木头、军队出动；验收 MUST 以真窗口 / VM 实跑日志证据为准，MUST NOT 用形状表、源码级判据或 `model fallback` 计数冒充。证据 MUST 由人工 / VM 给结论、AI 不代签；同机 CPU 回归 / 离屏截图 MUST NOT 冒充「规则已完整实现 / 已人工验收」。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R12.2` / `R4.1` / `R4.2` / `R1.5` / `R6.3` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 四项可观测行为逐项留证

- **WHEN** 第 10 项在 EI 地图实跑一局双 / 单 AI 对战并留存日志证据
- **THEN** 祭坛 / 兵营建成、建筑完工后出英雄与步兵、工人分去采木头、军队出动 MUST 逐项可核对，对应真实定义层造价 / 食物 / 前置与 `PlayerEconomy` 入账（`R4.1` / `R4.2` / `R1.5` / `R6.3` / `S1`）

#### Scenario: 判据不得冒充

- **WHEN** 有人试图以形状表全绿、`select_def` / `SpawnWave` 源码级判据或 `model fallback` 计数替代实跑证据
- **THEN** 验收 MUST 拒绝该替代、保持未完成项未勾选；真窗口 `8.x` / CI 双平台 / 双平台 golden hash 逐字节比对 / macOS · ARM64 · 其它 rustc MUST 保持「待人工 / 待 VM」标注

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 刻意把前序子 change 的真实建造 / 训练 / 采木 / captain 决策改回形状表后再实跑
- **THEN** 形态①反向验证（A-B 对照：缺陷态实跑日志缺失行为链、修复态完整）MUST 证明验收线足以区分真实行为与形状表残留，保留命令输出证据（`CODEBUDDY.md §5`）
