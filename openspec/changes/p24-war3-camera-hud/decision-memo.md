# 决策纪要 — `p24-war3-camera-hud`

> 取料纪律：基于仓库 artifacts 回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产或本机绝对路径。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 相机几何由 `Camera::matrix` 的散落字面量决定：水平 `(0.7,0.9)`、高度 `1.1`、FOV `0.9`、`distance=extent/zoom`，复算俯角 ≈44°、垂直 FOV ≈51.6° | `crates/w3-render/src/gpu/mod.rs:145-160` |
| C2 | `ScreenProjection` 与 `Camera::matrix` 共用矩阵 / 参数，注释明记「渲染透视斜视投影 / 拾取线性正交映射」两套口径造成错位，故 MUST NOT 引入第二套投影口径 | 主锚 `crates/w3-render/src/gpu/mod.rs:163-169`；`crates/w3-render/src/scene.rs:1139-1141` 另记「四面体固定平面估算 vs 真实 glTF 顶点」的选框错位（不同问题） |
| C3 | HUD 主面板是 `egui::Window` 可拖动浮窗，占据左侧约 25% 全高 | `crates/w3-client/src/hud.rs:1391` |
| C4 | `GpuContext::new_with_textures` 用整窗 `inner_size` 作渲染尺寸，`aspect` 由 `Resize(width,height)` 按整窗推导 | `crates/w3-client/src/app.rs:1024`、`crates/w3-client/src/camera.rs:102-107` |
| C5 | 既有视野口径：`extent≈258`、`distance=extent/zoom`、`zoom=7` 时约 100×56 世界单位；`MIN_ZOOM=0.25` / `MAX_ZOOM=20` | `crates/w3-client/src/camera.rs:18-24` |
| C6 | 两个可玩入口用 `initial_zoom=7.0`、`initial_pan=[-72,34]`，仅近似玩家 0 出生点 | `crates/w3-client/examples/melee.rs:125-126`、`crates/w3-client/examples/lan_melee.rs:152-153`；`local_data/maps/echoisles/units.yaml` 的 `sloc` 记录（本机导出、不入库） |
| C7 | 场景 Clear 背景色为 `(0.02,0.03,0.06)` 深蓝，低俯角下地图边界外可见 | `crates/w3-render/src/gpu/mod.rs:36-41` |
| C8 | 相机 / HUD / 窗口尺寸一律是表现层状态，不进 FNV-1a 哈希或 `SNAPSHOT_VERSION` 快照；`w3-core` 零改动 | `openspec/specs/playable-client/spec.md` 的 `Client state stays non-authoritative`、`CODEBUDDY.md §5`、ADR 0002 |
| C9 | 玩法规则唯一权威是 `docs/references/WC3-MELEE-RULES.md`；本 change 为表现层观感契约，不改 `R-x.y` 条文 | `docs/references/WC3-MELEE-RULES.md §14`、`CODEBUDDY.md §9` |
| C10 | 经典相机参数有公开来源但无实机校准：`UI/MiscData.txt [Camera]` 的 `AOA=304..339` / `FOV=70` / `Distance=1650..1100` / `FarZ=5000` / `NearZ=100`，godot 按 `pitch=AOA−360` 复刻六档（俯角 56°→21°）；`CAMERA_TRIAL.md:3,7` 明记「尚未完成同场景实机校准，不宣称 1:1 复刻」、FOV 50° 是试验值 | 只读参考项目 `godot_warcraft3/assets/.staging/wc3-assets/UI/MiscData.txt:60-70`、`apps/game/client/camera/rts_camera.gd:8-11,28,361-362`、`docs/design/game/CAMERA_TRIAL.md:3,7`；`reference-researcher` 2026-12-05 对照报告结论 1–2 |
| C11 | T5 主、T4/T7 受限交叉，T1/T2/T3/T6 不命中；`## 参考项目对照` 与 critic 第 12 项为强制 | `docs/references/UPSTREAM.md:106-112,118-121`、`openspec/config.yaml` 的 `rules.design` |

## 拍板决策（含被否备选与理由）

