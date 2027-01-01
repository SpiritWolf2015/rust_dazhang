# 决策纪要 — ability-spell-handler-dispel

## 拍板决策

- **P1 用户 2027-01-01 明确拍板「不断按照总 change 新建子 change 完整实现技能的子功能模块，最终总 change 全做完归档」**（锚：本会话用户消息；`CODEBUDDY.md §8 / §9`；伞 change `ability-full-completion-milestone` 总纲 §2.1）：本 change 为总纲下的第一个子 change，承接驱散族逐 code 语义与 `survivesDispel` 存活判据。**被否备选**：① 继续把总 change 当实施型 change → 否，用户已纠正；② 把驱散语义塞进既有大文件 → 否，单文件代码预算与单一职责；③ 复制上游 `survivesDispel` 代码 → 否，ADR 0001 不复制 TypeScript 源文件；④ AI 代签人工验收 → 否，`CODEBUDDY.md §10` 人工独占。
- **P2 方案与落点**（锚：本 change `proposal.md`「## Capabilities」、`specs/ability-system/spec.md`；`openwar3` 固定提交 `f66d2830`）：只写本 change 四件套 + `decision-memo.md` 与 `crates/w3-core/src/ability_dispel_rules.rs` / `ability_dispel_rules_tests.rs` / `lib.rs`，spec delta 挂既有 capability `ability-system`、只 `## ADDED Requirements`；不新增权威运行态字段、不 bump 三版本号。

## 承重约束

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 用户本轮指令为明确拍板记载、不拿沉默当授权 | 本会话 2027-01-01 用户消息；`CODEBUDDY.md §8 / §9` |
| C2 | 本 change 是伞 change 总纲 §2.1 的子 change，完成后只勾总纲对应项、不冒充总 change 完成 | `openspec/changes/ability-full-completion-milestone/tasks.md` §2.1 |
| C3 | `openwar3` 固定提交 `f66d2830` 的 `DISPEL_CODES` / `survivesDispel` / 8 处调用点为逐锚核实；四字符 rawcode 属 ADR 0001 允许的引擎自研逻辑常量 | `git show f66d2830:src/sim/spells.ts`（`:1303` / `:1306` / `:1352-1356`）；`docs/decisions/0001-license.md` 同日复核记录 |
| C4 | 三版本号仍 29，零新增权威状态字段、不进哈希 / 快照 / `first_difference()` / 恢复 | `crates/w3-core/src/snapshot.rs:288`；`crates/w3-net/src/packet.rs:141`；`CODEBUDDY.md §5` |
| C5 | 反向验证（改坏验红）形态① | `CODEBUDDY.md §5`；本 change `design.md` D2 |
| C6 | 三类同步结论由 `rule_doc_sync_check()` / `analysis_doc_sync_check()` 与三个知识库门禁做结构校验 | `tools/scripts/verify_all.py:260`；`tools/scripts/verify_all.py:301`；`openspec/config.yaml` 的 `rules.tasks` |
| C7 | 真窗口人工验收 / CI 双平台 / 双平台 golden hash 比对一律「待人工 / 待 VM」，CPU 回归不得冒充「规则已完整实现 / 已人工验收」 | `CODEBUDDY.md §3 / §10`；`docs/references/WC3-MELEE-RULES.md` §13.7 |

## 待确认项

- **【待确认】数值真值 `[待核]`**：B 类倍率、`ACbc` 独立 code 真值无同口径 SLK 导出列；由 `content-owner` + 人工核对后运行时注入、不冻结进编译期常量（ADR 0004），AI 不代签。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x` 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律待人工 / VM。
- **【待确认】后续子 change**：总纲 §2.2–2.10 九个子模块尚未实施，总 change 不归档。

## 规格门

- status: approved
- fingerprint: 8e251295a3c7138b3ef9d2a3d207e387c6240661f04a75fd9990ac5e77137614
- approved_by: 用户（2027-01-01 本会话明确拍板按总纲不断新建子 change，以本轮指令为明确拍板记载；子 change 按 `CODEBUDDY.md §9` 显式声明省略多轮 critic 规格门，但人工清单如实标注与 `verify_all.py` 门禁不可省）
- date: 2027-01-01
- reason: 用户本轮指令为明确方向拍板记载；成文期结构校验与 `verify_all.py` 的 Python 部分通过，cargo 全量 / 真窗口 / CI 双平台一律待 VM / 人工，不代签。

## 规则文档同步

- 本批为玩法 change，需同步 `docs/references/WC3-MELEE-RULES.md`：按 §14 第 5 条更新附录「规则 → 实现覆盖对照」R6 技能独立行末列与 §15 变更记录；不改 `R-x.y` 条文正文、S1–S6 与 N1–N6 范围、§13.7 现状、参考项目数量（仍五个）。结论由 `tools/scripts/verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核。
- **已同步**：附录 R6 技能独立行末列追加 2027-01-01 驱散族承接结论、§15 追加同日行；附录三态判定仍「部分落地」不升级。

## 移植文档同步

- 触及 `docs/porting/**`：由 `port-doc-syncer` 按上游 token `openwar3` 在 `docs/porting/00-索引.md` 追加「驱散族逐 code 语义承接（子 change 2.1）」登记（就地追加、编号不重排、既有历期段零删改）。
- **已同步**：`python tools/scripts/check_porting_docs.py` 退出码 0、`selftest: cases=29 failed=0`、`violations=0`。

## 源码分析同步

- 触及 `docs/analysis/**`：按 `docs/analysis/00-索引.md` 的 `F:` owner 映射命中 `crates/w3-core/` → `sim-owner` / `core/` 分组；由 `analysis-doc-syncer` 在 `docs/analysis/core/11-技能条件逻辑与深层判据.md` 就地刷新驱散族结论与 `crates/...:行号` 锚，七段结构 / front matter / mermaid 围栏不变、编号不重排。
- **已同步**：`python tools/scripts/check_analysis_docs.py` 退出码 0、`selftest: cases=19 failed=0`、`violations=0`。

## 验证记录

- **Debian13 VM**（基线 HEAD `e8d623d`）：`cargo test -p w3-core --lib ability_dispel_rules` → 3 passed / 0 failed；`cargo test -p w3-core --test determinism` → 35 passed / 0 failed；`rustfmt --edition 2024 --check` → OK。VM 首轮暴露「表按 code 字面量序而非 FNV 数值序」，已改为唯一性判据后复验通过；VM 侧 `lib.rs` 仅追加模块声明用于验证、不回传覆盖宿主机版本。
- **宿主机**：编码 / 源码约定 / 代码预算 / 提交信息、三个知识库门禁与 `verify_all.py` 的 Python 部分全过；完整入口在 `cargo fmt` 因宿主机无 cargo 中断（WinError 2）。
- **OpenSpec**：`openspec validate ability-spell-handler-dispel` → valid；`openspec validate --all` → 0 failed；`verify_all.py --fingerprint` 与「## 规格门」一致；伞 change `tasks.md` §2.1 已勾选。
- **如实登记**：真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签（`CODEBUDDY.md §10`）。
