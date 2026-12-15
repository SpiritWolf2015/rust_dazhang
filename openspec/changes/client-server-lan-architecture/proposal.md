# Proposal

## Why

用户 2026-12-14 提出「想修改本项目的 lan 联机架构方案改成 Warsmash 的 client-server 架构方案，但是本项目的优点帧同步底层还是不变，还是按照参考 vera20k 项目的定点数、乐观锁式帧同步等等底层机制保持不变」；leader 事实核对后通过 AskUserQuestion 明确拍板「只改服务器角色与生命周期（推荐）」，把 `w3-relay` 由中继升级为 Warsmash 式专用服务器角色，客户端排队语义落在既有 `FrameScheduler` / `apply_frame` / 30 Hz 内，走新 change + 规格门。关联 ADR：0001（资产 / 法律与只读参考边界）、0002（确定性契约与唯一状态所有者）、0003（1.0 范围）、0005（protobuf 载荷与 canonical 约束）。本 change **不是玩法 change**：不引 `docs/references/WC3-MELEE-RULES.md` 的规则编号 `R-x.y` 与 1.0 范围 S1–S6、不改规则文档、不触碰 N1–N6；`WarsmashModEngine`（AGPLv3）仅借鉴语义、禁止复制代码。对确定性契约与资产合规的影响：ADR 0002 / ADR 0005 契约全不动、`W3N1` 25B 头 + protobuf payload（v19）线格式零改动、`PROTOCOL_VERSION` 不 bump、零新增权威状态字段（故无需扩展 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照）、零资产入库、零许可证变更。

## What Changes

- **单一 owner `net-owner`，只改 `crates/w3-net/` / `crates/w3-relay/`**：`FrameScheduler` 在 `crates/w3-net/src/frame.rs:185`、`ClientSession` 在 `crates/w3-net/src/session.rs:45`，客户端侧排队语义由 `w3-net` 承接即可，**不改 `w3-client`**（`crates/w3-client/src/net_driver.rs:57` 的 `NetSessionDriver` 继续 `pop_ready()` → `apply_frame`）、不改 `w3-core` / `w3-app` / `w3-content` / `Cargo.lock` / CI / 工具脚本 / 许可证 / `UPSTREAM.md`；本轮 `spec-steward` 只写 `openspec/`。
- **服务器角色与生命周期**：`w3-relay` 由「中继」明确为 Warsmash 式专用服务器角色 —— 会话令牌式席位授权、`join` / `start` 生命周期（`joinGame` 计数 → `startGame`）、按帧收集各端输入并广播冻结帧批、服务器侧帧节奏计数（`currentTurnTick` 式）、有序 UDP / 缺口重传语义；**必须落在既有 `W3N1` 25B 头 + protobuf payload（v19）与 `MeleeRelay` / `FrameAssembler` / `stabilize` / `broadcast_frame` 帧编排内**，不另立线格式、不引入 Java / LibGDX / Netty。
- **客户端排队语义**：承接 `GameTurnManager` / `QueuedMessage` 的「按帧 / turn 排队、本地追到才放行」语义，但**落在既有 `FrameScheduler` / `pop_ready()` / `apply_frame` / 30 Hz 整数帧内**，不引入 delta / 墙钟 / 渲染帧率 / `Gdx.graphics.getDeltaTime()` / `float` 数值；`crates/w3-net/src/reliable.rs:1-3` 逻辑 tick 驱动重传不变。
- **ADR 0002 / ADR 0005 契约全不动**：`SimFixed` Q47.16、30 Hz 整数帧、`Frame` 整数帧 +1、`RtsMatch::step()` 无 delta、`ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照、`first_difference()`、唯一状态所有者 `RtsMatch`、`w3-core` 零依赖零上层依赖；`lockstep-networking/spec.md` 的「只传输玩家输入命令、MUST NOT 传游戏状态」「各端按相同帧序执行相同命令」「逐帧校验比对」红线不变；AI 各端 `run_ai` 重算、决策不进联机命令帧流不变；零新增权威状态字段、`PROTOCOL_VERSION` 不 bump、golden hash 据实登记（预期不变但不得声称必然不变）、不据本 change 声称跨平台确定性有新验证（macOS / ARM64 / 其它 rustc 仍待验证）。
- **知识库方向翻转的处置**：`docs/porting/comparison/01-联机实现对照.md:23,31` 既有 `[取舍]`「沿用 ADR 0002、**不借鉴**中心服务器 turn 广播」被本轮方向翻转；按 `docs/porting/00-索引.md:66`「只增不覆盖」**只新增「订正」段登记方向变更、不改原结论与旧锚**，由 `port-doc-syncer` 在归档前按 token 完成；本轮 `spec-steward` 只写 `openspec/`、不写 `docs/`，在 `decision-memo.md`「## 移植文档同步」如实登记「尚未同步 + 依据 + 归档前由 `port-doc-syncer` 按 token `warsmash` / `comparison` 回写」。
- **参考对照与缺口**：矩阵命中 **T4 主 / T1·T6 不变 / T3·T5 交叉 / T2·T7 排除**；`docs/porting/warsmash/details/04-联机与帧同步组织.md`（368 行 / 7 张 mermaid）与 `docs/porting/comparison/01-联机实现对照.md`（354 行 / 6 张 mermaid）已落盘逐锚结论，本轮**标明复用、不冒充新产出**；`design.md`「## 参考项目对照」逐条列项目 / 路径 / 借鉴 / 不借鉴（含许可证理由）/ 可核验锚，落参考缺口与 `[待核]` 行号漂移（一律回人拍板、不臆造）。
- **规格门**：`status: pending`，由 `critic` 按清单第 7 / 10 / 12 / 15 项出报告后由人拍板；AI 不 self-approve、不回填 `fingerprint` / `approved_by` / `date`；`spec_gate_check()` 因 `pending` 报红属预期 fail-closed、不绕过、不改门禁。

## Capabilities

### New Capabilities

（无。多端命令帧编排 / 可靠传输 / 逐帧一致性校验 / 断线恢复属既有 `lockstep-networking` capability 已覆盖的行为，不新建近重复或 broad catch-all capability；本 delta 只追加 `## ADDED Requirements`。）

