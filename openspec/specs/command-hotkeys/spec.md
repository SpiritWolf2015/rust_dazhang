# command-hotkeys Specification

## Purpose
定义经典 Melee 键盘 / 命令卡操作层的表现层只读派生契约：键位 → 既有命令、命令卡 12 格与两级 chords 子菜单、编队 / 子组 / `Shift` 队列如何经同一输入翻译链产出既有命令，且全部为表现层局部状态、不进权威状态 / 状态哈希 / 快照。让 S1 / S3 / S4 的联机对战具备经典操作层，同时守住 ADR 0002 确定性契约与 ADR 0001 零资产边界。

> 相关 ADR：ADR 0001（键位 / 命令卡定义表为合成原创编译期数据、零资产）；ADR 0002（键位 / 命令卡 / 子菜单 / 编队 / 选中集合 / 队列全部表现层只读派生，不进哈希 / 快照，`SNAPSHOT_VERSION` 仍 3）；ADR 0004（屏幕坐标经既有冻结边界）；ADR 0005（键盘命令经 lockstep 命令帧、回放逐帧哈希一致）。
> 需求源：`docs/references/WC3-MELEE-RULES.md` §13（`R13.1`–`R13.7`）、`R1.3` / `R1.4`、`R12.2` / `R12.4`；1.0 范围 §0.1 S1 / S3 / S4。具体键位字母 `[待核]`，不冻结进权威定义、不入库。

## Requirements

### Requirement: 命令卡 12 格由定义层数据派生并随选中类型切换

命令卡 12 格 SHALL 由定义层数据派生并随选中类型切换；`RACE_ROWS`（`command_card.rs:239`）SHALL 按 Q1' 已拍板扩到 **4**、`RACE_TRAIN_TARGETS`（`:254-277`）2 行×9 列扩到 **4 行×9 列**（新增不死族 `3xx` / 暗夜族 `4xx` 段目标），`race_row()`（`:299-304`）仍为唯一 `match Race` 单一查表处、`DEFAULT_COMMAND_TARGETS`（`:283`）缺失回落人族段 + 英文结构化 `key=value` 日志显式报告、MUST NOT 静默降级（`CODEBUDDY.md §3` / R1.2 / R13.1 / R13.3 / D6）。键位与命令解耦、命令卡 / 编队 / 子菜单 MUST 为表现层只读派生、不进权威状态 / 哈希 / 快照（R13.6 / ADR 0002 §5 / R10.5）；族分派 MUST 由定义层数据驱动、MUST NOT 散落 `if race` 白名单（`BUILD_SYSTEM.md:296-298`）。Q2 / Q3 新增 `GameplayCommandKind` 码 24 起的族特色机制命令 MUST 经既有公开命令入口结算、不进快捷键 / 命令卡白名单（由 `specs/undead-faction/spec.md`「新增命令 / 事件变体」Requirement 承接）。

> 身份键说明（随归档并入主 spec）：历史 `### Requirement:` / `#### Scenario:` 标题作 OpenSpec 归档合并身份键、字面保留不代表本 change 的行为断言；行为口径一律以各 Scenario 的 THEN 与本 requirement 新正文为准（参照主 `openspec/specs/gameplay-systems/spec.md:10` 与本 change `design.md` Context 末「MODIFIED delta 的身份键说明」）。

#### Scenario: 选中农民与选中生产者的命令卡不同（R13.1）

- **WHEN** 在 4 族（人 / 兽 / 不死 / 暗夜）下分别选中农民（工人 / 小精灵）与选中生产者（主城 / 军事建筑 / 古树）并读取命令卡 12 格
- **THEN** 同族内两卡内容不同、各族按 `RACE_TRAIN_TARGETS` 命中本族段目标（含 `3xx` / `4xx`），`race_row()` 单一查表处返回 0 / 1 / 2 / 3，不散落 `if race` 白名单；命令卡为只读派生、按 Q3 bump 8 的 `SNAPSHOT_VERSION` 快照契约下仍不进权威状态 / 哈希 / 快照（R13.1 / R1.2 / R2 / D6 / Q1' / Q3 / Q5' / Q6）

#### Scenario: 键位与命令解耦（R13.1）

- **WHEN** 校验 4 族命令卡格位与键位映射的实现，并枚举 Q2 / Q3 新增 `GameplayCommandKind` 码 24 起
- **THEN** 键位绑定与命令 ID 解耦、由定义层命令卡格位数据驱动，新增不死 / 暗夜目标不引入硬编码族名 / `if race` 白名单；新码 24 起（既有 1–23 不动、校验 / 穷尽分发三处同步）不进快捷键白名单、`DEFAULT_COMMAND_TARGETS` 缺失回落人族段并以英文 `key=value` 日志明确报告（R13.1 / R1.2 / `CODEBUDDY.md §3` / ADR 0005 §3 / Q1' / Q2 / Q3 / Q5'）

