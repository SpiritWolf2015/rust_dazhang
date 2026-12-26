# Proposal — ability-semantics-anchor-reconciliation

## Why

C8 `ability-semantics-completion` 的 `critic` 只读代码门报 2 个 blocker 与 4 项 residual，经主 agent 逐条只读复核确认成立：① 语义表与全部文档锚取自 `openwar3` 工作树 HEAD `2c779812`（`SPELL_HANDLERS` `:1814`、`d()` `:943`、`waveSchedule` `:1133`），却标 `UPSTREAM.md:15` 固定提交 `f66d2830` 的锚；固定提交实测 `SpellApi` `:36`、`d()` `:870`、`waveSchedule` `:1054`、`SPELL_HANDLERS` `:1696`，逐锚打开失败。② `ABILITY_SEMANTICS` 216 条混入 `kind` / `opts` / `rank` 三个对象字段伪键（恰好 4 字符），真 code 键为 213。另有等级索引未钳到 `def.levels` 导致静默零值降级、静态表不进 `defs_hash` 的陈述失实、proposal/tasks 未引用 `R-x.y` 与 S1–S6、索引 `updated` 与形态①验证记录等 residual。按 `CODEBUDDY.md §9`「归档历史件残留措辞由后续独立 change 收口」与「一次代码门」纪律，本 change 收口上述结论，不改已归档 C8 快照；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` 与 `S3` / `S4` 为需求源，1.0 范围 S1–S6 不变。

## What Changes

- 用 `git show f66d2830:src/sim/spells.ts` 重抽取：`SPELL_HANDLERS` 的 **213 个真 code 键**（排除 `kind` / `opts` / `rank` 等对象字段），`value_slot` 按固定提交 handler body 首次 `d(lvl, i)` 索引细分（40 个非 0，分布 0/1/2/4/5），重生成 `crates/w3-core/src/ability_semantics.rs`。
- 全部文档锚就地订正为固定提交实测行号（`:36,870,1054,1696` 等），`[已核]` 结论与锚一致；`docs/porting/openwar3/details/01-技能语义注册表与分派.md`、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md`、索引 `updated`、规则文档 §15 / 附录 R6、ADR 0002 复核记录、里程碑 §8 同步。
- 修等级索引钳位：`semantic_effects()` 把 `level_index` 钳到 `def.levels` 范围，超范围回落末级而非静默零值；补专项用例。
- 订正失实陈述：静态 `ABILITY_SEMANTICS` 不进 `compute_defs_hash` / `content_hash`，两端静态表不同无法由内容身份校验显式拒绝，登记为已知限制；**不改**三版本号（仍 24）、golden hash `0xaf2ac97d2437a5dc`。
- 补 `R-x.y` / S1–S6 引用、索引 `updated: 2026-12-26`、ADR 0002 粗体破损、形态①改坏被测代码的 A-B 对照与验证记录。
- 零新增权威运行态字段、不改四处同步 / proto / 快照形状 / 状态哈希参与字段集合；不改 JASS VM（用户 2026-12-26 拍板）。

## Capabilities

- **New Capabilities**: 无。
- **Modified Capabilities**: `ability-system`（ADDED requirement「固定提交锚与技能语义表真值一致性」及其 Scenario）。

## Impact

- 代码：`crates/w3-core/src/ability_semantics.rs`（重生成表 + 钳位）、`crates/w3-app/tests/ability_semantics_dispatch.rs`（断言改 213 / 伪键排除 / 钳位用例 / 形态① A-B）。
- 文档：`docs/porting/**` 两篇与索引、`docs/references/WC3-MELEE-RULES.md` §15 / R6、`docs/decisions/0002-determinism.md` 复核记录、`docs/roadmap/1.0-gameplay-milestones.md` §8、四件套与决策纪要。
- 测试：全量 CPU 回归 + `determinism` 35 passed + 专项 ≥6 项含形态① A-B 对照。
- 参考项目：`openwar3`（MIT，固定提交 `f66d2830`，`docs/references/UPSTREAM.md:15`，矩阵 T7）实现逻辑用 Rust 重写、不复制 TypeScript 源文件；`WarsmashModEngine`（AGPLv3）只读语义参考不复制代码；openwar3 结论不作 WC3 玩法 / JASS / 格式 / 数值 / 规则事实来源。
