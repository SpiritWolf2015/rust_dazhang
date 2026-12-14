# Design

## Context

见 `proposal.md`「## Why」：用户 2026-12-13 拍板方案 1，只重写表现 / 渲染层组织（`w3-render` / `w3-client` 常驻实例与节点层），玩法内核与 ADR 0002 帧同步契约不动。本项目现状（`decision-memo.md` C9）：`crates/w3-render/src/gpu/mod.rs:206-215` 的 `Camera{aspect,pan,zoom,yaw}` 仅 4 字段、`:53-88` 六档常量、`:869` `VertexBufferLayout=size_of::<SceneVertex>()=60`；`crates/w3-render/src/scene.rs:340` `SceneVertex`(60B)、`:425` `Scene` 常驻 BTreeMap/Vec、`:446` `billboard_node_groups`、`:1469` `build_vertices_with_occlusion` 每帧返回新 `Vec<SceneVertex>`；`crates/w3-render/src/shaders/scene.wgsl:8-13` `Globals` 仅 `view_proj`、`:15-23` `VertexInput` 7 属性、`:35-44` `vs_main` 只做 `view_proj` 变换；`crates/w3-client/src/app.rs:1099-1131` `render_one` 相位、`crates/w3-client/src/model_assembly.rs:62-63` `static_vertices:Vec<SceneVertex>`。已核实的只读考古与对照事实（`decision-memo.md` C2–C8）给出 Warsmash `viewer5/` 的常驻相机矩阵 / dirty 9 步、场景游标与批次槽位、节点局部 / 世界矩阵与 `wasReallyDirty` 强制重算语义，以及 godot 逐帧 pivot / scale 互证。矩阵命中 **T5 主 / T3 交叉 / T4 语义**；`docs/porting/**` 属 L3 推导层、非权威（`openspec/config.yaml:50-63` / `CODEBUDDY.md §9`）。规格门 `status: pending`、由人拍板（C13）。

## Goals / Non-Goals

**Goals:**

- 把静态模型几何 / 呈现 / 场景组织从「每帧新建顶点流」改为「常驻实例 + 节点层 + dirty 门控重算」，槽位与游标按只读视图稳定顺序复用。
- 相机常驻 4 组矩阵 / 逆旋转向量 / 7 组 `billboardedVectors` 与 dirty 门控；节点常驻 pivot / local* / world* / inverseWorld* / parent / children / dirty，世界矩阵按父·局部复合。
- 场景更新顺序 `camera.update()` → 游标归零 → 内层更新 → 倒序收缩 → 深度排序 → `update → startFrame → render` 以 Rust 组合 / 所有权落地。
- 守住 ADR 0002 只读表现层、ADR 0005 唯一呈现接缝、ADR 0001 零资产与 AGPLv3 语义参考边界；一次成文四件套一致。

**Non-Goals:**

- 不改玩法内核 / `w3-core` / 权威状态 / FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 网络载荷与 lockstep 命令帧（ADR 0002 / ADR 0005）。
- 不引入 shader uniform / 骨骼纹理展开机制（备选②）、Java / LibGDX / Godot 实现或新依赖；不复制 `WarsmashModEngine` AGPLv3 代码。
- 不臆造本机 glTF 的 MDX 骨骼节点 / billboard 标志 / pivot 元数据；不改上游 asset-convert 导出管线、不改 `UPSTREAM.md` 矩阵。
- 不预设 `SceneVertex` / `scene.wgsl` / `VertexBufferLayout` 零改动结论（列为「## Open Questions」待确认项、回到人拍板）。
- 不以离屏 A-B / CPU 全绿 / CI 全绿冒充真窗口人工验收，不自 approve 规格门、不回填指纹。

## Decisions

### D1 选方案 1：常驻实例 + 节点层 + dirty 门控重算（用户拍板口径）

