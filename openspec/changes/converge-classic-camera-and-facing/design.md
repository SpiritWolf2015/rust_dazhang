# Design

## Context

见 `proposal.md`「## Why」/「## Scope」：用户 2026-12-15 在 Debian13 VM 真窗口指出「主城和 5 农民的朝向还是错误的，相机镜头角度还是与 war3 或 WarsmashModEngine 不一致」「改了这么多遍还是错的」，并明确启动这轮「先取证 + 规格门」的 change；本轮只交付取证结论固化 + 修正方案规格 + 规格门，实施 `apply` 属批准后的后续批次。本轮逐锚取证结论（`decision-memo.md` C1–C14）是**既有 `[待核]` 记录 + 四项取证增量**，**不是首次发现**：既有记录见 `openspec/changes/archive/2026-12-06-p24-war3-camera-hud/design.md:9`、`decision-memo.md:19`（C10）、`proposal.md:7`（来源 `godot_warcraft3/assets/.staging/wc3-assets/UI/MiscData.txt:60-70` 与 `apps/game/client/camera/rts_camera.gd:8-11,28,361-362` 的 `pitch=AOA−360`，当时已推导俯角 56°→21°），`docs/design/game/CAMERA_TRIAL.md:3,7` 明记实机校准未完成、不宣称 1:1 复刻且垂直 FOV 50° 是试验值，`openspec/changes/archive/2026-12-13-fix-classic-viewport-aspect/decision-memo.md:13,14`（C3 / C4）已推 35° / 俯角 56° / `max(1200,Distance)` / `worldUp`；本轮**四项取证增量**：① 从玩家本机 1.27a 客户端 `War3Patch.mpq` 内 `UI\MiscData.txt` 直接实测提取（`[Camera]` `:60-78`、`[CameraRates]` `:79-86`），本机 `w3-export --extract` 单归档提取到 VM 本机 `/root/camera_probe/`（不入库），不再只依赖 godot staging 副本；② `CompoundDataSource.java:94-100` 末源优先 + `War3Map.java:46-51,77-78` 地图内嵌置末的来源链，以及本项目 `w3-export --extract` 多 `--mpq` 首源优先的工具口径差；③ LibGDX 1.12.1 gradle 缓存 `gdx-1.12.1-sources.jar` 的 `Quaternion.java:340-367` / `Matrix4.java:817-844` / `Quaternion.java:432-441` 源码实测（此前 `[待核]`）；④ 六档公式复算与本项目常量逐位对照；上游 `WarsmashGdxMapScreen.java:120-135` 从 `miscData.get("Camera")` 造 6 个 `CameraPreset`、`War3MapViewer.java:361-381` 依次 `readTXT` 合并五份 Misc 文件 + 条件读地图内嵌 `war3mapMisc.txt`、`CompoundDataSource.java:94-100` 末源优先、`DataTable.java:102-150` 段名与逗号分档、`HashedGameObject.java:106-122` 越界回退 `0f`；姿态公式 `GameCameraManager.java:95-124` 的 `horizontalAngle=rad(Rotation−90)` 绕 Z、`verticalAngle=rad(AOA−270)` 绕 X、`R=Rz·Rx`、`position=normalize(R·(0,0,1))·distance+target`、`fov=rad(FOV/2)`、`worldUp=(0,0,1)` Z-up，配合 `Camera.java:213-223,253-254,301-303` 三参 `setToLookAt` 与 `view=R·T(−L)` 右乘、`CameraManager.java:36-55` 默认值。用 Python 复算六档：开局档俯角 56°、垂直全角 35°、`eye_dir=(0,−0.559,0.829)`，AOA 等步 7° ⇒ 俯角线性递减 56→21。**对照本项目实开源码**（`crates/w3-render/src/gpu/mod.rs:57,60,66,77,92-99,102-112,485-517`）：`CAMERA_OPENING_PITCH_DEGREES=56.0` / `CAMERA_CLOSEST_PITCH_DEGREES=21.0` / `CAMERA_VERTICAL_FOV_DEGREES=35.0` / `CAMERA_HORIZONTAL=[0.0,−1.1401754]`、六档线性 7° 步长与恒定 FOV，归一化眼位方向 `(0,−0.559,0.829)` 作逐位对照 ⇒ **公式与常量口径一致（数值层面）**。**降级标注**：`docs/design/game/CAMERA_TRIAL.md:3,7` 实机校准未完成、不宣称 1:1 复刻，本轮实测**不等于同场景实机画面 1:1 对齐**，`[待核]` 视觉 oracle 不升格为已核实经典事实；四处结构性差异仍是根因候选、非已排除项，既有证据不冒充本轮新发现、四项增量也不说成首次发现全部。矩阵命中 **T4 主 / T3 / T5 与 T1 / T6 边界**（`docs/references/UPSTREAM.md:106-114`、触发 `:118-122`）；`docs/porting/**` 属 L3 推导层、非权威（`openspec/config.yaml:50-63`）。规格门 `status: pending`、由人拍板（C13）。

## Goals / Non-Goals

**Goals:**

- 把「既有 `[待核]` 记录 + 四项取证增量 ⇒ 公式与常量口径一致（数值层面，实机画面 1:1 仍 `[待核]`）」与「四处结构性差异是症状根因候选」逐锚固化进四件套与纪要，停止盲目调参、不把口径一致升格为已核实经典事实。
- 以 `## ADDED Requirements` 给四条可验证的表现层规格：经典相机真值取证口径、内容区视口比例与 aspect 同源、朝向单源与 Z-up→Y-up 符号裁决、真窗口与夹具单套 yaw 口径。
- 守住 ADR 0002 只读表现层 / 零新增权威状态、ADR 0005 唯一呈现接缝、ADR 0001 零资产与 AGPLv3 语义参考边界；一次成文四件套一致。

**Non-Goals:**

