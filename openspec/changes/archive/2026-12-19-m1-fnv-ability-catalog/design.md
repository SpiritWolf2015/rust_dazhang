# Design — m1-fnv-ability-catalog

## Context

M1 收口前，四族技能清单仍由 `SYNTHETIC_ABILITY_CATALOG`（`crates/w3-core/src/ability_system.rs:492`）与 `FOUR_RACE_ABILITY_CATALOG`（`crates/w3-client/src/melee/defs.rs:748`）两张编译期合成常量表表达，主 spec 的「FNV 空间派生与零资产边界」requirement 已按方案 B 就地订正（`b4f29b5`）但标注「落位规则待拍板 / 后续批次实施」。M1 第八块按用户拍板「全量派生」实施并本地提交 `f6eb224`；本 change 把该实施补成规格记录并归档。动机见 `proposal.md` 的 Why，需求契约见 `specs/ability-system/spec.md`。

## Goals / Non-Goals

- Goals：把「运行时由两张必需导出表组合派生清单、FNV 键控注入、缺表中性回落」固化为行为契约；明确合成常量表只是无导出数据时的开发夹具回落；不改内核确定性契约与线格式。
- Non-Goals：不接通行为原语真值（归 M6 完整 JASS VM + 触发器批次）；不改动 `SYNTHETIC_ABILITY_CATALOG` 的合成结构；不引入四字符 ID → `DefId` 映射层；不做自定义地图 / 战役 / Mod API（N3 / ADR 0003）。

## Decisions

### D1 落位规则：由导出列组合派生，不保留编译期清单

依据 `WC3-MELEE-RULES.md` §0.1 技能系统口径（S3 / R6 / R7.6，口径已核 `[已核]`）、ADR 0001 路径 A、ADR 0004。`AbilityData` 的 `alias` / `race` / `hero` / `item` / `levels` / `reqLevel` 与 `UnitAbilities.heroAbilList` 的逗号分隔顺序组合出席位 / 族别 / 分类 / 英雄槽位 / 等级 / 等级需求；`heroAbilList` 顺序即 Warsmash `CUnitData` 技能列表语义，`reqLevel=6` 对应 6 级大招（`CAbilityData.java:340-344` 读 `REQUIRED_LEVEL`）。
备选：① 四族英雄先行（只派生 74 行 `hero=1`）—— 否决，client 顺延项分段仍需读合成常量、边界不干净；② 保留合成清单转 M2 —— 否决，M1 无法收口、口径与方案 B 冲突。
ADR 0002 影响：无新增权威状态字段，`AbilityCatalog::hash()`（`crates/w3-core/src/ability_system.rs:740`）本就把 8 字段编入 `compute_defs_hash()`，故四处同步 / proto / 命令面 / 快照形状 / 状态哈希字段集合均不变；真实导出数据下 `defs_hash` 变化属 ADR 0004 既有内容身份校验，跨平台确定性契约不受影响。

### D2 内容层派生、app 层冻结，分层依赖不反向

`w3-content::parse_ability_catalog` 只输出中立 `AbilityCatalogRow`（`alias` + 稳定码），不进内容层 `content_hash`；`w3-app::build_ability_catalog` 在冻结边界用 `definition_id()` FNV-1a 32 得权威 `DefId`，经既有 `FrozenDefinitions::with_ability_system`（`crates/w3-core/src/gameplay.rs:816`）注入，并以 `AbilitySystemDefinitions::synthetic()` 保留已注入技能常量与合成行为目录。
备选：在 `w3-core` 新增一个只替换 `abilities` 的 builder —— 否决，内核已有 `with_ability_system`，新增 builder 属重复抽象且会改动 `w3-core` 权威层。
ADR 0002 影响：`w3-core` 零 diff，唯一状态所有者与「`w3-core` 不反向依赖上层」硬红线不变；FNV 碰撞经 `InjectError::Definition(DuplicateId)` 显式拒绝，符合「显式失败不静默降级」。

