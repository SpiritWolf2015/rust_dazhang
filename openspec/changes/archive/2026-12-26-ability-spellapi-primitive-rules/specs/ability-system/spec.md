# Spec Delta

## ADDED Requirements

### Requirement: `SpellApi` 逐 code 原语规则组与两处边界收口

系统 SHALL 收口两处边界（declared 门控回落 C16 的 `level.data[slot]` 口径、饱和触顶 `u32::MAX` 纯整数命中首帧），并 SHALL 按 `code_id` 稳定序维护编译期 `SPELLAPI_PRIMITIVE_RULES` 规则组，在既有追加点按 `def.semantic_code` 查表把 5 类 `SpellApi` 动作 code 映射为既有 `EffectKind` 原语并附加 `EffectDef`；缺表 / 未登记 code / 合成 fixture MUST 逐字节回落 C17 链。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则见 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`。零新增权威运行态字段，故不涉及新增状态进入哈希与快照的声明；`SNAPSHOT_VERSION` 定义的快照（当前 24）、四处同步与三版本号 24 不变。

#### Scenario: declared 门控回落与饱和触顶首帧命中（R6 / R7.6 / R5.3 / ADR 0002）

- **WHEN** `crates/w3-core/src/ability_conditional.rs::wave_slot_amount()` 取 `EffectKind::Wave` 的槽位金额且 `crates/w3-core/src/ability_wave_field.rs::wave_chain_field()` 的 declared 门控（`data[0]` / `data[1]` / `cast_frames` 三者均为 0）未激活，或 `wave_chain_frames()` 的 `saturating_mul` 令 `remaining` 触顶 `u32::MAX`
- **THEN** 系统 SHALL 令 Wave 段金额逐字节回落 C16 的 `level.data[slot]` 口径（`data[2]≠0` 的定义层夹具不再静默变 0）并登记 [取舍]，且 `is_wave_frame()` SHALL 仍能命中首帧（例如 `remaining / bounces` 的 u64 整除等价式或显式首帧条件，MUST NOT 引 `f64` / 浮点 / 除零）；二者只在定义层真值 / 极端边界激活，中性夹具 MUST 逐字节回落 C17 链；数值真值运行时读本机合法导出表、MUST NOT 冻结进编译期默认常量（ADR 0004）；专项 SHALL 含 `data[2]≠0` 区分性反例与饱和首帧命中断言；验证见 `tasks.md` 2.1 / 2.2 / 4.2。

#### Scenario: 逐 code 原语规则组与既有追加点（R6 / R7.6 / R5.3 / ADR 0001 / ADR 0004）

- **WHEN** 在 `crates/w3-core/src/ability_targeting.rs`（或新模块）追加 `SPELLAPI_PRIMITIVE_RULES` 编译期静态规则组，并由 `resolve_effects_with_semantics()` 或 `conditional_effects()` 的既有追加点按 `def.semantic_code` 查表
- **THEN** 规则组 SHALL 按 `code_id` 稳定序给出 16 条，字段含 `code: DefId` 与 `primitive: EffectKind` / 动作标志，且 MUST 只映射到既有 `EffectKind`（`Dispel` / `RemoveBuffCategory` / `Damage` 等），C2 码表与 `effect_kind_code()`（码 0–20）MUST 逐字节不动；命中时 SHALL 附加 `EffectDef`，其 `amount` / `duration_frames` 由 `level.data[slot]` 与 `CODE_ACTION_SLOTS` 真值可表达部分派生；MUST NOT 复制 TS 源文件 / 引入明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / 新 `EffectKind` 或 proto 变体 / 依赖或子模块；规则组按 C9 先例不进 `compute_defs_hash` 并登记为已知限制；新增逻辑 SHALL 放文件级 helper / 新模块以守 `check_code_budget.py`（`apply_ability_effect` 仍 196 行、`apply_extended_ability_effect` 仍 174 行、`ability_conditional.rs` 既存函数不得推过 200）；验证见 `tasks.md` 3.1 / 3.2 / 4.3。

#### Scenario: 命中 / 未命中回落 C17 链与 R1.4 不可移动性（R6 / R1.2 / R1.4 / R12.2）

- **WHEN** 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture 推进效果链，且含 `dispel` / `burnMana` 等规则命中的施法帧
- **THEN** 未命中 MUST 逐字节回落 C17 链，命中的附加 `EffectDef` MUST 按稳定 `EntityId` 序与既有 `EffectDef` 组合结算、不新增帧阶段 / 权威字段 / 独立随机源；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4 特别校验）；`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变；验证见 `tasks.md` 3.3 / 4.4。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-core/tests/ability_spellapi_primitive_rules.rs`（≥8 项）逐项核 declared 门控回落定义层夹具（`data[2]≠0` 区分性反例）、饱和触顶首帧命中、规则组稳定 `code_id` 序与命中 / 未命中回落 C17 链、既有 `EffectKind` 码表 / 三版本号仍 24 / golden hash 两次实跑一致、`compute_defs_hash` 内容身份不变、双实例逐帧哈希 / 快照一致、R1.4 不可移动性不动
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让无条件取 `data[1]`、饱和首帧不命中、规则组未登记 code 也追加的实现必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`「## 验证记录」）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`first_difference()` 为 `None`；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.5 / 5.2。

#### Scenario: 确定性契约与内容身份（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进含规则命中的施法与逐帧波次调度
- **THEN** `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()` / 恢复四处同步 MUST 不变，三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24、不 bump；`compute_defs_hash` 布局 MUST 不变、内容身份（注入态）MUST 不变，`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动、ADR 0005 canonical 线格式与快照形状不变；golden hash SHALL 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C17「按新实现两次实跑复核同值」口径），MUST NOT 沿用旧值或冒充逐字节不变 / 已换值；验证见 `tasks.md` 4.6 / 5.1。

#### Scenario: 中性夹具与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对固有盲区登记与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C17 链；如实登记 `SpellApi` 运行时 `ctx` / `WaveImpact` 对象展开 / art / `dot` / `stun` / `spellTypeMult` / `api.rng()` / 编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 6.1 / 6.3。
