## Why

按 `docs/roadmap/1.0-gameplay-milestones.md` §4 M4「能力 / 效果层全量」验收判据（四族技能全量 CPU 回归 + 反向验证）与 §6 CPU 验收线，C1–C36 技能连续批次已把语义码分派、效果链、深层判据、波次预算、光环广播与 AI 施法接线完毕，且 17 个具体实施子 change 于 2027-01-01 全部归档并合并主 specs；但「四族技能全量」尚未以里程碑级独立回归链端到端验证，各批次专项回归分散、无法一次给出「技能完整实现」的可复核证据。本批按 1.0 范围 S3 / S4 与 `WC3-MELEE-RULES.md` 的 `R6` / `R12.2` / `R12.4` 收口这一验收线，引用 ADR 0002（确定性契约）、ADR 0004（冻结输入）、ADR 0005（线格式）。阶段定位：M4 里程碑验收收口批次（不新增里程碑编号，编号 M0–M8 与 S1–S6 / N1–N6 稳定）。

## What Changes

- 新增 `crates/w3-core/tests/ability_full_completion.rs`：把四族技能清单派生、`code_id` 语义码分派、`resolve_effects_with_semantics` 效果链、`admits` / `wave_schedule` / `WAVE_BUDGET_REENTRY_RULES` / `AURA_BUFF_SEMANTICS` / `run_ai_casting` 串成一条端到端 CPU 回归，按稳定键序断言，并以反例元断言证明缺陷态必失败（改坏验红）。
- 重跑 `cargo test -p w3-core --test determinism -- --nocapture` 与 `cargo test --workspace`，确认三版本号 29 / 快照 / 状态哈希 / golden hash 不变。
- 按 `WC3-MELEE-RULES.md` §14 第 5 条同步附录「规则 → 实现覆盖对照」R6 技能独立行末列与 §15 变更记录（规则文档同步核对）。
- 按 `openspec/config.yaml` 的 `rules.tasks` 在 `docs/porting/00-索引.md` 追加里程碑级登记（移植文档同步），并在 `docs/analysis/core/` 技能相关篇目就地刷新（源码分析同步）。
- 不改任何 `R-x.y` 条文正文、不新增权威运行态字段、不 bump 三版本号、不引入资产 / 依赖 / 平台专属脚本；真窗口人工验收 / CI 双平台 / 双平台 golden hash 比对一律「待人工 / 待 VM」、AI 不代签。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ability-system`：新增「四族技能全量端到端 CPU 回归链」「反向验证与 determinism 重跑」「里程碑级文档同步诚实边界」三条 requirement，并给出可执行 Scenario；不改既有 requirement 语义。

## Impact

- 代码：`crates/w3-core/tests/` 新增回归测试文件；`crates/w3-core/src/` 零改动。
- 规格：`openspec/specs/ability-system/spec.md` 由归档后的 delta 合并结果继续追加三条 requirement。
- 文档：`docs/references/WC3-MELEE-RULES.md`、`docs/porting/00-索引.md`、`docs/analysis/core/*.md`、`docs/INDEX.md`（如新增篇目）。
- 门禁：`python tools/scripts/verify_all.py` 的 Python 部分、三个知识库门禁、决策纪要 / 规格门 / 规则文档同步 / 源码分析同步结论；`cargo fmt` / `cargo test` 由 Debian13 VM 侧执行并回传结论，AI 不代签人工验收。
- 资产与法律：零资产入库、零新增依赖、`config.toml` / 导出数据不上库（ADR 0001）。
- 确定性：不触碰 ADR 0002 的 30 Hz 整数帧、`SimFixed` Q47.16、`ExecuteFrame → PlayerId → Sequence → Arrival` 排序、FNV-1a 状态哈希与 `SNAPSHOT_VERSION` 快照集合。
