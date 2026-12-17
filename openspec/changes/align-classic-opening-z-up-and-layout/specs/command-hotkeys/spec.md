# Spec Delta

## MODIFIED Requirements

### Requirement: 命令卡 12 格由定义层数据派生并随选中类型切换

命令卡 12 格 SHALL 由定义层数据派生，随单位类型与四族切换。合成夹具保留原四行九列的段位映射及已测试的英文缺项日志；族分派不散落白名单。键位和命令解耦，命令卡、编队及子菜单为只读；族机制走已有权威命令入口，不进热键白名单。真实开局的 Move 资格按 R1.2 / R1.4 / R13.6 判定（ADR 0002）。

#### Scenario: 选中农民与选中生产者的命令卡不同（R13.1）

- **WHEN** 在 4 族（人 / 兽 / 不死 / 暗夜）下分别选中农民（工人 / 小精灵）与选中生产者（主城 / 军事建筑 / 古树）并读取命令卡 12 格
- **THEN** 同族内两卡内容不同、各族按 `RACE_TRAIN_TARGETS` 命中本族段目标（含 `3xx` / `4xx`），`race_row()` 单一查表处返回 0 / 1 / 2 / 3，不散落 `if race` 白名单；命令卡为只读派生、按 Q3 bump 8 的 `SNAPSHOT_VERSION` 快照契约下仍不进权威状态 / 哈希 / 快照（R13.1 / R1.2 / R2 / D6 / Q1' / Q3 / Q5' / Q6）

#### Scenario: 键位与命令解耦（R13.1）

- **WHEN** 校验 4 族命令卡格位与键位映射的实现，并枚举 Q2 / Q3 新增 `GameplayCommandKind` 码 24 起
- **THEN** 键位绑定与命令 ID 解耦、由定义层命令卡格位数据驱动，新增不死 / 暗夜目标不引入硬编码族名 / `if race` 白名单；新码 24 起（既有 1–23 不动、校验 / 穷尽分发三处同步）不进快捷键白名单、`DEFAULT_COMMAND_TARGETS` 缺失回落人族段并以英文 `key=value` 日志明确报告（R13.1 / R1.2 / `CODEBUDDY.md §3` / ADR 0005 §3 / Q1' / Q2 / Q3 / Q5'）

#### Scenario: 空选中不显示命令卡且不生成命令（R13.1）

- **WHEN** 在 4 族任一装配下清空选中集合并触发命令卡刷新 / 快捷键
- **THEN** 不显示命令卡、不生成任何权威命令，逐帧 `compute_state_hash()` 与 v8 新基线一致；含金矿 / 树木 / 主城 / 新增不死 / 暗夜建筑（含 rooted 古树）的选中集合 MUST NOT 生成 `Move`、真实规则中可拔根古树由定义类别和当前根状态判定；合成夹具保留旧判据（R1.2 / R1.1 / R1.4 / R13.1 / R13.6 / Q3 / `openspec/config.yaml:57-58`）

### Requirement: 键盘 M / A 路径复用 R1.4 分层可移动性过滤

键盘 M / A SHALL 与右键走同一输入翻译及 R1.4 判据。真实新局使用定义类别和当前权威根状态，合成夹具保留装配映射及速度兜底；禁止按单位名、段位或白名单。不可移动者不发 Move、不改变位置；落点按 EntityId 稳定分配，与仅选择可移动者逐条一致（R1.2 / R1.4 / R13.6 / ADR 0002）。

#### Scenario: 混合选中集合键盘 M 只为可移动单位生成 Move（R1.4 / R13.6）

- **WHEN** 框选集合同时含农民、主城与金矿，按 `M` 并指定地面落点
- **THEN** 只为农民生成 `Move`；主城（建筑）与金矿（资源点）MUST NOT 出现在 `Move` 生成集合中、位置不变；落点与「只选中农民」的等效脚本逐条相同、按稳定 `EntityId` 顺序，逐帧状态哈希与快照字节一致（R1.4）

#### Scenario: 运行时动态建筑键盘 M 不响应 Move（R1.4 / R13.6）

- **WHEN** 运行时 `Train` / `Build` 产出建筑（`EntityView.speed == 0`、不在装配期映射）与农民一起框选，按 `M` 指定地面落点
- **THEN** 该运行时建筑 MUST NOT 出现在 `Move` 生成集合中、位置不变；只有农民与产出的可移动单位（`speed > 0`）生成 `Move`（R13.6）

#### Scenario: 全为不可移动实体不生成 Move（R1.4 / R13.6）

- **WHEN** 选中集合只含不可移动建筑 / 资源点并按下 `M`
- **THEN** 不生成任何 `Move` 命令，权威状态与状态哈希不变，且有明确的「无可执行目标」反馈位（表现层只读、不进快照）

### Requirement: 经典 P / H / A 点地面键位映射（R13.1 / R13.2 / R13.6）

命令卡 SHALL 将 H 映射到 HoldPosition、P 瞄准后生成 Patrol、A 点地生成 AttackMove、A 点敌生成 Attack，不混同 Stop。三键与右键、M 走同一 InputState::apply 移动资格；真实规则读当前权威资格，存量合成夹具按原判据。禁止名称白名单；映射与瞄准态为只读，合成待核键位不冻结（R1.4 / R13.1 / R13.2 / R13.6 / ADR 0001 / ADR 0002 / ADR 0004）。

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

### Requirement: B/T 归一不触碰 R1.4 分层可移动性过滤

B/T 归一 SHALL 只处理训练、建造与子菜单，不生成 Move；M / A 等入口继续通过同一移动资格判据，真实 Melee 使用权威只读资格，合成夹具保持原装配与运行时速度派生（R1.4 / R13.6 / ADR 0002）。

#### Scenario: 建筑 / 资源点不响应 Move（R1.4 / R13.6）

- **WHEN** 选中集合含金矿 / 树木 / 主城 / 建筑并触发 `b` / `t` 归一链路或键盘 `M` / `A`
- **THEN** `b` / `t` 链路产出的命令面不含 `Move`；`M` / `A` 仍经 `derive_movability` / `effective_movability` / `filter_movable` 只为可移动单位生成 `Move`，建筑 MUST NOT 出现在 `Move` 目标中；既有 `command_card_fnv_tests.rs` 反向验证回归全绿
