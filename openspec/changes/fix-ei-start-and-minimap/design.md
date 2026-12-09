# Design

## Context

见 `proposal.md` 的 Why / What Changes。用户 2026-12-09 人工验收（截图 `target/Snipaste_2026-12-09_16-29-09.png`，仓库文件外证据 / 人工确认项）判定两处缺陷并明确要求「位置错了要修」「用真地图」、否定「拉远复核」。本 change 只成文、不实施代码。

现状只读事实（证据锚见 `decision-memo.md` 承重约束）：冒烟入口链把主城与相机都落在**字面 `sloc`**（`lan_launch.rs:308-371` → `lan_seats.rs:79-129` 的 `freeze_f64(position.x/y).raw()/64` → `camera_pan(seat)` `:210-214`）；单机 `melee` 夹具另用硬编码 `LOCAL_START=(-74,38)` / `AI_START=(74,48)` 与 `OPENING_ZOOM=14.0` / `OPENING_PAN=[-67,47]`（`setup.rs:34-60`、`camera.rs:31-35`），注释自述「真实 EI 出生点被密林环绕」故偏移到无树空地，两条路径口径不一致。leader 数值自测（Python 只读解析导出 YAML，命令输出锚、不入库）：`/64` 投影本地主城 `(-81,46)`、起始矿 `(-88,56)` 距 12 世界单位、分矿 `(-76,-50)` 距 96；`sloc` 半径 14 内 28 个 doodads、`(-74,38)` 内 0 个、分矿 `(-76,-50)` 内 43 个；`centerOffset*1/64=(-128,-96)`、`cell=2`、`TerrainMesh::from_heightfield` 顶点 `origin+(ix,iy)*cell`（`crates/w3-render/src/terrain.rs:104-134`），`MarkerPose` 用 `instance.y` 作渲染 z（`scene.rs:696-716`），`real_map.rs:456-488` 的 `scale_heightfield` / `unit_marker` 均 `position.y*WORLD_SCALE`（`WORLD_SCALE=1/64`，`:45`）。

小地图现状：`minimap_image` 未配置（`config.toml.example:21-24`、`docs/references/EXPORT-YAML-SCHEMA.md:189` 已登记「无 war3mapMap.blp，自研导出器不产此文件，未配置时 HUD 用纯色底」）；回退 `procedural_minimap_backdrop`（`hud_skin.rs:214-218`）、`MINIMAP_PROCEDURAL_GRID=32`（`:26`）、`draw_backdrop` 逐格 `rect_filled`（`:374-392`）、`draw_fog_overlay` 同分辨率黑色 alpha（`:427-453`）；真实底图路径已存在 `minimap_backdrop(image, MINIMAP_GRID=32)`（`hud.rs:878-916`、`app.rs:59,637`）。本机已导出 6 张 `local_data/textures/TerrainArt/LordaeronSummer/*.png` 与 `local_data/tables/TerrainArt/Terrain.yaml`（177 行）、`local_data/textures/UI/Minimap/*.png` 图标（均留本机、不入库）。

定性 / 定量边界：改动只涉及 `w3-client`（表现层 / 装配层）、可能的 `w3-export`（若栅格化由导出器产出 PNG）与 `openspec/`；`w3-core` 权威状态 / 哈希 / 快照零改动，三版本号 19 不 bump，golden hash 不重取（沿用已批准「以改动前 HEAD 为准」口径）。业务规则依据与核实状态：`WC3-MELEE-RULES.md` 的 **R1.1** `[已核]`、**R1.4** `[已核]`+`[取舍]`、**R1.5** `[已核]`、**R4.1** `[已核]`、**R10.1 / R10.5** `[已核]` / `[取舍]`、**R11.5** `[取舍]`、**R12.1 / R12.2 / R12.4 / R12.7** `[已核 / 本项目取舍]`、**R13.4 / R13.5** `[已核]`、**R13.6** `[取舍]`、**R13.7** `[取舍]`；1.0 范围 **S1 / S2 / S3**（`:25-27`）、**N1–N6 不做**（`:40-49`）。轴向口径（y 翻转 / `centerOffset` 符号）与留边锚为 `[待核]`，不冻结进权威定义（ADR 0001 / 0004 / §14 第 2 条）。

