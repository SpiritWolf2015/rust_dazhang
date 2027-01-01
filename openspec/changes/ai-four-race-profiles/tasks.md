## 1. 成文

- [x] 1.1 按总纲 §2.8 与 `openspec instructions` 的 template / rules 成文四件套 + `decision-memo.md`，`design.md` 落「## 参考项目对照」T4 / T7 逐锚表（含总纲 K12 经典四族主参考锚集）、规格门指纹实算回填。
- [x] 1.2 逐条复用总纲 K6 / K12 已核锚并核对固定提交 `f66d2830` 下 `openwar3/src/ai/{human,orc,elf,undead,index}.ts`、`openwar3/docs/melee-ai.md` 行号真实可打开；`openspec validate ai-four-race-profiles` 通过。

## 2. 实现

- [ ] 2.1 在 `crates/w3-core/src/` 新增 `ai_race_profiles*.rs`：四族表按稳定族码序登记 `human` / `orc` / `elf` / `undead`、无重复、未知族显式失败不静默回落；按族精确查表分派建造行 / 英雄池 / 技能数组 / 采集切分 / 进攻条件五组形状，策略行由既有 build array 消费、不另立第二套建造决策源。
- [ ] 2.2 在既有 `run_ai` 只读消费难度派生的日程接缝内接入 D1–D3：Computer+ `profile` / `plan` / `power` 只作工程手法对照、不得当经典四族或经典三档语义主参考；`[待核]` 建造数量 / 等级 / 阈值按 ADR 0004 运行时注入、不冻结编译期玩法常量；策略行产出命令经既有 `validate_gameplay_command` + `apply_gameplay` 同一门，`R1.1` 不可移动实体不进 `Move`、`R9.3` 交互走既有命令面与资源结算；未注入态中性 `Gather` 回落逐字节不变。
- [ ] 2.3 同模块外置 `*_tests.rs` 新增回归：四族表稳定序与精确查表、按族五组形状分派、两端同源、暗夜 `elf.ai` 映射、未注入逐字节不变；测试含形态①反例元断言（决策进帧流 / 第二套决策源或随机流 / 未知族静默回落 / 把 `PlusProfile` 数值当经典真值 / 注入未进 `defs_hash` / 不可移动实体收到 `Move` 必失败，`CODEBUDDY.md §5` 反向验证改坏验红）。
- [ ] 2.4 若确需新增权威运行态字段，写清 `CODEBUDDY.md §5` 四处同步（状态哈希 / `SNAPSHOT_VERSION` 快照 / 恢复 / `first_difference()`）、29→30、golden hash 重取与改坏验红；本 change 优先不新增字段、不 bump 三版本号。

## 3. 验证与收口

- [ ] 3.1 VM 跑 `cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、重跑 `cargo test -p w3-core --test determinism -- --nocapture`（确定性代码改动必选项），保留形态①反例回归的验红 / 修复态命令输出。
- [ ] 3.2 VM 跑 `python3 tools/scripts/verify_all.py` → `Verification OK`；宿主机跑 `python tools/scripts/check_encoding.py`；三类文档同步结论按口径给出。
- [ ] 3.3 规则文档同步核对：收尾回答是否需同步 `docs/references/WC3-MELEE-RULES.md` 的 `R12.7` / `R12.2` / `R12.4` / `R1.1` / `R9.3` / `R3.2` 实现状态与 §15 变更记录；需同步则按 §14 第 5 条更新附录「规则 → 实现覆盖对照」对应行，无需同步则写明依据。
- [ ] 3.4 移植文档同步核对：本批成文未触及 `docs/porting/**`，按豁免口径写明「无需同步 + 依据」；实施期若由 `port-doc-syncer` 按 `openwar3` token 回写 details 条目，MUST 声明 front matter（`status` / `owner` / `token` / `updated`）、最近 `docs/porting/00-索引.md` 登记位置与 `python tools/scripts/check_porting_docs.py` 验证步骤。
- [ ] 3.5 源码分析同步核对：本批成文未触及 `crates/**` / `docs/analysis/**`，按豁免口径写明「无需同步 + 依据」；实施期触及 `crates/w3-core/src/ai_race_profiles*.rs` 时由 `analysis-doc-syncer` 按 `F:` owner 映射落 `core/` 分组七段结构篇目（front matter `status` / `owner` / `crates` / `updated`）、最近 `docs/analysis/00-索引.md` 登记与 `docs/INDEX.md` 逐文件登记，并跑 `python tools/scripts/check_analysis_docs.py`。
- [ ] 3.6 本地提交（中文描述）、`openspec archive ai-four-race-profiles -y`、确认主 `openspec/specs/ai-difficulty/spec.md` 合并本 delta、总纲 `tasks.md` §2.8 勾选；真窗口人工清单 / 双平台 golden hash 如实标「待人工 / 待 VM」，AI 不代签。
