# 决策纪要 — ai-difficulty-semantics（总纲 §2.1）

## 拍板决策

- **P1 沿用伞 change 方法与静态表形态**（锚：本会话用户 2027-01-01 指令「按照之前按openwar3源码设计用rust重写完整实现技能的同样方法…还是新建一个总 change，然后多次提交、多个子 change」；总纲 `ai-computer-full-completion-milestone` §2.1 / `design.md` D2）：本子 change 只落三档难度的确定性语义表 + 精确查表 + 反例回归，难度承接与决策器接入留给后续子 change。**被否备选**：① 新增 `AiState.difficulty` 权威字段 → 否，本批不触碰权威状态、由子 change 2 规格门拍板；② 一次写完三档全部决策 → 否，与伞 change 逐批验收口径不符。
- **P2 数值以合成中性形状登记**（锚：`openwar3/src/ai/ids.ts:387-402`、`docs/melee-ai.md:246-263` 自述社区经验值；ADR 0004）：倍率 / 波次帧 / 耐心次数标 `[待核]`，不冻结进编译期玩法常量，真值由运行时注入读本机合法导出表。

## 承重约束

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 只加纯函数静态表，不新增权威运行态字段、不进哈希 / 快照、不 bump 三版本号 | `CODEBUDDY.md §5`；[ADR 0002](../decisions/0002-determinism.md)；本 change `design.md` D1 |
| C2 | `run_ai` 既有中性回落逐字节不变，golden hash 不受影响 | `crates/w3-core/src/sim_match_world.rs:1539-1588`；本 change `design.md` D1 |
| C3 | 难度分层取 `openwar3` 主参考、优先级高于 `W3AndroidEngine`；业务规则唯一权威仍是 `WC3-MELEE-RULES.md` | `docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」；本 change `design.md`「## 参考项目对照」 |
| C4 | 只读参考、不复制 TypeScript 源文件、不引入依赖 / 子模块 | ADR 0001 2026-12-26 复核记录；`docs/references/UPSTREAM.md:88,127` |
| C5 | 内联 `#[cfg(test)] mod tests` 外置时统一 `*_tests.rs` 并配 `#[path]`，不搬到 crate 根 `tests/` | `CODEBUDDY.md §2` 代码规模预算 |
| C6 | 回归 MUST 含形态①反例元断言 | `CODEBUDDY.md §5`；本 change `specs/ai-difficulty/spec.md` 反向验证 Scenario |

## 待确认项

- **【待确认】数值真值 `[待核]`**：`INSANE_HARVEST_FACTOR=2`、newbie 首波 240 秒 / 波间隔 60 秒、扩张需见 3 次、升级上限 1 等，openwar3 自述来自社区 / 安装外；由 `content-owner` + 人工以本机合法导出表核对后运行时注入（ADR 0004），AI 不代签。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律待人工 / VM。

## 规则文档同步

- 本批新增纯语义表、不改 `WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 附录「规则 → 实现覆盖对照」：**无需同步**（依据：不改条文、不改参考项目数量、不把静态表冒充规则已完整实现）。结论由 `tools/scripts/verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核。

## 移植文档同步

- 本批**未触及** `docs/porting/**`，按 `openspec/config.yaml` 的 `rules.tasks` 豁免口径登记；考古 / 参考对照报告的 `openwar3` AI 结论由后续子 change 按上游 token 经 `port-doc-syncer` 同步。

## 源码分析同步

- 本批**未触及** `docs/analysis/**`，按豁免口径登记「无需同步 + 依据」（新增纯语义表模块待 `ai-difficulty-injection` 接入决策器后由 `source-analysis-researcher` / `analysis-doc-syncer` 统一落 `core/` 分组篇目）。

## 规格门

- status: approved
- fingerprint: 16b0fe75e7e7213d0357049d4b2fb9d3a542d22aa66c32c052b2c4939a4c9575
- approved_by: 用户（2027-01-01 本会话明确指令「还是新建一个总 change，然后多次提交、多个子 change，中途不要停下来一直做完总 change 归档为止」，以本轮指令为明确拍板记载；子 change 按总纲 §2.1 成文并同步回查四件套）
- date: 2027-01-01
- reason: 用户本轮指令为明确方向拍板记载、不拿沉默当授权；参考对照与考古报告已出带固定提交锚的结论并落进 `design.md`「## 参考项目对照」；后续子 change 与人工验收仍待后续批次。

## 验证记录

- **Debian13 VM 实测（2027-01-01）**：`cargo fmt --all` 后 `cargo fmt --all -- --check` OK；`cargo test -p w3-core --lib ai_difficulty_rules -- --nocapture` 4 passed（稳定序与精确查表 / 三档语义分层 / 表缺陷态反例 / 分层缺陷态反例）；`cargo test -p w3-core --lib` 114 passed；`cargo test -p w3-core --test determinism -- --nocapture` 35 passed（golden hash 未变，印证「`run_ai` 中性回落逐字节不变」）；`python3 tools/scripts/verify_all.py` → `Verification OK`。宿主机 `check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` 均由 `sim-owner` 预检通过。
- **如实登记**：真窗口人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签。