## Goals / Non-Goals

**Goals:** 主城与开局镜头落在真实导出的两个初始 `sloc` 出生点、消除两条装配路径口径差；小地图用真实底图替代模糊程序化底并保持迷雾只读派生；用一条 CPU 回归把「权威坐标 ↔ 地形 / 树 / 金矿 ↔ 相机 ↔ 小地图归一化轴」的轴向口径锁死（含反向验证），不再要求人工拉远复核；零权威状态 / 零版本号 / 零资产变化。

**Non-Goals:** 不改 `w3-core` 命令面 / 权威状态 / 状态哈希 / 快照 / proto / `W3N1`；不 bump 三版本号、不重取 golden hash、不收口既有 `0xe0710a1e0964aeef` 与 `0x7a88bbf91c4e2e65` 漂移；不做 JASS / wtg VM（N5）、地图编辑器、RPG 自定义地图；不做「经典相机六档参数 / FOV 实机校准」（`wc3-viewport-parity` 既有判据不动）；不实现参考缺口里的 `war3mapMap.blp` 读取路径 / 水色真值 / 完整迷雾叠加 / 图标 176 与 FOV 40/50° 原作事实；不把任何导出 PNG / JSON / `minimap.json` 入库；不自行裁决参考缺口（回人拍板）。

## Decisions

> 每个决策统一标注：业务规则编号与核实状态、关联 ADR 0002 与跨平台确定性影响、备选方案（alternatives considered）、架构原则与分层依赖。跨平台确定性口径按 `0002-determinism.md` 复核记录：macOS / 其它 CPU 架构 / 其它 rustc 版本仍属**待验证项**，本 change 不得声称全平台达成；本轮零权威状态改动，故 ADR 0002 §6-8 的哈希 / 快照 / `first_difference()` 门禁以「零 diff 回归基线」形态复核。

### D1 主城落点与相机取景统一由 `sloc` 单源派生（S1 / R1.1 `[已核]` / R4.1 `[已核]` / R11.5 `[取舍]` / R12.7 `[取舍]` / R13.5 `[已核]`）

装配层（`SeatPlan::from_map` → `camera_pan(seat)`）以导出的两个 `sloc` 为唯一主城落点来源，开局镜头焦点由同一落点派生；单机 `melee` 夹具的硬编码偏移不再作为联机路径口径，两条路径共用同一装配口径。落点是否贴合「EI 两个初始出生点」由 CPU 回归 + 真窗口人工验收共同判定，**不再以「拉远相机复核」替代**。

- **关联 ADR 0002 / 跨平台确定性影响**：落点经 `freeze_f64` 在冻结边界显式转换（ADR 0004 `f64` 原样 1:1 冻结、不平移），是装配期冻结输入与表现层只读派生；`w3-core` 零 diff、状态哈希 / `SNAPSHOT_VERSION`（19）快照逐字节不变，跨平台确定性契约不受影响；不新增权威状态字段、不改命令排序键 / 稳定 `EntityId` 顺序。
- **备选方案**：① 保留 `setup.rs` 硬编码 `(-74,38)` 偏移并把联机路径也改成该值 —— 否决：与用户「位置错了要修」与「真实 EI 出生点」要求冲突，且是第二条口径来源（SRP / 单源）。② 只改相机 `OPENING_PAN` 不改主城 —— 否决：用户判定的是主城位置错，仅动相机属掩盖缺陷、且 `camera_pan(seat)` 仍由字面 `sloc` 派生。③ 直接对 `centerOffset` 取负 / 对 Y 轴翻转后重判主城落点 —— **不采纳为本轮既定方案**：参考对照报告明确「未解释 EI `sloc` 字面坐标与两个初始出生点的对应，亦未澄清 `centerOffset` 符号」，属 `[待核]` 参考缺口，按 §8 回人拍板（`decision-memo.md` Q1）；本轮只落「单源 + 轴向对齐断言」，不臆造翻转方向。④ 拉远相机人工复核 —— 否决：用户 2026-12-09 明确否定（人工确认项）。
- **架构原则 / 分层依赖**：SRP（`sloc` 单一落点来源）、DIP（装配层依赖只读冻结输入，不反向依赖表现层）、唯一状态所有者（表现层不反写 `RtsMatch`）；`w3-client` 装配层内部改动，不越 `CODEBUDDY.md §9` 的 `client-owner` 可写边界，不引入 `w3-core` → 上层反向依赖。

