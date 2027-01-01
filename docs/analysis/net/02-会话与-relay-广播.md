---
status: 在写
owner: net-owner
crates: crates/w3-net/ crates/w3-relay/
updated: 2027-01-01
---

# 02 会话与 relay 广播

> 本文件是 L3' 推导层、非权威，只作本项目源码的只读分析；权威契约见 [ADR 0005](../../decisions/0005-protobuf-payload.md) 与 `CODEBUDDY.md §5`。

## 1. 背景

局域网联机对战由 `w3-net` 客户端会话与 `w3-relay` 专用服务器角色承接。本篇回答「席位 / 大厅 / 帧收集 / 重连 / 广播如何组织」，对应 `session.rs` / `melee.rs` / `w3-relay/lib.rs` / `w3-relay/melee.rs`；零真人裁判观战 / 双 AI 开局批的增量细目见 [03-裁判观战席位与双AI开局批.md](03-裁判观战席位与双AI开局批.md)。

## 2. 结论

`[已核]` `w3-net/src/session.rs` 的 `ClientSession<T: Transport>` 把传输抽象成泛型：`new` / `with_timeout` / `with_melee` 构造，`player_id` / `checksums` / `reconnect` / `scheduler` / `queued_frames` 是会话侧视图，`ApplyStatus` 是帧应用结果枚举（`crates/w3-net/src/session.rs:39`；`crates/w3-net/src/session.rs:51`；`crates/w3-net/src/session.rs:81`；`crates/w3-net/src/session.rs:161`；`crates/w3-net/src/session.rs:165`；`crates/w3-net/src/session.rs:169`）。

`[已核]` `w3-relay` 的 `Lobby` 提供 `new` / `with_capacity` / `join` / `player_for` / `endpoint_for` / `players` / `start`；`MeleeRelay<T: Transport>` 与 `SessionToken` / `MeleePhase` / `FrameCollector` 构成帧时钟权威，`config` / `lobby` / `log` 是只读视图（`crates/w3-relay/src/lib.rs:38`；`crates/w3-relay/src/lib.rs:48`；`crates/w3-relay/src/lib.rs:64`；`crates/w3-relay/src/melee.rs:34`；`crates/w3-relay/src/melee.rs:45`；`crates/w3-relay/src/melee.rs:60`；`crates/w3-relay/src/melee.rs:116`；`crates/w3-relay/src/melee.rs:207`）。

`[取舍]` relay 是 UDP 帧时钟权威、不跑模拟、不读 `config.toml`；`MELEE_MODE` / `ROLE_HUMAN` / `ROLE_AI` / `SEAT_ONE` / `SEAT_TWO` 与 `RUNTIME_FRAME_WINDOW = 2` 把席位与帧窗口钉成常量（`crates/w3-net/src/melee.rs:22`；`crates/w3-net/src/melee.rs:24`；`crates/w3-net/src/melee.rs:26`；`crates/w3-net/src/melee.rs:38`）。

## 3. 模块与状态所有权

| 模块 | 职责 | 锚 |
|---|---|---|
| `w3-net/session` | 客户端会话、校验和、重连、调度 | `crates/w3-net/src/session.rs:51` |
| `w3-net/melee` | 席位角色、UDP 上限、启动截止 | `crates/w3-net/src/melee.rs:44` |
| `w3-relay/lib` | `Lobby` 席位与 `RelayError` | `crates/w3-relay/src/lib.rs:27` |
| `w3-relay/melee` | `MeleeRelay`、令牌、帧收集器 | `crates/w3-relay/src/melee.rs:116` |
| `w3-net/frame` | 帧输入稳定键与应用 | `crates/w3-net/src/frame.rs:125` |

`[已核]` `DEFAULT_STARTUP_DEADLINE_TICKS = 90`、`MAX_UDP_PACKET_BYTES = 1200` 与 `MAX_OPENING_PAYLOAD` 把启动窗口与开局载荷钉住；`CommandLog` 由 `MeleeRelay::log` 暴露，供重传 / 断线重连复用（`crates/w3-net/src/melee.rs:36`；`crates/w3-net/src/melee.rs:32`；`crates/w3-relay/src/melee.rs:211`）。

