---
status: 已核
owner: port-doc-syncer
token: comparison
updated: 2026-12-26
---

# 06 技能系统本项目与 openwar3 对照（本项目源码分析）

> 本文件是 L3 推导层、非权威，只作登记性并列对照：上游半边取 [`../openwar3/details/01-技能语义注册表与分派.md`](../openwar3/details/01-技能语义注册表与分派.md) 的 `[已核]` 锚，本项目半边取 `crates/**` 实测锚与 `openspec/specs/ability-system/spec.md`；总入口 [`../00-索引.md`](../00-索引.md)，分层索引 [`docs/INDEX.md`](../../INDEX.md)。不作 WC3 玩法 / 数值 / 规则事实来源（`WC3-MELEE-RULES.md` 为唯一权威），不改写 `R-x.y`。

## 1. 背景

技能是 1.0 范围 S3 / S4 的技能层细化（`WC3-MELEE-RULES.md` §0.1 R6 技能独立行）。2026-12-26 用户拍板按 `openwar3` 口径收窄 ADR 0001 并用 Rust 重写其实现逻辑后，本项目已落 C1–C7 批次；本文件把**本项目技能模块源码结构**逐锚摊开并与上游对照，供后续批次与 `critic` 复核防漂移。

## 2. 结论

`[取舍]` 本项目技能链为「本机导出表 → `w3-content` 派生 → `w3-app` 注入冻结定义 → `w3-core` 定义层注册表 + 唯一状态所有者结算 → `w3-client` 只读 HUD」，与上游 `AbilityRegistry` → `SPELL_HANDLERS` → `SpellApi` 同构，但**数值与行为分离、合规边界、确定性契约**按 ADR 0002 / 0004 落地：定义层内容进 `compute_defs_hash`，权威运行态进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照 / `first_difference` / 恢复四处同步（`crates/w3-core/src/gameplay.rs:2811`；`openwar3/src/sim/spells.ts:1696`）。

## 3. 关键类

| 层 | 本项目模块 | 锚 | 上游对应 |
|---|---|---|---|
| 内容层 | `AbilityLevelRow` / `AbilityBehaviorRow`、`parse_ability_levels` / `parse_ability_behaviors` | `crates/w3-content/src/definitions.rs:989,1669,1737` | `AbilityRegistry` / `loadAbilityRegistry`（`openwar3/src/data/abilities.ts:1397,1630`） |
| 注入层 | `ability_semantic_code` / `build_ability_behaviors` / `freeze_definitions` | `crates/w3-app/src/inject.rs:209,249,285` | `AbilityMetaData.slk` 合并（`openwar3/src/data/abilities.ts:1825`） |
| 内核定义层 | `AbilityDef.semantic_code/levels`、`AbilityLevelDef`、`ABILITY_BEHAVIOR_BITS`、`ability_behaviors` 注册表 | `crates/w3-core/src/gameplay.rs:340,351,47` | `KNOWN_ABILITIES` / `SPELL_HANDLERS`（`openwar3/src/data/abilities.ts:666`、`openwar3/src/sim/spells.ts:1696`） |
| 语义注册表 | `AbilitySemantic` / `ABILITY_SEMANTICS` / `code_id` / `semantic_effects` | `crates/w3-core/src/ability_semantics.rs:34,42,203,212` | `SPELL_HANDLERS` 动作组合 |
| 结算层 | `resolve_effects` / `apply_ability_effects` / `apply_extended_ability_effect` / `Settlement` | `crates/w3-core/src/gameplay.rs:2811`、`crates/w3-core/src/sim_match_combat.rs:829,976` | `SpellApi`（`openwar3/src/sim/spells.ts:38`） |
| 权威态 | `AbilitySystemState` / `AbilityRosterRuntimeState` / `EffectCompositionState` | `crates/w3-core/src/ability_system.rs:1084`、`crates/w3-core/src/ability_runtime.rs:70`、`crates/w3-core/src/ability_effect.rs:99` | `SimWorld` 权威集合 |
| 表现层 | `AbilityHudModel::derive` | `crates/w3-client/src/ability_hud.rs:50` | 命令卡 / observer HUD |

## 4. 核心函数与调用链

