# 3d-rendering Specification

## Purpose
本规范定义从只读模拟视图渲染 3D 地形与单位的表现层契约，保证呈现层不反写权威状态、不影响模拟确定性，且导出资产不入库。

> 相关 ADR：ADR 0001（资产与法律）、ADR 0002（确定性契约）、ADR 0004（冻结坐标与定点单位）。

## Requirements

### Requirement: Render from read-only simulation view

渲染 SHALL 只读取只读 `WorldView` / 只读 `Snapshot`（含按 Q2 新增的族特色机制顶层字段）与表现层只读派生结果构建顶点与动态实例（`Scene::build_vertices` 纯函数、稳定顺序、无随机源），MUST NOT 反写 `RtsMatch`、进 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION`（按 Q3 bump 8）定义的快照（ADR 0002 §5 / R13.6）。本 change P9 把 **4 族**（Q1' 已拍板双族全量）模型键 / 几何呈现按表接入：人 `1xx` / 兽 `2xx` / 不死 `3xx` / 暗夜 `4xx` / 中立 `9xx` 共 5 段与 `SEGMENT_MODEL_KEYS` / `ENTITY_MODEL_FILES` 逻辑路径字符串合成键表同构、按 Q5' 推荐；**仅逻辑路径键表、非资产内容、零 MPQ 派生数据 / 真实导出 JSON / PNG / GLB 入库**（R2 / R4 / ADR 0001 / ADR 0004）。Q4 已拍板全量机制本期纳入，其呈现 MUST 仍只读（4 族 / Q4 口径并入本 Requirement 与既有 Scenario，MUST NOT 新增第 9 份 MODIFIED delta、2 ADDED + 8 MODIFIED = 10 份）。**P8.5e 迷雾遮罩 / 可见性过滤保持表现层只读呈现、fog 可见性 MUST NOT 进权威状态（R10.5 / §0.3 T3 / Q2' 已拍板、不抹平 vera20k fog 进哈希 D1 对照差异）**；1.0 字面「一并做完」与本期双族全量的张力按 Q4' 已拍板七处显式如实登记、不静默窄化、不冒充已解决。

> 身份键说明（随归档并入主 spec）：历史 `### Requirement:` / `#### Scenario:` 标题作 OpenSpec 归档合并身份键、字面保留不代表本 change 的行为断言；行为口径一律以各 Scenario 的 THEN 与本 requirement 新正文为准（参照主 `openspec/specs/gameplay-systems/spec.md:10` 与本 change `design.md` Context 末「MODIFIED delta 的身份键说明」）。

#### Scenario: 模型加载失败

- **WHEN** 不死 `3xx` / 暗夜 `4xx` 段模型键未命中库 / 本机无导出资产 / glTF 加载失败
- **THEN** MUST 以英文结构化 `key=value` 日志明确报告并降级为不绘制该元素（或既有四面体占位）、MUST NOT 静默降级或反写权威状态；CI 无本机资产不冒充验证真实网格、按 Q3 bump 8 的快照契约下逐帧 `compute_state_hash()` / `capture_snapshot()` 字节不变（ADR 0001 / ADR 0004 / ADR 0002 §5 / Q1' / Q3 / C9 / C12 / Q5'）

#### Scenario: 重绘与逻辑帧解耦

- **WHEN** 高刷新率 / 卡顿追帧下连续重绘含 4 族实体、Q4 全量机制呈现与迷雾遮罩的画面
- **THEN** 渲染帧率与 30 Hz 整数逻辑帧解耦、动态实例按只读视图稳定顺序展开、4 族段键派生无墙钟 / `HashMap` 迭代顺序 / `f64` / 表现层独立随机源，不改变模拟推进或逐帧哈希（ADR 0002 §2-3 / §5 / R12.4 / Q1' / Q2 / Q4 / Q5'）

#### Scenario: 插值不进权威状态

