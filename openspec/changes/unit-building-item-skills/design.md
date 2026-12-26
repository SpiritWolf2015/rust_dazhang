# Design — unit-building-item-skills

## Context

见 `proposal.md` 的 Why / What Changes；本文件只写「怎么实现」。现状：`AbilityCategory` 九个分类中 `Unit` / `Item` / `NeutralItem` 为余下三类；`SYNTHETIC_ABILITY_CATALOG` 按分类分段生成结构席位；C3 已把语义码注册表接到 `resolve_effects()`，C2 已提供 17 原语统一消费点；R7.6 明确道具效果 MUST 走既有 `EffectDef` 组合、MUST NOT 直接执行任意 JASS 技能（`WC3-MELEE-RULES.md:186`）；命令卡 / 商店 / 拾取的只读契约由既有回归覆盖。C6 只补收口判据与人工验收清单登记，零内核实现改动。

用户 2026-12-26 拍板不升级 JASS VM、按 C1→C6 连续实施；六棒至此收口。

## Goals / Non-Goals

- **Goals**：余下三类技能分域契约有全量 CPU 判据；规则文档按 §14 第 5 条同步并如实登记真窗口人工验收清单；零内核实现改动、不 bump 三版本号。
- **Non-Goals**：不代替真窗口 8.x 人工验收 / CI 双平台门禁 / 双平台 golden hash 比对；不改 `learn_ability()` / `AbilityRosterRuntimeState` / 命令卡 / 商店实现；不改 `CommandKind` / proto / 快照形状；不升级 JASS VM；不做自定义地图 / 战役 / Mod API（N3 / ADR 0003）。

## Decisions

- **D1 判据由既有公开接缝构造，零内核实现改动**。沿用 C4 / C5 范式，用 `SYNTHETIC_ABILITY_CATALOG` 的余下三类条目与 `ability_common::setup` 构造帧流；R7.6 边界用静态断言（无 JASS VM 入口、道具效果走 `EffectDef`）。
  - 备选 为物品技能新增命令面变体：被否，扩 `CommandKind` / proto 会触发版本号 bump 与四处同步，且 R7.6 已规定走既有 `EffectDef` 组合。
- **D2 判据覆盖确定性四处与形态①**：双实例逐帧哈希 / 快照 / `first_difference` / 恢复一致；缺陷态（剔除道具条目、乱序提交）断言必被检出 + 元断言。
- **D3 收口结论按三态判定如实登记**：六棒全部 apply 已实施、CPU 回归全绿，但真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对未执行，实现状态仍「部分落地」、不升级；CPU 回归 / 离屏结果 MUST NOT 代签。
- **D4 零新增权威运行态字段、不 bump 三版本号、golden hash 不变**：纯判据与文档。

## 参考项目对照

- **WarsmashModEngine**（AGPLv3，矩阵 T4，固定提交 `f9e0aeed`）：`abilities/build/*` / `abilities/item/*` / `abilities/queue/*` 与 `core/assets/abilityBehaviors/itemSimple.json`。借鉴：**单位 / 建筑 / 物品技能按分类登记**的结构语义。不复制 Java / LibGDX 代码、不引入依赖、不把其按种族分组的原创设定冒充经典事实（AGPLv3 与 GPLv3 组合有条件，ADR 0001 复核点不放宽）。
- **openwar3**（MIT，矩阵 T7，固定提交 `f66d2830`）：`src/data/abilities.ts:680` 的 `KNOWN_ABILITIES` 单位 / 物品分组、`src/sim/spells.ts:38` 的 `SpellApi` 组合式动作与 `:1814` 的 `SPELL_HANDLERS`。借鉴：**分类分组与组合式 handler**的工程实践。T7 边界：README / docs 实测与自述结论一律 `[待核]`、不作本项目已验证事实，WC3 玩法 / JASS / 格式语义仍以 T3 / T4 / T5 为准，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威。
- **JASS VM 定位**：沿用 C1–C5 核实结论（`src/sim/spells.ts` 不 import jass、`src/world/triggers.ts`），本项目 M6 `jass_vm.rs` 保持既有定位（R7.6 明确 VM MUST NOT 直接执行任意 JASS 技能），支持用户 2026-12-26「不升级 JASS VM」拍板。

## Risks / Trade-offs

- [Risk] 收口结论被误读为「技能已完整实现 / 已人工验收」 → Mitigation：按三态判定如实登记「部分落地」、人工验收清单逐项「待人工 / 待 VM」、不标通过。
- [Risk] 合成结构席位不等价于真实导出的兵种 / 建筑 / 物品清单 → Mitigation：如实登记为合成判据，真实注入路径由 C1/C3 的 `inject_export` 端到端聚合计数与 `defs_hash` 内容身份保证，不冒充逐项对齐。

## Migration Plan

无运行时迁移：纯判据与文档，不改任何运行时代码 / 快照 / 回放 / 网络包格式。

## Open Questions

无。真窗口人工验收由人工按既有 8.x 清单执行，AI 不代签。
