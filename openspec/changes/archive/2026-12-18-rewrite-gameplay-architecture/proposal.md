# Proposal

## Why

用户 2026-12-13 原始拍板「帧同步底层按 `vera20k`、现有帧同步决定不变；**War3 游戏业务逻辑按 `WarsmashModEngine`**、像 `java_last-war` 一样建立移植复刻 subagent 工作流」；已完成的 `rewrite-presentation-architecture` 只重写了**表现 / 渲染层**（`viewer5/` 相机 / 场景 / 节点常驻组织），玩法业务逻辑一行未动，是 leader 把「方案 1 = 只重写表现 / 渲染层组织、玩法内核与 ADR 0002 不动」这**一个 change 的起步范围**误当成**整个复刻方向**；用户本轮明确指出该理解偏差：「游戏业务逻辑也按照 WarsmashModEngine 的代码组织架构、数据结构、算法来重写，说白了就是照抄 WarsmashModEngine 项目的代码来复刻 war3」。经摆明两条硬约束（AGPLv3 不得复制代码、ADR 0002 帧同步内核不动）后，用户通过 AskUserQuestion **明确拍板「按 Warsmash 架构复刻玩法层（推荐）」**：用 Rust **clean-room** 按 Warsmash 的组织架构 / 数据结构 / 算法语义重写玩法业务逻辑，**不复制 Java 代码、GPLv3 不变、ADR 0002 帧同步内核不动**；立刻启动新 change，先出玩法层考古对照报告（已完成），再走规格门实施，**范围含 `crates/w3-core/`，由 `sim-owner` 实施**。本 change 是玩法层组织架构落地的**第一个 change**，`docs/references/WC3-MELEE-RULES.md` 的 1.0 范围 S1–S6（S1 局域网联机含 AI、S2 回放、S3 四族、S4 道具、S5 野怪、S6 中立建筑）不变、N1–N6 不纳入；重组的唯一状态所有者 / 实体字段分层 / 查表组织 / 订单·行为骨架 MUST 继续守住 **R1.1 / R1.2 / R1.4**（建筑 / 金矿 / 树木 / 资源点 MUST NOT 响应 `Move`、框选含建筑时只为可移动单位生成 `Move`）、**R3.1**（gold / lumber / food 分层）、**R5.1 / R5.2**（攻击 / 护甲类型语义）、**R9.1**（中立建筑不可移动 / 无主 / 可交互）、**R11.4**（胜负只结算一次、按稳定顺序）、**R12.2 / R12.4 / R12.7**（只传命令不传状态、回放哈希一致、AI 席位复用既有命令面）、**R13.6**（键盘路径复用 R1.4 过滤）。本轮属**玩法 change**，proposal / design / specs / tasks 一律引用上述 `R-x.y` 编号与 S1–S6，规则与本机导出数据不符时先标 `[待核]` 回到人拍板、不静默改规则。

## What Changes

