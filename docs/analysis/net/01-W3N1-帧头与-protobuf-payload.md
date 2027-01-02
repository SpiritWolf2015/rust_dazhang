---
status: 在写
owner: net-owner
crates: crates/w3-net/
updated: 2027-01-02
---

# 01 W3N1 帧头与 protobuf payload

> 本文件是 L3' 推导层、非权威，只作本项目源码的只读分析；权威契约见 [ADR 0005](../../decisions/0005-protobuf-payload.md) 与 [ADR 0002](../../decisions/0002-determinism.md)。

## 1. 背景

网络传输层把命令编成帧、经 relay 广播。本篇回答「`W3N1` 25 字节帧头长什么样、protobuf payload 如何编解码命令」，覆盖 `packet.rs` / `payload.rs` / `frame.rs`。

## 2. 结论

`[已核]` `packet.rs` 定义线格式：`MAGIC = *b"W3N1"`、`PROTOCOL_VERSION = 35`（v29→30 与 `SNAPSHOT_VERSION` / `SIM_VERSION` 同批同步；v30→31 由 `ai-build-placement-authority`、v31→32 由 `ai-harvest-lumber` 各按实施时权威值递增一次；v32→33 由 `ai-captain-and-waves` 随 captain 权威态三版本号 32→33 全套同步；v33→34 由 `melee-1-0-openwar3-parity` 第一批的开局经济真值段 `OpeningEconomyDef`（`0xA6` 定义哈希尾段）同步 33→34；v34→35 由同 change 第二批的采集往返权威态 `LumberWorker` / `LumberPhase`（四处同步）同步 34→35，两批 `w3net.proto` schema 一字不动、不新增 proto message / tag / 变体 / 线格式字段、只是版本号随动）、`HEADER_LEN = 25`，`PacketKind` 以 `from_tag` / `tag` 做类型码映射，`Packet::new(kind, sender, sequence, frame, payload)` 构造帧；显式小端 + FNV-1a 是自有帧头实现。v30 修订记录只新增观战令牌 / `OBSERVER_SEAT` 控制语义与 `[Ai, Ai]` 角色表，`w3net.proto` 无新增 message / 变体 / tag；v32 则只追加 `GameplayHarvestLumber` 消息与 `GameplayCommand.oneof` tag 66，`reserved 14 to 32` 与既有 tag 4–13 / 33–65 原样保留，旧 v34 及更早网络包按 `VersionMismatch` 明确拒绝、不提供跨版本迁移垫片（`crates/w3-net/src/packet.rs:21`；`crates/w3-net/src/packet.rs:141`；`crates/w3-net/src/packet.rs:143`；`crates/w3-net/src/packet.rs:160`；`crates/w3-net/src/packet.rs:173`；`crates/w3-net/src/packet.rs:182`；`crates/w3-net/src/packet.rs:192`；`crates/w3-net/src/packet.rs:194`；`crates/w3-net/src/packet.rs:224`；`crates/w3-core/src/snapshot.rs:305`；`crates/w3-core/src/snapshot.rs:310`；`crates/w3-core/src/snapshot.rs:325`；`crates/w3-core/src/snapshot.rs:394`；`crates/w3-net/src/proto/w3net.proto:105`；`crates/w3-net/src/proto/w3net.proto:253`；`crates/w3-net/src/proto/w3net.proto:367`；`crates/w3-net/src/proto/w3net.proto:369`；`crates/w3-net/src/proto/w3net.proto:695`；[03-裁判观战席位与双AI开局批.md](03-裁判观战席位与双AI开局批.md)）。

`[已核]` `payload.rs` 承载 protobuf 编解码：`FrameCommands` 是帧命令批，`entity_from_raw` 把裸值折成 `EntityId`，`to_pb_gameplay_kind` / `from_pb_gameplay_kind` 做玩法命令类型码双向映射，`to_pb_gameplay_batch` / `from_pb_gameplay_batch` 做批量转换，`encode_commands` / `decode_commands` 是编解码入口，`payload_welcome` / `parse_welcome` 是欢迎帧（`crates/w3-net/src/payload.rs:63`；`crates/w3-net/src/payload.rs:70`；`crates/w3-net/src/payload.rs:370`；`crates/w3-net/src/payload.rs:959`；`crates/w3-net/src/payload.rs:1042`；`crates/w3-net/src/payload.rs:1056`）。

`[取舍]` 线格式以自有 `W3N1` / ADR 0005 为准，不照搬参考项目；`NET` 层只编解码与帧编排，不持有权威模拟状态（`crates/w3-net/src/packet.rs:21`；`crates/w3-core/src/lib.rs:6`）。

## 3. 模块与状态所有权

| 模块 | 职责 | 锚 |
|---|---|---|
| `packet` | 帧头常量、`PacketKind` / `Packet` | `crates/w3-net/src/packet.rs:192`；`crates/w3-net/src/packet.rs:199` |
| `payload` | protobuf 命令批编解码 | `crates/w3-net/src/payload.rs:1042` |
| `frame` | 帧输入稳定键与帧编排 | `crates/w3-net/src/frame.rs:54` |
| `session` | `ClientSession` 与校验和交换 | `crates/w3-net/src/session.rs:51` |
| `melee` | 席位角色、UDP 包上限与帧窗口 | `crates/w3-net/src/melee.rs:32` |

