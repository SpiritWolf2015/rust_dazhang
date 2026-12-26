# Proposal — ability-semantics-completion

## Why

`ability-semantics-registry`（C7 追溯补规格）已把 `openwar3` 的 `SPELL_HANDLERS` 动作组合用 Rust 重写为 `ABILITY_SEMANTICS`，但只读核实确认三处具体缺口：注册表只覆盖 157 / 216 个 handler code（部分 handler 是单表达式 / 内联逻辑，未按 code 键全量抽取）、`value_slot` 统一为 0（上游 `d(lvl, i)` 索引分布 0–5，40 个 code 用非 0 槽位（按 code 键切块统计））、`semantic_effects()` 只取 `def.levels.first()`（上游按 `def.levelData[rank-1]` 消费已学等级）。本 change 按用户 2026-12-26 拍板「按 openwar3 实现逻辑用 Rust 实现」与「后续批次 MUST 按 OpenSpec 流程新建 change」，把这三处补齐；不改 JASS VM、不改确定性契约。

## What Changes

- `ABILITY_SEMANTICS` 按 `openwar3` `src/sim/spells.ts::SPELL_HANDLERS` 的 **216 个 code 键全量**重生成（含单表达式 / 内联 handler），动作组合由 handler 体的共享动作函数集合派生；`value_slot` 按该 body 内首次 `d(lvl, i)` 的索引细分（0–5，对应 DataA..DataF），无 `d()` 调用取 0。
- `semantic_effects()` 接收等级索引，`resolve_effects()` 从 `WorldGameplayState` 的 `ability_levels` 按 `(caster, ability)` 取已学等级换算索引并钳到 `def.levels` 范围；`resolve_effects` 增加 `caster: EntityId` 参数，4 处调用点同步（`EntityId::NONE` 回落首级）。
- 新增回归：注册表条目数与 code 唯一性、非 0 槽位分布、`d(lvl,i)` 索引与 `value_slot` 一致性、动态等级取 `levels[rank-1]` 数值、缺等级中性回落；形态①反向验证。
- 零新增权威运行态字段、不改四处同步 / proto / 快照形状 / 状态哈希参与字段集合、三版本号仍 24、golden hash `0xaf2ac97d2437a5dc` 不变。
- 同步 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 就地刷新锚与结论（知识库与代码同步），规则文档 §15 / 附录 R6 行末列、ADR 0002 复核记录、里程碑 §8。

## Capabilities

- **New Capabilities**: 无。
- **Modified Capabilities**: `ability-system`（ADDED requirement「全量语义注册表与逐等级数值槽位」及其 Scenario）。

## Impact

- 代码：`crates/w3-core/src/ability_semantics.rs`（重生成表 + `semantic_effects` 签名）、`crates/w3-core/src/gameplay.rs`（`resolve_effects` 签名与等级索引）、`crates/w3-core/src/sim_match_combat.rs` 调用点、`crates/w3-app/tests/ability_catalog_injection.rs` 与 `ability_semantics_dispatch.rs` 调用点、新增专项回归。
- 测试：全量 CPU 回归 + `determinism` 35 passed + 专项 ≥4 项含形态①。
- 文档：`docs/porting/**` 两篇与索引、规则文档 §15 / R6、ADR 0002 复核记录、里程碑 §8、四件套与决策纪要。
- 参考项目：`openwar3`（MIT，固定提交 `f66d2830`，矩阵 T7）实现逻辑用 Rust 重写、不复制 TypeScript 源文件；`WarsmashModEngine`（AGPLv3）仍只读语义参考不复制代码；openwar3 结论不作 WC3 玩法 / JASS / 格式 / 数值 / 规则事实来源（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）。
