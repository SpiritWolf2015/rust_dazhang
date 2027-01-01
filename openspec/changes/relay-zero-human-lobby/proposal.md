# Proposal

## Why

总纲 `tasks.md` §2.6：relay `human_players=0` 显式拒绝 `invalid melee player count: value=0 expected=1|2`，承接子 change 1 的零真人席位表与子 change 5 的裁判只读形态，需要 relay 大厅 / 观战令牌 / 启动期限 / 帧 0 封存。业务规则 `R12.7` / `R12.2` / `R12.4` / `R12.1` / `R10.5`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`UPSTREAM.md` 矩阵 T1 / T4 / T5 / T6 / T7 与「参考优先级」；固定提交 `305ea3a75` / `f66d2830`。阶段由既有 M6 之后的联机房间收口承接（P0–P5 已归档）。

## What Changes

- `MeleeRelay` / `Lobby::with_capacity(0)` 支持零真人，移除 `human_players=0` 的显式拒绝、其它非法值仍显式失败。
- 观战令牌与启动期限只承载只读接收者登记；裁判 / 观战者不占权威席 / 不绑定本席 / 不提交输入 / 不产生 checksum。
- 冻结开局只封存一次完整帧 0；帧 0 之后联机命令帧流只承载真人命令、不含 AI 决策或脚本字节、不新增第二套命令队列 / 随机流。
- 不新增权威运行态字段、不 bump 三版本号（归子 change 2 统一处理）；新增 CPU 回归：零真人大厅、观战令牌只读、帧 0 封存一次、形态①反例元断言。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`：新增「零真人 relay 大厅与观战令牌及帧 0 封存」requirement；不改既有 requirement 语义。

## Impact

- 改 `crates/w3-relay/`（`MeleeRelay` / `Lobby::with_capacity`）、`crates/w3-net/` 观战令牌 / 启动期限 / 帧 0 封存接线，新增同模块外置 `*_tests.rs`；不改 `crates/w3-core/` 权威状态。
- 文档：三类同步结论按口径登记在 `decision-memo.md`；本批只成文，不触及 `crates/**` / `docs/**`，不改主 specs 正文（由子 change 归档时合并）。
- 门禁：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py` 在 Debian13 VM 执行并回传结论。
- 确定性契约与资产合规：零真人大厅与观战令牌属会话 / 传输层身份，不进 FNV-1a 状态哈希、不进由 `SNAPSHOT_VERSION` 定义的快照（当前 29，经子 change 2 bump 30）、不新增权威运行态字段或随机流；`W3N1` 25 字节帧头与 protobuf payload 契约（ADR 0005）不变、命令仍按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序；遵守 ADR 0001 零资产边界，不含 MPQ 派生数据 / 真实导出 JSON / 任何游戏资产。
