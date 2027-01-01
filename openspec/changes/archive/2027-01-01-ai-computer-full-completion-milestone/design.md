## 决策

### D1 本 change 定位为伞 change（总纲），不自行实现功能

用户 2027-01-01 明确要求「还是新建一个总 change，然后多次提交、多个子 change，中途不要停下来一直做完总 change 归档为止」，并指定沿用上一个 `ability-full-completion-milestone` 的方法。故总纲只定义剩余工作分解、子 change 序列、验收与归档条件；具体实现由子 change 承担。业务规则 `R12.7`，1.0 范围 `S1`，核实状态 `[取舍]`（本项目流程决策）。

- **ADR 0002 影响**：总纲不写 Rust、不新增权威状态字段、不进哈希 / 快照；跨平台确定性不受影响。
- **备选**：① 把三档 AI 塞进一个实施型 change → 否，代码预算 / 规格锁定 / 逐批验收都不允许，且用户明确要伞 change；② 只写一条回归就 Complete → 否，用户此前已明确纠正过该定位；③ 以里程碑文档直接当总纲、不建 change → 否，`CODEBUDDY.md §8` 要求新基础能力走 OpenSpec 四件套。
- **架构原则**：单一职责（总纲只编排）、CARP（组合优于继承）、显式失败不静默降级。

### D2 子 change 按 openwar3 AI 子系统与 1.0 AI 要求正交划分

十类子模块各自对应 `openwar3` 固定提交 `f66d2830` 的一组可核验锚与本项目一个 Rust 落点，避免跨主题堆放。业务规则 `R12.7`，核实状态 `[已核]`（锚见「## 参考项目对照」）。

- **ADR 0002 影响**：每个子 change 若新增权威状态字段 MUST 按 `CODEBUDDY.md §5` 四处同步并 bump 三版本号；总纲不预判具体批次是否 bump。
- **备选**：① 按时间顺序随意拆 change → 否，C1–C36 与技能十子 change 先例已证明会重复收敛；② 按 crate 拆 → 否，AI 决策主要集中 `w3-core`，无法正交。
- **架构原则**：高内聚 / 低耦合、按稳定语义边界划分。

### D3 确定性契约与难度注入口径

三档难度 MUST 为各端 `run_ai` 重算可读的同一输入，MUST NOT 作为独立命令注入联机 `CommandBatch` 或回放字节；AI 决策 MUST 经既有 `validate_gameplay_command` + `apply_gameplay` 同一门、无旁路写权威状态，且 MUST NOT 新增第二套随机流（只读既有 match-owned 主 LCG 当前值、不推进）。难度承接形态二选一，由子 change 2 的规格门按实际需要拍板：

1. **冻结定义层只读分派**（当前倾向）：难度由 `MeleeConfig` / 本机合法导出数据派生进 `FrozenDefinitions` 的只读查表（进 `defs_hash` / `content_hash`、已在快照头部与 Ready 摘要同源核对），各端以同一冻结定义构造 `RtsMatch`，`run_ai` 从 `defs` 读难度；不新增权威运行态字段、不 bump 三版本号（沿用 M1「内核零改动不 bump」先例）。代价：难度不能在帧内被权威状态改变，只能作为冻结输入。
2. **权威运行态字段**：新增 `AiState.difficulty` 或复用 `pending_tasks` 稳定键段（与 `JASS_TASK_KEY_BASE` / `AI_CAST_TASK_KEY_BASE=0x4000_0000` 隔离），则 MUST 按 `CODEBUDDY.md §5` 四处同步（哈希 / 快照 / 恢复 / `first_difference()` 独立诊断名），新增字段时 `SNAPSHOT_VERSION` 29→30 并改 `crates/w3-core/src/sim_match_tests.rs:339` 断言、golden hash 重取、反向验证改坏验红。

