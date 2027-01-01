# doc-version-reconciliation Specification

## Purpose
本 capability 定义文档 / 规格口径订正的系统级契约：主 `openspec/specs/**` 表达当前版本号的消费者必须与 `crates/w3-core/src/snapshot.rs` / `crates/w3-net/src/packet.rs` 的三版本号权威定义值一致；本机导出表清单规模元数据必须如实登记、不臆造精确数字；冻结定义哈希契约的表述必须与 ADR 0002 既有 `config.content_hash` 身份字段一致。本 capability 为纯文档 / 规格订正，零新增权威状态、零确定性影响、零资产（ADR 0001 / ADR 0002 / ADR 0004 / ADR 0005）。

## Requirements

### Requirement: 主 spec 版本号消费者与三版本号权威值一致

主 `openspec/specs/**` 中所有表达**当前版本号**的消费者字面 SHALL 与 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 的权威定义值（当前 9）一致；历史 delta 合并残留的无条件 `==8` /「保持 8」/「当前 8」/「三版本号 = 8」硬断言 MUST 在 apply 阶段订正为 9。订正 MUST 逐字保留历史 requirement 与 `#### Scenario:` 身份键、口径只改在 THEN；历史沿革叙述里各 change 的「bump 8」实施期史实 MUST NOT 被抹平（P9 Q9' 已拍板「归档后由独立 change 收口」）。

#### Scenario: 全仓 Grep 旧版本号消费者残留为 0

- **WHEN** 对 `openspec/specs/**` 全仓 Grep 无条件 `==8` /「保持 8」/「当前 8」/「`SNAPSHOT_VERSION = SIM_VERSION = PROTOCOL_VERSION = 8`」字面并对照 `crates/w3-core/src/snapshot.rs:67-68` 与 `crates/w3-net/src/packet.rs:50` 的权威值
- **THEN** 表达当前版本号的消费者残留数为 0、三处权威定义 == 9 全仓一致；历史 bump 8 沿革叙述逐字保留；`openspec validate --all` 与 `python tools/verify_all.py` 通过

#### Scenario: 订正不新增 MODIFIED delta 且不改 Scenario 身份键

- **WHEN** apply 阶段订正主 spec 的 THEN 版本号口径
- **THEN** 每个被订正 requirement 的 `### Requirement:` 标题与其下各 `#### Scenario:` 标题逐字不变、仅 THEN 内字面改为 9；不新增第 10 份 MODIFIED delta 凑数；`git diff -- openspec/specs/` 在提案 / 成文阶段为空（主 spec 只在 archive 合并时复核或 apply 阶段改）

### Requirement: 本 capability 零新增权威状态、零确定性影响、零资产

本 capability 的所有订正 SHALL 为纯文档 / 规格口径表述，MUST NOT 改 `crates/w3-core/` 任何权威状态、状态哈希、快照字段、`first_difference()` 或帧序；MUST NOT 新增权威状态（故无需进入状态哈希或由 `SNAPSHOT_VERSION` 定义的快照）、MUST NOT bump 三版本号；`CODEBUDDY.md §5` 硬门禁与形态①反向验证不适用。仓库 MUST NOT 引入任何 `*.slk` / MPQ 派生 JSON / PNG / GLB / 音效。

#### Scenario: 零内核改动与零资产的可执行验证

