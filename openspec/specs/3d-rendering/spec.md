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

静态树和装饰物 SHALL 以相机逆旋转定义的世界空间射线、父级逆旋转与局部 pivot 每帧派生节点朝向，不用装配期整树后仰。投影及输入保持同源；SceneVertex、Globals、VertexInput、VertexBufferLayout 的二进制接口保持原样，scene.wgsl 允许更新光照等世界空间向量，使其与 Z-up 一致（ADR 0002 §5 / ADR 0005）。

#### Scenario: 相机变化后逐帧重算朝向

- **WHEN** 平移、缩放、旋转相机后重绘，或以静止相机连续重绘
- **THEN** 轴向相关的局部旋转随相机射线更新，节点绕自身枢轴展开并按只读视图稳定排序，不依赖墙钟；停用逐帧更新的路径在 CPU 判据中失败。

#### Scenario: 相机射线与逆旋转语义

- **WHEN** 用 Z-up 相机逆旋转射线和独立不对称 geometry 验证展开
- **THEN** 射线与父级逆旋转在节点局部复合，位置及法线遵循同一 Z-up 规则；照明世界向量与 +Z 高度一致，不改变渲染/逆投影的共享矩阵或顶点 ABI。

#### Scenario: 装配期后仰退场与相机矩阵不变

- **WHEN** 核对树装配与默认相机语义
- **THEN** 不启用装配期整树后仰；视图矩阵按 Z-up 重建而非保持旧矩阵字节，已证相机俯角、FOV、水平方位、眼距和内容区语义保持，不通过参数补偿掩盖轴错误。旧场景标题仅作身份键。

### Requirement: 逐帧 billboard 的表现层只读与确定性边界

节点、枢轴和相机均为只读表现派生，MUST NOT 反写权威状态或进入 FNV-1a 哈希、快照与 first_difference；本 change 不引入权威字段，也不调整模拟帧合同（ADR 0002 §5 / ADR 0004 / ADR 0005）。

#### Scenario: 相机操作不改确定性

- **WHEN** 相同命令和内容输入下，在一端连续平移、缩放、旋转相机，另一端不操作
- **THEN** 帧 0 批、逐帧哈希和快照字节同基准相等，零版本调整；B 批不同开局的结果另按 LAN 规格验证。

#### Scenario: 单一 owner 与真实资产零入库边界

- **WHEN** 复核 A 的源文件及资产清单
- **THEN** 呈现和资产适配限客户端、渲染、内容与离线导出边界；核心权威状态不动，真实导出资产、离屏和真窗口截图只留本机，代码门逐项核对范围。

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

### Requirement: 场景与模型统一使用右手 Z-up

真实地图与渲染夹具 SHALL 共用右手世界坐标 [地图 X, 地图 Y, 高度]，地形、水面、静态摆放、动态实体、法线、billboard、剔除及拾取均使用同一几何。实例朝向 SHALL 直接绕 +Z，零角指向 +X，正四分之一圈指向 +Y；MUST NOT 用负 yaw、交换水平轴、镜像或固定角抵消坐标错误。原生 MDX 的本地顶点、法线和枢轴不换轴；旧标准 glTF 如需兼容，只在资产入口逆转其已知导出基底一次（ADR 0001 / ADR 0002 / ADR 0004）。

#### Scenario: 原生模型与已导出模型产生等价实例

- **WHEN** 用手写非对称顶点、法线和非零节点枢轴，分别取新项目导出、旧项目文件、显式声明的旧 Godot 静态子集，并经普通及季节路径装配静态与动态实例
- **THEN** 新导出原始 accessor/节点值与 MDX 一致，外部 glTF 场景由单个根旋转获得 Y-up；手写的已知同轴等价几何及正确枢轴经三条路径展开等价。新导出按 MDX 对象 ID 验证稀疏/乱序 PIVT，真实零坐标与无源枢轴可区分；旧输入只还原可证的几何和文件内记录，不能声称恢复错写、假零或缺失的旧枢轴；旧 Godot 零缩放隐藏的网格不参与绘制。季节只改贴图，纹理/材质和游戏模型尺度不变；交换轴、漏转换、重复转换或加 yaw 补偿各有验红。

#### Scenario: 资产来源分歧不可静默选轴

- **WHEN** 游戏装配读取带已知原生标记的项目文件、无标记但 generator 明确为 w3-export 的旧项目文件、未声明来源的文件、未知/冲突标记，或缺少声明所规定根变换的新文件
- **THEN** 前两者经各自入口得到 Z-up 模型；未知、冲突或契约不符返回可区分的英文错误，不凭通用 generator、路径名、尺寸或轴分布猜测。缺少源枢轴时不合成假枢轴；不扩大旧格式的动画或骨架支持。

#### Scenario: 场景几何在同一高度与朝向口径呈现

