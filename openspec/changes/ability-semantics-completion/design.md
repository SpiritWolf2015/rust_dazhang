# Design — ability-semantics-completion

## Context

见 `proposal.md` 的 Why / What Changes；本文件只写「怎么实现」。现状（逐锚复核）：`crates/w3-core/src/ability_semantics.rs:42` 的 `ABILITY_SEMANTICS` 157 条、`value_slot` 全 0；`:212` 的 `semantic_effects()` 取 `def.levels.first()`；`crates/w3-core/src/gameplay.rs:2785` 的 `resolve_effects(defs, world, ability)` 已有 `world: &WorldGameplayState`，其 `abilities.ability_levels: BTreeMap<(EntityId, DefId), u32>` 存已学等级，但 `resolve_effects` 无 `caster` 参数，无法定位等级；`crates/w3-core/src/sim_match_combat.rs:983` 的调用点持有 `context.caster`。只读抽取 `openwar3/src/sim/spells.ts::SPELL_HANDLERS` 得 216 个唯一 code 键，handler 体内 `d(lvl, i)` 索引分布 `0×307 / 1×198 / 2×57 / 3×19 / 4×19 / 5×14`，40 个 code 首索引非 0（按 code 键切块统计）。

用户 2026-12-26 拍板按 `openwar3` 实现逻辑用 Rust 实现、不升级 JASS VM；本 change 按 `CODEBUDDY.md §8 / §9` 新建独立 change 实施。

## Goals / Non-Goals

- **Goals**：语义注册表覆盖 216 个 code、数值槽位按上游 `d(lvl,i)` 细分、效果链消费已学等级真值；知识库与代码同步；守确定性契约与代码预算。
- **Non-Goals**：不接 `AbilityMetaData.slk` 的 `useSpecific` 字段语义 / 逐 code 条件逻辑（半额、反向、多波、弹射衰减）/ AI 施法决策（归后续独立 change）；不改 `CommandKind` / proto / 快照形状 / 状态哈希参与字段集合；不代替真窗口人工验收 / CI 双平台门禁。

## Decisions

- **D1 表由上游 `SPELL_HANDLERS` 的 code 键全量重生成，不手工补条目**。用只读脚本按 `^  ([A-Za-z0-9]{4}):` 抽取全部 216 个 code，按 handler body 的共享动作函数集合派生 `kinds`，首次 `d(lvl, i)` 的索引作 `value_slot`；产出按 code 字面量稳定排序的 Rust 常量表。
  - 备选 手工逐 code 补 59 个缺项：被否，易漂移、无法与上游锚逐条对账；脚本重生成可由 `路径:行号` 复核。
- **D2 等级索引由 `world` 的已学等级派生，`resolve_effects` 增加 `caster` 参数**。索引 = `learned_level.saturating_sub(1)` 钳到 `def.levels.len()-1`；`EntityId::NONE` / 未学 / 无等级真值回落首级，既有字节链不变。
  - 备选 把等级放进 `EffectDef.amount` 或新增全局状态：被否，前者篡改数值语义、后者新增权威态触发 ADR 0002 四处同步与版本 bump。
- **D3 `semantic_effects(def, level_index)` 保持纯函数**，`resolve_effects` 负责查 `world`，`ability_semantics.rs` 不依赖 `WorldGameplayState`，守 SRP 与 `w3-core` 依赖方向。
- **D4 零新增权威运行态字段、不 bump 三版本号、golden hash 不变**：`caster` 参数与等级索引只改定义层内容消费点，不改 `compute_state_hash()` / `first_difference()` / 快照 / 恢复四处同步；`compute_defs_hash` 因表内容变化而变，属 ADR 0004 内容身份校验范畴。
- **D5 知识库就地更新**：`docs/porting/openwar3/details/01-...` 与 `comparison/06-...` 的覆盖数、槽位、等级维度结论与锚随代码就地刷新（不追加订正段、不重编号），按 `docs/porting/00-索引.md` 写作约定。

## 参考项目对照

- **openwar3**（MIT，矩阵 T7，固定提交 `f66d2830`，`docs/references/UPSTREAM.md:15`）：`src/sim/spells.ts:1814` 的 `SPELL_HANDLERS`（216 个 code 键）、`:943` 的 `d(lvl, i)` 数值槽位助手、`:1133` 的 `waveSchedule`、`src/data/abilities.ts:278` 的 `AbilityLevel` 与 `def.levelData[rank-1]` 逐等级消费。借鉴：**code 全量查表、数值槽位索引、已学等级消费**；按用户拍板以 Rust 重写等价逻辑、不复制 TypeScript 源文件、`NOTICE.md` 登记来源与许可证。逐锚考古结论见 `docs/porting/openwar3/details/01-技能语义注册表与分派.md`，本项目对照见 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md`。T7 边界：不作 WC3 玩法 / JASS / 格式 / 数值 / 规则事实来源（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威），不据其声称 ADR 0002 跨平台确定性已达成。
- **WarsmashModEngine**（AGPLv3，矩阵 T4，固定提交 `f9e0aeed`）：只读语义参考，不复制代码、不引入 Java / LibGDX 依赖（ADR 0001 复核点不放宽）。
- **JASS VM 定位**：`openwar3/src/sim/spells.ts` 不 import jass；本项目 M6 `crates/w3-core/src/jass_vm.rs` 保持既有定位（R7.6 明确 VM MUST NOT 直接执行任意 JASS 技能），支持用户「不升级 JASS VM」拍板。

## Risks / Trade-offs

- [Risk] 重生成表改变 `defs_hash` → Mitigation：属 ADR 0004 内容身份校验范畴，联机两端定义不一致由 `MatchConfig.content_hash` 显式拒绝；合成夹具 / golden hash 走空注册表路径不变。
- [Risk] `resolve_effects` 公开签名变化影响调用点 → Mitigation：4 处调用点逐一同步并跑全量编译与回归；`EntityId::NONE` 回落首级保持既有测试语义。
- [Risk] `d(lvl,i)` 首索引不等于"主数值槽位" → Mitigation：如实登记为「首次出现的数值槽位」，不冒充逐 code 语义对齐；逐 code 条件逻辑与 MetaData 字段语义归后续 change。
- [Risk] 表条目增多超代码预算 → Mitigation：216 条常量表约 250 行、单文件阈值 2000 行，`check_code_budget.py` 复验。

## Migration Plan

无运行时迁移：不改快照 / 回放 / 网络包格式、不 bump 三版本号。回滚只需还原表与签名，golden hash 不变。

## Open Questions

无。逐 code 条件逻辑 / `AbilityMetaData` 字段语义 / AI 施法决策由后续独立 change 规格门拍板。
