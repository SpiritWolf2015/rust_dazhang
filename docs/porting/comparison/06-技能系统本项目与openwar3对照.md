---
status: 已核
owner: port-doc-syncer
token: comparison
updated: 2026-12-26
---

# 06 技能系统本项目与 openwar3 对照（本项目源码分析）

> 本文件是 L3 推导层、非权威，只作登记性并列对照：上游半边取 [`../openwar3/details/01-技能语义注册表与分派.md`](../openwar3/details/01-技能语义注册表与分派.md) 的 `[已核]` 锚，本项目半边取 `crates/**` 实测锚与 `openspec/specs/ability-system/spec.md`；总入口 [`../00-索引.md`](../00-索引.md)，分层索引 [`docs/INDEX.md`](../../INDEX.md)。不作 WC3 玩法 / 数值 / 规则事实来源（`WC3-MELEE-RULES.md` 为唯一权威），不改写 `R-x.y`。

## 1. 背景

技能是 1.0 范围 S3 / S4 的技能层细化（`WC3-MELEE-RULES.md` §0.1 R6 技能独立行）。2026-12-26 用户拍板按 `openwar3` 口径收窄 ADR 0001 并用 Rust 重写其实现逻辑后，本项目已落 C1–C11 批次；C10 `ability-conditional-logic-and-ai-casting` 补 `useSpecific` 四列路由、逐 code 条件逻辑与 AI 施法决策（`openspec/changes/archive/2026-12-26-ability-conditional-logic-and-ai-casting/design.md:16,17,20`），C11 `ability-full-code-semantics` 补全量逐 code 动作 × 槽位表、槽位真值消费、`Wave` 真值结算与 AI 友敌池目标选择（`openspec/changes/archive/2026-12-26-ability-full-code-semantics/design.md:16-20`）。本文件把**本项目技能模块源码结构**逐锚摊开并与上游对照，供后续批次与 `critic` 复核防漂移。

## 2. 结论

`[取舍]` 本项目技能链为「本机导出表 → `w3-content` 派生 → `w3-app` 注入冻结定义 → `w3-core` 定义层注册表 + 唯一状态所有者结算 → `w3-client` 只读 HUD」，与上游 `AbilityRegistry` → `SPELL_HANDLERS` → `SpellApi` 同构，但**数值与行为分离、合规边界、确定性契约**按 ADR 0002 / 0004 落地：定义层内容进 `compute_defs_hash`，权威运行态进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照 / `first_difference` / 恢复四处同步（`crates/w3-core/src/ability_conditional.rs:234`；`openwar3/src/sim/spells.ts:1696`）。

`[取舍]` C10 已把「未接 MetaData / 逐 code 条件逻辑 / AI 决策」三项收口：定义层 `(语义码, 槽位) → displayName FNV 标签` 非空才进 `compute_defs_hash`（`crates/w3-core/src/gameplay.rs:489,529；crates/w3-core/src/gameplay_meta_slots.rs:36`）、静态规则表按 MetaData 槽位门控（`crates/w3-core/src/ability_conditional.rs:52,60,270`）、AI 决策复用 `run_ai` 接缝（`crates/w3-core/src/sim_match_world.rs:1493；crates/w3-core/src/sim_match_ai_casting.rs:16`）；上游对应 `openwar3/src/data/objectData.ts:825,929,1005`、`openwar3/src/sim/spells.ts:866,1054,1150` 与 `openwar3/src/ai/casting.ts:497,605`，固定提交 `f66d2830`（`docs/references/UPSTREAM.md:15`）。

