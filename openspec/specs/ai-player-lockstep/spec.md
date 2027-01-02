# ai-player-lockstep Specification

## Purpose
定义「AI 玩家席位 × 联机 lockstep 接合」的确定性契约：AI 席位的决策在 `w3-core` 内核侧由既有 `run_ai` 各端确定性重算、其决策状态作为权威状态进入状态哈希与快照，联机命令帧流只承载真人玩家命令；使一局 1v1（真人 VS AI）在联机 lockstep session 内可打完、逐帧哈希一致、回放一致。

## Requirements

### Requirement: 内核各端确定性重算与帧流只承载真人命令（R12.7 / R12.2 / §0.3 T5 / S1）

各端 SHALL 以同一冻结定义与外部命令流构造 `RtsMatch`；对局启用 AI 时，`w3-core` 既有 `run_ai` MUST 为唯一决策源、按整数帧在各端重算，不旁路写权威状态。联机命令流 MUST 只承载确认的开局控制与真人输入，不承载 AI 决策；双真人 MUST 无 AI 目标（R12.2 / R12.7 / ADR 0002 / ADR 0005）。历史需求及场景标题保留仅作归档键，含历史快照号与测试项数，均以正文为准。

#### Scenario: 各端重算逐帧哈希一致（R12.2 / R12.4 / R12.7）

- **WHEN** 两个同源模拟执行同一冻结开局批和后续人机命令帧
- **THEN** 各自 `run_ai` 重算同一 AI 席，逐帧哈希相等且无首差异；不存在 AI 决策入外部批、回放或本地静默注入

#### Scenario: 被否方向显式失败（R12.7 / 被否台账 R1 / R2）

- **WHEN** 尝试把 `AiScript` 经联机会话提交为 AI 席位的外部输入，或走另一条客户端本地命令源
- **THEN** 联机权威输入不接纳该注入、不出现两套决策源，参与者在同帧保持一致（R12.2 / R12.4 / R12.7）

### Requirement: AI 决策状态为权威状态并进入哈希与快照（ADR 0002 / R12.4）

AI 目标 SHALL 是按稳定 `PlayerId` 序的**多个**非中立 `PlayerId`（由子 change `ai-multi-target-authority` 承接，取代原「零或一个目标」口径），与 `AiState` 生效的决策日程和待处理状态均为模拟权威状态。目标的存在性及其值、日程与待处理状态 MUST 同步覆盖 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION`（30）定义的快照、快照恢复和 `AiState::first_difference()` 独立诊断名；快照 / 模拟 / 协议版本升为 30，旧版（含 29 与历史 18）显式拒绝（R12.4 / R12.7 / ADR 0002 / ADR 0005）。

#### Scenario: 状态哈希与 v8 快照覆盖 AI 决策状态（R12.4 / ADR 0002 §6-8）

- **WHEN** 以冻结开局批的两条 `SetAi{enabled:true}` 开启两个不同目标，推进到非零帧，捕获 v30 快照，恢复新实例后继续
- **THEN** 两目标和待处理状态保持，按 `next_decision_frame` 继续，无重复决策；主随机流仍按每帧一次的既有规则，后续逐帧哈希一致、无首差异

#### Scenario: 新增字段漏进哈希或快照被拦截（ADR 0002 §8 / Q1）

- **WHEN** 构造只改变第二 AI 目标或日程的两状态，再在缺陷路径漏掉新增目标的哈希、快照、恢复或诊断之一（R12.4 / R12.7）
- **THEN** 正式实现哈希 / 字段判据能区分不同状态且恢复正确；覆盖漏项的回归在缺陷态验红，旧快照不能误加载为单 AI 或无 AI

### Requirement: AI 席位与真人席位对称（R12.7 / R11.4 / R1.1）

AI 席位 SHALL 与真人席位对称——同一 PlayerId 命名空间、同一 `validate_gameplay_command` 校验入口、同一套经济 / 胜负结算，差别只是席位标志；`ClientSession::submit_input` SHALL 把真人玩家普通 / 玩法命令上行同一 `CommandBatch`，MUST NOT 本地静默 `submit_gameplay_command` 注入 AI 命令（R12.7 / R12.2 / R11.4 / ADR 0005 §4）。

#### Scenario: 席位对称与稳定排序（R12.7 / R11.4 / ADR 0002 §3）

- **WHEN** 联机 1v1 以真人席位 + AI 席位装配并推进到结算
- **THEN** 两席位共用同一 PlayerId 命名空间与命令校验入口、`run_ai` 命令按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、AI 席位不另立 PlayerId 空间、胜负结算按同一稳定顺序只结算一次（R12.7 / R11.4 / ADR 0002 §3 / 参考对照结论 7）

#### Scenario: 禁止本地静默注入（R12.2 / ADR 0005 §4）

- **WHEN** 任一联机端点尝试本地静默 `submit_gameplay_command` 为 AI 席位生成命令而不经 relay 帧流
- **THEN** 该路径被禁止或显式失败、两端 `CommandBatch` 完全一致、逐帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`、不产生 desync（`session.rs:92-93` / R12.2 / ADR 0005 §4 / C4）

### Requirement: 打完一局 1v1 的可执行胜负判据（R11.1 / R11.4 / §0.3 T5 / R12.7）

联机 1v1（真人 VS AI）SHALL 能打完一局并产生唯一胜负；冻结开局外部命令夹具（真人玩家命令流）SHALL 驱动摧毁 AI 席位全部建筑、经既有 `resolve_victory` 结算；`run_ai` 现仅空闲单位采集语义、本期 MUST NOT 注入 `AiScript` 的外部命令 / `Leave` 结算（R11.1 / R11.4 / §0.3 T5 / R12.7）。

#### Scenario: 冻结真人命令流摧毁 AI 全部建筑并回放一致（R11.1 / R11.4 / R12.4 / R11.5）

- **WHEN** 联机 1v1 各端以相同冻结开局定义构造 `RtsMatch`（真人席位 + 启用 `run_ai` 的 AI 席位），注入冻结真人命令流（采集 → 建造 → 训练 → 进攻 → 摧毁 AI 席位全部建筑）逐帧推进到建筑全毁，并以同一命令序列回放
- **THEN** 经既有 `resolve_victory` 产生唯一胜者与结算帧、`victory.winner` 为真人玩家、`victory.resolved == true`、只结算一次且按稳定顺序（R11.1 / R11.4）；两端逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节逐条相等、`first_difference()` 为 `None`；回放逐帧哈希与原局一致（R12.4）；重开后 `victory.resolved == false` 且视图为空（R11.5）；`run_ai` 只按整数帧对空闲单位发 `Gather`、不写回命令队列、不注入重放（`sim_match.rs:3231-3261` / ADR 0002 §3 / §4）

#### Scenario: 胜负不依赖外部脚本的 Leave（R11.1 / R11.3 / R12.7）

- **WHEN** 联机 session 不注入 `AiScript` 的 `Leave` / 进攻命令，仅靠真人命令流与内核 `run_ai` 推进
- **THEN** 胜负仍由 `R11.1` 摧毁全部建筑路径分出、不依赖 `AiScript` 的 `Leave` 结算；`R11.3` 认输 / 时限属本期不定的 C 类边界、不被本期验收依赖；各端 AI 决策状态一致、逐帧哈希一致（P2 / P3 已拍板 / Q4 / R11.1 / R11.3 / R12.7）

### Requirement: R1 可移动性过滤与表现层只读（R1.1 / R1.4 / R13.6 / ADR 0002 §5）

联机对局输入翻译 SHALL 复用 R1.4 可移动性过滤；金矿 / 树木 / 主城 / 建筑 / 资源点等不可移动实体 MUST NOT 生成 `Move`、MUST NOT 改变位置，判据由冻结定义层可移动性数据驱动、MUST NOT 用名字 / 段位 / 白名单；输入翻译与 HUD MUST 为表现层只读派生、不进权威状态 / 哈希 / 快照（R1.1 / R1.4 / R9.1 / R13.6 / ADR 0002 §5）。

#### Scenario: 含建筑选中集合不生成 Move（R1.1 / R1.4 / R9.1 / R13.6）

- **WHEN** 联机对局中含农民 + 主城 + 金矿 / 树木 / 建筑的选中集合对地面下达移动指令，或按经典 `M` 键下达移动
- **THEN** 只为可移动单位生成 `Move`、落点按稳定 `EntityId` 顺序分配、过滤后与「只含可移动单位」的落点逐条相同；建筑 / 资源点 MUST NOT 出现在 `Move` 命令集合中、位置不变；生成的命令经 relay 帧流同步、两端逐帧哈希一致（R1.1 / R1.4 / R9.1 / R13.6 / R12.2 / ADR 0002 §5）

### Requirement: 确定性与反向验证（改坏验红）（R12.4 / ADR 0002 §8 / CODEBUDDY.md §5）

确定性验收 SHALL 重跑 `cargo test -p w3-core --test determinism` 和工作区回归，不固化历史项数或 golden 值。新增/修改的权威状态、帧序、排序和恢复测试 MUST 按 CODEBUDDY §5 证明缺陷态失败、修复态通过，经过同一生产接缝或有可审的等价证据（R12.4 / R12.7 / ADR 0002）。

#### Scenario: 反向验证改坏验红（CODEBUDDY.md §5 形态①）

- **WHEN** 缺陷态恢复全局 AI 扫描、遗漏目标快照/哈希、跳过生产帧序约束或复现输入/开局旁路（R12.4 / R12.7）
- **THEN** 对应生产路径回归在缺陷态失败、正常态通过，证据可重现，不另建测试模拟来代替验红

#### Scenario: determinism 26 项重跑（ADR 0002 §2-8 / CODEBUDDY.md §5）

- **WHEN** 应用版本变更后运行 `cargo test -p w3-core --test determinism -- --nocapture` 与工作区回归（R12.4）
- **THEN** 均全绿，按新权威契约更新实际需变更的 golden；30 Hz、Q47.16、稳定排序、FNV-1a 与随机流不被改变

### Requirement: 范围边界与后续承接（S1 / R12.7 / §0.3 T5 / N1–N6）

本期 SHALL 只交付「最小接合」；AI 全量行为（建造 / 训练 / 进攻 / 战斗 / 清野 / 结算）已由 2026-12-18 用户拍板纳入 1.0 并由 M6 的 `jass-vm-triggers` / `ai-jass-decisions` capability 承接，MUST NOT 继续登记为「后续 change / 已知限制」；C 类边界（`R3.5` / `R5.5` / `R11.3` / `R12.5` / `R13.1` / `R13.5` / `R13.7`）仍按 §14 第 2 条回到人拍板、MUST NOT 静默纳入，N1–N6 MUST NOT 纳入、不静默窄化用户 2026-11-14 已拍板的 1.0 范围（S1 / S2 / R12.7 / §0.3 T5）。JASS VM 能力 MUST NOT 解读为开放 N3 自定义地图 / N4 剧情战役形态，两者边界重评如实登记为待拍板（ADR 0003 第七次修订 `docs/decisions/0003-scope.md:190`）。

#### Scenario: 范围边界如实登记（P3 已拍板 / §14 第 2 条）

- **WHEN** 核对本期 capabilities / tasks 的交付范围与 1.0 范围张力
- **THEN** 本期只含 AI 席位接合 + 打完一局 + 逐帧 / 回放一致；AI 全量行为、C 类边界、N1–N6、联机底座重做均登记为后续 change / 不做、不冒充已实现、不静默改活文档（P3 已拍板 / §14 第 2 条 / S1 / S2 / N1 / R12.7）

#### Scenario: 本地 AiScript 夹具归位（N1 / R12.7 / Q3）

