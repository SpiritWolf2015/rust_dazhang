## 1. 成文

- [x] 1.1 按总纲 §2.4 与 `openspec instructions` 的 template / rules 成文四件套 + `decision-memo.md`，`design.md` 落「## 参考项目对照」T4 / T7 逐锚表、规格门指纹实算回填。
- [x] 1.2 逐条复用总纲 K1–K12 已核锚并核对固定提交 `f66d2830` 下 `openwar3/docs/melee-ai.md`、`openwar3/src/ai/{aiPlayer,index}.ts`、`openwar3/src/sim/world.ts` 行号真实可打开；`openspec validate ai-economy-decisions` 通过。

## 2. 实现

- [ ] 2.1 在 `crates/w3-core/src/` 新增 `ai_economy*.rs`：harvest slices 累积有序、`applyHarvest` 按序分配且已在岗不重派、`SetPeonsRepair` 全难度无条件且维修 crew 先占名额、扩张决策接入同一决策 pass；产出命令经既有 `validate_gameplay_command` + `apply_gameplay` 同一门，`R1.1` 不可移动实体不进 `Move`、`R9.3` 交互走既有命令面与资源结算。
- [ ] 2.2 在既有 `run_ai` 只读消费难度派生的日程接缝内接入 D1–D3：INSANE 收益只在 DEPOSIT 入账乘一次且仍穿既有 `upkeepShare` / `afterTax` 的 `R3.2` 维护费 / 税收结算，不改 pickup 携带量 / 矿点枯竭时程 / 资源点权威状态；倍率 `[待核]` 按 ADR 0004 运行时注入、不冻结编译期玩法常量；未注入态中性 `Gather` 回落逐字节不变。
- [ ] 2.3 同模块外置 `*_tests.rs` 新增回归：切片累积有序与已在岗不重派、`SetPeonsRepair` 全难度与 crew 先占名额、两端同源、INSANE 收益 DEPOSIT 端乘一次且穿维护费 / 税收、未注入逐字节不变；测试含形态①反例元断言（乘两次 / 改 pickup 携带量或矿点枯竭 / 决策进帧流 / 第二套决策源 / 倍率冻结进常量 / 不可移动实体收到 `Move` 必失败，`CODEBUDDY.md §5` 反向验证改坏验红）。
- [ ] 2.4 若确需新增权威运行态字段，写清 `CODEBUDDY.md §5` 四处同步（状态哈希 / `SNAPSHOT_VERSION` 快照 / 恢复 / `first_difference()`）、29→30、golden hash 重取与改坏验红；本 change 优先不新增字段、不 bump 三版本号。

## 3. 验证与收口

- [ ] 3.1 VM 跑 `cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、重跑 `cargo test -p w3-core --test determinism -- --nocapture`（确定性代码改动必选项），保留形态①反例回归的验红 / 修复态命令输出。
- [ ] 3.2 VM 跑 `python3 tools/scripts/verify_all.py` → `Verification OK`；宿主机跑 `python tools/scripts/check_encoding.py`；三类文档同步结论按口径给出。
- [ ] 3.3 规则文档同步核对：收尾回答是否需同步 `docs/references/WC3-MELEE-RULES.md` 的 `R12.7` / `R12.2` / `R12.4` / `R3.2` / `R1.1` / `R9.3` 实现状态与 §15 变更记录；需同步则按 §14 第 5 条更新附录「规则 → 实现覆盖对照」对应行，无需同步则写明依据。
- [ ] 3.4 移植文档同步核对：本批成文未触及 `docs/porting/**`，按豁免口径写明「无需同步 + 依据」；实施期若由 `port-doc-syncer` 按 `openwar3` token 回写 details 条目，MUST 声明 front matter（`status` / `owner` / `token` / `updated`）、最近 `docs/porting/00-索引.md` 登记位置与 `python tools/scripts/check_porting_docs.py` 验证步骤。
- [ ] 3.5 源码分析同步核对：本批成文未触及 `crates/**` / `docs/analysis/**`，按豁免口径写明「无需同步 + 依据」；实施期触及 `crates/w3-core/src/ai_economy*.rs` 时由 `analysis-doc-syncer` 按 `F:` owner 映射落 `core/` 分组七段结构篇目（front matter `status` / `owner` / `crates` / `updated`）、最近 `docs/analysis/00-索引.md` 登记与 `docs/INDEX.md` 逐文件登记，并跑 `python tools/scripts/check_analysis_docs.py`。
- [ ] 3.6 本地提交（中文描述）、`openspec archive ai-economy-decisions -y`、确认主 `openspec/specs/ai-difficulty/spec.md` 合并本 delta、总纲 `tasks.md` §2.4 勾选；真窗口人工清单 / 双平台 golden hash 如实标「待人工 / 待 VM」，AI 不代签。
