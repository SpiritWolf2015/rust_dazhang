## 1. 上游对照核实

- [x] 1.1 以 `git show f66d2830:src/sim/spells.ts` 核实 `DISPEL_CODES`（5）、`survivesDispel` 四类存活 + 例外与 8 处 `api.dispel` 调用点；不复制上游源码、不冻结数值。
- [x] 1.2 核对伞 change `ability-full-completion-milestone` 总纲 §2.1 与 `docs/references/UPSTREAM.md`「参考优先级」小节。

## 2. Rust 实现与反向验证

- [x] 2.1 新增 `crates/w3-core/src/ability_dispel_rules.rs` 与同模块外置 `ability_dispel_rules_tests.rs`；`lib.rs` 补模块声明与重导出，按 code 字面量稳定序。
- [x] 2.2 **反向验证（改坏验红）**：三类局部反例元断言（`CODEBUDDY.md §5` 形态①），保留 VM 命令输出作证据。
- [x] 2.3 在 Debian13 VM 执行 `cargo test -p w3-core --lib ability_dispel_rules`、`cargo test -p w3-core --test determinism -- --nocapture`、格式校验；结论回传宿主机，不冒充 VM 已提交。

## 3. 规则文档同步核对

- [x] 3.1 按 §14 第 5 条同步附录「规则 → 实现覆盖对照」R6 技能独立行末列与 §15 变更记录；不改 `R-x.y` 条文正文、§13.7 现状、参考项目数量（仍五个）。

## 4. 移植文档契约与同步

- [x] 4.1 声明移植文档契约（文档类别、front matter、最近索引登记位置、`check_porting_docs.py` 验证步骤）。
- [x] 4.2 由 `port-doc-syncer` 按上游 token `openwar3` 在 `docs/porting/00-索引.md` 追加登记，并把「## 移植文档同步」结论写进 `decision-memo.md`。

## 5. 源码分析同步核对

- [x] 5.1 声明源码分析契约（front matter、最近索引登记位置、`check_analysis_docs.py` 验证步骤）。
- [x] 5.2 由 `analysis-doc-syncer` 在 `docs/analysis/core/` 技能篇目就地刷新结论与 `crates/...:行号` 锚，并把「## 源码分析同步」结论写进 `decision-memo.md`。

## 6. 门禁与总纲进度

- [x] 6.1 跑编码 / 源码约定 / 代码预算 / 提交信息、三个知识库门禁与 `verify_all.py` 的 Python 部分。
- [x] 6.2 跑 `openspec validate ability-spell-handler-dispel` 与 `openspec validate --all`，核对四件套一致性与 `decision-memo.md`「## 规格门」指纹。
- [x] 6.3 在伞 change `tasks.md` §2.1 勾选本子 change 完成；人工清单如实标注，AI 不代签。
