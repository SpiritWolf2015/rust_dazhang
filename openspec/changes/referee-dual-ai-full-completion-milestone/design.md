## 决策

### D1 本 change 定位为伞 change（总纲），不自行实现功能

用户 2027-01-01 明确要求「按上一轮的方式新建总 change 开始实现，不要停，直到做完为止」，沿用 `ai-computer-full-completion-milestone` 的方法。故总纲只定义剩余工作分解、子 change 序列、验收与归档条件；具体实现由子 change 承担。业务规则 `R12.7`，1.0 范围 `S1`，核实状态 `[取舍]`（本项目流程决策）。

- **ADR 0002 影响**：总纲不写 Rust、不新增权威状态字段、不进哈希 / 快照；跨平台确定性不受影响。
- **备选**：① 把全部形态塞进一个实施型 change → 否，代码预算 / 规格锁定 / 逐批验收不允许且用户明确要总 change 序列；② 只写一条回归就 Complete → 否，用户此前已明确纠正过该定位；③ 提前归档 → 否，与「直到做完为止」不符。
- **架构原则**：单一职责（总纲只编排）、CARP、显式失败不静默降级。

### D2 协议与权威态走三版本号 29→30 全套

`MeleeConfig::new(0)` 扩 `[Ai, Ai]` 改变了 Welcome 描述符的合法值域（旧客户端 `validate()` 会拒绝），`AiState` 由「零或一个目标」扩为多目标改变了权威运行态集合，二者 MUST 按 `CODEBUDDY.md §5` / ADR 0002 §6-8 走 `PROTOCOL_VERSION` / `SNAPSHOT_VERSION` / `SIM_VERSION` 29→30、`ContentHashSchema` 口径、旧版本显式拒绝、golden hash 按新实现连跑两次实跑重取、反向验证改坏验红；新增字段 MUST 同步进 FNV-1a 状态哈希、`Snapshot.gameplay.ai` / `restore_snapshot()` 与 `AiState::first_difference()` 独立诊断名四处。业务规则 `R12.4` / `R12.7`，核实状态 `[已核]`（`crates/w3-core/src/gameplay.rs:1800-1832`、`crates/w3-core/src/snapshot.rs:147-153,288`、`crates/w3-net/src/melee.rs:81-92`）。

- **ADR 0002 影响**：这是本总纲唯一允许 bump 三版本号的批次；`w3-content` 的 `f64` 坐标仍不进快照 / 哈希，命令仍按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序。
- **备选**：① 复用 `AiState.pending_tasks` 稳定键段编码第二个目标以避开 bump → 否，与 `JASS_TASK_KEY_BASE` / `AI_CAST_TASK_KEY_BASE` 挤占键序、诊断名不清且协议值域仍变；② 把第二个 AI 目标塞进冻结定义只读派生 → 否，`SetAi` 目标属权威运行态、快照恢复须逐席继续，不能只放冻结输入。
- **架构原则**：唯一状态所有者、正确性 / 确定性优先、显式失败不静默降级。

### D3 裁判观战与 AI 决策源唯一

房主选裁判位（`ObserverMode::Referees`）时 MUST 不占权威席、不绑定本席、不提交输入，只经既有帧流只读消费；两个 AI 席位由冻结开局批的两条 `SetAi` 指定，决策由 `w3-core` 既有 `run_ai` 各端确定性重算、MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源或随机流（只读既有 match-owned 主 LCG 当前值、不推进）。业务规则 `R12.2` / `R12.7` / §0.3 T5 已拍板口径，ADR 0002 / 0005，核实状态 `[已核]`（`openspec/specs/ai-player-lockstep/spec.md:7-20`、`WC3-MELEE-RULES.md:61`）。

