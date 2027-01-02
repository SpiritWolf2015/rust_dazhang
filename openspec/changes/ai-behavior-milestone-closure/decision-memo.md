# 决策纪要 — ai-behavior-milestone-closure

> 取料纪律：基于仓库 artifacts 与本轮用户明确指令回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产或本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 序列第 11 项承接三类文档同步与归档收口，总纲规格门已通过 | `openspec/changes/ai-behavior-full-completion-milestone/tasks.md` §2 / §3 |
| C2 | 归档条件与人工边界 | 总纲 `specs/ai-player-lockstep/spec.md`；`CODEBUDDY.md §3 / §9 / §10` |
| C3 | 三类文档同步契约与机械门禁 | `docs/porting/00-索引.md`；`docs/analysis/00-索引.md`；`tools/scripts/check_porting_docs.py`；`tools/scripts/check_analysis_docs.py`；`verify_all.py::rule_doc_sync_check()` |
| C4 | 互补口径与只读参考边界 | `crates/w3-core/src/sim_match_world.rs:1553-1568`；`WC3-MELEE-RULES.md:61,253`；`UPSTREAM.md:122-128` |

## 拍板决策（含被否备选与理由）

- **P1 按序列第 11 项收口三类文档同步与归档条件**（锚：总纲 `proposal.md` 子 change 11、`CODEBUDDY.md §9` 串联）：专责 syncer 回写、人工清单不代签。被否：靠口头同步（知识库漂移）；提前归档；AI 代签人工验收。
- **P2 归档只合并 delta specs、不改 ADR 0002 契约**（锚：`CODEBUDDY.md §5 / §8`）：被否：把推导层结论写成权威事实；据 EI 实跑一局声称全平台确定性达成。

## 被否方向台账

- **R1 继续用形状表 / `SpawnWave` 计数器 / `model fallback` 计数冒充真实 AI 行为**：否，用户本次批评即针对该缺口；验收线按可观测 EI 行为链判定。
- **R2 改成 host 权威侧 AI 命令下发或改 `R12.7` 已拍板 JASS 脚本解释形态**：否，`WC3-MELEE-RULES.md:61` §0.3 T5 与 `:253` 已拍板口径；本 change 只替换 `run_decision_pass` 形状表回落（互补口径）。
- **R3 新增权威态却不四处同步 / 不按实施时权威值递增一次 bump 三版本号 / 不重取 golden hash**：否，`CODEBUDDY.md §5` 硬门禁与 ADR 0002 / ADR 0005。
- **R4 复制参考项目代码或把其自述结论当经典真值**：否，ADR 0001 / ADR 0004 与 `UPSTREAM.md:122-128` 参考优先级。

## 待确认项（如实标注，不冒充已拍板）

- **【待确认】人工验收与双平台门禁**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 一律待人工 / VM；`WC3-MELEE-RULES.md` 附录覆盖判定升级属人工拍板、未升级如实登记；本 change 不代签。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；`tasks.md` §1 / §2 / §3 全勾、三类文档同步结论齐全。
3. 不以「预设问题问完 / 问了 N 轮」当收敛。

## 规则文档同步

