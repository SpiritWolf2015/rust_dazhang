## Purpose

定义局域网联机可玩窗口的装配契约：把 `NetSessionDriver` 接进 `ClientApp`、以参数化 UDP 绑定支持跨机 LAN、用真实导出 FNV 冻结定义构造两端同源对局、把开局冻结命令夹具经 relay 帧流同步、启用 `run_ai` 的 AI 席位，并给出回放与 CPU / 人工验收边界（S1 / S2 / R12.1 / R12.2 / R12.4 / R12.7）。

## ADDED Requirements

### Requirement: 联机可玩窗口复用同一呈现管线且跨机可连（S1 / R12.1）

系统 SHALL 提供 `examples/lan_melee.rs`，参数 `<bind-address> <relay-addr> <player-id> <map-dir> <defs-dir>`，构造 `UdpTransport` + `ClientSession` + `NetSessionDriver` 并传给既有 `ClientApp::new`；`UdpTransport::bind` 地址 MUST 由命令行提供而非硬编码回环，使客户端可绑定本机 LAN 地址与 relay 跨机通信。既有 `ClientApp::new` / `NetSessionDriver::new` / `FixedStepClient` / `MeleeDriver` 签名行为 MUST 不变。

#### Scenario: 两端窗口经 relay 连入并逐帧推进（R12.1 / R12.2）

- **WHEN** 在两个端点以各自 `<bind-address>`、相同 `<relay-addr>` 与不同 `<player-id>` 启动窗口，relay 以 `<player-count>=2` 运行
- **THEN** 两端 `Hello → Welcome` 成功、lobby 收齐后 `apply_frame` 逐帧推进同一权威命令流、两端 `compute_state_hash()` 相等且 `first_difference()` 为 `None`；窗口呈现同一份真实导出地形 / 静态标记，不出现第二套呈现代码

#### Scenario: 参数缺失或地址无效显式失败（ADR 0004）

- **WHEN** 命令行参数不足、`bind` / `relay` 地址解析失败、或导出目录无效
- **THEN** 以英文结构化日志明确报告并显式退出，MUST NOT 静默回退合成 demo、MUST NOT 回落到 `127.0.0.1` 硬编码

### Requirement: 开局冻结命令夹具经 relay 帧流同步（R12.2 / R12.7 / ADR 0005 §4）

联机对局 SHALL 以相同开局冻结命令夹具（真实摆放 `Spawn` + AI 席位 `SetAi{enabled:true}`）经 `ClientSession::submit_input` 上行同一 `CommandBatch`，由 `w3_net::apply_frame` 作为唯一模拟推进点在各端执行；MUST NOT 本地静默 `submit_command` / `submit_gameplay_command`、MUST NOT 注入 `AiScript` 外部命令、不启用双模式。

#### Scenario: 两类开局命令只经上行帧流进入权威帧批（R12.2 / R12.7）

- **WHEN** 装配层把 `injection.spawn_commands` 与 `SetAi{enabled:true}` 提交上行，两端 `apply_frame` 消费冻结帧
- **THEN** 两端 `CommandBatch` 完全一致、只含冻结开局夹具与真人玩家命令、无任何 AI 决策命令；`apply_frame` 内恰好一次无参 `step()`；两端逐帧哈希相等

#### Scenario: 本地静默注入被拒（ADR 0005 §4 / 改坏验红）

- **WHEN** 缺陷态把开局 `Spawn` 或 `SetAi` 改为一端本地 `submit_command` / `submit_gameplay_command` 静默提交
- **THEN** 两端命令流不一致、`compute_state_hash()` 或 `first_difference()` 判据在缺陷态失败、正式态通过（`CODEBUDDY.md §5` 形态①）

### Requirement: 两端冻结定义 / 世界 / 种子同源（R12.4 / ADR 0002 §6-8）

`NetSessionDriver` SHALL 新增带冻结定义的装配入口，经 `RtsMatch::create_with_definitions` 注入 `w3_app::inject_map_with_definitions` 产出的 `StaticWorld` / `FrozenDefinitions` 与 `injection.content_hash`；两端 seed、world、defs 与开局命令夹具 MUST 完全一致，`defs_hash` / `content_hash` 进入快照头部校验（SNAPSHOT_VERSION 17 不变）。

#### Scenario: 同源装配与内容身份校验（R12.4 / ADR 0004）

- **WHEN** 两端以同一份导出地图 / 16 张 SLK 表与相同 seed 装配
- **THEN** `sim.definitions().content_hash()` 相等、`injection.content_hash` 相等、`capture_snapshot()` 的 `defs_hash` / `content_hash` 相等；内容身份不一致 MUST 显式拒绝、不静默继续

#### Scenario: 零新增权威状态与版本号不变（ADR 0002 §6-8）

- **WHEN** 复核本 change 改动集合
- **THEN** `crates/w3-core/` 零 diff、无新增权威状态字段、`SNAPSHOT_VERSION == SIM_VERSION == PROTOCOL_VERSION == 17`、golden hash `0xdefcd1bb1abd39b1` 不变、`cargo test -p w3-core --test determinism` 31 passed

### Requirement: 回放与 CPU / 人工验收边界（S2 / R12.4 / §14）

联机一局 SHALL 可经 `w3_app::save_replay` / `load_replay` 保存 / 加载；`Replay` 只含整数命令与 `defs_hash` / `content_hash`，MUST NOT 含导出数据 / 资产。CPU 回归 SHALL 证明胜负唯一结算、回放逐帧哈希与原局一致、双实例逐帧一致，并按 `CODEBUDDY.md §5` 形态①构造缺陷态改坏验红。

#### Scenario: 胜负唯一与回放一致（R11.1 / R11.4 / R12.4）

- **WHEN** 冻结真人命令流推进到摧毁 AI 席位全部建筑，并以同一命令序列回放
- **THEN** `resolve_victory` 产生唯一胜者与结算帧、`victory.resolved == true`、只结算一次；回放逐帧哈希与原局一致；`run_ai` 只按整数帧对空闲单位发 `Gather`、不写回命令队列

#### Scenario: 人工验收如实标注（§14 第 5 条）

- **WHEN** 收尾给出人工联机对战测试命令与观察项
- **THEN** 命令必须是仓库内真实可执行的入口；真窗口 / 跨机 LAN / 打完一局 1v1 Melee 人工清单一律「未执行 / 待人工」、不标通过；CPU 回归 MUST NOT 冒充人工验收或跨平台确定性达成