- **WHEN** 以表现层插值 alpha 呈现 4 族单位 / 建筑动画、Q4 全量机制效果并叠加迷雾遮罩
- **THEN** 插值 / 动画 / 4 族模型键 / 雾遮罩全是表现层只读派生、不进权威状态 / 状态哈希 / 由 `SNAPSHOT_VERSION`（8）定义的快照 / `first_difference()`，逐帧 `compute_state_hash()` 与捕获的快照字节和 v8 新基线一致；Q2 族特色机制权威状态只在 `w3-core` 结算、fog 可见性 MUST NOT 进权威状态（R10.5 / R13.6 / ADR 0002 §5-8 / Q1' / Q2 / Q2' / Q3 / Q4 / Q5'）

### Requirement: Skeletal animation and team color

系统 SHALL 渲染 glTF/MDX 骨骼动画与动画序列，并应用队伍色材质层；视觉插值 MUST NOT 写回位置或朝向。

#### Scenario: 动画与逻辑分离

- **WHEN** 表现层在两帧之间插值单位位置
- **THEN** `compute_state_hash()` 与未插值实例相同

### Requirement: Terrain and heightfield presentation

系统 SHALL 用 `TerrainHeightfield` 的顶点高度与地表索引渲染 3D 地形；悬崖层与水体 MUST 按导出数据呈现。

#### Scenario: 地形只读

- **WHEN** 渲染层加载高度场
- **THEN** 不修改导出的 JSON 或模拟的权威地形状态

### Requirement: Interactive camera control

系统 SHALL 扩展现有 `Camera`（当前仅 `aspect`）以支持平移、缩放与旋转，并由输入层按表现层参数驱动；相机位姿 SHALL 是 `f32` / `f64` 表现层状态，MUST NOT 反写 `RtsMatch`、进入状态哈希或由 `SNAPSHOT_VERSION`（当前 3）定义的快照（ADR 0002 §1、§5）。窗口 `Resized` SHALL 只更新 `aspect` 与交换链，MUST NOT 触发 `step()`。

#### Scenario: 相机操作不改确定性

- **WHEN** 玩家连续平移 / 缩放 / 旋转相机并推进若干逻辑帧
- **THEN** 逐帧 `compute_state_hash()` 与未操作相机的实例一致

#### Scenario: 窗口尺寸变化

- **WHEN** `WindowEvent::Resized` 到达
- **THEN** 仅更新 `aspect` 与交换链尺寸，帧号与状态哈希不变

### Requirement: 静态模型逐帧节点 billboard 呈现

静态树 / 装饰物 SHALL 按相机逆旋转导出的世界空间相机射线逐帧重算节点局部旋转，并以「pivot + 局部偏移」顶点组在既有每帧只读派生接缝内展开；相机位姿变化后朝向 MUST 同步更新，MUST NOT 使用装配期一次性整树后仰、MUST NOT 由墙钟 / 刷新率 / 权威状态推导。`SceneVertex` 布局、`scene.wgsl` 与 `VertexBufferLayout` SHALL 保持零改动、不出现第二套投影口径（ADR 0002 §1 / §5 / ADR 0005）。

#### Scenario: 相机变化后逐帧重算朝向

- **WHEN** 平移 / 缩放 / 旋转相机后连续重绘含静态树 / 装饰物的画面
- **THEN** 顶点组围绕 pivot 按当前相机射线重算局部旋转、相机变化前后朝向不同且按只读视图稳定顺序展开，无墙钟 / `HashMap` 迭代顺序 / 表现层独立随机源；CPU 断言直接复算相机射线与局部旋转夹角、缺逐帧更新即失败

#### Scenario: 相机射线与逆旋转语义

- **WHEN** 以 Warsmash `billboardedVectors[6]` 语义构造相机逆旋转射线并对同一顶点组展开
- **THEN** 局部旋转由该射线与节点父级逆旋转复合求出、落在节点局部旋转而非整棵树变换或投影矩阵 / 视口；法线随局部旋转同步；`ScreenProjection` / `Camera::matrix` 仍同源、框选与拾取不出现第二套投影口径

#### Scenario: 装配期后仰退场与相机矩阵不变

