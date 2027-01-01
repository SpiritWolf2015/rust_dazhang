# Proposal

## Why

用户 2027-01-01 拍板按 `openwar3` 源码设计完整实现简单 / 中等 / 令人发狂三档电脑 AI，伞 change `ai-computer-full-completion-milestone` §2.1 指定本子 change 先落地三档难度的确定性语义表。当前 `w3-core` 只有 `AiState` 的零或一个目标与单条 `Gather` 回落，没有难度枚举、没有 easy 脚本守卫与 insane 引擎特权的分账，三档无法表达。业务规则 `R12.7` / `R12.2` / `R12.4`，1.0 范围 `S1`；ADR 0002 / 0004；`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」；固定提交 `f66d2830`。阶段定位沿用 1.0 玩法收口，不新增里程碑编号。

## What Changes

- 在 `w3-core` 新增 `ai_difficulty_rules.rs` 与同模块外置 `ai_difficulty_rules_tests.rs`：三档难度枚举 `AiDifficulty`（`Newbie` / `Normal` / `Insane`）、与 `openwar3/src/ai/ids.ts:383-385` 同名的难度码常量、`DIFFICULTY_RULES` 静态表（难度码 / 名称 / 是否脚本守卫 / 是否引擎特权 / newbie 首波延迟帧 / 波间隔帧 / 升级上限 / 扩张耐心次数 / 采集收益倍率分子）、`difficulty_rule()` 精确查表、`script_guard()` 与 `engine_privilege()` 纯函数判据。
- 数值一律以**合成中性形状**登记为编译期语义常量（不冻结玩法数值真值），真值由 ADR 0004 运行时读本机合法导出表注入；`INSANE_HARVEST_FACTOR=2` 一类社区经验值标 `[待核]`，不冒充本机核定真值。
- 新增 CPU 回归：稳定序与精确查表、三档语义分层覆盖、形态①反例元断言（缺表 / 重复 / 错序 / 越权回落 / 伪造难度码必失败）。
- 不新增权威运行态字段、不进状态哈希 / 快照、不 bump 三版本号、不改 `run_ai` 既有中性回落路径（逐字节不变）。

## Capabilities

### New Capabilities

- `ai-difficulty`: 三档电脑玩家难度的确定性语义、脚本守卫与引擎特权分账、精确查表判据。

### Modified Capabilities

（无）

## Impact

- 新增 `crates/w3-core/src/ai_difficulty_rules.rs` / `ai_difficulty_rules_tests.rs`，`lib.rs` 加 `pub mod` 与必要重导出；不复制 `openwar3` TypeScript 源文件、不引入依赖 / 子模块。
- 门禁：`cargo fmt --all`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py` 在 Debian13 VM 执行。
- 确定性：本批只加纯函数静态表，不改变 `run_ai` 决策与权威状态，ADR 0002 契约与 golden hash 不受影响。
