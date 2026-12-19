# Design — m2-orders-behaviors-pathfinding

## Context

M1 已把真值与定义层拓扑收口（`2026-12-19-m1-fnv-ability-catalog` 归档），`w3-core` 当前只有 `OrderPhase` 五相位骨架常量（`crates/w3-core/src/gameplay_architecture.rs:445-465`）与 `unit-orders` 主 spec 的 `HoldPosition` / `Patrol` / `AttackMove` 命令变体；`gameplay-systems` 主 spec 已有「订单 / 行为骨架」requirement，`pathfinding` 主 spec 有三条既有契约。本 change 从骨架补逐帧状态机与玩家分槽，动机见 `proposal.md`，需求契约见两份 delta spec。

## Goals / Non-Goals

- Goals：订单归属校验落在提交与目标帧两次；当前行为 / 订单队列 / 玩家分槽成为权威状态并满足 ADR 0002 四处同步；相位序列、稳定 `EntityId` 序与命令排序键不变。
- Non-Goals：不新增玩家命令变体（`CommandKind` 保持既有面，除非实施期确认必要再回规格门）；不改 `w3-content` / `w3-app` / `w3-client` 的只读表现边界；不接通行为原语真值（归 M6）；不做自定义地图 / 战役 / Mod API（N3 / ADR 0003）。

## Decisions

### D1 在既有 `OrderPhase` 骨架上扩展状态机，而非另立帧阶段

依据 R1.3 / R13（订单校验与稳定命令排序，`[已核]` 结构契约）、ADR 0002 30 Hz 整数帧。保留 `ORDER_SKELETON_PHASES` 固定顺序，把 `BehaviorBegin` / `BehaviorUpdate` 从编译期常量升级为实际逐帧状态迁移；当前行为与订单队列进 `UnitState` 级别权威集合。
备选：① 另建 `COrder` / `CBehavior` 独立帧循环 —— 否决，会引入第二处帧推进与竞争状态所有者；② 只在 client 输入层做行为近似 —— 否决，表现层 MUST NOT 反写权威状态。
ADR 0002 影响：无 delta / 墙钟 / 渲染帧率；命令仍按 `ExecuteFrame → PlayerId → Sequence → Arrival` 排序；新增权威字段 MUST 同时进 `compute_state_hash` / `capture_snapshot` / `restore_snapshot` / `first_difference`，并 bump 三版本号、旧版本明确拒绝、golden hash 如实重取。

### D2 归属校验走定义层资格，不用白名单

依据 R1.4 / R13.6（`[已核]`：金矿 / 树木 / 主基地等建筑与资源点 MUST NOT 响应 `Move`），沿用 `unit-orders` / `runtime-entity-orders` 主 spec 既有判据与 `derive_movability` 装配映射。提交与目标帧执行各校验一次，失败不留部分状态。
备选：只保留提交时一次校验 —— 否决，目标帧到来时存活 / 归属可能已变，联机两端会读成不同结果。
ADR 0002 影响：资格是只读派生、不进权威状态 / 哈希 / 快照（与既有 R1.4 口径一致），只有订单与行为本身进权威集合。

### D3 碰撞 / 寻路按 `PlayerId` 分槽，槽位顺序稳定

依据 R5 / R13 与里程碑 M2 的 Warsmash `CWorldCollision` / `CPathfindingProcessor` 结构语义；分槽状态为权威状态并进四处同步，固定工作量分帧规划、不引入浮点或墙钟。
备选：全局单槽按 `EntityId` 排序 —— 否决，无法表达多玩家同帧交错规划的分槽确定性，且与上游 `worldCollision` 由唯一状态所有者集中持有的结构不符。
ADR 0002 影响：分槽字段变化必改变状态哈希 / 快照身份；`pathfinding` 既有三条契约不变；跨平台确定性仍以 Windows / Debian x86_64 离线 golden hash 为已验证范围，macOS / ARM64 / 其它 rustc 不声称达成。

## 参考项目对照

