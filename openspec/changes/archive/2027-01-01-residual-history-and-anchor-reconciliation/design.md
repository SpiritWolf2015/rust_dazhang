# Design

## Context

见 `proposal.md` 的 Why / What Changes（D1–D3）与 `specs/doc-version-reconciliation/spec.md` 的 5 条 ADDED requirement / 10 个 `#### Scenario:`，本节只记方案所需现状与约束。宿主机 HEAD `47ceed7`（已推送、工作区干净），14 个 active change（C20–C33）全 ✓ Complete 且 `status: approved`；C33 指纹 `6d6ca9c89c9b93e70579e972218c8d1cd48c90f01d58b83b0035d3e97f9261ae`、C30 `d217fc9ff515cf19c44b8f8933c75b88a2257358a97cc72cf1b9b8f2eb8b2173`、C31 `ffca3942191b527da9b3f259819853f43b1d555dbab394466bb9e56219262c3c`、C32 `d21bcd0a38d9d4fdd94dfc0ef4168dcb478eda9b7270e0524a259170f717c09a` 均由 `--fingerprint` 实算复核一致。三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION`（`crates/w3-core/src/snapshot.rs:288-289`）/ `PROTOCOL_VERSION`（`crates/w3-net/src/packet.rs:141`）均 **29**、`HEADER_LEN=25`。本批是**纯文档 / 注释 / 推导层锚 / 历期段口径订正批次**，不改玩法实现、零新增权威运行态字段、三版本号仍 29 不 bump、golden hash 沿用 29 基线、ADR 0005 canonical 线格式零改动。C33 代码门结论 0 blocker / 1 residual（首项）：同批 `port-doc-syncer` 在 06 篇 `:370` 插入 +3 行，使 `#### 5.8.7` 由 `:694` → `:697`、`## 7.` 由 `:1391` → `:1394`（本会话逐锚只读实测 `:697` 为 `#### 5.8.7 确定性边界与「不借鉴」清单`、`:1394` 为 `## 7. 优点 / 局限 / 坑点`、`:694` 现为表格行、`:1391` 现为空行）。写本文件**之前**不委派 `reference-researcher` / 三个 `*-archaeologist`，依据见「## 参考项目对照」的显式省略声明；决策纪要在 `proposal` 阶段同步产出 `decision-memo.md`，成文期 `status: pending` 由 `python tools/scripts/verify_all.py --fingerprint residual-history-and-anchor-reconciliation` 实算指纹回填。

## Goals / Non-Goals

**Goals:** 按用户 2026-12-31 本会话拍板「全量收口 B 组 residual（推荐）」与「方向拍板覆盖（推荐）」，把 C33 代码门首项 residual 的当前有效复核锚按 `CODEBUDDY.md §3` 同源就地刷新、把 Q10 历期段逐条追溯改写为可核验表述或如实登记的历史注记；保持 C20–C33 十四指纹、主 `openspec/specs/`、归档件与确定性契约成文期零改动；通过 VM 侧全量结构门禁。

**Non-Goals:** 成文期不解锁规格门、不先改 C30 / C33 四件套、不静默改权威文档；不改 `docs/references/WC3-MELEE-RULES.md` 的条文 / 实现状态 / 覆盖对照 / §15 变更记录（非玩法 change）、不改 `R-x.y` 条文；不追加 `docs/roadmap/1.0-gameplay-milestones.md` §8 与 `docs/decisions/0002-determinism.md` 复核记录；不追溯改归档历史快照、不改 `UPSTREAM.md` 矩阵固定提交列、不新增权威状态、不 bump 三版本号、不重取 golden hash、不引入资产 / 依赖 / 平台专属脚本、不新增 `docs/porting/**` 九段篇目或 mermaid 图 / 不改 front matter 与 `docs/INDEX.md` 篇目数；不代签真窗口人工验收 / CI 双平台 / 双平台 golden hash 逐字节比对（`CODEBUDDY.md §9 / §10`）。

## Decisions

### D1 代码门首项 residual 的当前有效复核锚同源就地刷新、历期叙述不追溯改写