- **WHEN** 本地 `melee` 窗口开发夹具运行既有 16 组合回归
- **THEN** `AiScript`（`SetAi{enabled:false}`）保留为开发夹具、不列 1.0 验收线、既有 16 组合回归不改动；联机 session 与本地夹具 `SetAi` 二值互斥、不双重发命令（P2 已拍板 / Q3 推荐 / N1 / R12.7 / `ai.rs:188-217,238,556`）

#### Scenario: M6 承接后范围与人工清单核对（S1 / R12.7 / §0.3 T5 / ADR 0003）

- **WHEN** 收尾核对 M6 capabilities、`decision-memo.md` 人工清单与 `git diff -- crates/w3-net/` / `w3net.proto`
- **THEN** AI 六类行为已由 M6 承接、C 类边界与 N1–N6 未被静默纳入、§0.3 T5 三口径不变、无 proto / 命令变体 / 帧阶段扩范围；真窗口 8.x / 完整一局 1v1 Melee 人工验收 / CI 双平台 / 双平台 golden hash 比对一律「待人工 / 待 VM」、不标通过，M7 统一清人工清单（里程碑 `:57` / `CODEBUDDY.md §10`）

### Requirement: FNV 空间装配下 AI 外部命令源确定性且目标落在对局定义空间

本地开发夹具 `AiScript` / `MeleeDriver` 在 FNV 空间装配的对局中 SHALL 继续以「开局一次性入队、带固定 `ExecuteFrame` / `PlayerId` / `Sequence`」的方式产出确定性外部命令；训练 / 施法 / 研发目标 `DefId` MUST 落在当前对局 `FrozenDefinitions` 的 FNV 键集合内，MUST NOT 使用 `melee::defs::*` 合成整数段常量、`decision-memo.md` C11 的 B 组该类常量 MUST 清零（A 组白名单见 `design.md` D2 / `decision-memo.md` C11）。AI 席位与真人席位对称、AI 命令 MUST NOT 覆盖仍有效的玩家命令、完整重放 MUST NOT 双重注入内部 AI 命令（`WC3-MELEE-RULES.md` R12.7 / R12.2 / R12.4 / R11.4、ADR 0002 §3 §4 / ADR 0005）。

#### Scenario: FNV 对局 AI 命令逐帧确定性

- **WHEN** 用相同种子与同一份导出表装配两台 FNV 空间对局并推进若干逻辑帧
- **THEN** 两台逐帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`；AI 命令目标全部命中当前对局定义，未命中者显式拒绝入队而非静默丢弃（R12.4 / R12.7 / ADR 0002 §6）

#### Scenario: 敌方主城摧毁后胜负结算

- **WHEN** FNV 空间对局中敌方主城消失
- **THEN** `MeleeDriver` 按当前冻结帧号提交既有 `Leave`、由既有 `resolve_victory` 产生唯一胜负结果，逐帧检测 MUST NOT 因刷新率 / 卡顿粒度不同而改变提交帧（R11.1 / R12.4 / `ai-player-lockstep` 既有 Requirement）

#### Scenario: 反向验证

- **WHEN** 把 AI 脚本目标改回合成整数段 `DefId`、或让命令提交时机依赖墙钟粒度（缺陷态）
- **THEN** 「目标命中对局定义」与「双实例哈希一致」的反例断言 MUST 失败、修复态通过（改坏验红，`CODEBUDDY.md §5` 形态① / R12.4）

### Requirement: 联机可玩窗口 AI 席位由 run_ai 唯一决策

Melee 真人对 AI SHALL 只以冻结开局帧 0 的 `SetAi{enabled:true}` 启用对手席 2；双真人 MUST NOT 发 `SetAi`、MUST 无 AI 目标。`SetAi` 的 `GameplayCommand.player_id` SHALL 是目标；未分配 / 中立目标不得开启，错席关闭不得清除他席。`is_playable_ai_target` 的「Spawn 确立的存活归属实体」判据 MUST 在静态预放改派生后继续成立：派生实体 MUST 由同一冻结身份在 `RtsMatch` 创建时按稳定顺序确立存活归属，未确立者不得成为 AI 目标。各端 `run_ai` 重算口径 MUST NOT 改变、只择该席实体，AI 决策 MUST NOT 进联机命令帧流或回放（R1.1 / R12.2 / R12.4 / R12.7 / ADR 0002 / ADR 0005）。

#### Scenario: 联机窗口不注入 AiScript（R12.7 / 被否台账 R1 / R2）

- **WHEN** 双真人和人机 Melee 开局后，在两席与中立方各设能触发旧 AI 扫描的空闲实体，静态摆放由派生建立
- **THEN** 双真人没有对战玩家 AI 决策；人机只有席 2 被 `run_ai` 控制，席 1 和中立不受该逻辑操作；命令批不含外部 `AiScript` 的训练、施法或退出命令，既有本地夹具仍不双重发命令

#### Scenario: 注入 AiScript 被显式拒绝（改坏验红，CODEBUDDY.md §5 形态①）

- **WHEN** 生产联机输入尝试用未登记的 AI 席上行 `AiScript`，或从真人常规输入发 `SetAi`（R12.2 / R12.7）
- **THEN** 均不进入联机权威批，反例经接入旧逻辑验红；不改仅本地开发夹具的外部脚本入口

#### Scenario: 错席关闭与无效目标不影响已启用席（R1.1 / R12.4 / R12.7）

- **WHEN** 在内核命令路径为合法敌席开启 AI 后，对其他席发关闭，再尝试为中立 / 未分配席开启，最后关闭原目标
- **THEN** 错席关闭不影响原目标及日程，无效开启不获得目标；关闭原目标使其停算，不改变实体本身的 owner，断言能识别旧实现忽略目标的缺陷

#### Scenario: 派生实体下 AI 目标合法性不退化（R1.1 / R12.4 / R12.7）

- **WHEN** 静态预放改由冻结身份派生后，以同一 seed 构造两台同源对局并启用席 2 的 AI，另以缺陷态让派生实体未确立存活归属却尝试成为 AI 目标
- **THEN** 正式态 `is_playable_ai_target` 仍只接受由 Spawn / 派生创建路径确立的存活归属实体，两台逐帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`、各端 `run_ai` 重算一致；缺陷态对应回归验红，不出现中立 / 无主实体被 AI 接管

### Requirement: 完整 JASS VM + 触发器作为 AI 决策器内部形态（2026-12-18 用户拍板 / R12.7 / §0.3 T5 / S1）

完整 JASS VM + 触发器 SHALL 纳入 1.0 并由 M6 承接：AI 决策器内部形态为 JASS 脚本解释，覆盖 R12.7 六类行为（建造 / 训练 / 进攻 / 战斗 / 清野 / 结算）。脚本 MUST 运行时读玩家本机合法客户端导出、不入库、不复制 AGPLv3 代码（ADR 0001 / 0003 第七次修订）。执行 MUST 落在 30 Hz 整数帧、`SimFixed` Q47.16、稳定 `EntityId` 序内，MUST NOT 引入墙钟 / 浮点权威态 / 第二大状态所有者；脚本身份经 `compute_defs_hash` 进 `defs_hash` / `content_hash` 快照头部，缺源脚本时中性回落且既有行为逐字节不变（ADR 0004）。触发器事件 / 条件 / 动作与原生函数子集 SHALL 按稳定触发序数据驱动分派、MUST NOT 用脚本名 / rawcode 白名单（OCP / DIP / R7.6）。§0.3 T5 已拍板的各端 `run_ai` 重算、决策不进联机 `CommandBatch`、AI 席位由冻结开局命令指定三口径不变（`WC3-MELEE-RULES.md:59,251`）。R7.6 道具效果专门边界不变：道具 abilList / 效果继续走 `EffectDef` 组合与 `Settlement` 单一所有者、MUST NOT 由 VM 直接执行任意 JASS 技能。[已核：2026-12-18 用户拍板与 §0.3 T5 三口径；待核：脚本清单与原生函数子集条目数，运行时读本机导出数据核对消除]

#### Scenario: JASS 脚本决策各端重算一致且不出命令帧

- **WHEN** 两台同源对局以同一冻结开局与真人命令流推进，AI 席位启用 JASS 脚本决策并覆盖六类行为
- **THEN** 各端 `run_ai` 重算逐帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`、联机 `CommandBatch` 不含任何 AI 决策或脚本字节、脚本只在运行期从本机合法导出读取且仓库无脚本 / 资产入库；缺陷态（脚本决策注入权威批或墙钟参与）对应回归验红

#### Scenario: M6 VM 与触发器闭环、零资产与内容身份（R7.6 / R12.4 / ADR 0001 / 0004）

- **WHEN** 以注入脚本与合成回落分别构造对局，触发事件 / 条件 / 动作并在帧 N 捕获含 VM 执行状态的快照、恢复后继续到帧 M
- **THEN** 合法事件按稳定序分派到动作且真改权威状态、非法 / 错配显式拒单，双实例交错逐帧哈希与快照一致、`first_difference()` 为 `None`，快照恢复从 N+1 继续无重复执行；注入值只改变运行时派生结果、仓库零脚本 / MPQ 派生表 / 四字符 rawcode / 原版字段名，中性回落与原行为逐字节一致（R12.4 / §14 / ADR 0002 §6-8 / `CODEBUDDY.md §5` 形态① / ②）

### Requirement: AI 施法决策复用既有 `run_ai` 接缝

系统 SHALL 在既有 `run_ai` / `AiState.pending_tasks` 接缝上为 AI 席位已学技能做确定性施法决策，复用 `SetAi` 目标校验、决策周期、`validate_gameplay_command` 同源校验与「内部命令不入队 / 不注入重放」口径；相关 ADR：0002 / 0003 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R12.7` / `R12.2` / `R12.4` 与 `S1` 为需求源，1.0 范围 S1–S6 不变。决策 MUST NOT 新增第二套 AI 决策源或绕过 `step()` 的旁路写入（§0.3 T5 / ADR 0002 §5）。

#### Scenario: 决策按稳定序产出且真改权威状态（R12.7 / R12.2）

- **WHEN** AI 决策帧到达、席上存在已学技能（`ability_levels` 稳定键序）与合法目标（稳定 `EntityId` 序），且同一可用性检查（法力 / 冷却 / 实体合法性）通过
- **THEN** 经 `GameplayCommandKind::Cast` 与 `apply_gameplay` 在 `step()` 内产生真实施法效果，决策计数登记进既有 `AiState.pending_tasks` 稳定键序、不新增权威状态字段；MUST NOT 把内部施法命令写回命令队列或注入回放；注入 JASS 脚本时仍由既有脚本决策、本路径逐字节不变（验证见 `tasks.md` 4.1 / 4.2）

#### Scenario: 各端重算逐帧一致且退化态验红（R12.4 / ADR 0002）

- **WHEN** 联机两端以同一冻结开局定义与真人命令流推进 AI 席位，并刻意把决策顺序改成不稳定顺序 / 把内部命令塞进帧批 / 漏接 `pending_tasks`
- **THEN** 联机命令帧流只承载真人命令、各端 `run_ai` 重算逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致、`first_difference()` 为 `None`；三类退化实现被专项回归（含形态①反例元断言）拦截；零新增权威运行态字段、三版本号仍 24（验证见 `tasks.md` 4.2）

#### Scenario: 人工边界与不冒充验收（§10 / §14 第 5 条）

- **WHEN** 收尾核对人工清单与实现状态
- **THEN** 真窗口「真人 VS AI 打完一局 1v1 Melee」/ 同机双窗 / 跨机 LAN / CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过；CPU 判据与 VM 门禁 MUST NOT 冒充「规则已完整实现 / 已人工验收」；实现状态仍按 `WC3-MELEE-RULES.md` 附录三态判定为「部分落地」、不升级

### Requirement: AI 施法按技能语义选目标

