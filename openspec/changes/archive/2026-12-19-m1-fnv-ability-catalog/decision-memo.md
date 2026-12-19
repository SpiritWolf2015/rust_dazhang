# 决策纪要 — `m1-fnv-ability-catalog`

> 取料纪律：基于仓库 artifacts 回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。
> 流程偏差如实登记：本 change 是**追溯补规格** —— 实施先于 change 完成并本地提交 `f6eb224`，按用户 2026-12-19「M1 至此收口，现在直接新建相关 openspec 的 change 并归档」补建，不冒充「先规格门再 apply」的全程合规。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 方案 B「整包替换 FNV 空间」是 2026-12-03 用户拍板，ADR 0001 路径 A 要求真值只以玩家本机合法导出表为唯一来源、仓库默认常量保持合成中性 | `docs/references/WC3-MELEE-RULES.md` §0.1 技能系统口径；`docs/decisions/0001-assets.md` 路径 A；`docs/roadmap/1.0-gameplay-milestones.md` §8 方案 B 行 |
| C2 | `AbilityCatalog::hash()` 已把 8 个字段编入 `compute_defs_hash()`，`with_ability_system` 已存在，故内核无需改动 | `crates/w3-core/src/ability_system.rs:740-752`；`crates/w3-core/src/gameplay.rs:816-820` |
| C3 | 两张必需导出表及其列组合可自查，无需人工逐项核对 | 本机 `local_data/tables/Units/AbilityData.yaml`（803 行 / 799 distinct alias）与 `UnitAbilities.yaml`（836 行）；`local_data/tables/AbilityAudit.yaml` 计数分布；`tools/scripts/gen_ability_audit.py:26-27` |
| C4 | Warsmash 技能列表结构语义的既有已核锚 | `docs/references/WC3-MELEE-RULES.md` §15 M1 第七块行：`CUnitData.java:516-517,752`、`CAbilityData.java:340-344`；附录「参考项目佐证锚」`WC3-MELEE-RULES.md:367` |
| C5 | ADR 0002 下「定义层哈希变化、无格式变更不 bump」先例 | `docs/decisions/0002-determinism.md` 2026-11-29 块二复核记录与 2026-12-19 复核段；`crates/w3-core/examples/golden_hash.rs` 实跑 `final_hash=0x64b716e1af322186` |
| C6 | 玩法 change 的规格必须引用 `R-x.y` 且规则文档同步结论入 §15 / 附录覆盖对照 | `openspec/config.yaml:70,72,89`；`tools/scripts/verify_all.py:256-294` |

## 拍板决策（含被否备选与理由）

- **P1 落位范围取「全量派生」**。锚：2026-12-19 用户经 `AskUserQuestion` 选择「全量派生（推荐）」；`docs/roadmap/1.0-gameplay-milestones.md` §8 M1 第八块行。被否：①「四族英雄先行」—— client 顺延项分段仍需读合成常量、边界不干净；②「暂不重写转 M2」—— M1 无法收口、与方案 B 口径冲突。
- **P2 内核零改动、三版本号不 bump、golden hash 不重取**。锚：`docs/decisions/0002-determinism.md` 2026-12-19 复核段；`crates/w3-core/src/ability_system.rs:740`；`cargo run -p w3-core --example golden_hash` 输出 `final_hash=0x64b716e1af322186`。被否：按通用 ADR 0002 全套 bump 21→22 —— 无格式 / 布局变更依据且会引入约百处机械替换。
- **P3 合成常量表保留为无导出数据的开发夹具回落**。锚：`crates/w3-client/src/melee/defs.rs:748`；`openspec/specs/ability-system/spec.md` Scenario「人工逐项核对与真实清单固化」。被否：删除 `SYNTHETIC_ABILITY_CATALOG` —— 会让开发夹具在缺导出数据时无清单可用、破坏既有 `AbilitySystemDefinitions::synthetic()` 默认路径。
- **P4 追溯补规格并直接归档，不重走完整规格门**。锚：用户 2026-12-19「M1 至此收口，现在直接新建相关 openspec 的 change 并归档」；本文件「流程偏差如实登记」。被否：假装实施前已过规格门并代填 `approved_by` —— 不拿沉默当授权、不冒充人拍板。

## 被否方向台账

- **R1 把导出表清单逐项人工核对后固化成编译期常量表** → 与方案 B / ADR 0001 路径 A 冲突，已由 2026-12-18 方案 B 口径就地更新否定（`WC3-MELEE-RULES.md` §15 方案 B 行）；若 ADR 0001 路径发生改变 MUST 整体重估。
- **R2 本 change 接通行为原语真值** → `behavior_id` 仅为稳定派生中性键，真值接通归 M6 完整 JASS VM + 触发器批次；若 M6 范围调整 MUST 重估，不沿用旧否决。

## 待确认项（如实标注，不冒充已拍板）

- 行为原语真值接通的具体形状 → 待 M6 完整 JASS VM + 触发器批次拍板（锚：`docs/roadmap/1.0-gameplay-milestones.md` §8 M6 行）。
- CI 双平台 `verify_all.py` 与真窗口人工验收结论 → 按 `CODEBUDDY.md §10` 归人工或 VM，AI 不代签、不标通过；`git push` 由人工执行。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免（本 change 两项均为制度性 / 后续批次归属，已显式登记、不阻塞归档）。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- 本次触及 `docs/references/WC3-MELEE-RULES.md`：附录「规则 → 实现覆盖对照」R6 技能独立行末列已就地订正「`SYNTHETIC_ABILITY_CATALOG` 合成段重写到 FNV 空间属后续块、尚未实施」为 2026-12-19 已实施口径（含 `ability_catalog=799` 与不 bump 说明）；§15 已追加「2026-12-19（1.0 迭代 M1 第八块）」变更记录行。
- 未改任何 `R-x.y` 规则条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / §13.7 现状 / 参考项目数量（仍五个）；`docs/roadmap/1.0-gameplay-milestones.md` §8 与 ADR 0002 复核记录同步完成。
- 依据：`openspec/config.yaml:72,89` 与 `WC3-MELEE-RULES.md §14` 第 5 条；`rule_doc_sync_check()` 对本 change 的 `waived` 状态豁免结构校验，本小节仍按内容层如实填写。

## 移植文档同步

- 本次不触及 `docs/porting/**`：change 是规格补录与实现状态同步，未产出新的 Warsmash / vera20k 考古对照报告，也没有新的上游 token 结论需要回写。
- 未同步依据：`openspec/config.yaml:90` .tasks 规则仅约束「新建/编辑 `docs/porting/**/*.md` 的任务」，本 change tasks 无此类任务；复用的是 `WC3-MELEE-RULES.md` 附录既有已核锚，不跨 token 堆放、不把推导层结论写成权威事实。

## 规格门

- status: waived
- reason: 追溯补规格、实施已完成并提交 `f6eb224`；按用户 2026-12-19「直接新建相关 openspec 的 change 并归档」授权跳过完整规格门，不冒充 `approved`、不代填 `approved_by` 与 `fingerprint`。四件套与决策纪要均已 `openspec validate` 校验，归档后 change 不再属 active，不触发 `spec_gate_check()` 的 fail-closed 信号。
