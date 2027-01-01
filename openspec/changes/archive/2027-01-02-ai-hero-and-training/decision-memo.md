# 决策纪要 — ai-hero-and-training

> 取料纪律：基于仓库 artifacts 与本轮用户明确指令回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产或本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 序列第 6 项承接英雄与训练，总纲规格门已通过 | `openspec/changes/ai-behavior-full-completion-milestone/tasks.md` §2 |
| C2 | 内核已有生产队列与复活骨架，`Train` 缺真值校验 | `crates/w3-core/src/sim_match_items_faction.rs:74`；`sim_match_world.rs:1392`；`gameplay.rs:1704,1786`；`ai_decision_pass.rs:118-131` |
| C3 | 规则条文与固定提交锚可核验 | `WC3-MELEE-RULES.md:145,147,171`；`openwar3/src/ai/index.ts:248-266`、`aiPlayer.ts:1110`（`f66d2830`） |
| C4 | 互补口径与唯一状态所有者 | `crates/w3-core/src/sim_match_world.rs:1553-1568`；`openspec/specs/ai-player-lockstep/spec.md` |

## 拍板决策（含被否备选与理由）

- **P1 按序列第 6 项做英雄 / 兵营训练链**（锚：总纲 `proposal.md` 子 change 6、用户批评原话）：完工后出英雄与步兵、技能点学习、英雄复活。被否：直接生成实体跳过队列；合成整数段 `DefId`；冻结复活费用。
- **P2 建筑未完工不得产兵**（锚：`WC3-MELEE-RULES.md:145` `R4.1`）：被否：未完工建筑接受 `Train`（重现随机 rawcode 堆积）。

## 被否方向台账

- **R1 继续用形状表 / `SpawnWave` 计数器 / `model fallback` 计数冒充真实 AI 行为**：否，用户本次批评即针对该缺口；验收线按可观测 EI 行为链判定。
- **R2 改成 host 权威侧 AI 命令下发或改 `R12.7` 已拍板 JASS 脚本解释形态**：否，`WC3-MELEE-RULES.md:61` §0.3 T5 与 `:253` 已拍板口径；本 change 只替换 `run_decision_pass` 形状表回落（互补口径）。
- **R3 新增权威态却不四处同步 / 不按实施时权威值递增一次 bump 三版本号 / 不重取 golden hash**：否，`CODEBUDDY.md §5` 硬门禁与 ADR 0002 / ADR 0005。
- **R4 复制参考项目代码或把其自述结论当经典真值**：否，ADR 0001 / ADR 0004 与 `UPSTREAM.md:122-128` 参考优先级。

## 待确认项（如实标注，不冒充已拍板）

- **【待确认】数值真值 `[待核]`**：英雄池 / 训练帧 / 复活费用与时间 / 技能点数组由 `content-owner` + 人工用本机合法导出表核对后按 ADR 0004 运行时注入、不冻结编译期常量。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 一律待人工 / VM；本 change 不代签。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；`tasks.md` §1 / §2 / §3 全勾、三类文档同步结论齐全。
3. 不以「预设问题问完 / 问了 N 轮」当收敛。

## 规则文档同步

- **结论：已同步**（玩法 change 收尾，按 `WC3-MELEE-RULES.md` §14 第 5 条与 `CODEBUDDY.md §9`「规则文档同步」正式规则）：`docs/references/WC3-MELEE-RULES.md:572` §15 追加「2027-01-02（AI 行为总纲子 change 6 英雄训练链规则文档同步核对）」条目，附录「规则 → 实现覆盖对照」R4（`:406`）/ R6（`:408`）/ R6 技能独立行（`:409`）/ R12（`:415`）四行末列就地补实现覆盖进展登记；四行三态判定仍「部分落地」不升级。
- **五个不动**：规则条文与 `R-x.y` 编号未变、M6 JASS 形态未改、`S1`–`S6` 与 `N1`–`N6` 范围 / §13.7 现状 / 参考项目数量仍五个不动；本批只登记覆盖进展，不引入新编号、不纳入 N1–N6。
- **诚实边界**：CPU 回归 / 命令面接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」；复活参数与造价 / 英雄技能数值等真值仍 `[待核]`，由 `content-owner` + 人工用本机合法导出表核对后按 ADR 0004 运行时注入、不冻结编译期常量、不入库；真窗口 `8.x` / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」，AI 不代签（`CODEBUDDY.md §10`）。
- `python tools/scripts/verify_all.py::rule_doc_sync_check()` 为 True（只校验本小节存在且非空），结论语义由 `critic` 清单第 13 项复核。