- **玩法层唯一状态所有者与实体字段分层**：按 Warsmash `CSimulation` / `CUnit` / `CWidget` / `CPlayer` 的组织语义，以 Rust clean-room 重组 `crates/w3-core/` 的唯一状态所有者（权威集合、handle 索引、帧计数、定时器、随机源集中持有）与「widget → unit → player」字段分层；表现层 / 数据注入层 MUST NOT 反写权威状态（ADR 0002 §5 / R1.1 / R3.1）。
- **数据查表组织**：按 `C*Data` 查表分层把构造注入的冻结定义组织为「单位 / 技能 / 物品 / 升级 / 玩家」查表；可移动性仍由**定义层数据**判定、MUST NOT 回退名称白名单或 `f32` / `f64`（R1.2 / R1.4 / R9.1）；`[待核]` 数值不冻结进权威定义。
- **订单 / 行为状态机骨架**：按 `CPlayerUnitOrderExecutor` / `COrder` / `CBehavior` 语义落地「归属校验 → 目标 → 行为 begin/update → 帧计数递增」骨架，MUST 完全落在既有 30 Hz 整数帧与 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序内，MUST NOT 引入 delta / 墙钟 / 渲染帧率 / 浮点权威状态（ADR 0002 / R12.2 / R12.7 / R13.6）。
- **确定性边界**：`fixed.rs` / `frame.rs` / `command.rs` / `state_hash.rs` / `snapshot.rs` 的**契约不动**；任何新增权威状态字段 MUST **同时**进入 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION`（`openspec/config.yaml` 口径当前 12；实测 `crates/w3-core/src/snapshot.rs:159` 为 19，属存量口径差、以实测为准）定义的帧后完整快照与 `first_difference()`，并跑 `cargo test -p w3-core --test determinism`（`CODEBUDDY.md §5` / R12.4）。**golden hash 是否变化据实登记、不得声称不变**。
- **精确复用 `gameplay-systems` 一条 Modified Capability**：以 `## ADDED Requirements` 增补玩法组织 / 确定性边界 / 反向验证要求；既有 requirement 正文与 `#### Scenario:` 一律不改，不新建近重复 / broad catch-all capability。
- **参考对照与缺口登记**：矩阵命中 **T4 主 / T1·T6 边界不变 / T3·T5 交叉 / T2·T7 排除**（`docs/references/UPSTREAM.md`）；`design.md`「## 参考项目对照」逐条列项目 / 路径 / 借鉴 / 不借鉴（含许可证理由）/ 可核验锚；Melee 初始化动作表语义不在 Warsmash 固定提交内、`abilityBehaviors/*.json` 按种族分组不对称、AGPLv3 clean-room 借鉴的模块粒度与衍生作品边界等参考缺口一律 `[待核]` / 回到人拍板，不臆造。
- **范围收口与后续独立 change**：技能数据驱动（`abilityBehaviors/*.json` / `AbilityBuilderParserUtil`）、触发器 / JASS 接缝（`GlobalScope` / `Trigger`）、寻路范围枚举（`CPathfindingProcessor` / `CWorldCollision`）、Melee 动作表、数值表（`CUnitAttack` 的 `float` 字段 / 克制矩阵数值）、中立实体与玩家 / 胜负的完整枚举登记为**后续独立 change / 已知限制**，本 change 不一次吞下（`R5.3` 数值 `[待核]` 不冻结进权威定义）。
- **验证与验收边界**：`cargo test -p w3-core --test determinism` 重跑、新增 / 修改回归的**反向验证（改坏验红）**、全量门禁、真窗口人工清单「待人工 / 不标通过」。
- **不改动清单**（无 **BREAKING** 公开契约）：帧同步 / 网络载荷 / `w3-net` / `w3-relay` / `w3-content` / `w3-app` 冻结注入边界 / 许可证 / `UPSTREAM.md` / CI / 工具脚本 / `.codebuddy/` 一律不动；单一 owner `sim-owner`，本轮 `spec-steward` 只写 `openspec/`；不新增依赖（`Cargo.lock` / `NOTICE.md` 不变）。

## Capabilities

### New Capabilities

（无。玩法层唯一状态所有者 / 查表组织 / 订单·行为骨架属既有 `gameplay-systems` capability 的「玩法闭环在 `w3-core` 内以定点整数与稳定顺序实现、新增权威状态同步进入状态哈希与快照」行为，不新建 broad catch-all 或近重复 capability。）

### Modified Capabilities

- `gameplay-systems`: 精确复用既有路径。其 Purpose 明定「技能与效果由统一结算服务处理（… 收敛到唯一所有者）」「胜负判定与玩家离开、House 销毁、清理由唯一所有者在既定帧阶段按稳定顺序完成」「玩法闭环在 `w3-core` 内以定点整数与稳定顺序实现，新增权威状态同步进入状态哈希与快照，保持 ADR 0002 确定性契约」，是候选中真正描述**玩法组织 / 唯一状态所有者 / 确定性边界**的那条，本 change 正是其组织架构承接项。另四个候选不采用：`deterministic-simulation` 是 ADR 0002 契约本体（本 change 明定 `fixed.rs` / `frame.rs` / `command.rs` / `state_hash.rs` / `snapshot.rs` 契约不改，不往里加 requirement）；`unit-orders` 只管命令执行校验 / 移动积分 / R1 可移动性既有契约（本 change 只搭订单骨架、不改其既有 requirement 正文）；`melee-match` 只管一局会话装配；`runtime-entity-orders` 只管只读视图派生。本 delta 只追加 `## ADDED Requirements`、不改既有 requirement 正文与 `#### Scenario:`。

