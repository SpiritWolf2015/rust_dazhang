# Design

## Context

见 `proposal.md`「## Why」：用户 2026-12-13 提供 Warsmash 开局截图与本项目真窗口截图，连续 8 轮判定「相机镜头角度不对」；逐项核对后相机矩阵已一致，俯角 A-B 三档证明 56° 唯一与 `verticalAngle=34°` 相符，用户经 `AskUserQuestion` 明确拍板「重做逐帧节点 billboard（推荐）」并走规格门。当前状态（逐锚见 `decision-memo.md` C1–C13）：

- **参考语义（T4 语义权威）**：Warsmash `viewer5/Camera.java:95-104` 的 7 个 `billboardedVectorsBase` / `billboardedVectors`，`[6]` 是世界空间相机射线；`update()`（`:232-286`）仅 dirty 时以 `inverseRotation=rotation.conjugate()`（`:255`）逐个 transform（`:280-283`）；`SkeletalNode.java:134-200` 三分支取 `[6]` 求 `atan2` 后 `computedRotation.mul(...)` 落在**骨骼节点局部旋转**，父级逆旋转参与复合（C3 / C4）。`MdxComplexInstance.java:369,377` 的 `anyBillboarding` 强制每帧 `recalculateTransformation`，`GenericObject.java:56-64` 的标志位来自 MDX（C5）。粒子 / 发射器另走 `GeometryEmitterFuncs.java:212-217,253-259` 的 shader uniform quad 展开，与树 / 装饰物节点旋转**两套机制**（C6）。
- **godot 互证（T5 主 / T3 交叉）**：`tools/godot/import_billboard_pose.gd` 逐帧 `camera_basis=skeleton.global_basis.inverse()*camera.global_basis`、`facing=Basis(cb.z,cb.y,-cb.x)`，按 `entry.pivot` 求 center 后 `set_bone_global_pose`；`import_effect_compiler.gd:8-28` 记 `billboard_axis_lock_pending`、`:28` 自述 `billboard_orientation_approximation`「保留 pivot/scale、相机朝向替换源骨骼旋转」（C7）。
- **本项目现状**：`crates/w3-client/src/model_assembly.rs::place_one` 对 `ModelClass::Tree` 在装配期用 `face_opening_camera(&mut vertices, origin)` 把**整棵树**绕 `[-sin(azimuth),0,cos(azimuth)]` 后仰 `TREE_BILLBOARD_TILT_DEGREES`（56°），法线同步旋转后 `static_vertices.extend`；`camera.rs::opening_camera_azimuth()` 由 `CAMERA_HORIZONTAL` 复算方位（-90°）。这是**一次性装配期**变换，相机 yaw/pitch 变化后不更新（C9）。
- **既有接缝**：`SceneVertex` 15 分量 / 60 字节 `bytemuck::Pod`（`scene.rs:160-172`），`static_model_vertices` 为预展开 `Vec<SceneVertex>`（`:261-263`）；`build_vertices_with_occlusion(terrain, Option<&Camera>)` 每帧拼接、**已接收相机**用于遮挡剔除（`:1245-1249`）；`scene.wgsl` 的 `Globals` 只有 `view_proj`、`vs_main` 直接乘 `view_proj`、`VertexInput` 7 个 location；`gpu/mod.rs:869-870` 的 `VertexBufferLayout` 用 `size_of::<SceneVertex>()`（C10）。
- **参考缺口**：本机导出 glTF 是上游 asset-convert 产物，不含 MDX 骨骼节点 / billboard 标志 / pivot 元数据，`w3-content::load_gltf` 只读 mesh / UV / 贴图；标志位来源无第二互证，MUST 如实登记并回到用户拍板、不臆造（C11）。
- 本 change 是 1.0 迭代表现层对齐（P0–P6 已归档），一个 owner（`client-owner`），`crates/w3-core/` 零改动，纯表现层只读派生（C12）；命中矩阵 **T5 主、T3 交叉、T4 语义**（C8）。

