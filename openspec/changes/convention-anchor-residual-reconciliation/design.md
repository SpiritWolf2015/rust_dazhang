# Design

## Context

见 `proposal.md` 的 Why / What Changes（D1–D5）与 `specs/doc-version-reconciliation/spec.md` 的 6 条 ADDED requirement / 12 个 `#### Scenario:`，本节只记方案所需现状与约束。宿主机 HEAD `52871f3`（已推送、工作区干净），12 个 active change（C20–C31）全 ✓ Complete 且 `status: approved`，三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION`（`crates/w3-core/src/snapshot.rs:288-289`）/`PROTOCOL_VERSION`（`crates/w3-net/src/packet.rs:141`）均 **29**，C31 指纹 `ffca3942191b527da9b3f259819853f43b1d555dbab394466bb9e56219262c3c` 锁定；VM 副本 `.git` HEAD 仍 `e8d623d`、工作区改动未提交，证据锚以宿主机 HEAD 为准、不冒充 VM 已提交或两种执行位置都验证过。本批是**纯文档 / 工具 / 注释 / 推导层锚的口径订正批次**，不改玩法实现、零新增权威运行态字段、三版本号仍 29 不 bump、golden hash 沿用 29 基线、ADR 0005 canonical 线格式零改动。写本文件**之前**不委派 `reference-researcher` / 三个 `*-archaeologist` / `port-doc-syncer`，依据见「## 参考项目对照」的显式省略声明；决策纪要在 `proposal` 阶段同步产出 `decision-memo.md`，成文期 `status: pending` 由 `python3 tools/scripts/verify_all.py --fingerprint convention-anchor-residual-reconciliation` 实算指纹回填。

## Goals / Non-Goals

**Goals:** 把 C29–C31 累积登记、能就地自查的 10 条口径 / 锚 / 计数 residual 一次性收口为可核验表述；把会触发规格解锁或需人工验收的 B 组项如实登记、交后续独立 change；保持 C20–C31 十二指纹、主 `openspec/specs/`、归档件与确定性契约零改动；通过 VM 侧全量结构门禁。

**Non-Goals:** 不解锁规格门、不重走人拍板、不静默改 C20–C31 四件套；不改 `docs/references/WC3-MELEE-RULES.md` 的条文 / 实现状态 / 覆盖对照 / §15 变更记录（非玩法 change）；不追加 `docs/roadmap/1.0-gameplay-milestones.md` §8 与 `docs/decisions/0002-determinism.md` 复核记录；不追溯改归档历史快照、不新增权威状态、不 bump 三版本号、不重取 golden hash、不引入资产 / 依赖 / 平台专属脚本、不新增 `docs/porting/**` 九段篇目或 mermaid 图；不代签真窗口人工验收 / CI 双平台 / 双平台 golden hash 逐字节比对（`CODEBUDDY.md §9 / §10`）。

## Decisions

### D1 版本口径残留只在权威约定与 config 就地订正为 29

把 `CODEBUDDY.md:52`、`openspec/config.yaml:13,75` 的「当前 12」就地订正为 **29**，与 `crates/w3-core/src/snapshot.rs:288-289` / `crates/w3-net/src/packet.rs:141` 权威值一致；`CODEBUDDY.md §5` 其余硬门禁条文、`openspec/config.yaml` 的 context / rules 其它条文原样不动（A1 / A2）。`:75` 的括号版本口径订正不改变「新增权威状态必须声明进入状态哈希与由 `SNAPSHOT_VERSION` 定义的快照」的规则语义，本批零新增权威状态故不触发申报。相关 ADR：0002（确定性硬门禁与四处同步）、0005（canonical 线格式）；`CODEBUDDY.md §5 / §8`。

- **Alternatives considered**：① 把三版本号 bump 29→30 让「当前 12」变成历史值、或同步改 `compute_state_hash` / 快照 / `restore_snapshot` / `first_difference()` 四处来「顺便对齐」→ 否，纯文档口径订正不需新增权威字段，违反 ADR 0002 §5 与拍板「三版本号仍 29 不 bump、golden hash 沿用 29 基线」；② 连 `openspec/config.yaml` 的 context 资产路径 `C:/open_rts/godot_warcraft3/assets` 一并改写 / 精简 context → 否，超出 A 组 10 条可就地订正项、会改权威规则条文、与 D3 的 `docs-owner` 就地刷新职责混线；③ 改 `openspec/config.yaml` 的 `rules.specs` / `rules.design` 规则措辞来「统一口径」→ 否，`CODEBUDDY.md §8` 规格锁定与 `critic` 复核口径不变、只订正括号内版本号；④ 把「当前 12」留作 `[待核]` 挂起 → 否，`CODEBUDDY.md §3` 能自查先自查，实值已由 `snapshot.rs:288-289` 实测。
- **ADR 0002 / 跨平台确定性影响**：零新增权威状态、三版本号 29/29/29 不 bump、四处同步 / `compute_defs_hash` 布局与内容身份 / `HEADER_LEN=25` / ADR 0005 canonical 线格式 / golden hash 29 基线零改动，30 Hz 整数帧、稳定 `EntityId` 序、命令 `ExecuteFrame → PlayerId → Sequence → Arrival` 排序、FNV-1a 显式字节编码不变；对跨平台确定性**无影响**、不声称达成（ADR 0002 复核记录口径：Windows 与 Debian 12 x86_64 已验证、macOS / ARM64 / 其它 rustc 仍待验证）。对照 `openspec/config.yaml` context 的架构设计原则：只改权威摘要的版本口径表述，不动唯一状态所有者 / `w3-core` 不反向依赖上层与冻结输入边界 / 显式失败不静默降级等硬红线，故确定性契约与分层依赖**零影响**。VM 单平台结构门禁通过不冒充 CI 双平台 `verify_all.py` 或双平台 golden hash 逐字节比对通过。

### D2 导出 schema 计数自洽与 usage 文案只改表述 / 纯字符串

`docs/references/EXPORT-YAML-SCHEMA.md:95,99-100` 就地订正为明确区分 **12 张生产必需表**（`crates/w3-export/src/export/mod.rs` 的 `REQUIRED_UNITS` 8 + `REQUIRED_MISC` 4）与 **16 条测试夹具 `REQUIRED` 口径**的自洽表述，与 C29 critic 的「4-MPQ 产物覆盖 12 张生产必需表、16 张夹具口径未全部产出」结论登记一致；`crates/w3-export/src/main.rs:336` 的 `Err("usage: ...")` 就地补 1 行 `--txt-dir`（**纯字符串**），不改 `parse_args` / 冲突检查 / 导出调用路径（`:138-140,168,187,190,208`）（A3 / A5 / A10）。相关 ADR：0001（零资产只排除暴雪资产文件）、0004（数值真值运行时读本机合法导出表、不冻结）；`CODEBUDDY.md §3 / §6`。

- **Alternatives considered**：① 把标题「12 张必需表」改成「16 张必需表」→ 否，生产代码 `REQUIRED_UNITS` 8 + `REQUIRED_MISC` 4 = 12 才是生产必需表，16 属测试夹具全量口径，改标题会把夹具口径冒充生产契约；② 改 `REQUIRED_UNITS` / `REQUIRED_MISC` / `REQUIRED` 或 `export_tables` 契约让数字对齐 → 否，超出「不改 `crates/**/*.rs` 的逻辑」边界、会改导出契约并可能影响 `compute_defs_hash` 内容身份（ADR 0002）；③ 把 `--txt-dir` 补进 `parse_args` 的冲突检查 / 新增子命令 → 否，C29 critic 已登记为 usage 文案已知限制、leader 拍板不改代码、交后续独立 change 就地补 1 行；④ 顺手追加一张「口径订正表」或新增导出数据 / 资产验证文件 → 否，ADR 0001 零资产红线、不新增导出数据。
- **ADR 0002 / 跨平台确定性影响**：只改文档表述与英文 `usage` 字符串，零新增权威状态 / 零版本 bump / 四处同步 / `compute_defs_hash` 布局与内容身份零改动；`w3-content` 原始 `f64` 坐标仍是冻结输入、不进快照与哈希（ADR 0004），`w3-core` MUST NOT 依赖 `w3-content` / 上层；对跨平台确定性**无影响**、不声称达成。架构原则对照：SRP（schema 文档只承载口径表述、CLI 只承载 usage 文案）、显式失败不静默降级（usage 完整但不改参数判定）均不放宽，确定性契约与分层依赖**零影响**。

### D3 参考矩阵路径与推导层锚就地刷新、固定提交列一字不动

`docs/references/UPSTREAM.md:15` 五个项目路径由 `C:/open_rts/<name>` 就地刷新为真实 checkout `D:/gzcData/learn/projects/rust/open_rts/<name>/`，C30 段 3 行（`docs/porting/00-索引.md:278` / `docs/porting/openwar3/00-索引.md:169` / `docs/porting/reports/00-索引.md:69`）的「真实 checkout 在 E 盘」订正为 D 盘、其余 61 行历期同步段不追溯改写；**固定提交列一字不动**，本地 HEAD 漂移按 `UPSTREAM.md:38` 的定性登记口径，复核入口用 `git diff --stat` / `--numstat` / `--shortstat`、不写死具体行数为已核，归 `docs-owner` 就地刷新、不动权威矩阵其它条文。`docs/porting/**` 中 C30 段的 `openspec/changes/ability-runtime-mechanism-reconciliation/decision-memo.md:65` 就地订正为 `:66`（`:65` 为 `- status: approved`、`fingerprint:` 在 `:66`），只动 L3 推导层锚（A4 / A9）。相关 ADR：0001（只读参考不复制代码）；`CODEBUDDY.md §1 / §3 / §9`、`docs/INDEX.md` 的 L3 推导层等级。

- **Alternatives considered**：① 连固定提交列一起刷新为本地 HEAD（`vera20k` `642df74e03` / `WarsmashModEngine` `597cf918` / `openwar3` `9eea70c3`）→ 否，固定提交只用于定位参考、矩阵 T1–T7 全部锚指向固定提交 `f66d2830`，改动会打乱既有已核锚与考古对照结论；② 把本地 HEAD 漂移的具体 `git diff --stat` 行数写成 `[已核]` → 否，`UPSTREAM.md:38` 只写定性结论 + 复核入口、`CODEBUDDY.md §3` 不把可漂移行号冻结为已核；③ 改 C30/C31 四件套里的锚或重开考古对照报告 → 否，会触发指纹失配与规格解锁、按 `CODEBUDDY.md §8` 需重走规格门 + 人拍板，与本批「口径订正不解锁」冲突；④ 为 `docs/porting/**` 新增一篇九段结构对照篇目或补 mermaid 图 → 否，本批无架构 / 算法变更、`CODEBUDDY.md §9` mermaid MUST 不触发、`docs/porting/00-索引.md` 就地更新 / 编号不重排约定。
- **ADR 0002 / 跨平台确定性影响**：`docs/references/UPSTREAM.md` 与 `docs/porting/**` 属文档层，零新增权威状态 / 零版本 bump / 四处同步 / 快照 / 状态哈希零改动；推导层结论不覆盖 `CODEBUDDY.md` / `WC3-MELEE-RULES.md` / ADR / `openspec/specs`，对跨平台确定性**无影响**、不声称达成。架构原则对照：只读参考不复制代码（ADR 0001）、`WarsmashModEngine`（AGPLv3）仅借鉴语义、`openwar3`（MIT）不作 WC3 玩法 / 格式 / 数值 / 规则事实源，硬红线不放宽；`check_porting_docs.py` 锚可打开性须保持 `violations=0`。

### D4 源码 / 测试注释锚与 unused import 只改注释与导入行

`crates/w3-core/src/ability_wave_field.rs:26` 文件头注释 `world.ts:23847` → `:23850`（固定提交实测 `:23846-23849` 为注释、`buildingReduction` 门控在 `:23850`，C31 规格门已把四件套锚订正为 `:23850`）、「逐字节回落 C14 链」→ **C30 链**；删除 `crates/w3-core/tests/ability_target_flags_canonical.rs:16` 的 `TargetWord` 与 `crates/w3-core/src/gameplay_tests.rs:2` 的 `crate::creep::DropSet` 两条未使用导入；`crates/w3-core/tests/ability_wave_settlement_shapes_runtime.rs:7,252` 的「阶段 7」→「阶段 8」（`crates/w3-core/src/sim_match_frame.rs:455` / `:461`），不动「阶段 11 唯一随机流提交」（`:503-505`）（A6 / A7 / A8）。相关 ADR：0002（单流拓扑与确定性硬门禁）；`CODEBUDDY.md §3 / §5`。

- **Alternatives considered**：① 顺手把 C30 链的回落实现或 `buildingReduction` 门控代码改成与新注释「一致」→ 否，不改 `crates/**/*.rs` 的逻辑，注释只追认既有 C30/C31 结论；② 把「阶段 8」连带「阶段 11 唯一随机流提交」一起重编号 / 改 `step()` 阶段顺序 → 否，ADR 0002 §4 单流与 30 Hz 整数帧冻结、阶段 11 与 `:503-505` 一致、不动帧序；③ 用 `#[allow(unused_imports)]` 压掉两条 warning 而非删除导入 → 否，critic / spec-steward residual 登记的是「就地删除未使用导入」、`CODEBUDDY.md §3` 不放宽约定、不新增属性；④ 把注释改成英文或删除注释以规避锚漂移 → 否，`CODEBUDDY.md §3` 源码注释一律中文、锚按 `CODEBUDDY.md §3` 能自查先自查后给可核验锚。
- **ADR 0002 / 跨平台确定性影响**：注释与导入行不进权威状态 / 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()`；帧阶段号订正只追认 `sim_match_frame.rs` 既有注释、不改 `step()` 阶段顺序 / 单流 LCG（8g 唯一主 LCG 后继、阶段 11 恰好一次消费）/ 稳定命令排序 / FNV-1a 显式字节编码；对跨平台确定性**无影响**、不声称达成。架构原则对照：CARPs / 唯一状态所有者 / `w3-core` 不反向依赖上层不放宽，确定性契约与分层依赖**零影响**；`cargo test --workspace --no-fail-fast` / `cargo test -p w3-core --test determinism -- --nocapture` / `cargo fmt --all -- --check` 须保持全绿（含 `tests/determinism.rs` 重跑）。

### D5 B 组不解锁边界、门禁验收与诚实边界

如实登记不收敛项并交后续独立 change：21 处锚漂移（06 篇 `:686-718` / §7 `:1197` vs 实际 `#### 5.8.7` 在 `:694`、`## 7.` 在 `:1391`）、里程碑 §8 与 ADR 0002 复核记录不追加、归档历史快照残留 / 非正式编号 / 计数精度 / 同源 10 行口径 / Warsmash 短哈希 stale 按既有登记；收尾按 `tasks.md` 跑全量门禁，核 C20–C31 十二指纹 `status: approved` 且 `recorded == current`、主 specs 与归档件零变化；真窗口人工验收 / CI 双平台 / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」（B 组）。相关 ADR：0002 / 0005；`CODEBUDDY.md §8 / §9 / §10`。