- **P1 走完整 OpenSpec 新建 change，并把相机几何与 HUD 布局一起改造**。锚：用户 2026-12-05 会话经 `AskUserQuestion` 拍板「完整 OpenSpec 新建 change（推荐）」+「相机 + HUD 一起（推荐）」。被否：①「先做最小参数试点」不走规格流程（用户选完整流程）；②「只登记为已知限制」（用户明确要迭代改造）；③「只改相机几何」不动 HUD（用户选一起改，因 War3 构图一半由底部 HUD 决定）。
- **P2（spec 方案取舍，非用户拍板）用新增 capability `wc3-viewport-parity` 承接契约，不改既有主 spec 正文**。锚：本 change `proposal.md` 的 Capabilities 与 `design.md` Context（自引，非用户拍板记录；P1 才是 `AskUserQuestion` 拍板）。被否：MODIFIED `3d-rendering` / `playable-client` 的庞大 requirement 正文（归档后会整条替换主 spec，易造成语义退化）。
- **P3 开局取景口径：俯角 56° + FOV 50° + 底栏占比 25%**。锚：2026-12-05 会话 `AskUserQuestion` 拍板「俯角 56° + FOV 50° + 底栏 25%（推荐）」，批准记录见「## 规格门」。被否：①「俯角 56° + FOV 70°（数据源值）」透视更强、与参考图弱透视观感不符；②「保持 44°/51.6° 只改焦点与 HUD」树仍呈侧面轮廓、与参考图差异最大。全部 `[待核]`，不宣称 1:1 复刻。
- **P4 `MiscData.txt` 数值只作只读结构锚，实现常量不落 MPQ 派生数值**。锚：2026-12-05 会话 `AskUserQuestion` 拍板「只读结构锚，实现常量不落 MPQ 派生数值（推荐）」。被否：允许把六档 `AOA` / `Distance` / `FarZ` 写进实现常量（ADR 0001 资产入库红线，critic 代码门会复核）。

## 被否方向台账

- **R1 只调 `initial_zoom` / `initial_pan` 不改矩阵** → 俯角 / 透视由 `Camera::matrix` 常量决定，调 zoom 只改尺度不改镜头感（C1）；若前提变化 MUST 整体重估。
- **R2 改用正交投影** → 破坏 `ScreenProjection` 既有透视反投影与全部投影测试基线，且与经典弱透视不完全一致（C2）。
- **R3 保留 `egui::Window` 只把 `default_pos` 移到底部** → 可拖动仍破坏内容区视区推导（C4）。
- **R4 在 shader 用 viewport 偏移实现内容区** → 会让 `ScreenProjection` 宽高口径与 GPU 视口不一致（C2）。
- **R5 用 `ClosureLayout` 运行时派生初始 pan** → `lan_melee` 启动期视图为空、不预派生布局（p23 `design.md` D6 诚实边界），且引入与权威 `EntityId` 的表现层耦合。
- **R6 把用户提供的两张 War3 参考截图写入仓库文档 / 四件套 / 提交** → ADR 0001 与 `CODEBUDDY.md §6` 禁止；只留会话内视觉对照。
- **R7 把「俯角 60° / FOV 0.6 rad」当已核实经典事实写死** → 经典俯角随六档变化（21°–56°）、FOV 数据源 70° / 试验值 50°、`CAMERA_TRIAL.md:3` 明确未实机校准（C10）；若后续出现已校准结论 MUST 整体重估，不沿用旧否决。

## 待确认项（如实标注，不冒充已拍板）

以下三项已由 2026-12-05 规格门批准记录取代，保留台账以免误读为仍待拍板：

