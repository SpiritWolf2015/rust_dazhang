---
status: 在写
owner: port-doc-syncer
token: openwar3
updated: 2027-01-02
---

# 10 captain 状态机与六级目标阶梯（`attackPass` / `pickTarget` / `CaptainState`）

> 本文件是 [`docs/INDEX.md`](../../../INDEX.md) 权威等级表的 **L3 推导层、非权威**，只记录对 `openwar3` 固定提交 `f66d2830`（`docs/references/UPSTREAM.md:15`，MIT，矩阵 T4 玩法 / 技能语义主参考 + T7，参考优先级高于 `W3AndroidEngine`）的**只读考古推导、对照与取舍**，不覆盖 `CODEBUDDY.md` / `docs/references/WC3-MELEE-RULES.md` / ADR / `openspec/specs/`。总入口 [`../../00-索引.md`](../../00-索引.md)，token 索引 [`../00-索引.md`](../00-索引.md)，参考对照底稿 `openspec/changes/ai-captain-and-waves/design.md:46-55`，横向对照目录 [`../../comparison/00-索引.md`](../../comparison/00-索引.md)。全部上游锚写 `openwar3/<path>:<行号>` / `rts_kernel_cs/<path>:<行号>` / `vera20k/<path>:<行号>`，由本机 checkout 的 `git show f66d2830:<path> | nl -ba` / `git show edb8790:<path> | nl -ba` / `git show 305ea3a75:<path> | nl -ba` 逐锚实测可打开（本轮 67 处上游锚区间逐锚实测 `bad=0`），不沿用旧提交行号、不按已前进的工作树 HEAD `9eea70c3` 取行号（`docs/references/UPSTREAM.md:38`）；图按符号名定位、行号只作复核入口（`docs/porting/00-索引.md:71-75`）。MIT 与 GPLv3 单向兼容，按 ADR 0001 2026-12-26 复核记录允许用 Rust 重写等价逻辑、不复制 TypeScript / C# 源文件、不引入依赖 / 子模块（`docs/decisions/0001-license.md:17,59`）。K2 对照项目 `rts_kernel_cs`（`edb8790`，`docs/references/UPSTREAM.md:99`，MIT，矩阵 T2 移动 / 寻路 / 编队 / 帧阶段）、K4 对照 token `vera20k`（`305ea3a75`，`docs/references/UPSTREAM.md:11`，GPLv3 + Section 7 只读不复制故附加条款不进入，矩阵 T1 确定性内核 / 全状态哈希 / 帧编排，`docs/references/UPSTREAM.md:98`）按既有 token→目录映射登记；`W3AndroidEngine`（AGPLv3，`docs/references/UPSTREAM.md:14`）本主题无新命中、只作既有边界参考且优先级低于 `openwar3`（`docs/references/UPSTREAM.md:122-128`）。

## 1. 背景

伞 change `ai-behavior-full-completion-milestone` 第 8 项子 change `ai-captain-and-waves` 的 `tasks.md` §3.3 要求按上游 token `openwar3` 完成 details 条目 / 最近索引 / 对照表回写（`openspec/changes/ai-captain-and-waves/tasks.md:19`）。本篇回答四个上游结构问题：**单个 captain 的四态机与六级 `pickTarget` 短路阶梯怎样驱动军队真实出动且名额不被采集计划抢回、编队落点 / 网格 A* / 帧阶段只读视图在哪一层对照、敌方扩张与塔的「不作弊」只读知识门如何与迷雾权威态共存、以及全状态哈希 / 帧编排结论为何只作设计对照**；对应 `openspec/changes/ai-captain-and-waves/design.md:52-55` 的 K1 / K2 / K3 / K4 结论。业务规则仍以 `docs/references/WC3-MELEE-RULES.md` 的 `R12.7` / `R12.2` / `R1.4` / `R10.5` / `S1` 与 §0.3 T5 为唯一权威（`docs/references/WC3-MELEE-RULES.md:59,61,231,253`），数值真值仍运行时读玩家本机合法导出表（ADR 0004）；`openwar3` README / docs 自述与 Computer+ 原创数值（`openwar3/src/ai/plus/profile.ts:20-23`）一律不作本项目已验证事实（`docs/references/UPSTREAM.md:46,106`）。K2 属矩阵 T2 编队 / 寻路边界、K4 属 T1 内核确定性 / 全状态哈希边界（`docs/references/UPSTREAM.md:98,99`），按既有 token→目录映射登记，不改权威矩阵。

### 1.1 一图速览（先看这张，再看分图）

`[已核]` 图 1.1 把全篇串起来：三条独立时钟的 `tick(dt)` 把 `attackIn` 到期的 `attackPass` 派给单组 captain（`openwar3/src/ai/index.ts:206-242,272-291`），`tickIdle` 先 `setupForce` 再调 `pickTarget` 并 `setMode("forming")`（`openwar3/src/ai/index.ts:294-333`），六级 ladder 于 `:346-404` 按短路次序选目标，本项目以 `captain_plan` → `apply_captain_plan` 纯函数计划 + 唯一权威结算点承接（`crates/w3-core/src/ai_decision_pass.rs:198-216`；`crates/w3-core/src/sim_match_captain.rs:235`）。

```mermaid
flowchart LR
  CLOCK["tick: buildIn / attackIn / castIn 三条独立时钟"]
  PASS["attackPass: waveDelay 与 townThreatened 前置"]
  MODE["switch mode: idle / forming / attacking / home"]
  IDLE["tickIdle: firstWaveReady 与 setupForce"]
  PICK["pickTarget: 六级短路阶梯加 BaseFallback"]
  FORM["tickForming: 按 assaultRows 名额集结点名"]
  ATTACK["tickAttacking: readiness 与 reissueIn"]
  HOME["tickHome: allHome 与 REGROUP_HP_FRACTION"]
  OUR["captain_plan 纯函数计划"]
  SETTLE["apply_captain_plan 唯一权威结算点"]
  STATE["CaptainState 四处同步"]
  CLOCK --> PASS --> MODE
  MODE --> IDLE --> PICK --> FORM --> ATTACK --> HOME
  PICK -.->|"只借阶梯短路次序"| OUR
  FORM -.->|"只借占名额语义"| OUR
  OUR --> SETTLE --> STATE
```

| 图节点 / 边 | 对应符号 | 上游锚 | 状态 |
|---|---|---|---|
| 三条时钟与 attack pass | `tick(dt)` / `attackIn` / `attackPass` / `waveDelay` | `openwar3/src/ai/index.ts:206-242,272-291` | `[已核]` |
| 四态分派 | `CaptainMode` / `switch (b.mode)` | `openwar3/src/ai/index.ts:89-120,285-291` | `[已核]` |
| 前置与阶梯 | `tickIdle` / `setupForce` / `pickTarget` | `openwar3/src/ai/index.ts:294-333,335-345,346-404` | `[已核]` |
| 编组 / 进攻 / 归巢 | `tickForming` / `tickAttacking` / `tickHome` | `openwar3/src/ai/index.ts:417-456,458-489,491-512` | `[已核]` |
| 本项目纯函数计划 | `captain_plan` / `apply_captain_plan` | `crates/w3-core/src/ai_decision_pass.rs:198-216`；`crates/w3-core/src/sim_match_captain.rs:235` | `[取舍]` |
| 本项目权威态 | `CaptainState` / `CAPTAIN_HASHED_FIELDS` | `crates/w3-core/src/ai_captain_state.rs:23,82,90` | `[取舍]` |

## 2. 结论

