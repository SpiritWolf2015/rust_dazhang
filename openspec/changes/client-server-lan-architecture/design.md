# Design

## Context

动机见 `proposal.md`「## Why」，行为契约见 `specs/lockstep-networking/spec.md` 的 `## ADDED Requirements`，此处只记当前状态与约束。用户 2026-12-14 通过 AskUserQuestion 明确拍板「只改服务器角色与生命周期（推荐）」：帧同步底层按 `vera20k` 的定点数、乐观锁式帧同步保持不变，只把 LAN 联机的服务器角色与生命周期改成 Warsmash 式 client-server 形态，走新 change + 规格门。

当前状态（leader 与两份只读报告逐锚核实）：

- **Warsmash 服务器不跑模拟**：`WarsmashModEngine/shared/src/com/etheller/warsmash/networking/WarsmashServer.java:22,29,31`（类 / `sessionTokenToPermittedSlot` / `turnActions`）、`:65-77`（`startGame` / `startTurn` 播 `finishedTurn` + `currentTurnTick++`）、`:79-103`（`getPlayerIndex` / `joinGame` 计数）、`:105-181`（`issue*Order` 攒单）、`:184-208`（全端齐 → `run()` → `startTurn`）；服务器侧 `networking/` 包 Grep `CSimulation` **无匹配**（`CSimulation` 在 `core/.../viewer5/handlers/w3x/simulation/`）。客户端侧 `WarsmashClient.java:25,122-138`、`QueuedMessage.java:19-20`、`GameTurnManager.java:15,17`、`codec/OrderedGameDatagramHandler.java:21-24`、`ui/MenuUIGameTurnManager.java:116`、`util/WarsmashConstants.java:17`。**故「client-server 形态」与「各端乐观帧同步」不冲突**。以上 Warsmash 锚一律 `[待核]`（本地 HEAD 实测、固定提交行号未复核），见「## 参考项目对照」。
- **本项目 relay 已在做服务器侧帧编排**：`crates/w3-relay/src/melee.rs:89-90`（`stabilize`）、`:113`（`current_frame`）、`:411-425`（帧窗口）、`:533-550`（`broadcast_frame` / `close_runtime_frame`）；`crates/w3-net/src/frame.rs:185,321`（`FrameScheduler` / `FrameAssembler` 在 `w3-net`），故**客户端侧排队语义只需 `w3-net` 承接，不必改 `w3-client`**（`crates/w3-client/src/net_driver.rs:57` 的 `NetSessionDriver` 继续 `pop_ready()` → `apply_frame`）。
- **vera20k 上游支持「服务器只排序、各端保有模拟权威」**：`vera20k/docs/en/Networking.md:18`「the relay orders modern online commands while **clients retain simulation authority**」（固定提交 `docs/Networking.md:15`）；`src/net/mod.rs:8-12` 四前提、`:14-17` 依赖纪律；`src/net/command_exchange.rs:405-425` `frame_wait()` 只按「缺命令 / 帧信用」两门、**无服务器裁决**；`services/relay-protocol/src/lib.rs:5-6`「fixed-clock opaque command ordering **This transport owns no simulation state**」；`src/net/lockstep.rs:182-235` `NetworkSendPolicy` 预打 `current_frame + max_ahead`（`[取舍]` 不借 `MaxAhead` 可变帧率）。
- **复用声明**：`docs/porting/warsmash/details/04-联机与帧同步组织.md`（368 行 / 7 张 mermaid）与 `docs/porting/comparison/01-联机实现对照.md`（354 行 / 6 张 mermaid）已落盘逐锚结论，本轮**标明复用、不冒充新产出**。

架构原则基线（`openspec/config.yaml` context）：SRP / OCP / LSP / DIP / ISP / LoD / CARP 按 Rust 语境判定，正确性 / 确定性优先；硬红线为确定性契约（ADR 0002）、唯一状态所有者、`w3-core` 不反向依赖上层与冻结输入边界、显式失败不静默降级、只读参考不复制代码、rustfmt / 跨平台脚本 / 中文提交信息。本 change **非玩法 change**，不引 `WC3-MELEE-RULES.md` 的规则编号与 1.0 范围编号，故无 `[已核]` / `[待核]` / `[取舍]` 玩法数值需要核实或冻结；`[待核]` 仅用于上游锚行号漂移与多 HEAD 口径差。

