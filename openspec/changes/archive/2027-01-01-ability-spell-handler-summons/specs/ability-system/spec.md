## ADDED Requirements

### Requirement: 召唤族逐 code 形状分类与精确查表

系统 SHALL 以 `openwar3` 固定提交 `f66d2830` 的 `src/sim/spells.ts:5202` / `:1231` 共享 helper 为只读对照，把召唤族 code 登记为按 code 字面量稳定序的 `SUMMON_RULES` 静态表，每项 MUST 带 `SummonShape` 六类形状之一（施法者位置 / 指定点 / 守卫 / 龙卷风 / 批量 / 解散），并提供 `summon_shape()` 精确查表与 `is_many()` 判据；MUST NOT 复制 TypeScript 源文件、不新增权威运行态字段、不进状态哈希 / 快照、不 bump 三版本号、不冻结数值真值。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004。

#### Scenario: 稳定序与精确查表

- **WHEN** 回归遍历 `SUMMON_RULES` 并调用 `summon_shape`
- **THEN** 表 MUST 无重复、按 code 字面量稳定序，每 code MUST 命中唯一形状，未知 code MUST 显式回落 `None`

#### Scenario: 形状分区

- **WHEN** 回归核对守卫类 `Aeye` / `Ahwd` / `Asta` 与 `ANto` / `AOwd` 的形状
- **THEN** 守卫类 MUST 恰为 3 条、`ANto` MUST 为龙卷风、`AOwd` MUST 为指定点，且 `is_many` 只对批量形状为真

