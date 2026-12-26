# Spec Delta

## ADDED Requirements

### Requirement: 兵种建筑物品技能收口判据与人工验收清单

系统 SHALL 对 `Unit` / `Item` / `NeutralItem` 余下分类提供全量 CPU 判据，并按 §14 第 5 条如实登记真窗口人工验收清单；引用 `R-x.y` 或 CPU 回归 MUST NOT 冒充真窗口人工验收（附录三态判定）。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R13` 与 `S3` / `S4` 为需求源。

#### Scenario: 余下分类帧流确定性一致

- **WHEN** 按 `AbilityCatalog` 的 `Unit` / `Item` / `NeutralItem` 分类构造施法帧流，经 C3 分派与 C2 消费点结算
- **THEN** 双实例逐帧 `compute_state_hash()` / `capture_snapshot()` / `first_difference()` / 恢复一致；道具效果仍走既有 `EffectDef` 组合、不引入 JASS VM 入口（R7.6，验证见 `tasks.md` 1.2）

#### Scenario: 收口缺陷态必被检出

- **WHEN** 构造剔除道具条目、乱序提交的缺陷态
- **THEN** 对应判据断言必变红并带元断言防恒真，恢复后全绿；命令排序键 `ExecuteFrame → PlayerId → Sequence → Arrival` 不变（验证见 `tasks.md` 1.3）

#### Scenario: 人工验收清单不代签

- **WHEN** 核对六棒收口结论与真窗口人工验收 / CI 双平台门禁
- **THEN** 六棒 apply 已实施、CPU 回归全绿如实登记，但真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；实现状态仍按附录三态判定为「部分落地」、不升级；三版本号仍 24、golden hash 不变