`[已核]` `DEFAULT_INPUT_TIMEOUT_FRAMES = 2`、`TYPE_TAG_SIMULATION` / `TYPE_TAG_GAMEPLAY` 区分两类帧输入；`MAX_UDP_PACKET_BYTES = 1200` 与 `MAX_OPENING_PAYLOAD` 把开局载荷钉在 UDP 包内（`crates/w3-net/src/frame.rs:40`；`crates/w3-net/src/frame.rs:43`；`crates/w3-net/src/melee.rs:32`；`crates/w3-net/src/melee.rs:34`）。

## 4. 调用链

`[已核]` 链路为「`stabilize_frame_inputs` 稳定排序 → `stabilize` / `stabilize_gameplay` → `apply_frame` 帧应用；发送侧 `encode_commands` → `Packet::new` → relay 广播，接收侧 `decode_commands` → 稳定键 → 帧应用」（`crates/w3-net/src/frame.rs:91`；`crates/w3-net/src/frame.rs:115`；`crates/w3-net/src/frame.rs:125`；`crates/w3-net/src/payload.rs:1042`；`crates/w3-net/src/packet.rs:224`）。

来源锚：`crates/w3-net/src/frame.rs:71`、`crates/w3-net/src/payload.rs:1050`

```mermaid
flowchart LR
    CMD[命令队列] --> STAB[stabilize stabilize_gameplay]
    STAB --> KEY[stable_key ExecuteFrame PlayerId Sequence Arrival]
    KEY --> ENCODE[encode_commands protobuf]
    ENCODE --> PACKET[Packet::new W3N1 25 字节帧头]
    PACKET --> RELAY[relay 广播]
    RELAY --> DECODE[decode_commands]
    DECODE --> APPLY[apply_frame 帧应用]
    APPLY --> CORE[w3-core 权威状态]
```

上图节点对应 `crates/w3-net/src/frame.rs:71` 的稳定键、`crates/w3-net/src/payload.rs:1050` 的解码入口与 `crates/w3-net/src/packet.rs:224` 的帧构造，逐锚说明见下表。

| 图节点 | 语义 | 锚 |
|---|---|---|
| `STAB` / `KEY` | 稳定排序与四段键 | `crates/w3-net/src/frame.rs:91` |
| `ENCODE` / `DECODE` | protobuf 编解码 | `crates/w3-net/src/payload.rs:1042` |
| `PACKET` | 帧头常量与类型码 | `crates/w3-net/src/packet.rs:192`；`crates/w3-net/src/packet.rs:199` |
| `APPLY` / `CORE` | 帧应用与权威状态 | `crates/w3-net/src/frame.rs:125` |

## 5. 算法语义

`[已核]` `FrameInput::stable_key` 返回 `(u64, u8, u32, u8)` 四段键，与 ADR 0002 的 `ExecuteFrame → PlayerId → Sequence → Arrival` 同口径；`to_pb_gameplay_kind` / `from_pb_gameplay_kind` 双向映射保证 protobuf tag 与玩法命令变体同步（`crates/w3-net/src/frame.rs:71`；`crates/w3-net/src/payload.rs:370`；`crates/w3-net/src/payload.rs:694`）。

`[取舍]` `ClientSession<T: Transport>` 把传输抽象成泛型，`checksums` / `reconnect` / `scheduler` / `queued_frames` 是会话侧只读状态；`PROTOCOL_VERSION` 与 `SNAPSHOT_VERSION` / `SIM_VERSION` 成套 bump，当前 v35 三者同为 35（v30 三者同为 30、v33 三者同为 33、v34 三者同为 34 为历期批次），旧 v34 及更早网络包按 `VersionMismatch` 明确拒绝、不提供跨版本迁移垫片，客户端与 relay 同步发布（`crates/w3-net/src/session.rs:51`；`crates/w3-net/src/session.rs:161`；`crates/w3-core/src/snapshot.rs:310`；`crates/w3-core/src/snapshot.rs:394`；`crates/w3-net/src/packet.rs:182`；`crates/w3-net/src/packet.rs:192`；`crates/w3-net/src/packet.rs:278`）。

## 6. 局限与已知缺口

`[待核]` `protoc` 版本由 CI 固定、双平台同版保证 `prost-build` 生成结果一致（ADR 0005）；生成代码在 `OUT_DIR`，不进 `crates/**/*.rs` 统计口径（`crates/w3-net/src/payload.rs:1042`）。

`[待核]` 真窗口双端联机 / 回放实证与 CI 双平台验证归人工 / VM、AI 不代签；不据本篇声称跨平台确定性已达成（`crates/w3-net/src/session.rs:81`）。

## 7. 源码定位

| 主题 | 可核验锚 |
|---|---|
| 帧头魔数与版本 | `crates/w3-net/src/packet.rs:21` |
| 协议版本（v35）/ v33–v34 历期修订 / 头长 | `crates/w3-net/src/packet.rs:163`；`crates/w3-net/src/packet.rs:173`；`crates/w3-net/src/packet.rs:182`；`crates/w3-net/src/packet.rs:192`；`crates/w3-net/src/packet.rs:194` |
| 帧命令批 | `crates/w3-net/src/payload.rs:63` |
| 玩法类型码双向映射 | `crates/w3-net/src/payload.rs:370` |
| 编解码入口 | `crates/w3-net/src/payload.rs:1042` |
| 稳定键与帧应用 | `crates/w3-net/src/frame.rs:71` |