`[已核]` C11 已把「C10 已接三类共 6 个 code / 其余 207 个 code 仍走 C9 静态语义表」就地订正为全量表：按固定提交 `f66d2830` 的 213 个真 code 白名单 + 共享 handler 函数展开，抽 `d(lvl,i)` 槽位与邻近 `api.*` 动作，得 117 个 code / 243 条可静态抽取的 `(code, slot)` 配对（`openwar3/src/sim/spells.ts:36-234,870,1067,1071-1095,1150,1491,1637,1645,1659,1670,1674,1689,1696,1733,1744,1813,1820,2505,2570,2574,2580,2589`；`openwar3/src/data/objectData.ts:1005,1009`；`openwar3/src/data/abilities.ts:296,1698-1699`；`openspec/changes/archive/2026-12-26-ability-full-code-semantics/decision-memo.md:12,14,65`）；槽位 0–8 = `DataA..I` 是上游数据口径，不作 WC3 规则 / 数值事实来源（`docs/references/UPSTREAM.md:15`）。`[取舍]` 本项目 `CODE_ACTION_SLOTS` / `action_slots_by_code` 用 Rust 静态表承接（`crates/w3-core/src/ability_code_semantics.rs:30,862`；`crates/w3-core/src/lib.rs:49-51`），`useSpecific` 派生的 `has_meta_slot` 门控下由 `code_slot_effects()` 按 `level.data[slot]` 消费真值（`crates/w3-core/src/ability_conditional.rs:247,270`；`crates/w3-core/src/gameplay_meta_slots.rs:15,22`），不复制 TypeScript 源文件、不冒充「213 个 code 逐项语义对齐」。

## 3. 关键类

| 层 | 本项目模块 | 锚 | 上游对应 |
|---|---|---|---|
| 内容层 | `AbilityLevelRow` / `AbilityBehaviorRow`、`parse_ability_levels` / `parse_ability_behaviors` | `crates/w3-content/src/definitions.rs:989,1669,1737` | `AbilityRegistry` / `loadAbilityRegistry`（`openwar3/src/data/abilities.ts:1397,1630`） |
| 注入层 | `ability_semantic_code` / `build_ability_behaviors` / `freeze_definitions` | `crates/w3-app/src/inject.rs:209,249,285` | `AbilityMetaData.slk` 合并（`openwar3/src/data/abilities.ts:1825`） |
| 内核定义层 | `AbilityDef.semantic_code/levels`、`AbilityLevelDef`、`ABILITY_BEHAVIOR_BITS`、`ability_behaviors` 注册表 | `crates/w3-core/src/gameplay.rs:340,351,47` | `KNOWN_ABILITIES` / `SPELL_HANDLERS`（`openwar3/src/data/abilities.ts:666`、`openwar3/src/sim/spells.ts:1696`） |
| 语义注册表 | `AbilitySemantic` / `ABILITY_SEMANTICS` / `code_id` / `semantic_effects` | `crates/w3-core/src/ability_semantics.rs:12,35,43,1121,1132` | `SPELL_HANDLERS` 动作组合 |
| 结算层 | `resolve_effects` / `apply_ability_effects` / `apply_extended_ability_effect` / `Settlement` | `crates/w3-core/src/ability_conditional.rs:234`、`crates/w3-core/src/sim_match_combat.rs:834,988` | `SpellApi`（`openwar3/src/sim/spells.ts:38`） |
| 权威态 | `AbilitySystemState` / `AbilityRosterRuntimeState` / `EffectCompositionState` | `crates/w3-core/src/ability_system.rs:1084`、`crates/w3-core/src/ability_runtime.rs:70`、`crates/w3-core/src/ability_effect.rs:99` | `SimWorld` 权威集合 |
| 表现层 | `AbilityHudModel::derive` | `crates/w3-client/src/ability_hud.rs:50` | 命令卡 / observer HUD |
| 元数据层（C10） | `MetaData` / `MetaDataField` / `field_belongs_to` / `data_slots` / `field_tag` | `crates/w3-content/src/metadata.rs:31,44,143,160` | `fieldBelongsTo` / `applyAbilityMods`（`openwar3/src/data/objectData.ts:825,929,1005`） |
| 定义层身份（C10） | `FrozenDefinitions.ability_meta_slots` / `has_meta_slot` / `with_ability_meta_slots` | `crates/w3-core/src/gameplay.rs:489；crates/w3-core/src/gameplay_meta_slots.rs:15,22,27` | `AbilityRegistry.meta`（`openwar3/src/data/abilities.ts:1438`） |
| 条件规则（C10） | `ConditionalRule` / `CONDITIONAL_RULES` / `conditional_effects` / `decay_amount` | `crates/w3-core/src/ability_conditional.rs:32,60,97,270` | 极性 / 多波 / 弹射 handler（`openwar3/src/sim/spells.ts:866,1054,1150`） |
| 全量动作 × 槽位表（C11） | `ActionSlot` / `CodeActionSlots` / `CODE_ACTION_SLOTS` / `action_slots_by_code` | `crates/w3-core/src/ability_code_semantics.rs:16,23,30,862`；`crates/w3-core/src/lib.rs:49-51` | `SPELL_HANDLERS` 调用点 / 共享 handler（`openwar3/src/sim/spells.ts:1696,1071-1095,1645,1659,1670,1674,2574,2580`） |
| 槽位真值消费（C11） | `code_slot_effects()` / `has_meta_slot()` / `resolve_effects_with_semantics()` | `crates/w3-core/src/ability_conditional.rs:178,247,270,293`；`crates/w3-core/src/gameplay_meta_slots.rs:15,22` | `d(lvl,i)` + `data` 1–9 减 1 落槽（`openwar3/src/sim/spells.ts:870`；`openwar3/src/data/objectData.ts:1005`） |
| `Wave` 真值结算（C11） | `effect.amount.max(0)` | `crates/w3-core/src/sim_match_combat.rs:902` | `launchWave` / `waveField` 多波（`openwar3/src/sim/spells.ts:76,1067,1813`） |
| AI 决策（C10） | `run_ai` / `run_ai_casting` / `AiState.pending_tasks` | `crates/w3-core/src/sim_match_world.rs:1493；crates/w3-core/src/sim_match_ai_casting.rs:16` | `AiCaster` 决策分层（`openwar3/src/ai/casting.ts:497,605,613,618`） |
| AI 友敌池（C11） | `Heal` / `BuffStat` 判定 + 整数 HP 缺口评分 + 稳定 `EntityId` 序 | `crates/w3-core/src/sim_match_ai_casting.rs:46,58-76` | `pickTarget` 友敌池分离 / `score`（`openwar3/src/ai/casting.ts:681,691,715-731`） |

