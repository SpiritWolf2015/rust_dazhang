# unit-orders Specification

## Purpose
本规范定义玩家命令的执行校验、单位移动的确定性积分与攻击结算，保证权威状态逐帧一致。

> 相关 ADR：ADR 0002（确定性契约）、ADR 0004（冻结坐标与定点单位）。

## Requirements

### Requirement: Command validation at execution

每条玩家命令 SHALL 经过 `submit_command` 校验并在目标帧执行时重新校验存活、在场与归属；接收 MUST NOT 等同于执行成功；失败 MUST NOT 留下部分状态变更。

#### Scenario: 目标已死亡

- **WHEN** 执行指向已移除实体的移动命令
- **THEN** 命令被丢弃，实体状态与权威哈希不变

### Requirement: Deterministic movement integration

单位位置 SHALL 以 `SimFixed` 逐帧推进，按稳定 `EntityId` 顺序结算；到达目标后 SHALL 发出一次性事实事件；表现层 MUST NOT 反写位置。

#### Scenario: 两实例移动一致

- **WHEN** 两个实例执行相同移动脚本
- **THEN** 每帧位置与状态哈希一致，且到达事件序号一致

### Requirement: Attack resolution within one frame

攻击结算 SHALL 在同一帧的既定阶段按稳定顺序完成；生命耗尽 MUST 立即置死，后续动作 MUST 再次检查存活。

#### Scenario: 同帧死亡

- **WHEN** 两个攻击在同一帧使同一目标生命归零
- **THEN** 目标只死亡一次，且不产生重复扣血或重复事件

### Requirement: 群体移动只作用于可移动单位

群体 `Move` 命令生成时 SHALL 只选中可移动实体；建筑、金矿、树木等不可移动实体 MUST NOT 生成 `Move`、MUST NOT 改变位置、MUST NOT 影响其余单位落点分配。可移动性判据 SHALL 在表现层输入翻译层完成、MUST NOT 回退建筑类型白名单，并按实体来源分层：frame-0 装配实体用装配期冻结定义派生的只读映射判定（权威），运行时 `Train` / `Build` 动态实体用只读 `EntityView.speed == 0` 判不可移动、`> 0` 判可移动，两条来源 MUST NOT 互相替代。`EntityView.speed` SHALL 投影已有权威 `UnitState.speed`、MUST NOT 新增权威状态字段或改动命令语义 / 状态哈希 / 快照 / `SNAPSHOT_VERSION`（3）/ golden hash（ADR 0002；分层判据与约束放松依据见 `WC3-MELEE-RULES.md` R1.4 / R13.6 / §14）。

#### Scenario: 混合选中集合右键移动

- **WHEN** 框选集合同时含农民、主城与金矿，玩家右键下达移动命令
- **THEN** 只为农民生成 `Move` 命令，主城与金矿位置不变，逐帧状态哈希与「只选中农民」的等效脚本一致

#### Scenario: 全为不可移动实体

- **WHEN** 选中集合只含建筑 / 资源点并右键下达移动命令
- **THEN** 不生成任何 `Move` 命令，权威状态与状态哈希不变，且有明确的无可执行目标反馈

#### Scenario: 落点分配不受过滤影响

- **WHEN** 混合集合中多个农民与若干建筑一起右键移动
- **THEN** 农民的落点分配与集合只含这些农民时逐条相同，按稳定 `EntityId` 顺序

### Requirement: 群体移动过滤覆盖运行时动态实体

群体右键 / `M` 键 `Move` 命令生成 SHALL 把 R1.4 / R13.6 的可移动性过滤从 frame-0 装配实体扩展到运行时 `Train` / `Build` 产出的动态实体：装配期映射未登记的实体由只读视图 `EntityView.speed` 判定（`== 0` 不生成 `Move`、`> 0` 生成）。frame-0 建筑 / 金矿 / 主城与任何不可移动实体 MUST NOT 出现在 `Move` 生成集合中；既有 frame-0 过滤行为与落点分配 MUST NOT 退化（R1.4 / R13.6 / ADR 0002）。

