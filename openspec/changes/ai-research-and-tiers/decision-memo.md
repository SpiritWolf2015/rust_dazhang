# 决策纪要 — ai-research-and-tiers

> 取料纪律：基于仓库 artifacts 与本轮用户明确指令回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产或本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 序列第 7 项承接研发与 tier，总纲规格门已通过 | `openspec/changes/ai-behavior-full-completion-milestone/tasks.md` §2 |
| C2 | `tier_requirements` 实跑为空恒 true、形状表按 rank 取模 | `crates/w3-core/src/ai_decision_pass.rs:118-131`；`crates/w3-core/src/ai_build_order_rules.rs` |
| C3 | 规则条文与固定提交锚可核验 | `WC3-MELEE-RULES.md:135,137,145`；`openwar3/src/ai/aiPlayer.ts:695,860`（`f66d2830`） |
| C4 | 互补口径与唯一状态所有者 | `crates/w3-core/src/sim_match_world.rs:1553-1568`；`openspec/specs/ai-player-lockstep/spec.md` |

## 拍板决策（含被否备选与理由）

- **P1 按序列第 7 项做攻防升级与 tier 链**（锚：总纲 `proposal.md` 子 change 7、`WC3-MELEE-RULES.md:145`）：真实 ID / 费用 / 前置、逐级解锁。被否：按 `rank` 取模选升级（形状表残留）；冻结升级费用（ADR 0004）。
- **P2 缺前置显式拒单不落部分写入**（锚：`CODEBUDDY.md §5`、既有 `validate_gameplay_command` 口径）：被否：静默跳过但扣费 / 部分写入后回滚。

## 被否方向台账

- **R1 继续用形状表 / `SpawnWave` 计数器 / `model fallback` 计数冒充真实 AI 行为**：否，用户本次批评即针对该缺口；验收线按可观测 EI 行为链判定。
- **R2 改成 host 权威侧 AI 命令下发或改 `R12.7` 已拍板 JASS 脚本解释形态**：否，`WC3-MELEE-RULES.md:61` §0.3 T5 与 `:253` 已拍板口径；本 change 只替换 `run_decision_pass` 形状表回落（互补口径）。
- **R3 新增权威态却不四处同步 / 不按实施时权威值递增一次 bump 三版本号 / 不重取 golden hash**：否，`CODEBUDDY.md §5` 硬门禁与 ADR 0002 / ADR 0005。
- **R4 复制参考项目代码或把其自述结论当经典真值**：否，ADR 0001 / ADR 0004 与 `UPSTREAM.md:122-128` 参考优先级。

## 待确认项（如实标注，不冒充已拍板）

- **【待确认】数值真值 `[待核]`**：升级 ID / 费用 / 前置 / T2·T3 门槛由 `content-owner` + 人工用本机合法导出表核对后按 ADR 0004 运行时注入、不冻结编译期常量。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 一律待人工 / VM；本 change 不代签。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；`tasks.md` §1 / §2 / §3 全勾、三类文档同步结论齐全。
3. 不以「预设问题问完 / 问了 N 轮」当收敛。

## 规则文档同步

- **结论：已同步**（玩法 change 收尾，按 `WC3-MELEE-RULES.md` §14 第 5 条与 `CODEBUDDY.md §9`「规则文档同步」正式规则）：`docs/references/WC3-MELEE-RULES.md:573` §15 追加「2027-01-02（AI 行为总纲子 change 7 研发与 tier 链规则文档同步核对）」条目，附录「规则 → 实现覆盖对照」R4（`:406`）/ R3（`:405`）/ R12（`:415`）三行末列就地补实现覆盖进展登记；三行三态判定均仍「部分落地」、不升级，就地追加不重排编号。
- **五个不动**：规则条文与 `R-x.y` 编号未变、M6 JASS 形态未改、`S1`–`S6` 与 `N1`–`N6` 范围 / §13.7 现状 / 参考项目数量仍五个不动；本批只登记覆盖进展，不引入新编号、不纳入 N1–N6。
- **诚实边界**：CPU 回归 / 规则模块接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」；攻防升级 ID / 费用 / 前置 / 主城链造价等数值真值仍 `[待核]`，由 `with_upgrade_costs` / `with_town_hall_upgrade` 运行时注入并经 `0xA2` 定义哈希尾段进 `defs_hash` / `content_hash`（`content-owner` + 人工用本机合法导出表核对后按 ADR 0004 运行时注入、不冻结编译期常量、不入库）；真窗口 `8.x` / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」，AI 不代签（`CODEBUDDY.md §10`）。
- `python tools/scripts/verify_all.py::rule_doc_sync_check()` 为 True（只校验本小节存在且非空），结论语义由 `critic` 清单第 13 项复核。

