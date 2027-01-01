# Spec Delta

## ADDED Requirements

### Requirement: 采木命令变体与木材工人权威态（ai-harvest-lumber / R1.5 / R3.3）

系统 SHALL 为 AI 工人提供采木命令变体并维护树木 / 木材工人权威态；工人携木返回后 `PlayerEconomy.lumber` MUST 按真实定义层数值入账（`R1.5` / `R3.3`）。新增权威字段 MUST 进 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照、恢复与 `first_difference()`，三版本号按实施时权威值递增一次、golden hash 重取、旧版拒绝；金矿 / 树木 / 资源点 MUST NOT 出现在 `Move` 命令集合。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R12.2` / `R1.5` / `R3.3` / `R1.4` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 采木命令与 lumber 入账

- **WHEN** AI 决策器把工人派往树木并在携木返回后结算经济
- **THEN** 命令 MUST 经同一校验门、资源点类型由冻结定义判据驱动；`lumber` MUST 按运行时真值入账且逐帧哈希一致（`R1.5` / `R3.3` / ADR 0004）

#### Scenario: 权威态四处同步与不可移动实体

- **WHEN** 工人在采木往返途中做状态哈希 / 快照往返 / `first_difference()`，并对含树木 / 金矿 / 建筑的选中集合下达 `Move`
- **THEN** 工人负载 / 携木量 / 往返目标 MUST 同步进四处；只为可移动单位生成 `Move`、不可移动实体位置 MUST 不变（`R1.4` / ADR 0002 §5）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 刻意把携木量从哈希与快照编码中移除，或让 `Gather{mine:NONE}` 旧形状冒充采木入账
- **THEN** 形态①反例元断言 MUST 在缺陷态失败、修复态通过，证明 lumber 真实入账与四处同步不可绕过（`CODEBUDDY.md §5`）