#### Scenario: 运行时 Train/Build 产出的建筑 speed==0 不响应 Move

- **WHEN** 运行时经 `Train` / `Build` 产出建筑（`speed == 0`、不在装配期 `def_ids` 关联中），与农民一起框选并对地面右键或按 `M` 下达移动命令
- **THEN** 该建筑 MUST NOT 出现在 `Move` 命令生成集合中、位置不变，只为农民生成 `Move`，逐帧状态哈希与「只含可移动单位」的等效脚本一致（R1.4 / R13.6）

#### Scenario: 产出的战斗单位 speed>0 正常响应 Move

- **WHEN** 运行时 `Train` 产出战斗单位（`speed > 0`、不在装配期映射中）并框选下达移动命令
- **THEN** 该单位 SHALL 生成 `Move`、按稳定 `EntityId` 顺序分配落点，功能不因「映射未登记」被拦截（R1.4 / R13.6 / ADR 0002）

#### Scenario: frame-0 混合选中仍只为可移动单位生成 Move

- **WHEN** frame-0 装配的农民 + 主城 + 金矿混合选中集合对地面右键或按 `M` 下达移动命令（P8.0 回归场景）
- **THEN** 只为农民生成 `Move`，主城（建筑）与金矿（资源点）MUST NOT 出现在 `Move` 生成集合中、位置不变，落点分配与「只含这些农民」时逐条相同、按稳定 `EntityId` 顺序（R1.4 / R13.6 / P8.0 回归不退化）

#### Scenario: 状态哈希、快照与 SNAPSHOT_VERSION 不变

- **WHEN** 为支持动态实体判据而在 `sim_match.rs::EntityView` 加只读 `speed` 字段、在 `read_view` 投影 `UnitState.speed.raw()`、在 `input.rs::InputState::apply` 加合并函数后，重跑 `cargo test -p w3-core --test determinism` 并与基线比对
- **THEN** golden hash 逐字节不变，`SNAPSHOT_VERSION` 仍为 3，状态哈希字段集合、快照头部布局（`defs_hash` / `content_hash`）、`first_difference()`、命令 / 事件、`ExecuteFrame → PlayerId → Sequence → Arrival` 排序键均不变（ADR 0002 §6-8 / `CODEBUDDY.md` §5 / R13.6）

#### Scenario: 默认空映射不再等价缺陷态

- **WHEN** `app.rs::ClientApp::new` 默认空映射或 `examples/playable.rs` 未注入映射，`view` 含运行时生产建筑（`EntityView.speed == 0`）并框选下达移动命令
- **THEN** 合并函数按视图 `speed` 补进有效映射，该建筑被判不可移动、MUST NOT 生成 `Move`，空映射不再触发 `unwrap_or(true)` 全放行，效果与「显式注入正确映射」一致（R1.4 / R13.6 / `input.rs::filter_movable`）

### Requirement: 人族新增实体沿用可移动性过滤并覆盖端到端一局

人族新增单位 / 建筑 SHALL 沿用由冻结定义 `UnitDef.speed_raw` 派生的表现层只读可移动性映射（R1.4 / R13.6 / P8.0 D1）；含新增建筑 / 资源点 / 主城的选中集合 MUST NOT 为其生成 `Move` 命令、MUST NOT 改变位置。端到端一局 SHALL 覆盖「采集 → 建造 → 训练 → 英雄施法 → 研发 → 战斗 → 结算 → 重开」各阶段且逐帧哈希一致（R3.1 / R4 / R5 / R6 / R11 / ADR 0002）。判据按实体来源分层：frame-0 装配实体用装配期 `UnitDef.speed_raw` 派生的只读映射判定（权威），运行时 `Train` / `Build` 动态实体用只读 `EntityView.speed == 0` 判不可移动、`> 0` 判可移动，两条来源 MUST NOT 互相替代；系统 MUST NOT 回退建筑类型白名单（`WC3-MELEE-RULES.md` R1.4 / R13.6 / §14、change `runtime-entity-movability`）。

#### Scenario: 新增实体可移动性由 speed_raw 派生

