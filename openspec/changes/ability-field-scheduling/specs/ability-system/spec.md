## ADDED Requirements

### Requirement: 持续场与波次整数帧调度形状分类与精确查表

系统 SHALL 以 `openwar3/src/sim/world.ts:23092,23114,23136-23141,23368,23449,23506`（`addSpellFieldInternal` / `areaEffectAffects` / `tickSpellFields` / `landWave`） 为只读对照，把持续场 / 波次的整数帧调度形状登记为按 code 字面量稳定序的 `FIELD_TICK_SHAPES` 静态表，每项 MUST 带 `FieldTickShape` 形状之一，并提供 `field_tick_shape()` 精确查表（缺表显式回落）；MUST NOT 复制 TypeScript 源文件、不新增权威运行态字段、不进状态哈希 / 快照、不 bump 三版本号、不冻结数值真值。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004；`docs/references/UPSTREAM.md`「参考优先级」小节。

#### Scenario: 稳定序与精确查表

- **WHEN** 回归遍历 `FIELD_TICK_SHAPES` 并调用 `field_tick_shape`
- **THEN** 表 MUST 无重复、按 code 字面量稳定序，每个 code MUST 命中唯一形状，未知 code MUST 显式回落 `None`

#### Scenario: 形状分区

- **WHEN** 回归核对表中形状集合
- **THEN** 至少两类形状 MUST 有代表键，且结论为 `[取舍]` 本项目回归夹具口径、不冒充上游语义真值一一对应

### Requirement: 反向验证与三类文档同步诚实边界

系统 SHALL 以形态①反例元断言证明缺陷态必失败（缺表 / 重复），并 MUST 重跑 `determinism` 与 `cargo fmt --all -- --check`；SHALL 按 `WC3-MELEE-RULES.md` §14 第 5 条与 `openspec/config.yaml` 的 `rules.tasks` 给出三类同步结论，MUST NOT 预填执行结论与验证数字、MUST NOT 把上游自述结论冒充本项目已验证事实。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S1` / `S3` / `S4`；`CODEBUDDY.md §3 / §5 / §8 / §9 / §10`。

#### Scenario: 改坏验红与 determinism

- **WHEN** 回归构造未知 code / 重复 code 反例
- **THEN** 反例 MUST 被判据判红、修复态 MUST 通过，`determinism` MUST 全绿且三版本号仍 29

#### Scenario: 三类同步与人工验收不代签

- **WHEN** 收尾核对三类同步小节与门禁输出
- **THEN** 每类结论 MUST 存在且非空、三个知识库门禁与 `verify_all.py` 的 Python 部分 MUST 通过；CPU 回归 MUST NOT 写成「规则已完整实现 / 已人工验收」
