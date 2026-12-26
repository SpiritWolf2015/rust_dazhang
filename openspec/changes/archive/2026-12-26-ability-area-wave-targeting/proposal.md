# Proposal — ability-area-wave-targeting

## Why

C12 收尾（`docs/porting/openwar3/details/01-技能语义注册表与分派.md` §8「迁移提示」与 C12 `design.md`）把「共享 helper / 运行时 `ctx` / `SpellApi` 状态依赖 / `lvl.area` / `def.code` 分支等静态不可抽取部分」登记为后续独立 change；`docs/porting/comparison/06-技能系统本项目与openwar3对照.md` §7 另登记「同 base code 多 alias 在 `build_ability_behaviors` 里 `out.insert(code, mask)` 会覆盖」与「静态表不进 `compute_defs_hash`」为已知限制。现状 `AbilityLevelDef { area_raw, range_raw, cast_frames, targs_mask, ... }`（`crates/w3-core/src/gameplay.rs:353-368`）仅在 `crates/w3-app/src/inject.rs:228-232` 注入、**w3-core 内核目前零消费**，区域 / 多波 / 目标允许业务逻辑仍缺 Rust 承接。用户 2026-12-26「继续按照 opnewar3（即 openwar3）业务逻辑源码用 rust 完整实现技能业务逻辑」放行 C13，延续 C8–C12 已确立的「后续批次走独立 OpenSpec change + 规格门」模式。业务规则仍以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 1.0 范围 `S1` / `S3` / `S4` 为需求源，N1–N6 不做范围不得纳入。相关 ADR：0001（2026-12-26 复核记录）/ 0002 / 0003 / 0004 / 0005；路线图阶段为 P0–P6 全部实施归档之后的独立技能批次（承接 P4 能力效果层与 P6 AI 行为之后的运行时语义缺口）。

## What Changes

- **`lvl.area` / `range_raw` 与多波字段调度承接（D1）**：按上游 `waveSchedule(lvl) = { waves: d(lvl,0,6), interval: max(0, lvl.castTime) }`（`spells.ts:1054-1056`）、`waveField` 的 `area: lvl.area`（`:1067-1097`、`:1083`）、`WAVE_FIELDS={AHbz,ANrf}`（`:1004`）与 `tickSpellFields` / `landWave` 的调度形状，在 `w3-core` 用既有字段承载：区域半径 → `ZoneState.radius_raw`（当前 `crates/w3-core/src/sim_match_combat.rs:718` 用 `constants.point_radius_raw`）；波数 / 波间隔折 30 Hz 整数帧用 `EffectDef.duration_frames`、`ZoneState.remaining` 与 `beneficiaries`；波次金额用 `level.data[slot]` 真值；C10 `ConditionalRule::Wave`（`ability_conditional.rs:137-147`）改用 waveSchedule 口径。整数帧换算、`SimFixed` Q47.16，不引 `f64` / 秒制 / 独立随机源。
- **KIND / ALLEGIANCE 目标允许（`admits` / `allows`）Rust 承接（D2）**：上游单一读者 `targsAdmit`（`world.ts:18784`）/ `allegianceAdmits`（`:18848`）/ `targsKindError`（`sim/targeting.ts:47-98`）/ `areaEffectAffects`（`world.ts:23104-23133`）与 `unitsInArea`（`:24436-24455`）的判据，在 `w3-core` 用**编译期 FNV 词面稳定位表**（与 `crates/w3-content/src/definitions.rs:1675-1692` 同口径折叠、零明文词表）派生「该 `targs_mask` 是否含 air / ground / structure / organic / hero / ancient 与 self / friend / allies / enemy 等位」的纯函数，结合既有 `FactionUnitRole`（`faction_neutral.rs:224-237`）与既有权威单位 `owner` 派生 `admits` / `allows`，在 `apply_ability_effects()`（`sim_match_combat.rs:988` 起）与 `Zone` / `AreaDamage` / `Wave` 的 beneficiaries 过滤处统一消费。不新增定义层表、不新增权威运行态字段、不改 `compute_defs_hash` 布局（`gameplay.rs:529`）；词面位表属编译期静态表、按 C9 先例不进 `compute_defs_hash` 并登记为已知限制。
- **`def.code` 分支与共享 handler 形状的 Rust 静态表承接（D3）**：按上游 `SPELL_HANDLERS` 共享绑定（`spells.ts:1645-1653,1689,1733-1748`）、`def.code` 二次分派（`:1653`、`:5142`）与 `ALIAS_TARGETS` / `LATER_CODE_TWINS`（`abilities.ts:1389,1667,1685`）的形状，只按**既有定义层真值可表达**的部分追加「区域 / 波次 / 目标允许」规则组（编译期静态表、按 `code_id` 稳定序），复用既有 `CODE_ACTION_SLOTS`（117 code / 243 条）、`ABILITY_SEMANTICS`（213 真 code）与 C10 `CONDITIONAL_RULES`（6 条）；不复制 TS 源文件、不做 `war3map.w3a` 覆盖、不引 JASS VM、不升级 `EffectKind` / proto 变体。
- **验证与文档**：专项 CPU 回归 + 形态①「测试内反例元断言 + 刻意改坏被测代码 A-B 验红」双证据；全量 `cargo test --workspace` / `determinism` / `cargo fmt --all -- --check` / `check_code_budget.py` / `check_porting_docs.py` 一律 Debian13 VM；收尾按 `WC3-MELEE-RULES.md §14` 第 5 条同步 §15 / 附录、ADR 0002 复核记录、里程碑 §8 与 `docs/porting/**`。

