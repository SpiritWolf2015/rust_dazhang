# Proposal

## Why

总纲 `tasks.md` §2.7：子 change 1 的 `[Ai, Ai]` 席位表与子 change 2 的多目标权威态需要在开局批落地为两条 `SetAi`，`lan_launch` / `war3_lan` 房间路径尚未接线双 AI 开局；既有 `SetAi` 单目标校验与「联机窗口不注入 AiScript」判据（`openspec/specs/ai-player-lockstep/spec.md:125-147`）需扩展到两席而不破坏稳定排序。业务规则 `R12.7` / `R12.2` / `R12.4` / `R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`UPSTREAM.md` 矩阵 T1 / T4 / T5 / T6 / T7 与「参考优先级」；固定提交 `f66d2830` / `305ea3a75`。阶段由既有 M6 之后的联机房间收口承接（P0–P5 已归档）。

## What Changes

- 冻结开局批在帧 0 一次性携带两条 `SetAi`（不同 `player_id`、稳定 `ExecuteFrame` / `PlayerId` / `Sequence`）。
- `lan_launch` / `war3_lan` 房间路径接线，把两条命令与已解析种族 / 难度 / seed 的冻结开局身份同源装配；沿用既有 `SetAi` 目标校验与 `validate_gameplay_command`。
- 不新增第二套 AI 决策源 / 随机流、不把 AI 决策注入联机 `CommandBatch` / 回放字节、不绕过 `step()` 旁路写入；不 bump 三版本号（归子 change 2）。
- 新增 CPU 回归：两条 `SetAi` 稳定序、错席关闭不影响他席、决策源唯一、回放一致、形态①反例元断言。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`：新增「双 AI 开局批两条 `SetAi` 与房间路径接线」requirement；不改既有 requirement 语义。

## Impact

- 改 `crates/w3-client/src/melee/lan_launch.rs`、`crates/w3-client/src/menu/session.rs` / `war3_lan` 房间路径与 `crates/w3-core/src/sim_match_world.rs` 的 `set_ai` 既有接缝，新增同模块外置 `*_tests.rs`。
- 文档：三类同步结论按口径登记在 `decision-memo.md`；本批只成文，不触及 `crates/**` / `docs/**`，不改主 specs 正文（由子 change 归档时合并）。
- 门禁：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py` 在 Debian13 VM 执行并回传结论。
- 确定性契约与资产合规：开局批两条 `SetAi` 是冻结开局身份、按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序，不新增权威运行态字段（多目标四处同步由子 change 2 承接）、不进 `SNAPSHOT_VERSION`（当前 29，本批由子 change 2 bump 30）之外的哈希 / 快照集合；不新增随机流、不改 30 Hz 帧阶段；遵守 ADR 0001 零资产边界，不含 MPQ 派生数据 / 真实导出 JSON / 任何游戏资产。