#### Scenario: 空选中不显示命令卡且不生成命令（R13.1）

- **WHEN** 在 4 族任一装配下清空选中集合并触发命令卡刷新 / 快捷键
- **THEN** 不显示命令卡、不生成任何权威命令，逐帧 `compute_state_hash()` 与 v8 新基线一致；含金矿 / 树木 / 主城 / 新增不死 / 暗夜建筑（含 rooted 古树）的选中集合 MUST NOT 生成 `Move`、拔根古树可移动性由定义层 `speed_raw` 数据判定（R1.2 / R1.1 / R1.4 / R13.1 / R13.6 / Q3 / `openspec/config.yaml:57-58`）

### Requirement: 经典键位映射汇入同一输入翻译链生成既有命令

经典通用命令键 `M` / `A` / `S` / `G` / `B` / `T` / `Esc` 与 `U`（`U` 主基地升级 / 商店选择使用者，R13.2）SHALL 经**同一输入翻译链**翻译为 `w3-core` 既有命令面：键盘与命令卡点击 MUST 汇入同一处、MUST NOT 新增「命令来源标记」进命令面（`R13.1` / `R13.2` / `R13.6` / ADR 0002 / ADR 0005）；具体键位 `[待核]`。P8.5b 主城升级 / P8.5c 野怪营地 change 按用户拍板方向 A 在 `w3-core` 确定性命令面新增独立 `UpgradeTownHall` / `SeedCreepCamp` 变体（Q2 / Q5 推荐）：`U` 键与命令卡升级格位 SHALL 由定义层数据驱动、只生成该既有命令面命令、MUST NOT 反写权威状态或另立表现层假升级（R4.1 / R13.3 / ADR 0002 §5）。本 change P8.5d 物品 / 商店 / 回城卷轴按推荐方向 A（待规格门 Q1 拍板）**正式承接 P8.5c 明文留本期的拾取 / 六格背包 / 商店购买 / 使用 / 售卖 / 回城键位**（`creep-camps/spec.md:80,164` / `creep.rs:331`）：这些键（R13.5 `[待核]`，含回城 `T` 键口径）SHALL 经同一输入翻译链与命令卡点击等价地产出 `w3-core` 命令面命令、MUST NOT 反写权威状态 / 另立表现层假拾取或假购买（R13.5 / R13.6 / R7 / R9.3 / ADR 0002 §5）；按 Q5 推荐（条件项、待规格门拍板）新增拾取 / 购买 / 使用 / 售卖 / 回城相关 `GameplayCommandKind` / `EventKind` 变体（proto 只追加 tag 37 起、`reserved 14 to 32` 保留、`PROTOCOL_VERSION` 6→7 与 `Reject` 旧版本、canonical 约束），新增六格背包 / 实例 owner 与 slot / 商店库存 / 回城传送 / 消费序列等权威状态 MUST 同步进 FNV-1a 状态哈希、快照与 `first_difference()`，`SNAPSHOT_VERSION` 按 Q4 推荐 bump 6→7；本 capability 的键位映射本身 MUST NOT 新增变体、MUST NOT 反写权威状态，新变体属 `sim-owner` 按 ADR 0002 流程承接（连带 `hash_gameplay_command` 编码 / 校验 / 穷尽分发同步、`net-owner` 按 `CODEBUDDY.md §9` 串行协作）。键位与商店 / 道具交互的具体绑定 `[待核]`、不冻结进权威定义（R13.5 / §14）；MUST NOT 借 R13.6 `:314` 只读视图投影放松新增命令变体的旁路门禁。历史「MUST NOT 新增 `CommandKind` / `GameplayCommandKind` 变体」是 `command-hotkeys` change 的实施期约束、不代表禁止后续 change 按用户拍板改内核（R13.6 范围限定 / `decision-memo.md` R8）。

> 身份键说明（随归档并入主 spec）：历史 `### Requirement:` / `#### Scenario:` 标题作 OpenSpec 归档合并身份键、字面不代表本 change 的行为断言；行为口径一律以各 Scenario 的 THEN 为准（参照主 `openspec/specs/gameplay-systems/spec.md:10` 与本 change `design.md` Context 末「MODIFIED delta 的身份键说明」）。