## 移植文档同步

- **结论：已同步**。本批触及 `docs/porting/**`：主 token `openwar3`（`docs/references/UPSTREAM.md:15`，固定提交 `f66d2830`，MIT，矩阵 T4 主参考 + T7，按「参考优先级」高于 `W3AndroidEngine`），对照结论取 `design.md`「## 参考项目对照」K1–K4；K3 对照项目 `godot_warcraft3`（`18b7a70`，`UPSTREAM.md:100`，MIT，T3）、K4 对照 token `vera20k`（`305ea3a75`，`UPSTREAM.md:98`，GPLv3 + Section 7，T1）按既有 token→目录映射登记；不复制 TypeScript 代码、AGPLv3 只读语义不入库。
- **新增唯一篇目**：`docs/porting/openwar3/details/09-攻防升级与主基地tier链.md`（311 行，front matter 四字段 `status: 在写` / `owner: port-doc-syncer` / `token: openwar3` / `updated: 2027-01-02`；九段结构 + 6 张 mermaid 图（flowchart LR / flowchart TD×3 / sequenceDiagram / stateDiagram-v2）、逐锚说明表、围栏 ≤80 行紧邻锚、不贴上游代码片段）。09 篇 98 个唯一锚 / 34 文件、5 份索引本轮新增 56 锚，均以 `git show <固定提交>:<path> | nl -ba` 实测 `bad=0`（B1 代码修复后按「就地更新」刷新漂移锚，结论与结构不变）。
- **就地更新的索引登记**（5 处，不重编号）：`docs/porting/openwar3/00-索引.md` 篇目表 09 行与「最近索引登记（2027-01-02 子 change 7 攻防升级与主基地 tier 链）」；`docs/porting/00-索引.md` 目录清单 `openwar3/` / `comparison/` 两行与末段「2027-01-02 AI 攻防升级与主基地 tier 链子 change 移植文档同步」；`docs/porting/comparison/00-索引.md`「本轮对照登记」末条顺延（K3 T3 / K4 T1 边界）；`docs/porting/vera20k/00-索引.md`「最近索引登记（2027-01-02 子 change 7 … T1 帧编排 / 全状态哈希对照）」；`docs/porting/reports/00-索引.md` 第 47 条顺延第 46 条；`docs/INDEX.md:72` L3（openwar3）09 逐文件登记由 `docs-owner` 完成。
- **门禁**：`python tools/scripts/check_porting_docs.py` → `skeleton_ready=true files=35 violations=0 selftest=ok`（`--selftest` cases=29 failed=0）；`python tools/scripts/check_encoding.py` → `Encoding check OK: 1731 text files checked`。落盘前一次性 `porting_index_orphan` 经分组索引登记后消解，`index_orphan` 未出现（docs-owner 已登记）；tasks 全勾之后、归档之前按 `port-doc-syncer` / token 完成同步的登记已落在本小节。
- **边界**：`docs/porting/` 是 `docs/INDEX.md` 的 L3 推导层、非权威，不覆盖 `CODEBUDDY.md` / `WC3-MELEE-RULES.md` / ADR / `openspec/specs`；09 篇 `status: 在写` 按 `docs/porting/00-索引.md:38` 约定保留、不改终态。`[待核]` 两类（数值真值由 `content-owner` + 人工按 ADR 0004 运行时注入；真窗口 `8.x` / CI 双平台 / 双平台 golden hash / determinism 归人工或 VM）与 `【待确认】` 三项（升级行跳过 vs 单位行 halt 不对称、`upgradeCost` 差价与 `TownHallConstants::cost` 注入真值口径差、空链拒单与 `0xA2` 定义哈希尾段注入态是否一同人工验收）均写清「谁、用什么、怎么消」，不写成确定结论、AI 不代签人工验收。

