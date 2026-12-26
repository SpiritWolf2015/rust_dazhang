# Spec Delta

## ADDED Requirements

### Requirement: 逐帧波次调度真值闭环与槽位口径统一

系统 SHALL 由既有等级真值派生 `ChainState` 的波次预算、以 30 Hz 整数帧整除关系闭环逐帧调度，并把 `EffectKind::Wave` 的槽位金额与 `wave_field()` 的 DataB 口径统一到单一派生源；缺表 / 中性夹具 MUST 逐字节回落 C16 链。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则见 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`。零新增权威运行态字段，故不涉及新增状态进入哈希与快照的声明；`SNAPSHOT_VERSION` 定义的快照（当前 24）、四处同步与三版本号 24 不变。

#### Scenario: `ChainState` 波次预算真值驱动（R6 / R7.6 / R5.3 / ADR 0004）

- **WHEN** `BehaviorKind::Wave` / `BehaviorKind::ChainBounce` 在 `crates/w3-core/src/sim_match_combat.rs` 插入 `ChainState`
- **THEN** 系统 SHALL 由 `crates/w3-core/src/ability_wave_field.rs::wave_field(level)` 的 `waves` / `interval_frames`、`wave_schedule()`、`EffectDef.duration_frames` 与 C10 `Chain` 规则的真值派生 `bounces` / `remaining`，MUST NOT 再以 `constants.chain_bounces.max(1)` / `constants.zone_frames.max(1)` 合成常量作预算；无真值 / 缺表 / 合成 fixture SHALL 逐字节回落 C16 链；`ChainState` 结构 / `AbilitySystemState` / `compute_state_hash` / 快照 / `first_difference()` / 恢复四处同步 MUST 一律不动、零新增权威运行态字段；数值真值运行时读本机合法导出表、MUST NOT 冻结进编译期默认常量；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: 30 Hz 逐帧调度闭环与稳定 `EntityId` 序（R6 / R1.2 / R12.2 / ADR 0002）

- **WHEN** `crates/w3-core/src/sim_match_state.rs` 逐帧递减 `chains.remaining` 且 `crates/w3-core/src/sim_match_items_faction.rs::advance_faction_mechanics_abilities` 处理链式扣血
- **THEN** 系统 SHALL 按 `ChainState.bounces` / `remaining` 的 30 Hz 整数帧整除关系判定「该帧是否为一波 / 一跳」，逐帧波次 MUST ≤ 预算且维持稳定 `EntityId` 序；命中时 SHALL 用 `chain.ability` 查 `FrozenDefinitions.abilities()` 的 `levels` 与 `wave_field()` 派生每跳金额，无真值 MUST 回落 `combat.chain_bounce_damage_per_tick` 常量、中性夹具逐字节回落 C16 链；`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变、不新增帧阶段 / 权威字段 / 独立随机源；上游 `tickSpellFields` 的 `timer` / `done` 形状 SHALL 用既有整数帧表达、MUST NOT 引 `tick(dt)` 浮点秒制或 `f64` 除法；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4 特别校验）；验证见 `tasks.md` 3.1 / 3.2 / 4.2。

#### Scenario: 槽位真值口径统一与区分性专项断言（R6 / R7.6 / R12.2 / ADR 0001）

- **WHEN** `crates/w3-core/src/ability_conditional.rs::code_slot_effects()` 为 `EffectKind::Wave` 取槽位金额，且激活态经 `wave_field()` 以 `level.data[1]`（DataB）均分结算
- **THEN** 两处 MUST 统一到单一派生源（登记 **DataB 优先 [取舍]**，或按 `CODE_ACTION_SLOTS` 的 `ActionSlot.slot` 与 `wave_field` 同源派生），MUST NOT 两处各读不同槽位造成静默分叉；专项 SHALL 含区分性断言（令 `data[1] != data[2]` 证明激活态走 DataB）；MUST NOT 复制 TypeScript 源文件 / 引入依赖或子模块 / 升级 `EffectKind` 或 proto 变体 / 把槽位真值冻结进编译期默认常量（ADR 0004）；新增逻辑 SHALL 放文件级 helper / 新模块以守 `check_code_budget.py`（`apply_ability_effect` 仍 196 行、`apply_extended_ability_effect` 等既存函数不得推过 200）；验证见 `tasks.md` 4.1 / 4.3。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-core/tests/ability_wave_frame_scheduling.rs`（≥8 项）逐项核 `ChainState.bounces` / `remaining` 真值驱动、逐帧波次 ≤ 预算且稳定 `EntityId` 序、每跳金额按 `wave_field` 真值、`combat.chain_bounce_damage_per_tick` 中性回落、缺表 / 合成 fixture 逐字节回落 C16 链
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让旧常量预算实现、恒常量扣血实现与两处各读不同槽位实现必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`「## 验证记录」）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`first_difference()` 为 `None`、`EffectKind` 码表（C2 码 0–20）与三版本号仍 24、golden hash 两次实跑一致；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.3 / 5.2。

#### Scenario: 确定性契约与内容身份（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进逐帧波次调度
- **THEN** `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()` / 恢复四处同步 MUST 不变，三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24、不 bump；`compute_defs_hash` 布局 MUST 不变，`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动、ADR 0005 canonical 线格式与快照形状不变；golden hash SHALL 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C16「按新实现两次实跑复核同值」口径），MUST NOT 沿用旧值或冒充逐字节不变 / 已换值；编译期静态表按 C9 先例不进 `compute_defs_hash` 并登记为已知限制；验证见 `tasks.md` 5.1 / 5.2。

#### Scenario: 中性夹具与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对固有盲区登记与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C16 链；如实登记 `SpellApi` 运行时 `ctx` / `WaveImpact` 对象展开 / art / `dot` / `stun` / `halfRing` / `pctOfMax` / `spellTypeMult` / `api.rng()` / 编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 6.1 / 6.3。
