# 决策纪要 — `unit-building-item-skills`

> 取料纪律：基于仓库 artifacts 与本机只读核实回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 余下分类：`Unit` / `Item` / `NeutralItem` | `crates/w3-core/src/ability_system.rs:154` |
| C2 | R7.6 道具效果 MUST 走既有 `EffectDef` 组合、MUST NOT 直接执行任意 JASS 技能 | `WC3-MELEE-RULES.md:186` |
| C3 | C3 分派 / C2 消费点 / C4–C5 判据范式与 `level_req` 泛化 | `openspec/changes/archive/2026-12-26-ability-code-dispatch/`、`.../neutral-tavern-skills/` |
| C4 | 命令排序键 / 30 Hz 整数帧 / 表现层只读边界 / 三态判定 | `CODEBUDDY.md §5`、`WC3-MELEE-RULES.md` 附录三态判定 / §14 第 5 条 |
| C5 | 指纹与规格门机械校验口径 | `tools/scripts/verify_all.py:175-199,203-248`；指纹 `43883e407c6d93381d29df39dcb77969a0a52b4f4d651ef66f42badd7163dc76` |

## 拍板决策（含被否备选与理由）

- **P1 不升级 JASS VM，Melee 标准技能走 code → 行为分派**；**P2 按 C1→C6 连续实施**。锚：用户 2026-12-26 拍板（本会话 `AskUserQuestion`），C1–C5 `decision-memo.md` P1 / P2。本 change 为六棒收口。
- **P3 判据由既有公开接缝构造，零内核实现改动**。锚：`design.md` D1、C4 / C5 范式。被否：为物品技能新增命令面变体（扩 `CommandKind` / proto 会触发版本号 bump 与四处同步，且 R7.6 已规定走既有 `EffectDef` 组合）。
- **P4 收口结论按三态判定如实登记、人工验收清单不代签**。锚：`design.md` D3、附录三态判定 / §14 第 5 条 / `CODEBUDDY.md §10`。被否：把六棒 CPU 回归全绿写成「技能已完整实现 / 已人工验收」（真窗口 8.x 人工清单 / CI 双平台门禁 / 双平台 golden hash 比对未执行、不代签）。

## 被否方向台账

- 复制 Warsmash Java / openwar3 TypeScript 代码进仓库：被否，AGPLv3 与 GPLv3 组合有条件（ADR 0001 复核点）、MIT 单向兼容但本项目按矩阵只读参考、不复制代码、不引入依赖、不作子模块。
- 把 openwar3 的 README / docs 实测与自述结论当作 WC3 玩法事实来源：被否，`UPSTREAM.md:46,92` T7 边界。
- 以 CPU 回归 / 离屏结果代签真窗口人工验收：被否，`CODEBUDDY.md §10` 人工独占与附录三态判定。

## 待确认项

- 真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。
- `git push` / 发布 / 合并 PR / 服务器与密钥操作由人工执行（CODEBUDDY.md §4 / §10），AI 只做本地提交。

## 规则文档同步

- **结论（提案阶段）：需要同步，归档前按 §14 第 5 条执行。** 本 change 属玩法 change（`design.md` 引用 `R6` / `R7.6` / `R13` / `S3` / `S4`），apply 收尾 MUST 在附录「规则 → 实现覆盖对照」R6 / R7 行末列就地追加 C6 收口结论、在 §15 变更记录追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「1.0 技能全量六棒 C1–C6 apply 已实施、CPU 回归全绿，但真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对仍待人工 / VM、不标通过」，实现状态仍按附录三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。
- `tools/scripts/verify_all.py::rule_doc_sync_check()` 对本小节做「存在且非空」的结构门禁；结论真实性由 `critic` 清单第 13 项复核。

## 移植文档同步

- 未触及：本 change 不是移植考古 change，无 `warsmash` / `vera20k` 上游 token 对应的新考古结论需回写 `docs/porting/**`；只读参考对照结论已落在 `design.md`「## 参考项目对照」与 `proposal.md` Impact。

## 规格门

- status: approved
- fingerprint: 43883e407c6d93381d29df39dcb77969a0a52b4f4d651ef66f42badd7163dc76
- approved_by: 用户（2026-12-26 拍板「不升级 JASS VM、技能走 code 分派」与「按 C1→C6 连续实施」，批准 C6 方案与拆分）
- date: 2026-12-26

## 验证记录（apply 收尾）

- Debian13 VM：`cargo test --workspace --no-fail-fast` 全绿、`cargo test -p w3-core --test determinism` 35 passed、`cargo fmt --all -- --check` 通过；golden hash `0xaf2ac97d2437a5dc` 与 C2–C5 一致、无需重取。
- 新增 `crates/w3-core/tests/unit_building_item_skills.rs` 3 项判据含形态①（剔除道具条目、乱序提交）+ 元断言；`inject_export` 端到端只输出聚合计数。
- 本机只读门禁：`check_code_budget.py` / `check_encoding.py` / `check_source_conventions.py` / `check_porting_docs.py` / 资产扫描均通过；VM 无 `.git` 故需 `git ls-files` 的步骤在本机等价执行。
- 六棒收口结论按三态判定如实登记，真窗口 8.x 人工清单 / CI 双平台门禁 / 双平台 golden hash 比对一律「待人工 / 待 VM」、不标通过、不代签。

