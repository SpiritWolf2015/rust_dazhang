# Design

## Context

见 `proposal.md` 的 Why 与 What Changes：动机是用户 2027-01-01 对「AI 做了 1%」的批评与按 `openwar3` 源码设计完整实现真实玩法行为的方向拍板。约束现状：`crates/w3-core/src/ai_decision_pass.rs:71-75,79-93,128,149-189` 是形状表驱动决策器，`Train` / `tier_requirements` / `build_placement_check` 缺真值校验；内核已有 `enqueue_production`（`crates/w3-core/src/sim_match_items_faction.rs:74`）、`complete_production`（`crates/w3-core/src/sim_match_world.rs:1392`）、`UnitGameplayState`（`crates/w3-core/src/gameplay.rs:1704`）、`PlayerEconomy`（`:1786`）、`AiState.targets` v30 多处同步（`crates/w3-core/src/snapshot.rs:310-311`）等骨架。确定性契约以 ADR 0002 / `CODEBUDDY.md §5` 为准（SimFixed Q47.16、30 Hz 整数帧、`ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的完整快照，当前 30）；ADR 0005 命令面 / proto 只追加 tag、旧版拒绝；ADR 0004 数值真值运行时读本机合法导出表；`docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 与 1.0 范围 `S1` 为业务规则唯一权威；§0.3 T5 已拍板「各端 `run_ai` 重算、AI 决策 MUST NOT 注入联机 `CommandBatch`、AI 席位由冻结开局命令指定」。本轮为总纲成文，需求契约见 `specs/ai-player-lockstep/spec.md` 两条 ADDED requirements，实施步骤见 `tasks.md`。

## Goals / Non-Goals

**Goals:**

- 把「真实 AI 玩法行为」拆成 11 项按依赖顺序、各自可过规格门与验收线的独立子 change，并给出总纲进度跟踪与归档条件。
- 固定跨子 change 的承重口径：决策源唯一、权威态四处同步与三版本号递增代价（首批 30→31）、命令面只追加 tag、数值真值不冻结、参考优先级与许可证边界。
- 把 EI 实跑可观测行为链定为唯一终局验收线，与形状表 / 源码级判据划清界限。

**Non-Goals:**

- 本总纲不写 Rust、不新增权威状态字段、不改主 specs 正文、不做 git 提交 / 归档、不执行远端同步。
- 不预判各子 change 具体采用「`Train` 扩坐标」还是「新命令变体」等二选一形态（由各子 change 规格门拍板）。
- 不改 `WC3-MELEE-RULES.md` 的 `R-x.y` 条文、不新增里程碑编号、不纳入 N1–N6、不把 `openwar3` 的 host 权威侧命令下发或浮点秒周期搬进本项目。

## Decisions

### D1 本 change 定位为伞 change（总纲），不自行实现功能

用户本轮批评与「按同样方式做完」的历史模式（`openspec/changes/archive/2027-01-01-ai-computer-full-completion-milestone/decision-memo.md:5`）要求新建总 change、由多个子 change 逐个实施、最后归档。总纲只定义剩余工作分解、11 项序列、验收与归档条件。正式参考对照报告实证（`reference-researcher`，team-lead 2027-01-01 转交）：定义层**不需要新增导出器**——`crates/w3-content/src/definitions.rs:212-239` 已有 `build_time←bldtm` / `gold_cost←goldcost` / `lumber_cost←lumbercost` / `food_used←fused` / `food_made←fmade` 导出列且进内容层 `content_hash()`（`:2338-2345`），`UpgradeDef` 内容层也有 `gold_cost_base`（`:466-490`）；缺的是内核 `crates/w3-core/src/gameplay.rs:333-341` 的 `UnitDef` 仅 7 字段、`:385-389` 的 `UpgradeDef` 仅 3 字段，`crates/w3-app/src/inject.rs:382-390,449-459` 没注入这些列、`:469-534` 的 builder 链无 `with_hero_revive` / `with_town_hall_upgrade`。故子 change 1 是「**接线已有导出列**」而非新增导出器，`FrozenDefinitions` 的 `altar_defs` / `hero_defs` / `town_hall_defs` / `tier_requirements` 槽位已存在且已进 `compute_defs_hash`（`gameplay.rs:435-439,606-625`）；这一结论使 11 项序列不必为内容层新增导出管线单独开批。业务规则 `R12.7` / `S1`，核实状态 `[取舍]`（本项目流程决策）+ `[已核]`（导出列 / 内核字段实证），ADR 0003 第一次修订为范围依据。

- **ADR 0002 影响与跨平台确定性**：总纲不写 Rust、不新增权威状态字段、不进哈希 / 快照、不改帧阶段与命令排序，故对 Windows / Debian 已验证的跨平台确定性零影响；不得据此声称 macOS / ARM64 / 其它 rustc 已达成。
- **备选**：① 把 11 类行为塞进一个实施型 change → 否，代码预算（`CODEBUDDY.md §2` 单文件 2000 行 / 单函数 200 行）、规格锁定、逐批验收不允许，且用户明确沿用伞 change 模式；② 继续用形状表 + 一条「全绿」回归就 Complete → 否，用户本次批评的正是可观测行为缺口；③ 以里程碑文档直接当总纲、不建 change → 否，`CODEBUDDY.md §8` 要求走 OpenSpec 四件套。
- **架构原则**：单一职责（总纲只编排）、CARP（组合优于继承）、显式失败不静默降级。

