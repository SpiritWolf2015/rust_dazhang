# rts-command-hud Specification

## Purpose
定义可玩 RTS 的命令界面契约：命令卡、选择面板、小地图、可见的生产队列与编队/群体输入，让玩家能看懂并按得动一局 Melee，且所有呈现只读派生、不触碰权威状态。

> 相关 ADR：ADR 0001（UI 字体 / 图标非 MPQ 派生、不入库）；ADR 0002（HUD / 选中集合 / 小地图点击为表现层状态，不进哈希 / 快照，输入只经公开提交入口）；ADR 0004（屏幕坐标经冻结边界）；ADR 0005（本地呈现管线接缝不变）。

## Requirements

### Requirement: 命令卡与选择面板

HUD SHALL 显示当前选中单位或建筑的可执行命令卡（移动、攻击、停止、采集、训练、建造、取消）与主选择面板（类型、生命、归属、资源），且随选中集合变化刷新；全部数据 MUST 只读派生。

#### Scenario: 选中农民

- **WHEN** 玩家选中一个或多个农民
- **THEN** 命令卡显示采集与建造等可用动作，选择面板显示其类型与生命

#### Scenario: 选中生产者

- **WHEN** 玩家选中主城或兵营
- **THEN** 命令卡显示可训练的单位与建筑动作

#### Scenario: 空选中

- **WHEN** 选中集合为空
- **THEN** 不显示单位命令卡，且不生成任何权威命令

### Requirement: 生产队列可见

HUD SHALL 为每个选中的生产者显示生产队列条目、单位类型与剩余进度；队列条目完成或取消后 MUST 立即刷新，MUST NOT 出现「队列生效但画面不可见」的呈现。

#### Scenario: 训练中队列可见

- **WHEN** 对生产者下达训练命令
- **THEN** HUD 出现队列条目且剩余帧数随逻辑帧递减，进度可观察

#### Scenario: 完成与取消刷新

- **WHEN** 队列条目完成或被取消
- **THEN** 对应条目从 HUD 消失，完成后新实体在对局画面中出现

### Requirement: 小地图

HUD SHALL 呈现只读小地图，显示地形轮廓、己方/敌方单位、建筑、资源点位置与相机视口框；点击小地图 SHALL 只平移表现层相机，MUST NOT 生成权威命令。本 change P8.5e 承接 `fog-of-war` capability：`derive_minimap` MUST 在把单位点喂入 `MinimapModel.points` **之前**按三态迷雾网格完成可见性过滤，把「在场性」（`EntityView.alive`）与「可见性」（迷雾派生）分两层（R10.1 / R10.5，参考对照结论 R2），只有 VISIBLE 格的敌方单位点 SHALL 呈现、MASKED / FOGGED 格敌方单位点 MUST NOT 呈现；野怪 / 商店 / 地面物品的位置 MUST 从只读 `Snapshot.creep_camps` / `Snapshot.item_shop` 查表（P8.5c / P8.5d 交接，R8.1 / R9.1）。过滤全为表现层只读派生，MUST NOT 反写 `RtsMatch` / 进状态哈希 / 快照 / `first_difference()`（R10.5 / ADR 0002 §5）；三态网格 / 已探索层 / 当前可见为表现层本地状态，`SNAPSHOT_VERSION` 保持 7 不 bump、golden hash `0x940cb016f6630f1e` 不变、`w3-core` 零权威状态改动（R10.5 / ADR 0002 §6-8 / Q1 / Q4）。

> 身份键说明（随归档并入主 spec）：历史 `### Requirement:` / `#### Scenario:` 标题作 OpenSpec 归档合并身份键、字面不代表本 change 的行为断言；行为口径一律以各 Scenario 的 THEN 为准（参照主 `openspec/specs/gameplay-systems/spec.md:10` 与本 change `design.md` Context 末「MODIFIED delta 的身份键说明」）。本 delta 新增一条 `#### Scenario:`（喂入前可见性过滤），历史两条逐字保留。

#### Scenario: 小地图显示实体

- **WHEN** 一局进行中且存在多个实体
- **THEN** 小地图按队伍色标出实体位置并绘制当前相机视口框；P8.5e 起该显示 MUST 先经迷雾可见性过滤，MASKED / FOGGED 格敌方单位点不呈现、只有 VISIBLE 格敌方单位点进入 `MinimapModel.points`（R10.1 / R10.5 / `fog-of-war/spec.md`「小地图单位点可见性过滤」），己方单位按本地视角呈现、底图 / 视口框独立于迷雾遮罩，逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节不变（ADR 0002 §5）

