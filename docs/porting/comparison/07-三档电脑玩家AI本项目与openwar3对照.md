---
status: 在写
owner: port-doc-syncer
token: comparison
updated: 2027-01-01
---

# 07 三档电脑玩家 AI 本项目与 `openwar3` 对照

> 本文件是 [`docs/INDEX.md`](../../INDEX.md) 权威等级表的 **L3 推导层、非权威**，只做**登记性并列对照**与 `[取舍]` 判断，不新开上游取证、不臆造第二互证、不改规则、不冻结数值（`docs/porting/comparison/00-索引.md:12-17`）。上游半边输入为 [`../openwar3/details/02-三档电脑玩家难度与决策链.md`](../openwar3/details/02-三档电脑玩家难度与决策链.md) 已有锚的 `[已核]` 结论（固定提交 `f66d2830`，`docs/references/UPSTREAM.md:15`，MIT）；本项目半边为 `crates/w3-core/src/` 实测锚与 `openspec/` / `docs/references/` 已拍板口径。总入口 [`../00-索引.md`](../00-索引.md)，本目录索引 [`00-索引.md`](00-索引.md)。全部 `openwar3/<path>:<行号>` 锚由 `git show f66d2830:<path>` 实测可打开；图按符号名定位、行号只作复核入口（`docs/porting/00-索引.md:71-75`）。

## 1. 背景

伞 change `ai-computer-full-completion-milestone` 的 AI 三档电脑玩家实施批次已在 `crates/w3-core/src/` 落下 `ai_difficulty_rules.rs` 三档语义表、`ai_difficulty_injection.rs` + `ai_difficulty_schedule.rs` 冻结定义只读分派与日程派生、六张形状表与 `ai_decision_pass.rs` 稳定 pass 编排（`openspec/changes/ai-computer-full-completion-milestone/design.md:47-64`）。本文件按 comparison 目录「定位与边界」把这些落地与上游结构逐行并列，回答：**上游的形状 / 顺序在 Rust 侧由哪个符号承接、哪些明确不借、两套确定性契约如何隔离**。业务规则唯一权威仍是 `WC3-MELEE-RULES.md` 的 `R12.7` / `R12.2` / `R10.5`（`docs/references/WC3-MELEE-RULES.md:61,253`），本对照不把上游语义或本项目静态表写成「`R-x.y` 已实现」。本轮 `reference-researcher` 与 `openwar3-archaeologist` 的带锚只读报告在对话内产出、不新增报告文件，落盘去向登记见 [`../reports/00-索引.md`](../reports/00-索引.md)。

## 2. 结论

`[已核]` **十维逐行差异表**见 `### 2.1`：上游三档难度由 `openwar3/src/ai/ids.ts:383-385` 的 `MELEE_NEWBIE=1` / `MELEE_NORMAL=2` / `MELEE_INSANE=3` 与 `openwar3/docs/melee-ai.md:221-266` 的「Easy 全在脚本 / Insane 全在引擎 / Normal 皆无」刻画，本项目由 `crates/w3-core/src/ai_difficulty_rules.rs:18-22,74` 的 `MELEE_NEWBIE` / `MELEE_NORMAL` / `MELEE_INSANE` 与 `DIFFICULTY_RULES` 三档语义表承接**形状**，数值真值 `[待核]` 按 ADR 0004 运行时注入、不冻结进编译期玩法常量。

`[取舍]` **决策源是两套契约**：`openwar3` 是 authority-side 单端决策、每条决策经 `RtsController.execute` 下发（`openwar3/docs/melee-ai.md:509-516`），本项目按 §0.3 T5 / `R12.7` 已拍板「各端 `run_ai` 重算、AI 决策 MUST NOT 注入联机 `CommandBatch`」（`docs/references/WC3-MELEE-RULES.md:61,253`）；`crates/w3-core/src/ai_decision_pass.rs:1-16` 的内部命令经既有 `validate_gameplay_command` 校验后 `apply_gameplay`，不入队、不注入重放、不改 `step()` 帧阶段。对照只登记差异、不引入权威侧 AI 命令注入，`【待确认】` 质疑点回到人拍板（§7）。

