# Proposal — ability-residual-truth-and-ai-priority

## Why

C11 代码门 residual 与收尾报告把技能完整度的剩余缺口登记为后续批次：① `crates/w3-core/src/ability_code_semantics.rs` 的 `CODE_ACTION_SLOTS` 只覆盖 117 / 213 个 code 的静态配对，而本机合法导出 `AbilityMetaData.json` 实测有 191 个 code 声明了 `useSpecific` Data 槽位（其中 76 个无静态配对、共 230 个声明槽位），这些真值当前未被消费；② `crates/w3-core/src/sim_match_combat.rs:815` 的 `ChainBounce` 分支仍用合成常量 `constants.chain_damage`，使 C10 弹射衰减规则产出的逐跳真值被覆盖；③ `crates/w3-core/src/sim_match_ai_casting.rs:16` 的 `run_ai_casting` 按 `ability_levels` 稳定键序遍历、无技能类别优先级。按 `CODEBUDDY.md §9`「后续独立 change」串联，本 change 用数据驱动的 MetaData 槽位声明补全真值消费、让链式弹射真值真正结算、并给 AI 施法加确定性类别优先级；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R12.7` / `R12.2` 与 1.0 范围 `S1` / `S3` / `S4` 为需求源，N1–N6 不做范围不得纳入。相关 ADR：0001（2026-12-26 修订）/ 0002 / 0003 / 0004 / 0005；路线图阶段为 M4 能力效果层 / M6 AI 行为之后的独立 change。

## What Changes

- **MetaData 槽位声明驱动的全量真值消费**：扩展 `code_slot_effects()`，对某语义码从 `FrozenDefinitions::ability_meta_slots()`（`useSpecific` 派生）取全部声明槽位（稳定键序），逐槽优先用 C11 静态表 `ActionSlot.kind`、无配对时按 C9 `ABILITY_SEMANTICS.kinds` 顺序分配 `EffectKind`，`amount` 取 `level.data[slot]`；C10 六条精确规则仍优先（规则存在但不激活时回落 C9 基础链，不落到全量表）。零新增权威运行态字段、无新静态表、数值真值运行时读本机导出表（ADR 0004）。
- **`ChainBounce` 真值结算**：`apply_ability_effect()` 的 `ChainBounce` 分支把 `Settlement::damage(..., constants.chain_damage)` 改为 `effect.amount.max(0)`，使 C10 `Chain` 规则的 `(1-decay)^i` 定点衰减逐跳真值真正生效；`constants.chain_damage` 保留为定义层常量（不再被该分支消费）。其余原语既有真值消费点逐字节不动。
- **AI 施法确定性类别优先级**：`run_ai_casting` 新增纯函数按 `CODE_ACTION_SLOTS` / `ABILITY_SEMANTICS` 的动作组合派生整数类别权重（召唤 > 治疗 / 增益 > 伤害 > 其它），对 `ability_levels` 稳定键序列表按「权重降序 + 原键序升序」稳定排序后再走既有法力 / 冷却 / 同源校验与友敌池目标选择；`pending_tasks` 独立键基址不变，键改为表示决策序（登记 `[取舍]`）。
- **验证与文档**：专项 CPU 回归 + 形态①反向验证（改坏验红）、全量 `cargo test --workspace` / `determinism` / `cargo fmt --all -- --check` / `check_code_budget.py` / `check_porting_docs.py`；同步 `WC3-MELEE-RULES.md` §15 / 附录、ADR 0002 复核记录、里程碑 §8、`docs/porting/**`。编译 / 测试 / 格式化一律在 Debian13 VM 执行。

## Capabilities

- **New Capabilities**: 无。
- **Modified Capabilities**:
  - `ability-system`（ADDED requirement「MetaData 槽位声明驱动的全量真值消费与链式弹射结算」及其 Scenario）。
  - `ai-player-lockstep`（ADDED requirement「AI 施法确定性类别优先级」及其 Scenario）。

## Impact

- 代码：`crates/w3-core/src/ability_conditional.rs`、`sim_match_combat.rs`、`sim_match_ai_casting.rs`；新增 `w3-app/tests/ability_residual_truth.rs` 与 `crates/w3-core/tests/ai_casting_priority.rs`；无新增静态表 / 无新增权威运行态字段 / 不改 proto 与快照形状。
- 文档：`docs/porting/openwar3/details/01-技能语义注册表与分派.md`、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md`、索引 / `reports/00-索引.md`、`docs/references/WC3-MELEE-RULES.md` §15 与附录 R6 / R12、`docs/decisions/0002-determinism.md` 复核记录、`docs/roadmap/1.0-gameplay-milestones.md` §8、四件套与决策纪要。
- 测试：全量 CPU 回归 + `determinism` 35 passed + 专项 ≥8 项含形态① A-B 对照。
- 参考项目：`openwar3`（MIT，固定提交 `f66d2830`，`docs/references/UPSTREAM.md:15`，矩阵 T7）实现逻辑用 Rust 重写、不复制 TypeScript 源文件；`WarsmashModEngine`（AGPLv3，矩阵 T4）只读语义参考不复制代码；openwar3 结论不作 WC3 玩法 / JASS / 格式 / 数值 / 规则事实来源。零资产入库，数值真值运行时读玩家本机合法导出表（ADR 0001 / 0004）。
