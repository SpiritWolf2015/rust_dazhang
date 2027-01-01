# 决策纪要 — ability-full-completion-milestone

## 拍板决策

- **P1 用户 2027-01-01 本会话明确拍板「继续完整实现技能，现归档现有的具体实施的子 change，然后按照里程碑 change 继续新建 change 实施」**（锚：本会话用户消息；`CODEBUDDY.md §8 / §9`；C29–C36 先例）。据此先把 17 个 active 子 change 全部归档并合并主 specs（宿主机 commit `88b813b`），再按 M4 里程碑验收判据的粒度新建本 change 并实施，不再沿用 `ability-*` 小 change 序列。**被否备选**：① 继续按小 change 各加一条专项回归 → 否，无法一次给出里程碑级「技能完整实现」判据；② 只归档不新建 change → 否，与「继续新建 change 实施」指令不符；③ 新增 M9 里程碑编号 → 否，无明确拍板、不新增里程碑编号、不改 S1–S6 / N1–N6；④ AI 自行把 `[待核]` 升 `[已核]` 或代签人工验收 → 否，`CODEBUDDY.md §8 / §10` 人工独占。
- **P2 方案与落点**（锚：本 change `proposal.md`「## Capabilities」、`specs/ability-system/spec.md`、`openspec list --specs`；`docs/roadmap/1.0-gameplay-milestones.md` §4 M4 行 / §6 验收线；`docs/analysis/core/02-技能链与语义注册表.md`）：只写 `openspec/changes/ability-full-completion-milestone/` 四件套 + `decision-memo.md`，spec delta 挂既有 capability `ability-system`、只 `## ADDED Requirements`；回归落在 `crates/w3-core/tests/`，不改 `crates/w3-core/src/`、不新增权威运行态字段、不 bump 三版本号。

## 承重约束

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 用户拍板方向与代价如实登记，不臆造、不拿沉默当授权 | 本会话 2027-01-01 用户消息；`CODEBUDDY.md §8 / §9`；C29–C36 `decision-memo.md`「## 拍板决策」先例 |
| C2 | 17 个 active change 已于本轮归档、主 specs 已合并；4 个 delta 与主 specs 同名收敛版 requirement 冲突经去重后合并其余 requirements，不追溯改写归档件正文 | `git log -1 --format='%h %s'` → `88b813b`；`openspec list` → `No active changes found.`；`openspec validate --all` → `59 passed, 0 failed`；`openspec/changes/archive/2027-01-01-*/specs/*/spec.md` |
| C3 | 三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 29，回归零新增权威状态字段、不进哈希 / 快照 / `first_difference()` / 恢复 | `crates/w3-core/src/snapshot.rs:288`；`crates/w3-core/src/snapshot.rs:289`；`crates/w3-net/src/packet.rs:141`；`CODEBUDDY.md §5` |
| C4 | 反向验证（改坏验红）形态①：局部反例元断言，仅全绿不构成验证 | `CODEBUDDY.md §5`；本 change `design.md` D2 / `specs/ability-system/spec.md` 反向验证 Scenario |
| C5 | 规则 / 移植 / 源码分析三类同步结论由 `rule_doc_sync_check()` / `analysis_doc_sync_check()` 与三个知识库门禁做结构校验，结论真伪由 `critic` 与人工复核 | `tools/scripts/verify_all.py:260`；`tools/scripts/verify_all.py:301`；`openspec/config.yaml` 的 `rules.tasks`；`CODEBUDDY.md §9` |
| C6 | 参考优先级 `openwar3` 高于 `W3AndroidEngine`，T4 主参考取 `openwar3`；业务规则唯一权威仍是 `WC3-MELEE-RULES.md` | `docs/references/UPSTREAM.md`「参考优先级」小节；本 change `design.md`「## 参考项目对照」 |
| C7 | 真窗口人工验收 / CI 双平台 / 双平台 golden hash 比对一律「待人工 / 待 VM」，CPU 回归不得冒充「规则已完整实现 / 已人工验收」 | `CODEBUDDY.md §3 / §10`；`docs/references/WC3-MELEE-RULES.md` §13.7；C29–C36 先例 |
| C8 | 宿主机无 cargo，`verify_all.py` 全量在 `cargo fmt` 中断；编译 / 测试 / 门禁在 Debian13 VM（`ssh vm-debian13-xfce-01`，`/srv/rust_dazhang`），改动回传宿主机做 git 提交、`git push` 及任何远端同步仅人工 | 本会话 `ssh vm-debian13-xfce-01 "cd /srv/rust_dazhang && git log -1 --oneline && cargo --version"` 输出 `e8d623d` / `cargo 1.101.0`；宿主 `python tools/scripts/verify_all.py` 在 cargo fmt 中断（WinError 2）；`CODEBUDDY.md §4` |

## 待确认项