系统 SHALL 让 `run_ai_casting` 按技能语义（友方治疗 / 增益 vs 敌方伤害）分离目标池，并以确定性整数评分选目标，复用既有 `SetAi` 目标校验、决策周期、`validate_gameplay_command` 同源校验与「内部命令不入队 / 不注入重放」口径；相关 ADR：0002 / 0003 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R12.7` / `R12.2` / `R12.4` 与 `S1` 为需求源，1.0 范围 S1–S6 不变。决策 MUST NOT 新增第二套 AI 决策源或绕过 `step()` 的旁路写入（§0.3 T5 / ADR 0002 §5）。

#### Scenario: 友敌池分离与整数评分（R12.7）

- **WHEN** AI 决策帧到达、席上存在已学技能（`ability_levels` 稳定键序），且 `ActionSlot` 表含 `Heal` / `BuffStat` 动作（友方类）或不含（敌对类）
- **THEN** 友方类从同席存活单位按整数 HP 比例（最低优先）、稳定 `EntityId` 序破平局选目标；敌对类从敌席存活单位按稳定 `EntityId` 序选目标；两类 MUST 经同一法力 / 冷却 / 实体合法性门控，产出的内部 `Cast` 命令与决策计数登记进既有 `AiState.pending_tasks`、不写回命令队列 / 回放（验证见 `tasks.md` 4.1 / 4.2）

#### Scenario: 各端重算一致且退化态验红（R12.2 / R12.4 / ADR 0002）

- **WHEN** 联机两端以同一冻结开局定义与真人命令流推进 AI 席位，并刻意把目标选择改成不稳定顺序 / 友敌池混用 / 漏接 `pending_tasks`
- **THEN** 各端 `run_ai` 重算逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致、`first_difference()` 为 `None`，联机命令帧流只承载真人命令；三类退化实现被专项回归（含形态①元断言与 A-B 改坏验红）拦截；零新增权威运行态字段、三版本号仍 24（验证见 `tasks.md` 4.2 / 5.1）

#### Scenario: 人工边界与不冒充验收（§10 / §14 第 5 条）

- **WHEN** 收尾核对人工清单与实现状态
- **THEN** 真窗口「真人 VS AI 打完一局 1v1 Melee」/ 同机双窗 / 跨机 LAN / CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过；CPU 判据 MUST NOT 冒充「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级

### Requirement: AI 施法确定性类别优先级

系统 SHALL 让 `run_ai_casting` 按技能动作组合派生的整数类别权重排序已学技能，再走既有法力 / 冷却 / 同源校验与友敌池目标选择；相关 ADR：0002 / 0003 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R12.7` / `R12.2` / `R12.4` 与 `S1` 为需求源，1.0 范围 S1–S6 不变。决策 MUST NOT 新增第二套 AI 决策源、旁路 `step()` 写入或权威运行态字段（§0.3 T5 / ADR 0002 §5）。

#### Scenario: 类别权重稳定排序（R12.7）

- **WHEN** AI 决策帧到达、席上存在多条已学技能（`ability_levels` 稳定键序）
- **THEN** 按纯函数从 `CODE_ACTION_SLOTS` / `ABILITY_SEMANTICS` 动作组合派生整数类别权重（召唤 > 治疗 / 增益 > 伤害 > 其它），以「权重降序 + 原 `ability_levels` 键序升序」稳定排序后遍历；权重为编译期常量、不进权威运行态 / 状态哈希 / 快照；`pending_tasks` 独立键基址 `0x4000_0000` 不变，键表示决策序属 `[取舍]` 并如实登记（验证见 `tasks.md` 4.1 / 4.2）

#### Scenario: 各端重算一致且退化态验红（R12.2 / R12.4 / ADR 0002）

- **WHEN** 联机两端以同一冻结开局定义与真人命令流推进 AI 席位，并刻意把排序改成不稳定顺序 / 漏接 `pending_tasks` / 把类别权重写进权威运行态
- **THEN** 各端 `run_ai` 重算逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致、`first_difference()` 为 `None`，联机命令帧流只承载真人命令、内部 `Cast` 不入队 / 回放；退化实现被专项回归（含形态①元断言与 A-B 改坏验红）拦截；零新增权威运行态字段、三版本号仍 24（验证见 `tasks.md` 4.2 / 5.1）

#### Scenario: 人工边界与不冒充验收（§10 / §14 第 5 条）

- **WHEN** 收尾核对人工清单与实现状态
- **THEN** 真窗口「真人 VS AI 打完一局 1v1 Melee」/ 同机双窗 / 跨机 LAN / CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过；CPU 判据 MUST NOT 冒充「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级

### Requirement: 三档 AI 里程碑汇总验收与三类文档同步收口

系统 SHALL 按伞 change `ai-computer-full-completion-milestone` 的 `tasks.md` §2.10 / §3 与 `proposal.md` 归档条件汇总验收十个子 change：收口时 MUST 核对十个子 change 归档状态与主 specs 合并结果（含主 `openspec/specs/ai-difficulty/spec.md`）、总纲 `tasks.md` §1 / §2 / §3 全勾、三档 AI CPU 回归与 `cargo test -p w3-core --test determinism` / `cargo fmt --all -- --check` / 三个知识库门禁 / `python tools/scripts/verify_all.py` 全绿、决策源唯一与不入联机帧流及形态①反例元断言结论齐全；MUST NOT 以本 change 自身的一条回归或一句「已完成」冒充十个子 change 已实施 / 已归档 / `R12.7` 规则已完整实现 / 人工验收已通过。收口 MUST 由对应 owner 完成三类文档同步：① `docs/references/WC3-MELEE-RULES.md` §15 变更记录与附录「规则 → 实现覆盖对照」按该文 §14 第 5 条只追加实现状态、不改 `R-x.y` 条文正文 / S1–S6 / 参考项目数量；② `docs/porting/openwar3/**` 按上游 token 就地刷新 details 条目 / 最近 `00-索引.md` 登记 / 对照表（九段结构、front matter、编号不重排）；③ `docs/analysis/core/**` 按 `F:` owner 映射回写七段结构篇目与分组 `00-索引.md` 登记，`docs/INDEX.md` 逐文件登记与「改名 / 重定向表」同步。人工清单 MUST 如实标注：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，`WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定升级属人工拍板、未升级如实登记，AI 不代签；全部达标后才 MUST 归档伞 change。收口只合并 delta specs 与文档结论，MUST NOT 改权威状态 / 帧序 / 命令排序 / 哈希编码 / 快照字段集合、MUST NOT 新增权威运行态字段、MUST NOT bump 三版本号；系统 MUST 沿用形态①「冻结定义只读分派」，AI 决策 MUST 落在既有 `run_ai` 各端重算接缝内、MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流；未注入态中性 `Gather` 回落 MUST 逐字节不变。若前序子 change 实施期新增权威字段，MUST 声明该字段进入 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 29）、同时进入恢复与 `first_difference()`，并按 `CODEBUDDY.md §5` 完成 29→30、golden hash 重取与反向验证改坏验红。业务规则 `R12.7` / `R12.2` / `R12.4`、`R10.5` / `R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」。

#### Scenario: 十个子 change 归档与主 specs 合并核对

- **WHEN** 收口时执行 `openspec list` / `openspec list --specs` 并核对十个子 change 归档状态、主 specs 合并结果与总纲 tasks 全勾
- **THEN** 十个子 change MUST 全部归档、delta MUST 合并进主 specs、总纲 tasks §1 / §2 / §3 MUST 全勾，未完成项 MUST 保持未勾选并如实登记；三档 AI CPU 回归、`determinism`、`verify_all.py` 的 Python 部分结论齐全（`R12.2` / `R12.4` / `R12.7`）

#### Scenario: 三类文档同步收口与人工边界

- **WHEN** 收口时按三类文档同步清单核对 `docs/references/WC3-MELEE-RULES.md` §15 / 附录覆盖对照、`docs/porting/openwar3/**`、`docs/analysis/core/**` 与 `docs/INDEX.md` 逐文件登记，并复查人工清单
- **THEN** 三类结论 MUST 逐批齐全、就地更新且编号不重排，`check_porting_docs.py` / `check_analysis_docs.py` 与 `verify_all.py` 的 Python 部分通过；真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS / ARM64 / 其它 rustc 版本一律「待人工 / 待 VM」、附录 R12.7 覆盖判定升级属人工拍板，AI 不代签；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」

#### Scenario: 形态①反例元断言（收口不冒充完成 / 不入帧流）

- **WHEN** 故意构造「十个子 change 未归档却判总 change 可归档」「三类文档同步结论缺失却判收口完成」「人工清单被 AI 代签」「AI 决策命令注入 `CommandBatch` / 回放字节」「第二套 AI 决策源或随机流」「注入未进 `defs_hash`」「未注入态被改写」缺陷态
- **THEN** 对应回归 / 门禁 MUST 验红、修复态 MUST 通过，`CODEBUDDY.md §5` 形态①反向验证成立；联机 `CommandBatch` 与回放字节 MUST 与既有基线逐字节一致，收口只合并 delta specs 与文档结论、不触碰 ADR 0002 契约（`R12.2` / `R12.4` / `R12.7`）

### Requirement: 按 openwar3 完整实现三档电脑 AI 的子 change 序列与进度跟踪

系统 SHALL 以本总 change 为伞，把「按 `openwar3` 固定提交 `f66d2830` 的 AI 源码设计用 Rust 写完 1.0 要求的简单 / 中等 / 令人发狂三档电脑玩家 AI」分解为难度语义 / 难度注入 / 建造训练升级 / 采集维修扩张 / captain 波次 / 施法决策 / INSANE 特权 / 四族策略 / 确定性回归 / 汇总收口十类子功能模块，每类 MUST 由独立子 change 走四件套 + 规格门 + Rust 实现 + CPU 回归 + 形态①反向验证 + 三类文档同步结论并归档；总纲 `tasks.md` MUST 逐项跟踪子 change 完成状态、MUST NOT 以总 change 自身的单条回归冒充子模块完成。AI 决策 MUST 落在既有 `run_ai` 各端重算接缝内，MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源。业务规则 `R12.7` / `R12.2` / `R12.4` / `R1.1` / `R9.3`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`docs/references/UPSTREAM.md`「参考优先级」与矩阵 T4 / T7；`openspec/specs/ai-player-lockstep/spec.md` 各端重算口径。

#### Scenario: 子 change 逐个承接

- **WHEN** 按总纲新建某个子 change
- **THEN** 该 change MUST 声明所依据的 `openwar3` 固定提交 `f66d2830` 逐锚对照、Rust 落点、CPU 回归与反向验证、三类文档同步结论，并在归档后由总纲 tasks 对应项勾选

#### Scenario: 总纲不冒充实现

- **WHEN** 总 change 自身只有总纲四件套与进度勾选
- **THEN** 结论 MUST NOT 写成「三档电脑 AI 已完整实现」，未完成子 change MUST 保持未勾选并如实登记

#### Scenario: 决策源唯一与不入帧流

- **WHEN** 任一子 change 把 AI 决策接入对局
- **THEN** 决策 MUST 经 `w3-core` 既有 `run_ai` 接缝按整数帧确定性重算，联机命令帧流 MUST 只承载真人命令、不含 AI 决策或脚本字节，双真人 MUST 无 AI 目标

### Requirement: 总 change 归档条件与验收

