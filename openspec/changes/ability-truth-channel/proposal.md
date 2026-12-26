# Proposal — ability-truth-channel

## Why

1.0 迭代 M1 已把技能清单的席位 / 族别 / 分类 / 英雄槽位 / 等级需求由本机导出表全量派生并注入 FNV 空间（799 条），但后续消费层仍停在合成占位：`freeze_definitions` 只把 `DataA1..DataI1` 一律映射成 `EffectKind::Damage`、`behavior` 恒为 0、`behavior_id` 是稳定派生中性键，导致上一轮只读核实确认的断链——真实导出数据路径下九种行为原语一次都不会触发，四族英雄 / 酒馆英雄 / 建筑 / 兵种的经典技能语义无法表达。只读核实 `openwar3` 的 `src/data/abilities.ts::AbilityRegistry` 与 `src/sim/spells.ts::SPELL_HANDLERS`（199 个 code → Handler）以及 `WarsmashModEngine` 的 `CAbilityData.registerCodes()`（113 个 code → 工厂）后确认三者同构于「base code 查表分派 + 本机导出数值」；本项目 `AbilityDef` 已解析但尚未消费的多等级列与字符串列正是缺失的真值载体。本 change 是 1.0 技能全量实现六个 change 中的第一棒，先接通真值通道，为 C2 行为原语 / C3 语义码分派 / C4–C6 分域技能提供可注入、可哈希、零资产的定义层地基。

## What Changes

- `w3-content` 从本机导出 `AbilityData.yaml` 的 `levels` 与 `DataA1..DataI{N}` / `Cost{N}` / `Cool{N}` / `Cast{N}` / `Dur{N}` / `HeroDur{N}` / `Area{N}` / `Rng{N}` / `targs{N}` / `UnitID{N}` / `BuffID{N}` / `EfctID{N}` 列组合派生**多等级技能真值行**，落进内容层冻结定义；缺表 / 缺列按显式 0 / 空表达，不用编译期常量冒充真值。
- `w3-app` 把真值行注入 `w3-core::FrozenDefinitions`：新增定宽整数等级字段与由 `code` 列 FNV 派生的**语义码**、由 `targs` / `UnitID` / `BuffID` / `EfctID` 字符串列 FNV 派生的稳定定义键；任何四字符 rawcode / 技能名 / MPQ 派生数值字面量 MUST NOT 进仓库提交物或四件套（ADR 0001 路径 A / ADR 0004）。
- `w3-core` 的 `AbilityDef` 扩展等级真值与语义码字段，并**只在非空时追加编码段**进 `compute_defs_hash()`；合成夹具与空表路径的 `defs_hash` / `content_hash` 逐字节不变。
- 不新增权威运行态字段、不改四处同步 / proto 命令面 / 快照形状 / 状态哈希字段集合，三版本号仍 24、不 bump（沿用 M1 定义层哈希变化先例）。golden hash 取合成定义路径，保持不变。
- **不接通**「语义码 → 行为 / 效果组合」分派（归 C3）、不扩展行为原语（归 C2）、不改 JASS VM（用户 2026-12-26 拍板不升级，Melee 标准技能走 code 分派，不走 JASS VM）。

## Capabilities

- **New Capabilities**: 无。
- **Modified Capabilities**: `ability-system`（ADDED requirement「技能多等级真值通道与语义码」及其 Scenario）。

## Impact

- 代码：`crates/w3-content/src/definitions.rs`（`AbilityLevelRow` / 多等级派生）、`crates/w3-content/src/lib.rs`（导出）、`crates/w3-app/src/inject.rs`（`freeze_definitions` 注入）、`crates/w3-core/src/gameplay.rs`（`AbilityDef` / `AbilityLevelDef` / 定义哈希追加段）、`crates/w3-client/src/melee/defs.rs` 合成夹具补齐新字段默认值。
- 测试：`w3-content` 多等级派生 / 缺列回落 / 字符串列不进仓库内容（含元断言）、`w3-app` 注入态 `defs_hash` 内容敏感性、`w3-core` 空表逐字节不变；含 `CODEBUDDY.md §5` 形态①反向验证。
- 文档：`docs/decisions/0002-determinism.md` 复核记录、`docs/references/WC3-MELEE-RULES.md` 附录 R6 行末列与 §15、`decision-memo.md`「规则文档同步」小节。
- 资产 / 法律：提交物零 MPQ 派生名称 / 四字符 rawcode / 数值字面量；导出数据留玩家本机、gitignored、不入库（ADR 0001 / 0004）。
- 参考项目：`WarsmashModEngine`（AGPLv3，固定提交 `f9e0aeed`，矩阵 T4）只读借鉴 `CAbilityData` 的 code 分派与 `CAbilityType*LevelData` 多等级结构；`openwar3`（MIT，固定提交 `f66d2830`，矩阵 T7）只读借鉴 `AbilityRegistry` 运行时数据合并与 `AbilityDef.levelData` 多等级数值通道。两者均不复制代码、不引入依赖、不作子模块；openwar3 的实测 / 自述结论不作 WC3 玩法事实来源（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）。
