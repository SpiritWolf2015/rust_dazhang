# Spec Delta

## ADDED Requirements

### Requirement: 全量语义注册表与逐等级数值槽位

系统 SHALL 按 `openwar3` `SPELL_HANDLERS` 的 code 键全量提供语义注册表，按上游 `d(lvl, i)` 索引细分数值槽位，并让效果链按施法者已学等级消费 `AbilityLevelDef` 真值；相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` 与 `S3` / `S4` 为需求源。

#### Scenario: 注册表全量且槽位可核

- **WHEN** 只读抽取 `openwar3/src/sim/spells.ts:1814` 的 `SPELL_HANDLERS` 全部 code 键，按 handler body 动作集合与首次 `d(lvl, i)` 索引生成 Rust 常量表
- **THEN** 表含 216 个唯一 code 键、按 code 稳定排序；`value_slot` 分布覆盖上游 0–5 索引且非 0 槽位条目与上游 `d()` 索引一致；`code_id()` 与 `definition_id("code:<code>")` 逐字一致（验证见 `tasks.md` 1.2 / 2.2）

#### Scenario: 效果链按已学等级消费真值

- **WHEN** `resolve_effects()` 按 `(caster, ability)` 从 `WorldGameplayState.abilities.ability_levels` 取已学等级，换算索引并钳到 `def.levels` 范围后传给 `semantic_effects()`
- **THEN** `EffectDef.amount` 取 `levels[index].data[value_slot]`、`duration_frames` 取该等级持续；`EntityId::NONE` / 未学 / 无等级真值回落首级且既有字节链不变；零新增权威运行态字段、三版本号仍 24、golden hash 不变（ADR 0002，验证见 `tasks.md` 2.3）

#### Scenario: 不冒充逐 code 语义对齐

- **WHEN** 核对「首次 `d(lvl,i)` 索引」与逐 code 条件逻辑 / `AbilityMetaData` 字段语义 / AI 施法决策的关系
- **THEN** 如实登记为后续独立 change 范围；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」，真窗口 8.x 人工清单与 CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过（附录三态判定 / §14 第 5 条）
