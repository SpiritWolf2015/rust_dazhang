# Spec Delta

## ADDED Requirements

### Requirement: 区域/多波真值与目标允许判据

系统 SHALL 用 Rust 承接运行时区域 / 多波真值（`lvl.area` / `range_raw` / `waveSchedule` 口径）与目标允许（`admits` / `allows`）判据：在 `apply_ability_effects()` 与 `Zone` / `AreaDamage` / `Wave` 的 beneficiaries 过滤处统一消费由 `targs_mask`、既有单位分类与 `owner` 派生的判据。相关 ADR：0001/0002/0003/0004/0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4` 为需求源，S1–S6 不变。数值 MUST 运行时读本机合法导出表（ADR 0004）；结算 MUST 为 30 Hz 整数帧 `i64` / `SimFixed` Q47.16，零新增权威运行态字段、四处同步不变、三版本号仍 24（ADR 0002）。

#### Scenario: 区域半径与多波调度承接（R6 / R7.6 / R5.3）

- **WHEN** 对已登记 code 施法、等级定义携带 `area_raw` / `range_raw` / `cast_frames` / `data[slot]` 真值，效果链进入 `Zone` / `Wave` 原语（上游 `waveSchedule(lvl) = { waves: d(lvl,0,6), interval: max(0, lvl.castTime) }`、`waveField` 的 `area: lvl.area`、`WAVE_FIELDS={AHbz,ANrf}`、`tickSpellFields` / `landWave` 调度形状）
- **THEN** 区域半径 MUST 由 `level.area_raw`（不可用时 `range_raw` / `constants.point_radius_raw` 中性回落）写入既有 `ZoneState.radius_raw`；波数与波间隔 MUST 按 `waveSchedule` 口径折 30 Hz 整数帧，用既有 `EffectDef.duration_frames`、`ZoneState.remaining` 与 `beneficiaries` 表达，波次金额 MUST 取 `level.data[slot]` 真值；C10 `ConditionalRule::Wave` SHALL 改用该 waveSchedule 口径；整数帧换算与 `SimFixed` Q47.16 定点运算 MUST NOT 引入 `f64` / 秒制 / 独立随机源（验证见 `tasks.md` 2.1 / 2.2 / 2.3）

#### Scenario: 目标允许判据统一消费（R1.2 / R5.3 / R7.6）

- **WHEN** `apply_ability_effects()`（`crates/w3-core/src/sim_match_combat.rs:988` 起）与 `Zone` / `AreaDamage` / `Wave` 的 beneficiaries 过滤按 `targs_mask` 选取候选目标
- **THEN** 系统 SHALL 用与 `crates/w3-content/src/definitions.rs:1675-1692` 同口径 FNV-1a 64 位折叠的**编译期词面稳定位表**派生「air / ground / structure / organic / hero / ancient 与 self / friend / allies / enemy」位判定的纯函数，并结合既有 `FactionUnitRole { is_building, uprootable, is_worker, is_undead, slot }` 与既有权威单位 `owner` 派生 `admits` / `allows`；两处消费 MUST 使用同一判据、不新增定义层表、不新增权威运行态字段、不改 `compute_defs_hash` 布局；`targs_mask` 有碰撞、不可按词反查 MUST 登记 `[取舍]`；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 因目标允许判据获得 `Move` 命令资格，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1 特别校验；验证见 `tasks.md` 3.1 / 3.2）

#### Scenario: 静态规则组与确定性契约（R6 / R12.2 / R12.4 / ADR 0002）

- **WHEN** 按 `def.code` 分支与共享 handler 形状追加「区域 / 波次 / 目标允许」规则组（按 `code_id` 稳定序的编译期静态表，复用 `CODE_ACTION_SLOTS` / `ABILITY_SEMANTICS` / `CONDITIONAL_RULES`），并以同源冻结定义与命令帧流构造两台对局推进区域 / 多波施法帧
- **THEN** 只承接既有定义层真值可表达的部分，MUST NOT 复制 TS 源文件 / 做 `war3map.w3a` 覆盖 / 引 JASS VM / 升级 `EffectKind` 或 proto 变体；静态表按 C9 先例不进 `compute_defs_hash` 并登记为已知限制；两端重算逐帧 `compute_state_hash()` 与 `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`first_difference()` 为 `None`（ADR 0005 canonical 线格式不变），golden hash `0xaf2ac97d2437a5dc` 按新实现两次实跑复核，三版本号仍 24（验证见 `tasks.md` 4.1 / 4.2 / 5.1）

#### Scenario: 中性夹具与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 无 MetaData 槽位 / 合成 fixture 推进，并核对静态可抽取覆盖与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C12 链；如实登记「静态表不进 `compute_defs_hash`（C9 先例）」「同 base code 多 alias 覆盖需后续按 alias 细分」「共享 helper / 运行时 `ctx` / `SpellApi` 状态依赖的 handler 语义不可静态抽取」为已知限制，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过