## Goals / Non-Goals

**Goals:**

- 把 `w3-relay` 明确为 Warsmash 式专用服务器角色：会话令牌式席位授权、`join` / `start` 生命周期、按帧收集各端输入并广播冻结帧批、服务器侧帧节奏计数、有序 UDP / 缺口重传语义。
- 让 `w3-net` 承接 `GameTurnManager` / `QueuedMessage` 的按帧排队语义，落在既有 `FrameScheduler` / `pop_ready()` / `apply_frame` / 30 Hz 整数帧内。
- 全部落在既有 `W3N1` 25B 头 + protobuf payload（v19）与 `MeleeRelay` / `FrameAssembler` / `stabilize` / `broadcast_frame` 编排内，不另立线格式。
- 以 `## ADDED Requirements` 精确增补 `lockstep-networking`，不改既有 requirement 正文与 `#### Scenario:`。

**Non-Goals:**

- 不动 `w3-core` / ADR 0002 / ADR 0005 / `W3N1` / `PROTOCOL_VERSION` / 只传输入命令 / 逐帧哈希 / 快照 / AI 重算；不动 `w3-client` / `w3-app` / `w3-content` / `Cargo.lock` / CI / 工具脚本 / 许可证 / `UPSTREAM.md`。
- 不引 Java / LibGDX / Netty、不复制 AGPLv3 代码、不做框架迁移、不改许可证；不引 delta / 墙钟 / 渲染帧率 / `float` 数值。
- 不改 `docs/references/WC3-MELEE-RULES.md`、不引玩法规则编号、不触碰范围编号；不新建近重复 / broad catch-all capability。
- 不由本轮 `spec-steward` 写 `docs/porting/**`，不改写既有 `[取舍]` 结论与旧锚；不回填规格门批准、不 self-approve、不 archive / commit / push。
- 不据本 change 声称跨平台确定性有新验证（macOS / ARM64 / 其它 rustc 仍待验证）。

## Decisions

### D1 服务器角色与生命周期：专用服务器只授权 / 攒单 / 广播，不跑模拟

**决定**：`w3-relay` 由「中继」明确为 Warsmash 式专用服务器角色，照 `sessionTokenToPermittedSlot` / `joinGame` 计数 → `startGame` / `issue*Order` 攒 `turnActions` / 全端齐 `startTurn` 的**语义**，由 `MeleeRelay` 提供会话令牌式席位授权、`join` / `start` 生命周期、`currentTurnTick` 式服务器侧帧节奏计数、有序 UDP / 缺口重传；服务器 MUST NOT 跑模拟、MUST NOT 传游戏状态、MUST NOT 成为第二状态所有者。令牌 / 席位 / 节奏计数是会话元数据，MUST NOT 进入模拟权威状态。

**Alternatives considered**：

1. **服务器跑权威模拟 / 废除乐观帧同步** → 被否（被否方向台账 R1）：与 `vera20k`「clients retain simulation authority」、`services/relay-protocol/src/lib.rs:5-6`「owns no simulation state」、Warsmash 服务器侧 `networking/` 无 `CSimulation`、ADR 0002 唯一状态所有者 / 逐帧校验比对 / AI 各端 `run_ai` 重算全部相冲，且用户拍板明定帧同步底层不变。
2. **继续纯 relay 中继形态** → 被否（R4）：用户 2026-12-14 明确拍板「只改服务器角色与生命周期（推荐）」，且 `docs/porting/comparison/01-联机实现对照.md:23,31` 既有 `[取舍]` 方向由本轮翻转（只增「订正」段、不改原结论）。
3. **只在文档里改称谓、不动 `w3-relay` 生命周期** → 被否：不产生可验收行为，与 `specs` 的 `#### Scenario:` 不对应。