## 源码分析同步

- **结论：已同步**。成文期四件套 `design.md` / `tasks.md` 引用 `crates/` 路径，故按 `verify_all.py::analysis_doc_sync_check()` 口径判为实现型 change；`crates/w3-core` 源码改动与 `docs/analysis/**` 锚平移发生在实施批次。按 `docs/analysis/00-索引.md` 的 `F:` owner 映射命中 `core/` 分组：由 `analysis-doc-syncer` 以 HEAD `8473f7f` 与工作树逐行 `difflib.SequenceMatcher(autojunk=False)` equal 块对齐，首轮平移 **258 个锚**（143 个行号真实改变 / 11 个变化文件），B1 代码修复后又平移 **83 个锚 + 3 处重锚**，最终 3056 条 `crates/...:行号` 锚逐条 `BAD=0`，并放行内容层刷新。
- **回写落点**：`docs/analysis/core/18-AI形状表与决策编排.md` 就地刷新为真值研发与 tier 链结论（`RowResolution::{Target,Skip,Halt}` 三态、`resolve_build_row` 消费 `ResearchAdmission` 经 `select_research` 按稳定 `DefId` 序挑当前合格行、`Skip` 让主城 T2 / T3 与后续建造 / 训练行可达；六段稳定 pass 与 `DECISION_PASS_ORDER` 不变、`run_jass_ai` 仍优先、三版本号 32/32/32 与 golden hash 沿用）；`docs/analysis/core/00-索引.md` 覆盖模块登记就地更新。
- **门禁**：`python tools/scripts/check_analysis_docs.py` → `files=49 violations=0 selftest=ok`（19/19）；`python tools/scripts/verify_all.py::analysis_doc_sync_check()` 为 True（只校验本小节存在且非空，结论真伪由 `critic` 复核）。
- **边界**：`docs/analysis/` 是 `docs/INDEX.md` 的 L3' 推导层、非权威；无篇目增删 / 改名 / `status` 迁移，`docs/INDEX.md` 逐文件登记无需同步；锚刷新不冒充新实现或人工验收。本同步批次（`analysis-doc-syncer` 只写 `docs/analysis/**`）不改 `crates/` / `openspec/` / `tools/scripts/` / `docs/porting/**`，第一批收口只改本 change 目录内 `decision-memo.md` 与 `tasks.md`。

## 规格门

- status: approved
- fingerprint: 72644f0aca00b9c3511b51b1ecb666120571f2a02d82a09b7497e99a81699501
- approved_by: 用户 2027-01-01 明确方向拍板「按上一轮方式新建总 change 开始实现，不要停，直到做完为止」+ 总纲 `ai-behavior-full-completion-milestone` 规格门通过（`critic` 第二轮复审 0 blocker、B1 与 R1–R5 全核销 + lead 拍板①互补口径 + 用户方向指令）；本子 change 按总纲 `tasks.md` §2 第 7 项与 `design.md`「子 change 序列的参考矩阵映射」编排，四件套按 `CODEBUDDY.md §8` 同一轮成文。
- date: 2027-01-01
- reason: 方向拍板与总纲规格门批准在先、子 change 成文在后；人工清单如实标注、`verify_all.py` 门禁不可省，子 change 实施与人工验收仍待后续批次。

## 验证记录

