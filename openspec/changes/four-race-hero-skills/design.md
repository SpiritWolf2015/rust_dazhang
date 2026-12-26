# Design — four-race-hero-skills

## Context

见 `proposal.md` 的 Why / What Changes；本文件只写「怎么实现」。现状：`crates/w3-core/src/sim_match_combat.rs:869` 的 `learn_ability()` 已按 `AbilityCategory::HeroUltimate` 与 `level < 6` 校验、按 `entry.levels` 限等级、按 `hero_skill_points` 扣点；`level_up_hero()` 与 `AbilityRosterRuntimeState` / `AbilitySystemState` 已有技能点 / 等级 / 冷却 / 施法记录；`crates/w3-client/src/ability_hud.rs:50` 的 `AbilityHudModel::derive` 只读投影等级 / 冷却 / 大招解锁。C3 已让技能效果链按语义码追加原语。故 C4 不需要新增内核实现，只补四族英雄分域全量判据（CODEBUDDY.md §5 的 CPU 回归与反向验证）。

用户 2026-12-26 拍板不升级 JASS VM、按 C1→C6 连续实施。

## Goals / Non-Goals

- **Goals**：四族英雄普通 / 大招技能的学习 / 升级 / 6 级大招 / 技能点 / 自动施法订阅分域契约有全量 CPU 判据；规则文档按 §14 第 5 条同步；零内核实现改动、不 bump 三版本号。
- **Non-Goals**：不实现酒馆 / 中立 / 野怪（C5）与兵种 / 建筑 / 物品（C6）；不改 `learn_ability()` / `level_up_hero()` / `AbilityHudModel` 实现；不改 `CommandKind` / proto / 快照形状 / 状态哈希参与字段集合；不升级 JASS VM；不代替真窗口 8.x 人工验收。

## Decisions

- **D1 判据由既有公开接缝构造，不改内核实现**。用 `SYNTHETIC_ABILITY_CATALOG` 的 `HeroBasic` / `HeroUltimate` 条目、`ability_common::setup` 与 `GameplayCommandKind::LearnAbility` / `LevelUpHero` / `Cast`，逐席位构造帧流；断言经 C3 分派后效果链与权威态一致。
  - 备选 修改 `learn_ability()` 增加分域特判：被否，既有实现已按冻结清单分类数据驱动，加特判会引入席位 / code 白名单、违反 OCP 与 ADR 0004 零真值入库。
- **D2 判据覆盖确定性四处**：双实例逐帧 `compute_state_hash()` / `capture_snapshot()` / `first_difference()` / `restore_snapshot()` 一致，`AbilityHudModel::derive` 只读投影与权威态一致；形态①用「大招降级到 1 级需求」「技能点置 0」的缺陷态断言必被检出 + 元断言。
- **D3 零新增权威运行态字段、不 bump 三版本号、golden hash 不变**：本 change 纯判据与文档，不改定义层 / 运行态 / proto；`crates/**` 除新测试文件外零改动。

## 参考项目对照

- **WarsmashModEngine**（AGPLv3，矩阵 T4，固定提交 `f9e0aeed`）：`abilities/hero/CAbilityHero.java` 的 `learnSkill()` / `selectHeroSkill()` 与技能点、`abilities/types/impl/CAbilityType*LevelData.java` 70 个逐等级数据。借鉴：**技能点 / 学习 / 升级 / 大招需求等级**的分域契约。不复制 Java / LibGDX 代码、不引入依赖、不把其按种族分组的原创设定冒充经典事实（AGPLv3 与 GPLv3 组合有条件，ADR 0001 复核点不放宽）。
- **openwar3**（MIT，矩阵 T7，固定提交 `f66d2830`）：`src/data/abilities.ts:1994` 的 `requiredHeroLevel()`、`AbilityDef.levelData[rank-1]` 与 `src/sim/spells.ts` 的逐等级数值消费。借鉴：**逐等级数值与大招需求等级**的工程实践。T7 边界：README / docs 实测与自述结论一律 `[待核]`、不作本项目已验证事实，WC3 玩法 / JASS / 格式语义仍以 T3 / T4 / T5 为准，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威。
- **JASS VM 定位**：沿用 C1–C3 核实结论（`src/sim/spells.ts` 不 import jass、`src/world/triggers.ts`），本项目 M6 `jass_vm.rs` 保持既有定位，支持用户 2026-12-26「不升级 JASS VM」拍板。

## Risks / Trade-offs

- [Risk] 判据被误读为「四族英雄技能已完整实现 / 已人工验收」 → Mitigation：`decision-memo.md` 与规则文档按三态判定如实登记「部分落地」，CPU 回归 MUST NOT 代替真窗口 8.x 人工清单。
- [Risk] 合成夹具不等价于真实导出数据的四族英雄清单 → Mitigation：如实登记为合成判据，真实注入路径由 C1/C3 的 `inject_export` 端到端聚合计数与 `defs_hash` 内容身份保证，不冒充逐项对齐。

## Migration Plan

无运行时迁移：纯判据与文档，不改任何运行时代码 / 快照 / 回放 / 网络包格式。

## Open Questions

无。C5 / C6 的分域判据由各自规格门拍板。