- **ADR 0002 影响**：裁判客户端的只读消费不进权威状态 / 哈希 / 快照；双 AI 日程沿用单一 `next_decision_frame` / `decision_period` + 稳定席位序，不按墙钟补帧、不改 `step()` 帧阶段。
- **备选**：① 裁判客户端也占一个 `Human` 席并空输入 → 否，与「房主不参战」不符且改变 `MeleeConfig` 席位表；② 把 AI 决策由 relay 权威侧计算后下发 → 否，与 §0.3 T5 已拍板「各端重算 + 同步规则」相悖；③ 给两个 AI 各设独立随机流错峰 → 否，新增随机流须进哈希 / 快照且 `openwar3` 的浮点 `StaggerSleep` 不借鉴。
- **架构原则**：唯一状态所有者、只读表现边界、DIP（决策器只读注入）。

### D4 房间难度与随机种族按冻结输入同源派生

`RoomSlot` 增三档难度（与 `w3_core::AiDifficulty` 同口径），会话描述符扩码并旧码显式拒绝；菜单路径折进 `LaunchConfig.ai_difficulty`（双 AI 共用全对局难度档，各席不同档留后续扩展）。`Race::Random` 增会话码 5，实际种族 MUST 由冻结 seed + 席位号经纯整数确定性派生（各端同源、进 `defs_hash` / `content_hash` 内容身份），不新增随机流、不按墙钟或本机状态决定。数值真值 `[待核]` 按 ADR 0004 运行时读本机合法导出表，不冻结编译期常量。核实状态 `[取舍]`（本项目设计决定）/ `[已核]`（`crates/w3-client/src/menu/session.rs:351-402`、`crates/w3-client/src/menu/state.rs:127-134,864`）。

- **ADR 0002 影响**：随机种族派生是冻结输入，不进每帧 `compute_state_hash()` 运行态；难度沿用上一轮 `FrozenDefinitions::with_ai_difficulty` 的 `0xA1`+码段口径。
- **备选**：① 随机种族由各端本地 RNG 决定 → 否，两端不同源即内容身份不一致；② 房间难度做成字符串枚举另立一套 → 否，复用既有 `AiDifficulty` 避免第二套语义。
- **架构原则**：冻结输入边界、只读派生不反写权威状态、SRP。

### D5 归档条件与人工边界

全部子 change 归档、验收线达标、EI 实跑证据齐全、人工清单由人工 / VM 给结论后才归档总 change。业务规则 `R12.7` / `R12.5`，核实状态 `[取舍]`；`CODEBUDDY.md §9 / §10`。

- **ADR 0002 影响**：归档只合并 delta specs（含子 change 2 的 `## MODIFIED Requirements`）到主 specs，不改权威状态 / 哈希 / 快照；会话层启动期限是墙钟上界、不进权威状态。
- **备选**：① 提前归档总 change → 否，与「直到做完为止」不符；② AI 代签人工验收 → 否，`CODEBUDDY.md §10` 人工独占；③ 只 ADDED 不改主 spec 旧条文 → 否，规格门 critic B1。
- **架构原则**：文档与代码同步是硬条款；能自查先自查。

## 架构设计原则对照

