# Proposal

## Why

用户 2027-01-01 明确批评现有 AI 是残次品：「两个 AI 啥也没干，就 5 农民采集了一下金矿，没有新造农民去采集木头，没有新建祭坛、兵营等建筑，造好建筑后对应生产英雄、步兵等等一系列 AI 操作，AI 就做了 1%」；要求按 `openwar3` 固定提交 `f66d2830` 的源码设计用 Rust 完整实现经典 WC3 电脑 AI 的**真实玩法行为**，并沿用此前「新建一个总 change、多个子 change、中途不停直到总 change 归档」的历史模式（`ai-computer-full-completion-milestone` / `ability-full-completion-milestone` 等伞 change 先例）。实证缺口（`reference-researcher` 对照报告与本机只读核查）：`crates/w3-core/src/ai_decision_pass.rs:71-75` 的 `select_def` 按 `rank` 取模从全部 `defs.units()` 键（FNV 哈希序）挑 `DefId`、`:128` 用 `view.producers.first()` 选 EntityId 最小单位作生产者、`:79-93` 的 `push_gather` 只发 `Gather{mine:NONE}`、`:149-189` 的 `push_wave` 是 `SpawnWave` 计数器，六张 `ai_*_rules.rs` 只存 `code/kind/rank/帧数/倍率分子` 的中性形状；`Train` 无费用 / 人口 / 生产者能力校验、`tier_requirements` 实跑为空恒 true、`build_placement_check` 默认关闭，实跑每 4 帧刷 5 个随机 rawcode 实体堆在生产者坐标（EI 日志 1360 条 `model fallback`），不是祭坛 / 兵营 / 英雄 / 步兵。内核已有可用骨架（`Train` → `enqueue_production` → `UnitGameplayState.production` 队列 → `complete_production`、`Research`、`UpgradeTownHall`、`ReviveHero`、`PlayerEconomy.gold/lumber/supply_*`、`melee_mechanisms.gold_mine_*`、`AiState.targets` v30 多目标与四处同步），缺的是定义层真值、建筑放置 / 采木 / 编组权威态，以及把形状表换成真实决策器。业务规则 `R12.7`（AI 玩家全部功能属 1.0 必做、复用 `SetAi` / `run_ai` 命令面、不旁路写权威状态）、`R12.2`（只传玩家输入命令）、`R1.5`（采集）、`R3.2` / `R3.3`（维护费与采集效率）、`R4.1`（主基地 T1→T2→T3）、`R4.2`（祭坛召唤 / 复活英雄）、`R6.3`（英雄死亡与复活）、`R10.5`（迷雾权威态）、1.0 范围 `S1`（局域网联机对战含真人 VS AI 敌人玩家）是本 change 的需求源，`docs/references/WC3-MELEE-RULES.md` 为唯一权威；不做范围 N1–N6 不得纳入。阶段：P0–P6 已全部实施并归档（`CODEBUDDY.md §1`），本 change 属其后的 1.0 玩法真实行为收口，沿用既有 M6（`docs/roadmap/1.0-gameplay-milestones.md` §4）之后的地基、不新增 P 阶段 / 里程碑编号，且 M6 的 JASS 决策形态本批不改；相关 ADR 为 0001（资产与法律）、0002（确定性）、0003（1.0 范围）、0004（数值真值运行时读本机合法导出表）、0005（命令面 / proto 只追加 tag、旧版拒绝）。按 `reference-researcher` 正式参考对照报告，本总纲命中 `docs/references/UPSTREAM.md` 矩阵 T1–T7 全七类，T4 玩法语义主参考取 `openwar3`（MIT，固定提交 `f66d2830`）、优先级高于 `W3AndroidEngine`（AGPLv3 只读语义），逐锚结论见 `design.md`「## 参考项目对照」与「子 change 序列的参考矩阵映射」。**与 M6 / JASS 决策形态的关系（互补口径，规格门 `critic` B1 修订、lead 2027-01-01 拍板）**：`R12.7` 已拍板「完整 JASS VM + 触发器纳入 1.0，AI 决策器内部形态改为 JASS 脚本解释」覆盖六类行为（`docs/references/WC3-MELEE-RULES.md:253`、`docs/decisions/0003-scope.md:184-189` 第七次修订、`docs/roadmap/1.0-gameplay-milestones.md:27` 与 §4 M6 行、主 `openspec/specs/ai-player-lockstep/spec.md:89`、`openspec/specs/ai-jass-decisions/spec.md` 首条 requirement）；内核 `crates/w3-core/src/sim_match_world.rs:1553-1568` 的 `run_ai_decision_chain` 先判 `scripts.is_empty()`，注入脚本时由 `run_jass_ai`（`:1657-1698`）优先，缺源脚本才回落 `run_decision_pass`。本 11 项序列**只替换 `run_decision_pass` 形状表回落**（`crates/w3-core/src/ai_decision_pass.rs`）为真实 Rust 决策器与定义层真值 / 权威态，JASS 脚本注入时仍由 `run_jass_ai` 优先，M6 的 `jass-vm-triggers` / `ai-jass-decisions` capability 仍是六类行为契约；MUST NOT 新增第二决策源、MUST NOT 改 `R12.7` 已拍板的决策器内部形态，`WC3-MELEE-RULES.md` §15 / §0.2 N5 / 附录 R12.7 行 / `docs/roadmap` M6 行本批不改（复用上一轮归档伞 `openspec/changes/archive/2027-01-01-ai-computer-full-completion-milestone/design.md` K9 的同款措辞）。对确定性契约的影响：总纲成文不触碰 ADR 0002，但子 change 新增权威状态字段 MUST 四处同步（哈希 / 快照 / 恢复 / `first_difference()`）、三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 按实施时权威值递增一次（首批 30→31）全套、golden hash 重取、旧版拒绝与反向验证改坏验红；对资产合规的影响：数值真值一律运行时读本机合法导出表、不冻结编译期常量、不入库，`openwar3`（MIT）只用 Rust 重写等价逻辑、不复制 TypeScript 源文件，`W3AndroidEngine`（AGPLv3）只借鉴语义、不复制代码且不覆盖 `openwar3` 结论。