- 不改玩法内核 / `w3-core` / 权威状态 / FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 网络载荷与 lockstep 命令帧（ADR 0002 / ADR 0005）；**ADR 0002 契约不动**。
- 本轮不写 `crates/` 实现、不调参、不 archive、不 commit、不回填规格门批准、不 self-approve、不 apply；不复制 `WarsmashModEngine` AGPLv3 代码、不引入 Java / LibGDX / Netty 依赖、不改许可证。
- **整张 `[Camera]` 真值表不得逐字复制进 `openspec/` 或任何仓库文件**；只给「证据锚 + 语义结论」，`[待核]` 数值不冻结进权威定义 / `crates/` 常量；证据文件留 VM 本机 `/root/camera_probe/`，`git status --short` 与 `asset scan` 无资产。
- 不预设 Z-up→Y-up yaw 符号两支候选的取舍（「## Open Questions」待确认项、回到人拍板）；不以离屏 A-B / CPU 全绿 / CI 全绿冒充真窗口人工验收。
- 不引 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 编号 / S1–S6、不改规则文档；台账一律用「方向 A/B/C」形式，不写会命中 `verify_all.py:40` `RULE_REF_PATTERN` 的编号形式（前几个 change 的已知知情项）。

## Decisions

### D1 先取证 + 规格门、不再调已收敛参数（用户拍板口径）

- **决定**：按 `decision-memo.md` P1 / C1 的用户拍板，本轮交付「取证结论固化 + 修正方案规格 + 规格门」，不再盲目调 FOV / 俯角 / 方位 / 六档步长 / 眼距等公式与常量口径已一致（数值层面）、但实机画面 1:1 对齐仍 `[待核]` 的常量（C2 / C3 / C6）。规格层以 `wc3-viewport-parity` / `3d-rendering` 两份 `## ADDED Requirements` 表达后续应修正的结构语义，实施由后续批次按批准规格落地（`proposal.md`「## Capabilities」/「## Scope」）。
- **备选方案（alternatives considered）**：① 先取证 + 规格门、停止调参 → **采纳**（用户明确拍板），依据 C1–C9 的逐锚取证与「改了多遍还是错」的偏差史，代价是本轮不产出可玩性改善、需等规格门批准后再 apply；② **方向 A：继续调 FOV / 俯角 / 方位 / 眼距等口径已一致的参数** → **被否**，C3 只证公式与常量口径一致（数值层面）、实机 1:1 仍 `[待核]`（`docs/design/game/CAMERA_TRIAL.md:3,7`），继续盲目调参既不校准视觉 oracle 又掩盖结构性根因，正是用户否定的「改了这么多遍还是错的」复现，`[待核]` 强度保留、不升格为已核实经典事实；③ 直接按四处差异动手改 `crates/` 再补规格 → **被否**，用户明确「先取证 + 规格门」、且违反 `CODEBUDDY.md §8` 成文顺序与规格锁定；④ 写「## 省略说明」豁免规格门 → **被否**，用户明确走规格门（P2）。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：正确性 / 确定性优先——先站稳承重约束再成文；唯一状态所有者与 `w3-core` 不反向依赖上层不变；显式失败不静默降级——参考缺口登记而非臆造；只读参考不复制代码（ADR 0001）。
- **对跨平台确定性的影响**：涉及 `w3-core` 权威状态、帧序、命令排序、哈希或快照的改动为零；取证结论是纯文档、规格是表现层契约，`f32` / `f64` 表现层状态不进 FNV-1a 哈希与 `SNAPSHOT_VERSION` 定义的快照，30 Hz 整数帧与 golden hash 不变。ADR 0002 复核记录中 macOS / ARM64 / 其它 rustc 仍属待验证项，**不得据本 change 声称跨平台确定性有新验证**。

### D2 内容区视口比例与 aspect 同源，不用眼距补偿掩盖

- **决定**：按 C6，经典内容区由 `MeleeUISetupWorldFrameViewportPart1.java:219-226` 的 `top=0.02666h` / `bottom=0.21333h` 给出约 76% 整窗，`aspect=w/h` 用内容区且 `Camera.java:138-143` / `Scene.java:228-236,295-307` 的 `glViewport/glScissor` 与投影同一 `rect`；本项目 `crates/w3-client/src/viewport.rs:13-17` 的 `TOP_BAR_RATIO=0.04` / `BOTTOM_PANEL_RATIO=0.25` 给出 71%，1920×1080 下 aspect 约 2.504 vs 2.339（约 7% 差），而 `gpu/mod.rs:80-84` 的 `CAMERA_EYE_SPAN_RATIO=1.45` 注释自承「与内容区 aspect 的约 7% 差异同量级」，是**用眼距补偿而非改视口**。规格要求内容区矩形、`aspect`、投影矩阵、视口、裁剪同源，比例差 MUST 由视口口径吸收、MUST NOT 由眼距 / 模型尺度 / 纹理平铺尺度补偿量掩盖；比例裁决结论属 `[待核]` 表现层参数、须经真窗口人工拍板后写入常量（`specs/wc3-viewport-parity/spec.md` 第二条）。
- **备选方案（alternatives considered）**：① 改内容区比例并令视口 / 投影 / 裁剪同源 → **采纳为规格方向**（实施属后续批次），依据 C6 上游同 `rect` 语义，代价是要动 `viewport.rs` 与相机矩阵构造、并同步重标框选 / 拾取投影基线；② 保留 71% 内容区、继续用 `CAMERA_EYE_SPAN_RATIO` 眼距补偿 → **被否**，C6 自承同量级补偿只是掩盖比例差，会让 `ScreenProjection` / `Camera::matrix` 出现第二套口径；③ 只收窄 / 放大 FOV 抵消观感 → **被否**，C3 已证 FOV 与经典一致，且 `wc3-viewport-parity` 既有「视野尺度不退化」Scenario 禁止单独收窄 FOV；④ 把 76% 直接冻结成常量 → **被否**，属 `[待核]` 数值冻结进权威定义（`openspec/config.yaml` 的 `rules.design` / 合规硬边界）。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：SRP / ISP——视口比例只由一处矩形参数决定；唯一状态所有者——比例与 aspect 全在表现层 crate；ADR 0005 呈现管线唯一接缝与命令帧边界不变；显式失败不静默降级——缺同源构造须报错而非静默按旧值走。
- **对跨平台确定性的影响**：只影响画面构图与 GPU 视口 / 投影解释，不进权威状态 / 哈希 / 快照；`cargo test -p w3-core --test determinism` 作**零改动回归基线**必须全绿，`git diff -- crates/w3-core/` 为空、`SNAPSHOT_VERSION` 不 bump、零版本号 bump，不构成 ADR 0002 跨平台确定性的新验证。

### D3 朝向单源与 Z-up→Y-up 符号裁决，反射手性不当参数掩盖

