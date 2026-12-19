# fog-of-war Specification

## Purpose
定义战争迷雾的权威状态与只读呈现契约：三态迷雾网格、已探索层单调累积、当前可见每帧重算、视野与昼夜相位数据驱动、小地图单位点与敌方变化可见性过滤，以及 P8.5c / P8.5d 野怪 / 商店 / 地面物品可见性承接；迷雾 / 视野网格 SHALL 为 `w3-core` 按玩家视角分槽的权威状态，四处同步进 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION`（当前 23）定义的快照、`first_difference()` 与恢复，表现层只经 owned 只读投影消费、MUST NOT 另立第二套网格或反写权威状态（R10.5 / §0.3 T3 / ADR 0002 §5-8 / 2026-12-18 拍板 / 2026-12-19 M3 合并收口）。

## Requirements

### Requirement: 三态迷雾网格与已探索层单调累积

系统 SHALL 由 `w3-core` 唯一状态所有者为每个玩家视角维护一张分槽的三态迷雾网格：未探索 MASKED、已探索 FOGGED、当前可见 VISIBLE（R10.1 / R10.5）。网格初始全为 MASKED；当前可见格 SHALL 同时把该格记为已探索；离开视野后 VISIBLE 降级为 FOGGED、FOGGED 单调保留、MUST NOT 回退为 MASKED（R10.1）。该网格是**权威状态**，MUST 进入 FNV-1a 状态哈希、`SNAPSHOT_VERSION` 定义的快照、`first_difference()` 与恢复（R10.5 / ADR 0002 §6-8）。

#### Scenario: 初始不可见与探索后地形保留（R10.1 / R10.5）

- **WHEN** 一局开局、某玩家视角尚未让任何单位进入某区域，随后单位进入该区域再离开
- **THEN** 该区域开局为 MASKED 不呈现地形与敌方单位，进入时升为 VISIBLE 呈现地形与实体，离开后降为 FOGGED 且地形底图仍保留、敌方单位 / 建筑变化不再呈现（R10.1）；三态与转移由权威分槽网格按稳定顺序结算，逐帧 `compute_state_hash()` 与 `capture_snapshot()` 反映权威态变化且双实例一致（R10.5 / ADR 0002）

#### Scenario: 已探索层单调不回退（R10.1）

- **WHEN** 同一格反复进出视野、并推进若干逻辑帧与多次重绘
- **THEN** FOGGED 状态单调累积、MUST NOT 因离开视野 / 重绘 / 相机移动 / 插值帧丢失而回退为 MASKED（R10.1）；「表现层假迷雾、无已探索层（每帧只绘制圆形黑幕、不累积探索）」的退化实现令该断言失败（R10.1 / ADR 0002）

#### Scenario: 三态为表现层本地状态（R10.5 / ADR 0002 §5）

- **WHEN** 校验迷雾网格的存储位置与写入路径
- **THEN** 网格由 `w3-core` 按玩家视角分槽持有、槽位顺序稳定、只由唯一状态所有者写入，MUST 出现在 `Snapshot` 顶层字段 / `compute_state_hash()` 输入 / `first_difference()` 差异字段集合（R10.5 / ADR 0002 §6-8）；对照 `vera20k@305ea3a75 src/sim/world/world_hash.rs:4,687-688` 把 fog 进哈希的做法，本拍板后按权威态口径借鉴其结构语义、不复制代码（ADR 0001）

### Requirement: 当前可见每帧重算

当前可见集合 SHALL 每逻辑帧在 `w3-core` 内重算一次：先把上一帧全部 VISIBLE 批量降为 FOGGED、再按本帧己方存活单位位置与视野半径做圆形揭示（R10.1）。重算 MUST 只读取权威单位状态与冻结整数输入、按稳定 `EntityId` 顺序结算，MUST NOT 引入墙钟 / 渲染帧率 / `HashMap` 迭代顺序 / 表现层独立随机源，MUST NOT 由表现层反写（R10.5 / ADR 0002 §2-3）。

#### Scenario: 每帧先降级再揭示（R10.1）

- **WHEN** 单位在帧 N 位于 A 区、帧 N+1 移动到 B 区
- **THEN** 帧 N+1 先把 A 区 VISIBLE 降为 FOGGED（已探索层保留）、再揭示 B 区为 VISIBLE，A 区敌方单位 / 建筑变化不再可见（R10.1）；降级与揭示确定性执行、两实例同脚本逐帧 `compute_state_hash()` 相等（R12.4 / ADR 0002）

#### Scenario: 重算只读派生不改哈希（R10.1 / R10.5 / ADR 0002 §5）

- **WHEN** 连续推进若干帧并反复重算当前可见集合
- **THEN** 重算结果写入按玩家视角分槽的权威网格、按稳定 `EntityId` 序结算，逐帧 `compute_state_hash()` 与 `capture_snapshot()` 双实例一致、`first_difference()` 可定位分槽差异（R10.5 / ADR 0002 §6-8）；墙钟 / 渲染帧率 / `HashMap` 迭代顺序 / 表现层独立随机源的退化实现令确定性断言失败（ADR 0002 §2-3）

### Requirement: 视野范围、昼夜相位与飞行视野数据驱动

视野半径 SHALL 按 `w3-core::fog_of_war` 合成原创编译期常量 `[待核]` 数据驱动（昼 / 夜两值），权威揭示半径的昼夜相位 SHALL 取既有权威 `DayNightClock`，MUST NOT 引入墙钟 / 渲染帧率 / 独立随机源；表现层 `day_phase(tick)` 只作只读元数据、MUST NOT 参与权威揭示结算（R10.1 / R10.2 / ADR 0002）。飞行 / 空中单位视野不受地形限制（R5.6）。视野半径 / 昼夜时长 / 格子分辨率常量 MUST NOT 进 `FrozenDefinitions` / `UnitDef` / `compute_defs_hash`（R10.5 / ADR 0001 / §14）。

#### Scenario: 昼夜两值常量与整数帧相位（R10.1 / R10.2 / ADR 0002）

- **WHEN** 以不同 `tick` 构造派生并切换昼 / 夜相位、改动任一表现层常量
- **THEN** 相位只由 `tick` 与冻结整数帧常量得出、昼 / 夜揭示半径按合成 `[待核]` 常量切换、无墙钟 / `SystemTime` / `Instant` / `f64` 进派生、`compute_state_hash()` / `capture_snapshot()` / `content_hash()` 逐字节不变（R10.1 / R10.2 / ADR 0002 §2-3 / ADR 0004）；「把视野常量塞进 `FrozenDefinitions` 却声称 golden hash 不变」的退化实现被断言拦截（Q6 被否备选③）

#### Scenario: 飞行视野与零资产冻结常量（R5.6 / R10.1 / ADR 0001）

- **WHEN** 在含地形阻挡的区域派生飞行 / 地面单位视野，并校验常量来源
- **THEN** 飞行单位视野不受地形阻挡限制（R5.6），全部半径 / 时长 / 格子分辨率 / 不透明度为表现层合成原创编译期整数常量 `[待核]`、不含 MPQ 派生 / 真实导出 JSON / Warsmash `GRID_STEP=128` / `PATHING_RATIO=4` / `DYING_UNIT_VISION_RADIUS` / godot 网页值（R10.1 / ADR 0001 / ADR 0004 / §14 / 规则 `:373-384`）；是否与本机导出不符一律标 `[待核]` 并回到人拍板、不静默改规则（§14）

### Requirement: 小地图单位点可见性过滤

`derive_minimap` SHALL 在把单位点喂入 `MinimapModel.points` **之前**完成迷雾可见性过滤，把「在场性」（`EntityView.alive`）与「可见性」（权威迷雾态 owned 只读投影）分两层（R10.1 / R10.5，参考对照结论 R2）。过滤后的小地图单位点 MUST NOT 泄露 MASKED / FOGGED 格内的敌方单位；点击小地图仍只平移表现层相机、MUST NOT 生成权威命令（R10.1 / `rts-command-hud/spec.md:43-55`）。

#### Scenario: 单位点喂入前按格状态过滤（R10.1 / R10.5）

- **WHEN** 一局中同时存在 VISIBLE / FOGGED / MASKED 格内的己方与敌方存活单位并刷新小地图
- **THEN** 只有 VISIBLE 格的敌方单位点进入 `MinimapModel.points`、MASKED / FOGGED 格敌方单位点不呈现，己方单位按本地视角呈现，底图 / 视口框独立于迷雾遮罩（R10.1 / R10.5 / `hud.rs:653-724,791-808`）；「不做可见性过滤、直接把 `view.entities.iter().filter(alive)` 全量喂入」的退化实现令该断言失败（Q9 形态①）

#### Scenario: 过滤只读不改哈希与相机平移不生成命令（R10.1 / R10.5 / ADR 0002 §5）

- **WHEN** 连续刷新小地图、点击小地图平移相机并与无迷雾过滤实例同脚本比对
- **THEN** 过滤是纯只读派生、点击只平移相机不生成 `Move` / 任何权威命令，逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节一致（R10.1 / R10.5 / ADR 0002 §5 / `rts-command-hud/spec.md:45,52-55`）；含建筑 / 资源点的选中集合 MUST NOT 生成 `Move`（R1.1 / R1.4）

### Requirement: 敌方单位与建筑变化不可见

敌方单位 / 建筑在 MASKED / FOGGED 格内的变化 SHALL 对本地视角不可见（R10.1）。`Scene` 动态实例与 HUD 只读投影在喂入前 MUST 按格状态过滤或冻结上一已知态，MUST NOT 把敌方位置 / 新建 / 死亡 / 外观变化呈现给不可见格（R10.1 / R10.5）。可见性同时约束渲染与可选目标集合的表现层呈现，但不改变 `w3-core` 权威命令面（R10.5 / R13.6）。

#### Scenario: 敌方变化不呈现、离开视野冻结上一已知态（R10.1）

- **WHEN** 敌方单位在 FOGGED 格内移动 / 新建建筑 / 阵亡，随后该格重新进入 VISIBLE
- **THEN** FOGGED 期间变化不呈现（可冻结上一已知态），重新可见后按本帧只读 `WorldView` 重建最新状态（R10.1）；重建只读取只读视图、无权威状态写入（R10.5 / ADR 0002 §5）

#### Scenario: 渲染只读派生不反写（R10.1 / R10.5 / ADR 0002 §5）

- **WHEN** 连续重绘含迷雾过滤的 `Scene` 动态实例并与无迷雾实例同脚本比对
- **THEN** `build_vertices` / 可见性过滤只读取表现层派生结果、稳定顺序、无随机源，逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节一致、`crates/w3-render/tests/isolation.rs` 隔离断言全绿（R10.1 / R10.5 / ADR 0002 §5 / `scene.rs:904-933`）；缺帧 / 模型缺失 MUST NOT 改变模拟推进（`3d-rendering/spec.md:10`）

### Requirement: P8.5c / P8.5d 野怪、商店与地面物品可见性承接

系统 SHALL 承接 P8.5c 明文交接（`creep-camps/spec.md:136,143-146,174`）与 P8.5d 明文交接（`item-shop-town-portal/spec.md:195-198`）：野怪 / 商店 / 地面物品在迷雾下的可见性 MUST 按「当前可见格」过滤后再喂 `MinimapModel.points` 与 `Scene`（R10.1 / R10.5 / R8.1 / R9.1）。地面物品不是 `EntityStore` 实体、不出现在 `read_view()` 实体集合（`creep.rs:34-38`），其位置 / 类别 SHALL 从只读 `Snapshot.creep_camps` / `Snapshot.item_shop`（`snapshot.rs:139,145`）查表取得，MUST NOT 只靠 `WorldView.entities`（R10.5 / ADR 0002 §5）。

#### Scenario: 野怪 / 商店 / 地面物品按可见格承接（R10.1 / R10.5 / R8.1 / R9.1）

- **WHEN** 本地视角含 VISIBLE / FOGGED / MASKED 格内的野怪营地、中立商店与掉落地面物品并刷新 HUD 与小地图
- **THEN** 只有 VISIBLE 格的野怪 / 商店 / 地面物品呈现，其余格不呈现；位置 / 类别经只读 `Snapshot.creep_camps` / `Snapshot.item_shop` 查表（复用 `sim_match.rs:233-243` 既有只读投影查表范式与 `hud.rs:737-751` 四投影子模型同构），过滤全在 `HudModel` 新增迷雾只读投影子模型内、不反写 `RtsMatch`（R10.1 / R10.5 / ADR 0002 §5）

#### Scenario: 只读派生不进哈希快照且交接措辞收敛（R10.5 / R10.1 / ADR 0002 §5）

- **WHEN** 校验本承接对权威状态与 P8.5c / P8.5d 交接措辞的影响
- **THEN** 迷雾下野怪 / 商店 / 地面物品可见性由 `fog-of-war` capability 承接、MUST NOT 再登记为「范围外承接 / 留后续」，逐帧 `compute_state_hash()` / `capture_snapshot()` / `first_difference()` 不含任何迷雾 / 可见性字段（R10.1 / R10.5 / ADR 0002 §5）；地面物品 / 商店（中立建筑）/ 金矿 / 树木 MUST NOT 出现在 `Move` 命令生成集合（R1.1 / R1.4 / R9.1 / R13.6）

### Requirement: 迷雾 MUST NOT 进权威状态、状态哈希、快照与差异诊断

迷雾网格 / 当前可见 / 已探索层 / 雾遮罩这组状态 SHALL 全部为 `w3-core` 按玩家视角分槽的权威状态，MUST 进入 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照、`first_difference()` 与 `restore_snapshot()` 四处同步（R10.5 / ADR 0002 §6-8）。`w3-core` 新增权威字段 MUST 由唯一状态所有者写入、按稳定槽位顺序结算；`first_difference()` SHALL 给出分槽字段的独立诊断名（R10.5）。

> 本条标题沿用 P8.5e 历史口径以保留既有场景引用；实际契约以本条正文为准（2026-12-18 拍板，2026-12-19 M3 批次 delta 合并收口）。

#### Scenario: 隔离回归逐字节一致（R10.5 / ADR 0002 §5 / R12.4）

- **WHEN** 以同一命令脚本分别驱动两实例，交错逐帧推进并比对
- **THEN** 每帧 `compute_state_hash()` 与 `capture_snapshot()` 字节逐条相等、`first_difference()` 为 `None`、`read_view()` / `drain_events()` 输出一致（R10.5 / R12.4 / ADR 0002 §5-8）；「把迷雾网格漏出 `Snapshot` 或 `compute_state_hash()`」的退化实现经生产路径注入后令该断言失败（`CODEBUDDY.md §5` 形态①）

#### Scenario: w3-core 零权威状态改动（R10.5 / ADR 0002 §5）

- **WHEN** 校验本 change 对 `crates/w3-core/` 的全部改动与 `Snapshot` 结构
- **THEN** `Snapshot` 顶层含迷雾分槽权威字段、FNV-1a 哈希输入集合与 `first_difference()` 字段集合同步扩展、恢复后逐帧哈希与原实例一致（R10.5 / ADR 0002 §6-8）；按主 spec 末尾「口径变更登记」段由 2026-12-19 M3 批次 delta 合并收口、不静默沿用 P8.5e「零权威状态改动」口径

#### Scenario: 对照差异不抹平（R10.5 / ADR 0002 §5）

- **WHEN** 复核参考对照报告「fog 进哈希 / 进模拟层」的结论
- **THEN** `vera20k@305ea3a75 src/sim/world/world_hash.rs:589-591,1488-1497` 与 `WarsmashModEngine/.../CPlayerFogOfWar.java:11-35,201-225` 的做法由「对照差异、明确不借鉴」改为按 2026-12-18 拍板借鉴其分槽 / 唯一状态所有者的结构语义，仍 MUST NOT 复制 AGPLv3 / GPLv3 代码（R10.5 / ADR 0001）

### Requirement: 版本保持 7 不 bump、golden hash 不变、determinism 不因迷雾改动

`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` SHALL 按 ADR 0002 全套同步 bump、旧版本明确拒绝、golden hash 按新实现连跑两次实跑重取且不沿用旧值；`Snapshot` 结构、FNV-1a 哈希字段集合、`first_difference()` 字段集合 MUST 与迷雾分槽权威态四处同步扩展（R10.5 / ADR 0002 §6-8 / ADR 0005 §3）。`cargo test -p w3-core --test determinism` 与 `cargo test --workspace` SHALL 全绿（ADR 0002 §8 / `CODEBUDDY.md §5`）。

> 本条标题沿用 P8.5e 历史口径以保留既有场景引用；实际契约以本条正文为准（2026-12-18 拍板，2026-12-19 M3 批次 delta 合并收口）。

#### Scenario: 版本号硬断言与 golden hash 不变（R10.5 / R12.4 / ADR 0002）

- **WHEN** 复核三版本号常量、单测硬断言、golden hash 基线与旧版本拒绝守卫
- **THEN** 三版本号同步 bump 且全仓断言一致、旧版本快照 / 回放 / 包按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、golden hash 按 v 新实现如实重取并记录在 ADR 0002 复核记录（R10.5 / R12.4 / ADR 0002 §6-8 / ADR 0005 §3）

#### Scenario: determinism 26 项不因迷雾改动（R12.4 / ADR 0002 §8 / CODEBUDDY.md §5）

- **WHEN** 跑 `cargo test -p w3-core --test determinism` 并以「迷雾分槽字段漏进哈希 / 快照 / 恢复」退化实现替换正式实现
- **THEN** 正式态全绿、golden hash 按新实现两次实跑一致；退化实现令四处同步回归断言失败、修复后通过（测试内反例 + 元断言防退化，或 A-B 对照输出，`CODEBUDDY.md §5` 形态① / ②）

#### Scenario: 反向验证形态①与跨平台不冒称（R12.4 / Q9 / Q12）

- **WHEN** 复核隔离回归的反向验证形态与跨平台确定性口径
- **THEN** 仅沿用 ADR 0002 复核记录既有验证范围，macOS / ARM64 / 其它 rustc 版本仍如实标注待验证、不声称全平台达成或有新验证；CI 双平台门禁与真窗口人工验收一律「待人工 / 待 VM」、不标通过（ADR 0002 / `CODEBUDDY.md §10`）

### Requirement: 只读派生联机两端与回放一致

迷雾网格 SHALL 为权威状态分槽结算：联机两端各自按同一命令序列与冻结整数输入推进得到同一分槽权威网格、逐帧 checksum 比的是**含迷雾权威态**的状态哈希，MUST NOT 在 `CommandBatch` 中传输迷雾状态 / 游戏状态（R12.2 / R12.4 / ADR 0005 §4）。回放 SHALL 从快照 / 录像重建同一权威状态序列并按帧继续，迷雾进快照、恢复后从 N+1 继续、不重复累积（R10.5 / R12.4 / ADR 0002 §7）。

> 本条标题沿用 P8.5e 历史口径以保留既有场景引用；实际契约以本条正文为准（2026-12-18 拍板，2026-12-19 M3 批次 delta 合并收口）。

#### Scenario: 两端各自派生且只传命令（R12.2 / R12.4 / ADR 0005 §4）

- **WHEN** 一端逐帧推进、另一端一次推进 8 帧、两端共推进相同整数帧数并注入同一命令脚本
- **THEN** 两端逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节逐条一致、`first_difference()` 为 `None`，线格式只传玩家输入命令、不含任何 fog / visibility 字段（R12.2 / R12.4 / ADR 0002 §2-3 / ADR 0005 §4）；各视角的已探索层本就不同、按 `PlayerId` 分槽且进权威态，不是 desync

#### Scenario: 回放逐帧重建同一迷雾（R12.4 / ADR 0002 §7）

- **WHEN** 把一局存为快照 / 录像、销毁实例、恢复并从帧 N+1 逐帧推进，与原局同视角迷雾比对
- **THEN** 恢复后的分槽权威网格与原实例逐帧哈希一致、重放不重复累积已探索层、回放按同一权威状态序列得到同一三态网格（R10.5 / R12.4 / ADR 0002 §7）；重连 / 中途加入 / 变速 / 多视角观战（R12.3 / R12.5 `[待核]`）的契约不臆造、回到人拍板

### Requirement: 只读视图扩展边界与内核零 diff

本 change SHALL 在 `w3-core` 内新增迷雾分槽权威状态与只读投影，但不扩展 `WorldView` / `EntityView` 权威视图字段、不新增 `sight_radius` / `is_flying` 等运行时权威字段；视野半径 / 昼夜时长 / 格子分辨率仍为合成原创编译期整数 `[待核]` 常量、MUST NOT 冻结进 `FrozenDefinitions` 或写进仓库提交物（R10.1 / R10.5 / ADR 0001 / ADR 0004 / §14）。`EntityView` 无 `def_id` 是既有已知限制，MUST NOT 借本 change 静默塞进权威状态（R13.6）。

> 本条标题沿用 P8.5e 历史口径以保留既有场景引用；实际契约以本条正文为准（2026-12-18 拍板，2026-12-19 M3 批次 delta 合并收口）。

#### Scenario: 不扩展视图且内核零 diff（R10.5 / R13.6 / ADR 0002 §5）

- **WHEN** 校验迷雾权威态对 `WorldView` / `EntityView` / `w3-core` 结构的全部改动
- **THEN** `WorldView` 字段仍仅 `tick` / `rng` / `entities`、`EntityView` 九字段不变，迷雾分槽网格以独立顶层权威字段 + owned 只读投影提供、无表现层反写路径（R10.5 / R13.6 / ADR 0002 §5）；派生所需位置 / 归属 / 存活 / 帧号全在既有只读视图内且已受现有状态哈希保护

#### Scenario: 扩展视图或进内核触发重走规格门（R10.5 / ADR 0002 §5 / Q1）

- **WHEN** 复核视野常量来源与触及权威状态的范围项
- **THEN** 半径 / 时长 / 分辨率常量为合成 `[待核]` 且零资产 / 零 MPQ 派生，若与本机导出不符一律标 `[待核]` 并回到人拍板、不静默改规则；R3.5 / R5.5 / R11.3 等待拍板项 MUST NOT 静默纳入（R10.1 / ADR 0001 / ADR 0004 / §14）

### Requirement: 范围边界——隐身、昼夜、暗夜特色按 Q2 拍板收敛

P8.5e 期最小闭环 SHALL 登记为视野 / 已探索层 / 小地图单位点 / 敌方变化不可见 / 只读派生（R10.1 / R10.5 / 路线图 `:129`）；2026-12-19 M3 已把其中隐身反隐 / 昼夜 / 暗夜夜间隐身特色接到既有权威昼夜时钟与隐身判定集合，迷雾网格本身改为权威态（见 `faction-roster-completion` / `authoritative-fog-of-war` 主 spec）。隐身反隐（R10.4）、昼夜循环全量（R10.2）、R10.3 回血、R5.6 视野阻挡、S3 暗夜夜间隐身特色、R8.4 野怪睡眠是否纳入本期 SHALL 按规格门 **Q2** 由用户拍板、MUST NOT 预设结论、MUST NOT 静默窄化 `WC3-MELEE-RULES.md:27`（S3）/ `:34`（§0）/ `:54`（§0.3 T2）字面「隐身 / 昼夜 / 暗夜特色随迷雾纳入一并做完」的已拍板 1.0 范围（§14）。

#### Scenario: 1.0 范围张力如实交用户拍板（R10.2 / R10.3 / R10.4 / §0 S3 / §14）

- **WHEN** 校验本期范围与 1.0 已拍板范围的张力
- **THEN** `WC3-MELEE-RULES.md:27`（S3）/ `:34`（§0）/ `:54`（§0.3 T2）字面「一并做完」与 `P8-human-orc-melee.md:129` 本期验收线「最小闭环」的张力在 `design.md` Risks 与 `decision-memo.md` Q2 显式呈现、把处置交用户拍板；`creep_camps.rs:911-919` 明确「R8.4 睡眠行为本期不实现」如实引用、不冒充已解决（R10.4 / R8.4 / §14 / Q2）

#### Scenario: 触及权威状态的范围项走 ADR 0002 全套（R10.3 / R10.4 / R5.6 / §0.3 T3）

- **WHEN** Q2 拍板把隐身「不可被选为目标」/ R10.3 回血 / 视野阻挡 / 昼夜全量纳入本期，而这些项须新增权威状态
- **THEN** MUST 按 `P8-human-orc-melee.md:131` 走 ADR 0002 全流程（状态哈希 + 快照 + `first_difference()` + determinism 26 项 + bump + 重取 golden hash）、与本期推荐方向冲突、须先拍板改四件套并重走规格门；若仅是「不绘制 / 不显示小地图点」的表现层可见性过滤，则为表现层只读派生、不触及权威状态（R10.4 / R10.5 / ADR 0002 §5 / Q2）

### Requirement: HUD 只读派生隔离、零资产、许可证与真窗口人工清单

迷雾 HUD 投影 / 小地图 / 雾遮罩 SHALL 只从只读 `Snapshot`（含 `fog_of_war` 分槽权威态）、事实事件与只读视图取得 owned 只读投影（复用 `hud.rs:152,236,354,539` 的 `derive(snapshot, events)` 范式），MUST NOT 反写 `RtsMatch` 权威状态 / 另立第二套网格；权威态本身由 `w3-core` 四处同步进状态哈希 / 快照 / `first_difference()`（R10.5 / R13.6 / ADR 0002 §5-8）。UI 文案走 i18n、不进日志 / 权威状态（`CODEBUDDY.md §3`）。全部常量为合成原创编译期整数 `[待核]`、仓库零资产、许可证边界与真窗口人工清单保持未勾（ADR 0001 / ADR 0004 / §14）。

#### Scenario: HUD 只读不改哈希（R10.5 / R13.6 / ADR 0002 §5）

- **WHEN** 连续驱动迷雾 HUD 投影 / 小地图 / 雾遮罩重绘并与无 HUD 实例同脚本比对
- **THEN** 逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节一致、HUD 无 `RtsMatch` 字段写入路径、`crates/w3-render/tests/isolation.rs` 隔离断言全绿、HUD 不反写权威状态（R10.5 / R13.6 / R12.4 / ADR 0002 §5 / `hud.rs:1-14,912-925`）；键位 / 命令卡状态为表现层只读派生、不进权威状态（R13.6 `:315`）

#### Scenario: 零资产与许可证边界（ADR 0001 / ADR 0004 / §14 / R10.1）

- **WHEN** 校验本 change 的全部改动与新增常量
- **THEN** 仓库零暴雪资产 / MPQ 派生 / 真实导出 JSON / PNG / GLB，`w3-content` 原始 `f64` 坐标不进哈希 / 快照，`WarsmashModEngine`（AGPLv3）仅借鉴语义无 Java / LibGDX 代码复制、`vera20k`（GPLv3 + Section 7）`git show 305ea3a75:` 只读零复制、godot / `rts_kernel_cs`（MIT）借结构不借实现且 `double` 路线不采用，无新增未登记依赖、不改 `NOTICE.md` / `Cargo.lock`（ADR 0001 / ADR 0004 / R10.1 / `design.md`「许可证核对」）

#### Scenario: 真窗口人工清单保持未勾与范围外承接（R10.1 / R10.5 / §14 / Q11）

- **WHEN** 校验真窗口人工验收清单与范围外承接登记
- **THEN** `tasks.md` 第 8 组逐项保持 `- [ ]`「未执行 / 待人工」、先离屏 `render_headless_rgba` + `ViewImage` 自证与 CPU 回归全绿再请人工、不提供替代、不用离屏截图 / CPU 回归冒充真窗口验收、CI MUST NOT 声称已验证 GPU、清单未逐项勾选前不得归档（R10.1 / R10.5 / Q11 / `playable-window-entry/spec.md:149-176`）；范围外项（Q2 / Q3 拍板后仍留后续者）显式登记为后续 change / P9+ 四族承接待办、不冒充已解决（§14 / Q3）


> **口径变更登记（2026-12-18 用户拍板，2026-12-19 M3 批次 delta 合并已收口）**：用户 2026-12-18 经 `AskUserQuestion` 明确拍板「对齐上游权威化迷雾」。上文既有 requirement 中「表现层只读派生」「MUST NOT 进权威状态 / 状态哈希 / 快照」「版本保持 7 不 bump、golden hash 不变」「只读派生联机两端与回放一致」「只读视图扩展边界与内核零 diff」等口径自本拍板起被 **supersede**，以 `docs/references/WC3-MELEE-RULES.md` R10.5 / §0.3 T3 / §15 2026-12-18 拍板行为准：迷雾 / 视野网格 SHALL 为 `w3-core` 按玩家视角分槽的权威状态，四处同步进 FNV-1a 状态哈希、快照、`first_difference()` 与恢复，并 bump 三版本号、golden hash 如实重取；表现层只读消费权威派生、MUST NOT 另立第二套网格。**处置口径**：本文件既有条文原属 P8.5e 已归档 change 合并进来的历史规格，按「归档件四件套 / 历史主 spec 文字不追溯改写」先例未在 P8.5e 期改写；2026-12-19 M3 批次已用 6 个 MODIFIED requirement 合并收口，并就地更新本文件 Purpose 段与上述未 MODIFIED requirement 中与权威态冲突的措辞（未 MODIFIED 的历史场景沿用 P8.5e 验收语义，呈现层只读边界仍成立），归档件见 `openspec/changes/archive/2026-12-19-m3-four-factions-fog-authority/`。`crates/` 实现、三版本号 22→23、`determinism`、golden hash 重取与反向验证均已在 M3 承接完成（`CODEBUDDY.md §8 / §9` / ADR 0002 v23 复核记录）。