#### Scenario: 点击小地图平移

- **WHEN** 玩家点击小地图某处
- **THEN** 相机平移到该处，逐帧状态哈希与快照字节不变；点击小地图 MUST NOT 生成 `Move` / 任何权威命令，迷雾过滤不改变该只读语义（R10.1 / R10.5 / ADR 0002 §5 / R1.1 / R1.4）

#### Scenario: 单位点喂入前按迷雾可见性过滤（R10.1 / R10.5 / P8.5c / P8.5d）

- **WHEN** 一局中同时存在 VISIBLE / FOGGED / MASKED 格内的己方、敌方单位、野怪、中立商店与掉落地面物品并刷新小地图
- **THEN** `derive_minimap` 在喂入 `MinimapModel.points` 前完成可见性过滤（R10.1 / R10.5 / `hud.rs:653-724,791-808`），野怪 / 商店 / 地面物品位置经只读 `Snapshot.creep_camps` / `Snapshot.item_shop` 查表（`creep.rs:34-38` 地面物品不在 `read_view()` 实体集合，R8.1 / R9.1 / P8.5c / P8.5d 交接）；「不做过滤、直接 `view.entities.iter().filter(alive)` 全量喂入」或「把迷雾网格塞进 `Snapshot`」的退化实现令隔离回归断言失败（Q9 形态① / R10.5 / ADR 0002 §5）

### Requirement: 编队与群体命令

输入层 SHALL 支持编队（编组与按组选择）与群体命令（多选后单次移动或攻击按稳定实体 ID 分配落点）；选中集合 MUST 保持为表现层状态，MUST NOT 生成权威命令或进入状态哈希。

#### Scenario: 编组选择

- **WHEN** 玩家把当前选中集合编组后再按组号选择
- **THEN** 恢复该组的表现层选中集合，权威状态哈希不变

#### Scenario: 群体移动

- **WHEN** 多选单位后对地面下达一次移动命令
- **THEN** 生成带稳定分组信息的 `Move` 命令，落点按稳定实体 ID 分配

### Requirement: UI 文案 i18n 与可见性

UI 文案 SHALL 走 i18n 层，MUST NOT 进入日志、权威状态或状态哈希；HUD 所有文字层 SHALL 以已启用的开源内置字体正常显示；MUST NOT 向仓库提交字体文件。中文上屏（CJK 字形）SHALL 留后续独立 change（涉及新增字体依赖与许可证人工拍板）。M8 收口按用户 2026-12-20 拍板就地订正：HUD 文字层 SHALL 优先以**玩家本机合法客户端导出字体**运行时加载的 CJK 字形显示中文 i18n 文案（路径由 gitignored 本机配置提供、MUST NOT 入库、许可证与 ADR 0001 复核由人工核对登记），缺字体时中性回落到 `default_fonts` 内置开源字体与 ASCII 文案并以英文结构化 `key=value` 日志明确报告；HUD 布局 SHALL 由 FDF 布局投影只读派生，仍 MUST NOT 反写模拟状态、仍 12 格命令卡与 R1.4 分层过滤不变（R13.1 / R13.6 / R1.4 / ADR 0002 §5）。本条订正按 `WC3-MELEE-RULES.md` §14 第 2 条注明日期（2026-12-20）与依据（用户拍板），不追溯改写归档件、不放宽「不向仓库提交字体文件 / 导出数据不入库」红线。

#### Scenario: 文字层可见

- **WHEN** 在有显示设备的桌面运行
- **THEN** 命令卡、选择面板、资源与队列文字均可读，无文字层整体缺失的降级

#### Scenario: 文案不进日志与哈希

- **WHEN** HUD 刷新中文或 ASCII 文案
- **THEN** 文案不写入任何 `log` 记录，`compute_state_hash()` 与快照字节不变

#### Scenario: M8 中文上屏与 FDF 布局只读派生

- **WHEN** 以本机导出字体与 FDF 布局装配 HUD，逐帧比较中文文案 / ASCII 文案 / 缺源中性回落三路径
- **THEN** 中文文案可读且无 CJK 缺字方框，三路径 `compute_state_hash()` / `capture_snapshot()` 字节一致、`first_difference()` 为 `None`，`git diff -- crates/w3-core/` 为空、三版本号仍 24（R13.6 / ADR 0002）

