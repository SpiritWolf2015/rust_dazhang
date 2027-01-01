# 决策纪要 — ai-computer-full-completion-milestone（伞 change 总纲）

## 拍板决策

- **P1 用户 2027-01-01 明确拍板完整实现三档电脑 AI 并采用伞 change 方法**（锚：本会话用户消息「按照之前按openwar3源码设计用rust重写完整实现技能的同样方法完整实现AI电脑玩家也就是war3里的简单、中等、令人发狂的电脑的AI功能，还是新建一个总change，然后多次提交、多个子change，中途不要停下来一直做完总change归档为止」；`CODEBUDDY.md §8 / §9`）：本 change 定位为**子 change 总纲 / 伞 change**，只定义剩余功能分解、十类子 change 序列、每批验收判据、归档条件与进度跟踪口径；由子 change 逐个实施、最后归档总 change。目标是把简单 / 中等 / 令人发狂三档电脑玩家 AI 按 `openwar3` 固定提交 `f66d2830` 的源码设计用 Rust 重写完整实现。1.0 范围 `S1` 与 ADR 0003 第一次 / 第七次修订为直接范围依据。**被否备选**：① 把三档 AI 塞进一个实施型 change → 否，代码预算 / 规格锁定 / 逐批验收不允许且用户明确要伞 change；② 只写一条回归就 Complete → 否，用户此前已明确纠正过该定位；③ 提前归档总 change → 否，与「一直做完总 change 归档为止」不符；④ AI 代签人工验收 → 否，`CODEBUDDY.md §10` 人工独占。
- **P2 子 change 划分与实施口径**（锚：本 change `proposal.md`「## What Changes」、`design.md` D2 与「## 参考项目对照」K1–K12；`docs/roadmap/1.0-gameplay-milestones.md` §1 / §4；`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」）：按 `openwar3/src/ai/` 子系统、`docs/melee-ai.md` / `docs/computer-plus.md` 与 1.0 AI 要求正交划分十类子模块，每类独立 change 走四件套 / 规格门 / Rust 实现 / CPU 回归 + 形态①反向验证 / 三类文档同步结论并归档；总纲 `tasks.md` 逐项跟踪，不以总 change 自身回归冒充子模块完成。
- **P3 确定性口径沿用已拍板结论**（锚：`WC3-MELEE-RULES.md` §0.3 T5 / `R12.7`、`:61` 2026-12-06 拍板记录，`openspec/specs/ai-player-lockstep/spec.md:7-20`，`openspec/changes/archive/2026-12-06-p25-lan-seat-ownership/decision-memo.md:22,34` 规格门 P3 / Q1）：AI 决策在 `w3-core` 既有 `run_ai` 各端确定性重算、MUST NOT 作为独立命令注入联机 `CommandBatch`、MUST NOT 新增第二套 AI 决策源；`openwar3` 的 authority-side 命令下发口径只借「同一校验门、无旁路」、不借「注入」。
- **P4 三档差异分层承接**（锚：`openwar3/docs/melee-ai.md:221-266`、`openwar3/src/ai/aiPlayer.ts:723-727`、固定提交 `f66d2830`；本 change `design.md` K2 / K3 / K4 / K10）：Easy 全在脚本守卫（`!= MELEE_NEWBIE` 的升级 / 塔 / 二三级生产 / 第二英雄 / 波次延迟 / 扩张耐心）、Insane 全在引擎特权（`bypassFog` 与 DEPOSIT 端双倍采集收益）、Normal 是两者皆无；据此把脚本侧差异放子 change 3–5、引擎侧特权放子 change 7，不混成单一难度滑块。用户本轮明确要求实现「令人发狂」档，故两项引擎特权纳入实现范围，但倍率 `[待核]` 按 ADR 0004 运行时注入、不冻结进编译期玩法常量。