- **P3 开局档位 / 俯角 / FOV / 底栏占比** → 用户拍板「俯角 56°（最远档 AOA304 语义）+ FOV 50°（godot 试验值、非换算）+ 底栏 25%」。锚：本文件「## 规格门」的 `approved_by` 与 2026-12-05 `AskUserQuestion` 回显。依据限定为「六档结构语义 + 既有代码常量复算 + 视觉对照 + CPU 区间判据」，不冒充已核实事实；实现常量只写该拍板后的表现层取值与六档结构。
- **P4 `MiscData.txt` 数值转录定性** → 用户拍板「只读结构锚，实现常量不落 MPQ 派生数值」：四件套里的数值只作结构语义 / 区间判据的只读锚，实现常量 MUST NOT 写入 `AOA` / `Distance` / `FarZ` 等 MPQ 派生数值（ADR 0001、critic 规格门 R3）。
- **真窗口观感是否与参考图一致** → 仍待人工真窗口 / 离屏对照验收，不标通过；拍板取值属 `[待核]` 表现层参数，不冻结进权威定义、不宣称 1:1 复刻（critic 第二轮 residual 1、2 已如实登记）。
- D3 口径差（p23 遗留）等既有待确认项不在本 change 边界内，不因本次批准被裁定。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免（参考缺口 / 真窗口验收按 `design.md` D6 如实登记）。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- 本 change 是表现层相机几何 / HUD 布局观感契约，不触及 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 参考项目数量，**无需同步**（依据 C9、`proposal.md` 的 Impact 与 `design.md` Non-Goals；玩法规则编号未引用）。
- 收尾由 `tasks.md` 4.3 复核该结论，由 `critic` 清单第 13 项做内容层复核；机械门禁 `rule_doc_sync_check()` 对非玩法 change 豁免。
- 收尾复核（tasks 4.3）：实现期未引用 `R-x.y`、未改该文实现状态 / §13.7 现状 / §15 变更记录 / 参考项目数量，结论「无需同步」不变；机械门禁 `rule doc sync OK`。

## 规格门

- status: approved
- fingerprint: 4bead6cc821ee59e50316c92bddb1f287058b9dfa4c0f9c5e7fad73bf618a44f
- approved_by: 用户（2026-12-05 会话，经 `AskUserQuestion` 拍板「批准规格门（推荐）」+「俯角 56° + FOV 50° + 底栏 25%（推荐）」+「只读结构锚，实现常量不落 MPQ 派生数值（推荐）」）
- date: 2026-12-05
- reason: 两轮 critic 规格门复审 blocker=0（第一轮 B1 旧口径残留已消除）、residual=2 如实登记；四件套指纹由 `tools/verify_all.py --fingerprint` 实算一致


## 实施证据

- 离屏对照（本机诊断、不入库）：`target/probe_p24.png`，`CARGO_BUILD_JOBS=1 cargo run -q -p w3-client --example render_probe -- target/probe_p24.png` 输出 `vertices=491370 texture_layers=64 terrain_tiles=6 zoom=9 pan=[-76.0, 38.0]`，图像 1280×511（内容区宽高比）。像素统计：暗背景 `[25,25,29]` 占 6.82%、偏绿内容约 44.1%、亮度 >80 约 10.1%，地图边界之外不成为画面主体；CLEAR 背景为暗中性色而非亮蓝天幕。树冠是否呈俯视轮廓、真窗口观感与经典截图是否一致仍归人工目视验收，不以离屏像素统计冒充。
- 改坏验红（tasks 4.1，形态①，均字节级恢复、工作区干净）：
  - A1 把 `CAMERA_OPENING_PITCH_DEGREES` 退回 44.0、`CAMERA_VERTICAL_FOV_DEGREES` 退回 51.6 → `cargo test -p w3-render --lib opening_camera_geometry_is_recomputable_and_in_classic_range` FAILED（`old pitch must differ from opening pitch: old=43.97257 new=44`）；恢复后 `ok. 1 passed; 0 failed`。
  - A2 把 HUD 主面板临时改回 `egui::Window::new(texts.hud_title)` 可拖动浮窗 → `cargo test -p w3-client --lib hud_uses_fixed_panels_not_floating_main_window` FAILED（`HUD_SRC.contains("egui::Panel::top(...")`，`viewport_tests.rs:10`）；恢复后 `ok. 1 passed; 0 failed`。
  - A3 把 `BOTTOM_PANEL_RATIO` 临时改成 0.75 → `cargo test -p w3-client --test viewport_parity hud_composition_and_content_viewport_hold_at_both_aspect_ratios` FAILED（`bottom panel must be 25 percent`，`viewport_parity.rs:56`）；恢复后 `ok. 5 passed; 0 failed`。判据用拍板字面量 25%，元断言防止与常量自比较退化为恒真。