#### Scenario: M8 字体与布局缺失仍显式降级

- **WHEN** 字体 / FDF 布局源数据缺失或解码失败
- **THEN** 以英文结构化日志明确报告并降级到内置字体与既有程序化皮肤，12 格命令卡与 R1.4 过滤不变、金矿 / 树木 / 建筑 / 资源点 MUST NOT 响应 `Move`，模拟推进不变（R1.4 / `CODEBUDDY.md §3`）

### Requirement: HUD 只读派生与不改确定性

HUD 所有数据 SHALL 只从只读 `WorldView`、事实事件与只读 `Snapshot` 派生；MUST NOT 反写模拟状态；`w3-core` MUST 零改动、`SNAPSHOT_VERSION` MUST 仍为 3，`crates/w3-render/tests/isolation.rs` MUST 全绿。

#### Scenario: HUD 刷新不改哈希

- **WHEN** 选中、相机、命令卡或小地图随交互连续变化
- **THEN** 逐帧 `compute_state_hash()` 与捕获的快照字节与无 HUD 实例一致

#### Scenario: 内核零 diff

- **WHEN** 校验本 capability 的全部改动
- **THEN** `git diff -- crates/w3-core/` 为空，既有权威状态字段集合不变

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

### Requirement: 命令卡与 HUD 派生使用与对局一致的 DefId 空间

HUD 的命令卡 12 格、主选择面板、生产队列与 `entity_defs` 关联 SHALL 由**当前对局的 `FrozenDefinitions`** 按对局选定的 `DefId` 空间派生；FNV 空间装配的对局 MUST NOT 再用 `melee::defs::*` 合成整数段常量查表；`decision-memo.md` C11 的 B 组（`src/**` 非 `#[cfg(test)]` 生产代码 + `examples/melee.rs` / `render_probe.rs`）该类常量 MUST 清零，A 组白名单豁免见 `design.md` D2 / `decision-memo.md` C11，既有 `crates/w3-client/tests/**` 与 `src/**` 内联测试夹具派生结果不退化。全部为表现层只读派生，MUST NOT 进权威状态 / 状态哈希 / 快照（`WC3-MELEE-RULES.md` R13.1 / R10.5 / R1.4、ADR 0002 §5）。

#### Scenario: FNV 对局命令卡随选中类型切换

- **WHEN** FNV 空间对局中选中农民 / 生产者 / 战斗单位
- **THEN** 命令卡按该实体在对局 `FrozenDefinitions` 中的定义派生可用格位（采集 / 建造 / 训练 / 移动 / 攻击 / 停止 / 取消），空选中不显示单位命令卡且不生成权威命令（R13.1 / `rts-command-hud` 既有 Requirement）

#### Scenario: 空间混用被检出

- **WHEN** FNV 对局的 HUD 派生表里残留合成整数段 `DefId` 常量（缺陷态）
- **THEN** 「格位仍指向对局定义」的断言 MUST 失败、修复态通过（改坏验红，`CODEBUDDY.md §5` 形态① / R13.6）

#### Scenario: 可移动性过滤在 FNV 路径生效

- **WHEN** FNV 对局中框选含金矿 / 树木 / 主城等建筑并下达移动
- **THEN** HUD 命令层只为可移动单位生成 `Move`，建筑 / 资源点不响应、不改变位置（R1.4 / R13.6 / `unit-orders` spec）

### Requirement: 真实小地图底图与显式降级（S3 / R10.1 / R10.5 / R13.4 / R13.7 / ADR 0001）

HUD 小地图 SHALL 以本机合法导出地形 / 地表数据栅格化的**真实底图**作为首选底图，MUST NOT 把 `MINIMAP_PROCEDURAL_GRID=32` 的逐格 `rect_filled` 纯色程序化底当作真地图呈现。缺真图时 MUST 显式降级到程序化底并以英文结构化 `key=value` 记录 `reason=` / `fallback=procedural_backdrop`，MUST NOT 静默画黑块（ADR 0002 §5）。底图 MUST 为表现层只读派生、栅格化产物不入库（S3 / R10.1 / R10.5 / R13.4 / R13.7 / ADR 0001）。

