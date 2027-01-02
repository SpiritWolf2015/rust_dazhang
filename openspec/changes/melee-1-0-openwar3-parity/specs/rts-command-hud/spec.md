# Spec Delta

## ADDED Requirements

### Requirement: 顶栏资源与人口只读显示（R3.1 / R3.4）

系统 SHALL 从只读快照的玩家经济字段派生顶栏黄金、木材与 `已用人口/人口上限` 显示，不得用缺省 0 掩盖缺失初始化；该显示为表现层只读派生，不进权威状态与哈希（ADR 0002）。

#### Scenario: 开局与采集后顶栏同步
- **WHEN** 开局帧零完成以及农民送回金 / 木后生成只读快照
- **THEN** 顶栏金、木与人口数值与快照对应玩家经济字段逐项相等；验证：`crates/w3-client` 顶栏派生单测逐项断言 `HudModel` 的 `gold` / `lumber` / `supply_used` / `supply_cap` 等于快照值（R3.1 / R3.4）

### Requirement: 物品与商店交互入口（R7 / R9 / R13.2）

系统 SHALL 为英雄背包、地面掉落、商店与中立建筑提供只读投影与对应热键 / 命令卡交互入口，所有写入仍经权威命令面落地，表现层不反写模拟状态（ADR 0002）。

#### Scenario: 英雄拾取物品
- **WHEN** 玩家选中英雄并对地面物品发出拾取命令
- **THEN** 英雄背包对应槽位在下一次只读快照中显示该物品，且权威状态哈希随之变化；验证：`crates/w3-client` 物品拾取回归测试断言背包槽实例与前后状态哈希差异（R7 / ADR 0002）

## MODIFIED Requirements

### Requirement: 经典键位与命令卡 12 格 / 两级 chords

HUD SHALL 显示 4 列 × 3 行 = 12 格命令卡，随选中集合类型切换，由本机合法导出真值（`Trains` / `Builds` / `Buttonpos` / 热键）派生的表现层只读定义表按 `slot = y * 4 + x` 落格（键位与命令解耦、MUST NOT 用建筑名字符串白名单，`R13.1` / `R13.3` / `R1.2`）。经典键 `M` / `A` / `S` / `G` / `B` / `T` / `Esc` 与命令卡点击 SHALL 汇入同一输入翻译链生成既有命令（`R13.2` / `R13.6`）。两级 chords 与子菜单栈 / 放置态 SHALL 支持、为表现层局部只读状态，`Esc` 取消而不生成命令（`R13.3`）。以上只读派生 MUST NOT 进权威状态 / 哈希 / `SNAPSHOT_VERSION`（当前 33）快照（ADR 0002）。

#### Scenario: 命令卡 12 格随选中类型切换（R13.1）

- **WHEN** 玩家由选中农民改选生产建筑（兵营 / 主城）
- **THEN** 命令卡由导出真值定义表重建为 12 格、内容随选中类型变化，格位按 `slot = y * 4 + x` 落格、键位与命令解耦；`compute_state_hash()` 与 `capture_snapshot()` 字节不变（ADR 0002）

#### Scenario: 点击命令卡与按经典键等效（R13.1 / R13.2 / R13.6）

- **WHEN** 对同一选中集合分别点击命令卡某格与按该格绑定的经典键
- **THEN** 二者经同一输入翻译链产出逐字段相同的既有 `ClientCommand`、不携带命令来源标记，命令卡刷新不改逐帧状态哈希（ADR 0002 / ADR 0005）

#### Scenario: 两级 chords 与子菜单只读态（R13.3）

- **WHEN** 选中可建造农民按 `B` 打开建造子菜单、再按第二键选建筑进入放置态（合成键位配置，具体字母 `[待核]`）
- **THEN** 命令卡切为建筑格、由定义表第二键产出既有建造 / 训练命令；子菜单栈 / 放置态为表现层局部状态，换卡清空重建，不进权威状态 / 哈希 / 快照（ADR 0002）

#### Scenario: Esc 取消子菜单不生成命令（R13.3 / R13.6）

- **WHEN** 处于建造子菜单或放置态按 `Esc`
- **THEN** 子菜单栈清空、命令卡回主卡，不生成任何命令，逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节不变、`SNAPSHOT_VERSION` 仍 33（ADR 0002）

