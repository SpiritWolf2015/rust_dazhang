# ADR 0005：网络消息采用 protobuf 载荷 + 自有 W3N1 帧头（折中方案）

- **状态**：Accepted（设计决策已定；代码实施由后续独立 OpenSpec change 承载，尚未落地）
- **日期**：2026-11-08
- **相关**：[ADR 0001](0001-license.md)、[ADR 0002](0002-determinism.md)、[ADR 0003](0003-scope.md)、[ADR 0004](0004-frozen-coordinates.md)；`crates/w3-net/`、`crates/w3-relay/`
- **实现对应**：独立 OpenSpec change `protobuf-payload`（`openspec/changes/protobuf-payload/`；artifacts 与代码实施已完成，归档前以该 change 的 tasks 为准）
- **修订**：P4 `design.md` 决策一中「用通用序列化框架（serde / protobuf）承载 Event：否决」一条，修订为「仅载荷层采用 protobuf，帧头仍为自有 `W3N1`」

## 背景（Context）

P4 实现的网络层使用自研 `W3N1` 线格式（`crates/w3-net/src/packet.rs`）：固定 25B 头（`MAGIC` / `version` / `kind` / `sender` / `sequence` / `frame` / `payload_len` / `checksum`）+ 显式小端整数 + FNV-1a 32 校验，payload 由手写 `Buf` / `Reader` 定长编码全部 `CommandKind` 变体。`w3-net` 无序列化框架依赖，仅依赖 `w3-core` / `log` / `thiserror`，可 `cargo build --offline`。

P4 `design.md` 决策一曾明确否决「用通用序列化框架（serde / protobuf）承载 Event」，理由是第一版不引入新 crates.io 依赖，且自定义定长头 + 显式小端 + FNV-1a 更易锁定字节级确定性。该判断在当时（双客户端竖切、客户端与 relay 同步发布）成立。

现决定引入 Protocol Buffers，动因是面向后续演进的**schema 演进能力与跨语言能力**（观战 / 回放分析 / 独立机器人 / 非 Rust 客户端），以及减少手写编解码的维护风险。本 ADR 只回答「为什么这样决定、边界在哪」，系统行为由后续 OpenSpec change 的 spec 描述。

**必须先澄清的一个事实**：P4 的逐帧 checksum 比对的是 `compute_state_hash()` —— 即模拟权威状态哈希，**不是网络包的字节**。因此 protobuf 编码层面的不确定性**不会直接造成 desync**：两端只要解码出相同的 `Command` 并按既定帧序提交，状态就一致（[ADR 0002](0002-determinism.md)）。风险不在「状态哈希」，而在 ADR 0002 的「显式字节编码」契约，以及包级 replay / 审计日志 / FNV-1a 完整性校验 / 版本拒绝都建立在「字节布局由本项目冻结」这一前提上。把字节布局交给库实现，等于把一部分确定性边界外包，必须用下文约束补回。

## 决策（Decision）

### 1. 分层：保留自有 envelope，仅替换 payload

- **`W3N1` 固定头保持不变**，仍为显式小端 25B：`MAGIC` 4B、`version` 1B、`kind` 1B、`sender` 1B、`sequence` 4B、`frame` 8B、`payload_len` 2B、`checksum` 4B。
- 这些字段承载的是 **lockstep 帧语义**（帧号、可靠层 sequence、包类型、版本拒绝、完整性校验、发送者），不是业务数据，不交给通用序列化。保留它们即保留了：字节级可复现的帧边界、ADR 0002 的显式编码契约、现有重传 / 去重 / 帧编排 / 版本拒绝机制，以及「到达顺序不决定执行顺序」的稳定排序键。
- **仅把 payload 层** —— 即 `encode_commands` / `decode_commands` 与 `Welcome` / `Ack` / `Checksum` / `ResyncRequest` / `ResyncReplay` / `Reject` 的 payload 构造与解析 —— 换成 Protocol Buffers 消息。
- `payload_len` 与 FNV-1a 校验继续覆盖 **protobuf 编码后的字节**；`Packet::encode` / `Packet::decode` 的头处理逻辑不变。