系统 SHALL 仅在十个子 change 全部归档并合并主 specs、总纲 tasks 全勾、三档 AI CPU 回归与 `cargo test -p w3-core --test determinism` 全绿、`WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定按人工拍板升级、真窗口 `8.x` 人工清单与 CI 双平台 / 双平台 golden hash 比对由人工 / VM 给出结论后，才允许归档本总 change；MUST NOT 以 CPU 回归 / 离屏截图 / 同机结果冒充「规则已完整实现 / 已人工验收」，AI 不代签。业务规则 `R12.7` / `R12.2` / `R12.4`，1.0 范围 `S1`；`CODEBUDDY.md §3 / §5 / §8 / §9 / §10`。

#### Scenario: 归档前核对

- **WHEN** 提出归档本总 change
- **THEN** MUST 逐项核对十个子 change 的归档状态、总纲 tasks 勾选、主 specs 合并结果、三类文档同步结论与人工验收清单，缺一项即不得归档

#### Scenario: 人工验收不代签

- **WHEN** CPU 回归与门禁给出全绿结果
- **THEN** 真窗口 `8.x` 清单与 CI 双平台 MUST 保持如实标注状态，未标通过的一律不冒充通过

### Requirement: 协议零真人数 `[Ai, Ai]` 席位表与同源校验

系统 SHALL 让 `w3-net::MeleeConfig::new(0)` 产出稳定序 `[Ai, Ai]` 双 AI 席位表，并以 `ai_targets()` 给出按 `PlayerId` 升序的有序多目标；`digest_input` / `parse_welcome_melee` / `ReadyClaim::new` / `validate` MUST 共用同一合法值域校验，零真人数与既有 1|2 真人数形态各自确定性、非法值 MUST 显式失败、MUST NOT 静默降级或新增权威运行态字段。席位表属冻结开局输入，MUST NOT 进入每帧 `compute_state_hash()` 或由 `SNAPSHOT_VERSION` 定义的快照（当前 29，本批由子 change 2 bump 30）。AI 决策 MUST 落在 `w3-core` 既有 `run_ai` 各端重算接缝内，MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流；协议值域变化触发的三版本号 29→30 全套 MUST 由子 change `ai-multi-target-authority` 统一处理。业务规则 `R12.7` / `R12.2` / `R12.4` / `R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`vera20k/docs/Networking.md:113-118`、`openwar3/src/net/lobbySetup.ts:520-559`（固定提交 `305ea3a75` / `f66d2830`）作只读对照。

#### Scenario: 零真人席位表与同源校验

- **WHEN** 以 `MeleeConfig::new(0)` 构造并分别经 `digest_input` / `parse_welcome_melee` / `ReadyClaim::new` / `validate` 往返
- **THEN** `roles` MUST 为 `[Ai, Ai]`、`ai_targets()` MUST 为按 `PlayerId` 升序的两个目标，四条路径摘要一致、既有 1|2 真人数形态逐字节不变；非法 `human_count` 与非同源描述符 MUST 显式失败（`R12.2` / `R12.4`）

#### Scenario: 决策源唯一与帧流只承载真人命令

- **WHEN** 零真人房间开局并推进若干整数帧
- **THEN** 联机 `CommandBatch` / 回放字节 MUST 不含 AI 决策或脚本字节，各端 `run_ai` 重算同一两席、逐帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`，不出现第二套随机流（`R12.7` / §0.3 T5）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「`ai_targets()` 顺序不稳定」「四路径值域不共用」「零真人数静默降级为 1 真人」「AI 决策注入 `CommandBatch`」缺陷态
- **THEN** 对应回归 MUST 在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.4` / `R12.7`），证据可重现，不另建测试模拟代替验红

### Requirement: 多 AI 目标权威态四处同步与三版本号 29→30 全套

系统 SHALL 把 `w3-core::AiState` 由「零或一个 AI 目标」扩为按稳定 `PlayerId` 序的多目标权威运行态；新增权威状态字段 MUST 声明进入 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 29，本批 bump 30），且 MUST 同时进入 `restore_snapshot()` 恢复与 `AiState::first_difference()` 独立诊断名四处同步。`PROTOCOL_VERSION` / `SNAPSHOT_VERSION` / `SIM_VERSION` MUST 29→30 全套、旧版本 MUST 显式拒绝，golden hash MUST 按新实现连跑两次实跑重取、反向验证 MUST 改坏验红（`CODEBUDDY.md §5` 形态①）。两 AI 决策 MUST 沿用 `w3-core` 既有 `run_ai` 各端重算接缝与单一 `next_decision_frame` / `decision_period` + 稳定席位序，MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流、MUST NOT 按墙钟补帧或改 `step()` 帧阶段。本 change MUST 以 `## MODIFIED Requirements` 就地收口主 `openspec/specs/ai-player-lockstep/spec.md` 的「零或一个目标」与 v18 版本号措辞。业务规则 `R12.7` / `R12.2` / `R12.4` / `R10.5`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`openwar3/src/game/rts.ts:1215-1255`、`vera20k/docs/Networking.md:120-125`（固定提交 `f66d2830` / `305ea3a75`）作只读对照。

#### Scenario: 多目标四处同步与快照恢复

- **WHEN** 以冻结开局批的两条 `SetAi` 启用两个不同 `player_id` 的目标，推进到非零帧，捕获 v30 快照、恢复新实例后继续
- **THEN** 两目标的存在性与值、日程与待处理状态 MUST 同步覆盖 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照（当前 29，本批 bump 30）、`restore_snapshot()` 恢复与 `first_difference()` 独立诊断名；按 `next_decision_frame` 继续、无重复决策、主随机流仍按每帧一次既有规则（`R12.4` / `CODEBUDDY.md §5`）

#### Scenario: 三版本号全套与 golden hash 重取

- **WHEN** 应用版本变更后运行 `cargo test -p w3-core --test determinism -- --nocapture`，并以旧 29 版本快照 / 会话描述符尝试加载
- **THEN** `PROTOCOL_VERSION` / `SNAPSHOT_VERSION` / `SIM_VERSION` MUST 同为 30，旧版本 MUST 显式拒绝、不误加载为单 AI 或无 AI；golden hash MUST 按新实现连跑两次实跑重取且两跑逐字节一致，30 Hz / Q47.16 / 稳定排序 / FNV-1a 不变（ADR 0002 §6-8 / ADR 0005）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「只改第二目标却漏进哈希 / 快照 / 恢复 / 诊断之一」「两目标日程不稳定序」「AI 决策注入联机 `CommandBatch`」「新增第二套随机流」缺陷态
- **THEN** 正式实现 MUST 能区分不同多目标状态且恢复正确；覆盖漏项与决策源退化的回归在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.4` / `R12.7`），证据可重现

### Requirement: 房间电脑席位三档难度与会话扩码及 `LaunchConfig` 折入

系统 SHALL 让 `w3-client::RoomSlot` 承载与 `w3_core::AiDifficulty` 同口径的三档难度，`put_slot` / `read_slot` 会话描述符 MUST 扩码并让旧码显式失败、不静默降级；菜单 `launch_config()` MUST 把房间难度折进 `LaunchConfig.ai_difficulty`，沿用 `FrozenDefinitions::with_ai_difficulty` 的 `0xA1`+码段口径进 `defs_hash` / `content_hash` 内容身份、各端同源，双 AI 共用全对局难度档。难度属冻结开局输入，MUST NOT 新增权威运行态字段、MUST NOT 进入由 `SNAPSHOT_VERSION` 定义的快照（当前 29，经子 change 2 bump 30）之外的每帧运行态哈希、MUST NOT 冻结数值真值进编译期常量（`[待核]` 按 ADR 0004 运行时读本机合法导出表）。AI 决策 MUST 仍在 `w3-core` 既有 `run_ai` 接缝内、不注入联机 `CommandBatch`。业务规则 `R12.7` / `R12.2` / `R12.4` / `R9.3`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`openwar3/src/ui/playerSlots.ts:63-79`、`vera20k/src/net/lan_messages/setup.rs:163-169` 作只读对照。

#### Scenario: 三档难度与会话扩码同源

- **WHEN** 在房间两个电脑槽位均选「令人发狂」，经 `put_slot` 写入、`read_slot` 读出并构造 `LaunchConfig`
- **THEN** 三档 MUST 两两可区分、`put_slot` / `read_slot` 往返稳定、`LaunchConfig.ai_difficulty` 与 `with_ai_difficulty` 注入态一致，旧码 / 非法码 MUST 显式失败；`defs_hash` / `content_hash` 与两端同源（`R12.4` / `R9.3`）

#### Scenario: 冻结输入边界与决策源唯一

- **WHEN** 以三档分别推进到决策帧并对比未注入态
- **THEN** 难度只经 `FrozenDefinitions` 只读分派既有 `AiState` 日程字段、未注入态逐字节不变；联机 `CommandBatch` MUST 不含难度决策命令或脚本字节，不新增第二套随机流（`R12.7` / §0.3 T5）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「旧码被静默接受」「难度写成逐帧权威运行态」「注入未进 `defs_hash`」「菜单路径与会话码不一致」缺陷态
- **THEN** 对应回归 MUST 在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.4`），证据可重现

### Requirement: 随机种族会话码 5 与冻结 seed + 席位纯整数确定性派生

系统 SHALL 在装配层为 `Race` 增 `Random` 形态并给会话码 `race_code=5`，旧 1–4 四族码与非法码 MUST 显式拒绝 / 保持、不静默降级；两个 AI 席位选 Random 时，实际种族 MUST 由 `MeleeOpening.seed` 冻结 seed + 席位号经纯整数确定性派生，各端同源、MUST 进 `defs_hash` / `content_hash` 内容身份与 Welcome / Ready 摘要核对，MUST NOT 按墙钟 / 本机状态 / 各端本地 RNG 决定、MUST NOT 新增第二套随机流、MUST NOT 冻结数值真值进编译期默认常量（`[待核]` 按 ADR 0004 运行时读本机合法导出表）。已解析种族 MUST 只在开局身份侧一次派生、下游只接具体族；派生结果属冻结开局输入，MUST NOT 新增权威运行态字段或进入由 `SNAPSHOT_VERSION` 定义的快照（当前 29，经子 change 2 bump 30）之外的每帧运行态哈希。AI 决策 MUST 仍在 `w3-core` 既有 `run_ai` 接缝内、不注入联机 `CommandBatch` / 回放字节。业务规则 `R12.7` / `R12.2` / `R12.4` / `R9.3`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`openwar3/src/net/lobbySetup.ts:509-559`、`vera20k/src/net/lan_messages/setup.rs:171-199` 作只读对照。

#### Scenario: 冻结 seed + 席位派生两端同源

- **WHEN** 以同一 `MeleeOpening.seed` 与两席位号分别在同源两端执行派生并计算 `defs_hash` / `content_hash`
- **THEN** 两席派生出的具体族 MUST 逐字节一致、按席位稳定序可复现、落在既有四族集合内；注入值 MUST 改变内容身份且与 Welcome / Ready 摘要核对一致（`R12.4` / `R9.3`）

#### Scenario: 会话码 5 与旧码显式拒绝