## 承重约束

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 用户本轮指令为明确拍板记载、不拿沉默当授权 | 本会话 2027-01-01 用户消息；`CODEBUDDY.md §8 / §9` |
| C2 | 总纲只编排、不写 Rust / 不改主 specs 正文；具体实现型 requirements 由子 change delta 提供 | 本 change 四件套；`openspec/config.yaml` 的 `rules.specs` |
| C3 | 十类子 change 按 `openwar3` 固定提交 `f66d2830` 的可核验锚与本项目 Rust 落点正交划分 | 本 change `design.md`「## 参考项目对照」K1–K12（含 K12 经典四族主参考锚集） |
| C4 | 参考优先级 `openwar3` 高于 `W3AndroidEngine`，业务规则唯一权威仍是 `WC3-MELEE-RULES.md` | `docs/references/UPSTREAM.md`「参考优先级」小节、矩阵 T4 / T7；本 change `design.md`「## 参考项目对照」 |
| C5 | 全部子 change 归档 + 总纲 tasks 全勾 + 验收线达标 + 人工清单由人工 / VM 给结论后才归档总 change | `CODEBUDDY.md §9 / §10`；本 change `specs/ai-player-lockstep/spec.md` 归档条件 Scenario |
| C6 | 各子 change 新增权威状态字段 MUST 按 `CODEBUDDY.md §5` 四处同步并 bump 三版本号；总纲不触碰 ADR 0002 契约 | `CODEBUDDY.md §5`；[ADR 0002](../decisions/0002-determinism.md)；`crates/w3-core/src/gameplay.rs:1800-1832`、`crates/w3-core/src/snapshot.rs:288` |
| C7 | 真窗口人工验收 / CI 双平台 / 双平台 golden hash 比对一律「待人工 / 待 VM」，CPU 回归不得冒充「规则已完整实现 / 已人工验收」 | `CODEBUDDY.md §3 / §10`；`docs/references/WC3-MELEE-RULES.md` §13.7 |
| C8 | 难度须为各端重算可读输入；形态在「冻结定义只读分派」与「权威字段四处同步 + bump」间由子 change 2 规格门拍板；浮点秒 / 分数错峰一律换算整数帧 | 本 change `design.md` D3 / K11；`openwar3/src/ai/index.ts:25-56,167-173`、`openwar3/src/ai/casting.ts:45`；ADR 0002 / 0004 |
| C9 | `INSANE` 特权只作知识门与 DEPOSIT 端收益，不改写迷雾权威态 / 矿点枯竭时程；迷雾是按玩家视角分槽的权威状态、进哈希 / 快照 / `first_difference()` / 恢复，`bypassFog` 只作基于权威分槽的只读知识门 | `openwar3/docs/melee-ai.md:246-263`；`openwar3/src/sim/world.ts:5376-5386,29876-29879`；`WC3-MELEE-RULES.md:59` T3 / `:231` R10.5；`openspec/specs/authoritative-fog-of-war/spec.md` |
| C10 | Computer+ 是原创增强 AI、不是经典三档复刻，其 profile 数值不得冒充经典 WC3 事实；只读参考不复制代码、不引入依赖 / 子模块 | `openwar3/docs/melee-ai.md:6-9`；`openwar3/src/ai/plus/index.ts:62-75`；ADR 0001；`docs/references/UPSTREAM.md:33,46,88,127` |

## 被否方向台账

- **R1 权威侧计算 AI、命令注入 lockstep 帧流、其余端重放**：否，`WC3-MELEE-RULES.md` §0.3 T5 已拍板「各端重算 + 同步规则」，`R12.7` 历史文字已明确登记为相悖记录。
- **R2 照搬 `openwar3` 的 authority-side 单端决策 + `RtsController.execute` 命令下发**：否，与 R1 同理；只借「同一校验门、无旁路」。
- **R3 引入 `openwar3` 私有 Park–Miller 随机流或浮点秒 dt / 分数错峰**：否，各端重算下新增随机流须进哈希 / 快照，且 ADR 0002 要求整数帧与稳定排序。
- **R4 用 `Computer+ PlusProfile` 数值冒充经典三档真值**：否，Computer+ 是原创增强 AI；数值一律 ADR 0004 运行时读本机导出表。
- **R5 把 `crates/w3-client/src/melee/ai.rs` 的帧冻结外部脚本恢复成联机 AI 命令源**：否，该夹具显式 `SetAi{enabled:false}` 关闭内核 `run_ai`，恢复即产生第二套决策源。
- **R6 把迷雾当表现层只读派生、另立第二套网格或旁路写权威态**：否，`WC3-MELEE-RULES.md:59` T3 已 supersede 旧句，迷雾为 `w3-core` 权威分槽（规格门 critic B2 修订）。