- **WHEN** 复核 `ModelClass::Tree` 的装配链路与相机常量
- **THEN** `face_opening_camera` 的一次性整树后仰不再作用于静态顶点、`TREE_BILLBOARD_TILT_DEGREES` 退场；俯角 56° / FOV 35° / 眼距约 26.7 世界单位 / 水平方位 -90° / 内容区 aspect 2.505 一律不变，`fix-classic-viewport-aspect` 四件套不改

### Requirement: 逐帧 billboard 的表现层只读与确定性边界

逐帧 billboard 展开 SHALL 只从只读视图与表现层只读派生（相机位姿、几何 pivot）构造，MUST NOT 反写 `RtsMatch` / 权威状态、MUST NOT 进 FNV-1a 状态哈希 / `first_difference()` / 由 `SNAPSHOT_VERSION`（当前 12）定义的快照。本 change **零新增权威状态，故无需扩展状态哈希与快照字段集合**；若将来新增权威状态 MUST 同时进入二者并跑 `cargo test -p w3-core --test determinism`（ADR 0002 §5 / ADR 0004 / ADR 0005）。

#### Scenario: 相机操作不改确定性

- **WHEN** 玩家在改造后的相机上连续平移 / 缩放 / 旋转并推进若干整数逻辑帧
- **THEN** 逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节和未操作相机的实例一致，`cargo test -p w3-core --test determinism` 全绿、`git diff -- crates/w3-core/` 为空、`SNAPSHOT_VERSION` 仍 12、golden hash 不变、零版本号 bump

#### Scenario: 单一 owner 与真实资产零入库边界

- **WHEN** 核对本 change 的改动文件清单与 `git status --short`
- **THEN** 仅 `crates/w3-client/` / `crates/w3-render/` 表现层文件（`client-owner` 单一 owner）；`w3-core` / `w3-net` / `w3-relay` / `Cargo.lock` / CI / 工具脚本零改动；仓库无任何 MPQ 派生数据 / 真实导出 JSON / glTF / PNG / 音效入库，离屏 A-B 图与用户截图一律留 gitignored 本机 `target/`（ADR 0001）

### Requirement: 逐帧 billboard 反向验证与人工验收边界

新增 / 修改的逐帧 billboard 回归 MUST 证明缺陷态失败、修复态通过（`CODEBUDDY.md §5`）：以测试内反例元断言或 A-B 对照覆盖「退回装配期整树后仰」与「相机变化后 billboard 不更新」两类退化，缺陷态须真经生产展开路径注入；仅「全绿」不算完成。真窗口人工观感一律「待人工 / 不标通过」，CI MUST NOT 声称已验证 GPU 窗口或真实画面。

#### Scenario: 改坏验红

- **WHEN** 在测试内把逐帧展开退化为装配期整树后仰，或令相机变化后不更新节点局部旋转
- **THEN** 「相机变化后逐帧重算朝向」判据在两类缺陷态均失败、正式态通过，元断言证明判据非恒真；缺陷态 / 修复态命令输出留档，无法构造缺陷态时登记理由与替代证据

#### Scenario: 全量门禁与离屏 A-B

- **WHEN** 收尾执行 `cargo fmt --all -- --check`、`cargo test --workspace`、`cargo test -p w3-core --test determinism`、`python tools/scripts/check_encoding.py`、`python tools/scripts/verify_all.py` 与 `render_probe` 离屏 A-B 对照
- **THEN** 门禁全绿、四件套指纹不漂移（`status: pending` 期 `spec_gate_check()` 报红属预期 fail-closed、不绕过），离屏对照显示相机变化后树冠朝向随视角更新；离屏图不入库、不冒充真窗口观感验收

#### Scenario: 真窗口人工清单待人工

- **WHEN** 复核真窗口人工观感清单
- **THEN** 逐项保持 `- [ ]` 与「待人工 / 不标通过」，不以 CPU 回归、离屏 A-B 截图或 CI 全绿覆盖人工验收，已知限制 / 无证据项如实标注未执行、不冒充通过
