# Proposal — ability-code-dispatch

## Why

C1 已把 `AbilityData` 的 `code` 列派生成语义码并随逐等级真值注入冻结定义，C2 已提供 17 种可组合行为原语与统一结算消费点；但 `resolve_effects()` 仍只返回 `AbilityDef.effects`，`behavior_id` 是中性键、`semantic_code` 无人消费，真实导出路径下施法只产生若干条 `Damage` 效果，九种原语一次都不会触发（上一轮只读核实确认的断链）。只读核实 `openwar3` 的 `src/sim/spells.ts::SPELL_HANDLERS`（199 个 code → Handler）与 `WarsmashModEngine` 的 `CAbilityData.registerCodes()`（113 个 code → 工厂）后确认语义由 code 分派；但四字符 rawcode 与「哪个 code 是什么技能」的表 MUST NOT 进仓库（ADR 0001 路径 A / ADR 0004）。本 change 用**本机导出表的结构特征**（`UnitID` / `BuffID` / `EfctID` / `Area` / `Rng` / `Dur` / `HeroDur` / `targs` / `DataA..I`）自动派生每个语义码的行为组合位掩码，运行时注册进冻结定义并由统一消费点分派，仓库零 rawcode / 零技能名 / 零数值字面量。C3 是六棒中的第三棒，接通后全部 799 条技能按各自数据具备行为组合，C4–C6 再细化分域规则与判据。

## What Changes

- `w3-content` 新增 `AbilityBehaviorRow` 与 `parse_ability_behaviors`：由 C1 的逐等级真值行按结构特征派生「语义键 → 行为组合位掩码」，不读 code 字面量、不写死技能分类。
- `w3-app` 把 `definition_id("code:<code>")` 语义码与位掩码组成 `BTreeMap<DefId, u64>` 经 `with_ability_behaviors` 注入 `w3-core::FrozenDefinitions`；缺表 / 缺列时为空表、既有字节链逐字节不变。
- `w3-core` 新增定义层段 `ability_behaviors`（按 `DefId` 稳定序），`compute_defs_hash()` 只在非空时追加编码段；`resolve_effects()` 按语义码查表并按固定位表追加对应 `EffectDef` 原语到效果链，由 C2 的 `apply_ability_effect()` / `apply_extended_ability_effect()` 消费。
- 固定位表是内核合成原创结构码（位 → `EffectKind`），不是 MPQ 派生数值 / rawcode / 技能名；行为组合由运行时本机导出数据决定（ADR 0001 路径 A / ADR 0004）。
- **零新增权威运行态字段**、不改四处同步 / proto 命令面 / 快照形状 / 状态哈希参与字段集合，三版本号仍 24、不 bump；golden hash 取合成定义路径（空注册表）保持不变。
- 不改 JASS VM（用户 2026-12-26 拍板）；C4–C6 的分域技能与判据不在本 change。

## Capabilities

- **New Capabilities**: 无。
- **Modified Capabilities**: `ability-system`（ADDED requirement「语义码行为组合的数据驱动分派」及其 Scenario）。

## Impact

- 代码：`crates/w3-content/src/definitions.rs`（`AbilityBehaviorRow` / 派生）、`lib.rs` 导出、`crates/w3-app/src/inject.rs`（注入）、`crates/w3-core/src/gameplay.rs`（定义段 / 哈希 / `resolve_effects`）、`lib.rs`。
- 测试：结构特征派生覆盖率 / 缺列中性 / 位表往返 / `resolve_effects` 追加原语 / 双实例逐帧哈希与快照一致 / 形态①反向验证（漏接注册表或漏接位的缺陷态必被检出）。
- 文档：`docs/decisions/0002-determinism.md` 复核记录、`docs/references/WC3-MELEE-RULES.md` 附录 R6 行末列与 §15、`docs/roadmap/1.0-gameplay-milestones.md` §8。
- 参考项目：`WarsmashModEngine`（AGPLv3，固定提交 `f9e0aeed`，矩阵 T4）只读借鉴 `CAbilityData` 的 code 分派与 `abilityBehaviors/*.json` 动作组合语义；`openwar3`（MIT，固定提交 `f66d2830`，矩阵 T7）只读借鉴 `SPELL_HANDLERS` 的 code → handler 查表与 `AbilityRegistry` 运行时数据合并。均不复制代码 / 不引入依赖 / 不作子模块；openwar3 实测与自述结论不作 WC3 玩法事实来源（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）。
- 资产 / 法律：提交物零四字符 rawcode / MPQ 派生名称 / 数值字面量（ADR 0001 路径 A / ADR 0004）。