- **收口期 MUST 同步** `docs/references/WC3-MELEE-RULES.md` 的 §15 变更记录、附录「规则 → 实现覆盖对照」对应行与 §13.7 现状（按 §14 第 5 条），并由人工拍板 `R12.7` 覆盖判定是否升级；本批（成文）未触及、写明依据、不冒充已同步。结论由 `verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核。
- **汇总结论（收口）**：本 change 为纯汇总型、不新增 `crates/**` 实现与 `docs/**` 篇目，三类同步结论按 `CODEBUDDY.md §9` 汇总各子 change 已给出的结论；不把「本批（成文）未触及」写成「无需同步」、不冒充已人工验收。11 项序列中 2.1–2.10 共 10 项已归档，归档目录在 `openspec/changes/archive/`（`2027-01-02-ai-truth-definitions`、`ai-build-placement-authority`、`ai-harvest-lumber`、`ai-build-array-consumer`、`ai-worker-assignment`、`ai-hero-and-training`、`ai-research-and-tiers`、`ai-captain-and-waves`、`ai-difficulty-behavior`、`ai-ei-behavior-verification`，各含 `decision-memo.md` / `design.md` / `proposal.md` / `specs/` / `tasks.md`），各子 change memo 三类同步结论齐全。最新一轮（第 10 项）落盘：`docs/references/WC3-MELEE-RULES.md` §15 追加 1 行、附录「规则 → 实现覆盖对照」R1 / R4 / R6 / R12 四行末列记「部分落地」（三态不升级、覆盖判定升级仍属人工拍板、未升级如实登记）；`docs/references/EXPORT-YAML-SCHEMA.md:106-107` 补登 `UnitRoles.yaml` 6 新列。门禁输出：VM 完整 `python3 tools/scripts/verify_all.py` → `Verification OK`（含 `rule_doc_sync_check()`），结构门禁只校验小节存在且非空、结论语义由 `critic` 清单第 13 项复核，真窗口人工验收不代签。

## 移植文档同步

- **收口期 MUST** 由 `port-doc-syncer` 按上游 token `openwar3` 完成 `docs/porting/**` 的 details 条目 / 最近 `docs/porting/00-索引.md` 登记 / 对照表回写（就地更新、编号不重排），以 `python tools/scripts/check_porting_docs.py` 验证并把「## 移植文档同步」结论写进各子 change 与本 change 的 `decision-memo.md`；本批（成文）未触及，写明依据、不冒充已同步。
- **汇总结论（收口）**：本 change 为纯汇总型、不新增 `crates/**` 实现与 `docs/**` 篇目，三类同步结论按 `CODEBUDDY.md §9` 汇总各子 change 已给出的结论（10 项归档目录清单见「## 规则文档同步」汇总结论），不把「本批（成文）未触及」写成「无需同步」、不冒充已人工验收；各子 change memo 的「## 移植文档同步」结论齐全。最新一轮（第 10 项）落盘：`docs/porting/openwar3/details/12-EI实跑行为链与真值注入链.md` 第 12 篇、四份索引就地登记、`docs/INDEX.md:72` 逐文件登记；门禁输出 `python tools/scripts/check_porting_docs.py` files=38 violations=0、三知识库 `--selftest` 全过、VM 完整 `verify_all.py` → `Verification OK`。就地更新、编号不重排；`docs/porting/` 仍是 L3 推导层、非权威，不把推导层结论写成权威事实。

## 源码分析同步

- **收口期 MUST** 由 `analysis-doc-syncer` 按 `docs/analysis/00-索引.md` 的 `F:` owner 映射完成 `docs/analysis/core/**` 等七段结构篇目 / 分组索引 / 逐锚说明表回写与 `docs/INDEX.md` 逐文件登记，以 `python tools/scripts/check_analysis_docs.py` 验证并汇总各子 change 的「## 源码分析同步」结论；本批（成文）不触及 `crates/**` 实现、写明依据、不冒充已同步。
- **汇总结论（收口）**：本 change 为纯汇总型、不新增 `crates/**` 实现与 `docs/**` 篇目，三类同步结论按 `CODEBUDDY.md §9` 汇总各子 change 已给出的结论（10 项归档目录清单见「## 规则文档同步」汇总结论），不把「本批（成文）不触及 `crates/**` 实现」写成「无需同步」、不冒充已人工验收；各子 change memo 的「## 源码分析同步」结论齐全。最新一轮（第 10 项）落盘：`docs/analysis/**` 35 文件就地刷新（`core/18` 主刷新、锚平移 492 / 重锚 2 / 新增锚 85）、分组索引与 `docs/INDEX.md` 逐文件登记；门禁输出 `python tools/scripts/check_analysis_docs.py` files=49 violations=0、`--selftest` 全过、VM 完整 `verify_all.py` → `Verification OK`（含 `analysis_doc_sync_check()` 结构门禁），结论真伪由 `critic` 复核。

## 规格门

- status: approved
- fingerprint: 4361eb6d0a4a111680550d62f0afad8e6767eaaf803394841ef80f3c8f7954ff
- approved_by: 用户 2027-01-01 明确方向拍板「按上一轮方式新建总 change 开始实现，不要停，直到做完为止」+ 总纲 `ai-behavior-full-completion-milestone` 规格门通过（`critic` 第二轮复审 0 blocker、B1 与 R1–R5 全核销 + lead 拍板①互补口径 + 用户方向指令）；本子 change 按总纲 `tasks.md` §2 第 11 项与 `design.md`「子 change 序列的参考矩阵映射」编排，四件套按 `CODEBUDDY.md §8` 同一轮成文。
- date: 2027-01-01
- reason: 方向拍板与总纲规格门批准在先、子 change 成文在后；人工清单如实标注、`verify_all.py` 门禁不可省，子 change 实施与人工验收仍待后续批次。

## 验证记录

- **成文**：`openspec validate ai-behavior-milestone-closure` 与 `openspec validate --all` 通过、`python tools/scripts/check_encoding.py` 通过；`python tools/scripts/verify_all.py --fingerprint ai-behavior-milestone-closure` 实算指纹回填「## 规格门」，宿主机 Python 结构门禁通过；完整 `verify_all.py` 的 cargo 两步待 VM、由实施 / 收口批次回传输出，不冒充已跑。
- **主 specs 变化**：本批只成文、未归档、未合并 delta，主 `openspec/specs/` 无变化。
- **如实登记**：真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」。
- **收口门禁**：VM 完整 `python3 tools/scripts/verify_all.py` → `Verification OK`（含 `cargo fmt` / `cargo test` / `openspec validate` / 三知识库 / spec gate / decision memo / rule doc sync / analysis doc sync）；`cargo test -p w3-core --test determinism -- --nocapture` 35 passed、`cargo test --workspace` 全绿；宿主机 7 项 Python 门禁全绿，`python tools/scripts/verify_all.py --fingerprint ai-behavior-milestone-closure` = `4361eb6d0a4a111680550d62f0afad8e6767eaaf803394841ef80f3c8f7954ff` 与「## 规格门」`fingerprint` 一致、四件套锁定未失配；`python tools/scripts/verify_all.py --fingerprint ai-behavior-full-completion-milestone` = `629748873763b7433d2f0f3dcd91d2b5bb49bd6fba3678b6e37e6ba916105c89`（总纲 memo `:77` 一致）。
- **EI 实跑验收线（第 10 项终局判据）**：VM `/tmp/ai_behavior_acceptance3.log` 240 秒 EI 双 AI 实跑 `building_complete` 2 条 `category=altar`（frame 241/363）、`unit_trained` 非开局帧 2 条 `category=hero`（frame 418/538）、`lumber_worker` 4 条、`army_attack` 82 条；形态①反向验证 `/tmp/ai_behavior_defect.log`（临时禁用 `run_decision_pass`）只剩 9 条开局实体、四类全缺，恢复后齐全。日志由 `crates/w3-client/src/behavior_evidence.rs` 只读从 `Snapshot` 权威态派生，非形状表 / `select_def` / `SpawnWave` / `model fallback` 计数；日志属 VM 会话转交结论、非可复核落盘锚（见「## 已知限制」）。
- **归档与主 specs 核对**：`openspec/changes/archive/` 下 10 个归档目录（清单见「## 规则文档同步」汇总结论）逐目录含 `decision-memo.md` / `design.md` / `proposal.md` / `specs/` / `tasks.md`；主 `openspec/specs/ai-player-lockstep/spec.md` 现 38 个 `### Requirement:`，按 `openspec list --specs` 口径逐条比对；本 change 收口只勾选 `tasks.md` 复选框、回填本 memo，不改任何 `proposal.md` / `design.md` / `specs/**`，主 `openspec/specs/` 不因本批变化，归档合并 delta 由主 agent 执行。总纲 §3 的 3.1–3.11 勾选仅表示归档条件核对达标（3.8 表示如实标注完成、3.11 表示条件已核对），实际 `openspec archive` 与 2.11 勾选由主 agent 执行。
- **确定性与人工清单**：三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` = 33/33/33、golden hash `0x005cec7bd6a5ed81` 逐字节不变；真值缺列（AI 难度 / 每趟采木量 / 金矿储量 / T2–T3 tier 门槛 / 起始人口）属 ADR 0004 合法 `[待核]` 参考缺口，不臆造、不冻结编译期常量。真窗口 `8.x` / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签；`WC3-MELEE-RULES.md` 附录覆盖判定升级属人工拍板、未升级如实登记。

## 已知限制

- **四件套陈旧版本号口径**：本 change `proposal.md` / `design.md` 仍记「当前 30」「首批 30→31」，是成文期口径；实施期权威值已为 33/33/33（`CODEBUDDY.md §5`）。四件套规格锁定不改、不就地刷新，以本条说明差异、不解锁规格门；权威值以 `CODEBUDDY.md §5` 与 `crates/w3-core` 实现为准。
- **锚语义漂移**：`crates/w3-core/src/sim_match_world.rs:1553-1568`（C4）为成文期锚，实施期 `run_ai_decision_chain` 语义与行号可能平移；互补口径结论不依赖行号字面值，复核以符号名 / 总纲 `tasks.md` 3.9 核对为准，`docs/analysis/**` 已按实测锚平移就地刷新。
- **EI 实跑日志非落盘锚**：`/tmp/ai_behavior_acceptance3.log` / `/tmp/ai_behavior_defect.log` 属 VM 会话转交结论，不是仓库内可复核落盘锚；日志不入库（ADR 0001 零资产 / 本机数据口径），复核须由 VM / 人工重跑，不冒充已人工验收。
- **`docs/porting/00-索引.md` 中间态叙述**：索引内关于序列进度的叙述为子 change 收口过程记录，属 L3 推导层、非权威；最终状态以 `openspec list` / `openspec list --specs` 与主 `openspec/specs/` 为准，不据中间态叙述推断归档完成。
- **人工清单不代签**：真窗口 `8.x`、CI 双平台门禁、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 与 `WC3-MELEE-RULES.md` 附录覆盖判定升级一律「待人工 / 待 VM」；勾选 `tasks.md` 复选框仅表示汇总核对完成，不表示人工验收通过；`openspec archive` 由主 agent 执行。
