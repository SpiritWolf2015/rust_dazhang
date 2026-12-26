# Proposal — ability-conditional-logic-and-ai-casting

## Why

C9 `ability-semantics-anchor-reconciliation` 的 `design.md:12,40` 与 `decision-memo.md:39` 已把三项后续范围登记为 Non-Goals / 待确认项：逐 code 条件逻辑（半额 / 反向 / 多波 / 弹射衰减）、`AbilityMetaData.slk` 的 `useSpecific` 字段语义、AI 施法决策，并明确「由后续独立 change 规格门拍板」。现状缺口：`crates/w3-core/src/ability_semantics.rs:1132` 的 `semantic_effects()` 只按 `value_slot` 取单个数值，不消费目标极性 / 亡灵分类 / 波次 / 弹射衰减；`crates/w3-content/src/metadata.rs:17` 的 `MetaDataField` 忽略 `useSpecific` / `notSpecific` / `data` / `displayName`；`crates/w3-core/src/sim_match_world.rs:1493` 的 `run_ai` 中性回落只发 `Gather`，AI 席位已学技能永不施放。按 `CODEBUDDY.md §9`「后续独立 change」与「一次参考对照 + 一次规格门 + 一次考古对照 + 一次代码门」串联，本 change 收口这三项，不改已归档 C8 / C9 快照；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R12.7` / `R12.2` 与 1.0 范围 `S1` / `S3` / `S4` 为需求源，N1–N6 不做范围不得纳入。相关 ADR：0001（2026-12-26 修订）/ 0002 / 0003 / 0004 / 0005；路线图阶段为 M4 能力效果层 / M6 AI 行为（P0–P6 已归档后的独立 change）。

## What Changes

- **逐 code 条件逻辑**：新增 `w3-core` 静态条件规则表（按 `code_id` 稳定序的引擎自研逻辑，不复制 TS 源文件），在既有 `resolve_effects()` 消费点按规则改写 / 追加效果链：极性半额与反转（友方 / 敌对 + 亡灵分类决定 `Heal` 全额或 `Damage` 半额）、多波（波数 `DataA`、间隔 `Cast`、每波伤害 `DataB`）、弹射衰减（目标数 `DataB`、衰减 `DataC` Q47.16 raw、逐跳整数幂衰减）。全部为纯整数 / `SimFixed` 运算，零新增权威运行态字段、不引入 `f64` / 墙钟 / 独立随机源。
- **`useSpecific` 字段语义**：`w3-content::MetaData` 解析 `useSpecific` / `notSpecific` / `data` / `displayName`，提供 `field_belongs_to()` 与按组派生的数据槽位规格；`w3-export`（`Units/AbilityMetaData.yaml` 已在 `REQUIRED_METADATA`）与 `tools/scripts/gen_misc_tables.py` 同口径把 `UnitBalance.type` 的 `undead` 分类词派生为 `UnitRoles.isUndead`；app 层把 `(语义码, 槽位) → displayName FNV 标签` 注入 `FrozenDefinitions`，非空时追加进 `compute_defs_hash()`；条件规则只在 MetaData 声明对应槽位时激活（缺表 / 合成夹具逐字节不变）。
- **AI 施法决策**：在 `run_ai` 既有接缝（决策周期、`SetAi` 目标校验、`validate_gameplay_command` 同源校验、内部命令不入队 / 不注入重放）上，按稳定 `EntityId` 与 `ability_levels` 键序为 AI 席位已学技能选合法目标、经 `GameplayCommandKind::Cast` 内部施放，决策登记进既有 `AiState.pending_tasks` 稳定键序，不新增第二套决策源。注入 JASS 脚本时仍由 `run_jass_ai` 决策、逐字节不变。
- **定义层与确定性**：`FactionUnitRole.is_undead` 与 `AbilityLevelDef.data_fixed`（Q47.16 raw 的 `DataA..I`）为定义层追加字段，进 `compute_defs_hash()` 但不进每帧状态哈希 / 快照 / `first_difference()` / 恢复；不改 `CommandKind` / proto / 快照形状 / 状态哈希参与字段集合，不 bump 三版本号，golden hash 按新实现复核。
- **验证与文档**：专项 CPU 回归 + 形态①反向验证（改坏验红）、全量 `cargo test --workspace` / `determinism` / `cargo fmt --all -- --check` / `check_code_budget.py` / `check_porting_docs.py`；同步 `WC3-MELEE-RULES.md` §15 / 附录、ADR 0002 复核记录、里程碑 §8、`docs/porting/**`。编译 / 测试 / 格式化一律在 Debian13 VM 执行。

## Capabilities

- **New Capabilities**: 无。
- **Modified Capabilities**:
  - `ability-system`（ADDED requirement「逐 code 条件逻辑与 `useSpecific` 字段语义」及其 Scenario）。
  - `ai-player-lockstep`（ADDED requirement「AI 施法决策复用既有 `run_ai` 接缝」及其 Scenario）。

## Impact

- 代码：`crates/w3-core/src/ability_conditional.rs`（新）、`ability_semantics.rs`、`gameplay.rs`、`faction_neutral.rs`、`sim_match_world.rs`、`sim_match_combat.rs`；`crates/w3-content/src/metadata.rs`、`definitions.rs`、`lib.rs`；`crates/w3-app/src/inject.rs`；`crates/w3-export/src/export/misc.rs`；`tools/scripts/gen_misc_tables.py`；新增 `w3-app/tests/ability_conditional_logic.rs` 与 `w3-core/tests/ai_casting_decision.rs`。
- 文档：`docs/porting/openwar3/details/01-技能语义注册表与分派.md`、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md`、索引 / `reports/00-索引.md`、`docs/references/WC3-MELEE-RULES.md` §15 与附录 R6 / R12、`docs/decisions/0002-determinism.md` 复核记录、`docs/roadmap/1.0-gameplay-milestones.md` §8、四件套与决策纪要。
- 测试：全量 CPU 回归 + `determinism` 35 passed + 专项 ≥8 项含形态① A-B 对照。
- 参考项目：`openwar3`（MIT，固定提交 `f66d2830`，`docs/references/UPSTREAM.md:15`，矩阵 T7）实现逻辑用 Rust 重写、不复制 TypeScript 源文件；`WarsmashModEngine`（AGPLv3，矩阵 T4）只读语义参考不复制代码；openwar3 结论不作 WC3 玩法 / JASS / 格式 / 数值 / 规则事实来源。零资产入库，数值真值运行时读玩家本机合法导出表（ADR 0001 / 0004）。