### 2. Rust 实现选型

- 采用 `prost` 系（纯 Rust、生成 `#[derive(Message)]` 结构体，适合 UDP 小包）；`.proto` 定义 `CommandBatch`、`Command`（`CommandKind` 用 `oneof`）、以及各控制包 payload 消息。
- 不采用 gRPC / tonic：其基于 HTTP/2 与请求-响应模型，与本项目 UDP + 帧同步广播不匹配。
- 命令数值字段使用定宽 `int64` / `uint64` / `uint32` / `bool`，**禁止 `float` / `double`**：`SimFixed` 以 `raw()`（i64）传输，[ADR 0002](0002-determinism.md) / [ADR 0004](0004-frozen-coordinates.md) 禁止 `f64` 进入权威状态与冻结边界。

### 3. 为确定性必须附加的约束

protobuf 默认的「灵活性」在此场景是风险，实施时 MUST 全部落实：

- **禁用 `map` 字段**（迭代顺序不确定）；集合一律 `repeated` + 显式顺序。
- **字段编号只追加、不复用、不改名**；删除字段保留 `reserved`，避免旧 tag 被重新解释。
- **禁止 unknown fields 透传 / 回显**：解码后的未知字段不得再序列化进 relay 的命令流或日志，避免不同版本客户端产生不同字节。
- **锁定 `prost` / `prost-build` 版本**并写入 `Cargo.lock`；代码生成结果在 CI 的 Windows / Linux 双平台必须字节一致。
- **禁止非规范 varint 编码**；必要时对编码结果做「解码→再编码」canonical 往返校验。
- **proto schema 变更必须同步 bump `PROTOCOL_VERSION`**，配合现有 `Reject` 明确拒绝版本不匹配；「客户端与 relay 同步发布」的策略本 ADR 予以保留，前后兼容只用于**平滑升级与工具链**，不用于承诺旧客户端长期混跑。
- 帧编排（`FrameScheduler` / `FrameAssembler`）、`stabilize` 稳定排序、`apply_frame` 依序提交使 `arrival` 一致、状态哈希、快照语义、断线重连游标**全部不变**。

### 4. 不变的红线

- 网络**只传输玩家输入命令，MUST NOT 传输游戏状态**（`lockstep-networking` spec）。
- `w3-core` 零改动、零依赖，不反向依赖 `w3-net` / `w3-relay`；表现层不反写模拟状态。
- 资产与法律边界（[ADR 0001](0001-license.md)）：导出资产不入库；新增依赖按 CODEBUDDY.md §6 检查许可证、`NOTICE.md` 登记、`Cargo.lock` 提交。

## 备选方案（Alternatives considered）

| 方案 | 结论 | 理由 |
|---|---|---|
| 保持现状：全程手写 `W3N1` | 否决 | 无 schema 演进与跨语言能力；字段增减需同步改编解码两端，维护风险随包类型增长。 |
| **自有 `W3N1` 帧头 + protobuf payload（折中）** | **采纳** | 保留 lockstep 帧语义与确定性边界，仅把业务载荷交给 schema-first 框架；改动面最小、收益最大。 |
| 整体替换为 protobuf（连帧头一起） | 否决 | 丢失帧号 / sequence / 版本 / 校验的显式字节语义，与 ADR 0002 契约冲突，且可靠层与帧编排需重写。 |
| serde + bincode / postcard | 否决 | Rust 专用、无跨语言、schema 演进弱；无法达成引入 protobuf 的动因。 |
| gRPC / tonic | 否决 | HTTP/2 请求-响应模型与 UDP 帧同步广播不匹配。 |
| FlatBuffers / Cap'n Proto | 暂缓 | 零拷贝优势在「每帧少量小命令包」上不明显，生态与构建成本更高；需要时另立 ADR。 |

## 后果（Consequences）

**正面**：schema-first + 代码生成，减少手写编解码 bug；字段级前后兼容；跨语言客户端 / 观战 / 回放分析 / 独立 relay 工具成为可能；锁步帧语义仍由本项目完全掌控。

**负面 / 需明确接受**：