#### Scenario: 真实底图替代模糊纯色格底（R10.1 / R13.7）

- **WHEN** 以真实导出 Echo Isles 地形高度场 / `groundTextures` / `mainGroundType="L"` 与 `TerrainArt/Terrain.yaml` 的 `minimap_color` 栅格化并在可玩窗口刷新小地图
- **THEN** 小地图呈现 256 画布、Nearest、写入 Y 翻转的真实底图（崖灰 / 地表色 / 水深浅 / 不可玩区暗化可分辨），不再由 32×32 逐格 `rect_filled` 生成模糊底；`git ls-files` 无 MPQ 派生 PNG / JSON / `minimap.json` 入库、`python tools/verify_all.py` 资产扫描通过（ADR 0001 / `UPSTREAM.md:92`）

#### Scenario: 缺真图时显式降级且不改确定性（R10.1 / R10.5 / R13.4）

- **WHEN** `minimap_image` 未配置且栅格化输入缺失，冒烟入口以 `minimap image unavailable: reason=export_has_no_war3mapMap_png fallback=procedural_backdrop` 降级，随后玩家点击小地图或 `Alt`+`G` 发信号
- **THEN** 日志为英文 `key=value`、程序化底不冒充真地图；点击小地图只平移表现层相机、MUST NOT 生成 `Move` / 任何权威命令，`Alt`+`G` 信号为表现层只读（R13.4 / R1.1 / R1.4）；逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节不变（R10.5 / ADR 0002 §5）

### Requirement: 小地图归一化轴与权威坐标对齐（S3 / R10.1 / R10.5 / R13.6 / ADR 0004）

小地图底图、单位点 / 金矿 / `sloc` 图标、相机视口框与迷雾叠加 SHALL 共用同一归一化轴与同一 WC3 水平 X/Y 坐标系（UV 北朝上、`centerOffset` 由 `origin` 承担、`v=1.0-v` 至多一次翻转），并 SHALL 与 `lan-playable-window` 的「CPU 回归锁定轴向口径」判据逐项对齐。迷雾 / 视野网格为 `w3-core` 权威态，MUST 进 FNV-1a 状态哈希 / 快照 / `first_difference()`，表现层只读消费、MUST NOT 反写权威状态（`WC3-MELEE-RULES.md` R10.5 / ADR 0002）。四层轴向口径属 `[待核]`：是否 y 翻转 / `centerOffset` 符号 / 留边锚冲突须沿用 `lan-playable-window` / `wc3-viewport-parity` 既有轴向核对口径并由人拍板，MUST NOT 由实现方臆造。

#### Scenario: 归一化轴一致与迷雾叠加只读（R10.1 / R10.5 / ADR 0004）

- **WHEN** 同时存在 VISIBLE / FOGGED / MASKED 格内的己方 / 敌方单位、野怪、中立商店并刷新小地图底图、图标、视口框与 `draw_fog_overlay` 黑色 alpha
- **THEN** 底图像素、单位点 / 图标、视口框与迷雾遮罩在同一归一化轴下逐项对齐（Y 翻转至多一次），只有 VISIBLE 格敌方单位点进入 `MinimapModel.points`（R10.1 / `rts-command-hud/spec.md`「小地图」）；迷雾遮罩由权威迷雾网格只读派生、不反写 `RtsMatch`，权威哈希与快照含迷雾字段（R10.5 / ADR 0002 §5）

#### Scenario: 轴向口径改坏验红（R13.6 / CODEBUDDY.md §5 形态①）

- **WHEN** 在 CPU 回归缺陷态把小地图归一化轴单独翻 Y、把图标 / 视口框改用另一套缩放，或把迷雾字段从状态哈希 / 快照中移除
- **THEN** 轴向对齐判据 / 隔离回归断言在缺陷态返回失败、恢复正式态后通过，元断言防恒真；`cargo test -p w3-core --test determinism` 全绿（R13.6 / ADR 0002）

### Requirement: 装配期可移动性映射复用定义层三层判据

表现层 `derive_movability` SHALL 仅对已登记 `DefId` 复用 `w3_core::DefinitionTables::is_movable_def` 的三层判据（中立建筑类别 / 四族角色 `is_building`·`uprootable` / `UnitDef.speed_raw`）派生装配期只读映射，MUST NOT 另立 `speed_raw` 单判据、名称白名单或 `DefId` 数值白名单；未登记 `DefId` SHALL 保守记 `false`、MUST NOT 生成 `Move`（R1.1 / R1.2 / R1.4 / R9.1 / R13.6，ADR 0002 §5）。相关 ADR：ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 三层判据与内核口径一致（R1.1 / R1.2 / R9.1）