## 4. 核心函数与调用链

`[已核]` 本项目：`from_slk_tables()` → `parse_ability_levels()`（`crates/w3-content/src/definitions.rs:1669`）与 `parse_ability_behaviors()`（`:1737`）→ `freeze_definitions()`（`crates/w3-app/src/inject.rs:285`）注入 `semantic_code` / `levels` / `ability_behaviors` → 施法时 `execute_cast()` → `apply_ability_effects()`（`crates/w3-core/src/sim_match_combat.rs:988`）→ `resolve_effects()`（`crates/w3-core/src/ability_conditional.rs:234`）→ `semantic_effects()`（`crates/w3-core/src/ability_semantics.rs:1132`）→ `apply_effect()` / `apply_extended_ability_effect()`（`crates/w3-core/src/sim_match_combat.rs:834`）→ `AbilitySystemState`。

`[已核]` C10 新增两条链：`MetaData::from_table()` → `data_slots()`（`crates/w3-content/src/metadata.rs:107,160`）→ `build_ability_meta_slots()`（`crates/w3-app/src/inject.rs:269`）→ `with_ability_meta_slots()` / `compute_defs_hash()`（`crates/w3-core/src/gameplay_meta_slots.rs:15,36；crates/w3-core/src/gameplay.rs:529`）；施法时 `conditional_effects()`（`crates/w3-core/src/ability_conditional.rs:270`）在 `resolve_effects_with_semantics()`（`:178`）基础链上按 `ConditionalRule` 改写语义段，AI 侧 `run_ai()` → `run_ai_casting()`（`crates/w3-core/src/sim_match_world.rs:1493；crates/w3-core/src/sim_match_ai_casting.rs:16`）发内部 `Cast`。上游对应 `openwar3/src/data/objectData.ts:825,929,1005` 与 `openwar3/src/ai/casting.ts:497,605`。

`[已核]` C11 新增两条链：按固定提交 `f66d2830` 的 code 键切块 + 共享 handler 体展开（`openwar3/src/sim/spells.ts:1696,1645,1659,1733,1744`）→ 逐次 `d(lvl,i)` 与邻近 `api.*` 配对（`:870,36-234,1071-1095,1670,1674,2574,2580`）→ `data` 1–9 减 1 落槽（`openwar3/src/data/objectData.ts:1005`）；本项目 `action_slots_by_code()`（`crates/w3-core/src/ability_code_semantics.rs:862`）→ `code_slot_effects()`（`crates/w3-core/src/ability_conditional.rs:247`）在 `has_meta_slot()` 门控下把 `level.data[slot]` 写进 `EffectDef` → `conditional_effects()`（`:270,293`）→ `Wave` 分支用 `effect.amount.max(0)`（`crates/w3-core/src/sim_match_combat.rs:902`）。AI 侧上游 `CAST_RULES` → `wants` → `pickTarget` 友敌池分离 → `score`（`openwar3/src/ai/casting.ts:226,627,681,691,715-731`；`openwar3/src/ai/plus/casting.ts:46-70,1228`），本项目 `run_ai_casting()` 按 `Heal` / `BuffStat` 分离友敌池、整数 HP 缺口评分与稳定 `EntityId` 序（`crates/w3-core/src/sim_match_ai_casting.rs:46,58-76`）。

