# 决策纪要 — ai-worker-assignment

> 取料纪律：基于仓库 artifacts 与本轮用户明确指令回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产或本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 序列第 5 项承接工人调度，总纲规格门已通过 | `openspec/changes/ai-behavior-full-completion-milestone/tasks.md` §2 |
| C2 | 现有决策器以 `producers.first()` 选生产者、六张形状表只存中性形状 | `crates/w3-core/src/ai_decision_pass.rs:128,71-75` |
| C3 | 固定提交锚与 buildPass 顺序可核验 | `openwar3/src/ai/human.ts:341-350`；`aiPlayer.ts:1861-1943,2250-2313`；`index.ts:248-266`（`f66d2830`）；`UPSTREAM.md:101,110` |
| C4 | 互补口径与不可移动实体边界 | `crates/w3-core/src/sim_match_world.rs:1553-1568`；`WC3-MELEE-RULES.md:107,137`；`openspec/specs/ai-player-lockstep/spec.md` |

**实施期现状翻转与锚刷新（2027-01-02，`critic` 代码门 R4；只追加不改原文）**：C2 描述的是**成文期 `HEAD(d583749)` 基线缺口**——`git show d583749:crates/w3-core/src/ai_decision_pass.rs` 的 `:128` 为 `view.producers.first()` 选生产者、`:71-75` 为 `select_def` 按合成等级形状取模（六张形状表只存中性形状）；该锚可作「为什么决定」的成文期证据（`git show <commit>:<path>` 可打开），**不再作实施后现状锚**。本子 change 实施前 `HEAD(bbf976d)`（子 change 1–4 已归档）的 `:71-75` 已为 `shaped_race_code` 合成形状族码映射、`:128` 为 `push_build` 循环闭合，`producers.first()` 字面由子 change 4 消除（当前 `Grep` 全 `crates/w3-core/src/` 仅余 `ai_decision_pass.rs:13` / `ai_worker_assignment_rules.rs:319` 注释与 `ai_worker_assignment_rules_tests.rs:346,363` 形态①反例文字）；实施后（当前工作树）`:128` 为 `match pass.pass`、`:71-75` 为 `DecisionView` 字段（`harvesting_workers` / `wave_id` / `build_input`），即 `critic` 所指锚漂移。实施后真实锚逐条 `Grep` 核实：`crates/w3-core/src/ai_decision_pass.rs:106`（`push_economy` 一次纯函数调度）、`:124`（`accumulate_harvest_plan`）、`:126`（`assign_workers`）、`:127`（`ECONOMY_PASSES` 稳定序）、`:316`（`decision_view` 只读投影）；`crates/w3-core/src/ai_worker_assignment_rules.rs:71`（`WORKER_SLICE_SEMANTICS`）、`:103`（`REPAIR_CREW_RULES`）、`:139`（`HarvestPlan`）、`:163`（`plan_is_wellformed`）、`:177`（`accumulate_harvest_plan`）、`:273`（`movable_workers`）、`:324`（`assign_workers`）。**停止条件 1 结论**：C2 的「现状」被本 change 有目的地消除（正是本子 change 要消除的缺口），C1 / C3 / C4 锚仍成立、无一条被证伪，**不构成拍板决策 / 规格门被证伪**；本注记只追加 `decision-memo.md` 正文，C2 原文与成文期锚一字不动、四件套一字未动、指纹 `dcb74957…` 未解锁、无需重走规格门。

## 拍板决策（含被否备选与理由）

- **P1 按序列第 5 项做累积有序切片与维修优先调度**（锚：总纲 `proposal.md` 子 change 5、正式参考对照报告 T4 / T7）：稳定 `EntityId` 序、整数帧、不新增随机流。被否：defs 哈希序随意取工人（形状表残留）；维修放在切片之后。
- **P2 只读复用既有工人权威态**（锚：`CODEBUDDY.md §5`、`openspec/config.yaml` context）：被否：另立第二套工人状态（唯一状态所有者）。

## 被否方向台账

- **R1 继续用形状表 / `SpawnWave` 计数器 / `model fallback` 计数冒充真实 AI 行为**：否，用户本次批评即针对该缺口；验收线按可观测 EI 行为链判定。
- **R2 改成 host 权威侧 AI 命令下发或改 `R12.7` 已拍板 JASS 脚本解释形态**：否，`WC3-MELEE-RULES.md:61` §0.3 T5 与 `:253` 已拍板口径；本 change 只替换 `run_decision_pass` 形状表回落（互补口径）。
- **R3 新增权威态却不四处同步 / 不按实施时权威值递增一次 bump 三版本号 / 不重取 golden hash**：否，`CODEBUDDY.md §5` 硬门禁与 ADR 0002 / ADR 0005。
- **R4 复制参考项目代码或把其自述结论当经典真值**：否，ADR 0001 / ADR 0004 与 `UPSTREAM.md:122-128` 参考优先级。

