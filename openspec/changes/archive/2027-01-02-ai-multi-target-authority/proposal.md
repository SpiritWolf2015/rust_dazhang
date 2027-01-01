# Proposal

## Why

总纲 `tasks.md` §2.2 与 `design.md` D2 指定本 change 为唯一允许 bump 三版本号的批次：当前 `AiState.target: Option<PlayerId>` 是「零或一个 AI 目标」承重设计（`crates/w3-core/src/gameplay.rs:1806-1817`），快照 / 恢复 / `first_difference()` 与 `SNAPSHOT_VERSION` 29 均按单目标集合组织（`crates/w3-core/src/snapshot.rs:147-153,288`）；主 `openspec/specs/ai-player-lockstep/spec.md:22-24` 明文「AI 目标 SHALL 是零或一个非中立 PlayerId / 快照·模拟·协议版本升为 18」与本形态正面冲突，MUST 以 `## MODIFIED Requirements` 就地收口。业务规则 `R12.7` / `R12.2` / `R12.4` / `R10.5`，1.0 范围 `S1`；ADR 0002 / 0004 / 0005；`UPSTREAM.md` 矩阵 T1 / T4 / T5 / T6 / T7 与「参考优先级」；固定提交 `f66d2830` / `305ea3a75`。阶段由既有 M6 之后的联机房间收口承接（P0–P5 已归档），不新增里程碑编号。

## What Changes

- `AiState` 扩为按稳定 `PlayerId` 序的多目标权威态，四处同步：FNV-1a 状态哈希、`Snapshot.gameplay.ai` / `restore_snapshot()`、`AiState::first_difference()` 独立诊断名。
- **BREAKING**：`PROTOCOL_VERSION` / `SNAPSHOT_VERSION` / `SIM_VERSION` 29→30 全套、`ContentHashSchema` 口径、旧版本显式拒绝；golden hash 按新实现连跑两次实跑重取，反向验证改坏验红。
- **MODIFIED 收口主 spec**：以 `## MODIFIED Requirements` 就地更新主 `openspec/specs/ai-player-lockstep/spec.md` 的「零或一个目标」→ 多目标与 v18 → v30 措辞，原样保留该 requirement 既有 2 个 `#### Scenario:` 标题以满足归档 scenario balance 校验。
- 两 AI 日程沿用单一 `next_decision_frame` / `decision_period` + 稳定席位序；决策仍在 `w3-core` 既有 `run_ai` 各端重算，MUST NOT 注入联机 `CommandBatch` / 回放字节、不新增第二套随机流、不按墙钟补帧。
- 新增 CPU 回归：多目标四处同步、版本拒绝、golden hash 两跑一致、形态①反例元断言（改坏验红）。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`：新增「多 AI 目标权威态四处同步与三版本号 29→30 全套」requirement；不改既有 requirement 语义。

## Impact

- 改 `crates/w3-core/src/gameplay.rs`（`AiState` / 哈希 / `first_difference()`）、`crates/w3-core/src/snapshot.rs`（`SNAPSHOT_VERSION` / `Snapshot.gameplay.ai` / `restore_snapshot()`）、三版本号常量与 `crates/w3-core/tests/determinism.rs`，新增同模块外置 `*_tests.rs`。
- 文档：三类同步结论按口径登记在 `decision-memo.md`；本批只成文，不触及 `crates/**` / `docs/**`，不改主 specs 正文（由子 change 归档时合并）。
- 门禁：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py` 在 Debian13 VM 执行并回传结论。
- 确定性契约与资产合规：这是本批唯一允许 bump 三版本号的批次；新增权威字段 MUST 同时进入 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照（当前 29，本批 bump 30）、恢复与 `AiState::first_difference()` 独立诊断名；`w3-content` 原始 `f64` 坐标仍不进快照 / 哈希，命令仍按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序；遵守 ADR 0001 零资产边界，不含 MPQ 派生数据 / 真实导出 JSON / 任何游戏资产。
