# Design

## Context

见 `proposal.md` 的 Why / What Changes（D1–D3）与 `specs/doc-version-reconciliation/spec.md` 的 4 条 ADDED requirement / 6 个 `#### Scenario:`，本节只记方案所需现状与约束。宿主机 HEAD `2f0c319`（已推送、工作区干净），15 个 active change（C20–C34）全 ✓ Complete 且 `status: approved`；C34 指纹 `ab0f2065394b336e57e569afc1b8920e1b87521dac190c0a8240e466af670317`、C30 `1f444f691f0ce02279e928cdf57dcb4baf5e6209a7c4c7bc2a9e6db305a38b29`、C33 `dc38fcae60b318d03ab1a09235f650b6c39afa0e899e647b2f29a844a428aa72`（C34 memo「## 规格门」实施期重走规格门结论与 `--fingerprint` 实算一致）。三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION`（`crates/w3-core/src/snapshot.rs:288-289`）/ `PROTOCOL_VERSION`（`crates/w3-net/src/packet.rs:141`）均 **29**、`HEADER_LEN=25`。本批是**1 行测试标识符命名口径订正批次**，不改玩法实现、零新增权威运行态字段、三版本号仍 29 不 bump、golden hash 沿用 29 基线、ADR 0005 canonical 线格式零改动。C34 代码门结论 0 blocker / 1 residual（首项）：`crates/w3-core/tests/ability_wave_field_settlement.rs:667` 测试函数名 `neutral_fixture_falls_back_to_c14_chain` 是 C34 把 6 处 `C14 链` 注释口径统一为「C30 链」后全仓唯一残留标识符（本会话 `grep -rn "c14_chain" crates/` 仅此 1 处；同文件 `:33` / `:665` 注释已为「C30 链夹具」/「逐字节回落 C30 链」）。写本文件**之前**不委派 `reference-researcher` / 三个 `*-archaeologist`，依据见「## 参考项目对照」的显式省略声明；决策纪要在 `proposal` 阶段同步产出 `decision-memo.md`，成文期 `status: pending` 由 `python tools/scripts/verify_all.py --fingerprint ability-fixture-chain-naming-reconciliation` 实算指纹回填。

## Goals / Non-Goals

**Goals:** 按用户 2026-12-31 本会话拍板「代码门首项 residual 命名收口（推荐）」与「方向拍板覆盖（推荐）」，把唯一残留标识符就地统一为 `neutral_fixture_falls_back_to_c30_chain` 并如实登记「同步测试清单」结论；保持 C20–C34 十五指纹、主 `openspec/specs/`、归档件与确定性契约成文期零改动；通过 VM 侧全量结构门禁。**Non-Goals:** 成文期不解锁规格门、不先改 `crates/`、不静默改权威文档；不改 `docs/references/WC3-MELEE-RULES.md` 的条文 / 实现状态 / 覆盖对照 / §15 变更记录（非玩法 change）、不引用业务规则编号；不追加 `docs/roadmap/1.0-gameplay-milestones.md` §8 与 `docs/decisions/0002-determinism.md` 复核记录；不追溯改归档历史快照、不改 `UPSTREAM.md` 矩阵固定提交列、不新增权威状态、不 bump 三版本号、不重取 golden hash、不引入资产 / 依赖 / 平台专属脚本、不新增 `docs/porting/**` 九段结构篇目或 mermaid 图 / 不改 front matter 与 `docs/INDEX.md` 篇目数；不代签真窗口人工验收 / CI 双平台 / 双平台 golden hash 逐字节比对（`CODEBUDDY.md §9 / §10`）。

## Decisions

### D1 唯一残留标识符就地统一为 `neutral_fixture_falls_back_to_c30_chain`、只改 1 行