### D3 三版本号不 bump、golden hash 不重取

依据 ADR 0002 复核记录（`docs/decisions/0002-determinism.md` 2026-12-19 段）与 2026-11-29 块二「定义层哈希变化、仍 v12 未 bump」先例：本次无格式 / 布局 / 契约变化，`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 21；`cargo run -p w3-core --example golden_hash` 实跑 `final_hash=0x64b716e1af322186` 与 M1 第六块记录逐字节一致。
备选：按里程碑 §8 的通用 ADR 0002 全套 bump 到 22 —— 否决，会引入约百处 `== 21` 机械替换且无格式变更依据。
ADR 0002 影响：旧版本拒绝、`determinism` 测试全绿、`cargo test --workspace --no-fail-fast` 全绿、无 warning，作为「无需重取」的复核证据。

## 参考项目对照

- **WarsmashModEngine**（AGPLv3，矩阵 T4，固定提交 `f9e0aeed`）：复用 `WC3-MELEE-RULES.md §15` M1 第七块行既有已核锚 —— `viewer5/handlers/w3x/simulation/data/CUnitData.java:516-517,752` 的 `ABILITIES_NORMAL` / `ABILITIES_HERO` 列表语义、`.../data/CAbilityData.java:340-344` 的 `REQUIRED_LEVEL` 读法、`core/assets/abilityBehaviors/` 15 个按种族分组且分组不对称的 json。借鉴：技能清单按单位技能列表与英雄技能列表分组、大招按需求等级分档的**结构语义**。不借鉴：不复制任何 Java / LibGDX 代码、不引入依赖、不把其按种族分组的原创设定冒充经典事实（AGPLv3 与 GPLv3 组合有条件，ADR 0001 复核点不放宽）；`abilityBehaviors/*.json` 的行为原语真值不在本 change 接通。
- **godot_warcraft3**（MIT，矩阵 T3）：借鉴运行时读玩家本机合法导出表、派生数据不入库的工程口径（`UPSTREAM.md:100`）；不借鉴其 Godot / GDScript 实现与资产管线代码。
- **openwar3**（MIT，矩阵 T7）：不命中本 change 的对照范围，其 README / docs 实测与自述结论不作本项目已验证事实（`UPSTREAM.md:104`）。
- 参考缺口：行为原语真值接通需 M6 完整 JASS VM + 触发器批次，锚在 `UPSTREAM.md:101` 的 `abilityBehaviors/*.json`；本 change 如实登记、不臆造。

## Risks / Trade-offs

- [Risk] 本机导出表的 `alias` 若出现 FNV-32 碰撞会静默合并清单条目 → Mitigation：`build_ability_catalog` 用 `BTreeSet` 检测并显式返回 `DuplicateId`。
- [Risk] `behavior_id` 只是稳定派生中性键、不指向真实行为目录条目 → Mitigation：如实登记为 M6 承接项，不冒充行为原语已接通；既有结算回落路径不变。
- [Risk] 合成常量表与运行时派生清单并存可能被误读为两套权威 → Mitigation：规格与 `WC3-MELEE-RULES.md` 附录 R6 行末列明确前者只是无导出数据的开发夹具回落。
- [Trade-off] 内容层新增一个不进 `content_hash` 的派生字段，注入态身份完全由内核 `defs_hash` 承担 → 与 `shop_shelves` / `unit_combat_types` 既有同口径一致。

## Migration Plan

无运行时迁移：缺任一源表时 `parse_ability_catalog` 返回空集，app 层不调用 `with_ability_system`，合成清单与 `defs_hash` 逐字节不变；提供两张源表时自动生效。回滚只需移除 app 层注入调用，不影响快照 / 协议兼容性。

## Open Questions

无。行为原语真值接通归 M6，不改变本 change 的规格、方案与任务分解。
