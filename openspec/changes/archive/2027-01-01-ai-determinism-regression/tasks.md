## 1. 成文

- [x] 1.1 按总纲 §2.9 与 `openspec instructions` 的 template / rules 成文四件套 + `decision-memo.md`，`design.md` 落「## 参考项目对照」T4 / T7 逐锚表、规格门指纹实算回填。
- [x] 1.2 逐条复用总纲 K3 / K5 / K7 / K8 / K10 / K11 已核锚并核对固定提交 `f66d2830` 下 `openwar3/src/ai/{index,casting,aiPlayer}.ts`、`openwar3/docs/melee-ai.md` 行号真实可打开；`openspec validate ai-determinism-regression` 通过。

## 2. 实现

- [x] 2.1 在 `crates/w3-core/tests/determinism.rs` 与同模块外置 `*_tests.rs` 新增三档 AI 闭环回归：同一冻结定义构造双实例并推进覆盖建造 / 经济 / 波次 / 施法 / 特权 / 四族策略全部决策 pass 的帧，逐帧 FNV-1a 状态哈希两端一致；帧提交后完整状态经 `SNAPSHOT_VERSION` 29 快照 → 恢复逐字节一致。
- [x] 2.2 新增 `first_difference()` 独立诊断名、golden hash / `defs_hash` / `content_hash` 同源核对、决策源唯一与不入联机帧流断言（联机 `CommandBatch` / 回放字节与基线逐字节一致），并覆盖 `R12.2` 稳定排序、稳定 `EntityId` 序、整数帧 30 Hz 与 `R10.5` 迷雾权威分槽进哈希 / 快照 / `first_difference()` / 恢复；未注入态中性 `Gather` 回落逐字节不变。
- [x] 2.3 回归含形态①反例元断言（测试内构造反例并加元断言防退化）：决策进帧流 / 第二套 AI 决策源或随机流 / 注入未进 `defs_hash` / 快照漏字段 / 日程不稳定序 / 未注入态被改写必失败；保留验红 / 修复态命令输出（`CODEBUDDY.md §5` 反向验证改坏验红）。
- [x] 2.4 本批只加只读回归、不新增权威运行态字段、不 bump 三版本号；若前序子 change 实施期新增权威字段，按 `CODEBUDDY.md §5` 四处同步（状态哈希 / `SNAPSHOT_VERSION` 快照 / 恢复 / `first_difference()`）、29→30、golden hash 重取与改坏验红一并复核。

## 3. 验证与收口

- [x] 3.1 VM 跑 `cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、重跑 `cargo test -p w3-core --test determinism -- --nocapture`（确定性代码改动必选项），保留形态①反例回归的验红 / 修复态命令输出。
- [x] 3.2 VM 跑 `python3 tools/scripts/verify_all.py` → `Verification OK`；宿主机跑 `python tools/scripts/check_encoding.py`；三类文档同步结论按口径给出。
- [x] 3.3 规则文档同步核对：收尾回答是否需同步 `docs/references/WC3-MELEE-RULES.md` 的 `R12.7` / `R12.2` / `R12.4` / `R10.5` / `R1.1` 实现状态与 §15 变更记录；需同步则按 §14 第 5 条更新附录「规则 → 实现覆盖对照」对应行，无需同步则写明依据；CPU 回归不冒充「规则已完整实现 / 已人工验收」。
- [x] 3.4 移植文档同步核对：本批成文未触及 `docs/porting/**`，按豁免口径写明「无需同步 + 依据」；实施期若由 `port-doc-syncer` 按 `openwar3` token 回写 details 条目，MUST 声明 front matter（`status` / `owner` / `token` / `updated`）、最近 `docs/porting/00-索引.md` 登记位置与 `python tools/scripts/check_porting_docs.py` 验证步骤。
- [x] 3.5 源码分析同步核对：本批成文未触及 `crates/**` / `docs/analysis/**`，按豁免口径写明「无需同步 + 依据」；实施期触及 `crates/w3-core/tests/determinism.rs` 时由 `analysis-doc-syncer` 按 `F:` owner 映射落 `core/` 分组七段结构篇目（front matter `status` / `owner` / `crates` / `updated`）、最近 `docs/analysis/00-索引.md` 登记与 `docs/INDEX.md` 逐文件登记，并跑 `python tools/scripts/check_analysis_docs.py`。
- [x] 3.6 本地提交（中文描述）、`openspec archive ai-determinism-regression -y`、确认主 `openspec/specs/ai-difficulty/spec.md` 合并本 delta、总纲 `tasks.md` §2.9 勾选；跨平台 golden hash 比对 / 真窗口人工清单如实标「待人工 / 待 VM」，AI 不代签。