#### Scenario: 具体键位不进权威定义（R13.1 / ADR 0001）

- **WHEN** 校验经典键位字母（尤其英雄技能、各族建造 / 训练第二键）与 grid / `CustomKeys` 支持程度
- **THEN** 一律标注 `[待核 / 待用户拍板]`、以本机导出 SLK 命令卡热键字段或原版客户端核对，不冻结进 `FrozenDefinitions`、不入库、不进状态哈希 / 快照（ADR 0001 / ADR 0004）

### Requirement: 小地图归一化轴与权威坐标对齐（S3 / R10.1 / R10.5 / R13.6 / ADR 0004）

小地图底图、单位点 / 金矿 / `sloc` 图标、相机视口框与迷雾叠加 SHALL 共用同一归一化轴与同一 WC3 水平 X/Y 坐标系（UV 北朝上、`centerOffset` 由 `origin` 承担、`v=1.0-v` 至多一次翻转），并 SHALL 与 `lan-playable-window` 的「CPU 回归锁定轴向口径」判据逐项对齐。迷雾 / 视野网格为 `w3-core` 权威态，MUST 进 FNV-1a 状态哈希 / 快照 / `first_difference()`，表现层只读消费、MUST NOT 反写权威状态（`WC3-MELEE-RULES.md` R10.5 / ADR 0002）。四层轴向口径属 `[待核]`：是否 y 翻转 / `centerOffset` 符号 / 留边锚冲突须沿用 `lan-playable-window` / `wc3-viewport-parity` 既有轴向核对口径并由人拍板，MUST NOT 由实现方臆造。

#### Scenario: 归一化轴一致与迷雾叠加只读（R10.1 / R10.5 / ADR 0004）

- **WHEN** 同时存在 VISIBLE / FOGGED / MASKED 格内的己方 / 敌方单位、野怪、中立商店并刷新小地图底图、图标、视口框与 `draw_fog_overlay` 黑色 alpha
- **THEN** 底图像素、单位点 / 图标、视口框与迷雾遮罩在同一归一化轴下逐项对齐（Y 翻转至多一次），只有 VISIBLE 格敌方单位点进入 `MinimapModel.points`（R10.1 / `rts-command-hud/spec.md`「小地图」）；迷雾遮罩由权威迷雾网格只读派生、不反写 `RtsMatch`，权威哈希与快照含迷雾字段（R10.5 / ADR 0002 §5）

#### Scenario: 轴向口径改坏验红（R13.6 / CODEBUDDY.md §5 形态①）

- **WHEN** 在 CPU 回归缺陷态把小地图归一化轴单独翻 Y、把图标 / 视口框改用另一套缩放，或把迷雾字段从状态哈希 / 快照中移除
- **THEN** 轴向对齐判据 / 隔离回归断言在缺陷态返回失败、恢复正式态后通过，元断言防恒真；`cargo test -p w3-core --test determinism` 全绿（R13.6 / ADR 0002）

### Requirement: 命令卡按本地族查表分派训练 / 建造目标

HUD 的 Producer / Build / Train 命令卡 SHALL 把 `TrainUnit { unit_def, .. }` 的目标改为**按本地族查表**分派：本地人族卡产 `1xx` 段、本地兽族卡产 `2xx` 段目标（R2 / R4 / R13.1 / R13.3）。分派 MUST 由本机合法导出真值派生的表现层只读 `DefId` 定义表驱动（替换编译期 `1xx–4xx` 常量表），MUST NOT 散落 `if race` / 在 Present 层判玩法规则 / 用建筑名或 id 前缀推断（R1.2）；未知族 / 缺表项 SHALL 明确默认回落且可诊断（C8 / C9）。`CommandCatalog` 只读派生、MUST NOT 进权威状态 / 哈希 / `SNAPSHOT_VERSION`（当前 33）快照（ADR 0002）。

#### Scenario: 兽族建筑点训练产兽族目标（R2 / R4 / R13.3）

- **WHEN** 以本地兽族装配并选中兽族兵营 / 大厅点击训练格
- **THEN** 生成的 `TrainUnit { unit_def, .. }` 落在 `2xx` 段（如 `ORC_SOLDIER` / `ORC_RANGED` / `ORC_SIEGE` / `ORC_HERO` 对应新类别），MUST NOT 出现 `HUMAN_*` 目标；本地人族装配时仍产 `1xx` 段、既有行为逐字节不变（C8 / R2）

