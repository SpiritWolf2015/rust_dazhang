# Proposal — neutral-tavern-skills

## Why

C3 已把语义码 → 行为组合分派接通，C4 补齐四族英雄分域判据；但酒馆 / 中立英雄、野怪、中立建筑的技能（`AbilityCategory::NeutralHero` / `NeutralHeroUltimate` / `Creep` / `NeutralUnit`）尚无分域 CPU 判据，`WC3-MELEE-RULES.md` 的 R8 / R9 与酒馆条款覆盖对照仍缺技能层结论。本 change 是六棒第五棒：按顺延项全量分类补齐中立分域判据与规则文档同步，不改既有确定性契约、不冒充真窗口人工验收。

## What Changes

- 新增中立分域判据：按 `SYNTHETIC_ABILITY_CATALOG` 的 `NeutralHero` / `NeutralHeroUltimate` / `Creep` / `NeutralUnit` 条目构造学习 / 施法帧流，经既有 `learn_ability()` / C3 分派与 C2 消费点结算，断言双实例逐帧哈希 / 快照一致与 `AbilityRosterRuntimeState.category_counts` 分类登记。
- 补齐中立英雄 6 级大招、野怪技能不响应 `LearnAbility`、中立单位技能施法与只读投影一致性判据。
- 一处数据驱动泛化：`learn_ability()` 由「仅 `HeroUltimate` 分类硬编码 6 级」改为按冻结清单 `level_req` 校验等级需求，覆盖顺延项中立英雄大招、不引入分类白名单；零新增权威运行态字段、不改四处同步 / proto / 快照形状 / 三版本号、golden hash 不变。
- 不改 JASS VM（用户 2026-12-26 拍板）；兵种 / 建筑 / 物品技能收口（C6）不在本 change。

## Capabilities

- **New Capabilities**: 无。
- **Modified Capabilities**: `ability-system`（ADDED requirement「中立与酒馆技能分域判据」及其 Scenario）。

## Impact

- 代码：仅新增 `crates/w3-core/tests/neutral_tavern_skills.rs`；`crates/**` 其余零改动。
- 测试：四类顺延项全量帧流、分类计数、中立英雄大招边界、野怪 / 中立单位施法、形态①反向验证。
- 文档：`docs/decisions/0002-determinism.md` 复核记录、`docs/references/WC3-MELEE-RULES.md` 附录 R8 / R9 与 R6 技能独立行末列、§15、`docs/roadmap/1.0-gameplay-milestones.md` §8。
- 参考项目：`WarsmashModEngine`（AGPLv3，固定提交 `f9e0aeed`，矩阵 T4）只读借鉴 `skills/neutral/*` 与 `abilityBehaviors/neutralHeroUnitActives.json` 的中立英雄分类；`openwar3`（MIT，固定提交 `f66d2830`，矩阵 T7）只读借鉴 `KNOWN_ABILITIES` 的中立英雄 / 野怪 code 分组与 `AbilityRegistry` 运行时合并。均不复制代码 / 不引入依赖 / 不作子模块；openwar3 实测与自述结论不作 WC3 玩法事实来源（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）。
