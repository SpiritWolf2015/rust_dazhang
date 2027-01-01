# Spec Delta

## ADDED Requirements

### Requirement: captain 状态机与目标阶梯权威态（ai-captain-and-waves / R12.7 / R10.5）

系统 SHALL 以 captain 四态机与六级 `pickTarget` ladder 驱动编组 / 进攻 / 撤退，替换 `SpawnWave` 计数器；军队 MUST 经既有 `assign_move` / `chase_target` / `order_attack` 内部接缝按稳定 `PlayerId` / `EntityId` 序行动。新增权威态 MUST 进 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照、恢复与 `first_difference()`，三版本号按实施时权威值递增一次、golden hash 重取、旧版拒绝；决策 MUST NOT 进联机 `CommandBatch`。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R12.2` / `R1.4` / `R10.5` / `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 军队出动与目标阶梯

- **WHEN** 同一冻结开局推进到 captain 进攻 pass 并存在扩张 / 敌方主基地 / 野怪营地
- **THEN** captain 状态迁移与六级 ladder MUST 按稳定序选择目标、编组出动，两个同源实例逐帧哈希一致（`R12.7` / `S1` / ADR 0002）

#### Scenario: 权威态四处同步与迷雾只读知识门

- **WHEN** 军队处于进攻 / 撤退态时做状态哈希 / 快照往返 / `first_difference()`，并按 `R10.5` 权威分槽读取敌方可见性
- **THEN** 编组 / 进攻 / 撤退 MUST 同步进四处；`bypassFog` 只作只读知识门、MUST NOT 反写迷雾权威态或另立第二套网格（`R10.5` / §0.3 T3）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 把 `SpawnWave` 计数器或浮点秒波次周期重新接回，或把编组态从哈希 / 快照编码中移除
- **THEN** 形态①反例元断言 / A-B 对照 MUST 在缺陷态失败、修复态通过，证明真实 captain 决策与四处同步不可绕过（`CODEBUDDY.md §5`）