- **决定**：按 C7 / C8，上游单链 `doo angle`(弧度) → `toDegrees` → `CUnit.facing`(度) → `rad(facing)` + `setFromAxisRad(VEC3_UNIT_Z, ·)`（`RenderUnit.java:104-107`、`RenderUnitUpdateAnimationsPart1.java:106-147,201-202`、`Node.java:131-137` 右乘），Z-up 绕 +Z、0 指 +X 逆时针；`Units\MiscData.txt` 的 `BuildingAngle=270` 与导出 `units.yaml` 首单位 `angle=4.7123894691467285`(270°) 吻合。本项目**两套朝向来源**：静态摆放（主城 / 树 / 金矿）`crates/w3-client/src/model_assembly.rs:147-149,377,396` 的 `to_yaw(unit.angle)` 直接 `as f32` 烘焙进顶点，动态实体（5 农民）`crates/w3-render/src/scene.rs:29,520-536,1258` 的 `facing_to_radians(EntityView.facing)`（`ANGLE_SCALE=65536`）→ `Instance.facing` 每帧展开。坐标系：上游 Z-up / `worldUp=(0,0,1)` / MDX→世界恒等（det+1）；本项目 Y-up / `look_at_rh(...,Vec3::Y)`，`crates/w3-render/src/model_geometry.rs:292-306` 的 `gltf_to_world` 做 `world=(gltf.x, gltf.y, −gltf.z)`，叠加 godot `wc3ToGltfVec3(x,y,z)=[x,z,−y]`（`godot_warcraft3/tools/asset-convert/src/mat4.js:138-141`）后 MDX→世界 = `(x,z,y)`，为**交换两轴 det=−1 的反射**；LibGDX 1.12.1 缓存 `gdx-1.12.1-sources.jar` 实开 `Quaternion.java:340-367` `toMatrix` 写 R(q) 非转置、`Matrix4.java:817-844` 三参 `setToLookAt` = 两参 + `T(−position)`、`Quaternion.java:432-441` `getRotation`。**Z-up→Y-up 的 yaw 符号两支候选 `[待核]`**（考古组 4）：保手性旋转 `(x,z,−y)` 时 `yaw=+rad(facing)`，含反射时 `yaw=−rad(facing)`；270° 算例上游局部 +X → `(0,−1,0)`，保手性 → 本项目 `(0,0,+1)`，反射 → `(0,0,−1)`。规格要求两支经本项目两套来源实测裁决并登记证据锚，**裁决前 MUST NOT 冻结进规格 / 常量（用户明确不得冻结进规格）**，坐标系反射 MUST NOT 以参数微调掩盖，静态与动态两支 MUST 出自同一朝向来源（`specs/3d-rendering/spec.md` 唯一一条）。
- **备选方案（alternatives considered）**：① 两支 `[待核]` + 实测裁决 + 朝向单源 → **采纳为规格方向**（实施属后续批次），依据 C7 / C8，代价是要动 `model_assembly.rs` 与 `scene.rs` 两条链并补 CPU 回归；② **方向 B：把反射手性当参数微调掩盖** → **被否**，C7 的 det=−1 是坐标系约定而非可调量，掩盖只会把符号错误藏进补偿量、无法解释主城 / 农民朝向同时错；③ 未经实测直接选定 `yaw=−rad(facing)` 并冻结进常量 → **被否**，用户明确「取哪支须本项目两套来源实测、不得冻结进规格」，`[待核]` 不冻结进权威定义；④ 改上游导出管线重出模型以消除反射 → **被否**，越出本 change 可写范围、属 `content-owner` / `asset-pipeline` 独立 change，产物是 MPQ 派生数据（ADR 0001）。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：SRP / CARP——朝向来源与手性约定各守一处、两支呈现复用同一结果；唯一状态所有者与 `w3-core` 不反向依赖上层、冻结输入边界（ADR 0004）不变；表现层不得反写模拟状态；显式失败不静默降级——符号未裁决时登记缺口而非静默按其中一支展开。
- **对跨平台确定性的影响**：朝向与 yaw 全是表现层只读派生，零权威状态、不进哈希 / 快照；`cargo test -p w3-core --test determinism` 作零改动基线必须全绿，不改变 golden hash，也不构成 ADR 0002 跨平台确定性的新验证。

### D4 真窗口与夹具单套 yaw、取景距离裁剪面口径不冻结待核数值

- **决定**：按 C9，经典开局 `MeleeUIMeleeUIPart1.java:244-250` 直接 `target=startLocation` 无 `panDestination`，`Distance` / `NearZ` / `FarZ` / `Height` 由 `getSetup :51-54` 的 `max(1200, ·)` 下限承接；本项目 `crates/w3-client/src/camera.rs:29` `OPENING_ZOOM=14`、`gpu/mod.rs:84` `CAMERA_EYE_SPAN_RATIO=1.45`、`:87` `CAMERA_NEAR_PLANE=1.0`（约 64 游戏单位）、`:89` `CAMERA_FAR_PLANE_EXTENT_RATIO=8.0`、`distance=extent·scale/zoom` 约 1498 游戏单位（与经典开局约差 9%）；`camera.rs:50,126-128` 的 `OPENING_YAW=−52°` 由 `set_opening_view()` 设定；`crates/w3-client/src/app.rs:485-489` 的 `apply_local_seat` 是**两路分支**：`if let Some(pan) = self.seat_camera_pan { self.camera.set_initial_view(OPENING_ZOOM, pan); } else { self.camera.set_opening_view(); }`，后者经 `camera.rs:126-128` 设 `yaw=OPENING_YAW=−52°`；`with_local_seat`（`app.rs:464`）、`apply_local_seat`（`app.rs:469`）、`sync_local_seat`（`app.rs:557`）与 `app.rs:1567` 的每帧调用链构成多个入口，`seat_camera_pan=None` 路径会把单机 / 离屏夹具的 −52° 带进真窗口，故「真窗口只调 `set_initial_view`、yaw 停在 0」不成立。规格要求真窗口与夹具共用单套 yaw / 初始视角口径、夹具专用开局 yaw 不得经任何入口进入真窗口呈现路径，其 `#### Scenario:` MUST 覆盖 `Some(pan)` 与 `None` 两路分支及 `sync_local_seat` 每帧路径（避免后续 apply 漏判 else 分支复现「改了多遍还是错」），开局取景距离 / 近远裁剪面口径只给 `[待核]` 语义结论与证据锚、不冻结进常量（`specs/wc3-viewport-parity/spec.md` 第三条）。
- **备选方案（alternatives considered）**：① 单套 yaw 口径 + `[待核]` 语义登记 → **采纳为规格方向**（实施属后续批次），依据 C9 真窗口 / 夹具口径差，代价是要动 `camera.rs` 与 `app.rs` 的入口接线；② **方向 C：用第二套夹具 yaw 口径**（保留 `OPENING_YAW=−52°` 并让真窗口也走夹具） → **被否**，C9 的两路分支 + 每帧入口（`app.rs:485-489,557,1567,464,469` / `camera.rs:126-128`）表明 `None` 路径已把夹具 −52° 带进真窗口，第二套口径会让夹具观感与真窗口观感永久分叉、漏判 else 分支更会复现「改了多遍还是错的」；③ 把经典距离 / 裁剪面数值直接写进 `gpu/mod.rs` 常量 → **被否**，合规硬边界 + `[待核]` 不冻结；④ 改夹具令其完全消失 → **被否**，夹具为开发 / 离屏诊断所需，`rewrite-presentation-architecture` 既有离屏 A-B 基线依赖它。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：OCP / ISP——以既有入口为边界统一参数、不改公开 API 与 `w3-core` 契约；`w3-core` 不反向依赖表现层、冻结输入边界（ADR 0004）不变；ADR 0005 命令帧边界不受影响。
- **对跨平台确定性的影响**：yaw / 距离 / 裁剪面只影响画面呈现，不进权威状态 / 哈希 / 快照；`cargo test -p w3-core --test determinism` 作零改动基线必须全绿，`SNAPSHOT_VERSION` 不 bump、零版本号 bump，不构成 ADR 0002 跨平台确定性的新验证。

