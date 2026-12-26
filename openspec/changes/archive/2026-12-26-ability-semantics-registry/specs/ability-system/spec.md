# Spec Delta

## ADDED Requirements

### Requirement: 技能语义注册表与多等级数值消费

系统 SHALL 提供按四字符 code 分派键的技能语义注册表（引擎自研逻辑代码，ADR 0001 2026-12-26 复核记录口径），并让效果链消费运行时由本机导出表注入的多等级数值真值；相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` 与 `S3` / `S4` 为需求源。

#### Scenario: 语义码与注册表一致

- **WHEN** 以 `code_id("XXXX")` 编译期 FNV 生成注册表键，`definition_id("code:<code>")` 在 app 层派生语义码
- **THEN** 两者逐字一致；`semantics_by_code()` 按语义码返回动作组合与数值槽位；注册表按 code 稳定序、不进运行时 IO（验证见 `tasks.md` 2.2）

#### Scenario: 效果链消费多等级真值

- **WHEN** `resolve_effects()` 经 `semantic_effects()` 查表，`EffectDef.amount` 取 `AbilityLevelDef.data[value_slot]`、`duration_frames` 取等级持续，召唤类携 `UnitID` 派生键
- **THEN** 效果链携带真实数值而非恒 0；`SummonUnit` 分支按该键查 `FrozenDefinitions.units()` 生成实体、未登记回落合成常量；零新增权威运行态字段、三版本号仍 24、golden hash 不变（ADR 0002，验证见 `tasks.md` 2.3）

#### Scenario: 不冒充逐项对齐或人工验收

- **WHEN** 核对注册表覆盖（157 / 216 个 handler code）、数值槽位（统一 DataA）、等级（首级）与逐 code 条件逻辑
- **THEN** 差距如实登记为后续独立 change 范围；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」，真窗口 8.x 人工清单与 CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过（附录三态判定 / §14 第 5 条）
