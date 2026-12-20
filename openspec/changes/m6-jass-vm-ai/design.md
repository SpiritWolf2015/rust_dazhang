# Design — m6-jass-vm-ai

## Context

M1–M5 已归档，当前无 active change。M6 的地基已在仓库内：`crates/w3-core/src/sim_match_world.rs:1405` 的 `run_ai` 每帧只对目标席空闲单位下发 `Gather`，`AiState`（`crates/w3-core/src/gameplay.rs:1695`）承载目标 / 决策日程 / 周期 / 待处理任务四个权威字段并已四处同步进哈希 / 快照 / `first_difference()`；`AiState.pending_tasks` 与 `run_ai` 的决策周期是既有接缝（`crates/w3-core/src/sim_match_frame.rs:457` 帧阶段 10）。`openspec/specs/ai-player-lockstep/spec.md:145` 已把「完整 JASS VM + 触发器」写成 2026-12-18 用户拍板的 1.0 契约并声明「实施由 M6 批次承接，本条不冒充已实现」；`docs/decisions/0003-scope.md:180-190` 第七次修订、§0.2 N5 收敛与 `docs/roadmap/1.0-gameplay-milestones.md:56` M6 行已就绪。M1 第六块按 Warsmash 方案删除 4 张自定义结构表（16→12 张必需表契约）后，`FrozenDefinitions` 的营地脚本 / 掉落表 / 中立类别查表恒为空（`crates/w3-core/src/gameplay.rs:1037-1060`），真值由运行时注入承接。

本 change 的地基决策因此是「在既有 `run_ai` 接缝、`AiState` 权威容器与运行时注入通路上落确定性 JASS 解释层与触发器分派」，而不是新建第二套模拟内核、恢复已删表或引入宿主语言运行时。架构原则以 SRP / OCP / DIP / CARP 与 ADR 0002 分层边界为准：`w3-core` 唯一状态所有者、表现层只读消费、参考项目只读不复制代码。

## Goals / Non-Goals

**Goals:**

- 把运行时本机合法导出脚本（`common.j` / `Blizzard.j` / 地图 JASS / melee AI 脚本）接到 `w3-core` 的整数帧解释执行与触发器事件 / 条件 / 动作分派，脚本零入库（R7.6 / R12.7 / ADR 0001 / 0004）。
- 在 `run_ai` / `AiState.pending_tasks` 接缝上以 JASS 脚本决策覆盖 R12.7 六类行为，各端重算、决策不进联机 `CommandBatch`（§0.3 T5 / ADR 0005）。
- 真人 VS AI 一局 1v1 Melee 闭环 CPU 判据 + 形态① / ②反向验证，`determinism` 与工作区回归全绿。
- 新增权威字段时按 ADR 0002 §6-8 走全套四处同步、版本号 24→25、golden hash 重取与旧版本拒绝。

**Non-Goals:**

- 重建 `CampScripts.yaml` / `DropTables.yaml` / `NeutralCategories.yaml` / `DefIdAliases.yaml` 或恢复其注入通路（M1 拍板）。
- 开放 N3 自定义地图 / N4 剧情战役 / Mod API / 官方战网形态；JASS VM 能力不等于放开这两项（边界重评待拍板，ADR 0003 第七次修订）。
- 冻结脚本清单 / 原生函数子集条目数等本机未编码数值、或静默纳入 R3.5 / R5.5 / R11.3 等待拍板项（§14 第 2 条）。
- proto / 命令变体 / 帧阶段 / `WorldView` / `EntityView` 扩范围（ADR 0002 §2-3 / ADR 0005 §3）；M7 联机 / 回放 / 操作层收口与 1.0 人工验收（里程碑 `:57`）。

## Decisions

### D1 JASS 脚本走运行时本机合法导出注入 + 既有分层查表，不重建 4 张已删表

