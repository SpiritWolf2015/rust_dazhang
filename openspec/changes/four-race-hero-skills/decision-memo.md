# 决策纪要 — `four-race-hero-skills`

> 取料纪律：基于仓库 artifacts 与本机只读核实回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 既有 `learn_ability()` 按 `HeroUltimate` + `level < 6`、`entry.levels`、`hero_skill_points` 校验 | `crates/w3-core/src/sim_match_combat.rs:869` |
| C2 | 技能点 / 等级 / 冷却 / 施法记录权威态与只读 HUD 投影 | `crates/w3-core/src/ability_runtime.rs`、`crates/w3-client/src/ability_hud.rs:50` |
| C3 | C3 已把语义码注册表接到 `resolve_effects()`，C2 已提供 17 原语消费点 | `openspec/changes/archive/2026-12-26-ability-code-dispatch/`、`.../2026-12-26-ability-behavior-primitives/` |
| C4 | R6 技能独立行仍为「部分落地」、真窗口人工验收未承接 | `WC3-MELEE-RULES.md:409` |
| C5 | 四件套指纹与规格门机械校验口径 | `tools/scripts/verify_all.py:175-199,203-248`；指纹 `d7e52eaf3281229372c4fbec69d8aadda7918032edb8bb47a3766b7c63f05f8a` |

## 拍板决策（含被否备选与理由）

- **P1 不升级 JASS VM，Melee 标准技能走 code → 行为分派**；**P2 按 C1→C6 连续实施**。锚：用户 2026-12-26 拍板（本会话 `AskUserQuestion`），C1–C3 `decision-memo.md` P1 / P2。本 change 沿用。
- **P3 判据由既有公开接缝构造，零内核实现改动**。锚：`design.md` D1、`sim_match_combat.rs:869`。被否：修改 `learn_ability()` 加分域特判（引入席位 / code 白名单、违反 OCP 与 ADR 0004 零真值入库）。
- **P4 判据不冒充规则已完整实现 / 人工验收**，状态仍「部分落地」、不升级。锚：`design.md` D2/D3、附录三态判定 / §14 第 5 条。被否：把 CPU 判据写成「四族英雄技能已完整实现」（真窗口 8.x 人工清单未执行、不代签）。

## 被否方向台账

- 复制 Warsmash Java / openwar3 TypeScript 代码进仓库：被否，AGPLv3 与 GPLv3 组合有条件（ADR 0001 复核点）、MIT 单向兼容但本项目按矩阵只读参考、不复制代码、不引入依赖、不作子模块。
- 把 openwar3 的 README / docs 实测与自述结论当作 WC3 玩法事实来源：被否，`UPSTREAM.md:46,92` T7 边界。
- C4 提前实现酒馆 / 中立 / 野怪（C5）或兵种 / 建筑 / 物品（C6）：被否，归各自规格门拍板。

## 待确认项

- C5 / C6 的分域判据由各自规格门拍板，不影响本 change 的 specs / 方案 / 任务分解。
- 真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。

## 规则文档同步

- **结论（提案阶段）：需要同步，归档前按 §14 第 5 条执行。** 本 change 属玩法 change（`design.md` 引用 `R6` / `S3`），apply 收尾 MUST 在附录「规则 → 实现覆盖对照」R6 技能独立行末列就地追加 C4 结论、在 §15 变更记录追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「C4 四族英雄技能分域 CPU 判据已补、真窗口人工验收与 C5 / C6 仍未承接」，实现状态仍按附录三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。
- `tools/scripts/verify_all.py::rule_doc_sync_check()` 对本小节做「存在且非空」的结构门禁；结论真实性由 `critic` 清单第 13 项复核。

## 移植文档同步

- 未触及：本 change 不是移植考古 change，无 `warsmash` / `vera20k` 上游 token 对应的新考古结论需回写 `docs/porting/**`；只读参考对照结论已落在 `design.md`「## 参考项目对照」与 `proposal.md` Impact。

## 规格门

- status: approved
- fingerprint: d7e52eaf3281229372c4fbec69d8aadda7918032edb8bb47a3766b7c63f05f8a
- approved_by: 用户（2026-12-26 拍板「不升级 JASS VM、技能走 code 分派」与「按 C1→C6 连续实施」，批准 C4 方案与拆分）
- date: 2026-12-26

## 验证记录（apply 收尾）

- Debian13 VM：`cargo test --workspace --no-fail-fast` 全绿、`cargo test -p w3-core --test determinism` 35 passed、`cargo fmt --all -- --check` 通过；golden hash `0xaf2ac97d2437a5dc` 与 C2 / C3 一致。
- 新增判据：`crates/w3-core/tests/four_race_hero_skills.rs` 3 项、`crates/w3-client/tests/four_race_hero_hud.rs` 2 项；形态①反向验证（大招未达 6 级、技能点 / 等级上限、HUD 解锁投影缺陷态）+ 元断言。
- 本机只读门禁：`check_code_budget.py` / `check_encoding.py` / `check_source_conventions.py` / `check_porting_docs.py` / 资产扫描均通过；VM 无 `.git` 故需 `git ls-files` 的步骤在本机等价执行。