`[已核]` **K1：captain 是单组四态机，六级 `pickTarget` ladder 是「波次为了什么」的稳定短路次序，captain 占名额让采集计划不抢回军队**：`CaptainMode` 只有 `idle` / `forming` / `attacking` / `home` 四值，`Brain` 把 `members` / `modeTimer` / `targetId` / `prepared` / `flags` / `retreating` 收在一个对象里（`openwar3/src/ai/index.ts:89-120,165-186`）；`attackPass` 先扣 `waveDelay`、`townThreatened()` 命中即 `defend()` 并 return，再按 `switch (b.mode)` 分派四个 `tick*`（`openwar3/src/ai/index.ts:272-291`；`:514-533`）；`tickIdle` 由 `firstWaveReady` 与 `script.setupForce` 作前置、`forceLevel` 派生 `maxCreeps` / `minCreeps`、`attackFlags` 落 `b.flags`，再 `pickTarget` 与 `setMode(b, "forming")`（`openwar3/src/ai/index.ts:294-333`）。`pickTarget` 的注释自述是 `SingleMeleeAttack`（`common.ai` 2135–2268）的 ladder，六层按 `needsExp` → `expansionFoe` → 拒敌扩张（`isTowered` + `expSeen` 耐心计数 + 白天 / 攻城 `canSiege`）→ `enemyBase` 主基地 → `minCreeps` 窗口 `creepCamp` → `majorOk` 主要营地 → 次要营地，末项 `enemyBase` 兜底（`openwar3/src/ai/index.ts:335-345,346-404`；`openwar3/docs/melee-ai.md:189-205`）；`captainHeld` 由 `ai.captainHeld = members` 与采集链共享同一个 `Set`，`spokenFor` 判据让 `applyHarvest` / `trainUnits` 跳过已被 captain 占用的单位，避免「undead computer marches its attack ghouls back into the forest the moment it musters them」（`openwar3/src/ai/index.ts:155-157`；`openwar3/src/ai/aiPlayer.ts:289,300-304,1865-1880,2479-2481`）。`ATTACK_PERIOD = 1` / `BUILD_PERIOD = 2` 是浮点秒，`tick(dt)` 三条独立时钟各扣 `dt`（`openwar3/src/ai/index.ts:33,35,37-45,206-242`）。

`[已核]` **K2：编队落点 / 网格 A* / 帧阶段与只读视图是 `rts_kernel_cs` 自有的模块所有权契约，只借形状不借 C# 实现**：`FRAMEWORK.md` 的模块表把 `UnitOrderBook` / `GroupPlanningQueue` / `GroupPlanningJob` / `MovePathPlanner` 的独占状态与 `RtsMatch` 的协调职责分开，`AdvanceGroupPlanning` 仅在就绪后求解落点、每帧至多一次完整提交（`rts_kernel_cs/docs/FRAMEWORK.md:7-22,41-48`）；`MOVEMENT.md` 的群体段落写 `MoveGroup` 以冻结 `MovementDefinition` 与 `FormationKind` 提交、内核按确定性最小平方距离匹配分配稳定理想落点、八格局部调整、八向最短路径否则 A*、固定列预算 / 每帧一计划提交（`rts_kernel_cs/docs/MOVEMENT.md:73-81`）；`NAVIGATION.md` 写 `GridPathfinder.FindPath` / `clearanceCells` Chebyshev 方形净空 / 路径只读返回 / 状态哈希覆盖导航与待执行命令（`rts_kernel_cs/docs/NAVIGATION.md:7-13,32,36-40`）；`MOVEMENT.md` 的「内部状态边界」与「读取数据的所有权」把 `ReadMoveOrders` / `ReadUnitOrders` / `ReadGroupPlans` / `ReadEntities()` 定为独立只读结果，宿主不得跨 `Step` 保留枚举器或反写对局（`rts_kernel_cs/docs/MOVEMENT.md:98-113,17-21,34-36`）。矩阵 T2 明写「`double` 数值路线与『不承诺跨平台确定性』不采用（ADR 0002）；C# 实现不复制」（`docs/references/UPSTREAM.md:99`；`rts_kernel_cs/docs/MOVEMENT.md:71`）。

`[已核]` **K3：「不作弊」与迷雾只读知识门只放宽两问，本项目 `bypassFog` 不反写 `R10.5` 权威迷雾分槽**：`docs/melee-ai.md` 写 `MELEE_INSANE` 在五个脚本文件里只出现于常量声明、insane 跑的是同一建造序与同一攻击 ladder，其两项差别在引擎侧——存款双倍（`SimWorld.setHarvestBonus` 在交付时）与 `AiPlayer.knows` 无条件通过（`openwar3/docs/melee-ai.md:246-263`）；`knows` 只放宽「敌方扩张是否可见」与「该扩张是否有塔」两问，敌方主基地与野怪营地是开局交给每个 melee 玩家的地图数据、不经迷雾（`openwar3/src/ai/aiPlayer.ts:376-393,415-425`；`openwar3/src/ai/aiPlayer.ts:2640-2654,2656-2664,2624-2638`）。`docs/melee-ai.md` 的「Where it runs, and why it cannot cheat」进一步写 AI 只在 host 权威侧跑一次、每个决策都经与人类点击相同的 `RtsController.execute` 门、且不触碰 `SimWorld.random()` 而用自有 Park–Miller 流（`openwar3/docs/melee-ai.md:509-522`）。本项目 `R10.5` 已拍板迷雾为 `w3-core` 按玩家视角分槽的**权威状态**、MUST 进状态哈希 / 快照 / `first_difference()` / 恢复、表现层只读消费且 MUST NOT 反写或另立第二套网格（`docs/references/WC3-MELEE-RULES.md:59,231`）；故 `bypassFog` 只能经 `LadderKnowledge` / `bypass_fog_admits` 作只读知识门（`crates/w3-core/src/ai_captain_state_rules.rs:184-208,297-305`；`crates/w3-core/src/sim_match_captain.rs:1-21`）。

`[已核]` **K4：全状态哈希 / 帧编排只作设计对照，ADR 0002 契约一律不触碰**：`vera20k` 的 `VERSION` 先于 payload 解码的 `peek` 版本拒绝门禁、`FrameInfo` / `FrameInfoCompareGate` 带内比较、`CHECKSUM_INTERVAL` 采样与 `LAYER_RULES` 依赖纪律是一套自有 lockstep 工程实践（`vera20k/services/relay-protocol/src/envelope.rs:9,29,160-161`；`vera20k/src/sim/command_queue/checksum.rs:17,97,155,228`；`vera20k/services/relay-protocol/src/sequenced.rs:56-58`；`vera20k/src/architecture_guards.rs:27-40`），`src/net/` 为目录级对照锚（`docs/references/UPSTREAM.md:98`）；RA2 专属格式 / 数值不作 WC3 事实来源，本项目以 `docs/decisions/0002-determinism.md` 的 Q47.16 定点数 / 30 Hz 整数帧 / `ExecuteFrame → PlayerId → Sequence → Arrival` 排序 / FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照与 `docs/decisions/0005-protobuf-payload.md:34-44` 的 canonical 线格式为准。