- **WHEN** 以 `race_code=5` 与非法码分别经会话描述符往返
- **THEN** `race_code=5` MUST 映射 `Race::Random` 并触发派生、旧 1–4 码逐字节不变、非法码 MUST 显式失败、不静默降级为默认族（`R12.2`）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「各端本地 RNG / 墙钟决定」「派生未进 `defs_hash`」「新增第二套随机流」「Random 值作为逐帧联机命令发送」「数值冻结进编译期常量」缺陷态
- **THEN** 对应回归 MUST 在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.4` / `R12.7`），联机 `CommandBatch` 与回放字节 MUST 与既有基线逐字节一致

### Requirement: 房主裁判位只读观战与 `can_start` 放宽

系统 SHALL 把 `ObserverMode::Referees` 接线为房主裁判位形态，`can_start()` MUST 放宽为按非观战参战席位（两个 AI）判据而非要求本席 `Open`；裁判客户端 MUST NOT 占权威席、MUST NOT 绑定本席、MUST NOT 提交输入，只经既有帧流只读消费、不产生 checksum / 不反写权威状态。迷雾 / 视野仍是按玩家视角分槽的权威状态（`R10.5`），`bypassFog` MUST 只作基于权威分槽的只读知识门、不反写、不另立网格；裁判观战 MUST NOT 新增权威运行态字段、MUST NOT 进入 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION` 定义的快照（当前 29，经子 change 2 bump 30）。AI 决策 MUST 落在 `w3-core` 既有 `run_ai` 各端重算接缝内、MUST NOT 注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流。业务规则 `R12.7` / `R12.2` / `R12.4` / `R10.5` / `R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`openwar3/src/net/lobbySetup.ts:90-102`、`vera20k/docs/Networking.md:336-359` 作只读对照。

#### Scenario: 裁判位接线与 can_start 放宽

- **WHEN** 房主选 `ObserverMode::Referees`、房间两个电脑席位就绪后请求开局
- **THEN** `can_start()` MUST 按非观战参战席位（两 AI）判据放行、不要求本席 `Open`；`ObserverMode::Referees` MUST 不再是「未接线」标注，观战席位不进参战 slots / 不带种族 / 队伍 / 起点（`R12.7` / `R12.5`）

#### Scenario: 观战客户端只读消费与权威迷雾边界

- **WHEN** 裁判客户端接入既有帧流并推进若干帧，同时试图提交输入 / 绑定本席 / 改写迷雾分槽
- **THEN** 裁判 MUST 不占权威席、不绑定本席、不提交输入、不产生 checksum；迷雾 / 视野仍为按玩家视角分槽的权威状态，`bypassFog` 只作只读知识门、不反写、不另立网格；两端逐帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`（`R10.5` / `R12.4`）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「裁判端占一个 `Human` 席并空输入」「观战端产生 checksum / 反写权威状态」「`bypassFog` 另立网格」「AI 决策注入 `CommandBatch`」缺陷态
- **THEN** 对应回归 MUST 在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.7`），联机 `CommandBatch` 与回放字节 MUST 与既有基线逐字节一致

### Requirement: 零真人 relay 大厅与观战令牌及帧 0 封存

系统 SHALL 让 `MeleeRelay` / `Lobby::with_capacity(0)` 支持零真人大厅，移除 `invalid melee player count: value=0 expected=1|2` 的显式拒绝但保持其它非法值显式失败；观战令牌与启动期限 MUST 只承载只读接收者登记、MUST NOT 占权威席 / 绑定本席 / 提交输入 / 产生 checksum。冻结开局 MUST 只封存一次完整帧 0，帧 0 之后联机命令帧流 MUST 只承载真人命令、不含 AI 决策或脚本字节、不新增第二套命令队列 / 随机流。本 change MUST NOT 新增权威运行态字段、MUST NOT 进入 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION` 定义的快照（当前 29，经子 change 2 bump 30）；`PROTOCOL_VERSION` 29→30 bump 由子 change 2 统一处理。业务规则 `R12.7` / `R12.2` / `R12.4` / `R12.1` / `R10.5`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`vera20k/docs/Networking.md:343-350,352-359`、`openwar3/server/rooms.mjs:80-82,243-248` 作只读对照。

#### Scenario: 零真人大厅与帧 0 封存

- **WHEN** 以 `Lobby::with_capacity(0)` 与 `MeleeRelay` 建立只有观战令牌的房间并推进到开局
- **THEN** `human_players=0` MUST 被允许、其它非法值仍显式失败；冻结开局 MUST 只封存一次完整帧 0，之后各端 `run_ai` 重算两席、逐帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`（`R12.1` / `R12.4`）

#### Scenario: 观战令牌只读边界与单一命令流

- **WHEN** 观战令牌持有人在启动期限内接入既有帧流并尝试提交输入 / 绑定本席 / 产生 checksum
- **THEN** 观战者 MUST 不占权威席、不绑定本席、不提交输入、不产生 checksum；relay MUST 仍是一条不可变 command stream、不新增第二套命令队列 / 随机流，联机 `CommandBatch` 与回放字节只含真人命令（`R12.7` / §0.3 T5）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「零真人仍被显式拒绝」「帧 0 封存两次」「观战令牌占权威席 / 产生 checksum」「relay 新增旁路命令队列」缺陷态
- **THEN** 对应回归 MUST 在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.4` / `R12.7`），证据可重现

### Requirement: 双 AI 开局批两条 `SetAi` 与房间路径接线

系统 SHALL 让冻结开局批在帧 0 一次性携带两条 `SetAi`（两条不同 `player_id`、稳定 `ExecuteFrame` / `PlayerId` / `Sequence`），`lan_launch` / `war3_lan` 房间路径 MUST 把这两条命令与已解析种族 / 难度 / seed 的冻结开局身份同源装配；未分配 / 中立目标 MUST NOT 开启、错席关闭 MUST NOT 清除他席，双真人形态 MUST NOT 发 `SetAi`。两条 `SetAi` MUST 沿用既有 `SetAi` 目标校验与 `validate_gameplay_command` 同源校验，MUST NOT 绕过 `step()` 旁路写入、MUST NOT 把 AI 决策作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流；多目标权威态的哈希 / 快照 / 恢复 / `first_difference()` 四处同步与 `SNAPSHOT_VERSION`（当前 29，本批由子 change 2 bump 30）由该子 change 承接。业务规则 `R12.7` / `R12.2` / `R12.4` / `R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`openwar3/docs/melee-ai.md:365-387`、`vera20k/src/net/lockstep.rs:454-484` 作只读对照。

#### Scenario: 两条 SetAi 稳定序与同源校验

- **WHEN** 以 `lan_launch` / `war3_lan` 房间路径装配双 AI 开局并读取帧 0 冻结批
- **THEN** 帧 0 MUST 只含两条 `SetAi`、两条 `player_id` 不同且按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序，经既有 `SetAi` 目标校验与 `validate_gameplay_command` 同源校验；未分配 / 中立目标 MUST NOT 开启、错席关闭 MUST NOT 清除他席（`R12.7` / `R12.4`）

#### Scenario: 决策源唯一与回放一致

- **WHEN** 两端以同一冻结开局批推进若干帧并回放同一命令序列
- **THEN** 各端 `run_ai` 重算两席、逐帧 `compute_state_hash()` 与 `capture_snapshot()` 相等、`first_difference()` 为 `None`；联机 `CommandBatch` / 回放字节 MUST 不含 AI 决策或脚本字节，双真人形态 MUST 无 AI 目标（§0.3 T5 / `R12.2`）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「两条 `SetAi` 同一 `player_id`」「顺序不稳定」「AI 决策注入 `CommandBatch`」「错席关闭清除他席」「绕过 `step()` 旁路写入」缺陷态
- **THEN** 对应回归 MUST 在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.4` / `R12.7`），证据可重现

### Requirement: 裁判双 AI 逐帧确定性与随机种族四族回归验收

系统 SHALL 以同源两端构造「房主裁判位 + 双 AI + 随机种族」对局，逐帧验证 `compute_state_hash()` / `capture_snapshot()` / `AiState::first_difference()` / golden hash 一致，并覆盖随机种族派生的四族形态回归；回归 MUST 证明 AI 决策落在 `w3-core` 既有 `run_ai` 各端重算接缝内、联机 `CommandBatch` / 回放字节不含 AI 决策或脚本字节、无第二套 AI 决策源 / 随机流、裁判客户端只经既有帧流只读消费。新增 / 修改的权威状态、帧序、命令排序、哈希编码或快照回归 MUST 按 `CODEBUDDY.md §5` 证明缺陷态失败、修复态通过（形态①反例元断言或 A-B 改坏验红），经过同一生产接缝、不另建测试模拟代替验红；权威状态字段 MUST 仍在 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照（当前 29，本批由子 change 2 bump 30）、恢复与 `first_difference()` 四处同步内。本 change MUST NOT 新增权威运行态字段、MUST NOT 再 bump 三版本号。业务规则 `R12.7` / `R12.2` / `R12.4` / `R10.5` / `R9.3`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`vera20k/src/net/live_commands/sequenced.rs:515-533`、`openwar3/docs/melee-ai.md:514-526` 作只读对照。

#### Scenario: 双 AI 逐帧哈希 / 快照 / 首差异一致

- **WHEN** 同源两端以同一冻结开局批（两条 `SetAi`）与已解析种族推进若干逻辑帧，中途在帧 N 捕获 v30 快照、恢复后继续到帧 M
- **THEN** 逐帧 `compute_state_hash()` 与 `capture_snapshot()` MUST 逐字节相等、`first_difference()` 为 `None`、golden hash 与重取基线一致；快照恢复从 N+1 继续无重复决策、无重复执行（`R12.4` / `R12.7`）

#### Scenario: 随机种族四族回归与内容身份

- **WHEN** 以不同冻结 seed / 席位号派生出的四族形态分别构造同源对局并计算 `defs_hash` / `content_hash`
- **THEN** 四族形态 MUST 各自两端同源、按席位稳定序可复现、注入值只改变内容身份、未注入态中性回落逐字节不变；`bypassFog` 只作基于权威迷雾分槽的只读知识门、不反写（`R10.5` / `R9.3` / ADR 0004）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「多目标漏进哈希 / 快照 / 恢复 / 诊断之一」「AI 决策注入 `CommandBatch` / 回放字节」「第二套 AI 决策源或随机流」「派生未进 `defs_hash`」「观战端反写权威状态」缺陷态
- **THEN** 对应生产路径回归 MUST 在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.4`），证据可重现；`cargo test -p w3-core --test determinism -- --nocapture` 全绿且 30 Hz / Q47.16 / 稳定排序 / FNV-1a 不变

### Requirement: EI 地图房间路径实跑一局 VM 验收与人工清单

系统 SHALL 在 Debian13 VM 以 EI（Echo Isles）地图走 `lan_launch` / `war3_lan` 房间路径实跑一局「房主裁判位 + 2 个令人发狂电脑 + 双随机种族」，并如实登记 VM 验收记录与日志证据（命令 / 退出码 / 输出要点）；实跑 MUST 沿用既有 EI 地图身份与既有导出读取、MUST NOT 改地图解析 / 导出 schema（T3 不命中）、MUST NOT 把 MPQ 派生数据 / 真实导出 JSON / 任何游戏资产写进仓库（ADR 0001）。真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性 MUST 一律「待人工 / 待 VM」、AI 不代签（`CODEBUDDY.md §10`）；CPU / VM 判据 MUST NOT 冒充「规则已完整实现 / 已人工验收」，`WC3-MELEE-RULES.md` 附录覆盖判定升级属人工拍板、未升级如实登记。实跑 MUST NOT 新增权威运行态字段、MUST NOT 改 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION` 定义的快照（当前 29，本批由子 change 2 bump 30）。业务规则 `R12.7` / `R12.2` / `R12.4` / `R10.5`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`godot_warcraft3/docs/design/game/ROADMAP.md:10,12,74-93`、`UPSTREAM.md:63-84` 作只读对照。

#### Scenario: EI 房间路径实跑一局与日志证据

- **WHEN** 在 Debian13 VM 以 EI 地图启动裁判位 + 双 AI 房间并跑完一局（双 AI 对战、房主只观战）
- **THEN** VM 验收记录 MUST 登记命令 / 退出码 / 输出要点与逐帧哈希一致的日志证据，房间路径 MUST 沿用既有 EI 地图身份 / 既有导出读取；导出 JSON / PNG 等 MPQ 派生数据 MUST 留在玩家本机、不入库（`R12.7` / ADR 0001）

#### Scenario: 人工清单如实标注与不冒充验收

