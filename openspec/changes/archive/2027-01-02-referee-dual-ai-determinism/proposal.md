# Proposal

## Why

总纲 `tasks.md` §2.8 要求把子 change 1–7 的形态收进一条确定性回归：逐帧哈希 / 快照 / `first_difference()` / golden hash、随机种族四族回归与形态①反例元断言。`CODEBUDDY.md §5` 规定涉及 `w3-core` 权威状态 / 帧序 / 命令排序 / 状态哈希或快照的新增 / 修改回归 MUST 证明缺陷态会失败、修复后通过，仅「全绿」不构成验证。业务规则 `R12.7` / `R12.2` / `R12.4` / `R10.5` / `R9.3`，1.0 范围 `S1`；ADR 0002 / 0004 / 0005；`UPSTREAM.md` 矩阵 T1 / T4 / T5 / T6 / T7 与「参考优先级」；固定提交 `305ea3a75` / `f66d2830`。阶段由既有 M6 之后的联机房间收口承接（P0–P5 已归档）。

## What Changes

- 新增「裁判 + 双 AI」同源两端逐帧 `compute_state_hash()` / `capture_snapshot()` / `first_difference()` / golden hash 一致回归，含中途快照恢复从 N+1 继续。
- 随机种族四族形态回归：`defs_hash` / `content_hash` 两端同源、注入值只改内容身份、未注入态中性回落逐字节不变；`bypassFog` 只读知识门不退化。
- 形态①反例元断言 / A-B 改坏验红：多目标四处同步漏项、AI 决策注入帧流、第二套随机流、派生未进 `defs_hash`、观战反写权威状态五类缺陷态验红。
- 重跑 `cargo test -p w3-core --test determinism -- --nocapture` 与工作区回归；不新增权威运行态字段、不再 bump 三版本号、不改黄金值口径之外的既有基线。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`：新增「裁判双 AI 逐帧确定性与随机种族四族回归验收」requirement；不改既有 requirement 语义。

## Impact

- 改 `crates/w3-core/tests/determinism.rs` 与新增同模块外置 `*_tests.rs` 回归；不改 `crates/w3-core/src/` 权威状态 / 哈希 / 快照字段集合。
- 文档：三类同步结论按口径登记在 `decision-memo.md`；本批只成文，不触及 `crates/**` / `docs/**`，不改主 specs 正文（由子 change 归档时合并）。
- 门禁：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py` 在 Debian13 VM 执行并回传结论。
- 确定性契约与资产合规：只新增 / 修改回归与测夹具，不改权威状态 / 帧序 / 命令排序 / 哈希编码 / 快照字段集合；`SNAPSHOT_VERSION`（当前 29，本批由子 change 2 bump 30）与三版本号不再变化，`w3-content` 原始 `f64` 坐标仍不进快照 / 哈希；遵守 ADR 0001 零资产边界，不含 MPQ 派生数据 / 真实导出 JSON / 任何游戏资产。