### D5 合规硬边界、参考缺口处置与单一 owner

- **决定**：按 C10 / C12，`[Camera]` 等 MPQ 派生数值属 ADR 0001 私有数据，**整张真值表不得逐字复制进 `openspec/` 或任何仓库文件**，`[待核]` 数值不得冻结进权威定义 / `crates/` 常量；四件套与纪要只给「证据锚 + 语义结论」（例如「经典开局档与本项目 56° / 35° / −90° 一致」）而非数据表。证据文件在 VM 本机 `/root/camera_probe/`（本机导出、gitignored、不入库、由人工核对），`git status --short` 与 `asset scan` 不得出现任何资产；不复制 AGPLv3 代码、不引入 Java / LibGDX / Netty 依赖、不改许可证（ADR 0001 / `CODEBUDDY.md §10`）。**工具口径差异**（C4）逐锚登记：Warsmash `CompoundDataSource` 末源优先 ⇒ `[Camera]` 取 `War3Patch.mpq` 覆盖版；本项目 `w3-export --extract` 多 `--mpq` 时实测取**首源** `war3.mpq` 的 `UI\MiscData.txt`(7060 B，无 `[Camera]`)，故本项目导出工具链此前一直没从该路径读到真值表（既有 `[待核]` 记录来自 godot staging 副本，见 C2 四项增量① / ②）；`Units\MiscGame.txt` 实测在 `War3xLocal.mpq`(4234 B) 与 `War3Patch.mpq`(6145 B)、仅 `[Misc]` 段无 `[Camera]`；EchoIsles 地图内嵌 MPQ 头在 512 偏移、17 个 block、`war3mapMisc.txt` 的 hash lookup 为 `None`；`w3-export --mpq <map.w3x>` 报 `mpq bad magic`（`--mpq` 模式期望偏移 0，地图解析走 `--map` 专属路径）。参考缺口一律 `[待核]` / 回到用户拍板、不臆造（「## 参考项目对照」缺口登记）。本轮 `spec-steward` 只写 `openspec/`；后续实施批次单一 owner `client-owner`（视口 / 朝向），`w3-core` / `w3-net` / `w3-relay` / `Cargo.lock` / CI / 工具脚本 / `docs/` / `.codebuddy/` 零改动，归档前 `port-doc-syncer` 按 `tasks.md` 契约回写 `docs/porting/**`（C14）。
- **备选方案（alternatives considered）**：① 只给锚与语义结论、后续批次单一 owner → **采纳**，依据 C12 合规硬边界与用户「只写 `openspec/`」边界；② **方向 D：直接把 MPQ 派生数值表写进仓库**（例如做成真值表 JSON / 常量） → **被否**，ADR 0001 零资产红线、`ADR 0001:85-92` 路径 A 拍板「数值不写入仓库默认常量」、`CODEBUDDY.md §6`，且用户明确禁止；③ 由 `content-owner` 顺带把 `[Camera]` 读取接进 `w3-content` 并入库 → **被否**，越界且属另一 owner（「一个 change 一个 owner」）、产物是 MPQ 派生数据；④ 顺带改 `UPSTREAM.md` 矩阵 / 许可证 / 依赖 → **被否**，本 change 只写 `openspec/`，由 `docs-owner` 后续独立 change 收口。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：唯一状态所有者与 `w3-core` 不反向依赖上层不变；ADR 0001 只读参考不复制代码、零资产；ADR 0005 呈现管线唯一接缝 / 命令帧边界不变；SRP——一次 change 只固化取证与规格、不动实现；`docs/porting/**` 属 L3 推导层、不覆盖权威层（C14）。
- **对跨平台确定性的影响**：合规边界是纯文档 / 规格，零权威状态、不进哈希 / 快照 / `first_difference()`；`SNAPSHOT_VERSION` 与 golden hash 不变、零版本号 bump；`python tools/scripts/verify_all.py` 的 `spec_gate_check()` 因 `status: pending` 报红属预期 fail-closed 信号、不绕过；ADR 0002 复核记录的待验证项不变。

### D6 验证策略与规格门：CPU 回归 + 反向验证 + 真窗口人工边界