按 `CODEBUDDY.md §3` 文档状态标记纪律区分两类：① **当前有效复核锚**（同源就地刷新）：06 篇 `#### 5.8.7` `:694` → `:697`、`## 7.` `:1391` → `:1394` 的消费者为 C30 四件套 `proposal.md:5,9` / `design.md:23` / `specs/ability-system/spec.md:11` / `tasks.md:5` 与 memo `C4:13` / `C7:16`、C33 四件套（`design.md:45` 等）与本纪要 C5 / C6 /「## 验证记录」、C31 memo `reason:71`；② **历期叙述 / 已登记口径差**（不追溯改写、如实登记）：C30 memo `:87,89`、C32 四件套里的历期登记，按 `UPSTREAM.md:38` Q10 先例与 §3 保留历史注记。逐锚复核入口用 `Grep` / `nl -ba` 只读实开 06 篇，不写死可漂移行号为 `[已核]`。相关 ADR：0002（确定性契约零影响）；`CODEBUDDY.md §3 / §8`。

- **Alternatives considered**：① 成文期一并改 C30 / C33 四件套「顺手收敛」→ 否，`spec_gate_check()` 指纹失配即规格解锁、按 `CODEBUDDY.md §8` 需同步回查其余三份并重走规格门 + 人拍板，与本批「成文期 pending、批准后再实施」冲突；② 把历期叙述 / 已登记口径差一并追溯洗白 → 否，违反 `UPSTREAM.md:38` Q10 先例「不为凑数全量改写历史文件」与 §3 如实登记口径；③ 只写定性结论 + 复核入口、不刷新任何当前有效锚 → 否，本批用户拍板为「全量收口 B 组 residual」，当前有效复核锚「锚可打开但落错行」属能自查先自查的可就地订正项，应同源刷新而非全部挂起；④ 把 `:694` / `:1391` 升为 `[已核]` 冻结 → 否，`CODEBUDDY.md §3` 不把可漂移行号冻结为已核。
- **ADR 0002 / 跨平台确定性影响**：四件套与推导层锚属文档层，零新增权威状态 / 零版本 bump / 四处同步 / `compute_defs_hash` 布局与内容身份 / `HEADER_LEN=25` / ADR 0005 canonical 线格式 / golden hash 29 基线零改动；30 Hz 整数帧、稳定 `EntityId` 序、命令 `ExecuteFrame → PlayerId → Sequence → Arrival` 排序、FNV-1a 显式字节编码不变；对跨平台确定性**无影响**、不声称达成（ADR 0002 复核记录口径：Windows 与 Debian 12 x86_64 已验证、macOS / ARM64 / 其它 rustc 仍待验证）。对照 `openspec/config.yaml` context 的架构设计原则：只改文档复核锚与登记表述，不动唯一状态所有者 / `w3-core` 不反向依赖上层与冻结输入边界 / 显式失败不静默降级等硬红线，故确定性契约与分层依赖**零影响**。VM 单平台结构门禁通过不冒充 CI 双平台 `verify_all.py` 或双平台 golden hash 逐字节比对通过。

### D2 Q10 历期段追溯改写 / 定性化，明确不改清单

`docs/porting/**` 71 行「在 E 盘」历期同步段（本会话实测；C32 时 61 行、C33 同步段增长到 71 行；C32 已把 C30 段 3 行刷新为「在 D 盘」、C33 段有既有 3 行「在 D 盘」，实测 `在 D 盘` 共 7 行）、`crates/w3-core/**` 其余 6 处 `C14 链` 历期口径（`ability_conditional.rs:141`、`ability_wave_field.rs:71,140`、`sim_match_combat.rs:1128`、`tests/ability_wave_field_settlement.rs:33,665`）、Warsmash 本地 HEAD 短哈希 stale（`UPSTREAM.md:38` 的 `74c12571`，05 篇 `:124` / 08 篇 `:37,113` 等，本会话实测 9 个文件 / 15 行命中）、`R-x.y` 体系外的非正式编号（成文前基线、排除本 change 自身文件为 27 文件 / 51 行命中、多为历期登记；按 `CODEBUDDY.md §3` / `UPSTREAM.md:38` Q10 口径只写定性结论 + `git diff --stat` / `--numstat` / `--shortstat` 复核入口、不把可漂移计数当 `[已核]` 冻结）、「9 条 residual」与已消解的计数精度、`critic` 同源 10 行口径、归档历史快照残留（`ConcordRTS` 等），按 `UPSTREAM.md:38` Q10 先例「只写定性结论 + `git diff --stat` / `--numstat` / `--shortstat` 复核入口、不写死具体哈希 / 行数为已核」追溯改写为可核验表述或保留历史注记并如实登记。相关 ADR：0001（只读参考不复制代码、零资产）、0004（数值真值运行时读本机合法导出表、不冻结）；`CODEBUDDY.md §3 / §9`、`docs/INDEX.md` 的 L3 推导层等级。

