# Proposal — ability-behavior-primitives

## Why

C1 已把本机导出 `AbilityData` 的多等级真值与 `code` 语义码注入冻结定义，但 `w3-core` 的效果 / 行为码表仍是 P11 期的 13 种 `EffectKind` 与 9 种 `BehaviorKind`，`apply_ability_effect()` 只有九个分支，无法表达只读核实的 `openwar3` `SpellApi`（约百个方法：`dispel` / `unitsInArea` / `launchWave` / `summonMany` / `revealPlace` / `raiseCorpses` / 自动施法 / 引导等）与 `WarsmashModEngine` `abilityBehaviors/*.json` 的 343 种 DSL 动作类别。C2 是 1.0 技能全量六棒中的第二棒：补齐原语集合与统一结算消费点，为 C3「语义码 → 行为组合分派」与 C4–C6 分域技能提供可组合、可哈希、确定性的原语面。

## What Changes

- `w3-core::EffectKind` 追加唯一稳定码（旧码 0–12 逐字节不动）：`Dispel` / `AreaDamage` / `Wave` / `Reveal` / `SummonUnit` / `Resurrect` / `Autocast` / `Channel`，`effect_kind_code()` / `decode_effect_kind()` / `BuffCategory::from_effect_kind()` 穷尽匹配同步。
- `w3-core::BehaviorKind` 追加对应 8 种原语（`BEHAVIOR_KIND_COUNT` 9→17），`BehaviorCatalog::synthetic()` 由 `ALL` 自动注册新增条目，`code()` / `from_code()` / `effect_kind()` 同步；`compute_defs_hash()` 既有编码段自动覆盖新增目录条目。
- `apply_ability_effect()` 追加 8 个查表分派分支，复用既有 `AbilitySystemState` 权威字段（`zones` / `summons` / `chains` / `point_targets` / `passive_procs` / `transformations` / `buff_categories`）与既有 `Settlement` 动作；**零新增权威运行态字段**、不改四处同步 / proto / 快照形状 / 状态哈希字段集合，三版本号仍 24、不 bump。
- 新增原语只由 C3 的数据驱动注册表消费，C2 不接通语义码、不实现任何具名技能、不升级 JASS VM（用户 2026-12-26 拍板）。
- 因 `BehaviorCatalog::synthetic()` 条目增加使 `defs_hash` 变化，golden hash 按新实现连跑两次实跑重取（不沿用 v24 旧值、不冒充可免跑）；该变化属定义层内容身份（ADR 0004），不是快照 / 网络格式变更。

## Capabilities

- **New Capabilities**: 无。
- **Modified Capabilities**: `ability-system`（ADDED requirement「技能行为原语集合与统一结算消费点」及其 Scenario）。

## Impact

- 代码：`crates/w3-core/src/gameplay.rs`（`EffectKind` / 码表 / `BuffCategory`）、`crates/w3-core/src/ability_system.rs`（`BehaviorKind` / `ALL` / 码表）、`crates/w3-core/src/sim_match_combat.rs`（`apply_ability_effect` 分支）、`crates/w3-core/src/lib.rs` 导出；`crates/w3-client/src/melee/defs.rs` 合成夹具不受影响。
- 测试：码表往返 / 全码唯一 / 目录条目数 / 8 个新分支的权威态写入 / 双实例逐帧哈希与快照一致 / 形态①反向验证（漏接码表或漏接分派分支的缺陷态必被检出）。
- 文档：`docs/decisions/0002-determinism.md` 复核记录、`docs/references/WC3-MELEE-RULES.md` 附录 R6 行末列与 §15、`docs/roadmap/1.0-gameplay-milestones.md` §8。
- 参考项目：`WarsmashModEngine`（AGPLv3，固定提交 `f9e0aeed`，矩阵 T4）只读借鉴 `abilityBehaviors/*.json` 的动作类别与 `CAbility*` 分派结构；`openwar3`（MIT，固定提交 `f66d2830`，矩阵 T7）只读借鉴 `src/sim/spells.ts::SpellApi` 的动作类别与 `SPELL_HANDLERS` 查表分派。两者均不复制代码、不引入依赖、不作子模块；openwar3 实测 / 自述结论不作 WC3 玩法事实来源（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）。
- 资产 / 法律：提交物零四字符 rawcode / MPQ 派生名称 / 数值字面量（ADR 0001 路径 A / ADR 0004）。