`[已核]` 本项目：`from_slk_tables()` → `parse_ability_levels()`（`crates/w3-content/src/definitions.rs:1669`）与 `parse_ability_behaviors()`（`:1737`）→ `freeze_definitions()`（`crates/w3-app/src/inject.rs:285`）注入 `semantic_code` / `levels` / `ability_behaviors` → 施法时 `execute_cast()` → `apply_ability_effects()`（`crates/w3-core/src/sim_match_combat.rs:976`）→ `resolve_effects()`（`crates/w3-core/src/gameplay.rs:2811`）→ `semantic_effects()`（`crates/w3-core/src/ability_semantics.rs:276`）→ `apply_effect()` / `apply_extended_ability_effect()`（`:829`）→ `AbilitySystemState`。

## 5. 算法语义

`[取舍]` 与上游十维逐行对照（上游锚见 01 篇 §9；`openwar3/src/data/abilities.ts:666`、`crates/w3-core/src/ability_semantics.rs:42`）：

| 维度 | 上游 | 本项目 | 状态 |
|---|---|---|---|
| 分派键 | 四字符 `code` 字面量（`openwar3/src/sim/spells.ts:1696`） | `code_id("XXXX")` 编译期 FNV → `DefId`（`crates/w3-core/src/ability_semantics.rs:10`） | `[取舍]` |
| 行为表 | 213 个真 code 键（`openwar3/src/sim/spells.ts:1696`） | `ABILITY_SEMANTICS` 213 条 Rust 常量（`crates/w3-core/src/ability_semantics.rs:42`） | `[已核]` 全量 |
| 数值来源 | 运行时 `AbilityData.slk`（`openwar3/src/data/abilities.ts:1630`） | 本机导出 YAML → `AbilityLevelDef`（`crates/w3-content/src/definitions.rs:1669`） | `[已核]` |
| 字段语义 | `AbilityMetaData.slk` `useSpecific`（`:1850`） | C3 结构特征 7 位派生（`crates/w3-core/src/gameplay.rs:47`） | `[取舍]` 未接 MetaData |
| 等级 | `levelData[rank-1]`（`openwar3/src/data/abilities.ts:269`） | `resolve_effects` 按已学等级取 `levels[rank-1]`（`crates/w3-core/src/gameplay.rs:2811`） | `[已核]` 逐等级 |
| 数值槽位 | 各 handler 指定 `d(lvl, i)`（`openwar3/src/sim/spells.ts:870`） | `value_slot` 按首次索引细分、40 个非 0（分布 0/1/2/4/5；`crates/w3-core/src/ability_semantics.rs:42`） | `[已核]` 已细分 |
| 条件逻辑 | 半额 / 反向 / 多波 / 衰减写在 handler（`openwar3/src/sim/spells.ts:866,1133,1229,1824,1845`） | 尚未接 | `[取舍]` 后续独立 change 承接 |
| 召唤单位 | `summonMany(..., lvl.summon, ...)`（`openwar3/src/sim/spells.ts:1231`） | `SummonUnit` 按 `UnitID` 派生键查 `FrozenDefinitions.units()`（`crates/w3-core/src/sim_match_combat.rs:829`） | `[取舍]` |
| 确定性 | 浮点 `number` / 无状态哈希 | Q47.16 / 30 Hz / FNV-1a / 快照（ADR 0002） | `[取舍]` |
| 合规 | 只排除暴雪资产文件（`openwar3/README.md:48`） | ADR 0001 2026-12-26 同口径 | `[已核]` |

`[已核]` 上游逐 code 条件逻辑、数值槽位与逐等级消费的源码语义已由 01 篇逐锚核实（`openwar3/src/sim/spells.ts:866,1133,1229,1824,1845`）；`[取舍]` 本项目尚未接线、归后续独立 change（`crates/w3-core/src/ability_semantics.rs:42`）。真窗口人工验收按 `CODEBUDDY.md §10` 归人工 8.x 清单，CPU 回归不冒充规则已完整实现（`docs/references/WC3-MELEE-RULES.md` §14 第 5 条 / 附录三态判定）。

### 5.1 分层链推导示意（带锚）

`[取舍]` 下图按 `crates/w3-content/src/definitions.rs:1669`、`crates/w3-app/src/inject.rs:285`、`crates/w3-core/src/gameplay.rs:2811`、`crates/w3-core/src/sim_match_combat.rs:829` 与 `openwar3/src/sim/spells.ts:1696` 画成对照链，属推导示意、不贴代码片段（`docs/porting/00-索引.md`「mermaid 图围栏」）。