- **决定**：按 `decision-memo.md` P1 / C1 的用户拍板，采用方案 1。相机层常驻 `rect/fov/aspect/location/rotation/inverseRotation` + 4 组矩阵 + `directionX/Y/Z` + `vectors[7]` / `billboardedVectorsBase[7]` / `billboardedVectors[7]` + `planes[6]` + `dirty`（C2）；`update()` 仅 dirty 时按 9 步（投影矩阵 → `rotation.toMatrix(viewMatrix)`+translate → `inverseRotation` 共轭 → `viewProjectionMatrix` → `unpackPlanes` → `inverseViewMatrix.inv()` → 三方向轴变换 → `inverseViewProjectionMatrix.inv()` → 7 个 `billboardedVectors` 变换 → `dirty=false`），所有 setter 置 dirty；每帧 `applyAtRate*` 逼近参数、`moveToAndFace` 与六档参数读取沿用既有表现层入口（C3）。场景层常驻 `instances/batchedInstances/currentXxx` 游标 / `batches` / `instanceDepthComparator` / `lightManager` / `fogSettings`，按 C4 顺序更新，`RenderBatch.clear()` 只置 `count=0`、`add()` 按 count 复用槽位（C6）；节点层常驻 pivot / local* / world* / inverseWorld* / localMatrix / worldMatrix / parent / children / dirty（C5），`wasReallyDirty = forced || wasDirty || parent.wasDirty || anyBillboarding || overrideWorldRotation` 使 billboard 节点每帧 `recalculateTransformation`、其余节点仅在 dirty 时重算，`worldMatrix=parent.worldMatrix·localMatrix`。剔除用 `camera.planes` + `testSphere`，呈现与拾取仍同源（C4 / `proposal.md`「## Impact」）。以上全部**只借鉴设计语义**、以 Rust 组合 / 所有权落地（C10）。
- **备选方案（alternatives considered）**：
  - **① 常驻实例 + 节点层 + dirty 门控重算** → **采纳**（用户拍板方案 1）。依据 C2–C6 的上游语义与 C9 本项目现状缺口；代价是需重新组织 `w3-render` / `w3-client` 的常驻状态与更新顺序、改造既有 CPU 回归与离屏基线；既有 `3d-rendering` 归档合入的 +3 requirement 不变。
  - **② shader uniform / 骨骼纹理展开** → **被否**：C6 表明 `MdxShaders` 的 `boneTexture` / `u_hasBones` / `u_vertices[4]` / `u_cameraZ` 与 `GeometryEmitterFuncs:211-259` 是粒子 / 发射器另一套机制（`xYQuad` 选 `camera.vectors` 否则 `billboardedVectors`），改 `SceneVertex` / `scene.wgsl` / `VertexBufferLayout` 会把唯一呈现接缝扩成两套口径，且 `xYQuad 0x100000` 标志在本机 glTF 无来源（C11）；仅作语义边界、不引入实现。
  - **③ 保持现状只登记已知限制** → **被否**：用户明确拍板启动新 change 按方案 1 做；C9 现状 `build_vertices_with_occlusion` 每帧返回新 `Vec<SceneVertex>` 正是待重写的组织问题。
  - **④ 改玩法内核 / 帧同步契约以承载表现组织** → **被否**：C1 范围界定 + C12 零 `w3-core` 改动。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：SRP——相机层预计算、节点层局部旋转、场景层槽位复用各守一处；唯一状态所有者——常驻状态全在表现层 crate，`w3-core` 不反向依赖上层；显式失败不静默降级——缺元数据 / 缺标志位登记缺口而非静默按「未命中」跳过；只读参考不复制代码（ADR 0001 / C10）；ADR 0005 呈现管线唯一接缝与命令帧边界不变。
- **对跨平台确定性的影响**：涉及 `w3-core` 权威状态、帧序、命令排序、哈希或快照的改动为零；常驻矩阵 / 向量 / 槽位全是表现层只读派生，`f32`/`f64` 表现层状态不进 FNV-1a 哈希与 `SNAPSHOT_VERSION` 定义的快照，30 Hz 整数帧与 golden hash 不变。ADR 0002 复核记录中 macOS / ARM64 / 其它 rustc 仍属待验证项，**不得据本 change 声称跨平台确定性有新验证**。

### D2 在既有呈现接缝内落常驻组织，顶点布局口径不预设

