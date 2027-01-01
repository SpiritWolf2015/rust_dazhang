## 1. 里程碑级回归链成文

- [x] 1.1 核对 `docs/roadmap/1.0-gameplay-milestones.md` §4 M4 验收判据与 §6 CPU 验收线，确认本批不新增里程碑编号、不改 S1–S6 / N1–N6。
- [x] 1.2 按 `docs/analysis/core/02-技能链与语义注册表.md` / `06-技能分域与光环.md` / `11-技能条件逻辑与深层判据.md` 的已核锚，逐环确认回归覆盖范围与稳定键序口径。

## 2. 回归实现与反向验证

- [x] 2.1 新增 `crates/w3-core/tests/ability_full_completion.rs`：四族技能清单派生 → `code_id` 语义码分派 → `resolve_effects_with_semantics` 效果链 → `admits` / `wave_schedule` / `WAVE_BUDGET_REENTRY_RULES` / `AURA_BUFF_SEMANTICS` / `run_ai_casting` 端到端回归，按稳定键序断言。
- [x] 2.2 **反向验证（改坏验红）**：在同一回归内构造缺表 / 错序 / 越权回落三类局部反例元断言，证明缺陷态必失败、修复态必通过（`CODEBUDDY.md §5` 形态①），保留命令输出作证据。
- [x] 2.3 在 Debian13 VM 执行 `cargo test -p w3-core --test determinism -- --nocapture`、`cargo test --workspace`、`cargo fmt --all -- --check`，确认三版本号 29、快照 / 状态哈希 / golden hash 不变；结论回传宿主机，不冒充 VM 已提交。

## 3. 规则文档同步核对

- [x] 3.1 收尾回答是否需要同步 `docs/references/WC3-MELEE-RULES.md`：按 §14 第 5 条同步附录「规则 → 实现覆盖对照」R6 技能独立行末列与 §15 变更记录；不改 `R-x.y` 条文正文、§13.7 现状、参考项目数量（仍五个）。

## 4. 移植文档契约与同步

- [x] 4.1 声明移植文档契约：文档类别「推导层历期登记」、front matter（`status` / `owner` / `token` / `updated`）、最近 `docs/porting/00-索引.md` 的登记位置，以及 `python tools/scripts/check_porting_docs.py` 验证步骤。
- [x] 4.2 由 `port-doc-syncer` 按上游 token 在 `docs/porting/00-索引.md` 追加里程碑级登记（就地更新、编号不重排），并把「## 移植文档同步」结论写进 `decision-memo.md`。

## 5. 源码分析同步核对

- [x] 5.1 声明源码分析契约：front matter（`status` / `owner` / `crates` / `updated`）、最近 `docs/analysis/00-索引.md` 与分组索引的登记位置，以及 `python tools/scripts/check_analysis_docs.py` 验证步骤。
- [x] 5.2 由 `analysis-doc-syncer` 在 `docs/analysis/core/` 技能相关篇目就地刷新回归链结论与锚，并把「## 源码分析同步」结论写进 `decision-memo.md`。

## 6. 门禁与归档前收口

- [x] 6.1 跑 `python tools/scripts/check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_commit_messages.py` / `check_porting_docs.py` / `check_analysis_docs.py` / `check_development_docs.py` 与 `verify_all.py` 的 Python 部分（决策纪要 / 规格门 / 规则文档同步 / 源码分析同步 / 变更提醒）。
- [x] 6.2 跑 `openspec validate ability-full-completion-milestone` 与 `openspec validate --all`，核对四件套一致性与 `decision-memo.md`「## 规格门」指纹。
- [x] 6.3 人工清单如实标注：真窗口 `8.x`、`verify_all.py` CI 双平台、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签。
