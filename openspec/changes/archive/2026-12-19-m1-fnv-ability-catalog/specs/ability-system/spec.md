# Spec Delta

## MODIFIED Requirements

### Requirement: FNV 空间派生与零资产边界

清单条目与分类 SHALL 在运行时由本机导出 `UnitAbilities.heroAbilList` / `abilList` + `AbilityData` 自动派生，不要求逐条人工核对；导出数据属**仓库文件外证据、不入库**（ADR 0001 路径 A），系统 MUST NOT 把 MPQ 派生名称 / 四字符 rawcode / 数值字面量写进仓库提交物或四件套。**落位规则**已于 2026-12-19 由用户拍板「全量派生」并实施：`AbilityData` 的 `alias` / `race` / `hero` / `item` / `levels` / `reqLevel` 与 `UnitAbilities.heroAbilList` 顺序组合派生席位 / 族别 / 分类 / 英雄槽位，`definition_id()` FNV-1a 32 派生权威 `DefId` 后经 `with_ability_system` 注入；日期与依据登记在 `docs/decisions/0002-determinism.md` 与 `WC3-MELEE-RULES.md §15`（§14 第 2 条）。实际条目数由导出表行数如实登记、MUST NOT 臆造精确数字。

#### Scenario: 人工逐项核对与真实清单固化

- **WHEN** 按落位规则从本机导出 `UnitAbilities.heroAbilList` / `abilList` + `AbilityData`（`alias` / `code` / `race` / `hero` / `levels` / `reqLevel` 列）运行时派生清单，经 `w3-content::parse_ability_catalog` 与 `w3-app::build_ability_catalog` 注入冻结定义；`SYNTHETIC_ABILITY_CATALOG`（`crates/w3-core/src/ability_system.rs:492`）与 `FOUR_RACE_ABILITY_CATALOG`（`crates/w3-client/src/melee/defs.rs:748`）保留为无导出数据时的开发夹具合成回落
- **THEN** 清单条目与分类由导出表自动派生、键落在 `definition_id()` FNV 空间；实际条目数由表行数如实登记、不臆造精确数字；落位规则与日期依据登记在 `docs/decisions/0002-determinism.md` / `WC3-MELEE-RULES.md §15`，无「已逐项人工核对完成」措辞（该项已由方案 B 取代）；`python tools/verify_all.py` 资产扫描通过、`git ls-files` 无导出数据入库（ADR 0001 / `WC3-MELEE-RULES.md §14`）

#### Scenario: 两层张力不被读成矛盾

- **WHEN** 核对「运行时真值以本机导出表为唯一来源」与「提交物零资产 / 仓库默认常量合成中性」两种表述
- **THEN** 两者被显式区分为两个层次：运行时可以有经典技能的玩法语义与 UI 呈现（数据留玩家本机），提交物只含合成中性默认常量与 FNV 派生键、不含四字符 rawcode / 专名 / MPQ 派生数值字面量（S3 / R6 / R7.6 / ADR 0001 路径 A / 0004）（验证见 `tasks.md` 2.2）