- 正确性 / 确定性优先：总纲不触碰 ADR 0002 契约，子 change 各自守四处同步与「决策不进帧流」。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源。
- 分层依赖：`w3-core` 零依赖、不反向依赖 `w3-content` / `render` / `ui` / `audio` / `net`；子 change 不改上层依赖方向，裁判观战只读消费不反写权威状态。
- 只读参考不复制代码：`openwar3`（MIT）只借实现逻辑、用 Rust 重写等价功能；`W3AndroidEngine`（AGPLv3）只作补充且优先级更低；`vera20k`（GPLv3 + Section 7）只借 lockstep / relay 工程实践。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T1**（`vera20k` 确定性 lockstep / 状态哈希 / 命令排序 / 快照）、**T4**（`openwar3` 玩法 / AI 席位与难度 / 随机种族主参考）、**T5**（`godot_warcraft3` 场景 HUD / 房间 UI / Melee 初始化格式）、**T6**（`vera20k` 网络传输 / UDP 可靠层 / relay 广播重传）、**T7**（`openwar3` 联机房间 / 重连 / 回放 / AI 与 HUD 交互工程实践）；T2 未命中，T3 条件命中（若本 change 只沿用既有 EI 地图身份 / 既有导出读取、不改地图解析 / 导出 schema，则 T3 不命中，锚 `docs/references/UPSTREAM.md:99-100,84-88`）。按「参考优先级」以 `openwar3` 为主参考，`W3AndroidEngine`（AGPLv3）只作补充；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值运行时读本机合法导出表（ADR 0004），参考项目 README / docs 自述结论不作本项目已验证事实、不作 WC3 业务规则 / 数值事实来源；机制 / 结构结论按 `[已核]` + `路径:行号` 给出（`CODEBUDDY.md §3` 文档状态标记纪律）。锚分别按固定提交 `vera20k` `305ea3a75`、`openwar3` `f66d2830`、`W3AndroidEngine` `99a61a06`、`godot_warcraft3` `18b7a70` 核实。