#### Scenario: 经典键逐键生成既有命令（R13.2）

- **WHEN** 在有选中集合与合法目标 / 地面点下依次触发 `M` / `A` / `S` / `G` / `B` / `T` / `Esc`（合成键位配置，具体字母 `[待核]`），并触发 P8.5d 拾取 / 购买 / 使用 / 售卖 / 回城键位（R13.5 `[待核]`）
- **THEN** 各键经同一 `apply` 产出既有命令面变体（或 `B` 开子菜单、`Esc` 取消且不生成命令），键位映射路径不出现任何新命令变体、命令字节与既有命令面一致；`U` 键升级格位由定义层数据驱动、只经 `w3-core` 既有命令面提交 `UpgradeTownHall`、不另立假升级；P8.5d 拾取 / 购买 / 使用 / 售卖 / 回城键位同样只产出 `w3-core` 命令面命令、由 `sim-owner` 在 `w3-core` 命令面承接新变体、键位映射层不旁路写入、不反写权威状态（R13.2 / R13.5 / R13.6 / R4.1 / R7 / R9.3 / ADR 0002）

#### Scenario: 键盘与命令卡点击等价（R13.1 / R13.6）

- **WHEN** 对同一选中集合分别「点击命令卡升级格位」与「按该格绑定的经典 `U` 键」，以及「点击商店命令卡购买格」与「按拾取 / 购买键」（R13.5）
- **THEN** 两者经同一 `apply` 产出逐字段相同的 `ClientCommand`、不携带命令来源标记；`compute_state_hash()` 与 `capture_snapshot()` 字节不因输入来源不同而变化（ADR 0002 / R13.1 / R13.6 / R9.3）

#### Scenario: A 与 S 的语义边界（R13.2）

- **WHEN** 按 `A` 指定敌方目标、按 `S` 停止
- **THEN** `A` 只生成既有 `Attack { target }`、`S` 只生成既有 `Stop`；`S` MUST NOT 合并 Hold 语义、`A` MUST NOT 化为 attack-move 点地面途中交战（该语义 `[待核]`、由后续 change 承接，R13.2）；清野时 `A` 指定野怪目标经既有 `Attack` 命令面、不绕过 R1.4 可移动性过滤（R8.1 / R1.4）；含地面物品 / 商店（中立建筑）的选中集合 MUST NOT 生成 `Move`（R1.1 / R1.4 / R9.1）

### Requirement: 两级 chords 与子菜单栈为表现层局部状态

选中可建造 / 生产实体 SHALL 支持两级 chords（`B` 开建造子菜单、再按第二键选建筑进入放置态后左键定点；生产建筑按训练键训练单位）。子菜单栈 / 放置态 / 键→action 表 MUST 是表现层局部只读状态，换卡时清空重建，MUST NOT 进权威状态 / 状态哈希 / 快照（`R13.3` / `R13.6` / ADR 0002）。第二键列表 SHALL 由定义层数据驱动、MUST NOT 用建筑名字符串白名单（R1.2）。

#### Scenario: B→A 建造祭坛与兵营 F 训练步兵（R13.3）

- **WHEN** 选中可建造农民依次按 `B` 与第二键（建造祭坛的合成键位），以及选中兵营按训练键（训练步兵的合成键位）
- **THEN** 命令卡切到建筑格后由定义表第二键产出既有 `GameplayCommandKind::Train { is_building: true }`（祭坛）与 `Train { is_building: false }`（步兵）；第二键来自定义表记录而非建筑名白名单（R1.2）；放置态是表现层局部状态

#### Scenario: Esc 取消子菜单 / 放置态不生成命令（R13.3）

- **WHEN** 处于建造子菜单或放置态时按 `Esc`
- **THEN** 子菜单栈清空、命令卡回主卡，不生成任何命令，`compute_state_hash()` 与 `capture_snapshot()` 字节不变（R13.6 / ADR 0002）

#### Scenario: 子菜单栈只读派生（R13.3 / R13.6）

- **WHEN** 反复进入 / 退出建造与训练子菜单
- **THEN** 键→action 表每次随当前卡重建、子菜单栈只存在于表现层，逐帧状态哈希与快照字节与无子菜单操作一致，`SNAPSHOT_VERSION` 仍 3（ADR 0002）

### Requirement: 同一字母的含义由当前卡与选中集合决定

同一字母在不同上下文（如 `G` 对农民 / 攻城单位 / 商店，`B` 对农民 / 生产者）SHALL 由**当前选中集合 + 当前命令卡状态**决定，MUST NOT 用全局静态键位映射（`R13.2` / `R13.6`）。当前卡重建时键→action 表 SHALL 同步重建（R13.3）。

