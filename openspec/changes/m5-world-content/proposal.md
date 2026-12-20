# Proposal — m5-world-content

## Why

M1「真值与定义层拓扑」、M2「订单 / 行为状态机」、M3「四族完整化 + 迷雾权威化」、M4「能力 / 效果层全量」均已归档，1.0 里程碑 M5 的两个前置（依赖 M1、M4）已就绪。按 `docs/roadmap/1.0-gameplay-milestones.md:55` M5 行，本 change 承接**世界内容**：1.0 范围 S4（道具 / 物品）、S5（野怪 / Creeps）、S6（中立建筑），业务规则 `docs/references/WC3-MELEE-RULES.md` 的 R7（R7.1–R7.6）、R8（R8.1–R8.6）、R9（R9.1–R9.3），并以 R1 / R12.4 / R13.6 / ADR 0002 为确定性边界。

现状是「结构已接线、真值闭环与中立建筑余项未收口」：`crates/w3-core/src/item_shop.rs` / `creep.rs` / `faction_neutral.rs` 与两份主 spec `item-shop-town-portal`（13 requirements）/ `creep-camps`（12 requirements）已落地面拾取、六格背包、商店事务、回城卷轴、营地 / leash / 掉落 / 随机码与 `NeutralBuildingState` 的 8 类中立建筑交互权威运行态；但附录「规则 → 实现覆盖对照」R9 行仍为「部分落地」——酒馆 / 雇佣兵营地 / 地精实验室 / 市场 / 泉水 / 巨龙栖地 / 船坞 / 传送门等余项未在承接清单（`WC3-MELEE-RULES.md:409`）；R7.3 地精商店固定清单 11 项、R7.4 `PawnItemRate=0.50` / `PawnItemRange=300`、R8.2 野怪等级 `UnitBalance.slk.level` 分布与地图 JASS `ChooseRandomItemEx` 掉落梯度等本机已核真值（`WC3-MELEE-RULES.md:181-182,191,536-537`）尚未整条接到运行时注入与确定性结算链上。

M1 第六块按用户 2026-12-18 拍板「彻底按 Warsmash 方案」删除了 `Misc/CampScripts.yaml` / `DropTables.yaml` / `NeutralCategories.yaml` / `DefIdAliases.yaml` 四张自定义结构表（16→12 张必需表契约），如实登记的代价是 172 个 R8 回归覆盖清空、真值注入与回归待完整 JASS VM + 触发器批次承接重建（`WC3-MELEE-RULES.md:502`）。因此本 change **MUST NOT 重建这四张表**，真值一律走运行时玩家本机合法导出数据（地图 `war3mapUnits.doo` / `war3map.j` 语义、`NeutralUnitFunc.txt` / `MiscGame.txt` / `UnitBalance.slk` 等）与既有 `DefinitionTables` 分层查表；完整 JASS VM / 触发器与 AI 六类行为归 M6，不在本 change 范围（里程碑 `:56` / ADR 0003）。不做范围 N1–N6（自定义地图 / 战役 / Mod API / 官方战网等）。

## What Changes

