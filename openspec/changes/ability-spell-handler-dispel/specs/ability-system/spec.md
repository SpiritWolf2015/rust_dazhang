## ADDED Requirements

### Requirement: 驱散族逐 code 语义与 buff 存活判据

系统 SHALL 以 `openwar3` 固定提交 `f66d2830` 的 `src/sim/spells.ts:1303` `DISPEL_CODES` 与 `:1352-1356` `survivesDispel` 为只读对照，把五个驱散族基 code 与八个 `api.dispel` 调用点登记为按 code 字面量稳定序的编译期常量；MUST 提供 `survives_dispel()` 纯函数判据（`undispellable` / AURA / 冰霜减速 / STUN 四类存活、`untilHealed` Sanctuary 成对眩晕为唯一例外）与精确查表函数；MUST NOT 复制 TypeScript 源文件、不新增权威运行态字段、不进状态哈希 / 快照、不 bump 三版本号、不冻结数值真值。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004；`docs/references/UPSTREAM.md`「参考优先级」小节。

#### Scenario: 稳定序与精确查表

- **WHEN** 回归遍历 `DISPEL_CODES` / `DISPEL_CALL_SITES` 并调用 `is_dispel_code` / `is_dispel_call_site`
- **THEN** 两表 MUST 无重复、按 code 字面量稳定序，驱散族 code MUST 同时是调用点，未知 code MUST NOT 命中

#### Scenario: 四类存活与例外

- **WHEN** 对 `DispelSurvivor` 五种取值调用 `survives_dispel`
- **THEN** 四类 MUST 存活、`UntilHealedSanctuary` MUST 不存活，且结论与上游 `survivesDispel` 一致

### Requirement: 反向验证与三类文档同步诚实边界

系统 SHALL 以形态①反例元断言证明缺陷态必失败（缺表 / 重复 / 例外混淆），并 MUST 重跑 `cargo test -p w3-core --test determinism -- --nocapture` 与 `cargo fmt --all -- --check`；SHALL 按 `WC3-MELEE-RULES.md` §14 第 5 条与 `openspec/config.yaml` 的 `rules.tasks` 给出「规则文档同步」「移植文档同步」「源码分析同步」三类结论，MUST NOT 预填执行结论与验证数字、MUST NOT 把上游自述结论冒充本项目已验证事实。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S1` / `S3` / `S4`；`CODEBUDDY.md §3 / §5 / §8 / §9 / §10`。

#### Scenario: 改坏验红与 determinism

- **WHEN** 回归构造未知 code / 重复 code / 存活例外反例
- **THEN** 反例 MUST 被判据判红、修复态 MUST 通过，`determinism` MUST 全绿且三版本号仍 29

#### Scenario: 三类同步与人工验收不代签

- **WHEN** 收尾核对 `decision-memo.md` 三类同步小节与门禁输出
- **THEN** 每类结论 MUST 存在且非空、三个知识库门禁与 `verify_all.py` 的 Python 部分 MUST 通过；CPU 回归 MUST NOT 写成「规则已完整实现 / 已人工验收」
