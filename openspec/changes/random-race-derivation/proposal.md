# Proposal

## Why

总纲 `tasks.md` §2.4：`Race` 只有四族、`race_code` 编 1–4（`crates/w3-client/src/menu/session.rs:351-368`），用户本轮要求「2 个 AI 电脑都选随机种族」。参考对照报告已更正：参考项目**给出**「一次派生、已解析形态跨线」机制锚（`openwar3/src/net/lobbySetup.ts:509-559` 的 `RACES ARE ROLLED HERE, on the host` / `buildStart`、`vera20k/.../setup.rs:171-199` 「Slot values are the already-resolved getter outputs」），`Math.random()` 实现不采用，仅本项目 `seed` + 席位具体派生算法属参考缺口。业务规则 `R12.7` / `R12.2` / `R12.4` / `R9.3`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`UPSTREAM.md` 矩阵 T1 / T4 / T5 / T6 / T7 与「参考优先级」；固定提交 `f66d2830` / `305ea3a75`。阶段由既有 M6 之后的联机房间收口承接（P0–P5 已归档）。

## What Changes

- `Race::Random` 增会话码 `race_code=5`，`put_slot` / `read_slot` 只追加扩码、旧 1–4 码与非法码显式区分。
- 实际种族由 `MeleeOpening.seed` 冻结 seed + 席位号经纯整数确定性派生，各端同源、进 `defs_hash` / `content_hash` 内容身份与 Welcome / Ready 摘要核对；已解析形态一次派生、下游只接具体族。
- MUST NOT 新增第二套随机流 / 按墙钟或本机状态决定 / 按各端本地 RNG 决定；不新增权威运行态字段、不 bump 三版本号（归子 change 2）、不把 Random 值作为逐帧联机命令发送；数值真值 `[待核]` 运行时读本机合法导出表、不冻结编译期常量。
- 新增 CPU 回归：四族 + Random 派生稳定序、两端同源、会话码 5、「绝不借 `Math.random()`」形态①反例元断言。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`：新增「随机种族会话码 5 与冻结 seed + 席位纯整数确定性派生」requirement；不改既有 requirement 语义。

## Impact

- 改 `crates/w3-client/src/menu/session.rs`（`Race` / `race_code` / 会话扩码）、开局装配派生 helper 与 `crates/w3-net/src/melee.rs` 的 Welcome / Ready 摘要同源校验，新增同模块外置 `*_tests.rs`。
- 文档：三类同步结论按口径登记在 `decision-memo.md`；本批只成文，不触及 `crates/**` / `docs/**`，不改主 specs 正文（由子 change 归档时合并）。
- 门禁：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py` 在 Debian13 VM 执行并回传结论。
- 确定性契约与资产合规：派生是冻结开局输入，只改变 `defs_hash` / `content_hash` 内容身份，不新增权威运行态字段、不进每帧 `compute_state_hash()`、不改由 `SNAPSHOT_VERSION` 定义的快照（当前 29，经子 change 2 bump 30）与恢复 / `first_difference()` 集合；不新增随机流、只读既有 match-owned 主 LCG 当前值、不推进；遵守 ADR 0001 零资产边界，不含 MPQ 派生数据 / 真实导出 JSON / 任何游戏资产。
