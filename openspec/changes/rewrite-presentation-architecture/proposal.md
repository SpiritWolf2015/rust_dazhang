# Proposal

## Why

用户 2026-12-13 明确拍板「按方案 1 做、现在启动新 change」：只重写表现 / 渲染层组织（`w3-render` / `w3-client` 的常驻实例与节点层），玩法内核与 ADR 0002 帧同步契约不动。已核实的只读考古与参考对照（`WarsmashModEngine` `viewer5/` 的 `Camera` / `Scene` / `GenericNode` / `SkeletalNode` / `MdxComplexInstance` / `RenderBatch`，`godot_warcraft3` 导入脚本）表明本项目现状 `build_vertices_with_occlusion` 每帧返回新 `Vec<SceneVertex>`、`Camera` 仅 4 字段、节点无常驻局部 / 世界矩阵与 dirty 门控，缺少「常驻实例 + 节点层 + dirty 门控重算」这一可持续的静态模型几何 / 呈现 / 场景组织结构。按 `openspec/config.yaml` 的 `rules.proposal`，`docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 规则编号只对**玩法 change** MUST 在 Why 引用；本 change 为**非玩法表现层组织重写**，如实不臆造规则编号与 1.0 范围 S1–S6 断言，结论落 `decision-memo.md`「## 规则文档同步」。

## What Changes

- **常驻实例与节点层取代每帧重建顶点流**：`w3-render` / `w3-client` 的 `Camera` / `Scene` / 节点 SHALL 常驻实例、节点、批次槽位、游标与矩阵，按只读视图稳定顺序复用；`build_vertices_with_occlusion` 每帧返回新 `Vec<SceneVertex>` 的组织由常驻实例 + dirty 门控重算承接。
- **dirty 门控重算**：所有 setter 置 dirty；相机 4 组矩阵 / 逆旋转向量（`billboardedVectors[6]` 语义）/ 节点局部旋转与世界矩阵仅在 dirty 时重算并清 dirty；`anyBillboarding` 类条件强制逐帧重算，MUST NOT 由墙钟 / 刷新率 / 权威状态推导。
- **场景更新顺序与槽位复用**：`update → startFrame → render`、游标归零 → 内层更新 → 倒序收缩 → 深度排序、`RenderBatch.clear()` 只置 `count=0` 的槽位复用语义，以 Rust 组合 / 所有权落地，MUST NOT 复制 Java / LibGDX 代码（AGPLv3 语义参考边界）。
- **精确复用 `3d-rendering` capability**：以 `## ADDED Requirements` 增补常驻组织、节点层语义、只读确定性边界、反向验证与人工验收要求；既有 requirement 正文与 Scenario 一律不改，不新建近重复 capability。
- **参考对照与缺口登记**：命中矩阵 T5 主 / T3 交叉 / T4 语义（`docs/references/UPSTREAM.md`）；`design.md`「## 参考项目对照」逐条列项目 / 路径 / 借鉴 / 不借鉴（含许可证理由）/ 可核验锚；glTF 元数据、godot `billboard_axis_lock_pending`、三分支 `atan2`、矩阵 T4 第四列、固定提交 194 提交口径等缺口一律 `[待核]` / 回到人拍板，不臆造。
- **验证与验收边界**：`cargo test -p w3-core --test determinism` 零改动基线、新增 CPU 回归 + 反向验证（改坏验红：缺陷态退回每帧重建顶点流 / 相机变化后不更新必失败）、离屏 A-B、全量门禁、真窗口人工清单「待人工 / 不标通过」。
- `SceneVertex` / `scene.wgsl` / 顶点布局「是否零改动」列为 `design.md` 待确认项、回到人拍板，不预设结论；纯表现层变更，无 **BREAKING**；零新增权威状态、零资产入库、零版本号 bump、`w3-core` 零改动、单一 owner `client-owner`。

## Capabilities

### New Capabilities

（无。常驻实例 / 节点层属既有 `3d-rendering` capability 的「静态模型几何 / 呈现 / 场景组织」行为，不新建 broad catch-all 或近重复 capability。）

### Modified Capabilities

