# unit-orders Specification Delta

## ADDED Requirements

### Requirement: 三条经典单位命令变体的权威命令面（R13.2 / R13.6）

`w3-core::CommandKind` SHALL 新增 `HoldPosition { entity }`、`Patrol { entity, x, y, group, append }`、`AttackMove { entity, x, y, group, append }` 三个模拟命令变体。它们与既有 `Move` / `Stop` / `Attack` 同属模拟命令队列，MUST 经 `CommandQueue::submit` 冻结到达序号、按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序执行（ADR 0002 §3）。坐标 / 分组 / 追加语义 MUST 与既有 `Move` 完全同构（Q47.16 整数原始值，无 `f64`）。`S`（停止 `Stop`）与 `H`（保持位置 `HoldPosition`）MUST NOT 合并为同一变体或同一订单（R13.2:280，`[已核]`）；`A` 点地面 MUST 表达 attack-move，MUST NOT 简化成 `Attack { target }`（R13.2:279，`[取舍]` 由本 change 承接）。新增变体 MUST 进入 `hash_command` 的显式小端 FNV-1a 编码，任一变体漏编 MUST 在反向验证中验红（`CODEBUDDY.md §5`）。

#### Scenario: 三命令冻结排序与既有命令一致

- **WHEN** 同一整数帧内乱序提交 `HoldPosition`、`Patrol`、`AttackMove` 与既有 `Move`，`submit` 后 `freeze_frame`
- **THEN** 返回序列按 `(ExecuteFrame, PlayerId, Sequence, Arrival)` 升序、到达序号在提交时冻结且重放一致，`compute_state_hash()` 与「同序提交」的等效脚本逐字节一致

#### Scenario: S 与 H 是不同命令、不同订单

- **WHEN** 对同一可移动单位分别提交 `CommandKind::Stop` 与 `CommandKind::HoldPosition`
- **THEN** 两者产生不同的 `Order` 变体、不同的 `hash_command` / `hash_order` 编码，`capture_snapshot()` 的 `OrderRecord` 可区分，`first_difference()` 返回非 `None`

### Requirement: 三命令的确定性结算语义（R13.2 / R1.4）

三条命令 SHALL 产生真实、可观测、逐 30 Hz 整数帧确定的结算效果，MUST NOT 只登记结构或合成占位：

- `HoldPosition`：`Order::HoldPosition` 钉住单位、MUST NOT 参与移动积分与主动追击（与 `Order::Stop` 的「待机并自动追击」区分，R13.2:280）；对进入攻击射程的敌方单位 MUST 在既有 `resolve_attacks` 帧阶段反击、不移动位置。
- `AttackMove`：`Order::AttackMove { x, y, group }` 向目标点行军；行军途中按稳定 `EntityId` 顺序确定性索敌，发现射程 / 警戒范围内敌方单位 MUST 停止当前移动并转入 `Order::AttackMoveEngaged { x, y, group, target }` 交战（自带原行军目标、不新增 `UnitState.resume` 权威槽），目标死亡 / 消失后 MUST 在同一索敌帧阶段转回 `Order::AttackMove` 恢复向原目标点行军（R13.2:271 / R13.2:279）。索敌半径 / 警戒范围为编译期合成原创整数 `[待核]`，MUST NOT 冒充原版数值、不入库（ADR 0001 / 0004）。
- `Patrol`：`Order::Patrol { x, y, anchor_x, anchor_y, group, leg }` 在下达时的当前位置与指定目标点两点间往返；到达一端 MUST 翻转 `leg` 重新寻路到另一端，MUST NOT 在 `finish_order` 处退化为 `Order::Idle`（R13.2:273）。往返全程位置 / 朝向 / 到达事件序号 MUST 逐帧确定。

四种新订单变体（含交战态 `AttackMoveEngaged`）MUST 全部进入 `hash_order` 显式小端编码、`order_record` / `order_from_record` 快照往返、`capture_snapshot()` 的 `PositionRecord`、`first_difference()` 的 `units` 差异诊断与 `restore_snapshot()`（ADR 0002 §6-8 / `CODEBUDDY.md §5` 四处同步硬门禁）。

