# Proposal — m1-fnv-ability-catalog

## Why

M1「真值与定义层拓扑」收口时，p11 / p13 期「四族技能清单逐项 SLK 人工核对后固化成编译期常量表、内部标识为合成原创 `DefId`、数值 `[待核]`」的口径与用户 2026-12-03 拍板的方案 B（整包替换 FNV 空间、ADR 0001 路径 A）冲突，导致 M1 剩余一项无法由 AI 收口的人工确认项。本 change 把已实施的「运行时由玩家本机合法导出表自动派生技能清单」补成规格记录并归档，使 1.0 里程碑 M1 的主 specs 与代码现状一致（`docs/references/WC3-MELEE-RULES.md` §0.1 / R6 / S3）。

## What Changes

- 四族技能清单从编译期合成常量表改为运行时由 `AbilityData` + `UnitAbilities` 两张必需导出表组合派生：席位 / 族别 / 分类 / 英雄槽位 / 等级 / 等级需求按列组合稳定落位，主键经 `definition_id()` FNV-1a 32 派生权威 `DefId`。
- 清单经既有 `FrozenDefinitions::with_ability_system` 注入，8 个字段由既有 `AbilityCatalog::hash()` 进入 `compute_defs_hash()`；缺任一源表时不注入、合成清单与 `defs_hash` 逐字节不变。
- 两个不同主键 FNV 碰撞显式拒绝，不静默合并清单条目；`behavior_id` 取稳定派生中性键、不臆造行为原语真值。
- `SYNTHETIC_ABILITY_CATALOG` / `FOUR_RACE_ABILITY_CATALOG` 保留为无导出数据时的开发夹具合成回落。
- 内核零改动：不新增权威状态字段、不改四处同步 / proto / 命令面 / 快照形状 / 状态哈希字段集合，三版本号仍 21、golden hash 基线不变。

## Capabilities

- **New Capabilities**: 无。
- **Modified Capabilities**: `ability-system`（把「FNV 空间派生与零资产边界」requirement 与其 Scenario 从「后续批次 / 待拍板落位规则」订正为已实施的运行时派生口径，并明确合成常量表的回落定位）。

## Impact

- 代码：`crates/w3-content/src/definitions.rs`（`AbilityCatalogRow` / `parse_ability_catalog` / `FrozenDefinitions.ability_catalog`）、`crates/w3-content/src/lib.rs`、`crates/w3-app/src/inject.rs`（`build_ability_catalog`）、`crates/w3-app/examples/inject_export.rs`（聚合计数输出）；`crates/w3-core/` 与 `crates/w3-client/` 零改动。
- 测试：`crates/w3-content/src/definitions_tests.rs` 5 项、`crates/w3-app/tests/ability_catalog_injection.rs` 5 项，含 `CODEBUDDY.md §5` 形态①反向验证。
- 文档：`docs/decisions/0002-determinism.md` 复核记录、`docs/references/WC3-MELEE-RULES.md` 附录 R6 行末列与 §15、`docs/roadmap/1.0-gameplay-milestones.md` §8、主 spec `ability-system` 就地同步。
- 资产 / 法律：提交物不含 MPQ 派生名称 / 四字符 rawcode / 数值字面量；导出数据留玩家本机、不入库（ADR 0001 路径 A / ADR 0004）。
- 确定性：真实导出数据下 `defs_hash` 变化属 ADR 0004 既有内容身份校验范畴、非格式变更；`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 不 bump，golden hash `final_hash=0x64b716e1af322186` 复核不变（ADR 0002）。