- **决定**：常驻组织落在 `crates/w3-render/src/scene.rs` / `gpu/mod.rs` 与 `crates/w3-client/src/app.rs` / `model_assembly.rs` 的既有呈现接缝内，沿用 `ScreenProjection` / `Camera::matrix` 同源投影、遮挡剔除仍用同一相机；`SceneVertex`（60B）、`scene.wgsl` 的 `Globals` / `VertexInput`、`VertexBufferLayout` 三者**是否零改动**列为「## Open Questions」待确认项、回到人拍板，拍板前不预设结论、不擅自改写权威定义（C9 / C11）。若拍板结论改变四件套任一 artifact，按 `CODEBUDDY.md §8` 同步回查其余三份、重算指纹并重走规格门。
- **备选方案（alternatives considered）**：① 沿用既有 60B 顶点布局与 `vs_main` 的 `view_proj` 变换、常驻组织只管 CPU 侧实例 / 节点 / 槽位——**推荐但待拍板**，依据 C9 / C10 与归档 `fix-tree-billboard-node-rotation` 的 D2 先例，代价是常驻矩阵只能 CPU 侧重算后回填顶点流；② 按 C6 `boneTexture` / `u_vertices[4]` / `u_cameraZ` 扩 shader uniform 与骨骼纹理——**被否**，D1 备选②同理由且引入第二套口径；③ 先定为「零改动」并写进四件套锁定——**被否**，与用户「列为待确认项、不预设结论」口径冲突、属拿沉默当授权。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：OCP / ISP——常驻组织以既有接缝为边界扩展、不改公开 API 与 `w3-core` 契约；`w3-core` 不反向依赖表现层、冻结输入边界（ADR 0004）不变；表现层不得反写模拟状态。
- **对跨平台确定性的影响**：顶点布局 / 着色器口径只影响画面呈现与 GPU 顶点解释，不进权威状态 / 哈希 / 快照；`cargo test -p w3-core --test determinism` 作**零改动回归基线**必须全绿，`git diff -- crates/w3-core/` 为空、`SNAPSHOT_VERSION` 不 bump、零版本号 bump，不构成 ADR 0002 跨平台确定性的新验证。

### D3 参考缺口处置：逐锚语义承接 + 回到用户拍板，不臆造

- **决定**：按 C11 逐条登记参考缺口并回到用户拍板：glTF 无 MDX 骨骼节点 / billboard 标志 / pivot 元数据（`Archnathid.gltf` / `DarkPortalTarget.gltf` 抽查 `skins=0`、extras 无 billboard/pivot 键，需 `w3-export` 全量核验）；godot `billboard_axis_lock_pending` 未实现；Warsmash 三分支 `atan2` 轴约定无第二互证；矩阵 T4 第四列缺 `viewer5/`（`UPSTREAM.md:109`）；固定提交落后 194 提交口径（与题述 193 差 1）与本地 HEAD 行号未复核；Warsmash 自身未完成处（`Camera.java:174-179` 抛异常、`WorldScene.java:62 || true` 关格级剔除、`Scene.java:290-292` 阴影循环被注释）不作事实来源。本期以 Warsmash 语义（C2–C6）为主、godot `billboard_orientation_approximation`「保留 pivot/scale、相机朝向替换源骨骼旋转」作方向性互证（C7），**显式登记为 `[待核]` / `[取舍]` 而非已核实经典事实**；`[待核]` 数值不得冻结进权威定义（`openspec/config.yaml` 的 `rules.design`）。
- **备选方案（alternatives considered）**：① 凭 `GenericObject.java:56-81` 标志位语义臆造本机 glTF 等价标志并写死映射——**被否**，C11 参考缺口、违反「不臆造 / 不拿沉默当授权」；② 改上游 asset-convert 导出管线补 MDX 骨骼 / pivot 元数据——**被否**，越出本 change 可写范围、属 `content-owner` / `asset-pipeline` 独立 change，产物是 MPQ 派生数据（ADR 0001）；③ 把 Warsmash 未完成处当已实现语义补齐——**被否**，C11 明确不作事实来源；④ 把 `CAMERA_TRIAL.md` 的 FOV 50° 试验值、`rts_camera.gd` 六档数值当已校准常量冻结——**被否**，C7 明示未完成实机校准、`[待核]` 不冻结进权威定义。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：显式失败不静默降级——缺标志 / pivot 时以可诊断的既有分类与几何可自证 pivot 承接并登记缺口；唯一状态所有者与 `w3-core` 不反向依赖上层不变；只读参考不复制代码（ADR 0001，`WarsmashModEngine` AGPLv3 仅借鉴语义，短代码片段对照边界见 C10 / `docs/porting/00-索引.md`「合规边界」）。
- **对跨平台确定性的影响**：分类常量与 `[待核]` 角公式、轴约定均为表现层只读派生，零权威状态、不进哈希 / 快照；只影响画面观感、不冻结进权威定义，不改变 golden hash，也不构成 ADR 0002 跨平台确定性的新验证。

### D4 验证策略：CPU 回归 + 反向验证（改坏验红）+ 离屏 A-B + 人工验收边界