脚本与原生函数登记由 `w3-content` / `w3-app` 运行时注入、经既有 `FrozenDefinitions` 分层查表消费，身份经 `compute_defs_hash` 进 `defs_hash` / `content_hash` 快照头部，联机两端不一致由既有内容身份校验显式拒绝、缺源脚本中性回落且既有行为逐字节不变（ADR 0004）。数值 / 清单 MUST NOT 冻结进编译期常量 / 权威定义 / 仓库（ADR 0001 路径 A / §14）。R7.6 道具 abilList / 效果继续走 `EffectDef` 组合与 `Settlement` 单一所有者、MUST NOT 由 VM 直接执行任意 JASS 技能（`[取舍]` 项目专门边界）；脚本清单 / 原生函数子集条目数本机导出数据未编码字段，保持 `[待核]` 不臆造（R7.6 / R12.7 / §14 第 2 条）。

- 备选 A（被否）：把 `common.j` / `Blizzard.j` 解析结果写进编译期常量表 —— 违反 ADR 0001 / 0004，且把真值冻结进 `defs_hash` 头部。
- 备选 B（被否）：为 VM 新增第四套自定义键结构表 —— 与 2026-12-18 用户「彻底按 Warsmash 方案」拍板冲突（`WC3-MELEE-RULES.md:502`），12 张必需表契约不变。
- ADR 0002 关联 / 跨平台确定性：注入内容身份由 `defs_hash` / `content_hash` 校验；`SimFixed` Q47.16 整数数学、30 Hz 整数帧、稳定 `EntityId` 序不变，不新增 `f64` / 墙钟 / `HashMap` 迭代顺序，故不引入新的跨平台确定性风险，macOS / ARM64 / 其它 rustc 仍属待验证项。
- 架构原则：SRP（内容层只读解析 / 内核唯一状态所有者）、DIP（内核依赖注入定义而非本机路径）、CARP（复用既有查表）。

### D2 VM 与触发器落在既有帧阶段，整数帧确定性、数据驱动分派

解释执行与触发器事件 / 条件 / 动作 SHALL 落在既有 30 Hz 帧阶段内，按稳定触发序与稳定 `EntityId` 顺序消费，复用既有 `GameplayCommandQueue → step → apply_gameplay` 命令面与 `Settlement` 单一所有者；MUST NOT 新增绕过 `step()` 的旁路、帧阶段外的第二套随机流或表现层独立随机源（R9.3 / R13.6 / ADR 0002 §2-5）。分派按触发序码 / 原生函数登记数据驱动，MUST NOT 用脚本名 / 四字符 rawcode / 名字白名单特判（R1.2 / OCP / DIP）。随机性统一走既有 match-owned 整数 LCG + `seed` 随快照 + 消费序列（R8.6 / R12.4 / ADR 0002 §4）。全落确定性有序容器，新增权威字段 MUST 四处同步（ADR 0002 §6-8）。

- 备选 A（被否）：把 VM 做成独立线程 / 独立时钟的脚本宿主 —— 引入墙钟与第二大状态所有者，违反 ADR 0002 唯一状态所有者与唯一随机流。
- 备选 B（被否）：为每个原生函数写 `if name == ...` 分支 —— 违反数据驱动口径与 OCP / DIP。
- ADR 0002 关联 / 跨平台确定性：整数 LCG / `SimFixed` / 稳定触发序无 `f64`、无墙钟、无 `HashMap` 迭代顺序；消费序列与执行游标进 FNV-1a 状态哈希、`SNAPSHOT_VERSION` 快照与 `first_difference()`，快照恢复后从 N+1 继续不重复消费；跨平台风险与既有权威态同量级，不声称全平台达成。
- 架构原则：SRP（随机流与状态单一所有者）、CARP（复用既有帧阶段与消费序列）、ISP（不扩展表现层接口）。

### D3 AI 六类行为在 `run_ai` / `AiState.pending_tasks` 接缝上以脚本决策覆盖，各端重算