## Capabilities

### New Capabilities

无。

### Modified Capabilities

- `ability-system`（ADDED requirement「区域/多波真值与目标允许判据」及其 Scenario）：定义层区域 / 波次真值消费、目标允许判据与编译期静态规则组的系统行为变化。
- 本 change 不涉及 AI 决策（不新增 / 不改 AI 施法决策源与优先级），故不加 `ai-player-lockstep`。

## Impact

- 代码：`crates/w3-core/src/ability_conditional.rs`、`ability_code_semantics.rs` 附近的编译期静态规则组、`sim_match_combat.rs` 的区域 / 波次 / beneficiaries 消费点与 `apply_ability_effects()`；新增 `w3-core` / `w3-app` 专项回归；无新增权威运行态字段、不改 proto 与快照形状。
- 确定性（ADR 0002）：零新增权威运行态字段 → 三版本号仍 24、不 bump；`compute_state_hash` / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 恢复四处同步不变；golden hash `0xaf2ac97d2437a5dc` 两次实跑复核；中性夹具（缺表 / 无 MetaData 槽位 / 合成 fixture）逐字节回落 C12 链。ADR 0005 canonical 线格式不变；ADR 0004 数值真值不冻结进编译期默认常量。
- 资产与法律（ADR 0001 2026-12-26 复核记录）：按 `openwar3`（MIT，与 GPLv3 单向兼容）业务逻辑源码用 Rust 重写等价逻辑、不复制 TS 源文件、不引入依赖 / 子模块、`NOTICE.md` 登记；`WarsmashModEngine`（AGPLv3）只读语义参考不复制代码；零资产入库、数值真值运行时读玩家本机合法导出表。守 `check_code_budget.py`（单文件 2000 行 / 单函数 200 行）、Rust 中文注释 / 日志英文、UTF-8 LF。
- 文档：`docs/porting/openwar3/details/01-技能语义注册表与分派.md`、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md`、四份索引与 `docs/porting/reports/00-索引.md`；`docs/references/WC3-MELEE-RULES.md` §15 与附录 R6 / R12 行末列、`docs/decisions/0002-determinism.md` 复核记录、`docs/roadmap/1.0-gameplay-milestones.md` §8；四件套与决策纪要。
- 测试：全量 CPU 回归 + `determinism` + 专项含形态①双证据；真窗口人工验收 / CI 双平台归人工或 VM、不代签。实现状态仍按附录三态判定「部分落地」、不升级；不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」。
- 参考项目：`openwar3`（MIT，固定提交 `f66d2830`，`docs/references/UPSTREAM.md:15`，矩阵 T7）实现逻辑用 Rust 重写；`WarsmashModEngine`（AGPLv3，矩阵 T4）只读语义参考；openwar3 结论不作 WC3 玩法 / JASS / 格式 / 数值 / 规则事实来源。
