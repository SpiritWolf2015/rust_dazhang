# 决策纪要 — ai-behavior-full-completion-milestone（伞 change 总纲）

> 取料纪律：基于仓库 artifacts 与本轮用户明确指令回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产或本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。

## 拍板决策

- **P1 用户 2027-01-01 明确批评并要求完整实现经典 WC3 电脑 AI 的真实玩法行为，沿用伞 change 方法**（锚：本会话用户消息「两个 AI 啥也没干，就 5 农民采集了一下金矿，没有新造农民去采集木头，没有新建祭坛、兵营等建筑，造好建筑后对应生产英雄、步兵等等一系列 AI 操作，AI 就做了 1%」，以及 team-lead 转交的本轮指令「按 `openwar3` 源码设计用 Rust 完整实现经典 WC3 电脑 AI 的真实玩法行为、新建总 change 由后续多个子 change 逐个实施、最后归档」；历史模式锚 `openspec/changes/archive/2027-01-01-ai-computer-full-completion-milestone/decision-memo.md:5`、`openspec/changes/archive/2027-01-01-ability-full-completion-milestone/proposal.md`；`CODEBUDDY.md §8 / §9`）：本 change 定位为**子 change 总纲 / 伞 change**，只定义剩余功能分解、11 个子 change 序列、每批验收判据、归档条件与进度跟踪口径；由子 change 逐个实施、最后归档总 change。范围依据为 1.0 范围 `S1`、`R12.7` 与 ADR 0003 第一次修订（AI 玩家全部功能纳入 1.0）。**被否备选**：① **继续用形状表冒充实现**（`select_def` 按 rank 取模、`SpawnWave` 计数器、六张中性形状规则表）→ 否，用户本次批评的就是「AI 做了 1%」的可观测行为缺口，形状表、源码级判据或 `model fallback` 计数都不得冒充验收；② **改成 host 权威侧命令下发** → 否，`R12.7` / §0.3 T5 已拍板「各端 `run_ai` 重算、AI 决策 MUST NOT 注入联机 `CommandBatch`、AI 席位由冻结开局命令指定」；③ **不 bump 三版本号偷偷加权威态** → 否，`CODEBUDDY.md §5` 规定新增权威字段 MUST 四处同步且 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 30→31 全套、golden hash 重取、反向验证改坏验红；④ 把 11 类行为塞进一个实施型 change → 否，代码预算 / 规格锁定 / 逐批验收不允许，且用户明确沿用伞 change 模式；⑤ 提前归档或 AI 代签人工验收 → 否，与「做完总 change 归档为止」及 `CODEBUDDY.md §10` 人工独占相悖。
- **P2 子 change 划分为 11 项并按依赖顺序实施**（锚：本 change `proposal.md`「## What Changes」、`design.md` D2 与「## 参考项目对照」；team-lead 2027-01-01 确认「认可拆成 11 项（1–9 不变，10 = `ai-ei-behavior-verification` EI 实跑验收，11 = `ai-behavior-milestone-closure` 三类文档同步 + 归档）」）：1–9 为定义层真值 / 建筑放置权威态 / 采木 / 建造表消费 / 工人调度 / 英雄与训练 / 研发与 tier / captain 与波次 / 三档差异；第 10 项把 EI 实跑行为链验收单列、第 11 项把三类文档同步与归档收口单列，理由为验收型与文档同步型 change 的性质 / owner 边界不同且 1.0 验收线须独立可核。每类独立走四件套 + 规格门 + Rust 实现 + CPU 回归 + 形态①反向验证 + 三类文档同步结论并归档；总纲 `tasks.md` §2 逐项跟踪，不以总 change 自身回归冒充子模块完成。
- **P3 确定性口径沿用已拍板结论**（锚：`docs/references/WC3-MELEE-RULES.md:61` §0.3 T5 2026-12-06 拍板记录、`:253` `R12.7`、`openspec/specs/ai-player-lockstep/spec.md` 首条 requirement、`openspec/changes/archive/2026-12-06-p25-lan-seat-ownership/decision-memo.md` 规格门 P3 / Q1）：AI 决策在 `w3-core` 既有 `run_ai` 各端按整数帧确定性重算、经 `validate_gameplay_command` 同一校验门、MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源或随机流；`openwar3` 的 authority-side 命令下发口径只借「同一校验门、无旁路」，不借「注入」。
- **P4 验收线以 EI 可观测行为为准**（锚：本会话用户批评原文；本 change `specs/ai-player-lockstep/spec.md`「总 change 归档条件与 EI 可观测验收」requirement；team-lead 2027-01-01 转交的措辞收紧要求）：EI 地图实跑 MUST 能看见农民造出祭坛 / 兵营、建筑完工后出英雄和步兵、工人分去采木头、军队出动；MUST NOT 用形状表、源码级判据或 `model fallback` 计数冒充。CPU 回归 / 离屏截图 / 同机结果不得冒充「规则已完整实现 / 已人工验收」。
- **P5 参考优先级与事实来源边界**（锚：`docs/references/UPSTREAM.md:101`（矩阵 T4）、`:104`（T7）、`:122-128`（参考优先级）、`CODEBUDDY.md §1 / §9`）：T4 玩法语义主参考取 `openwar3`（MIT，固定提交 `f66d2830`），`W3AndroidEngine`（AGPLv3）只作补充且优先级更低、只借鉴语义不复制代码；WC3 业务规则仍以 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值仍按 ADR 0004 运行时读本机合法导出表、不冻结编译期常量；`openwar3` README / docs 自述结论不作本项目已验证事实。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 用户本轮批评与方向指令为明确拍板记载、不拿沉默当授权；历史伞 change 模式沿用 | 本会话 2027-01-01 用户消息（team-lead 转交）；`CODEBUDDY.md §8 / §9`；`openspec/changes/archive/2027-01-01-ai-computer-full-completion-milestone/decision-memo.md:5` |
| C2 | 现有 AI 是形状表驱动：`select_def` 按 rank 取模、`producers.first()` 选生产者、`push_gather` 只发 `Gather{mine:NONE}`、`push_wave` 是 `SpawnWave` 计数器；六张 `ai_*_rules.rs` 只存中性形状 | `crates/w3-core/src/ai_decision_pass.rs:71-75,79-93,128,149-189`；`crates/w3-core/src/ai_{build_order,captain,casting,difficulty,economy,insane}_rules.rs`；EI 日志 1360 条 `model fallback`（team-lead 转交的实证结论，非可复核落盘日志；由第 10 项 EI 实跑日志替换，不冒充已落盘证据） |
| C3 | 内核已有可用骨架，缺的是定义层真值 / 放置 · 采木 · 编组权威态 / 真实决策器 | `crates/w3-core/src/sim_match_items_faction.rs:74`（`enqueue_production`）、`crates/w3-core/src/sim_match_world.rs:1392`（`complete_production`）、`crates/w3-core/src/gameplay.rs:1704`（`UnitGameplayState`）、`:1786`（`PlayerEconomy`） |
| C4 | 新增权威状态字段 MUST 四处同步（FNV-1a 哈希 / 快照 / 恢复 / `first_difference()`）并三版本号按实施时权威值递增一次（首批 30→31）全套、golden hash 重取、旧版拒绝、反向验证改坏验红（首批未新增字段按「内核零改动不 bump」口径） | `CODEBUDDY.md:50-56`（§5）；`crates/w3-core/src/snapshot.rs:310-311`（`SNAPSHOT_VERSION` / `SIM_VERSION` = 30）；`docs/decisions/0002-determinism.md`；`crates/w3-core/tests/determinism.rs` |
| C5 | AI 决策 MUST NOT 注入联机 `CommandBatch`；命令面 / proto 只追加 tag、旧版拒绝；AI 席位由冻结开局命令指定 | `docs/references/WC3-MELEE-RULES.md:61,248,253`；`openspec/specs/ai-player-lockstep/spec.md`；`docs/decisions/0005-*.md`；`openspec/changes/archive/2026-12-06-p25-lan-seat-ownership/decision-memo.md` |
| C6 | 数值真值运行时读本机合法导出表、不冻结编译期常量、不入库；只读参考不复制代码（AGPLv3 席位仅借鉴语义） | `docs/references/WC3-MELEE-RULES.md:380`；`docs/references/UPSTREAM.md:88`；`docs/decisions/0004-*.md`；`docs/decisions/0001-license.md`；`CODEBUDDY.md §6`；`docs/references/UPSTREAM.md:9-15,122-128` |
| C7 | `openwar3` 固定提交 `f66d2830` 的真实机制锚（四族有序 buildSequence / runBuildLoop / census / setProduce / harvest 切片 / captain ladder / 三档差异 / 世界侧状态）可作设计来源，且优先级高于 `W3AndroidEngine`；正式报告判 T1–T7 全命中，锚 MUST 用固定提交行号、不用工作树行号 | `docs/references/UPSTREAM.md:11,15,98-104,110,113,122-128`；本 change `design.md`「## 参考项目对照」K1–K17 与「子 change 序列的参考矩阵映射」（逐条 `openwar3/<path>:<行号>`，固定提交 `f66d2830`）；`reference-researcher` 正式参考对照报告（team-lead 2027-01-01 转交） |
| C8 | 玩法需求源与规则编号：`R12.7` / `R12.2` / `R1.5` / `R3.2` / `R3.3` / `R4.1` / `R4.2` / `R6.3` / `R10.5`，1.0 范围 `S1`；N1–N6 不得纳入 | `docs/references/WC3-MELEE-RULES.md:25,107,135,137,145,147,171,231,248,253`；`CODEBUDDY.md §9`「WC3 业务规则基线」 |
| C9 | 总纲只编排、不写 Rust / 不改主 specs 正文；具体实现型 requirements 由子 change delta 提供 | 本 change 四件套；`openspec/config.yaml` 的 `rules.specs`；`openspec/changes/archive/2027-01-01-ai-computer-full-completion-milestone/proposal.md:9,37` |
| C10 | 11 个子 change 全部归档 + 总纲 tasks 全勾 + EI 可观测验收线达标 + 人工清单由人工 / VM 给结论后才归档总 change | `CODEBUDDY.md §3 / §9 / §10`；本 change `specs/ai-player-lockstep/spec.md`、`tasks.md §3` |
| C11 | 真窗口人工验收 / CI 双平台 / 双平台 golden hash / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签；`[待核]` 只留数值真值与人工验收两类 | `CODEBUDDY.md §3 / §10`；`docs/references/WC3-MELEE-RULES.md` §13.7 / §14 |
| C12 | 协议硬约束：`GameplayTrain` 仅 3 字段 + `reserved 4 to 8`，扩字段只能从 tag 9 起；联动哈希 / 校验 / 应用 / payload 双向穷尽映射 / `PROTOCOL_VERSION` 与 `VersionMismatch`；ADR 0005 §3 只追加、旧版明确拒绝、无兼容垫片 | `crates/w3-net/src/proto/w3net.proto:355-360`；`crates/w3-core/src/gameplay.rs:2253,2575`；`crates/w3-core/src/sim_match_world.rs:511`；`crates/w3-net/src/error.rs:18`；`docs/decisions/0005-*.md` §3；正式参考对照报告要点 4 |
| C13 | 定义层是「接线已有导出列」而非新增导出器：`w3-content` 导出列已进 `content_hash()`、`FrozenDefinitions` 槽位已进 `compute_defs_hash`，缺的是内核字段与 `w3-app::inject` builder 链 | `crates/w3-content/src/definitions.rs:212-239,466-490,2338-2345,2448`；`crates/w3-core/src/gameplay.rs:333-341,385-389,435-439,606-625`；`crates/w3-app/src/inject.rs:382-390,449-459,469-534`；正式参考对照报告要点 3 |
| C14 | `openwar3` 的 host 权威侧命令注入明确不借鉴；Computer+ 原创数值与 README / docs 自述一律 `[待核]`，不得当经典真值、不得据此声称 ADR 0002 跨平台确定性达成 | `docs/references/WC3-MELEE-RULES.md:61`；`openwar3/src/ai/aiPlayer.ts:68,1382`（固定提交 `f66d2830`）；`openwar3/src/ai/plus/profile.ts:20-22`；`docs/references/UPSTREAM.md:104,114`；正式参考对照报告第六节 |
| C15 | `R12.7` 已拍板「完整 JASS VM + 触发器纳入 1.0、AI 决策器内部形态为 JASS 脚本解释」覆盖六类行为；内核 `run_ai_decision_chain` 先判 `scripts.is_empty()`，注入脚本时仍优先 `run_jass_ai`，缺源脚本才回落 `run_decision_pass`；本序列只替换该形状表回落、不新增第二决策源、不改已拍板形态（互补口径，规格门 `critic` B1 修订、lead 2027-01-01 拍板选①） | `docs/references/WC3-MELEE-RULES.md:253`；`docs/decisions/0003-scope.md:184-189`；`docs/roadmap/1.0-gameplay-milestones.md:27` §4 M6 行；主 `openspec/specs/ai-player-lockstep/spec.md:89`；`openspec/specs/ai-jass-decisions/spec.md` 首条 requirement；`crates/w3-core/src/sim_match_world.rs:1553-1568,1657-1698`；`openspec/changes/archive/2027-01-01-ai-computer-full-completion-milestone/design.md` K9 |