R12.7 六类行为（建造 / 训练 / 进攻 / 战斗 / 清野 / 结算）SHALL 由运行时注入的 JASS 脚本决策在既有 `run_ai` / `AiState.pending_tasks` 接缝上产出，复用 `SetAi` / `validate_gameplay_command` 同源校验入口与决策日程；各端以同一冻结开局定义与真人命令流确定性重算、决策 MUST NOT 进联机 `CommandBatch` / 回放载荷（§0.3 T5 已拍板三口径 / R12.2 / R12.7 / ADR 0005 §4）。内部玩法命令不写回队列、不注入重放，AI 席位与真人席位仍对称、AI 命令 MUST NOT 覆盖仍有效的玩家命令（R11.4）。六类结果 MUST 真改权威状态、按稳定 `EntityId` 序只结算一次（R12.4 / R11.1）。完整 JASS VM + 触发器纳入 1.0 属 `[已核]` 用户 2026-12-18 拍板；`run_ai` 接缝复用属 `[取舍]` 项目口径。

- 备选 A（被否）：把 AI 决策作为独立命令注入联机帧流 —— 与 §0.3 T5 已拍板「各端重算 + 决策不进 CommandBatch」直接冲突（`WC3-MELEE-RULES.md:59`），并会把脚本字节带进网络载荷。
- 备选 B（被否）：新增第二套 AI 决策权威容器与日程 —— 会造成字段重复四处同步风险与状态所有权分裂（ADR 0002 §5）。
- ADR 0002 关联 / 跨平台确定性：决策由各端同一冻结身份重算，不引入新的帧序 / 命令排序键 / `CommandKind` 变体；决策态落确定性有序容器、按稳定键序进哈希 / 快照 / `first_difference()`；不新增 `f64` / 墙钟 / 独立随机源，跨平台风险与既有权威态同量级。
- 架构原则：SRP（唯一决策源）、LSP（既有 `SetAi` / `run_ai` 契约不被破坏）、LoD（表现层只消费 owned 投影）。

### D4 新增权威字段才触发 ADR 0002 全套；MODIFIED 合并收口历史口径

`ai-player-lockstep` 的 2 个 MODIFIED requirement 携带原有场景并追加 M6 场景，归档时合并进主 specs、就地订正与权威态冲突的措辞（「实施由 M6 批次承接，本条不冒充已实现」与「AI 全量行为登记为后续 change / 已知限制」），不追溯改写归档件（M3 / M4 / M5 归档先例，`[取舍]`）。仅当实施期确需新增权威字段时才 bump 三版本号 24→25、旧版本明确拒绝、golden hash 两次实跑重取；不新增帧阶段 / 命令排序键 / `CommandKind` 变体、不改 `w3net.proto`（ADR 0002 §2-3、§6-8 / ADR 0005 §3）。

- 备选 A（被否）：无条件 bump 版本号与重取 golden hash —— 无哈希布局变化时违反 M1 第八块「内核零改动不 bump」先例。
- 备选 B（被否）：实施期自行放宽四件套或跳过规格门 —— `verify_all.py` 指纹失配即触发规格解锁重审（`CODEBUDDY.md §9`）。
- ADR 0002 关联 / 跨平台确定性：若触发 bump，golden hash 按新实现连跑两次实跑重取、`diff` 无差异、复核记录写入 `docs/decisions/0002-determinism.md`；双平台逐字节比对与 macOS / ARM64 仍「待人工 / 待 VM」、不标通过。
- 架构原则：LSP（既有快照 / 命令契约不被破坏）、OCP（版本拒绝为显式契约而非静默迁移）。

## 参考项目对照

按 `docs/references/UPSTREAM.md`「按任务类型的强制参考矩阵」，本 change 命中 T3（Warsmash JASS / 触发器 / 玩法格式语义）、T4（abilitybuilder / abilities 结构语义）、T5（godot_warcraft3 / openwar3 运行时数据读取工程实践）；逐条复用既有已核锚，不臆造、不堆免责套话：

