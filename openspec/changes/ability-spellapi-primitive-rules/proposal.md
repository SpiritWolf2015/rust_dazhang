# Proposal — ability-spellapi-primitive-rules

## Why

C17 代码门 residual ③ 登记「门控口径边界」：`crates/w3-core/src/ability_conditional.rs:274-279` 的 `wave_slot_amount()` 不经 `crates/w3-core/src/ability_wave_field.rs:142-149` 的 `wave_chain_field()` declared 门控而无条件取 `wave_field(&level, 0).damage_per_wave`（DataB / `data[1]`），故「逐字节回落 C16」仅对运行态链成立：`data[2]≠0` 且 `data[0]` / `data[1]` / `cast_frames` 三者为 0 的定义层夹具 Wave 段金额不回落（新 0 / 旧 `data[2]`），属 D3 DataB 优先 [取舍] 既定范围。residual ④ 登记「饱和态整除关系」：`crates/w3-core/src/ability_wave_field.rs:159-162` 的 `wave_chain_frames()` 的 `saturating_mul` 触顶 `u32::MAX` 时 `remaining % bounces ≠ 0`，`:196-200` 的 `is_wave_frame()` 首帧不命中，C17 专项只验「纯整数不除零」未验波次仍落地，属极端边界已知限制。同时本会话从 `openwar3` 固定提交 `f66d2830`（`docs/references/UPSTREAM.md:15`，矩阵 T7）`src/sim/spells.ts` 的 `SPELL_HANDLERS` 区只读提取既有 `SpellApi` 动作调用点：16 处 `api.<action>(` 分属 `dispel` 8（`AIdc AIdi Aadm Adch Adis Adtn Advm Aprg`）、`endBuffGroup` 2（`AEsf AEtq`）、`burnMana` 4（`AEmb Aabs Adtn Aste`）、`holdPosition` 1（`Ashm`）、`dismissSummons` 1（`AOsf`）；`applyBuff` 95 / `spellHeal` 12 / `addSpellField` 17 等已由 C13/C15/C16 承接或属固有盲区。本项目已有 C2 `EffectKind` 21 种 / `BehaviorKind` 17 种码表（0–20，逐字节不动）、`BuffCategory` / `RemoveBuffCategory` / `Dispel` 原语、`CODE_ACTION_SLOTS`（117 code / 243 条）、`ABILITY_SEMANTICS`（213 真 code）、`ABILITY_BEHAVIOR_BITS` 稳定位序、`AREA_WAVE_RULES` / `SHARED_HANDLER_SHAPES` 编译期静态表（按 `code_id` 稳定序）、`resolve_effects_with_semantics()`（`crates/w3-core/src/ability_conditional.rs:201-251`）与 `conditional_effects()`（`:335-371`）的既有追加点，注入态身份由 `compute_defs_hash`（`crates/w3-core/src/gameplay.rs:532-571`）消费保证（ADR 0004）。用户 2026-12-26 本会话「已推送。继续」延续放行连续批次，延续 C8–C17「后续批次走独立 OpenSpec change + 规格门」模式（被否：按 1.0 砍流程口径直接落盘，见 `openspec/changes/archive/2026-12-26-ability-residual-truth-and-ai-priority/decision-memo.md` P1 与 `feedback_speed_scope`）。业务规则仍以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 1.0 范围 `S1` / `S3` / `S4` 为需求源，N1–N6 不做范围不得纳入。相关 ADR：0001（2026-12-26 复核记录）/ 0002 / 0003 / 0004 / 0005；路线图阶段为 P0–P6 全部实施归档之后的独立技能批次（承接 P4 能力效果层与 P6 AI 行为之后的 SpellApi 原语缺口），P0–P5 阶段契约不变。

## What Changes

- **D1 两个边界收口**：`wave_slot_amount()` 在 `wave_chain_field()` 的 declared 门控未激活时**逐字节回落 C16 的 `level.data[slot]` 口径**（使定义层夹具 `data[2]≠0` 且前三者为 0 时不再静默变 0），登记 [取舍]；`is_wave_frame()` 在 `remaining` 饱和触顶 `u32::MAX` 时仍能命中首帧（例如用 `remaining / bounces` 的 u64 整除等价式或显式首帧条件，纯整数、无浮点），补专项区分性断言。二者只在定义层真值 / 极端边界激活、中性夹具逐字节回落 C17 链。
- **D2 `SpellApi` 逐 code 原语规则组**：在 `crates/w3-core/src/ability_targeting.rs`（或新模块）按 `code_id` 稳定序追加编译期静态规则组（例如 `SPELLAPI_PRIMITIVE_RULES`，16 条，字段含 `code: DefId` 与 `primitive: EffectKind` / 动作标志），把上游 `dispel` / `endBuffGroup` / `burnMana` / `dismissSummons` / `holdPosition` 的 code 映射到**既有** `EffectKind` 原语（`Dispel` / `RemoveBuffCategory` / `Damage` 等，C2 码表与 `effect_kind_code()` 逐字节不动）；在 `resolve_effects_with_semantics()` 或 `conditional_effects()` 的**既有追加点**按 `def.semantic_code` 查表附加 `EffectDef`（`amount` / `duration_frames` 由 `level.data[slot]` 与 `CODE_ACTION_SLOTS` 真值可表达部分派生），缺表 / 未登记 code / 合成 fixture 逐字节回落 C17 链；规则组按 C9 先例不进 `compute_defs_hash` 并登记已知限制。不复制 TS 源文件、不引入明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / 新 `EffectKind` 或 proto 变体。
- **D3 专项回归与形态①**：`crates/w3-core/tests/ability_spellapi_primitive_rules.rs`（≥8 项）：declared 门控回落定义层夹具（`data[2]≠0` 区分性反例）、饱和触顶首帧命中、规则组稳定 `code_id` 序与命中 / 未命中回落 C17 链、既有 `EffectKind` 码表 / 三版本号仍 24 / golden hash 两次实跑一致、`compute_defs_hash` 内容身份不变、双实例逐帧哈希 / 快照一致、R1.4 不可移动性不动、形态①「测试内反例元断言 + 刻意改坏被测代码 A-B 验红」。
- **D4 验收口径与文档**：确定性代码改动 MUST 重跑 `cargo test -p w3-core --test determinism`；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；收尾按 `WC3-MELEE-RULES.md §14` 第 5 条同步 §15 / 附录 R6 行末列、ADR 0002 复核记录、里程碑 §8 与 `docs/porting/**`（token `openwar3`）。