## 被否方向台账

- **R1 继续用形状表 / `SpawnWave` 计数器 / `model fallback` 计数冒充真实 AI 行为**：否，用户本次批评即针对该缺口，验收线按可观测 EI 行为链判定（P4）。
- **R2 改为 host 权威侧 AI 命令下发、其余端重放**：否，`WC3-MELEE-RULES.md:61` §0.3 T5 已拍板「各端 `run_ai` 重算 + 同步规则」，`R12.7` / `R12.2` 明确命令帧只承载玩家输入。
- **R3 新增权威态却不 bump 三版本号 / 不进哈希与快照 / 不重取 golden hash**：否，`CODEBUDDY.md §5` 硬门禁与 ADR 0002 / ADR 0005。
- **R4 把 `openwar3` 的 TypeScript 实现或 `W3AndroidEngine`（AGPLv3）Java 代码复制进 `crates/`**：否，只用 Rust 重写等价逻辑、AGPLv3 席位只读语义（ADR 0001 / `UPSTREAM.md` 参考优先级）。
- **R5 把四族建造表 / 三档倍率 / 造价真值冻结成编译期常量**：否，ADR 0004 运行时读本机合法导出表、进 `defs_hash` / `content_hash`，数值真值 `[待核]`。
- **R6 用 `W3AndroidEngine` 的结论覆盖 `openwar3`**：否，`UPSTREAM.md:122-128` 优先级裁决，本总纲 T4 命中以 `openwar3` 为主参考。
- **R7 把 EI 实跑验收与归档收口合并为一项、或以 CPU 回归代签真窗口验收**：否，team-lead 2027-01-01 确认拆成 11 项且验收线独立可核；`CODEBUDDY.md §10`。

