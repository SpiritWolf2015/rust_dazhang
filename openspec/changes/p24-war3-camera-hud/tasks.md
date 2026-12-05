# Tasks

## 1. 相机几何参数化与既有基线重标

- [x] 1.1 在 `crates/w3-render/src/gpu/mod.rs` 抽出具名常量（水平方向系数、高度系数、垂直 FOV、`distance`/`zoom` 映射），按经典六档 AOA / FOV / Distance / NearZ / FarZ 联动结构参数化；开局档位 / 俯角 / FOV 按规格门拍板值写入常量（俯角 21°–56°、FOV 50°–70° 区间），保持开局视野宽度约 100 世界单位；`Camera::matrix` 与 `ScreenProjection` 继续共用同一组参数
- [x] 1.2 重标 `gpu/mod.rs` 中 zoom 1.5 / 1.75 的矩阵断言与 `scene_tests.rs` 的投影测试基线，并新增「俯角 / FOV 常量可复算」的 CPU 判据测试
- [x] 1.3 跑 `cargo test -p w3-render` 与 `cargo fmt --all -- --check`，确认矩阵与拾取口径同源、无第二套投影

## 2. 内容区视区与底部 HUD 构图

- [ ] 2.1 把 `crates/w3-client/src/hud.rs` 的可拖动 `egui::Window` 主面板改为底部固定面板 + 顶部细资源条（复用既有 `i18n` 中文文案键），保持 `HudModel` 只读派生与选族 overlay 不退化
- [ ] 2.2 在 `crates/w3-client/src/app.rs` 按「整窗扣除底部 HUD 与顶部条」计算内容区尺寸，据此设置 `aspect` 与 `GpuContext` 渲染目标；`Resize` 仍只改 `aspect` 与交换链、不触发 `step()`
- [ ] 2.3 新增 HUD 布局 / 内容区视区的 CPU 判据回归，覆盖 16:9 与 4:3 两种逻辑尺寸，断言命令卡 / 小地图 / 肖像位于底部区域、3D 内容区不被左侧全高浮窗覆盖；并显式断言 `CameraAction::Resize` 不触发 `step()`、帧号与 `compute_state_hash()` 不变（承接 `spec.md` 的「视区随窗口尺寸变化」THEN）

## 3. 初始视角、背景色与可玩入口接线

- [ ] 3.1 重设 `examples/melee.rs` 与 `examples/lan_melee.rs` 的 `initial_zoom` / `initial_pan`，对准己方主基地并朝地图内侧偏；`CLEAR_COLOR` 改为暗色，两者都是纯表现层参数
- [ ] 3.2 同步 `crates/w3-client/src/camera.rs` 的视野口径注释与 `set_initial_view` 回归，确认 clamp 上下限与开局取景一致
- [ ] 3.3 更新 `examples/render_probe.rs` 的离屏基线参数，跑一次离屏渲染出对照图（只作本机诊断、不入库），确认树冠呈俯视轮廓、地图边界外背景不成为画面主体

## 4. 反向验证、规则文档同步与收尾

- [ ] 4.1 反向验证（改坏验红）：临时把俯角 / FOV 常量改回旧值、把 HUD 布局判据改回浮窗形态，保留缺陷态失败与正式态通过的命令输出，字节级恢复后复跑对应回归
- [ ] 4.2 跑 `cargo test -p w3-core --test determinism -- --nocapture`、`cargo test --workspace`、`cargo fmt --all -- --check`、`python tools/check_encoding.py`、`python tools/check_source_conventions.py`、`python tools/check_code_budget.py` 与 `CARGO_BUILD_JOBS=1 python tools/verify_all.py`；保留「相机操作前后逐帧 `compute_state_hash()` / `capture_snapshot()` 字节一致」的 CPU 对比输出，承接 `spec.md` 的「视角操作不改确定性」THEN
- [ ] 4.3 规则文档同步核对：本 change 为表现层观感契约、不触及 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 参考项目数量，在 `decision-memo.md` 的「## 规则文档同步」小节写明无需同步的依据
- [ ] 4.4 派 `critic` 代码门全清单复核，登记 `blocker` / `residual`，把离屏对照、改坏验红与门禁输出写入 `decision-memo.md` 的「## 实施证据」；真窗口观感 / 跨机 LAN / 打完一局验收归人工，不标通过
- [ ] 4.5 勾选 4.1–4.4 后做本地中文提交；push / CI 双平台 / archive 归人工（`CODEBUDDY.md §4`）