## 移植文档同步

- **结论：已同步**。本批触及 `docs/porting/**`：上游 token `openwar3`（`docs/references/UPSTREAM.md:15`，固定提交 `f66d2830`，MIT，按「参考优先级」高于 `W3AndroidEngine`），对照结论取 `design.md`「## 参考项目对照」K1–K3 与 K4 T7 不作弊口径；不复制 TypeScript 代码、AGPLv3 只读语义不入库。
- **新增唯一篇目**：`docs/porting/openwar3/details/08-英雄训练与祭坛复活.md`（302 行，front matter 四字段、九段结构、6 张 mermaid 图与逐锚说明表；43 个上游文件 / 226 个固定提交锚 bad=0，本项目侧 17 文件 / 48 锚 bad=0）。
- **就地更新的索引登记**：`docs/porting/openwar3/00-索引.md` 篇目表 08 行与「最近索引登记」段；`docs/porting/00-索引.md` 目录清单两行与末段同步段；`docs/porting/comparison/00-索引.md` 本轮对照登记末条；`docs/porting/reports/00-索引.md` 第 46 条；`docs/INDEX.md:72` 由 `docs-owner` 追加 08 链接。01–07 篇目未动、不重编号。
- **门禁**：`python tools/scripts/check_porting_docs.py` → `files=34 violations=0 selftest=ok`（29/29），`index_orphan` / `porting_index_orphan` / `dead_link` 三类消项；tasks 全勾之后、归档之前由 `port-doc-syncer` 按 token 完成同步的登记已落在本小节。
- **边界**：`docs/porting/` 是 `docs/INDEX.md` 的 L3 推导层、非权威，不得覆盖 `CODEBUDDY.md` / `WC3-MELEE-RULES.md` / ADR / `openspec/specs`；`【待确认】` 三项与 `[待核]` 两类如实登记，08 篇 `status: 在写` 按 `docs/porting/00-索引.md:38` 约定保留、不改终态；真窗口人工验收由人工执行，AI 不代签。

## 源码分析同步

- **结论：已同步**。成文期四件套 `design.md` / `tasks.md` 引用 `crates/` 路径，故本 change 按 `verify_all.py::analysis_doc_sync_check()` 口径判为实现型 change；`crates/w3-core` 源码改动与 `docs/analysis/**` 锚平移发生在实施批次（提交 `6713ed5`，7 个 `crates/w3-core` 文件）。按 `docs/analysis/00-索引.md` 的 `F:` owner 映射命中 `core/` 分组：由 `analysis-doc-syncer` 回查 4 个变更源码文件，纯行号平移 **215 个锚**（143 个行号真实改变、88 个不同 (路径, 旧→新) 对、`difflib` equal 块逐行断言），并放行内容层刷新。
- **回写落点**：`docs/analysis/core/18-AI形状表与决策编排.md` 就地刷新为「英雄 / 训练 / 复活稳定尾段」结论（`push_build` 在 `run_build_loop` 后追加 `hero_training_commands` 四段、`DecisionView.training`、`Train` → 生产队列 → `complete_production` 闭环、`LearnAbility` / `ReviveHero` 既有命令面与 `pass_tag` 建造 pass 登记；六段 pass 顺序不变、施法单一接缝、`run_jass_ai` 仍优先、不新增权威态 / 命令变体 / 三版本号不变）；`docs/analysis/core/00-索引.md` 覆盖模块登记就地更新。
- **门禁**：`python tools/scripts/check_analysis_docs.py` → `files=49 violations=0 selftest=ok`（19/19）；`python tools/scripts/verify_all.py::analysis_doc_sync_check()` 为 True（只校验本小节存在且非空，结论真伪由 `critic` 复核）。
- **边界**：`docs/analysis/` 是 L3' 推导层、非权威；锚刷新不冒充新实现或人工验收，无篇目增删 / 改名 / `status` 迁移，`docs/INDEX.md` 逐文件登记无需同步；本同步批次（`analysis-doc-syncer` 只写 `docs/analysis/**`）不改 `crates/` / `openspec/` / `tools/scripts/` / `docs/porting/**`，第一批收口只改 `openspec/changes/ai-hero-and-training/` 内 `decision-memo.md` 与 `tasks.md`。