| 参考项目 / 路径 | 借鉴了什么 | 明确不借鉴什么（含许可证理由） | 可核验锚 |
|---|---|---|---|
| `WarsmashModEngine`（AGPLv3）`jassparser/` / `resources/Scripts/` / `common.j` / `Blizzard.j` | JASS 语法 / 触发器事件-条件-动作、原生函数注册、melee AI 脚本决策分层的机制语义 | 不复制 AGPLv3 代码 / 不引入 Java / LibGDX / Netty 依赖；AGPLv3 与 GPLv3 组合有条件、未经 ADR 0001 复核不得引入其代码；脚本只作运行时本机合法导出读取、不入库、只锚机制不锚数值 | `docs/references/UPSTREAM.md`「各自提供什么」；`WC3-MELEE-RULES.md:371` 附录「参考项目佐证锚」；`docs/decisions/0003-scope.md:180-190` |
| `WarsmashModEngine`（AGPLv3）`abilitybuilder` / `abilities` 结构语义 | 数据驱动分派 / 注册扩展的结构语义（T4），用于触发器与原生函数登记分层 | 不复制实现、不把上游数值 / 键位绑定作本项目事实；不重建 M1 已删的 4 张自定义结构表 | `docs/references/UPSTREAM.md` 矩阵 T4；`WC3-MELEE-RULES.md:502` |
| `godot_warcraft3`（MIT）/ `openwar3`（MIT）`src/jass/` / `docs/melee-ai.md` / `docs/computer-plus.md` | 运行时读玩家本机合法导出数据、产物不入库、AI 脚本工程分层与子系统取证方法（矩阵 T5 / T7） | 不借鉴其 README / docs 自述实测结论冒充本项目已验证事实；WC3 玩法 / JASS / 格式 / 数值仍以 `WC3-MELEE-RULES.md` 与矩阵 T3 / T4 / T5 为准；只读、不复制代码、不引入依赖 | `docs/references/UPSTREAM.md`「2026-12-18 准入复核」；`WC3-MELEE-RULES.md §0.1` |

**参考缺口（如实登记、回到人拍板，不臆造）**：脚本清单 / 原生函数子集的具体条目数、`common.j` / `Blizzard.j` 与地图 JASS 的触发序真值在本机导出数据之外没有可合法入库的原版真值载体；N3 自定义地图 / N4 剧情战役边界重评属用户拍板项（ADR 0003 第七次修订 `:190`），按 §14 第 2 条保持 `[待核]` / 待拍板，不拿参考项目硬编码值臆造。本 change 未产出新的考古对照报告、无新上游 token 结论需要回写 `docs/porting/**`。

## Risks / Trade-offs

- **M1 代价承接**：4 张自定义结构表删除后真值一律走运行时注入与既有分层查表；M6 的脚本解释不能借 VM 之名恢复已删表或把脚本写进仓库（ADR 0001 / `WC3-MELEE-RULES.md:502`）。
- **真值与零资产张力**：运行时注入脚本改变 `defs_hash` / `content_hash` 属 ADR 0004 内容身份校验范畴，不进仓库；缺源脚本中性回落保证既有行为逐字节不变，但注入真值下的完整回归须待本机导出数据可用时由人工 / VM 执行。
- **ADR 0002 全套成本**：若新增权威字段，三版本号 24→25 与 golden hash 重取会牵动全仓版本断言与包版本字节断言（M3 / M4 先例），反向验证（形态① / ②）不可省。
- **人工验收边界**：里程碑 `:56` 验收线「真人 VS AI 打完一局 1v1 Melee」含真窗口人工成分，CPU 回归与离屏截图不代签；真窗口 8.x 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 一律「待人工 / 待 VM」、不标通过。

## Migration Plan

- 无需跨版本迁移：旧 v24 及更早快照 / 回放 / 网络包在触发版本 bump 时按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供垫片（ADR 0002 §7-8 / ADR 0005 §3）。
- 归档时把四份 delta spec（新增 `jass-vm-triggers` / `ai-jass-decisions` + `ai-player-lockstep` 的 MODIFIED）合并进主 specs 并就地收口历史口径；本地提交由 AI 完成，`git push` / CI 双平台 / 真窗口人工验收由人工执行。

## Open Questions

- 无。范围、方案与真值口径已由里程碑 `:56`、2026-12-18 用户拍板（ADR 0003 第七次修订）、§0.3 T5 已拍板三口径与 ADR 0001–0005 站稳；剩余 `[待核]` 均属制度性真值核对与人工验收两类，不构成需要在成文期拍板的方案分歧。