- **WHEN** 以含中立建筑类别、四族建筑角色、可拔根（`uprootable`）角色与 `UnitDef.speed_raw` 的冻结定义装配 frame-0 映射，与 `DefinitionTables::is_movable_def` 逐**已登记 `DefId`** 比对，并注入一个未登记 `DefId`（如 `999_999`）
- **THEN** 对**已登记 `DefId`**，每个 `EntityId` 的登记值与同一 `DefId` 的三层判据结果逐条相同；中立建筑类别 / 建筑角色记 `false`、可拔根例外与 `speed_raw != 0` 的单位记 `true`，不出现第二套判据或名称白名单；**未登记 `DefId` 保守 `false`、MUST NOT 生成 `Move`**，由 `input.rs` 内登记判据（`defs.units().contains_key`）保守拦截内核 `None => true`（内核既有语义、本 change 不修订，`crates/w3-core/src/gameplay_architecture.rs:143-146` / `openspec/config.yaml:45`），既有 `crates/w3-client/tests/movability.rs:232-233` 断言不退化（`crates/w3-core/src/gameplay_architecture.rs:130,143-146` / `crates/w3-client/src/input.rs:48,55-58` / `openspec/config.yaml:45` / R1.2 / R1.4 / R9.1）

#### Scenario: 混选含建筑只给可移动单位生成 Move（R1.4 / R13.6）

- **WHEN** 框选集合同时含农民、主城、金矿 / 树木与中立建筑，对地面右键或按 `M` 下达移动
- **THEN** 只为可移动单位生成 `Move`；建筑 / 资源点 / 中立建筑 MUST NOT 出现在 `Move` 生成集合中、MUST NOT 改变位置；落点按稳定 `EntityId` 顺序且与「只含可移动单位」的等效脚本逐条相同（R1.1 / R1.4 / R9.1 / R13.6 / `openspec/config.yaml` 的 `rules.specs` 第 4 条）

#### Scenario: 待核数值不冻结进权威定义（R1.2 / ADR 0001 / ADR 0004）

- **WHEN** 复核 `UnitDef.speed_raw` 等 `[待核]` 数值与本机导出 SLK 是否相符
- **THEN** 一律以本机导出数据核对、标注 `[待核]`、不冻结进 `FrozenDefinitions`、不入库、不进状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照；规则与数据不符先标 `[待核]` 回到人拍板、不静默改规则（`WC3-MELEE-RULES.md §14` / R13.6）

### Requirement: 有效映射与消费点语义不变且保住 R1.4 反向验证理由

`effective_movability` / `filter_movable` 与其两处消费点 SHALL 保持签名与分层判据语义不变；已登记 frame-0 项 MUST NOT 被 `WorldView.speed` 覆盖，键盘 `M` / `A` 路径 MUST 继续复用 R1.4 过滤（R1.4 / R13.6，ADR 0002 §5）。

#### Scenario: 视图 speed 不覆盖装配期已登记项（R1.4 / R13.6）

- **WHEN** `Builder::spawn` 因 `CommandQueue::submit` 的 `speed > 0` 校验把 frame-0 建筑 `speed` 抬到 `max(1)`，其运行时视图 `speed > 0`，而装配映射已登记为不可移动，随后按 `M` 或右键
- **THEN** 有效映射原样保留已登记项、该建筑 MUST NOT 生成 `Move` 且位置不变；以「用 `WorldView.speed` 覆盖已登记项」的缺陷态注入可复现 R1 bug 复发，正式实现不复发（`crates/w3-client/src/input.rs:96` / `runtime-entity-orders/spec.md`「frame-0 speed 被抬过、视图 speed 不可替代装配映射」/ `CODEBUDDY.md §5`）

#### Scenario: 运行时动态实体分层补齐不变（R1.4 / R13.6）