```mermaid
flowchart TD
  A[本机导出 YAML] --> B[w3-content 派生]
  B --> C[w3-app 注入]
  C --> D[w3-core 冻结定义]
  D --> E[semantic_effects]
  E --> F[resolve_effects]
  F --> G[apply_extended_ability_effect]
  G --> H[AbilitySystemState]
  I[openwar3 SPELL_HANDLERS] -.对照.-> E
```

| 节点 | 本项目锚 | 上游锚 | 状态 |
|---|---|---|---|
| A / B / C | `crates/w3-content/src/definitions.rs:1669`、`crates/w3-app/src/inject.rs:285` | `openwar3/src/data/abilities.ts:1630` | `[已核]` |
| D / E / F / G / H | `crates/w3-core/src/gameplay.rs:2811`、`crates/w3-core/src/ability_semantics.rs:276`、`crates/w3-core/src/sim_match_combat.rs:829` | `openwar3/src/sim/spells.ts:38` | `[取舍]` |

## 6. 为什么

`[取舍]` 本项目定义层与运行态严格分离是 ADR 0002 §5-8 与 ADR 0004 的要求：内容身份进 `defs_hash` / `content_hash` 快照头，权威运行态进状态哈希四处同步；上游 `SimWorld` 无等价契约，故只借鉴分派与组合语义、不借鉴状态模型（`docs/decisions/0002-determinism.md`；`crates/w3-core/src/gameplay.rs:47`）。

## 7. 优点 / 局限 / 坑点

`[取舍]` 优点：零资产合规下把 799 条技能清单、969 条等级真值、367 条行为组合接到确定性内核；局限：语义表已覆盖 213 个真 code 键、槽位按 `d(lvl,i)` 细分、已学等级消费已接线；逐 code 条件逻辑 / MetaData 字段语义 / AI 决策未接（`crates/w3-core/src/ability_semantics.rs:42`）；坑点：同 base code 多 alias 在 `build_ability_behaviors` 里 `out.insert(code, mask)` 会覆盖（`crates/w3-app/src/inject.rs:249`），需后续按 alias 细分；静态 `ABILITY_SEMANTICS` 不进 `compute_defs_hash`（`crates/w3-core/src/gameplay.rs:522`），两端静态表不同无法由内容身份校验显式拒绝，属已知限制、不冒充 ADR 0004 已覆盖。

## 8. 迁移提示

`[取舍]` 后续批次建议：接 `AbilityMetaData.slk` 的 `useSpecific` 字段语义（`crates/w3-export/src/export/mod.rs:79` 已能导出）、把 `value_slot` 按 DataA..I 细分、让 `semantic_effects` 消费已学等级、补齐逐 code 条件逻辑；新增权威状态字段 MUST 四处同步并按 ADR 0002 bump 三版本号。

## 9. 源码定位

- 上游：`openwar3/src/sim/spells.ts:1-9,36,866,870,1054,1067,1150,1231,1696,1701-1710,1722-1731,1795-1799,1813,2570-2574,5132,5193,5202`；`openwar3/src/data/abilities.ts:30,269,543,666,1031,1297,1397,1630,1825,1969`；固定提交 `f66d2830`（`docs/references/UPSTREAM.md:15`）、工作树口径差 `docs/references/UPSTREAM.md:38`
- 本项目：`crates/w3-content/src/definitions.rs:989,1669,1737`；`crates/w3-app/src/inject.rs:209,249,285`；`crates/w3-core/src/gameplay.rs:47,340,351,2785`；`crates/w3-core/src/ability_semantics.rs:10,34,42,203,276`；`crates/w3-core/src/sim_match_combat.rs:829,976`；`crates/w3-core/src/ability_system.rs:1084`；`crates/w3-core/src/ability_runtime.rs:70`；`crates/w3-core/src/ability_effect.rs:99`；`crates/w3-client/src/ability_hud.rs:50`
- 规格：`openspec/specs/ability-system/spec.md`；规则：`docs/references/WC3-MELEE-RULES.md` §0.1 / 附录 R6 技能独立行