`[取舍]` **本项目 v33 承接只借「四态机 + 六级 ladder 短路 + 占名额 + 只读知识门」的形状，权威态另立 `CaptainState`**：`ai_captain_state_rules.rs` 是纯函数规则层，`CAPTAIN_PHASES` 的 `Held` / `Assemble` / `Attack` / `Retreat` 四态显式 `code()` / `from_code()` 编码，`CAPTAIN_PHASE_CLOCKS` 由 `attack_period_frames()` 整除派生 `phase_frames`、`captain_wave_due` / `next_phase` 只读稳定布尔判据（`crates/w3-core/src/ai_captain_state_rules.rs:31-32,34-40,42-54,90-112,114-149,151-182`）；`CAPTAIN_LADDER_LEVELS = 6` 配 `LadderBuckets` 七桶 / `step_admitted` / `expansion_is_known` / `pick_target` / `TargetPick` / `BaseFallback` 按 `TARGET_LADDER` 稳定序短路（`crates/w3-core/src/ai_captain_state_rules.rs:184-208,210-272,274-338`；`crates/w3-core/src/ai_captain_rules.rs:37-53,64-94`）；`CaptainState` 是唯一权威容器、`CAPTAIN_HASHED_FIELDS` 九枚独立诊断名进 `hash` / `first_difference`（`crates/w3-core/src/ai_captain_state.rs:22-33,77-85,87-135`）；`apply_captain_plan` / `advance_captain_waves` 是唯一权威结算点，复用既有 `assign_move` / `chase_target` / `order_attack` 内部接缝与 `movable_selection` 同源判据（`crates/w3-core/src/sim_match_captain.rs:235,295,1-21`）。稳定序 `PlayerId` → `EntityId` → `DefId` → camp 由 `stable_candidates` 显式排序，全整数帧、无 `f32` / `f64` / 墙钟 / 第二决策源 / 随机流；三版本号 32→33 全套同步、旧 v32 快照 `UnsupportedVersion` / 网络包 `VersionMismatch` 明确拒绝（`crates/w3-core/src/snapshot.rs:355-361`；`crates/w3-net/src/packet.rs:173`）。以上只作对照登记，**不作 WC3 玩法 / 数值 / 规则事实来源、不冒充「`R-x.y` 已实现」**（`docs/references/WC3-MELEE-RULES.md:61`；`docs/porting/00-索引.md:87`）。

`[待核]` 只留两类并写清「谁、用什么、怎么消」（`CODEBUDDY.md §3`）：① **数值真值**（ladder 阈值 / 相位帧数 / 编组名额倍率 / 波间隔与首波延迟，`openwar3/src/ai/index.ts:33,35,37-45`；`crates/w3-core/src/sim_match_captain.rs:33-41`）由 `content-owner` + **人工**用玩家本机合法导出表与原版客户端 tooltip / 实战观测核对后按 ADR 0004 运行时注入、不冻结进编译期常量；② **真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 / `cargo test -p w3-core --test determinism`** 由**人工 / VM**逐项给结论，AI 不代签（`openspec/changes/ai-captain-and-waves/tasks.md:15-17,23`）。`[已核]` 只表示固定提交锚可打开 + 上游自身机制已读，不冒充本项目已验证事实或 WC3 规则 / 数值真值（`docs/porting/00-索引.md:58-67`）。

## 3. 关键类

| 类 / 模块 | 职责 | 上游锚 | 状态 |
|---|---|---|---|
| `index.ts`：调度器 | `tick(dt)` 三条独立时钟 / `buildPass` / `attackPass` | `openwar3/src/ai/index.ts:15-24,206-242,248-266,272-291` | `[已核]` |
| `index.ts`：`Brain` / `CaptainMode` | 四态 `idle` / `forming` / `attacking` / `home` 与 `members` / `flags` 字段形状 | `openwar3/src/ai/index.ts:89-120,165-186` | `[已核]` |
| `index.ts`：四个 `tick*` | `tickIdle` / `tickForming` / `tickAttacking` / `tickHome` | `openwar3/src/ai/index.ts:294-333,417-456,458-489,491-512` | `[已核]` |
| `index.ts`：`pickTarget` | 六级 `SingleMeleeAttack` 短路 ladder 与 `BaseFallback` | `openwar3/src/ai/index.ts:335-345,346-404` | `[已核]` |
| `index.ts`：出动与收束 | `issueAttack` / `endWave` / `setMode` / `prune` / `readiness` / `defend` | `openwar3/src/ai/index.ts:514-533,551-571,573-586,588-606` | `[已核]` |
| `aiPlayer.ts`：占名额与知识门 | `captainHeld` / `spokenFor` / `harvestPlan` / `knows` / `detects` / `bypassFog` | `openwar3/src/ai/aiPlayer.ts:289,300-304,322,376-393,395-425` | `[已核]` |
| `aiPlayer.ts`：ladder 判据 | `expansionFoe` / `enemyExpansion` / `isTowered` / `enemyBase` / `creepCamp` / `assaultRows` | `openwar3/src/ai/aiPlayer.ts:1750-1757,2479-2481,2624-2638,2640-2654,2656-2664,2666-2700` | `[已核]` |
| K2 / K4 对照 | `GroupPlanningQueue` / `GridPathfinder` / `FrameInfoCompareGate` | `rts_kernel_cs/docs/FRAMEWORK.md:7-22`；`rts_kernel_cs/docs/NAVIGATION.md:7-13`；`vera20k/src/sim/command_queue/checksum.rs:17,97` | `[已核]` / `[取舍]` |
| 本项目纯函数规则 | `CaptainPhase` / `LadderKnowledge` / `LadderBuckets` / `pick_target` / `next_phase` | `crates/w3-core/src/ai_captain_state_rules.rs:31-32,34-40,184-197,240-272,307-338` | `[取舍]` |
| 本项目权威态 | `CaptainState` / `CaptainGroup` / `CAPTAIN_HASHED_FIELDS` | `crates/w3-core/src/ai_captain_state.rs:22-33,35-57,77-85` | `[取舍]` |

### 3.1 字段形状与所有权边界（组织图）

`[已核]` 图 3.1 用类 / 字段名表达「调度器 → 单组 `Brain` → 六级 ladder → 权威态」的分层，以及 captain 占名额与采集计划的共享 `Set`（`openwar3/src/ai/index.ts:89-120,155-157,165-186`；`openwar3/src/ai/aiPlayer.ts:289,300-304`）；虚线表示本项目是另一套 30 Hz 整数帧权威态契约、只作形状对照（`crates/w3-core/src/ai_captain_state.rs:1-14`）。

```mermaid
flowchart TD
  SCHED["MeleeAi: tick / buildPass / attackPass"]
  BRAIN["Brain: mode / members / flags / prepared"]
  HELD["AiPlayer: captainHeld 与 spokenFor"]
  PLAN["AiPlayer: harvestPlan 与 applyHarvest"]
  LADDER["pickTarget: 六级短路加 BaseFallback"]
  KNOWS["AiPlayer: knows / detects / bypassFog"]
  ORDERS["order: c: order 与 attackmove"]
  GRID["rts_kernel_cs: GroupPlanningQueue 与 GridPathfinder"]
  VIEWS["ReadGroupPlans 等独立只读结果"]
  OUR["CaptainState: groups 与九个权威字段"]
  RULES["ai_captain_state_rules: LadderBuckets 与 next_phase"]
  SETTLE["sim_match_captain: apply_captain_plan 与 advance_captain_waves"]
  SCHED --> BRAIN
  BRAIN -->|"同一 Set"| HELD -->|"跳过已占名额"| PLAN
  BRAIN --> LADDER --> KNOWS --> ORDERS
  GRID -.->|"只借落点 / 只读视图形状"| VIEWS
  LADDER -.->|"只借短路次序"| RULES
  RULES -.->|"纯函数计划"| SETTLE --> OUR
```