- **Alternatives considered**：① 在本批把 21 处锚漂移一并就地刷新 C30/C31 四件套 → 否，指纹失配即规格解锁、按 `CODEBUDDY.md §8` 需同步回查其余三份并重走规格门 + 人拍板，与「口径订正不解锁」直接冲突；② 把 `status: pending` 写成 `approved` 或写 `## 省略说明` 豁免规格门让 `verify_all.py` 全绿 → 否，不拿沉默当授权、`spec_gate_check()` 成文期如实报 `invalid spec gate status`、不冒充已通过；③ 用 VM 单平台结构门禁通过代签 CI 双平台 / 双平台 golden hash 逐字节比对 → 否，`CODEBUDDY.md §9 / §10` 人工独占、AI 不代签；④ 把 B 组项写成「已收敛 / 已消解」以缩短 residual 台账 → 否，不静默改权威文档、不追溯改归档件、不冒充已收敛。
- **ADR 0002 / 跨平台确定性影响**：纯登记与门禁执行、零新增权威状态 / 零版本 bump / 四处同步 / ADR 0005 canonical / `sim_match_frame.rs` 单流拓扑 / 码表与计数 / `w3-core` 分层依赖 / golden hash 29 基线零改动；`decision-memo.md` 不进四件套指纹集合（`tools/scripts/verify_all.py:175-195`），回填 `fingerprint:` 不触发规格解锁；对跨平台确定性**无影响**、不声称达成。架构原则对照：正确性 / 确定性优先、显式失败不静默降级（pending 如实报错）不放宽；`python3 tools/scripts/verify_all.py --fingerprint convention-anchor-residual-reconciliation` 实算 64 位 sha256 回填 `decision-memo.md`「## 规格门」与 C5 锚。