- **世界内容闭环真值**：把 R7.3 已核的地精商店固定清单 / 时间解锁、R7.4 已核的回购价与交互距离、R8.2 已核的野怪等级与 `ChooseRandomItemEx` 掉落等级梯度，经运行时注入的本机合法导出数据与既有 `FrozenDefinitions` 分层查表接到拾取 / 购买 / 清野 / 掉落结算链；数值 MUST NOT 冻结进权威定义、MUST NOT 入库（ADR 0001 路径 A / ADR 0004 / §14）。R8.2 绿 / 黄 / 红颜色阈值与 R8.5 归巢半径等本机无编码数据的项仍 `[待核]`、不臆造（R8.2 / §14）。
- **中立建筑余项**：把 R9 表中酒馆 / 雇佣兵营地 / 地精实验室 / 市场 / 泉水 / 巨龙栖地 / 船坞 / 传送门接到既有 `NeutralBuildingState`（`registered` / `spawned` / `restored` / `trades` / `transfers` / `interactions` / `facts`，`crates/w3-core/src/faction_neutral.rs:354`）与 `NeutralBuildingKind` 数据驱动查表；`activationRadius` / `interactionType` 由数据表注入、对点地面 / 无目标一律拒单（R9.1 参考锚 `CAbilityNeutralBuilding.java:52-61,126-140,158,191-201` / `WC3-MELEE-RULES.md:371`），中立建筑 MUST NOT 响应 `Move`（R1 / R1.4 / R9.1）；交互走既有命令面与资源结算、不新增旁路写入（R9.3 / R13.6）。
- **确定性掉落与刷新**：掉落表分层抽取、市场随机刷新、商店时间解锁沿用既有 match-owned 整数 LCG + `seed` 随快照、`rng_state` / `rng_draws` / `next_rng_seq` 事件驱动消费序列，按稳定 `EntityId` 顺序、双实例逐帧哈希 / 快照一致、死亡 / 刷新事件幂等（R8.6 / R7.3 / R12.4 / ADR 0002 §4、§6-8）；MUST NOT 引入墙钟 / `f64` / `HashMap` 迭代顺序 / 表现层独立随机源。
- **R7.6 专门边界不变**：道具 abilList / 效果继续走 `EffectDef` 组合与 `Settlement` 单一所有者、MUST NOT 直接执行任意 JASS 技能；本 change 不引入 JASS VM / 触发器（归 M6）。
- 如实施期确需新增权威状态字段，MUST 同时进入 `compute_state_hash()` / `capture_snapshot()` / `restore_snapshot()` / `first_difference()` 四处同步，并按 ADR 0002 §6-8 bump `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`（当前 24）、旧版本明确拒绝、golden hash 按新实现连跑两次实跑重取、`cargo test -p w3-core --test determinism` 全绿、反向验证（改坏验红）；不新增帧阶段 / 命令排序键 / `CommandKind` 变体，不扩展 `WorldView` / `EntityView`。
- 世界内容 CPU 判据（拾取 / 购买 / 清野 / 中立交互闭环、确定性掉落）+ 形态①测试内反例元断言 / 形态② A-B 对照，`cargo test --workspace`、`cargo fmt --all -- --check` 全绿。

## Capabilities

### New Capabilities

- `world-content-closure`: 世界内容闭环——8 类中立建筑余项的数据驱动交互、R7/R8 本机已核真值的运行时承接、拾取 / 购买 / 清野 / 中立交互闭环与确定性掉落的 CPU 判据。

### Modified Capabilities

- `item-shop-town-portal`: 把「商店购买事务与定义层货架」「确定性随机码消费与市场刷新」的 R7.3 / R7.4 口径收口为本机已核真值运行时注入 + 时间解锁 / 市场刷新确定性消费，并补 R7.3 固定清单闭环判据。
- `creep-camps`: 把「击杀收益结算」「掉落表冻结常量与确定性抽取」的 R8.2 / R8.3 / R8.6 口径收口为野怪等级 / 掉落梯度真值承接与确定性掉落闭环，并补清野 / 掉落 CPU 判据。

## Impact

- 代码：`crates/w3-core/src/item_shop.rs` / `creep.rs` / `faction_neutral.rs` / `sim_match_items_faction.rs` / `sim_match_world.rs` / `gameplay.rs`（世界内容结算与中立建筑余项承接）；若新增权威字段则同步 `snapshot.rs` / `state_hash.rs` / `sim_match_state.rs`；`crates/w3-content` / `w3-app` 运行时注入本机合法导出表；`crates/w3-client` / `w3-render` 只读消费、MUST NOT 反写模拟状态。
- 验收：世界内容 CPU 判据 + 反向验证、`determinism` 全绿、双实例逐帧哈希 / 快照一致、旧版本快照 / 回放 / 包明确拒绝（若触发版本 bump）、`cargo fmt --all -- --check`；`python tools/scripts/verify_all.py` 门禁与 CI 双平台由人工 / VM 执行。
- 资产 / 法律：导出数据留玩家本机、不入库（ADR 0001 路径 A / ADR 0004）；`WarsmashModEngine`（AGPLv3）只读语义参考、不复制代码；五个参考项目只读（`docs/references/UPSTREAM.md` 矩阵 T3 / T4 / T5）。
- 确定性：新增权威状态字段与三版本号 bump 属 ADR 0002 契约变更，MUST 走全套复核；跨平台确定性 macOS / ARM64 / 其它 rustc 版本仍属待验证项，不声称全平台达成。