## 待确认项（如实标注，不冒充已拍板）

- **【待确认】数值真值 `[待核]`**：切片人数 / 维修名额 / 采集效率由 `content-owner` + 人工用本机合法导出表核对后按 ADR 0004 运行时注入、不冻结编译期常量。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 一律待人工 / VM；本 change 不代签。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；`tasks.md` §1 / §2 / §3 全勾、三类文档同步结论齐全。
3. 不以「预设问题问完 / 问了 N 轮」当收敛。

## 规则文档同步

- **已同步（2027-01-02 第一批收口）**：本 change 触及玩法实现（`crates/w3-core/src/ai_worker_assignment_rules.rs`、`ai_decision_pass.rs` 的经济三段），按 `WC3-MELEE-RULES.md` §14 第 2 条 / 第 5 条与 `CODEBUDDY.md §9`「规则文档同步」正式规则，在 `docs/references/WC3-MELEE-RULES.md:571` §15 追加「2027-01-02（AI 行为总纲子 change 5 工人调度规则文档同步核对）」条目（就地追加、不重排编号），并在附录「规则 → 实现覆盖对照」R1 / R3 / R12 三行末列就地补进展登记：R1 仍 `已落地（CPU 回归）`、R3 与 R12 仍 `部分落地`，三态原样不动、只登记实现覆盖进展不升级判定。
- **条文不动**：规则条文与 `R-x.y` 编号未变、M6 JASS 形态未改、`S1`–`S6` 与 `N1`–`N6` 范围 / §13.7 现状 / 参考项目数量仍五个不动；`design.md` / `proposal.md` / spec delta 引用 `R12.7` / `R1.5` / `R3.3` / `R3.2` / `R1.4` / `S1` 只作需求依据与核对锚，金矿 / 树木 / 主基地等建筑与资源点 MUST NOT 响应 `Move`（`R1.4`）。
- **如实登记**：CPU 回归 / 规则模块接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」；采集效率 / 每趟收益 / 切片阈值 / crew 名额倍率等数值真值仍 `[待核]`，按 ADR 0004 由 `content-owner` + 人工用本机合法导出表核对后运行时注入、不冻结编译期常量；真窗口 `8.x` 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、AI 不代签（`CODEBUDDY.md §10`）。
- **门禁与复核**：`python tools/scripts/verify_all.py::rule_doc_sync_check()` 返回 True（只校验小节存在且非空，`task 3.1`）；结论语义真实性（是否真同步、是否把规则编号引用冒充已实现、真窗口人工清单是否未标通过）由 `critic` 清单第 13 项内容层复核。

## 移植文档同步

- **本次 change 是否触及 `docs/porting/**`：触及，已同步（2027-01-02 第一批收口）。** 按 `CODEBUDDY.md §9` 串联「一次参考对照 → 考古对照 → 移植文档同步」与 `openspec/config.yaml:50-63` token→目录映射，上游 token **`openwar3`**（`docs/references/UPSTREAM.md:15`，固定提交 `f66d2830`，MIT）→ `docs/porting/openwar3/`，横向 K4 补 `godot_warcraft3`（`18b7a70`，T3）；玩法 / 技能语义主参考按 `UPSTREAM.md`「参考优先级」取 `openwar3`，优先级高于 `W3AndroidEngine`（AGPLv3，仅借鉴语义、禁止复制代码），不跨 token 堆放。
- **回写落点（逐条仓库相对路径）**：新增唯一篇目 `docs/porting/openwar3/details/07-工人采集切片与维修调度.md`（299 行，front matter 四字段 `status` / `owner` / `token` / `updated`、九段结构、6 张 mermaid 图与逐锚说明表、50 个唯一上游锚 / 100 行号 `git show f66d2830:<path> | nl -ba` 实测 bad=0、本项目侧 43 锚 bad=0）；就地更新 `docs/porting/openwar3/00-索引.md` 篇目表 07 行与「最近索引登记」段、`docs/porting/00-索引.md` 目录清单两行与末段同步段、`docs/porting/comparison/00-索引.md` 本轮对照登记末条、`docs/porting/reports/00-索引.md` 第 45 条；`docs/INDEX.md:72` 由 `docs-owner` 就地追加 07 链接，01–06 未动、不重编号、只增不覆盖。
- **验证与登记**：`python tools/scripts/check_porting_docs.py` `files=33 violations=0 selftest=ok`（29/29）、`index_orphan` / `porting_index_orphan` / `dead_link` 消项；由 `port-doc-syncer` 按 token 在 `task 3.3` 的 tasks 全勾之后、归档之前完成 details 条目 / 最近索引 / 对照表回写并回填本结论。
- **推导层边界与缺口口径**：`docs/porting/**` 属 L3 推导层、非权威，不覆盖 `CODEBUDDY.md` / `WC3-MELEE-RULES.md` / ADR / 主 `openspec/specs`，不复制 TypeScript 代码；`docs/porting/openwar3/details/07-工人采集切片与维修调度.md:277` 的 `【待确认】` 三项（不作弊 AI 论证前提 / `REPAIR_HALL_CREW` 口径差 / 合成中性切片阈值与 crew 名额）与 `[待核]` 两类（数值真值 / 真窗口人工验收 · CI 双平台）如实登记，本文件「## 待确认项」两项不冒充已清空，不把推导层结论写成权威事实、不代签人工验收。

