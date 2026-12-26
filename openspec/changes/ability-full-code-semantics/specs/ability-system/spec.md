# Spec Delta

## ADDED Requirements

### Requirement: 全量逐 code 动作 × 槽位语义与真值结算

系统 SHALL 让技能语义注册表覆盖 `openwar3` 固定提交 `f66d2830` 的 213 个真 code 键的逐 code 动作 × 数值槽位语义，并让效果链与扩展原语消费这些槽位的运行时本机导出真值；相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` 与 `S3` / `S4` 为需求源，1.0 范围 S1–S6 不变。全部数值 MUST 运行时读玩家本机合法导出表、不冻结进编译期默认常量（ADR 0004），结算 MUST 为 30 Hz 整数帧下的 `i64` / `SimFixed` Q47.16 整数运算、不引入 `f64` / 墙钟 / 独立随机源（ADR 0002）。

#### Scenario: 逐 code 动作 × 槽位表按固定提交可核

- **WHEN** 用 `git show f66d2830:src/sim/spells.ts` 按 code 键切块（现有 213 个真 code 键为白名单、排除 `kind` / `opts` / `rank` 伪键），展开共享 handler 函数体，抽取 `d(lvl, i)` 槽位与邻近 `api.*` 动作
- **THEN** 生成按 `(code, slot)` 稳定序的 `ActionSlot { kind, slot }` 表，槽位索引 0–8 对应 `DataA..I`（与 `objectData.ts:1005` 的 1–9 减 1 同口径）；`code_id()` 与 `definition_id("code:<code>")` 逐字一致；表只登记分派键与槽位、不登记任何数值真值（验证见 `tasks.md` 1.1 / 2.1）

#### Scenario: 效果链按表与 MetaData 槽位声明消费真值（R6 / R7.6）

- **WHEN** 对已登记 code 施法，且 `FrozenDefinitions::ability_meta_slots`（`useSpecific` 派生）声明该 `(code, slot)`、C10 六条精确条件规则未命中
- **THEN** 效果链为每个声明槽位追加 `EffectDef { kind, amount: level.data[slot], duration_frames }`，不同槽位取各自真值、MUST NOT 全链共用一个 `value_slot`；未登记 code / 缺表 / 合成夹具逐字节回落 C9 语义效果链；C10 条件规则优先且不被覆写（验证见 `tasks.md` 2.2 / 3.1）

#### Scenario: 扩展原语真值结算与确定性契约（R6 / ADR 0002）

- **WHEN** `Wave` 等扩展原语经既有 `apply_extended_ability_effect()` 消费点结算，并以同源冻结定义与命令帧流构造两台对局推进施法帧
- **THEN** `Wave` 伤害取 `effect.amount.max(0)` 而非合成常量，其余既有原语真值消费点逐字节不变；零新增权威运行态字段、不改状态哈希参与字段集合 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 恢复、三版本号仍 24，golden hash 按新实现复核；双实例逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致（验证见 `tasks.md` 3.2 / 5.1）

#### Scenario: 不冒充逐项对齐或人工验收（§14 第 5 条）

- **WHEN** 核对静态可抽取覆盖与真窗口清单
- **THEN** 如实登记「共享 helper / 运行时 `ctx` / `SpellApi` 状态依赖的 handler 语义不可静态抽取」为已知限制，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过