- 门禁输出摘要（tasks 4.2）：`cargo test -p w3-core --test determinism -- --nocapture` `31 passed; 0 failed`；`cargo test --workspace` 全量 `test result: ok` 无 FAILED；`cargo fmt --all -- --check` OK；`check_encoding.py` `690 text files checked`；`check_source_conventions.py` `263 Rust files checked`；`check_code_budget.py` `over_limit_files=0 over_limit_functions=0`；`CARGO_BUILD_JOBS=1 python tools/verify_all.py` 输出 `spec gate OK` / `rule doc sync OK` / `Verification OK`（`openspec validate --all` 44 passed, 0 failed，含既有长 requirement 告警）；`spec_artifact_fingerprint()` 实算仍为 `4bead6cc821ee59e50316c92bddb1f287058b9dfa4c0f9c5e7fad73bf618a44f`，四件套未解锁。
- 逐帧只读对比：`viewport_parity.rs` 的 `camera_operations_keep_per_frame_hash_and_snapshot_bytes`（60 帧连续平移 / 缩放 / 旋转 / 变尺寸）与 `resize_never_steps_and_keeps_state_hash_and_snapshot` 通过，逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节在操作前后一致，`SNAPSHOT_VERSION` 不变；60 Hz / 144 Hz 既有 `host_tick_source_is_refresh_rate_independent` 保持全绿。
- residual 与已知限制：①真窗口观感是否与经典截图一致、树冠俯视轮廓、HUD 字体 / 皮肤细节归人工验收，不标通过；②跨机 LAN 联机与「打完一局 1v1 Melee」归人工验收，不标通过；③开局俯角 / FOV / 底栏占比属 `[待核]` 表现层参数，六档只做联动结构语义、不落 MPQ 派生数值，不宣称 1:1 复刻；④egui 0.37 无 `TopBottomPanel` 类型，用等价 `Panel::top/bottom` 固定区域实现，未新增依赖 / 未改 `Cargo.lock`；⑤无窗口 / GPU 的 CPU 回归路径内容为整窗（不扣 HUD），真窗口才按 `ViewportLayout` 扣减，属显式诚实边界；⑥代码门（2026-12-05，lead 派只读 critic 全清单复核 `c012577..f6848ba` 共 16 文件）：**`blocker = 0`、`residual = 5`**，结论「可进 4.4 收尾 → 人工 push → CI → archive」。已核 `w3-core` 零 diff、`SNAPSHOT_VERSION=17` 未动、P4 红线（`AOA` / `Distance` / `FarZ` / `NearZ` 精确 grep 无实现常量）、`Cargo.toml` / `Cargo.lock` 零改、三张截图与 `probe_p24.png` 不入库、5 个本地中文提交且无远端命令、四件套正文零改且指纹 `4bead6cc…` 一致、`memo_section_body(sections,"规格门")` 仍返 `status: approved`、集成链路闭合、A1/A2/A3 判据无恒真、`verify_all.py` 全 OK。
- 代码门 residual（非阻断，如实登记）：R1 真窗口观感 / 树冠俯视轮廓 / HUD 皮肤字体、跨机 LAN、打完一局 1v1 Melee、macOS / ARM64 / 其它 rustc 跨平台确定性归人工待验，未标通过；R2 无窗口 / GPU 的 CPU 回归内容区等于整窗（显式诚实边界），`egui_layout_draws_fixed_panels_and_keeps_state_unchanged` 的 `!output.shapes.is_empty()` 属弱断言，判别力由 `hud_uses_fixed_panels_not_floating_main_window` 静态判据补足；R3 `camera_operations_keep_per_frame_hash_and_snapshot_bytes` 注释称「60 Hz/144 Hz 两种呈现节奏」而循环实为单一 `TICKS_PER_LOGIC_FRAME`，措辞略夸大、不影响正确性（刷新率对照由既有 `host_tick_source_is_refresh_rate_independent` 覆盖），建议后续订正；R4 `?? tools/lan_smoke.py`（p23 临时冒烟脚本）未入库、不进 diff，归档前由人决定是否清理；R5 本纪要 C1–C7 的 `file:line` 为规格门基线行号、改造后自然漂移（C2 主锚 `:163-169` → 现 `:245-248`），已在 `c012577` 打开核验、无一条被证伪，仅登记漂移。
- 单窗口真窗口返工（2026-12-05，规格门批准且代码门完成之后的实施返工，非四件套改动、不重走规格门）：用户以 `python tools/lan_smoke.py --windows 1` 反馈「还是不对，与 war3 的相机镜头不一致」，截图 HUD 为 `Tick: 0`。查明两个承重事实：①`w3-relay` 按 2 席位装配时 `Lobby::start()` 等不到第 2 个 Hello，`Relay::tick()` 在 `!lobby.is_started()` 时 early-return，帧时钟不推进，109 条开局 Spawn 从未 `apply_frame`，画面只剩 baked 静态地形 / 树；②`OPENING_ZOOM=9` 的内容区可视宽度约 103 世界单位（≈52 tile），`OPENING_PAN=[-76,38]` 偏离 `sloc` owner=0 投影 `(-81,46)` 9.43 世界单位、落进树林（该起点半径 8 世界单位内 0 棵树、25 世界单位内 174 棵）。处置：临时脚本 `tools/lan_smoke.py`（未跟踪、不入库）让 relay 席位数等于窗口数；`4168631` 把 `OPENING_ZOOM` 改 18.0（`camera_opening_visible_width(258,18,2.5)=52.9452` ≈26 tile）、`OPENING_PAN` 改 `[-81,46]`，新增 `opening_framing_rejects_legacy_view` 形态①改坏验红（A zoom 退回 9.0 / B pan 退回 `[-76,38]` 分别验红，修复态恢复后 2 passed）。用户拍板的俯角 56° / FOV 50° / 底栏 25%、`w3-render` 相机几何常量、四件套正文与指纹 `4bead6cc…` 全部未改，`python tools/verify_all.py` 仍 `spec gate OK` / `Verification OK`。真窗口观感仍归人工验收，不以 CPU 回归或离屏基线冒充。
- 第二次单窗口返工（2026-12-05，同上，实施返工非四件套改动）：用户再反馈「还是没有修复成功」，真窗口 HUD `Tick: 174` 证明帧流修复已生效，但画面崩坏为整屏巨大绿色条纹三角形 / 黑色 / 橙色多边形。离屏 `render_probe` 完全复现（不依赖网络帧），加临时诊断统计「相机眼位到最近静态模型顶点距离」并扫描 zoom（pan 固定 `[-81,46]`）：`zoom=12→9.861`、`13→7.262`、`14→5.052`、`15→3.178`、`16→1.679`、`17→0.949`、`18→0.637`、`20→0.949`（`CAMERA_NEAR_PLANE=1.0`，≥17 穿模）。根因：`Camera::matrix` 的 `distance ∝ 1/zoom`、俯角固定 56°、`preset` 固定 0，zoom 越大眼位沿同一视线向目标点收拢、高度线性下降；`zoom=18` 眼位 `(-72.205,18.826,57.022)` 落进 LTlt 树冠（最近顶点 `(-72.36579,19.134811,57.55656)`、`tex_mode=2` ALPHA_TEST、`tex_layer=25`），alpha-test 三角形被透视放大成整屏。对照 `zoom=18 pan=[-76,38]` 与 `zoom=13 pan=[-81,46]` 均不糊屏，排除镜头角度 / 贴图错误。处置 `f75d067`：`OPENING_ZOOM` 18→15（`eye.y=22.5912`、可视宽度 `63.5342` 世界单位 ≈32 tile），新增零资产形态①判据 `opening_eye_clears_static_tree_canopy`（`CANOPY_TOP_WORLD_Y=20.0` 为 `[待核]` 离屏诊断值），改坏验红把 zoom 改回 18 → FAILED `reason=opening_eye_must_clear_canopy zoom=18 eye_y=18.826008 canopy_top=20 near_plane=1 margin=1`，恢复后 `camera::tests` 3/3。用户拍板常量、`OPENING_PAN`、`MAX_ZOOM`、四件套正文与指纹 `4bead6cc…` 全部未改，`verify_all.py` 仍 `spec gate OK` / `Verification OK`。离屏 `target/probe_z15_final.png` 确认不再糊屏，但画面仍以密集树冠为主体、己方起点空地被遮挡；这是当前 56° 俯角 + 自研树模型尺度（树冠世界跨度约 10 单位、顶部约 y=19~20）下的呈现事实，要接近经典开局构图需镜头遮挡剔除或俯角 / 树尺度口径调整，归人工拍板，不冒充已与经典截图一致。`MAX_ZOOM` 保持 20，滚轮主动拉近 ≥17 仍可能穿模，已在 `camera.rs` rustdoc 登记为已知限制。
- 第三次单窗口返工（2026-12-05，用户经 `AskUserQuestion` 拍板「实现镜头遮挡剔除（推荐）」，实施返工非四件套改动）：`75ebdfd` 在表现层顶点生成阶段按当前相机剔除挡在眼位与焦点之间的静态树冠三角形——`gpu/mod.rs` 新增 `Camera::eye_and_target` 并让 `matrix()` 调用它取 eye/target（单一真值源、数值行为不变）；`scene.rs` 新增 `build_vertices_with_occlusion(terrain, Option<&Camera>)`、旧 `build_vertices` 委托传 `None`，仅静态真实模型按 `chunks_exact(3)` 重心判据整三角形剔除（`t ∈ (CAMERA_NEAR_PLANE/|target-eye|, 0.85)`、到线段垂直距离 < `OCCLUSION_RADIUS=10.0`），地形 / `static_markers` / 动态实体不剔除；`app.rs` 每帧传当前相机、`render_probe.rs` 加 `no-occlusion` 模式；`scene_tests.rs` 加 2 条零资产回归。半径扫描 10/12/14 后取 10（`[25,25,29]` 11.111% 最低、地面 D+g 17.969% 最高、≥100px 背景连通域 24 最少），标 `[待核]` 本机组图判据。A-B 离屏：`probe_occlusion_on.png` vertices=485682 vs `probe_occlusion_off.png` 491370（差 5688 顶点 / 1896 三角形），变化像素 555867=84.985%，地面 0.859%→17.969%、绿 T 51.179%→57.250%。改坏验红：`OCCLUSION_RADIUS=0` → `cargo test -p w3-render --lib build_vertices_with_occlusion` FAILED `reason=channel_triangle_must_occlude`，恢复 10.0 后 2 passed。
- 既存黑色菱形缺块的根因定性与修复（`5535e77`，同轮承接，未混入剔除范围）：先定死精确 RGB `(25,25,29)` = `CLEAR_COLOR_SRGB`（无片元覆盖，非地表 PNG 全黑，`(0,0,0)` 仅 0.023%）；再用「只画地形」离屏诊断 `target/probe_terrain_only.png`（vertices=73728、24576 三角形全 `tex_mode=1`、`neg_layer=0`、`degenerate=0`、`nonfinite=0`）证明黑洞在地形层而非模型或剔除。根因链：6 张自研地表 PNG 含 7.48%–16.86% 的 alpha=0 未填充块（`Lords_Grass`/`Lords_GrassDark` 16.86%、`Lords_DirtGrass`/`Lords_Rock` 16.64%、`Lords_Dirt`/`Lords_DirtRough` 7.48%）；`gpu/mod.rs` fragment target 开 `ALPHA_BLENDING` 且 `scene.wgsl` 的 `tex_mode=1` 沿用 `sampled.a`，alpha=0 片元保留 `CLEAR_COLOR`，UV 世界平铺后形成周期性菱形黑块。修复：`scene.wgsl` 用 `select(1.0, input.color.a * sampled.a, input.tex_mode > 1)`，仅 `tex_mode>1` 的树叶 / 旗帜 alpha test 材质用贴图 alpha；新增源码级判据 `opaque_texture_ignores_atlas_alpha` 并改坏验红（把 alpha 改回旧表达式 → FAILED，恢复后 1 passed）。离屏 `target/probe_alpha_fixed.png` 的 `[25,25,29]` 从 11.111%（72676 px）降到 **0**，目视确认草地 / 土路连续、左侧树冠与左上模型保留。全部改动纯表现层，`w3-core` 零 diff、`SNAPSHOT_VERSION=17` 不变，用户拍板常量与四件套正文 / 指纹 `4bead6cc…` 未改，`verify_all.py` 仍 `spec gate OK` / `Verification OK`，`cargo test --workspace -j 1` 全绿。真窗口观感 / 跨机 LAN / 打完一局 1v1 Melee 仍归人工验收，不冒充已与经典截图一致。
- 第四次单窗口返工（2026-12-05，实施返工非四件套改动）：用户再反馈「没修复成功」，截图 `target/Snipaste_2026-12-05_21-58-18.png` 显示 `Tick: 203`、`Supply: 0/0`、连续草地 / 土路 / 灰白岩石 / 树、无黑色菱形缺块也无糊屏，但**画面里没有己方主城与农民**。真窗口诊断日志给出硬证据：`entity diag: tick=5 entities=109 visible=8`，owner=0/1 的 14 个开局实体 raw 坐标如 `(-5308416, 3014656)`（投影后约 `(-81,46)`，正是 `OPENING_PAN` 对准处）、`speed=196608`。根因：`FogGrid` 的本地视角用 `LOCAL_PLAYER=1`，而相机对准的己方席位由 `sloc` owner 投影为 0；`FogGrid::visible_entity_ids` 把 owner=0 判为「非己方且不在 VISIBLE 格」，故 109 个实体只有 8 个可见（owner=1 恒可见 + 1 个格内），己方主城 / 农民被迷雾过滤。另有 95 条 `model fallback: reason=model_key_missing`，对应 97 个真实摆放的 owner 分布 `{12:70, 15:25, 0:1, 1:1}` 中 owner=12/15 不在 `seat_bindings` 0/1/2 内而回落 `default`，属既有已知限制、本轮未改。处置 `0d78a4f`：`ClientApp` 加 `fog_local_player: u8` 字段与 `with_fog_local_player(u8)` 构造器，把 `FogGrid::new` / `observe` / 两处 `HudModel::collect_with_fog` 统一到该字段（输入翻译仍用 `InputState` 口径不变）；`lan_melee.rs` 链式调用 `.with_fog_local_player(0)`；新增源码级判据 `lan_window_aligns_fog_local_player_to_opening_seat` 并改坏验红（删掉该调用 → FAILED，恢复后 1 passed）。纯表现层，不进权威状态 / 哈希 / 快照，用户拍板常量与四件套正文 / 指纹 `4bead6cc…` 未改。
- 本机 GPU 环境波动如实登记：本轮诊断期间 `w3-render --test gpu_headless` 的 `headless_render_is_deterministic` 与真窗口连续出现 `STATUS_ACCESS_VIOLATION` / `STATUS_HEAP_CORRUPTION`，`WGPU_BACKEND=dx12` / `gl` 均复现；用 `git stash` 回退到 `29a70a1` 原始代码同样崩溃，确认与本次改动无关，属本机 wgpu 环境波动（既有记录同口径）。非 GPU 门禁全绿：`cargo fmt --all -- --check`、`cargo test -p w3-client -j 1`、`cargo test -p w3-render --lib`（63 passed）、`cargo test -p w3-core --test determinism`（31 passed）、`check_encoding.py`(692) / `check_source_conventions.py`(265) / `check_commit_messages.py`、`verify_all.py` 的 `asset scan OK` / `decision memo OK` / `spec gate OK` / `rule doc sync OK`，指纹仍 `4bead6cc…`；`Verification OK` 因 GPU 测试异常未达成，不冒充全绿。真窗口最终观感仍归人工验收。