### D2 CPU 回归锁定轴向口径（S2 / R1.1 `[已核]` / R10.5 `[取舍]` / R13.6 `[取舍]` / ADR 0004）

以一条 CPU 回归断言锁定四层同轴：权威单位坐标、地形高度场 / 树 / 金矿的 `origin+(ix,iy)*cell`、`camera_pan(seat)` 焦点、小地图归一化像素，共用同一 WC3 水平 X/Y 坐标系、`tileSize=128` / `WORLD_SCALE=1/64` 缩放、`v=1.0-v` 或 `(height-1-j)` 写入 Y 翻转**至多一次**（参考对照「出生点 3」「小地图 2/3」）；回归含 `CODEBUDDY.md §5` 形态①反向验证（缺陷态单独翻 Y / 平移即验红）与元断言防恒真。该判据取代人工拉远复核，是「位置错了」的可执行验证契约。

- **关联 ADR 0002 / 跨平台确定性影响**：回归是只读 CPU 断言、不持有 / 不写入 `RtsMatch`，不新增权威状态 / 哈希 / 快照字段；纯整数 / 冻结 `SimFixed` 坐标比对，不引入 `f64` 逐帧运算、墙钟或独立随机源，跨平台逐字节一致性口径由既有 golden hash / `determinism.rs` 基线保障；本 change 不得据 CPU 回归声称「跨平台确定性已达成」。
- **备选方案**：① 仅靠真窗口截图人工对齐 —— 否决：用户已否定拉远复核，且人工观感不可作轴向正确性判据。② 逐层各自写独立常量断言、不做跨层对齐 —— 否决：无法发现「某层单独翻 Y」这类本次缺陷根因。③ 把轴向判据写进 `w3-core` 权威状态 / 快照 —— 否决：违反 R10.5 / ADR 0002 §5 表现层只读派生，且会触发三版本号 bump（本轮已拍板不 bump）。
- **架构原则 / 分层依赖**：CARP / 组合式只读断言、LoD（回归只消费公开只读装配产物）、显式失败不静默降级；测试落在 `w3-client` 装配 / 呈现测试层，不把内部 API 改 `pub`（`CODEBUDDY.md §2`）。

### D3 真实小地图底图两级来源与栅格化（S3 / R10.1 `[已核]` / R10.5 `[取舍]` / R13.4 `[已核]` / R13.7 `[取舍]` / ADR 0001）

按参考对照「小地图 1」的两级来源：`minimap_image` 指向的本机合法真实底图优先；缺图时由本机合法导出地形高度场 / `groundTextures` / `TerrainArt/Terrain.yaml` 的 `minimap_color` 实时栅格化为 256×256 RGBA（崖灰 `(128,128,128,255)` / 地表最低 mip 块平均色 / 水深浅 / 不可玩区 `darkened(0.55)` / 写入 Y 翻转 `(height-1-j)` / Nearest 不拉伸），再经既有 `minimap_backdrop(image, grid)` 进入 HUD；`procedural_minimap_backdrop` 仅作显式降级并保留英文结构化日志。栅格化产物 / 导出 PNG / `minimap.json` 一律留玩家本机、不入库（ADR 0001 / `UPSTREAM.md:92`）。

