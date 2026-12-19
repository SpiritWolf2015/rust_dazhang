# Spec Delta

## ADDED Requirements

### Requirement: 碰撞与寻路玩家分槽

碰撞 / 寻路 SHALL 按 `PlayerId` 分槽，各槽以固定工作量分帧规划并保持稳定槽位顺序；分槽状态 MUST 为权威状态并同步进入 `compute_state_hash()`、`SNAPSHOT_VERSION` 定义的快照、`first_difference()` 与恢复，MUST NOT 引入 `f32` / `f64` / 墙钟 / 渲染帧率（R5 / R13 / ADR 0002）。

#### Scenario: 多玩家同帧寻路确定

- **WHEN** 多个玩家在同一帧下达群体移动，各槽路径规划与动态占地增删交错执行（R5 / R13）
- **THEN** 槽位顺序稳定、落点分配与逐帧轨迹在双实例一致，且分槽字段变化必改变状态哈希 / 快照内容身份（R13 / ADR 0002；验证：双实例逐帧哈希 + 内容身份敏感性回归 + `cargo test -p w3-core --test determinism`）

#### Scenario: 分槽不改变既有寻路契约

- **WHEN** 在分槽前后核对 `pathfinding` 既有三条 requirement 的行为（八方向网格 / 朝向与坡度 / 群体落点与拥堵）
- **THEN** 既有契约与稳定槽位顺序不被破坏，停住单位 MUST NOT 被推移、连续拥堵仍按契约时长判定失败（R5 / ADR 0002；验证：既有 `pathfinding` 回归 + 反向验证）