## Capabilities

### New Capabilities

无。

### Modified Capabilities

- `ability-system`（ADDED requirement「`SpellApi` 逐 code 原语规则组与两处边界收口」及其 Scenario）：declared 门控回落与饱和首帧命中、按 `code_id` 稳定序的编译期逐 code 原语规则组与既有追加点、专项回归与确定性契约的系统行为变化。
- 本 change 不涉及 AI 决策（不新增 / 不改 AI 施法决策源与优先级），故不加 `ai-player-lockstep`；其余 capability 无 requirement 变化。

## Impact

- 代码：`crates/w3-core/src/ability_conditional.rs`（`wave_slot_amount()` 门控回落、既有追加点）、`crates/w3-core/src/ability_wave_field.rs`（`is_wave_frame()` 饱和首帧条件）、`crates/w3-core/src/ability_targeting.rs` 或新模块（`SPELLAPI_PRIMITIVE_RULES` 静态表与查表 helper，守 `check_code_budget.py`）、`crates/w3-core/tests/ability_spellapi_primitive_rules.rs`；不改 `ChainState` / `AbilitySystemState` 结构、`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）、`compute_defs_hash` 布局、proto / 快照形状、不新增权威运行态字段。
- 确定性（ADR 0002）：零新增权威运行态字段 → 三版本号仍 24、不 bump；`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照（当前 24）/ `first_difference()` / 恢复四处同步不变；`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动、ADR 0005 canonical 线格式不变；`compute_defs_hash` 布局不变；golden hash 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C17「按新实现两次实跑复核同值」口径，不冒充逐字节不变也不冒充已换值）；数值真值运行时读本机合法导出表、不冻结进编译期默认常量（ADR 0004）。
- 资产与法律（ADR 0001 2026-12-26 复核记录）：按 `openwar3`（MIT，与 GPLv3 单向兼容）业务逻辑源码用 Rust 重写等价逻辑、不复制 TS 源文件、不引入依赖 / 子模块、`NOTICE.md` 登记；`WarsmashModEngine`（AGPLv3，T4，固定提交 `f9e0aeed`，`UPSTREAM.md:14`）只读语义参考不复制代码；零资产入库、不引入数值真值表。守 `check_code_budget.py`（单文件 2000 行 / 单函数 200 行，非空非注释行，`sim_match_combat.rs::apply_ability_effect` 仍 196 行、`apply_extended_ability_effect` 仍 174 行、`ability_conditional.rs` 既存函数不得推过 200，新增逻辑放文件级 helper / 新模块）、rustfmt 默认风格、源码中文注释 / 日志英文、UTF-8 无 BOM + LF。
- 文档：`docs/references/WC3-MELEE-RULES.md` §15 与附录 R6 行末列、`docs/decisions/0002-determinism.md` 复核记录、`docs/roadmap/1.0-gameplay-milestones.md` §8；`docs/porting/openwar3/details/01-技能语义注册表与分派.md`、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md`、四份索引与 `docs/porting/reports/00-索引.md` 第 24 条（顺延 C17 第 23 条）；四件套与决策纪要。
- 测试：专项 CPU 回归 `crates/w3-core/tests/ability_spellapi_primitive_rules.rs` ≥8 项 + 形态①双证据（测试内反例元断言 + 刻意改坏被测代码 A-B 验红）+ `determinism` 重跑 + C17 链中性夹具逐字节回落；真窗口人工验收 / CI 双平台归人工或 VM、不代签。实现状态仍按 `WC3-MELEE-RULES.md` 附录三态判定「部分落地」、不升级；不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；`SpellApi` 运行时 `ctx` / `WaveImpact` 对象展开 / art / `dot` / `stun` / `spellTypeMult` / `api.rng()` 等固有盲区保持已知限制，编译期静态表按 C9 先例不进 `compute_defs_hash`。
- 参考项目：`openwar3`（MIT，固定提交 `f66d2830`，`docs/references/UPSTREAM.md:15`，矩阵 T7）实现结构 [已核]、语义权威性不作主参考（`UPSTREAM.md:106`）；`WarsmashModEngine`（AGPLv3，矩阵 T4，`UPSTREAM.md:14`）只读语义参考；格式语义主参考仍 T3 `godot_warcraft3`、业务规则唯一权威 `WC3-MELEE-RULES.md`。
