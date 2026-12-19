# pathfinding Specification

## Purpose
本规范定义基于网格的确定性寻路、朝向与坡度结算以及群体落点规划，保证各实例逐帧状态一致。

> 相关 ADR：ADR 0002（确定性契约）、ADR 0004（冻结坐标与定点单位）。

## Requirements
### Requirement: Static and dynamic obstacle pathfinding

系统 SHALL 提供基于网格的八方向寻路，考虑静态地形阻挡与对局内动态占地；动态占地的增删 MUST 通过帧命令进行；导航快照 SHALL 校验静态地图身份。

#### Scenario: 阻挡变化触发重规划

- **WHEN** 路径上新增动态障碍
- **THEN** 单位在确定性帧点重规划，且不穿越障碍

### Requirement: Facing and slope scaling

朝向 SHALL 为权威状态，按帧转向并受转向速率限制；坡度对速度的影响 MUST 用 `SimFixed` 计算并进入状态哈希。

#### Scenario: 坡度一致

- **WHEN** 两个实例在相同高度场移动相同单位
- **THEN** 逐帧朝向与位置哈希一致

### Requirement: Group placement and congestion

群体落点 SHALL 使用固定工作量分帧规划与稳定槽位顺序；连续拥堵达到契约时长后 SHALL 判定当前目标失败并继续队列；停住单位 MUST NOT 被推移。

#### Scenario: 编队稳定

- **WHEN** 同一组单位以不同提交顺序下达群体移动
- **THEN** 按稳定排序键得到相同落点分配与逐帧轨迹

### Requirement: 碰撞与寻路玩家分槽

碰撞 / 寻路 SHALL 按 `PlayerId` 分槽，各槽以固定工作量分帧规划并保持稳定槽位顺序；分槽状态 MUST 为权威状态并同步进入 `compute_state_hash()`、`SNAPSHOT_VERSION` 定义的快照、`first_difference()` 与恢复，MUST NOT 引入 `f32` / `f64` / 墙钟 / 渲染帧率（R5 / R13 / ADR 0002）。

#### Scenario: 多玩家同帧寻路确定

- **WHEN** 多个玩家在同一帧下达群体移动，各槽路径规划与动态占地增删交错执行（R5 / R13）
- **THEN** 槽位顺序稳定、落点分配与逐帧轨迹在双实例一致，且分槽字段变化必改变状态哈希 / 快照内容身份（R13 / ADR 0002；验证：双实例逐帧哈希 + 内容身份敏感性回归 + `cargo test -p w3-core --test determinism`）

#### Scenario: 分槽不改变既有寻路契约

- **WHEN** 在分槽前后核对 `pathfinding` 既有三条 requirement 的行为（八方向网格 / 朝向与坡度 / 群体落点与拥堵）
- **THEN** 既有契约与稳定槽位顺序不被破坏，停住单位 MUST NOT 被推移、连续拥堵仍按契约时长判定失败（R5 / ADR 0002；验证：既有 `pathfinding` 回归 + 反向验证）