`[取舍]` **零新增权威运行态**：`crates/w3-core/src/ai_difficulty_injection.rs:18-27` 把难度放在定义层 `FrozenDefinitions`（非空才追加独立编码段进 `defs_hash` / `content_hash` 快照头，MUST NOT 进每帧 `compute_state_hash()`），`SNAPSHOT_VERSION=29` 未变、未注入态逐字节不变；不照搬上游 `tick(dt)` 浮点秒周期与 `AiPlayer` 私有 Park–Miller 随机流（`openwar3/src/ai/index.ts:206-242`、`openwar3/src/ai/aiPlayer.ts:340-351`）。ADR 0002 的 30 Hz 整数帧 / `SimFixed` Q47.16 / `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序 / FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照一律不触碰或提议修改（`docs/decisions/0002-determinism.md`）。

### 2.1 十维逐行带两边锚差异表

| # | 维度 | 上游 `openwar3`（`f66d2830`） | 本项目 `crates/` / `openspec/` | `[取舍]` 判断 |
|---|---|---|---|---|
| D1 | 三档难度码 | `openwar3/src/ai/ids.ts:383-385`；`openwar3/docs/melee-ai.md:229` | `crates/w3-core/src/ai_difficulty_rules.rs:18-22,74,114` | 借三档枚举与查表形状；码值属 ADR 0001 允许的引擎自研逻辑常量，不冻结数值真值（ADR 0004） |
| D2 | 难度扩散 | `openwar3/docs/melee-ai.md:221-266` | `crates/w3-core/src/ai_difficulty_rules.rs:38,126,133` | 借「脚本守卫 / 引擎特权 / 皆无」三列语义；`difficulty_rule` / `script_guard` / `engine_privilege` 纯查表，不写散落 if 链 |
| D3 | 难度注入形态 | `openwar3/src/game/rts.ts:1465-1480`、`openwar3/src/ai/aiPlayer.ts:331-352` | `crates/w3-core/src/ai_difficulty_injection.rs:18-27`、`crates/w3-core/src/ai_difficulty_schedule.rs:19-28` | `[取舍]` 走冻结定义只读分派 + 整数帧日程派生；不新增权威字段四处同步、不 bump 三版本号 |
| D4 | 三条独立时钟 | `openwar3/src/ai/index.ts:25-35,167-173,206-242`、`openwar3/src/ai/casting.ts:45` | `crates/w3-core/src/ai_difficulty_schedule.rs:10,19-28`、`crates/w3-core/src/ai_casting_rules.rs:103` | 借分 pass 与稳定相位；`BUILD_PERIOD` / `ATTACK_PERIOD` / `CAST_PERIOD` 浮点秒周期换算 30 Hz 整数帧、无墙钟补帧 |
| D5 | buildPass 顺序 | `openwar3/src/ai/index.ts:248-266`、`openwar3/src/ai/scriptAi.ts:948-964` | `crates/w3-core/src/ai_decision_pass.rs:49-58`、`crates/w3-core/src/ai_build_order_rules.rs:52,112` | 借稳定 pass 序（经济维修 → 采集切片 → 扩张 → 建造 / 训练 / 升级 → 波次 → 施法）；由唯一编排点组装既有 `GameplayCommandKind` 变体 |
| D6 | build array 四列 | `openwar3/src/ai/aiPlayer.ts:641-727,860,1372-1394`、`openwar3/src/ai/scriptAi.ts:948-964` | `crates/w3-core/src/ai_build_order_rules.rs:20,34,52,133` | 借 row 汇入单一 push 口与 `runBuildLoop` 逐个消费的形状；`setBuildUpgr` 的 newbie 只研 1 级落 `allows_build_order` 判据 |
| D7 | 采集切片 / 维修 | `openwar3/src/ai/aiPlayer.ts:1873-1889,2250`、`openwar3/docs/melee-ai.md:100-179` | `crates/w3-core/src/ai_economy_rules.rs:45,75,107,117,126,132` | 借有序切片、维修先于采集切分、已在岗不重派；`deposit_factor` / `deposit_amount` 只在入账乘一次、仍穿税后 |
| D8 | captain / 目标阶梯 | `openwar3/src/ai/index.ts:272-404`、`openwar3/docs/melee-ai.md:189-205` | `crates/w3-core/src/ai_captain_rules.rs:37,64,111,209,223,228` | 借六级 ladder 与短路顺序、首波 / 波间整数帧派生；`expansion_patience` 承接 `NEWBIE ? 3 : allies && NORMAL ? 1 : 0` 形状 |
| D9 | 施法分层与同一门 | `openwar3/src/ai/casting.ts:45,226,497-524,605-623`、`openwar3/docs/melee-ai.md:268-334` | `crates/w3-core/src/ai_casting_rules.rs:68,93,96,144`、`crates/w3-core/src/ai_decision_pass.rs:6-8` | 借 `CAST_DECISION_ORDER` 的 Legality → Wants → Aim 与友敌池；施法 pass 复用既有 `run_ai_casting` 单一接缝、不新增第二套随机流 |
| D10 | Insane 特权分账 | `openwar3/src/ai/aiPlayer.ts:391-392,2642-2663`、`openwar3/src/sim/world.ts:5376-5386,29876-29879` | `crates/w3-core/src/ai_insane_rules.rs:25,34,53,67,95,107`、`crates/w3-core/src/ai_race_profiles.rs:39,75` | 借「只门控两问」与入账乘一次；`knows_gate` 只作基于权威迷雾分槽的只读知识门、不反写权威态（`R10.5`） |

`[取舍]` D3 / D4 / D5 三行是本项目**形态①「冻结定义只读分派」**的核心：上游 `AiPlayer` 每帧持有 `buildList` / `harvestPlan` / `upgradeHold` 等可变对象（`openwar3/src/ai/aiPlayer.ts:328-352`），本项目把这些差异收进编译期静态形状表 + 定义层注入，避免新增权威运行态字段进 `compute_state_hash` / 快照 / `first_difference()` / 恢复四处同步（`crates/w3-core/src/ai_decision_pass.rs:10-16`）。静态表按既有先例不进 `compute_defs_hash` 属已知限制、不冒充「三档已完整实现 / 已人工验收」。

## 3. 关键类

| 上游类 / 模块 | 本项目对应符号 | 两边锚 | 状态 |
|---|---|---|---|
| `ids.ts` 难度码 | `ai_difficulty_rules` 语义表 / `difficulty_rule` | `openwar3/src/ai/ids.ts:383-402`；`crates/w3-core/src/ai_difficulty_rules.rs:18-22,74,114` | `[已核]` / `[取舍]` |
| `AiPlayer` 库 | `ai_difficulty_injection` + `ai_difficulty_schedule` | `openwar3/src/ai/aiPlayer.ts:331-425`；`crates/w3-core/src/ai_difficulty_injection.rs:18-27` | `[已核]` / `[取舍]` |
| `Brain` / `MeleeAi` | `ai_decision_pass` / `DecisionView` | `openwar3/src/ai/index.ts:91-122,206-266`；`crates/w3-core/src/ai_decision_pass.rs:34-58` | `[已核]` / `[取舍]` |
| `MeleeScript` 契约族 | `ai_race_profiles` / `RACE_PROFILES` | `openwar3/src/ai/script.ts:31-77`；`crates/w3-core/src/ai_race_profiles.rs:23,39,75` | `[已核]` / `[取舍]` |
| 四族 `.ai` 移植 | 四族策略形状列 | `openwar3/src/ai/human.ts:352-373`；`crates/w3-core/src/ai_race_profiles.rs:39` | `[已核]` / `[取舍]` |
| `AiCaster` | `CAST_PASSES` / `CAST_DECISION_ORDER` | `openwar3/src/ai/casting.ts:226,497-524`；`crates/w3-core/src/ai_casting_rules.rs:68,93` | `[已核]` / `[取舍]` |
| `harvestBonus` | `deposit_bonus_numerator` / `deposit_amount` | `openwar3/src/sim/world.ts:29876-29879`；`crates/w3-core/src/ai_insane_rules.rs:107`、`crates/w3-core/src/ai_economy_rules.rs:126,132` | `[已核]` / `[取舍]` |
| `PlusProfile` | （无对应，明确不接） | `openwar3/src/ai/plus/profile.ts:620,672,762`；`openwar3/docs/computer-plus.md:448-450` | `[取舍]` |

### 3.1 两边分层链（组织图）

`[取舍]` 图 3.1 并列两条分层链：上游 `MeleeAi` 在 authority 侧持可变 `AiPlayer` 并下发 `Command`（`openwar3/docs/melee-ai.md:509-516`），本项目 `FrozenDefinitions` 冻结输入经 `ai_decision_pass` 内部校验门消费（`crates/w3-core/src/ai_difficulty_injection.rs:18-27`、`crates/w3-core/src/ai_decision_pass.rs:10-14`）；虚线表示「另一套契约、不作事实来源」。

```mermaid
flowchart LR
  subgraph UP["openwar3（authority-side）"]
    U1["ids.ts 难度码"] --> U2["MeleeAi.tick 三计时器"]
    U2 --> U3["AiPlayer 可变对象"]
    U3 --> U4["RtsController.execute"]
    U4 --> U5["SimWorld 权威状态"]
    U6["SimWorld.setHarvestBonus"] -.-> U5
  end
  subgraph OUR["本项目（各端 run_ai 重算）"]
    O1["FrozenDefinitions.ai_difficulty"] --> O2["difficulty_rule 查表"]
    O2 --> O3["ai_decision_pass 稳定 pass 序"]
    O3 --> O4["validate_gameplay_command"]
    O4 --> O5["apply_gameplay 内部命令"]
    O5 --> O6["RtsMatch 权威状态"]
  end
  U4 -.->|"两套契约，不互相覆盖"| O3