## 规格门

- status: approved
- fingerprint: 2aa2210ce836d5878fe3c34f2ae14724c5a36a5232bbc70e3b540ee1028dad16
- approved_by: 用户 2027-01-01 明确方向拍板「按上一轮方式新建总 change 开始实现，不要停，直到做完为止」+ 总纲 `ai-behavior-full-completion-milestone` 规格门通过（`critic` 第二轮复审 0 blocker、B1 与 R1–R5 全核销 + lead 拍板①互补口径 + 用户方向指令）；本子 change 按总纲 `tasks.md` §2 第 6 项与 `design.md`「子 change 序列的参考矩阵映射」编排，四件套按 `CODEBUDDY.md §8` 同一轮成文。
- date: 2027-01-01
- reason: 方向拍板与总纲规格门批准在先、子 change 成文在后；人工清单如实标注、`verify_all.py` 门禁不可省，子 change 实施与人工验收仍待后续批次。

## 验证记录

- **成文**：`openspec validate ai-hero-and-training` 与 `openspec validate --all` 通过、`python tools/scripts/check_encoding.py` 通过；`python tools/scripts/verify_all.py --fingerprint ai-hero-and-training` 实算指纹回填「## 规格门」，宿主机 Python 结构门禁通过；完整 `verify_all.py` 的 cargo 两步待 VM、由实施 / 收口批次回传输出，不冒充已跑。
- **主 specs 变化**：本批只成文、未归档、未合并 delta，主 `openspec/specs/` 无变化。
- **如实登记**：真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」。
- **实施与回归（VM 侧）**：`cargo fmt --all -- --check`=0；`cargo test -p w3-core --lib` 159 passed；`cargo test -p w3-core --test determinism -- --nocapture` 35 passed；`--test ai_hero_and_training` 8 passed；`ai_build_array_consumer` 6 / `ai_worker_assignment` 5 / `ai_casting_decision` 5 全绿；`cargo test --workspace` 全绿（含 doctests）；`python3 tools/scripts/verify_all.py` → `Verification OK`。lead 在三类文档落盘后的最终树（23 个改动文件全量同步 VM）复跑 `verify_all.py` 亦 `Verification OK`，覆盖 `critic` R3。
- **宿主机门禁**：`check_encoding.py` 1726 文件、`check_code_budget.py` 0 超标、`check_source_conventions.py` 465 文件、`check_commit_messages.py` 全绿；`check_porting_docs.py` / `check_analysis_docs.py` / `check_development_docs.py` 三知识库门禁 `violations=0`。
- **确定性口径**：三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 32/32/32 与 golden hash `0x2c8ca6a04f24c921` 沿用、不重取（`golden_hash` example 两次实跑一致）；本 change 不新增权威态字段，未 bump、未重取 golden hash。
- **形态① A-B 命令输出锚（`critic` R6 收口）**：缺陷 A（关掉 `enqueue_production` 的 `building_under_construction` 门让未完工建筑接受 `Train`）→ `unfinished_buildings_reject_train_with_ab_counterexample FAILED`、`reason=building_production_item_rejects_train`、`7 passed; 1 failed`，恢复后 8 passed；缺陷 B（把 `Train` 英雄目标换成 `defs.units()` 形状下标 / 合成 `DefId`）→ `reverse_validation_form_one_counterexamples FAILED`、`reason=truth_driven_training_targets left:[11,15,16] right:[12,15,16]`，另 3 项集成判红，恢复后 8 passed。形态①反例元断言（`crates/w3-core/tests/ai_hero_and_training.rs:939,905,611`）已满足 `CODEBUDDY.md §5` 二选一，不强制形态②。
- **已知限制 R4（critic）**：`design.md:5`「当前 30」属成文时点口径，实施期以 `crates/w3-core/src/snapshot.rs:340-341` / `packet.rs:163` 的 32/32/32 为准；本 change 未新增权威态字段故未 bump / 未重取 golden hash；规格锁定不改四件套、不重走规格门。
- **已知限制 R5（critic）**：`enqueue_production` 只查不扣 gold、`spawn_produced_unit` 只结算 `produced` / `supply_used` / `supply_cap`，决策侧用独立预算副本且 `push_army_training` 无 census / 队列判据；属既有权威行为口径缺口，本批零改动、测试只断言 `supply_used>=3` 与费用 / 人口 / 生产者能力 / tier 逐项拒单、未声称 gold 已扣减，与 `design.md` D1「只补真值、前置与决策落点」一致；留后续独立 change 收口，避免改既有 `Train` 事务语义 / 解锁规格门。
- **已知限制 R7（critic）**：`submit_revive` 无「祭坛施工中」门、仅 `crates/w3-core/src/ai_hero_training_rules.rs:295` 决策侧拦截，属既有权威缺口，登记备查。
- **已知限制 R8（critic）**：`crates/w3-core/src/ai_decision_pass.rs:494-500` `under_construction` 未过滤 `placement.owner`，因 `EntityId` 唯一且 `altars` / `barracks` 已按 target 过滤不致误拦，属投影精确性小项。
- **人工清单（仍待人工 / 待 VM）**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc；复活参数与造价 / 英雄技能数值 `[待核]` 按 ADR 0004 运行时注入，AI 不代签。「待确认项」两条按 `CODEBUDDY.md §10` 显式豁免至人工 / VM 执行，不把沉默当授权。
- **本批收口复核（第一批收口，宿主机）**：`openspec validate ai-hero-and-training --strict` → `Change 'ai-hero-and-training' is valid`；`openspec validate --all` → `Totals: 67 passed, 0 failed (67 items)`（仅存量 `Requirement text is very long` / `Purpose placeholder` WARNING，无 failed）；`python tools/scripts/check_encoding.py` → `Encoding check OK: 1726 text files checked`；`python tools/scripts/check_commit_messages.py` → `Commit messages OK: 21 checked`；`python tools/scripts/verify_all.py --fingerprint ai-hero-and-training` 实算仍 `2aa2210ce836d5878fe3c34f2ae14724c5a36a5232bbc70e3b540ee1028dad16`（四件套未解锁、规格门不重走）；Python 四项结构门禁 `decision_memo_check` / `spec_gate_check` / `rule_doc_sync_check` / `analysis_doc_sync_check` 全 OK。`tasks.md` §1 / §2 / §3 共 11/11 全勾（含双层 `- - [x] 2.1` / `- - [x] 2.2`），只翻复选框、双层列表形态与正文措辞一字不动。本批不归档、不动总纲 `ai-behavior-full-completion-milestone/tasks.md`，归档等待 lead 第二条指令；主 `openspec/specs/` 无变化（未合并 delta）。