- **WHEN** 运行时 `Train` / `Build` 产出建筑（`EntityView.speed == 0`、不在装配期 `def_ids` 关联）或战斗单位（`speed > 0`）并框选下达移动
- **THEN** 未登记项仍按只读 `EntityView.speed` 补齐：建筑不生成 `Move`、战斗单位正常生成 `Move`；两条来源 MUST NOT 互相替代，有效映射每次从当前只读 `view` 现算、不持久化、不反写模拟状态（ADR 0002 §5）

#### Scenario: 消费点与 trait 签名零改动（ADR 0002 / ADR 0005）

- **WHEN** 核对 `effective_movability` / `filter_movable` 与 `input.rs:966` / `:1073` 两处消费点，以及 `app.rs` 的 `ClientApp` trait 签名
- **THEN** 签名与既有断言逐字不变、只读派生边界不变；`LayeredView` 不下发、`RtsMatch` 权威集合不重组、`w3-core` 零 diff，`git diff` 仅含 `crates/w3-client/src/input.rs`（R13.6 / ADR 0005 命令帧边界）

### Requirement: 零新增权威状态与确定性契约零冲击

本 change MUST NOT 新增权威状态字段，故无需扩展 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的帧后完整快照与 `first_difference()`；表现层只读派生 MUST NOT 反写模拟状态（ADR 0002 §1 / §5）。

#### Scenario: 内核零 diff 与确定性基线（ADR 0002 / R12.4 / R13.6）

- **WHEN** 重跑 `cargo test -p w3-core --test determinism` 并核对 `git diff -- crates/w3-core/`
- **THEN** 全绿且内核零 diff、`SNAPSHOT_VERSION` 不变（实测 `crates/w3-core/src/snapshot.rs:159` 为 19、`openspec/config.yaml:13` 口径当前 12，存量口径差不据本 change 订正）、`fixed.rs` / `frame.rs` / `command.rs` / `state_hash.rs` / `snapshot.rs` 契约不动；逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节不变（R12.4 / ADR 0002 §6-8）

#### Scenario: golden hash 据实登记与不声称跨平台新验证（ADR 0002 / R13.6）

- **WHEN** 比对接入前后的 golden hash 并复核 ADR 0002 复核记录
- **THEN** golden hash 变化据实登记（预期不变但 MUST NOT 声称必然不变）、不据本 change 声称跨平台确定性有新验证，macOS / ARM64 / 其它 rustc 仍为待验证项；不新增 / 重排 S1–S6 / N1–N6 编号、不改参考项目数量（仍五个）

### Requirement: 判据接入的反向验证与验收边界

新增 / 修改回归 MUST 证明测试在缺陷态失败、修复后通过（`CODEBUDDY.md §5` 形态① / ②）；真窗口人工清单一律「待人工 / 不标通过」（R13.6 / ADR 0002）。

#### Scenario: 四类缺陷态改坏验红（R1.4 / R13.6 / CODEBUDDY.md §5）

- **WHEN** 真经生产路径分别注入「退化为名称白名单 / `DefId` 数值白名单」「用 `WorldView.speed` 覆盖装配期已登记项」「绕过 `DefinitionTables::is_movable_def` 另立单判据」「未登记 `DefId` 被 `None => true` 放行生成 `Move`」四类缺陷态
- **THEN** 对应判据在缺陷态均失败、正式实现下通过，元断言证明判据非恒真；未登记 `DefId` 保守 `false` 判据与既有 `crates/w3-client/tests/movability.rs:232-233` 断言不退化；缺陷态 / 修复态命令输出留档，非旁路模拟；仅「全绿」MUST NOT 视为完成（R1.2 / R1.4 / R9.1 / `openspec/config.yaml` 的 `rules.tasks` 第三条）

#### Scenario: 全量门禁与真窗口人工清单待人工（R13.6 / ADR 0002）

- **WHEN** 收尾执行 `cargo fmt --all -- --check`、`cargo test --workspace`、`cargo test -p w3-core --test determinism`、`python tools/scripts/check_encoding.py`、`openspec validate wire-gameplay-skeleton-to-input-filter --strict` 与 `python tools/scripts/verify_all.py --fingerprint wire-gameplay-skeleton-to-input-filter`
- **THEN** 门禁除 `status: pending` 的预期 fail-closed 信号外全绿、四件套指纹如实记录不回填；真窗口人工清单逐项保持 `- [ ]` 与「待人工 / 不标通过」，不以 CPU 回归或 CI 全绿覆盖人工验收（R13.6 / `CODEBUDDY.md §9`）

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