### D2 11 项子 change 按依赖顺序与参考矩阵类型正交划分

1–9 为「定义层真值 → 命令面 / 权威态 → 决策器 → 上层行为」的依赖链；第 10 项 `ai-ei-behavior-verification`（EI 实跑行为链验收，真窗口 / VM 证据）与第 11 项 `ai-behavior-milestone-closure`（三类文档同步 + 归档）拆开，因为验收型与文档同步型 change 的性质、owner 边界与人工签字环节不同，且 1.0 验收线须独立可核（team-lead 2027-01-01 确认）。每项对应 `openwar3` 固定提交 `f66d2830` 的一组可核验锚与本项目一个 Rust 落点，避免跨主题堆放。业务规则 `R12.7` / `R1.5` / `R3.2` / `R3.3` / `R4.1` / `R4.2` / `R6.3` / `R10.5`，核实状态 `[已核]`（逐锚见「## 参考项目对照」K1–K13；数值真值另按 `[待核]`）。

- **ADR 0002 影响与跨平台确定性**：每个子 change 若新增权威状态字段 MUST 按 `CODEBUDDY.md §5` 四处同步并三版本号按实施时权威值递增一次（首批 30→31）、golden hash 重取、旧版拒绝、反向验证改坏验红；序列把命令面 / 权威态改动集中在第 2 / 3 项，使后续决策器批次可按稳定权威态做双平台离线 golden hash 比对。总纲不预判具体批次是否 bump。
- **备选**：① 按时间顺序随意拆 change → 否，技能十子 change 与 AI 十子 change 先例已证明会重复收敛；② 按 crate 拆 → 否，AI 决策主要集中 `w3-core`，无法正交；③ 把 EI 实跑与归档收口合并为第 10 项 → 否，验收线须独立可核、人工签字不可混入文档同步批次（team-lead 已确认改 11 项）。
- **架构原则**：高内聚 / 低耦合、按稳定语义边界划分、一个 change 一个 owner。

### D3 确定性契约、命令面与版本递增代价