- **WHEN** 装配期从 `FrozenDefinitions::units()` 对含人族新定义的 `EntityId→DefId` 关联派生可移动性映射
- **THEN** 远程 / 反重甲单位与英雄为可移动、人口建筑 / 祭坛 / 研发建筑与主城 / 金矿 / 树木为不可移动，且判据不来自运行时 `speed` 或类型白名单（R1.4 / R13.6）

#### Scenario: 混合选中集合右键移动排除新增建筑与资源点

- **WHEN** 框选集合同时含农民、远程单位、新增人口建筑 / 祭坛 / 主城与金矿，玩家右键或 `M` 下达移动命令
- **THEN** 只为农民与远程单位生成 `Move` 命令，新增建筑 / 资源点 / 主城 MUST NOT 出现在 `Move` 命令集合中、位置不变，逐帧状态哈希与「只选中可移动单位」的等效脚本一致（R1.4 / R13.6）

#### Scenario: 全为新增建筑时不生成 Move

- **WHEN** 选中集合只含新增建筑 / 主城 / 资源点并下达移动命令
- **THEN** 不生成任何 `Move` 命令、权威状态与状态哈希不变，且有明确的无可执行目标反馈（R1.4 / R13.6）

#### Scenario: 端到端一局各阶段可达且结算重开干净

- **WHEN** 按既有命令面依次执行「采集 → 建造 → 训练 → 英雄施法 → 研发 → 战斗 → 摧毁全部建筑结算 → 重开」
- **THEN** 每阶段产生预期权威状态变化、胜负只结算一次、重开无残留，逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节与基线一致（R3.1 / R4 / R5 / R6 / R11.1 / R11.4 / R11.5 / ADR 0002）

#### Scenario: 新增定义不新增权威状态且进入快照头部

- **WHEN** 校验人族新增定义对权威状态与快照的影响
- **THEN** MUST NOT 新增权威状态字段；新增定义是冻结定义内容变化，经 `defs_hash` / `content_hash` 进入由 `SNAPSHOT_VERSION`（当前 3）定义的快照头部，状态哈希字段集合与快照头部布局不变（ADR 0002 §6-8 / C3）

#### Scenario: 反向验证（改坏验红）

- **WHEN** 以退化过滤器（不过滤、把新增建筑也当可移动）替换正式实现
- **THEN** 混合集合断言在缺陷态失败、修复态通过，两条证据均可复现（`CODEBUDDY.md` §5 / C5）

### Requirement: 键盘 M / A 路径复用 R1.4 分层可移动性过滤

键盘 `M` → `Move` / `A` → `Attack` 生成命令时 SHALL 与 `R1.3` 右键路径走同一输入翻译与命令生成处（`input.rs::InputState::apply`），MUST 由 `input.rs::effective_movability` 实体来源分层判据过滤：frame-0 装配实体用装配期 `UnitDef.speed_raw` 只读映射（权威），运行时动态实体用 `EntityView.speed == 0` 判不可移动、`> 0` 判可移动，两条 MUST NOT 互替。金矿 / 树木 / 主城 / 建筑 MUST NOT 出现在键盘 `Move` 生成集合、MUST NOT 生成 `Move`、MUST NOT 改变位置；落点按稳定 `EntityId` 顺序、过滤后集合与「只含可移动单位」逐条相同（`R1.4` / `R13.6` / §14）。只读派生数据 MUST NOT 进权威状态 / 状态哈希 / `SNAPSHOT_VERSION`（3）快照（ADR 0002）。

#### Scenario: frame-0 混合选中集合键盘 M 排除建筑与资源点（R1.4 / R13.6）

- **WHEN** frame-0 装配的农民 + 主城 + 金矿混合选中集合按 `M` 并指定地面落点
- **THEN** 只为农民生成 `Move`；主城（建筑）与金矿（资源点）MUST NOT 出现在 `Move` 生成集合中、位置不变；落点分配与「只含这些农民」时逐条相同、按稳定 `EntityId` 顺序（R1.4 / P8.0 回归不退化）

#### Scenario: 框选含建筑时键盘 M 只为可移动单位生成 Move（R1.4 / R13.6）