- **决定**：新增 CPU 回归覆盖「常驻槽位跨帧复用与稳定顺序」「dirty 门控的相机与节点重算」「节点层局部旋转与世界矩阵语义」；按 `CODEBUDDY.md §5` 形态① / ② 构造两类退化——**退回每帧重建顶点流**、**相机变化后不更新节点朝向 / 矩阵**——缺陷态真经生产展开路径注入，证明判据必失败、正式态必通过，并以元断言防判据恒真、缺陷态 / 修复态命令输出留档。`cargo test -p w3-core --test determinism` 作零改动基线；`render_probe` 离屏 A-B 对照与截图留 gitignored 本机 `target/`、不入库；真窗口人工观感一律「待人工 / 不标通过」，CI MUST NOT 声称已验证 GPU 或真实画面。全量门禁含 `cargo fmt --all -- --check`、`cargo test --workspace`、`python tools/scripts/check_encoding.py`、`openspec validate rewrite-presentation-architecture --strict`、`python tools/scripts/verify_all.py --fingerprint rewrite-presentation-architecture`（如实记录、不回填门禁）。
- **备选方案（alternatives considered）**：① 只跑 `cargo test --workspace` 全绿即放行——**被否**，违反 `CODEBUDDY.md §5` 反向验证硬门禁；② 用离屏截图 / CPU 全绿替代真窗口验收——**被否**，与 `CODEBUDDY.md §9` / 人工清单边界冲突；③ 把新增回归塞进 `w3-core` 一并改哈希——**被否**，C12 零 `w3-core` 改动、零新增权威状态；④ 把规格门写成 `approved` / 回填指纹绕过 `pending` 报红——**被否**，C13 / 规格门由人拍板。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：显式失败不静默降级——反例必经真实判据路径、非旁路模拟；唯一状态所有者——回归只在表现层 crate 内注入缺陷态；中文提交信息 / rustfmt / 跨平台 Python 脚本基线照旧；ADR 0005 命令帧边界不受影响。
- **对跨平台确定性的影响**：涉及 `w3-core` 权威状态、帧序、命令排序、哈希或快照的改动为零，`cargo test -p w3-core --test determinism` 作**零改动回归基线**必须全绿；新增回归属表现层 CPU / 离屏判据，不进状态哈希与 `SNAPSHOT_VERSION` 定义的快照，不改变 golden hash，也不构成 ADR 0002 跨平台确定性的新验证。

### D5 确定性 / 资产 / 版本边界、单一 owner 与规格门

- **决定**：`client-owner` 独占 `crates/w3-render/` / `crates/w3-client/` 改动；`w3-core` / `w3-net` / `w3-relay` / `Cargo.lock` / CI / 工具脚本 / `.codebuddy/` 零改动，本轮 `spec-steward` 只写 `openspec/`，归档前 `port-doc-syncer` 按 `tasks.md` 契约回写 `docs/porting/**`（C14）。零新增权威状态故无需扩展状态哈希 / `SNAPSHOT_VERSION`（以 `crates/w3-core/src/snapshot.rs` 实测为准、本 change 零 bump，不写死存量陈旧数值）快照（若将来新增 MUST 同时进入二者并跑 `determinism`）；零资产入库、零 MPQ 派生 JSON / PNG / GLB / 音效，离屏 A-B 图与截图留本机 `target/`；`SNAPSHOT_VERSION` 不变、golden hash 不变、零版本号 bump（`config.yaml` 的「当前 12」与 `snapshot.rs:159` 实测 19 属存量口径差、非本轮引入、不据本 change 修订）。规格门 `status: pending`、不回填指纹、不 self-approve（C12 / C13）。
- **备选方案（alternatives considered）**：① 由 `content-owner` 顺带在 `w3-content::load_gltf` 补读标志位——**被否**，C11 / D3 越界且属另一 owner（「一个 change 一个 owner，不要同时改多个 owner 的文件」）；② 顺带改 `docs/references/UPSTREAM.md` 矩阵补 `viewer5/` 路径——**被否**，本 change 只写 `openspec/`，由 `docs-owner` 后续独立 change 收口；③ 写「## 省略说明」豁免规格门——**被否**，用户明确拍板走规格门（P2）；④ 在本 change 统一订正 `SNAPSHOT_VERSION` 存量口径差——**被否**，越界且改四件套会触发规格解锁，由后续独立 change 收口。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：唯一状态所有者与 `w3-core` 不反向依赖上层不变；ADR 0001 只读参考不复制代码、零资产；ADR 0005 呈现管线唯一接缝 / 命令帧边界不变；SRP——一次 change 只解决表现层常驻组织一处；`docs/porting/**` 属 L3 推导层、不覆盖权威层（C14）。
- **对跨平台确定性的影响**：纯表现层只读派生、零权威状态、不进哈希 / 快照 / `first_difference()`，`SNAPSHOT_VERSION` 与 golden hash 不变、零版本号 bump；`python tools/scripts/verify_all.py` 的 `spec_gate_check()` 因 `status: pending` 报红属预期 fail-closed 信号、不绕过；ADR 0002 复核记录的待验证项（macOS / ARM64 / 其它 rustc）不变。