#### Scenario: 同一字母随卡切换含义（R13.2）

- **WHEN** 分别在农民主卡、建造子卡、商店卡下按下同一字母（合成键位配置）
- **THEN** 该字母按当前卡重建的键→action 表翻译为不同既有动作，点击该格与按键产出同一命令；切卡后旧卡的键绑定不再生效（R13.3）

### Requirement: 编队 / 子组 / Shift 队列为表现层只读状态

输入层 SHALL 支持 `Ctrl`+数字编组、数字按组选择、`Tab` 混编同类型子组切换与 `Shift`+命令排队；编队 / 选中集合 / 子组游标 / 队列 MUST 全部为表现层只读状态，MUST NOT 进权威状态 / 状态哈希 / 快照（`R13.4` / ADR 0002）。`Shift` 队列命令 SHALL 逐条经既有 `CommandKind::Move { append: true }` 命令面入队，按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序，MUST NOT 旁路写入或改变排序键（R13.4 / ADR 0002）。

#### Scenario: 编组与 Tab 子组（R13.4）

- **WHEN** 玩家 `Ctrl`+数字编组、数字按组选择、在混编选中集合按 `Tab` 切子组
- **THEN** 恢复 / 切换表现层选中集合，权威状态哈希与快照字节不变；子组集合允许含建筑但命令分发仍按 `R1.4` 过滤（R1.4）

#### Scenario: Shift 队列经既有 append 命令面（R13.4）

- **WHEN** 玩家 `Shift`+连续给出多个移动落点
- **THEN** 逐条生成既有 `Move { append: true }` 命令、当前命令完成后依次执行；命令按稳定排序键入队、无旁路写入，golden hash 口径不变（R13.4 / ADR 0002）

### Requirement: 键盘 M / A 路径复用 R1.4 分层可移动性过滤

键盘 `M` / `A` 生成 `Move` / `Attack` 命令时 SHALL 与 `R1.3` 右键路径走同一输入翻译与命令生成处，MUST 由 `input.rs::effective_movability` 分层判据过滤选中集合：frame-0 装配实体用装配期 `UnitDef.speed_raw` 派生的只读映射（权威），运行时动态实体用只读 `EntityView.speed == 0` 判不可移动、`> 0` 判可移动，两条来源 MUST NOT 互相替代。金矿 / 树木 / 主城 / 建筑等不可移动实体 MUST NOT 生成 `Move`、MUST NOT 改变位置；落点按稳定 `EntityId` 顺序、过滤后集合与「只含可移动单位」逐条相同（`R1.4` / `R13.6` / ADR 0002）。MUST NOT 扩展视图、用运行时 `speed` 替代装配映射、或回退建筑类型白名单。

#### Scenario: 混合选中集合键盘 M 只为可移动单位生成 Move（R1.4 / R13.6）

- **WHEN** 框选集合同时含农民、主城与金矿，按 `M` 并指定地面落点
- **THEN** 只为农民生成 `Move`；主城（建筑）与金矿（资源点）MUST NOT 出现在 `Move` 生成集合中、位置不变；落点与「只选中农民」的等效脚本逐条相同、按稳定 `EntityId` 顺序，逐帧状态哈希与快照字节一致（R1.4）

#### Scenario: 运行时动态建筑键盘 M 不响应 Move（R1.4 / R13.6）

- **WHEN** 运行时 `Train` / `Build` 产出建筑（`EntityView.speed == 0`、不在装配期映射）与农民一起框选，按 `M` 指定地面落点
- **THEN** 该运行时建筑 MUST NOT 出现在 `Move` 生成集合中、位置不变；只有农民与产出的可移动单位（`speed > 0`）生成 `Move`（R13.6）

#### Scenario: 全为不可移动实体不生成 Move（R1.4 / R13.6）

- **WHEN** 选中集合只含建筑 / 资源点并按下 `M`
- **THEN** 不生成任何 `Move` 命令，权威状态与状态哈希不变，且有明确的「无可执行目标」反馈位（表现层只读、不进快照）

### Requirement: UI 文案走 i18n 且不进日志 / 哈希 / 快照

命令卡 / 键位提示 / 子菜单标签 SHALL 走 i18n 层，MUST NOT 进入 `log` 记录、权威状态、状态哈希或由 `SNAPSHOT_VERSION`（当前 3）定义的快照；文案切换 MUST NOT 改变逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节（`R13.6` / `CODEBUDDY.md` §3 / ADR 0001 / ADR 0002）。具体键位字母 `[待核]`、以本机导出 SLK 命令卡热键字段或原版客户端核对、不冻结进权威定义、不入库。

