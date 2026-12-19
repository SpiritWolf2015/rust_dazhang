# Proposal — m2-orders-behaviors-pathfinding

## Why

M1「真值与定义层拓扑」已收口，但订单执行仍只有 `OrderPhase` 五相位骨架（`crates/w3-core/src/gameplay_architecture.rs:445-465`）与既有 `HoldPosition` / `Patrol` / `AttackMove` 命令变体，缺少 `COrder → CBehavior` 的逐帧状态机与订单执行器归属校验；碰撞 / 寻路也未做玩家分槽，联机两端在相同命令序列下缺少与 Warsmash `CWorldCollision` / `CPathfindingProcessor` 同构的分槽确定性保证。按 `docs/roadmap/1.0-gameplay-milestones.md` §8 的 M2 定义，本 change 补上 1.0 范围 S1（局域网联机对战）/ S3（技能与单位行为层）所需的订单 / 行为地基，业务规则依据 `docs/references/WC3-MELEE-RULES.md` 的 R1.3 / R1.4 / R13 / R5；不做范围 N1–N6（自定义地图 / 战役 / Mod API / 官方战网等，ADR 0003）。路线图阶段：P0–P6 已归档，本 change 属 1.0 里程碑 M2（依赖 M1）。

## What Changes

- 在既有 30 Hz 整数帧内，把 `OrderPhase` 骨架扩展为「订单归属校验 → 目标解析 → `BehaviorBegin` → `BehaviorUpdate` → 帧递增」的逐帧状态机：当前行为与订单队列进入权威状态，按稳定 `EntityId` 顺序结算，行为切换只由模拟内核唯一所有者写入。
- 订单执行器归属校验：提交与目标帧执行时重新校验存活 / 在场 / 归属 / 可行动性，接收 MUST NOT 等同于执行成功，失败 MUST NOT 留下部分状态变更；建筑 / 资源点等不可移动实体 MUST NOT 响应 `Move`（R1.4）。
- 碰撞 / 寻路按玩家分槽：分槽后的路径规划与动态占地以固定工作量分帧执行，槽位顺序稳定、不引入 `f32` / `f64` / 墙钟 / 渲染帧率，与现有 `pathfinding` 主 spec 的「群体落点稳定槽位顺序」契约衔接。
- 新增权威状态字段（当前行为 / 订单队列 / 玩家分槽）MUST 同时进入 FNV-1a 状态哈希、`SNAPSHOT_VERSION` 定义的快照、`first_difference()` 与恢复，bump 三版本号、旧版本明确拒绝、golden hash 如实重取（ADR 0002）。

## Capabilities

- **New Capabilities**: `order-behavior-state-machine`（订单归属校验、逐帧行为状态机与确定性契约）。
- **Modified Capabilities**: `pathfinding`（新增一条「碰撞 / 寻路玩家分槽」requirement；既有三条 requirement 不变）。

## Impact

- 代码：`crates/w3-core/src/gameplay_architecture.rs`（骨架 → 状态机）、`crates/w3-core/src/sim_match.rs` / `state_hash.rs` / `snapshot.rs`（权威状态四处同步）、`crates/w3-core/src/nav.rs` 或寻路模块（玩家分槽）、`crates/w3-core/src/packet.rs` 线格式版本（若触发）；`w3-content` / `w3-app` / `w3-client` 只读消费，表现层 MUST NOT 反写模拟状态。
- 验收：`cargo test -p w3-core --test determinism` 全绿、逐帧哈希一致、CPU 回归 + 反向验证（改坏验红）、`cargo test --workspace`、`cargo fmt --all -- --check`；`python tools/scripts/verify_all.py` 门禁与 CI 双平台由人工 / VM 执行。
- 资产 / 法律：导出数据留玩家本机、不入库（ADR 0001 路径 A / ADR 0004）；WarsmashModEngine 为 AGPLv3 只读语义参考、不复制代码（`docs/references/UPSTREAM.md` 矩阵 T4）。
- 确定性：新增权威状态字段与三版本号 bump 属 ADR 0002 契约变更，MUST 走全套复核；跨平台确定性 macOS / ARM64 / 其它 rustc 版本仍属待验证项，不声称全平台达成。
