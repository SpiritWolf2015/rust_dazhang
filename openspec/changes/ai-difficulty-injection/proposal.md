# Proposal

## Why

总纲 §2.2 要求把三档难度变成各端 `run_ai` 重算可读的同一输入。当前 `ai-difficulty-semantics` 只落了语义表，`FrozenDefinitions` 尚无难度注入口，`run_ai` 仍固定 `decision_period=10` 且中性回落只有 `Gather`，三档无法接入决策。业务规则 `R12.7` / `R12.2` / `R12.4`，1.0 范围 `S1`；ADR 0002 / 0004 / 0005；`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」；固定提交 `f66d2830`。阶段由既有 M6 承接，不新增里程碑编号。

## What Changes

- 依总纲 D3 规格门拍板**形态①「冻结定义层只读分派」**：在 `w3-core::FrozenDefinitions` 新增 `ai_difficulty: Option<AiDifficulty>`、`with_ai_difficulty()` builder 与 `ai_difficulty()` 只读 getter；非空时经 `compute_defs_hash` 追加独立编码段进 `defs_hash` / `content_hash` 快照头，空段与既有构造逐字节不变（沿用 `with_jass_scripts` / `with_ability_behaviors` 先例）。
- `run_ai` 既有接缝在注入态按 `difficulty_rule(code)` 查出的决策周期形状派生日程（只改已属权威态的 `AiState.next_decision_frame` / `decision_period`，复用四处同步），未注入态逐字节不变；决策链内容由子 change 3–8 逐个接入。
- 不新增权威运行态字段、不 bump 三版本号（`SNAPSHOT_VERSION` 仍 29）、不改 `w3-net` 协议 / `MeleeConfig`、不把难度决策命令注入联机 `CommandBatch`。
- 新增 CPU 回归：注入改变 `defs_hash` 与两端同源、未注入逐字节不变、三档日程形状稳定序、形态①反例元断言。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-difficulty`: 新增「三档难度的冻结定义注入与决策器只读消费」requirement。

## Impact

- 改 `crates/w3-core/src/gameplay.rs`（字段 / builder / getter / `compute_defs_hash`）、`crates/w3-core/src/sim_match_world.rs`（`run_ai` 只读消费），新增 `crates/w3-core/src/ai_difficulty_injection_tests.rs`（同模块外置）。
- 门禁：`cargo fmt --all`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py` 在 Debian13 VM 执行。
- 确定性：冻结输入非空时如实改变内容身份，未注入时 golden hash 不变；`AiState` 四处同步不变、不新增第二套随机流。