| 图节点 / 边 | 对应符号 | 上游锚 | 状态 |
|---|---|---|---|
| 调度器与 Brain | `MeleeAi` / `Brain` / `CaptainMode` | `openwar3/src/ai/index.ts:89-120,206-242` | `[已核]` |
| 占名额共享 Set | `captainHeld` / `spokenFor` / `members` | `openwar3/src/ai/index.ts:155-157`；`openwar3/src/ai/aiPlayer.ts:289,300-304` | `[已核]` |
| 采集计划跳过 | `harvestPlan` / `applyHarvest` | `openwar3/src/ai/aiPlayer.ts:322,1865-1880` | `[已核]` |
| 阶梯与知识门 | `pickTarget` / `knows` / `detects` | `openwar3/src/ai/index.ts:346-404`；`openwar3/src/ai/aiPlayer.ts:376-393` | `[已核]` |
| K2 落点与只读视图 | `GroupPlanningQueue` / `GridPathfinder` / `ReadGroupPlans` | `rts_kernel_cs/docs/FRAMEWORK.md:7-22`；`rts_kernel_cs/docs/MOVEMENT.md:98-113` | `[已核]` / `[取舍]` |
| 本项目权威态 | `CaptainState` / `CAPTAIN_HASHED_FIELDS` / `apply_captain_plan` | `crates/w3-core/src/ai_captain_state.rs:22-33,77-85`；`crates/w3-core/src/sim_match_captain.rs:235,295` | `[取舍]` |

## 4. 核心函数与调用链

`[已核]` 上游调用方向单一：`tick(dt)` 三条时钟到期分别触发 `buildPass` / `attackPass` / `caster.pass()`（`openwar3/src/ai/index.ts:206-242`），`attackPass` 的 `waveDelay` / `townThreatened` 前置之后按 `switch (b.mode)` 落到四个 `tick*`（`openwar3/src/ai/index.ts:272-291`），`tickIdle` 完成 `setupForce` / `attackFlags` 后调 `pickTarget` 并 `setMode("forming")`（`openwar3/src/ai/index.ts:294-333`），`tickForming` 按 `assaultRows` 名额把 `ai.army()` 里未占名额的成员加入 `b.members` 并走到集结落点、`CaptainIsFull()` 或 `FORM_TIMEOUT` 到点后 `issueAttack`（`openwar3/src/ai/index.ts:417-456`；`openwar3/src/ai/aiPlayer.ts:2479-2481`），`tickAttacking` 用 `readiness` 与 `reissueIn` 判撤退 / 重发，`tickHome` 用 `allHome` 与 `REGROUP_HP_FRACTION` 清空 `members` 回 `idle`（`openwar3/src/ai/index.ts:458-489,491-512,551-571,573-586`）。目标判据由 `AiPlayer` 的 `enemyExpansion` / `isTowered` / `enemyBase` / `creepCamp` 提供，其中扩张与塔两问经 `knows` 门（`openwar3/src/ai/aiPlayer.ts:2624-2638,2640-2654,2656-2664,2666-2700,376-393`）。

`[取舍]` 本项目方向同样是单向：`decision_view` 构造 `CaptainDecisionView` owned 只读投影（含 `LadderBuckets` / `LadderKnowledge`），`captain_plan` 只取 `captain_wave_due` 到期帧、调 `pick_target` 得 `(step_code, EntityId)` 计划（`crates/w3-core/src/ai_decision_pass.rs:198-216`；`crates/w3-core/src/ai_captain_state_rules.rs:307-338`），`run_decision_pass` 在同一 pass 位置把计划落到 `apply_captain_plan` 权威接缝（`crates/w3-core/src/ai_decision_pass.rs:520-536`；`crates/w3-core/src/sim_match_captain.rs:235,295`）；作业推进挂在既有 `advance_gameplay_timers` 阶段 8 末尾（`crates/w3-core/src/sim_match_world.rs:1396`）。六段稳定 pass 与 `DECISION_PASS_ORDER` 不变、决策不进联机 `CommandBatch` / 回放、不入队 / 不注入重放、`run_jass_ai` 注入仍优先不双跑、`run_ai_casting` 单一接缝不变（`crates/w3-core/src/ai_decision_pass.rs:90,246-249`；`openspec/changes/ai-captain-and-waves/design.md:5`）。

### 4.1 从时钟到出动 / 归巢的时序（时序图）

`[已核]` 图 4.1 复现「三条独立时钟先分派、单组 captain 先准备再选目标、四态按 `setMode` 单调切换、编组先占名额再出动」的先后（`openwar3/src/ai/index.ts:206-242,272-291,294-333,417-456,573-586`）；本项目半边以虚线注释表达同一决策 pass 内的纯函数计划与唯一权威结算点（`crates/w3-core/src/ai_decision_pass.rs:520-536`）。

```mermaid
sequenceDiagram
  participant T as tick(dt)
  participant A as attackPass
  participant I as tickIdle
  participant P as pickTarget
  participant F as tickForming
  participant X as tickAttacking/tickHome
  participant H as applyHarvest
  participant O as captain_plan
  participant S as apply_captain_plan
  T->>A: attackIn 到期并传 ATTACK_PERIOD
  A->>I: waveDelay 为 0 且 townThreatened 未命中
  I->>I: firstWaveReady 与 setupForce
  I->>P: attackFlags 就绪后求目标
  P-->>I: 六级短路命中或 BaseFallback
  I->>F: setMode forming
  F->>H: captainHeld 让 harvestPlan 跳过军队
  F->>X: CaptainIsFull 或 FORM_TIMEOUT 后 issueAttack
  X->>I: endWave 或 allHome 后 setMode idle
  Note over T,X: 本项目 attack_period_frames 整数帧时钟
  O->>S: 纯函数计划经同一 pass 落权威接缝
```

| 图节点 / 边 | 对应符号 | 上游锚 | 状态 |
|---|---|---|---|
| 三时钟分派 | `tick(dt)` / `attackIn` / `attackPass` | `openwar3/src/ai/index.ts:206-242,272-291` | `[已核]` |
| 前置与准备 | `tickIdle` / `firstWaveReady` / `setupForce` / `attackFlags` | `openwar3/src/ai/index.ts:294-333` | `[已核]` |
| 六级短路 | `pickTarget` / `BaseFallback` | `openwar3/src/ai/index.ts:346-404` | `[已核]` |
| 编组与占名额 | `tickForming` / `captainHeld` / `applyHarvest` | `openwar3/src/ai/index.ts:417-456,155-157`；`openwar3/src/ai/aiPlayer.ts:1865-1880` | `[已核]` |
| 收束与回 idle | `endWave` / `setMode` / `tickHome` | `openwar3/src/ai/index.ts:491-512,573-586` | `[已核]` |
| 本项目单一接缝 | `captain_plan` / `apply_captain_plan` | `crates/w3-core/src/ai_decision_pass.rs:198-216,520-536` | `[取舍]` |

## 5. 算法语义

### 5.1 六级 ladder 与四态迁移（流程图）

`[已核]` 图 5.1 逐分支展开上游 `pickTarget` 的短路次序与本项目 `step_admitted` / `expansion_is_known` / `pick_target` 的对应：六层按稳定码升序求值，每层取桶内稳定序首个候选、未命中才继续，六层全空才取 `BaseFallback`（`openwar3/src/ai/index.ts:346-404`；`crates/w3-core/src/ai_captain_rules.rs:64-94`；`crates/w3-core/src/ai_captain_state_rules.rs:274-338`）。