- **WHEN** 取 `git diff -- crates/w3-core/`、检查三版本号常量未变、并跑 `python tools/verify_all.py` 的资产扫描
- **THEN** `crates/w3-core/` 差异为空、`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 == 9；资产扫描通过、`git ls-files` 无禁用后缀；无需重跑 `cargo test -p w3-core --test determinism`（不触确定性代码）；`python tools/check_encoding.py` 与 `openspec validate p12-ability-doc-reconciliation --strict` 通过

### Requirement: 本机导出表清单规模元数据口径如实

文档 / 主 spec 中登记的本机导出 `AbilityData.json` 清单规模元数据 SHALL 如实反映人工核对口径（803 条 / 95 列），或删除具体列数、统一为「粗统计、以人工核对为准」表述；MUST NOT 保留过时的 91 列数字。登记 SHALL 只含规模与分类，MUST NOT 含任何具体技能名 / 四字符 rawcode / 数值；导出数据留玩家本机、gitignored `config.toml` 提供路径、不入库（ADR 0001 / ADR 0004 / `WC3-MELEE-RULES.md §14`）。

#### Scenario: 清单规模数字订正与归档件零改动

- **WHEN** 核对 P11 归档件 `design.md`「清单规模事实锚」登记的 91 列与 content-owner 本机导出实测 95 列
- **THEN** 后续主 spec / 文档登记 95 列或统一为粗统计口径、其余规模元数据一致；P11 归档件四件套与 `decision-memo.md` 零改动（已 `status: approved` + 指纹锁定、不追溯改写）；全仓 Grep 无「91 列」作为既成事实残留；`python tools/verify_all.py` 资产扫描通过

### Requirement: 冻结定义哈希契约表述准确

涉及冻结定义哈希契约的成文表述 SHALL 与 P5 以来 ADR 0002 既有契约一致：改任一冻结常量会经既有 `config.content_hash`（= `FrozenDefinitions::content_hash()` 冻结内容身份）传导改变 `compute_state_hash()`；定义层冻结常量 MUST NOT 被表述为「作为独立运行态字段二次混入 `compute_state_hash()`」。P11 `tasks.md` 5.2「不改运行时 `compute_state_hash()`」的歧义表述 MUST 在后续主 spec / 文档订正为上述准确口径（成文表述订正、非实现缺陷）。

#### Scenario: 表述订正与既有契约一致

- **WHEN** 核对 P11 `tasks.md` 5.2 字面与 `crates/w3-core/src/sim_match.rs:4328`（`hasher.write_u64(self.config.content_hash)`）/ `:4375`（`hasher.write_u64(self.defs.content_hash())`）/ `docs/decisions/0002-determinism.md §6` 的 `content_hash` 既有参与字段
- **THEN** 订正后的表述写明「会经既有 `config.content_hash` / `defs.content_hash()` 身份传导改变 `compute_state_hash()`；冻结定义未作为独立运行态字段二次混入」；ADR 0002 §1–§8 正文与运行时哈希字段集合零改动、P11 归档件四件套零改动；`openspec validate --all` 通过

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

### Requirement: 权威约定与 config 的版本口径与三版本号权威值一致

**本批 A1/A2 所列三处**（`CODEBUDDY.md` §5 第一条、`openspec/config.yaml:13` context 与 `:75` `rules.specs`）表达当前 `SNAPSHOT_VERSION` 的权威约定与规格上下文 SHALL 与权威定义值 **29** 一致；`CODEBUDDY.md §5` 与 `openspec/config.yaml` 的「当前 12」残留 MUST 就地订正为 29，且订正 MUST NOT bump 三版本号或改四处同步（`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `restore_snapshot` / `first_difference()`）。锚 `CODEBUDDY.md:52`、`openspec/config.yaml:13,75`、`crates/w3-core/src/snapshot.rs:288-289`；引用 ADR 0002 / ADR 0005 与 `CODEBUDDY.md §5 / §8`。

#### Scenario: 版本口径消费者与权威定义逐字一致