## 参考项目对照

**显式声明省略实质调研**：本批是纯文档 / 工具 / 注释 / 推导层锚订正，**不命中** `docs/references/UPSTREAM.md`「按任务类型的强制参考矩阵」T1–T7 任一主题——不改确定性内核 / 移动寻路 / WC3 数据格式 / 玩法语义 / 场景 HUD / 网络传输 / 运行时数据读取与联机回放工程实践的**实现**，只刷新本机 checkout 路径表述、计数口径与推导层锚；故按 `CODEBUDDY.md §9` 省略 `reference-researcher` 的「参考对照报告」、三个 `*-archaeologist` 的「考古对照报告」与 `port-doc-syncer` 的九段结构同步（不新增对照篇目 / 不重编号 / 不新增 mermaid 图），本小节只说明省略依据，**不臆造 R/K 编号结论**、不堆免责套话。五个参考项目仍只读、不复制代码、不引依赖 / 子模块；`WarsmashModEngine`（AGPLv3，`UPSTREAM.md:14,101`）仅借鉴语义、禁止复制代码、未触发 ADR 0001 复核点；`openwar3`（MIT，`UPSTREAM.md:104,106`）其 README / docs 实测与自述结论 MUST NOT 冒充本项目已验证事实或 WC3 玩法 / 格式 / 数值 / 规则事实（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）；固定提交 `f66d2830` 口径不变（`UPSTREAM.md:15`）、本地 HEAD 漂移按 `UPSTREAM.md:38` 只写定性结论 + 复核入口。承重约束若涉参考项目，锚一律指向 `UPSTREAM.md` 矩阵条目或参考项目内可核验路径（`decision-memo.md` C3 / C7），不引用仓库外本机证据目录绝对路径（`UPSTREAM.md` 本地路径列按 A4 就地刷新）。参考结论无「缺口」需回人拍板（本批不产生新参考结论）；既有 `UPSTREAM.md:114` 参考缺口按既有登记保留、不臆造。

