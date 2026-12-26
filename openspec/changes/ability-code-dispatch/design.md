# Design — ability-code-dispatch

## Context

见 `proposal.md` 的 Why / What Changes；本文件只写「怎么实现」。现状：`crates/w3-core/src/gameplay.rs:2761` 的 `resolve_effects()` 只返回 `AbilityDef.effects` 与按 `behavior` ID 注册的目录原语；C1 的 `semantic_code` / `levels` 无人消费；`crates/w3-app/src/inject.rs:443` 的 `behavior_id` 是 `behavior:<alias>` 中性键，`WC3-MELEE-RULES.md:409` 明确「行为原语真值接通未承接」。本机导出 `AbilityData.yaml` 只读聚合核实：95 列 / 803 行，`code` 799、`targs` 3199、`Area` 2388、`Rng` 3184、`UnitID` 272、`BuffID` 685、`EfctID` 113、`DataA` 3164、`Dur` / `HeroDur` / `Cost` / `Cool` 各 3187，结构特征足以派生行为组合且无需任何 code 字面量表。

用户 2026-12-26 拍板不升级 JASS VM、按 C1→C6 连续实施。C3 只接通分派，不改具名技能规则（C4–C6）。

## Goals / Non-Goals

- **Goals**：把语义码 → 行为组合的映射做成运行时由本机导出表结构特征派生的定义层注册表，并让 `resolve_effects()` 经 C2 原语消费点生效；零 rawcode / 技能名 / 数值字面量入仓库，零新增权威运行态字段，不 bump 三版本号。
- **Non-Goals**：不实现四族 / 酒馆 / 建筑 / 兵种的分域规则与判据（归 C4–C6）；不扩展原语集合（归 C2 已完成）；不改 `CommandKind` / proto / 快照形状 / 状态哈希参与字段集合；不升级 JASS VM；不做自定义地图 / 战役 / Mod API（N3 / ADR 0003）。

## Decisions

- **D1 行为组合由结构特征派生，不写 code → 语义表**。内容层从 C1 的 `AbilityLevelRow`（首级真值行）派生 `AbilityBehaviorRow { alias, behavior_mask }`；位由列的存在 / 非零决定：数值列 → `Damage`，`UnitID` → `SummonUnit`，`BuffID` → `Dispel`，`EfctID` → `Reveal`，`Area` → `AreaDamage`，`Rng` 或 `targs` 含点目标 → `PointTarget`，`Dur` / `HeroDur` → `Channel`。app 层用 `definition_id("code:<code>")` 得语义码作键。
  - 备选① 在仓库写 `code → 行为原语` 常量表（照搬参考项目形态）：被否，直接违反 ADR 0001 路径 A / ADR 0004 与 `ability_system.rs:19-21`「MUST NOT 引入四字符 ID → DefId 映射层」，且 199 / 113 个 code 无法逐项人工核对。备选② 复用 M1 的 `behavior_id`：被否，那是 `behavior:<alias>` 中性键，不携带 code 分派语义。备选③ 由 `AbilityMetaData.slk` 的字段名语义推导：本机当前导出目录无该表产物、且 `w3-content::metadata` 合并层尚未覆盖技能字段，作为可选后续增强、不阻塞 C3。
- **D2 内核位表是合成原创结构码，注册表是定义层内容**。`ABILITY_BEHAVIOR_BITS: [(u64, EffectKind)]` 固定位 → `EffectKind` 映射（不携带任何 MPQ 派生值）；`FrozenDefinitions.ability_behaviors: BTreeMap<DefId, u64>` 按 `DefId` 稳定序注入，`compute_defs_hash()` **只在非空时追加编码段**（合成夹具与空表路径逐字节不变），`resolve_effects()` 按语义码查表、按位序追加 `EffectDef { kind, amount: 0, duration_frames: 0 }`。
  - 备选 把注册表放进 `AbilitySystemState` 权威态：被否，它是冻结定义内容、不随帧变化，进状态哈希会破坏 ADR 0002 §5 的分层且触发四处同步与版本号 bump。
