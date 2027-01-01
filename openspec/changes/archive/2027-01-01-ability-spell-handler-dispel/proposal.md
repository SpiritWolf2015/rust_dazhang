## Why

按伞 change `ability-full-completion-milestone` 总纲 §2.1 与 2027-01-01 重排的 `docs/roadmap/1.0-gameplay-milestones.md` §4 M4「按 `openwar3` 完整实现技能」，逐个新建子 change 承接技能子功能模块。只读核实 `openwar3` 固定提交 `f66d2830` 的 `src/sim/spells.ts:1303` `DISPEL_CODES`（`Aprg Adis Aadm Advm Adch` 五个驱散族基 code）、`:1306` `worthDispelling` 与 `:1352-1356` `survivesDispel`（`undispellable` / AURA / `SLOWED_BUFF` / STUN 四类存活 + `untilHealed` Sanctuary 例外），以及 `SpellApiAction::Dispel` 的 8 个 `api.dispel` 调用点；本项目已有逐 code 动作语义与 `SpellApiAction::Dispel`，但**缺驱散族集合与 buff 存活判据**这一子功能。依据 1.0 范围 `S3` / `S4` 与 `WC3-MELEE-RULES.md` 的 `R6` / `R12.2` / `R12.4`，引用 ADR 0001（rawcode 分派键）、ADR 0002（确定性契约）、ADR 0004（冻结输入）。

## What Changes

- 新增 `crates/w3-core/src/ability_dispel_rules.rs`：`DISPEL_CODES`（5）、`DISPEL_CALL_SITES`（8）、`DispelSurvivor` 五类枚举、`survives_dispel()` / `is_dispel_code()` / `is_dispel_call_site()` 纯函数；按 code 字面量稳定序、不复制 TypeScript 源文件、不新增权威运行态字段、不冻结数值真值。
- 新增 `crates/w3-core/src/ability_dispel_rules_tests.rs`（同模块外置）：稳定序 / 精确查表 / 四类存活 + 例外 / 形态①反例元断言；`crates/w3-core/src/lib.rs` 补 `pub mod` 与重导出。
- 重跑 `cargo test -p w3-core --test determinism -- --nocapture` 与 `cargo fmt --all -- --check`，三版本号 29 不变。
- 按 `WC3-MELEE-RULES.md` §14 第 5 条、`openspec/config.yaml` 的 `rules.tasks` 同步三类文档结论；不改 `R-x.y` 条文正文、不新增里程碑编号、S1–S6 / N1–N6 不变。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ability-system`：新增「驱散族逐 code 语义与 buff 存活判据」「反向验证与三类文档同步诚实边界」两条 requirement 与可执行 Scenario；不改既有 requirement 语义。

## Impact

- 代码：`crates/w3-core/src/ability_dispel_rules.rs` / `ability_dispel_rules_tests.rs` / `lib.rs`；不改其它 `crates/w3-core/src/` 模块、不 bump 三版本号。
- 文档：`docs/references/WC3-MELEE-RULES.md`、`docs/porting/00-索引.md`、`docs/analysis/core/` 技能篇目。
- 门禁：`python tools/scripts/verify_all.py` 的 Python 部分、三个知识库门禁、决策纪要 / 规格门 / 规则文档同步 / 源码分析同步；cargo 结论由 Debian13 VM 侧回传，AI 不代签人工验收。
- 确定性：不触碰 ADR 0002 的 30 Hz 整数帧、`SimFixed` Q47.16、稳定命令排序、FNV-1a 状态哈希与 `SNAPSHOT_VERSION` 快照集合。