## 5. 算法语义

`[取舍]` 与上游逐维对照（上游锚见 01 篇 §9；`openwar3/src/data/abilities.ts:666`、`crates/w3-core/src/ability_semantics.rs:43`）；C10 已把「未接 MetaData / 逐 code 条件逻辑 / AI 决策」三项就地订正为已接（`openspec/changes/archive/2026-12-26-ability-conditional-logic-and-ai-casting/design.md:16,17,20`），C11 再把「C10 三类共 6 个 code / 其余 207 个 code 仍走 C9 静态语义表」就地订正为全量动作 × 槽位表与真值消费（`openspec/changes/archive/2026-12-26-ability-full-code-semantics/design.md:16-20`）：

| 维度 | 上游 | 本项目 | 状态 |
|---|---|---|---|
| 分派键 | 四字符 `code` 字面量（`openwar3/src/sim/spells.ts:1696`） | `code_id("XXXX")` 编译期 FNV → `DefId`（`crates/w3-core/src/ability_semantics.rs:12`） | `[取舍]` |
| 行为表 | 213 个真 code 键（`openwar3/src/sim/spells.ts:1696`） | `ABILITY_SEMANTICS` 213 条 Rust 常量（`crates/w3-core/src/ability_semantics.rs:43`） | `[已核]` 全量 |
| 全量动作 × 槽位表 | `SPELL_HANDLERS` 调用点 / 共享 handler / `SpellApi` 词汇表（`openwar3/src/sim/spells.ts:1696,1645,1659,36-234,1071-1095,1670,1674,2574,2580`） | `CODE_ACTION_SLOTS` 117 个 code / 243 条 `ActionSlot { kind, slot }`，按 `(code, slot)` 稳定序（`crates/w3-core/src/ability_code_semantics.rs:30,862`；`crates/w3-core/src/lib.rs:49-51`） | `[取舍]` C11 静态可抽取部分 |
| 数值来源 | 运行时 `AbilityData.slk`（`openwar3/src/data/abilities.ts:1630`） | 本机导出 YAML → `AbilityLevelDef`（`crates/w3-content/src/definitions.rs:1669`） | `[已核]` |
| 字段语义 | `useSpecific` 四列路由 / `data` 1–9 减 1 落槽（`openwar3/src/data/objectData.ts:825,834,842,929,1005`） | `MetaDataField` 四列 + `field_belongs_to()` / `data_slots()`（`crates/w3-content/src/metadata.rs:31,143,160`） | `[已核]` C10 已接 |
| 等级 | `levelData[rank-1]`（`openwar3/src/data/abilities.ts:269`） | `resolve_effects` 按已学等级取 `levels[rank-1]`（`crates/w3-core/src/ability_conditional.rs:234`） | `[已核]` 逐等级 |
| 数值槽位 | 各 handler 指定 `d(lvl, i)`（`openwar3/src/sim/spells.ts:870`） | `value_slot` 按首次索引细分、40 个非 0（分布 0/1/2/4/5；`crates/w3-core/src/ability_semantics.rs:43`）；C11 逐次出现计数 240 次、分布 `0×100 / 1×70 / 2×41 / 3×13 / 4×10 / 5×6`（`openspec/changes/archive/2026-12-26-ability-full-code-semantics/decision-memo.md:65`） | `[已核]` 两种计数口径 |
| 槽位真值消费 | `data` 列 1–9 减 1 落 `DataA..I`（`openwar3/src/data/objectData.ts:1005,1009`；`openwar3/src/data/abilities.ts:296,1698-1699`） | `code_slot_effects()` 仅在 `has_meta_slot(code, slot)` 声明时追加 `EffectDef`，`amount` 取 `level.data[slot]`（`crates/w3-core/src/ability_conditional.rs:247,270,293`；`crates/w3-core/src/gameplay_meta_slots.rs:22`） | `[取舍]` C11 `useSpecific` 门控 |
| `Wave` 真值结算 | `launchWave` / `waveField` 多波（`openwar3/src/sim/spells.ts:76,1067,1813`） | `effect.amount.max(0)` 取代 `constants.chain_damage`（`crates/w3-core/src/sim_match_combat.rs:902`），未注入时仍走既有常量派生回落 | `[取舍]` C11 |
| 条件逻辑 | 半额 / 反向 / 多波 / 衰减写在 handler（`openwar3/src/sim/spells.ts:866,1004,1054,1067,1150,1278,1701,1722,2570,2589`） | C10 六条精确规则优先（`crates/w3-core/src/ability_conditional.rs:52,60`），未命中时按 C11 全量表回落（`:247,270`） | `[取舍]` C10 规则 + C11 全量表 |
| 定义层内容身份 | `AbilityRegistry.meta` / 运行时读字段元数据表（`openwar3/src/data/abilities.ts:1438,1825`） | `(语义码,槽位)→displayName FNV 标签` 非空才追加进 `compute_defs_hash`（`crates/w3-core/src/gameplay.rs:489,529；crates/w3-core/src/gameplay_meta_slots.rs:36`；`crates/w3-app/src/inject.rs:269`） | `[取舍]` 本项目自有契约（ADR 0004） |
| 定点乘幂衰减 | `Math.pow` / `f64` 衰减（`openwar3/src/sim/spells.ts:2589`） | `decay_amount()` 用 `SimFixed` Q47.16 `(1-decay)^i` 与整数半额（`crates/w3-core/src/ability_conditional.rs:97-109`） | `[取舍]` 不借鉴浮点 |
| AI 决策接缝 | 决策分层 / 同一可用性门 / 独立 pass 时钟（`openwar3/src/ai/casting.ts:497,605,613,618`；`openwar3/src/ai/index.ts:232`） | `run_ai` / `run_ai_casting` 复用 `AiState.pending_tasks` 稳定键序（`crates/w3-core/src/sim_match_world.rs:1493；crates/w3-core/src/sim_match_ai_casting.rs:16`） | `[取舍]` 不借鉴墙钟与独立随机流 |
| AI 友敌池 | `pickTarget` 友敌池分离 / `score`（`openwar3/src/ai/casting.ts:681,691,715-731`）、ROLE 优先级（`openwar3/src/ai/plus/casting.ts:46-70,1228`） | 按动作是否含 `Heal` / `BuffStat` 分离友敌池；友方池整数 HP 缺口比例（`SimFixed` Q47.16）评分 + 稳定 `EntityId` 序破平局，敌对池稳定 `EntityId` 序（`crates/w3-core/src/sim_match_ai_casting.rs:46,58-76`） | `[取舍]` C11 不借鉴 `-Infinity` / `Math.hypot` 与 ROLE 调参 |
| 召唤单位 | `summonMany(..., lvl.summon, ...)`（`openwar3/src/sim/spells.ts:1231`） | `SummonUnit` 按 `UnitID` 派生键查 `FrozenDefinitions.units()`（`crates/w3-core/src/sim_match_combat.rs:834`） | `[取舍]` |
| 确定性 | 浮点 `number` / 无状态哈希 | Q47.16 / 30 Hz / FNV-1a / 快照（ADR 0002） | `[取舍]` |
| 合规 | 只排除暴雪资产文件（`openwar3/README.md:48`） | ADR 0001 2026-12-26 同口径 | `[已核]` |