## 待确认项

- **【待确认】数值真值 `[待核]`**：`INSANE_HARVEST_FACTOR=2`、newbie 首波 240 秒 / 波间隔 60 秒、扩张需见 3 次、40 处 `!= MELEE_NEWBIE` 守卫对应的建造 / 升级阈值，openwar3 自述即「来自社区 / 安装外」；由 `content-owner` + 人工以本机合法导出表核对后运行时注入、不冻结进编译期常量（ADR 0004），AI 不代签。
- **【待确认】引擎特权具体口径**：`bypassFog` 在「迷雾为 `w3-core` 权威分槽」下的只读知识门如何表达、DEPOSIT 端倍率如何与本项目维护费 / 税收口径衔接，由子 change 7 的规格门按 `WC3-MELEE-RULES.md` 复核，不静默放宽；两项特权纳入实现范围已由 P4 / 用户本轮指令拍板，不作为待确认项。
- **【待确认】难度字段形态**：见 C8 / `design.md` D3，由子 change 2 规格门拍板；若选新增 `AiState.difficulty` 则 `SNAPSHOT_VERSION` 29→30 全套、`crates/w3-core/src/sim_match_tests.rs:339` 断言与反向验证改坏验红不可省。
- **【已裁决登记，非待确认】AI 命令注入 lockstep 架构口径**：`openwar3-archaeologist` 考古报告结论 36 依 `WC3-MELEE-RULES.md:32` 的 §0.3 T5 历史文字标 `[待核]`，并指出 `openwar3` 的 host 权威侧单实例决策 + Command + snapshot 与本项目是两套契约。按 `WC3-MELEE-RULES.md:61` 的 2026-12-06 拍板记录与 §14 第 2 条就地登记：该口径**已裁决**为「各端 `run_ai` 重算 + 同步规则」，AI 决策 MUST NOT 作为独立命令注入联机 `CommandBatch`；openwar3 的权威侧 Command 结构只作对照、不冒充本项目架构（见 P3 / R1 / R2）。考古报告结论 37 的「迷雾口径演进」按 `R10.5` / §0.3 T3 现行口径就地裁决（见 C9 / R6），`bypassFog` 只作知识门、不改写迷雾权威态。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x` 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律待人工 / VM；`WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定升级属人工拍板。

## 停止条件（追加阶段 / 归档前）

- 十个子 change 全部归档并合并主 specs、总纲 tasks §1 / §2 / §3 全勾。
- 三档 AI CPU 回归、`cargo test -p w3-core --test determinism`、`cargo fmt --all -- --check`、三个知识库门禁与 `python3 tools/scripts/verify_all.py` 全绿。
- 三类文档同步结论逐批齐全；人工清单如实标注、AI 不代签；`WC3-MELEE-RULES.md` 附录覆盖判定升级由人工拍板。

## 规则文档同步

- 本批为总纲成文，不新增玩法实现：**无需同步** `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 附录「规则 → 实现覆盖对照」（依据：本 change 只写 `openspec/changes/ai-computer-full-completion-milestone/` 四件套与 `decision-memo.md`，不改条文、不改实现状态、不改参考项目数量）。结论由 `tools/scripts/verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核；各子 change 按 `CODEBUDDY.md §9`「规则文档同步」正式规则各自给出结论。

## 移植文档同步

- 本批**未触及** `docs/porting/**`：总纲成文只写本 change 目录内文件，不新增 / 编辑推导层篇目；按 `openspec/config.yaml` 的 `rules.tasks` 豁免口径「未触及 / 未同步写明依据」登记。参考对照报告与 `openwar3-archaeologist` 考古报告的结论由各子 change 按上游 token `openwar3` 经 `port-doc-syncer` 完成移植文档契约与同步。

## 源码分析同步

