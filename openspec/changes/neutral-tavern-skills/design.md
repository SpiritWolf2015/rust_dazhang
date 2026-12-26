# Design — neutral-tavern-skills

## Context

见 `proposal.md` 的 Why / What Changes；本文件只写「怎么实现」。现状：`crates/w3-core/src/ability_system.rs:154` 的 `AbilityCategory` 含 `NeutralHero` / `NeutralHeroUltimate` / `Creep` / `NeutralUnit` / `NeutralItem` 九个分类；`SYNTHETIC_ABILITY_CATALOG` 按分类分段生成顺延项全量结构席位；`learn_ability()`（`sim_match_combat.rs:869`）按 `HeroUltimate` 与 `level < 6` 校验、按 `entry.levels` / `hero_skill_points` 扣点；`AbilityRosterRuntimeState.category_counts` 登记分类计数。C3 已让技能效果链按语义码追加原语，C4 已给出四族英雄判据范式。故 C5 以判据为主；实施期形态①判据暴露既有 `learn_ability()` 只按 `HeroUltimate` 分类硬编码 6 级、未消费冻结清单 `level_req`（顺延项中立英雄大招不设门槛），故做一处数据驱动泛化修复、不引入分类白名单。

用户 2026-12-26 拍板不升级 JASS VM、按 C1→C6 连续实施。

## Goals / Non-Goals

- **Goals**：中立英雄 / 酒馆、野怪、中立建筑技能分域契约有全量 CPU 判据；规则文档按 §14 第 5 条同步；零内核实现改动、不 bump 三版本号。
- **Non-Goals**：不实现兵种 / 建筑 / 物品技能收口（C6）；不改 `learn_ability()` / `AbilityRosterRuntimeState` 实现；不改 `CommandKind` / proto / 快照形状；不升级 JASS VM；不代替真窗口 8.x 人工验收。

## Decisions

- **D1 判据由既有公开接缝构造；`level_req` 泛化不引入分类白名单**。沿用 C4 范式，用 `SYNTHETIC_ABILITY_CATALOG` 的中立分类条目与 `ability_common::setup` 构造帧流；分类计数 / 大招边界 / 施法权威态由既有实现承接。
  - 备选 为中立分类新增 `learn_ability()` 特判：被否，引入分类白名单、违反 OCP 与 ADR 0004 零真值入库；采用按 `level_req` 数据驱动泛化（既覆盖四族英雄大招也覆盖顺延项，且不动权威状态字段 / 哈希 / 快照形状）。
- **D2 判据覆盖确定性四处与形态①**：双实例逐帧哈希 / 快照 / `first_difference` / 恢复一致；缺陷态（中立英雄大招需求等级降为 1、剔除野怪条目）断言必被检出 + 元断言。
- **D3 零新增权威运行态字段、不 bump 三版本号**：`level_req` 泛化只改 `learn_ability()` 校验分支，不改定义层 / 运行态 / proto / 快照形状 / 状态哈希参与字段集合；golden hash 按新实现复核（四族英雄大招 `level_req=6` 与既有硬编码 6 等价、合成帧流不变）。

## 参考项目对照

- **WarsmashModEngine**（AGPLv3，矩阵 T4，固定提交 `f9e0aeed`）：`skills/neutral/*` 各中立英雄目录与 `core/assets/abilityBehaviors/neutralHeroUnitActives.json` / `neutralUnitActives.json`。借鉴：**中立英雄 / 中立单位按分组登记**的结构语义。不复制 Java / LibGDX 代码、不引入依赖、不把其按种族分组的原创设定冒充经典事实（AGPLv3 与 GPLv3 组合有条件，ADR 0001 复核点不放宽）。
- **openwar3**（MIT，矩阵 T7，固定提交 `f66d2830`）：`src/data/abilities.ts:680` 的 `KNOWN_ABILITIES` 含中立英雄 / 野怪 code 分组，`AbilityRegistry` 运行时合并 SLK。借鉴：**code 分组与运行时数据合并**的工程实践。T7 边界：README / docs 实测与自述结论一律 `[待核]`、不作本项目已验证事实，WC3 玩法 / JASS / 格式语义仍以 T3 / T4 / T5 为准，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威。
- **JASS VM 定位**：沿用 C1–C4 核实结论，本项目 M6 `jass_vm.rs` 保持既有定位，支持用户 2026-12-26「不升级 JASS VM」拍板。

## Risks / Trade-offs

- [Risk] 判据被误读为「中立技能已完整实现 / 已人工验收」 → Mitigation：按三态判定如实登记「部分落地」，CPU 回归 MUST NOT 代替真窗口 8.x 人工清单。
- [Risk] 合成结构席位不等价于真实导出的酒馆 / 野怪清单 → Mitigation：如实登记为合成判据，真实注入路径由 C1/C3 的 `inject_export` 端到端聚合计数与 `defs_hash` 内容身份保证，不冒充逐项对齐。

## Migration Plan

无运行时迁移：纯判据与文档，不改任何运行时代码 / 快照 / 回放 / 网络包格式。

## Open Questions

无。C6 的收口判据由 C6 规格门拍板。