```

| 图节点 / 边 | 对应符号 | 两边锚 | 状态 |
|---|---|---|---|
| 上游入口 / 三时钟 | `ids.ts` / `MeleeAi.tick` | `openwar3/src/ai/ids.ts:383-385`、`openwar3/src/ai/index.ts:206-242` | `[已核]` |
| 上游库与命令门 | `AiPlayer` / `execute` | `openwar3/src/ai/aiPlayer.ts:331-352`、`openwar3/docs/melee-ai.md:513-516` | `[已核]` |
| 上游倍率 | `setHarvestBonus` | `openwar3/src/sim/world.ts:5459-5463` | `[已核]` |
| 本项目冻结输入 | `FrozenDefinitions` / `with_ai_difficulty` | `crates/w3-core/src/ai_difficulty_injection.rs:18-27` | `[取舍]` |
| 本项目查表与编排 | `difficulty_rule` / `DECISION_PASS_ORDER` | `crates/w3-core/src/ai_difficulty_rules.rs:114`、`crates/w3-core/src/ai_decision_pass.rs:49-58` | `[取舍]` |
| 本项目校验门 | `validate_gameplay_command` / `apply_gameplay` | `crates/w3-core/src/ai_decision_pass.rs:10-14` | `[取舍]` |
| 虚线「两套契约」 | §0.3 T5 已拍板口径 | `docs/references/WC3-MELEE-RULES.md:61,253` | `[取舍]` |

## 4. 核心函数与调用链

`[已核]` 上游链： `tick(dt)` → 三计时器 → `buildPass` / `attackPass` / `AiCaster.pass` → `RtsController.execute` → `SimWorld`（`openwar3/src/ai/index.ts:206-266`、`openwar3/docs/melee-ai.md:509-516`）。`[取舍]` 本项目链： `FrozenDefinitions::ai_difficulty()` → `difficulty_rule` → 六张形状表稳定序 → `ai_decision_pass` 内部命令 → `validate_gameplay_command` → `apply_gameplay`（`crates/w3-core/src/ai_decision_pass.rs:1-16,49-58`）。

### 4.1 两条决策链（时序对照）

`[已核]` 图 4.1 上游时序取自 `buildPass` 十步与 `tryCast` 的 `castUseError` 门（`openwar3/src/ai/index.ts:248-266`、`openwar3/src/ai/casting.ts:605-623`）；`[取舍]` 本项目时序取自 `DECISION_PASS_ORDER` 六步与文件头「产出的命令逐条经既有 `validate_gameplay_command` 校验后 `apply_gameplay`」（`crates/w3-core/src/ai_decision_pass.rs:10-14,49-58`）。

```mermaid
sequenceDiagram
  participant U as openwar3 MeleeAi.tick
  participant UA as AiPlayer / MeleeScript
  participant UE as RtsController.execute
  participant O as 本项目 run_ai
  participant OD as ai_decision_pass
  participant OG as validate_gameplay_command
  U->>UA: buildPass 十步（repairs → harvest → build → spend）
  U->>UA: attackPass / pickTarget
  U->>UA: AiCaster.pass（castUseError 同一门）
  UA->>UE: Command
  UE->>UE: 所有权 / 花费 / 科技 / 食物判据
  O->>OD: ai_difficulty() 为 Some 才进入
  OD->>OD: 六张形状表稳定序（economy → build → wave → casting）
  OD->>OG: 既有 GameplayCommandKind 变体的内部命令
  OG->>OG: apply_gameplay（不入队 / 不注入重放）
  UE -.->|"不引入权威侧 AI 命令注入"| OD
