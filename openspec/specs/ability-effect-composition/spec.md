# ability-effect-composition Specification

## Purpose

本 capability 定义效果组合序列、行为原语全量分派、技能点 / 等级 / 学习 / 升级链与四族技能全量 CPU 判据的确定性契约，保证联机两端与回放按同一命令序列得到同一权威状态与逐帧哈希（S3 技能层细化 / R5 / R6 / R7.6 / ADR 0002）。

## Requirements

### Requirement: 效果组合序列经单一注册表确定性结算

系统 SHALL 把多 `EffectDef` 组合序列按稳定码序与稳定 `EntityId` 顺序结算到既有 `BehaviorCatalog` 注册表与 `AbilitySystemState` 权威运行态，覆盖 buff / 冷却 / 区域 zone / 召唤 / 链式弹射 / 被动 proc / 变身 / 光环受益集 / 点目标 / 随机消费；MUST 只读取权威单位状态与冻结整数输入，MUST NOT 引入墙钟 / 渲染帧率 / `HashMap` 迭代顺序 / `f32` / `f64` / 表现层独立随机源（R6 / R5 / R7.6 / ADR 0002 §2-3 / SRP / OCP）。效果定义 → 行为目录 → 运行态的分层 SHALL 只借鉴 `abilitybuilder` + `abilities` 的结构语义，MUST NOT 复制 AGPLv3 代码或引入 Java / LibGDX 依赖（ADR 0001 / `docs/references/UPSTREAM.md` 矩阵 T4）。

#### Scenario: 组合序列逐帧确定且四处同步（R6 / R12.4 / ADR 0002 §6-8）

- **WHEN** 两实例以同一「施法 → 效果组合 → 冷却 / 区域 / 召唤 / 链式 / 被动 proc」命令帧流交错逐帧推进，并捕获帧边界快照
- **THEN** 组合结算由唯一状态所有者按稳定序写入权威运行态、双实例逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致、`first_difference()` 为 `None`；新增权威字段 MUST 同步进状态哈希 / 快照 / `first_difference()` / `restore_snapshot()` 四处，恢复后从 N+1 继续不重复施放（`CODEBUDDY.md §5`；验证：`cargo test -p w3-core --test determinism` + 双实例逐帧哈希回归 + 形态①反例元断言）

#### Scenario: 注册表分派不散落分支（R6 / OCP / DIP）

- **WHEN** 新增一种行为原语并在 `BehaviorCatalog` 注册后跑结算与哈希
- **THEN** 结算入口查表分派、无散落 `if behavior == ...` 分支、无新增帧阶段 / 命令排序键 / `CommandKind` 变体；随机消费只从本帧唯一主 LCG 后继状态派生，MUST NOT 新增 per-skill 独立流（ADR 0002 §4；验证：注册表分派 CPU 回归 + `grep` 结构断言）

### Requirement: 技能升级链与四族技能全量 CPU 判据

系统 SHALL 把既有权威英雄技能点 / 等级 / 已学技能等级接到确定性命令面与升级链（等级阈值 / 6 级大招解锁 / 学习上限 / 冷却递减），按运行时玩家本机合法导出定义经既有 `FrozenDefinitions` 分层查表承接四族技能分类与解锁链；每族 SHALL 至少有覆盖技能学习 / 升级 / 效果组合的可执行 CPU 判据，双实例逐帧 `compute_state_hash()` 一致（S3 / R2 / R4 / R6.1 / R6.4 / R12.4 / ADR 0002 / P8 §5 U3 判据同精神）。条目数值 MUST NOT 冻结进权威定义或写进仓库提交物，导出数据留本机、不入库（ADR 0001 路径 A / ADR 0004 / §14）。

#### Scenario: 四族技能全量判据与升级链确定性（S3 / R6.1 / R6.4）

- **WHEN** 以合成 / 注入的四族定义构造每族技能学习 / 升级 / 效果组合脚本并推进到可判定帧
- **THEN** 技能点 / 等级 / 各技能等级与升级链按稳定 `EntityId` 顺序确定性产出、6 级前大招不可学、双实例逐帧哈希与快照一致，四族技能全量 CPU 回归全绿（R6.1 / R6.4 / ADR 0002；验证：`cargo test -p w3-core` 四族技能全量回归 + 双实例逐帧哈希）

#### Scenario: 条目真值与 R7.6 边界（R7.6 / ADR 0001 / ADR 0004）

- **WHEN** 复核四族技能条目来源、仓库提交物与道具效果结算路径
- **THEN** 条目运行时读玩家本机合法导出表、仓库零 MPQ 派生名称 / 四字符 rawcode / 数值字面量；`FrozenDefinitions` 默认常量保持合成中性 `[待核]`；道具 abilList / 效果一律走既有 `EffectDef` 组合与 `Settlement` 单一所有者、MUST NOT 直接执行任意 JASS 技能或引入 JASS / wtg 触发器 VM（R7.6 / N5 / ADR 0003；验证：`git ls-files` 资产扫描 + 注入链路 CPU 回归）

### Requirement: R5 真值消费与确定性反向验证

系统 SHALL 把既有 7×8 攻击类型 × 护甲类型克制矩阵查表、空中 / 溅射判据接到效果组合结算的伤害 / 目标过滤环节，保持 `SimFixed` Q47.16 整数数学与稳定顺序；R5.5 高地加成 1.0 是否纳入仍属待拍板项，MUST NOT 静默纳入（R5.1–R5.6 / §14 / ADR 0002 / ADR 0004）。涉及效果组合 / 升级链 / R5 消费的新增回归 MUST 证明缺陷态失败、修复态通过，仅「全绿」MUST NOT 视为完成（S3 / R5 / R6 / `CODEBUDDY.md §5` 形态① / ②）。

#### Scenario: 克制矩阵与空中 / 溅射消费（R5.3 / R5.4 / R5.6）

- **WHEN** 以不同攻击 / 护甲类型码、空中单位与溅射目标组合推进效果结算帧
- **THEN** 伤害按二维查表确定产出、空中 / 溅射按稳定 `EntityId` 序结算，双实例逐帧哈希一致、无 `f64` 进权威结算；倍率真值运行时读本机合法导出表、不入库（R5.3 / ADR 0002 / ADR 0004；验证：R5 消费 CPU 回归 + 双实例逐帧哈希）

#### Scenario: 缺陷态必失败（CODEBUDDY.md §5 形态① / ②）

- **WHEN** 刻意改坏被测代码（把组合序列改成不稳定顺序、让新增权威字段漏进哈希 / 快照、让升级链漏接稳定序）
- **THEN** 内容身份敏感性与 `first_difference()` 回归必失败、恢复后必通过，并保留命令输出或测试内反例元断言防恒真（R6 / R12.4 / ADR 0002；验证：A-B 对照输出 + 元断言 + `cargo test --workspace --no-fail-fast` 全绿）
