# Spec Delta

## ADDED Requirements

### Requirement: 技能多等级真值通道与语义码

系统 SHALL 在运行时由玩家本机合法导出 `AbilityData` 表派生并注入技能的逐等级真值与由 `code` 列 FNV-1a 32 派生的语义码，作为后续技能行为分派与数值消费的定义层载体；导出数据属**仓库文件外证据、不入库**（ADR 0001 路径 A / ADR 0004）。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` 与 `S3` / `S4` 为需求源（1.0 技能层细化，不新增 `R-x.y` 编号）。

#### Scenario: 多等级真值由导出表派生并注入

- **WHEN** 从本机导出 `AbilityData` 的 `levels` 与 `DataA1..DataI{N}` / `Cost{N}` / `Cool{N}` / `Cast{N}` / `Dur{N}` / `HeroDur{N}` / `Area{N}` / `Rng{N}` / `targs{N}` / `UnitID{N}` / `BuffID{N}` / `EfctID{N}` 列组合派生逐等级行，经 `w3-content` 冻结定义与 `w3-app::freeze_definitions` 注入 `w3-core::FrozenDefinitions`
- **THEN** 每技能按 `levels` 列钳制登记逐等级法力 / 冷却 / 施法 / 持续 / 英雄持续 / 范围 / 射程与 `DataA..DataI` 数值，缺列按显式 0 / 空表达、MUST NOT 用编译期常量冒充原版真值；`targs` / `UnitID` / `BuffID` / `EfctID` 字符串列经 FNV 派生稳定键，MUST NOT 以明文进 `FrozenDefinitions` / `defs_hash` / 仓库提交物；`defs_hash` / `content_hash` 对注入态内容敏感，`MatchConfig.content_hash` 一致；`git ls-files` 无导出数据 / 四字符 rawcode / MPQ 派生数值字面量入库（验证见 `tasks.md` 1.3 / 2.2）

#### Scenario: 缺表与合成夹具逐字节不变

- **WHEN** 缺任一必需源表、源表无对应列，或走无导出数据的合成开发夹具路径
- **THEN** 不注入新增定义层段，`compute_defs_hash()` 只在非空时追加编码段，`defs_hash` / `content_hash` 与既有字节链逐字节一致；新增字段全属定义层内容、只进 `compute_defs_hash()` / `content_hash()` / 快照头部，MUST NOT 进 `compute_state_hash()` / `first_difference()` 与 `restore_snapshot()` 的运行态分支（ADR 0002 §5-8）；`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24 不 bump，golden hash 基线不变；旧快照 / 回放 / 网络包格式不变（ADR 0002 / ADR 0004，验证见 `tasks.md` 2.3 / 3.2）

#### Scenario: 语义码不冒充行为真值已接通

- **WHEN** 核对语义码与既有 `behavior_id` 中性键、`BehaviorCatalog` 九原语的关系
- **THEN** 语义码明确登记为稳定分派键、本 change 不消费，`resolve_effects()` / `apply_ability_effect()` 行为不变，CPU 回归与确定性验收不冒充「技能已完整实现 / 已人工验收」；真窗口 8.x 人工清单与 CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过（附录三态判定 / §14 第 5 条）