- **WHEN** 逐处核对 `CODEBUDDY.md:52` / `openspec/config.yaml:13,75` 的「当前 12」与 `crates/w3-core/src/snapshot.rs:288-289` / `crates/w3-net/src/packet.rs:141` 的权威定义值
- **THEN** 表达当前版本号的消费者字面 SHALL 订正为 29、`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 29/29/29 不 bump，`HEADER_LEN=25`、四处同步、`compute_defs_hash` 布局与内容身份、ADR 0005 canonical 线格式零改动；`CODEBUDDY.md §5` 其余硬门禁条文与 `openspec/config.yaml` 其它 context / rules 条文原样不动；验证 `python3 tools/scripts/check_encoding.py` 与 `openspec validate --specs` 通过。

#### Scenario: 规格规则的版本括号订正不新增权威状态

- **WHEN** 核对 `openspec/config.yaml:75` 的「新增权威状态必须声明进入状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 12）」
- **THEN** 系统 SHALL 只把括号内版本口径就地订正为 29、规则语义逐字不变；本批零新增权威运行态字段，故该 requirement MUST NOT 触发「进入状态哈希与快照」的申报（ADR 0002 §5）；golden hash 沿用 29 基线、不重取、不冒充逐字节不变也不冒充已换值。

### Requirement: 导出 schema 计数自洽与 CLI usage 完整

`docs/references/EXPORT-YAML-SCHEMA.md` SHALL 明确区分 **12 张生产必需表**（`crates/w3-export/src/export/mod.rs` 的 `REQUIRED_UNITS` 8 + `REQUIRED_MISC` 4）与 **16 条测试夹具 `REQUIRED` 口径**；`crates/w3-export/src/main.rs:336` 的 usage 文案 MUST 列出 C29 新增的 `--txt-dir`，且 MUST NOT 改 `REQUIRED_*` 生产代码、`export_tables` 契约与 `parse_args` / 冲突检查 / 导出调用路径。引用 ADR 0001 / ADR 0004 与 `CODEBUDDY.md §3 / §6`。

#### Scenario: 12 生产必需表与 16 夹具口径自洽且不改生产代码

- **WHEN** 核对 `docs/references/EXPORT-YAML-SCHEMA.md:95` 标题「12 张必需表」与 `:99-100` 表内 `Units/*.yaml` 8 张 + `Misc/*.yaml` 8 张 = 16 的不自洽表述
- **THEN** 文档 SHALL 就地给出 12 生产必需表 / 16 夹具口径的自洽表述，与 C29 critic R7「4-MPQ 产物覆盖 12 张生产必需表、16 张夹具口径未全部产出」结论登记一致；MUST NOT 改 `REQUIRED_UNITS` / `REQUIRED_MISC` 生产代码与 `export_tables` 契约、MUST NOT 新增导出数据或任何游戏资产（ADR 0001）；验证 `git ls-files` 无禁用后缀 / 导出目录、`python3 tools/scripts/verify_all.py` 的 `asset_scan()` 保持 True。

#### Scenario: usage 纯字符串补 `--txt-dir` 且不改解析路径

- **WHEN** 核对 `crates/w3-export/src/main.rs:336` 的 `Err("usage: ...")` 未列 `--txt-dir`（C29 critic R2 已登记为已知限制、交后续独立 change）
- **THEN** 系统 SHALL 就地补 1 行 `--txt-dir` usage 文案（**纯字符串**、英文错误信息口径按 `CODEBUDDY.md §3`），`:138-140,168,187,190,208` 的 `parse_args` / 冲突检查 / 导出调用路径零改动；验证 `cargo test --workspace --no-fail-fast` 与 `cargo fmt --all -- --check` 通过、`git diff -- crates/w3-export/src/main.rs` 只含该字符串。

### Requirement: 参考矩阵 checkout 路径与推导层锚可核验

`docs/references/UPSTREAM.md:15` SHALL 把五个只读参考项目的本机 checkout 路径表述刷新为可核验的真实位置，MUST 保持固定提交列一字不动；`docs/porting/**` 的 L3 推导层锚 MUST 指向 `fingerprint:` 实际所在行并保持 `check_porting_docs.py` 锚可打开性。引用 ADR 0001 与 `CODEBUDDY.md §1 / §3 / §9`。

#### Scenario: 路径刷新、固定提交列不动与漂移复核入口

- **WHEN** 实测 `C:/open_rts` 与 `/e/open_rts` 均不存在、五个项目真实 checkout 全在 `D:/gzcData/learn/projects/rust/open_rts/<name>/`，且 `docs/porting/00-索引.md:278` 写「真实 checkout 在 E 盘」亦 stale
- **THEN** 路径列 SHALL 就地刷新为 D 盘表述；推导层只就地订正 C30 段 3 行的「E 盘」→「D 盘」表述（`docs/porting/00-索引.md:278` / `docs/porting/openwar3/00-索引.md:169` / `docs/porting/reports/00-索引.md:69`）与 `decision-memo.md:65`→`:66` 的 6 处同源锚（`docs/porting/**` 中 `decision-memo.md:65` 共 9 处，其中 6 处为 C30 段同源锚、另 3 处是 archive `2026-12-26-ability-full-code-semantics/decision-memo.md:65` 不该改）；其余 61 行属历期同步段、按 `UPSTREAM.md:38` Q10 先例不追溯改写、交独立 change，**固定提交列一字不动**；本地 HEAD 漂移（`vera20k` `642df74e03` / `WarsmashModEngine` `597cf918` / `openwar3` `9eea70c3` ≠ 表内固定提交）MUST 按 `UPSTREAM.md:38` 的定性登记口径，复核入口用 `git diff --stat` / `--numstat` / `--shortstat`、不写死具体行数为已核，归 `docs-owner` 就地刷新、不动权威矩阵其它条文；固定提交 `f66d2830` 口径不变、五个参考项目仍只读不复制代码。

#### Scenario: 推导层指纹锚就地订正且结构门禁不退化

- **WHEN** 核对 `docs/porting/**` 中 C30 段的 `openspec/changes/ability-runtime-mechanism-reconciliation/decision-memo.md:65`（`:65` 为 `- status: approved`）与实际 `fingerprint:` 在 `:66`
- **THEN** 推导层锚 SHALL 就地订正为 `:66`、不改四件套 / 归档件 / §5.8.7 已订正的 C30 结论、不新增对照篇目 / 不重编号 / 不新增 mermaid 图（本批无架构 / 算法变更）；验证 `python3 tools/scripts/check_porting_docs.py` 的 `violations=0` / `Porting docs OK` 与 `python3 tools/scripts/check_encoding.py` 通过、`git diff --check -- docs/porting/` 干净。

### Requirement: 源码 / 测试注释锚与 unused import 口径

`crates/**/*.rs` 中与 C30/C31 结论不一致的注释锚、回落链口径与帧阶段号 SHALL 就地订正，两条既有 `unused import` warning MUST 删除；订正 MUST NOT 改任何代码逻辑 / 测试逻辑 / 帧序 / 阶段 11 唯一随机流提交。引用 ADR 0002 与 `CODEBUDDY.md §3 / §5`。

#### Scenario: 注释锚与帧阶段号就地订正、代码逻辑零改动

- **WHEN** 核对 `crates/w3-core/src/ability_wave_field.rs:26` 的 `world.ts:23847`（固定提交实测 `:23846-23849` 为注释、`buildingReduction` 门控在 `:23850`）与同段「逐字节回落 C14 链」历史口径，以及 `crates/w3-core/tests/ability_wave_settlement_shapes_runtime.rs:7,252` 把 `advance_gameplay_timers()` 标为「阶段 7」
- **THEN** 系统 SHALL 把前者注释锚订正为 `:23850`、回落链口径订正为 **C30 链**，后者就地订正为「阶段 8」（`crates/w3-core/src/sim_match_frame.rs:455` 为「7. 冻结本帧玩法命令并执行」、`:461` 为「8. 推进玩法运行态」）；**不动**「阶段 11 唯一随机流提交」（`:503-505`）与 `sim_match_frame.rs` 单流拓扑；`git diff` 只含注释行、中文注释口径按 `CODEBUDDY.md §3`。

#### Scenario: 两处 unused import 删除且确定性回归全绿

- **WHEN** 核对 `crates/w3-core/tests/ability_target_flags_canonical.rs:16` 的 `TargetWord` 与 `crates/w3-core/src/gameplay_tests.rs:2` 的 `crate::creep::DropSet` 两条未使用导入（critic / spec-steward residual 已登记、非失败项）
- **THEN** 系统 SHALL 删除该两行导入、不改测试逻辑，验证 `cargo test --workspace --no-fail-fast` / `cargo test -p w3-core --test determinism -- --nocapture` / `cargo fmt --all -- --check` 全绿且无新增 warning；`CODEBUDDY.md §5` 的 30 Hz 整数帧、稳定 `EntityId` 序、FNV-1a 状态哈希与 golden hash 29 基线零改动。

### Requirement: B 组不解锁边界与零权威状态门禁

本批 SHALL 如实登记不收敛项并交后续独立 change，MUST NOT 改 C20–C31 十二个 active change 四件套 / 主 `openspec/specs/` / 归档件；规格锁定与十二指纹 MUST 保持 `status: approved` 且 `recorded == current`。引用 ADR 0002 与 `CODEBUDDY.md §8 / §9 / §10`。

#### Scenario: 21 处锚漂移与历史残留如实登记交独立 change

- **WHEN** 核对 `critic` 结论首项的 **21 处锚漂移**（C30/C31 四件套仍引 06 篇 `:686-718` / §7 `:1197`，实际 `#### 5.8.7` 在 `:694`、`## 7.` 在 `:1391`）与 `docs/roadmap/1.0-gameplay-milestones.md` §8 / `docs/decisions/0002-determinism.md` 复核记录最新停在 C28
- **THEN** 系统 SHALL 登记为需同源就地刷新的独立 change（改四件套会触发指纹失配与规格解锁、按 `CODEBUDDY.md §8` 需重走规格门 + 人拍板），MUST NOT 静默改四件套、不写成已收敛；里程碑 §8 与 ADR 0002 复核记录不追加；归档历史快照残留（`ConcordRTS` 等）、`R1.2.2` 非正式编号、`docs/porting/**` 中「9 条 residual」与 R9 已消解的计数精度、`critic` 同源 10 行口径、Warsmash 本地 HEAD 短哈希 stale（`UPSTREAM.md:38` 的 `74c12571`）按既有登记交独立 change / 回人拍板、不追溯改归档件、不改权威规则条文。

