# Design — ability-behavior-primitives

## Context

见 `proposal.md` 的 Why / What Changes；本文件只写「怎么实现」。现状（已逐锚复核）：`crates/w3-core/src/gameplay.rs:302-325` 的 `EffectKind` 13 变体、`:520-555` 的 `effect_kind_code()` / `decode_effect_kind()` 码 0–12；`crates/w3-core/src/ability_system.rs:43` 的 `BEHAVIOR_KIND_COUNT = 9`、`:497-567` 的 `BehaviorKind` 与 `ALL` / `code()` / `from_code()` / `effect_kind()`、`:587-598` 的 `BehaviorCatalog::synthetic()` 按 `ALL` 注册；`:874` 的 `BuffCategory::from_effect_kind()` 是穷尽匹配；`crates/w3-core/src/sim_match_combat.rs:612-800` 的 `apply_ability_effect()` 九个分支写 `zones` / `summons` / `aura_beneficiaries` / `passive_procs` / `transformations` / `point_targets` / `buff_categories` / `chains`，`apply_effect()`（`:563-608`）把非旧四原语的效果转交 `apply_ability_effect()`。

C1 已注入 `semantic_code` / 逐等级真值但不消费；用户 2026-12-26 拍板不升级 JASS VM、按 C1→C6 连续实施。C2 只扩原语面，不动分派、不动具名技能。

## Goals / Non-Goals

- **Goals**：补齐可组合的效果 / 行为原语码表与统一结算消费点，使 C3 能把语义码映射到行为组合；保持旧码逐字节不动、零新增权威运行态字段、不 bump 三版本号。
- **Non-Goals**：不接通「语义码 → 行为组合」注册表（归 C3）；不实现任何具名英雄 / 酒馆 / 建筑 / 兵种技能（归 C4–C6）；不改 `CommandKind` / proto / 快照形状 / 状态哈希参与字段集合；不升级 JASS VM；不做自定义地图 / 战役 / Mod API（N3 / ADR 0003）。

## Decisions

- **D1 只追加唯一稳定码，旧码 0–12 与 `BEHAVIOR_KIND_COUNT` 之前 9 个 `BehaviorKind` 码逐字节不动**。新增 8 种 `EffectKind`（13–20）与 8 种 `BehaviorKind`（9–16），`BEHAVIOR_KIND_COUNT` 9→17。所有码表 / 穷尽匹配（`effect_kind_code` / `decode_effect_kind` / `BuffCategory::from_effect_kind` / `BehaviorKind::code` / `from_code` / `effect_kind` / `ALL`）同步，未知码仍显式拒绝。
  - 备选① 重排码表以贴近参考项目顺序：被否，会改变 `defs_hash` / 快照 / 回放既有字节语义且与 ADR 0002 稳定码契约冲突。备选② 用 `EffectDef.amount` 编码子类型而不扩枚举：被否，散落 magic number、无法经 `BehaviorCatalog` 查表分派、违反 OCP。
- **D2 新原语复用既有 `AbilitySystemState` 权威字段与既有 `Settlement` 动作，零新增权威运行态字段**。新增分支按类别落到 `zones` / `summons` / `chains` / `point_targets` / `passive_procs` / `transformations` / `buff_categories`，不新增 `Snapshot` 顶层字段、不改 `compute_state_hash()` / `first_difference()` / `restore_snapshot()` 四处同步。
  - 备选 为每种原语新增专属权威态字段：被否，按 ADR 0002 §6-8 每种新字段都要四处同步 + bump 三版本号 + golden hash 重取 + 旧版本拒绝，会把 C2 从「原语面」扩成「状态模型变更」，且 C3 尚未确定分派形状、此时定字段过早。
- **D3 `BehaviorCatalog::synthetic()` 由 `ALL` 自动注册新增条目，`compute_defs_hash()` 既有编码段自动覆盖**。`defs_hash` 变化属定义层内容身份（ADR 0004），不是快照 / 网络格式变更，故三版本号仍 24 不 bump；但 `golden_hash` 例程使用合成定义，其 `final_hash` 会随 `defs_hash` 变化，按 M4 体例**按新实现连跑两次实跑重取**、不沿用旧值 `0x04767bcef9797bc6`、不冒充可免跑。
- **D4 消费点中性**：`resolve_effects()`（`gameplay.rs:2761`）与 `execute_cast()` 不改；新原语只在被显式注册 / 注入的效果链中出现，合成夹具与既有 CPU 回归行为不变。C3 才把 `semantic_code` 映射到这些原语组合。