- **关联 ADR 0002 / 跨平台确定性影响**：底图、图标、视口框、迷雾叠加全为表现层只读派生（R10.5 / `rts-command-hud/spec.md`「HUD 只读派生与不改确定性」），MUST NOT 反写 `RtsMatch` / 进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION`（19）快照 / `first_difference()`；栅格化用纯整数颜色与稳定行主序 `iy*width+ix`，不含平台相关浮点累积，故不改变 ADR 0002 跨平台确定性口径（仍待验证、不声称达成）。
- **备选方案**：① 继续 32×32 程序化纯色格底 —— 否决：用户明确「用真地图」（人工确认项），且 `MINIMAP_PROCEDURAL_GRID=32` 的逐格 `rect_filled` 即模糊根因。② 要求导出器产出 `war3mapMap.png` 并提交仓库供 HUD 直接读 —— 否决：MPQ 派生资产入库违反 ADR 0001 / `UPSTREAM.md:92`，且 EI 无 `war3mapMap.blp`（参考缺口①）。③ 栅格化由 `w3-export` 导出期产出 PNG、运行时读本机文件 —— 保留为**备选**：`CODEBUDDY.md §9` owner 表无 `w3-export` 归属、不臆造，登记为 `decision-memo.md` Q3 待拍板；本轮推荐运行时在 `w3-client` 栅格化（单一 owner、零新增产物契约）。④ 改用 `UI/Minimap/` 图标拼贴当地图底 —— 否决：图标是叠加层分类（参考对照「小地图 4」），不能替代地形底图。
- **架构原则 / 分层依赖**：SRP（底图栅格化与迷雾叠加 / 图标分层）、OCP（既有 `minimap_backdrop` 接缝上扩展来源，不重写 HUD 绘制）、DIP（HUD 消费只读栅格化结果）；`w3-client` 呈现层内改动，`w3-core` / `w3-net` 零依赖变化。

### D4 归一化轴、迷雾只读与留边锚的边界（S3 / R10.1 `[已核]` / R10.5 `[取舍]` / R13.6 `[取舍]`）

底图 / 单位点 / 图标 / 视口框 / `draw_fog_overlay` 共用同一归一化轴，与 D2 的四层对齐判据逐项一致；迷雾三态网格 / 已探索层 / 当前可见仍表现层只读。留边（非方图较长边 contain + 居中 pad vs stretch）在参考项目内部口径冲突（`MINIMAP.md:424-425` / `PHASE3.md:174` 与已实现 `:153` 冲突），**不在本轮指定唯一锚**，按 §8 回人拍板（`decision-memo.md` Q2）；推荐按「小地图 3」的 contain + 居中 pad，不混引 stretch。

- **关联 ADR 0002 / 跨平台确定性影响**：`[待核]` 轴向 / 留边数值 MUST NOT 冻结进权威定义（ADR 0001 / 0004 / `rules.design`）；表现层参数改动只影响呈现矩阵与画面构图，不改三版本号 / golden hash；`cargo test -p w3-core --test determinism` 作为零改动回归基线全绿。
- **备选方案**：① 全图 stretch 铺满 256² —— 否决：与参考对照「小地图 3」明确不借鉴的 stretch 口径冲突、且会破坏归一化轴对齐。② 按 `MINIMAP.md:424-425` 与 `PHASE3.md:174` 混引 —— 否决：参考对照报告明定「不得混引」，冲突须指定唯一锚。③ 本轮自行选定 contain + pad 并写成已拍板 —— 否决：无证据项 MUST NOT 写成「用户已确认」（`CODEBUDDY.md §8`），只给推荐 + 依据 + 代价 + 备选。
- **架构原则 / 分层依赖**：ISP（底图 / 图标 / 迷雾各自只读接口，不拼成大结构）、唯一状态所有者、显式失败不静默降级（缺真图显式 `reason=` 日志）；呈现层内部，不越 owner 边界。

### D5 owner 归属与零权威状态边界（ADR 0002 / ADR 0005 / CODEBUDDY.md §9）

按 §9 owner 表如实登记**单一 owner = `client-owner`**（`crates/w3-client/` / `crates/w3-render/`）；`w3-export` 栅格化路径在 §9 表无对应 owner，不臆造，登记为 Q3。一个 change 一个 owner、不同时改多个 owner 的文件；本轮 `spec-steward` 只写 `openspec/`，不碰 Rust 源码 / CI / 权限配置。

- **关联 ADR 0002 / 跨平台确定性影响**：ADR 0002 §1/§5 的「`w3-core` 不反向依赖上层、表现层不反写模拟状态」为硬红线；本轮三版本号 19 / `REPLAY_VERSION` 3 / `W3N1` canonical 约束（ADR 0005 §3）全部不变，proto 不追加 tag、线格式零改动。
- **备选方案**：① 让 `content-owner` 兼做 `w3-export` 栅格化 —— 否决：§9 表 `content-owner` 可写范围仅 `crates/w3-content/`，臆造归属。② 本轮多 owner 并行实施 —— 否决：违反 §8 / §9「一个 change 一个 owner」。
- **架构原则 / 分层依赖**：唯一状态所有者、LoD、最小改动面；`decision-memo.md` 补该归属不改四件套指纹（纪要不在指纹集合内）。

## 参考项目对照

> 按 `docs/references/UPSTREAM.md`「按任务类型的强制参考矩阵」与 `openspec/config.yaml` 的 `rules.design`。本 change 命中 **T3**（`UPSTREAM.md:108`）+ **T5**（`:110`）；**T7 不适用**（`:114` 交叉参考注记明定 T3 / T4 / T5 MUST NOT 参考 `ConcordRTS`）；**T4 / AGPLv3 未命中**（`:109` 把 Melee 动作表语义指向 `godot_warcraft3/docs/design/game/ROADMAP.md` §0 / §2-C）。报告由只读 `reference-researcher` 产出、leader 编排，锚根 `godot_warcraft3`（`UPSTREAM.md:12` 固定提交 `18b7a70`）；本机绝对路径见 `UPSTREAM.md:9-15`，不在本文重复。许可证核对：仅触及 MIT `godot_warcraft3`（与 GPLv3 单向兼容，`ADR 0001:49`），无需按 ADR 0001 复核点重评；`war3mapMap.png` / `.blp`、`minimap.json`、导出 JSON / PNG 一律不入库（`UPSTREAM.md:92`）。参考缺口按触发时机第 5 条（`:122`）回到人拍板、不臆造。

- **出生点 1 → `godot_warcraft3`（MIT）**：项目 / 路径 `docs/design/game/ROADMAP.md:68,81,92,175`、`packages/gameplay/match/melee_bootstrap.gd:26-27,48,142-157,169-185`、`docs/design/game/MELEE_AI.md:15`、`docs/roadmap/ACCEPTANCE_PROGRESS.md:88-89`、`apps/game/app/match/match_bootstrap_module.gd:80,87-90,149`。**借鉴**：`sloc` 即出生点、主城 + 工人于 `sloc` 创建、由 `units.json` 派生、多出生点唯一分配 / 按坐标去重的语义；`typeId=sloc` 单一来源、`collect_slocs` / `available_slocs`。**不借鉴**：GDScript / Godot 实现（MIT 也不复制代码，ADR 0001 只读参考边界）、`MeleeRacePreview` 原创 ID / 数值。**锚**：`UPSTREAM.md:108`（T3）/ `:110`（T5）、上述路径；支撑 D1。
- **出生点 2 → `godot_warcraft3`（MIT）**：项目 / 路径 `docs/design/game/ROADMAP.md:82`、`packages/gameplay/match/melee_bootstrap.gd:6-11,80-89,92-118`。**借鉴**：开局布局清野「半径对齐 WE（常用 1024）」、矿搜索 2560、工人朝矿投影 320 / 间距 64、无矿落出生点南侧的**主城—矿—工人相对判据**。**不借鉴**：把常量当经典已验证值（`ROADMAP.md` §2-B/C 仍 `[ ]`、`:3` 自称「竖切」），本 change 不冻结任何 `[待核]` 数值进权威定义（ADR 0004）。**锚**：`UPSTREAM.md:110`（T5）、`ROADMAP.md:82`；支撑 D1 的「主城落点应邻近起始矿」判据（leader 自测距 12 世界单位 vs 分矿 96）。
- **出生点 3（关键）→ `godot_warcraft3`（MIT）**：项目 / 路径 `packages/map/data/wc3_coords.gd:4,51-62,70-79`、`docs/architecture/MAP_DATA.md:54,72`、`tools/map-parse/src/parsers/w3e.js:84,145-146`、`tools/map-parse/src/parsers/doo-units.js:39-41`。**借鉴**：WC3 X/Y 水平、Z 高度；`tilepoint=centerOffset+(ix,iy)*tileSize` **不翻 y**；行主序 `iy*width+ix`；w3e 单层顺序读数、doo x/y/z 直读不翻转；三层共用同一 WC3 坐标系、`tileSize=128`。**不借鉴**：`WORLD_SCALE=0.01` / Y-up，以 `ADR 0004:24-26`（f64 原样冻结、不平移）为准；Godot `Z=-WC3.Y` 宿主约定不移植。**锚**：`UPSTREAM.md:108`（T3）、`docs/decisions/0004-frozen-coordinates.md:24-26`；支撑 D2 / D4 的轴向口径。
- **出生点 4 → `godot_warcraft3`（MIT）**：项目 / 路径 `docs/design/game/ARCHITECTURE.md:99-101`、`docs/design/game/ROADMAP.md:60,70`、`apps/game/client/hud/game_minimap.gd` 之外的 `apps/game/app/match/match_bootstrap_module.gd:130-133`、`packages/gameplay/match/melee_bootstrap.gd:66`。**借鉴**：相机开局取景由主城世界坐标**单源派生**（`snap_to` / `focus_on_position(hall_world)`）。**不借鉴**：0.35s 表现参数。`UPSTREAM.md:110`（T5）；支撑 D1。
- **小地图 1 → `godot_warcraft3`（MIT）**：项目 / 路径 `docs/design/minimap/MINIMAP.md:1-11`、`packages/map/minimap/minimap_background.gd:3-12`、`apps/game/client/hud/game_minimap.gd:89-99`、`docs/design/minimap/PHASE3.md:46,56-65,293-296`。**借鉴**：底图 `war3mapMap.png` / `.tga` 优先、缺图走实时光栅的**两级来源** + GAME_PREVIEW；官方 256×256 RGBA、`minimap.json canvasSize:256`。**不借鉴**：PNG 入库（MPQ 派生，ADR 0001、`UPSTREAM.md:92`）、`minimap.json` 入库。**锚**：`UPSTREAM.md:108`（T3）/ `:110`（T5）；支撑 D3。
- **小地图 2 → `godot_warcraft3`（MIT）**：项目 / 路径 `docs/design/minimap/PHASE3.md:69-99,131-159`、`docs/design/hivewe/WATER_DEEP_ANALYSIS.md:478-487,548-550,599,617`、`packages/map/minimap/map_minimap_raster.gd:6-14,109-111`、`docs/design/editor/TERRAIN_INCREMENTAL.md:39-41`。**借鉴**：栅格化崖灰 `(128,128,128,255)`、地表 `minimap_color`（最低 mip / 块平均色）、水深浅、不可玩区 `darkened(0.55)`、写入 Y 翻转 `(height-1-j)`。**不借鉴**：HiveWE C++ 代码、`:548-550`「待查 / v2 项」水色（参考缺口①，不臆造）；GDScript 实现不复制（MIT 亦只读）。**锚**：`UPSTREAM.md:108`（T3）；支撑 D3 / D4。
- **小地图 3 → `godot_warcraft3`（MIT）**：项目 / 路径 `docs/design/minimap/PHASE3.md:17,26-37,161-177`、`packages/map/minimap/map_minimap_utils.gd:11-28`、`packages/map/minimap/map_minimap_raster.gd:122-124,140-165`、`docs/design/minimap/MINIMAP.md:423-431`。**借鉴**：实时 1px/tilepoint、Nearest → 256²；UV 北朝上含 `centerOffset`、`v=1.0-v`；非方图较长边 contain + 居中 pad。**不借鉴**：`MINIMAP.md:424-425`、`PHASE3.md:174`（stretch）与已实现 `:153` 冲突，**不得混引**；该冲突即参考缺口④，按 §8 回人拍板（Q2）。**锚**：`UPSTREAM.md:108`（T3）/ `:122`；支撑 D3 / D4。
- **小地图 4 → `godot_warcraft3`（MIT）**：项目 / 路径 `docs/design/minimap/EDITOR_LIVE_FIX.md:4-7`、`docs/design/minimap/SHARED_MINIMAP.md:5-9`、`apps/game/client/hud/game_minimap.gd:3-5,18-25,114-116`、`docs/design/game/HUD.md:190-194`、`docs/data/WC3_ASSET_PATHS.md:209`、`docs/design/minimap/PHASE3.md:19,47-48,101-103,287`、`docs/roadmap/TODO.md:110`。**借鉴**：图标 / 视区框的 `ngol` / `sloc` / `nbmm_icon` / `owner=12` 野怪分类规则（256 WC3 单位内合并）、含 tree 装饰物轻量树林遮罩不改底图；玩家点队伍色、中立黑、原作图标；`UI/MiniMap/` 优先 + 回退的分类口径。**不借鉴**：命名启发式、176 正方形 / FOV 40/50° / HiveWE 不画视区框当原作事实（`EDITOR_LIVE_FIX.md:6-7` 自称「不声称还原」）；图标 PNG 入库（ADR 0001）。**锚**：`UPSTREAM.md:108`（T3）/ `:110`（T5）；支撑 D3 / D4 的叠加层边界。

**明确不借鉴（含许可证理由）**：MIT 但 GDScript / Godot 实现不复制（ADR 0001 只读参考）；`double` 不采用（ADR 0002 / 0004，`rts_kernel_cs` 数值路线，本 change 未命中 T2）；`docs/design/game/FACTION_UNIT_ROSTERS.md` 原创三族单位名 / 数值不作经典复刻；`ConcordRTS`（GPL-3.0-only）RA2/YR 格式与「逐字节一致」自述不作 WC3 事实来源（`UPSTREAM.md:112` T7 / `:114`）；AGPLv3 `WarsmashModEngine` 与 Section 7 未触及（`:109` T4 未命中，`:53` 仅借鉴语义、禁止复制代码）。许可证：`godot_warcraft3` MIT 与 GPLv3 单向兼容（`ADR 0001:49`），无需复核点重评；`war3mapMap.png` / `.blp`、`minimap.json`、导出 JSON / PNG 一律不入库。

**参考缺口（如实登记、回到人拍板、不臆造）**：① 无 `war3mapMap.blp` 读取路径（仅 `.png` / `.tga`），对「EI 无 blp」无裁决；`WATER_DEEP_ANALYSIS.md:548-550` 水色「待查」。② 迷雾叠加无完整实现（`SHARED_MINIMAP.md:11`、`PHASE3.md:312`）。③ 未解释 EI `sloc` 字面坐标与两个初始出生点的对应，亦未澄清 `centerOffset` 符号；是否需 y 翻转或改判主城落点须用户拍板。④ 留边口径内部冲突（小地图 3），须指定唯一锚。处置：Q1 / Q2 / Q3 / Q4 在 `decision-memo.md` 待确认项给「推荐 + 依据 + 代价 + 备选」，`status: pending` 由人拍板，AI 不自行放行（沿用 p8 参考缺口先例）。

## Risks / Trade-offs

- **`sloc` 落点被密林环绕** → `setup.rs:34-60` 原始注释正是为躲避树冠糊屏才偏移（leader 自测 `sloc` 半径 14 内 28 个 doodads）。缓解：D1 落 `sloc` 与 D2 轴向对齐是位置正确性契约，树冠观感属呈现层取景 / 清野判据（参考对照「出生点 2」），不在本轮冻结清野数值；真窗口观感归人工验收、不标通过。
- **轴向口径 `[待核]`** → 是否 y 翻转 / `centerOffset` 符号未获证据，若 apply 阶段擅自选定即成臆造。缓解：D2 只锁「四层同轴、翻转至多一次」，方向由 Q1 拍板；`[待核]` 数值不冻结进权威定义（ADR 0001 / 0004）。
- **真实底图来源与 owner** → `w3-export` 栅格化路径在 §9 表无 owner；若 apply 阶段改走该路径会扩出第二 owner 与新增产物契约。缓解：推荐 `w3-client` 运行时栅格化（D3 ③），Q3 由人拍板；产物一律不入库。
- **零权威状态不等于零回归风险** → 装配层 / 呈现层改动仍可能影响帧 0 命令批与两端同源派生。缓解：`cargo test -p w3-core --test determinism` 零改动回归基线 + `python tools/verify_all.py` 完成判据 + 同源装配 CPU 回归（D2）；三版本号 19 不 bump、golden hash 不重取。
- **真窗口验收未执行** → 本机 wgpu `acquire frame: Outdated` 为已知环境限制，CPU 合成证据 MUST NOT 冒充真窗口人工验收通过。缓解：tasks 8.x 人工清单一律「待人工 / 不标通过」，沿用 `CODEBUDDY.md §9` 与 §14 第 5 条分层证据口径。
- **`file:line` 锚漂移** → 本文与 `decision-memo.md` 的锚成文前逐条只读核实；apply 后行号会漂移。缓解：按 `CODEBUDDY.md §8` 规格锁定与重审，四件套任一 artifact 改动即视为解锁，MUST 同步回查其余三份并重走规格门。
- **规则编号引用不冒充已实现** → 本文引用 `R-x.y` 仅作需求依据与核实状态标注。缓解：按附录三态判定 / §14 第 5 条 / `critic` 清单第 13 项，`decision-memo.md`「## 规则文档同步」给结论、tasks 含核对复选框。

## Migration Plan

无迁移：不新增 / 不改动 `w3-core` 权威状态、命令面、proto、`W3N1` 帧头、快照形状、`first_difference()`；三版本号 19 / `REPLAY_VERSION` 3 不变，旧快照 / 回放 / 包不拒绝；`config.toml.example:21-24` 的 `minimap_image` 仍为可选键、不新增强制配置，既有公开 API / 装配入口签名不变。回滚：仅回退 `w3-client`（及拍板后可能的 `w3-export`）表现层 / 装配层改动，无数据迁移、无版本回退。真实底图栅格化产物留玩家本机、随 `config.toml` 路径读取，不随仓库分发。

## Open Questions

无可在不改动 specs / 方案 / 任务拆分的前提下延后回答的问题。参考缺口 Q1–Q4 会改变方案，按 `openspec instructions tasks` 的约束不烘焙进任务清单，一律登记到 `decision-memo.md` 待确认项由人拍板（`CODEBUDDY.md §8` / `UPSTREAM.md:122`）。