## Impact

- 路线图阶段：P0–P5（及 P6）全部已实施归档，本轮为 **1.0 迭代玩法层组织架构重写**（ADR 0003 修订后的 1.0 范围 S1–S6 不变），不新开阶段。关联 ADR：0001（零资产 / 许可证与只读参考边界）、0002（确定性契约与唯一状态所有者）、0003（1.0 范围与阶段）、0004（`f64` 冻结坐标输入边界不变）、0005（命令帧 / payload canonical 约束不变）。
- 代码（单一 owner `sim-owner`）：仅 `crates/w3-core/` 内既有玩法模块（`sim_match.rs` / `entity.rs` / `world.rs` / `ability_runtime.rs` / `ability_system.rs` / `command.rs` 之外的玩法模块 / `sim_match_frame.rs` / `sim_match_combat.rs` / `nav.rs` / `faction_mechanics.rs` / `faction_neutral.rs` / `melee_mechanisms.rs` / `creep.rs` / `item_shop.rs` / `static_placement.rs` / `gameplay.rs`）的组织与字段分层；`fixed.rs` / `frame.rs` / `command.rs` / `state_hash.rs` / `snapshot.rs` 契约不动；`w3-net` / `w3-relay` / `w3-content` / `w3-app` / CI / 工具脚本 / `.codebuddy/` 零改动，本轮 `spec-steward` 只写 `openspec/`；不新增依赖。
- 确定性 / 状态所有权：**若**本 change 新增权威状态字段，MUST 同时进入 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的帧后完整快照与 `first_difference()`，并跑 `cargo test -p w3-core --test determinism`；涉及权威状态 / 帧序 / 命令排序 / 哈希 / 快照的新增或修改回归 MUST 证明缺陷态失败、修复态通过（反向验证改坏验红，形态① / ②）；30 Hz 整数帧、`SimFixed` Q47.16（禁 `f32` / `f64` 进权威状态 / 快照 / 哈希）、稳定命令排序、`w3-core` 零上层依赖、表现层不反写模拟一律不变（ADR 0002 §1 / §5）；golden hash 是否变化据实登记、不得声称不变；**不得据本 change 声称跨平台确定性有新验证**（macOS / ARM64 / 其它 rustc 仍待验证）。
- 资产 / 法律边界：零资产入库、零 MPQ 派生 JSON / PNG / GLB / 音效，五个参考项目只读、不复制代码；`WarsmashModEngine` 为 **AGPLv3 仅借鉴设计语义、不得复制任何代码**（`UPSTREAM.md:53,109` / `docs/decisions/0001-license.md:17,59,66-73,94-99`），本 change **不引入 Java / LibGDX 依赖、不改许可证、不触发 ADR 0001「决定引入 AGPLv3 代码」复核点**；用户 2026-12-13 拍板接受的 AGPLv3 衍生作品争议**只放宽到 `docs/porting/**` 短代码片段对照**（不进 `crates/`、不贴可编译完整实现、GPLv3-only 不变）；许可证变更属人工独占（`CODEBUDDY.md §10`）。
- 文档知识库：本 change 触及 `docs/porting/**` 的回写（上游 token **仅 `warsmash`**，由 `port-doc-syncer` 按 `docs/porting/00-索引.md` 九段结构同步 `docs/porting/warsmash/details/03-玩法层组织与算法.md` 之类下一个空号、只增不覆盖；本 change 不动帧同步层、`vera20k` 本主题不作回写 token、不虚构条目）；契约与结论见 `tasks.md` 组 4 与 `decision-memo.md`「## 移植文档同步」；`docs/porting/**` 属 L3 推导层、非权威。
- 规则文档：`decision-memo.md`「## 规则文档同步」给「是否需同步 `docs/references/WC3-MELEE-RULES.md`」的结论（玩法 change 不豁免）；不把「引用 `R-x.y`」冒充「规则已实现」（`CODEBUDDY.md §9` / `openspec/config.yaml:69,75,81`）。
- 规格门：`status: pending` 由人拍板，AI 不 self-approve、不回填指纹；`tools/scripts/verify_all.py::spec_gate_check()` 报红属预期 fail-closed 信号，不绕过。