## 源码分析同步

- **本次 change 是否触及 `crates/**`：触及，已同步（2027-01-02 第一批收口）。** 按 `docs/analysis/00-索引.md` 的 `F:` owner 映射命中 `core/` 分组（`owner: sim-owner`，`crates/w3-core/`），由 `analysis-doc-syncer` 回查 5 个变更源码文件，锚为纯行号平移（97 处锚 / 37 个不同锚串，经 `difflib` equal 块逐行断言）。
- **回写落点**：放行内容层刷新 `docs/analysis/core/18-AI形状表与决策编排.md` 为新经济调度结论——`push_economy` 一次纯函数调度 → `HarvestPlan` 累积有序金 / 木切片 → 维修 crew 先占名额 → 稳定 `EntityId` 序填充 → 按 `ECONOMY_PASSES` 稳定序落 `Gather` / `HarvestLumber`；六段稳定 pass 顺序不变、`run_ai_casting` 单一接缝、JASS 注入仍 `run_jass_ai` 优先，不新增第二决策源 / 权威态字段 / 帧阶段 / 随机流 / 命令变体，三版本号 32/32/32 与 golden hash `0x2c8ca6a04f24c921` 沿用。就地更新 `docs/analysis/core/00-索引.md` 覆盖模块登记与 4 篇 `updated` 到 2027-01-02。
- **验证与复核**：`python tools/scripts/check_analysis_docs.py` `files=49 violations=0 selftest=ok`（19/19）、`verify_all.py::analysis_doc_sync_check()` True（结构门禁，`task 3.2`）；结论语义真实性由 `critic` 内容层复核。
- **推导层边界**：`docs/analysis/` 属 L3' 推导层、非权威，锚刷新不冒充新实现或人工验收；本批无篇目增删 / 改名 / `status` 迁移，`docs/INDEX.md` 无需同步（逐文件登记未变）。

## 规格门

- status: approved
- fingerprint: dcb7495782d2334fbc2e5481adee0313108a1d915df987fa800572fea89a584d
- approved_by: 用户 2027-01-01 明确方向拍板「按上一轮方式新建总 change 开始实现，不要停，直到做完为止」+ 总纲 `ai-behavior-full-completion-milestone` 规格门通过（`critic` 第二轮复审 0 blocker、B1 与 R1–R5 全核销 + lead 拍板①互补口径 + 用户方向指令）；本子 change 按总纲 `tasks.md` §2 第 5 项与 `design.md`「子 change 序列的参考矩阵映射」编排，四件套按 `CODEBUDDY.md §8` 同一轮成文。
- date: 2027-01-01
- reason: 方向拍板与总纲规格门批准在先、子 change 成文在后；人工清单如实标注、`verify_all.py` 门禁不可省，子 change 实施与人工验收仍待后续批次。

## 验证记录

