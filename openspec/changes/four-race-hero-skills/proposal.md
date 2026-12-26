# Proposal — four-race-hero-skills

## Why

C3 已把语义码 → 行为组合的数据驱动分派接通，全部技能按本机导出表结构特征具备行为组合；但四族英雄技能的「技能点 / 学习 / 升级 / 6 级大招 / 自动施法订阅」分域契约尚缺全量 CPU 判据，`WC3-MELEE-RULES.md:409` 的 R6 技能独立行仍是「部分落地」。本 change 是六棒中的第四棒：以四族英雄普通 / 大招技能为范围补齐分域判据与规则文档同步，不改既有确定性契约、不冒充真窗口人工验收。

## What Changes

- 新增四族英雄技能全量 CPU 判据：按 `AbilityCatalog` 的 `HeroBasic` / `HeroUltimate` 分类逐席位构造学习 → 升级 → 施法帧流，经既有 `learn_ability()` / `level_up_hero()` / C3 分派与 C2 消费点结算，断言双实例逐帧哈希 / 快照 / 只读投影一致。
- 补齐分域边界判据：6 级大招解锁、技能点耗尽、`levels` 上限、`cooldowns` 递减、`hero_skill_points` 与升级链快照、`AbilityHudModel` 只读派生的等级 / 冷却 / 解锁。
- 零内核实现改动（既有 `learn_ability()` / `AbilityRosterRuntimeState` / `AbilityHudModel` 已承接），零新增权威运行态字段、不改四处同步 / proto / 快照形状 / 三版本号、golden hash 不变。
- 不改 JASS VM（用户 2026-12-26 拍板）；酒馆 / 中立 / 野怪（C5）、兵种 / 建筑 / 物品（C6）不在本 change。

## Capabilities

- **New Capabilities**: 无。
- **Modified Capabilities**: `ability-system`（ADDED requirement「四族英雄技能分域判据」及其 Scenario）。

## Impact

- 代码：仅新增 `crates/w3-core/tests/four_race_hero_skills.rs` 与必要夹具；`crates/**` 其余零改动。
- 测试：四席位 × 普通 / 大招全量帧流、大招 6 级边界、技能点耗尽、等级上限、双实例逐帧哈希 / 快照一致、形态①反向验证。
- 文档：`docs/decisions/0002-determinism.md` 复核记录、`docs/references/WC3-MELEE-RULES.md` 附录 R6 行末列与 §15、`docs/roadmap/1.0-gameplay-milestones.md` §8。
- 参考项目：`WarsmashModEngine`（AGPLv3，固定提交 `f9e0aeed`，矩阵 T4）只读借鉴 `CAbilityHero` 的技能点 / 学习 / 升级与 `CAbilityType*LevelData` 逐等级语义；`openwar3`（MIT，固定提交 `f66d2830`，矩阵 T7）只读借鉴 `AbilityRegistry.requiredHeroLevel` 与 `SPELL_HANDLERS` 的逐等级数值。均不复制代码 / 不引入依赖 / 不作子模块；openwar3 实测与自述结论不作 WC3 玩法事实来源（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）。