- **Alternatives considered**：① 把 71 行历期段全量改写为「在 D 盘」并写死 71 为已核 → 否，Q10 先例「不为凑数全量改写历史文件」、§3 不把可漂移行数冻结为已核；② 把本地 HEAD 短哈希刷成固定提交或反过来把固定提交列改成本地 HEAD → 否，固定提交只用于定位参考、矩阵全部锚指向固定提交 `f66d2830`，**矩阵固定提交列一字不动**；③ 追溯改 `openspec/changes/archive/**` 归档件 / 改 `R-x.y` 条文 / 追加 `docs/roadmap/1.0-gameplay-milestones.md` §8 与 ADR 0002 复核记录 → 否，`UPSTREAM.md:38` 明确不改清单与 C32 结论口径（无里程碑触发点、无权威字段 / 版本号变化）；④ 把 6 处 `C14 链` 注释连带回落实现一起改「一致」→ 否，不改 `crates/**/*.rs` 的逻辑，注释只追认既有 C30/C31 结论。
- **ADR 0002 / 跨平台确定性影响**：`docs/porting/**` 属 L3 推导层、非权威，不覆盖 `CODEBUDDY.md` / `WC3-MELEE-RULES.md` / ADR / `openspec/specs`；注释与导入行不进权威状态 / 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()`，不改 `step()` 阶段顺序 / 单流 LCG（8g 唯一主 LCG 后继、阶段 11 恰好一次消费）/ 稳定命令排序 / FNV-1a 显式字节编码；对跨平台确定性**无影响**、不声称达成。架构原则对照：SRP（历期段只承载定性结论与复核入口）、只读参考不复制代码（ADR 0001）、`WarsmashModEngine`（AGPLv3）仅借鉴语义、`openwar3`（MIT）不作 WC3 玩法 / 格式 / 数值 / 规则事实源，硬红线不放宽；`cargo test --workspace --no-fail-fast` / `cargo test -p w3-core --test determinism -- --nocapture` / `cargo fmt --all -- --check` 须保持全绿（含 `tests/determinism.rs` 重跑），`check_porting_docs.py` 锚可打开性须保持 `violations=0`。

### D3 规格门批准后的实施期解锁与重走规格门同口径覆盖

用户「方向拍板覆盖（推荐）」为明确拍板记载：`critic` 规格门复核后按 C8–C33 先例连续实施不再中途问；C30 / C33 四件套解锁后的重走规格门同口径覆盖。规格门批准后由 `spec-steward` 承担 D1 的四件套同源就地刷新，按 `CODEBUDDY.md §8` 同步回查其余三份 artifact、只改锚行号 / 同段行号说明、不改语义 / 结论 / 编号 / requirement / Scenario，实算新指纹回填各自 memo「## 规格门」`fingerprint:` 与「## 验证记录」，`critic` 复审改过部分。成文期 `status: pending` 如实报告，不冒充已通过。相关 ADR：0002（零权威状态口径不变）；`CODEBUDDY.md §8 / §9`。

- **Alternatives considered**：① 直接回填 `status: approved` 或写「## 省略说明」豁免规格门让 `verify_all.py` 全绿 → 否，无本批 `critic` 规格门复核与用户批准记载、不拿沉默当授权，且掩码掉 pending 的诚实信号；② 让实现方（owner）自行改四件套并放行 → 否，`CODEBUDDY.md §9` 规格锁定与重审要求由 `spec-steward` 修订后重走规格门、不得由实现方自行放行；③ 用 VM 单平台门禁代签 CI 双平台 → 否，`CODEBUDDY.md §9 / §10` 人工独占、AI 不代签；④ 把 C30 / C33 新指纹沿用旧值不回填 → 否，指纹失配由 `verify_all.py` 机械判定、须 `--fingerprint` 实算回填。
- **ADR 0002 / 跨平台确定性影响**：纯登记、锚刷新与门禁执行，零新增权威状态 / 零版本 bump / 四处同步 / ADR 0005 canonical / `sim_match_frame.rs` 单流拓扑 / 码表与计数 / `w3-core` 分层依赖 / golden hash 29 基线零改动；`decision-memo.md` 不进四件套指纹集合（`tools/scripts/verify_all.py:175-195`），`tasks.md` 复选框归一化、回填 `fingerprint:` 不触发规格解锁；对跨平台确定性**无影响**、不声称达成。架构原则对照：正确性 / 确定性优先、显式失败不静默降级（pending 如实报错）不放宽。

### D4 非玩法 change 的规则文档同步省略与移植文档契约就地订正边界

本批非玩法 change：`design.md` 不引用 `R-x.y`、不改 `docs/references/WC3-MELEE-RULES.md` 的条文 / 实现状态 / §15 变更记录 / 附录「规则 → 实现覆盖对照」、不触及 1.0 范围 S1–S6 与 N1–N6，按 `verify_all.py::rule_doc_sync_check()` 豁免口径显式省略「## 规则文档同步」小节、依据写在 `decision-memo.md`「## 移植文档同步」首条（C32 `decision-memo.md:47` 先例）。本批触及 `docs/porting/**` 但**只**做 L3 推导层就地订正 / 索引登记行就地更新，按 `openspec/config.yaml` 的 `rules.tasks` 与 `CODEBUDDY.md §9` 显式省略 `port-doc-syncer` 九段结构同步与新增 mermaid 图：文档类别、front matter `status` / `owner` / `token` / `updated` 四字段与最近 `docs/porting/00-索引.md` 登记位置不新增登记 / 不改 front matter / 不重编号；`check_porting_docs.py` 的 `violations=0` / `Porting docs OK` 为实施期验证步骤、成文期不预填结论。相关 ADR：0001 / 0005；`CODEBUDDY.md §9`。

- **Alternatives considered**：① 补写「## 规则文档同步」小节给「无需同步」结论 → 否，本批非玩法 change 按豁免口径显式省略、依据写在「## 移植文档同步」首条即可，不冒充已同步、不堆免责套话；② 委派 `port-doc-syncer` 做九段结构同步 / 新增 mermaid 图 → 否，本批无上游考古结论、无架构 / 算法变更、无新增对照篇目，`rules.tasks` 的「省略说明 / 非玩法 change 不误伤」豁免口径适用；③ 把历期段改写扩成新九段结构篇目或改 front matter / 重编号 → 否，`docs/porting/00-索引.md` 写作约定「就地更新、编号不重排」、`docs/INDEX.md` 篇目数不变；④ 把「## 参考项目对照」写成逐条 R/K 编号结论凑数 → 否，本批不命中矩阵 T1–T7、不臆造参考结论（「## 参考项目对照」）。
- **ADR 0002 / 跨平台确定性影响**：文档层登记与门禁，零新增权威状态 / 零版本 bump / 四处同步 / 快照 / 状态哈希零改动；推导层结论不覆盖权威层，对跨平台确定性**无影响**、不声称达成。架构原则对照：显式失败不静默降级（省略依据如实写明）、只读参考不复制代码（ADR 0001）不放宽；`python tools/scripts/verify_all.py` 的 `decision_memo_check()` / `spec_gate_check()` / `rule_doc_sync_check()` 与 `python tools/scripts/check_encoding.py` 守结构门禁。

### D5 门禁验收、四件套一致性与诚实边界

收尾按 `tasks.md` 跑全量门禁，核 C20–C33 十四指纹 `status: approved` 且 `recorded == current`、主 `openspec/specs/` 与归档件零变化；按 `CODEBUDDY.md §8` 回查 proposal 的 Scope（`## What Changes` D1–D3 / `## Capabilities` / `## Impact`）、spec delta 的 5 条 ADDED requirement / 10 个 `#### Scenario:`、本文件 D1–D5 各 1 条 `Alternatives considered` 与「## 参考项目对照」省略声明、`tasks.md` 分组步骤互不打架。真窗口人工验收 / CI 双平台 / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」；`[待核]` 只留数值真值与人工验收两类并写清「谁、用什么、怎么消」。相关 ADR：0002 / 0004 / 0005；`CODEBUDDY.md §2 / §3 / §9 / §10`。

**反向验证（改坏验红）理由与替代证据登记（`CODEBUDDY.md §5` / `critic` 清单第 11 项③，供 `tasks.md` 4.2 指向）**：本批零新增 / 零修改涉及 `w3-core` 权威状态 / 帧序 / 命令排序 / 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照的回归测试，只改 `C14 链` 注释口径 / 文档复核锚 / 历期段表述，故 `CODEBUDDY.md §5` 反向验证前提未触发、**无法构造缺陷态**；替代证据为「既有专项回归集合 + `cargo test -p w3-core --test determinism`（`tests/determinism.rs`）重跑 + 只读专项 + VM 全量验收」组合，由 `critic` 清单第 11 项③复核；不冒充已执行反向验证、不以「全绿」替代，实施期逐项输出按实回填 `decision-memo.md`「## 验证记录」。零新增权威状态故不触发四处同步 / golden hash 重取，ADR 0002 契约零影响。

- **Alternatives considered**：① 把成文期 `pending` 造成的 `invalid spec gate status` 当回归失败去「修」 → 否，是规格门未批准的诚实信号、不算回归失败；② 以 VM 单平台结构门禁代签 CI 双平台或宣称跨平台确定性达成 → 否，`CODEBUDDY.md §9 / §10` 人工独占、ADR 0002 复核记录口径不升级；③ 把 B 组项写成「已收敛 / 已消解」以缩短 residual 台账 → 否，不静默改权威文档、不追溯改归档件、不冒充已收敛；④ 把口径差（VM / 宿主机 HEAD）写成「两种执行位置都验证过」→ 否，证据锚以宿主机 HEAD 为准、不冒充 VM 已提交。
- **ADR 0002 / 跨平台确定性影响**：纯门禁执行与一致性复核，零新增权威状态 / 零版本 bump / 四处同步 / `compute_defs_hash` 布局与内容身份 / ADR 0005 canonical / `sim_match_frame.rs` 单流拓扑 / 码表与计数 / `w3-core` 分层依赖 / golden hash 29 基线零改动；对跨平台确定性**无影响**、不声称达成。架构原则对照：正确性 / 确定性优先、显式失败不静默降级不放宽；`python tools/scripts/verify_all.py --fingerprint residual-history-and-anchor-reconciliation` 实算 64 位 sha256 回填 `decision-memo.md`「## 规格门」与 C8 锚。

## 参考项目对照

**显式声明省略实质调研**：本批是纯文档 / 注释 / 推导层锚 / 历期段口径订正，**不命中** `docs/references/UPSTREAM.md`「按任务类型的强制参考矩阵」T1–T7 任一主题——不改确定性内核 / 移动寻路 / WC3 数据格式 / 玩法语义 / 场景 HUD / 网络传输 / 运行时数据读取与联机回放工程实践的**实现**，只同源刷新当前有效复核锚、把历期同步段与 stale 短哈希按 Q10 先例定性化；故按 `CODEBUDDY.md §9` 省略 `reference-researcher` 的「参考对照报告」、三个 `*-archaeologist` 的「考古对照报告」与 `port-doc-syncer` 的九段结构同步（不新增对照篇目 / 不重编号 / 不新增 mermaid 图），本小节只说明省略依据，**不臆造 R/K 编号结论**、不堆免责套话（依 C32 `design.md:52` 与 C33 先例）。五个参考项目仍只读、不复制代码、不引依赖 / 子模块；`WarsmashModEngine`（AGPLv3，`UPSTREAM.md:14,101`）仅借鉴语义、禁止复制代码、未触发 ADR 0001 复核点；`openwar3`（MIT，`UPSTREAM.md:104,106`）其 README / docs 实测与自述结论 MUST NOT 冒充本项目已验证事实或 WC3 玩法 / 格式 / 数值 / 规则事实（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）；固定提交 `f66d2830` 口径不变（`UPSTREAM.md:15`）、矩阵固定提交列一字不动，本地 HEAD 漂移按 `UPSTREAM.md:38` 只写定性结论 + 复核入口。承重约束若涉参考项目，锚一律指向 `UPSTREAM.md` 矩阵条目或参考项目内可核验路径。参考结论无「缺口」需回人拍板（本批不产生新参考结论）；既有 `UPSTREAM.md:114` 参考缺口按既有登记保留、不臆造。

## Risks / Trade-offs

- **[Risk] 改四件套触发规格解锁** → D1 / D3 把当前有效锚刷新归入规格门批准后实施期；C20–C33 十四个 active change 四件套、主 `openspec/specs/`、归档件成文期零改动，指纹 `recorded == current` 由 `verify_all.py` 的 `spec_gate_check()` 机械校验；memo 不在指纹集合内，回填 `fingerprint:` 不解锁。
- **[Risk] 历期段定性化被误读为追溯洗白或玩法 / 确定性实现变更** → 本批非玩法 change、不引用业务规则编号、不改 `crates/**/*.rs` 的逻辑；Q10 先例「不写死具体哈希 / 行数为已核」、历期叙述与已登记口径差不追溯改写；三版本号 29/29/29、四处同步、`compute_defs_hash`、ADR 0005 canonical、单流拓扑、码表与计数、分层依赖、golden hash 29 基线全部零改动，靠 `git diff` 与全量门禁复核。
- **[Risk] 锚刷新后既有已核锚失配** → 矩阵固定提交列一字不动、只同源刷新当前有效复核锚；`python tools/scripts/check_porting_docs.py` 保持 `violations=0` / `Porting docs OK`，锚可打开性由脚本复核（实施期验证步骤、成文期不预填结论）。
- **[Risk] VM 单平台门禁被误读为 CI 双平台 / 跨平台确定性达成** → 真窗口人工验收 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不代签；ADR 0002 复核记录口径不升级，不冒充 macOS / ARM64 / 其它 rustc 已验证。
- **[Trade-off] 成文期 `status: pending` 使 `verify_all.py` 的 `spec_gate_check()` 如实报 `invalid spec gate status`** → 这是规格门未批准的诚实信号、不算回归失败；由 `critic` 规格门复核与用户拍板后回填 `status: approved` + `approved_by` + `date`，不拿沉默当授权。
- **[Trade-off] VM / 宿主机 HEAD 口径差** → 证据锚以宿主机 HEAD `47ceed7`（已推送、干净）为准，不冒充 VM 已提交或两种执行位置都验证过；不执行 git 提交 / 远端同步、push 仅人工。

## Migration Plan

无数据迁移、无版本迁移：本批只改文档复核锚 / 历期段表述 / 注释口径，三版本号 29/29/29 不 bump、旧版本拒绝策略与 ADR 0005 canonical 线格式零改动；`decision-memo.md`「## 移植文档同步」登记 L3 推导层就地订正边界与 `port-doc-syncer` 九段结构同步 / mermaid 图的省略依据、不新增九段篇目。

## Open Questions

- C30 / C33 四件套解锁后同源刷新与重走规格门的逐锚实测、新指纹回填 → 按 `CODEBUDDY.md §8` 在规格门批准后的实施期由 `spec-steward` 承担、「方向拍板覆盖」同口径覆盖，成文期不先改、不臆造实施结论。
- 真窗口人工验收 / CI 双平台 / 双平台 golden hash 逐字节比对结论 → 待人工 / 待 VM，按 `CODEBUDDY.md §10` 人工独占，本批不代签。