## 待确认项（如实标注，不冒充已拍板）

- **【待确认】数值真值 `[待核]`**：四族建造行 / 生产表 / 造价 / 食物 / 攻防升级 ID / 主基地 T2·T3 前置 / 三档倍率与波次帧 / 采集切片人数等数值真值，由 `content-owner` + 人工用**本机合法导出表**（SLK / MiscGame / 导出 JSON）核对，按 ADR 0004 经 `w3-app::inject` 冻结进 `defs_hash` / `content_hash` 后运行时读取，不冻结进编译期玩法常量、不入库；写清「谁（`content-owner` + 人工）、用什么（本机合法导出表与 `cargo run -p w3-content --example load_export`）、怎么消（核对列名 / 枚举 / 计数并回写子 change 1 的核对结论）」。AI 不代签。
- **【待确认】协议 bump 判定**：子 change 2 建筑放置命令面形态（`Train` 扩坐标或新变体）与子 change 3 采木命令面形态（`Gather` 扩 wood / 资源点或新变体）二选一，由各子 change 规格门按 ADR 0005「只追加 tag、旧版拒绝」与实际需要拍板；若新增权威运行态字段则 MUST 三版本号按实施时权威值递增一次（首批 30→31）全套、golden hash 重取、旧版拒绝、反向验证改坏验红，未新增字段按既有「内核零改动不 bump」先例处理，不静默放宽。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律待人工 / VM；`WC3-MELEE-RULES.md` 附录覆盖判定升级属人工拍板；EI 实跑行为链证据由人工 / VM 给结论、AI 不代签。
- **【待确认 · 参考缺口 1】四族有序建造顺序 / 数量 / tier 门槛的真值口径**：`openwar3/src/ai/plus/` 是自研 tuning（`plus/profile.ts:20-22`），经典脚本在玩家本机 `Scripts\*.ai`、按 ADR 0001 零资产不入库；由人工以本机合法导出表核对并拍板真值口径，不臆造经典结论（正式报告「四、参考缺口」、`UPSTREAM.md:114`）。
- **【待确认 · 参考缺口 2】建筑放置点 / 采木往返的权威态字段与命令面形态**：扩 `Train` 坐标 vs 新 `Build` 变体、lumber 目标类型，参考项目无本项目契约答案；由子 change 2 / 3 规格门按 ADR 0005 与 `CODEBUDDY.md §5` 拍板并回到用户确认，不静默选定。
- **【待确认 · 参考缺口 3】固定提交与本地 HEAD 漂移是否升级**：`openwar3` 工作树 `9eea70c3` / `vera20k` `722ba174bb` 与 `UPSTREAM.md:11,15` 固定提交 `f66d2830` / `305ea3a75` 已漂移；按 `UPSTREAM.md:17,118-120` 归 `docs-owner` 维护、由人工拍板是否升级，本总纲一律按现有固定提交行号书写锚、不擅自升级。
- **【待确认 · 决策器形态是否前提翻转】**：规格门 `critic` B1 给出二选一，lead 2027-01-01 已拍板选「①互补」——本序列只替换 `run_decision_pass` 形状表回落，JASS 脚本注入时仍优先 `run_jass_ai`，不改 `R12.7` 已拍板形态（见 C15），本批不改 `WC3-MELEE-RULES.md` §15 / §0.2 N5 / 附录 R12.7 行 / `docs/roadmap` M6 行。若用户后续明确拍板「以 Rust 决策器为唯一形态」即属「②前提翻转」，须由人工拍板并同步 ADR 0003 修订记录 / `WC3-MELEE-RULES.md` §15 · §0.2 N5 · 附录 R12.7 行 / `docs/roadmap` M6 行，不静默改规则；由 `critic` 与人工核对，不拿沉默当授权。
- **参考缺口处理口径**：以上三项按 `UPSTREAM.md:114`「触发时机」第 5 条与 team-lead 2027-01-01 转交的正式参考对照报告如实登记、回到用户拍板，不臆造结论；`design.md`「## 参考项目对照」的「参考缺口登记」小节与「子 change 序列的参考矩阵映射」表已同步落地，正式报告到达前按转交实证结论成文不算 blocker（team-lead 2027-01-01 确认）。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 11 个子 change 全部归档并合并主 specs、总纲 `tasks.md` §1 / §2 / §3 全勾。
3. EI 实跑行为链证据、`cargo test -p w3-core --test determinism`、`cargo test --workspace`、`cargo fmt --all -- --check`、三个知识库门禁与 `verify_all.py` 全绿。
4. 待确认项已清空或显式豁免；人工清单如实标注、AI 不代签；不以「预设问题问完 / 问了 N 轮」当收敛。

