# Proposal

## Why

总纲 `tasks.md` §2.5：`ObserverMode::Referees` 未接线、UI 显式标注「未接线」（`crates/w3-client/src/menu/ui.rs:340-353`、`crates/w3-client/src/melee/lan_launch.rs:264-265`），`ROOM_SLOTS=2` 且 `can_start()` 要求本席 `Open`（`crates/w3-client/src/menu/state.rs:15,820-824`），房主无法只观战让两个 AI 对战。业务规则 `R12.7` / `R12.5` / `R12.2` / `R12.4` / `R10.5` / `R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`UPSTREAM.md` 矩阵 T1 / T4 / T5 / T6 / T7 与「参考优先级」；固定提交 `f66d2830` / `305ea3a75`。阶段由既有 M6 之后的联机房间收口承接（P0–P5 已归档）。

## What Changes

- `ObserverMode::Referees` 接线为房主裁判位形态，`can_start()` 放宽为按非观战参战席位（两 AI）判据。
- 观战客户端不绑定本席 / 不提交输入 / 不产生 checksum，只经既有帧流只读消费；`bypassFog` 只作基于权威迷雾分槽的只读知识门。
- 不新增权威运行态字段、不 bump 三版本号（归子 change 2）、不另立迷雾网格、不改 `w3-core` 权威状态集合；AI 决策仍由 `run_ai` 各端重算。
- 新增 CPU 回归：裁判位可开局、观战只读链路、迷雾权威分槽不退化、形态①反例元断言。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`：新增「房主裁判位只读观战与 `can_start` 放宽」requirement；不改既有 requirement 语义。

## Impact

- 改 `crates/w3-client/src/menu/state.rs`（`can_start()`）、`crates/w3-client/src/menu/ui.rs`、`crates/w3-client/src/melee/lan_launch.rs`（`ObserverMode::Referees` 接线 / 只读帧消费），新增同模块外置 `*_tests.rs`；不改 `crates/w3-core/` 权威状态。
- 文档：三类同步结论按口径登记在 `decision-memo.md`；本批只成文，不触及 `crates/**` / `docs/**`，不改主 specs 正文（由子 change 归档时合并）。
- 门禁：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py` 在 Debian13 VM 执行并回传结论。
- 确定性契约与资产合规：裁判观战是表现层只读消费，不进 FNV-1a 状态哈希、不进由 `SNAPSHOT_VERSION` 定义的快照（当前 29，经子 change 2 bump 30）、不新增权威运行态字段；迷雾 / 视野仍为按玩家视角分槽的权威状态，`bypassFog` 不反写、不另立网格；30 Hz 整数帧与稳定命令排序不变；遵守 ADR 0001 零资产边界，不含 MPQ 派生数据 / 真实导出 JSON / 任何游戏资产。
