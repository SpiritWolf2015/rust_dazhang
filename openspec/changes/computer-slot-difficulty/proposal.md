# Proposal

## Why

总纲 `tasks.md` §2.3：当前 `RoomSlot` 无难度字段（`crates/w3-client/src/menu/state.rs:127-134`）、菜单路径 `ai_difficulty: None`（`menu/state.rs:864`），`put_slot` / `read_slot` 会话描述符未扩码（`menu/session.rs:351-402`），三档难度虽已由 `ai-difficulty-injection` 在冻结定义层落地，房间选「令人发狂」仍无法折进对局。业务规则 `R12.7` / `R12.2` / `R12.4` / `R9.3`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`UPSTREAM.md` 矩阵 T1 / T4 / T5 / T6 / T7 与「参考优先级」；固定提交 `f66d2830` / `305ea3a75` / `18b7a70`。阶段由既有 M6 之后的联机房间收口承接（P0–P5 已归档），不新增里程碑编号。

## What Changes

- `RoomSlot` 增三档难度（与 `w3_core::AiDifficulty` 同口径），`put_slot` / `read_slot` 会话描述符扩码、旧码显式拒绝。
- 菜单 `launch_config()` 折进 `LaunchConfig.ai_difficulty`；沿用 `FrozenDefinitions::with_ai_difficulty` 的 `0xA1`+码段口径，双 AI 共用全对局难度档、各席独立档留后续扩展。
- 不新增权威运行态字段、不 bump 三版本号（归子 change 2 统一处理）、不改 `w3-net` 协议字段、不把难度决策命令注入联机 `CommandBatch`。
- 新增 CPU 回归：三档扩码往返、旧码显式失败、`defs_hash` / `content_hash` 同源、形态①反例元断言。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`：新增「房间电脑席位三档难度与会话扩码及 `LaunchConfig` 折入」requirement；不改既有 requirement 语义。

## Impact

- 改 `crates/w3-client/src/menu/state.rs`（`RoomSlot` / `launch_config()`）、`crates/w3-client/src/menu/session.rs`（`put_slot` / `read_slot` 扩码），新增同模块外置 `*_tests.rs`；不改 `crates/w3-core/` 权威状态。
- 文档：三类同步结论按口径登记在 `decision-memo.md`；本批只成文，不触及 `crates/**` / `docs/**`，不改主 specs 正文（由子 change 归档时合并）。
- 门禁：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py` 在 Debian13 VM 执行并回传结论。
- 确定性契约与资产合规：难度属冻结开局输入，非空才追加 `defs_hash` 编码段、空段逐字节不变；不新增权威运行态字段、不改由 `SNAPSHOT_VERSION` 定义的快照（当前 29，经子 change 2 bump 30）与 FNV-1a 运行态哈希集合；数值真值 `[待核]` 运行时读本机合法导出表、不冻结编译期常量；遵守 ADR 0001 零资产边界，不含 MPQ 派生数据 / 真实导出 JSON / 任何游戏资产。