#### Scenario: 十二指纹不解锁、成文期 pending 如实报告

- **WHEN** 核对 `python3 tools/scripts/verify_all.py` 的 `spec_gate_check()` 与 `python3 tools/scripts/verify_all.py --fingerprint <change>` 输出
- **THEN** C20–C31 十二个 active change 的 `status=approved` 且 `recorded == current` 指纹 `match=True`、主 `openspec/specs/` 与 `openspec/changes/archive/` 零变化；本 change 成文期 `status: pending` SHALL 由 `spec_gate_check()` 如实报告 `invalid spec gate status`、不冒充已通过，指纹为 `python3 tools/scripts/verify_all.py --fingerprint convention-anchor-residual-reconciliation` 实算 64 位 sha256、回填 `decision-memo.md`「## 规格门」`fingerprint:` 与 C5 锚。

### Requirement: 门禁验收与诚实边界

本批所有订正 SHALL 通过 VM 侧全量门禁验收，MUST 保持零新增权威状态 / 零版本 bump / 零资产 / 零新增依赖；真窗口人工验收 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 MUST 归人工或 VM、AI 不代签。引用 ADR 0001 / ADR 0002 / ADR 0004 / ADR 0005 与 `CODEBUDDY.md §2 / §3 / §5 / §9 / §10`。

