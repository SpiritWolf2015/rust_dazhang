# Proposal — ability-wave-field-settlement

## Why

C13（`2026-12-26-ability-area-wave-targeting`）已承接 `lvl.area` / `waveSchedule` / 目标允许，C14（`ability-target-flags-canonical`）收口 `targs` 规范词表稳定位；C13 代码门与 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` §8、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md` §7 登记的剩余固有盲区包括 `waveField` 的 DataB–F 槽位、`tickSpellFields` / `landWave` 的波次结算、`SpellApi` 状态依赖。现状：`crates/w3-core/src/ability_targeting.rs:294-300` 的 `wave_schedule()` 只把波数折 `data[0]`、间隔折 `cast_frames.max(1)`，`:306-340` 只合成区域半径；`crates/w3-core/src/ability_conditional.rs:137-151` 的 `ConditionalRule::Wave` 效果链金额取 `level.data[1]`，DataD `buildingReduction` / DataF `maxDamagePerWave` 零消费；`crates/w3-core/src/sim_match_combat.rs:805-840,957-995,996-1026` 的 `BehaviorKind::Zone` / `AreaDamage` / `Wave` 结算只用 `effect.amount.max(0)`，不按 `ZoneState.beneficiaries` 数均分、不对建筑目标施加减伤。本会话 `reference-researcher` 对 `openwar3` 固定提交 `f66d2830` 的 `src/sim/spells.ts:1067-1097`（`area`:1083、DataB `damagePerWave` / DataC `artPerWave` / DataD `buildingReduction` / DataE `dot.dps` / DataF `maxDamagePerWave`:1090-1096）、`:516-600`（`SpellFieldInit`）、`:1004`（`WAVE_FIELDS={AHbz,ANrf}`）、`:1054-1056`（`waveSchedule`）、`:870-873`（`d(lvl,i,def)`）与 `src/sim/world.ts:23368-23449`（`tickSpellFields`）、`:23817-23857`（`landWave` 的 `each` 均分:23829）实测逐锚，可在既有 `AbilityLevelDef.data[9]` / `data_fixed[9]` / `area_raw` / `cast_frames` 与既有权威运行态上用 Rust 重写等价逻辑、零新增权威运行态字段。用户 2026-12-26「已推送。继续完整实现技能模块功能，可以分多个 change 或 git 提交，具体你看情况拆分，中间不要再停下来问我了」放行连续多批次，延续 C8–C14「后续批次走独立 OpenSpec change + 规格门」模式（被否：按 1.0 砍流程口径直接落盘，`openspec/changes/archive/2026-12-26-ability-residual-truth-and-ai-priority/decision-memo.md` P1 与 `feedback_speed_scope`）。业务规则仍以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 1.0 范围 `S1` / `S3` / `S4` 为需求源，N1–N6 不做范围不得纳入。相关 ADR：0001（2026-12-26 复核记录）/ 0002 / 0003 / 0004 / 0005；路线图阶段为 P0–P6 全部实施归档之后的独立技能批次（承接 P4 能力效果层与 P6 AI 行为之后的波次结算缺口），P0–P5 阶段契约不变。

## What Changes

- **D1 `waveField` 槽位真值消费**：在 `crates/w3-core/src/ability_targeting.rs`（或新模块）用既有 `AbilityLevelDef.data[9]` / `data_fixed[9]` / `area_raw` / `cast_frames` 派生纯函数 `wave_field(level) -> WaveField`（编译期结构、零新增权威运行态字段）：波数 `wave_schedule()`、每波伤害 `data[1]`（DataB）、`building_reduction` 定点 raw（`data_fixed[3]`，DataD）、`max_damage_per_wave` `data[5]`（DataF）、区域半径 `area_raw`（已有 `zone_radius_raw()`）；`artPerWave` / `dot.dps` / `SHARD_GAP=0.05` / `SHARD_FALL=0.8` 秒制与表现字段属固有盲区、不承接、登记 [取舍]。C10 `ConditionalRule::Wave` / C13 `wave_schedule()` 的 `Wave` 效果链金额改用 `data[1]` 真值（现为 `level.data[1]`，核对后如有差异如实登记）。
- **D2 `landWave` 均分与 `buildingReduction` 结算**：按 `world.ts:23817-23857` 的 `each = maxDamage>0 && hit.length*damage>maxDamage ? maxDamage/hit.length : damage`，在 `crates/w3-core/src/sim_match_combat.rs` 的 `BehaviorKind::Wave` / `AreaDamage` / `Zone` 结算点，用 `SimFixed` Q47.16 整数除法按既有 `ZoneState.beneficiaries`（稳定 `EntityId` 序）数均分 `max_damage_per_wave`，再用定点乘施加 `building_reduction`（仅对 `FactionUnitRole.is_building` 目标）；`effect.amount.max(0)`（C11/C12 口径）作为无 `maxDamage` 声明时的回落，缺表 / 无 MetaData 槽位 / 合成 fixture 逐字节回落 C14 链。`tickSpellFields`（`world.ts:23368-23449`）的逐帧 `timer-=dt` / `done++` 用既有 `EffectDef.duration_frames`（30 Hz 整数帧）与 `ZoneState.remaining` 表达，不引 `tick(dt)` 浮点秒制 / 独立随机源 / 新权威字段。
- **D3 专项回归与形态①**：`crates/w3-core/tests/ability_wave_field_settlement.rs`（≥8 项）：`wave_field()` DataB/D/D/F 真值消费、`maxDamage` 按 beneficiaries 数 Q47.16 整数均分（含反例元断言）、`buildingReduction` 定点乘仅作用建筑、波数与间隔整数帧、区域半径真值、缺表 / 中性夹具逐字节回落 C14 链、双实例逐帧 `compute_state_hash()` / `capture_snapshot()` 一致、`EffectKind` 码表 / 三版本号仍 24 / golden hash 两次实跑一致、形态①「测试内反例元断言 + 刻意改坏被测代码 A-B 验红」。
- **验证与文档**：确定性代码改动 MUST 重跑 `cargo test -p w3-core --test determinism`；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；收尾按 `WC3-MELEE-RULES.md §14` 第 5 条同步 §15 / 附录 R6 行末列、ADR 0002 复核记录、里程碑 §8 与 `docs/porting/**`（token `openwar3`）。

