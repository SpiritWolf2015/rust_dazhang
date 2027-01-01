## ADDED Requirements

### Requirement: 房间电脑席位三档难度与会话扩码及 `LaunchConfig` 折入

系统 SHALL 让 `w3-client::RoomSlot` 承载与 `w3_core::AiDifficulty` 同口径的三档难度，`put_slot` / `read_slot` 会话描述符 MUST 扩码并让旧码显式失败、不静默降级；菜单 `launch_config()` MUST 把房间难度折进 `LaunchConfig.ai_difficulty`，沿用 `FrozenDefinitions::with_ai_difficulty` 的 `0xA1`+码段口径进 `defs_hash` / `content_hash` 内容身份、各端同源，双 AI 共用全对局难度档。难度属冻结开局输入，MUST NOT 新增权威运行态字段、MUST NOT 进入由 `SNAPSHOT_VERSION` 定义的快照（当前 29，经子 change 2 bump 30）之外的每帧运行态哈希、MUST NOT 冻结数值真值进编译期常量（`[待核]` 按 ADR 0004 运行时读本机合法导出表）。AI 决策 MUST 仍在 `w3-core` 既有 `run_ai` 接缝内、不注入联机 `CommandBatch`。业务规则 `R12.7` / `R12.2` / `R12.4` / `R9.3`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`openwar3/src/ui/playerSlots.ts:63-79`、`vera20k/src/net/lan_messages/setup.rs:163-169` 作只读对照。

#### Scenario: 三档难度与会话扩码同源

- **WHEN** 在房间两个电脑槽位均选「令人发狂」，经 `put_slot` 写入、`read_slot` 读出并构造 `LaunchConfig`
- **THEN** 三档 MUST 两两可区分、`put_slot` / `read_slot` 往返稳定、`LaunchConfig.ai_difficulty` 与 `with_ai_difficulty` 注入态一致，旧码 / 非法码 MUST 显式失败；`defs_hash` / `content_hash` 与两端同源（`R12.4` / `R9.3`）

#### Scenario: 冻结输入边界与决策源唯一

- **WHEN** 以三档分别推进到决策帧并对比未注入态
- **THEN** 难度只经 `FrozenDefinitions` 只读分派既有 `AiState` 日程字段、未注入态逐字节不变；联机 `CommandBatch` MUST 不含难度决策命令或脚本字节，不新增第二套随机流（`R12.7` / §0.3 T5）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「旧码被静默接受」「难度写成逐帧权威运行态」「注入未进 `defs_hash`」「菜单路径与会话码不一致」缺陷态
- **THEN** 对应回归 MUST 在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.4`），证据可重现