## 参考项目对照

> 归属声明：本小节逐条引用本轮用户任务书提供的「已核实的考古与对照事实」（`reference-researcher` 只读对照口径 / 考古 subagent 报告、leader 转达），**不冒充本会话重新委派产出新报告**；锚缩写 `W/` = `WarsmashModEngine/core/src/com/etheller/warsmash/`，固定提交 `docs/references/UPSTREAM.md:14` = `f9e0aeed…`，本地 HEAD `1452b9f4` 领先 194 提交 `[待核]`、固定提交下行号未复核 `[待核]`；**所有 `W/` 锚基于本地 HEAD 实测、固定提交行号未复核 `[待核]`**，故涉及 `W/` 锚的结论一律标 `[待核]`（本地 HEAD 实测、固定提交行号未复核），不冒充已核。矩阵命中 **T5 主 / T3 交叉 / T4 语义**；`UPSTREAM.md:114` 明定 T3/T4/T5 MUST NOT 参考 `ConcordRTS`。

- **项目 `WarsmashModEngine`（AGPLv3，T4 语义 / `viewer5/` 考古，C2–C6 / C10）**
  - **路径**：`W/viewer5/Camera.java:19-56,93-110,113-230,232-286,288-295`；`W/viewer5/Scene.java:36-59,186-224,228-249,251-277,300-318`；`W/viewer5/ModelViewer.java:274-278,290-306,315-321`；`W/viewer5/WorldSceneInstanceProcessor.java:23`；`W/viewer5/ModelInstance.java:192-239`；`W/viewer5/GenericNode.java:9-32`；`W/viewer5/SkeletalNode.java:134-224`；`W/viewer5/handlers/mdx/MdxModel.java:36,44-72`；`W/viewer5/handlers/mdx/MdxComplexInstance.java:33-87,264-278,369-392,497-518`；`W/viewer5/handlers/mdx/GenericObject.java:56-81`；`W/core/src/com/hiveworkshop/rms/parsers/mdlx/MdlxGenericObject.java:18,31,42,71-99`；`W/viewer5/RenderBatch.java:7-39`；`W/viewer5/handlers/mdx/MdxShaders.java:7,14,59,635,652,687,784,791,890-894,901,913,1060`；`W/viewer5/handlers/mdx/GeometryEmitterFuncs.java:211-259`；`W/viewer5/handlers/w3x/camera/GameCameraManager.java:95-124,126-132`；`W/WarsmashGdxMapScreen.java:120-135`；`W/viewer5/handlers/w3x/War3MapViewer.java:1126-1200`。
  - **借鉴**：相机常驻 4 组矩阵 / 向量 / `planes[6]` / `dirty` 与 `update()` 仅 dirty 时 9 步；每帧 `applyAtRate*` 逼近与六档参数读取；场景常驻 `instances` / `currentXxx` 游标 / `batches` / `instanceDepthComparator` 与 `camera.update() → 游标归零 → innerUpdate → 倒序收缩 → 深度排序 → emitterObjectUpdater.update` 顺序、`update → startFrame → render`、`camera.planes` + `testSphere` 剔除；`MdxModel` 常驻 sequences/geosets/bones/pivotPoints/genericObjects/hierarchy/batches；`GenericNode` 常驻 pivot / local* / world* / inverseWorld* / parent / children / dirty；`SkeletalNode` 三分支 billboardedX/Y/Z 与 `dontInheritRotation`、`fromRotationTranslationScaleOrigin(...,pivot)` → `worldMatrix=parent.worldMatrix·localMatrix`；`MdxComplexInstance` 的 `wasReallyDirty` 强制逐帧重算；`RenderBatch.clear()` 只置 `count=0` 的槽位复用。以上**只借鉴设计语义链**（相机层预计算 → 节点层局部旋转 → 场景层常驻槽位），以 Rust 组合 / 所有权落地。
  - **明确不借鉴（含许可证理由）**：AGPLv3 与本项目 GPLv3 组合有条件，**只借鉴设计语义、不得复制任何代码**、不引入 Java / LibGDX 依赖（`UPSTREAM.md:53,109` / `ADR 0001:17,59,71`）；用户 2026-12-13 拍板允许的「短代码片段对照」只在 `docs/porting/**` 内、带 `路径:行号` 锚、≤15 行、仅对照用、不贴可编译完整实现、不进 `crates/`（C10 / `docs/porting/00-索引.md`「合规边界」/ ADR 0001 修订记录）。`MdxShaders` 的 `boneTexture` / `u_hasBones` / `u_vertices[4]` / `u_cameraZ` 与 `GeometryEmitterFuncs:211-259` 是粒子 / 发射器的 shader uniform / 骨骼纹理展开**另一套机制**，只作备选②语义边界、不引入（D1）；`GenericObject` flags 位掩码与 `xYQuad 0x100000` 在本机 glTF 无来源，不臆造映射（C11）；Warsmash 自身未完成处（`Camera.java:174-179` 抛异常、`WorldScene.java:62 || true` 关格级剔除、`Scene.java:290-292` 阴影循环被注释）**不作事实来源**。
  - **锚**：`docs/references/UPSTREAM.md:14`（固定提交）/ `:53` / `:109`（矩阵 T4）/ `:110`（T5）/ `:118-122`（触发时机）；`docs/decisions/0001-license.md:17,59,71`；上列全部 `W/` 路径（`[待核]`：本地 HEAD 实测、固定提交行号未复核）；`decision-memo.md` C2–C6 / C10 / C11。

