# Spec Delta

## ADDED Requirements

### Requirement: 当前有效复核锚同源就地刷新与历期叙述不追溯改写

表达当前有效复核锚的消费者 SHALL 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的实测标题行一致：`#### 5.8.7` 为 `:697`、`## 7.` 为 `:1394`；仍写 `:694` / `:1391` 的当前有效复核锚 MUST 按 `CODEBUDDY.md §3` 同源就地刷新，历期叙述 / 已登记口径差 MUST NOT 追溯改写。引用 ADR 0002 与 `CODEBUDDY.md §3 / §8`。

#### Scenario: 当前有效复核锚消费者同源刷新

- **WHEN** 逐锚只读实测 06 篇 `:697` 为 `#### 5.8.7 确定性边界与「不借鉴」清单`、`:1394` 为 `## 7. 优点 / 局限 / 坑点`，`:694` 现为表格行、`:1391` 现为空行
- **THEN** C30 四件套（`proposal.md:5,9` / `design.md:23` / `specs/ability-system/spec.md:11` / `tasks.md:5`）与 memo `C4:13` / `C7:16`、C33 四件套（`design.md:45` 等）与本纪要 C5 / C6 /「## 验证记录」、C31 memo `reason:71` 的当前有效锚 SHALL 同源就地刷新为 `:697` / `:1394`；C30 memo `:87,89` 与 C32 四件套里的历期叙述 / 已登记口径差 MUST 按 Q10 / §3 不追溯改写、如实登记；验证 `git diff --check` 干净 + `python tools/scripts/check_encoding.py` 通过。

#### Scenario: 改四件套属规格门批准后实施期、成文期不解锁

- **WHEN** 刷新 C30 四件套 / C33 四件套触发 `spec_gate_check()` 指纹失配与规格解锁
- **THEN** 该刷新 SHALL 归入规格门批准后的实施期，按 `CODEBUDDY.md §8` 同步回查其余三份 + 重走规格门 + 人拍板（「方向拍板覆盖」同口径覆盖）+ 实算新指纹回填、`critic` 复审改过部分；成文期 MUST NOT 先改、MUST 保持 C20–C33 十四个 active change 的 `status=approved` 且 `recorded == current`；`decision-memo.md` 不在四件套指纹集合内（C8 口径），回填不触发解锁。

### Requirement: Q10 历期段定性化与复核入口、不改权威矩阵与归档件

历期同步段 / 历期注释口径 / stale 短哈希 / 非正式编号 / 计数精度 / 归档残留 SHALL 按 `UPSTREAM.md:38` Q10 先例追溯改写为可核验表述或保留历史注记并如实登记，只写定性结论 + `git diff --stat` / `--numstat` / `--shortstat` 复核入口；MUST NOT 写死具体哈希 / 行数为已核，MUST NOT 改矩阵固定提交列、追溯改归档件或改 `R-x.y` 条文。引用 ADR 0001 / ADR 0004 与 `CODEBUDDY.md §3 / §9`。

#### Scenario: 71 行历期同步段与 6 处注释口径如实登记

- **WHEN** 核 `docs/porting/**` 71 行「在 E 盘」历期同步段（C32 时 61 行、C33 同步段增长到 71 行；C32 已把 C30 段 3 行刷新为「在 D 盘」、C33 段既有 3 行「在 D 盘」）与 `crates/w3-core/**` 其余 6 处 `C14 链`（`ability_conditional.rs:141`、`ability_wave_field.rs:71,140`、`sim_match_combat.rs:1128`、`tests/ability_wave_field_settlement.rs:33,665`）
- **THEN** 历期段 SHALL 按 Q10 就地定性化或保留历史注记并如实登记、不写死行数为已核；6 处注释口径 SHALL 只改中文注释表述、MUST NOT 改 `crates/**/*.rs` 的逻辑 / 测试逻辑 / 帧序 / 阶段 11 唯一随机流提交；验证 `git diff -- crates/` 只含注释行 + `python tools/scripts/check_source_conventions.py` 通过。

#### Scenario: short hash / 非正式编号 / 计数精度 / 归档残留不追溯改写