## 规则文档同步

- 本批为总纲成文、不新增玩法实现：**无需同步** `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 附录「规则 → 实现覆盖对照」/ 参考项目数量（依据：本 change 只写 `openspec/changes/ai-behavior-full-completion-milestone/` 四件套与 `decision-memo.md`，不改条文、不改实现状态、不改参考项目数量）。结论由 `tools/scripts/verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核；各子 change 与第 11 项收口按 `CODEBUDDY.md §9`「规则文档同步」正式规则各自给出结论，附录覆盖判定升级由人工拍板。**`R12.7` 现状是否需同步：本批无需同步**——互补口径（C15）下规则条文未变：「AI 决策器内部形态为 JASS 脚本解释」仍是已拍板形态，本序列只替换形状表回落、不改 §0.2 N5 / §15 / 附录 R12.7 行 / M6 行；若将来发生形态翻转（见「待确认项」）才须同步上述文档并回到人工拍板。

## 移植文档同步

- 本批**未触及** `docs/porting/**`：总纲成文只写本 change 目录内文件，不新增 / 编辑推导层篇目；按 `openspec/config.yaml` 的 `rules.tasks` 豁免口径「未触及 / 未同步写明依据」登记。`reference-researcher` 参考对照报告与 `openwar3-archaeologist` 考古对照报告的结论由各子 change 按上游 token `openwar3` 经 `port-doc-syncer` 完成移植文档契约与同步（details 条目 / 最近索引 / 对照表回写、就地更新、编号不重排），并把「## 移植文档同步」结论写进各自 `decision-memo.md`；第 11 项收口时汇总，不把推导层结论写成权威事实。

