# command-hotkeys Specification Delta

## ADDED Requirements

### Requirement: 经典 P / H / A 点地面键位映射（R13.1 / R13.2 / R13.6）

命令卡 / 键盘输入翻译层 SHALL 支持经典布局的三条命令入口，且 MUST NOT 与既有键位混淆：

- `H`：保持位置，产出 `CommandKind::HoldPosition { entity }`（MUST NOT 复用开发夹具期的 `H→Stop` 别名，R13.2:272 / R13.2:280）。
- `P`：巡逻瞄准，进入表现层 `AimState::Patrol`，左键定点后产出 `CommandKind::Patrol { entity, x, y, group, append }`（R13.2:273）。
- `A` 点地面：攻击移动，进入表现层 `AimState::Attack`（既有），但点地面 MUST 产出 `CommandKind::AttackMove { ... }` 而非空命令集；`A` 点敌方单位仍走既有 `CommandKind::Attack { attacker, target }`（R13.2:271 / R13.2:279，由本 change 承接 `[待核]` 的 attack-move 语义）。

三入口 MUST 与右键 / 既有 `M` 路径共用同一 `InputState::apply` 命令生成处，MUST 由 R1.4 / R13.6 分层可移动性过滤（frame-0 装配期 `UnitDef.speed_raw` 只读映射 + 运行时动态实体 `EntityView.speed == 0` 判据，两条来源 MUST NOT 互替、MUST NOT 回退名字 / 段位白名单，R1.2）。键位映射 / 命令卡格位 / 瞄准态 / 子菜单栈 MUST 全部为表现层只读派生，MUST NOT 进入权威状态 / FNV-1a 状态哈希 / `SNAPSHOT_VERSION`（当前 12）快照（ADR 0002 §5 / R13.6:317）。键位字母为合成原创编译期定义表 `[待核]`，不冻结进 `FrozenDefinitions`、不入库（ADR 0001 / 0004）。

#### Scenario: 三键产出对应新命令且复用 R1.4 过滤

- **WHEN** 混合选中集合（农民 + 主城 + 金矿 + 运行时建筑）分别按 `H` / `P` 定点 / `A` 点地面
- **THEN** 只为可移动农民产出对应 `HoldPosition` / `Patrol` / `AttackMove` 命令，落点按稳定 `EntityId` 顺序分配且与「只选中农民」逐条相同；主城 / 金矿 / 建筑 MUST NOT 出现在任何新命令集合中、位置不变

#### Scenario: A 点地面与 A 点敌方单位语义分离

- **WHEN** 选中单位后按 `A`，分别左键点地面空处与点一个敌方单位
- **THEN** 点地面产出 `CommandKind::AttackMove`、点敌方单位产出 `CommandKind::Attack { attacker, target }`，两者命令面不同、均经同一 `apply` 入口；「点地面不生成任何命令」的旧守门断言 MUST NOT 保留

#### Scenario: 解除 CommandKind 穷尽守卫

- **WHEN** 编译 `command_hotkeys.rs` 的 `command_kind_tag` 穷尽匹配函数
- **THEN** 函数覆盖 `CommandKind` 全部 10 个变体（既有 7 + 新增 3），编译通过；旧「`CommandKind` 只有 7 个变体」断言 MUST NOT 保留

#### Scenario: 状态哈希 / 快照不变（表现层只读派生）

- **WHEN** 接线三键后重跑 `cargo test -p w3-core --test determinism` 并与基线比对
- **THEN** 表现层接线本身 MUST NOT 新增权威状态字段；`crates/w3-core/` 权威状态变化仅来自 P19 另批的 `Order` 扩展与版本号 bump，按 v12 golden hash 如实重取、不声称逐字节不变