- **WHEN** 核 Warsmash 本地 HEAD 短哈希 stale（`UPSTREAM.md:38` 的 `74c12571`，05 篇 `:124` / 08 篇 `:37,113` 等，本会话实测 9 个文件 / 15 行命中）、`R1.2.2` 非正式编号（成文前基线、排除本 change 自身文件为 27 文件 / 51 行命中、多为历期登记；按 `CODEBUDDY.md §3` / `UPSTREAM.md:38` Q10 口径只写定性结论 + `git diff --stat` / `--numstat` / `--shortstat` 复核入口、不把可漂移计数当 `[已核]` 冻结）、「9 条 residual」与 R9 已消解的计数精度、`critic` 同源 10 行口径、归档历史快照残留（`ConcordRTS` 等）
- **THEN** 逐项 SHALL 只写定性结论 + `git diff --stat` / `--numstat` / `--shortstat` 复核入口、不写死具体哈希为已核；MUST NOT 改 `docs/references/UPSTREAM.md` 矩阵固定提交列、`openspec/changes/archive/**` 归档件与 `R-x.y` 条文；`docs/roadmap/1.0-gameplay-milestones.md` §8 与 `docs/decisions/0002-determinism.md` 复核记录按 C32 口径不追加；验证 `git status --short -- openspec/changes/archive/` 无输出 + `git diff -- docs/references/UPSTREAM.md docs/roadmap/ docs/decisions/` 为空。

### Requirement: 非玩法边界、零权威状态门禁与参考矩阵省略

本批 SHALL 为非玩法 change 的纯文档 / 注释 / 推导层锚 / 历期段口径订正，MUST NOT 新增权威运行态字段（故无需进入状态哈希与由 `SNAPSHOT_VERSION`（当前 29）定义的快照）、MUST NOT bump 三版本号、MUST NOT 引入资产 / 依赖 / 平台专属脚本；不命中 `UPSTREAM.md` 矩阵 T1–T7 时 SHALL 显式省略参考对照与考古对照报告。引用 ADR 0001 / ADR 0002 / ADR 0004 / ADR 0005 与 `CODEBUDDY.md §5 / §9`。

#### Scenario: 三版本号与确定性契约零改动