`[已核]` 上游逐 code 条件逻辑、数值槽位与逐等级消费的源码语义已由 01 篇逐锚核实（`openwar3/src/sim/spells.ts:866,1004,1054,1067,1150,1278,1701,1722,2570,2589`）；`[取舍]` 本项目 C11 已接全量表（117 个 code / 243 条可静态抽取配对）并在 `useSpecific` 槽位门控下消费真值（`crates/w3-core/src/ability_code_semantics.rs:30`；`crates/w3-core/src/ability_conditional.rs:247,270`），不再写成「其余 207 个 code 仍走 C9 静态语义表」；共享 helper / 运行时 `ctx` / `SpellApi` 状态依赖不可静态抽取，静态表不进 `compute_defs_hash`（`crates/w3-core/src/gameplay.rs:526`）属 C9 已登记的已知限制，不冒充「213 个 code 逐项语义对齐」或「`R-x.y` 已实现」（`openspec/changes/archive/2026-12-26-ability-full-code-semantics/design.md:27,31`）。`[取舍]` 本项目守 30 Hz 整数帧 + `SimFixed` Q47.16 + FNV-1a 状态哈希 + `AiState.pending_tasks` 稳定键序，不借鉴 `Math.pow` / `f64` / 独立随机源 / `tick(dt)` 浮点秒制 / ROLE 难度调参（`docs/decisions/0002-determinism.md`；`crates/w3-core/src/sim_match_ai_casting.rs:58-76`）；零新增权威运行态字段、三版本号仍 24。真窗口人工验收按 `CODEBUDDY.md §10` 归人工 8.x 清单，CPU 回归不冒充规则已完整实现（`docs/references/WC3-MELEE-RULES.md` §14 第 5 条 / 附录三态判定）。

