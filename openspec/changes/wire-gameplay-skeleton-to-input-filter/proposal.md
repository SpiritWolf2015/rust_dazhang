# Proposal

## Why

`rewrite-gameplay-architecture` 已把 `DefinitionTables::is_movable_def` 的定义层三层判据（中立建筑类别 / 四族角色 `is_building`·`uprootable` / `UnitDef.speed_raw`）落地为 `w3-core` 的 `pub` 骨架 API，但表现层 `crates/w3-client/src/input.rs:48` 的 `derive_movability` 仍只用 `UnitDef.speed_raw` 单判据，形成「表现层判据 vs 内核三层判据」口径双份；用户 2026-12-14 明确判断并经 leader 逐锚核实：**不需要**重组 `RtsMatch` 权威状态集合（那会动 `state_hash.rs` 的 FNV-1a 哈希字段集 / `snapshot.rs` 的 `Snapshot` 顶层字段与 `SNAPSHOT_VERSION`(19) / `first_difference()` / `restore_snapshot()` / golden hash 基线，与「帧同步底层按 `vera20k`、现有帧同步决定不变」相冲；`RtsMatch` 本就是唯一写入者、字段全私有、`BTreeMap` 稳定序，已满足 `CSimulation` 唯一状态所有者语义，重组是纯重分组无功能收益），**只需要**把骨架 API 接进表现层可移动性过滤，且**需要另起 change 走规格门**；leader 上一轮把「后续 change 真重组 `RtsMatch`」列为选项属过度保守且不准确，本轮按用户判断收窄、如实登记该澄清。本轮属**玩法 change**：`docs/references/WC3-MELEE-RULES.md` 的 1.0 范围 S1–S6（S1 局域网联机含 AI、S2 回放、S3 四族、S4 道具、S5 野怪、S6 中立建筑）不变、N1–N6 不纳入；接入 MUST 继续守住 **R1.1 / R1.2 / R1.4 / R9.1 / R13.6**（金矿 / 树木 / 主基地等建筑与资源点 MUST NOT 响应 `Move`，框选含建筑时只给可移动单位生成 `Move`、按稳定 `EntityId` 顺序，键盘 `M` / `A` 路径复用 R1.4 过滤，可移动性由定义层数据判定、不用名称白名单）。关联 ADR：0001（资产 / 许可证与只读参考边界）、0002（确定性契约与唯一状态所有者）、0004（冻结 `f64` 输入边界）、0005（命令帧与 canonical 约束）。`[待核]` 数值（`UnitDef.speed_raw` 等）不得冻结进权威定义、以本机导出 SLK 核对、不臆造。

## What Changes

