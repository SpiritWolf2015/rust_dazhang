## 1. 逐 code 对照核实

- [x] 1.1 以 `git show f66d2830:src/sim/spells.ts` 抽取 `SPELL_HANDLERS` 键（199 个，按字母序），与 `crates/w3-core/src/` 的 `code_id("XXXX")` 集合核对差集为 0；不复制上游源码、不冻结数值。
- [x] 1.2 核对 `docs/references/UPSTREAM.md`「参考优先级」小节与 2027-01-01 重排的 `docs/roadmap/1.0-gameplay-milestones.md` §4 M4 行，确认本批不新增里程碑编号、不改 S1–S6 / N1–N6。

## 2. 回归实现与反向验证

- [x] 2.1 新增 `crates/w3-core/tests/openwar3_ability_parity.rs`：`OPENWAR3_SPELL_HANDLER_CODES` 常量 + 全量承接回归 + 超集断言，按字母序稳定排列。
- [x] 2.2 **反向验证（改坏验红）**：在同一回归内构造缺表 / 伪造键 / 重复键三类局部反例元断言（`CODEBUDDY.md §5` 形态①），保留命令输出作证据。
- [x] 2.3 在 Debian13 VM 执行 `cargo test -p w3-core --test openwar3_ability_parity -- --nocapture`、`cargo test -p w3-core --test determinism -- --nocapture`、`cargo fmt --all -- --check`，确认三版本号 29 / 快照 / 状态哈希 / golden hash 不变；结论回传宿主机，不冒充 VM 已提交。

## 3. 规则文档同步核对

- [x] 3.1 收尾回答是否需要同步 `docs/references/WC3-MELEE-RULES.md`：按 §14 第 5 条同步附录「规则 → 实现覆盖对照」R6 技能独立行末列与 §15 变更记录；不改 `R-x.y` 条文正文、§13.7 现状、参考项目数量（仍五个）。

## 4. 移植文档契约与同步

- [x] 4.1 声明移植文档契约：文档类别「推导层历期登记」、front matter（`status` / `owner` / `token` / `updated`）、最近 `docs/porting/00-索引.md` 的登记位置，以及 `python tools/scripts/check_porting_docs.py` 验证步骤。
- [x] 4.2 由 `port-doc-syncer` 按上游 token `openwar3` 在 `docs/porting/00-索引.md` 追加登记（就地更新、编号不重排），并把「## 移植文档同步」结论写进 `decision-memo.md`。

## 5. 源码分析同步核对

- [x] 5.1 声明源码分析契约：front matter（`status` / `owner` / `crates` / `updated`）、最近 `docs/analysis/00-索引.md` 与 `core/00-索引.md` 的登记位置，以及 `python tools/scripts/check_analysis_docs.py` 验证步骤。
- [x] 5.2 由 `analysis-doc-syncer` 在 `docs/analysis/core/02-技能链与语义注册表.md` 就地刷新结论与 `crates/...:行号` 锚，并把「## 源码分析同步」结论写进 `decision-memo.md`。

## 6. 门禁与归档前收口

- [x] 6.1 跑 `python tools/scripts/check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_commit_messages.py` / `check_porting_docs.py` / `check_analysis_docs.py` / `check_development_docs.py` 与 `verify_all.py` 的 Python 部分。
- [x] 6.2 跑 `openspec validate openwar3-ability-parity-completion` 与 `openspec validate --all`，核对四件套一致性与 `decision-memo.md`「## 规格门」指纹。
- [x] 6.3 人工清单如实标注：真窗口 `8.x`、`verify_all.py` CI 双平台、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签。
