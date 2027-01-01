# 决策纪要 — openwar3-ability-parity-completion

## 拍板决策

- **P1 用户 2027-01-01 本会话明确拍板「改成按照参考 openwar3 重新整理修改这个文档，然后继续实施按照 openwar3 完整实现技能功能的 change」**（锚：本会话用户消息；`CODEBUDDY.md §8 / §9`；C29–C36 与 `ability-full-completion-milestone` 先例）。据此先重排 `docs/roadmap/1.0-gameplay-milestones.md`（commit `6126ba5`），再按 §4 M4「按 openwar3 完整实现技能」新建本 change 并实施。**被否备选**：① 继续按 Warsmash / W3AndroidEngine 拓扑实施 → 否，与「参考优先级」小节冲突；② 只重排文档不新建 change → 否，与「继续实施」指令不符；③ 复制 `openwar3` TypeScript 源码 → 否，ADR 0001 只借实现逻辑、不复制源文件；④ AI 自行把 `[待核]` 升 `[已核]` 或代签人工验收 → 否，`CODEBUDDY.md §8 / §10` 人工独占。
- **P2 方案与落点**（锚：本 change `proposal.md`「## Capabilities」、`specs/ability-system/spec.md`；`docs/references/UPSTREAM.md`「参考优先级」；`docs/roadmap/1.0-gameplay-milestones.md` §4 M4 行）：只写 `openspec/changes/openwar3-ability-parity-completion/` 四件套 + `decision-memo.md`，spec delta 挂既有 capability `ability-system`、只 `## ADDED Requirements`；回归落在 `crates/w3-core/tests/`，不改 `crates/w3-core/src/`、不新增权威运行态字段、不 bump 三版本号。

## 承重约束

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 用户拍板方向与代价如实登记、不臆造、不拿沉默当授权 | 本会话 2027-01-01 用户消息；`CODEBUDDY.md §8 / §9`；C29–C36 先例 |
| C2 | 重排后的里程碑 §4 M4 以 `openwar3` 为唯一玩法 / 技能语义主参考；`W3AndroidEngine`（AGPLv3）退为补充参考、不复制 Java 代码 | `docs/references/UPSTREAM.md`「参考优先级」小节；`docs/roadmap/1.0-gameplay-milestones.md` §3 / §4 / §5（commit `6126ba5`）；本 change `design.md`「## 参考项目对照」 |
| C3 | `openwar3` 固定提交 `f66d2830` 的 `SPELL_HANDLERS` 199 键与本项目 `code_id` 集合差集为 0；四字符 rawcode 属 ADR 0001 允许的引擎自研逻辑常量，不复制 TypeScript 源文件、不引入依赖 / 子模块 | `git show f66d2830:src/sim/spells.ts`（`SPELL_HANDLERS` 于 `:1696`）；`crates/w3-core/src/ability_semantics.rs:16`；`docs/decisions/0001-license.md` 同日复核记录；`NOTICE.md` |
| C4 | 三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 29，回归零新增权威状态字段、不进哈希 / 快照 / `first_difference()` / 恢复 | `crates/w3-core/src/snapshot.rs:288`；`crates/w3-core/src/snapshot.rs:289`；`crates/w3-net/src/packet.rs:141`；`CODEBUDDY.md §5` |
| C5 | 反向验证（改坏验红）形态①：局部反例元断言，仅全绿不构成验证 | `CODEBUDDY.md §5`；本 change `design.md` D2 / `specs/ability-system/spec.md` 反向验证 Scenario |
| C6 | 规则 / 移植 / 源码分析三类同步结论由 `rule_doc_sync_check()` / `analysis_doc_sync_check()` 与三个知识库门禁做结构校验，结论真伪由 `critic` 与人工复核 | `tools/scripts/verify_all.py:260`；`tools/scripts/verify_all.py:301`；`openspec/config.yaml` 的 `rules.tasks` |
| C7 | 真窗口人工验收 / CI 双平台 / 双平台 golden hash 比对一律「待人工 / 待 VM」，CPU 回归不得冒充「规则已完整实现 / 已人工验收」 | `CODEBUDDY.md §3 / §10`；`docs/references/WC3-MELEE-RULES.md` §13.7 |
| C8 | 宿主机无 cargo，编译 / 测试 / 门禁在 Debian13 VM（`ssh vm-debian13-xfce-01`，`/srv/rust_dazhang`），改动回传宿主机做 git 提交、`git push` 及任何远端同步仅人工 | 本会话 `ssh` 输出 `e8d623d` / `cargo 1.101.0`；`CODEBUDDY.md §4` |

## 待确认项