- **WHEN** 收尾自查 `SNAPSHOT_VERSION` / `SIM_VERSION`（`crates/w3-core/src/snapshot.rs:288-289`）/ `PROTOCOL_VERSION`（`crates/w3-net/src/packet.rs:141`）仍 29/29/29、`HEADER_LEN=25`
- **THEN** 四处同步（`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `restore_snapshot` / `first_difference()`）、`compute_defs_hash` 布局与内容身份、ADR 0005 canonical 线格式、`sim_match_frame.rs` 单流拓扑、30 Hz 整数帧、稳定 `EntityId` 序、命令排序、FNV-1a 显式字节编码、码表与计数、`w3-core` 分层依赖、golden hash 29 基线 SHALL 全部零改动；验证 `git diff -- crates/w3-core/src/snapshot.rs crates/w3-net/src/packet.rs` 为空 + `cargo test -p w3-core --test determinism -- --nocapture` 通过。

#### Scenario: 非玩法 change 省略规则文档同步与参考 / 考古报告

- **WHEN** `design.md` 不引用 `R-x.y`、本批不命中矩阵 T1–T7 实现主题
- **THEN** 系统 SHALL 不改 `docs/references/WC3-MELEE-RULES.md` 的条文 / 实现状态 / §15 变更记录 / 附录覆盖对照、不触及 S1–S6 与 N1–N6，按 `verify_all.py::rule_doc_sync_check()` 豁免口径显式省略「## 规则文档同步」小节并在「## 移植文档同步」给依据（C32 `decision-memo.md:47` 先例）；`design.md`「## 参考项目对照」SHALL 只给省略依据、不臆造 R/K 编号结论；五个参考项目只读、不复制代码，固定提交 `f66d2830` 口径不变。

### Requirement: 移植文档契约就地订正边界与成文期 pending 诚实信号

触及 `docs/porting/**` 的任务 SHALL 声明移植文档契约与就地订正边界；`check_porting_docs.py` 的 `violations=0` / `Porting docs OK` SHALL 为实施期验证步骤、成文期不预填结论。成文期规格门 `status: pending` SHALL 由 `spec_gate_check()` 如实报告 `invalid spec gate status`、不冒充已通过。引用 ADR 0002 与 `CODEBUDDY.md §8 / §9`。

#### Scenario: L3 推导层就地订正、省略九段结构与 mermaid 图

- **WHEN** 本批触及 `docs/porting/**` 但只做 L3 推导层就地订正 / 索引登记行就地更新，无上游考古结论、无架构 / 算法变更
- **THEN** 文档类别、front matter `status` / `owner` / `token` / `updated` 四字段、最近 `docs/porting/00-索引.md` 登记位置 SHALL 不新增登记 / 不改 front matter / 不重编号；按 `openspec/config.yaml` 的 `rules.tasks` 与 `CODEBUDDY.md §9` SHALL 显式声明 `port-doc-syncer` 九段结构同步与新增 mermaid 图的省略依据；MUST NOT 新增九段结构篇目 / 改 `docs/INDEX.md` 篇目数；验证 `python tools/scripts/check_porting_docs.py` 的 `violations=0` / `Porting docs OK` + `python tools/scripts/check_encoding.py` 通过 + `git diff --check -- docs/porting/` 干净（实施期据实回填）。

#### Scenario: 指纹实算回填与规格门交接

- **WHEN** 成文期跑 `python tools/scripts/verify_all.py --fingerprint residual-history-and-anchor-reconciliation`
- **THEN** 实算 64 位 sha256 SHALL 回填 `decision-memo.md`「## 规格门」`fingerprint:` 与 C8 锚（memo 不进四件套指纹集合、回填不解锁）；`decision_memo_check()` 校验承重约束 / 拍板决策 / 待确认项三小节非空、`rule_doc_sync_check()` 对非玩法 change 豁免口径与「## 移植文档同步」省略声明一致；`status: approved` + `approved_by` + `date` SHALL 待 `critic` 规格门复核与用户拍板后回填，不拿沉默当授权。

### Requirement: 门禁验收、VM / 宿主机分工与诚实边界

本批所有订正 SHALL 通过统一门禁验收，MUST 保持零新增权威状态 / 零版本 bump / 零资产 / 零新增依赖；真窗口人工验收 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 MUST 归人工或 VM、AI 不代签。`[待核]` SHALL 只留数值真值需本机导出表 / 原版客户端核对与真窗口人工验收 / CI 双平台两类并写清「谁、用什么、怎么消」。引用 ADR 0001 / ADR 0002 / ADR 0004 / ADR 0005 与 `CODEBUDDY.md §2 / §3 / §5 / §9 / §10`。

#### Scenario: 全量门禁逐项如实登记且确定性契约零改动

- **WHEN** 收尾跑 `cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism -- --nocapture`、`cargo fmt --all -- --check`、`python tools/scripts/check_encoding.py`、`check_source_conventions.py`、`check_code_budget.py`、`check_porting_docs.py`、`check_commit_messages.py`、`openspec validate residual-history-and-anchor-reconciliation --strict`、`openspec validate --specs`、`python tools/scripts/verify_all.py`、`python tools/scripts/verify_all.py --fingerprint residual-history-and-anchor-reconciliation`
- **THEN** 逐项如实登记结果（成文期 `pending` 使 `spec_gate_check()` 如实报 `invalid spec gate status`、不算回归失败），三版本号 29/29/29、四处同步、`compute_defs_hash` 布局与内容身份、ADR 0005 canonical、`sim_match_frame.rs` 单流拓扑、码表与计数、`w3-core` 分层依赖、golden hash 29 基线全部零改动；工具脚本仍跨平台 Python / Node、不写 `.ps1` / `.sh` / `.bat` / `.cmd`。

#### Scenario: 口径差与人工验收不代签

- **WHEN** 核宿主机 HEAD `47ceed7`（已推送、干净）与 VM 副本的口径差，以及真窗口人工验收 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对状态
- **THEN** 系统 SHALL 如实登记证据锚以宿主机 HEAD 为准、不冒充 VM 已提交或两种执行位置都验证过；开发 / 编译 / 测试 / 门禁在 Debian13 VM、改动回传宿主机做 git 提交、`git push` 及任何远端同步仅人工；真窗口人工验收 / CI 双平台 / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、AI 不代签，VM 单平台结构门禁通过不冒充 CI 双平台或跨平台确定性达成；验证 `python tools/scripts/check_encoding.py` 与 `git diff --check -- openspec/changes/residual-history-and-anchor-reconciliation/` 干净。
