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
