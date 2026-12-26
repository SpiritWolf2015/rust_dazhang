# 决策纪要 — `ability-code-dispatch`

> 取料纪律：基于仓库 artifacts 与本机只读核实回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 断链：`resolve_effects()` 只返回 `AbilityDef.effects` 与按 `behavior` ID 注册的原语；`semantic_code` 无人消费 | `crates/w3-core/src/gameplay.rs:2761`、`crates/w3-app/src/inject.rs:443`、`WC3-MELEE-RULES.md:409` |
| C2 | C1 注入 `semantic_code` / `levels`；C2 提供 17 原语与统一消费点 | `openspec/changes/archive/2026-12-26-ability-truth-channel/`、`.../2026-12-26-ability-behavior-primitives/` |
| C3 | 本机导出 `AbilityData.yaml` 结构特征只读聚合：95 列 / 803 行，`code` 799、`targs` 3199、`Area` 2388、`Rng` 3184、`UnitID` 272、`BuffID` 685、`EfctID` 113、`DataA` 3164、`Dur` / `HeroDur` / `Cost` / `Cool` 各 3187 | `local_data/tables/Units/AbilityData.yaml` 头部与列统计（gitignored，仓库文件外证据，只记结构计数） |
| C4 | Warsmash / openwar3 的 code 分派形态 | `CAbilityData.java:76,362`（113 个 code → 工厂）；`src/data/abilities.ts:680,1655`、`src/sim/spells.ts:1814`（199 个 code → Handler） |
| C5 | ADR 0001 路径 A / ADR 0004 禁止四字符 rawcode / MPQ 派生名称 / 数值字面量入库，且 `ability_system.rs:19-21` 禁止四字符 ID → DefId 映射层 | `docs/decisions/0001-license.md`、`0004`、`crates/w3-core/src/ability_system.rs:19-21` |
| C6 | 四件套指纹与规格门机械校验口径 | `tools/scripts/verify_all.py:175-199,203-248`；`python tools/scripts/verify_all.py --fingerprint ability-code-dispatch` 输出 `dc92e6cd3ab22e35fa96c617307e29ad8b71e6c6ee63cc3bcc80157967b4d525` |

## 拍板决策（含被否备选与理由）

- **P1 不升级 JASS VM，Melee 标准技能走 code → 行为分派**；**P2 按 C1→C6 连续实施**。锚：用户 2026-12-26 拍板（本会话 `AskUserQuestion`），C1 / C2 `decision-memo.md` P1 / P2 与只核实结论（`src/sim/spells.ts` 不 import jass、`src/world/triggers.ts`）。本 change 沿用。
- **P3 行为组合由导出表结构特征派生，不写 code → 语义表**。锚：`design.md` D1、C3 结构计数、ADR 0001 路径 A。被否：① 在仓库写 `code → 行为原语` 常量表（违反 ADR 0001 / 0004 与四字符 ID → DefId 映射层禁令，199 / 113 个 code 无法逐项人工核对）；② 复用 M1 的 `behavior_id`（`behavior:<alias>` 中性键，不携带 code 分派语义）；③ 由 `AbilityMetaData.slk` 字段名推导（本机当前导出目录无该表产物、`w3-content::metadata` 未覆盖技能字段，作为可选后续增强、不阻塞 C3）。
- **P4 注册表是定义层内容，零新增权威运行态字段、不 bump 三版本号、golden hash 不变**。锚：`design.md` D2/D3、C1 / C2 复核记录先例。被否：把注册表放进 `AbilitySystemState`（冻结定义内容不随帧变化，进状态哈希破坏 ADR 0002 §5 分层且触发四处同步与版本号 bump）。
- **P5 结构派生与参考项目逐 code 手工 handler 的差异按 `[取舍]` 如实登记**，C4–C6 按分域规则细化、不冒充已逐项对齐。锚：`design.md`「合规差异」、`WC3-MELEE-RULES.md` 附录三态判定 / §14 第 5 条。

## 被否方向台账

- 复制 Warsmash Java / openwar3 TypeScript 代码进仓库：被否，AGPLv3 与 GPLv3 组合有条件（ADR 0001 复核点）、MIT 单向兼容但本项目按矩阵只读参考、不复制代码、不引入依赖、不作子模块。
- 把 openwar3 的 README / docs 实测与自述结论当作 WC3 玩法事实来源：被否，`UPSTREAM.md:46,92` T7 边界，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威。
- C3 提前实现四族 / 酒馆 / 建筑 / 兵种分域具名技能规则：被否，归 C4–C6 规格门拍板。

## 待确认项

- C4–C6 的分域规则细化由各自规格门拍板，不影响本 change 的 specs / 方案 / 任务分解。
- 真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。

## 规则文档同步

- **结论（提案阶段）：需要同步，归档前按 §14 第 5 条执行。** 本 change 属玩法 change（`design.md` 引用 `R6` / `R7.6` / `S3` / `S4`），apply 收尾 MUST 在附录「规则 → 实现覆盖对照」R6 技能独立行末列就地追加 C3 结论、在 §15 变更记录追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「语义码 → 行为组合的数据驱动分派已接线、分域具名技能（C4–C6）与真窗口人工验收仍未承接」，结构派生与逐 code 手工 handler 的差异按 `[取舍]` 登记；实现状态仍按附录三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。
- `tools/scripts/verify_all.py::rule_doc_sync_check()` 对本小节做「存在且非空」的结构门禁；结论真实性由 `critic` 清单第 13 项复核。

## 移植文档同步

- 未触及：本 change 不是移植考古 change，无 `warsmash` / `vera20k` 上游 token 对应的新考古结论需回写 `docs/porting/**`；只读参考对照结论已落在 `design.md`「## 参考项目对照」与 `proposal.md` Impact，按 `docs/porting/00-索引.md` 的 L3 推导层边界不覆盖权威层。

## 规格门

- status: approved
- fingerprint: dc92e6cd3ab22e35fa96c617307e29ad8b71e6c6ee63cc3bcc80157967b4d525
- approved_by: 用户（2026-12-26 拍板「不升级 JASS VM、技能走 code 分派」与「按 C1→C6 连续实施」，批准 C3 方案与拆分）
- date: 2026-12-26

## 验证记录（apply 收尾）

- Debian13 VM：`cargo test --workspace --no-fail-fast` 全绿、`cargo test -p w3-core --test determinism` 35 passed、`cargo fmt --all -- --check` 通过、`cargo check --workspace` 通过。
- golden hash 实跑 `0xaf2ac97d2437a5dc` 与 C2 记录逐字节一致（合成定义路径不注入注册表）；`inject_export` 端到端 `ability_behaviors=367`（799 个语义码中 367 个有结构特征、其余中性回落）、`defs_hash` 随注册表注入变化，属 ADR 0004 内容身份校验范畴。
- 形态①反向验证：内容层缺列缺陷态（`ability_behaviors_missing_column_defect_is_detected`）、app 注入注册表剥离态（`ability_behavior_registry_enters_defs_hash`）与跨 crate 位表契约断言。
- 本机只读门禁：`check_code_budget.py` / `check_encoding.py` / `check_source_conventions.py` / `check_porting_docs.py` / 资产扫描均通过；VM 无 `.git` 故需 `git ls-files` 的步骤在本机等价执行。