#### Scenario: 查表分派不散落 if race、不白名单（R1.2 / R13.1）

- **WHEN** 审阅 Producer / Build / Train 卡构造路径（现状 `crates/w3-client/src/melee/command_card.rs:235-360` 全写死 `HUMAN_*`）
- **THEN** 目标 `DefId` 来自按本地族只读查表；无散落 `if race` 分支、无「建筑名字符串 / `H`/`O` id 前缀」白名单、不在 Present 层判玩法规则；12 格按 `slot = y * 4 + x` 落格且键位与命令解耦的既有契约不改写（godot `BUILD_SYSTEM.md:298/:348-349` / C5 / C8）

#### Scenario: 未知族 / 缺表项明确默认回落（C8 / C9）

- **WHEN** 构造未知族或查表键缺失的命令卡
- **THEN** 回落到明确默认（如人族段）并以英文结构化 `key=value` 日志可诊断，不静默产出错误族目标、不写死中文名 / 图标表（godot `command_card.gd:85-99/:441-445/:863-893` / `CODEBUDDY.md §3`）

#### Scenario: 命令卡按族刷新不改哈希与快照（ADR 0002 / R13.6）

- **WHEN** 切换本地族、连续刷新命令卡 / 选中集合并推进若干整数逻辑帧
- **THEN** `compute_state_hash()` 与 `capture_snapshot()` 字节与无 HUD 实例一致、`SNAPSHOT_VERSION` 仍 33、`git diff -- crates/w3-core/` 为空；`CommandCatalog` / `def_kinds` 只读派生不反写权威状态（主 `rts-command-hud/spec.md:87` / C1 / C3）

#### Scenario: 具体键位 / 图标语义仍 `[待核]`（R13.1 / ADR 0001 / §14）

- **WHEN** 校验命令卡各族建造 / 训练第二键与图标语义
- **THEN** 一律标注 `[待核 / 待用户拍板]`、以本机导出真值定义表表达，不冻结进 `FrozenDefinitions`、不入库、不冒充经典原版；`def_kinds` 表按导出真值登记但仍只读，真值核对口径见本 change `decision-memo.md`「待确认项」（R13.1 / ADR 0001 / 0004 / §14）

#### Scenario: 本 Requirement 只追加、不是重做 R13 命令卡（C5 / C8）

- **WHEN** 核对本 delta 与主 `openspec/specs/rts-command-hud/spec.md` 既有 requirement 正文
- **THEN** 既有 12 格定义表按 `slot = y * 4 + x` 落格、键位与命令解耦、两级 chords、子菜单栈、`Esc` 取消不生成命令、小地图点击只平移相机、生产队列可见等契约原样保留；本 delta 以 MODIFIED 同步替换编译期族表为真值派生，不改写主 W3 逻辑（主 `rts-command-hud/spec.md:12/:31/:45/:54-55/:73/:87/:99-126` / `design.md` D3）

#### Scenario: 反向验证退化回写死 HUMAN_* 即失败（CODEBUDDY.md §5 / C11）

- **WHEN** 把命令卡分派退化为继续写死 `HUMAN_*` 并以本地兽族装配注入
- **THEN** 「兽族建筑训练产兽族目标」断言在缺陷态失败、正式实现通过，两条证据可复现；退化实现 MUST 真经 `CommandCatalog` 构造路径注入、非旁路模拟，用「测试内反例元断言」或 A-B 对照，仅「全绿」不算完成；既有 12 格 / 键位解耦 / 回落基线测试不静默放宽（§14）

#### Scenario: 确定性门禁全绿（ADR 0002 / C1）

- **WHEN** 运行命令卡按族分派 CPU 回归、重跑 `cargo test -p w3-core --test determinism`（26 项）与 `crates/w3-render/tests/isolation.rs`
- **THEN** 全部通过，逐帧状态哈希 / 快照 / golden hash 与基线一致、`SNAPSHOT_VERSION` 仍 33、`git diff -- crates/w3-core/` 为空（ADR 0002 / C11）
