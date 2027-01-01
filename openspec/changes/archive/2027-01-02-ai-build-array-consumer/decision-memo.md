# 决策纪要 — ai-build-array-consumer

> 取料纪律：基于仓库 artifacts 与本轮用户明确指令回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产或本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 序列第 4 项承接真实决策器，总纲规格门已通过 | `openspec/changes/ai-behavior-full-completion-milestone/tasks.md` §2、`design.md`「子 change 序列的参考矩阵映射」 |
| C2 | 现有决策器是形状表驱动：`select_def` 按 rank 取模、`producers.first()` 选生产者 | `crates/w3-core/src/ai_decision_pass.rs:71-75,128`；`crates/w3-core/src/ai_{build_order,captain,casting,difficulty,economy,insane}_rules.rs` |
| C3 | 固定提交单点锚与稳定 pass 顺序可核验 | `openwar3/src/ai/aiPlayer.ts:311,695,860,1110,1372,2550`（`f66d2830`）；`openwar3/src/ai/index.ts:248-266`；`docs/references/UPSTREAM.md:101,110,113` |
| C4 | 互补口径：JASS 注入仍优先 `run_jass_ai`、不新增第二决策源 | `crates/w3-core/src/sim_match_world.rs:1553-1568,1657-1698`；`docs/references/WC3-MELEE-RULES.md:61,253` |

**实施期现状翻转与锚刷新（2027-01-02，`critic` 代码门 R1；只追加不改原文）**：C2 描述的是**成文期 `HEAD(1ab10f9)` 基线缺口** —— `git show 1ab10f9:crates/w3-core/src/ai_decision_pass.rs` 的 `:71-75` 为「稳定 `DefId` 选择：按合成等级形状取模」的 `select_def`、`:128` 为形状表循环里的 `continue;`，与 `producers.first()` 选生产者共同构成「形状表驱动决策器」现状；该锚可作「为什么决定」的成文期证据（`git show <commit>:<path>` 可打开），**不再作实施后现状锚**。本轮按 P1 已删除 `select_def` / `select_producer`（`Grep` 全 `crates/w3-core/src/` 无残留），当前 `:71` 为 `shaped_race_code`、`:75` 为内部命令构造注释。实施后真实锚逐条核实：`crates/w3-core/src/ai_decision_pass.rs:111`（`push_build`）、`:257`（`decision_commands` 六段稳定序中的建造段调用）、`:280`（`decision_view` 只读 census 投影）；`crates/w3-core/src/ai_build_array_rules.rs:144`（`BUILD_ARRAY_SEMANTICS`）、`:223`（`build_array_rows`）、`:279`（`rebuild_census`）、`:298`（`census_race_code`）、`:359`（`resolve_row_target`）、`:497`（`set_produce` 四分派）、`:585`（`run_build_loop` 运行预算与首个 `halted_at`）。**停止条件 1 结论**：C2 的「现状」被本 change 有目的地翻转（正是本子 change 要消除的缺口），C1 / C3 / C4 锚仍成立、无一条被证伪，**不构成拍板决策 / 规格门被证伪**；本注记只追加 `decision-memo.md` 正文，C2 原文与成文期锚一字不动、四件套一字未动、指纹 `a7901583…` 未解锁、无需重走规格门。

## 拍板决策（含被否备选与理由）

- **P1 按序列第 4 项以四族有序建造表替换形状表决策器**（锚：总纲 `proposal.md` 子 change 4、正式参考对照报告 T4 / T7）：运行预算、首个 halt、四分派、整数帧周期。被否：全表一次遍历（破坏预算）；照搬浮点秒周期（ADR 0002）；新增私有随机流。
- **P2 决策器只读复用既有生产接缝、不改 `R12.7` 形态**（锚：`crates/w3-core/src/sim_match_items_faction.rs:74`、`sim_match_world.rs:1392,1553-1568`）：被否：决策器直接写权威态 / 改 JASS 形态。

## 被否方向台账

- **R1 继续用形状表 / `SpawnWave` 计数器 / `model fallback` 计数冒充真实 AI 行为**：否，用户本次批评即针对该缺口；验收线按可观测 EI 行为链判定。
- **R2 改成 host 权威侧 AI 命令下发或改 `R12.7` 已拍板 JASS 脚本解释形态**：否，`WC3-MELEE-RULES.md:61` §0.3 T5 与 `:253` 已拍板口径；本 change 只替换 `run_decision_pass` 形状表回落（互补口径）。
- **R3 新增权威态却不四处同步 / 不按实施时权威值递增一次 bump 三版本号 / 不重取 golden hash**：否，`CODEBUDDY.md §5` 硬门禁与 ADR 0002 / ADR 0005。
- **R4 复制参考项目代码或把其自述结论当经典真值**：否，ADR 0001 / ADR 0004 与 `UPSTREAM.md:122-128` 参考优先级。

