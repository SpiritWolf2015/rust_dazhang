## ADDED Requirements

### Requirement: openwar3 逐 code 语义键全量承接回归

系统 SHALL 以 `openwar3` 固定提交 `f66d2830` 的 `src/sim/spells.ts:1696` `SPELL_HANDLERS` 键（199 个四字符 rawcode 分派键，ADR 0001 允许的引擎自研逻辑常量）为只读对照基准，把键表按字母序稳定排列成编译期常量；MUST 断言每个键由本项目 `ABILITY_SEMANTICS` / `CODE_ACTION_SLOTS` / `CONDITIONAL_RULES` / `AURA_BUFF_SEMANTICS` / `WAVE_BUDGET_REENTRY_RULES` 静态表精确承接，且本项目语义表为该键表的超集；MUST NOT 复制 TypeScript 源文件、不引入依赖 / 子模块、不新增权威运行态字段、不 bump 三版本号。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004；`docs/references/UPSTREAM.md`「参考优先级」小节。

#### Scenario: 199 键全量承接

- **WHEN** 回归遍历 `OPENWAR3_SPELL_HANDLER_CODES` 并逐键调用 `code_id` 与静态表查表
- **THEN** 每键 MUST 命中至少一张静态表、键表 MUST 无重复且按字母序稳定排列，语义表命中项 MUST 与 `code_id` 值一致

#### Scenario: 超集与常量边界

- **WHEN** 回归核对本项目 `ABILITY_SEMANTICS` 对上游键的覆盖数
- **THEN** 覆盖数 MUST 不小于 199，且常量表 MUST NOT 含 `SPELL_HANDLERS` 之外的伪造键，不冻结任何上游数值真值

### Requirement: 反向验证与里程碑级文档同步诚实边界

系统 SHALL 以形态①反例元断言证明缺陷态必失败（缺表 / 伪造键 / 重复键），并 MUST 重跑 `cargo test -p w3-core --test determinism -- --nocapture` 与 `cargo fmt --all -- --check`；SHALL 按 `WC3-MELEE-RULES.md` §14 第 5 条与 `openspec/config.yaml` 的 `rules.tasks` 给出「规则文档同步」「移植文档同步」「源码分析同步」三类结论，MUST NOT 预填执行结论与验证数字、MUST NOT 把上游自述结论冒充本项目已验证事实；真窗口人工验收 / CI 双平台 / 双平台 golden hash 比对一律「待人工 / 待 VM」。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S1` / `S3` / `S4`；`CODEBUDDY.md §3 / §5 / §8 / §9 / §10`。

#### Scenario: 改坏验红

- **WHEN** 回归内构造未知 code / 伪造键 / 重复键三类局部反例
- **THEN** 反例 MUST 被承接 / 稳定序判据判红，修复态 MUST 通过，`determinism` MUST 全绿且三版本号仍 29

#### Scenario: 三类同步结论与人工验收不代签

- **WHEN** 收尾核对 `decision-memo.md` 三类同步小节与门禁输出
- **THEN** 每类结论 MUST 存在且非空、给出落盘去向或无需同步依据，三个知识库门禁与 `verify_all.py` 的 Python 部分 MUST 通过；CPU 回归 MUST NOT 写成「规则已完整实现 / 已人工验收」