## 参考项目对照

- **WarsmashModEngine**（AGPLv3，矩阵 T4，固定提交 `f9e0aeed`）：`core/assets/abilityBehaviors/*.json` 16 个文件 / 76 条 `abilityList` / 343 种 `type` 动作与回调（只读统计），含 `createUnit` / `createTimedLifeBuff` / `addStateModBuff` / `iterateUnitsInRange` / `getAbilityArea` / `dispel` 类动作；`core/src/com/etheller/warsmash/viewer5/handlers/w3x/simulation/abilities/types/definitions/impl/` 的 `CAbilityTypeDefinition` 分类。借鉴：**动作类别与按目录查表分派**的结构语义。不复制任何 Java / LibGDX 代码、不引入依赖、不把其按种族分组的原创设定冒充经典事实（AGPLv3 与 GPLv3 组合有条件，ADR 0001 复核点不放宽）。
- **openwar3**（MIT，矩阵 T7，固定提交 `f66d2830`）：`src/sim/spells.ts:38` 的 `SpellApi` 接口（`spellDamage` / `spellHeal` / `applyBuff` / `dispel` / `unitsInArea` / `launchWave` / `summonMany` / `sees` / `admits` / `allows` 等）、`:1814` 的 `SPELL_HANDLERS`（199 个 code → Handler）、`:1316` 的 `summonMany` / `:5399` 的 `summonSpell` / `:5390` 的 `raiseCorpses` / `:842` 的 `revealPlace`。借鉴：**动作类别划分与组合式 handler** 的工程实践。T7 边界：其 README / docs 实测与自述结论一律 `[待核]`、不作本项目已验证事实，WC3 玩法 / JASS / 格式语义仍以 T3 / T4 / T5 为准，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威；MIT 与 GPLv3 单向兼容，只读、不复制代码、不引入依赖、不作子模块。
- **JASS VM 定位**：`openwar3` `src/sim/spells.ts` 不 import jass，`src/world/triggers.ts` 说明其 `src/jass/` 执行 `war3map.j` / `blizzard.j` melee 初始化与自定义地图触发器；本项目 M6 `crates/w3-core/src/jass_vm.rs` 保持既有定位（只产出 `GameplayCommandKind` 值，R7.6 明确 VM MUST NOT 直接执行任意 JASS 技能），支持用户 2026-12-26「不升级 JASS VM」拍板。
- **架构一致性**：新原语落在既有 `EffectDef` 组合 + `BehaviorCatalog` 查表 + `Settlement` 单一结算所有者 + `AbilitySystemState` 权威态，不改 `w3-core` 依赖方向（ADR 0002 §5）与表现层只读边界。

## Risks / Trade-offs

- [Risk] 新增码与旧码冲突或某处穷尽匹配漏改 → Mitigation：全码唯一 / 码表往返 / 目录条目数 / `BuffCategory` 覆盖的专项回归，编译期穷尽匹配由 rustc 兜底。
- [Risk] 新原语复用既有字段表达不同语义，被误读为语义已完整实现 → Mitigation：`decision-memo.md` 与规则文档按三态判定如实登记「部分落地」，C2 只提供原语面，C3 才分派、C4–C6 才实现具名技能。
- [Risk] `defs_hash` 变化使联机两端定义不一致 → Mitigation：属 ADR 0004 既有内容身份校验范畴，由 `MatchConfig.content_hash` 显式拒绝、不静默降级；不改 proto / 三版本号。
- [Risk] golden hash 沿用旧值造成虚假通过 → Mitigation：按新实现连跑两次实跑重取、两次输出逐字节一致后登记新值。

## Migration Plan

无运行时迁移：旧码逐字节不动、无新增权威字段、快照 / 回放 / 网络包格式不变。回滚只需移除新增枚举变体与分支，`defs_hash` / golden hash 恢复旧值。

## Open Questions

无。C3 的「语义码 → 行为组合注册表」具体形状由 C3 规格门拍板，不影响本 change 的 specs / 方案 / 任务分解。