## 待确认项（如实标注，不冒充已拍板）

- **【待确认 · 参考缺口 1】四族有序建造顺序 / 数量 / tier 门槛真值口径**：`openwar3/src/ai/plus/` 是自研 tuning（`plus/profile.ts:20-22`），经典脚本在玩家本机 `Scripts*.ai`、按 ADR 0001 零资产不入库；由人工以本机合法导出表核对并拍板，不臆造经典结论（`UPSTREAM.md:114`）。
- **【待确认】数值真值 `[待核]`**：建造行数量 / 阈值 / 预算周期换算由 `content-owner` + 人工用本机合法导出表核对后按 ADR 0004 运行时注入、不冻结编译期常量。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 一律待人工 / VM；本 change 不代签。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；`tasks.md` §1 / §2 / §3 全勾、三类文档同步结论齐全。
3. 不以「预设问题问完 / 问了 N 轮」当收敛。

## 规则文档同步

- **已同步（本批实施收口结论，不适用成文期「无需同步」豁免）**：本 change 触及玩法实现，按 `docs/references/WC3-MELEE-RULES.md` §14 第 5 条与 `CODEBUDDY.md §9`「规则文档同步」正式规则落盘 —— §15 追加「2027-01-02（AI 行为总纲子 change 4 建造表消费规则文档同步核对）」条目（`docs/references/WC3-MELEE-RULES.md:570`），附录「规则 → 实现覆盖对照」R3（`:405`）/ R4（`:406`）/ R12（`:415`）三行末列就地补实现进展登记；三行实现状态列仍「部分落地」、**不升级**。规则条文 / `R-x.y` 编号 / M6 JASS 形态 / `S1`–`S6` / `N1`–`N6` / §13.7 现状 / 参考项目数量（仍五个）一律不动，只追加本行、就地追加不重排编号。
- 如实登记：CPU 回归与分派替换 MUST NOT 冒充「规则已完整实现 / 已人工验收」；建造行数量 / 阈值 / 周期倍率等数值真值仍 `[待核]`，由 `content-owner` + 人工用本机合法导出表核对后按 ADR 0004 运行时注入、不冻结编译期常量、不入库；真窗口 `8.x` 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」，AI 不代签（`CODEBUDDY.md §10`）。`tools/scripts/verify_all.py::rule_doc_sync_check()` → True，结论语义由 `critic` 清单第 13 项复核。

## 移植文档同步

- **已同步（本批实施收口结论）**：主上游 token `openwar3`（`docs/references/UPSTREAM.md:15`，固定提交 `f66d2830`，MIT，矩阵 T4 玩法 / 技能语义主参考 + T7，参考优先级高于 `W3AndroidEngine`），K4 对照 `vera20k`（固定提交 `305ea3a75`，GPLv3 + Section 7，T1 内核确定性 / 命令排序对照）；结论落 `docs/porting/openwar3/` 目录，不跨 token 堆放，玩法 / 技能语义主参考取 `openwar3`。
- 回写路径（逐条仓库内相对路径、就地更新、编号不重排）：新增唯一篇目 `docs/porting/openwar3/details/06-四族建造表与预算消费.md`（front matter 四字段 `status` / `owner` / `token` / `updated`、九段结构、6 张 mermaid 图与逐锚说明表、61 个唯一上游锚 / 12 文件逐锚实测 bad=0）；就地更新 `docs/porting/openwar3/00-索引.md` 篇目表 06 行与「最近索引登记」段、`docs/porting/00-索引.md` 目录清单两行与末段同步段、`docs/porting/comparison/00-索引.md` 本轮对照登记末条、`docs/porting/vera20k/00-索引.md` K4 对照段、`docs/porting/reports/00-索引.md` 第 44 条；`docs/INDEX.md:72` 由主 agent 就地追加 06 链接，01–05 未动、不重编号、锚按固定提交。
- `python tools/scripts/check_porting_docs.py` → `Porting docs OK`（`skeleton_ready=true files=32 violations=0 selftest=ok`，`cases=29 failed=0`）；`index_orphan` / `porting_index_orphan` / `dead_link` 消项。按 `openspec/config.yaml` 的 `rules.tasks` 契约，tasks 全勾之后、归档之前由 `port-doc-syncer` 按 token `openwar3` 完成的同步已登记在案，不拿沉默当已同步。
- 边界：`docs/porting/**` 是 `docs/INDEX.md` 权威等级表的 **L3 推导层、非权威**，只记固定提交只读考古推导、对照与取舍，不覆盖 `CODEBUDDY.md` / `docs/references/WC3-MELEE-RULES.md` / ADR / `openspec/specs`；不复制 TypeScript 源文件、不引入依赖 / 子模块（MIT 与 GPLv3 单向兼容，ADR 0001 2026-12-26 复核记录）；`【待确认】` 三项与 `[待核]` 两类如实登记、不代签人工验收，结论真伪由 `critic` 复核。