```

| 图节点 / 边 | 对应符号 | 两边锚 | 状态 |
|---|---|---|---|
| 上游三 pass | `tick(dt)` / `buildPass` / `attackPass` | `openwar3/src/ai/index.ts:206-266` | `[已核]` |
| 上游施法门 | `tryCast` / `castUseError` | `openwar3/src/ai/casting.ts:605-623` | `[已核]` |
| 上游命令门 | `execute` 判据 | `openwar3/docs/melee-ai.md:513-516` | `[已核]` |
| 本项目进入条件 | `FrozenDefinitions::ai_difficulty()` | `crates/w3-core/src/ai_difficulty_injection.rs:24-27` | `[取舍]` |
| 本项目稳定序 | `DECISION_PASS_ORDER` | `crates/w3-core/src/ai_decision_pass.rs:49-58` | `[取舍]` |
| 本项目校验门 | `validate_gameplay_command` / `apply_gameplay` | `crates/w3-core/src/ai_decision_pass.rs:10-14` | `[取舍]` |
| 虚线「不引入注入」 | §0.3 T5 三口径 | `openspec/specs/ai-player-lockstep/spec.md:7-20` | `[取舍]` |

`[已核]` 倍率链上游是 `startMeleeAIFor` → `setHarvestBonus` → DEPOSIT 乘一次（`openwar3/src/game/rts.ts:1465-1480`、`openwar3/src/sim/world.ts:29876-29879`）；`[取舍]` 本项目把同一形状收进 `deposit_bonus_numerator` 与 `deposit_amount` 两个纯函数（`crates/w3-core/src/ai_insane_rules.rs:107`、`crates/w3-core/src/ai_economy_rules.rs:126,132`），倍率真值 `[待核]` 运行时注入、不冻结进编译期常量。

## 5. 算法语义

### 5.1 难度分派与稳定 pass（流程对照）

`[取舍]` 图 5.1 把本项目「冻结定义只读分派」画成单入口分叉：未注入 `None` 时整条路径不存在、既有中性 `Gather` 回落逐字节不变（`crates/w3-core/src/ai_decision_pass.rs:14`）；上游对应的是 `difficulty` 字段在构造时置入 `AiPlayer`、其后每 pass 反复读取（`openwar3/src/ai/aiPlayer.ts:331-352,372`）。

```mermaid
flowchart TD
  START["run_ai 目标席"] --> CHECK{"ai_difficulty()"}
  CHECK -->|"None"| NEUTRAL["既有中性决策周期 / Gather 回落"]
  CHECK -->|"Some"| RULE["difficulty_rule(code) 三档语义行"]
  RULE --> P1["economy_repair / economy_harvest / economy_expansion"]
  P1 --> P2["build"]
  P2 --> P3["wave"]
  P3 --> P4["casting（复用 run_ai_casting 单一接缝）"]
  P4 --> GATE["validate_gameplay_command"]
  GATE --> APPLY["apply_gameplay 内部命令"]
  APPLY --> END["不入 CommandBatch / 不注入重放"]
  NEUTRAL --> END