- **项目 `godot_warcraft3`（MIT，T3/T5 主，C7）**
  - **路径**：`godot_warcraft3/tools/godot/import_billboard_pose.gd:3,11-22`；`godot_warcraft3/tools/godot/import_effect_compiler.gd:8-28`；`godot_warcraft3/docs/design/asset-convert/MDX_SKINNING_GODOT.md:1,9-19`；`godot_warcraft3/docs/design/asset-convert/ATTACHMENTS_BAKE.md:1,10-19`；`godot_warcraft3/docs/design/game/CAMERA_TRIAL.md:3,7`；`godot_warcraft3/apps/game/client/camera/rts_camera.gd:5,10-11,34`。
  - **借鉴**：逐帧 `camera_basis=skeleton.global_basis.inverse()*camera.global_basis`、`facing`、`entry.pivot`、`set_bone_global_pose` 且保留 scale，与 Warsmash 相机逆旋转 → 节点局部旋转语义方向性互证；`import_effect_compiler.gd:28` `billboard_orientation_approximation`「保留 pivot/scale、相机朝向替换源骨骼旋转」作可自证近似口径；`rts_camera.gd` 六档结构作相机参数分层参照；`MDX_SKINNING_GODOT.md` / `ATTACHMENTS_BAKE.md` 作 MDX 骨骼 / 挂点语义交叉参考。
  - **明确不借鉴（含许可证理由）**：MIT 与 GPLv3 **单向兼容**（`ADR 0001:49`），但本项目按 `UPSTREAM.md:108` / `:110` 与 ADR 0001 只读参考、不复制 GDScript / Godot 宿主实现（ADR 0003 否决 Godot 宿主），资产与派生 JSON / PNG 一律不入库；`import_effect_compiler.gd:13` `billboard_axis_lock_pending` 只发 warning、**未实现**，不作已实现事实；`CAMERA_TRIAL.md:3,7` 的 FOV 50° 是试验值、未完成实机校准，不作已验证事实或权威定义（`[待核]` 不冻结进权威定义）。
  - **锚**：`docs/references/UPSTREAM.md:108`（矩阵 T3）/ `:110`（T5）/ `:114`（T3/T4/T5 边界）；`docs/decisions/0001-license.md:49`；上列全部 godot 路径；`decision-memo.md` C7 / C11。

- **项目 `ConcordRTS`（GPL-3.0-only，T7）—— 明确不借鉴**：`UPSTREAM.md:114` 明定 T3/T4/T5 MUST NOT 参考；其 RA2/YR 专属格式（SHP / VXL / TMP / MIX / INI）、规则 / 数值 / 玩法绝不作 WC3 事实来源（WC3 业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威，本 change 非玩法、不引编号）；`README.md` 自述验收不作已验证事实、不得据其声称跨平台确定性已达成（ADR 0002 待验证项）；只读、不复制代码、不引入依赖、不作子模块。锚 `docs/references/UPSTREAM.md:112`（T7）/ `:114`（交叉参考注记）/ `openspec/config.yaml` 的 `rules.design`。