## 源码分析同步

- **已同步（本批实施收口结论）**：按 `docs/analysis/00-索引.md` 的 `F:` owner 映射，命中 `docs/analysis/core/`（实现 owner `sim-owner` 的 `crates/w3-core/src/` 三文件）与 `docs/analysis/crosscutting/` 的公共模块计数，不跨分组堆放；`docs/analysis/` 是 `docs/INDEX.md` 的 **L3' 推导层、非权威**。
- 回写：`analysis-doc-syncer` 回查 3 个变更源码文件、纯行号平移 **99 处锚**（31 个唯一 old→new 对，`difflib` equal 块逐行断言），并放行内容层刷新 `docs/analysis/core/18-AI形状表与决策编排.md` 为新决策器结论（四族建造表 / census / `BuildBudget` + `halted_at` / `set_produce` 四分派 / 60·30 整数帧 / 两处 mermaid 围栏与逐锚说明表）；另就地刷新 `docs/analysis/core/16-AI难度语义与冻结定义注入.md`、`docs/analysis/core/19-三档AI确定性契约与模块外置.md`、`docs/analysis/crosscutting/02-源码分层组织结构.md` 的公共模块计数与 `docs/analysis/core/00-索引.md` 覆盖模块登记（18 篇 `updated` 到 2027-01-02）。无篇目增删 / 改名 / status 迁移，`docs/INDEX.md` 无需同步。
- `python tools/scripts/check_analysis_docs.py` → `Analysis docs OK`（`skeleton_ready=true files=49 violations=0 selftest=ok`，`cases=19 failed=0`）；`tools/scripts/verify_all.py::analysis_doc_sync_check()` → True。锚刷新不冒充新实现或人工验收、不把推导层结论写成权威事实，结论真伪由 `critic` 复核。

## 规格门

- status: approved
- fingerprint: a790158309ebbd136d9de8930ae06be8532e0b23a9ec43dc1568ac8213d55993
- approved_by: 用户 2027-01-01 明确方向拍板「按上一轮方式新建总 change 开始实现，不要停，直到做完为止」+ 总纲 `ai-behavior-full-completion-milestone` 规格门通过（`critic` 第二轮复审 0 blocker、B1 与 R1–R5 全核销 + lead 拍板①互补口径 + 用户方向指令）；本子 change 按总纲 `tasks.md` §2 第 4 项与 `design.md`「子 change 序列的参考矩阵映射」编排，四件套按 `CODEBUDDY.md §8` 同一轮成文。
- date: 2027-01-01
- reason: 方向拍板与总纲规格门批准在先、子 change 成文在后；人工清单如实标注、`verify_all.py` 门禁不可省，子 change 实施与人工验收仍待后续批次。

## 验证记录