### 5.1 分层链推导示意（带锚）

`[取舍]` 下图按 `crates/w3-content/src/definitions.rs:1669`、`crates/w3-app/src/inject.rs:285`、`crates/w3-core/src/ability_conditional.rs:234`、`crates/w3-core/src/sim_match_combat.rs:834` 与 `openwar3/src/sim/spells.ts:1696` 画成对照链，属推导示意、不贴代码片段（`docs/porting/00-索引.md`「mermaid 图围栏」）。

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
| D / E / F / G / H | `crates/w3-core/src/ability_conditional.rs:234`、`crates/w3-core/src/ability_semantics.rs:1132`、`crates/w3-core/src/sim_match_combat.rs:834` | `openwar3/src/sim/spells.ts:38` | `[取舍]` |

## 6. 为什么

`[取舍]` 本项目定义层与运行态严格分离是 ADR 0002 §5-8 与 ADR 0004 的要求：内容身份进 `defs_hash` / `content_hash` 快照头，权威运行态进状态哈希四处同步；上游 `SimWorld` 无等价契约，故只借鉴分派与组合语义、不借鉴状态模型（`docs/decisions/0002-determinism.md`；`crates/w3-core/src/gameplay.rs:47`）。

## 7. 优点 / 局限 / 坑点

`[取舍]` 优点：零资产合规下把 799 条技能清单、969 条等级真值、367 条行为组合接到确定性内核；局限：语义表已覆盖 213 个真 code 键、槽位按 `d(lvl,i)` 细分、已学等级消费已接线，C10 已接 `useSpecific` 四列 / 逐 code 三类条件规则 / AI 施法决策（`crates/w3-content/src/metadata.rs:143,160`；`crates/w3-core/src/ability_conditional.rs:60`；`crates/w3-core/src/sim_match_ai_casting.rs:16`），C11 已按静态可抽取部分补 `CODE_ACTION_SLOTS` 全量表（117 code / 243 条配对）并由 `code_slot_effects()` 消费槽位真值（`crates/w3-core/src/ability_code_semantics.rs:30`；`crates/w3-core/src/ability_conditional.rs:247`），不再写成「其余 207 个 code 仍走 C9 静态语义表」；剩余局限是共享 helper / 运行时 `ctx` / `SpellApi` 状态依赖不可静态抽取（`openspec/changes/archive/2026-12-26-ability-full-code-semantics/design.md:27,31`）。坑点：同 base code 多 alias 在 `build_ability_behaviors` 里 `out.insert(code, mask)` 会覆盖（`crates/w3-app/src/inject.rs:249`），需后续按 alias 细分；静态 `ABILITY_SEMANTICS`、C10 条件规则表与 C11 全量表都不进 `compute_defs_hash` / 每帧状态哈希（`crates/w3-core/src/gameplay.rs:526`；`crates/w3-core/src/ability_code_semantics.rs:1-10`），两端静态表不同无法由内容身份校验显式拒绝，属 C9 已登记的已知限制、不冒充 ADR 0004 已覆盖；`MAX_CHAIN_LENGTH=16` 属引擎预算（`crates/w3-core/src/ability_conditional.rs:20`）。

## 8. 迁移提示