- `3d-rendering`: 精确复用既有路径。其 Purpose 明定「从只读模拟视图渲染 3D 地形与单位的表现层契约」，`Render from read-only simulation view` 已覆盖 `Scene::build_vertices` 纯函数、稳定顺序、静态模型顶点只读派生；归档的 `fix-tree-billboard-node-rotation` 合入的 +3 requirement 已在**同一 capability** 描述逐帧节点 billboard 呈现 / 只读确定性边界 / 反向验证，是三个候选中真正描述「静态模型几何 / 呈现 / 场景组织」的那条，本 change 正是其常驻组织承接项。另两个候选不采用：`rts-command-hud` 只管命令卡 / 选择面板 / 小地图 / 编队，`playable-window-entry` 只管可玩窗口冒烟入口与拾取映射，均非场景 / 节点组织。本 delta 只追加 `## ADDED Requirements`、不改既有 requirement 正文与 Scenario。

## Impact

- 路线图阶段：P0–P5（及 P6）全部已实施归档，本轮为 **1.0 迭代表现层组织重写**（ADR 0003 修订后的 1.0 范围不变），不新开阶段。关联 ADR：0001（零资产 / 许可证与只读参考边界）、0002（确定性契约与只读表现层）、0003（1.0 范围与阶段）、0005（呈现管线唯一接缝 / 命令帧边界）；ADR 0004 的原始 `f64` 坐标冻结输入边界不变。
- 代码（单一 owner `client-owner`）：`crates/w3-render/src/gpu/mod.rs`、`scene.rs`、`shaders/scene.wgsl`、`crates/w3-client/src/app.rs` / `model_assembly.rs` 的常驻实例与节点层组织；`crates/w3-core/` 零改动，CI / 工具脚本 / `.codebuddy/` 零改动，本轮 `spec-steward` 只写 `openspec/`；不新增依赖（`Cargo.lock` / `NOTICE.md` 不变）。
- 确定性 / 状态所有权：纯表现层只读派生，零新增权威状态，故**无需**扩展 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION`（`openspec/config.yaml` 口径当前 12，实测 `crates/w3-core/src/snapshot.rs:159` 为 19，属存量口径差、本 change 不 bump 任何版本）定义的快照（若将来新增权威状态 MUST 同时进入二者并跑 `determinism`）；不进 `first_difference()`，30 Hz 整数帧 / 稳定命令排序 / golden hash 不变、零版本号 bump，表现层不得反写模拟状态，`w3-core` 不反向依赖表现层 crate（ADR 0002 §1 / §5）。
- 资产 / 法律边界：零资产入库、零 MPQ 派生 JSON / PNG / GLB / 音效，离屏 A-B 图与截图留 gitignored 本机 `target/`；五个参考项目只读、不复制代码，`WarsmashModEngine` 为 AGPLv3 仅借鉴语义（短代码片段对照边界见 `docs/porting/00-索引.md`「合规边界」）、`ConcordRTS`（GPL-3.0-only）按 `UPSTREAM.md:114` 在 T3/T4/T5 不作参考（ADR 0001）。
- 呈现管线唯一接缝：相机 / 节点仍只读派生，框选 / 拾取不出现第二套投影口径，网络载荷与 lockstep 命令帧不受影响（ADR 0005）。
- 文档知识库：本 change 触及 `docs/porting/**` 的回写（上游 token **仅 `warsmash`**，由 `port-doc-syncer` 按 `docs/porting/00-索引.md` 九段结构同步，只增不覆盖；本 change 不动帧同步层、`vera20k` 本主题无命中、不作回写 token、不虚构条目，其 T1/T6 主参考与 lockstep / 状态哈希语义的既有事实描述保留），契约与结论见 `tasks.md` 移植文档任务与 `decision-memo.md`「## 移植文档同步」；`docs/porting/**` 属 L3 推导层、非权威，不改 `crates/` 与 `openspec/` 四件套之外的权威层。
- 规则文档：`docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 附录「规则 → 实现覆盖对照」与参考项目数量一律不触及，无需同步（结论落 `decision-memo.md`「## 规则文档同步」）。
- 规格门：`status: pending` 由人拍板，AI 不 self-approve、不回填指纹；`tools/scripts/verify_all.py::spec_gate_check()` 报红属预期 fail-closed 信号，不绕过。
