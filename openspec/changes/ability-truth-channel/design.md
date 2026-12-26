# Design — ability-truth-channel

## Context

见 `proposal.md` 的 Why / What Changes；本文件只写「怎么实现」。现状（已逐锚复核）：`crates/w3-content/src/definitions.rs:301-388` 的 `AbilityDef` 只解析 level 1 的 `DataA1..I1` / `Cost1` / `Cool1` / `Cast1` / `Dur1` / `HeroDur1` / `Rng1` / `Area1` / `targs1` / `UnitID1` / `BuffID1` / `EfctID1` 与 `code` / `levels` / `reqLevel` 等列；本机 `AbilityData.yaml` 实有 95 列 / 803 行（含 `DataA1..DataI{N}` 多等级列），真值载体齐备但未消费。`crates/w3-app/src/inject.rs:254-289` 把 `DataA1..I1` 一律映射为 `EffectKind::Damage` 且 `behavior: 0`；`inject.rs:443` 的 `behavior_id = definition_id("behavior:<alias>")` 是稳定派生中性键，不指向真实行为目录（M1 `decision-memo.md:28` 明确真值接通归后续批次）。`crates/w3-core/src/gameplay.rs:349-357` 的 `AbilityDef` 只有模板参数 + 效果组合 + 注册行为 ID，`:560-567` 的定义哈希逐字段编码这五项。

用户 2026-12-26 拍板：不升级 JASS VM、技能走 code 分派；按 C1→C6 连续实施。本 change 是 C1，只做定义层真值通道，不动权威运行态、不动分派、不动 JASS VM。

## Goals / Non-Goals

- **Goals**：把本机导出表已有的多等级数值列、字符串列与 `code` 列以零资产方式注入冻结定义，使 C2/C3 有可消费、可哈希、联机两端可校验的真值载体；缺表 / 缺列时既有合成夹具与 `defs_hash` 逐字节不变。
- **Non-Goals**：不扩展 `BehaviorKind` / `EffectKind` / `Settlement`（归 C2）；不接通语义码 → 行为组合分派（归 C3）；不实现任何具名技能（归 C4–C6）；不改 `CommandKind` / proto / 快照形状 / 三版本号；不做自定义地图 / 战役 / Mod API（N3 / ADR 0003）；不升级 JASS VM。

## Decisions

- **D1 语义码由 `code` 列 FNV 派生，不引入 code → 语义映射层**。`code` 是四字符 rawcode（ADR 0001 禁止入库），故 `w3-app` 用 `definition_id("code:<code>")` 得 `DefId` 语义码，与既有 `definition_id(alias)` 同空间、加固定前缀避免与别名键混淆。仓库不含任何 code 字面量、不含"哪个 code 是什么技能"的映射表；语义码只是稳定键，其"是什么行为"由 C3 的数据驱动注册表在运行时由本机导出数据派生。
  - 备选① 在仓库写 `code → 行为语义` 常量表：被否，直接违反 ADR 0001 路径 A / ADR 0004「真值不冻结进权威定义」与 `ability_system.rs:19-21` 的「MUST NOT 引入四字符 ID → DefId 映射层」。备选② 复用 M1 清单的 `behavior_id`：被否，它是 `behavior:<alias>` 中性键，不携带 `code` 分派语义也不携带等级真值，且已在 `WC3-MELEE-RULES.md:409` 登记为「真值接通未承接」，复用会掩盖断链。
- **D2 多等级真值用定宽整数 `Vec<AbilityLevelDef>`，字符串列一律 FNV 成 `DefId`**。`levels` 列钳制等级数（上限按既有导出分布取结构上限，不臆造精确数字）；每等级承载 `data_a..data_i` / `cost` / `cooldown_frames` / `cast_frames` / `duration_frames` / `hero_duration_frames` / `area_raw` / `range_raw` 与 `targs` / `unit_id` / `buff_id` / `effect_id` 四个派生键。定点列沿用既有 `fixed_to_frames` / `fixed_to_int` 口径；字符串列不保留明文，避免 MPQ 派生名称进仓库与 `content_hash`。
  - 备选 保留字符串列供表现层显示：被否，本 change 不需要显示，且字符串一旦进 `FrozenDefinitions` 就要决定哈希与快照编码，扩大确定性与合规面；表现层文案走既有 i18n / 运行时本机数据路径。
