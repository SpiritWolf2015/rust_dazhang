# Spec Delta

## ADDED Requirements

### Requirement: 语义码行为组合的数据驱动分派

系统 SHALL 在运行时由玩家本机合法导出 `AbilityData` 的列结构特征派生「语义码 → 行为组合位掩码」注册表，注入冻结定义并由既有效果链消费；导出数据属**仓库文件外证据、不入库**（ADR 0001 路径 A / ADR 0004）。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` 与 `S3` / `S4` 为需求源。

#### Scenario: 行为组合由结构特征派生并注入

- **WHEN** 从 C1 的逐等级真值行按 `UnitID` / `BuffID` / `EfctID` / `Area` / `Rng` / `Dur` / `HeroDur` / `targs` / `DataA..I` 列的存在或非零派生行为组合位掩码，经 `definition_id("code:<code>")` 派生的语义码注入 `FrozenDefinitions`
- **THEN** 注册表按 `DefId` 稳定序登记，MUST NOT 含任何四字符 rawcode / 技能名 / MPQ 派生数值字面量；`compute_defs_hash()` 只在非空时追加编码段，缺表 / 空表路径逐字节不变；`git ls-files` 无导出数据入库（验证见 `tasks.md` 1.3 / 2.2）

#### Scenario: 既有效果链按注册表追加原语

- **WHEN** 施法时 `resolve_effects()` 按语义码查表并按固定位表追加 `EffectDef` 原语
- **THEN** 追加原语经 C2 的 `apply_ability_effect()` / `apply_extended_ability_effect()` 与既有 `Settlement` 消费，不新增帧阶段 / 命令变体 / 独立随机流；`EffectCompositionState` 组合记录与 R5 真值消费链不变；双实例逐帧哈希 / 快照一致，零新增权威运行态字段、三版本号仍 24、golden hash 不变（ADR 0002，验证见 `tasks.md` 2.3 / 3.2）

#### Scenario: 结构派生不冒充逐项语义对齐

- **WHEN** 核对结构特征派生与参考项目逐 code 手工 handler 的差异
- **THEN** 差异按 `[取舍]` 如实登记，C3 不实现分域具名技能规则（归 C4–C6）；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」，真窗口 8.x 人工清单与 CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过（附录三态判定 / §14 第 5 条）
