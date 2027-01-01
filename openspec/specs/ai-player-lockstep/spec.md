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

AI 目标 SHALL 是零或一个非中立 `PlayerId`，与 `AiState` 生效的决策日程和待处理状态均为模拟权威状态。目标的存在性及其值、日程与待处理状态 MUST 同步覆盖 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION`（18）定义的快照、快照恢复和 `first_difference()`；快照/模拟/协议版本升为 18，回放版本升为 2，旧版显式拒绝（R12.4 / R12.7 / ADR 0002 / ADR 0005）。

#### Scenario: 状态哈希与 v8 快照覆盖 AI 决策状态（R12.4 / ADR 0002 §6-8）

- **WHEN** 以 `SetAi{enabled:true}` 开启一个目标，推进到非零帧，捕获 v18 快照，恢复新实例后继续
- **THEN** 目标和待处理状态保持，按 `next_decision_frame` 继续，无重复决策；主随机流仍按每帧一次的既有规则，后续逐帧哈希一致、无首差异

#### Scenario: 新增字段漏进哈希或快照被拦截（ADR 0002 §8 / Q1）

- **WHEN** 构造只改变 AI 目标或日程的两状态，再在缺陷路径漏掉新增目标的哈希、快照、恢复或诊断之一（R12.4 / R12.7）
- **THEN** 正式实现哈希/字段判据能区分不同状态且恢复正确；覆盖漏项的回归在缺陷态验红，旧快照不能误加载为无 AI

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