- **D3 定义哈希只在非空时追加编码段**。`compute_defs_hash()` 对新增的 `semantic_code` 与 `levels` 采用「非空才追加」的既有口径（参照 `static_placements` / `jass_scripts`，`gameplay.rs:640-652`）：合成夹具与空表路径逐字节不变，golden hash 无需重取；真实导出数据下 `defs_hash` 变化属 ADR 0004 既有内容身份校验范畴、非格式变更，联机两端定义不一致由既有校验显式拒绝。
- **D4 零新增权威运行态字段、不 bump 三版本号**。新增字段全属定义层内容（进 `compute_defs_hash` / `content_hash` / 快照头部），MUST NOT 进 `compute_state_hash()` / `compute_state_hash` 四处同步 / `first_difference()` 的运行态分支。沿用 M1（`0002-determinism.md:163`）与 M6（`jass_vm.rs` 登记段）先例：`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24。
- **D5 消费点中性回落，不提前改变玩法**。`resolve_effects()`（`gameplay.rs:2761`）与 `apply_ability_effect()`（`sim_match_combat.rs:612`）在 C1 不改；语义码与等级真值只被登记，C3 才消费。避免"数据已注入但行为不通"中间态产生非确定性副作用。

## 参考项目对照

- **WarsmashModEngine**（AGPLv3，矩阵 T4，固定提交 `f9e0aeed`）：`core/src/com/etheller/warsmash/viewer5/handlers/w3x/simulation/data/CAbilityData.java:76` 的 `registerCodes()` 按 base `code` 注册 113 个 `CAbilityTypeDefinition`；`:362` 的 `getAbilityType()` 从 `abilityData.get(alias)` 读 SLK `code` 列后查表分派（这正是上一轮黄色警告 `CAbilityHero.java:117` 的成因）；`abilities/types/impl/CAbilityType*LevelData.java`（70 个）承载逐等级 `manaCost` / `castRange` / `duration` 等。借鉴：**base code 作为分派键、逐等级数值与本表分离**的结构语义。不复制任何 Java / LibGDX 代码、不引入依赖、不把其按种族分组的原创设定冒充经典事实（AGPLv3 与 GPLv3 组合有条件，ADR 0001 复核点不放宽）。
- **openwar3**（MIT，矩阵 T7，固定提交 `f66d2830`，本地实测 HEAD 已前进、按 `UPSTREAM.md:38` 沿用 `[待核]` 口径不写死任一为已核）：`src/data/abilities.ts:1655` 的 `loadAbilityRegistry(vfs)` 运行时合并 `AbilityData.slk` + 各族 `*AbilityFunc.txt` + `*AbilityStrings.txt`，`:680` 的 `KNOWN_ABILITIES`（322 个 code → `{target, autocast}`）与 `src/sim/spells.ts:1814` 的 `SPELL_HANDLERS`（199 个 code → Handler）构成「code 查表分派 + 本机数值」模块化接缝；`src/data/abilities.ts:278` 的 `AbilityLevel` 与 `src/sim/spells.ts` 的 `def.levelData[rank-1]` 是逐等级数值通道。借鉴：**运行时数据合并、逐等级数值、code 作分派键**的工程实践。T7 边界：其 README / docs 实测与自述结论一律 `[待核]`、不作本项目已验证事实，WC3 玩法 / JASS / 格式语义仍以 T3 / T4 / T5 为准，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威；MIT 与 GPLv3 单向兼容，只读、不复制代码、不引入依赖、不作子模块。
- **JASS VM 定位核实**：`openwar3` `src/jass/`（`interpreter.ts` 3467 行 / `parser.ts` 433 / `runtime.ts` 2986 / `natives/*` 约 50 文件）执行 `war3map.j` 的 `config()` / `main()`、`blizzard.j` melee 库与自定义地图触发器（`src/world/triggers.ts` 的 `MELEE_INIT_FUNCS`）；`src/sim/spells.ts` 不 import jass，`src/game/jassHooks.ts` 只是 `EngineHooks` 世界状态桥接。故标准技能效果不依赖 JASS VM，支持用户 2026-12-26「不升级 JASS VM」拍板；本项目 M6 `crates/w3-core/src/jass_vm.rs` 保持既有定位（只产出 `GameplayCommandKind` 值，R7.6 明确 VM MUST NOT 直接执行任意 JASS 技能）。
- **架构一致性**：本 change 的「语义码 + 多等级真值」落在既有 `FrozenDefinitions` 定义层，与既有 `BehaviorCatalog` / `EffectKind` / `Settlement` 分层不冲突；后续 C2/C3 只扩展注册表与消费点，不改 `w3-core` 依赖方向（ADR 0002 §5）与表现层只读边界。

## Risks / Trade-offs

- [Risk] `definition_id("code:<code>")` 与既有别名 / 行为键发生 FNV 碰撞 → Mitigation：前缀分段 + 显式 `DuplicateId` 拒绝（沿用 `inject.rs:430-433` 口径），新增回归含碰撞拒绝判据。
- [Risk] 多等级列数不一致或缺列导致等级真值错位 → Mitigation：等级数由 `levels` 列钳制、逐列缺席按显式 0 / 空表达，不回落编译期真值常量；回归覆盖缺列与等级上界。
- [Risk] 真实导出数据下 `defs_hash` 变化使联机两端定义不一致 → Mitigation：属 ADR 0004 既有内容身份校验范畴，由 `MatchConfig.content_hash` 显式拒绝、不静默降级；不改 proto / 三版本号。
- [Risk] 「结构已接线」被误读为「技能已实现」 → Mitigation：`decision-memo.md` 与规则文档按附录三态判定如实登记「部分落地」，C1 只做真值通道；CPU 回归 MUST NOT 冒充规则已完整实现 / 已人工验收。

## Migration Plan

无运行时迁移：新增定义层字段在缺表 / 空表时逐字节回落既有字节链，旧快照 / 回放 / 网络包格式不变。回滚只需移除非空注入段，合成夹具行为与 `defs_hash` 恢复原值。

## Open Questions

无。C3 的「语义码 → 行为组合注册表」具体形状由 C3 规格门拍板，不影响本 change 的 specs / 方案 / 任务分解（沿用 M1 `decision-memo.md:32` 的先例，但本 change 不预设结论）。