## 源码分析同步

- 本批**不触及 `crates/**` 实现、无需落盘** `docs/analysis/**`：总纲成文只写本 change 目录内文件，`design.md` 虽引用 `crates/` 路径作承重约束锚（故 `verify_all.py::analysis_doc_sync_check()` 会按实现型 change 判结构门禁），但不新增 / 编辑源码分析篇目、不产生新的 `crates/<path>:行号` 篇目锚；按豁免口径登记「无需同步 + 依据」。各子 change 实现后按 `docs/analysis/00-索引.md` 的 `F:` owner 映射（主要 `core/` 分组、`crates/w3-core/src/ai*.rs` 与 `w3-content` / `w3-app` 新增列）与 `docs/INDEX.md` 逐文件登记，各自完成七段结构篇目 / 分组索引 / 逐锚说明表回写并给出「## 源码分析同步」结论，第 11 项收口时汇总；不拿沉默当已同步。

## 规格门

- status: approved
- fingerprint: 629748873763b7433d2f0f3dcd91d2b5bb49bd6fba3678b6e37e6ba916105c89
- approved_by: 用户（2027-01-01 本会话明确批评「AI 就做了 1%」并要求按 `openwar3` 源码设计用 Rust 完整实现经典 WC3 电脑 AI 真实玩法行为、沿用「新建一个总 change、多个子 change、做完归档」的历史模式；以本轮指令为明确方向拍板记载；**规格门批准依据**：`critic` 第二轮复审通过（0 blocker、B1 与 R1–R5 全核销）+ lead 2027-01-01 拍板①互补口径 + 用户本轮明确方向指令「按上一轮方式新建总 change 开始实现，不要停，直到做完为止」；用户方向拍板在先、`critic` 复审结论在后，符合 `CODEBUDDY.md §9` 规格门流程，四件套按 §8 同一轮成文并同步回查，人工清单如实标注与 `verify_all.py` 门禁不可省，不写成 AI self-approve）
- date: 2027-01-01
- reason: 用户本轮批评与方向指令为明确拍板记载、不拿沉默当授权；`reference-researcher` 正式参考对照报告（team-lead 2027-01-01 转交）判 T1–T7 全命中，结论落进 `design.md`「## 参考项目对照」K1–K17 与「子 change 序列的参考矩阵映射」表，固定提交单点锚逐条 `git show` 复核，三条参考缺口如实登记回到用户拍板；四件套按 `CODEBUDDY.md §8` 同一轮回查后重算指纹回填。子 change 实施、EI 实跑验收与人工验收仍待后续批次，`critic` 规格门审查要点见交付报告。规格门修订记录（2027-01-01）：按 `critic` 规格门报告（1 blocker + 5 residual）与 lead 拍板，修 B1（补「与 M6 / JASS 决策形态的关系」互补口径，五份同步登记，选①不选②前提翻转）、R1（三版本号统一为「按实施时权威值递增一次（首批 30→31）」、tasks 2.3 / 2.8 补 bump 与 golden hash 重取）、R2（tasks §3 增决策源唯一与 R1.4 可执行验证核对）、R3（验证记录如实登记宿主机 cargo 两步待 VM）、R4（design 澄清 K7 / K11 / K17 `[已核]` 语义）、R5（C6 锚改 `:380` / `UPSTREAM.md:88`、EI 日志保持来源标注）；四份按 `CODEBUDDY.md §8` 同步回查、重算指纹回填；本轮规格门**已由 `critic` 第二轮复审重走并通过**（0 blocker），批准依据为 `critic` 复审结论 + lead 拍板①互补口径 + 用户方向指令，不写成 AI self-approve、也不是待人工批准。
- 规格门复审后 residual 收口修订记录（2027-01-01）：按 `critic` 第二轮复审的 3 项措辞级 residual 与 lead 拍板收口 S1（验证记录末句改为「正式报告结论已落地并回填指纹」）、S2（approved_by / reason 补 `critic` 复审通过 + lead 拍板①互补口径 + 用户方向指令为批准依据，明确本轮规格门已由复审重走并通过、非 AI self-approve）、S3（tasks 1.2 验证列改为宿主机 Python 结构门禁 + 指纹一致、完整 `verify_all.py` 由 VM 回传并按 3.2 核对）；memo 与 tasks 同步回查、重算指纹回填，`critic` 两轮复审已用满、明确这 3 项不构成再阻塞，无需第三轮。

