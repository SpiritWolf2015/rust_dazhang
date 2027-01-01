## 1. 数据与链路核实

- [x] 1.1 在 Debian13 VM 核对 `local_data/tables/Misc/MechanismValues.yaml`、`Units/AbilityData.yaml` 的 `ACbc` 别名记录与 `inject_export` 端到端输出；不打印真值、不入库。
- [x] 1.2 核对 `parse_mechanisms` / `MeleeMechanismsConstants.damage_matrix` / `content_hash` 注入链路（ADR 0004）。

## 2. Rust 回归与反向验证

- [x] 2.1 新增 `crates/w3-app/tests/ability_runtime_truth.rs`：缺表中性回落、真值注入覆盖、`code_id("ACbc")` 分派、形态①反例元断言。
- [x] 2.2 Debian13 VM 执行 `cargo test -p w3-app --test ability_runtime_truth`、`cargo fmt --all -- --check`、`determinism`；结论回传宿主机。

## 3. VM 完整门禁

- [x] 3.1 在 Debian13 VM Linux 下跑 `python3 tools/scripts/verify_all.py`（含 `cargo fmt` / `cargo test`），得到 `Verification OK`；宿主机跑 Python 门禁，不再以宿主机无 cargo 为借口。

## 4. 规则文档同步核对

- [x] 4.1 按 §14 第 5 条同步附录 R6 技能独立行末列与 §15 变更记录，把数值真值 `[待核]` 就地收敛为 `[已核]`（运行时注入 + VM 证据）；不改条文正文、§13.7 现状、参考项目数量。

## 5. 移植文档与源码分析同步

- [x] 5.1 声明移植 / 源码分析契约（front matter、最近索引登记位置、门禁验证步骤）。
- [x] 5.2 由 `port-doc-syncer` / `analysis-doc-syncer` 在 `docs/porting/00-索引.md` 与 `docs/analysis/core/02-技能链与语义注册表.md` 就地追加登记与锚，结论写进 `decision-memo.md`。

## 6. 门禁与归档前收口

- [x] 6.1 跑编码 / 源码约定 / 代码预算 / 提交信息、三个知识库门禁与 `verify_all.py` 的 Python 部分。
- [x] 6.2 跑 `openspec validate ability-runtime-truth-closure` 与 `openspec validate --all`，核对四件套与规格门指纹。
- [x] 6.3 人工清单如实标注、AI 不代签；归档本 change。