## 4. 调用链

`[已核]` 链路为「`Lobby::join` 分配 player → `MeleeRelay::new` 建立帧时钟 → `FrameCollector` 收集该帧命令 → 广播帧 → `ClientSession` 应用帧（`ApplyStatus`）→ `w3-core` 结算」；`reconnect` / `checksums` 在断线重连与状态校验时介入（`crates/w3-relay/src/lib.rs:64`；`crates/w3-relay/src/melee.rs:60`；`crates/w3-net/src/session.rs:39`；`crates/w3-net/src/session.rs:165`）。

来源锚：`crates/w3-relay/src/melee.rs:153`、`crates/w3-net/src/session.rs:81`

```mermaid
flowchart TD
    JOIN[Lobby::join 分配席位] --> RELAY[MeleeRelay::new 帧时钟权威]
    RELAY --> COLLECT[FrameCollector 帧命令收集]
    COLLECT --> BROADCAST[帧广播]
    BROADCAST --> SESSION[ClientSession 帧应用 ApplyStatus]
    SESSION --> CORE[w3-core 权威状态]
    SESSION --> RECONNECT[ReconnectController 断线重连]
    SESSION --> CHECKSUM[ChecksumExchange 状态校验]
    RELAY --> LOG[CommandLog 命令日志重传]
```

上图节点对应 `crates/w3-relay/src/melee.rs:153` 的 relay 构造、`crates/w3-net/src/session.rs:81` 的会话构造与 `crates/w3-relay/src/melee.rs:60` 的帧收集器，逐锚说明见下表。

| 图节点 | 语义 | 锚 |
|---|---|---|
| `JOIN` / `RELAY` | 席位与帧时钟 | `crates/w3-relay/src/lib.rs:90` |
| `COLLECT` / `LOG` | 帧收集与命令日志 | `crates/w3-relay/src/melee.rs:211` |
| `SESSION` / `RECONNECT` / `CHECKSUM` | 会话、重连与校验 | `crates/w3-net/src/session.rs:161` |
| `CORE` | 唯一状态所有者 | `crates/w3-core/src/lib.rs:6` |

## 5. 算法语义

`[已核]` `Lobby::player_for` / `endpoint_for` 把 `Endpoint` 与 `player_id` 双向映射，`SessionToken` 包装 `u64` 席位令牌，`MeleePhase` 把会话阶段钉成有限枚举；`FrameCollector` 与 `CommandLog` 让帧收集与重传可复现（`crates/w3-relay/src/lib.rs:86`；`crates/w3-relay/src/lib.rs:90`；`crates/w3-relay/src/melee.rs:34`；`crates/w3-relay/src/melee.rs:45`；`crates/w3-relay/src/melee.rs:60`）。

`[取舍]` `ClientSession::with_timeout` / `with_melee` 显式配置超时与 Melee 模式，`ApplyStatus` 让帧应用结果可枚举；relay 不跑模拟、不读本机导出数据（`crates/w3-net/src/session.rs:91`；`crates/w3-net/src/session.rs:110`；`crates/w3-net/src/session.rs:39`）。

## 6. 局限与已知缺口

`[待核]` 真窗口双端联机 / 回放实证、断线重连端到端与 CI 双平台验证归人工 / VM、AI 不代签；不据本篇声称跨平台确定性已达成（`crates/w3-net/src/session.rs:174`）。

`[待核]` 容器构建与运行不需要 `config.toml` 与本机导出数据，relay 不读配置；命令日志与重传口径以 ADR 0005 为准（`crates/w3-relay/src/melee.rs:116`）。

## 7. 源码定位

| 主题 | 可核验锚 |
|---|---|
| 客户端会话 | `crates/w3-net/src/session.rs:51` |
| 校验和 / 重连 / 调度 | `crates/w3-net/src/session.rs:161` |
| 席位角色常量 | `crates/w3-net/src/melee.rs:22` |
| 大厅与席位 | `crates/w3-relay/src/lib.rs:38` |
| 帧收集器 | `crates/w3-relay/src/melee.rs:60` |
| relay 构造与日志 | `crates/w3-relay/src/melee.rs:153` |
