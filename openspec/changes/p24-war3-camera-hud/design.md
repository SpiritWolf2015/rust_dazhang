# Design — p24-war3-camera-hud

## Context

当前 `crates/w3-render/src/gpu/mod.rs:145-160` 的 `Camera::matrix` 把相机几何写成散落字面量：`eye = (cx + distance*(0.7cos+0.9sin), distance*1.1, cz + distance*(-0.7sin+0.9cos))`、`distance = extent / zoom`、`perspective_rh(0.9, aspect, 1.0, extent*8)`。由此得到俯角 ≈44°、垂直 FOV ≈51.6°；`extent≈258`、`zoom=7` 时 `distance≈36.9`，视野约 100×56 世界单位。`ScreenProjection`（同文件 `:163`）与它共用矩阵，拾取 / 框选 / HUD 屏幕锚没有任何第二套口径，这是本 change 可以只改一处几何的承重前提。

`crates/w3-client/src/hud.rs:1391` 用 `egui::Window::new(...).show(ctx, ...)` 呈现可拖动浮窗，固定占据左侧约 25% 全高；`crates/w3-client/src/app.rs:1024` 的 `GpuContext::new_with_textures` 用整个窗口 `inner_size` 作为渲染尺寸，`aspect` 由 `CameraAction::Resize(width, height)` 按整窗尺寸计算。因此 3D 内容区实际上是「整窗减去左侧浮窗遮挡」，与经典 WC3「底部约 1/4 高 HUD + 顶部细资源条 + 完整内容区」的构图完全不同。

经典相机参数有可引用依据，来源是 MPQ 派生的 `UI/MiscData.txt [Camera]`（只读参考项目本机 `assets/.staging/` 下，被其 `.gitignore` 排除）：`AOA=304,311,318,325,332,339`、`FOV=70`（六档恒定）、`Distance=1650..1100`、`FarZ=5000`、`NearZ=100`；`apps/game/client/camera/rts_camera.gd:8-11,28,361-362` 按 `pitch=AOA−360`（AOA 270 = 竖直俯视、360 = 水平）复刻为六档 Distance / AOA 联动，俯角随档位从 56° 变到 21°。`WarsmashModEngine` 的 `core/src/com/etheller/warsmash/viewer5/handlers/w3x/camera/GameCameraManager.java:109,119,121` 以 `verticalAngle=aoa−270`、`fov=getFov()/2` 半角逐帧构造透视，印证「相机参数读数据、不写死」的语义。**但** `docs/design/game/CAMERA_TRIAL.md:3,7` 明记「尚未完成指定版本 Warcraft III 的同场景实机校准，不宣称 1:1 复刻」，垂直 FOV 50° 是试验值而非从 `FOV=70` 推导的换算；五个只读参考项目都没有「俯角 / FOV / HUD 精确构图与实机画面对齐」的已校准结论。故本 change 只借六档联动**结构**，具体开局档位 / 俯角 / FOV / 底栏占比属 `[待核]`，以用户提供的两张经典截图作视觉 oracle 由人拍板（`config.yaml` 的 `[待核]` 口径），不冻结进权威定义、不冒充已核实事实。

用户提供的两张经典对战画面与本次窗口截图只作会话内视觉对照（ADR 0001：绝不入库、不写入四件套 / ADR / 提交）；`MiscData.txt` 数值属 MPQ 派生资产，同样不入库。本 change 是纯表现层观感收口，不引入玩法规则编号 `R-x.y`。

既有主 spec `3d-rendering` 的 `Interactive camera control` 与 `playable-client` 的 `HUD rendered from read-only view` 的只读契约保持不变；新增 capability `wc3-viewport-parity` 承接视角与布局参数化，避免改写庞大主 spec 正文造成归档后语义退化。

## Goals / Non-Goals

**Goals:**

- 把相机几何 / HUD 布局从散落字面量变成具名表现层常量，结构按经典六档 AOA / FOV / Distance 联动表达；开局档位 / 俯角 / FOV 属 `[待核]`，由视觉 oracle 拍板后写入常量（`spec.md` 的 21°–56° / 50°–70° 区间判据），视野尺度不退化。
- HUD 改为底部固定面板 + 顶部细资源条，3D 内容区按扣除 HUD 后的矩形计算 `aspect` 与渲染视区。
- 重标既有呈现验收基线并提供形态①反向验证；`w3-core` 零改动、门禁全绿。

