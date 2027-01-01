## ADDED Requirements

### Requirement: 房主裁判位只读观战与 `can_start` 放宽

系统 SHALL 把 `ObserverMode::Referees` 接线为房主裁判位形态，`can_start()` MUST 放宽为按非观战参战席位（两个 AI）判据而非要求本席 `Open`；裁判客户端 MUST NOT 占权威席、MUST NOT 绑定本席、MUST NOT 提交输入，只经既有帧流只读消费、不产生 checksum / 不反写权威状态。迷雾 / 视野仍是按玩家视角分槽的权威状态（`R10.5`），`bypassFog` MUST 只作基于权威分槽的只读知识门、不反写、不另立网格；裁判观战 MUST NOT 新增权威运行态字段、MUST NOT 进入 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION` 定义的快照（当前 29，经子 change 2 bump 30）。AI 决策 MUST 落在 `w3-core` 既有 `run_ai` 各端重算接缝内、MUST NOT 注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流。业务规则 `R12.7` / `R12.2` / `R12.4` / `R10.5` / `R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`openwar3/src/net/lobbySetup.ts:90-102`、`vera20k/docs/Networking.md:336-359` 作只读对照。

#### Scenario: 裁判位接线与 can_start 放宽

- **WHEN** 房主选 `ObserverMode::Referees`、房间两个电脑席位就绪后请求开局
- **THEN** `can_start()` MUST 按非观战参战席位（两 AI）判据放行、不要求本席 `Open`；`ObserverMode::Referees` MUST 不再是「未接线」标注，观战席位不进参战 slots / 不带种族 / 队伍 / 起点（`R12.7` / `R12.5`）

#### Scenario: 观战客户端只读消费与权威迷雾边界

- **WHEN** 裁判客户端接入既有帧流并推进若干帧，同时试图提交输入 / 绑定本席 / 改写迷雾分槽
- **THEN** 裁判 MUST 不占权威席、不绑定本席、不提交输入、不产生 checksum；迷雾 / 视野仍为按玩家视角分槽的权威状态，`bypassFog` 只作只读知识门、不反写、不另立网格；两端逐帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`（`R10.5` / `R12.4`）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「裁判端占一个 `Human` 席并空输入」「观战端产生 checksum / 反写权威状态」「`bypassFog` 另立网格」「AI 决策注入 `CommandBatch`」缺陷态
- **THEN** 对应回归 MUST 在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.7`），联机 `CommandBatch` 与回放字节 MUST 与既有基线逐字节一致