- **WHEN** 使用含不同 X/Y 分布与非平坦高度的地形，渲染水面、静态标记、模型、运行时单位和相机驱动的 billboard，再旋转视角
- **THEN** 地面采样、模型贴地、顶点绕序/法线、逆视图射线、剔除与鼠标命中在同一空间；相机变化只重算表现层派生，不触发模拟步进或改变权威快照和哈希。

### Requirement: 朝向单源与 Z-up→Y-up 符号裁决

旧标题仅为 OpenSpec 合并身份键。静态摆放与动态实体 SHALL 使用同一右手 Z-up 实例旋转，直接绕 +Z 解释输入角；不需要任何 Z-up→Y-up 的运行时单位 yaw 符号裁决。原地图摆放角、帧 0 Spawn 或现有只读视图角值各从其已生效的来源提供，表现层 MUST NOT 改动单位权威朝向、哈希或快照（ADR 0001 / ADR 0002 / ADR 0004 / ADR 0005）。

#### Scenario: 静态摆放与动态实体朝向同源

- **WHEN** 两类实例经生产路径消费同一角与不对称模型，并旋转相机
- **THEN** 局部 +X 的世界方向与独立绕 +Z 计算一致，两类实例相等；相机只改观看角，不改模型世界朝向。对应验收见 A 的朝向回归和真窗口自测。

#### Scenario: 朝向判据改坏验红

- **WHEN** 恢复旧反手场景或为任一路实例引入相反符号或固定补偿
- **THEN** 生产路径的方向断言在缺陷态失败，正式态通过；逐帧权威哈希/快照与基准一致，真窗口待用户独立验收。

### Requirement: 动态实体保留 Additive 材质

动态实体的源 Additive 网格 SHALL 与原网格、贴图和拾取同源；在普通场景之后以源 alpha 加到目标颜色，保留深度测试但不得写深度。实现 MUST NOT 改二进制顶点、uniform 或模拟接口，也不扩大静态特效过滤范围（ADR 0001 / ADR 0002）。

#### Scenario: 加法区保留底色和正确遮挡

- **WHEN** 动态实体带半透明 Additive 网格，与普通场景和另一加法层投影交叠
- **THEN** 正常深度遮挡仍生效，前后两层可加色且不遮掉对方；零 alpha 保留底色。只含 Additive 的真实小精灵网格可绘制和拾取，静态和其他混合模式不因此放开。

#### Scenario: 加法发光层不放大命中判定

- **WHEN** 五个只含 Additive 的真实小精灵网格以同一顶点流投影出被发光四边形撑大且互相重叠的实体屏幕包围盒，分别单击其一与拖一个只覆盖五只的框
- **THEN** HUD 标记与选中框仍用该包围盒同一真值源，但输入层命中判定改用实体选择中心近似：单击只选中心最近的一只、拖框只收选择中心落框者，加法发光层 MUST NOT 借撑大的包围盒放大命中判定或误收生命之树；不改 SceneVertex / Globals / VertexInput / VertexBufferLayout ABI、加法混合 GPU 路径或顶点流本身（ADR 0001 / ADR 0002；R1.4 / R13.6）。

### Requirement: 常驻实例与节点层的场景组织

表现层 SHALL 以常驻实例、节点、批次槽位与游标组织静态模型几何 / 呈现 / 场景，按只读视图稳定顺序复用槽位，MUST NOT 以每帧重建整份顶点流作为唯一展开方式（ADR 0002 §5 / ADR 0005）。相机 / 节点常驻矩阵、逆旋转向量与 dirty 门控 MUST 由 setter 置 dirty、仅 dirty 时重算并清 dirty。

#### Scenario: 常驻槽位跨帧复用与稳定顺序

- **WHEN** 连续重绘含 4 族实体、静态树 / 装饰物与迷雾遮罩的画面
- **THEN** 实例 / 节点 / 批次以常驻游标复用既有槽位、`clear()` 只置 `count=0` 后按稳定顺序回填，不产生每帧全量顶点流重建；无墙钟 / `HashMap` 迭代顺序 / 表现层独立随机源；CPU 回归以容量 / 分配计数与稳定顺序断言守住，`cargo test -p w3-render` 相关用例全绿

#### Scenario: dirty 门控的相机与节点重算

- **WHEN** 相机 setter 置 dirty 后推进一帧，随后相机与只读视图不变连续重绘若干帧
- **THEN** 仅 dirty 帧重算 4 组矩阵、`inverseRotation` 共轭与 7 组 `billboardedVectors` 并清 dirty，静止帧复用缓存；`anyBillboarding` 类条件 MUST 强制逐帧重算节点朝向；CPU 回归断言重算次数与相机变化前后射线夹角，`cargo test -p w3-client` 相关用例全绿

#### Scenario: 节点层局部旋转与世界矩阵语义