- **成文**：`openspec validate ai-research-and-tiers` 与 `openspec validate --all` 通过、`python tools/scripts/check_encoding.py` 通过；`python tools/scripts/verify_all.py --fingerprint ai-research-and-tiers` 实算指纹回填「## 规格门」，宿主机 Python 结构门禁通过；完整 `verify_all.py` 的 cargo 两步待 VM、由实施 / 收口批次回传输出，不冒充已跑。
- **主 specs 变化**：本批只成文、未归档、未合并 delta，主 `openspec/specs/` 无变化。
- **如实登记**：真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」。
- **实施与回归（VM Debian13）**：`cargo fmt --all -- --check`=0；`cargo test -p w3-core --lib` 164 passed；`--test determinism -- --nocapture` 35 passed；`--test ai_research_and_tiers` 6 passed；`--test ai_research_tier_decision_chain` 2 passed；`cargo test --workspace` 全绿（179 组 ok、含 doctests）；`python3 tools/scripts/verify_all.py` → `Verification OK`。lead 在最终树独立复跑 `verify_all.py` 亦 `Verification OK`。
- **宿主机门禁**：`check_encoding.py` 1731 文件、`check_code_budget.py` 0 超标（469 files）、`check_source_conventions.py` 468 文件、`check_commit_messages.py` 全绿；三知识库门禁 `check_porting_docs.py` `files=35 violations=0`（29/29）、`check_analysis_docs.py` `files=49 violations=0`（19/19）、`check_development_docs.py` 6/0；host↔VM `crates/w3-core` 一致。
- **确定性口径**：三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 32/32/32 与 golden hash `0x2c8ca6a04f24c921` 沿用、不重取（`golden_hash` example 两次实跑一致、41 行 / 1371 字节、sha256 `0761cc49…`）；本 change 不新增权威态字段，未 bump、未重取 golden hash；升级真值经 `with_upgrade_costs` / `with_town_hall_upgrade` 运行时注入、`0xA2` 尾段进 `defs_hash` / `content_hash` 同源（ADR 0004）。
- **形态① A-B 改坏验红（首轮命令输出锚）**：缺陷态①（`tier_chain_is_registered` 恒 true 等）→ `--test ai_research_and_tiers` `4 passed; 2 failed`（`reason=chain_is_really_empty`、`reason=empty_chain_no_research`）；缺陷态②（`resolve_research_row` 接回 `rank` 取模形状表）→ `4 passed; 2 failed`（`reason=real_id` / `reason=fixed_state`）；还原后 6 passed。满足 `CODEBUDDY.md §5` 二选一的缺陷态对照证据，不强制形态②。
- **critic 代码门 B1 与修复收口（如实登记，不写成 AI self-approve）**：critic 首轮报 B1「升级行没接 `select_research`，首个研发完成后决策链永久 halt，祭坛 / 主城 T2 / T3 / 英雄 / 军队行不可达」，并给出上游 `openwar3/src/ai/aiPlayer.ts:855-872,1310-1320`（`f66d2830`）「升级行买不起跳过、单位行 halt」原文佐证；sim-owner 修复为 `RowResolution::{Target,Skip,Halt}` 三态 + `resolve_build_row` 消费 `ResearchAdmission` 经 `select_research` 按稳定 `DefId` 序挑当前合格行、`Skip` 只记 `consumed` 并 continue（非升级行预算失败仍 `Halt`），并补 `crates/w3-core/tests/ai_research_tier_decision_chain.rs` 端到端回归（`decision_chain_continues_after_first_research_completes` / `decision_loop_skips_upgrade_row_without_halting_later_rows`，经真实 `run_decision_pass`、不显式提交 `Research` / `UpgradeTownHall`、双实例 400 帧哈希 / 快照 / `first_difference()`、帧流清洁 + `unaffordable_unit_row_still_halts_the_pass`）；critic 第 2 轮确认修法结构成立、无新增代码 blocker，G1（fmt）/ G2（回归红 + 调试打印）/ host↔VM 收敛随后全清。两轮复审上限已用满，最终放行由 lead / 另行内容层确认，不冒充人工验收。
- **critic 已知限制 R2 / R3 / R4（如实登记，不改四件套；改则解锁规格门需重走）**：R2 `tasks.md:10-11` / `proposal.md:25` 的 `- -` 复选框格式属成文期双层列表形态（`TASKS_CHECKBOX_RE` 已覆盖，勾选不解锁）；R3 `design.md:5,60`「当前 30」「首批 30→31」属成文时点口径，实施期以 `crates/w3-core/src/snapshot.rs:340-341` / `packet.rs:163` 的 32/32/32 为准，本 change 未新增权威态字段故未 bump / 未重取 golden hash；R4 `decision-memo.md:11` C2 锚 `ai_decision_pass.rs:118-131` 属成文期基线锚，可作「为什么决定」证据但不再作实施后现状锚，按先例只追加「实施期现状翻转与锚刷新」段、不重编号。
- **人工清单仍「待人工 / 待 VM」**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc；升级 ID / 费用 / 前置 / tier 门槛 `[待核]` 按 ADR 0004 运行时注入，AI 不代签（`CODEBUDDY.md §10`）。