**Non-Goals:**

- 不做玩法规则、单位 / 建筑 / 资源 / 英雄 / 道具 / 野怪 / 联机 / 回放语义变更，不改 `WC3-MELEE-RULES.md` 的 `R-x.y` 条文。
- 不引入通用游戏引擎、不新增 Cargo 依赖、不改 `Cargo.lock`。
- 不做像素级 UI 皮肤 / 字体 / 图标复刻（长期目标范畴），只做视区划分与面板位置。
- 不声称跨平台确定性因本 change 达成；不把离屏截图冒充真窗口人工验收。
- 不复制只读参考项目代码、不引入其资产 / 数值 / 格式作为 WC3 事实（`ConcordRTS` 尤其不得用 RA2/YR 专属数值）。

## Decisions

### D1 相机几何具名常量与经典六档联动结构

把水平方向系数、高度系数、垂直 FOV、`distance` 与 `zoom` 的映射抽为 `w3-render` 内具名常量，结构按 `MiscData.txt [Camera]` 的六档 AOA / FOV / Distance / NearZ / FarZ 联动表达（`pitch=AOA−360` → 俯角 21°–56°，FOV 落在 50°–70° 区间）；开局档位由视觉 oracle 拍板后写入常量，`distance` 同步重标使 target 平面可视宽度维持约 100 世界单位。常量只参与 `glam::Mat4` 推导，是纯 `f32` 表现层参数，MPQ 派生数值不入库。

- 备选①：只调 `initial_zoom` / `initial_pan` 不动矩阵 → 否决：俯角与透视由矩阵常量决定，调 zoom 只改尺度不改镜头感（`crates/w3-render/src/gpu/mod.rs:149-158`）。
- 备选②：改用正交投影 → 否决：会破坏 `ScreenProjection` 既有透视反投影与全部投影测试基线；`WarsmashModEngine` 亦为世界相机 perspective、HUD 才用 OrthographicCamera（`core/src/com/etheller/warsmash/WarsmashGdxMapScreen.java:154,165`）。
- 备选③：把「俯角 60° / FOV 0.6 rad」当已核实经典事实写死 → 否决：经典俯角随六档变化、FOV 数据源为 70°、50° 是试验值，且 `CAMERA_TRIAL.md:3` 明确未实机校准；按参考缺口回到人拍板。
- ADR 0002 关联：常量不进入权威状态 / 哈希 / 快照；矩阵仍是纯函数、不含墙钟 / 刷新率 / 随机源。跨平台确定性待验证项不因本 change 声称达成。

### D2 ScreenProjection 同源与验收基线重标

`Camera::matrix` 与 `ScreenProjection::new` 继续共用同一组参数；重标 `gpu/mod.rs` 的 zoom 1.5 / 1.75 矩阵断言、`scene_tests.rs` 投影测试、`render_probe` 离屏基线与相机操作回归，并新增「俯角 / FOV 常量可复算」的 CPU 判据。

- 备选：为拾取另写一套正交近似 → 否决：违反 `playable-client` 的 `Single presentation pipeline seam` 与 `gpu/mod.rs:163-169` 的同源口径（该注释明记「渲染透视斜视投影 / 拾取线性正交映射」两套口径造成的错位）；`scene.rs:1139-1141` 另记「四面体固定平面估算 vs 真实 glTF 顶点」的选框错位，二者都说明不得引入第二套投影。
- ADR 0002 关联：验收基线是呈现层数值断言，改动不涉及 `w3-core`；`cargo test -p w3-core --test determinism` 仍 MUST 全绿。

### D3 底部固定 HUD + 顶部资源条与内容区视区

把 `hud.rs` 的 `egui::Window` 浮窗改为 `egui::TopBottomPanel`（底部约 1/4 高、顶部细条）或等价固定区域布局；`app.rs` 用「整窗尺寸扣除 HUD 区域」得到内容区尺寸，据此设置 `aspect` 与 `GpuContext` 渲染目标。既有 `i18n` 中文文案键复用，不新增文案语义。