## Capabilities

### New Capabilities

无。

### Modified Capabilities

- `ability-system`（ADDED requirement「波次字段真值消费与均分结算」及其 Scenario）：波次槽位真值纯函数派生、按 beneficiaries 数均分与建筑减伤结算、专项回归与确定性契约的系统行为变化。
- 本 change 不涉及 AI 决策（不新增 / 不改 AI 施法决策源与优先级），故不加 `ai-player-lockstep`；其余 capability 无 requirement 变化。

## Impact

- 代码：`crates/w3-core/src/ability_targeting.rs`（`wave_field()` 与编译期 `WaveField` 结构）、`crates/w3-core/src/ability_conditional.rs`（`ConditionalRule::Wave` 金额改 `data[1]` 真值核对）、`crates/w3-core/src/sim_match_combat.rs`（`BehaviorKind::Wave` / `AreaDamage` / `Zone` 结算点，新增逻辑优先放文件级 helper / 新模块以守 `check_code_budget.py`，`sim_match_combat.rs::apply_ability_effect` 已收口到 196 行、MUST NOT 推过 200）、`crates/w3-core/tests/ability_wave_field_settlement.rs`；不改 `EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）、`compute_defs_hash` 布局、proto / 快照形状、不新增权威运行态字段。
- 确定性（ADR 0002）：零新增权威运行态字段 → 三版本号仍 24、不 bump；`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照（当前 24）/ `first_difference()` / 恢复四处同步不变；`compute_defs_hash` 布局不变（C14 已改 `targs_mask` 取值并如实重取 golden hash，本批**沿用 C14 重取后的新 golden hash 值**，如本批实现导致 `defs_hash` 再变化则再次如实重取、不冒充逐字节不变）；`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动、ADR 0005 canonical 线格式不变；ADR 0004 数值真值运行时读本机合法导出表、不冻结进编译期默认常量。
- 资产与法律（ADR 0001 2026-12-26 复核记录）：按 `openwar3`（MIT，与 GPLv3 单向兼容）业务逻辑源码用 Rust 重写等价逻辑、不复制 TS 源文件、不引入依赖 / 子模块、`NOTICE.md` 登记；`WarsmashModEngine`（AGPLv3，T4）只读语义参考不复制代码；零资产入库、数值真值运行时读本机合法导出（ADR 0004）、不冻结。守 `check_code_budget.py`（单文件 2000 行 / 单函数 200 行，非空非注释行）、rustfmt 默认风格、源码中文注释 / 日志英文、UTF-8 无 BOM + LF。
- 文档：`docs/references/WC3-MELEE-RULES.md` §15 与附录 R6 行末列、`docs/decisions/0002-determinism.md` 复核记录、`docs/roadmap/1.0-gameplay-milestones.md` §8；`docs/porting/openwar3/details/01-技能语义注册表与分派.md`、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md`、四份索引与 `docs/porting/reports/00-索引.md` 第 21 条（顺延 C14 第 20 条）；四件套与决策纪要。
- 测试：专项 CPU 回归 ≥8 项 + 形态①双证据 + `determinism` 重跑 + C14 链中性夹具逐字节回落；真窗口人工验收 / CI 双平台归人工或 VM、不代签。实现状态仍按 `WC3-MELEE-RULES.md` 附录三态判定「部分落地」、不升级；不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；`artPerWave` / `dot` / `stun` / `halfRing` / `pctOfMax` / `spellTypeMult` / `Math.hypot` / `api.rng()` / `WaveImpact` 对象展开属固有盲区、如实登记已知限制。
- 参考项目：`openwar3`（MIT，固定提交 `f66d2830`，`docs/references/UPSTREAM.md:15`，矩阵 T7）实现结构 [已核]、语义权威性不作主参考（`UPSTREAM.md:106`）；`WarsmashModEngine`（AGPLv3，矩阵 T4）只读语义参考；格式语义主参考仍 T3 `godot_warcraft3`、业务规则唯一权威 `WC3-MELEE-RULES.md`。