- 打破 P4「零新 crates.io 依赖 / `cargo build --offline` 全绿」的现状。`prost` 为 Apache-2.0，与本项目 GPLv3 兼容，但须按 CODEBUDDY.md §6 完成许可证检查、`NOTICE.md` 登记与 `Cargo.lock` 提交。
- 依赖获取是**现实前置条件**：本机 registry 缓存目前无 `prost` / `protobuf` 相关 crate，且 crates.io 镜像曾出现 SSL 握手失败；实施前必须先解决离线/联网依赖供给。
- 引入 `build.rs` + 代码生成，改变「无构建脚本」现状，CI 双平台（[CODEBUDDY.md](../../CODEBUDDY.md) §4）新增生成工具一致性门槛。
- 与 P4 归档 `design.md` 决策一的否决条冲突 —— 本 ADR 明确修订该条；P4 已归档，不做追溯改写，后续 change 的 design 须引用本 ADR 编号。
- 字节布局部分外包给库实现，包级日志 / 回放的字节稳定性不再由本项目单独保证，依赖第 3 节 canonical 约束；若约束被破坏，需按 ADR 0002 复核点重新评估。
- 第一版规模（双客户端、每帧少量命令）下体积与性能收益有限，本次决策主要面向未来演进，不声称解决 20,000 单位 / 30 人规模（[ADR 0003](0003-scope.md) 的 Non-Goals）。
- 本 ADR 只记录「为什么决定」；系统行为由 `protobuf-payload` change 的 spec 描述，实施状态以该 change 的 tasks 为准，不在 ADR 内重复维护。

## 复核点

- 实施时：新建独立 OpenSpec change（不得塞进已归档的 P4）；`openspec validate`；`cargo test --workspace` 与 `cargo test -p w3-core --test determinism` 全绿（w3-core 零改动）；双客户端逐帧哈希一致；注入丢包 / 乱序 / 断线回归；真实 UDP 双进程实跑；CI Windows / Linux 双平台 `verify_all.py`。
- 未来触发复核：proto schema 变更或 `prost` 升级、跨语言客户端接入、unknown fields 策略变化、引入加密 / 压缩 / 分片、提升规模目标、在非 Windows 平台首次实跑。

## 修订记录

