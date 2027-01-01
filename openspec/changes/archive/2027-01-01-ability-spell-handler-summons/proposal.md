## Why

按伞 change `ability-full-completion-milestone` 总纲 §2.2 与 `docs/roadmap/1.0-gameplay-milestones.md` §4 M4「按 `openwar3` 完整实现技能」，逐个新建子 change 承接技能子功能模块。只读核实 `openwar3` 固定提交 `f66d2830` 的 `src/sim/spells.ts:5202` `summonSpell` 与 `:1231` `summonMany` 两个共享 helper、`:2319-2321` / `:4095-4138` / `:4446-4471` 等 handler 的 `{ count, atPoint, ward, tornado }` 选项调用点；本项目 `SPELLAPI_PRIMITIVE_RULES` 已承接 `SpellApiAction::RequestSummon` 形状，但**缺召唤族 code 与形状分类**这一子功能。依据 1.0 范围 `S3` / `S4` 与 `WC3-MELEE-RULES.md` 的 `R6` / `R12.2` / `R12.4`，引用 ADR 0001 / 0002 / 0004。

## What Changes

- 新增 `crates/w3-core/src/ability_summon_rules.rs`：`SummonShape` 六类形状、`SummonRule` / `SUMMON_RULES`（15 条按 code 字面量稳定序）、`summon_shape()` / `is_many()` 纯函数；同模块外置 `ability_summon_rules_tests.rs` 含形态①反例元断言；`lib.rs` 补模块声明与重导出。
- 重跑 `cargo test -p w3-core --lib ability_summon_rules`、`cargo test -p w3-core --test determinism -- --nocapture`、`cargo fmt --all -- --check`，三版本号 29 不变。
- 按 §14 第 5 条与 `openspec/config.yaml` 的 `rules.tasks` 同步三类文档结论，并在总纲 §2.2 勾选；不改 `R-x.y` 条文正文、不新增里程碑编号、S1–S6 / N1–N6 不变。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ability-system`：新增「召唤族逐 code 形状分类与精确查表」「反向验证与三类文档同步诚实边界」两条 requirement 与可执行 Scenario。

## Impact

- 代码：`crates/w3-core/src/ability_summon_rules.rs` / `ability_summon_rules_tests.rs` / `lib.rs`；不新增权威运行态字段、不 bump 三版本号。
- 文档：`WC3-MELEE-RULES.md`、`docs/porting/00-索引.md`、`docs/analysis/core/06-技能分域与光环.md`；门禁由 `verify_all.py` 的 Python 部分与三个知识库门禁复核，cargo 结论由 Debian13 VM 回传。
- 确定性：不触碰 ADR 0002 契约。
