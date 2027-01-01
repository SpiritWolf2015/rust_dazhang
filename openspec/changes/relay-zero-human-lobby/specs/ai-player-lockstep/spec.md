## ADDED Requirements

### Requirement: 零真人 relay 大厅与观战令牌及帧 0 封存

系统 SHALL 让 `MeleeRelay` / `Lobby::with_capacity(0)` 支持零真人大厅，移除 `invalid melee player count: value=0 expected=1|2` 的显式拒绝但保持其它非法值显式失败；观战令牌与启动期限 MUST 只承载只读接收者登记、MUST NOT 占权威席 / 绑定本席 / 提交输入 / 产生 checksum。冻结开局 MUST 只封存一次完整帧 0，帧 0 之后联机命令帧流 MUST 只承载真人命令、不含 AI 决策或脚本字节、不新增第二套命令队列 / 随机流。本 change MUST NOT 新增权威运行态字段、MUST NOT 进入 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION` 定义的快照（当前 29，经子 change 2 bump 30）；`PROTOCOL_VERSION` 29→30 bump 由子 change 2 统一处理。业务规则 `R12.7` / `R12.2` / `R12.4` / `R12.1` / `R10.5`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`vera20k/docs/Networking.md:343-350,352-359`、`openwar3/server/rooms.mjs:80-82,243-248` 作只读对照。

#### Scenario: 零真人大厅与帧 0 封存

- **WHEN** 以 `Lobby::with_capacity(0)` 与 `MeleeRelay` 建立只有观战令牌的房间并推进到开局
- **THEN** `human_players=0` MUST 被允许、其它非法值仍显式失败；冻结开局 MUST 只封存一次完整帧 0，之后各端 `run_ai` 重算两席、逐帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`（`R12.1` / `R12.4`）

#### Scenario: 观战令牌只读边界与单一命令流

- **WHEN** 观战令牌持有人在启动期限内接入既有帧流并尝试提交输入 / 绑定本席 / 产生 checksum
- **THEN** 观战者 MUST 不占权威席、不绑定本席、不提交输入、不产生 checksum；relay MUST 仍是一条不可变 command stream、不新增第二套命令队列 / 随机流，联机 `CommandBatch` 与回放字节只含真人命令（`R12.7` / §0.3 T5）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「零真人仍被显式拒绝」「帧 0 封存两次」「观战令牌占权威席 / 产生 checksum」「relay 新增旁路命令队列」缺陷态
- **THEN** 对应回归 MUST 在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.4` / `R12.7`），证据可重现