- 本批**未触及** `docs/analysis/**`：总纲成文不新增 / 编辑源码分析篇目；按豁免口径登记「无需同步 + 依据」。各子 change 实现后按 `docs/analysis/00-索引.md` 的 `F:` owner 映射（主要 `core/` 分组，`crates/w3-core/src/ai*.rs` 一类新增模块）各自完成源码分析同步结论，`verify_all.py::analysis_doc_sync_check()` 做结构门禁。

## 规格门

- status: approved
- fingerprint: d693a87ae8851e7e950a5bc0a4b27f5ed21fc53d6f80faf9f92f95ca49ab4bda
- approved_by: 用户（2027-01-01 本会话明确指令「还是新建一个总 change，然后多次提交、多个子 change，中途不要停下来一直做完总 change 归档为止」，以本轮指令为明确拍板记载；四件套按 `CODEBUDDY.md §8` 同一轮成文并同步回查，人工清单如实标注与 `verify_all.py` 门禁不可省）
- date: 2027-01-01
- reason: 用户本轮指令为明确方向拍板记载、不拿沉默当授权；`reference-researcher` 已出 T4 / T7 带固定提交锚的参考对照报告、`openwar3-archaeologist` 已出考古对照报告，结论落进 `design.md`「## 参考项目对照」K1–K12；`critic` 规格门报告（2027-01-01）的 2 个 blocker 与主要 residual 已按 `CODEBUDDY.md §8` 同步回查四份并重算指纹后修订，批准依据不变；子 change 实施与人工验收仍待后续批次。
- 规格门修订记录（2027-01-01）：按 `critic` 报告修 B1（proposal 预决难度形态①与 design D3 / tasks 2.2 / C8 二选一相矛盾 → proposal 改为二选一）、B2（迷雾「表现层只读派生」旧句与 `WC3-MELEE-RULES.md:59` T3 / `:231` R10.5 权威态相悖 → K3 / K10 / C9 / 待确认项改为权威分槽只读知识门）；补 residual R1（K12 经典四族主参考锚集）、R2（`sim_match_tests.rs` 与 p25 归档路径）、R3（`CAST_PERIOD` 补 `casting.ts:45`）、R6（S1 / ADR 0003 / `run_jass_ai`）、R7（M6 承接）。四件套一致性复核见 `critic` 报告「已核查项」第 1 条。

## 验证记录

- **总纲成文**：`openspec validate ai-computer-full-completion-milestone` → valid；`verify_all.py` 的规格门指纹与「## 规格门」一致；编码 / 源码约定 / 代码预算 / 提交信息、三个知识库门禁与 `verify_all.py` 的 Python 部分（决策纪要 / 规格门 / 规则文档同步 / 源码分析同步）通过。
- **进度登记**：十类子 change 的完成情况由 `tasks.md` §2 逐项勾选、`docs/roadmap/1.0-gameplay-milestones.md` §8 追加历期登记；未完成项一律保持未勾选、不冒充完成。
- **如实登记**：真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签（`CODEBUDDY.md §10`）。
- **总纲收口与归档授权（2027-01-01）**：十个子 change 全部归档并合并主 specs（`ai-difficulty` 由 2 条 requirements 增至 10 条，`ai-player-lockstep` 增 1 条），总纲 `tasks.md` §1 / §2 / §3 全勾；三档 AI CPU 回归、`determinism` 35 passed、`cargo test --workspace`、`cargo fmt --all -- --check`、三个知识库门禁与 `python3 tools/scripts/verify_all.py` 全绿（`Verification OK`）。**归档授权**：用户 2027-01-01 本会话明确要求「还是新建一个总 change，然后多次提交、多个子 change，中途不要停下来一直做完总 change 归档为止」，以本轮指令为明确拍板记载（沿用 `ability-full-completion-milestone` 归档先例）；`WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定升级属人工拍板、未升级并如实登记，三档倍率 / 波次帧 / 四族阈值数值真值仍 `[待核]` 按 ADR 0004 运行时注入，真窗口 `8.x` 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 / macOS · ARM64 · 其它 rustc 版本确定性一律「待人工 / 待 VM」、AI 不代签，CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」。
