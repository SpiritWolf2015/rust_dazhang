# Spec Delta

## MODIFIED Requirements

### Requirement: 英雄技能点 / 等级 / 学习 / 升级与大招

系统 SHALL 以确定性权威状态承载英雄技能点、等级与已学技能等级，6 级解锁大招；学习 / 升级 MUST 经确定性命令面结算、逐帧可重放，并 SHALL 接到升级链（等级阈值 / 大招解锁 / 学习上限 / 冷却递减）按稳定 `EntityId` 顺序结算（R6.1 / R6.4 / R12.4 / ADR 0002）。升级链数值真值运行时读玩家本机合法导出表、MUST NOT 冻结进权威定义或入库（ADR 0001 路径 A / ADR 0004 / §14）。

#### Scenario: 技能学习逐帧确定

- **WHEN** 两实例交错推进同一「升级 → 学习 → 6 级学大招」命令帧流
- **THEN** 技能点 / 等级 / 各技能等级逐帧一致、`compute_state_hash()` 相等、`first_difference()` 返回 `None`；6 级前大招不可学、升级链按稳定序结算、`cargo test -p w3-core --test determinism` 全绿（R6.1 / R12.4 / ADR 0002 §6-8）

#### Scenario: 四族技能学习 / 升级 / 效果组合全量判据（S3 / R6.4）

- **WHEN** 以注入的四族定义构造每族技能学习 / 升级 / 效果组合脚本并推进到可判定帧
- **THEN** 升级链与技能分类按稳定 `EntityId` 顺序确定性产出、双实例逐帧哈希一致，四族技能全量 CPU 回归全绿（S3 / R6.4 / ADR 0002；验证：`cargo test -p w3-core` 四族技能全量回归 + 反向验证）

### Requirement: 行为原语注册表与 EffectKind 最小扩展

系统 SHALL 以既有 `EffectKind` 原语集（持续 AOE / zone、召唤、光环受益集、被动 proc 订阅、变身 / 状态切换、点目标、buff 分类移除、链接弹射、随机消费）承接多 `EffectDef` 组合序列，经单一 `BehaviorCatalog` 注册表按行为类型查表分派；注册新行为 MUST 为扩展而非散落分支，效果定义 → 行为目录 → 运行态分层 SHALL 只借鉴 `abilitybuilder` + `abilities` 的结构语义（R6 / R5 / R7.6 / ADR 0002 / OCP / `docs/references/UPSTREAM.md` 矩阵 T4）。MUST NOT 复制 AGPLv3 代码 / 引入 Java / LibGDX 依赖，MUST NOT 借本 capability 引入 JASS VM / 触发器（ADR 0001 / ADR 0003 / 里程碑 §8 M6 行）。

#### Scenario: OCP 注册表与四处同步

- **WHEN** 新增一种行为原语并在 `BehaviorCatalog` 注册后跑结算与哈希
- **THEN** 结算入口查表分派、无散落 `if behavior == ...` 分支；每个原语对应的权威运行态进入状态哈希 / 快照 / `first_difference()` / `restore_snapshot()` 四处同步，`cargo test -p w3-core --test determinism` 反例断言全绿（R6 / R12.4 / ADR 0002 §6-8 / SRP / OCP / DIP）

#### Scenario: 效果组合序列稳定序结算（R6 / R7.6）

- **WHEN** 同一效果组合序列在稳定码序与不稳定顺序下分别驱动两实例推进
- **THEN** 正式态按稳定码序与稳定 `EntityId` 序结算、双实例逐帧哈希与快照一致；不稳定顺序的退化实现令内容身份断言失败、恢复后通过，道具效果仍走 `EffectDef` 组合、无 JASS 直调（R7.6 / `CODEBUDDY.md §5` 形态①；验证：效果组合回归 + A-B 对照输出）

### Requirement: 顺延项技能全量纳入

系统 SHALL 把中立英雄 / 野怪 / 全部单位技能纳入技能系统全量实现，覆盖 1.0 范围 S3 / S5 / S6 与业务规则 R6 / R8 / R9 / R7.6（`WC3-MELEE-RULES.md:27-30,165-171,184,188-218`）；M4 承接的效果组合 / 升级链 / R5 真值消费 SHALL 使四族技能全量 CPU 判据可执行，MUST NOT 把「引用 `R-x.y`」冒充「该规则已实现」（附录三态判定 / §14 第 5 条）。世界内容余项归 M5、完整 JASS VM / 触发器与 AI 六类行为归 M6，不在本 capability 内（里程碑 §8 M5 / M6 行 / ADR 0003）。

#### Scenario: 顺延项全量范围与规则引用核对

- **WHEN** 核对 P11 归档件「已知限制」第 1 条（顺延项标已知限制）与本 change 的全量范围，并核对 `design.md` 引用的 S3 / S5 / S6 / R6 / R8 / R9 / R7.6
- **THEN** 中立英雄 / 野怪 / 全部单位技能均在全量实现范围内、无「顺延 / 已知限制」残留于行为契约；每个规则引用可在 `WC3-MELEE-RULES.md` 打开且标注 `[已核]` / `[待核]` / `[取舍]` 核实状态；`openspec validate m4-ability-effect-layer` 通过（S3 / R8 / R9 / §14）

#### Scenario: 四族技能全量回归与反向验证（S3 / R6 / CODEBUDDY.md §5）

- **WHEN** 分别构造四族技能学习 / 升级 / 效果组合脚本并刻意改坏分类查表顺序或让升级链漏接稳定序
- **THEN** 正式态四族技能全量 CPU 回归全绿、双实例逐帧哈希一致；退化态对应回归必失败、恢复后必通过，并加测试内反例元断言防恒真（S3 / R6 / R12.4 / ADR 0002；验证：`cargo test -p w3-core` 四族技能全量回归 + A-B 对照输出）
