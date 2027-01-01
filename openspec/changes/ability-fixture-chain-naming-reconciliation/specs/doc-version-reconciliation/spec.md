# Spec Delta

## ADDED Requirements

### Requirement: 历期标识符与命名口径统一后零残留

仓库 `crates/` 中表达当前回落链口径的测试标识符 SHALL 与既已统一的「C30 链」中文注释口径一致；`grep -rn "c14_chain" crates/` 实施后 MUST 零残留。统一 MUST 只改 `crates/w3-core/tests/ability_wave_field_settlement.rs:667` 一处函数名标识符为 `neutral_fixture_falls_back_to_c30_chain`，MUST NOT 改测试逻辑 / 断言 / `reason=` 串 / 帧序 / 阶段 11 唯一随机流提交。引用 ADR 0002 与 `CODEBUDDY.md §3 / §5`。

#### Scenario: 唯一残留标识符就地统一且 diff 只含该行

- **WHEN** 对 `crates/w3-core/tests/ability_wave_field_settlement.rs:667` 就地统一函数名、同文件 `:33` / `:665` 中文注释已为「C30 链夹具」/「逐字节回落 C30 链」
- **THEN** `grep -rn "c14_chain" crates/` 零残留、`git diff -- crates/` 只含该标识符行；`cargo test -p w3-core --test ability_wave_field_settlement` 全绿、`cargo fmt --all -- --check` 与 `python tools/scripts/check_source_conventions.py` 通过

#### Scenario: 零新增权威状态与确定性契约零改动