```

| 图节点 / 边 | 对应符号 | 两边锚 | 状态 |
|---|---|---|---|
| 空态回落 | `None` 态中性周期 | `crates/w3-core/src/ai_difficulty_schedule.rs:10,28`、`crates/w3-core/src/ai_decision_pass.rs:14` | `[取舍]` |
| 三档语义行 | `DIFFICULTY_RULES` / `difficulty_rule` | `crates/w3-core/src/ai_difficulty_rules.rs:74,114` | `[取舍]` |
| 六步稳定序 | `DECISION_PASS_ORDER` | `crates/w3-core/src/ai_decision_pass.rs:49-58` | `[取舍]` |
| 施法单一接缝 | `run_ai_casting` | `crates/w3-core/src/ai_decision_pass.rs:6-8`；`openwar3/src/ai/casting.ts:497-524` | `[已核]` / `[取舍]` |
| 校验门与边界 | `validate_gameplay_command` / `CommandBatch` | `crates/w3-core/src/ai_decision_pass.rs:10-14`、`openspec/specs/ai-player-lockstep/spec.md:7-20` | `[取舍]` |
| 上游对照 | `AiPlayer.difficulty` / `meleeDifficulty()` | `openwar3/src/ai/aiPlayer.ts:334,372` | `[已核]` |

### 5.2 三档差异的六张形状表

`[取舍]` 六张表把上游散落在脚本守卫、库方法、文档语义里的差异收成按 `code` 稳定序的静态行：`BUILD_ORDER_RULES`（`crates/w3-core/src/ai_build_order_rules.rs:52`）、`ECONOMY_PASSES` / `HARVEST_SLICES`（`crates/w3-core/src/ai_economy_rules.rs:45,75`）、`TARGET_LADDER` / `CAPTAIN_RULES`（`crates/w3-core/src/ai_captain_rules.rs:64,111`）、`CAST_PASSES` / `CAST_DECISION_ORDER`（`crates/w3-core/src/ai_casting_rules.rs:68,93`）、`INSANE_PRIVILEGES` / `KNOWLEDGE_QUESTIONS`（`crates/w3-core/src/ai_insane_rules.rs:53,67`）、`RACE_PROFILES`（`crates/w3-core/src/ai_race_profiles.rs:39`），与上游四十处 `MELEE_NEWBIE` 守卫 / 四族建造行 / 两问知识门一一形状对照（`openwar3/docs/melee-ai.md:233-245`、`openwar3/src/ai/human.ts:352-373`）。

`[取舍]` 本项目形状表的 `code` 键是回归夹具代表键、不是上游语义真值逐项对齐；三档差异只由 `difficulty_rule` 与六张形状表的查表列体现、不写散落 if 链（`crates/w3-core/src/ai_decision_pass.rs:15-16`），形状数值真值 `[待核]` 按 ADR 0004 运行时读本机合法导出表注入。上游 `Math.floor` / `Math.hypot` / `f64` 与 `tick(dt)` 浮点秒制一律不借（`openwar3/src/ai/aiPlayer.ts:2647,2661`、`openwar3/src/sim/world.ts:29878`、`openwar3/src/ai/index.ts:206-242`）。

### 5.3 Insane 特权与权威迷雾边界

`[取舍]` 图 5.3 把「只读知识门」与「权威迷雾分槽」画成不反写的两条链：上游 `knows()` 门控 `enemyExpansion` / `isTowered` 两问（`openwar3/src/ai/aiPlayer.ts:391-392,2642-2663`），本项目 `knows_gate` 与 `KNOWLEDGE_QUESTIONS` 只作形状分派（`crates/w3-core/src/ai_insane_rules.rs:34,67,95`），迷雾 / 视野按 `R10.5` / §0.3 T3 仍是 `w3-core` 按玩家视角分槽的**权威状态**、进 FNV-1a 哈希 / 快照 / `first_difference()` / 恢复（`docs/references/WC3-MELEE-RULES.md:61`）。

```mermaid
flowchart LR
  Q["KnowledgeQuestion 两问"] --> G["knows_gate(privilege)"]
  G --> R["只读形状分派"]
  FOG["权威迷雾 / 视野分槽（R10.5）"] --> HASH["FNV-1a 状态哈希 / 快照 / first_difference"]
  R -.->|"只读消费、不反写"| FOG
  BONUS["InsanePrivilege::HarvestBonus"] --> NUM["deposit_bonus_numerator"]
  NUM --> AMT["deposit_amount（入账乘一次，仍穿 afterTax）"]
  HASH -.->|"另一套契约"| AMT