## 验证记录

- **总纲成文**：`openspec validate ai-behavior-full-completion-milestone`（含 `--strict`）与 `openspec validate --all` 通过、`python tools/scripts/check_encoding.py` 通过；`python tools/scripts/verify_all.py --fingerprint ai-behavior-full-completion-milestone` 实算指纹回填「## 规格门」；**宿主机侧仅 Python 结构门禁通过**——单独执行 `verify_all.py` 的 `asset_scan` / `decision_memo_check` / `spec_gate_check` / `rule_doc_sync_check` / `analysis_doc_sync_check` / `development_doc_sync_hint` 与三个知识库脚本全 OK。完整 `python tools/scripts/verify_all.py` 在宿主机 `[check] cargo fmt` 因无 cargo 抛 `FileNotFoundError` 中断（`verify_all.py:404`），`cargo test --workspace` 与其后的 openspec / 资产 / 三类同步结构门禁**全部未执行**，不冒充已跑；按既定分工 **cargo 两步待 VM**，VM 侧完整门禁输出由实施 / 收口批次回传后再登记，不代签。正式参考对照报告结论**已按 `CODEBUDDY.md §8` 同步回查四份并落地**（T2 / T5 / T6 与矩阵映射表、固定提交单点锚、协议硬约束、三条参考缺口），新指纹已实算回填（见「## 规格门」修订记录）。
- **主 specs 变化**：本批只成文、未归档、未合并 delta，主 `openspec/specs/` **无变化**；主 specs 由各子 change 归档时合并。
- **进度登记**：11 个子 change 的完成情况由 `tasks.md` §2 逐项勾选；未完成项一律保持未勾选、不冒充完成。
- **如实登记**：真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签（`CODEBUDDY.md §10`）；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」。