- **修订**：本次复核由 change `gameplay-command-wire-format` 的 proto schema 变更触发，命中本 ADR §「复核点」的「未来触发复核：proto schema 变更」一条；原决策正文（§1–§4、备选方案表、后果、复核点）与文件头部既有「修订」行一律不改，本段仅追加一条复核结论。结论：①字段编号段按 §3「只追加、不复用、不改名」扩展——新增独立 `GameplayCommand` 消息（`oneof kind` 用 tag 4–13 覆盖 10 个玩法变体 + `reserved 14 to 32`）与 `GameplayCommandBatch`，并在顶层 `CommandBatch` 的 `reserved 2 to 8` 之后追加 `GameplayCommandBatch gameplay = 9;`（tag 9，而非 `FrameCommands`；`FrameCommands` / `ResyncReplay` 因此无需新增字段），既有 `Command` 的 `oneof` tag 4–10 与 `reserved 11 to 16` 保持不变；②`PROTOCOL_VERSION` 由 2 bump 到 3，`Packet::decode` 对 `version=2` 明确返回 `VersionMismatch`、relay 回 `Reject`，客户端与 relay 同步发布、无兼容垫片、**明确拒绝旧版本**（依据：v2 端会把玩法命令字段当 unknown field 静默丢弃，两端命令流不等 → desync 不可见，违反「显式失败不静默降级」）；③§3 canonical 约束**继续全部适用**：禁用 `map`、禁用 `float` / `double`、字段编号只追加 / 删除保留 `reserved`、unknown fields 不透传 / 不回显、锁定 `prost` / `prost-build` 版本并写入 `Cargo.lock`、禁止非规范 varint、CI Windows / Linux 双平台生成代码字节一致；帧编排 / `stabilize` / `apply_frame` / 状态哈希 / 快照 / 断线重连游标不变；④§4 红线不变（只传输入命令、`w3-core` 零改动零依赖、表现层不反写模拟状态），不 bump `SNAPSHOT_VERSION`（当前 3）。本 ADR 仍只记「为什么决定」；系统该做什么见 change `gameplay-command-wire-format` 的 spec，**实施状态以该 change 的 `tasks.md` 为准**，不在 ADR 内重复维护。相关 change：`gameplay-command-wire-format`（`openspec/changes/gameplay-command-wire-format/`）。
- **修订**：本次复核由 change `p8-creep-camps` 的 proto schema 变更触发（Q5 拍板新增系统级玩法命令变体 `SeedCreepCamp`），命中本 ADR §「复核点」的「未来触发复核：proto schema 变更」一条；原决策正文（§1–§4、备选方案表、后果、复核点）、文件头部既有「修订」行与上一条修订记录一律不改，本段仅追加一条复核结论，亦为 Q12 residual R-j 的兑现。结论：①`PROTOCOL_VERSION` 由 5 bump 到 6（`crates/w3-net/src/packet.rs:37`）；`GameplayCommand.oneof` 只追加 `GameplaySeedCreepCamp seed_creep_camp = 36;`（tag 36 起，消息体 `uint32 camp = 1; uint32 script = 2; reserved 3 to 8;`），`reserved 14 to 32` 原样保留、既有 tag 33（`GameplayReviveHero`）/ 34（`GameplayCancelRevive`）/ 35（`GameplayUpgradeTownHall`）不动；②`GameplayCommand` 玩法 payload 变体由 13 增至 14，`encode` / `decode` 双向穷尽映射一一对应、无遗漏，新增变体不改动既有 13 个变体的编码；③`Packet::decode` 对 `version=5` 明确返回 `VersionMismatch`、relay 回 `Reject`（在解码 payload 之前按版本拒绝，新玩法命令字段绝不被静默丢弃后进入权威命令流），客户端与 relay 同步发布、无兼容垫片、**明确拒绝旧版本**（依据：v5 端会把新玩法命令字段当 unknown field 静默丢弃，两端命令流不等 → desync 不可见，违反「显式失败不静默降级」）；④§3 canonical 约束**继续全部适用**：禁用 `map`、禁用 `float` / `double`、字段编号只追加 / 删除保留 `reserved`、unknown fields 不透传 / 不回显、锁定 `prost` / `prost-build` 版本并写入 `Cargo.lock`、禁止非规范 varint、CI Windows / Linux 双平台生成代码字节一致；帧编排 / `stabilize` / `apply_frame` / 状态哈希 / 快照 / 断线重连游标不变，relay 双客户端逐帧哈希一致；⑤§4 红线不变（只传输入命令、`w3-core` 零改动零依赖、表现层不反写模拟状态），`SNAPSHOT_VERSION` / `SIM_VERSION` 的 5→6 bump 属 ADR 0002 范畴、与本 ADR `PROTOCOL_VERSION` 各自独立。本 ADR 仍只记「为什么决定」；系统该做什么见 change `p8-creep-camps` 的 spec，**实施状态以该 change 的 `tasks.md` 为准**，不在 ADR 内重复维护。相关 change：`p8-creep-camps`（`openspec/changes/p8-creep-camps/`）。
- **修订**：本次复核由 change `p8-item-shop-tp` 的 proto schema 变更触发（Q5 拍板新增 9 个物品 / 商店 / 回城玩法命令变体），命中本 ADR §「复核点」的「未来触发复核：proto schema 变更」一条；原决策正文（§1–§4、备选方案表、后果、复核点）、文件头部既有「修订」行与上一条修订记录一律不改，本段仅追加一条复核结论。结论：①`PROTOCOL_VERSION` 由 6 bump 到 7（`crates/w3-net/src/packet.rs:41`）；`GameplayCommand.oneof` 只追加 9 个新 message（`GameplayPickupGroundItem`…`GameplayRefreshMarket`）的 tag 37–45，`reserved 14 to 32` 原样保留、既有 tag 33（`GameplayReviveHero`）/ 34（`GameplayCancelRevive`）/ 35（`GameplayUpgradeTownHall`）/ 36（`GameplaySeedCreepCamp`）与旧 tag 8（`GameplayBuyItem`）一字不动，每个新 message 字段编号只追加、尾部保留 `reserved`；②`GameplayCommand` 玩法 payload 变体由 14 增至 23，`to_pb_gameplay_kind` / `from_pb_gameplay_kind` 双向穷尽映射一一对应、无遗漏，新增变体不改动既有 14 个变体的编码；③`Packet::decode` 对 `version=6` 明确返回 `VersionMismatch`、relay 回 `Reject("protocol version mismatch")`（在解码 payload 之前按版本拒绝，新玩法命令字段绝不被静默丢弃后进入权威命令流），客户端与 relay 同步发布、无兼容垫片、**明确拒绝旧版本**（依据：v6 端会把新玩法命令字段当 unknown field 静默丢弃，两端命令流不等 → desync 不可见，违反「显式失败不静默降级」）；④§3 canonical 约束**继续全部适用**：禁用 `map`、禁用 `float` / `double`、字段编号只追加 / 删除保留 `reserved`、unknown fields 不透传 / 不回显、锁定 `prost` / `prost-build` 版本并写入 `Cargo.lock`、禁止非规范 varint、CI Windows / Linux 双平台生成代码字节一致；帧编排 / `stabilize` / `apply_frame` / 状态哈希 / 快照 / 断线重连游标不变（`w3-core` 零改动），relay 双客户端按 `frame % 23` 轮换覆盖全部 23 类玩法命令且逐帧哈希一致；⑤§4 红线不变（**只传玩家输入命令，MUST NOT 传输游戏状态**，`w3-core` 零改动零依赖、表现层不反写模拟状态），`SNAPSHOT_VERSION` / `SIM_VERSION` 的 6→7 bump 属 ADR 0002 范畴、与本 ADR `PROTOCOL_VERSION` 各自独立。本 ADR 仍只记「为什么决定」；系统该做什么见 change `p8-item-shop-tp` 的 spec，**实施状态以该 change 的 `tasks.md` 为准**，不在 ADR 内重复维护。相关 change：`p8-item-shop-tp`（`openspec/changes/p8-item-shop-tp/`）。
- **修订**：本次复核由 change `p9-undead-foundation` 的 proto schema 变更触发（Q3 / Q5' 拍板新增 13 个族特色机制玩法命令变体），命中本 ADR §「复核点」的「未来触发复核：proto schema 变更」一条；原决策正文（§1–§4、备选方案表、后果、复核点）、文件头部既有「修订」行与上一条修订记录一律不改，本段仅追加一条复核结论。结论：①`PROTOCOL_VERSION` 由 7 bump 到 8（`crates/w3-net/src/packet.rs:45`）；`GameplayCommand.oneof` 只追加 tag 46–58 共 13 个新 message（`GameplaySeedBlight`…`GameplaySetRegenCondition`），`reserved 14 to 32` 原样保留、既有 tag 33（`GameplayReviveHero`）/ 34（`GameplayCancelRevive`）/ 35（`GameplayUpgradeTownHall`）/ 36（`GameplaySeedCreepCamp`）与旧 tag 37–45（P8.5d 九个物品 / 商店 / 回城变体）一字不动，每个新 message 字段编号只追加、尾部保留 `reserved`；②`GameplayCommand` 玩法 payload 变体由 23 增至 36，`to_pb_gameplay_kind` / `from_pb_gameplay_kind` 双向穷尽映射一一对应、无遗漏，新增变体不改动既有 23 个变体的编码；③`Packet::decode` 对 `version=7` 明确返回 `VersionMismatch`、relay 回 `Reject`（在解码 payload 之前按版本拒绝，新玩法命令字段绝不被静默丢弃后进入权威命令流），客户端与 relay 同步发布、无兼容垫片、**明确拒绝旧版本**（依据：v7 端会把新玩法命令字段当 unknown field 静默丢弃，两端命令流不等 → desync 不可见，违反「显式失败不静默降级」）；④§3 canonical 约束**继续全部适用**：禁用 `map`、禁用 `float` / `double`、字段编号只追加 / 删除保留 `reserved`、unknown fields 不透传 / 不回显、锁定 `prost` / `prost-build` 版本并写入 `Cargo.lock`、禁止非规范 varint、CI Windows / Linux 双平台生成代码字节一致；W3N1 25 字节帧头 / `FrameScheduler` / `stabilize` / `apply_frame` / 状态哈希 / 快照 / 断线重连游标不变，relay 双客户端逐帧哈希一致；⑤§4 红线不变（**只传玩家输入命令，MUST NOT 传输游戏状态**，`w3-net` / `w3-relay` 改动只限 payload 编解码 + 版本拒绝、`w3-core` MUST NOT 反向依赖上层、表现层不反写模拟状态；§4 字面「`w3-core` 零改动」为 `gameplay-command-wire-format` 那个 change 的实施期约束、本轮按 Q2 拍板 `w3-core` 新增顶层权威状态 `faction_mechanics` 属 ADR 0002 范畴，范围澄清见 `p9-undead-foundation/decision-memo.md` R-9、不改本 ADR 正文），`SNAPSHOT_VERSION` / `SIM_VERSION` 的 7→8 bump 与 golden hash 重取（`final_hash=0x0b53a047b1f8e5e0`）属 ADR 0002 范畴、与本 ADR `PROTOCOL_VERSION` 各自独立。本 ADR 仍只记「为什么决定」；系统该做什么见 change `p9-undead-foundation` 的 spec，**实施状态以该 change 的 `tasks.md` 为准**，不在 ADR 内重复维护。相关 change：`p9-undead-foundation`（`openspec/changes/p9-undead-foundation/`）。
- **修订**：本次复核由 change `p11-ability-system` 的 proto schema 变更触发（Q5 拍板 `PROTOCOL_VERSION` 随 8→9 同步 bump、新增 5 个技能玩法命令变体），命中本 ADR §「复核点」的「未来触发复核：proto schema 变更」一条；原决策正文（§1–§4、备选方案表、后果、复核点）、文件头部既有「修订」行与历次修订记录一律不改，本段仅追加一条复核结论。结论：①`PROTOCOL_VERSION` 由 8 bump 到 9（`crates/w3-net/src/packet.rs:50`）；`GameplayCommand.oneof` 只追加 tag 59–63 共 5 个新 message（`GameplayCastPoint`…`GameplayLevelUpHero`），`reserved 14 to 32` 与 `EffectDef reserved 4 to 8` 原样保留、既有 tag 4–13 / 33–58 一字不动，每个新 message 字段编号只追加、尾部保留 `reserved`；②`GameplayCommand` 玩法 payload 变体由 36 增至 41，`to_pb_gameplay_kind` / `from_pb_gameplay_kind` 双向穷尽映射一一对应、无遗漏，新增变体不改动既有 36 个变体的编码；坐标 / 半径 / 方向以 `int64` 承载 `SimFixed` Q47.16 整数原始值、`EntityId` 用 `uint64`、`DefId` 用 `uint32`（§2 / ADR 0002 / ADR 0004 禁 `f32` / `f64` 进权威状态）；③`Packet::decode` 对 `version=8` 明确返回 `VersionMismatch`、relay 回 `Reject`（在解码 payload 之前按版本拒绝，新玩法命令字段绝不被静默丢弃后进入权威命令流），客户端与 relay 同步发布、无兼容垫片、**明确拒绝旧版本**（依据：v8 端会把新玩法命令字段当 unknown field 静默丢弃，两端命令流不等 → desync 不可见，违反「显式失败不静默降级」）；④§3 canonical 约束**继续全部适用**：禁用 `map`、禁用 `float` / `double`、字段编号只追加 / 删除保留 `reserved`、unknown fields 不透传 / 不回显、锁定 `prost` / `prost-build` 版本并写入 `Cargo.lock`、禁止非规范 varint、CI Windows / Linux 双平台生成代码字节一致——**本会话仅 Windows 本机，CI 双平台生成代码字节一致待人工 push 后验证、如实标注、不冒充已验证**；⑤W3N1 25 字节帧头（`MAGIC` / `version` / `kind` / `sender` / `sequence` / `frame` / `payload_len` / `checksum`）/ 帧编排（`FrameScheduler` / `FrameAssembler`）/ `stabilize` 稳定排序 / `apply_frame` 依序提交 / 状态哈希 / 快照 / 断线重连游标**全部不变**；§4 红线不变（**只传玩家输入命令，MUST NOT 传输游戏状态**，`w3-net` / `w3-relay` 改动只限 payload 编解码 + 版本拒绝、`w3-core` MUST NOT 反向依赖上层；§4 字面「`w3-core` 零改动」为 `protobuf-payload` 的实施期约束、本轮 `w3-core` 新增顶层权威状态 `AbilitySystemState` 属 ADR 0002 范畴，沿用上文 P9 修订的范围澄清、不改本 ADR 正文），`SNAPSHOT_VERSION` / `SIM_VERSION` 的 8→9 bump 与 golden hash v9 重取属 ADR 0002 范畴、与本 ADR `PROTOCOL_VERSION` 各自独立。本 ADR 仍只记「为什么决定」；系统该做什么见 change `p11-ability-system` 的 spec，**实施状态以该 change 的 `tasks.md` 为准**，不在 ADR 内重复维护。相关 change：`p11-ability-system`（`openspec/changes/p11-ability-system/`）。
- **修订**：本次复核由 change `p13-ability-full-roster` 的 `PROTOCOL_VERSION` 10→11 bump 触发（用户 2026-11-28 明确拍板三版本号 10→11 全套；`SNAPSHOT_VERSION` / `SIM_VERSION` 的 10→11 属 ADR 0002 范畴、见其复核记录），命中本 ADR §「复核点」的「未来触发复核：proto schema 变更」一条；原决策正文（§1–§4、备选方案表、后果、复核点）、文件头部既有「修订」行与历次修订记录一律不改，本段仅追加一条复核结论。结论：①`PROTOCOL_VERSION` 由 10 bump 到 11；`w3net.proto` **仅追加 8 行 `PROTOCOL_VERSION` 11 修订注释**，`GameplayCommand.oneof` 既有 tag 4–64 与 `reserved 14 to 32` 一字不动、**tag 65 未使用、无新增 message / oneof 变体 / 字段**；②不新增 proto tag 的理由：既有技能 / 买活命令面 `cast=4` / `cast_point=59` / `cast_area=60` / `cast_direction=61` / `learn_ability=62` / `level_up_hero=63` / `buyback_hero=64` 已齐备，p13 新增权威运行态 `AbilityRosterRuntimeState` 七字段为**模拟内部结算状态**、由已有命令驱动、不进 proto 线格式（§4 红线「只传玩家输入命令，MUST NOT 传输游戏状态」）；§3「字段编号只追加、不复用、不改名」是**约束而非每版必加字段**，为加而加违反其精神——被否备选「为凑版本号新增 tag 65」据此否决，p13 `tasks.md` 6.2 的「`w3net.proto` 只追加新 tag（从 65 起）」按「**若需新增则从 65 起**」解读、非零 tag 必加约束：本次无新增命令变体故零新增 tag，若将来确需新增则从 65 起、不复用 / 不改名既有 tag；③`Packet::decode` **在解码 payload 之前**对 `version=10` 明确返回 `VersionMismatch { expected: 11, found: 10 }`、relay 回 `Reject`，客户端与 relay 同步发布、无兼容垫片、**明确拒绝旧版本**（依据：v10 端会把新语义命令字段当 unknown field 静默丢弃，两端命令流不等 → desync 不可见，违反「显式失败不静默降级」）；④§3 canonical 约束**继续全部适用且回归全绿**：禁用 `map`、禁用 `float` / `double`、字段编号只追加 / 删除保留 `reserved`、unknown fields 丢弃不回显 / 不透传进 relay 命令流、锁定 `prost` / `prost-build` 版本并写入 `Cargo.lock`、禁止非规范 varint、canonical「解码→再编码」往返校验、tag 64 wire key `[0x82,0x04]` 回归全绿；W3N1 25 字节帧头 / 帧编排（`FrameScheduler` / `FrameAssembler`）/ `stabilize` 稳定排序 / `apply_frame` 依序提交 / 状态哈希 / 快照 / 断线重连游标**全部不变**；⑤§4 红线不变（**只传玩家输入命令，MUST NOT 传输游戏状态**，`w3-net` / `w3-relay` 改动只限 `PROTOCOL_VERSION` 常量 + 修订注释 + 版本拒绝、`w3-core` MUST NOT 反向依赖上层、表现层不反写模拟状态）。**诚实边界**：proto 生成代码在 CI Windows / Linux 双平台字节一致**待人工 push 后验证、如实标注、不预先声称已验证**；CI 双平台 `verify_all.py` / 真窗口 8.x 人工清单一律「待人工 / 待 VM」、不标通过。本 ADR 仍只记「为什么决定」；系统该做什么见 change `p13-ability-full-roster` 的 spec，**实施状态以该 change 的 `tasks.md` 为准**，不在 ADR 内重复维护。相关 change：`p13-ability-full-roster`（`openspec/changes/p13-ability-full-roster/`）。
- **修订**：本次复核由 change `p19-melee-command-variants` 的 proto schema 变更触发（用户 2026-11-29 拍板「开启三命令变体正式变更」，R13.2 / R13.6）：`Command.oneof` 只追加 tag 17 / 18 / 19（`PatrolCommand` / `HoldPosition` / `AttackMoveCommand`，跳过 `reserved 11 to 16`，字段编号只追加、不复用、不改名），新增 3 个 message 字段只追加、尾部保留 `reserved`；`GameplayCommand.oneof` 的 tag 4–64 与 `reserved 14 to 32`、既有 `Command` tag 4–10、控制包字段编号一字不动、tag 65 仍未使用；`EntityId` 用 uint64 的 `value()`、坐标用 int64 承载 Q47.16 整数原始值、`group` 用 uint32、`append` 用 bool，禁 map / 禁 float / 禁 double 继续适用。`to_pb_kind` / `from_pb_kind` 双向穷尽映射扩展为 10 变体、canonical（字段按编号升序、省略默认值、int64 负数补码 varint、unknown fields 丢弃不回显）对三新变体同样成立。`PROTOCOL_VERSION` 11→12、`Packet::decode` 与 relay 在解码 payload 之前明确拒绝 v11（新命令字段 MUST NOT 被静默当作 unknown field 丢弃后进入权威命令流）、不提供跨版本迁移、不静默降级；`SNAPSHOT_VERSION` / `SIM_VERSION` 同步 11→12（见 ADR 0002 复核记录）。**诚实边界**：CPU canonical 回归已过，但 proto 生成代码字节一致 / CI 双平台 `verify_all.py` / 真窗口 8.x 人工清单仍「待人工 / 待 VM」、不标通过、不声称全平台确定性达成。本段按历期体例**只追加**、不改写上文全部历期修订记录。
- **修订**：本次复核由 1.0 迭代 M2「订单 / 行为状态机与玩家分槽」的 `PROTOCOL_VERSION` 21→22 联动 bump 触发（与 `SNAPSHOT_VERSION` / `SIM_VERSION` 21→22 全套同步，后者属 ADR 0002 范畴、见其复核记录），命中本 ADR §「复核点」的「未来触发复核：版本 bump」口径。结论：①`crates/w3-net/src/packet.rs` 的 `PROTOCOL_VERSION` 21→22，全仓头版本字节 / `VersionMismatch` 断言同步；②`w3net.proto` 的 `Command.oneof` / `GameplayCommand.oneof` / `reserved` 段一字不动、无新增命令变体、无 proto 生成代码变化，仅联动 bump 版本号；③旧 v21 及更早网络包按 `VersionMismatch` 明确拒绝、不提供迁移垫片，客户端 / relay / 回放头部（`REPLAY_VERSION=3` 与身份哈希）边界不变。原决策正文（§1–§4、备选方案表、后果、复核点）、文件头部既有「修订」行与历次修订记录一律不改，本段仅追加一条复核结论。
