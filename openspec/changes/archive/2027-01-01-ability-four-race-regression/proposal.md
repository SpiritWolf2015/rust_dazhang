## Why

按伞 change `ability-full-completion-milestone` 总纲 §2.9 与 `docs/roadmap/1.0-gameplay-milestones.md` §4 M4「按 `openwar3` 完整实现技能」，逐个新建子 change 承接技能子功能模块。只读核实 `openwar3/src/sim/spells.ts:1696` `SPELL_HANDLERS` 199 键、`docs/melee-ai.md` / `docs/night-elf.md` / `docs/creeps.md`；本项目已承接逐 code 分派与静态表，但**缺四族技能全量回归的分派键与族别分区**这一子功能形状。依据 1.0 范围 `S3` / `S4` 与 `WC3-MELEE-RULES.md` 的 `R6` / `R12.2` / `R12.4`，引用 ADR 0001 / 0002 / 0004。

## What Changes

- 新增 `crates/w3-core/src/ability_four_race_regression_rules.rs`：`RaceSlot` 枚举、`CodeShape` / `RACE_REGRESSION_SLOTS` 稳定序静态表、`race_slot()` 纯函数；同模块外置 `ability_four_race_regression_rules_tests.rs` 含形态①反例元断言；`lib.rs` 补模块声明与重导出。
- 重跑 `cargo test -p w3-core --lib ability_four_race_regression_rules`、`cargo test -p w3-core --test determinism -- --nocapture`、`cargo fmt --all -- --check`，三版本号 29 不变。
- 按 §14 第 5 条与 `openspec/config.yaml` 的 `rules.tasks` 同步三类文档结论并在总纲 §2.9 勾选；不改 `R-x.y` 条文正文、不新增里程碑编号、S1–S6 / N1–N6 不变。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ability-system`：新增「四族技能全量 CPU 回归形状分类与精确查表」「反向验证与三类文档同步诚实边界」两条 requirement 与可执行 Scenario。

## Impact

- 代码：`crates/w3-core/src/ability_four_race_regression_rules.rs` / `ability_four_race_regression_rules_tests.rs` / `lib.rs`；不新增权威运行态字段、不 bump 三版本号。
- 文档：`WC3-MELEE-RULES.md`、`docs/porting/00-索引.md`、`docs/analysis/core/` 技能篇目；门禁由 `verify_all.py` 的 Python 部分与三个知识库门禁复核，cargo 结论由 Debian13 VM 回传。
- 确定性：不触碰 ADR 0002 契约。