- **WHEN** 相机位姿变化使 billboard 节点 dirty 并触发 `recalculateTransformation`
- **THEN** 局部旋转由相机逆旋转射线与父级逆旋转复合求出、落在节点局部旋转而非整棵树变换或投影矩阵，`worldMatrix = parent.worldMatrix · localMatrix` 且保留 pivot / scale、法线同步；`ScreenProjection` / `Camera::matrix` 仍同源、框选与拾取不出现第二套投影口径

### Requirement: 常驻组织的表现层只读与确定性边界

常驻实例 / 节点 / 批次 / 矩阵 / 相机位姿 SHALL 只从只读 `WorldView`、只读 `Snapshot` 与表现层只读派生构造，MUST NOT 反写 `RtsMatch`，MUST NOT 进 FNV-1a 状态哈希 / `first_difference()` / 由 `SNAPSHOT_VERSION`（以 `crates/w3-core/src/snapshot.rs` 实测为准、本 change 零 bump，避免写死存量陈旧数值）定义的快照。本 change **零新增权威状态，故无需扩展状态哈希与快照字段集合**；若将来新增权威状态 MUST 同时进入二者并跑 `cargo test -p w3-core --test determinism`（ADR 0002 §5）。

#### Scenario: 相机操作与常驻状态不改确定性

- **WHEN** 在改造后的相机上连续平移 / 缩放 / 旋转并推进若干整数逻辑帧
- **THEN** 逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节和未操作相机的实例一致，`cargo test -p w3-core --test determinism` 全绿、`git diff -- crates/w3-core/` 为空、`SNAPSHOT_VERSION` 以 `snapshot.rs` 实测为准、本 change 零 bump（不写死 12 也不写死 19）、golden hash 不变、零版本号 bump

#### Scenario: 单一 owner 与真实资产零入库边界

- **WHEN** 核对本 change 的改动文件清单与 `git status --short`
- **THEN** 仅 `crates/w3-render/` / `crates/w3-client/` 表现层文件（`client-owner` 单一 owner）；`w3-core` / `w3-net` / `w3-relay` / `Cargo.lock` / CI / 工具脚本 / `docs/` / `.codebuddy/` 零改动，仅归档前 `port-doc-syncer` 按 `tasks.md` 契约回写 `docs/porting/**`；仓库无任何 MPQ 派生数据 / 真实导出 JSON / glTF / PNG / 音效入库，离屏 A-B 图与截图留 gitignored 本机 `target/`（ADR 0001）

#### Scenario: 顶点布局与着色器口径不预设结论

- **WHEN** 复核 `SceneVertex`（60B）、`scene.wgsl` 的 `Globals` / `VertexInput` 与 `VertexBufferLayout`
- **THEN** 呈现与拾取仍共用同源投影、至多一套顶点布局口径；三者「是否零改动」以 `design.md`「## Open Questions」的人拍板结论为准，本 change 不预设零改动也不擅自改写权威定义，结论改变四件套时按 `CODEBUDDY.md §8` 同步回查其余三份并重走规格门

### Requirement: 常驻组织反向验证、离屏 A-B 与人工验收边界

新增 / 修改的常驻组织回归 MUST 证明缺陷态失败、修复态通过（`CODEBUDDY.md §5`）：以测试内反例元断言或 A-B 对照覆盖「退回每帧重建顶点流」与「相机变化后不更新」两类退化，缺陷态须真经生产展开路径注入；仅「全绿」不算完成。真窗口人工观感一律「待人工 / 不标通过」，CI MUST NOT 声称已验证 GPU 窗口或真实画面。

#### Scenario: 改坏验红

- **WHEN** 在测试内把常驻组织退化为每帧重建顶点流，或令相机变化后不更新节点朝向 / 矩阵
- **THEN** 「常驻槽位跨帧复用」与「dirty 门控的相机与节点重算」判据在两类缺陷态均失败、正式态通过，元断言证明判据非恒真；缺陷态 / 修复态命令输出留档，无法构造缺陷态时在 `design.md` 登记理由与替代证据

#### Scenario: 全量门禁与离屏 A-B

- **WHEN** 收尾执行 `cargo fmt --all -- --check`、`cargo test --workspace`、`cargo test -p w3-core --test determinism`、`python tools/scripts/check_encoding.py`、`openspec validate rewrite-presentation-architecture --strict`、`python tools/scripts/verify_all.py` 与 `render_probe` 离屏 A-B 对照
- **THEN** 门禁全绿、四件套指纹不漂移（`status: pending` 期 `spec_gate_check()` 报红属预期 fail-closed、不绕过），离屏对照显示相机变化后树冠朝向随视角更新且常驻组织不失真；离屏图不入库、不冒充真窗口观感验收

#### Scenario: 真窗口人工清单待人工

- **WHEN** 复核真窗口人工观感清单
- **THEN** 逐项保持 `- [ ]` 与「待人工 / 不标通过」，不以 CPU 回归、离屏 A-B 截图或 CI 全绿覆盖人工验收，已知限制 / 无证据项如实标注未执行、不冒充通过