- **WHEN** 收尾自查只改 1 行测试标识符、零新增权威运行态字段
- **THEN** 三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 29/29/29 不 bump、`HEADER_LEN=25`、四处同步（`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `restore_snapshot` / `first_difference()`）、`compute_defs_hash` 布局与内容身份、ADR 0005 canonical 线格式、`sim_match_frame.rs` 单流拓扑、码表与计数、`w3-core` 分层依赖、golden hash 29 基线全部零改动；零新增权威状态故无需进入状态哈希与快照；验证 `git diff -- crates/w3-core/src/snapshot.rs crates/w3-net/src/packet.rs` 为空 + `cargo test -p w3-core --test determinism -- --nocapture` 通过

### Requirement: 同步测试清单结论如实登记、历期件不追溯改写

本批 SHALL 给出「同步测试清单」定性结论：归档件 `openspec/changes/archive/2026-12-26-ability-wave-field-settlement/` 与 C33 / C34 memo 只以**路径**引用该测试文件、无函数名消费者，故 MUST NOT 改归档件 / 历期 memo / 主 `openspec/specs/`；按 `UPSTREAM.md:38` Q10 先例与 `CODEBUDDY.md §3` 只写定性结论 + `git diff --stat` / `--numstat` / `--shortstat` 复核入口，MUST NOT 写死可漂移计数为已核、追溯洗白历期命名。引用 ADR 0001 / ADR 0004 与 `CODEBUDDY.md §8`。

#### Scenario: 归档件 / 历期 memo / 主 specs 零改动

- **WHEN** 核 `grep -rn "neutral_fixture_falls_back_to_c14_chain" --exclude-dir=.git .` 仅 C34 memo `:42` / `:75` 两处历期叙述登记、无路径外函数名消费者，且 `git status --short -- openspec/specs/ openspec/changes/archive/` 为空
- **THEN** 系统 SHALL 保留历期注记不追溯改写、主 specs 只在 archive 合并时复核；结论与 `git diff --stat` / `--numstat` / `--shortstat` 复核入口写进 `decision-memo.md`「## 移植文档同步」与「## 验证记录」；验证 `git diff --check` 干净 + `python tools/scripts/check_encoding.py` 通过

### Requirement: 非玩法边界、零权威状态门禁与参考矩阵省略

本批 SHALL 为非玩法 change 的 1 行测试标识符命名口径订正，MUST NOT 改 `docs/references/WC3-MELEE-RULES.md` 的条文 / 实现状态 / §15 变更记录 / 附录覆盖对照、不触及 S1–S6 与 N1–N6；MUST NOT 新增权威运行态字段（故无需进入状态哈希与由 `SNAPSHOT_VERSION`（当前 29）定义的快照）、MUST NOT bump 三版本号 / 引入资产 / 依赖 / 平台专属脚本；不命中 `UPSTREAM.md` 矩阵 T1–T7 时 SHALL 显式省略参考对照与考古对照报告。引用 ADR 0001 / ADR 0002 / ADR 0004 / ADR 0005 与 `CODEBUDDY.md §5 / §9`。

#### Scenario: 非玩法 change 省略规则文档同步、参考与考古报告及移植文档同步

- **WHEN** `design.md` 不引用 `R-x.y`、本批不命中矩阵 T1–T7 实现主题且 `docs/porting/**` 零触及
- **THEN** 系统 SHALL 按 `verify_all.py::rule_doc_sync_check()` 豁免口径显式省略「## 规则文档同步」小节并在「## 移植文档同步」给依据（C32 `decision-memo.md:47` / C34 先例）；`design.md`「## 参考项目对照」SHALL 只给省略依据、不臆造 R/K 编号结论；按 `CODEBUDDY.md §9` 省略 `reference-researcher`、三个 `*-archaeologist` 与 `port-doc-syncer` 九段结构同步 / 新增 mermaid 图；五个参考项目只读、不复制代码，`WarsmashModEngine`（AGPLv3）仅借鉴语义、`openwar3`（MIT）自述不作已验证事实，固定提交 `f66d2830` 口径不变

### Requirement: 反向验证替代证据、成文期 pending 与 VM / 宿主机诚实边界

本批零新增 / 零修改涉及 `w3-core` 权威状态 / 帧序 / 命令排序 / 状态哈希 / 快照的回归测试，`CODEBUDDY.md §5` 反向验证前提未触发、无法构造缺陷态，SHALL 在 `design.md` 登记理由与替代证据（形态①反例元断言优先 + 既有专项回归集合 + `cargo test -p w3-core --test determinism` 重跑 + 只读专项 + VM 全量验收）、MUST NOT 以「全绿」冒充反向验证；成文期规格门 `status: pending` SHALL 由 `spec_gate_check()` 如实报告、不冒充已通过。引用 ADR 0002 与 `CODEBUDDY.md §2 / §3 / §5 / §8 / §9 / §10`。

#### Scenario: 替代证据登记、指纹实算回填与规格门交接

- **WHEN** 成文期跑 `python tools/scripts/verify_all.py --fingerprint ability-fixture-chain-naming-reconciliation`
- **THEN** 实算 64 位 sha256 SHALL 回填 `decision-memo.md`「## 规格门」`fingerprint:`（memo 不进四件套指纹集合、回填不解锁）；`decision_memo_check()` 校验承重约束 / 拍板决策 / 待确认项三小节非空、`rule_doc_sync_check()` 对非玩法 change 豁免口径与「## 移植文档同步」省略声明一致；`status: approved` + `approved_by` + `date` SHALL 待 `critic` 规格门复核与用户拍板后回填，不拿沉默当授权；验证 `openspec validate ability-fixture-chain-naming-reconciliation --strict` 通过 + 「## 验证记录」成文期不预填执行结论

#### Scenario: 口径差与人工验收不代签

- **WHEN** 核宿主机 HEAD `2f0c319`（已推送、干净）与 VM 副本的口径差，以及真窗口人工验收 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对状态
- **THEN** 系统 SHALL 如实登记证据锚以宿主机 HEAD 为准、不冒充 VM 已提交或两种执行位置都验证过；开发 / 编译 / 测试 / 门禁在 Debian13 VM、改动回传宿主机做 git 提交、`git push` 及任何远端同步仅人工；真窗口人工验收 / CI 双平台 / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、AI 不代签，VM 单平台结构门禁通过不冒充 CI 双平台或跨平台确定性达成；`[待核]` 只留数值真值需本机导出表 / 原版客户端核对与真窗口人工验收 / CI 双平台两类并写清「谁、用什么、怎么消」