- **决定**：新增规格的验证契约含 CPU 回归（姿态常量夹角 / 眼位方向、内容区高比与 aspect 联动、两支朝向的局部 +X 世界指向、真窗口与夹具 yaw 相等）、按 `CODEBUDDY.md §5` 形态① / ② 的反向验证（改坏验红：退回旧内容区比例 / aspect 不同源 / 重启眼距补偿 / 两链取相反 yaw 符号 / 把反射当补偿量，缺陷态真经生产展开路径注入、元断言防恒真、A-B 输出留档）、`cargo test -p w3-core --test determinism` 零改动基线、真窗口人工观感「待人工 / 不标通过」、CI MUST NOT 声称已验证 GPU 或真实画面。全量门禁含 `cargo fmt --all -- --check`、`cargo test --workspace`、`python tools/scripts/check_encoding.py`、`openspec validate converge-classic-camera-and-facing --strict`、`python tools/scripts/verify_all.py --fingerprint converge-classic-camera-and-facing`（如实记录、不回填门禁）、`openspec status --change converge-classic-camera-and-facing --json`。规格门 `status: pending`、不回填指纹、不 self-approve（C13 / P2）。
- **备选方案（alternatives considered）**：① 上述组合 → **采纳**，依据 `CODEBUDDY.md §5 / §8 / §9`、`openspec/config.yaml` 的 `rules.tasks`；② 只跑 `cargo test --workspace` 全绿即放行 → **被否**，违反反向验证硬门禁；③ 用离屏截图 / CPU 全绿替代真窗口验收 → **被否**，与人工清单边界冲突；④ 把新增回归塞进 `w3-core` 一并改哈希 → **被否**，C13 零 `w3-core` 改动、零新增权威状态；⑤ 把规格门写成 `approved` / 回填指纹绕过 `pending` 报红 → **被否**，C13 / 规格门由人拍板。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：显式失败不静默降级——反例必经真实判据路径；唯一状态所有者——回归只在表现层 crate 内注入缺陷态；中文提交信息 / rustfmt / 跨平台 Python 脚本基线照旧；ADR 0005 命令帧边界不受影响。
- **对跨平台确定性的影响**：涉及 `w3-core` 权威状态、帧序、命令排序、哈希或快照的改动为零，`cargo test -p w3-core --test determinism` 作**零改动回归基线**必须全绿；新增回归属表现层 CPU / 真窗口判据，不进状态哈希与 `SNAPSHOT_VERSION` 定义的快照，不改变 golden hash，也不构成 ADR 0002 跨平台确定性的新验证。

## 被否方向台账

> 口径说明：本台账用「方向 A/B/C…」而非 旧式数字编号形式，避免命中 `tools/scripts/verify_all.py:40` 的 `RULE_REF_PATTERN` 在 approved 后误触发玩法 change 的「规则文档同步」结构检查（前几个 change 的已知知情项）；本 change 非玩法、不引 `R-x.y` 编号。

- **方向 A：继续调 FOV / 俯角 / 方位 / 眼距等口径已一致的参数** → 否决：C3 只证公式与常量口径一致（数值层面）、实机 1:1 仍 `[待核]`，继续盲目调参掩盖结构性根因、复现「改了多遍还是错的」，不把口径一致升格为已核实经典事实。锚 `design.md` D1 / `docs/design/game/CAMERA_TRIAL.md:3,7`。若前提后续变化 MUST 整体重估，不沿用旧否决。
- **方向 B：把反射手性当参数微调掩盖** → 否决：C7 的 det=−1 是坐标系约定而非可调量，掩盖无法解释主城 / 农民同时朝向错。锚 `design.md` D3。
- **方向 C：用第二套夹具 yaw 口径** → 否决：C9 两路分支 + 每帧入口（`app.rs:485-489,557,1567,464,469` / `camera.rs:126-128`），`None` 路径已把夹具 −52° 带进真窗口，第二套口径令夹具与真窗口观感永久分叉、漏判 else 分支复现「改了多遍还是错」。锚 `design.md` D4 / `specs/wc3-viewport-parity/spec.md`。
- **方向 D：直接把 MPQ 派生数值表写进仓库** → 否决：ADR 0001 零资产红线、`ADR 0001:85-92` 路径 A、用户明确禁止。锚 `design.md` D5。
- **方向 E：未经实测冻结 Z-up→Y-up yaw 符号两支之一，或冻结 `[待核]` 数值进权威定义** → 否决：C8 / `openspec/config.yaml` 的 `rules.design`、用户「不得冻结进规格」。锚 `design.md` D3 /「## Open Questions」。
- **方向 F：改玩法内核 / ADR 0002 帧同步契约 / `w3-core` 权威状态 / 网络载荷** → 否决：C13 零 `w3-core` 改动、零权威状态。锚 `design.md` D5 / `proposal.md`「## Impact」。
- **方向 G：复制 AGPLv3 代码、引入 Java / LibGDX / Netty、以 `ConcordRTS` 作 T3/T4/T5 参考、或凭记忆断言「WC3 是这样」** → 否决：C10 / `UPSTREAM.md:114` / C12。锚「## 参考项目对照」。
- **方向 H：用离屏 A-B / CPU 全绿冒充真窗口人工验收，或把规格门写成 `approved` / 回填指纹 / self-approve / 绕过 `spec_gate_check()`** → 否决：C13 / `CODEBUDDY.md §9`。锚 `decision-memo.md`「## 规格门」/ `tasks.md` 组 5。

## 参考项目对照

> 归属声明：本小节逐条**复用并标明**本轮用户任务书 C 节提供的 `reference-researcher`「参考对照报告」，以及 leader + 两个只读 subagent（`warsmash-archaeologist` / `vera20k-archaeologist` 口径）的逐锚实测结论，**不冒充本会话重新委派产出新报告**。锚缩写 `W/` = `WarsmashModEngine/core/src/com/etheller/warsmash/`；固定提交 `docs/references/UPSTREAM.md:14` = `f9e0aeed…`；本地 HEAD 口径差 `[待核]`（critic 实测本机 Warsmash HEAD `6dac6537` ≠ 纪要 `19b59bd6`，固定提交行号亦未复核，不写死任一为已核），故凡涉及 `W/` 锚的语义结论一律标 `[待核]`、不冒充已核。矩阵命中 **T4 主 / T3 / T5 / T1 / T6 边界 / T2 排除 / T7 排除**（`UPSTREAM.md:106-114`、触发 `:118-122`）；复用 L3 推导层 `docs/porting/warsmash/details/01-相机与场景组织.md` 与 `04-联机与帧同步组织.md`（非权威、`[待核]`，`openspec/config.yaml:50-63`）。