- **只改 `crates/w3-client/src/input.rs`（`client-owner` 单一 owner）**：让 `derive_movability`（`input.rs:48`）先用 `defs.units().contains_key(&def_id)`（或等价登记判据）判登记，**未登记 `DefId` 在 `input.rs` 内保守置 `false`、不生成 `Move`，仅登记 `DefId` 调用** `w3_core::DefinitionTables::is_movable_def` 的定义层三层判据（`gameplay_architecture.rs:130`），消掉「表现层 `UnitDef.speed_raw` 判据 vs 内核三层判据」的口径双份；`is_movable_def` 的 `None => true`（`gameplay_architecture.rs:143-146`）是内核既有语义、本 change 不修订，表现层以登记判据保守拦截（与既有 `is_some_and` 的 `input.rs:55-58` 语义一致，守住「显式失败不静默降级」`openspec/config.yaml:45` 与 R1.4）；`DefinitionTables` 与 `is_movable_def` 已是 `pub` 且 `crates/w3-core/src/lib.rs:81` 已导出，故**无需改 `w3-core`**。
- **语义不变清单**：`effective_movability`（`input.rs:96`）/ `filter_movable`（`:68`）与消费点 `:966` / `:1073` 语义不变；**必须保住**「不能用 `WorldView.speed` 覆盖装配期已登记项」的 R1.4 反向验证理由（`Builder::spawn` 因 `CommandQueue::submit` 的 `speed>0` 校验把 frame-0 建筑 speed 抬到 `max(1)`，视图 speed 无法区分建筑，覆盖会让 R1 bug 从 frame-0 路径复发）；既有 `crates/w3-client/tests/movability.rs:232-233` 的未登记 `DefId` 保守 `false` 断言不退化。
- **不改动清单**（无 **BREAKING** 公开契约）：不重组 `RtsMatch` 权威集合 / `sim_match.rs` / `state_hash.rs` / `snapshot.rs` / `fixed.rs` / `frame.rs` / `command.rs`；不改 `app.rs` 的 `ClientApp` trait 签名、`client.rs`；不下发 `LayeredView`（要改 trait 范围更大）；不改 `w3-net` / `w3-relay` / `w3-content` / `w3-app` / `Cargo.lock` / CI / 工具脚本 / 许可证 / `UPSTREAM.md`；本轮 `spec-steward` 只写 `openspec/`。
- **确定性 / 资产边界**：ADR 0002 契约不动——表现层只读派生、不反写模拟状态、不进 FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照（实测 `snapshot.rs:159` 为 19；`openspec/config.yaml:13` 口径当前 12，存量口径差不据本 change 订正）/ `first_difference()`；**零新增权威状态字段**（故无需扩展哈希 / 快照）；golden hash 据实登记（预期不变但不得声称必然不变）；不据本 change 声称跨平台确定性有新验证（macOS / ARM64 / 其它 rustc 仍待验证）；零资产入库、零 MPQ 派生 JSON / PNG / GLB / 音效，五个参考项目只读不复制代码。
- **参考对照与缺口**：矩阵命中 **T4 主 / T1·T6 边界不变 / T3·T5 交叉 / T2·T7 排除**；矩阵边界与许可证结论**复用** `openspec/changes/rewrite-gameplay-architecture/design.md:72-94`（标明复用、不冒充本轮新产出），Warsmash 锚为本轮实际打开核验；`design.md`「## 参考项目对照」逐条列项目 / 路径 / 借鉴 / 不借鉴（含许可证理由）/ 可核验锚，并落 3 条参考缺口与四方 HEAD 口径差 `[待核]`，一律回人拍板、不臆造。
- **验证与验收边界**：新增 CPU 回归（含未登记 `DefId` 保守 `false`、既有 `movability.rs:232-233` 断言不退化）+ **反向验证（改坏验红）**四类缺陷态（退化为名称白名单 / 用 `WorldView.speed` 覆盖装配期已登记项 / 绕过 `DefinitionTables` / 未登记 `DefId` 被放行）真经生产路径注入、元断言防恒真；`cargo test -p w3-core --test determinism` 作零改动基线；真窗口人工清单「待人工 / 不标通过」。
- **规格门**：另起 change 走规格门、`status: pending` 由人拍板，AI 不 self-approve、不回填指纹 / `approved_by` / `date`；`spec_gate_check()` 报红属预期 fail-closed、不绕过。

## Capabilities

### New Capabilities

（无。表现层可移动性过滤 / 输入翻译 / R1 分类属既有 capability 已覆盖的行为，不新建近重复或 broad catch-all capability；本 delta 只追加 `## ADDED Requirements`。）

### Modified Capabilities