#### Scenario: 文案刷新不改哈希（R13.6 / CODEBUDDY.md §3）

- **WHEN** 命令卡随选中类型或子菜单切换刷新中文 / ASCII 文案
- **THEN** 文案不写入任何 `log` 记录，`compute_state_hash()` 与 `capture_snapshot()` 字节与无文案刷新实例一致（ADR 0002）

### Requirement: 确定性契约零冲击与内核零 diff

本 requirement 标题沿用 `command-hotkeys` P6 历史契约名、字面作归档合并身份键（不代表行为断言，详见本 requirement 下 `>` 身份键说明）。本 capability 的键位 / 命令卡 / 子菜单 / 编队 / 选中集合 / 队列历史行为 SHALL 只经 `w3-core` 既有公开 API 与命令面实现、全部为表现层只读派生、MUST NOT 进权威状态 / 状态哈希 / 快照（R13.6 / ADR 0002 §5）。但 P8.5b 主城升级 / P8.5c 野怪营地 change 按用户拍板方向 A **MUST 按 ADR 0002 全流程改 `w3-core`**：新增 tier / 野怪 / 掉落顶层权威状态同步进 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照与 `first_difference()`，版本号按 Q1 推荐 bump 4→5→6（连同 `SIM_VERSION`、快照头部、单测硬断言、golden hash 基线、ADR 0002 复核记录同步更新；旧版本快照 / 回放按 `UnsupportedVersion` / `Reject` 明确拒绝）；`GameplayCommandKind` 按 Q2 / Q5 推荐新增独立 `UpgradeTownHall` / `SeedCreepCamp` 变体 + 事件变体；determinism 26 项全绿 +「改坏验红」、golden hash 基线按新实现如实更新、不沿用旧值。本 change P8.5d 物品 / 商店 / 回城卷轴按推荐方向 A（待规格门 Q1 拍板）继续按 ADR 0002 全流程改 `w3-core`：新增六格背包 / 实例 owner 与 slot / 充能冷却 / 拾取购买使用丢弃售卖事实 / 商店库存与刷新 / 回城传送（施法帧 / 目标 / 中断）/ 确定性随机码消费序列等权威状态（R6.2 / R7.5 / R9.3）同步进 FNV-1a 状态哈希、快照与 `first_difference()`、`SNAPSHOT_VERSION` / `SIM_VERSION` 按 Q4 推荐 bump 6→7（连同 `SIM_VERSION`、快照头部、单测硬断言、golden hash 基线、ADR 0002 复核记录同步更新；旧 v6 快照 / 回放按 `UnsupportedVersion` / `SimVersionMismatch` 明确拒绝）；按 Q5 推荐（条件项、待规格门拍板）新增拾取 / 购买 / 使用 / 售卖 / 回城命令与事件变体（proto tag 37 起 / `PROTOCOL_VERSION` 6→7 / `Reject` 旧版本）；determinism 26 项全绿 +「改坏验红」、golden hash 基线按新实现如实更新、不沿用 P8.5c v6 值；`git diff -- crates/w3-core/` 非空属预期；MUST NOT 沿用「`crates/w3-core/` MUST 零改动 / `SNAPSHOT_VERSION` MUST 仍为 3、4、5 或 6 / golden hash MUST 逐字节不变 / MUST NOT 新增权威状态字段 / 变体集合不变」旧断言（R7.5 / R9.3 / R12.4 / ADR 0002 §6-8 / `CODEBUDDY.md §5` / `decision-memo.md` R8）。本 capability 的表现层只读派生正向语义不变：HUD 升级进度 / 命令卡状态 / 野怪血条 / 掉落标记 / 六格背包 / 商店命令卡 / 回城进度不进哈希 / 快照（R13.5 / R10.5）。

> 身份键说明（随归档并入主 spec）：历史 `### Requirement:` / `#### Scenario:` 标题作 OpenSpec 归档合并身份键、字面不代表本 change 的行为断言；行为口径一律以各 Scenario 的 THEN 为准（参照主 `openspec/specs/gameplay-systems/spec.md:10` 与本 change `design.md` Context 末「MODIFIED delta 的身份键说明」）。历史标题「内核零 diff」「golden hash 不变」字面保留，其口径已在 THEN 内按用户 2026-11-20 / 11-21 拍板修订、并按本 change 推荐方向 A 续写。

#### Scenario: 内核零 diff（ADR 0002 / R13.6）