- **项目 `WarsmashModEngine`（AGPLv3，T4 主 / T5 语义；C2 / C3 / C4 / C5 / C9）**
  - **路径**：`W/viewer5/handlers/w3x/camera/GameCameraManager.java:21-23,35-49,51-54,95-124,126-132`；`W/viewer5/Camera.java:138-143,213-223,253-254,301-303`；`W/viewer5/CameraManager.java:36-55`；`W/viewer5/RenderMathUtils.java:168-195`；`W/viewer5/Scene.java:228-236,295-307`；`W/WarsmashGdxMapScreen.java:120-135,187-191,219-250`；`W/viewer5/handlers/w3x/War3MapViewer.java:361-381`；`W/parsers/w3x/CompoundDataSource.java:94-100`（路径 `[待核]`，按报告口径）；`W/parsers/w3x/War3Map.java:46-51,77-78`；`W/common/DataTable.java:102-150`；`W/common/HashedGameObject.java:106-122`；`W/MeleeUISetupWorldFrameViewportPart1.java:219-226`（UI 包路径 `[待核]`）；`W/MeleeUIMeleeUIPart1.java:244-250`；`core/assets/warsmash.ini:1-18`；`W/viewer5/handlers/mdx/RenderUnit.java:104-107`；`W/viewer5/handlers/mdx/RenderUnitUpdateAnimationsPart1.java:106-147,201-202`；`W/viewer5/Node.java:131-137`；LibGDX 1.12.1 `gdx-1.12.1-sources.jar` 的 `Quaternion.java:340-367,432-441` / `Matrix4.java:817-844`。
  - **借鉴**：相机姿态公式（`R=Rz·Rx`、Z-up `worldUp`、三参 `setToLookAt` 右乘 `view=R·T(−L)`、`viewProjection=P·V`、`fov` 传入 `perspective` 后内部再 `tan(fovy/2)`）与六档参数读取链（`miscData.get("Camera")` → 6 个 `CameraPreset`、`[CameraRates]`、五份 Misc 末源优先合并 + 地图内嵌覆盖、`DataTable` 段名 / 逗号分档、`getFieldFloatValue` 越界回退 `0f`）；内容区视口与 `glViewport/glScissor` 同 `rect`；开局 `target=startLocation`；朝向单链 `doo angle → facing → 绕 +Z`；默认相机常量与 `getSetup` 下限语义。以上**只借鉴设计语义**、以 Rust 组合 / 所有权落地，用于「取证结论固化 + 修正方案规格」，不进 `crates/` 实现。
  - **明确不借鉴（含许可证理由）**：AGPLv3 与本项目 GPLv3 组合有条件，**只借鉴设计语义、不得复制代码**、不引入 Java / LibGDX 依赖（`UPSTREAM.md:53,109` / `ADR 0001:17,59,71`）；**引代码须按 `ADR 0001:66-73,94-99` 复核点重评**（`ADR 0001:94-99` 的短片段对照只适用 `docs/porting/**`、带 `路径:行号` 锚、≤15 行、不贴可编译完整实现、不进 `crates/`），本 change 只读 `openspec/` 不引代码片段；`float` + `1/20f` delta 的帧率驱动逼近**明确不借鉴**（ADR 0002 的 30 Hz 整数帧 / 表现层不得由墙钟 / 刷新率推导）；Warsmash 全仓 Grep `[Camera]` / `AOA=` **零命中**，真值只来自玩家本机数据源，其仓库不构成 `[Camera]` 数值事实来源。
  - **锚**：`docs/references/UPSTREAM.md:14`（固定提交）/ `:53` / `:109`（T4）/ `:110`（T5）/ `:114`（T3/T4/T5 边界）/ `:118-122`（触发时机）；`docs/decisions/0001-license.md:17,59,66-73,94-99`；上列全部 `W/` 路径（`[待核]`：本地 HEAD 口径差 critic 实测 `6dac6537` ≠ 纪要 `19b59bd6`、固定提交行号未复核）；`decision-memo.md` C2–C5 / C9 / C10 / C12。

- **项目 `godot_warcraft3`（MIT，T3/T5；C7 / C10）**
  - **路径**：`godot_warcraft3/tools/asset-convert/src/mat4.js:138-141`（`wc3ToGltfVec3(x,y,z)=[x,z,−y]`）；`godot_warcraft3/tools/godot/import_billboard_pose.gd:11-22`（逐帧 `camera_basis` / `facing` / `entry.pivot` / 保留 scale）；`docs/references/UPSTREAM.md:108`（T3）/ `:110`（T5）。
  - **借鉴**：`wc3ToGltfVec3` 轴转换与 `import_billboard_pose.gd:11-22` 的 billboard pivot / scale 口径，作为本项目 `gltf_to_world` 与 godot 轴转换复合后 det=−1 反射、以及逐帧朝向来源的**方向性对照**；矩阵 T3 / T5 的既有资产格式与场景 HUD 口径继续有效。
  - **明确不借鉴（含许可证理由）**：MIT 与 GPLv3 **单向兼容**（`ADR 0001:49`），但本项目按 `UPSTREAM.md:108` / `:110` 与 ADR 0001 只读参考、**不复制 GDScript / Godot 宿主实现**（ADR 0003 否决 Godot 宿主）；资产与派生 JSON / PNG 一律不入库（ADR 0001）；其六档试验值 / 未完成实机校准的相机参数不作已验证经典事实或权威定义（`[待核]` 不冻结）。
  - **锚**：`docs/references/UPSTREAM.md:108`（T3）/ `:110`（T5）/ `:114`（交叉参考注记）；`docs/decisions/0001-license.md:49`；`docs/decisions/0003-scope.md`；上列 godot 路径；`decision-memo.md` C7 / C10。

- **项目 `vera20k`（GPLv3 + Section 7 附加条款，T1/T6）—— 边界不变、本主题无新命中**：`UPSTREAM.md:106` / `:112` 的确定性 lockstep / 状态哈希 / 网络传输边界保持；本 change **不触 ADR 0002 六项契约**（30 Hz 整数帧、稳定命令排序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 快照、权威状态 / 哈希 / 快照集合、golden hash）、**不声称跨平台确定性新验证**；Section 7 附加条款**仅真复制其代码时才进入**（`ADR 0001:30`），本 change 零代码复制。锚 `docs/references/UPSTREAM.md:22`（升级复核）/ `:106` / `:112`；`docs/decisions/0001-license.md:30` / `0002-determinism.md`。

- **项目 `rts_kernel_cs`（MIT，T2）—— 排除**：本 change 属表现层相机 / 视口 / 朝向，不涉移动 / 寻路 / 帧阶段语义；其 `double` 数值路线与「不承诺跨平台确定性」**不采用**（ADR 0002 / `UPSTREAM.md:107`）。锚 `docs/references/UPSTREAM.md:107`。