- `rts-command-hud`: 精确复用既有路径。其 Purpose 明定「命令卡、选择面板、小地图、可见的生产队列与**编队/群体输入**」，且既有 requirement「编队与群体命令」（输入层 SHALL 支持群体命令、选中集合为表现层状态）、「经典键位与命令卡 12 格」引用 `R1.2` / `R13.6`、`#### Scenario: 可移动性过滤在 FNV 路径生效`（R1.4 / R13.6）与「HUD 只读派生与不改确定性」（ADR 0002）覆盖本 change 的**可移动性过滤 / 输入翻译 / R1 分类与只读派生边界**，是优先选择的那条。其余候选不采用：`runtime-entity-orders` 只管运行时动态实体分层只读派生（本 change 不改 `effective_movability` 语义）；`command-hotkeys` 只管键位映射与键盘路径复用（本 change 不改键位映射）；`unit-orders` 只管命令执行校验 / 移动积分与「群体移动只作用于可移动单位」既有契约（本 change 不改既有 requirement 正文）；`playable-client` / `gameplay-command-wire` / `deterministic-simulation` 与本 change 的判据接入不构成同一行为边界。本 delta **只以 `## ADDED Requirements` 增补**，不改既有 requirement 正文与 `#### Scenario:`。

## Impact

- 路线图阶段：**P0–P5（及 P6）全部已实施归档**，本轮为 **1.0 迭代骨架 API 接入**（ADR 0003 修订后的 1.0 范围 S1–S6 不变），不新开阶段。关联 ADR：0001 / 0002 / 0003 / 0004 / 0005；`WC3-MELEE-RULES.md` 的 R1.1 / R1.2 / R1.4 / R9.1 / R13.6 为玩法依据，规则与本机导出数据不符时先标 `[待核]` 回人拍板、不静默改规则（§14）。
- 代码（单一 owner `client-owner`）：仅 `crates/w3-client/src/input.rs` 的 `derive_movability` 判据来源与对应回归 / 反向验证；`w3-core` 零改动；`app.rs` 的 `ClientApp` trait 签名、`client.rs`、`w3-net` / `w3-relay` / `w3-content` / `w3-app` / CI / 工具脚本 / `Cargo.lock` / `NOTICE.md` / `UPSTREAM.md` 零改动；本轮 `spec-steward` 只写 `openspec/`，不 archive、不 commit。
- 确定性 / 状态所有权：零新增权威状态字段，故无需扩展 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的帧后完整快照与 `first_difference()`；30 Hz 整数帧、`SimFixed` Q47.16、稳定命令排序、`w3-core` 零上层依赖、表现层不反写模拟一律不变（ADR 0002 §1 / §5）；涉及 `w3-core` 权威状态 / 帧序 / 命令排序 / 哈希 / 快照的改动为零，故 `cargo test -p w3-core --test determinism` 作零改动基线、反向验证落在表现层判据的四类缺陷态（含未登记 `DefId` 被放行）；golden hash 据实登记、不得声称不变；**不得据本 change 声称跨平台确定性有新验证**。
- 资产 / 法律边界：零资产入库、零 MPQ 派生数据 / 真实导出 JSON 入库；五个参考项目只读、不复制代码；`WarsmashModEngine` 为 **AGPLv3 仅借鉴设计语义、不得复制代码**（`UPSTREAM.md:53,109` / `ADR 0001`），不引入 Java / LibGDX 依赖、不改许可证、不触发 ADR 0001「决定引入 AGPLv3 代码」复核点；`ConcordRTS` GPL-3.0-only 同族只读不复制不引依赖不作子模块；许可证变更属人工独占（`CODEBUDDY.md §10`）。
- 文档契约：`decision-memo.md`「## 规则文档同步」给真实结论（玩法 change 不豁免、需同步则如实登记尚未执行）、「## 移植文档同步」按 `rules.tasks` 契约写「未触及 + 依据」并声明归档前由 `port-doc-syncer` 按 token `warsmash` 回写的条件；`docs/porting/**` 属 L3 推导层、非权威；本轮 `spec-steward` 不写 `docs/`。
- 规格门：`status: pending`、由 `critic` 按清单第 7 / 10 / 12 / 13 项出报告后由人拍板；`tools/scripts/verify_all.py::spec_gate_check()` 因 `pending` 报红属预期 fail-closed 信号，不绕过、不改门禁。