业务规则 `R12.2` / `R12.4` / `R12.7`，ADR 0002 / 0003 / 0004 / 0005，核实状态 `[已核]`（`openspec/specs/ai-player-lockstep/spec.md:7-20`、`openspec/specs/ai-jass-decisions/spec.md`；`crates/w3-core/src/gameplay.rs:1800-1832`、`crates/w3-core/src/sim_match_world.rs:1539-1588,1656`）；难度形态属 `[取舍]`（本项目设计决定，参考项目无答案）。`openwar3` 的浮点秒 dt 与分数错峰（`BUILD_PERIOD=2` / `ATTACK_PERIOD=1` 于 `openwar3/src/ai/index.ts:25-56,167-173`、`CAST_PERIOD=0.5` 于 `openwar3/src/ai/casting.ts:45`）MUST NOT 照搬，一律换算成整数帧周期与稳定 `PlayerId` / `EntityId` 序。R12.7 已拍板「AI 决策器内部形态为 JASS 脚本解释」（ADR 0003 第七次修订），既有 `run_jass_ai` / `JassScriptDefinitions` / `AiState.pending_tasks` 接缝仍为决策器形态，Rust 静态表只作语义层、不替代决策器。

- **ADR 0002 影响**：AI 决策状态仍是 `AiState` 四处同步；难度只读派生不改帧阶段、不按墙钟补帧；`openwar3` 单端 authority 决策 + 命令下发口径（`docs/melee-ai.md:509-522`）与 R12.7 相悖，只借「同一校验门、无旁路」，不借「注入」。
- **备选**：① 把 AI 决策命令注入联机帧流由权威端计算 → 否，与 R12.7 已拍板「各端重算 + 同步规则」相悖；② 照搬 `PlusProfile` 数值当经典三档 → 否，`src/ai/plus/` 是原创增强 AI、不是经典 WC3 三档复刻；③ 引入 openwar3 的私有 Park–Miller 随机流 → 否，各端重算下新增随机流须进哈希 / 快照，不改既有主流语义。
- **架构原则**：唯一状态所有者、冻结输入边界、只读派生不反写权威状态、DIP（决策器只读注入）。

### D4 归档条件与人工边界

全部子 change 归档、验收线达标、人工清单由人工 / VM 给结论后才归档总 change。业务规则 `R12.7`，核实状态 `[取舍]`；`CODEBUDDY.md §9 / §10`。

- **ADR 0002 影响**：归档只合并 delta specs 到主 specs，不改权威状态 / 哈希 / 快照。
- **备选**：① 提前归档总 change → 否，与「一直做完总 change 归档为止」不符；② AI 代签人工验收 → 否，`CODEBUDDY.md §10` 人工独占。
- **架构原则**：文档与代码同步是硬条款；能自查先自查。

## 架构设计原则对照

- 正确性 / 确定性优先：总纲不触碰 ADR 0002 契约，子 change 各自守四处同步与「决策不进帧流」。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源。
- 分层依赖：`w3-core` 零依赖；子 change 不改上层依赖方向。
- 只读参考不复制代码：`openwar3`（MIT）只借实现逻辑、用 Rust 重写等价功能、不复制 TypeScript 源文件、不引入依赖 / 子模块；`W3AndroidEngine`（AGPLv3）只作 JASS2 / FDF 补充参考且优先级更低。

## 参考项目对照

本总纲命中 `docs/references/UPSTREAM.md` 矩阵 **T4**（`openwar3` 为玩法 / 技能语义主参考，兼 AI 施法 / 条件逻辑）与 **T7**（AI 与 HUD 交互工程实践、`docs/melee-ai.md` / `docs/computer-plus.md` / `src/ai/plus/`）。按「参考优先级」以 `openwar3` 为主参考，`W3AndroidEngine`（AGPLv3）只作补充、不得覆盖其结论；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值仍运行时读本机合法导出表（ADR 0004），`openwar3` README / docs 自述结论一律 `[待核]`、不冒充本项目已验证事实。下列锚均以固定提交 `f66d2830` 核实。