- **项目 `vera20k`（GPLv3 + Section 7）/ `rts_kernel_cs`（MIT）—— 本主题无命中、明确不借鉴**：分别为 T1/T6 与 T2 主参考，本 change 属 T3/T4/T5 表现层组织；`rts_kernel_cs` 的 `double` 路线与「不承诺跨平台确定性」不采用（ADR 0002），`vera20k` 的 lockstep / 状态哈希语义不进本 change 的 `w3-core` 契约。锚 `docs/references/UPSTREAM.md:106`（T1）/ `:107`（T2）/ `:112`（T7）/ `:114`。

**参考缺口登记（一律 `[待核]` / 回到人拍板，不臆造）**：① 本机 glTF 无 MDX 骨骼节点 / billboard 标志 / pivot 元数据（`Archnathid.gltf` / `DarkPortalTarget.gltf` 抽查 `skins=0`、extras 无 billboard/pivot 键，需 `w3-export` 全量核验）；② godot `billboard_axis_lock_pending` 未实现；③ Warsmash 三分支 `atan2` 轴约定无第二互证；④ 矩阵 T4 第四列缺 `viewer5/`（`UPSTREAM.md:109`，本 change 只写 `openspec/`、不虚构矩阵条目，由 `docs-owner` 后续收口）；⑤ 固定提交落后 194 提交口径（与题述 193 差 1）与 `W/` 锚行号未复核；⑥ Warsmash 自身未完成处不作事实来源；⑦ `SceneVertex` / `scene.wgsl` / 顶点布局「是否零改动」列「## Open Questions」待确认项。按 `UPSTREAM.md:122`「参考项目也没有答案」与 `openspec/config.yaml` 的 `rules.design`，以上一律**回到用户拍板、不臆造**，不静默写成已核实经典事实、不冻结进权威定义（锚 `docs/references/UPSTREAM.md:122` / `decision-memo.md` C11 / D3）。

## Risks / Trade-offs

- **[Risk] 臆造本机 glTF 的 MDX 标志位 / pivot 来源，或把 `billboard_orientation_approximation` 近似冒充已核实经典事实** → Mitigation：C11 / D3 /「## 参考项目对照」缺口登记，回到用户拍板、`[待核]` 不冻结进权威定义。
- **[Risk] 未经拍板改 `SceneVertex` / `scene.wgsl` / `VertexBufferLayout` 引入第二套顶点布局或投影口径** → Mitigation：D2 列为「## Open Questions」待确认项，`ScreenProjection` / `Camera::matrix` 同源，specs 的「顶点布局与着色器口径不预设结论」Scenario 复核框选与拾取；结论改变四件套即按 `CODEBUDDY.md §8` 解锁重走规格门。
- **[Risk] 常驻状态被误塞进 `w3-core` / 状态哈希 / 快照，或由墙钟 / `HashMap` 迭代顺序 / 表现层随机源推导** → Mitigation：C12 / D5 / specs「常驻组织的表现层只读与确定性边界」，`cargo test -p w3-core --test determinism` 零改动基线 + `git diff -- crates/w3-core/` 为空。
- **[Risk] 复制 `WarsmashModEngine` AGPLv3 代码、引入 Java / LibGDX，或把短代码片段对照扩成可编译实现** → Mitigation：C10 / D1 /「## 参考项目对照」不借鉴项、`docs/porting/00-索引.md`「合规边界」、ADR 0001 修订记录。
- **[Risk] 规格门 `status: pending` 令 `spec_gate_check()` 报红** → Mitigation：C13——这是走规格门的正确 fail-closed 信号，不绕过、不改门禁、不回填指纹、不 self-approve；指纹由 `python tools/scripts/verify_all.py --fingerprint rewrite-presentation-architecture` 如实记录供人拍板后回填。
- **[Risk] 离屏截图 / CPU 全绿被当作真窗口验收已通过** → Mitigation：D4，一律「待人工 / 不标通过」，CI MUST NOT 声称已验证 GPU 或真实画面。
- **[Risk] 移植知识库回写被误认为已完成 / 推导层结论覆盖权威层** → Mitigation：`decision-memo.md`「## 移植文档同步」如实登记「尚未同步 + 依据」、`tasks.md` 组 4 声明 `rules.tasks` 契约并由 `port-doc-syncer` 归档前按 token 完成、`python tools/scripts/check_porting_docs.py` 复跑（C14）。
- **[Risk] 跨平台确定性被据本 change 声称达成或新验证** → Mitigation：D1 / D2 / D4 / D5 明确零 `w3-core` 改动、零权威状态、golden hash 不变；ADR 0002 复核记录的待验证项不变。
- **[Trade-off] 只借鉴 Warsmash 常驻 / dirty 语义、不引入其 Java 实现与 shader uniform 骨骼纹理** → 换取「不复制 AGPLv3 代码、不改唯一呈现接缝」；代价是帧内重算仍以 CPU 侧为主、`boneTexture` 类 GPU 展开不在本 change 范围，逐项登记为取舍与备选②边界，不冒充已解决。
- **[Trade-off] `SceneVertex` / 着色器 / 顶点布局口径待拍板** → 换取「不拿沉默当授权、四件套不预设结论」；代价是方案定稿前实现不得改写权威定义，若拍板改结论须同步回查四件套并重走规格门。