#### Scenario: 保持位置钉住单位并原地反击

- **WHEN** 对可移动单位提交 `HoldPosition`，同帧在射程内生成一个敌方单位，推进若干整数帧
- **THEN** 该单位 `x` / `y` 逐帧不变、订单保持 `Order::HoldPosition`，敌方单位生命值按既有 `resolve_attacks` 结算下降；与「提交 `Stop`」的对照实例 `compute_state_hash()` 不同且 `first_difference()` 返回 `Some("units")`

#### Scenario: 攻击移动途中遇敌自动交战

- **WHEN** 对可移动单位提交 `AttackMove` 指向远处目标点，路径附近存在一个敌方单位，逐帧推进
- **THEN** 单位在遇到敌人前 `x` / `y` 向目标点单调推进；进入警戒范围后订单转 `Order::AttackMoveEngaged`、该敌方单位生命值下降；敌方单位死亡后订单恢复为 `Order::AttackMove` 并继续向原目标点推进；全过程 `capture_snapshot()` 可逐帧重放且哈希一致

#### Scenario: 巡逻两点往返不退化为空闲

- **WHEN** 对可移动单位提交 `Patrol` 指向目标点，推进足够多整数帧跨越至少两次到达
- **THEN** 单位位置在下达时锚点与目标点之间往返、`leg` 在每次到达时翻转、订单始终为 `Order::Patrol`（MUST NOT 出现 `Order::Idle`），每次到达产生一次性 `Arrived` 事件且序号稳定，两实例逐帧 `compute_state_hash()` 一致

#### Scenario: 不可移动实体 MUST NOT 响应三命令（R1.4 / R13.6）

- **WHEN** 框选集合含农民、主城、金矿、树木与运行时 `Build` 产出的建筑，分别提交 `HoldPosition` / `Patrol` / `AttackMove`
- **THEN** 命令分发处按 `is_actionable` + `is_movable_entity`（运行时权威 `UnitState.speed == 0`，数据驱动、非名字白名单，R1.2）过滤，主城 / 金矿 / 树木 / 建筑 MUST NOT 生成任何新订单、MUST NOT 改变位置、MUST NOT 影响其余可移动单位的落点分配；逐帧状态哈希与「只选中可移动单位」的等效脚本一致

#### Scenario: 状态哈希 / 快照 / 恢复四处同步（ADR 0002）

- **WHEN** 两实例执行同一含三命令的脚本，并把其中一实例的某个新订单字段改坏（漏进 `hash_order` / `order_record` / `restore_snapshot`）
- **THEN** 正向实例逐帧 `compute_state_hash()` / `capture_snapshot()` / `first_difference()` / `restore_snapshot()` 续算一致；缺陷态 MUST 在「改坏验红」反向验证中失败（`CODEBUDDY.md §5` 形态①）

### Requirement: 版本号 11→12 全套与旧版本拒绝（ADR 0002 §7 / ADR 0005 §3）

`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` SHALL 由 11 同步 bump 到 12。旧 v11 快照、回放、网络包、relay 输入 MUST 在解码 payload 之前明确拒绝（不静默降级、不把新命令字段当作 unknown field 丢弃后进入权威命令流）。golden hash MUST 按 v12 当前实现连跑两次如实重取；实跑与 v11 同值时如实登记原因、旧记录作历史沿革保留（不称失效、不冒充免跑），不声称哈希布局未变、不声称跨平台确定性已达成。

#### Scenario: 旧 v11 明确拒绝

- **WHEN** 以 v11 版本号构造携带新命令字段的 Input 包 / 快照 / 回放并送入 `Packet::decode` / `restore_snapshot` / relay
- **THEN** 返回 `VersionMismatch` / `UnsupportedVersion` / `Reject("protocol version mismatch")`，且 payload 从未被解码、日志为空、权威状态零变化
