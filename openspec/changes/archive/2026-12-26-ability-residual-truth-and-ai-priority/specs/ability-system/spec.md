# Spec Delta

## ADDED Requirements

### Requirement: MetaData 槽位声明驱动的全量真值消费与链式弹射结算

系统 SHALL 让技能效果链消费 `useSpecific` 派生的定义层槽位声明所覆盖的全部 Data 槽位真值，并让链式弹射原语结算效果链携带的逐跳真值；相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` 与 `S3` / `S4` 为需求源，1.0 范围 S1–S6 不变。全部数值 MUST 运行时读玩家本机合法导出表、不冻结进编译期默认常量（ADR 0004），结算 MUST 为 30 Hz 整数帧下的 `i64` / `SimFixed` Q47.16 整数运算、不引入 `f64` / 墙钟 / 独立随机源（ADR 0002）。

#### Scenario: 声明槽位逐个消费真值（R6 / R7.6）

- **WHEN** 对已登记 code 施法、C10 六条精确规则未命中，且 `FrozenDefinitions::ability_meta_slots()`（`useSpecific` 派生）为该语义码声明了若干 `(code, slot)`
- **THEN** `code_slot_effects()` 按稳定键序为每个声明槽位追加一条 `EffectDef`；`kind` 优先取 C11 静态表 `ActionSlot.kind`，无静态配对时按 C9 `ABILITY_SEMANTICS.kinds` 顺序分配（缺失回落 `BuffStat`）；`amount` 取 `level.data[slot]`、`duration_frames` 取等级持续；C10 规则存在但槽位声明不全时 MUST 回落 C9 基础链、不落到全量表（验证见 `tasks.md` 2.2 / 3.1）

#### Scenario: 链式弹射真值与确定性契约（R6 / ADR 0002）

- **WHEN** `ChainBounce` 原语经既有 `apply_ability_effect()` 消费点结算，并以同源冻结定义与命令帧流构造两台对局推进含弹射效果的施法帧
- **THEN** 伤害取 `effect.amount.max(0)` 而非 `constants.chain_damage` 合成常量，C10 `Chain` 规则的逐跳定点衰减金额真正生效；零新增权威运行态字段、不改状态哈希参与字段集合 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 恢复、三版本号仍 24，golden hash 按新实现复核；双实例逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致（验证见 `tasks.md` 3.2 / 5.1）

#### Scenario: 中性夹具与不冒充人工验收（§14 第 5 条）

- **WHEN** 无 MetaData 槽位声明 / 合成夹具推进，并核对静态可抽取覆盖与真窗口清单
- **THEN** 效果链逐字节回落 C9 语义效果链；如实登记「共享 helper / 运行时 `ctx` / `SpellApi` 状态依赖的 handler 语义不可静态抽取」与「静态表不进 `compute_defs_hash`（C9 先例）」为已知限制，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过
