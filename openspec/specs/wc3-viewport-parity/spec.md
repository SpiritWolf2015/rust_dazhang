# wc3-viewport-parity Specification

## Purpose

本规范定义可玩窗口的经典 WC3 斜俯视相机几何、内容区视区与底部 HUD 构图的呈现层契约，使画面观感与经典对战画面一致，同时保证相机 / 布局状态仍是纯表现层只读派生、不触碰权威模拟确定性。

> 相关 ADR：ADR 0001（资产与法律）、ADR 0002（确定性契约）、ADR 0003（1.0 范围）、ADR 0005（呈现管线唯一接缝）。本 capability 为表现层观感契约，不引入 `WC3-MELEE-RULES.md` 的 `R-x.y` 玩法规则断言。

## Requirements

### Requirement: 经典六档相机参数化

`w3-render::Camera::matrix` SHALL 用显式命名的表现层常量表达经典 `UI/MiscData.txt [Camera]` 的六档联动结构（AOA → 俯角、FOV、Distance、NearZ / FarZ），并把 `distance` / `zoom` 映射到该结构；俯角 MUST 落在经典 21°–56° 区间、垂直 FOV MUST 落在 35°–70° 区间（35° 为 Warsmash 垂直全角语义、50° 试验值、70° 数据源值，非实机校准结论）。开局档位 / 具体俯角 / FOV 属 `[待核]` 表现层参数，MUST 以视觉 oracle 由人拍板后写入常量，不冒充已核实经典事实、MUST NOT 把 MPQ 派生数值写入仓库。开局视野宽度 SHALL 由眼距 / 模型显示尺度 / 纹理平铺尺度联动校准到经典内容区同量级（`crates/w3-render/src/gpu/mod.rs:119-120`），MUST NOT 因单独收窄 FOV 而过度放大模型或使纹理显粗；参数 MUST NOT 由墙钟 / 刷新率 / 权威状态推导。

#### Scenario: 六档语义与区间判据

- **WHEN** 以默认可玩入口参数构造 `Camera::matrix` 并对同一地形生成 MVP
- **THEN** 俯角 / FOV 由具名常量给出而非散落字面量、复算值分别落在 21°–56° 与 35°–70°（35° 为允许下界），且常量结构可表达六档 AOA / FOV / Distance 联动；CPU 断言直接读取常量并复算夹角，缺常量或把下界收窄回 50° 即失败；该常量为 `f32` 表现层状态，本 change 无新增权威状态、不进入 FNV-1a 状态哈希与 `SNAPSHOT_VERSION` 定义的快照

#### Scenario: 视野尺度不退化

- **WHEN** 在同一 `zoom` 与内容区 `aspect` 下对比改造前后 target 平面的可视世界宽度、模型显示尺度与纹理平铺尺度
- **THEN** 水平视野与经典内容区同量级（不因收窄 FOV 而把画面压成特写、也不放大成全图俯瞰），眼距 / 模型显示尺度 / 纹理平铺尺度 MUST 由同一组具名常量联动校准、不因单独把 FOV 常量改到 35° 而过度放大模型或使纹理显粗，且 `ScreenProjection` 与 `Camera::matrix` 由同一组参数构造、框选与拾取不出现第二套投影口径

### Requirement: 内容区视区与底部 HUD 构图

可玩窗口 SHALL 把 HUD 呈现为**底部固定面板 + 顶部细资源条**，而非左侧全高可拖动浮窗；3D 内容区 SHALL 按扣除底部 HUD 与顶部条后的矩形计算 `aspect` 与渲染视区，使画面构图与经典对战画面一致。既有 `i18n` 中文文案键 SHALL 复用，UI 文本 MUST NOT 进日志 / 权威状态 / 状态哈希。

#### Scenario: HUD 固定在底部与顶部

- **WHEN** 窗口以 16:9 或 4:3 逻辑尺寸启动并完成一次 egui 布局
- **THEN** 命令卡 / 小地图 / 肖像位于底部约 1/4 高的固定区域、资源信息位于顶部细条，3D 内容区不被左侧全高浮窗覆盖；`HudModel` 仍只消费只读视图 / 快照 / 事件（`playable-client` 的 `HUD rendered from read-only view` 契约不变）

#### Scenario: 视区随窗口尺寸变化

- **WHEN** `WindowEvent::Resized` 到达或 HUD 高度参数变化
- **THEN** 仅更新内容区 `aspect` 与交换链尺寸，`step()` 不被触发、帧号与状态哈希不变；`ScreenProjection` 仍与当前 `Camera::matrix` 同源

### Requirement: 相机与布局状态保持表现层只读

相机位姿、俯角 / FOV 常量、初始视角、背景色与 HUD 布局参数 SHALL 是 `f32` / `f64` 表现层状态或纯函数常量，MUST NOT 反写 `RtsMatch`、进入 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()`；`w3-core` SHALL 保持零改动且不反向依赖表现层 crate（ADR 0002 §1、§5）。

#### Scenario: 视角操作不改确定性

- **WHEN** 玩家在改造后的相机上连续平移 / 缩放 / 旋转并推进若干逻辑帧
- **THEN** 逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节和未操作相机的实例一致，且 `crates/w3-core/tests/determinism.rs` 全绿

#### Scenario: 背景色与初始视角为表现层参数

- **WHEN** 修改 `CLEAR_COLOR` 或可玩入口的 `initial_zoom` / `initial_pan`
- **THEN** 只影响呈现矩阵与画面构图，不改动任何权威状态字段、不改三版本号、不改 golden hash

### Requirement: 视角判据与反向验证

改造 MUST 同步重标既有呈现验收基线（`gpu/mod.rs` 的 zoom 矩阵断言、`scene_tests.rs` 投影测试、`render_probe` 离屏基线、相机操作回归），并 SHALL 提供可执行的 CPU 判据证明「经典俯角 / 弱透视 / 底部 HUD 构图」在缺陷态会失败、修复后通过（CODEBUDDY.md §5 形态①）。离屏对照图只作本机诊断证据、不入库。

#### Scenario: 改坏验红

- **WHEN** 在测试内把俯角 / FOV 常量改回旧值，或把 HUD 布局判据改回浮窗形态
- **THEN** 对应视角 / 布局判据返回失败，恢复正式态后通过；元断言防止判据退化为恒真

#### Scenario: 全量门禁与离屏对照

- **WHEN** 收尾执行 `cargo fmt --all -- --check`、`cargo test --workspace`、`python tools/scripts/verify_all.py` 与 `render_probe` 离屏渲染
- **THEN** 门禁全绿、指纹不漂移，离屏图显示俯视树冠与完整内容区构图；真窗口观感仍归人工验收，不冒充已达成