- **成文**：`openspec validate ai-build-array-consumer` 与 `openspec validate --all` 通过、`python tools/scripts/check_encoding.py` 通过；`python tools/scripts/verify_all.py --fingerprint ai-build-array-consumer` 实算指纹回填「## 规格门」，宿主机 Python 结构门禁通过；完整 `verify_all.py` 的 cargo 两步待 VM、由实施 / 收口批次回传输出，不冒充已跑。
- **主 specs 变化**：本批只成文、未归档、未合并 delta，主 `openspec/specs/` 无变化。
- **如实登记**：真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」。
- **本批实施（VM 侧，Debian13）**：`cargo fmt --all -- --check`=0；`cargo test -p w3-core --lib` 151 passed；`cargo test -p w3-core --test determinism -- --nocapture` 35 passed；`cargo test -p w3-core --test ai_build_array_consumer` 6 passed；`cargo test --workspace` 全绿；`python3 tools/scripts/verify_all.py` → `Verification OK`（lead 独立同步 23 个改动文件后复跑亦 OK）。
- **本批实施（宿主机）**：`python tools/scripts/check_encoding.py` → `Encoding check OK: 1718 text files checked`；`check_code_budget.py` 0 超标；`check_source_conventions.py` 459；`check_commit_messages.py` → `Commit messages OK: 13 checked`；三知识库门禁 `check_porting_docs.py` files=32 / `check_analysis_docs.py` files=49 / `check_development_docs.py` 均 violations=0。
- **确定性契约**：三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 32/32/32 与 golden hash 沿用、不重取（本 change 不新增权威态字段；`BuildBudget` / `BuildCensus` / `BuildLoopInput` / `BuildLoopOutcome` 均为 owned 只读投影或诊断结果，不进 `compute_state_hash()` / 快照 / `first_difference()`）；决策仍各端 `run_ai` 同一冻结输入重算、整数帧与稳定序、不新增随机流。
- **成文时点版本口径（`critic` 代码门 R3，清单 7）**：`design.md:5,60` 的「当前 30」与 `proposal.md:26` 的「首批 30→31」属**成文时点口径**（前序子 change 2 / 3 当时尚未实施），实施期权威值以 `crates/w3-core/src/snapshot.rs:340-341`（`SNAPSHOT_VERSION` / `SIM_VERSION` = 32 / 32）与 `crates/w3-net/src/packet.rs:163`（`PROTOCOL_VERSION` = 32）为准；`crates/w3-core/tests/ai_build_array_consumer.rs:275-276` 已有 `SNAPSHOT_VERSION == 32` / `SIM_VERSION == 32` 断言可引。本 change 未新增权威态字段故**未 bump 三版本号、未重取 golden hash**；四件套指纹锁定，成文时点表述**不就地改动**（改则视为解锁、须重走规格门），仅在 `decision-memo.md` 注明权威值口径。
- **形态① A-B 改坏验红**：缺陷 A（`select_def` rank 取模形状表接回 `push_build`）→ `reason=two_truth_driven_rows left:4 right:2` 与 `reason=truth_driven_research_route left:None right:Some((9001,1))` 两处 FAILED；缺陷 B（浮点秒周期当整数帧 `frame % 2`）→ `reason=integer_frame_period frame=2` FAILED；恢复后全绿，旧形状表 / 缺陷态必失败、新实现必通过。
- **形态① A-B 命令输出锚（`critic` 代码门 R2，清单 11③）**：缺陷态 A 的 `cargo test -p w3-core --test ai_build_array_consumer -- --nocapture` 输出登记 `reason=two_truth_driven_rows left:4 right:2` / `reason=truth_driven_research_route left:None right:Some((9001,1))` 两处 FAILED；缺陷态 B 输出登记 `reason=integer_frame_period frame=2` FAILED；恢复实现后同一命令 6 passed、全绿，A-B 对照命令输出即反向验证证据。形态①「测试内构造反例并加元断言防退化」已满足 `CODEBUDDY.md §5` 二选一：`crates/w3-core/tests/ai_build_array_consumer.rs:545-592`（`reverse_validation_form_one_counterexamples`，含 `reason=skip_halt_defect_is_non_trivial`）、`crates/w3-core/src/ai_build_array_rules_tests.rs:334-348`（`reason=rank_modulo_defect_must_differ`）、`crates/w3-core/src/ai_decision_pass_tests.rs:465-521`（`reason=next_integer_frame_period` 整数帧周期 A-B 判据）；既有形态①证据成立，**不强制形态②**、不在 `design.md` 另登记「无法构造缺陷态」理由。
- **互补口径与 JASS 优先非平凡性**：`jass_vm_view().consumed_orders == ORDERS` / `sequence == 6`，JASS 注入仍 `run_jass_ai` 优先、不双跑 `run_decision_pass`、决策不进帧流、不新增第二决策源、不改 `R12.7` 已拍板 JASS 脚本解释形态。
- **双同源实例**：交错 70 帧逐帧哈希 / 快照 / `first_difference()` 相等 + 快照往返 + 回放续跑一致。
- **人工清单仍「待人工 / 待 VM」**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc；建造行数量 / 阈值 / 周期倍率 `[待核]` 按 ADR 0004 运行时注入，AI 不代签。
- **规格锁定与校验**：`python tools/scripts/verify_all.py --fingerprint ai-build-array-consumer` 实算仍为 `a790158309ebbd136d9de8930ae06be8532e0b23a9ec43dc1568ac8213d55993`（四件套一字不动、只翻复选框）；`openspec validate ai-build-array-consumer --strict` → `Change 'ai-build-array-consumer' is valid`、`openspec validate --all` → `Totals: 69 passed, 0 failed`；本批不归档、主 `openspec/specs/` 无变化。