- **项目 `ConcordRTS`（GPL-3.0-only，T7）—— 明确不借鉴**：`UPSTREAM.md:114` 明定 T3 / T4 / T5 MUST NOT 参考；其 RA2/YR 专属格式（SHP / VXL / TMP / MIX / INI）、规则 / 数值 / 玩法绝不作 WC3 事实来源（WC3 业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威，本 change 非玩法、不引编号）；`README.md` 自述「开发验收完成 N 项」「逐字节一致」不作已验证事实、不得据其声称跨平台确定性已达成（ADR 0002 待验证项）；只读、不复制代码、不引入依赖、不作子模块。锚 `docs/references/UPSTREAM.md:33`（准入复核）/ `:112`（T7）/ `:114`（交叉参考注记）/ `openspec/config.yaml` 的 `rules.design`。

**复用声明与参考缺口登记（一律 `[待核]` / 回到人拍板，不臆造）**：① 复用本轮 `reference-researcher` 对照报告与 L3 推导层 `docs/porting/warsmash/details/01-相机与场景组织.md`、`04-联机与帧同步组织.md`（非权威、`[待核]`），不冒充本会话新委派、不把推导层结论写成权威事实；**既有 `[待核]` 记录复用**：经典 `[Camera]` 真值早见 `openspec/changes/archive/2026-12-06-p24-war3-camera-hud/design.md:9` / `decision-memo.md:19`（C10）/ `proposal.md:7`（`godot_warcraft3/assets/.staging/wc3-assets/UI/MiscData.txt:60-70` / `apps/game/client/camera/rts_camera.gd:8-11,28,361-362`）与 `openspec/changes/archive/2026-12-13-fix-classic-viewport-aspect/decision-memo.md:13,14`（C3 / C4），本轮只是四项取证增量（本机 1.27a `War3Patch.mpq` 直接提取、末源优先来源链与工具口径差、LibGDX 源码实测、六档公式复算与常量对照；见 Context / C2），不冒充首次发现全部；`docs/design/game/CAMERA_TRIAL.md:3,7` 实机校准未完成、不宣称 1:1 复刻，公式与常量口径一致不等于实机画面 1:1 对齐；② `[Camera]` 真值只来自玩家本机数据源、Warsmash 全仓 Grep 零命中 ⇒ 按 `UPSTREAM.md:122`「参考项目也没有答案」如实登记，回到用户拍板、不臆造；③ 固定提交 `f9e0aeed…` 行号未复核、本地 HEAD **口径差 `[待核]`**（critic 实测 `6dac6537` ≠ 纪要 `19b59bd6`，不写死任一为已核）；④ Z-up→Y-up yaw 符号两支候选 `[待核]`、须本项目两套来源实测裁决，取哪支不冻结进规格；⑤ 工具口径差异（末源优先 vs 首源）导致的覆盖版取值与 `w3-export --mpq` / `--map` 路径差异 `[待核]`；⑥ 内容区比例（约 76% vs 71%）与取景距离 / 裁剪面口径的裁决属真窗口人工拍板 `[待核]`，不作已核实经典事实、不冻结进权威定义；⑦ 真窗口 `app.rs:485-489` 的 `Some(pan)` / `None` 两路与 `sync_local_seat`（`app.rs:557,1567,464,469`）每帧入口的单套 yaw 裁决 `[待核]`，`None` 路径经 `camera.rs:126-128` 带入夹具 −52°，漏判 else 分支会复现「改了多遍还是错」（C9 / D4）；⑧ 公式与常量口径一致是否等于同场景实机画面 1:1 对齐属 `[待核]` 视觉 oracle，不升格为已核实经典事实。按 `UPSTREAM.md:122` 与 `openspec/config.yaml` 的 `rules.design`，以上一律**回到用户拍板、不臆造**；结论改变四件套任一 artifact MUST 按 `CODEBUDDY.md §8` 同步回查其余三份、重算指纹并重走规格门。

## Risks / Trade-offs

- **[Risk] 继续调参或把反射手性 / 眼距当参数掩盖，令结构性根因再次被藏起来** → Mitigation：D1 / D2 / D3 与「## 被否方向台账」方向 A/B、C2–C9 逐锚取证、`specs` 的「不以眼距补偿掩盖视口比例差」「yaw 符号裁决不预设结论」Scenario。
- **[Risk] Z-up→Y-up yaw 符号两支未经实测被冻结进规格 / 常量，或 `[待核]` 数值被写进仓库** → Mitigation：D3 / D5、`decision-memo.md`「## 待确认项」、合规硬边界（整表不入库、`ADR 0001:85-92` 路径 A）、`openspec/config.yaml` 的 `rules.design`。
- **[Risk] 第二套夹具 yaw 口径令真窗口与离屏诊断观感分叉；后续 apply 只改 `Some(pan)` 分支、漏判 else 与 `sync_local_seat` 每帧入口** → Mitigation：D4 / C9 两路分支 + 每帧入口锚（`app.rs:485-489,557,1567,464,469` / `camera.rs:126-128`）、`specs/wc3-viewport-parity/spec.md`「真窗口与夹具共用单套 yaw」Scenario 的 WHEN/THEN 覆盖两路、`tasks.md` 3.1 / 3.2 / 3.4 验证项与组 5 真窗口人工清单。
- **[Risk] 把既有 `[待核]` 归档记录冒充本轮首次发现，或把公式与常量口径一致升格为实机画面 1:1 已对齐** → Mitigation：Context / C2 / C3 的「既有记录 + 四项取证增量」复用声明、`docs/design/game/CAMERA_TRIAL.md:3,7` 与 p24 归档锚的降级标注、`specs/wc3-viewport-parity/spec.md` 取证口径 Scenario、方向 A 否决保留 `[待核]` 强度。
- **[Risk] 把 MPQ 派生真值表 / 导出证据文件写进仓库，或复制 AGPLv3 代码 / 引入 Java / LibGDX / Netty** → Mitigation：D5 /「## 参考项目对照」不借鉴项、`git status --short` 与 `asset scan` 复核、`ADR 0001:66-73,94-99` 复核点边界、用户「只写 `openspec/`」范围。
- **[Risk] 规格门 `status: pending` 令 `spec_gate_check()` 报红** → Mitigation：C13——这是走规格门的正确 fail-closed 信号，不绕过、不改门禁、不回填指纹、不 self-approve；指纹由 `python tools/scripts/verify_all.py --fingerprint converge-classic-camera-and-facing` 如实记录供人拍板后回填。
- **[Risk] 离屏截图 / CPU 全绿被当作真窗口验收已通过** → Mitigation：D6，一律「待人工 / 不标通过」，CI MUST NOT 声称已验证 GPU 或真实画面。
- **[Risk] 台账写成 旧式数字编号形式，approved 后误触发玩法 change 的「规则文档同步」结构检查** → Mitigation：本台账用「方向 A/B/C…」、`design.md` 不引 `R-x.y` 编号（前几个 change 的已知知情项、`verify_all.py:40`）。
- **[Risk] 移植知识库回写被误认为已完成 / 推导层结论覆盖权威层** → Mitigation：`decision-memo.md`「## 移植文档同步」如实登记「触及 + 尚未同步 + 依据」、`tasks.md` 组 2 / 组 4 契约与归档前 `port-doc-syncer` 按 token `warsmash` / `comparison` 回写（C14）。
- **[Risk] 跨平台确定性被据本 change 声称达成或新验证** → Mitigation：D1 / D2 / D3 / D4 / D5 / D6 明确零 `w3-core` 改动、零权威状态、golden hash 不变；ADR 0002 复核记录的待验证项不变。
- **[Trade-off] 本轮只固化取证与规格、不产出可玩性改善** → 换取「不再重复调参、先站稳承重约束再成文」；代价是修正效果须等规格门批准后的 `apply` 批次与真窗口人工验收，逐项登记为取舍、不冒充已解决。
- **[Trade-off] 复用 L3 推导层结论与 `[待核]` 锚** → 换取取证链可核验；代价是所有 `W/` 锚仍 `[待核]`（本地 HEAD 实测、固定提交行号未复核），不冒充已核。