#### Scenario: 全量门禁逐项如实登记且确定性契约零改动

- **WHEN** 收尾跑 `cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism -- --nocapture`、`cargo fmt --all -- --check`、`python3 tools/scripts/check_encoding.py`、`check_source_conventions.py`、`check_code_budget.py`、`check_porting_docs.py`、`check_commit_messages.py`、`openspec validate convention-anchor-residual-reconciliation --strict`、`openspec validate --specs`、`python3 tools/scripts/verify_all.py`、`python3 tools/scripts/verify_all.py --fingerprint convention-anchor-residual-reconciliation`
- **THEN** 逐项如实登记结果（C32 成文期 `pending` 使 `verify_all.py` 的 `spec_gate_check()` 如实报 `invalid spec gate status`，不算回归失败），三版本号 29/29/29、四处同步、`compute_defs_hash` 布局与内容身份、ADR 0005 canonical、`sim_match_frame.rs` 单流拓扑、码表与计数、`w3-core` 分层依赖、golden hash 29 基线全部零改动；工具脚本仍跨平台 Python / Node、不写 `.ps1` / `.sh` / `.bat` / `.cmd`。

#### Scenario: HEAD 口径差与人工验收不代签

- **WHEN** 核对 VM 副本 `.git` HEAD `e8d623d` 与宿主机 HEAD `52871f3`（已推送、干净）的口径差，以及真窗口人工验收 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对状态
- **THEN** 系统 SHALL 如实登记证据锚以宿主机 HEAD 为准、不冒充 VM 已提交或两种执行位置都验证过；真窗口人工验收 / CI 双平台 / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、AI 不代签，VM 单平台结构门禁通过不冒充 CI 双平台或跨平台确定性达成；验证 `python3 tools/scripts/check_encoding.py` 与 `git diff --check -- openspec/changes/convention-anchor-residual-reconciliation/` 干净。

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