- 备选①：保留浮窗但设 `default_pos` 移到底部 → 否决：浮动 / 可拖动仍会破坏视区划分，且 `Resize` 无法稳定推导内容区。
- 备选②：直接在 shader 里做视口偏移（viewport） → 否决：会让 `ScreenProjection` 的宽高口径与 GPU 视口不一致，成本高、收益仅为少改一处 `aspect`。
- ADR 0002 关联：HUD 布局参数与内容区尺寸是表现层 `f32`，`Resize` 只改 `aspect` 与交换链、MUST NOT 触发 `step()`（`3d-rendering` 的 `窗口尺寸变化` Scenario）。

### D4 初始视角与背景色

重设 `examples/melee.rs` / `examples/lan_melee.rs` 的 `initial_zoom` / `initial_pan`，对准玩家 0 出生点附近的己方主基地并朝地图内侧偏（对照 `local_data/maps/echoisles/units.yaml` 的 `sloc` 坐标，仅本机导出数据、不入库）；`CLEAR_COLOR` 改为暗色，避免地图外露出亮蓝天幕。

- 备选：用 `ClosureLayout` 运行时派生 pan → 否决：`lan_melee` 启动期视图为空、不预派生布局（p23 D6 诚实边界），且会引入与权威 `EntityId` 关联的表现层耦合。
- ADR 0002 关联：初始视角是 `CameraState::set_initial_view` 的直接赋值，纯表现层；背景色不参与顶点 / 哈希。

### D5 表现层只读边界

相机位姿、常量、初始视角、背景色、HUD 布局参数 MUST NOT 反写 `RtsMatch`、进 FNV-1a 状态哈希或 `SNAPSHOT_VERSION` 快照 / `first_difference()`；`w3-core` 零改动且不反向依赖表现层 crate。所有决策都不新增权威状态字段，因此无需 bump 快照版本。

- ADR 0002 关联：§1 整数数学 / §5 分层依赖 / §6 哈希字段集合与快照头布局不变；`cargo test -p w3-core --test determinism` 为硬门禁。

### D6 参考缺口与合规边界

经典 WC3 相机**参数来源**有公开依据（C10），但**与实机画面对齐的校准结论**是参考缺口：五项目均无已校准的俯角 / FOV / HUD 精确构图比例。本 change 的取值依据限定为「`MiscData.txt` 六档结构语义 + 既有代码常量复算 + 用户提供的视觉对照 + 可复现的 CPU 区间判据」，具体开局档位由人拍板；不冒充已核实事实、不用 `ConcordRTS` 的 RA2/YR 数值当 WC3 事实、不宣称 1:1 复刻。两张参考截图、`MiscData.txt` 与窗口截图绝不写入仓库。

- ADR 0001 关联：零代码复制、零新增依赖、零资产入库；ADR 0001 复核点无需重评（结论止于设计语义 / 结构判据，不动 AGPLv3 代码与 Java / LibGDX 依赖）。

## 参考项目对照

命中任务类型：**主 T5**（`UPSTREAM.md:110`）；**受限交叉 T4**（仅 FDF / UI 帧格式语义，`:109`）与 **T7**（仅表现层分离 / 离屏验收方法论，`:112`，且 `:114` 明记 T3/T4/T5 MUST NOT 以 ConcordRTS 为参考）；T1 / T2 / T3 / T6 不命中（`:106,107,108,111`）。触发成文依据 `UPSTREAM.md:118-121`。