## Migration Plan

1. **本轮止于规格门**：四件套 + `decision-memo.md` 一次成文 → `critic` 按清单第 7 / 10 / 12 / 13 项（含 ADR 0002 边界）出规格门报告 → **由人拍板**；`status: pending` 期不得开工、不回填指纹、不 self-approve（C13 / P2）。本轮交付到此为止。
2. **批准后的后续批次（本轮不做）**：`status: approved` + 指纹回填后，按批准规格由单一 owner `client-owner` 在 `crates/w3-client/`（视口 / yaw 接线）与 `crates/w3-render/`（朝向 / 相机矩阵）落地，按 `tasks.md` 组 3 / 组 4 顺序推进；每完成一项勾对应复选框。
3. 一次考古对照（`warsmash-archaeologist` / `vera20k-archaeologist` 按 `docs/porting/00-索引.md` 的 token→目录映射对固定提交出只读报告）→ 移植文档同步（`port-doc-syncer` 按 `tasks.md` 组 4 契约回写 `docs/porting/**`，token `warsmash` / `comparison`，只增不覆盖、全锚 `[待核]`、不贴上游代码片段）→ `critic` 代码门（全清单）→ 本地中文提交 → **人工 push** → CI 双平台 `python tools/scripts/verify_all.py` → 真窗口人工清单逐项由人工观察 → `/opsx:archive`（人工）。
4. 回滚策略：修正全在表现层、不改公开权威 API 与 `w3-core`，可整批回退 `w3-client` / `w3-render` 改动而不影响状态哈希 / 快照 / 存档兼容性；`docs/porting/**` 属只增不覆盖的推导层，回退实现不删除既有篇目（C14）。
5. 任何四件套 artifact 改动按 `CODEBUDDY.md §8` 同步回查其余三份并一起更新、重算指纹并重走规格门（重新出 `critic` 报告、由人拍板），不得由实现方自行放行。

## Open Questions

- **Z-up→Y-up yaw 符号取哪支**（保手性 `yaw=+rad(facing)` vs 含反射 `yaw=−rad(facing)`，考古组 4 `[待核]`）：**待确认项、回到人拍板、不预设结论**（用户明确「取哪支须本项目两套来源实测、不得冻结进规格」）。推荐「先由 `client-owner` 在后续批次用同一 270° 算例对静态摆放与动态实体两支做实测 A-B，再据实测结果选定并同步回查四件套」；依据 C7 / C8 / D3；代价是规格门批准前不得把任一分支写进常量；备选为直接选定其中一支（被否于 D3 备选③）。结论若改变四件套任一 artifact，MUST 按 `CODEBUDDY.md §8` 同步回查其余三份、重算指纹并重走规格门。
- **内容区比例（约 76% vs 71%）与取景距离 / 近远裁剪面口径的裁决**：`[待核]`，须真窗口人工拍板；不作已核实经典事实、不冻结进权威定义（C6 / C9 / D2 / D4）。
- **工具口径差异（末源优先 vs 首源）导致的覆盖版取值、`w3-export --mpq` / `--map` 路径差异**：`[待核]`，是否另起导出管线 change 由用户拍板、本轮不臆造（C4 / D5）。
- **固定提交 `f9e0aeed…` 行号未复核、本地 HEAD 口径差**：`[待核]`（critic 实测 `6dac6537` ≠ 纪要 `19b59bd6`，不写死任一为已核），换提交 / 升级时 MUST 回查全部锚（C11）。
- **公式与常量口径一致是否等于同场景实机画面 1:1 对齐**：`[待核]`，既有 `[待核]` 视觉 oracle（`openspec/changes/archive/2026-12-06-p24-war3-camera-hud/design.md:9` / `docs/design/game/CAMERA_TRIAL.md:3,7`），本轮四项增量只支撑数值层面一致，回到人拍板、不升格为已核实经典事实（C2 / C3）。
- **两路分支与每帧入口的单套 yaw 口径裁决**：`[待核]`，须在后续 apply 逐路实测覆盖 `app.rs:485-489` 的 `Some(pan)` / `None` 与 `sync_local_seat`（`app.rs:557,1567,464,469`）、`camera.rs:126-128`，不沿用失效的「真窗口只调 `set_initial_view`、yaw 停在 0」口径（C9 / D4）。
- **真窗口人工观感验收、离屏 A-B 图可核验性、CI 双平台裁决**：待人工，清单一律「待人工 / 不标通过」，本机全绿不冒充 CI 通过。