AI 决策 MUST 为各端 `run_ai` 重算可读的同一冻结输入，经 `validate_gameplay_command` 同一校验门、MUST NOT 注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源或随机流；`openwar3/src/ai/aiPlayer.ts:68`（`host.execute`）与 `:1382`（`c: "build"`）的 host 权威侧命令注入明确不借鉴。建筑放置与采木的命令面形态（`Train` 扩坐标 / 新变体、`Gather` 扩 wood / 资源点 / 新变体）由子 change 2 / 3 规格门按 ADR 0005「只追加 tag、旧版拒绝」拍板；协议硬约束（正式报告要点 4）：`crates/w3-net/src/proto/w3net.proto:355-360` 的 `GameplayTrain` 仅 3 字段 + `reserved 4 to 8`，扩字段**只能从 tag 9 起**；联动 `hash_gameplay_command`（`crates/w3-core/src/gameplay.rs:2253`）/ `validate_gameplay_entities`（`:2575`）/ `apply_gameplay`（`crates/w3-core/src/sim_match_world.rs:511`）/ `payload.rs:361,365,689` 双向穷尽映射 / `packet.rs:148` `PROTOCOL_VERSION=30` 与 `crates/w3-net/src/error.rs:18` `VersionMismatch`，ADR 0005 §3 只追加、旧版明确拒绝、无兼容垫片。新增权威运行态字段（建造占位 / 施工进度、树木 / 木材工人、编组 / 进攻 / 撤退）MUST 四处同步（FNV-1a 哈希 / 由 `SNAPSHOT_VERSION` 定义的快照 / 恢复 / `AiState::first_difference()` 独立诊断名），`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 按实施时权威值递增一次（首批 30→31）全套、golden hash 按新实现重取、旧版拒绝、`tests/determinism.rs` 重跑与反向验证改坏验红；首批未新增字段按既有「内核零改动不 bump」先例处理，后续批次只按当时权威值递增、不重复 30→31。`openwar3` 的浮点秒周期（`BUILD_PERIOD` / `ATTACK_PERIOD` 于 `openwar3/src/ai/index.ts:33,35`）与分数错峰 MUST NOT 照搬，一律换算整数帧周期与稳定 `PlayerId` / `EntityId` 序。业务规则 `R12.7` / `R12.2` / `R1.5` / `R3.3` / `R10.5`，核实状态 `[已核]`（`WC3-MELEE-RULES.md:61,248,253`；`openspec/specs/ai-player-lockstep/spec.md`）；命令面形态属 `[取舍]`（本项目设计决定）。

**与 M6 / JASS 决策形态的关系（互补口径，规格门 `critic` B1 修订、lead 2027-01-01 拍板选①、不选②前提翻转）**：`R12.7` 已拍板「完整 JASS VM + 触发器纳入 1.0，AI 决策器内部形态改为 JASS 脚本解释」覆盖六类行为（`docs/references/WC3-MELEE-RULES.md:253`、`docs/decisions/0003-scope.md:184-189` 第七次修订、`docs/roadmap/1.0-gameplay-milestones.md:27` 与 §4 M6 行、主 `openspec/specs/ai-player-lockstep/spec.md:89`、`openspec/specs/ai-jass-decisions/spec.md` 首条 requirement）。内核 `crates/w3-core/src/sim_match_world.rs:1553-1568` 的 `run_ai_decision_chain` 先判 `scripts.is_empty()`：注入 JASS 脚本时由 `run_jass_ai`（`:1657-1698`）优先决策，缺源脚本才回落 `run_decision_pass`（`crates/w3-core/src/ai_decision_pass.rs`）。本 11 项序列**只替换该形状表回落**为真实 Rust 决策器与定义层真值 / 权威态；JASS 脚本注入时仍优先 `run_jass_ai`，M6 的 `jass-vm-triggers` / `ai-jass-decisions` capability 仍是六类行为契约；MUST NOT 新增第二决策源、MUST NOT 改 `R12.7` 已拍板的决策器内部形态；`WC3-MELEE-RULES.md` §15 / §0.2 N5 / 附录 R12.7 行 / `docs/roadmap` M6 行本批不改（复用 `openspec/changes/archive/2027-01-01-ai-computer-full-completion-milestone/design.md` K9 同款措辞）。若将来要改为「Rust 决策器为唯一形态」，属**前提翻转**，须以用户明确拍板为锚并同步 ADR 0003 修订记录 / `WC3-MELEE-RULES.md` §15 / §0.2 N5 / 附录 R12.7 行 / M6 行，回到人工拍板、不静默改（见 `decision-memo.md`「待确认项」）。业务规则 `R12.7` / `R12.2`，核实状态 `[已核]`。

- **ADR 0002 影响与跨平台确定性**：互补口径下 `run_jass_ai` 优先与 `run_decision_pass` 回落共用既有 `run_ai` 日程、同源校验与「内部命令不入队」接缝，不新增第二状态所有者 / 随机流 / 帧阶段；权威状态集合扩张必然改变逐帧哈希与快照字节，故 MUST 走「四处同步 + 三版本号按实施时权威值递增一次（首批 30→31）+ golden hash 重取 + 旧版拒绝 + 双平台离线逐字节比对」完整流程；ADR 0002 的跨平台确定性在 Windows 与 Debian 12 x86_64 / rustc 1.99.1 已验证，本序列不得声称 macOS / ARM64 / 其它 rustc 已达成。`openwar3` 的 authority-side 单端决策 + 命令下发（`docs/melee-ai.md:509-522`）与 §0.3 T5 相悖，只借「同一校验门、无旁路」，不借「注入」。
- **备选**：① 改成 host 权威侧命令下发 → 否，与 `R12.7` / §0.3 T5 已拍板口径相悖；② 不 bump 三版本号偷偷加权威态 → 否，`CODEBUDDY.md §5` 与 ADR 0002 / ADR 0005 硬门禁；③ 引入 `openwar3` 私有 Park–Miller 随机流或浮点秒 dt → 否，各端重算下新增随机流须进哈希 / 快照，且整数帧与稳定排序是硬契约。
- **架构原则**：唯一状态所有者、冻结输入边界、表现层只读不反写权威状态、DIP（决策器只读注入）。

### D4 定义层真值、参考优先级与资产合规边界

第 1 项把 `UnitDef` 造价 / 生产表 / 食物、`hero_defs` / `altar_defs` / `town_hall_defs` / `tier_requirements`、`CoreUpgradeDef` 造价前置**接线已有导出列**（`crates/w3-content/src/definitions.rs:212-239,466-490` 已存在且进 `content_hash()`，见 D1）经 `w3-app::inject` 冻结进 `defs_hash` / `content_hash`，不新增导出器；数值真值按 ADR 0004 运行时读本机合法导出表，不冻结编译期玩法常量、不入库（ADR 0001 零资产），`[待核]` 只留给需本机导出表核对与真窗口人工验收两类并写清「谁、用什么、怎么消」。`openwar3/src/ai/plus/profile.ts:20-22` 自述「None of these numbers are Warcraft III's」，Computer+ 原创数值与 README / docs 实测不作经典真值（K17）。T4 玩法语义主参考取 `openwar3`（MIT，固定提交 `f66d2830`，允许用 Rust 重写等价逻辑、不复制 TypeScript 源文件），`W3AndroidEngine`（AGPLv3）只借鉴语义、不复制代码、优先级更低且不覆盖 `openwar3` 结论；T1 主参考仍 `vera20k`、T3 仍 `godot_warcraft3`、T7 仍 `openwar3`，冲突按 `UPSTREAM.md`「参考优先级」裁决。业务规则 `R4.1` / `R4.2` / `R6.3` / `R3.2` / `R3.3` / `R1.5`，核实状态 `[已核]`（机制 / 顺序 / 分层）；造价 / 倍率 / 阈值数值真值 `[待核]`，不得冻结进权威定义。

- **ADR 0002 影响与跨平台确定性**：冻结定义层真值进 `defs_hash` / `content_hash` 快照头部、各端构造同一 `FrozenDefinitions`，使各端 `run_ai` 读同一输入；`w3-content` 原始 `f64` 坐标仍是冻结输入、不进快照与哈希。数值真值经导出列注入不改变帧阶段与命令排序；跨平台一致性由定义层同源核对与双平台 golden hash 比对验证，不靠编译期常量。
- **备选**：① 把四族建造行 / 造价 / 三档倍率冻结成 Rust 编译期常量 → 否，ADR 0004 与 `WC3-MELEE-RULES.md:380`；② 复制 `openwar3` TypeScript 或 `W3AndroidEngine` Java 代码 → 否，ADR 0001 只读参考、AGPLv3 组合有条件；③ 用 `W3AndroidEngine` 覆盖 `openwar3` 玩法结论 → 否，`UPSTREAM.md:122-128` 优先级裁决；④ 把 `openwar3` README / docs 自述实测当本项目已验证事实 → 否，业务规则唯一权威仍是 `WC3-MELEE-RULES.md`。
- **架构原则**：`w3-core` 零依赖不反向依赖上层、冻结输入边界、只读参考不复制代码、显式失败不静默降级（真值缺失时中性回落且既有行为逐字节不变）。

### D5 EI 可观测验收线与归档条件 / 人工边界

验收线固定为「EI 地图实跑要能看见农民造出祭坛 / 兵营、建筑完工后出英雄和步兵、工人分去采木头、军队出动」，不得用形状表、`select_def` / `SpawnWave` 一类源码级判据或 `model fallback` 计数冒充；CPU 回归 / 离屏截图 / 同机结果不得冒充「规则已完整实现 / 已人工验收」。仅当 11 项子 change 全部归档并合并主 specs、总纲 tasks 全勾、三类文档同步结论齐全、真窗口 `8.x` 与 CI 双平台 / 双平台 golden hash 由人工 / VM 给结论后才归档总 change。业务规则 `R12.7` / `R4.1` / `R4.2` / `R1.5` / `R6.3` / `S1`，核实状态 `[取舍]`（本项目验收口径）+ `[已核]`（规则条文）；`CODEBUDDY.md §3 / §9 / §10`。

- **ADR 0002 影响与跨平台确定性**：验收与归档只核对证据、合并 delta specs，不改权威状态 / 哈希 / 快照；双平台 golden hash 逐字节比对与 macOS / ARM64 / 其它 rustc 版本仍属待人工 / 待 VM，不因 EI 实跑一局而声称全平台达成。
- **备选**：① 提前归档总 change → 否，与「做完总 change 归档为止」不符；② AI 代签人工验收 → 否，`CODEBUDDY.md §10` 人工独占；③ 以形状表全绿或 `model fallback` 计数当验收 → 否，用户本次批评的可观测行为缺口正是该判据失效。
- **架构原则**：文档与代码同步是硬条款、能自查先自查、诚实边界（不拿沉默当授权）。

## 架构设计原则对照

- 正确性 / 确定性优先：总纲不触碰 ADR 0002 契约；子 change 各自守四处同步、三版本号按实施时权威值递增一次（首批 30→31）与「决策不进帧流」。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；`AiState` 扩字段仍按四处同步。
- 分层依赖：`w3-core` 零依赖、`w3-content` 只读导出数据、`w3-app::inject` 冻结定义；子 change 不改上层依赖方向。
- SRP / OCP / DIP / ISP / LoD / CARP：真实决策器以「定义层只读真值 + 稳定语义接缝 + 有序建造表」替换形状表，不做名字 / rawcode 白名单分派；表现层只读消费、不反写权威状态。
- 只读参考不复制代码：`openwar3`（MIT）用 Rust 重写等价逻辑、不复制源文件 / 不引入依赖 / 子模块；`W3AndroidEngine`（AGPLv3）只作补充语义参考、优先级更低；`vera20k` / `godot_warcraft3`（T1 / T3）各自边界不变，派生 JSON / PNG / 音效一律不入库。

## 参考项目对照

按 team-lead 2027-01-01 转交的 `reference-researcher` 正式「参考对照报告 — ai-behavior-full-completion-milestone」，本总纲命中 `docs/references/UPSTREAM.md` 矩阵 **T1 / T2 / T3 / T4（主）/ T5 / T6 / T7 全七类**：T1（确定性内核 / 状态哈希 / 快照，主参考 `vera20k`）、T2（建筑落点 / 采木往返 / 编组触及移动与编队语义，主参考 `rts_kernel_cs`）、T3（WC3 数据格式 / SLK / 导出列，主参考 `godot_warcraft3`）、T4（玩法语义 / 单位行为，**主参考 `openwar3`**，`W3AndroidEngine` 为补充）、T5（HUD / 场景只读消费，主参考 `godot_warcraft3`）、T6（`PROTOCOL_VERSION` bump 与版本拒绝，主参考 `vera20k`）、T7（运行时数据读取 / AI 与 HUD 交互工程实践，主参考 `openwar3`）。按「参考优先级」（`UPSTREAM.md:122-128`，用户 2027-01-01 拍板）**`openwar3` 优先级高于 `W3AndroidEngine`**，T4 玩法 / 技能语义冲突 MUST 先取 `openwar3`，后者只作 JASS2 / FDF / 对象数据分层 / 相机 UI 格式的补充与旁证，不得并列或覆盖；T1 / T2 / T3 / T5 / T6 主参考各自不变。许可证：`openwar3` / `godot_warcraft3` / `rts_kernel_cs` 为 **MIT**（与 GPLv3 单向兼容，允许以其实现逻辑为参照用 Rust 重写等价功能、不复制源文件；`openwar3` 无需走 ADR 0001 复核点重评），`vera20k` 为 **GPLv3 + Section 7 附加条款**（只有真的复制代码时才进入，本项目不复制），`W3AndroidEngine` 为 **AGPLv3**（只借鉴语义、不得复制 Java 代码、不引入依赖 / 子模块，引入代码须按 ADR 0001 复核点重评）。业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威、数值真值仍按 ADR 0004 运行时读本机合法导出表；`openwar3` README / docs 实测与自述结论一律 `[待核]`、不作本项目已验证事实或 WC3 玩法 / 数值事实来源；`openwar3/src/ai/plus/profile.ts:20-22` 自述「None of these numbers are Warcraft III's」，Computer+ 原创数值不得当经典三档 / 四族真值。

**锚口径**：全部使用**固定提交行号**，不用工作树行号（`UPSTREAM.md:110,113`；`critic` 第 12 项按 `git show <固定提交>:<path>` 核可打开性）。实测本地 HEAD 已漂移（`openwar3` `9eea70c3`、`vera20k` `722ba174bb`，均为 `UPSTREAM.md:11,15` 固定提交 `305ea3a75` / `f66d2830` 的后代），例如 `runBuildLoop` 固定提交 `:860` → 工作树 `:819`、`setProduce` `:1110` → `:1078`、`placeStructure` `:1372` → `:1340`、`censusOf` `:2550` → `:2465`、`WorkerState` `:1302` → `:1473`、`BuildingState` `:1424` → `:1615`；逐锚以 `git show f66d2830:<path> | nl -ba` 实测为准，既有考古报告若是工作树行号须逐锚刷新、不照搬。固定提交单点锚：`aiPlayer.ts:311 buildList` / `:322 harvestPlan` / `:695 setBuildUnit` / `:860 runBuildLoop` / `:1110 setProduce` / `:1372 placeStructure` / `:2550 censusOf`，`sim/world.ts:1302 WorkerState` / `:1424 BuildingState`（本节表格区间锚同按固定提交 `git show` 打开复核）。

**`[已核]` 语义澄清（规格门 `critic` R4）**：表格中 K7（三档差异）、K11（T7 工程实践与「不作弊 AI」口径）、K17（Computer+ 自述边界）等标 `[已核]` 只表示**固定提交锚可打开 + 上游自身机制 / 结构 / 边界已读**；与「本项目已验证事实」「WC3 业务规则 / 数值真值事实」严格区分。故本小节同时声明 `openwar3` README / docs 实测与自述结论一律 `[待核]`、不作本项目已验证事实，业务规则唯一权威仍是 `WC3-MELEE-RULES.md` 的 `R-x.y`，数值真值仍按 ADR 0004 运行时读本机合法导出表；Computer+ 原创数值（K17）不得当经典三档 / 四族真值，不得据参考项目声称 ADR 0002 跨平台确定性达成。

**红线（正式报告第六节，明确不借鉴）**：`WC3-MELEE-RULES.md:61`（§0.3 T5 / `R12.7`）已拍板「各端 `run_ai` 重算、AI 决策 MUST NOT 注入联机 `CommandBatch`」；`openwar3/src/ai/aiPlayer.ts:68`（`host.execute` 契约）与 `:1382`（`c: "build"` 命令）是 **host 权威侧命令注入**，明确不借鉴；`openwar3/docs/multiplayer.md` 只作 T7 `[待核]` 工程实践对照、不作本项目架构。参考缺口按 `UPSTREAM.md:114`「触发时机」第 5 条如实登记、回到用户拍板，不臆造（见下文「参考缺口登记」与 `decision-memo.md`「待确认项」）。

| 结论 | 项目 / 路径 / 锚（固定提交） | 借鉴 | 不借鉴 / 边界 | 许可证 |
|---|---|---|---|---|
| K1 `[已核]` 四族有序 `buildSequence` | `openwar3/src/ai/human.ts:137-207`、`orc.ts:165-211`、`elf.ts:183-217`、`undead.ts:150-180`（`f66d2830`） | 子 change 4 的四族有序建造行、祭坛 / 兵营 / 农民行的顺序语义；子 change 9 按席位真实族码查表 | 不复制 TypeScript 代码、不照搬其浮点秒周期；四族建造行数量 / 阈值数值真值 `[待核]` 按 ADR 0004 读本机导出表；WC3 业务规则仍以 `WC3-MELEE-RULES.md` 为准 | MIT（允许 Rust 重写等价逻辑） |
| K2 `[已核]` `runBuildLoop` 运行预算与首个买不起的行 halt | `openwar3/src/ai/aiPlayer.ts:845-895`（固定提交 `f66d2830`；单点锚 `:311 buildList`、`:695 setBuildUnit`、`:860 runBuildLoop`、`releaseStall` 于 `:891-895`） | 子 change 4 的运行预算、首个买不起行 halt、stall 释放语义，替换 `select_def` 按 rank 取模 | 不借其 `Map` / 类结构与私有随机流；预算 MUST 换算整数帧与稳定序；不改 `step()` 帧阶段 | MIT |
| K3 `[已核]` `census` 与 `setProduce` 四分派 / `placeStructure` | `openwar3/src/ai/aiPlayer.ts:2549-2607`（`censusOf`，单点锚 `:2550`）、`:1095-1384`（`SetProduce` 单点锚 `:1110` / `placeStructure` 于 `:1372-1384`）、`src/sim/world.ts:2440-2446`（`buildPending`；单点锚 `:1302 WorkerState` / `:1424 BuildingState`），均按固定提交 `f66d2830` | 子 change 4 的按单位类型 census、四分派（训练 / 升级 / 放置 / 扩张）、放置选工人与选址；子 change 2 建造占位 / 施工进度权威态的形状 | 不借 world-side 命令下发到权威侧的注入路径；放置坐标 MUST 由本项目命令面按 ADR 0005 只追加 tag 表达并进权威态；不复制实现 | MIT |
| K4 `[已核]` 累积有序采集切片 `harvestGold` / `harvestWood` | `openwar3/src/ai/human.ts:341-350`（`peonAssignment`）、`openwar3/src/ai/aiPlayer.ts:1861-1943` | 子 change 5 的累积有序金 / 木切片；子 change 3 的 lumber 真实入账与树木 / 木材工人权威态 | 不借其浮点采集速率 / 每趟收益数值；`R3.3` 采集效率与 `[待核]` 倍率按 ADR 0004 读本机导出表；金矿 / 树木 MUST NOT 响应 `Move`（`R1.4` / `R1.5`） | MIT |
| K5 `[已核]` 维修 crew 优先与 `buildPass` 顺序 | `openwar3/src/ai/aiPlayer.ts:2250-2313`（`applyRepairs`）、`openwar3/src/ai/index.ts:248-266`（`buildPass`） | 子 change 5 的维修 crew 优先占名额、子 change 4 / 5 / 6 / 7 的稳定 pass 顺序（refresh → 维修 → 采集切片 → 建造表 → 运行预算 → 技能点） | 不照搬 `BUILD_PERIOD=2` / `ATTACK_PERIOD=1` 浮点秒（`index.ts:33,35`），一律换算整数帧；不新增旁路 pass | MIT |
| K6 `[已核]` captain 四态机与六级 `pickTarget` ladder | `openwar3/src/ai/index.ts:272-404`（`attackPass` / `pickTarget` 于 `:346-404`） | 子 change 8 的 captain 状态机、目标 ladder 与编组 / 进攻 / 撤退权威态；复用既有 `assign_move` / `chase_target` / `order_attack` 内部接缝，替换 `SpawnWave` 计数器 | 不借其浮点 dt / 波次秒数；波次与首波延迟换算整数帧；不得把 ladder 结论当 WC3 业务规则事实来源 | MIT |
| K7 `[已核]` 三档差异（Easy 全在脚本、Insane 全在引擎） | `openwar3/docs/melee-ai.md:221-266`（`The difficulty spread`） | 子 change 9 的 Easy 建表短一截 / 升级只 1 级 / 塔与二英雄跳过 / 首波延迟，Insane 存款翻倍与 `bypassFog` 真正影响经济的分层 | 三档倍率 / 波次秒数 `[待核]` 按 ADR 0004 运行时注入；`bypassFog` 只作基于 `R10.5` 权威迷雾分槽的只读知识门，不反写权威态；docs 自述不作本项目已验证事实 | MIT（docs 结论 `[待核]`） |
| K8 `[已核]` 世界侧 `BuildingState` / `WorkerState` | `openwar3/src/sim/world.ts:1302-1470`（固定提交 `f66d2830` 单点锚 `:1302 WorkerState` / `:1424 BuildingState`）、`:2440-2446`（`buildPending` / `repair`） | 子 change 2 / 3 / 5 的施工进度、工人负载 / 携木量、维修状态的**字段形状对照** | 本项目权威字段 MUST 按 `CODEBUDDY.md §5` 四处同步并 30→31 bump 三版本号，不照搬其秒制计时 / `Map` 组织；不复制代码 | MIT |
| K9 `[已核]` T1 确定性内核主参考 | `vera20k`（固定提交 `305ea3a75`）`src/net/`、`services/relay-protocol/`、`docs/`；矩阵 `docs/references/UPSTREAM.md:98` | 定点数 / 命令队列 / 全状态哈希 / 帧编排 / crate 拆分与依赖纪律的对照 | 不借鉴 RA2 专属部分（gamemd 原生地址 / INI / SHP·VXL / 2D 等距）；本项目以 ADR 0002 / ADR 0005 自有契约为准、不照搬线格式；**只有真的复制代码时** Section 7 附加条款才进入 | GPLv3 + Section 7 |
| K10 `[已核]` T3 导出列 / 数据格式主参考 | `godot_warcraft3`（固定提交 `18b7a70`）`docs/data/PIPELINE.md`、`MAP_DATA.md`、`tools/slk-export`；矩阵 `docs/references/UPSTREAM.md:100` | 子 change 1 的 `w3-content` 导出列 / SLK 表 schema 与目录结构口径 | 资产与派生 JSON / PNG 一律不入库（`WC3-MELEE-RULES.md:380` / `docs/references/UPSTREAM.md:88` / `CODEBUDDY.md §6` / ADR 0001）；Godot / GDScript 与 C# 桥接实现不复制；数值真值由本机合法导出表核对 | MIT |
| K11 `[已核]` T7 工程实践与「不作弊 AI」口径 | `openwar3/docs/melee-ai.md:509-522`、`docs/REFERENCES.md:3-5`、`docs/computer-plus.md`、`src/ai/plus/`；矩阵 `docs/references/UPSTREAM.md:104` | 子系统文档化取证方法、AI 与 HUD 交互工程实践、Computer+ 的「难度差异集中成一张 profile 表」手法对照 | 不借 host 权威 + delta snapshot / 多人重连的架构口径（本项目 §0.3 T5 各端重算）；Computer+ 是原创增强 AI、其数值不得冒充经典三档真值；README / docs 实测不作本项目已验证事实 | MIT |
| K12 `[取舍]` 决策源落点与优先级裁决 | `docs/references/WC3-MELEE-RULES.md:61,253`；`openspec/specs/ai-player-lockstep/spec.md`；`docs/references/UPSTREAM.md:122-128` | 各端 `run_ai` 重算、决策不进联机 `CommandBatch`；T4 冲突时 MUST 先取 `openwar3` | 与 `openwar3` 单机 host 权威实现不同，本项目按已拍板 lockstep 口径落地；`openwar3/src/ai/aiPlayer.ts:68`（`host.execute`）/ `:1382`（`c: "build"`）的 host 权威侧命令注入**明确不借鉴**，`docs/multiplayer.md` 只作 T7 `[待核]` 工程实践；不用 AGPLv3 的 Java 实现覆盖 `openwar3` 结论 | 本项目口径（ADR 0002 / 0005） |
| K13 `[已核]` T4 补充参考边界 | `W3AndroidEngine`（AGPLv3，固定提交 `99a61a06`）`jassparser/`、`fdfparser/`、`core/assets/abilityBehaviors/*.json`；矩阵 `docs/references/UPSTREAM.md:14,45,101,122-128` | 仅 JASS2 文法 / FDF / 对象数据分层 / 相机与 UI 格式的**补充语义参考** | **优先级低于 `openwar3`**；只借鉴设计语义、不得复制任何 Java 代码、不引入依赖 / 子模块，引入代码须按 ADR 0001 复核点重评；Melee 初始化动作表语义不在其固定提交内 | AGPLv3 |
| K14 `[已核]` T2 移动 / 编队 / 帧阶段主参考 | `rts_kernel_cs`（MIT，固定提交 `edb8790`）`docs/FRAMEWORK.md`、`docs/MOVEMENT.md`、`docs/NAVIGATION.md`、`src/`、`tests/`；矩阵 `docs/references/UPSTREAM.md:99` | 建筑落点 / 采木往返 / 编组的移动积分、网格 A\*、编队落点、帧阶段与只读视图契约对照 | **`double` 数值路线与「不承诺跨平台确定性」不采用**（ADR 0002）；C# 实现不复制；本项目权威态仍按 30 Hz 整数帧与稳定 `EntityId` 序 | MIT |
| K15 `[已核]` T5 HUD / 场景只读消费主参考 | `godot_warcraft3`（MIT，固定提交 `18b7a70`）`docs/design/game/{HUD,UNIT_AI,BUILD_SYSTEM}.md`、`packages/{foundation,gameplay}/`、`apps/game/`；矩阵 `docs/references/UPSTREAM.md:102` | EI 实跑验收中 HUD / 场景如何**只读消费**建造 / 采木 / 军队出动的权威态表现口径 | 其原创三族单位名 / 数值（`FACTION_UNIT_ROSTERS.md`）不是经典复刻，只借结构与批次判据；`double` 路线不采用；表现层 MUST NOT 反写权威状态 / 不进哈希与快照 | MIT |
| K16 `[已核]` T6 网络传输 / 版本拒绝主参考 | `vera20k`（固定提交 `305ea3a75`）`src/net/`、`services/relay-protocol/`；矩阵 `docs/references/UPSTREAM.md:103` | `PROTOCOL_VERSION` bump 与版本拒绝的帧编排 / 序列号与校验设计对照 | 本项目自有 `W3N1` 25 字节帧头与 protobuf payload 契约（ADR 0005）为准，不照搬其线格式；`crates/w3-net/src/proto/w3net.proto:355-360` 的 `GameplayTrain` 扩字段只能从 **tag 9** 起（`reserved 4 to 8`），旧版明确拒绝、无兼容垫片 | GPLv3 + Section 7 |
| K17 `[已核]` Computer+ 与自述结论的事实来源边界 | `openwar3/src/ai/plus/profile.ts:20-22`（固定提交 `f66d2830`）、`docs/computer-plus.md`、`docs/REFERENCES.md:3-5` | 「难度差异集中成一张 profile 表」的工程手法对照 | 自述「None of these numbers are Warcraft III's … Treat them as tuning, not as reference data」→ Computer+ 原创数值与 README / docs 实测一律 `[待核]`、不得当经典三档 / 四族真值；不得据其声称 ADR 0002 跨平台确定性达成 | MIT（docs 结论 `[待核]`） |

### 子 change 序列的参考矩阵映射

正式报告第三节按参考矩阵类型给出 5 类归并，落到本总纲 11 项按依赖顺序的实施批次如下（5 类是 T 类型归并、11 项是实施批次，二者不互相替代）：

| 报告归并 | 命中 T | design.md 必落边界 | 对应子 change |
|---|---|---|---|
| ① 定义层真值 | T3 主 / T4 / T1 | 接线已有导出列而非新增导出器；数值真值 ADR 0004 运行时读本机导出表、进 `defs_hash` / `content_hash`，不冻结编译期常量、不入库 | 1 `ai-truth-definitions` |
| ② 命令面与协议 | T6 主 / T4 / T1 | `GameplayTrain` 只从 tag 9 起追加；`hash_gameplay_command` / `validate_gameplay_entities` / `apply_gameplay` / `payload.rs` 双向穷尽映射 / `PROTOCOL_VERSION` 与 `VersionMismatch` 联动；ADR 0005 §3 只追加、旧版明确拒绝 | 2 `ai-build-placement-authority`、3 `ai-harvest-lumber` |
| ③ 权威态 | T1 主 / T2 / T4 | 建造占位 / 施工进度 / 树木 · 木材工人 / 编组 · 进攻 · 撤退 MUST 四处同步、三版本号按实施时权威值递增一次（首批 30→31）、golden hash 重取、旧版拒绝与反向验证改坏验红；不采用 `double` 路线 | 2、3、5、8 |
| ④ 真实决策器 | T4 主 / T7 / T1 | 以 `openwar3` 固定提交锚的四族有序建造表 / `runBuildLoop` / `census` / `setProduce` / 采集切片 / captain ladder / 三档差异替换形状表；不借 host 权威侧命令注入与浮点秒周期 | 4、5、6、7、8、9 |
| ⑤ HUD / 联机席位 / 夹具回放 | T5 主 / T7 / T6 | 表现层只读消费、不反写权威状态；AI 席位由冻结开局命令指定、决策不进联机 `CommandBatch`；EI 实跑行为链证据与回放一致性 | 9、10 `ai-ei-behavior-verification`、11 `ai-behavior-milestone-closure` |

### 参考缺口登记（回到用户拍板，不臆造）

按正式报告「四、参考缺口」与 `UPSTREAM.md:114`，以下三项参考项目没有答案，登记进 `decision-memo.md`「待确认项」并回到用户拍板：

1. **四族有序建造顺序 / 数量 / tier 门槛的真值口径**：`src/ai/plus/` 是自研 tuning（K17），经典脚本在玩家本机 `Scripts\*.ai`、按 ADR 0001 零资产不入库；真值须由人工以本机合法导出表核对，不臆造经典结论。
2. **建筑放置点 / 采木往返的权威态字段与命令面形态**：扩 `Train` 坐标 vs 新 `Build` 变体、lumber 目标类型，由子 change 2 / 3 规格门按 ADR 0005 与 `CODEBUDDY.md §5` 拍板。
3. **`openwar3` / `vera20k` 固定提交与本地 HEAD 漂移是否升级**：`UPSTREAM.md:17,118-120` 归 `docs-owner` 维护，本总纲不擅自升级固定提交，锚一律按现有固定提交行号书写。

## Risks / Trade-offs

- [形状表残留被误当真实行为] → 验收线固定为 EI 实跑四项可观测行为，形状表 / `model fallback` 计数 / 源码级判据一律不得冒充（`spec.md` 归档条件 Scenario）。
- [权威态扩张引发 desync 或版本漂移] → 第 2 / 3 项集中完成四处同步、三版本号按实施时权威值递增一次（首批 30→31）、golden hash 重取、旧版拒绝、反向验证改坏验红与 `tests/determinism.rs` 重跑；后续批次按稳定权威态做双平台离线比对。
- [数值真值被冻结成编译期常量或资产入库] → ADR 0004 运行时注入进 `defs_hash` / `content_hash`，`[待核]` 写清「谁、用什么、怎么消」；ADR 0001 零资产边界与 CI 资产扫描双重把关。
- [把 host 权威侧命令下发当参考实现] → §0.3 T5 / `R12.7` 已裁决口径写进 D3、K12 与承重约束，`critic` 规格门复核。
- [参考项目许可证边界被放宽] → K9 / K10 / K13 逐条登记 GPLv3+Section 7 / MIT / AGPLv3 边界与「只读、不复制」，`UPSTREAM.md` 参考优先级裁决冲突。
- [11 项序列跨批次进度漂移] → 总纲 `tasks.md` §2 逐项勾选、`decision-memo.md`「验证记录」登记，未完成项一律不勾、不冒充完成。

## Migration Plan

1. 成文期：本总纲四件套 + `decision-memo.md` 同一轮产出，`openspec validate` 与 `verify_all.py --fingerprint` 实算规格门指纹后锁定规格；`critic` 规格门审查由人拍板。
2. 实施期：按 `tasks.md` §2 的 1→11 顺序逐个子 change 走「参考对照 → 四件套 → 规格门 → owner 实现 → 三类文档同步 → 代码门 → 本地 commit（人工 push）→ 归档」；任一子 change 改动总纲四件套即视为解锁，MUST 按 `CODEBUDDY.md §8` 同步回查四份、重算指纹、重走规格门。
3. 回退：新增权威态的命令面 / proto 按 ADR 0005 只追加 tag、旧版显式拒绝；单个子 change 回退只需回滚其自身 commit 与 delta，不影响总纲与已归档前序 change；不引入跨版本存档兼容负担。
4. 收口：第 10 项给 EI 实跑行为链证据、第 11 项汇总三类文档同步与人工清单后，才归档本总 change 并合并主 specs。

## 验证方式

- `openspec validate ai-behavior-full-completion-milestone`、`openspec validate --all`、`python tools/scripts/check_encoding.py`、`python tools/scripts/verify_all.py --fingerprint ai-behavior-full-completion-milestone` 与 `python tools/scripts/verify_all.py`（决策纪要 / 规格门 / 规则文档同步 / 源码分析同步 + 三个知识库门禁）。
- 子 change 各自在 Debian13 VM 跑 `cargo fmt --all -- --check`、`cargo test -p w3-core --test determinism -- --nocapture`、对应新增回归与形态①反向验证、`python3 tools/scripts/verify_all.py`；双平台 golden hash 逐字节比对与真窗口 `8.x` 人工清单由人工 / VM 给结论。
- 终局验收见 `specs/ai-player-lockstep/spec.md`「EI 实跑可观测行为链」Scenario 与 `tasks.md` §3。
