# ai-difficulty Specification

## Purpose

TBD - created by archiving change ai-difficulty-semantics. Update Purpose after archive.

## Requirements

### Requirement: 三档难度确定性语义表与精确查表

系统 SHALL 以 `openwar3` 固定提交 `f66d2830` 的 `src/ai/ids.ts:383-385`（`MELEE_NEWBIE=1` / `MELEE_NORMAL=2` / `MELEE_INSANE=3`）、`:402`（`INSANE_HARVEST_FACTOR=2`）、`docs/melee-ai.md:221-266`（The difficulty spread）、`src/ai/aiPlayer.ts:352`（`bypassFog`）、`:726`（`setBuildUpgr` easy 只研 1 级）与 `src/ai/index.ts:37-40,366-369`（newbie 波延迟 / 波间隔 / 扩张耐心）为只读对照，在 `w3-core` 提供三档枚举 `AiDifficulty`、`DIFFICULTY_RULES` 静态表与 `difficulty_rule()` / `script_guard()` / `engine_privilege()` 精确查表判据；MUST 按难度码稳定序、无重复，未知难度码 MUST NOT 命中，MUST 把「Easy 全在脚本守卫、Insane 全在引擎特权、Normal 是两者皆无」表达为可查询语义而非散落 if；MUST NOT 复制 TypeScript 源文件、不新增权威运行态字段、不进状态哈希 / 快照、不 bump 三版本号、不冻结数值真值（ADR 0004，倍率 / 波次帧 / 耐心次数为 `[待核]` 合成中性形状）。业务规则 `R12.7` / `R12.2` / `R12.4`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004；`docs/references/UPSTREAM.md`「参考优先级」。

#### Scenario: 稳定序与精确查表

- **WHEN** 回归遍历 `DIFFICULTY_RULES` 并按难度码调用 `difficulty_rule()` / `difficulty_code()` 查表
- **THEN** 三档 MUST 恰各一条、按难度码稳定升序、无重复，未知难度码 MUST 返回 `None`，三档码 MUST 与上游常量数值一致

#### Scenario: 脚本守卫与引擎特权分账

- **WHEN** 对三档分别调用 `script_guard()` 与 `engine_privilege()`
- **THEN** `Newbie` MUST 仅命中脚本守卫、`Insane` MUST 仅命中引擎特权、`Normal` MUST 两者皆不命中，且 newbie 升级上限 / 首波延迟 / 波间隔 / 扩张耐心与 insane 采集倍率分子分别可由查表读出

#### Scenario: 形态①反例元断言

- **WHEN** 故意构造缺表 / 重复 / 错序 / 越权回落 / 伪造难度码的缺陷态
- **THEN** 对应回归 MUST 验红，修复态 MUST 通过，`CODEBUDDY.md §5` 形态①反向验证成立

### Requirement: 三档难度的冻结定义注入与决策器只读消费

系统 SHALL 在 `w3-core::FrozenDefinitions` 提供 `with_ai_difficulty()` 纯新增构造路径与 `ai_difficulty()` 只读 getter，把三档难度（复用 `ai_difficulty_rules::AiDifficulty`）作为**冻结输入**注入；非空时 MUST 经 `compute_defs_hash` 追加独立编码段进 `defs_hash` / `content_hash` 快照头，空段 MUST 与既有构造逐字节不变（沿用 `with_jass_scripts` / `with_ability_behaviors` 先例，ADR 0004）。`run_ai` MUST 从 `defs` 只读消费难度，在注入态按 `difficulty_rule(code)` 的稳定形状派生 `AiState` 既有日程字段（`decision_period` / `next_decision_frame`，复用四处同步），未注入态 MUST 逐字节不变；MUST NOT 新增权威运行态字段、不 bump 三版本号、不改 `w3-net` 协议 / `MeleeConfig`、不把难度决策命令注入联机 `CommandBatch`、不新增第二套随机流。业务规则 `R12.7` / `R12.2` / `R12.4`，1.0 范围 `S1`；ADR 0002 / 0004 / 0005；`docs/references/UPSTREAM.md`「参考优先级」；`openwar3/src/ai/index.ts:138,145`、`openwar3/src/game/rts.ts:1401,1465` 落席时传入难度的冻结输入形状作只读对照。

#### Scenario: 冻结输入内容与两端同源

- **WHEN** 用 `with_ai_difficulty()` 分别注入三档并计算 `defs_hash`
- **THEN** 三档 hash MUST 两两不同、与未注入态不同，同档重复注入 MUST 逐字节一致；两端以同一冻结定义构造 `RtsMatch` MUST 同源

#### Scenario: 未注入中性回落逐字节不变

- **WHEN** 不调用 builder 构造 `FrozenDefinitions` 并推进 `run_ai`
- **THEN** `defs_hash` / `content_hash` / golden hash 与既有基线一致，日程仍为 `SetAi` 的 `decision_period=10`，中性 `Gather` 回落逐字节不变

#### Scenario: 三档日程形状与形态①反例

- **WHEN** 注入三档后推进到决策帧并刻意构造「注入未进哈希 / 日程不稳定序 / 未注入态被改写」缺陷态
- **THEN** 三档日程形状 MUST 按难度码稳定序、无重复且可被 `first_difference()` 诊断；缺陷态回归 MUST 验红、修复态通过（`CODEBUDDY.md §5` 形态①）