按用户拍板「命名收口」把 `crates/w3-core/tests/ability_wave_field_settlement.rs:667` 的函数名就地统一为 `neutral_fixture_falls_back_to_c30_chain`，与同文件 `:33` / `:665` 已统一的「C30 链」中文注释口径一致；实施期由 `sim-owner` 单一 owner 落点、一步一 owner。**只改标识符**，MUST NOT 改测试逻辑 / 断言 / `reason=` 串 / 帧序 / 阶段 11 唯一随机流提交；`git diff -- crates/` MUST 只含该标识符行。相关 ADR：0002（确定性契约零影响）；`CODEBUDDY.md §3 / §5 / §8`。

- **Alternatives considered**：① 按 `UPSTREAM.md:38` Q10 只登记为历期命名、不统一 → 否，用户 2026-12-31 本会话明确拍板「命名收口（推荐）」，`AskUserQuestion` 为明确记载、不拿沉默当授权；② 顺手改断言 / `reason=` 串 / 帧序 / 阶段 11 唯一随机流提交「一起一致」 → 否，越出「1 行标识符」边界且会改变既有专项回归语义，用户拍板范围只含命名收口；③ 扩大到其它 `C14 链` 历期注记（归档件 `openspec/changes/archive/2026-12-26-ability-wave-field-settlement/`、C33 / C34 memo 历期段）→ 否，C34 已把 6 处当前口径统一、余者按 Q10 / `CODEBUDDY.md §3` 属历期叙述不追溯改写；④ 追溯改归档件 / 历期 memo / 主 specs 让全仓字面一致 → 否，归档件与十五指纹已规格锁定、主 specs 只在 archive 合并时复核，按 `CODEBUDDY.md §8` 追溯改会触发指纹失配与规格解锁。
- **ADR 0002 / 跨平台确定性影响**：测试函数名属编译期符号、不进权威状态 / 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()`，不改 `step()` 阶段顺序 / 单流 LCG（阶段 11 恰好一次消费）/ 稳定命令排序 / FNV-1a 显式字节编码；零新增权威状态 / 零版本 bump / 四处同步 / `compute_defs_hash` 布局与内容身份 / `HEADER_LEN=25` / ADR 0005 canonical 线格式 / golden hash 29 基线零改动；对跨平台确定性**无影响**、不声称达成（ADR 0002 复核记录口径：Windows 与 Debian 12 x86_64 已验证、macOS / ARM64 / 其它 rustc 仍待验证）。对照 `openspec/config.yaml` context 的架构设计原则：只改测试符号命名、不动唯一状态所有者 / `w3-core` 不反向依赖上层与冻结输入边界 / 显式失败不静默降级等硬红线，故确定性契约与分层依赖**零影响**；按 ISP / SRP 只订正命名、不改消费点签名。VM 单平台结构门禁通过不冒充 CI 双平台 `verify_all.py` 或双平台 golden hash 逐字节比对通过。

### D2 同步测试清单结论如实登记、按 Q10 只写定性结论与复核入口

本会话只读实测：`grep -rn "neutral_fixture_falls_back_to_c14_chain" --exclude-dir=.git .` 除 `:667` 定义行外只有 C34 `decision-memo.md:42` / `:75` 两处历期叙述登记；归档件与 C33 / C34 memo 对该测试文件只以**路径**被引用、无函数名消费者。故「同步测试清单」结论为**不改归档件 / 历期 memo / 主 `openspec/specs/`**，按 `CODEBUDDY.md §3` / `UPSTREAM.md:38` Q10 先例只写定性结论 + `git diff --stat` / `--numstat` / `--shortstat` 复核入口、不写死可漂移计数为已核、不追溯洗白。相关 ADR：0001（只读参考不复制代码、零资产）、0004（数值真值运行时读本机合法导出表、不冻结）；`CODEBUDDY.md §3 / §8 / §9`。

- **Alternatives considered**：① 把路径引用升为函数名消费者清单并逐文件同步 → 否，实测无消费者、属臆造；② 把「仅 1 处残留」/「2 处历期注记」之类可漂移计数冻结为 `[已核]` → 否，`CODEBUDDY.md §3` 不把可漂移计数当已核、Q10「只写定性结论 + 复核入口」；③ 把 C34 memo `:42` 待确认项就地改成「已收敛」→ 否，规格门批准后改四件套以外历期 memo 属追溯洗白，结论按本批四件套 / 纪要如实登记即可；④ 改 `docs/references/UPSTREAM.md` 矩阵固定提交列或追加 `docs/roadmap/1.0-gameplay-milestones.md` §8 / ADR 0002 复核记录 → 否，`UPSTREAM.md:38` 明确不改清单与 C32 结论口径（无里程碑触发点、无权威字段 / 版本号变化）。
- **ADR 0002 / 跨平台确定性影响**：纯登记与只读复核，零新增权威状态 / 零版本 bump / 四处同步 / 快照 / 状态哈希零改动；推导层与历期注记不覆盖 `CODEBUDDY.md` / `WC3-MELEE-RULES.md` / ADR / `openspec/specs`，对跨平台确定性**无影响**、不声称达成。架构原则对照：SRP（历期段只承载定性结论与复核入口）、只读参考不复制代码（ADR 0001）、`WarsmashModEngine`（AGPLv3）仅借鉴语义、`openwar3`（MIT）不作 WC3 玩法 / 格式 / 数值 / 规则事实源，硬红线不放宽；`cargo test -p w3-core --test ability_wave_field_settlement` / `cargo test -p w3-core --test determinism -- --nocapture` / `cargo fmt --all -- --check` 须保持全绿（含 `tests/determinism.rs` 重跑）。

### D3 非玩法 change 的规则文档同步省略、参考矩阵与移植文档契约省略口径

本批非玩法 change：`design.md` 不引用业务规则编号、不改 `docs/references/WC3-MELEE-RULES.md` 的条文 / 实现状态 / §15 变更记录 / 附录「规则 → 实现覆盖对照」、不触及 1.0 范围 S1–S6 与 N1–N6，按 `verify_all.py::rule_doc_sync_check()` 豁免口径显式省略「## 规则文档同步」小节、依据写在 `decision-memo.md`「## 移植文档同步」首条（C32 `decision-memo.md:47` / C34 先例）。本批不命中 `UPSTREAM.md` 矩阵 T1–T7 实现主题、不触及 `docs/porting/**`，按 `openspec/config.yaml` 的 `rules.tasks` 与 `CODEBUDDY.md §9` 显式省略 `reference-researcher` 参考对照报告、三个 `*-archaeologist` 考古对照报告与 `port-doc-syncer` 九段结构同步 / 新增 mermaid 图；不新增对照篇目 / 不重编号 / 不改 front matter `status` / `owner` / `token` / `updated` 四字段与最近 `docs/porting/00-索引.md` 登记位置；`check_porting_docs.py` 为实施期可选验证步骤、成文期不预填结论。相关 ADR：0001 / 0005；`CODEBUDDY.md §9`。

- **Alternatives considered**：① 补写「## 规则文档同步」小节给「无需同步」结论 → 否，本批非玩法 change 按豁免口径显式省略、依据写在「## 移植文档同步」首条即可，不冒充已同步、不堆免责套话；② 委派 `reference-researcher` 出对照报告或把「## 参考项目对照」写成逐条 R/K 编号结论凑数 → 否，本批不命中矩阵 T1–T7、不臆造参考结论（「## 参考项目对照」）；③ 委派 `port-doc-syncer` 做九段结构同步 / 新增 mermaid 图 → 否，本批无上游考古结论、无架构 / 算法变更、无新增对照篇目，`rules.tasks` 的「省略说明 / 非玩法 change 不误伤」豁免口径适用；④ 用 `skip_specs: true` 或新建 capability / 加 `## Purpose` 顶栏 → 否，本批有 spec 级系统行为契约（命名口径 / Q10 定性化 / 门禁验收），挂既有 capability `doc-version-reconciliation` 的 ADDED delta（C32 / C34 先例）。
- **ADR 0002 / 跨平台确定性影响**：文档层登记与门禁，零新增权威状态 / 零版本 bump / 四处同步 / 快照 / 状态哈希零改动；推导层结论不覆盖权威层，对跨平台确定性**无影响**、不声称达成。架构原则对照：显式失败不静默降级（省略依据如实写明）、只读参考不复制代码（ADR 0001）不放宽；`python tools/scripts/verify_all.py` 的 `decision_memo_check()` / `spec_gate_check()` / `rule_doc_sync_check()` 与 `python tools/scripts/check_encoding.py` 守结构门禁。

### D4 成文期 `status: pending`、指纹实算回填与不解锁规格门

用户「方向拍板覆盖（推荐）」为明确拍板记载：`critic` 规格门复核后按 C8–C34 先例连续实施不再中途问；批准记录与四件套指纹写进 `decision-memo.md`「## 规格门」。成文期 `status: pending` 如实报告、不冒充已通过；`python tools/scripts/verify_all.py --fingerprint ability-fixture-chain-naming-reconciliation` 实算 64 位 sha256 回填「## 规格门」`fingerprint:` 与 C7 锚（memo 不在四件套指纹集合内，回填不触发规格解锁）；`spec_gate_check()` 在 pending 期如实报 `invalid spec gate status`、不算回归失败；`status: approved` + `approved_by` + `date` 待 `critic` 规格门复核与用户拍板后回填，不拿沉默当授权。相关 ADR：0002（零权威状态口径不变）；`CODEBUDDY.md §8 / §9`。

- **Alternatives considered**：① 直接回填 `status: approved` 或写「## 省略说明」豁免规格门让 `verify_all.py` 全绿 → 否，无本批 `critic` 规格门复核与用户批准记载、不拿沉默当授权，且掩码掉 pending 的诚实信号；② 让实现方（owner）自行改四件套并放行 → 否，`CODEBUDDY.md §9` 规格锁定与重审要求由 `spec-steward` 修订后重走规格门、不得由实现方自行放行；③ 用 VM 单平台门禁代签 CI 双平台 → 否，`CODEBUDDY.md §9 / §10` 人工独占、AI 不代签；④ 把 C20–C34 指纹沿用旧值不回填本批 → 否，`--fingerprint` 须实算本批指纹回填、十五指纹由 `spec_gate_check()` 机械校验 `recorded == current`。
- **ADR 0002 / 跨平台确定性影响**：纯登记、锚刷新与门禁执行，零新增权威状态 / 零版本 bump / 四处同步 / ADR 0005 canonical / `sim_match_frame.rs` 单流拓扑 / 码表与计数 / `w3-core` 分层依赖 / golden hash 29 基线零改动；`decision-memo.md` 不进四件套指纹集合（`tools/scripts/verify_all.py:175-195`），`tasks.md` 复选框归一化、回填 `fingerprint:` 不触发规格解锁；对跨平台确定性**无影响**、不声称达成。架构原则对照：正确性 / 确定性优先、显式失败不静默降级（pending 如实报错）不放宽。

### D5 门禁验收、四件套一致性与诚实边界

收尾按 `tasks.md` 跑全量门禁，核 C20–C34 十五指纹 `status: approved` 且 `recorded == current`、主 `openspec/specs/` 与归档件零变化；按 `CODEBUDDY.md §8` 回查 proposal 的 Scope（`## What Changes` D1–D3 / `## Capabilities` / `## Impact`）、spec delta 的 4 条 ADDED requirement / 6 个 `#### Scenario:`、本文件 D1–D5 各 1 条 `Alternatives considered` 与「## 参考项目对照」省略声明、`tasks.md` 分组步骤互不打架。真窗口人工验收 / CI 双平台 / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」；`[待核]` 只留数值真值与人工验收两类并写清「谁、用什么、怎么消」。相关 ADR：0002 / 0004 / 0005；`CODEBUDDY.md §2 / §3 / §9 / §10`。

**反向验证（改坏验红）理由与替代证据登记（`CODEBUDDY.md §5` / `critic` 清单第 11 项③，供 `tasks.md` 4.2 指向）**：本批零新增 / 零修改涉及 `w3-core` 权威状态 / 帧序 / 命令排序 / 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照的回归测试，只改 1 行测试函数名标识符，故 `CODEBUDDY.md §5` 反向验证前提未触发、**无法构造缺陷态**；替代证据为「形态①反例元断言优先（既有专项回归集合已内含）+ 既有专项回归集合（`cargo test -p w3-core --test ability_wave_field_settlement`）+ `cargo test -p w3-core --test determinism`（`tests/determinism.rs`）重跑 + 只读专项（`grep -rn "c14_chain" crates/` 零残留、`git diff --stat` / `--numstat` / `--shortstat`）+ VM 全量验收」组合，由 `critic` 清单第 11 项③复核；不冒充已执行反向验证、不以「全绿」替代，实施期逐项输出按实回填 `decision-memo.md`「## 验证记录」。零新增权威状态故不触发四处同步 / golden hash 重取，ADR 0002 契约零影响。

- **Alternatives considered**：① 把成文期 `pending` 造成的 `invalid spec gate status` 当回归失败去「修」 → 否，是规格门未批准的诚实信号、不算回归失败；② 以 VM 单平台结构门禁代签 CI 双平台或宣称跨平台确定性达成 → 否，`CODEBUDDY.md §9 / §10` 人工独占、ADR 0002 复核记录口径不升级；③ 为凑「反向验证」刻意改坏测试函数名造缺陷态 → 否，标识符不含权威状态 / 帧序 / 哈希语义，改坏只会造成编译失败、不构成 `CODEBUDDY.md §5` 形态①/② 的缺陷态证据；④ 把口径差（VM / 宿主机 HEAD）写成「两种执行位置都验证过」→ 否，证据锚以宿主机 HEAD 为准、不冒充 VM 已提交。
- **ADR 0002 / 跨平台确定性影响**：纯门禁执行与一致性复核，零新增权威状态 / 零版本 bump / 四处同步 / `compute_defs_hash` 布局与内容身份 / ADR 0005 canonical / `sim_match_frame.rs` 单流拓扑 / 码表与计数 / `w3-core` 分层依赖 / golden hash 29 基线零改动；对跨平台确定性**无影响**、不声称达成。架构原则对照：正确性 / 确定性优先、显式失败不静默降级不放宽；`python tools/scripts/verify_all.py --fingerprint ability-fixture-chain-naming-reconciliation` 实算 64 位 sha256 回填 `decision-memo.md`「## 规格门」与 C7 锚。

## 参考项目对照

**显式声明省略实质调研**：本批是 1 行测试标识符命名口径订正，**不命中** `docs/references/UPSTREAM.md`「按任务类型的强制参考矩阵」T1–T7 任一主题——不改确定性内核 / 移动寻路 / WC3 数据格式 / 玩法语义 / 场景 HUD / 网络传输 / 运行时数据读取与联机回放工程实践的**实现**，只就地统一既已收口的「C30 链」口径残留标识符并按 Q10 先例登记同步测试清单结论；故按 `CODEBUDDY.md §9` 省略 `reference-researcher` 的「参考对照报告」、三个 `*-archaeologist` 的「考古对照报告」与 `port-doc-syncer` 的九段结构同步（不新增对照篇目 / 不重编号 / 不新增 mermaid 图），本小节只说明省略依据，**不臆造 R/K 编号结论**、不堆免责套话（依 C32 `design.md:52` 与 C34 `design.md`「## 参考项目对照」先例）。五个参考项目仍只读、不复制代码、不引依赖 / 子模块；`WarsmashModEngine`（AGPLv3，`UPSTREAM.md:14,101`）仅借鉴语义、禁止复制代码、未触发 ADR 0001 复核点；`openwar3`（MIT，`UPSTREAM.md:104,106`）其 README / docs 实测与自述结论 MUST NOT 冒充本项目已验证事实或 WC3 玩法 / 格式 / 数值 / 规则事实（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）；固定提交 `f66d2830` 口径不变（`UPSTREAM.md:15`）、矩阵固定提交列一字不动。承重约束若涉参考项目，锚一律指向 `UPSTREAM.md` 矩阵条目或参考项目内可核验路径。参考结论无「缺口」需回人拍板（本批不产生新参考结论）；既有 `UPSTREAM.md:114` 参考缺口按既有登记保留、不臆造。

## Risks / Trade-offs

- **[Risk] 改 `crates/` 触发规格解锁或确定性边界误读** → 实施期由 `sim-owner` 单一 owner 只改 1 行标识符、其余三份 artifact 按 `CODEBUDDY.md §8` 同步回查；`git diff -- crates/` 只含该标识符行，C20–C34 十五指纹 `recorded == current` 由 `verify_all.py` 的 `spec_gate_check()` 机械校验；memo 不在指纹集合内，回填 `fingerprint:` 不解锁。
- **[Risk] 同步测试清单结论被误读为追溯洗白或玩法 / 确定性实现变更** → 本批非玩法 change、不引用业务规则编号、不改 `crates/**/*.rs` 的逻辑；Q10 先例「不写死具体哈希 / 行数为已核」、历期叙述与已登记口径差不追溯改写；三版本号 29/29/29、四处同步、`compute_defs_hash`、ADR 0005 canonical、单流拓扑、码表与计数、分层依赖、golden hash 29 基线全部零改动，靠 `git diff` 与全量门禁复核。
- **[Risk] 反向验证替代证据被误读为已执行「改坏验红」** → `CODEBUDDY.md §5` 前提未触发、无法构造缺陷态（D5 登记理由与替代证据），不以「全绿」冒充、由 `critic` 清单第 11 项③复核；实施期逐项输出按实回填「## 验证记录」、成文期不预填结论。
- **[Risk] VM 单平台门禁被误读为 CI 双平台 / 跨平台确定性达成** → 真窗口人工验收 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不代签；ADR 0002 复核记录口径不升级，不冒充 macOS / ARM64 / 其它 rustc 已验证。
- **[Trade-off] 成文期 `status: pending` 使 `verify_all.py` 的 `spec_gate_check()` 如实报 `invalid spec gate status`** → 这是规格门未批准的诚实信号、不算回归失败；由 `critic` 规格门复核与用户拍板后回填 `status: approved` + `approved_by` + `date`，不拿沉默当授权。
- **[Trade-off] VM / 宿主机 HEAD 口径差** → 证据锚以宿主机 HEAD `2f0c319`（已推送、干净）为准，不冒充 VM 已提交或两种执行位置都验证过；不执行 git 提交 / 远端同步、push 仅人工。

## Migration Plan

无数据迁移、无版本迁移：本批只改 1 行测试标识符与登记定性结论，三版本号 29/29/29 不 bump、旧版本拒绝策略与 ADR 0005 canonical 线格式零改动；`decision-memo.md`「## 移植文档同步」登记非玩法 change 省略「## 规则文档同步」小节的依据与 `docs/porting/**` 零触及边界、不新增九段篇目或 mermaid 图。

## Open Questions

- `critic` 规格门复核与用户拍板后的 `status: approved` + `approved_by` + `date` 回填、指纹复核 → 按 `CODEBUDDY.md §8 / §9` 由人拍板，成文期不预填、不拿沉默当授权。
- 真窗口人工验收 / CI 双平台 / 双平台 golden hash 逐字节比对结论 → 待人工 / 待 VM，按 `CODEBUDDY.md §10` 人工独占，本批不代签。
