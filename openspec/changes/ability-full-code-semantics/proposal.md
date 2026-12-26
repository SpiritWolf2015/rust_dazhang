# Proposal — ability-full-code-semantics

## Why

C10 的 `design.md:32` / `decision-memo.md:43` 把「规则只覆盖少数 code 组、绝大多数 code 仍走 C9 静态语义表」登记为后续批次；现状 `crates/w3-core/src/ability_semantics.rs:42` 的 213 条 `ABILITY_SEMANTICS` 每条只登记动作组合与**单个** `value_slot`，`semantic_effects()` 让整条效果链共用同一 Data 槽位，而 `openwar3` 固定提交 `f66d2830` 的 handler 常按动作取不同槽位（如 `AHtc` 伤害 `d(lvl,0)` + 移动/攻速减速 `d(lvl,2)`/`d(lvl,3)`）；`crates/w3-core/src/sim_match_combat.rs:900` 的 `Wave` 分支仍用合成常量 `constants.chain_damage` 而非 `effect.amount`；`crates/w3-core/src/sim_match_ai_casting.rs:16` 固定取第一个敌对目标，治疗 / 增益类技能不会选友方。按 `CODEBUDDY.md §9`「后续独立 change」串联，本 change 把逐 code 语义推进到全量动作 × 槽位并让真值真正落到结算与 AI 决策；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R12.7` / `R12.2` 与 1.0 范围 `S1` / `S3` / `S4` 为需求源，N1–N6 不做范围不得纳入。相关 ADR：0001（2026-12-26 修订）/ 0002 / 0003 / 0004 / 0005；路线图阶段为 M4 能力效果层 / M6 AI 行为之后的独立 change。

## What Changes

- **全量逐 code 动作 × 槽位语义表**：用 `git show f66d2830:src/sim/spells.ts` 按 code 键切块、以现有 213 个真 code 键为白名单，抽取 handler body（含共享 handler 函数展开）内 `d(lvl, i)` 槽位与邻近 `api.*` 动作，按 `(code, slot)` 稳定序生成 `crates/w3-core/src/ability_code_semantics.rs` 的 `ActionSlot { kind, slot }` 表；引擎自研逻辑分派键 / 槽位索引属 Original code，数值真值不冻结（ADR 0001 / 0004）。
- **效果链按表消费真值**：`conditional_effects()` 在既有 C10 六条精确条件规则之后，按语义码查全量表，为每个声明槽位产出 `EffectDef { kind, amount: level.data[slot], duration_frames }`，仅当 `FrozenDefinitions::ability_meta_slots`（`useSpecific` 派生）声明该 `(code, slot)` 时激活；未登记 code / 缺表 / 合成夹具逐字节回落 C9 语义效果链。
- **扩展原语真实结算**：`apply_extended_ability_effect()` 的 `Wave` 分支改用 `effect.amount.max(0)` 结算伤害，不再用 `constants.chain_damage` 合成常量；其余分支沿用既有真值消费点。
- **AI 施法目标选择**：`run_ai_casting` 按技能语义（含 `Heal` / `BuffStat` 动作 → 友方，其余 → 敌对）与稳定 `EntityId` 序选目标，友方按整数 HP 比例打分（最低优先、稳定序破平局），复用既有法力 / 冷却 / 同源校验与 `pending_tasks` 决策登记，零新增权威运行态字段。
- **验证与文档**：专项 CPU 回归 + 形态①反向验证（改坏验红）、全量 `cargo test --workspace` / `determinism` / `cargo fmt --all -- --check` / `check_code_budget.py` / `check_porting_docs.py`；同步 `WC3-MELEE-RULES.md` §15 / 附录、ADR 0002 复核记录、里程碑 §8、`docs/porting/**`。编译 / 测试 / 格式化一律在 Debian13 VM 执行。

## Capabilities

- **New Capabilities**: 无。
- **Modified Capabilities**:
  - `ability-system`（ADDED requirement「全量逐 code 动作 × 槽位语义与真值结算」及其 Scenario）。
  - `ai-player-lockstep`（ADDED requirement「AI 施法按技能语义选目标」及其 Scenario）。

## Impact

- 代码：`crates/w3-core/src/ability_code_semantics.rs`（新）、`ability_conditional.rs`、`ability_semantics.rs`、`sim_match_combat.rs`、`sim_match_ai_casting.rs`、`lib.rs`；新增 `w3-app/tests/ability_full_code_semantics.rs` 与 `crates/w3-core/tests/ai_casting_target.rs`；抽取脚本留在会话/仓库外本机，不入库。
- 文档：`docs/porting/openwar3/details/01-技能语义注册表与分派.md`、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md`、索引 / `reports/00-索引.md`、`docs/references/WC3-MELEE-RULES.md` §15 与附录 R6 / R12、`docs/decisions/0002-determinism.md` 复核记录、`docs/roadmap/1.0-gameplay-milestones.md` §8、四件套与决策纪要。
- 测试：全量 CPU 回归 + `determinism` 35 passed + 专项 ≥8 项含形态① A-B 对照。
- 参考项目：`openwar3`（MIT，固定提交 `f66d2830`，`docs/references/UPSTREAM.md:15`，矩阵 T7）实现逻辑用 Rust 重写、不复制 TypeScript 源文件；`WarsmashModEngine`（AGPLv3，矩阵 T4）只读语义参考不复制代码；openwar3 结论不作 WC3 玩法 / JASS / 格式 / 数值 / 规则事实来源。零资产入库，数值真值运行时读玩家本机合法导出表（ADR 0001 / 0004）。