```mermaid
flowchart TD
  STEP["target_ladder 按稳定码 1..6 取 step"] --> ADMIT{"step_admitted 判据"}
  ADMIT -->|"否"| NEXT["继续下一层"]
  ADMIT -->|"是"| BUCKET{"bucket 内稳定序候选"}
  BUCKET -->|"空"| NEXT
  BUCKET -->|"DenyExpansion"| KNOW{"expansion_is_known"}
  KNOW -->|"否"| NEXT
  KNOW -->|"是"| PICK["TargetPick: step_code 与 candidate"]
  BUCKET -->|"其它层"| PICK
  NEXT --> MORE{"还有下一层"}
  MORE -->|"是"| STEP
  MORE -->|"否"| FALL["target_step 7 取 BaseFallback"]
  FALL --> FIRST{"兜底桶首个候选"}
  FIRST -->|"有"| PICK
  FIRST -->|"无"| NONE["显式 None 不静默挑实体"]
  UP1["NeedsExp: hero_needs_exp 与 expansionFoe"] -.-> ADMIT
  UP2["DenyExpansion: isTowered 与 expSeen"] -.-> ADMIT
  UP3["BaseAssault: canSiege 与 daylight"] -.-> ADMIT
  UP4["CreepWindow: forceLevel 窗口"] -.-> ADMIT
  UP5["MajorCamp 与 SmallCamp"] -.-> ADMIT
```

| 图节点 / 边 | 对应符号 | 上游锚 | 状态 |
|---|---|---|---|
| 六层稳定序 | `TARGET_LADDER` / `CAPTAIN_LADDER_LEVELS` | `crates/w3-core/src/ai_captain_rules.rs:64-94`；`crates/w3-core/src/ai_captain_state_rules.rs:31-32` | `[取舍]` |
| 短路放行 | `step_admitted` / `LadderKnowledge` | `crates/w3-core/src/ai_captain_state_rules.rs:184-197,274-295` | `[取舍]` |
| 扩张知识门 | `expansion_is_known` / `bypass_fog_admits` | `crates/w3-core/src/ai_captain_state_rules.rs:199-208,297-305` | `[取舍]` |
| 兜底与显式失败 | `pick_target` / `BaseFallback` | `crates/w3-core/src/ai_captain_state_rules.rs:307-338` | `[取舍]` |
| 上游阶梯次序 | `pickTarget` / `enemyBase` / `creepCamp` | `openwar3/src/ai/index.ts:346-404`；`openwar3/docs/melee-ai.md:189-205` | `[已核]` / `[取舍]` |
| 上游判据 | `isTowered` / `expSeen` / `canSiege` | `openwar3/src/ai/index.ts:359-374`；`openwar3/src/ai/aiPlayer.ts:2656-2664` | `[已核]` |

### 5.2 四态机与权威态四处同步（状态图）

`[已核]` 图 5.2 把上游 `CaptainMode` 的四态迁移与本项目 `CaptainPhase` 的纯函数迁移并列，并用独立子图表达本项目权威态的哈希 / 快照 / `first_difference` / 恢复四处同步（`openwar3/src/ai/index.ts:285-291,417-456,458-489,491-512`；`crates/w3-core/src/ai_captain_state.rs:1-14,22-33,87-135`）；本项目状态只作形状对照、不作上游事实来源（`docs/porting/00-索引.md:46-56`）。

```mermaid
stateDiagram-v2
  [*] --> idle: Brain 初始化 mode idle
  idle --> forming: pickTarget 命中且 setMode
  forming --> attacking: CaptainIsFull 或 FORM_TIMEOUT
  forming --> idle: 无成员
  attacking --> home: readiness 低于 RETREAT_HP_FRACTION
  attacking --> idle: endWave 清空 members
  home --> idle: allHome 且 REGROUP_HP_FRACTION 恢复
  idle --> idle: townThreatened 命中 defend 并叫停波次
  state 本项目纯函数四态 {
    [*] --> Held: CaptainPhase::Held
    Held --> Assemble: has_members
    Assemble --> Attack: has_members 且 target_alive
    Assemble --> Retreat: 否则
    Attack --> Retreat: retreat_required 或目标失效
    Retreat --> Held: next_phase 迁移
  }
  state 本项目权威态四处同步 {
    [*] --> Hashed: CaptainState::hash 进 FNV-1a 链
    [*] --> Snapshot: Snapshot.gameplay 整体 clone
    [*] --> Diff: first_difference 九枚诊断名
    [*] --> Restore: restore_snapshot 整体恢复
  }
```

| 图节点 / 边 | 对应符号 | 上游锚 | 状态 |
|---|---|---|---|
| 四态定义与分派 | `CaptainMode` / `switch (b.mode)` / `setMode` | `openwar3/src/ai/index.ts:89-120,285-291,582-586` | `[已核]` |
| 编组 / 进攻 / 归巢 | `tickForming` / `tickAttacking` / `tickHome` / `readiness` | `openwar3/src/ai/index.ts:417-456,458-489,491-512,595-606` | `[已核]` |
| 撤退判据 | `RETREAT_HP_FRACTION` / `CaptainRetreating` | `openwar3/docs/melee-ai.md:189-205` | `[已核]` |
| 本项目纯函数迁移 | `next_phase` / `CAPTAIN_PHASES` / `phase_frames` | `crates/w3-core/src/ai_captain_state_rules.rs:34-40,114-128,151-182` | `[取舍]` |
| 本项目四处同步 | `CAPTAIN_HASHED_FIELDS` / `hash` / `first_difference` | `crates/w3-core/src/ai_captain_state.rs:22-33,87-135`；`crates/w3-core/src/gameplay.rs:2535,2640,2711` | `[取舍]` |

### 5.3 不借边界（边界图）

`[取舍]` 图 5.3 用独立子图把「可借形状」与「绝不借」分开：不借浮点 `dt` / 波次秒数 / `Map` 与字符串 id 组织 / host 权威侧 `c: "order"` 命令注入 / host-authoritative 单端模拟 + delta snapshot / Computer+ 原创数值 / 自有 Park–Miller 流 / `double` 路线（`openwar3/src/ai/index.ts:33,35,206-242`；`openwar3/docs/multiplayer.md:15-20`；`openwar3/src/ai/plus/profile.ts:20-23`；`docs/references/UPSTREAM.md:99`）。

```mermaid
flowchart TD
  subgraph BORROW["可借：形状与次序"]
    B1["单组 captain 四态机"]
    B2["六级 ladder 稳定短路"]
    B3["captainHeld 占名额"]
    B4["编队落点与只读视图契约"]
    B5["只读知识门两问"]
    B6["全状态哈希与帧编排对照"]
  end
  subgraph FORBID["绝不借：数值 / 时钟 / 权威侧"]
    F1["tick(dt) 与 ATTACK_PERIOD 浮点秒"]
    F2["FORM_TIMEOUT 与 NEWBIE 波次秒数"]
    F3["Map / Set / 字符串 id 组织"]
    F4["c: order 与 attackmove 注入"]
    F5["host 权威单端模拟与 delta snapshot"]
    F6["Computer+ 原创 profile 数值"]
    F7["自有 Park-Miller 随机流"]
    F8["double 路线与不承诺跨平台确定性"]
  end
  B1 -.->|"改由整数帧相位时钟"| F1
  B2 -.->|"只借短路次序"| F2
  B3 -.->|"改由 BTreeSet 稳定序"| F3
  B4 -.->|"改由既有内部接缝"| F4
  B5 -.->|"不反写 R10.5 迷雾权威态"| F5
  B6 -.->|"ADR 0002 与 ADR 0005 为准"| F8
  BORROW -.->|"L3 推导层非权威"| FORBID
```

