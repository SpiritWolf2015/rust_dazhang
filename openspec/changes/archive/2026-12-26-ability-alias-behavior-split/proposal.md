# Proposal — ability-alias-behavior-split

## Why

`docs/porting/comparison/06-技能系统本项目与openwar3对照.md` §7 坑点登记「同 base code 多 alias 在 `build_ability_behaviors` 里 `out.insert(code, mask)` 会覆盖（`crates/w3-app/src/inject.rs:249`，本会话实测该 insert 在 `:258`），需后续按 alias 细分」；本会话只读统计本机合法导出 `Units/AbilityData.json` 得 803 records / 414 个不同 base code / 186 个 code 有多 alias（最多 `AIab` 18、`AIat` 13、`AIrg` 10、`Acha` 8），现状 `crates/w3-app/src/inject.rs:247-262` 按 `definition_id("code:<code>")` 注入 `BTreeMap<DefId, u64>`，同 code 多 alias 的行为组合掩码互相覆盖、最后一个（alias 升序）胜出，导致这些 alias 的技能行为组合失真。上游 `openwar3` 固定提交 `f66d2830`（`docs/references/UPSTREAM.md:15`，矩阵 T7）`src/sim/spells.ts:1696` 的 `SPELL_HANDLERS: Record<string, Handler>` 按 base `code` 查表分派（`src/sim/spells.ts:1-9`：数值与行为分离、自定义地图复制标准技能用自己数值跑同一行为），`src/data/abilities.ts:1389,1667,1685` 的 `ALIAS_TARGETS` / `LATER_CODE_TWINS` 与 `KNOWN_ABILITIES` / `AbilityRegistry` 按 row id（alias）决定 aim、`src/data/objectData.ts:884,990` 的 w3a 编辑按 alias REPLACE 覆盖，共享绑定 `AHtb/ACtb: stormBolt`、`AHtc/ACtc: thunderClap`、`AUfu/AUfa: frostArmor`（`src/sim/spells.ts:1645-1653,1689,1733-1748`）说明同一行为可由多个 alias 共享；本项目 C3 由 `AbilityData` 列结构特征派生 `AbilityBehaviorRow { alias, behavior_mask }`（`crates/w3-content/src/definitions.rs:1032`），`w3-core::resolve_effects_with_semantics()`（`crates/w3-core/src/ability_conditional.rs:180-205`）按 `def.semantic_code` 查 `ability_behaviors()` 追加原语，注入态身份由 `compute_defs_hash` 消费（ADR 0004）。用户 2026-12-26「已推送。继续完整实现技能模块功能，可以分多个 change 或 git 提交，具体你看情况拆分，中间不要再停下来问我了」放行连续多批次，延续 C8–C15「后续批次走独立 OpenSpec change + 规格门」模式（被否：按 1.0 砍流程口径直接落盘，见 `openspec/changes/archive/2026-12-26-ability-residual-truth-and-ai-priority/decision-memo.md` P1 与 `feedback_speed_scope`）。业务规则仍以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 1.0 范围 `S1` / `S3` / `S4` 为需求源，N1–N6 不做范围不得纳入。相关 ADR：0001（2026-12-26 复核记录）/ 0002 / 0003 / 0004 / 0005；路线图阶段为 P0–P6 全部实施归档之后的独立技能批次（承接 P4 能力效果层与 P6 AI 行为之后的 alias 细分缺口），P0–P5 阶段契约不变。

## What Changes

- **D1 行为组合按 alias 细分**：`w3-app::build_ability_behaviors` 改为按 **alias 派生键** `definition_id(alias)`（与 `AbilityDef` 主键 `definition_id(alias)` 同口径，FNV 碰撞显式拒绝）注入行为组合，消除 `out.insert(code, mask)` 覆盖；保留 `semantic_code` → 行为组合的**回落**键（同 code 的多个 alias 若无各自 `AbilityBehaviorRow`，按稳定序取首个非空掩码，登记 [取舍]）；`w3-core::FrozenDefinitions::ability_behaviors()` 的键语义扩展为「优先 alias 键、回落 code 键」，`resolve_effects_with_semantics()` 先按 `ability`（DefId = alias 键）查、未命中按 `def.semantic_code` 查，两处共用单一查表 helper、无第二套口径。零新增权威运行态字段、`compute_defs_hash` 布局按既有 `ability_behaviors` 段编码（键变化 → `defs_hash` 按新实现如实重取 / 复核，不沿用旧值、不冒充逐字节不变）、三版本号仍 24。
- **D2 同 code 多 alias 的形状承接**：按 `code_id` 稳定序登记「共享 handler 组」静态表（可复用 C13 `AREA_WAVE_RULES` 的 `SHARED_HANDLER_*` 常量 / `ability_targeting.rs`），把 `SPELL_HANDLERS` 共享绑定与 `ALIAS_TARGETS` / `LATER_CODE_TWINS` 的**按 alias 决定 aim** 形状用 Rust 静态表承接为「alias → 行为组」派生规则（只在既有定义层真值可表达时激活、缺表逐字节回落 C15 链）；不复制 TS 源文件、不引入 alias 明文词表真值、不做 `war3map.w3a` 覆盖、不引 JASS VM、不升级 `EffectKind` / proto 变体。
- **D3 专项回归与形态①**：`crates/w3-app/tests/ability_alias_behavior_split.rs`（≥6 项）与 `crates/w3-core/tests/ability_alias_behavior_split.rs`（≥4 项）：同 code 多 alias 各自行为掩码不再互相覆盖（含反例元断言）、alias 键优先与 code 键回落、稳定序（同 code 无各自行的回落取首个非空）、`compute_defs_hash` 随键变化、双实例逐帧 `compute_state_hash()` / `capture_snapshot()` 一致、缺表 / 中性夹具逐字节回落 C15 链、`EffectKind` 码表 / 三版本号仍 24 / golden hash 两次实跑一致、形态①「测试内反例元断言 + 刻意改坏被测代码 A-B 验红」。
- **D4 验收口径与文档**：确定性代码改动 MUST 重跑 `cargo test -p w3-core --test determinism`；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；收尾按 `WC3-MELEE-RULES.md §14` 第 5 条同步 §15 / 附录 R6 行末列、ADR 0002 复核记录、里程碑 §8 与 `docs/porting/**`（token `openwar3`）。

