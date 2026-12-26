# Spec Delta

## ADDED Requirements

### Requirement: 四族英雄技能分域判据

系统 SHALL 对四族英雄普通 / 大招技能的学习、升级、6 级大招、技能点与自动施法订阅提供全量 CPU 判据，且判据经既有确定性四处同步验证；引用 `R-x.y` 或 CPU 回归 MUST NOT 冒充真窗口人工验收（附录三态判定 / §14 第 5 条）。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` 与 `S3` 为需求源。

#### Scenario: 四席位英雄技能帧流确定性一致

- **WHEN** 按 `AbilityCatalog` 的 `HeroBasic` / `HeroUltimate` 分类逐席位构造学习 → 升级 → 施法帧流，经既有 `learn_ability()` / `level_up_hero()` / C3 分派与 C2 消费点结算
- **THEN** 双实例逐帧 `compute_state_hash()` / `capture_snapshot()` / `first_difference()` / `restore_snapshot()` 一致，`AbilityHudModel` 只读投影与权威态一致；技能点 / 等级 / 冷却 / 施法记录进入既有权威态（验证见 `tasks.md` 1.2）

#### Scenario: 分域边界缺陷态必被检出

- **WHEN** 构造大招需求等级降为 1、技能点置 0、等级超过 `levels` 上限的缺陷态
- **THEN** 对应判据断言必变红并带元断言防恒真，恢复后全绿；6 级大招解锁与 `levels` 上限按冻结清单分类校验（验证见 `tasks.md` 1.3）

#### Scenario: 判据不冒充规则已完整实现

- **WHEN** 核对判据与真窗口人工验收、真实导出清单的关系
- **THEN** 合成夹具判据如实登记、不冒充逐项对齐或人工验收通过；零内核实现改动、三版本号仍 24、golden hash 不变；真窗口 8.x 人工清单与 CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过