## Risks / Trade-offs

- **[Risk] 改四件套触发规格解锁** → D5 与 B 组明确不收敛 21 处锚漂移；C20–C31 十二个 active change 四件套、主 `openspec/specs/`、归档件零改动，指纹 `recorded == current` 由 `verify_all.py` 的 `spec_gate_check()` 机械校验；memo 不在指纹集合内，回填 `fingerprint:` 不解锁。
- **[Risk] 文档 / 注释订正被误读为玩法或确定性实现变更** → 本批非玩法 change、不引用业务规则编号、不改 `crates/**/*.rs` 的逻辑；三版本号 29/29/29、四处同步、`compute_defs_hash`、ADR 0005 canonical、单流拓扑、码表与计数、分层依赖、golden hash 29 基线全部零改动，靠 `git diff` 与全量门禁复核。
- **[Risk] 路径 / 锚刷新后既有已核锚失配** → 固定提交列一字不动、只刷新本机 checkout 表述与推导层 `:65` → `:66`；`python3 tools/scripts/check_porting_docs.py` 保持 `violations=0` / `Porting docs OK`，锚可打开性由脚本复核。
- **[Risk] VM 单平台门禁被误读为 CI 双平台 / 跨平台确定性达成** → 真窗口人工验收 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不代签；ADR 0002 复核记录口径不升级，不冒充 macOS / ARM64 / 其它 rustc 已验证。
- **[Trade-off] 成文期 `status: pending` 使 `verify_all.py` 的 `spec_gate_check()` 如实报 `invalid spec gate status`** → 这是规格门未批准的诚实信号、不算回归失败；由 `critic` 规格门复核与用户拍板后回填 `status: approved` + `approved_by` + `date`，不拿沉默当授权。
- **[Trade-off] VM HEAD `e8d623d` 与宿主机 HEAD `52871f3` 口径差** → 证据锚以宿主机 HEAD 为准，不冒充 VM 已提交或两种执行位置都验证过；不执行 git 提交 / 远端同步、不回传宿主机。

## Migration Plan

无数据迁移、无版本迁移：本批只改表述 / 注释 / 导入行，三版本号 29/29/29 不 bump、旧版本拒绝策略与 ADR 0005 canonical 线格式零改动；`decision-memo.md`「## 移植文档同步」只登记第 4/9 条推导层锚就地订正、不新增九段篇目。

## Open Questions

- 21 处锚漂移与其余 B 组 residual 由哪个独立 change 承接 / 是否需重走规格门 + 人拍板 → 按 `CODEBUDDY.md §8` 交后续独立 change、回人拍板，本批不臆造。
- 真窗口人工验收 / CI 双平台 / 双平台 golden hash 逐字节比对结论 → 待人工 / 待 VM，按 `CODEBUDDY.md §10` 人工独占，本批不代签。