- **WHEN** 校验本 capability 的全部改动，以及 P8.5b 主城升级 / P8.5c 野怪营地 / P8.5d 物品 / 商店 / 回城卷轴 change 对 `crates/w3-core/` 的全部改动
- **THEN** 键位 / 命令卡 / 子菜单 / 编队 / 选中集合 / 队列仍全为表现层只读派生、不进权威状态 / 哈希 / 快照（R13.6 / ADR 0002 §5）；但 P8.5b / P8.5c / P8.5d 按用户拍板与推荐方向改 `w3-core` 的 `git diff -- crates/w3-core/` **非空属预期**，新增 tier / 野怪 / 地面物品 / 消费序列与 P8.5d 六格背包 / 实例 owner 与 slot / 商店库存 / 回城传送 / 消费序列等权威状态 MUST 同步进状态哈希 / 快照 / `first_difference()`，`cargo test -p w3-core --test determinism`（26 项）全绿、含「改坏验红」退化（Q9），MUST NOT 沿用「`git diff -- crates/w3-core/` 为空 / 既有权威状态字段集合不变 / 仍为 3、4、5 或 6 / 逐字节不变」旧断言（R7.5 / R9.3 / R12.4 / ADR 0002 / `CODEBUDDY.md §5`）

#### Scenario: 状态哈希 / 快照 / golden hash 不变（ADR 0002 / R13.6）

- **WHEN** 在一局中连续切换命令卡 / 子菜单 / 编队 / `Shift` 队列并下达经典键命令与 P8.5d 拾取 / 购买 / 使用 / 回城键后重跑 determinism，并与 P8.5d 新实现基线比对
- **THEN** 表现层操作本身不改变逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节、命令 / 事件排序键 `ExecuteFrame → PlayerId → Sequence → Arrival` 不变、HUD 升级格位 / 野怪血条 / 掉落标记 / 六格背包 / 商店命令卡 / 回城进度只读派生不进哈希 / 快照（R13.6 / R13.5 / ADR 0002 §5）；但 P8.5d 新增物品 / 商店 / 回城权威状态后 golden hash 基线 MUST 按新实现如实更新、不沿用 P8.5c v6 值、不声称逐字节不变，`SNAPSHOT_VERSION` 按 Q4 推荐 bump 6→7（连同 `SIM_VERSION`、快照头部、单测硬断言、ADR 0002 复核记录同步更新；旧 v6 快照 / 回放按 `UnsupportedVersion` / `SimVersionMismatch` 明确拒绝），状态哈希字段集合与快照头部布局按 ADR 0002 §6-8 纳入新字段，MUST NOT 沿用「golden hash 逐字节不变 / `SNAPSHOT_VERSION` 仍 3、4、5 或 6 / 字段集合不变」旧断言（R7.5 / R9.3 / R12.4 / ADR 0002 §6-8 / `CODEBUDDY.md §5`）

### Requirement: 联机命令帧与回放逐帧哈希一致

键盘产生的命令 SHALL 与鼠标命令同样经 lockstep 命令帧同步、只传输入命令不传状态；回放 MUST 能逐帧重放同一命令序列且哈希与原局一致（`R12.2` / `R12.4` / `R13.6` / ADR 0005）。键位 / 命令卡 / 子菜单 / 编队状态 MUST NOT 进入命令帧或快照。

#### Scenario: 键盘命令回放一致（R12.2 / R12.4 / R13.6）

- **WHEN** 联机对战录一局含经典键盘命令与两级 chords 命令，之后加载回放
- **THEN** 回放逐帧 `compute_state_hash()` 与原局一致，命令帧只含输入命令、不含任何表现层键位 / 子菜单 / 编队字段（ADR 0005）

### Requirement: 反向验证（改坏验红）

涉及键盘 `M` / `A` 可移动性过滤、子菜单 / 键位映射的新增 / 修改玩法回归 MUST 证明测试在**缺陷态**失败、修复态通过——仅「全绿」不构成验证。证据形态为测试内反例元断言或 A-B 对照（`CODEBUDDY.md` §5 / `openspec/config.yaml` `rules.tasks` 第三条 / `R13.6`）。

#### Scenario: 键盘路径过滤退化令混合集合断言失败（R1.4 / R13.6 / CODEBUDDY.md §5）

- **WHEN** 以「不过滤 / 把建筑当可移动」的退化键盘路径替换正式实现，对含建筑 / 金矿 / 主城的混合选中集合按 `M`
- **THEN** 「不可移动实体 MUST NOT 出现在 `Move` 生成集合」断言在缺陷态失败、正式实现下通过；元断言证明退化实现等价该缺陷（C5）

