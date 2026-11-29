# gameplay-command-wire Specification Delta

## ADDED Requirements

### Requirement: Command.oneof 只追加 tag 17–19（ADR 0005 §3）

`src/proto/w3net.proto` 的 `Command.oneof` SHALL 只追加 `PatrolCommand patrol = 17`、`HoldPosition hold_position = 18`、`AttackMoveCommand attack_move = 19` 三个变体（跳过 `reserved 11 to 16`），既有 tag 4–10、`reserved 11 to 16`、控制包字段编号、`GameplayCommand.oneof` 全部 MUST 一字不动。新增 3 个 message 字段编号只追加、尾部保留 `reserved`；`entity` 用 `uint64` 的 `value()`、`x` / `y` 用 `int64` 承载 Q47.16 整数原始值、`group` 用 `uint32`、`append` 用 `bool`；禁 map / 禁 float / 禁 double 继续适用。

`to_pb_kind` / `from_pb_kind` SHALL 对 `CommandKind` 全部 10 变体双向穷尽映射；canonical 约束（字段按编号升序、省略默认值、int64 负数补码 varint、unknown fields 不存储 / 不回显）MUST 对三新变体同样成立：`encode_commands` 两次结果字节一致、解码再编码一致、追加合法 unknown field 后解码再编码 MUST 回显原 canonical 字节（不回显 unknown）。

#### Scenario: 三新变体 canonical 往返

- **WHEN** 分别构造含 `HoldPosition` / `Patrol` / `AttackMove` 的 `CommandBatch` 并 `encode_commands` → `decode_commands` → 再编码
- **THEN** 两次编码字节一致、解码得到的 `Vec<Command>` 逐字段等于输入（含 `append` / `group` / 坐标原始值）、再编码字节等于原 canonical；追加字段号 1000 的合法 varint unknown field 后解码再编码 MUST 等于原 canonical 字节

#### Scenario: 既有 tag 与 reserved 一字不动

- **WHEN** 校验 proto schema 文本与 `GameplayCommand.oneof` 的 tag 4–64 / `reserved 14 to 32`
- **THEN** 既有编号与 `reserved` 段零改动、tag 65 仍未使用；新增内容只有 `Command.oneof` 的 17–19 与对应 message / 修订注释

### Requirement: PROTOCOL_VERSION 12 与旧 v11 拒绝（ADR 0005 §3）

`PROTOCOL_VERSION` SHALL 由 11 bump 到 12。`Packet::decode` MUST 在解码 payload 之前按版本拒绝 v11 包；relay MUST 对 v11 携带新命令字段的 Input 包回 `Reject("protocol version mismatch")`，新命令字段 MUST NOT 被静默当作 unknown field 丢弃后进入权威命令流。客户端 / relay / `w3-core` 侧版本号消费者 MUST 同步到 12，不留下 11 的硬编码断言。

#### Scenario: 旧 v11 携带新变体被拒于 payload 解码之前

- **WHEN** 构造版本号为 11、payload 携带 tag 17–19 新命令字段的 Input 包送入 `Packet::decode` 与 relay
- **THEN** `Packet::decode` 返回 `VersionMismatch { expected: 12, found: 11 }`、relay 回 `Reject`，payload 从未被解码、日志为空、权威状态零变化

#### Scenario: 联机 lockstep 与回放逐帧一致（R12.2 / R12.4）

- **WHEN** 两端点经 relay 收齐含三新命令的权威帧，同一脚本双 `RtsMatch` 逐帧 `apply_frame`，并把 `ResyncReplay` 帧批重放
- **THEN** 两端逐帧 `compute_state_hash()` / `capture_snapshot()` / `first_difference()` 一致、无 desync；回放逐帧哈希与原局一致、最终快照相等