- **WHEN** 左键框选同时选中单位与建筑 / 资源点后按 `M` 指定地面落点
- **THEN** 框选允许建筑进入选中集合，但命令生成集合 MUST 只含可移动单位；任何建筑 / 金矿 / 树木 MUST NOT 出现在 `Move` 生成集合中、位置不变（R1.4）

#### Scenario: 运行时动态实体建筑键盘 M 不响应 Move（R1.4 / R13.6）

- **WHEN** 运行时 `Train` / `Build` 产出的建筑（`EntityView.speed == 0`）与农民一起框选并对地面按 `M`
- **THEN** 该运行时建筑 MUST NOT 出现在 `Move` 生成集合中、位置不变；产出的战斗单位（`speed > 0`）与农民正常生成 `Move`（R13.6 / §14）

#### Scenario: 全为不可移动实体键盘 M 不生成 Move（R1.4 / R13.6）

- **WHEN** 选中集合只含建筑 / 资源点并按 `M` 指定地面落点
- **THEN** 不生成任何 `Move` 命令，权威状态与状态哈希不变、有明确的「无可执行目标」反馈位（表现层只读、不进哈希 / 快照）

#### Scenario: 键盘 A 生成既有 Attack 且复用同一过滤（R13.2 / R13.6）

- **WHEN** 混合选中集合按 `A` 指定敌方目标
- **THEN** 生成既有 `CommandKind::Attack { attacker, target }`、与右键敌方目标路径走同一 `apply`；不出现 attack-move 点地面途中交战语义（`[待核]`、后续 change 承接），不新增命令变体（R13.2 / R13.6）

#### Scenario: 状态哈希 / 快照 / SNAPSHOT_VERSION 不变（ADR 0002 / R13.6）

- **WHEN** 键盘 `M` / `A` 路径接线后重跑 `cargo test -p w3-core --test determinism`（26 项）并与基线比对
- **THEN** golden hash 逐字节不变、`SNAPSHOT_VERSION` 仍 3，状态哈希字段集合、快照头部布局（`defs_hash` / `content_hash`）、`first_difference()`、命令 / 事件、`ExecuteFrame → PlayerId → Sequence → Arrival` 排序键均不变；`git diff -- crates/w3-core/` 为空（ADR 0002 §6-8）

#### Scenario: 分层判据边界与只读派生（R1.2 / R1.4 / R13.6 / ADR 0002）

- **WHEN** 校验键盘 `M` / `A` 路径的分层判据实现与改动面
- **THEN** MUST NOT 扩展 `WorldView` / `EntityView`（已是只读视图字段）、MUST NOT 用运行时实体 `speed` 替代 frame-0 装配映射、MUST NOT 回退建筑类型白名单（`R1.2`）；frame-0 与运行时两条判据 MUST NOT 互相替代（`R1.4` / §14）；只读派生数据 MUST NOT 进权威状态 / 状态哈希 / 由 `SNAPSHOT_VERSION`（当前 3）定义的快照，`crates/w3-core/` 零 diff（ADR 0002 / `R13.6`）

#### Scenario: 反向验证（改坏验红）（CODEBUDDY.md §5 / R1.4 / R13.6）

- **WHEN** 以退化键盘路径（不过滤、把建筑当可移动、或 frame-0 误用视图 `speed`）替换正式实现，对含建筑 / 金矿 / 主城的混合选中集合按 `M`
- **THEN** 「不可移动实体 MUST NOT 出现在 `Move` 生成集合」断言在缺陷态失败、修复态通过，两条证据均可复现（C5）

### Requirement: 兽族新增实体沿用分层可移动性过滤并覆盖端到端一局

兽族新增实体 SHALL 沿用 R1.4 / R13.6 的实体来源分层可移动性判据（`WC3-MELEE-RULES.md` §14、已归档 `runtime-entity-movability`、承接 `p9-command-hotkeys`）：frame-0 装配实体用 `UnitDef.speed_raw` 派生只读映射（权威），运行时动态实体用只读 `EntityView.speed == 0` 判不可移动，两条来源 MUST NOT 互替。含新增建筑 / 资源点 / 主城的选中集合 MUST NOT 生成 `Move`、MUST NOT 改变位置；系统 MUST NOT 回退白名单、扩权威视图或新增权威状态字段。端到端一局 SHALL 覆盖「采集 → 建造 → 训练 → 英雄施法 → 研发 → 战斗 → 结算 → 重开」且逐帧哈希一致（R3.1 / R4 / R5 / R6 / R11 / ADR 0002）。本 Requirement 只追加、不改写既有 7 条 requirement。

