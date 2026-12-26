# Spec Delta

## ADDED Requirements

### Requirement: 波次字段真值消费与均分结算

系统 SHALL 用编译期 `WaveField` 纯函数消费 `waveField` 的 DataB / DataD / DataF 槽位真值，并在 `BehaviorKind::Wave` / `AreaDamage` / `Zone` 结算点按 `ZoneState.beneficiaries` 数用 Q47.16 整数除法均分 `maxDamagePerWave`、仅对建筑定点乘施加 `buildingReduction`；逐帧调度 MUST 用 30 Hz 整数帧表达。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则见 `WC3-MELEE-RULES.md` 的 `R6` / `R5.3` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`。零新增权威运行态字段 → 状态哈希与 `SNAPSHOT_VERSION` 快照（当前 24）、四处同步与三版本号 24 不变。

#### Scenario: `waveField` 槽位真值消费（R6 / R5.3 / R7.6 / ADR 0004）

- **WHEN** 在 `crates/w3-core/src/ability_targeting.rs`（或新模块）以既有等级真值调用 `wave_field(level) -> WaveField`，且本机合法导出表已注入 DataB–F 槽位
- **THEN** `WaveField` SHALL 只由编译期结构与既有字段派生：波数 / 波间隔取 `wave_schedule()`（30 Hz 整数帧）、每波伤害取 `data[1]`（DataB）、`building_reduction` 取 `data_fixed[3]`（DataD 的 Q47.16 raw）、`max_damage_per_wave` 取 `data[5]`（DataF）、区域半径取 `area_raw`（已有 `zone_radius_raw()` 的 `area_raw > 0` 优先口径）；MUST NOT 新增权威运行态字段 / 定义层表 / 运行时明文槽位表；C10 `ConditionalRule::Wave` / C13 `wave_schedule()` 的 `Wave` 效果链金额 SHALL 改为消费 `data[1]` 真值（现为 `level.data[1]`，核对后如有差异如实登记）；`artPerWave` / `dot.dps` / `SHARD_GAP=0.05` / `SHARD_FALL=0.8` 秒制与表现字段属固有盲区、MUST NOT 承接、如实登记 [取舍]；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: `landWave` 均分与 `buildingReduction` 结算（R1.2 / R5.3 / R12.2 / ADR 0002）

- **WHEN** `crates/w3-core/src/sim_match_combat.rs` 的 `BehaviorKind::Wave` / `AreaDamage` / `Zone` 结算点取得效果链金额、等级真值与既有 `ZoneState.beneficiaries`
- **THEN** 当 `max_damage_per_wave > 0` 且 `beneficiaries 数 × 每波伤害 > max_damage_per_wave` 时，系统 SHALL 用 `SimFixed` Q47.16 整数除法把 `max_damage_per_wave` 按稳定 `EntityId` 序的 beneficiaries 数均分（`each = maxDamage / hit.length`），否则回落每波伤害；`building_reduction` SHALL 以定点乘仅施加于 `FactionUnitRole.is_building` 目标，非建筑目标伤害不受该乘子影响；无 `maxDamage` 声明 / 缺表 / 无 MetaData 槽位 / 合成 fixture 时 SHALL 逐字节回落 `effect.amount.max(0)`（C11/C12 口径）的 C14 链；新增逻辑 MUST 放在文件级 helper / 新模块，`sim_match_combat.rs::apply_ability_effect`（已收口到 196 行）MUST NOT 推过 `check_code_budget.py` 单函数 200 行；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 因本结算获得 `Move` 命令资格，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4 特别校验）；验证见 `tasks.md` 3.1 / 3.2 / 4.2。

#### Scenario: 逐帧波次调度的整数帧表达（R12.2 / R12.4 / ADR 0002）

- **WHEN** 多波效果链按帧推进，需要表达上游 `tickSpellFields`（`world.ts:23368-23449`）的逐帧 `timer-=dt` / `done++`
- **THEN** 系统 SHALL 用既有 `EffectDef.duration_frames`（30 Hz 整数帧）与 `ZoneState.remaining` 表达波间隔与剩余波次，波数 / 间隔 SHALL 与 `wave_schedule()` 同源；MUST NOT 引入 `tick(dt)` 浮点秒制 / `f64` / 墙钟 / 独立随机源 / 新权威字段；波数钳到既有引擎预算、间隔 `max(1)` 保底属 [取舍] 并如实登记；验证见 `tasks.md` 2.3 / 3.2 / 4.1。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** `crates/w3-core/tests/ability_wave_field_settlement.rs` 的专项回归（≥8 项）逐项核 DataB / DataD / DataF 真值消费、按 beneficiaries 数 Q47.16 均分、建筑减伤仅作用建筑、波数 / 间隔整数帧、区域半径真值、缺表 / 中性夹具逐字节回落 C14 链
- **THEN** 均分与减伤 MUST 有「测试内构造反例 + 元断言防退化」（让旧实现必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏 `wave_field()` / 均分 helper / 建筑判定得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`first_difference()` 为 `None`、`EffectKind` 码表（C2 码 0–20）与三版本号仍 24、golden hash 两次实跑一致；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.1 / 4.2 / 5.2。

#### Scenario: 确定性契约与内容身份（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** `compute_defs_hash`（`crates/w3-core/src/gameplay.rs:553-571`）编码等级定义，并以同源冻结定义与命令帧流构造两台对局推进波次结算帧
- **THEN** `write_u64(level.targs_mask)` / `write_i64(level.data[*])` / `write_i64(level.data_fixed[*])` 布局 MUST 不变，`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24、不 bump，`compute_state_hash` / 快照 / `first_difference()` / 恢复四处同步不变，ADR 0005 canonical 线格式与快照形状不变；本批 SHALL 沿用 C14 重取后的新 golden hash 值两次实跑复核，若本批实现导致 `defs_hash` 再变化则 SHALL 再次如实重取、MUST NOT 冒充逐字节不变；编译期 `WaveField` 结构属编译期静态表、按 C9 先例不进 `compute_defs_hash` 并登记为已知限制；验证见 `tasks.md` 5.1 / 5.2。

#### Scenario: 中性夹具与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 无 MetaData 槽位 / 合成 fixture 推进，并核对固有盲区登记与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C14 链；如实登记 `artPerWave` / `dot` / `stun` / `halfRing` / `pctOfMax` / `spellTypeMult` / `Math.hypot` / `api.rng()` / `WaveImpact` 对象展开、`SpellApi` 状态依赖、编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 6.1 / 6.3。
