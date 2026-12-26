# 决策纪要 — `ability-behavior-primitives`

> 取料纪律：基于仓库 artifacts 与本机只读核实回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 现状码表：13 种 `EffectKind` / 码 0–12、9 种 `BehaviorKind`、`BEHAVIOR_KIND_COUNT = 9` | `crates/w3-core/src/gameplay.rs:302-325,520-555`、`crates/w3-core/src/ability_system.rs:43,497-567` |
| C2 | `BehaviorCatalog::synthetic()` 由 `ALL` 注册并进 `compute_defs_hash()`；`BuffCategory::from_effect_kind()` 是穷尽匹配 | `ability_system.rs:587-598,874`、`gameplay.rs:630-640` |
| C3 | `apply_ability_effect()` 九个分支写既有 `AbilitySystemState` 字段；`apply_effect()` 把非旧四原语转交它 | `crates/w3-core/src/sim_match_combat.rs:563-608,612-800` |
| C4 | openwar3 动作类别与组合式 handler | `src/sim/spells.ts:38,1316,1814,5390,5399,842`；`SPELL_HANDLERS` 199 个 code |
| C5 | Warsmash 行为 DSL 动作类别（16 文件 / 76 条 abilityList / 343 种 type，只读统计） | `core/assets/abilityBehaviors/*.json`；`CAbility*.java` 279 个 |
| C6 | 定义层哈希变化不 bump 三版本号；golden hash 走合成定义路径、实现变化须两次实跑重取 | `docs/decisions/0002-determinism.md:163,166`、`openspec/changes/archive/2026-12-26-ability-truth-channel/decision-memo.md` |
| C7 | 四件套指纹与规格门机械校验口径 | `tools/scripts/verify_all.py:175-199,203-248`；`python tools/scripts/verify_all.py --fingerprint ability-behavior-primitives` 输出 `234e071997bc457044f72813e0134be1b41f1b7ace8af40d9a9138f64b5d1a7c` |

## 拍板决策（含被否备选与理由）

- **P1 不升级 JASS VM，Melee 标准技能走 code → 行为分派**；**P2 按 C1→C6 连续实施**。锚：用户 2026-12-26 拍板（本会话 `AskUserQuestion`），C1 `decision-memo.md` P1 / P2 与只核实结论（`src/sim/spells.ts` 不 import jass、`src/world/triggers.ts`）。本 change 沿用，不重复问人。
- **P3 只追加唯一稳定码，旧码逐字节不动**。锚：`design.md` D1、ADR 0002 稳定码契约。被否：重排码表贴近参考项目顺序（改变既有 `defs_hash` / 快照 / 回放字节语义）；用 `EffectDef.amount` 编码子类型（散落 magic number、无法查表分派、违反 OCP）。
- **P4 新增原语复用既有 `AbilitySystemState` 权威字段与 `Settlement`，零新增权威运行态字段、不 bump 三版本号**。锚：`design.md` D2/D3、`0002-determinism.md:163` M1 先例。被否：为每种原语新增专属权威态字段（按 ADR 0002 §6-8 须四处同步 + bump + golden hash 重取 + 旧版本拒绝，且 C3 分派形状未定、此时定字段过早）。
- **P5 golden hash 按新实现连跑两次实跑重取**，不沿用 `0x04767bcef9797bc6`、不冒充可免跑。锚：`design.md` D3、M4 复核记录体例。

## 被否方向台账

- 复制 Warsmash Java / openwar3 TypeScript 代码进仓库：被否，AGPLv3 与 GPLv3 组合有条件（ADR 0001 复核点）、MIT 单向兼容但本项目按矩阵只读参考、不复制代码、不引入依赖、不作子模块。
- 把 openwar3 的 README / docs 实测与自述结论当作 WC3 玩法事实来源：被否，`UPSTREAM.md:46,92` T7 边界，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威。
- C2 提前接通「语义码 → 行为组合」分派或实现具名技能：被否，归 C3–C6 规格门拍板；C2 只提供原语面。

## 待确认项

- C3「语义码 → 行为组合注册表」的具体形状由 C3 规格门拍板，不影响本 change 的 specs / 方案 / 任务分解。
- 真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。

## 规则文档同步

- **结论（提案阶段）：需要同步，归档前按 §14 第 5 条执行。** 本 change 属玩法 change（`design.md` 引用 `R6` / `R7.6` / `S3` / `S4`），apply 收尾 MUST 在附录「规则 → 实现覆盖对照」R6 技能独立行末列就地追加 C2 结论、在 §15 变更记录追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「效果 / 行为原语集合与统一结算消费点已接线、语义码分派（C3）与具名技能（C4–C6）仍未承接」，实现状态仍按附录三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。
- `tools/scripts/verify_all.py::rule_doc_sync_check()` 对本小节做「存在且非空」的结构门禁；结论真实性由 `critic` 清单第 13 项复核。

## 移植文档同步

- 未触及：本 change 不是移植考古 change，无 `warsmash` / `vera20k` 上游 token 对应的新考古结论需回写 `docs/porting/**`；只读参考对照结论已落在 `design.md`「## 参考项目对照」与 `proposal.md` Impact，按 `docs/porting/00-索引.md` 的 L3 推导层边界不覆盖权威层。

## 规格门

- status: approved
- fingerprint: 234e071997bc457044f72813e0134be1b41f1b7ace8af40d9a9138f64b5d1a7c
- approved_by: 用户（2026-12-26 拍板「不升级 JASS VM、技能走 code 分派」与「按 C1→C6 连续实施」，批准 C2 方案与拆分）
- date: 2026-12-26

## 验证记录（apply 收尾）

- Debian13 VM：`cargo test --workspace --no-fail-fast` 131 组 `test result: ok` / 0 failed（`/tmp/c2_final2.log`）、`cargo test -p w3-core --test determinism` 35 passed、`cargo fmt --all -- --check` 通过、`cargo check --workspace` 通过。
- golden hash 按新实现连跑两次实跑重取：`frames=40 final_hash=0xaf2ac97d2437a5dc schema=golden-hash/1` 两次逐字节一致；分层哈希链基线重取 `0xe1fc542133544883`（`gameplay_architecture_reverse_validation` 断言）。
- 本机只读门禁：`check_code_budget.py` `over_limit_files=0 over_limit_functions=0`、`check_encoding.py` OK；VM 无 `.git` 故 `verify_all.py` 的 `asset_scan` 与 `check_*` 的 `git ls-files` 步骤在本机单独等价执行。
- 形态①反向验证：`tests/ability_behavior_primitives.rs` 的全码唯一往返 / 目录码集合覆盖 / 未知码拒绝 / 扩展原语写既有权威态 / 元断言；`payload_tests` 空闲码由 13 更新为 21，`ability_common::command_stream` 保持九原语帧流。