#### Scenario: 子菜单 / 键位映射退化令 chords 断言失败（R13.3 / CODEBUDDY.md §5）

- **WHEN** 把子菜单栈 / 键→action 表退化为全局静态映射或不清栈
- **THEN** `B`→`A` 两级 chords 与「同一字母随卡切换」断言在缺陷态失败、正式实现下通过（C5）

### Requirement: 新增命令变体由后续 change 承接（R13.6 范围限定）

`P` 巡逻 / `H` 保持位置 / `A` 点地面 attack-move 属**新增命令变体**（`command.rs::CommandKind` 无对应变体），本 capability MUST NOT 实现、MUST NOT 借「只读视图投影 / 实现层约束放松」旁路 ADR 0002 门禁，SHALL 登记为由后续独立 change 承接（新增权威状态 / 命令面须同步状态哈希、快照与 `first_difference()`、跑 determinism，`SNAPSHOT_VERSION` 处置另拍板）（`R13.2` / `R13.6`）。`A` 本 capability 只归既有 `Attack` 指定目标入口（attack-move `[待核]`），`S`=Stop 与 `H`=Hold MUST NOT 合并。

#### Scenario: 承接边界登记（R13.6）

- **WHEN** 校验本 capability 的命令面与 Scenario 集合
- **THEN** 不含 `P` / `H` / attack-move 对应新命令变体、S 与 H 不合并；这些登记在 `design.md` 的承接边界与 `decision-memo.md` 待确认项，由后续 change 按 ADR 0002 流程承接（C4）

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

### Requirement: 命令卡 12 格在 FNV 空间装配下由对局定义派生

系统 SHALL 在 FNV 空间装配的对局中，仍按「命令卡 12 格由定义层数据派生并随选中类型切换」的既有契约派生格位；格位目标 `DefId` MUST 落在当前对局 `FrozenDefinitions` 的 FNV 键集合内，MUST NOT 使用 `melee::defs::*` 合成整数段常量、`decision-memo.md` C11 的 B 组该类常量 MUST 清零（A 组白名单见 `design.md` D2 / `decision-memo.md` C11）。键位 → 命令、两级 chords 子菜单、编队 / 子组 / `Shift` 队列全部保持表现层只读派生、不进权威状态 / 哈希 / 快照（`WC3-MELEE-RULES.md` R13.1 / R13.6 / R1.4 / R10.5、ADR 0002 §5 / ADR 0005）。

#### Scenario: FNV 对局键盘命令落在定义空间

- **WHEN** FNV 空间对局中经键盘 `B` 子菜单下达训练 / 建造，或经 `M` / `A` 下达移动 / 攻击
- **THEN** 生成的玩法命令目标 `DefId` 全部可在当前对局 `FrozenDefinitions` 查到；命令与鼠标路径走同一输入翻译链，回放逐帧哈希一致（R13.1 / R13.6 / R12.4 / ADR 0005）

#### Scenario: 键盘路径复用 R1.4 分层过滤

- **WHEN** FNV 对局中框选含金矿 / 树木 / 主城后按 `M` 或 `A`
- **THEN** 金矿 / 树木 / 主城 / 建筑等不可移动实体 MUST NOT 生成 `Move`、MUST NOT 改变位置，落点按稳定 `EntityId` 顺序分配（R1.4 / R13.6）

#### Scenario: 反向验证

- **WHEN** 把 FNV 命令卡派生改回合成整数段常量或绕过 R1.4 过滤（缺陷态）
- **THEN** 「目标命中对局定义」与「建筑不响应 Move」的反例断言 MUST 失败、修复态通过（改坏验红，`CODEBUDDY.md §5` 形态① / R13.6）

### Requirement: 物理键 B/T 与 HUD 兼容动作归一到命令卡 Hotkey 键表

系统 SHALL 把 `KeyB` / `KeyT` 物理键与 HUD 兼容 `CommandAction::Build` / `Train` 动作一律归一为 `InputAction::Hotkey('b')` / `Hotkey('t')`，经当前卡「键 → action」表翻译；生产可玩链路 MUST NOT 再直接产生 `InputAction::Build` / `Train`。A 组夹具变体可保留但 MUST NOT 被可玩入口产生（R13.2 / R13.3 / R13.6 / R1.4）。

#### Scenario: 物理键与点击走同一翻译链（R13.2 / R13.6）

