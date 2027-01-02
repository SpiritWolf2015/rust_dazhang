# resource-gathering Specification

## Purpose

让玩家通过右键点击金矿或树木直接命令工人采集，并在确定性内核中完成寻路、采集、携载、送回与入账的完整往返，使金木资源真实增长。

## Requirements

### Requirement: 右键资源点生成采集订单（R1.4 / R3.3）

系统 SHALL 在选中工人并右键点击中立金矿或树木时，分别生成 `Gather` 或 `HarvestLumber` 订单，并绑定被点击的真实资源点实体；金矿、树木、建筑等不可移动实体 MUST NOT 出现在 `Move` 命令生成集合中（R1.4）。

#### Scenario: 右键金矿采金
- **WHEN** 玩家框选己方农民后右键点击地图上的金矿
- **THEN** 选中农民收到指向该金矿的采集订单，且不生成 `Move` 订单（R1.4 / R3.3）

#### Scenario: 右键树木伐木
- **WHEN** 玩家框选己方农民后右键点击地图上的树木
- **THEN** 选中农民收到指向该树木的采木订单，且不生成 `Move` 订单（R1.4 / R3.3）

#### Scenario: 框选含建筑时的可移动性过滤
- **WHEN** 玩家同时框选农民与主基地后右键点击地面
- **THEN** 仅农民生成 `Move` 订单，主基地不生成 `Move` 订单（R1.4）

### Requirement: 采集送回与入账权威态（R3.1 / R3.3）

系统 SHALL 在 `w3-core` 中维护工人采集往返状态（趋近资源点、采集、携载、返回送回点、入账）与金矿剩余储金，全部使用整数帧与 `SimFixed`；新增权威状态 MUST 进入 FNV-1a 状态哈希与快照，并同步 bump `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 与重取 golden hash（ADR 0002）。

#### Scenario: 金矿往返入账
- **WHEN** 农民完成采集并携带黄金返回完工主城
- **THEN** 玩家黄金按本局税率入账、金矿储金递减，且该变化在重放同一命令序列时逐帧一致（R3.1 / R3.2 / R3.3）

#### Scenario: 伐木往返入账
- **WHEN** 农民完成伐木并携带木材返回送回点
- **THEN** 玩家木材入账、携木量清零，权威状态在状态哈希与快照中可复现（R3.1 / R3.3）