| 结论 | 参考 / 锚 | 借鉴 | 不借鉴 / 边界 |
|---|---|---|---|
| K1 `[已核]` 三档电脑与落席 | `openwar3/src/ai/ids.ts:383-385,387-402`、`openwar3/src/ui/playerSlots.ts`（`SLOT_OPTIONS` / `slotOptionsFor` / `COMPUTER_NEWBIE/NORMAL/INSANE`）、`openwar3/docs/melee-ai.md:365-386`（Who seats a computer: the MAP does）、`openwar3/src/game/rts.ts:1396,1465,1480` | 房间席位难度码与开局落席冻结输入形状 | 数值 `[待核]` 按 ADR 0004；不照搬 TypeScript 类结构 |
| K2 `[已核]` 联机 host 权威 / 观战 / snapshot | `openwar3/docs/multiplayer.md:15-21,50-51,109-114,164-165,183-185`、`openwar3/docs/melee-ai.md:509-526`、`openwar3/src/game/rts.ts:1215-1232,1890-1911,2067-2100`、`openwar3/src/net/lobbySetup.ts:90-102,180-187,313-332,449-459`、`openwar3/server/rooms.mjs:28,71-74,334-342` | 房间权威席位、观战只读接收者、开局门槛按非观战参战者 ≥2、ObserverSlot 无种族 / 队伍 / 起点 / 席位 | 不借 authority-side 单端 AI 决策 + `RtsController.execute` 命令下发（与 §0.3 T5 相悖），只借「同一校验门、无旁路」；**不借** host-authoritative 单端模拟 + 20 Hz delta snapshot；20 Hz / 24 人 / INSANE 双倍采集均 `[待核]` 自述、不作规格数值 |
| K3 `[取舍]` 协议与权威态版本口径 | `openspec/specs/ai-player-lockstep/spec.md:7-20`、`openspec/specs/lockstep-networking/spec.md:10-23`、ADR 0002 / 0005 | 各端 `run_ai` 重算、决策不进联机 `CommandBatch`、三版本号全套 | 参考项目无本项目版本口径答案；不得据其声称 ADR 0002 跨平台确定性达成 |
| K4 `[取舍]` 房间 UI 与随机种族 | `docs/references/UPSTREAM.md` 矩阵 T5（`godot_warcraft3` 固定提交 `18b7a70`）、`godot_warcraft3/docs/design/game/ROADMAP.md:10,12,74`、`crates/w3-client/src/menu/{state,session,ui}.rs` | 房间槽位 / 观察者选项的组织形状、Melee Bootstrap 原生动作表语义与批次判据 | 参考项目已有「一次派生、已解析跨线」机制锚（见 K6 / K8），只有本项目 `seed` + 席位的具体派生算法属参考缺口；`W3AndroidEngine`（`99a61a06`）只作 FDF / JASS UI 格式补充、本轮不取实质结论 |
| K5 `[已核]` 三档难度是席位字段 + 开局冻结输入 | `openwar3/src/ui/playerSlots.ts:63-79`（`SLOT_OPTIONS` 8 项 / `slotOptionsFor`）、`openwar3/src/ai/ids.ts:374-385`、`openwar3/docs/melee-ai.md:221-265`、`openwar3/src/game/rts.ts:1460,1465,1480` | 难度随席位在开局身份中一次确定、下游只读分派；「令人发狂」是既有 `AiDifficulty` 的房间接线 | 不借 Computer+（openwar3 原创增强 AI）；`INSANE_HARVEST_FACTOR=2` 自述社区经验值 `[待核]`，不作经典数值真值 |
| K6 `[已核]` 随机种族 host 侧一次派生 | `openwar3/src/data/races.ts:6,8,20,23,258-266,329-332`、`openwar3/src/net/lobbySetup.ts:509-518,520-559`、`openwar3/src/ui/lobby.ts:94-96`、`openwar3/docs/melee-ai.md:520-522` | Random MUST 在开局身份侧一次确定性派生、与 `seed` 同源并随 Welcome / Ready 摘要跨端核对，下游只接具体族 | **绝不借** `Math.random()` / 墙钟 / 独立随机源（ADR 0002）；随机种族值不冻结进编译期默认常量、不作为逐帧联机命令发送 |
| K7 `[已核]` 人人观战 + 两个以上 AI 对战 | `vera20k/docs/Networking.md:336-359,465-505,113-118`、`vera20k/services/relay-protocol/src/sequenced/watch.rs:1-6,20-24`、`vera20k/src/net/command_exchange.rs:1-3` | 裁判 / 观战者为不占权威席、不发命令、不产生 checksum 的只读接收者；房间可只有 AI 参战且 host 只观战；AI 玩家不占网络身份 | 不借 host 权威单机模拟 + 20 Hz delta snapshot（与 ADR 0002 各端重算 / ADR 0005「只传玩家输入命令」相悖）；不照搬 v3 envelope / HMAC ticket / 30 人 `MAX_PEERS` |
| K8 `[已核]` 会话元数据只承载已解析值 | `vera20k/src/net/lan_messages/setup.rs:14-20,154-199,206-280`、`vera20k/src/net/lan_messages/cooperative.rs:97-142`、`crates/w3-net/src/proto/w3net.proto:253-259` | 席位角色 / 难度 / seed / 地图容量作为开局身份跨端一致，线格式不发明默认值 | 不采用 RA2 三档 AI 名称 / 数值、不复制 `LanGameOptions` 定长文本编码；改 `MeleeDescriptor` 须按 ADR 0005 §3 只追加字段并 bump `PROTOCOL_VERSION` |
| K9 `[取舍]` 参考缺口与拍板项 | `docs/references/WC3-MELEE-RULES.md:251,253,61,393`、`docs/references/UPSTREAM.md:114,118-120` | 裁判位与 Full Observers 差异、随机种族 roll 口径、双 `SetAi` 判据、`RoomSlot` 难度进位、三版本号全套均由用户本轮明确指令拍板并在本总纲 D2–D5 登记 | 参考项目不能核实 C 类「待拍板范围 / 架构」，不臆造结论；固定提交 `openwar3 f66d2830` / `vera20k 305ea3a75` 与工作树 HEAD 漂移按 `UPSTREAM.md:38` 保持 `[待核]`，不按工作树行号写锚 |

## 验证方式

- `openspec validate referee-dual-ai-full-completion-milestone`、`python tools/scripts/verify_all.py`（Python 部分 + 决策纪要 / 规格门 / 规则文档同步 / 源码分析同步）。
- 子 change 各自在 Debian13 VM 跑 `cargo fmt --all -- --check`、`cargo test -p w3-core --test determinism -- --nocapture`、对应新增回归与 `python3 tools/scripts/verify_all.py`；EI 地图房间路径实跑一局由子 change 9 收口。
