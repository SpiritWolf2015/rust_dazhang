# 决策纪要 — `neutral-tavern-skills`

> 取料纪律：基于仓库 artifacts 与本机只读核实回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 顺延项全量分类：`NeutralHero` / `NeutralHeroUltimate` / `Creep` / `NeutralUnit` / `NeutralItem` | `crates/w3-core/src/ability_system.rs:154` |
| C2 | `learn_ability()` 按 `HeroUltimate` + `level < 6`、`entry.levels`、`hero_skill_points` 校验 | `crates/w3-core/src/sim_match_combat.rs:869` |
| C3 | C3 分派 / C2 消费点 / C4 判据范式 | `openspec/changes/archive/2026-12-26-ability-code-dispatch/`、`.../four-race-hero-skills/` |
| C4 | R8 / R9 与酒馆条款、R6 技能独立行仍「部分落地」 | `WC3-MELEE-RULES.md:190-218,409` |
| C5 | 指纹与规格门机械校验口径 | `tools/scripts/verify_all.py:175-199,203-248`；指纹 `a9ac8185e80fa2f40e0def45400ace0550791087269601f0c44dfbff41546fd8` |

## 拍板决策（含被否备选与理由）

- **P1 不升级 JASS VM，Melee 标准技能走 code → 行为分派**；**P2 按 C1→C6 连续实施**。锚：用户 2026-12-26 拍板（本会话 `AskUserQuestion`），C1–C4 `decision-memo.md` P1 / P2。本 change 沿用。
- **P3 判据由既有公开接缝构造，零内核实现改动**。锚：`design.md` D1、C4 范式。被否：为中立分类新增 `learn_ability()` 特判（引入分类白名单、违反 OCP 与 ADR 0004）。
- **P4 判据不冒充规则已完整实现 / 人工验收**，状态仍「部分落地」、不升级。锚：`design.md` D2/D3、附录三态判定 / §14 第 5 条。被否：把 CPU 判据写成「酒馆 / 野怪技能已完整实现」（真窗口 8.x 人工清单未执行、不代签）。

## 被否方向台账

- 复制 Warsmash Java / openwar3 TypeScript 代码进仓库：被否，AGPLv3 与 GPLv3 组合有条件（ADR 0001 复核点）、MIT 单向兼容但本项目按矩阵只读参考、不复制代码、不引入依赖、不作子模块。
- 把 openwar3 的 README / docs 实测与自述结论当作 WC3 玩法事实来源：被否，`UPSTREAM.md:46,92` T7 边界。
- C5 提前完成兵种 / 建筑 / 物品技能收口（C6）：被否，归 C6 规格门拍板。

## 待确认项

- C6 的收口判据由 C6 规格门拍板，不影响本 change 的 specs / 方案 / 任务分解。
- 真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。

## 规则文档同步

- **结论（提案阶段）：需要同步，归档前按 §14 第 5 条执行。** 本 change 属玩法 change（`design.md` 引用 `R6` / `R8` / `R9` / `S3` / `S5` / `S6`），apply 收尾 MUST 在附录「规则 → 实现覆盖对照」R6 技能独立行末列就地追加 C5 结论、在 §15 变更记录追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「C5 中立 / 酒馆分域 CPU 判据已补、真窗口人工验收与 C6 仍未承接」，实现状态仍按附录三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。
- `tools/scripts/verify_all.py::rule_doc_sync_check()` 对本小节做「存在且非空」的结构门禁；结论真实性由 `critic` 清单第 13 项复核。

## 移植文档同步

- 未触及：本 change 不是移植考古 change，无 `warsmash` / `vera20k` 上游 token 对应的新考古结论需回写 `docs/porting/**`；只读参考对照结论已落在 `design.md`「## 参考项目对照」与 `proposal.md` Impact。

## 规格门

- status: approved
- fingerprint: a9ac8185e80fa2f40e0def45400ace0550791087269601f0c44dfbff41546fd8
- approved_by: 用户（2026-12-26 拍板「不升级 JASS VM、技能走 code 分派」与「按 C1→C6 连续实施」，批准 C5 方案与拆分）
- date: 2026-12-26

## 规格就地更新（apply 期，用户 2026-12-26 拍板覆盖）

- 形态①判据暴露既有 `learn_ability()` 只按 `AbilityCategory::HeroUltimate` 硬编码 6 级、未消费冻结清单 `level_req`，顺延项中立英雄大招不设门槛。按「1.0 迭代砍流程」口径与用户本会话「按 C1→C6 连续实施」拍板，就地同步 proposal / design / specs / tasks 四件套（不做分类白名单特判，改为 `level_req` 数据驱动泛化），重新登记四件套指纹 `a9ac8185…`；不冒充「未重审」、也不冒充已完整实现 / 已人工验收。

## 验证记录（apply 收尾）

- Debian13 VM：`cargo test --workspace --no-fail-fast` 全绿（仅既存 `gameplay_tests.rs` unused import warning，非本 change 引入）、`cargo test -p w3-core --test determinism` 35 passed、`cargo fmt --all -- --check` 通过；golden hash `0xaf2ac97d2437a5dc` 与 C2–C4 一致、无需重取。
- 新增 `crates/w3-core/tests/neutral_tavern_skills.rs` 3 项判据含形态①（剔除野怪条目、中立英雄大招未达 6 级）+ 元断言；C4 四族英雄判据回归不退化。
- `learn_ability()` 按 `level_req` 泛化后清理 `sim_match.rs` unused import；本机只读门禁 `check_code_budget.py` / `check_encoding.py` / `check_source_conventions.py` / `check_porting_docs.py` / 资产扫描均通过。