| 项目 / 许可证 | 路径 / 锚 | 借鉴 | 明确不借鉴 |
|---|---|---|---|
| `godot_warcraft3` MIT | `assets/.staging/wc3-assets/UI/MiscData.txt:60-70`；`apps/game/client/camera/rts_camera.gd:5,8-11,28,40,361-362`；`docs/design/game/CAMERA_TRIAL.md:3,7,23-27`；`docs/design/game/HUD.md:13,15-20,29-42`、`HUD_LAYOUT_REDESIGN.md:41-54,63,67,129,142`、`UI_FRAMEWORK.md:14,17,43-47` | 六档 AOA/FOV/Distance 联动结构、`AOA→pitch` 语义、世界透视 vs HUD 视口分层、底部三分栏 / 顶资源条分区与底栏占比 ≤26% 判据、独立 SubViewport 冻结战场出 before/after 的离屏对照方法论 | 数值不入库（`.staging` 属 MPQ 派生资产被 gitignore，`UPSTREAM.md:92`）；FOV 50° 为试验值非 WC3 换算；AOE4 向原创 HUD 布局与 224/1148 设计逻辑像素（`:65` 标「待实机校准」）、原创三族单位名 / 数值（`UPSTREAM.md:110`） |
| `WarsmashModEngine` AGPLv3 | 以下 Java 锚均相对 `core/src/com/etheller/warsmash/`：`WarsmashGdxMapScreen.java:115-125,154,165`、`viewer5/Camera.java:123-124`、`viewer5/handlers/w3x/camera/GameCameraManager.java:109,119,121`；另 `resources/Scripts/melee.jui` globals | 从 `miscData.get("Camera")` 构造 6 个 CameraPreset（AOA/FOV/Rotation/Distance/FarZ/NearZ/Height）的参数读数据语义、`verticalAngle=aoa−270`、`fov=getFov()/2` 半角、HUD 用 OrthographicCamera + ExtendViewport 4:3 与世界相机分离、CONSOLE_UI / RESOURCE_BAR / UNIT_PORTRAIT / SIMPLE_INFO_PANEL_UNIT_DETAIL 帧名分区 | AGPLv3 零代码复制、不引入 Java / LibGDX 依赖（`UPSTREAM.md:53,109`）；若结论需要代码须按 ADR 0001 复核点重评（`ADR 0001:66-73`） |
| `ConcordRTS` GPL-3.0-only | `README.md@32ab245:22,25`、`API.md:814,917,938` | 仅 T7 方法论：完整游戏与无窗口入口共享同一套模拟 / 命令 / 保存恢复、离屏入口共用资源准备、SoftwareFrame / FrameBackendOptions 不含原生窗口句柄 | RA2/YR 专属格式 / 规则 / 数值 / 键位 / 2D 等距绝不作 WC3 事实（`UPSTREAM.md:36,54,112`）；README 自述「逐字节一致 / 完成 N 项」不当本项目已验证事实；不声称跨平台确定性达成 |
| `vera20k` GPLv3 + Section 7 | `docs/de/gui-library-api.md:13` | 仅确认其为 RA2 侧栏 HUD，说明「侧栏」不是 WC3 事实来源 | Section 7 边界：仅真复制代码时才进入（`UPSTREAM.md:106`），本 change 不涉及 |
| `rts_kernel_cs` MIT | `docs` + `src` 内 camera / fov / hud / viewport 零命中 | 无 | 不作为相机 / HUD 事实来源 |

**参考缺口**：五项目均无「经典 WC3 对战画面 HUD 精确构图比例 / 俯角 / FOV 与实机画面一致」的已校准结论（godot HUD 为 AOE4 向原创、相机为试验值；Warsmash 只给格式 / 语义；ConcordRTS 为 RA2/YR；vera20k 为 RA2 侧栏；rts_kernel_cs 零命中）。目标开局档位 / 俯角 / FOV / 底栏占比须以用户 War3 截图作视觉 oracle 由人拍板；`MiscData.txt` 数值属 MPQ 派生资产、不入库（ADR 0001）。

## Risks / Trade-offs

- **既有验收基线大面积重标**：`Camera::matrix` 默认参数会变，`gpu/mod.rs` / `scene_tests.rs` / `render_probe` 的数值断言需同步更新；代价是改动面跨 `w3-render` 与 `w3-client`，收益是消除「渲染与拾取两套口径」的历史风险。
- **参数来源有据、实机校准缺位**：`MiscData.txt` 六档 / `FOV=70` 是数据源，`CAMERA_TRIAL.md:3,7` 明记未实机校准且 50° 是试验值；开局档位 / 俯角 / FOV / 底栏占比属 `[待核]` 视觉对照参数，冻结在表现层常量而非权威定义，真窗口观感仍归人工验收，不冒充 1:1 复刻。
- **HUD 浮窗转固定面板**：`hud.rs` 的 `egui::Window` 与 `app.rs` 的视区计算同时改，需保证选族 overlay（`hud.rs:1856`）等特殊窗口不被布局变更破坏。
- **两个联机窗口叠放**：`tools/lan_smoke.py` 同机拉起两个窗口时截图会重叠，构图对比须以单窗口 / 离屏图为准，不以叠放截图判定 HUD。
- **不声称跨平台确定性达成**：macOS / 其它 CPU 架构 / rustc 版本仍属待验证项（ADR 0002 复核记录）。