## Migration Plan

1. 规格门：由 `critic` 按清单第 7 / 10 / 12 项审四件套一致性、参考对照与决策纪要，出报告后**由人拍板**；`status: pending` 期不得开工、不回填指纹（C13 / P2）。
2. `/opsx:apply` 由单一 owner `client-owner` 在 `crates/w3-render/` / `crates/w3-client/` 落地常驻实例与节点层（D1 / D2），按 `tasks.md` 组 1–3 顺序推进；每完成一项勾对应复选框。
3. 一次考古对照（仅 `warsmash-archaeologist` 只读报告；本 change 不动帧同步层、`vera20k` 本主题无命中、不虚构 `vera20k-archaeologist` 本轮考古或回写 token，其 T1/T6 主参考事实描述保留在「## 参考项目对照」）→ 移植文档同步（`port-doc-syncer` 按 `tasks.md` 组 4 契约回写 `docs/porting/**`，上游 token 仅 `warsmash`，`check_porting_docs.py` 复跑）→ `critic` 代码门（全清单）→ 本地中文提交 → **人工 push** → CI 双平台 `python tools/scripts/verify_all.py` → 真窗口人工清单逐项由人工观察 → `/opsx:archive`（人工）。
4. 回滚策略：常驻组织全在表现层、不改公开权威 API 与 `w3-core`，可整批回退 `w3-render` / `w3-client` 改动而不影响状态哈希 / 快照 / 存档兼容性；`docs/porting/**` 属只增不覆盖的推导层，回退实现不删除既有篇目（C14 / `docs/porting/00-索引.md`「写作约定」）。
5. 任何四件套 artifact 改动按 `CODEBUDDY.md §8` 同步回查其余三份并一起更新、重算指纹并重走规格门（重新出 `critic` 报告、由人拍板），不得由实现方自行放行。

## Open Questions

- **`SceneVertex`（60B）/ `scene.wgsl` 的 `Globals` / `VertexInput` / `vs_main` / `VertexBufferLayout` 是否零改动**：**待确认项、回到人拍板、不预设结论**（用户任务书 + `decision-memo.md` C11 / D2）。推荐「沿用既有 60B 布局与 `view_proj` 变换、常驻组织只管 CPU 侧实例 / 节点 / 槽位」；依据 C9 / C10 与归档 `fix-tree-billboard-node-rotation` 的 D2 先例；代价是常驻矩阵只能 CPU 侧重算后回填顶点流、拿不到 `boneTexture` 类 GPU 展开；备选为按 C6 扩 shader uniform（被否于 D1 备选②）或先锁定「零改动」（被否于 D2 备选③）。结论若改变四件套任一 artifact，MUST 按 `CODEBUDDY.md §8` 同步回查其余三份、重算指纹并重走规格门。
- **glTF 标志位 / pivot 元数据来源**：C11 参考缺口，需 `w3-export` 全量核验；是否另起资产管线 change 由用户拍板，本期不臆造。
- **Warsmash 三分支 `atan2` 轴约定 / 固定提交 194 提交口径 / `W/` 锚行号**：`[待核]`，无第二互证，方向性互证以 godot `facing` 为准，不冻结进权威定义。
- **真窗口人工观感验收、离屏 A-B 图可核验性、CI 双平台裁决**：待人工，清单一律「待人工 / 不标通过」，本机全绿不冒充 CI 通过。
