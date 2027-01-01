# Proposal

## Why

总纲 `tasks.md` §2.1 要求把「房主裁判位 + 2 个令人发狂电脑」的房间形态落到协议层：当前 `MeleeConfig::new` 只接受 `human_count` 1|2、`roles` 仅 `[Human, Ai]` / `[Human, Human]`（`crates/w3-net/src/melee.rs:81-92`），relay `human_players=0` 显式拒绝（子 change 6 承接），零真人席位表尚无同源校验。业务规则 `R12.7` / `R12.2` / `R12.4` / `R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`docs/references/UPSTREAM.md` 矩阵 T1 / T4 / T5 / T6 / T7 与「参考优先级」；固定提交 `vera20k 305ea3a75`、`openwar3 f66d2830`。阶段由既有 P0–P5 已归档基线之上的 M6 联机房间收口承接，不新增里程碑编号。

## What Changes

- `MeleeConfig::new(0)` 产出 `[Ai, Ai]` 双 AI 席位表，新增 `ai_targets()` 返回稳定 `PlayerId` 序的有序多目标；`digest_input` / `parse_welcome_melee` / `ReadyClaim::new` / `validate` 走同一值域校验，旧非法值显式拒绝、不静默降级。
- **BREAKING（协议值域）**：零真人数成为 Welcome 描述符合法值域；`PROTOCOL_VERSION` 的 29→30 bump 与三版本号全套、golden hash 重取统一归子 change 2 `ai-multi-target-authority` 处理，本 change 只改席位表与同源校验，不自行 bump。
- AI 决策仍落在 `w3-core` 既有 `run_ai` 各端重算接缝内，MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流；裁判客户端只经既有帧流只读消费。
- 新增 CPU 回归：零真人数席位表稳定序、摘要 / Welcome / Ready / validate 同源、非法值显式失败、形态①反例元断言。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`：新增「协议零真人数 `[Ai, Ai]` 席位表与同源校验」requirement；不改既有 requirement 语义。

## Impact

- 改 `crates/w3-net/src/melee.rs`（`MeleeConfig` / `digest_input` / `parse_welcome_melee` / `ReadyClaim` / `validate`），新增同模块外置回归 `*_tests.rs`；不改 `crates/w3-core/` 权威状态、不 bump 三版本号。
- 文档：三类同步结论按口径登记在 `decision-memo.md`；本批只成文，不触及 `crates/**` / `docs/**`，不改主 specs 正文（由子 change 归档时合并）。
- 门禁：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py` 在 Debian13 VM 执行并回传结论。
- 确定性契约与资产合规：零真人席位表是冻结开局输入，不新增权威运行态字段、不进每帧 `compute_state_hash()`、不改由 `SNAPSHOT_VERSION` 定义的快照（当前 29）与恢复 / `first_difference()` 集合；30 Hz 整数帧、稳定命令排序、FNV-1a 状态哈希不变；遵守 ADR 0001 零资产边界，不含 MPQ 派生数据 / 真实导出 JSON / 任何游戏资产。
