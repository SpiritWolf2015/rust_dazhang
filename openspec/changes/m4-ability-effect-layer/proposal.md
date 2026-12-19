# Proposal — m4-ability-effect-layer

## Why

M1「真值与定义层拓扑」、M2「订单 / 行为状态机与碰撞 / 寻路玩家分槽」、M3「四族完整化 + 迷雾权威化」均已归档，1.0 里程碑 M4 的两个前置已就绪（依赖 M1、M3）。按 `docs/roadmap/1.0-gameplay-milestones.md` §8 M4 行，本 change 承接 1.0 范围 S3 的**技能层细化**：现有 `ability-system` 主 spec 与 `crates/w3-core/src/ability_system.rs` 已落地 `EffectKind` 13 类原语、`BehaviorCatalog` 注册表、`AbilitySystemState` 权威运行态与技能清单 FNV 派生，但「效果组合（`abilitybuilder` + `abilities` 量级语义）」「技能点 / 等级 / 学习 / 升级链消费」「R5 克制与空中 / 高地 / 溅射真值消费」「四族技能全量 CPU 判据」尚未接到同一条确定性结算链上。业务规则依据 `docs/references/WC3-MELEE-RULES.md` 的 S3、R5（R5.1–R5.6）、R6（R6.1 / R6.4 / R6.5）、R7.6、R1、R12.4 / R13.6；不做范围 N1–N6（自定义地图 / 战役 / Mod API / 官方战网等，ADR 0003）。路线图阶段：P0–P6 已归档，本 change 属 1.0 里程碑 M4（依赖 M1、M3）；M4 之后的 M5 世界内容、M6 完整 JASS VM / 触发器与 AI 六类行为不在本 change 范围。

## What Changes

- 效果组合层：把多 `EffectDef` 组合序列按稳定码序与稳定 `EntityId` 顺序结算到既有 `BehaviorCatalog` 注册表 / `AbilitySystemState` 权威运行态，覆盖 buff / 冷却 / 区域（zone）/ 召唤 / 链式 / 被动 proc / 变身 / 光环 / 点目标 / 随机消费；`abilitybuilder` + `abilities` 量级语义只借鉴结构分层（效果定义 → 行为目录 → 运行态），MUST NOT 复制 AGPLv3 代码或引入 Java / LibGDX 依赖（ADR 0001 / 矩阵 T4）。
- 技能点 / 等级 / 学习 / 升级：把既有权威 `HeroState` / 技能等级 / 技能点接到确定性命令面与升级链（等级阈值 / 大招 6 级解锁 / 学习上限 / 冷却递减），按整数帧与稳定 `EntityId` 顺序结算；数值真值以运行时玩家本机合法导出表为准、不入库、不冻结原版真值（ADR 0001 路径 A / ADR 0004 / §14）。
- R5 真值消费：既有 7×8 克制矩阵查表、空中 / 高地 / 溅射判据接到效果组合结算的伤害 / 目标过滤环节，保持 `SimFixed` Q47.16 整数数学与稳定顺序；R5.5 高地加成 1.0 是否纳入仍属待拍板项、不静默纳入（R5 / §14）。
- 道具效果仍走 `EffectDef` 组合（R7.6 专门边界）：道具 abilList / 效果 MUST NOT 直接执行任意 JASS 技能、MUST NOT 借本 change 引入 JASS VM / 触发器（归 M6）。
- 如实施期确需新增权威状态字段，MUST 同时进入 `compute_state_hash()` / `capture_snapshot()` / `restore_snapshot()` / `first_difference()` 四处同步，并按 ADR 0002 §6-8 bump `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`（当前 23）、旧版本明确拒绝、golden hash 按新实现连跑两次实跑重取、`cargo test -p w3-core --test determinism` 全绿、反向验证（改坏验红）；不新增帧阶段 / 命令排序键 / `CommandKind` 变体，不扩展 `WorldView` / `EntityView`。
- 四族技能全量 CPU 回归 + 反向验证（形态①测试内反例元断言 / 形态② A-B 对照），`cargo test --workspace`、`cargo fmt --all -- --check` 全绿。

## Capabilities

- **New Capabilities**: `ability-effect-composition`（效果组合序列、行为原语全量分派、技能升级链与四族技能全量 CPU 判据）。
- **Modified Capabilities**: `ability-system`（把「行为原语注册表与 EffectKind 最小扩展」「顺延项技能全量纳入」等口径收口为全量效果组合与运行时真值消费，并补技能点 / 等级 / 学习 / 升级链的确定性判据）；`full-melee-mechanisms`（R5.3 克制矩阵与空中 / 高地 / 溅射真值消费口径）。

## Impact

- 代码：`crates/w3-core/src/ability_system.rs` / `ability_runtime.rs` / `gameplay.rs` / `sim_match*.rs`（效果组合结算与四族技能承接）；若新增权威字段则同步 `snapshot.rs` / `state_hash.rs` / `sim_match_state.rs`；`crates/w3-content` / `w3-app` 运行时注入本机合法导出表；`crates/w3-client` / `w3-render` 只读消费、MUST NOT 反写模拟状态。
- 验收：四族技能全量 CPU 回归 + 反向验证、`determinism` 全绿、双实例逐帧哈希 / 快照一致、旧版本快照 / 回放 / 包明确拒绝（若触发版本 bump）、`cargo fmt --all -- --check`；`python tools/scripts/verify_all.py` 门禁与 CI 双平台由人工 / VM 执行。
- 资产 / 法律：导出数据留玩家本机、不入库（ADR 0001 路径 A / ADR 0004）；`WarsmashModEngine`（AGPLv3）只读语义参考、不复制代码；五个参考项目只读（`docs/references/UPSTREAM.md` 矩阵 T3 / T4 / T5）。
- 确定性：新增权威状态字段与三版本号 bump 属 ADR 0002 契约变更，MUST 走全套复核；跨平台确定性 macOS / ARM64 / 其它 rustc 版本仍属待验证项，不声称全平台达成。