| 结论 | 参考 / 锚（固定提交 `f66d2830`） | 借鉴 | 不借鉴 / 边界 |
|---|---|---|---|
| K1 `[已核]` 三档难度常量与数值 | `openwar3/src/ai/ids.ts:383`（`MELEE_NEWBIE=1`）、`:384`（`MELEE_NORMAL=2`）、`:385`（`MELEE_INSANE=3`）、`:402`（`INSANE_HARVEST_FACTOR=2`） | 三档枚举与 INSANE 双倍采集收益的形状 | 数值真值仍按 ADR 0004 运行时读本机导出表，不冻结成编译期玩法常量；四字符 rawcode / 难度码属 ADR 0001 允许的引擎自研逻辑常量 |
| K2 `[已核]` 难度在脚本与引擎两处分离 | `openwar3/docs/melee-ai.md:221`（The difficulty spread）、`:233`（Easy is entirely in the SCRIPT）、`:246`（Insane is entirely in the ENGINE） | 子 change 1–5 承接脚本侧 newbie 门槛、子 change 7 承接引擎侧 INSANE 特权 | 不照搬 openwar3 的 TypeScript 类结构；本项目按 `w3-core` 既有静态表 + 查表模式落地 |
| K3 `[已核]` INSANE 迷雾特权 | `openwar3/src/ai/aiPlayer.ts:334`（`readonly difficulty`）、`:352`（`bypassFog = difficulty === MELEE_INSANE`）、`:391-392`（`knows` 门）、`:372`（`meleeDifficulty()`） | `knows` 门只作用于「敌方扩张是否可见 / 是否有塔」两问 | 本项目迷雾 / 视野是按玩家视角分槽的**权威状态**（`R10.5` / §0.3 T3、`openspec/specs/authoritative-fog-of-war/spec.md`，进 FNV-1a 哈希 / 快照 / `first_difference()` / 恢复）；`bypassFog` 只作基于权威分槽的只读知识门、表现层只读消费、不反写 `RtsMatch`、不另立第二套网格；敌方主基地与野怪营地是地图数据、不受该门约束 |
| K4 `[已核]` newbie 升级上限 | `openwar3/src/ai/aiPlayer.ts:726`（`difficulty !== MELEE_NEWBIE || level === 1` 才设 build row） | 建造 / 升级决策的易档门槛 | 不改 `WC3-MELEE-RULES.md` 的 `R-x.y` 条文，不把脚本实现选择冒充经典规则 |
| K5 `[已核]` 施法决策与不作弊口径 | `openwar3/src/ai/casting.ts:45,506-523,605-623`（`CAST_PERIOD` / `AiCaster.pass` / `tryCast`）、`openwar3/docs/melee-ai.md:268`（Spells）、`:509`（Where it runs, and why it cannot cheat） | 子 change 6 的施法分层与可用性门 | 本项目 `run_ai_casting` 已承接部分，新增能力 MUST 复用既有接缝、不新增第二套随机流（ADR 0002 §4） |
| K6 `[已核]` Computer+ 与四族策略对照 | `openwar3/src/ai/plus/`（`profile.ts` / `plan.ts` / `power.ts` / `races.ts` / `targeting.ts`）、`openwar3/docs/computer-plus.md` | 子 change 8 的目标选择 / 评分 / 策略表形状对照（「难度差异集中成一张 profile 表」的工程手法） | Computer+ 是原创增强 AI、其数值自述非 WC3 数值，不得当经典四族或经典三档的语义主参考；定制地图 AI 不属 1.0 Melee 范围，不移植 |
| K7 `[取舍]` 决策源落点 | `openspec/specs/ai-player-lockstep/spec.md:7-20`、`openspec/specs/ai-jass-decisions/spec.md`；`WC3-MELEE-RULES.md` §0.3 T5 已拍板口径 | 各端 `run_ai` 重算、决策不进联机 `CommandBatch` | 与 openwar3 单机 host 权威实现不同，本项目按已拍板 lockstep 口径落地，不引入权威侧 AI 命令注入 |
| K8 `[已核]` 决策分 pass 与顺序 | `openwar3/src/ai/index.ts:25-56,91-122,248-266`（`BUILD_PERIOD` / `ATTACK_PERIOD` 三条独立时钟、`buildPass` 顺序）、`openwar3/src/ai/casting.ts:45`（`CAST_PERIOD`）、`openwar3/src/ai/aiPlayer.ts:656,725,860,1389,1394,1889,2250,2443,2489,2900`（`setBuildRow` / `setBuildUpgr` / `runBuildLoop` / `produce` / `research` / `applyHarvest` / `applyRepairs` / `spendSkillPoints` / `refresh` / `order`） | 子 change 3 / 4 / 5 的建造 / 经济 / 波次决策分层与稳定顺序 | 浮点秒周期与分数错峰换算整数帧；不改 `step()` 帧阶段、不新增旁路 |
| K9 `[已核]` 脚本接缝与 native 分层 | `openwar3/src/ai/script.ts:12-30,31-77`（`MeleeScript` 契约族）、`openwar3/src/ai/scriptAi.ts:862-880,948-990`（`registerAiNatives` / `MeleeDifficulty` / `OneBuildLoop` / `SetProduce`） | 子 change 3 / 6 以稳定语义接缝组织策略脚本与施法独立 pass | 本项目用自有整数 VM 与 `JassScriptDefinitions`，不引入其解释器，不改 R12.7 已拍板「决策器内部形态为 JASS 脚本解释」 |
| K10 `[已核]` 不作弊与 INSANE 特权分账 | `openwar3/docs/melee-ai.md:509-522`、`openwar3/docs/computer-plus.md:160-172`、`openwar3/src/game/rts.ts:1465-1480`、`openwar3/src/sim/world.ts:5376-5386,29876-29879` | 子 change 7 把「引擎特权」与「脚本策略」分账、双倍收益只在 DEPOSIT 入账乘一次且仍穿 `upkeepShare` / `afterTax` | 两项特权是作弊，用户 2027-01-01 明确要求三档电脑 AI 故纳入实现范围，但倍率 `[待核]` 按 ADR 0004 运行时注入；`bypassFog` 只作基于权威迷雾分槽的只读知识门、不反写权威态，迷雾按 `R10.5` / §0.3 T3 进哈希 / 快照 / `first_difference()` / 恢复 |
| K11 `[取舍]` 难度需为各端重算可读输入 | `crates/w3-core/src/gameplay.rs:1800-1832`、`crates/w3-core/src/snapshot.rs:147-153,288`、`crates/w3-core/src/sim_match_tests.rs:339`；参考对照报告结论 18 | 子 change 2 在「冻结定义只读分派」与「新增权威字段四处同步 + bump」间按规格门拍板 | 不照搬 openwar3 私有 Park–Miller 随机流；不把 Computer+ 原创 profile 数值当经典三档；结论 18 的「不能只放冻结定义」是 `[取舍]` 判断、非承重约束 |
| K12 `[已核]` 经典四族策略主参考 | `openwar3/src/ai/human.ts:22,40,57,133-134,177,192,239,253,341,352-373`（`HUMAN_AI: MeleeScript`）、`openwar3/src/ai/orc.ts:19,37,56,161-162,194,204,245,253,286,315,342,351,362-382`（`ORC_AI`）、`openwar3/src/ai/elf.ts:29,56,72,178-179,216,251,262,294,321,336,356,367-404`（`ELF_AI`）、`openwar3/src/ai/undead.ts:29,54,73,146-147,176,216,227,330,336-396`（`UNDEAD_AI`）、`openwar3/src/ai/index.ts:6-9,67-87`（`AI_SCRIPT_RACES` / `AI_SCRIPT_FOR`，暗夜文件名 `elf.ai`）、`openwar3/docs/melee-ai.md:16-25`（三层表）、`openwar3/src/ai/ids.ts:1-9` | 子 change 8 四族建造行 / 英雄池 / 技能数组 / 采集切分 / 进攻条件的**经典策略层语义主参考**（四族 `.ts` 是 `human.ai` / `orc.ai` / `elf.ai` / `undead.ai` 的逐行移植） | `src/ai/plus/` 只作对照、不得当经典四族主参考（`docs/melee-ai.md:6-9`、`src/ai/plus/index.ts:62-75`）；数值真值 `[待核]` 按 ADR 0004；不复制 TypeScript 代码、不引入依赖 / 子模块 |

## 验证方式

- `openspec validate ai-computer-full-completion-milestone`、`python tools/scripts/verify_all.py`（Python 部分 + 决策纪要 / 规格门 / 规则文档同步 / 源码分析同步）。
- 子 change 各自在 Debian13 VM 跑 `cargo fmt --all -- --check`、`cargo test -p w3-core --test determinism -- --nocapture`、对应新增回归与 `python3 tools/scripts/verify_all.py`；三档闭环回归与「决策源唯一与不入帧流」在子 change 9 / 10 收口（`tasks.md` 2.9 / 2.10、spec「决策源唯一与不入帧流」Scenario）。
