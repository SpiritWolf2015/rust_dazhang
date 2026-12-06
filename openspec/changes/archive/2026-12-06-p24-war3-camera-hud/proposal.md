# p24-war3-camera-hud — WC3 经典相机视角与 HUD 构图对齐

## Why

用户 2026-12-05 提供两张自行检索的 War3 实际对战画面（`target/war3-01.jpg`、`target/war3-02.png`，仅作视觉参考、不入库）与本次 `lan_melee` 窗口截图（`target/Snipaste_2026-12-05_17-25-25.png`），明确判定：「现在本项目的 exe 运行的相机位置、镜头感完全错误，跟 war3 完全不一致」。这不是贴图问题（同一轮已确认树贴图生效），而是**相机几何与 HUD 构图**两层与经典 WC3 观感不符：

- `crates/w3-render/src/gpu/mod.rs:145-160` 的 `Camera::matrix` 生成俯角 ≈44°、垂直 FOV ≈51.6° 的斜视透视，且是散落字面量；经典参数体系是 MPQ 派生 `UI/MiscData.txt [Camera]` 的**六档联动**（`AOA=304..339` → 俯角 56°→21°、`FOV=70`、`Distance=1650..1100`、`NearZ=100` / `FarZ=5000`），既有只读参考项目 `apps/game/client/camera/rts_camera.gd:8-11,28` 按 `pitch=AOA−360` 复刻该结构。当前实现既无档位语义、开局俯角也不落在经典区间端点，树呈侧面轮廓而非俯视树冠。
- 开局 `initial_pan=[-72,34]` 落在森林边缘，未按经典开局焦点（己方主基地 + 农民簇）取景，画面被树与草地填满、看不到建筑与单位；低俯角下还会越过地图边界露出 `CLEAR_COLOR=(0.02,0.03,0.06)` 的深蓝背景。
- `crates/w3-client/src/hud.rs:1391` 用 `egui::Window` 浮窗占左侧约 25% 全高；War3 参考图是底部约 1/4 高的固定命令卡 / 小地图 / 肖像面板 + 顶部细资源条，4:3 或 16:9 内容区完整。
- 可玩入口 `examples/melee.rs` / `examples/lan_melee.rs` 的 `initial_zoom=7.0`、`initial_pan=[-72,34]` 只对准玩家 0 出生点附近，未按 War3 开局焦点（己方主基地 + 农民簇）与内容区视区重标。

本 change 属 1.0 目标迭代的表现层观感收口（长期目标为像素级复刻 War3），不改玩法规则、不动 `w3-core`、不新增依赖、不入库资产。相应对齐 ADR 0001（资产与法律）、ADR 0002（确定性契约、表现层只读）、ADR 0003（1.0 范围）、ADR 0005（呈现管线唯一接缝）；阶段为 P0–P6 已归档、p22/p23 之后的 1.0 迭代。

## What Changes

- 把 `Camera::matrix` 的水平 / 高度方向系数、垂直 FOV、`distance` 与 `zoom` 的映射抽为**显式命名的表现层常量**，按经典 `MiscData.txt [Camera]` 的六档 AOA / FOV / Distance / NearZ / FarZ **联动结构**参数化（只借结构语义、数值不入库、不冒充已实机校准）；开局档位 / 俯角 / FOV / 底栏占比属 `[待核]` 表现层参数，以用户提供的经典截图作视觉 oracle 由人拍板（见 `decision-memo.md` 待确认项）。重标 `distance` 使开局视野宽度维持约 100 世界单位（与 `crates/w3-client/src/camera.rs:18-22` 的既有视野口径一致）。
- `ScreenProjection`（`crates/w3-render/src/gpu/mod.rs:163`）与 `Camera::matrix` 继续共用同一组参数/矩阵，拾取、框选、HUD 屏幕锚 MUST NOT 出现第二套口径。
- 重设 `initial_zoom` / `initial_pan` 对准己方主基地并朝地图内侧偏；`CLEAR_COLOR` 改为与经典边界观感一致的暗色，避免地图外露出亮蓝天幕。
- HUD 从可拖动 `egui::Window` 浮窗改为**底部固定面板 + 顶部细资源条**；视区按「内容区」（窗口高扣除底部 HUD 与顶部条）计算 `aspect` 与渲染目标，使 3D 画面构图与 War3 内容区对齐。既有 `i18n` 中文文案键复用，不新增文案语义。
- 重标既有呈现验收基线：`gpu/mod.rs` 的 zoom 1.5 / 1.75 矩阵断言、`scene_tests.rs` 的投影测试、`render_probe` 离屏基线、相机操作回归；新增反向验证（改坏验红）证明新视角判据在缺陷态会失败。
- 全部为 `f32` / `f64` 表现层状态与纯函数矩阵推导，MUST NOT 反写 `RtsMatch`、进 FNV-1a 状态哈希或 `SNAPSHOT_VERSION` 快照；`w3-core` 零改动。

## Capabilities

### New Capabilities

- `wc3-viewport-parity`: WC3 经典斜俯视相机几何、视区与 HUD 构图的呈现层契约，以及表现层只读 / 验收基线要求。

### Modified Capabilities

（无。既有 `3d-rendering` 的 `Interactive camera control` 与 `playable-client` 的 `HUD rendered from read-only view` 只读契约不变，本 change 以新增 capability 承接视角与布局参数化要求，避免改写庞大主 spec 正文造成归档后语义退化。）

## Impact

- 可写范围：`crates/w3-render/src/gpu/mod.rs`（`Camera` / `ScreenProjection` / `CLEAR_COLOR` 及其测试）、`crates/w3-client/src/camera.rs`、`crates/w3-client/src/hud.rs`、`crates/w3-client/src/app.rs`、`crates/w3-client/examples/melee.rs` 与 `examples/lan_melee.rs`、`crates/w3-render/src/scene_tests.rs`、`crates/w3-client/examples/render_probe.rs`、相关回归测试。
- `w3-core` / `w3-content` / `w3-app` / `w3-net` / `w3-relay` 零改动；`Cargo.toml` 零新增依赖；`Cargo.lock` 不变。
- `openspec/specs/` 主 specs 仅在归档时新增 `wc3-viewport-parity`；本 change 不改任何既有主 spec。
- 既有离屏 / 呈现验收的数值基线需重标，属预期影响；`cargo test --workspace`、`cargo fmt --all -- --check` 与 `python tools/verify_all.py` 仍 MUST 全绿。
- 资产与法律：两张 War3 参考截图与本次 exe 截图只作会话内视觉对照，绝不写入仓库文档 / 四件套 / ADR / 提交（ADR 0001、`CODEBUDDY.md §6`）。
- 确定性：`Camera::matrix` 默认参数（pan 零 / zoom 1 / yaw 0）的 P3 验收口径会随本 change 重标，但矩阵仍只消费表现层参数，不触碰权威状态（ADR 0002 §1、§5）。
