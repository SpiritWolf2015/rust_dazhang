# Spec Delta

## ADDED Requirements

### Requirement: 中立与酒馆技能分域判据

系统 SHALL 对中立英雄 / 酒馆、野怪、中立建筑技能提供全量 CPU 判据，经既有确定性四处同步验证；引用 `R-x.y` 或 CPU 回归 MUST NOT 冒充真窗口人工验收（附录三态判定 / §14 第 5 条）。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R8` / `R9` 与 `S3` / `S5` / `S6` 为需求源。

#### Scenario: 顺延项全量分类帧流确定性一致

- **WHEN** 按 `AbilityCatalog` 的 `NeutralHero` / `NeutralHeroUltimate` / `Creep` / `NeutralUnit` 分类构造学习 / 施法帧流，经既有 `learn_ability()` / C3 分派与 C2 消费点结算
- **THEN** 双实例逐帧 `compute_state_hash()` / `capture_snapshot()` / `first_difference()` / 恢复一致；`AbilityRosterRuntimeState.category_counts` 登记对应分类，技能权威态出现施法派生记录（验证见 `tasks.md` 1.2）

#### Scenario: 中立分域边界缺陷态必被检出

- **WHEN** 构造中立英雄大招需求等级降为 1、剔除野怪条目的缺陷态
- **THEN** 对应判据断言必变红并带元断言防恒真，恢复后全绿；中立英雄大招按 6 级校验、非英雄分类不响应 `LearnAbility`（验证见 `tasks.md` 1.3）

#### Scenario: 判据不冒充规则已完整实现

- **WHEN** 核对判据与真窗口人工验收、真实导出清单的关系
- **THEN** 合成结构席位判据如实登记、不冒充逐项对齐或人工验收通过；仅 `learn_ability()` 按 `level_req` 数据驱动泛化、不引入分类白名单，三版本号仍 24、golden hash 不变；真窗口 8.x 人工清单与 CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过
