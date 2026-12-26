# Proposal — unit-building-item-skills

## Why

C1–C5 已接通技能真值通道 / 行为原语 / 语义码分派并补齐四族英雄与中立分域判据；剩余 `AbilityCategory::Unit` / `Item` / `NeutralItem` 分类（四族兵种 / 建筑挂载技能、道具技能）尚无收口判据，且 1.0 技能全量六棒的「真窗口人工验收」清单需如实登记、不代签。本 change 是六棒第六棒：按余下分类补齐收口判据、核对命令卡 / 商店 / R7.6 道具效果边界既有契约，并按 §14 第 5 条同步规则文档与里程碑，不改既有确定性契约、不冒充人工验收通过。

## What Changes

- 新增收口判据：按 `SYNTHETIC_ABILITY_CATALOG` 的 `Unit` / `Item` / `NeutralItem` 条目构造施法帧流，经 C3 分派与 C2 消费点结算，断言双实例逐帧哈希 / 快照一致与权威态派生记录；核对 R7.6 道具效果仍走 `EffectDef` 组合、不引入 JASS VM。
- 核对既有命令卡 / 商店 / 拾取联动的只读契约由既有回归覆盖，不新增表现层写入权威状态的路径。
- 零内核实现改动、零新增权威运行态字段、不改四处同步 / proto / 快照形状 / 三版本号、golden hash 不变。
- 按 §14 第 5 条登记真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 比对一律「待人工 / 待 VM」、不标通过；不改 JASS VM（用户 2026-12-26 拍板）。

## Capabilities

- **New Capabilities**: 无。
- **Modified Capabilities**: `ability-system`（ADDED requirement「兵种建筑物品技能收口判据与人工验收清单」及其 Scenario）。

## Impact

- 代码：仅新增 `crates/w3-core/tests/unit_building_item_skills.rs`；`crates/**` 其余零改动。
- 测试：三类余下分类全量帧流、双实例逐帧哈希 / 快照一致、R7.6 边界静态断言、形态①反向验证。
- 文档：`docs/decisions/0002-determinism.md` 复核记录、`docs/references/WC3-MELEE-RULES.md` 附录 R6 / R7 行末列与 §15、`docs/roadmap/1.0-gameplay-milestones.md` §8；六棒收口结论与人工验收清单如实登记。
- 参考项目：`WarsmashModEngine`（AGPLv3，固定提交 `f9e0aeed`，矩阵 T4）只读借鉴 `abilities/build/*` / `abilities/item/*` 与 `abilityBehaviors/itemSimple.json` 的分类；`openwar3`（MIT，固定提交 `f66d2830`，矩阵 T7）只读借鉴 `KNOWN_ABILITIES` 的单位 / 物品 code 分组与 `SpellApi` 组合式 handler。均不复制代码 / 不引入依赖 / 不作子模块；openwar3 实测与自述结论不作 WC3 玩法事实来源（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）。