- **WarsmashModEngine**（AGPLv3，矩阵 T4，固定提交 `f9e0aeed`）：复用 `docs/porting/warsmash/details/03-玩法层组织与算法.md` 既有锚 —— `:20` 的 `W/players/CPlayerUnitOrderExecutor.java:18,27-40,43-51,81-90,94-116`、`W/orders/COrder.java:10-25`、`W/behaviors/CBehavior.java:8,10` 与 `W/CSimulation.java:511,544,562-563,583,589-593,598` 帧循环；`:45` 的「归属校验 → 目标类型 → `AbilityTarget` → `begin/update` 状态机；订单出队」对照表；`:48` 的 `W/CWorldCollision.java:11,192-231`；`:33` 的 `### 5.1` 订单 / 行为状态机流程图；里程碑 M2 行 `docs/roadmap/1.0-gameplay-milestones.md` 的 `@S/CWorldCollision.java:11`、`@S/pathing/CPathfindingProcessor.java:19`。借鉴：`CPlayerUnitOrderExecutor → COrder → CBehavior` 的归属校验 / 目标 / begin-update 分层语义与 `worldCollision` 由唯一状态所有者集中持有。不借鉴：不复制 Java / LibGDX 代码、不引入依赖（AGPLv3 与 GPLv3 组合有条件，ADR 0001 复核点不放宽）；`docs/porting/warsmash/details/01-相机与场景组织.md:64` 已登记的 `CBehaviorAttackMove.java:37,41` 硬编码 `distance <= 16f` 与 `War3MapViewer.java:378-386` 带 `// TODO` 的 fallback 猜测值明确不得借鉴。
- **vera20k**（GPLv3，矩阵 T1/T2）：借鉴确定性 lockstep 下「唯一状态所有者 + 稳定顺序结算」的工程口径；不借鉴其 C# 实现与网络层代码（`docs/references/UPSTREAM.md` 矩阵）。
- **godot_warcraft3**（MIT，矩阵 T3）/ **openwar3**（MIT，矩阵 T7）：不命中本 change 的对照范围；openwar3 的 README / docs 实测与自述结论不作本项目已验证事实（`UPSTREAM.md:104`）。
- 参考缺口：`CBehavior` 具体行为原语与技能真值的接通归 M6 完整 JASS VM + 触发器批次；本 change 只落状态机与分槽骨架结构，不臆造行为真值。既有 porting 标注的 `[待核]` 项按 `CODEBUDDY.md §3` 保留其原有核实状态，不新增免责套话。

## Risks / Trade-offs

- [Risk] 新增权威状态字段若漏进任一处同步，会造成联机两端哈希分歧且快照恢复漂移 → Mitigation：ADR 0002 四处同步清单 + `first_difference()` 诊断 + 缺陷态改坏验红（去掉某字段进哈希必失败）。
- [Risk] 三版本号 bump 与 golden hash 重取若沿用旧值，会让旧快照 / 回放 / 包 / relay 静默进入新权威流 → Mitigation：旧版本在解码 payload 前明确拒绝，保留既有 `unit-orders` 主 spec 的 v11→v12 先例回归形态。
- [Risk] 分槽后固定工作量分帧规划的阈值若取合成猜测值，会被误当经典真值 → Mitigation：结构参数保持合成中性 / `[待核]`，数值真值以本机合法导出表为准、不冻结进权威定义（ADR 0001 / 0004）。
- [Trade-off] 行为状态机先落结构、不接行为原语真值，M2 验收只覆盖「状态机 + 分槽」的确定性与回归，不冒充 1.0 玩法完整。

## Migration Plan

按 ADR 0002 全套：新增权威字段 → 四处同步 → `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 同步 bump → 旧版本明确拒绝 → golden hash 按新实现连跑两次实跑重取（不沿用旧值）→ `cargo test -p w3-core --test determinism` 与 `cargo test --workspace` 全绿 → `cargo fmt --all -- --check` → `python tools/scripts/verify_all.py`。回滚：撤销实现并恢复三版本号，旧快照拒绝逻辑保留。

## Open Questions

无。行为原语真值接通归 M6，不改变本 change 的规格、方案与任务分解；若实施期发现必须新增 `CommandKind` 变体，MUST 回规格门重审，不静默扩范围。