## What Changes

- **本 change 只做总纲**：定义「按 `openwar3` 源码设计用 Rust 完整实现经典 WC3 电脑 AI 真实玩法行为」的剩余功能分解、11 个子 change 序列、每批验收判据、总 change 归档条件与进度跟踪口径；MUST NOT 以总 change 自身的一条回归或形状表判据冒充 AI 行为已完整实现（沿用上一轮伞 change 方法与用户本次批评的可观测验收线）。
- **子 change 序列**（按依赖顺序逐个新建 / 实施 / 归档，共 **11 项**；`ai-ei-behavior-verification` 与 `ai-behavior-milestone-closure` 按「EI 实跑验收」与「三类文档同步 + 归档」拆为独立两项，理由见 `design.md` D2）：
  1. `ai-truth-definitions`：定义层真值注入（`UnitDef` 造价 / 生产表 / 食物、`hero_defs` / `altar_defs` / `town_hall_defs` / `tier_requirements`、`CoreUpgradeDef` 造价前置）→ **接线 `w3-content` 已有导出列**（`crates/w3-content/src/definitions.rs:212-239,466-490` 已进 `content_hash()`，不新增导出器）+ `w3-app::inject` 冻结 + `defs_hash` / `content_hash`；数值真值按 ADR 0004 运行时读本机合法导出表，不冻结编译期常量。
  2. `ai-build-placement-authority`：建筑放置命令面（`Train` 扩坐标或新变体，按 ADR 0005 只追加 tag）+ 建造占位 / 施工进度权威态 + 四处同步 + 三版本号按实施时权威值递增一次（首批 30→31）全套 + golden hash 重取、旧版拒绝与反向验证改坏验红；建筑未完工不得产兵。
  3. `ai-harvest-lumber`：采木命令变体（或 `Gather` 扩 wood / 资源点）+ 树木 / 木材工人权威态 + lumber 真实入账（`R1.5` / `R3.3`）+ 四处同步。
  4. `ai-build-array-consumer`：四族有序建造表 + `census` + `runBuildLoop`（运行预算、首个买不起的行 halt）+ `setProduce` 四分派 + `placeStructure`，替换 `ai_decision_pass.rs` 的形状表决策器。
  5. `ai-worker-assignment`：累积有序采集切片（金 / 木）+ 维修 crew 优先占名额 + 工人稳定调度（按 `PlayerId` / `EntityId` 稳定序）。
  6. `ai-hero-and-training`：英雄池 / 祭坛 / 兵营 → 出英雄、技能点学习、步兵与远程兵、英雄复活（`R4.2` / `R6.3`）；建筑未完工不得产兵。
  7. `ai-research-and-tiers`：攻防升级真实 ID + 费用 / 前置 + 主基地 T2 / T3 升级 + tier 链（`R4.1`），替换 `tier_requirements` 恒 true。
  8. `ai-captain-and-waves`：captain 四态机 + 六级 `pickTarget` ladder + 编组 / 进攻 / 撤退权威态 + 复用既有内部接缝（`assign_move` / `chase_target` / `order_attack`），替换 `SpawnWave` 计数器。
  9. `ai-difficulty-behavior`：三档行为差异（Easy 建表短一截 / 升级只 1 级 / 塔与二英雄跳过 / 首波延迟，Insane 存款翻倍与 `bypassFog` 真正影响经济，`bypassFog` 只作基于 `R10.5` 权威迷雾分槽的只读知识门），四族策略按席位真实族码查表。
  10. `ai-ei-behavior-verification`：EI 地图实跑验收（能看见农民造出祭坛 / 兵营、建筑完工后出英雄和步兵、工人分去采木头、军队出动的完整 AI 行为链），真窗口 / VM 日志证据由人工 / VM 给结论、AI 不代签。
  11. `ai-behavior-milestone-closure`：三类文档同步收口（规则 / 移植 / 源码分析）+ 主 specs 合并核对 + 总 change 归档。