| 图节点 / 边 | 对应符号 | 上游锚 | 状态 |
|---|---|---|---|
| 四态与阶梯 | `CaptainMode` / `pickTarget` / `captainHeld` | `openwar3/src/ai/index.ts:89-120,155-157,346-404` | `[已核]` / `[取舍]` |
| 浮点秒周期 | `tick(dt)` / `ATTACK_PERIOD` / `FORM_TIMEOUT` / `NEWBIE_WAVE_GAP` | `openwar3/src/ai/index.ts:33,35,37-45,206-242` | `[取舍]` 不借 |
| 权威侧注入与单端模拟 | `RtsController.execute` / `order` / delta snapshot | `openwar3/docs/melee-ai.md:509-522`；`openwar3/docs/multiplayer.md:15-20` | `[取舍]` 不借 |
| 原创数值与随机流 | `PlusProfile` / Park–Miller | `openwar3/src/ai/plus/profile.ts:20-23`；`openwar3/docs/melee-ai.md:509-522` | `[取舍]` 不借 |
| K2 `double` 路线边界 | `MotionParameters` / 未声明跨平台确定性 | `rts_kernel_cs/docs/MOVEMENT.md:71`；`docs/references/UPSTREAM.md:99` | `[取舍]` 不借 |
| 本项目整数帧契约 | `attack_period_frames` / `captain_wave_due` / `apply_captain_plan` | `crates/w3-core/src/ai_captain_state_rules.rs:114-149`；`crates/w3-core/src/sim_match_captain.rs:235,295`；`docs/decisions/0002-determinism.md` | `[取舍]` |

## 6. 为什么

`[已核]` 上游把单组 captain 的理由写在 `attackPass` 注释里：原版 `SetDefendPlayer(true)` 会把威胁交给第二个 DEFENSE captain，而 melee AI 只出一队，故上游「turns the one captain around」看作同一答案（`openwar3/src/ai/index.ts:280-291`）；`Brain.prepared` 的注释说明 `attack` 线程每秒轮询一次、`SingleMeleeAttack` 可能空手而归，若无该闩锁四个脚本中两个有副作用的 preamble（elf.ai 数波次留第二波给四个弓箭手、undead.ai 拆食尸鬼）会每秒重跑（`openwar3/src/ai/index.ts:89-120,294-333`）；`captainHeld` 的注释说明采集计划必须知道 captain 占了谁，否则攻击食尸鬼刚集结就会被走回森林（`openwar3/src/ai/index.ts:155-157`；`openwar3/src/ai/aiPlayer.ts:285-304`）。这些都是**上游自己的原因陈述**，不是本项目对 WC3 规则的推断（`docs/references/WC3-MELEE-RULES.md:61`）。

`[已核]` 六级 ladder 的理由同样有原文：`pickTarget` 文档注释明写它移植 `SingleMeleeAttack` 的城镇威胁 bail / 扩张清理 / 拒敌扩张（含 `exp_seen` 耐心与 `IsTowered`）/ 攻城可用时打主基地 / 两个野怪分支，且 `GetMegaTarget`（依赖引擎 `GetEnemyPower` 估计）、`GetAllianceTarget`（依赖没有的同盟协商通道）、`PurchaseZeppelin` **刻意不移植**（`openwar3/src/ai/index.ts:335-345`）；`docs/melee-ai.md` 的 captain 段把六项按次序编号为「波次为了什么」，并写 `CaptainRetreating()` 是真实承重的——每个族脚本攻击循环都在它上面停摆，编组低于 35% HP 归巢、恢复到 70% 才解除（`openwar3/docs/melee-ai.md:189-205`）；`issueAttack` 的注释说明重发攻击命令会重启全图 A* 搜索、曾使 `aiAttackPass` 每 `REISSUE_PERIOD` 达 100–420 ms，故用 `REISSUE_SLACK` 限制目标漂移才值得重新寻路（`openwar3/src/ai/index.ts:47-56,551-571`；`rts_kernel_cs/docs/MOVEMENT.md:73-81`）。

`[已核]` 「不作弊」与迷雾的理由写在两处：`docs/melee-ai.md` 说 insane 的额外收获在引擎侧而非脚本，且 `knows` 只管「地图上没承诺过的扩张」与「该扩张是否有塔」两问，主基地与营地是开局地图数据不受门控（`openwar3/docs/melee-ai.md:246-263`；`openwar3/src/ai/aiPlayer.ts:376-393`）；「Where it runs, and why it cannot cheat」说 AI 只在 host 侧跑一次、决策经与人类同一 `execute` 门、不碰 `SimWorld.random()` 以免只推进 host 的随机流（`openwar3/docs/melee-ai.md:509-522`）。这些是上游工程口径，本项目按 §0.3 T5 / `R12.7` 各端 `run_ai` 重算、决策不进联机 `CommandBatch`（`docs/references/WC3-MELEE-RULES.md:61,253`）。

`[取舍]` **以下属推断、显式标注、不冒充上游事实**：本项目把 `Set` / `Map` 与字符串 id 换成 `BTreeMap` / `BTreeSet` 稳定 `PlayerId` / `EntityId` / `DefId` 序，把 `tick(dt)` 秒制换成 30 Hz 整数帧整除派生，是为守 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序与 FNV-1a 状态哈希（`docs/decisions/0002-determinism.md`；`crates/w3-core/src/ai_captain_state_rules.rs:114-149,210-238`）；把 `host.execute` 权威侧命令注入换成 `captain_plan` → `apply_captain_plan` 内部接缝并把编组 / 进攻 / 撤退放进 `CaptainState` 权威态四处同步，是为守唯一状态所有者与只读表现层边界（`crates/w3-core/src/ai_captain_state.rs:1-14`；`crates/w3-core/src/sim_match_captain.rs:1-21`）；`bypassFog` 只经 `LadderKnowledge` 读 `R10.5` 权威迷雾分槽而不反写，是为守 `docs/references/WC3-MELEE-RULES.md:59,231`。这是本项目设计决定，不是对上游动机的断言。

## 7. 优点 / 局限 / 坑点

`[取舍]` **优点**：一条 `attackPass` 缝把三条时钟收在同一调度器、单组 captain 的 `members` / `flags` / `prepared` 收在同一 `Brain`，`captainHeld` 让军队与采集计划共享占名额判据，与「只出一队」的 melee 语义自洽（`openwar3/src/ai/index.ts:89-120,206-242,272-291`；`openwar3/src/ai/aiPlayer.ts:289,300-304`）；本项目 `ai_captain_state_rules.rs` 把四态机时钟 / 迁移 / 六级 ladder 做成纯函数规则层、`CaptainDecisionView` 让决策编排只拿 owned 只读投影，`CaptainState` 把九枚权威字段收进唯一容器并给 `CAPTAIN_HASHED_FIELDS` 独立诊断名，行为可回归（`crates/w3-core/src/ai_captain_state_rules.rs:31-32,151-182,184-208,240-338`；`crates/w3-core/src/sim_match_captain.rs:44-52`；`crates/w3-core/src/ai_captain_state.rs:22-33`）；专项回归 `crates/w3-core/src/ai_captain_state_rules_tests.rs`、`crates/w3-core/tests/ai_captain_and_waves.rs:1` 与 `crates/w3-core/tests/gameplay_architecture_reverse_validation.rs` 覆盖分层基线、逐帧哈希与形态①反向验红。