## Goals / Non-Goals

**Goals:**

- 把静态树 / 装饰物的朝向由装配期一次性整树后仰替换为逐帧节点 billboard：相机逆旋转射线 → 节点局部旋转 → 「pivot + 局部偏移」顶点组展开，随相机 yaw / pitch 每帧更新。
- 在 `build_vertices_with_occlusion(terrain, Option<&Camera>)` 既有只读派生接缝内完成，保持 `SceneVertex` / `scene.wgsl` / `VertexBufferLayout` 零改动与 `ScreenProjection` / `Camera::matrix` 同源。
- 维持表现层只读、零权威状态、零资产入库、零版本号 bump；补齐 CPU 回归 / 反向验证（改坏验红）/ 离屏 A-B / 真窗口人工验收边界，并把参考缺口如实登记到 `decision-memo.md` 待确认项、回到用户拍板。

**Non-Goals:**

- 不改相机矩阵 / FOV / 内容区 aspect / HUD 构图，不改 `fix-classic-viewport-aspect` 已批准并规格锁定的四件套与 `wc3-viewport-parity` 契约（C2）。
- 不实现粒子 / 发射器的 shader uniform quad 展开（C6）、不实现 godot `billboard_axis_lock_pending`（C7）、不臆造 MDX 标志位 / pivot 元数据来源、不越界改上游 asset-convert 导出管线（C11）。
- 不改 `crates/w3-core/` / CI / 工具脚本 / `docs/`，不新增依赖、不引入 Java / LibGDX / Godot / C# 实现，不实现玩法规则编号、不碰网络载荷与 lockstep 命令帧，不改 `3d-rendering` 既有 requirement 正文与 Scenario。

## Decisions

### D1 选 CPU 侧每帧按相机展开「pivot + 局部偏移」顶点组（用户拍板口径）

- **决定**：以 Warsmash `Camera.java:241-244` + `SkeletalNode.java:142-200` 语义为口径，在表现层每帧由相机只读位姿导出逆旋转射线 `[6]`，与节点父级逆旋转复合求局部旋转，再围绕 pivot 展开局部偏移顶点组（godot `import_billboard_pose.gd` 的 `facing` / `entry.pivot` 同方向互证）；废除 `face_opening_camera` 装配期整树后仰与 `TREE_BILLBOARD_TILT_DEGREES`。具体角公式与 pivot 推导属 `[待核]` 语义推导，参考缺口回到用户拍板（C11 / D3），不冒充已核实经典事实。
- **备选方案（alternatives considered）**：
  - **① CPU 侧每帧按相机展开「pivot + 局部偏移」顶点组（本决策）**：沿用 `build_vertices_with_occlusion` 已接收相机的接缝、`SceneVertex` 布局与 `scene.wgsl` 零改动，与用户「重做逐帧节点 billboard」拍板一致（C1 / C10）。
  - **② shader uniform 传相机 right/up 展开 quad** → **被否**：C6 表明这是 Warsmash `GeometryEmitterFuncs.java:212-217,253-259` / `MdxShaders.java:890-896,901,913` 的粒子 / 发射器机制，与树 / 装饰物节点旋转两套机制；会改 `Globals` / `VertexInput` / `SceneVertex` / `VertexBufferLayout`，扩出唯一呈现接缝，且 `xYQuad 0x100000` 标志在 C11 的本机 glTF 中无来源。
  - **③ 保持现状只登记已知限制** → **被否**：用户明确拍板重做（C1）；`fix-classic-viewport-aspect` 的 D4 已把装配期后仰登记为后续 change，本 change 正是承接项。
  - **④ 继续调相机矩阵 / FOV / aspect** → **被否**：C1 / C2 已逐项核对一致、俯角 A-B 三档证明 56° 相符，且 `wc3-viewport-parity` 已批准规格锁定。
