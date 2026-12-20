# Spec Delta

## MODIFIED Requirements

### Requirement: 击杀收益结算

击杀野怪 SHALL 在 `w3-core` 共享结算服务结算经验给附近英雄（R6.1）、金币给击杀方（R8.3）与掉落（R7.2），MUST NOT 由表现层反写 `HeroState.xp` / `PlayerEconomy.gold` / 背包（ADR 0002 §5）。经验分摊 MUST 区分「进入分摊集合」与「实际入账」两环节（R6.5）；结算 SHALL 按稳定 `EntityId` 顺序、只结算一次、改动的权威字段同步进状态哈希 / 快照。M5 承接的 R8.2 野怪真实等级（`UnitBalance.slk.level`）与营地分级收益 SHALL 由运行时注入的本机合法导出表经既有 `DefinitionTables` 分层查表派生，MUST NOT 重建 M1 已删的 `CampScripts.yaml` / 冻结进权威定义或入库；绿 / 黄 / 红颜色阈值本机数据未编码、仍 `[待核]` 不臆造（R8.2 / R8.3 / ADR 0001 / 0004 / §14 / `WC3-MELEE-RULES.md:191,502`）。经验阈值 / 金币数值 / 分摊范围与满级英雄是否参与分摊仍 `[待核]`、不冻结（§14 / R6.5）。

#### Scenario: 击杀结算经验金币且逐帧一致（R6.1 / R8.3 / ADR 0002）

- **WHEN** 击杀一个野怪且附近有己方英雄，推进结算帧
- **THEN** `HeroState.xp` 与 `PlayerEconomy.gold` 按冻结定义确定性增长、结算只发生一次，逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节与同脚本基线一致；「击杀无收益 / 表现层反写 xp 或 gold」的退化实现令该断言失败（R8.3 / ADR 0002 §5-6 / Q9）

#### Scenario: 经验分摊两环节与重开无残留（R6.5 / R11.5 / R12.4）

- **WHEN** 多个英雄处于分摊范围并击杀野怪，随后以相同冻结定义与开局脚本重开一局
- **THEN** 分摊集合判定与经验入账按稳定顺序分离可验证、不重复入账；新一局 `victory.resolved == false`、不残留上一局 xp / gold / 掉落登记（R6.5 / R11.5 / R12.4 / ADR 0002 §8）

#### Scenario: 清野闭环与等级真值承接（R8.2 / R8.3 / ADR 0001 / 0004）

- **WHEN** 以注入的野怪等级 / 营地分级定义构造清野脚本，推进到击杀结算帧并与另一实例交错逐帧比对
- **THEN** 等级派生、经验分摊、金币入账与掉落抽取按稳定 `EntityId` 序只结算一次、双实例逐帧哈希与快照一致；真值走运行时注入、缺源表时中性回落且既有行为逐字节不变，仓库零导出表 / 原版字段名（R8.2 / R8.3 / R12.4 / ADR 0002 / §14）

### Requirement: 掉落表冻结常量与确定性抽取

掉落 SHALL 由「表 → 多个互斥 set → 概率条目」分层的合成原创编译期整数常量 `[待核]` 定义（R7.2 / R8.6），经 `compute_defs_hash` 进 `defs_hash` / `content_hash` 快照头部（ADR 0002）。死亡事件 MUST 幂等（同一死亡不重复掉落），同一互斥组 MUST NOT 同时掉两件；抽取结果 MUST 由冻结随机码决定、重放一致（R8.6）。真实导出 `droppedItemSets` / `itemTablePtr` / `randomItemTables` 与具体清单 / 概率 MUST NOT 入库、不因参考项目而「核实」（ADR 0001 / ADR 0004 / §14）。M5 承接的地图 JASS `ChooseRandomItemEx(ITEM_TYPE_*, level)` 掉落等级梯度 SHALL 作为运行时注入的等级分档查表驱动抽取，复用既有 match-owned 整数 LCG 消费序列、与 R7.3 市场刷新共用稳定序；MUST NOT 重建 M1 已删的 `DropTables.yaml` 或引入 JASS VM / 触发器（归 M6，R8.6 / R7.6 / ADR 0003 / `WC3-MELEE-RULES.md:191,502,536`）。

#### Scenario: 掉落表分层与零资产（R7.2 / R8.6 / ADR 0001）

- **WHEN** 在干净环境构造含掉落表的冻结定义并改动任意概率条目，对比 `content_hash()`
- **THEN** 构造成功、零文件 IO、表 / set / 条目分层均为编译期整数 `[待核]`，`content_hash()` 经 `compute_defs_hash` 改变并进入快照头部；漏接任一段的退化实现被断言拦截（ADR 0002 / R8.6 / `design.md` 结论 3 / 结论 5）

#### Scenario: 幂等死亡与同 seed 可复现（R8.6 / R7.2 / R12.4）

- **WHEN** 对同一野怪重复投递死亡通知，并以相同 `seed` 重放同一清野脚本两次
- **THEN** 掉落只结算一次、同一互斥组不产生两件、两次重放掉落逐帧一致（被状态哈希 / 快照检出）；墙钟 / `HashMap` 迭代顺序 / Godot `randomize()` 等非确定退化实现令该断言失败（R8.6 / ADR 0002 §2-4 / `design.md` 结论 5）

#### Scenario: 掉落等级梯度与确定性重放（R8.2 / R8.6 / ADR 0002 / §14）

- **WHEN** 以注入的掉落等级分档构造多次清野掉落，在帧 N 捕获含随机流状态的快照、恢复后继续跑到帧 M，并与同脚本基线比对
- **THEN** 抽取按等级分档与稳定 `EntityId` 序消费、`rng_state` / 消费序列从快照恢复、每帧哈希一致、`first_difference()` 为 `None`，同 seed 可复现且死亡 / 刷新幂等；把抽取顺序改成不稳定顺序或让随机流漏接哈希的退化实现令该断言失败、恢复后通过（R8.6 / R12.4 / `CODEBUDDY.md §5`）