`[取舍]` **局限 / 已知限制**：上游未移植的 `GetMegaTarget` / `GetAllianceTarget` / `PurchaseZeppelin` 与「两个 captain」形态不在本篇 ladder 语义内（`openwar3/src/ai/index.ts:335-345`；`openwar3/docs/melee-ai.md:470-473`）；`tickAttacking` 的 `atGoal` / `enemyNear` / `REISSUE_SLACK` 寻路重发细节、`defend` 的 `nearestThreat` 与 `AiCaster` 独立时钟只作形状对照（`openwar3/src/ai/index.ts:47-56,514-549,608-622`；`crates/w3-core/src/sim_match_captain.rs:295`）；K2 的 `FormationKind` / Hungarian 匹配 / 扫掠预约 / v9 快照与 K4 的 v3 envelope / `CHECKSUM_INTERVAL` 均不在本项目实现边界内（`rts_kernel_cs/docs/MOVEMENT.md:73-81,84-95`；`vera20k/services/relay-protocol/src/envelope.rs:9,29`）。本项目 `LadderBuckets` 七桶与 `LadderKnowledge` 五个布尔判据属**本项目语义形状**，真值列缺失时仍只查冻结定义 / 权威分槽、MUST NOT 用名字白名单或 `rank` 取模代替，塔半径 / 营地分级 / 英雄等级窗口等合成原创整数仍 `[待核]`（`crates/w3-core/src/sim_match_captain.rs:33-41,44-52`；`crates/w3-core/src/ai_captain_state_rules.rs:184-208`）。

`[取舍]` **坑点**：`pick_target` 六层全空才取 `BaseFallback`、兜底桶亦空则显式 `None`，不得静默挑第一个实体或产生部分写入（`crates/w3-core/src/ai_captain_state_rules.rs:307-338`）；`bypassFog` 只放宽两问、MUST NOT 反写 `R10.5` 权威迷雾分槽或另立第二套网格（`crates/w3-core/src/ai_captain_state_rules.rs:199-208,297-305`；`docs/references/WC3-MELEE-RULES.md:231`）；新增权威字段 MUST 同时进 `compute_state_hash()` / 快照 / `first_difference()` / 恢复四处同步，本主题按实施时权威值递增一次 32→33、golden hash 连跑两次重取、旧版明确拒绝、无垫片（`crates/w3-core/src/gameplay.rs:2535,2640,2711`；`crates/w3-core/src/sim_match_state.rs:600,819`；`crates/w3-core/src/snapshot.rs:355-361`；`crates/w3-core/examples/golden_hash.rs:1069-1087`）；引用上游**实现结构** `[已核]` 时不得升格为语义权威性，按 `docs/references/UPSTREAM.md:106` 本项目业务规则唯一权威仍 `WC3-MELEE-RULES.md`（`docs/references/UPSTREAM.md:122-128`）。本项目零新增帧阶段 / 随机流 / 命令变体 / proto tag / 排序键 / 第二决策源，六段稳定 pass 与 `DECISION_PASS_ORDER` 不变、`run_ai_casting` 单一接缝不变、`run_jass_ai` 注入仍优先，`w3net.proto` 一字不动（`crates/w3-core/src/ai_decision_pass.rs:90,246-249`；`crates/w3-core/src/sim_match_world.rs:1396`）。

`[待核]` 只留两类并写清「谁、用什么、怎么消」（`CODEBUDDY.md §3`）：① **数值真值**（ladder 阈值 / 状态机帧数 / 编组名额倍率 / 波间隔与首波延迟，`openwar3/src/ai/index.ts:33,35,37-45`；`crates/w3-core/src/sim_match_captain.rs:33-41`）由 `content-owner` + **人工**用玩家本机合法导出表与原版客户端 tooltip / 实战观测核对后按 ADR 0004 运行时注入、不冻结进编译期常量；② **真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 / `cargo test -p w3-core --test determinism`** 由**人工 / VM**逐项给结论，AI 不代签（`openspec/changes/ai-captain-and-waves/tasks.md:15-17,23`）。

`【待确认】` **三项显式列质疑点、不写成确定结论**（`docs/porting/00-索引.md:58-67`）：① 上游 `ATTACK_PERIOD = 1` / `FORM_TIMEOUT = 60` 浮点秒与本项目 `attack_period_frames()` 整除派生的 30 Hz 整数帧、ladder 阈值 / 编组名额倍率 / 相位时钟除数（`openwar3/src/ai/index.ts:33,35,37-45`；`crates/w3-core/src/ai_captain_state_rules.rs:90-112`）的**数值真值**口径是否需独立人工确认（谁：**content-owner** + **人工**；用什么：玩家本机合法导出表与原版客户端 tooltip / 实战观测；怎么消：按 ADR 0004 核对真值后运行时注入、不冻结编译期常量）；② 上游单组 captain 四态 / 六级 ladder 与本项目 `CAPTAIN_PHASES` / `LadderBuckets`、`bypassFog` 只读知识门与 `R10.5` 权威迷雾分槽的**口径差**是否仅作机制对照、只作设计对照而不改权威态（`openwar3/src/ai/index.ts:89-120,346-404`；`crates/w3-core/src/ai_captain_state_rules.rs:184-208`；`docs/references/WC3-MELEE-RULES.md:59,231`），按 `docs/references/UPSTREAM.md:114` 与 `WC3-MELEE-RULES.md` §14 第 2 条回到人拍板（谁：**人工**；用什么：`docs/references/WC3-MELEE-RULES.md` §0.3 T3 / `R10.5` 与 `docs/references/UPSTREAM.md:98,99,122-128`；怎么消：拍板后再改实现，不静默改规则、不把上游语义写成「`R-x.y` 已实现」、不拿沉默当授权）；③ v33 九枚权威字段四处同步 / 三版本号 32→33 / 重取 golden hash `0x005cec7bd6a5ed81` 与分层哈希链基线 `0x9dbeaaf4cb5fce0a`（`crates/w3-core/src/ai_captain_state.rs:22-33`；`crates/w3-core/examples/golden_hash.rs:1069-1087`）是否一同人工验收（谁：**人工 / VM**；用什么：真窗口 8.x 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对与 `cargo test -p w3-core --test determinism`；怎么消：逐项给结论后回写，AI 不代签）。

## 8. 迁移提示