```

| 图节点 / 边 | 对应符号 | 两边锚 | 状态 |
|---|---|---|---|
| 两问与门 | `enemyExpansion` / `isTowered` / `knows` | `openwar3/src/ai/aiPlayer.ts:2642-2663` | `[已核]` |
| 本项目只读形状 | `KNOWLEDGE_QUESTIONS` / `knows_gate` | `crates/w3-core/src/ai_insane_rules.rs:67,95` | `[取舍]` |
| 权威迷雾分槽 | `R10.5` / §0.3 T3 | `docs/references/WC3-MELEE-RULES.md:61` | `[取舍]` |
| 倍率形状 | `deposit_bonus_numerator` / `deposit_amount` | `crates/w3-core/src/ai_insane_rules.rs:107`、`crates/w3-core/src/ai_economy_rules.rs:132` | `[取舍]` |
| 上游入账 | `harvestBonus` / `afterTax` | `openwar3/src/sim/world.ts:29876-29879` | `[已核]` |

## 6. 为什么

`[已核]` 上游把难度拆成脚本守卫与引擎特权，是因为经典 AI 本体是安装内 JASS 脚本的逐行移植、脚本里没有难度滑块；`docs/melee-ai.md` 明述「Easy is entirely in the SCRIPT」「Insane is entirely in the ENGINE」，Normal 是两者皆无（`openwar3/docs/melee-ai.md:11-12,231-266`）。`[取舍]` 本项目借的是这张「差异分布图」，用于把三档语义收进静态形状表，而不是借 TypeScript 类结构或脚本解释器；属实现结构解释、不是 WC3 规则条文（`docs/references/WC3-MELEE-RULES.md:253`）。

`[取舍]` 本项目选「冻结定义只读分派」而非「新增权威字段四处同步 + bump」的理由，是难度属**开局冻结输入**而非每帧权威运行态：`with_ai_difficulty` 只重算内容身份、空段时 `compute_defs_hash` 不追加字节、联机两端不一致按既有内容身份校验显式拒绝（`crates/w3-core/src/ai_difficulty_injection.rs:10-22`）。这与上游把 `difficulty` 作为 `AiPlayer` 构造参数、每 pass 读字段的组织不同（`openwar3/src/ai/aiPlayer.ts:331-352`），是本项目按 ADR 0002 / ADR 0004 / `R12.7` 作的边界判断，不冒充上游事实。

`[已核]` 上游 AI 不碰 `SimWorld.random()` 而用私有 Park–Miller 流的理由，是不在 host 单侧推进对局身份随机流（`openwar3/docs/melee-ai.md:520-522`、`openwar3/src/ai/aiPlayer.ts:340-351`）。`[取舍]` 本项目已有单一主流与稳定排序契约，不借鉴第二套随机流、也不据上游口径声称 ADR 0002 跨平台确定性已达成（`docs/decisions/0002-determinism.md`）。

## 7. 优点 / 局限 / 坑点

`[取舍]` 优点：三档差异集中成一张语义表 + 六张形状表 + 唯一编排点，形状可静态回归、不新增权威运行态字段、未注入态逐字节不变；上游「填数组 / 读数组折成同一 pass」的稳定顺序与 `castUseError` 同一 legality gate 都被本项目既有接缝承接（`openwar3/src/ai/index.ts:25-30,248-266`、`crates/w3-core/src/ai_decision_pass.rs:10-16,49-58`）。

`[取舍]` 局限 / 已知限制：① 静态形状表按既有先例不进 `compute_defs_hash`，`code` 键为本项目回归夹具代表键、不是上游语义真值逐项对齐（`crates/w3-core/src/ai_build_order_rules.rs:52`）；② 上游 JASS 脚本解释器、`MeleeScript` TypeScript 契约族、`src/ai/plus/` 原创增强 AI 与 `PLUS_*` 数值不承接（`openwar3/src/ai/script.ts:31-77`、`openwar3/docs/computer-plus.md:448-450`）；③ `tick(dt)` 浮点秒周期 / `Math.hypot` / `f64` / 私有 Park–Miller 流 / authority-side 单端决策均只作对照、不落盘覆盖性结论（`openwar3/src/ai/index.ts:206-242`、`openwar3/src/ai/aiPlayer.ts:340-351`）。CPU 回归不冒充「规则已完整实现 / 已人工验收」，实现状态仍按附录三态判定（`docs/references/WC3-MELEE-RULES.md` §14 第 5 条）。

`[待核]` 只留两类，逐条写清「谁、用什么、怎么消」：① **数值真值**——`INSANE_HARVEST_FACTOR=2`（`openwar3/src/ai/ids.ts:387-402`）、`NEWBIE_FIRST_WAVE_DELAY=240` / `NEWBIE_WAVE_GAP=60`（`openwar3/src/ai/index.ts:37-40`）、`PLUS_*` 数值（`openwar3/docs/computer-plus.md:448-450`）与六张形状表的形状数值，由 `content-owner` + **人工**用玩家本机合法导出表与原版客户端 tooltip / 实战观测核对后按 ADR 0004 运行时注入、不冻结进编译期常量；② **真窗口人工验收 / CI 双平台**——三档闭环、真人 VS AI 打完一局 1v1 Melee、CI 双平台 `verify_all.py` 与双平台 golden hash 逐字节比对，由**人工 / VM**按真窗口 8.x 清单与统一门禁逐项给结论，AI 不代签。

`【待确认】` 以下质疑点**不写成确定结论**，按 `docs/references/UPSTREAM.md:114` 与 `WC3-MELEE-RULES.md` §14 第 2 条回到人拍板：① 上游 authority-side 单端决策 + `RtsController.execute` 下发（`openwar3/docs/melee-ai.md:509-516`）与本项目 §0.3 T5 / `R12.7` 的「各端 `run_ai` 重算、决策不进联机 `CommandBatch`」（`docs/references/WC3-MELEE-RULES.md:61,253`）是两套契约，是否仅作工程实践对照、不引入权威侧 AI 命令注入；② 上游「不作弊」论证依赖「每条 AI 决策经 `execute` 下发」这一前提，在本项目各端重算口径下是否改由 `validate_gameplay_command` 单一接缝承担；③ Insane 两项特权属作弊但被用户 2027-01-01 明确要求纳入三档电脑 AI 范围，倍率真值与 `bypassFog` 只读门落地形态待人工确认（`openspec/changes/ai-computer-full-completion-milestone/design.md:62`）。不拿沉默当授权、不静默改规则、不把上游语义写成「`R-x.y` 已实现」。

## 8. 迁移提示

本段只给对 `crates/` 的建议、不写实现。后续三档闭环回归建议守 `DECISION_PASS_ORDER` 六步稳定序与 `SNAPSHOT_VERSION=29` 不变，专项回归验「决策源唯一与不入帧流」（`openspec/changes/ai-computer-full-completion-milestone/tasks.md` 2.9 / 2.10）；数值真值接入时只换形状表注入数据、不改 `ai_decision_pass` 唯一编排点与 `FrozenDefinitions` 内容身份布局（`crates/w3-core/src/ai_decision_pass.rs:10-16`、`crates/w3-core/src/ai_difficulty_injection.rs:18-27`）。权威状态边界按 ADR 0002：表现层只读消费、不反写 `RtsMatch`，迷雾按 `R10.5` / §0.3 T3 进哈希 / 快照 / `first_difference()` / 恢复；**以上均为建议与登记性对照、不作 WC3 玩法 / 数值 / 规则事实来源**。上游半边详见 [`../openwar3/details/02-三档电脑玩家难度与决策链.md`](../openwar3/details/02-三档电脑玩家难度与决策链.md)。

## 9. 源码定位

固定提交锚 `docs/references/UPSTREAM.md:15`（`f66d2830`，MIT）。以下 `openwar3/` 锚均由 `git show f66d2830:<path>` 实测可打开，`crates/` 锚为本项目工作树实测行号。

| 主题 | 上游锚 | 本项目锚 | 状态 |
|---|---|---|---|
| 三档码与扩散 | `openwar3/src/ai/ids.ts:383-402`、`openwar3/docs/melee-ai.md:221-266` | `crates/w3-core/src/ai_difficulty_rules.rs:18-22,74,114,126,133` | `[已核]` / `[取舍]` |
| 冻结输入与日程 | `openwar3/src/game/rts.ts:1465-1480`、`openwar3/src/ai/aiPlayer.ts:331-352` | `crates/w3-core/src/ai_difficulty_injection.rs:18-27`、`crates/w3-core/src/ai_difficulty_schedule.rs:10,19-28` | `[已核]` / `[取舍]` |
| 三条时钟 / buildPass | `openwar3/src/ai/index.ts:15-56,167-173,206-266`、`openwar3/src/ai/casting.ts:45` | `crates/w3-core/src/ai_decision_pass.rs:49-58`、`crates/w3-core/src/ai_casting_rules.rs:103` | `[已核]` / `[取舍]` |
| 脚本接缝 / 四族 | `openwar3/src/ai/script.ts:31-77`、`openwar3/src/ai/scriptAi.ts:948-964`、`openwar3/src/ai/human.ts:352-373` | `crates/w3-core/src/ai_race_profiles.rs:23,39,75` | `[已核]` / `[取舍]` |
| 六张形状表 | `openwar3/src/ai/index.ts:248-266,272-404`、`openwar3/src/ai/casting.ts:226,497-524,605-623` | `crates/w3-core/src/ai_build_order_rules.rs:52`、`crates/w3-core/src/ai_economy_rules.rs:45,75`、`crates/w3-core/src/ai_captain_rules.rs:64,111`、`crates/w3-core/src/ai_casting_rules.rs:68,93`、`crates/w3-core/src/ai_insane_rules.rs:53,67` | `[已核]` / `[取舍]` |
| Insane 两特权 | `openwar3/src/ai/aiPlayer.ts:391-392,2642-2663`、`openwar3/src/sim/world.ts:5376-5386,5459-5463,29876-29879` | `crates/w3-core/src/ai_insane_rules.rs:95,107`、`crates/w3-core/src/ai_economy_rules.rs:126,132` | `[已核]` / `[取舍]` |
| Computer+ 边界 | `openwar3/docs/melee-ai.md:6-9`、`openwar3/src/ai/plus/index.ts:62-75,2941-2942`、`openwar3/docs/computer-plus.md:160-175,448-495`、`openwar3/src/ai/plus/profile.ts:620,672,762,796-797` | （无对应，明确不接） | `[取舍]` |
| 确定性两套契约 | `openwar3/docs/melee-ai.md:509-526`、`openwar3/src/ai/aiPlayer.ts:340-351,442-445` | `docs/references/WC3-MELEE-RULES.md:61,253`、`openspec/specs/ai-player-lockstep/spec.md:7-20`、`docs/decisions/0002-determinism.md` | `[已核]` / `[取舍]` / `【待确认】` |
| 唯一编排点 | `openwar3/src/ai/index.ts:206-242`、`openwar3/docs/melee-ai.md:513-516` | `crates/w3-core/src/ai_decision_pass.rs:1-16,34-58` | `[已核]` / `[取舍]` |