- **架构原则与分层依赖（ADR 0002）**：SRP——逐帧展开只属表现层顶点组装，不渗进 `w3-core`；OCP——复用既有 `Option<&Camera>` 接缝扩展行为、不改 `SceneVertex` / shader 的封闭布局；DIP / 唯一状态所有者——`w3-core` 不反向依赖表现层 crate、只读派生边界不变；CARP / 组合——相机位姿、几何 pivot 与顶点组组合推导，不散落字面量；显式失败不静默降级——CPU 判据缺逐帧更新即失败。ADR 0005 呈现管线唯一接缝不变。
- **对跨平台确定性的影响**：纯 `f32` 表现层状态与纯函数推导，零新增权威状态、不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION`（当前 12）定义的快照 / `first_difference()`，`w3-core` 零 diff、`SNAPSHOT_VERSION` 不变、golden hash 不变、零版本号 bump；MUST NOT 由墙钟 / 刷新率 / 权威状态推导。**本 change 不声称跨平台确定性有任何新验证**（ADR 0002 复核记录：macOS / ARM64 / 其它 rustc 仍待验证），`cargo test -p w3-core --test determinism` 仅作零改动回归基线。

### D2 在既有 `build_vertices_with_occlusion` 接缝内逐帧展开，不动顶点布局与着色器

- **决定**：`static_model_vertices` 保留装配期已烘焙的「pivot + 局部偏移」分组元数据（表现层只读派生，非权威状态）；`build_vertices_with_occlusion(terrain, Option<&Camera>)` 每帧按当前相机重算局部旋转后拼接 `Vec<SceneVertex>`，遮挡剔除仍用同一 `Option<&Camera>`、不出现第二套投影口径。`SceneVertex`（15 分量 / 60 字节 `bytemuck::Pod`）、`scene.wgsl` 的 `Globals` / `vs_main` / `VertexInput`、`gpu/mod.rs:869-870` 的 `VertexBufferLayout` 一律零改动（C10）。`Camera::matrix` / `ScreenProjection` 同源不变，框选与拾取不退化。
- **备选方案（alternatives considered）**：① 给 `Globals` 加 `camera_right` / `camera_up` uniform、在 `vs_main` 展开 quad（即 D1 备选②）——**被否**，理由同上；② 扩展 `SceneVertex` 增加每顶点 pivot / 标志字段并改 `VertexBufferLayout`——**被否**，改 `bytemuck::Pod` 布局会牵动 `gpu/mod.rs` 与全部顶点生产点、越出单一 owner 的最小改动边界，且标志无来源（C11）；③ 装配期把相机矩阵烘焙进顶点、每帧只重传 MVP——**被否**，等同退回 C9 的一次性变换，相机变化后不更新；④ 另设一条 billboard 专用渲染管线——**被否**，违反 ADR 0005 唯一接缝与 ISP / LoD，制造第二套投影口径。
- **架构原则与分层依赖（ADR 0002）**：ISP——不向下游暴露「仅供 billboard」的第二顶点接口；LoD——相机 → 局部旋转 → 顶点组在表现层内部闭环，不反向触碰 `w3-core` / 网络层；CARPh / 组合优于分散——同一 `Option<&Camera>` 供遮挡剔除与 billboard 展开共用；唯一状态所有者与冻结输入边界（ADR 0004）不变。
- **对跨平台确定性的影响**：与 D1 同——纯表现层 `Vec<SceneVertex>` 拼接、稳定顺序、无随机源，零权威状态、不进哈希 / 快照，不改 golden hash；每帧顶点数 / 顺序变化只影响呈现字节流、不参与任何权威状态的字节布局，故不影响 ADR 0002 跨平台逐字节确定性契约，仍不得据本 change 声称跨平台确定性已达成或已验证。

### D3 参考缺口处置：可自证近似 + 回到用户拍板，不臆造标志位来源

- **决定**：本机导出 glTF 无 MDX 骨骼节点 / `0x8/0x10/0x20/0x40` billboard 标志 / `xYQuad 0x100000` / pivot 元数据（C11），`w3-content::load_gltf` 只读 mesh / UV / 贴图。本期以 `crates/w3-client/src/model_assembly.rs:73,118` 既有的 `ModelClass::Tree` 分类 + 几何可自证 pivot 推导承接，口径与 godot `billboard_orientation_approximation`「保留 pivot/scale、相机朝向替换源骨骼旋转」一致，**显式登记为近似而非已核实经典事实**；`billboard_axis_lock_pending`（`flags&0x70 or not flags&8`）未实现、Warsmash 三分支 `atan2` 角公式无第二互证，均登记为参考缺口 / `[待核]`，回到用户拍板（见「## 参考项目对照」缺口登记与 `decision-memo.md` 待确认项），MUST NOT 臆造标志位来源、`[待核]` 数值不得冻结进权威定义（ADR 0002）。
- **备选方案（alternatives considered）**：① 凭 Warsmash `GenericObject.java:56-64` 的标志位语义臆造本机 glTF 的等价标志并写死映射——**被否**，C11 参考缺口、违反「不臆造 / 不拿沉默当授权」；② 改上游 asset-convert 导出管线以补 MDX 骨骼 / pivot 元数据——**被否**，越出本 change 可写范围与 1.0 表现层对齐范围、属 `content-owner` / `asset-pipeline` 独立 change，且产物是 MPQ 派生数据（ADR 0001）；③ 把 `billboard_axis_lock_pending` 与粒子 quad 一并实现——**被否**，C6 / C7 两套机制、扩范围；④ 用真窗口截图反推标志位并写进常量——**被否**，无证据锚、不冒充已核实经典事实。
- **架构原则与分层依赖（ADR 0002）**：显式失败不静默降级——缺标志 / pivot 时以可诊断的既有分类近似承接并登记缺口，不静默按「未命中」跳过；`w3-core` 不反向依赖表现层 crate、冻结输入边界（ADR 0004）不变；只读参考不复制代码（ADR 0001，`WarsmashModEngine` AGPLv3 仅借鉴语义）。
- **对跨平台确定性的影响**：分类常量与 pivot 近似均为表现层只读派生，零权威状态、不进哈希 / 快照；`[待核]` 角公式只影响画面观感、不冻结进权威定义，不改变 golden hash，也不构成 ADR 0002 跨平台确定性的新验证。

### D4 验证策略：CPU 回归 + 反向验证（改坏验红）+ 离屏 A-B + 人工验收边界

- **决定**：同步重标 `crates/w3-client/src/model_assembly.rs:601,626` 一带既有装配期后仰断言，新增 CPU 回归覆盖「相机变化后逐帧重算朝向」「相机射线 / 逆旋转语义」「既有顶点布局零改动」；按 `CODEBUDDY.md §5` 形态① / ② 构造两类退化（退回装配期整树后仰、相机变化后 billboard 不更新）证明缺陷态失败、正式态通过，并加元断言防判据退化为恒真、缺陷态真经生产展开路径注入。`cargo test -p w3-core --test determinism` 作零改动基线；`render_probe` 离屏 A-B 与两张用户截图均留 gitignored 本机 `target/`、不入库；真窗口人工观感一律「待人工 / 不标通过」，CI MUST NOT 声称已验证 GPU 或真实画面。
- **备选方案（alternatives considered）**：① 只跑 `cargo test --workspace` 全绿即放行——**被否**，违反 `CODEBUDDY.md §5` 反向验证（改坏验红）硬门禁；② 用离屏截图 / CPU 全绿替代真窗口验收——**被否**，与 `CODEBUDDY.md §9` / 人工清单边界冲突；③ 把新增回归塞进 `w3-core` 一并改哈希——**被否**，C12 零 `w3-core` 改动、零新增权威状态；④ 把规格门写成 `approved` / 回填指纹绕过 `pending` 报红——**被否**，C13 / 规格门由人拍板。
- **架构原则与分层依赖（ADR 0002）**：显式失败不静默降级——反例必经真实判据路径、非旁路模拟；唯一状态所有者——回归只在表现层 crate 内注入缺陷态；中文提交信息 / rustfmt / 跨平台 Python 脚本基线照旧；ADR 0005 命令帧边界不受影响。
- **对跨平台确定性的影响**：涉及 `w3-core` 权威状态、帧序、命令排序、哈希或快照的改动为零，`cargo test -p w3-core --test determinism` 作**零改动回归基线**必须全绿；新增回归属表现层 CPU / 离屏判据，不进状态哈希与 `SNAPSHOT_VERSION` 定义的快照，不改变 golden hash，也不构成 ADR 0002 跨平台确定性的新验证。

### D5 确定性 / 资产 / 版本边界与单一 owner

- **决定**：`client-owner` 独占 `crates/w3-client/` / `crates/w3-render/` 改动；`w3-core` / `w3-net` / `w3-relay` / `Cargo.lock` / CI / 工具脚本 / `docs/` 零改动，不新增依赖（`NOTICE.md` 不变）。零新增权威状态故无需扩展状态哈希 / `SNAPSHOT_VERSION`（当前 12）快照（若将来新增 MUST 同时进入二者并跑 `determinism`）；零资产入库、零 MPQ 派生 JSON / PNG / GLB / 音效，离屏 A-B 图与用户截图留本机 `target/`。规格门 `status: pending`、不回填指纹、不 self-approve（C12 / C13）。
- **备选方案（alternatives considered）**：① 由 `content-owner` 顺带在 `w3-content::load_gltf` 补读标志位——**被否**，C11 / D3 越界且属另一 owner（「一个 change 一个 owner，不要同时改多个 owner 的文件」）；② 顺带改 `docs/references/UPSTREAM.md` 矩阵补 `viewer5/` 路径——**被否**，本 change 只写 `openspec/`，由 `docs-owner` 后续独立 change 收口；③ 写「## 省略说明」豁免规格门——**被否**，用户明确拍板走规格门（P2）。
- **架构原则与分层依赖（ADR 0002）**：唯一状态所有者与 `w3-core` 不反向依赖上层不变；ADR 0001 只读参考不复制代码、零资产；ADR 0005 呈现管线唯一接缝 / 命令帧边界不变；SRP——一次 change 只解决静态模型逐帧 billboard 一处呈现语义。
- **对跨平台确定性的影响**：纯表现层只读派生、零权威状态、不进哈希 / 快照 / `first_difference()`，`SNAPSHOT_VERSION` 与 golden hash 不变、零版本号 bump；`python tools/scripts/verify_all.py` 的 `spec_gate_check()` 报红属预期 fail-closed 信号、不绕过；ADR 0002 复核记录的待验证项（macOS / ARM64 / 其它 rustc）不变。

## 参考项目对照

> 逐条引用本轮用户任务书提供的只读「参考对照报告」（`reference-researcher` 按 `docs/references/UPSTREAM.md` 矩阵的对照口径、leader 转达；`spec-steward` 逐锚复核，不冒充本会话重新委派）结论，每条列「项目 / 路径（`file:line`，相对参考项目根）/ 借鉴 / 明确不借鉴（含许可证理由）/ 可核验锚」。固定提交见 `docs/references/UPSTREAM.md:9-15`，五个项目全部只读、不复制代码（ADR 0001）；`WarsmashModEngine` 为 **AGPLv3，仅借鉴设计语义、禁止复制任何代码**（`openspec/config.yaml` 的 `rules.design` 硬要求），与 GPLv3 组合有条件、引入代码须按 ADR 0001 复核点重评。矩阵条目见 `UPSTREAM.md:108`（T3）/ `:109`（T4）/ `:110`（T5）/ `:114`（交叉参考注记）/ `:118-122`（触发时机）。本轮为**非玩法表现层 change**，不引用 `WC3-MELEE-RULES.md` 的规则编号。命中结论：**T5 主、T3 交叉、T4 语义**（C8）。

| # | 项目 / 许可证 | 路径（`file:line`） | 借鉴 | 不借鉴（含许可证理由） | 可核验锚 |
|---|---|---|---|---|---|
| 1 | `godot_warcraft3`（MIT，**T5 主 / T3 交叉**） | `tools/godot/import_billboard_pose.gd`；`tools/godot/import_effect_compiler.gd:8-28`；`docs/design/asset-convert/PE2_GODOT.md:106` | 逐帧 `camera_basis=skeleton.global_basis.inverse()*camera.global_basis`、`facing=Basis(cb.z,cb.y,-cb.x)`、按 `entry.pivot` 求 center 后 `set_bone_global_pose` → 支撑 D1「相机逆旋转 → 节点局部旋转 → pivot + 局部偏移」；`:28` 自述 `billboard_orientation_approximation`「保留 pivot/scale、相机朝向替换源骨骼旋转」支撑 D3 的可自证近似口径；`flags&0x70 or not flags&8` 记 `billboard_axis_lock_pending` 与 `XY Quad 0x100000 \| 关粒子 Billboard` 作方向性互证（C7） | Godot / GDScript / C# 桥接实现不复制；MIT 与 GPLv3 单向兼容但本项目零资产、只读参考不复制代码（ADR 0001）；`billboard_axis_lock_pending` 本期不实现、`import_effect_compiler.gd` 的粒子 / PE2 语义不扩范围；其原创三族单位名 / 数值不作事实来源（`UPSTREAM.md:110`）；**不把近似口径冒充实机校准结论** | 逐锚打开上述 `file:line`；`UPSTREAM.md:108`（T3）/ `:110`（T5）/ `:114`；本项目 `crates/w3-client/src/model_assembly.rs:229,252-255`、`crates/w3-render/src/scene.rs:1245-1249` |
| 2 | `WarsmashModEngine`（**AGPLv3，仅语义参考、不复制代码**，**T4 语义权威**） | `core/src/com/etheller/warsmash/viewer5/Camera.java:95-104,232-286,241-244,255,280-283`；`viewer5/SkeletalNode.java:134-200`（`:143/163/183`、`:156/176/196`、`:140`）；`viewer5/handlers/mdx/MdxComplexInstance.java:264-271,369,377`；`viewer5/handlers/mdx/GenericObject.java:56-64,78,80-81`；`com/hiveworkshop/rms/parsers/mdlx/MdlxGenericObject.java:31`；`viewer5/handlers/mdx/GeometryEmitterFuncs.java:212-217,253-259`；`viewer5/handlers/mdx/MdxShaders.java:890-896,901,913`；`viewer5/handlers/w3x/W3xSceneLightManager.java` | **仅借鉴设计语义**：① 7 个 `billboardedVectors` 与 `[6]` 世界空间相机射线、`inverseRotation` 仅 dirty 时重算（C3）；② 三分支取 `[6]` 求 `atan2` 后落在**骨骼节点局部旋转**、父级逆旋转参与复合、X 分支 `computedScaling.z*=-1`（C4 → D1）；③ `anyBillboarding` 强制每帧 `recalculateTransformation` 与标志→node 来源（C5 → D1 逐帧口径）；④ 粒子 / 发射器 shader uniform quad 是另一套机制、`W3xSceneLightManager` 无 camera / billboard 引用（C6 → D1 备选②否决） | **AGPLv3 与本项目 GPLv3 组合有条件，禁止复制任何代码 / rawcode / FDF 文本**；Java / LibGDX 依赖不引入、引入代码须按 ADR 0001 复核点重新评估；MDX flags 语义**不照搬为本机 glTF 的标志位来源**（C11 参考缺口、D3）；`GeometryEmitterFuncs` / `MdxShaders` 的 quad 展开不实现（D1 备选②否决）；`miscData` 等 MPQ 派生数值不入库（`UPSTREAM.md:92`） | 逐锚打开上述 `file:line`；`UPSTREAM.md:109`（T4）/ `:53`（AGPLv3 只借设计）/ `:92`（派生数据不提交）/ `:100`（不得凭记忆下结论）/ `:114`；本项目 `crates/w3-client/src/model_assembly.rs:303-306` / `crates/w3-render/src/shaders/scene.wgsl:9-41` |
| 3 | `vera20k`（GPLv3 + Section 7 附加条款） | `src/render/vxl_raster.rs:1134`（RA2 `VXL_Submit_Billboard` 注释） | 无（仅确认存在 RA2 等距专属的 billboard 注释，不构成 WC3 事实来源） | RA2 等距专属 VXL / SHP 实现不借鉴；GPLv3 + Section 7 附加条款**只有真的复制代码时**才进入（ADR 0001 / `UPSTREAM.md:106`）；本主题不作事实来源（矩阵 T1 不命中） | `UPSTREAM.md:106`（T1）/ `:111`（T6）/ C8 |
| 4 | `rts_kernel_cs`（MIT） | 本轮**零取证**（矩阵 T2 不命中） | 无 | `double` 数值路线与「不承诺跨平台确定性」不采用（ADR 0002）；C# 实现不复制（`UPSTREAM.md:107`） | `UPSTREAM.md:107`（T2）/ `:52`（double 不采用）/ C8 |
| 5 | `ConcordRTS`（GPL-3.0-only，C++20 RA2/YR 引擎） | 本轮**零取证**（矩阵 T7 不命中） | 无 | **T3 / T4 / T5 MUST NOT 以 `ConcordRTS` 为参考**（`UPSTREAM.md:114`）；其 RA2/YR 专属格式 / 规则 / 数值绝不冒充 WC3 玩法 / 格式 / 数值事实，`README.md` 自述验收不作已验证事实；GPL-3.0-only 与本项目 GPLv3 同族，只读、不复制代码、不引入依赖、不作子模块 | `UPSTREAM.md:112`（T7）/ `:114`/ `:121`（critic 第 12 项边界）/ C8 |

**参考缺口登记（按 `UPSTREAM.md:122` 如实登记、回到用户拍板、不臆造）**：① **本机导出 glTF 不含 MDX 骨骼节点 / billboard 标志 / pivot 元数据**（`w3-content::load_gltf` 只读 mesh / UV / 贴图），Warsmash `GenericObject.java:56-64` / `MdlxGenericObject.java:31` 的标志位语义无法在本机资产中逐锚复用 → **回到用户拍板**，本期以 `ModelClass::Tree` 既有分类 + 几何可自证 pivot 近似承接（D3），不臆造标志位来源，若要求精确标志驱动须另起资产管线 change。② **godot `billboard_axis_lock_pending`（`flags&0x70 or not flags&8`）未实现** → 登记为已知限制 / 后续独立 change，不冒充已解决。③ **Warsmash 三分支 `atan2(z,y)` / `atan2(-z,x)` / `atan2(y,x)` 角公式无第二互证** → `[待核]` 语义推导，godot `facing=Basis(cb.z,cb.y,-cb.x)` 只作方向性互证，不冒充已核实经典事实、不冻结进权威定义（D3）。④ **矩阵 T4 第四列「具体路径」缺 `viewer5/` 目录**：本轮 Warsmash 语义锚全部位于 `core/src/com/etheller/warsmash/viewer5/`，矩阵条目未列该路径，属路径缺口；本 change 只写 `openspec/`、不改 `UPSTREAM.md`，由 `docs-owner` 后续独立 change 收口，本轮以参考项目内可核验路径锚补齐事实、不虚构矩阵条目。⑤ 真窗口人工观感无替代证据，待人工验收、不标通过；两张用户截图与离屏 A-B 图留本机 `target/`、不入库，可核验性由人工核对。

## Risks / Trade-offs

- **[Risk] 退回装配期整树后仰 / 相机变化后 billboard 不更新** → Mitigation：D4 的 CPU 回归 + 反向验证（改坏验红）两类缺陷态必红，元断言防判据恒真；`specs/3d-rendering/spec.md` 的「相机变化后逐帧重算朝向」Scenario 给可执行判据。
- **[Risk] 臆造 MDX 标志位 / pivot 来源，或把 `billboard_orientation_approximation` 近似冒充已核实经典事实** → Mitigation：C11 / D3 /「## 参考项目对照」缺口登记，回到用户拍板、`[待核]` 不冻结进权威定义。
- **[Risk] 改 `SceneVertex` / `scene.wgsl` / `VertexBufferLayout` 引入第二套顶点布局或投影口径** → Mitigation：D2 明确零改动，`ScreenProjection` / `Camera::matrix` 同源，specs 的「相机射线与逆旋转语义」Scenario 复核框选与拾取。
- **[Risk] 误改相机矩阵 / `fix-classic-viewport-aspect` 四件套，导致规格解锁** → Mitigation：C2 / Non-Goals / D5，本 change 独立、只写 `openspec/` 且不动 `wc3-viewport-parity` 契约。
- **[Risk] 规格门 `status: pending` 令 `spec_gate_check()` 报红** → Mitigation：C13——这是走规格门的正确 fail-closed 信号，不绕过、不改门禁、不回填指纹、不 self-approve；指纹由 `python tools/scripts/verify_all.py --fingerprint fix-tree-billboard-node-rotation` 如实记录供人拍板后回填。
- **[Risk] 离屏截图 / CPU 全绿被当作真窗口验收已通过** → Mitigation：D4，一律「待人工 / 不标通过」，CI MUST NOT 声称已验证 GPU 或真实画面。
- **[Risk] 跨平台确定性被据本 change 声称达成或新验证** → Mitigation：D1 / D2 / D4 / D5 明确零 `w3-core` 改动、零权威状态、golden hash 不变；ADR 0002 复核记录的待验证项不变。
- **[Trade-off] 以 `ModelClass::Tree` 分类 + 几何 pivot 近似替代 MDX 标志驱动** → 换取「不臆造标志位来源、不越界改资产管线」；代价是树 / 装饰物的三分支轴锁与 `billboard_axis_lock_pending` 语义不精确，逐项登记为参考缺口 / 已知限制，由用户拍板与后续 change 承接，不冒充已解决。

## Migration Plan

无数据迁移、无快照格式变更（`SNAPSHOT_VERSION` 仍 12、零版本号 bump）。实现分步：先让装配期 `face_opening_camera` 后仰退场并保留「pivot + 局部偏移」分组（D1），再在 `build_vertices_with_occlusion` 既有 `Option<&Camera>` 接缝内做逐帧局部旋转展开（D2），随后重标 CPU 回归 / 反向验证、补离屏 A-B 与全量门禁（D4）；每步自带门禁与本地中文提交。回滚 = 恢复装配期后仰常量与既有断言、撤销逐帧展开，不涉及 `w3-core` / 快照 / 网络线格式。任何四件套 artifact 改动按 `CODEBUDDY.md §8 / §9` 同步回查其余三份、重算指纹并重走规格门（重新出 `critic` 报告、由人拍板），不得由实现方自行放行。

## Open Questions

无阻塞性未知：会改变 specs / 方案 / 任务分解的取舍已由用户 P1 拍板或进 `decision-memo.md`「待确认项」（glTF 标志 / pivot 来源、`billboard_axis_lock_pending` 未实现、三分支角公式无第二互证、真窗口人工验收、规格门批准、矩阵 T4 路径缺口收口）。这些**不是可安全延后的实现细节而是参考缺口**，按 `UPSTREAM.md:122` 与 `CODEBUDDY.md §8` 如实登记并回到用户拍板，不臆造、不静默带入任务分解。