`[取舍]` 后续批次建议（仅建议）：C10 已接 `useSpecific` 字段语义（`crates/w3-content/src/metadata.rs:143,160`）、把 `value_slot` 按 DataA..I 细分、让 `semantic_effects` 消费已学等级（`crates/w3-core/src/ability_semantics.rs:1132`），并补齐三类逐 code 条件逻辑与 AI 施法决策（`crates/w3-core/src/ability_conditional.rs:60`；`crates/w3-core/src/sim_match_ai_casting.rs:16`）；C11 已落地全量表 / 槽位真值消费 / `Wave` 真值结算 / AI 友敌池（`crates/w3-core/src/ability_code_semantics.rs:30`；`crates/w3-core/src/ability_conditional.rs:247`；`crates/w3-core/src/sim_match_combat.rs:902`；`crates/w3-core/src/sim_match_ai_casting.rs:46`），静态不可抽取的 handler 语义与 alias 细分归后续独立 change（`openspec/changes/archive/2026-12-26-ability-full-code-semantics/design.md:27,31`）。新增权威状态字段 MUST 四处同步并按 ADR 0002 bump 三版本号；本轮零新增权威运行态字段、三版本号仍 24（`docs/decisions/0002-determinism.md`）。

## 9. 源码定位

- 上游：`openwar3/src/sim/spells.ts:1-9,36-234,866,870,1004,1054,1067-1095,1150,1231,1278,1491,1637,1645,1659,1670,1674,1689,1696,1701-1710,1722-1731,1733,1744,1795-1799,1813,1820,2505,2570,2574,2580,2589,5132,5193,5202`；`openwar3/src/data/abilities.ts:30,269,296,521,542,543,666,1031,1297,1397,1438,1630,1698-1699,1825,1969`；`openwar3/src/data/objectData.ts:825,834,842,929,1005,1009`；`openwar3/src/ai/casting.ts:226,497,605,613,618,627,681,691,715-731`；`openwar3/src/ai/index.ts:232`；`openwar3/src/ai/plus/casting.ts:46-70,1228`；`openwar3/src/sim/world.ts:20801`；固定提交 `f66d2830`（`docs/references/UPSTREAM.md:15`）、工作树口径差 `docs/references/UPSTREAM.md:38`、实测记录 `openspec/changes/archive/2026-12-26-ability-conditional-logic-and-ai-casting/decision-memo.md:12,14` 与 `openspec/changes/archive/2026-12-26-ability-full-code-semantics/decision-memo.md:12,14,65`
- 本项目：`crates/w3-content/src/definitions.rs:989,1669,1737`；`crates/w3-app/src/inject.rs:209,249,285`；`crates/w3-core/src/gameplay.rs:47,340,351,2785`；`crates/w3-core/src/ability_semantics.rs:12,35,43,1121,1132`；`crates/w3-core/src/sim_match_combat.rs:834,988`；`crates/w3-core/src/ability_system.rs:1084`；`crates/w3-core/src/ability_runtime.rs:70`；`crates/w3-core/src/ability_effect.rs:99`；`crates/w3-client/src/ability_hud.rs:50`
- 本项目（C10）：`crates/w3-content/src/metadata.rs:44,143,160`；`crates/w3-content/src/definitions.rs:1045,1169,1825`；`crates/w3-app/src/inject.rs:269,473`；`crates/w3-core/src/gameplay.rs:489,529；crates/w3-core/src/gameplay_meta_slots.rs:15,22,27,36`；`crates/w3-core/src/ability_conditional.rs:32,52,60,78,97,270`；`crates/w3-core/src/sim_match_world.rs:1493；crates/w3-core/src/sim_match_ai_casting.rs:16`；`crates/w3-export/src/export/misc.rs:287,325,374`；`tools/scripts/gen_misc_tables.py:368,385,400`
- 本项目（C11）：`crates/w3-core/src/ability_code_semantics.rs:1-10,16,23,30,859,862`；`crates/w3-core/src/lib.rs:49-51`；`crates/w3-core/src/ability_conditional.rs:178,234,247,270,293`；`crates/w3-core/src/sim_match_combat.rs:902`；`crates/w3-core/src/sim_match_ai_casting.rs:46,58-76`；`openspec/changes/archive/2026-12-26-ability-full-code-semantics/design.md:16-20,27,31`
- 规格：`openspec/specs/ability-system/spec.md`；规则：`docs/references/WC3-MELEE-RULES.md` §0.1 / 附录 R6 技能独立行