- **D3 零新增权威运行态字段、不 bump 三版本号、golden hash 不变**。注册表属定义层内容，只进 `compute_defs_hash()` / `content_hash()` / 快照头部；真实导出数据下 `defs_hash` 变化属 ADR 0004 既有内容身份校验范畴。`golden_hash` 例程走合成定义（空注册表），字节链不变、无需重取。
- **D4 消费点复用既有链**：`resolve_effects()` 追加的原语经既有 `apply_ability_effects()` → `apply_effect()` → `apply_ability_effect()` / C2 的 `apply_extended_ability_effect()` 消费，`EffectCompositionState` 组合记录与 R5 真值消费链不变，不新增帧阶段 / 命令变体 / 独立随机流。

## 参考项目对照

- **WarsmashModEngine**（AGPLv3，矩阵 T4，固定提交 `f9e0aeed`）：`data/CAbilityData.java:76,362` 的 `registerCodes()` 按 base `code` 查表分派 113 个 `CAbilityTypeDefinition`；`core/assets/abilityBehaviors/*.json` 16 文件 / 76 条 `abilityList` / 343 种 `type` 动作与回调。借鉴：**code 作分派键、行为由动作组合表达**。不复制 Java / LibGDX 代码、不引入依赖、不把其按种族分组的原创设定冒充经典事实（AGPLv3 与 GPLv3 组合有条件，ADR 0001 复核点不放宽）。
- **openwar3**（MIT，矩阵 T7，固定提交 `f66d2830`）：`src/data/abilities.ts:1655` 的 `loadAbilityRegistry(vfs)` 运行时合并 SLK / Func / Strings，`:680` 的 `KNOWN_ABILITIES`（322 code）、`src/sim/spells.ts:1814` 的 `SPELL_HANDLERS`（199 code → Handler），`AbilityDef.levelData[rank-1]` 逐等级数值。借鉴：**运行时数据合并 + code 查表 + 逐等级数值**。T7 边界：README / docs 实测与自述结论一律 `[待核]`、不作本项目已验证事实，WC3 玩法 / JASS / 格式语义仍以 T3 / T4 / T5 为准，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威；MIT 与 GPLv3 单向兼容，只读、不复制代码、不引入依赖、不作子模块。
- **合规差异（如实登记）**：参考项目把「哪个 code 对应什么行为」写在代码里；本项目因 ADR 0001 路径 A 不能写该表，改由本机导出表的列结构自动派生行为组合位掩码。这是本项目的 `[取舍]`，不等价于参考项目逐 code 手工 handler 的语义精度；C4–C6 按分域规则细化，不冒充已逐项对齐。
- **JASS VM 定位**：`openwar3` `src/sim/spells.ts` 不 import jass、`src/world/triggers.ts` 说明 `src/jass/` 服务 `war3map.j` / melee 初始化与自定义地图触发器；本项目 M6 `crates/w3-core/src/jass_vm.rs` 保持既有定位，支持用户 2026-12-26「不升级 JASS VM」拍板。

## Risks / Trade-offs

- [Risk] 结构特征派生不等价于逐 code 手工语义，某些技能行为组合不完整或过宽 → Mitigation：如实登记为 `[取舍]`，C4–C6 按分域规则细化；位表只覆盖可由导出列判定的原语，不臆造。
- [Risk] 注册表注入改变 `defs_hash` 使联机两端定义不一致 → Mitigation：属 ADR 0004 既有内容身份校验范畴，由 `MatchConfig.content_hash` 显式拒绝、不静默降级；不改 proto / 三版本号。
- [Risk] `resolve_effects` 追加原语后破坏既有确定性 / 组合记录 → Mitigation：沿用既有效果链与唯一状态所有者，双实例逐帧哈希 / 快照一致回归 + 形态①反向验证。

## Migration Plan

无运行时迁移：注册表为空表时逐字节回落既有字节链，旧快照 / 回放 / 网络包格式不变。回滚只需移除非空注入段与 `resolve_effects` 追加逻辑。

## Open Questions

无。C4–C6 的分域规则细化由各自规格门拍板，不影响本 change 的 specs / 方案 / 任务分解。
