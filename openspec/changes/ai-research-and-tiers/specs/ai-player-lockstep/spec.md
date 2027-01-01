# Spec Delta

## ADDED Requirements

### Requirement: 攻防升级与主基地 tier 链（ai-research-and-tiers / R4.1 / R3.2）

系统 SHALL 让 AI 按定义层真实升级 ID 做攻防研发与主基地 T1→T2→T3 升级；`Research` / `UpgradeTownHall` MUST 校验费用、前置与当前 tier，缺前置 MUST 显式拒单且不落部分写入，`tier_requirements` MUST NOT 恒 true。升级 ID / 费用 / 前置数值 `[待核]` 按 ADR 0004 运行时注入，不得用形状表 `rank` / 合成常量替代。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R4.1` / `R3.2` / `R3.3` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 研发与主基地升级按真值结算

- **WHEN** AI 决策器在资源与 tier 前置满足时发起攻防研发或 T2 / T3 升级
- **THEN** MUST 走 `Research` / `UpgradeTownHall` 既有命令面、按运行时真值扣费并逐级解锁建筑与科技，逐帧哈希一致（`R4.1` / `R3.2` / ADR 0002）

#### Scenario: 缺前置显式拒单

- **WHEN** tier 或费用 / 前置不足，或 `tier_requirements` 被置为空
- **THEN** MUST 显式拒单、不产生部分写入、不得把空需求链当恒 true 放行（显式失败不静默降级）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 把 `tier_requirements` 恒 true 或按 `rank` 取模的升级形状表重新接回决策
- **THEN** 形态①反例元断言 MUST 在缺陷态失败、修复态通过，证明真实 ID / 前置链不可被形状表替代（`CODEBUDDY.md §5`）