- 表现层只读消费、`w3-core` 不依赖 `w3-content` / `render` / `ui` / `audio` / `net`；`CaptainDecisionView` 必须是唯一状态所有者的 owned 只读投影，不得反写权威态（`crates/w3-core/src/sim_match_captain.rs:44-52`；`docs/decisions/0002-determinism.md`）。
- 新增权威状态字段 MUST 同时进入 `compute_state_hash()` / 快照 / `first_difference()` / 恢复四处同步；本主题以 `CaptainState` 九枚字段为边界，30 Hz 整数帧、`SimFixed` Q47.16、`ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、FNV-1a 状态哈希与 `SNAPSHOT_VERSION` 快照契约一律不触碰、不提议修改（`crates/w3-core/src/ai_captain_state.rs:1-14,22-33`；`crates/w3-core/src/snapshot.rs:355-361`；`docs/decisions/0002-determinism.md`）。
- 整数帧周期沿用 `attack_period_frames()` 派生的 30 Hz 整除值，`ATTACK_PERIOD` / `FORM_TIMEOUT` / `NEWBIE_WAVE_GAP` 浮点秒只作换算来源、不进实现、不改 `step()` 帧阶段（`crates/w3-core/src/ai_captain_state_rules.rs:90-149`；`openwar3/src/ai/index.ts:33,35,37-45`）；`LadderBuckets` 七桶与稳定 `PlayerId` / `EntityId` / `DefId` / camp 序属 `[取舍]` 语义形状，不作 WC3 数值真值来源（`crates/w3-core/src/ai_captain_state_rules.rs:210-272`）。
- `run_jass_ai` 注入仍优先、不双跑 `run_decision_pass`；`captain_plan` 纯函数计划经 `apply_captain_plan` 权威接缝与既有 `assign_move` / `chase_target` / `order_attack` 落军队订单，不入队 / 不注入重放 / 不写回外部批 / 不进联机 `CommandBatch`；金矿 / 树木 / 建筑 / 资源点 MUST NOT 响应 `Move`，由 `movable_selection` 同源判据保证（`crates/w3-core/src/ai_decision_pass.rs:198-216,520-536`；`crates/w3-core/src/sim_match_captain.rs:1-21,235,295`；`docs/references/WC3-MELEE-RULES.md:61`）。不作 WC3 玩法 / 数值 / 规则事实来源、不把上游语义写成「`R-x.y` 已实现」（`docs/porting/00-索引.md:87`）。
- K2 `rts_kernel_cs` 的编队落点 / 网格 A* / `double` 路线与 K4 `vera20k` 的 lockstep / 状态哈希 / 帧序结论**只作设计对照**，不照搬 C# 实现或线格式、不采用「不承诺跨平台确定性」与 RA2 专属格式 / 数值，MUST NOT 触碰或提议修改 ADR 0002 契约与 ADR 0005 canonical 线格式（`rts_kernel_cs/docs/MOVEMENT.md:71,73-81`；`vera20k/src/sim/command_queue/checksum.rs:17,97`；`docs/decisions/0005-protobuf-payload.md:34-44`）。
- K3 `bypassFog` 只作基于 `R10.5` 权威迷雾分槽的只读知识门、不反写迷雾权威态、不另立第二套网格；上游 docs 自述的「不作弊」论证前提在各端重算口径下只作对照（`docs/references/WC3-MELEE-RULES.md:59,231`；`openwar3/docs/melee-ai.md:509-522`；`crates/w3-core/src/ai_captain_state_rules.rs:199-208,297-305`）。

## 9. 源码定位

| 组 | 可核验锚（`token/相对路径:行号`，固定提交 `f66d2830` / `edb8790` / `305ea3a75`，`docs/references/UPSTREAM.md:11,15,99`） | 状态 |
|---|---|---|
| K1 四态机与时钟 | `openwar3/src/ai/index.ts:15-24,33,35,37-45,47-56,89-120,155-157,165-186,206-242,248-266,272-291,294-333,417-456,458-489,491-512,514-533,535-549,551-571,573-586,588-606,608-622` | `[已核]` |
| K1 六级 ladder | `openwar3/src/ai/index.ts:335-345,346-404,406-415`；`openwar3/docs/melee-ai.md:189-205` | `[已核]` |
| K1 占名额 / ladder 判据 | `openwar3/src/ai/aiPlayer.ts:267,273,289,300-304,322,1750-1757,1865-1880,2479-2481,2624-2638,2640-2654,2656-2664,2666-2700` | `[已核]` |
| K2 编队落点 / 网格 A* / 帧阶段只读视图 | `rts_kernel_cs/docs/FRAMEWORK.md:7-22,41-48`；`rts_kernel_cs/docs/MOVEMENT.md:17-21,34-36,71,73-81,84-95,98-113`；`rts_kernel_cs/docs/NAVIGATION.md:7-13,32,36-40`；`docs/references/UPSTREAM.md:99` | `[已核]` / `[取舍]` |
| K3 不作弊与迷雾只读知识门 | `openwar3/docs/melee-ai.md:246-263,509-522`；`openwar3/src/ai/aiPlayer.ts:345-355,376-393,395-413,415-425`；`docs/references/WC3-MELEE-RULES.md:59,61,231,253` | `[已核]` / `[取舍]` |
| K4 全状态哈希 / 帧编排对照 | `vera20k/services/relay-protocol/src/envelope.rs:9,29,160-161`；`vera20k/src/sim/command_queue/checksum.rs:17,97,155,228`；`vera20k/services/relay-protocol/src/sequenced.rs:56-58`；`vera20k/src/architecture_guards.rs:27-40`；`docs/references/UPSTREAM.md:98` | `[已核]` / `[取舍]` |
| 不借边界 | `openwar3/docs/multiplayer.md:15-20`；`openwar3/src/ai/plus/profile.ts:20-23`；`docs/references/UPSTREAM.md:38,45,106,114,122-128`；`docs/decisions/0001-license.md:17,59` | `[取舍]` |
| 本项目纯函数规则与 ladder 表 | `crates/w3-core/src/ai_captain_rules.rs:37-53,64-94`；`crates/w3-core/src/ai_captain_state_rules.rs:31-32,34-40,42-54,90-112,114-149,151-182,184-208,210-238,240-272,274-295,297-305,307-338`；`crates/w3-core/src/ai_captain_state_rules_tests.rs:1` | `[取舍]` |
| 本项目权威态与唯一结算点 | `crates/w3-core/src/ai_captain_state.rs:1-14,22-33,35-57,77-85,87-135`；`crates/w3-core/src/sim_match_captain.rs:1-21,44-52,235,295`；`crates/w3-core/tests/ai_captain_and_waves.rs:1`；`crates/w3-core/tests/gameplay_architecture_reverse_validation.rs:1` | `[取舍]` |
| 本项目决策编排与四处同步 | `crates/w3-core/src/ai_decision_pass.rs:90,198-216,246-249,520-536`；`crates/w3-core/src/gameplay.rs:2535,2640,2711`；`crates/w3-core/src/sim_match_state.rs:600,819`；`crates/w3-core/src/sim_match_world.rs:1396`；`crates/w3-core/src/snapshot.rs:355-361`；`crates/w3-net/src/packet.rs:173`；`crates/w3-core/examples/golden_hash.rs:1069-1087` | `[取舍]` |
| 本项目契约锚 | `docs/decisions/0002-determinism.md`；`docs/decisions/0005-protobuf-payload.md:34-44`；`docs/references/WC3-MELEE-RULES.md:59,61,231,253`；`openspec/changes/ai-captain-and-waves/design.md:46-55`；`openspec/changes/ai-captain-and-waves/tasks.md:19`；`openspec/changes/ai-captain-and-waves/decision-memo.md:29-30,42-44` | `[取舍]` |

`[已核]` 上表上游锚全部由本机 checkout 的 `git show <固定提交>:<path> | nl -ba` 逐锚实测可打开（本轮 67 处上游锚区间 / 12 个上游文件、`bad=0`；另 50 个项目侧锚逐条复核），工作树 HEAD `9eea70c3` 已前进、行号按固定提交取、不沿用旧提交行号、不编造行号（`docs/references/UPSTREAM.md:38`）；`[已核]` 只表示固定提交锚可打开 + 上游自身机制已读，不冒充本项目已验证事实或 WC3 规则 / 数值真值（`docs/porting/00-索引.md:58-67`）。不贴上游代码片段、不贴可编译完整实现、不贴 MPQ 派生数值表 / 资产（`docs/porting/00-索引.md:78-87`）。落盘去向登记见 [`../../reports/00-索引.md`](../../reports/00-索引.md) 第 48 条、总入口 [`../../00-索引.md`](../../00-索引.md) 与 [`../../comparison/00-索引.md`](../../comparison/00-索引.md) 本轮对照登记；[`docs/INDEX.md`](../../../INDEX.md):72 的 L3（openwar3）逐文件登记由 `docs-owner` 同步（越界、本 agent 不改）。
