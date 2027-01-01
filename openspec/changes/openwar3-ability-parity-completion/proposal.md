## Why

按 2027-01-01 重排的 `docs/roadmap/1.0-gameplay-milestones.md` §4 M4「能力 / 效果层全量（按 `openwar3` 完整实现技能）」与 `docs/references/UPSTREAM.md`「参考优先级」小节（`openwar3` 高于 `W3AndroidEngine`、T4 玩法 / 技能语义主参考），技能完整实现的判据应是**上游逐 code 语义键的全量承接可机械复核**。只读核对 `openwar3` 固定提交 `f66d2830` 的 `src/sim/spells.ts:1696` `SPELL_HANDLERS` 得 199 个四字符 rawcode 键，与本项目 `crates/w3-core/src/` 的 `code_id("XXXX")` 集合差集为 0（上游键全部已承接，本项目另有 `ACbc` 用户拍板条目与光环 / 波次补充键）；但这一结论此前只散落在历期 decision-memo 与推导层文档，没有独立回归与门禁证据。本批把它收成里程碑级可复核证据，依据 1.0 范围 `S3` / `S4` 与 `WC3-MELEE-RULES.md` 的 `R6` / `R12.2` / `R12.4`，引用 ADR 0001（Original code / rawcode 分派键）、ADR 0002（确定性契约）、ADR 0004（冻结输入）。阶段定位：M4 里程碑级技能完整实现承接批次（不新增里程碑编号，M0–M8 与 S1–S6 / N1–N6 稳定）。

## What Changes

- 新增 `crates/w3-core/tests/openwar3_ability_parity.rs`：把 `OPENWAR3_SPELL_HANDLER_CODES`（199 个上游键，按字母序稳定排列、ADR 0001 允许的四字符 rawcode 分派键常量）与本项目 `ABILITY_SEMANTICS` / `CODE_ACTION_SLOTS` / `CONDITIONAL_RULES` / `AURA_BUFF_SEMANTICS` / `WAVE_BUDGET_REENTRY_RULES` 静态表做全量承接回归，含超集断言与形态①反例元断言（缺表 / 伪造键 / 重复键）。
- 重跑 `cargo test -p w3-core --test determinism -- --nocapture` 与 `cargo fmt --all -- --check`，确认三版本号 29 / 快照 / 状态哈希 / golden hash 不变。
- 按 `WC3-MELEE-RULES.md` §14 第 5 条同步附录 R6 技能独立行末列与 §15 变更记录；按 `openspec/config.yaml` 的 `rules.tasks` 同步 `docs/porting/00-索引.md` 与 `docs/analysis/core/` 篇目。
- 不改任何 `R-x.y` 条文正文、不新增权威运行态字段、不 bump 三版本号、不复制 TypeScript 源文件、不引入依赖 / 子模块、不入库资产；真窗口人工验收 / CI 双平台 / 双平台 golden hash 比对一律「待人工 / 待 VM」、AI 不代签。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ability-system`：新增「openwar3 逐 code 语义键全量承接回归」「反向验证与里程碑级文档同步诚实边界」两条 requirement 与可执行 Scenario；不改既有 requirement 语义。

## Impact

- 代码：`crates/w3-core/tests/` 新增回归测试文件；`crates/w3-core/src/` 零改动。
- 规格：`openspec/specs/ability-system/spec.md` 由归档后的 delta 合并结果继续追加两条 requirement。
- 文档：`docs/references/WC3-MELEE-RULES.md`、`docs/porting/00-索引.md`、`docs/analysis/core/02-技能链与语义注册表.md`。
- 门禁：`python tools/scripts/verify_all.py` 的 Python 部分、三个知识库门禁、决策纪要 / 规格门 / 规则文档同步 / 源码分析同步；`cargo fmt` / `cargo test` 由 Debian13 VM 侧执行并回传结论，AI 不代签人工验收。
- 确定性：不触碰 ADR 0002 的 30 Hz 整数帧、`SimFixed` Q47.16、稳定命令排序、FNV-1a 状态哈希与 `SNAPSHOT_VERSION` 快照集合。
