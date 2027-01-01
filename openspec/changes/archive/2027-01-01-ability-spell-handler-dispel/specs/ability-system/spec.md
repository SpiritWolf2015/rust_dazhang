## ADDED Requirements

### Requirement: 驱散族逐 code 语义与 buff 存活判据

系统 SHALL 以 `openwar3` 固定提交 `f66d2830` 的 `src/sim/spells.ts:1303` `DISPEL_CODES` 与 `:1352-1356` `survivesDispel` 为只读对照，把五个驱散族基 code 与八个 `api.dispel` 调用点登记为按 code 字面量稳定序的编译期常量；MUST 提供 `survives_dispel()` 纯函数判据（`undispellable` / AURA / 冰霜减速 / STUN 四类存活、`untilHealed` Sanctuary 成对眩晕为唯一例外）与精确查表函数；MUST NOT 复制 TypeScript 源文件、不新增权威运行态字段、不进状态哈希 / 快照、不 bump 三版本号、不冻结数值真值。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004；`docs/references/UPSTREAM.md`「参考优先级」小节。

#### Scenario: 稳定序与精确查表

- **WHEN** 回归遍历 `DISPEL_CODES` / `DISPEL_CALL_SITES` 并调用 `is_dispel_code` / `is_dispel_call_site`
- **THEN** 两表 MUST 无重复、按 code 字面量稳定序，驱散族 code MUST 同时是调用点，未知 code MUST NOT 命中

#### Scenario: 四类存活与例外

- **WHEN** 对 `DispelSurvivor` 五种取值调用 `survives_dispel`
- **THEN** 四类 MUST 存活、`UntilHealedSanctuary` MUST 不存活，且结论与上游 `survivesDispel` 一致

