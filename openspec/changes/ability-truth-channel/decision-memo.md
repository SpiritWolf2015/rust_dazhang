# 决策纪要 — `ability-truth-channel`

> 取料纪律：基于仓库 artifacts 与本机只读核实回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 本轮断链：`freeze_definitions` 只把 `DataA1..DataI1` 映射成 `EffectKind::Damage`、`behavior: 0`；`behavior_id` 是 `behavior:<alias>` 中性键，不指向行为目录 | `crates/w3-app/src/inject.rs:254-289`、`:443`；`crates/w3-core/src/sim_match_combat.rs:629-636` |
| C2 | 内容层已解析但尚未消费的列：`code` / `targs1` / `Area1` / `Rng1` / `Dur1` / `HeroDur1` / `UnitID1` / `BuffID1` / `EfctID1` / `levels` | `crates/w3-content/src/definitions.rs:301-388` |
| C3 | 本机导出真值载体齐备：95 列 / 803 行，含 `DataA1..DataI{N}` 多等级列 | `local_data/tables/Units/AbilityData.yaml` 头部（gitignored，仓库文件外证据，只记结构不记数值） |
| C4 | Warsmash 按 base `code` 分派：113 个 code → `CAbilityTypeDefinition`；`getAbilityType()` 读 SLK `code` 列查表 | `CAbilityData.java:76,362`、上一轮 `CAbilityHero.java:117` 黄色警告成因 |
| C5 | openwar3 同构：`AbilityRegistry` 运行时合并 SLK、`KNOWN_ABILITIES` 322 code、`SPELL_HANDLERS` 199 code、`AbilityDef.levelData[rank-1]` 逐等级数值；`spells.ts` 不 import jass | `src/data/abilities.ts:278,680,1655`、`src/sim/spells.ts:1814`、`src/world/triggers.ts` |
| C6 | M1 已把清单全量派生到 FNV 空间（799 条）且 `behavior_id` 真值接通归后续批次 | `docs/decisions/0002-determinism.md:163`、`openspec/changes/archive/2026-12-19-m1-fnv-ability-catalog/decision-memo.md:28` |
| C7 | 定义层哈希变化不 bump 三版本号、golden hash 取合成定义路径不变 | `docs/decisions/0002-determinism.md:163`、`openspec/changes/archive/2026-12-20-m8-full-ui-alignment/` 收尾记录（golden hash `0x04767bcef9797bc6`） |
| C8 | 四件套指纹与规格门机械校验口径 | `tools/scripts/verify_all.py:175-199,203-248`；`python tools/scripts/verify_all.py --fingerprint ability-truth-channel` 输出 `8bdedc583e29cc6fb08501f24e903e43038e0b58ecc7b18e27542aa836359d75` |

## 拍板决策（含被否备选与理由）

- **P1 不升级 JASS VM，Melee 标准技能走 code → 行为分派**。锚：用户 2026-12-26 拍板（本会话 `AskUserQuestion` 选「不升级，技能走 code 分派」）；只读核实 `src/sim/spells.ts` 不 import jass、`src/world/triggers.ts` 说明 JASS VM 执行 `war3map.j` / `blizzard.j` melee 初始化与自定义地图触发器；本项目 M6 `crates/w3-core/src/jass_vm.rs` 已纳入 1.0 且按 `WC3-MELEE-RULES.md:186` R7.6 不直接执行任意 JASS 技能。被否：① 另立 change 对标 openwar3 完整 JASS VM（parser / AST / natives 表 / 执行 war3map.j）——不是技能实现前置、显著扩大规格面；② 先升级 VM 再做技能——推迟技能可见效果。
- **P2 按 C1→C6 连续实施六个 change**。锚：用户 2026-12-26 拍板（本会话 `AskUserQuestion` 选「按 C1→C6 连续实施」）。被否：先只做 C1+C2 看效果（拆散用户要求的完整实现）；先只出四件套不写代码（与「完整实现」诉求不符）。
- **P3 语义码由 `code` 列 FNV 派生，不引入 code → 语义映射层**。锚：`design.md` D1、`ability_system.rs:19-21`、`WC3-MELEE-RULES.md:38` 方案 B 口径。被否：① 仓库写 `code → 行为语义` 常量表（违反 ADR 0001 路径 A / ADR 0004）；② 复用 M1 的 `behavior_id`（中性键，不携带 code 分派语义与等级真值，且 `WC3-MELEE-RULES.md:409` 已登记真值接通未承接，复用会掩盖断链）。
- **P4 新增字段全属定义层内容，零新增权威运行态字段、不 bump 三版本号**。锚：`design.md` D3/D4、`0002-determinism.md:163` M1 先例。被否：把等级真值放进 `WorldGameplayState`（会把定义层内容错误抬进状态哈希 / 快照，扩大确定性面并触发版本号 bump）。

## 被否方向台账

- 复制 Warsmash Java / openwar3 TypeScript 代码进仓库：被否，AGPLv3 与 GPLv3 组合有条件（ADR 0001 复核点）、MIT 单向兼容但本项目按矩阵只读参考、不复制代码、不引入依赖、不作子模块。
- 把 openwar3 的 README / docs 实测与自述结论当作 WC3 玩法事实来源：被否，`UPSTREAM.md:46,92` T7 边界，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威。
- C1 提前接通「语义码 → 行为组合」分派：被否，归 C3 规格门拍板；C1 只提供真值载体，避免中间态产生非确定性副作用。

## 待确认项

- C3「语义码 → 行为组合注册表」的具体形状由 C3 规格门拍板，不影响本 change 的 specs / 方案 / 任务分解（沿用 M1 `decision-memo.md:32` 先例，但本 change 不预设结论）。
- 真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。

## 规则文档同步

- **结论（提案阶段）：需要同步，归档前按 §14 第 5 条执行。** 本 change 属玩法 change（`design.md` 引用 `R6` / `R7.6` / `S3` / `S4`），apply 收尾 MUST 在附录「规则 → 实现覆盖对照」R6 技能独立行末列就地追加 C1 结论、在 §15 变更记录追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「定义层多等级真值通道与语义码已接线、语义码本 change 不消费、行为原语真值接通与真窗口人工验收仍未承接」，实现状态仍按附录三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。
- `tools/scripts/verify_all.py::rule_doc_sync_check()` 对本小节做「存在且非空」的结构门禁；结论真实性由 `critic` 清单第 13 项复核。

## 移植文档同步

- 未触及：本 change 不是移植考古 change，无 `warsmash` / `vera20k` 上游 token 对应的新考古结论需回写 `docs/porting/**`；只读参考对照结论已落在 `design.md`「## 参考项目对照」与 `proposal.md` Impact，按 `docs/porting/00-索引.md` 的 L3 推导层边界不覆盖权威层。

## 规格门

- status: approved
- fingerprint: 8bdedc583e29cc6fb08501f24e903e43038e0b58ecc7b18e27542aa836359d75
- approved_by: 用户（2026-12-26 拍板「不升级 JASS VM、技能走 code 分派」与「按 C1→C6 连续实施」，并批准本 change 的方案与拆分）
- date: 2026-12-26