- **承重口径**：`R12.7` / §0.3 T5 已拍板「各端 `run_ai` 重算、AI 决策 MUST NOT 注入联机 `CommandBatch`、AI 席位由冻结开局命令指定」不得改成 host 权威侧命令下发；本序列只替换 `run_decision_pass` 形状表回落，JASS 脚本注入时仍优先 `run_jass_ai`、不新增第二决策源、不改 `R12.7` 已拍板的 JASS 决策形态；新增权威状态字段 MUST 按 `CODEBUDDY.md §5` 四处同步并按实施时权威值递增一次（首批 30→31）三版本号全套、golden hash 重取、旧版拒绝、反向验证改坏验红，首批未新增字段按「内核零改动不 bump」口径；ADR 0004 数值真值运行时读本机合法导出表、不冻结编译期常量；ADR 0005 命令面 / proto 只追加 tag、旧版拒绝。数值真值 `[待核]` 只留给需本机导出表核对与真窗口人工验收两类，能自查的参考项目机制 / 顺序结论一律 `[已核]` + `路径:行号` 锚。
- **验收线**：EI 地图实跑要能看见农民造出祭坛 / 兵营、建筑完工后出英雄和步兵、工人分去采木头、军队出动；不得用形状表、源码级判据或 `model fallback` 计数冒充（用户本次批评的可观测行为）。
- **归档条件**：11 个子 change 全部归档并合并主 specs、总纲 tasks 全勾、EI 实跑行为链证据、`cargo test -p w3-core --test determinism` 与 `cargo test --workspace` 全绿、三类文档同步结论齐全、`WC3-MELEE-RULES.md` 附录覆盖判定按人工拍板升级、真窗口 `8.x` 人工清单与 CI 双平台 / 双平台 golden hash 比对由人工 / VM 给出结论后，才归档本总 change；AI 不代签人工验收。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`：以总纲 requirements 记录「AI 真实玩法行为的子 change 序列与进度跟踪」「总 change 归档条件与 EI 可观测验收」两条；不改既有 28 条 requirement 语义，具体实现型 requirements 由各子 change 的 delta 提供。

## Impact

- 本 change 只写 `openspec/changes/ai-behavior-full-completion-milestone/` 四件套 + `decision-memo.md` 与后续进度勾选；不写 Rust 源码、工具脚本、CI 或 `docs/**`，不改主 specs 正文（由子 change 归档时合并），不做 git 提交与归档。
- **命令面 / 协议**：子 change 2 / 3 扩 `Train` 坐标与 `Gather` wood / 资源点变体，按 ADR 0005 只追加 proto tag、旧版拒绝；`crates/w3-net/src/proto/w3net.proto:355-360` 的 `GameplayTrain` 仅 3 字段 + `reserved 4 to 8`，扩字段只能从 **tag 9** 起，并联动 `hash_gameplay_command`（`gameplay.rs:2253`）/ `validate_gameplay_entities`（`:2575`）/ `apply_gameplay`（`sim_match_world.rs:511`）/ `payload.rs:361,365,689` 双向穷尽映射 / `packet.rs:148` `PROTOCOL_VERSION` 与 `VersionMismatch`；AI 决策仍 MUST NOT 注入联机 `CommandBatch` / 回放字节（R12.2 / R12.7 / §0.3 T5），`openwar3` 的 host 权威侧命令下发明确不借鉴。
- **权威态与版本代价**：建筑占位 / 施工进度、树木 / 木材工人、编组 / 进攻 / 撤退等新增权威态 MUST 进 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION`（当前 30，首批新增字段后升 31、后续按实施时权威值递增）定义的快照、恢复与 `AiState::first_difference()`；三版本号按实施时权威值递增一次（首批 30→31）全套、golden hash 按新实现重取、旧版拒绝、反向验证改坏验红、重跑 `tests/determinism.rs` 与双平台离线 golden hash 逐字节比对由各子 change 承担。
- **定义层**：`w3-content` 导出列 + `w3-app::inject` 冻结 + `defs_hash` / `content_hash` 同源核对；数值真值按 ADR 0004 运行时读本机合法导出表、不冻结编译期常量、不入库（ADR 0001 零资产）。
- **文档与门禁**：三类文档同步结论由子 change 各自承担、总 change 收口时汇总；`verify_all.py` 的 Python 部分、三个知识库门禁、决策纪要 / 规格门 / 规则文档同步 / 源码分析同步；`cargo fmt` / `cargo test` 由各子 change 在 Debian13 VM 侧执行并回传结论（`CODEBUDDY.md §9` 串联）。