- **WHEN** FNV 单路径可玩入口下按下 `KeyB` / `KeyT`，或触发 HUD 兼容 `CommandAction::Build` / `Train`
- **THEN** 宿主产出的动作均为 `InputAction::Hotkey('b')` / `Hotkey('t')`，经 `InputState::apply` 的 `Hotkey` 分支查 `key_actions` → `apply_card_command` → `CardCommand`，与 12 格命令卡点击路径**完全相同**；`app.rs` 的四个映射点（物理键 `KeyT`/`KeyB` 与 HUD 兼容回退 `Train`/`Build`）断言不再命中 `InputAction::Train` / `Build`

#### Scenario: 未绑定字母显式不生成命令（R13.2 / R13.3）

- **WHEN** 当前卡键表无 `b` / `t` 绑定（如 `Main` 卡）时按下 `KeyB` / `KeyT`
- **THEN** `Hotkey` 分支返回空命令、不静默降级、不产任何 `Train`；`Worker` 卡的 `b` 为 `OpenBuildMenu`、`Producer` 卡的 `t` 为 `OpenTrainMenu`，子卡第二键才产 `CardCommand::TrainUnit`，符合两级 chords（R13.3）

#### Scenario: A 组夹具零退化（CODEBUDDY.md §5 / R13.6 / R13.2）

- **WHEN** `tests/interaction.rs` 与 `tests/melee_loop.rs` 直接调用 `apply_input(InputAction::Train)` / `InputAction::Build`
- **THEN** `InputAction` 枚举变体与 `input.rs` 两个分支保持既有产出、回归全绿；该入口仅作 A 组夹具，不构成第二条可玩路径

### Requirement: FNV 装配下 B/T 链路目标命中当前对局定义

系统 SHALL 保证归一后的 `b` / `t` 路径产出的训练 / 建造目标 `DefId` 全部落在当前对局注入的 `FrozenDefinitions` 键集合内，MUST NOT 使用合成整数段常量（R13.1 / R13.3 / R1.4 / ADR 0002）。

#### Scenario: 12 格目标命中注入定义（R13.1 / R13.3）

- **WHEN** `CommandCatalog::from_definitions(&defs)` 注入后经 `Hotkey('b')` 打开建造子卡、`Hotkey('t')` 打开训练子卡并选第二键
- **THEN** 每条 `CardCommand::TrainUnit { unit_def, .. }` 的 `unit_def` 均属于 `defs.units()`；`trained_def_ids()` 非空且为 `defs.units()` 键子集；建造项 `is_building: true` 进放置态、定点后才产 `GameplayCommandKind::Train`

#### Scenario: 反向验证（改坏验红，CODEBUDDY.md §5 形态① / R13.1 / R13.3）

- **WHEN** 测试内构造缺陷态把物理键映射回退为直连 `InputAction::Build`（产 `unit_def: 4` 合成段常量），经真实 `InputState::apply` 路径注入同一判据
- **THEN** 判据「目标命中当前对局定义」在缺陷态必失败、正式归一态必通过；元断言证明缺陷态目标确为外来合成段键、判据非恒真

#### Scenario: 内核零改动与确定性契约（R10.5 / R12.4 / ADR 0002）

- **WHEN** 归一链路产出命令并经既有 `submit_gameplay_command` 入队、推进若干帧
- **THEN** `w3-core` 零 diff；三版本号 17 与 golden hash `0xdefcd1bb1abd39b1` 不变；不新增权威状态 / 命令面 / proto tag，故**无**需进入状态哈希或 `SNAPSHOT_VERSION`（当前 17）定义的快照的新字段；纯表现层输入映射 MUST NOT 进哈希 / 快照 / `first_difference()`；命令排序键不变（R12.4 / ADR 0005）

### Requirement: B/T 归一不触碰 R1.4 分层可移动性过滤

系统 SHALL 保持 `b` / `t` 归一链路只产训练 / 建造 / 子菜单命令，MUST NOT 生成 `Move`；键盘 `M` / `A` 及框选含建筑时的 R1.4 分层过滤 MUST NOT 因本 change 退化（R1.4 / R13.6）。

#### Scenario: 建筑 / 资源点不响应 Move（R1.4 / R13.6）

- **WHEN** 选中集合含金矿 / 树木 / 主城 / 建筑并触发 `b` / `t` 归一链路或键盘 `M` / `A`
- **THEN** `b` / `t` 链路产出的命令面不含 `Move`；`M` / `A` 仍经 `derive_movability` / `effective_movability` / `filter_movable` 只为可移动单位生成 `Move`，建筑 MUST NOT 出现在 `Move` 目标中；既有 `command_card_fnv_tests.rs` 反向验证回归全绿