- **【待确认】数值真值 `[待核]` 与参考缺口**：B 类倍率、`ACbc` 独立 code 真值无同口径 SLK 导出列；**谁**：`content-owner` + 人工；**用什么**：本机合法 `Units/AbilityData.slk` / `AbilityMetaData.slk` 导出与原版客户端 tooltip / 字符串明文；**怎么消**：核出真值后运行时注入、不冻结进编译期常量（ADR 0004），不自作主张升 `[已核]`、不据 `openwar3` 自述冒充本项目已验证事实。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x` 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律待人工 / VM、AI 不代签。
- **【待确认】VM 工程同步**：VM 侧 HEAD `e8d623d` 落后宿主机，cargo 全量回归结论须在 VM 同步当前改动后取，不冒充已验证（`CODEBUDDY.md §4` / 本表 C8）。

## 规格门

- status: approved
- fingerprint: 977f9fe9761b945e25dd077cb3ce09e3d51f6514d900099e6263e607c4693915
- approved_by: 用户（2027-01-01 本会话明确拍板「改成按照参考 openwar3 重新整理修改这个文档，然后继续实施按照 openwar3 完整实现技能功能的 change」，以本轮指令为明确拍板记载；里程碑级收口批次按 `CODEBUDDY.md §9` 显式声明省略多轮 critic 规格门，但人工清单如实标注与 `verify_all.py` 门禁不可省）
- date: 2027-01-01
- reason: 用户本轮指令为明确方向拍板记载、不拿沉默当授权；成文期结构校验与 `verify_all.py` 的 Python 部分通过，cargo 全量 / 真窗口 / CI 双平台一律待 VM / 人工，不代签。

## 规则文档同步

- 本批为玩法 change，需同步 `docs/references/WC3-MELEE-RULES.md`：按 §14 第 5 条更新附录「规则 → 实现覆盖对照」R6 技能独立行末列与 §15 变更记录；不改 `R-x.y` 条文正文、S1–S6 与 N1–N6 范围、§13.7 现状、参考项目数量（仍五个）。结论由 `tools/scripts/verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核。
- **已同步**：附录 R6 技能独立行末列追加 2027-01-01 openwar3 逐 code 承接结论、§15 追加同日行（依据用户 2027-01-01 拍板、按 §14 第 2 条注明日期与依据）；附录三态判定仍「部分落地」不升级，CPU 回归不冒充「规则已完整实现 / 已人工验收」。

## 移植文档同步

- 触及 `docs/porting/**`：由 `port-doc-syncer` 按上游 token `openwar3` 在 `docs/porting/00-索引.md` 追加「2027-01-01 openwar3 逐 code 语义键全量承接」登记（就地追加、编号不重排、既有历期段零删改）；文档类别「推导层历期登记」，front matter 与最近索引登记按 `docs/porting/00-索引.md` 写作约定。
- **已同步**：`python tools/scripts/check_porting_docs.py` 退出码 0、`selftest: cases=29 failed=0`、`violations=0`；`docs/INDEX.md` 逐文件登记无需新增篇目。

## 源码分析同步

- 触及 `docs/analysis/**`：按 `docs/analysis/00-索引.md` 的 `F:` owner 映射命中 `crates/w3-core/` → `sim-owner` / `core/` 分组；由 `analysis-doc-syncer` 在 `docs/analysis/core/02-技能链与语义注册表.md` 就地刷新承接结论与 `crates/...:行号` 锚，七段结构 / front matter / mermaid 围栏不变、编号不重排。
- **已同步**：`python tools/scripts/check_analysis_docs.py` 退出码 0、`selftest: cases=19 failed=0`、`violations=0`，锚行号真实可打开；结论真伪由 `critic` 复核。

## 验证记录

- **Debian13 VM**（基线 HEAD `e8d623d`）：`cargo test -p w3-core --test openwar3_ability_parity -- --nocapture` → 3 passed / 0 failed；`cargo test -p w3-core --test determinism -- --nocapture` → 35 passed / 0 failed；`cargo fmt --all -- --check` → OK。回归文件由宿主机回传 VM 验证、VM 侧不提交；`cargo test --workspace` 与 CI 双平台仍待 VM / 人工，不代签。
- **宿主机**：编码 / 源码约定 / 代码预算 / 提交信息、三个知识库门禁与 `verify_all.py` 的 Python 部分（决策纪要 / 规格门 / 规则文档同步 / 源码分析同步 / 变更提醒）全过；完整入口在 `cargo fmt` 因宿主机无 cargo 中断（WinError 2）。
- **OpenSpec**：`openspec validate openwar3-ability-parity-completion` → valid；`openspec validate --all` → 0 failed；`verify_all.py --fingerprint` 与「## 规格门」fingerprint 一致。
- **如实登记**：真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签（`CODEBUDDY.md §10`）。