- **【待确认】数值真值 `[待核]` 与参考缺口**（按 `UPSTREAM.md:114` 回人拍板、不臆造）：B 类倍率、`ACbc` 独立 code 真值无同口径 SLK 导出列；**谁**：`content-owner` + 人工；**用什么**：本机合法 `Units/AbilityData.slk` / `AbilityMetaData.slk` 导出与原版客户端 tooltip / 字符串明文；**怎么消**：核出真值后运行时注入、不冻结进编译期常量（ADR 0004），不自作主张升 `[已核]`。锚 `docs/porting/00-索引.md` 历期段；`docs/decisions/0004-frozen-coordinates.md`；本 change `design.md`「## Open Questions」。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x` 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律待人工 / VM、AI 不代签（`CODEBUDDY.md §10`）。
- **【待确认】VM 工程同步**：VM 侧 HEAD `e8d623d` 落后宿主机 `88b813b`，cargo 全量回归结论须在 VM 同步当前改动后取，不冒充已验证（`CODEBUDDY.md §4` / 本表 C8）。

## 规格门

- status: approved
- fingerprint: ea20679a73ffe9f40dee8b514b0ffaa78518cbaeff22bd5b66d76d5d67b98380
- approved_by: 用户（2027-01-01 本会话明确拍板「继续完整实现技能，现归档现有的具体实施的子 change，然后按照里程碑 change 继续新建 change 实施」，以本轮指令为明确拍板记载；纯文档 / 规则性质的里程碑级收口批次按 `CODEBUDDY.md §9` 显式声明省略多轮 critic 规格门，但人工清单如实标注与 `verify_all.py` 门禁不可省）
- date: 2027-01-01
- reason: 用户本轮指令为明确方向拍板记载、不拿沉默当授权；成文期结构校验与 `verify_all.py` 的 Python 部分通过，cargo 全量 / 真窗口 / CI 双平台一律待 VM / 人工，不代签。

## 规则文档同步

- 本批为玩法 change，需同步 `docs/references/WC3-MELEE-RULES.md`：按 §14 第 5 条更新附录「规则 → 实现覆盖对照」R6 技能独立行末列与 §15 变更记录；不改 `R-x.y` 条文正文、S1–S6 与 N1–N6 范围、§13.7 现状、参考项目数量（仍五个）。结论由 `tools/scripts/verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核。
- **已同步**：附录 R6 技能独立行末列追加 2027-01-01 里程碑级收口结论、§15 追加 2027-01-01 行（依据用户 2027-01-01 拍板、按 §14 第 2 条注明日期与依据）；附录三态判定仍「部分落地」不升级，CPU 回归不冒充「规则已完整实现 / 已人工验收」。

## 移植文档同步

- 触及 `docs/porting/**`：由 `port-doc-syncer` 在 `docs/porting/00-索引.md` 追加里程碑级登记（上游 token `openwar3` 为主、`warsmash` 补充），就地更新、编号不重排；文档类别「推导层历期登记」，front matter（`status` / `owner` / `token` / `updated`）与最近索引登记按 `docs/porting/00-索引.md` 写作约定。
- **已同步**：`docs/porting/00-索引.md` 追加「## 2027-01-01 里程碑级技能完整实现收口（C37）」段（就地追加、编号不重排、既有历期段零删改），登记回归链落点、参考优先级口径与诚实边界；`python tools/scripts/check_porting_docs.py` 退出码 0、`selftest: cases=29 failed=0`、`violations=0`，`docs/INDEX.md` 逐文件登记无需新增篇目。

## 源码分析同步

- 触及 `docs/analysis/**`：按 `docs/analysis/00-索引.md` 的 `F:` owner 映射命中 `crates/w3-core/` → `sim-owner` / `core/` 分组；由 `analysis-doc-syncer` 在 `docs/analysis/core/` 技能相关篇目就地刷新回归链结论与 `crates/...:行号` 锚，front matter（`status` / `owner` / `crates` / `updated`）、七段结构与 mermaid 围栏按写作约定，编号不重排。
- **已同步**：`docs/analysis/core/02-技能链与语义注册表.md` §6 局限段与 §7 源码定位表就地追加回归链结论与 `crates/w3-core/tests/ability_full_completion.rs:1` 锚（七段结构 / front matter / mermaid 围栏不变）；`python tools/scripts/check_analysis_docs.py` 退出码 0、`selftest: cases=19 failed=0`、`violations=0`，锚行号真实可打开。结论真伪由 `critic` 复核。

## 验证记录

- **Debian13 VM**（`ssh vm-debian13-xfce-01`，`/srv/rust_dazhang`，基线 HEAD `e8d623d`）：`cargo test -p w3-core --test ability_full_completion -- --nocapture` → 6 passed / 0 failed；`cargo test -p w3-core --test determinism -- --nocapture` → 35 passed / 0 failed；`cargo fmt --all -- --check` → OK。回归文件由宿主机回传 VM 验证、VM 侧不提交；`cargo test --workspace` 与 CI 双平台仍待 VM / 人工，不代签。
- **宿主机**：`python tools/scripts/check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_commit_messages.py` / `check_porting_docs.py` / `check_analysis_docs.py` / `check_development_docs.py` 全过；`verify_all.py` 的 Python 部分（决策纪要 / 规格门 / 规则文档同步 / 源码分析同步 / 变更提醒）全过，完整入口在 `cargo fmt` 因宿主机无 cargo 中断（WinError 2），不作为门禁失败证据。
- **OpenSpec**：`openspec validate ability-full-completion-milestone` → valid；`openspec validate --all` → 0 failed；`verify_all.py --fingerprint ability-full-completion-milestone` 与「## 规格门」fingerprint 一致。
- **如实登记**：真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签（`CODEBUDDY.md §10`）。