### Requirement: 反向验证替代证据、成文期 pending 与 VM / 宿主机诚实边界

本批零新增 / 零修改涉及 `w3-core` 权威状态 / 帧序 / 命令排序 / 状态哈希 / 快照的回归测试，`CODEBUDDY.md §5` 反向验证前提未触发、无法构造缺陷态，SHALL 在 `design.md` 登记理由与替代证据（形态①反例元断言优先 + 既有专项回归集合 + `cargo test -p w3-core --test determinism` 重跑 + 只读专项 + VM 全量验收）、MUST NOT 以「全绿」冒充反向验证；成文期规格门 `status: pending` SHALL 由 `spec_gate_check()` 如实报告、不冒充已通过。引用 ADR 0002 与 `CODEBUDDY.md §2 / §3 / §5 / §8 / §9 / §10`。

#### Scenario: 替代证据登记、指纹实算回填与规格门交接

- **WHEN** 成文期跑 `python tools/scripts/verify_all.py --fingerprint ability-fixture-chain-naming-reconciliation`
- **THEN** 实算 64 位 sha256 SHALL 回填 `decision-memo.md`「## 规格门」`fingerprint:`（memo 不进四件套指纹集合、回填不解锁）；`decision_memo_check()` 校验承重约束 / 拍板决策 / 待确认项三小节非空、`rule_doc_sync_check()` 对非玩法 change 豁免口径与「## 移植文档同步」省略声明一致；`status: approved` + `approved_by` + `date` SHALL 待 `critic` 规格门复核与用户拍板后回填，不拿沉默当授权；验证 `openspec validate ability-fixture-chain-naming-reconciliation --strict` 通过 + 「## 验证记录」成文期不预填执行结论

#### Scenario: 口径差与人工验收不代签

- **WHEN** 核宿主机 HEAD `2f0c319`（已推送、干净）与 VM 副本的口径差，以及真窗口人工验收 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对状态
- **THEN** 系统 SHALL 如实登记证据锚以宿主机 HEAD 为准、不冒充 VM 已提交或两种执行位置都验证过；开发 / 编译 / 测试 / 门禁在 Debian13 VM、改动回传宿主机做 git 提交、`git push` 及任何远端同步仅人工；真窗口人工验收 / CI 双平台 / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、AI 不代签，VM 单平台结构门禁通过不冒充 CI 双平台或跨平台确定性达成；`[待核]` 只留数值真值需本机导出表 / 原版客户端核对与真窗口人工验收 / CI 双平台两类并写清「谁、用什么、怎么消」
