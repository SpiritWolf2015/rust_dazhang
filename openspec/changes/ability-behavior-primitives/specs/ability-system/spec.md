# Spec Delta

## ADDED Requirements

### Requirement: 技能行为原语集合与统一结算消费点

系统 SHALL 提供一组可组合、稳定编码的效果 / 行为原语，使技能语义可由数据驱动注册表映射到统一结算消费点；旧稳定码逐字节不动、新增原语不引入新的权威运行态字段（ADR 0002 §5-8 / ADR 0004）。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` 与 `S3` / `S4` 为需求源。

#### Scenario: 原语码表只追加且可往返

- **WHEN** 扩展 `EffectKind` / `BehaviorKind` 并调用 `effect_kind_code()` / `decode_effect_kind()` / `BehaviorKind::code()` / `from_code()` / `effect_kind()` 与 `BuffCategory::from_effect_kind()`
- **THEN** 旧码（0–12 效果码 / 0–8 行为码）逐字节不动，新增码唯一且可往返、未知码显式拒绝；所有穷尽匹配（含 `BuffCategory`）覆盖新增变体；`BehaviorCatalog::synthetic()` 由 `ALL` 自动注册全部原语并进入 `compute_defs_hash()`（验证见 `tasks.md` 1.3 / 2.2）

#### Scenario: 新增原语经统一消费点落既有权威态

- **WHEN** 效果链中出现新增原语，经 `apply_ability_effect()` 按 `BehaviorCatalog` 查表分派
- **THEN** 每个原语都落到既有 `AbilitySystemState` 权威字段或既有 `Settlement` 动作，不新增 `Snapshot` 顶层字段、不改 `compute_state_hash()` / `first_difference()` / `restore_snapshot()` 四处同步与状态哈希参与字段集合；双实例逐帧哈希 / 快照一致，三版本号仍 24 不 bump（ADR 0002，验证见 `tasks.md` 2.3 / 3.2）

#### Scenario: 原语面不冒充具名技能已实现

- **WHEN** 核对新增原语与 `semantic_code` / 具名技能实现状态的关系
- **THEN** 新增原语只登记为可组合码表、C2 不消费语义码、不实现任何具名技能（归 C3–C6）；golden hash 按新实现连跑两次实跑重取、不沿用旧值；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」，真窗口 8.x 人工清单与 CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过（附录三态判定 / §14 第 5 条）