#### Scenario: 新增实体可移动性由 speed_raw 派生

- **WHEN** 装配期从 `FrozenDefinitions::units()` 对含兽族新定义的 `EntityId→DefId` 关联派生可移动性映射
- **THEN** 远程 / 猎头 / 反重甲单位与英雄为可移动、人口地洞 / 祭坛 / 战争磨坊与主城 / 金矿 / 树木为不可移动，且判据来自 `UnitDef.speed_raw`、不来自运行时视图 `speed` 或类型白名单（R1.4 / R13.6）

#### Scenario: 混合选中集合右键与键盘 M 排除新增建筑与资源点

- **WHEN** 框选集合同时含兽族苦工、远程单位、新增人口地洞 / 祭坛 / 战争磨坊 / 主城与金矿，玩家右键或按 `M` 下达移动命令
- **THEN** 只为苦工与远程单位生成 `Move` 命令，新增建筑 / 资源点 / 主城 MUST NOT 出现在 `Move` 命令生成集合中、位置不变，落点按稳定 `EntityId` 顺序，逐帧状态哈希与「只选中可移动单位」的等效脚本一致（R1.4 / R13.6 / 承接 `p9-command-hotkeys`）

#### Scenario: 全为新增建筑时不生成 Move

- **WHEN** 选中集合只含新增建筑 / 主城 / 资源点并下达移动命令（右键或键盘 `M`）
- **THEN** 不生成任何 `Move` 命令、权威状态与状态哈希不变，且有明确的无可执行目标反馈（R1.4 / R13.6）

#### Scenario: 运行时 Train/Build 产出的兽族建筑不响应 Move

- **WHEN** 运行时经 `Train` / `Build` 产出兽族建筑（`speed_raw == 0`、运行时视图 `EntityView.speed == 0`、不在装配期 `def_ids` 关联中）与苦工一起框选并对地面右键或按 `M` 下达移动命令
- **THEN** 该建筑 MUST NOT 出现在 `Move` 生成集合中、位置不变，由只读 `EntityView.speed == 0` 判不可移动；产出的兽族战斗单位（`speed_raw > 0`、`EntityView.speed > 0`）正常生成 `Move`、按稳定 `EntityId` 顺序分配落点（R1.4 / R13.6 / ADR 0002）

#### Scenario: 端到端一局各阶段可达且结算重开干净

- **WHEN** 按既有命令面依次执行「采集 → 建造 → 训练 → 英雄施法 → 研发 → 战斗 → 摧毁全部建筑结算 → 重开」
- **THEN** 每阶段产生预期权威状态变化、胜负只结算一次、重开无残留，逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节与基线一致（R3.1 / R4 / R5 / R6 / R11.1 / R11.4 / R11.5 / ADR 0002）

#### Scenario: 新增定义不新增权威状态且进入快照头部

- **WHEN** 校验兽族新增定义对权威状态与快照的影响
- **THEN** MUST NOT 新增权威状态字段；新增定义是冻结定义内容变化，经 `defs_hash` / `content_hash` 进入由 `SNAPSHOT_VERSION`（当前 3）定义的快照头部，状态哈希字段集合与快照头部布局不变（ADR 0002 §6-8 / C2 / C3）

#### Scenario: 反向验证（改坏验红）

- **WHEN** 以退化过滤器（不过滤、把新增建筑也当可移动 / 把新增建筑 `speed_raw` 改为非 0 / 用运行时视图 `speed` 替代 frame-0 装配映射）替换正式实现
- **THEN** 混合集合断言在缺陷态失败、修复态通过，两条证据均可复现（`CODEBUDDY.md` §5 / C5）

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