## Capabilities

### New Capabilities

无。

### Modified Capabilities

- `ability-system`（ADDED requirement「同 code 多 alias 行为组合细分与形状承接」及其 Scenario）：alias 派生键注入与 code 键回落、单一查表 helper、共享 handler 组静态表形状承接、专项回归与确定性契约的系统行为变化。
- 本 change 不涉及 AI 决策（不新增 / 不改 AI 施法决策源与优先级），故不加 `ai-player-lockstep`；其余 capability 无 requirement 变化。

## Impact

- 代码：`crates/w3-app/src/inject.rs`（`build_ability_behaviors` 改 alias 键 + code 回落键）、`crates/w3-core/src/gameplay.rs`（`FrozenDefinitions::ability_behaviors()` 键语义文档与单一查表 helper 落点，优先新模块 / 文件级 helper 守代码预算）、`crates/w3-core/src/ability_conditional.rs`（`resolve_effects_with_semantics()` 改查表 helper）、`crates/w3-core/src/ability_targeting.rs`（复用 `SHARED_HANDLER_*` / `AREA_WAVE_RULES` 按 `code_id` 稳定序登记共享 handler 组）、`crates/w3-app/tests/ability_alias_behavior_split.rs` 与 `crates/w3-core/tests/ability_alias_behavior_split.rs`；不改 `EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）、`compute_defs_hash` 布局、proto / 快照形状、不新增权威运行态字段。
- 确定性（ADR 0002）：零新增权威运行态字段 → 三版本号仍 24、不 bump；`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照（当前 24）/ `first_difference()` / 恢复四处同步不变；`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动、ADR 0005 canonical 线格式不变；定义层内容进 `compute_defs_hash`（ADR 0004），`ability_behaviors` 段按既有布局编码，键由 code 改 alias 后 `defs_hash` / golden hash 按新实现如实重取 / 复核、不沿用旧值、不冒充逐字节不变；数值真值运行时读本机合法导出表、不冻结进编译期默认常量。
- 资产与法律（ADR 0001 2026-12-26 复核记录）：按 `openwar3`（MIT，与 GPLv3 单向兼容）业务逻辑源码用 Rust 重写等价逻辑、不复制 TS 源文件、不引入依赖 / 子模块、`NOTICE.md` 登记；`WarsmashModEngine`（AGPLv3，T4，固定提交 `f9e0aeed`，`UPSTREAM.md:14`）只读语义参考不复制代码；零资产入库、不引入 alias 明文词表真值。守 `check_code_budget.py`（单文件 2000 行 / 单函数 200 行，非空非注释行）、rustfmt 默认风格、源码中文注释 / 日志英文、UTF-8 无 BOM + LF。
- 文档：`docs/references/WC3-MELEE-RULES.md` §15 与附录 R6 行末列、`docs/decisions/0002-determinism.md` 复核记录、`docs/roadmap/1.0-gameplay-milestones.md` §8；`docs/porting/openwar3/details/01-技能语义注册表与分派.md`、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md`、四份索引与 `docs/porting/reports/00-索引.md`（顺延 C14 第 20 条 / C15 第 21 条，实际编号由 `port-doc-syncer` 顺延）；四件套与决策纪要。
- 测试：专项 CPU 回归 ≥10 项（w3-app ≥6 / w3-core ≥4）+ 形态①双证据 + `determinism` 重跑 + C15 链中性夹具逐字节回落；真窗口人工验收 / CI 双平台归人工或 VM、不代签。实现状态仍按 `WC3-MELEE-RULES.md` 附录三态判定「部分落地」、不升级；不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；`SpellApi` 运行时 `ctx` / `WaveImpact` 对象展开 / art / `api.rng()` 等固有盲区保持已知限制。
- 参考项目：`openwar3`（MIT，固定提交 `f66d2830`，`docs/references/UPSTREAM.md:15`，矩阵 T7）实现结构 [已核]、语义权威性不作主参考（`UPSTREAM.md:106`）；`WarsmashModEngine`（AGPLv3，矩阵 T4）只读语义参考；格式语义主参考仍 T3 `godot_warcraft3`、业务规则唯一权威 `WC3-MELEE-RULES.md`。