**ADR 0002 关联与跨平台确定性影响**：服务器侧只做输入排序与广播，冻结输入 / 稳定命令排序 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()` 一律不变；零新增权威状态字段，故无需扩展哈希与快照。服务器节奏计数不是模拟时钟，不改变 30 Hz 整数帧与 `step()` 次数；本 change **不声称跨平台确定性有新验证**，既有 Windows / Debian 12 x86_64 逐字节比对结论不据此扩展，macOS / ARM64 / 其它 rustc 仍待验证。

**架构原则 / 分层依赖影响**：SRP（服务器只编排、模拟留在各端）、DIP（`w3-core` 零上层依赖不被反向打破）、显式失败不静默降级（未授权 / 重复 / 满员英文结构化拒绝）；`net-owner` 单一 owner 守 `crates/w3-net/` / `crates/w3-relay/`。

### D2 按帧收集广播落在既有帧编排与 `W3N1` 线格式内

**决定**：按帧收集、收齐或截止后 `stabilize` 封存、`broadcast_frame` 广播冻结帧批，落在 `crates/w3-relay/src/melee.rs:89-90,113,411-425,533-550` 与 `crates/w3-net/src/frame.rs:321` 的既有编排内；线格式仍为 `W3N1` 25B 显式小端头 + protobuf payload（v19），`PROTOCOL_VERSION` 不 bump，帧批仍只含输入命令 / 握手恢复控制 / 校验值。

**Alternatives considered**：

1. **连 `W3N1` 线格式一起改**（借 Warsmash 8B 有序头 + 4B length + protobuf v1，或借 `vera20k` envelope v3 / `VCM` / 98B ticket） → 被否（R2）：ADR 0005 canonical 约束、`UPSTREAM.md:111`「不照搬其线格式」、`PROTOCOL_VERSION` / `SNAPSHOT_VERSION` / `SIM_VERSION` / `REPLAY_VERSION` 联动与旧版双向可诊断拒绝全部要动，且与用户「帧同步底层不变」相冲。
2. **另立会话控制线格式 / 分片重组协议** → 被否：`lockstep-networking/spec.md` 既有 `MAX_OPENING_PAYLOAD` 单包预算与「不追加分片协议」红线不变。
3. **在服务器侧另建第二套帧装配** → 被否：与 `FrameAssembler` / `stabilize` 既有编排构成双份口径（SRP / 口径双份风险）。

**ADR 0002 关联与跨平台确定性影响**：稳定排序 `ExecuteFrame → PlayerId → Sequence → Arrival`、canonical protobuf（禁 `map` / `float` / `double`、字段号只追加）与逐帧校验比对不变；服务器广播内容不因到达顺序变化，故 Windows / Linux 已验证的编码逐字节一致性不受影响，不声称新平台验证。

**架构原则 / 分层依赖影响**：OCP（在既有编排接缝上扩展角色，不改线格式）、CARP（复用 `FrameAssembler` / `broadcast_frame` 组合）、冻结输入边界不变。

### D3 客户端排队语义由 `w3-net` 的既有整数帧接缝承接

**决定**：`GameTurnManager` / `QueuedMessage` 的「按帧 / turn 排队、本地追到才放行」语义由 `crates/w3-net/src/frame.rs:185` 的 `FrameScheduler` + `pop_ready()` 与 `crates/w3-net/src/session.rs:45` 的 `ClientSession` 承接，`NetSessionDriver`（`crates/w3-client/src/net_driver.rs:57`）继续 `pop_ready()` → `apply_frame`；`crates/w3-net/src/reliable.rs:1-3` 逻辑 tick 驱动重传不变。

**Alternatives considered**：

1. **引入 Warsmash `float` + `1/20f` delta / `Gdx.graphics.getDeltaTime()` / 渲染帧率驱动排队** → 被否（R3）：与 `SimFixed` Q47.16、30 Hz 整数帧、`RtsMatch::step()` 无 delta、ADR 0005 禁 `float` / `double` 直接相冲。
2. **改 `w3-client` 另建 `GameTurnManager` 式队列** → 被否：`FrameScheduler` 已在 `w3-net`，越界且引入第二 owner、会造成呈现层反写模拟状态风险。
3. **借 `vera20k` `MaxAhead` 可变帧率 / 墙钟桶重传 / 15 帧采样** → 被否：`[取舍]`，`Network timing MUST NOT drive the fixed timestep` 既有 requirement 不变。

**ADR 0002 关联与跨平台确定性影响**：`apply_frame` 仍是唯一推进接缝、每帧恰好一次 `step()`、成功提交游标只按 `apply_frame` 成功推进；排队不读墙钟，故不改变各端同帧同命令同序的前提，不产生新的平台差异面，也不声称新平台验证。

**架构原则 / 分层依赖影响**：LSP / ISP（`ClientSession` 只编排输入与校验值、不持有模拟）、LoD（表现层不越过会话直接碰帧编排）、唯一状态所有者 `RtsMatch` 不变。

### D4 确定性契约与线格式零改动、零新增权威状态

**决定**：ADR 0002 六项契约、唯一状态所有者、`w3-core` 零依赖零上层依赖、由 `SNAPSHOT_VERSION` 定义的快照、`first_difference()`、逐帧校验比对、AI 各端 `run_ai` 重算、ADR 0005 / `W3N1` / `PROTOCOL_VERSION` 全不动；零新增权威状态字段（故无需扩展状态哈希与快照），`cargo test -p w3-core --test determinism` 作零改动基线、`git diff -- crates/w3-core/` 为空，golden hash 据实登记（预期不变但不得声称必然不变）。

**Alternatives considered**：

1. **为服务器节奏计数 / 令牌新增权威状态字段** → 被否：会话元数据进权威状态会改 FNV-1a 字段集与快照、触发 `SNAPSHOT_VERSION` 与 golden hash 联动，属改 ADR 0002。
2. **bump `PROTOCOL_VERSION` 承载角色语义** → 被否：不改 schema、不另立线格式，bump 会连带旧版双向拒绝语义与既有版本联动断言。
3. **据 golden hash 预期不变声称跨平台确定性新验证** → 被否（R5）：golden hash 只作据实登记，macOS / ARM64 / 其它 rustc 仍待验证。

**ADR 0002 关联与跨平台确定性影响**：本决策就是 ADR 0002 契约不动的机械表达；跨平台确定性结论维持 ADR 0002 复核记录既有范围，不新增验证平台或 rustc 版本。

**架构原则 / 分层依赖影响**：唯一状态所有者、`w3-core` 零上层依赖、冻结输入边界三条硬红线不动。

### D5 单一 owner 与可写范围

**决定**：`net-owner` 独占 `crates/w3-net/` / `crates/w3-relay/`；本轮 `spec-steward` 只写 `openspec/`，不写 `crates/` / `docs/` / `tools/` / `.github/` / `CODEBUDDY.md`，不 archive / commit / push。

**Alternatives considered**：

1. **由 `client-owner` 同时改 `w3-client` 的排队语义** → 被否：D3 已确认 `FrameScheduler` 在 `w3-net`，会引入第二 owner（违反「一个 change 一个 owner」）。
2. **由 `sim-owner` 顺带核对 `w3-core`** → 被否：`w3-core` 零改动基线由 `git diff -- crates/w3-core/` 为空与 `determinism` 重跑证明，无需第二 owner。
3. **本轮 `spec-steward` 顺带写 `docs/porting/**` 订正段** → 被否：越界且会与 `port-doc-syncer` 职责冲突，按 `rules.tasks` 由其在归档前按 token 完成。

**ADR 0002 关联与跨平台确定性影响**：owner 边界不产生任何权威状态 / 帧序 / 哈希 / 快照改动，对跨平台确定性零影响。

**架构原则 / 分层依赖影响**：SRP（一个 change 一个 owner）、`CODEBUDDY.md §9` 所有权矩阵、规格锁定与重审（四件套任一改动 MUST 同步回查其余三份并重走规格门）。

### D6 知识库方向翻转只增「订正」段

**决定**：`docs/porting/comparison/01-联机实现对照.md:23,31` 既有 `[取舍]`「沿用 ADR 0002、**不借鉴**中心服务器 turn 广播」被本轮方向翻转；按 `docs/porting/00-索引.md:66`「只增不覆盖」**只新增「订正」段登记方向变更、不改原结论与旧锚、不重编号**，由 `port-doc-syncer` 在 tasks 全部勾选后、归档前按 token `warsmash` / `comparison` 完成；本轮 `spec-steward` 只写 `openspec/`，在 `decision-memo.md`「## 移植文档同步」如实登记「尚未同步 + 依据」。

**Alternatives considered**：

1. **直接改写既有 `[取舍]` 行与旧锚** → 被否：违反「只增不覆盖」「不重编号」与推导层不覆盖权威层的边界。
2. **本轮成文期直接回写 `docs/porting/**`** → 被否：越界（D5）、且会冒充已完成同步。
3. **把方向翻转当作「参考缺口已解决」** → 被否：`[取舍]` 翻转订正本身是参考对照报告登记的缺口之一，归档前由 `port-doc-syncer` 落盘、不臆造为上游结论。

**ADR 0002 关联与跨平台确定性影响**：纯 L3 推导层文档契约动作，对 ADR 0002 与跨平台确定性零影响；`docs/porting/**` 不覆盖 `CODEBUDDY.md` / ADR / 主 `openspec/specs/`。

**架构原则 / 分层依赖影响**：文档知识库信息架构（`openspec/config.yaml:50-63`）、token → 目录映射、`rules.tasks` 移植文档契约。

## 参考项目对照

> 前置只读报告（本轮，对话内产出）：`reference-researcher`「参考对照报告」与 `vera20k-archaeologist`「帧同步底层不变边界报告」，写本 `design.md` 之前完成；矩阵边界与许可证结论**复用** `docs/porting/warsmash/details/04-联机与帧同步组织.md`（368 行 / 7 张 mermaid）与 `docs/porting/comparison/01-联机实现对照.md`（354 行 / 6 张 mermaid）已落盘的逐锚结论，**标明复用、不冒充本轮新产出**。凡 Warsmash 锚行号 / 路径一律 `[待核]`「本地 HEAD 实测、固定提交行号未复核」；参考项目只读、不复制代码（ADR 0001）。矩阵命中 **T4 主 / T1·T6 不变 / T3·T5 交叉 / T2·T7 排除**。

| # | 项目（矩阵） | 路径（可核验锚） | 借鉴 | 不借鉴（含许可证理由） |
|---|---|---|---|---|
| 1 | **`WarsmashModEngine`（T4 主，`UPSTREAM.md:53,109`）** | `[待核]` `shared/src/com/etheller/warsmash/networking/WarsmashServer.java:22,29,31,65-77,79-103,105-181,184-208`；`WarsmashClient.java:25,122-138`、`QueuedMessage.java:19-20`、`GameTurnManager.java:15,17`、`codec/OrderedGameDatagramHandler.java:21-24`、`ui/MenuUIGameTurnManager.java:116`、`util/WarsmashConstants.java:17`；服务器侧 `networking/` 包 Grep `CSimulation` 无匹配 | 服务器角色与生命周期**语义**：`sessionToken` 授权席位、`joinGame` 计数 → `startGame`、`issue*Order` 攒 `turnActions`、全端齐 `startTurn` 广播 `finishedTurn` + `currentTurnTick++`；客户端按帧 / turn 排队、有序数据报语义 | **AGPLv3 仅借鉴设计语义、禁止复制代码**（`openspec/config.yaml` 的 `rules.design` 硬要求 / `ADR 0001:66-73,94-99`）；不引入 Java / LibGDX / Netty 依赖、不做框架迁移；不借 `float` + `1/20f` delta / `Gdx.graphics.getDeltaTime()`（`WarsmashConstants.java:17`）、不借 8B 有序头 + 4B length + protobuf v1 线格式；若将来真需引入其代码须按 ADR 0001 复核点重评。不冒充用户已确认许可证变更 |
| 2 | **`vera20k`（T1 主命中 / T6，`UPSTREAM.md:50,106,112,22`，**本轮不变更**）** | `[待核]` `docs/en/Networking.md:18`（固定提交 `docs/Networking.md:15`）、`src/net/mod.rs:8-12,14-17`、`src/net/command_exchange.rs:405-425`、`services/relay-protocol/src/lib.rs:5-6`、`src/net/lockstep.rs:182-235`；实测 HEAD `a24ce6dde`（2026-12-13 PR #6239），固定提交 `305ea3a75`（`UPSTREAM.md:11`）行号未复核 | 「the relay orders modern online commands while **clients retain simulation authority**」与「This transport owns no simulation state」作为**服务器只排序、各端保有模拟权威**的边界证据；四前提（同模拟代码 / 定点 / 只传输入命令非状态 / 同 tick 同命令同序）与依赖纪律不变 | **不变更 ADR 0002 / ADR 0005**；`[取舍]` 不借 envelope v3 / `VCM` / 98B ticket 线格式、墙钟桶重传、15 帧采样、`MaxAhead` 可变帧率；不照搬线格式（`UPSTREAM.md:111`）；GPLv3 + Section 7 附加条款只有真复制代码时才进入（ADR 0001），本轮不复制、不作上游结论外推 |
| 3 | **`godot_warcraft3`（T3 / T5 交叉，`UPSTREAM.md:108,110`）** | `docs/porting/comparison/01-联机实现对照.md:23,31`（既有 `[取舍]` 翻转对象）、`docs/porting/00-索引.md:66`（只增不覆盖） | 仅作横向对照口径与知识库写作约定参照，本主题无直接命中 | **MIT 单向兼容仍只读、资产不入库**（ADR 0001）、不复制 GDScript / Godot 宿主；不把其资产 / 数据格式结论冒充本 change 的联机事实来源 |
| 4 | **`rts_kernel_cs`（T2 排除，`UPSTREAM.md:107,52`）** | `ADR 0002:15,18,78`（`double` 路线与「不承诺跨平台确定性」不采用） | 无（排除项） | **`double` 数值路线排除**：与 `SimFixed` Q47.16 / 30 Hz 整数帧 / ADR 0002 相冲；MIT 只读、C# 实现不复制；不据其声称跨平台确定性 |
| 5 | **`ConcordRTS`（T7 排除，`UPSTREAM.md:33,112,114`）** | `UPSTREAM.md` 矩阵 T7 条目与「2026-11-22 准入复核」小节 | 无（排除项） | **T3 / T4 / T5 MUST NOT 参考**；RA2/YR 专属格式（SHP / VXL / TMP / MIX / INI）、规则 / 数值 / 玩法绝不作 WC3 事实来源；`README.md` 自述「开发验收完成 N 项」「逐字节一致」不作已验证事实、不得据其声称跨平台确定性已达成；GPL-3.0-only 同族只读、不复制代码、不引依赖、不作子模块 |

**复用声明与上游口径**：`docs/porting/warsmash/details/04-联机与帧同步组织.md` 与 `docs/porting/comparison/01-联机实现对照.md` 已落盘逐锚结论，本轮**标明复用、不冒充新产出**；`docs/porting/comparison/01-联机实现对照.md:23,31` 的 `[取舍]`「沿用 ADR 0002、不借鉴中心服务器 turn 广播」被本轮方向翻转，按 D6 只增「订正」段处置、归档前由 `port-doc-syncer` 按 token 回写。

**`[待核]` 行号漂移与多 HEAD 口径差（一律回人拍板、不臆造）**：`reference-researcher` 实测 Warsmash 当前 HEAD 下 `:60-63` 为 `getCurrentTurnTick` / `close`、`startGame` / `startTurn` 实为 `:65-70,72-77`、`WarsmashClient.java:24` 实为 `:25`；本 `design.md` 一律标 `[待核]`，**不得写「已核」**；多 HEAD 口径差（`1452b9f4` / 194、`53038a9f` / 197、`d5798320` / 198、`686554b6`）**不写死任一为已核**，换提交 / 升级时 MUST 回查全部锚。`vera20k` 实测 HEAD `a24ce6dde`（2026-12-13 PR #6239）与固定提交 `305ea3a75`（`UPSTREAM.md:11`）行号未复核 `[待核]`。

**参考缺口（按 `UPSTREAM.md:122` 与 `rules.design` 如实登记，回到用户拍板、不臆造）**：

1. Warsmash 是否**完全**不跑模拟（现有证据仅覆盖 `networking/` 包 Grep `CSimulation` 无匹配）；
2. `sessionToken` 与 `net.warsmash.uberserver.*` 大厅边界；
3. `turnActions` 与 `FrameScheduler` 是否一一映射；
4. `[取舍]` 翻转订正（知识库方向变更的落盘口径）；
5. 行号漂移与多 HEAD 口径差；
6. **上游 `vera20k` 无「专用 client-server 服务器生命周期组织」答案**（其 relay 只排序、不跑模拟），该形态由用户 2026-12-14 拍板、**不作上游结论**，见 `vera20k-archaeologist` 报告硬边界；不把参考项目没有答案的方向臆造为上游事实。

## Risks / Trade-offs

- [Risk] 服务器角色升级被误实现为「服务器跑权威模拟」→ Mitigation：D1 / D4 硬边界 + `specs` 的按帧收集广播 Scenario + 组 3「服务器下发状态」缺陷态改坏验红 + `git diff -- crates/w3-core/` 为空。
- [Risk] 客户端排队引入墙钟 / delta / `float` 驱动 → Mitigation：D3 + 组 3「`FrameScheduler` 引入 delta / 墙钟」缺陷态注入与元断言防恒真 + `cargo test -p w3-core --test determinism` 零改动基线。
- [Risk] 命令排序被服务器到达顺序覆盖、或 `W3N1` 头被改写 → Mitigation：D2 / D4 + 组 3 两类缺陷态真经生产路径注入验红、旧 / 新版本双向可诊断拒绝不退化。
- [Risk] AGPLv3 代码 / Java / LibGDX / Netty 被带进仓库或据本轮冒充许可证变更 → Mitigation：「## 参考项目对照」不借鉴项 + `critic` 清单第 12 项 + `Cargo.lock` 零改动 + 不引依赖、不触发 ADR 0001 复核点。
- [Risk] Warsmash 锚行号漂移 / 多 HEAD 口径差被写死为「已核」→ Mitigation：全文 `[待核]`、缺口回人拍板、换提交 MUST 回查全部锚。
- [Risk] 知识库 `[取舍]` 方向翻转被静默改写旧结论 → Mitigation：D6 只增「订正」段、`port-doc-syncer` 归档前按 token 回写、本轮 `spec-steward` 不写 `docs/`。
- [Risk] `status: pending` 时 `spec_gate_check()` 报红被当成可绕过失败 → Mitigation：预期 fail-closed、如实标注、不改门禁、不 self-approve。

## Migration Plan

1. **规格门**：`critic` 按清单第 7 / 10 / 12 / 15 项出报告，由人拍板；`status: pending` 期间不进入实现。
2. **实现**（`net-owner` 单一 owner）：组 1 服务器角色与生命周期 → 组 2 参考缺口与文档契约核对 → 组 3 回归 / 反向验证 / 确定性门禁，全部落在 `crates/w3-net/` / `crates/w3-relay/`。
3. **文档同步 / 门 / 提交**：组 4 由 `port-doc-syncer` 归档前按 token `warsmash` / `comparison` 新增「订正」段（只增不覆盖、不重编号），`critic` 代码门（全清单）后本地中文提交（Conventional Commits 英文 type 前缀）；人工 push 后 CI 双平台跑 `python tools/scripts/verify_all.py`。
4. **回滚策略**：无数据迁移、无线格式变更、无版本号 bump；回滚即回退 `w3-net` / `w3-relay` 的实现改动，既有 `MeleeRelay` / `FrameScheduler` 编排与 `W3N1` 契约可直接恢复，无需迁移权威状态 / 快照 / 回放文件。
5. **人工验收与归档**：组 5 真窗口人工清单「待人工 / 不标通过」，未逐项验收前不归档；归档时如实登记主 `openspec/specs/` 是否变化。

## Open Questions

- Warsmash 是否完全不跑模拟、`sessionToken` 与大厅边界、`turnActions` 与 `FrameScheduler` 一一映射、行号漂移与多 HEAD 口径差：一律 `[待核]` / 参考缺口，按 `UPSTREAM.md:122` 回到人拍板，不臆造（见「## 参考项目对照」）。
- golden hash 是否变化：据实登记、**不预设结论**；预期不变但不得声称必然不变。若结论改变四件套任一 artifact，MUST 按 `CODEBUDDY.md §8` 同步回查其余三份、重算指纹并重走规格门。
- `docs/porting/comparison/01-联机实现对照.md` 的「订正」段落点、front matter 与最近 `docs/porting/00-索引.md` 登记位置：由 `port-doc-syncer` 按 `rules.tasks` 移植文档契约在归档前落盘，本轮不冒充已同步。
- 真窗口人工验收与 CI 双平台门禁裁决：待人工，本机门禁 / CPU 回归不冒充已通过。