- **成文**：`openspec validate ai-worker-assignment` 与 `openspec validate --all` 通过、`python tools/scripts/check_encoding.py` 通过；`python tools/scripts/verify_all.py --fingerprint ai-worker-assignment` 实算指纹回填「## 规格门」，宿主机 Python 结构门禁通过；完整 `verify_all.py` 的 cargo 两步已由 VM 侧实施 / 收口批次回传（见下条）。
- **本批实施与回归（VM / 宿主机回传）**：VM 侧 `cargo fmt --all -- --check` 退出码 0、`cargo test -p w3-core --lib` 156 passed、`cargo test -p w3-core --test determinism -- --nocapture` 35 passed、`cargo test -p w3-core --test ai_worker_assignment` 5 passed、`cargo test --workspace` 全绿 176 条 ok、`python3 tools/scripts/verify_all.py` `Verification OK`（lead 独立同步后复跑亦 OK）；宿主机 `python tools/scripts/check_encoding.py` 1722、`check_code_budget.py` 0 超标（462 files）、`check_source_conventions.py` 462、`check_commit_messages.py` 全绿；三知识库门禁 `check_porting_docs.py`（33 / 0）、`check_analysis_docs.py`（49 / 0）、`check_development_docs.py`（6 / 0）violations=0。
- **确定性与版本口径**：三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 32/32/32 与 golden hash `0x2c8ca6a04f24c921` 沿用、不重取（本 change 不新增权威态字段，`CODEBUDDY.md §5` / ADR 0002 / ADR 0005）；双同源实例逐帧哈希 / 快照 / `first_difference()` 一致、维修 crew 先占名额、稳定 `EntityId` 序、不可移动实体不进 `Move`、`run_jass_ai` 优先不双跑、决策不进帧流。
- **形态① A-B 改坏验红（实施证据）**：缺陷 A（`producers.first()` 形状表选人接回 `movable_workers`）→ `cargo test -p w3-core --test ai_worker_assignment` `1 passed; 4 failed`（`reason=gold_slice_filled_after_repair_crew` / `reason=stable_entity_id_order_after_append` / `reason=producers_first_defect_is_red` / `reason=decision_pass_fixture_is_observable`）、`--lib ai_worker_assignment_rules` `1 passed; 4 failed`；缺陷 B（`accumulate_harvest_plan` 末尾反转切片顺序）→ 集成 `1 passed; 4 failed`（`reason=fixed_plan_must_pass`）；还原后 5/5 全绿。按 `CODEBUDDY.md §5`「回归测试反向验证」证明旧形状表 / 缺陷态必失败、新实现必通过。
- **形态① A-B 命令输出锚（`critic` 清单 11③ / `CODEBUDDY.md §5`）**：缺陷 A 下 `cargo test -p w3-core --test ai_worker_assignment` 输出 `1 passed; 4 failed`（上列 4 个 `reason=`）、`cargo test -p w3-core --lib ai_worker_assignment_rules` 输出 `1 passed; 4 failed`；缺陷 B 下 `cargo test -p w3-core --test ai_worker_assignment` 输出 `1 passed; 4 failed`（`reason=fixed_plan_must_pass`）；还原缺陷后同两条命令 5/5 全绿。形态①「测试内构造反例并加元断言防退化」二选一已由 `crates/w3-core/src/ai_worker_assignment_rules_tests.rs:346`（`reverse_validation_form_one_counterexamples`）与 `crates/w3-core/tests/ai_worker_assignment.rs` 的缺陷态必红满足，**不强制形态②**；上列 A-B 对照输出只作额外留痕，不冒充人工验收。
- **成文时点版本口径（`critic` 代码门 R5，清单 7）**：`design.md:5`「当前 30」与 `proposal.md:26` / `design.md:60`「首批 30→31 + golden hash 重取」属**成文时点口径**（当时按 `CODEBUDDY.md §5` 的权威值推演新增权威态字段时的处置预案），与现行 32/32/32 不一致；**不得就地改四件套**（`status: approved` 规格锁定，改则须按 `CODEBUDDY.md §9` 重走规格门）。实施期权威值以 `crates/w3-core/src/snapshot.rs:340-341`（`SNAPSHOT_VERSION` / `SIM_VERSION` = 32 / 32）与 `crates/w3-net/src/packet.rs:163`（`PROTOCOL_VERSION` = 32）为准；本 change 只读复用既有工人权威态、**未新增权威态字段**，故按「内核零改动不 bump」口径未 bump 三版本号、未重取 golden hash，`0x2c8ca6a04f24c921` 沿用（ADR 0002 / ADR 0005）。
- **本批收口校验**：`openspec validate ai-worker-assignment --strict` 与 `openspec validate --all` 通过、`python tools/scripts/verify_all.py --fingerprint ai-worker-assignment` 仍为 `dcb7495782d2334fbc2e5481adee0313108a1d915df987fa800572fea89a584d`（规格门未解锁）；宿主机 Python 四项结构门禁 `decision_memo_check` / `spec_gate_check` / `rule_doc_sync_check` / `analysis_doc_sync_check` 全 OK；`tasks.md` §1 / §2 / §3 共 11 项全勾（含 `- - [x] 2.1` / `- - [x] 2.2` 双层列表），`TASKS_CHECKBOX_RE` 归一化后不改变四件套指纹。
- **主 specs 变化**：本批（成文 + 实施 + 第一批收口）未归档、未合并 delta，主 `openspec/specs/` 无变化；归档由后续指令承接。
- **如实登记**：真窗口 `8.x` / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签；采集效率 / 每趟收益 / 切片阈值 / crew 名额倍率 `[待核]` 按 ADR 0004 运行时注入；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」。