- **WHEN** 收尾核对真窗口 `8.x` 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、`WC3-MELEE-RULES.md` 附录覆盖判定
- **THEN** 未由人工 / VM 给结论的一律 MUST 保持「待人工 / 待 VM」、不标通过；CPU / VM 判据 MUST NOT 冒充「规则已完整实现 / 已人工验收」，附录覆盖判定升级属人工拍板、未升级如实登记，AI 不代签（`CODEBUDDY.md §3 / §10`）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「把 VM 日志当成人工验收已通过」「真窗口清单被 AI 代签」「导出数据入库」「实跑期间 AI 决策注入 `CommandBatch`」缺陷态
- **THEN** 对应门禁 / 回归 MUST 在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.4`），资产扫描与 `verify_all.py` 的 Python 部分通过

### Requirement: 裁判观战里程碑汇总验收与三类文档同步收口

系统 SHALL 按伞 change `referee-dual-ai-full-completion-milestone` 的 `tasks.md` §2 / §3 与 `proposal.md` 归档条件汇总验收十个子 change：收口时 MUST 核对十个子 change 归档状态与主 specs 合并结果（含主 `openspec/specs/ai-player-lockstep/spec.md`）、总纲 `tasks.md` §1 / §2 / §3 全勾、双 AI CPU 回归与 `cargo test -p w3-core --test determinism` / `cargo fmt --all -- --check` / 三个知识库门禁 / `python tools/scripts/verify_all.py` 全绿、决策源唯一与不入联机帧流及形态①反例元断言结论齐全；MUST NOT 以本 change 自身一条回归或一句「已完成」冒充十个子 change 已实施 / 已归档 / `R12.7` 规则已完整实现 / 人工验收已通过。收口 MUST 由对应 owner 完成三类文档同步：① `docs/references/WC3-MELEE-RULES.md` §15 变更记录与附录「规则 → 实现覆盖对照」按该文 §14 第 5 条只追加实现状态、不改 `R-x.y` 条文正文 / `S1`–`S6` / 参考项目数量；② `docs/porting/**` 按上游 token 就地刷新 details 条目 / 最近 `00-索引.md` 登记 / 对照表（九段结构、front matter、编号不重排）；③ `docs/analysis/**` 按 `F:` owner 映射回写七段结构篇目与分组 `00-索引.md` 登记，`docs/INDEX.md` 逐文件登记与「改名 / 重定向表」同步。人工清单 MUST 如实标注：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，`WC3-MELEE-RULES.md` 附录覆盖判定升级属人工拍板、未升级如实登记，AI 不代签；全部达标后才 MUST 归档伞 change。收口只合并 delta specs 与文档结论，MUST NOT 改权威状态 / 帧序 / 命令排序 / 哈希编码 / 快照字段集合、MUST NOT 新增权威运行态字段、MUST NOT 再 bump 三版本号（29→30 由子 change 2 承接完成）；AI 决策 MUST 落在既有 `run_ai` 各端重算接缝内、MUST NOT 注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流。业务规则 `R12.7` / `R12.2` / `R12.4` / `R10.5` / `R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`UPSTREAM.md` 矩阵 T1 / T4 / T5 / T6 / T7 与「参考优先级」。

#### Scenario: 十个子 change 归档与主 specs 合并核对

- **WHEN** 收口时执行 `openspec list` / `openspec list --specs` 并核对十个子 change 归档状态、主 specs 合并结果与总纲 tasks 全勾
- **THEN** 十个子 change MUST 全部归档、delta MUST 合并进主 specs、总纲 `tasks.md` §1 / §2 / §3 MUST 全勾，未完成项 MUST 保持未勾选并如实登记；双 AI CPU 回归、`determinism`、`verify_all.py` 的 Python 部分结论齐全（`R12.2` / `R12.4` / `R12.7`）

#### Scenario: 三类文档同步收口与人工边界

- **WHEN** 收口时按三类文档同步清单核对 `WC3-MELEE-RULES.md` §15 / 附录覆盖对照、`docs/porting/**`、`docs/analysis/**` 与 `docs/INDEX.md` 逐文件登记，并复查人工清单
- **THEN** 三类结论 MUST 逐批齐全、就地更新且编号不重排，`check_porting_docs.py` / `check_analysis_docs.py` 与 `verify_all.py` 的 Python 部分通过；真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS / ARM64 / 其它 rustc 一律「待人工 / 待 VM」、附录覆盖判定升级属人工拍板，AI 不代签；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」

#### Scenario: 形态①反例元断言（收口不冒充完成 / 不入帧流）

- **WHEN** 故意构造「十个子 change 未归档却判总 change 可归档」「三类文档同步结论缺失却判收口完成」「人工清单被 AI 代签」「AI 决策命令注入 `CommandBatch` / 回放字节」「第二套 AI 决策源或随机流」「未升级附录覆盖判定却标已升级」缺陷态
- **THEN** 对应回归 / 门禁 MUST 验红、修复态 MUST 通过（`CODEBUDDY.md §5` 形态①）；联机 `CommandBatch` 与回放字节 MUST 与既有基线逐字节一致，收口只合并 delta specs 与文档结论、不触碰 ADR 0002 契约（`R12.2` / `R12.4` / `R12.7`）

### Requirement: 裁判观战与双 AI 席位的子 change 序列与进度跟踪

系统 SHALL 以本总 change 为伞，把「房主裁判位 + 2 个令人发狂电脑 + 随机种族 + EI 地图」分解为协议零真人数配置 / 多 AI 目标权威态 / 房间电脑难度 / 随机种族派生 / 裁判观战 / relay 零真人大厅 / 双 AI 开局批 / 确定性回归 / EI 实跑验收 / 汇总收口十类子功能模块，每类 MUST 由独立子 change 走四件套 + 规格门 + Rust 实现 + CPU 回归 + 形态①反向验证 + 三类文档同步结论并归档；总纲 `tasks.md` MUST 逐项跟踪子 change 完成状态、MUST NOT 以总 change 自身的单条回归冒充子模块完成。AI 决策 MUST 落在既有 `run_ai` 各端重算接缝内，MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流；裁判客户端 MUST NOT 占权威席或反写权威状态；新增权威状态字段 MUST 按 `CODEBUDDY.md §5` 四处同步并 bump 三版本号、golden hash 重取。业务规则 `R12.7` / `R12.5` / `R12.2` / `R12.4` / `R10.5`，1.0 范围 `S1`；裁判只读消费迷雾权威态按 `R10.5` 分槽、不反写；ADR 0001 / 0002 / 0004 / 0005；`docs/references/UPSTREAM.md` 矩阵 T1 / T4 / T5 / T6 / T7 与「参考优先级」。

#### Scenario: 子 change 逐个承接

- **WHEN** 按总纲新建某个子 change
- **THEN** 该 change MUST 声明所依据的参考项目固定提交逐锚对照、Rust 落点、CPU 回归与反向验证、三类文档同步结论，并在归档后由总纲 tasks 对应项勾选；子 change 2 MUST 以 `## MODIFIED Requirements` 就地更新主 spec「零或一个 AI 目标」与 v18 措辞为多目标 / v30，验收落点 `tasks.md` 3.1

#### Scenario: 总纲不冒充实现

- **WHEN** 总 change 自身只有总纲四件套与进度勾选
- **THEN** 结论 MUST NOT 写成「裁判 + 双 AI 形态已完整实现」，未完成子 change MUST 保持未勾选并如实登记

#### Scenario: 决策源唯一与裁判只读

- **WHEN** 任一子 change 把 AI 决策或裁判观战接入对局
- **THEN** 决策 MUST 经 `w3-core` 既有 `run_ai` 接缝按整数帧确定性重算，联机命令帧流 MUST 只承载真人命令、不含 AI 决策或脚本字节；裁判客户端 MUST 只读消费帧、不占权威席、不提交输入

### Requirement: 裁判观战总 change 归档条件与验收

系统 SHALL 仅在十个子 change 全部归档并合并主 specs、总纲 tasks 全勾、双 AI CPU 回归与 `cargo test -p w3-core --test determinism` 全绿、EI 地图房间路径实跑一局的日志证据齐全、`WC3-MELEE-RULES.md` 附录覆盖判定按人工拍板升级、真窗口 `8.x` 人工清单与 CI 双平台 / 双平台 golden hash 比对由人工 / VM 给出结论后，才允许归档本总 change；MUST NOT 以 CPU 回归 / 离屏截图 / 同机结果冒充「规则已完整实现 / 已人工验收」，AI 不代签。业务规则 `R12.7` / `R12.5` / `R12.2` / `R12.4`，1.0 范围 `S1`；`CODEBUDDY.md §3 / §5 / §8 / §9 / §10`。

#### Scenario: 归档前核对

- **WHEN** 提出归档本总 change
- **THEN** MUST 逐项核对十个子 change 的归档状态、总纲 tasks 勾选、主 specs 合并结果、EI 实跑证据、三类文档同步结论与人工验收清单，缺一项即不得归档

#### Scenario: 人工验收不代签

- **WHEN** CPU 回归与门禁给出全绿结果
- **THEN** 真窗口 `8.x` 清单与 CI 双平台 MUST 保持如实标注状态，未标通过的一律不冒充通过

### Requirement: 定义层真值接线与冻结校验（ai-truth-definitions / R4.1 / ADR 0004）

系统 SHALL 把 `w3-content` 已有的 `build_time` / `gold_cost` / `lumber_cost` / `food_used` / `food_made` 与 `gold_cost_base` 导出列经 `w3-app::inject` 冻结进 `FrozenDefinitions`，供 `run_ai` 决策读取；造价 / 食物 / 生产表 / 祭坛 / 主基地 / tier 需求与升级前置 MUST 由本机合法导出表运行时注入、不得冻结成编译期常量或入库。缺表时 MUST 显式降级且既有合成夹具行为逐字节不变。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R4.1` / `R4.2` / `R3.2` / `R1.5` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 真值注入后各端定义同源

- **WHEN** 以同一本机合法导出表构造两次冻结定义并分别驱动 `run_ai` 决策
- **THEN** `defs_hash` / `content_hash` MUST 相等且进快照头部，`UnitDef` 造价 / 食物 / 生产表、`CoreUpgradeDef` 造价前置与 `tier_requirements` MUST 与导出列逐项一致（`R4.1` / `R3.2` / ADR 0004）

#### Scenario: 缺源与资产边界

- **WHEN** 导出表缺列或无真值列，或尝试把导出 JSON / 资产写入仓库
- **THEN** MUST 显式降级且既有中性夹具逐字节不变，不得伪造数值；资产扫描 MUST 拒绝任何 MPQ 派生 JSON / PNG / 音效入库（`WC3-MELEE-RULES.md:380` / ADR 0001）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 把 `gold_cost` 注入从 builder 链刻意移除或改坏 `compute_defs_hash` 的真值编码段
- **THEN** 形态①反例元断言 MUST 在缺陷态失败、修复态通过，证明真值冻结进入定义哈希且未被形状表 / 合成常量替代（`CODEBUDDY.md §5` 反向验证）

### Requirement: 建筑放置命令面与施工进度权威态（ai-build-placement-authority / R4.1 / ADR 0005）

系统 SHALL 为 AI 建造提供带坐标的建筑放置命令面并维护建造占位 / 施工进度权威态；放置命令 MUST 经 `validate_gameplay_command` 同一校验门，按 ADR 0005 以新增 `GameplayBuild` message 与 oneof tag 65 只追加表达，旧版 MUST 以 `VersionMismatch` 显式拒绝、无兼容垫片。新增权威字段 MUST 同时进入 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照、恢复与 `first_difference()`；建筑未完工 MUST NOT 生产单位。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R12.2` / `R4.1` / `R1.4` / `R1.5` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 放置命令与协议联动

- **WHEN** AI 决策器按选址结果发出建筑放置命令并跨版本提交
- **THEN** 坐标 MUST 落在放置判据允许的位置、生产者能力 / 费用 / 人口 MUST 校验；`GameplayBuild` 的 tag 65 与 payload 双向穷尽映射 / `hash_gameplay_command` kind code 43 MUST 一致、既有 tag 4–13 / 33–64 与 `reserved 14 to 32` MUST 全保留且 `GameplayTrain` MUST NOT 扩字段（只追加 tag），旧版本 MUST 以 `VersionMismatch` 显式拒绝（`R12.2` / `R4.1` / ADR 0005 §3）

#### Scenario: 施工进度四处同步与未完工不产兵

- **WHEN** 建筑处于施工中，对局做状态哈希 / 快照往返 / `first_difference()` 诊断并尝试从该建筑训练单位
- **THEN** 占位与施工进度 MUST 同时进哈希 / 快照 / 恢复 / 独立诊断名；未完工 MUST 拒单，施工完成后才允许生产；三版本号按实施时权威值递增一次（首批 30→31）、golden hash 重取、旧版拒绝

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 刻意把施工进度字段从状态哈希或快照编码中移除，或让旧版 payload 静默接纳 tag 65
- **THEN** 形态①反例元断言 / A-B 对照 MUST 在缺陷态失败、修复态通过，证明四处同步与旧版拒绝不可绕过（`CODEBUDDY.md §5`）

### Requirement: 采木命令变体与木材工人权威态（ai-harvest-lumber / R1.5 / R3.3）

系统 SHALL 为 AI 工人提供采木命令变体并维护树木 / 木材工人权威态；工人携木返回后 `PlayerEconomy.lumber` MUST 按真实定义层数值入账（`R1.5` / `R3.3`）。新增权威字段 MUST 进 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照、恢复与 `first_difference()`，三版本号按实施时权威值递增一次、golden hash 重取、旧版拒绝；金矿 / 树木 / 资源点 MUST NOT 出现在 `Move` 命令集合。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R12.2` / `R1.5` / `R3.3` / `R1.4` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 采木命令与 lumber 入账

- **WHEN** AI 决策器把工人派往树木并在携木返回后结算经济
- **THEN** 命令 MUST 经同一校验门、资源点类型由冻结定义判据驱动；`lumber` MUST 按运行时真值入账且逐帧哈希一致（`R1.5` / `R3.3` / ADR 0004）

#### Scenario: 权威态四处同步与不可移动实体

- **WHEN** 工人在采木往返途中做状态哈希 / 快照往返 / `first_difference()`，并对含树木 / 金矿 / 建筑的选中集合下达 `Move`
- **THEN** 工人负载 / 携木量 / 往返目标 MUST 同步进四处；只为可移动单位生成 `Move`、不可移动实体位置 MUST 不变（`R1.4` / ADR 0002 §5）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 刻意把携木量从哈希与快照编码中移除，或让 `Gather{mine:NONE}` 旧形状冒充采木入账
- **THEN** 形态①反例元断言 MUST 在缺陷态失败、修复态通过，证明 lumber 真实入账与四处同步不可绕过（`CODEBUDDY.md §5`）

### Requirement: 四族有序建造表消费与运行预算决策（ai-build-array-consumer / R12.7 / R4.1）

系统 SHALL 在 `run_decision_pass` 回落中以四族有序建造表、`census` 与运行预算循环替换 `select_def` 形状表分派；首个买不起的行 MUST halt 该 pass、不得越过它消费后续行，`setProduce` MUST 按训练 / 升级 / 放置 / 扩张四分派且每条内部命令经 `validate_gameplay_command` 同一校验门。决策 MUST 按整数帧周期与稳定 `PlayerId` / `EntityId` 序、MUST NOT 新增随机流或第二决策源，数值 `[待核]` 由 ADR 0004 运行时注入。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R12.2` / `R4.1` / `R3.2` / `R3.3` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 建造表按序与预算消费

- **WHEN** 两个同源对局以同一冻结定义与开局批推进到建造 pass
- **THEN** MUST 按四族建造行顺序消费、运行预算与首个买不起行 halt 一致，逐帧哈希相等、`census` 按单位类型重建、`setProduce` 四分派落点一致（R12.7 / R4.1 / ADR 0002）

#### Scenario: JASS 注入时仍优先脚本决策

- **WHEN** 冻结定义注入 JASS 脚本并同时存在真实建造表回落
- **THEN** `run_ai_decision_chain` MUST 先走 `run_jass_ai`、不双跑 `run_decision_pass`；决策 MUST NOT 进联机 `CommandBatch` / 回放字节（§0.3 T5 / `R12.2`）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 把 `select_def` 按 rank 取模的形状表分派或浮点秒周期重新接回决策器
- **THEN** 形态①反例元断言 MUST 在缺陷态失败、修复态通过，证明真实建造表消费不可被形状表 / 浮点周期替代（`CODEBUDDY.md §5`）

### Requirement: 累积有序采集切片与维修优先调度（ai-worker-assignment / R1.5 / R3.3）

系统 SHALL 以累积有序的金 / 木采集切片与维修 crew 优先占名额调度工人；切片 MUST 按调用顺序累积、维修占用名额 MUST 在切片填充前结算，工人选择 MUST 按稳定 `PlayerId` / `EntityId` 序、MUST NOT 用 `producers.first()` 一类形状表选人。新增工人调度结果如进入权威态 MUST 四处同步，数值 `[待核]` 按 ADR 0004 运行时注入；金矿 / 树木 MUST NOT 响应 `Move`（`R1.4`）。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R1.5` / `R3.3` / `R3.2` / `R1.4` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 切片累积与维修优先

- **WHEN** 同一冻结开局下推进到采集 / 维修 pass 并同时存在受损建筑
- **THEN** 维修 crew MUST 先占名额、金 / 木切片 MUST 按序累积且工人分配在两个同源实例逐帧一致（`R1.5` / `R3.3` / ADR 0002）

#### Scenario: 稳定调度与不可移动实体

- **WHEN** 追加新工人或调整切片，并对含建筑 / 资源点的选中集合下达移动指令
- **THEN** 分配 MUST 按稳定 `EntityId` 序、不因字典哈希序漂移；只为可移动单位生成 `Move`（`R1.4`）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 把 `producers.first()` 形状表选人或被打乱的切片顺序重新接回调度
- **THEN** 形态①反例元断言 MUST 在缺陷态失败、修复态通过，证明累积有序切片与稳定序不可被形状表替代（`CODEBUDDY.md §5`）

### Requirement: 英雄祭坛与兵营训练链（ai-hero-and-training / R4.2 / R6.3）

系统 SHALL 让 AI 在祭坛 / 兵营完工后按定义层真值出英雄、学习技能点、训练步兵与远程兵并在英雄阵亡后于祭坛复活；`Train` MUST 校验费用 / 人口 / 生产者能力 / tier 前置，建筑未完工 MUST 拒单，训练目标 `DefId` MUST 落在 `FrozenDefinitions` 的 FNV 键集合内。复活参数与造价 `[待核]` 按 ADR 0004 运行时注入，不得用形状表或合成常量替代。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R4.1` / `R4.2` / `R6.3` / `R3.2` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 完工后出英雄与步兵

- **WHEN** 祭坛 / 兵营施工完成且经济与人口满足定义层前置
- **THEN** MUST 经 `enqueue_production` → `production` 队列 → `complete_production` 生成对应真实 `DefId` 实体，费用 / 食物 / 人口按运行时真值结算，技能点按稳定序学习（`R4.1` / `R4.2` / `R3.2`）

#### Scenario: 英雄阵亡与复活

- **WHEN** 英雄阵亡且祭坛可用、复活资源满足运行时真值
- **THEN** MUST 走 `ReviveHero` 既有接缝且费用 / 时间按 ADR 0004 真值结算，英雄阵亡不直接判负（`R6.3`）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 让未完工建筑接受 `Train`，或把 `Train` 目标换成 `select_def` 合成 / 随机 `DefId`
- **THEN** 形态①反例元断言 MUST 在缺陷态失败、修复态通过，证明真实训练链与前置校验不可绕过（`CODEBUDDY.md §5`）

### Requirement: 攻防升级与主基地 tier 链（ai-research-and-tiers / R4.1 / R3.2）

系统 SHALL 让 AI 按定义层真实升级 ID 做攻防研发与主基地 T1→T2→T3 升级；`Research` / `UpgradeTownHall` MUST 校验费用、前置与当前 tier，缺前置 MUST 显式拒单且不落部分写入，`tier_requirements` MUST NOT 恒 true。升级 ID / 费用 / 前置数值 `[待核]` 按 ADR 0004 运行时注入，不得用形状表 `rank` / 合成常量替代。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R4.1` / `R3.2` / `R3.3` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 研发与主基地升级按真值结算

- **WHEN** AI 决策器在资源与 tier 前置满足时发起攻防研发或 T2 / T3 升级
- **THEN** MUST 走 `Research` / `UpgradeTownHall` 既有命令面、按运行时真值扣费并逐级解锁建筑与科技，逐帧哈希一致（`R4.1` / `R3.2` / ADR 0002）

#### Scenario: 缺前置显式拒单

- **WHEN** tier 或费用 / 前置不足，或 `tier_requirements` 被置为空
- **THEN** MUST 显式拒单、不产生部分写入、不得把空需求链当恒 true 放行（显式失败不静默降级）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 把 `tier_requirements` 恒 true 或按 `rank` 取模的升级形状表重新接回决策
- **THEN** 形态①反例元断言 MUST 在缺陷态失败、修复态通过，证明真实 ID / 前置链不可被形状表替代（`CODEBUDDY.md §5`）

### Requirement: captain 状态机与目标阶梯权威态（ai-captain-and-waves / R12.7 / R10.5）

系统 SHALL 以 captain 四态机与六级 `pickTarget` ladder 驱动编组 / 进攻 / 撤退，替换 `SpawnWave` 计数器；军队 MUST 经既有 `assign_move` / `chase_target` / `order_attack` 内部接缝按稳定 `PlayerId` / `EntityId` 序行动。新增权威态 MUST 进 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照、恢复与 `first_difference()`，三版本号按实施时权威值递增一次、golden hash 重取、旧版拒绝；决策 MUST NOT 进联机 `CommandBatch`。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R12.2` / `R1.4` / `R10.5` / `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 军队出动与目标阶梯

- **WHEN** 同一冻结开局推进到 captain 进攻 pass 并存在扩张 / 敌方主基地 / 野怪营地
- **THEN** captain 状态迁移与六级 ladder MUST 按稳定序选择目标、编组出动，两个同源实例逐帧哈希一致（`R12.7` / `S1` / ADR 0002）

#### Scenario: 权威态四处同步与迷雾只读知识门

- **WHEN** 军队处于进攻 / 撤退态时做状态哈希 / 快照往返 / `first_difference()`，并按 `R10.5` 权威分槽读取敌方可见性
- **THEN** 编组 / 进攻 / 撤退 MUST 同步进四处；`bypassFog` 只作只读知识门、MUST NOT 反写迷雾权威态或另立第二套网格（`R10.5` / §0.3 T3）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 把 `SpawnWave` 计数器或浮点秒波次周期重新接回，或把编组态从哈希 / 快照编码中移除
- **THEN** 形态①反例元断言 / A-B 对照 MUST 在缺陷态失败、修复态通过，证明真实 captain 决策与四处同步不可绕过（`CODEBUDDY.md §5`）

### Requirement: 三档差异与四族策略查表（ai-difficulty-behavior / R12.7 / R10.5）

系统 SHALL 让简单 / 中等 / 令人发狂三档 AI 按「脚本守卫 + 只读引擎特权」分层产生真实行为差异，并按席位真实族码查四族策略表；Easy MUST 缩短建造表 / 只升 1 级 / 跳过塔与二英雄 / 延迟首波，Insane MUST 在 deposit 结算体现倍率并把 `bypassFog` 只作 `R10.5` 权威迷雾分槽的只读知识门。倍率与波次帧 `[待核]` 按 ADR 0004 运行时注入、不得冻结编译期常量或反写迷雾权威态。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R12.2` / `R10.5` / `R4.1` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 三档差异可观测

- **WHEN** 同一冻结开局分别以 Easy / Normal / Insane 推进相同帧数
- **THEN** 建造表长度 / 升级上限 / 塔与二英雄 / 首波帧 / 存款收益 MUST 呈现三档差异且各自两个同源实例逐帧哈希一致（R12.7 / ADR 0002）

#### Scenario: 迷雾权威态与四族查表

- **WHEN** Insane 读取敌方扩张可见性，或四族席位按真实族码查表
- **THEN** `bypassFog` MUST 只读消费 `R10.5` 分槽、不反写 `RtsMatch` / 不另立第二套网格；四族策略 MUST 按冻结族码精确查表、不靠白名单（`WC3-MELEE-RULES.md:231`）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 把三档倍率冻结成编译期常量、让 `bypassFog` 改写迷雾网格，或用 `PlusProfile` 数值冒充经典真值
- **THEN** 形态①反例元断言 MUST 在缺陷态失败、修复态通过，证明三档分层与只读知识门不可绕过（`CODEBUDDY.md §5`）

### Requirement: EI 实跑可观测行为链验收（ai-ei-behavior-verification / R12.7 / S1）

系统 SHALL 在 EI 地图实跑中呈现完整 AI 行为链：农民造出祭坛 / 兵营、建筑完工后出英雄和步兵、工人分去采木头、军队出动；验收 MUST 以真窗口 / VM 实跑日志证据为准，MUST NOT 用形状表、源码级判据或 `model fallback` 计数冒充。证据 MUST 由人工 / VM 给结论、AI 不代签；同机 CPU 回归 / 离屏截图 MUST NOT 冒充「规则已完整实现 / 已人工验收」。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R12.2` / `R4.1` / `R4.2` / `R1.5` / `R6.3` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 四项可观测行为逐项留证

- **WHEN** 第 10 项在 EI 地图实跑一局双 / 单 AI 对战并留存日志证据
- **THEN** 祭坛 / 兵营建成、建筑完工后出英雄与步兵、工人分去采木头、军队出动 MUST 逐项可核对，对应真实定义层造价 / 食物 / 前置与 `PlayerEconomy` 入账（`R4.1` / `R4.2` / `R1.5` / `R6.3` / `S1`）

#### Scenario: 判据不得冒充

- **WHEN** 有人试图以形状表全绿、`select_def` / `SpawnWave` 源码级判据或 `model fallback` 计数替代实跑证据
- **THEN** 验收 MUST 拒绝该替代、保持未完成项未勾选；真窗口 `8.x` / CI 双平台 / 双平台 golden hash 逐字节比对 / macOS · ARM64 · 其它 rustc MUST 保持「待人工 / 待 VM」标注

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 刻意把前序子 change 的真实建造 / 训练 / 采木 / captain 决策改回形状表后再实跑
- **THEN** 形态①反向验证（A-B 对照：缺陷态实跑日志缺失行为链、修复态完整）MUST 证明验收线足以区分真实行为与形状表残留，保留命令输出证据（`CODEBUDDY.md §5`）

### Requirement: 三类文档同步收口与总纲归档条件（ai-behavior-milestone-closure / R12.7 / S1）

系统 SHALL 仅在 11 个子 change 全部归档并合并主 specs、总纲 tasks 全勾、EI 实跑可观测行为链证据齐全、三类文档同步结论齐全、真窗口 `8.x` 与 CI 双平台 / 双平台 golden hash 比对由人工 / VM 给出结论后，才允许归档伞 change `ai-behavior-full-completion-milestone`；MUST NOT 以 CPU 回归 / 离屏截图 / `model fallback` 计数冒充已人工验收，AI 不代签。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R12.2` / `R4.1` / `R4.2` / `R1.5` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 归档前逐项核对

- **WHEN** 提出归档总纲或本收口 change
- **THEN** MUST 逐项核对 11 个子 change 归档状态、主 specs 合并结果、总纲 `tasks.md` §1 / §2 / §3 勾选、三类文档同步结论与人工验收清单，缺一项即不得归档

#### Scenario: 人工清单不代签

- **WHEN** CPU 回归与宿主机 Python 结构门禁全绿
- **THEN** 真窗口 `8.x` / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 / macOS · ARM64 · 其它 rustc MUST 保持「待人工 / 待 VM」标注，未标通过的一律不冒充通过（`CODEBUDDY.md §3 / §10`）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 刻意少归档一个子 change 或漏一类文档同步结论后尝试归档总纲
- **THEN** 形态①反向验证（缺陷态归档条件 MUST 失败、修复态通过）MUST 由 `tasks.md` §3 与 `verify_all.py` 门禁输出证明，保留命令输出证据（`CODEBUDDY.md §5`）

### Requirement: AI 真实玩法行为的 11 项子 change 序列与进度跟踪（R12.7 / R12.2 / S1）

系统 SHALL 以本总 change 为伞，把按 `openwar3` 固定提交 `f66d2830` 源码设计用 Rust 完整实现经典 WC3 电脑 AI 真实玩法行为分解为按依赖顺序的 11 项子 change；每项 MUST 走四件套 + 规格门 + CPU 回归 + 反向验证 + 三类文档同步结论并归档，总纲 `tasks.md` MUST 逐项跟踪、MUST NOT 以总纲自身回归冒充子模块完成。AI 决策 MUST 落在既有 `run_ai` 各端重算接缝内、MUST NOT 注入联机 `CommandBatch`；本序列只替换 `run_decision_pass` 形状表回落，JASS 脚本注入时仍优先 `run_jass_ai`、MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态。业务规则 `R12.7` / `R12.2` / `R1.5` / `R4.1` / `R4.2` / `R6.3`，范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 子 change 逐个承接与进度勾选

- **WHEN** 按总纲新建 11 项序列中的某一个子 change
- **THEN** 11 项序列 MUST 按依赖顺序为定义层真值 / 建筑放置权威态 / 采木 / 有序建造表消费 / 工人调度 / 英雄与训练 / 研发与 tier / captain 与波次 / 三档差异 / EI 实跑验收 / 归档收口，且该 change MUST 声明所依据的 `openwar3` 固定提交 `f66d2830` 逐锚对照、Rust 落点、CPU 回归与反向验证、三类文档同步结论，引用 `WC3-MELEE-RULES.md` 的 `R-x.y`（含 `R3.2` / `R3.3` / `R10.5`），并在归档后由总纲 `tasks.md` §2 对应项勾选；未完成项 MUST 保持未勾选
- **THEN** 每批 MUST 给出可执行的验证命令与结果（含 `cargo test -p w3-core --test determinism` 与 `python tools/scripts/verify_all.py`），不以形状表或源码级判据代替

#### Scenario: 权威态四处同步与版本递增代价（首批 30→31）

- **WHEN** 任一子 change 引入建筑占位 / 施工进度、树木 / 木材工人、编组 / 进攻 / 撤退等新增权威状态字段
- **THEN** 该字段 MUST 同时进入 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION`（当前 30，首批新增字段后升 31、后续按实施时权威值递增）定义的快照、快照恢复与 `AiState::first_difference()` 独立诊断名；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` MUST 按实施时权威值递增一次（首批 30→31）全套同步、golden hash 按新实现重取、旧版显式拒绝（ADR 0002 / ADR 0005）；首批未新增字段按「内核零改动不 bump」口径处理
- **THEN** 该批 MUST 重跑 `tests/determinism.rs` 并证明新增回归在缺陷态失败、修复态通过（反向验证改坏验红）；命令面 / proto MUST 只追加 tag 且 `GameplayTrain` 扩字段只能从 tag 9 起（`reserved 4 to 8`），旧版 MUST 显式拒绝，联动哈希 / 校验 / 应用 / payload 双向映射与 `VersionMismatch` 同步（`R12.2` / `R12.7` / ADR 0005 §3）

#### Scenario: 决策源唯一、不可移动实体与总纲不冒充实现

- **WHEN** 任一子 change 把真实 AI 决策接入对局，或总 change 自身只有总纲四件套与进度勾选
- **THEN** 决策 MUST 经 `w3-core` 既有 `run_ai` 按整数帧在各端确定性重算，联机命令帧流 MUST 只承载真人命令、不含 AI 决策或脚本字节（§0.3 T5 / `R12.7` / `R12.2`）；结论 MUST NOT 写成「真实 AI 行为已完整实现」
- **THEN** `run_ai_decision_chain` MUST 在 `scripts.is_empty()` 为假时仍优先 `run_jass_ai`，缺源脚本才由真实 Rust 决策器承接 `run_decision_pass` 回落；MUST NOT 新增第二决策源、MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释形态（`docs/references/WC3-MELEE-RULES.md:253`、`docs/decisions/0003-scope.md:184-189`、`openspec/specs/ai-jass-decisions/spec.md`）
- **THEN** 金矿 / 树木 / 主基地 / 建筑 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的判据或 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（`R1.4` / `R1.5`）；数值真值 MUST 按 ADR 0004 运行时读本机合法导出表、不冻结编译期常量

### Requirement: 总 change 归档条件与 EI 可观测行为验收（R12.7 / R4.1 / R4.2 / R1.5 / S1）

系统 SHALL 仅在 11 个子 change 全部归档并合并主 specs、总纲 tasks 全勾、EI 地图实跑给出可观测行为链证据、`cargo test -p w3-core --test determinism` 与 `cargo test --workspace` 全绿、三类文档同步结论齐全、真窗口 `8.x` 人工清单与 CI 双平台 / 双平台 golden hash 比对由人工 / VM 给出结论后，才允许归档本总 change；MUST NOT 用形状表、源码级判据、`model fallback` 计数或 CPU 回归冒充已人工验收，AI 不代签。业务规则 `R12.7` / `R12.2` / `R1.5` / `R4.1` / `R4.2` / `R6.3`，1.0 范围 `S1`；`CODEBUDDY.md §3 / §5 / §8 / §9 / §10`。

#### Scenario: 归档前核对

- **WHEN** 提出归档本总 change
- **THEN** MUST 逐项核对 11 个子 change 的归档状态、主 specs 合并结果、总纲 `tasks.md` §1 / §2 / §3 勾选、三类文档同步结论与人工验收清单，缺一项即不得归档；`WC3-MELEE-RULES.md` 附录覆盖判定升级属人工拍板、未升级如实登记

#### Scenario: EI 实跑可观测行为链

- **WHEN** 第 10 项 `ai-ei-behavior-verification` 在 EI 地图实跑一局双 / 单 AI 对战并留存日志证据
- **THEN** 实跑 MUST 能看见农民造出祭坛 / 兵营、建筑完工后出英雄和步兵、工人分去采木头、军队出动的完整 AI 行为链（`R12.7` / `R4.1` / `R4.2` / `R1.5` / `R6.3` / `S1`），对应真实定义层造价 / 食物 / 前置与 `PlayerEconomy` 入账，而 MUST NOT 用形状表、`select_def` / `SpawnWave` 一类源码级判据或 `model fallback` 计数冒充
- **THEN** 该证据 MUST 由人工 / VM 给结论，AI 不代签；同机 CPU 回归 / 离屏截图 MUST NOT 冒充「规则已完整实现 / 已人工验收」

#### Scenario: 人工验收不代签

- **WHEN** CPU 回归与门禁给出全绿结果
- **THEN** 真窗口 `8.x` 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性 MUST 保持「待人工 / 待 VM」的如实标注，未标通过的一律不冒充通过（`CODEBUDDY.md §3 / §10`）