### Modified Capabilities

- `lockstep-networking`: 以 `openspec list --specs` 与 `openspec show lockstep-networking --type spec --json --no-scenarios` 复核后选此为唯一 delta 去向。其 Purpose 明定「多端命令帧编排、可靠传输、逐帧一致性校验与断线恢复的联机契约：只传输玩家输入命令，各端按相同帧序执行相同命令；缺帧、丢包、乱序与断线恢复 MUST NOT 改变模拟确定性」，既有 11 条 requirement 覆盖「只传输入命令 / 可靠 UDP 排序 / 逐帧校验 / 断线恢复 / `W3N1` 帧头 / canonical 约束 / 内核零改动边界 / 网络到达不驱动固定步长 / 席位分配 / 开局帧 0」，正是服务器角色与生命周期、按帧广播、客户端排队语义的同一行为边界。其余候选不采用：`lan-playable-window` / `playable-client` / `melee-playable-closure` 属窗口与客户端集成（本 change 不改 `w3-client`）；`ai-player-lockstep` 只管 AI 各端重算（本 change 不变）；`gameplay-command-wire` / `deterministic-simulation` 属命令与内核确定性（本 change 零改动）。本 delta **只以 `## ADDED Requirements` 增补**，不改既有 requirement 正文与 `#### Scenario:`。

## Impact

- 路线图阶段：**P0–P5（及 P6）全部已实施并归档**（`CODEBUDDY.md §1`），本 change 为 **P0–P5 阶段契约不变下的 LAN 联机服务器角色与生命周期演进**、不新开阶段、不改 1.0 范围（ADR 0003 修订后的范围不变）；关联 ADR 0001 / 0002 / 0003 / 0005。
- 代码（单一 owner `net-owner`）：仅 `crates/w3-net/` / `crates/w3-relay/` 的服务器角色与生命周期、按帧收集广播与客户端排队语义；`w3-client` / `w3-core` / `w3-app` / `w3-content` / `Cargo.lock` / CI / 工具脚本 / `NOTICE.md` / `UPSTREAM.md` / 许可证零改动；本轮 `spec-steward` 只写 `openspec/`，不 archive、不 commit、不 push。
- 确定性 / 状态所有权：零新增权威状态字段，故无需扩展 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的帧后完整快照与 `first_difference()`；ADR 0002 六项契约、`W3N1` 25B 头 + protobuf v19 与 `PROTOCOL_VERSION`、逐帧校验比对、AI 各端 `run_ai` 重算一律不变；`cargo test -p w3-core --test determinism` 作零改动基线、`git diff -- crates/w3-core/` 为空；golden hash 据实登记（预期不变但不得声称必然不变）；**不得据本 change 声称跨平台确定性有新验证**。
- 资产 / 法律边界：零资产入库、零 MPQ 派生数据 / 真实导出 JSON 入库；五个参考项目只读、不复制代码；`WarsmashModEngine` 为 **AGPLv3 仅借鉴设计语义、不得复制代码**（`UPSTREAM.md:53,109` / `ADR 0001:66-73,94-99`），若将来真需引入其代码须按 ADR 0001 复核点重评；不引入 Java / LibGDX / Netty 依赖、不改许可证、`ConcordRTS`（GPL-3.0-only）同族只读不复制不引依赖不作子模块；许可证变更属人工独占（`CODEBUDDY.md §10`），不冒充用户已确认许可证变更或框架迁移。
- 文档契约：`decision-memo.md`「## 规则文档同步」写「不适用 + 依据」（非玩法 change 豁免、`openspec/config.yaml:71` 与 `verify_all.py::rule_doc_sync_check()` 口径）、不冒充规则已实现；「## 移植文档同步」写「触及 + 尚未同步 + 依据 + 归档前 `port-doc-syncer` 按 token `warsmash` / `comparison` 回写订正段」；`tasks.md` 按 `rules.tasks` 声明移植文档契约（文档类别 / front matter 四字段 / 最近 `docs/porting/00-索引.md` 登记位置 / `python tools/scripts/check_porting_docs.py` 验证步骤）；`docs/porting/**` 属 L3 推导层、非权威，本轮 `spec-steward` 不写 `docs/`。
- 规格门：`status: pending`、由人拍板；`tools/scripts/verify_all.py::spec_gate_check()` 因 `pending` 报红属预期 fail-closed 信号，不绕过、不改门禁；`decision-memo.md` 不在四件套指纹集合内。
