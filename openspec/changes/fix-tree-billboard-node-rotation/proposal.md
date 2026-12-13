# Proposal

## Why

用户 2026-12-13 提供 Warsmash 开局截图 `target/WarsmashModEngine_lt_Snipaste_2026-12-13_17-22-07.png`（用户本机编译运行 `WarsmashModEngine`、判定与 War3 一致）与本项目真窗口 `target/Snipaste_2026-12-13_19-12-44.png`，连续 8 轮判定「相机镜头角度不对」；逐项核对后 `w3-render` 相机矩阵（俯角 56°、FOV 35°、眼距约 26.7 世界单位、水平方位 -90°、内容区视口 aspect 2.505）已与 Warsmash 源码一致，俯角 A-B 三档（56/70/42）证明 56° 唯一与 `verticalAngle=34°` 相符，故差距不在相机矩阵而在**静态树 / 装饰物的朝向语义**：本项目 `crates/w3-client/src/model_assembly.rs::place_one` 在装配期把整棵树后仰 56°，相机 yaw/pitch 变化后不更新。用户经 `AskUserQuestion` 明确拍板「重做逐帧节点 billboard（推荐）」：按 Warsmash `viewer5/Camera.java:241-244` + `viewer5/SkeletalNode.java:142-200` 的语义重做渲染资产层，**走规格门**。

## What Changes

- **逐帧节点 billboard 取代装配期整树后仰**：静态树 / 装饰物 SHALL 按相机逆旋转生成的世界空间相机射线（Warsmash `billboardedVectors[6]` 语义）逐帧重算节点局部旋转，并以「pivot + 局部偏移」的顶点组展开，随相机 yaw / pitch 变化更新；MUST NOT 继续用 `opening_camera_azimuth()` 复算的装配期固定后仰，也不改 `w3-render` 相机矩阵与 `fix-classic-viewport-aspect` 已批准并规格锁定的四件套（指纹 `f48c8aea9c8d7540d89c84697e63983882276116e7e4dcb1930d94ca7e7ac7c3`）。
- **沿用既有呈现接缝**：`Scene::build_vertices_with_occlusion(terrain, Option<&Camera>)` 每帧拼接时已接收相机（用于遮挡剔除），本 change 在其只读派生接缝内完成逐帧展开；`SceneVertex`（15 分量 / 60 字节，`bytemuck::Pod`）、`scene.wgsl` 的 `Globals` / `VertexInput` 与 `gpu/mod.rs:869-870` 的 `VertexBufferLayout` MUST 保持零改动，不引入第二套顶点布局或第二套投影口径。
- **新增 `3d-rendering` 的规格要求**：逐帧节点 billboard 的只读派生契约、表现层只读与确定性边界、反向验证（改坏验红）与真窗口人工验收边界，均以 SHALL / MUST + `#### Scenario:` 落地；不新建 capability。
- **参考对照与缺口登记**：命中矩阵 T5 主（`godot_warcraft3`，MIT）、T3 交叉、T4 语义（`WarsmashModEngine`，**AGPLv3 仅借鉴语义、禁止复制代码**）；`design.md`「## 参考项目对照」逐条列项目 / 路径 / 借鉴 / 不借鉴 / 许可证 / 锚。本机导出 glTF 不含 MDX 骨骼节点 / billboard 标志 / pivot 元数据是**参考缺口**，MUST 如实登记并回到用户拍板，不臆造标志位来源。
- **验证与验收边界**：新增 CPU 回归 + 反向验证（缺陷态退回装配期整树后仰 / 相机变化后 billboard 不更新必失败）、离屏 A-B 对照、全量门禁与 `cargo test -p w3-core --test determinism` 零改动基线；离屏图 / A-B 证据留 gitignored 本机 `target/`、不入库，真窗口人工清单一律「待人工 / 不标通过」。
- 纯表现层变更，无 **BREAKING**；零新增权威状态、零资产入库、零版本号 bump、`w3-core` 零改动。

## Capabilities

### New Capabilities

（无。逐帧节点 billboard 属于既有 `3d-rendering` capability 的「静态模型几何 / 呈现」行为，不新建 broad catch-all 或近重复 capability。）

### Modified Capabilities

- `3d-rendering`: 精确复用既有路径。其 Purpose 明定「从只读模拟视图渲染 3D 地形与单位的表现层契约」，`Render from read-only simulation view` requirement 已覆盖 `Scene::build_vertices` 纯函数、稳定顺序、静态模型顶点只读派生，是三个候选中真正描述**静态模型几何 / 呈现**的那条；本 change 以 `## ADDED Requirements` 增补逐帧节点 billboard 的只读派生、确定性边界与反向验证要求，既有 requirement 正文与 Scenario 一律不改。另两个候选不采用：`wc3-viewport-parity` 只管相机 / 内容区视口 / HUD 构图（且已由 `fix-classic-viewport-aspect` 批准并规格锁定），`runtime-entity-model-binding` 只管运行时动态实体的族段模型键绑定，均非静态模型几何呈现。

## Impact

- 代码（单一 owner `client-owner`）：`crates/w3-client/src/model_assembly.rs`（`TREE_BILLBOARD_TILT_DEGREES` 与 `face_opening_camera` 的装配期后仰退场、`ModelClass::Tree` 顶点组的 pivot / 局部偏移分组）、`crates/w3-client/src/camera.rs`（`opening_camera_azimuth()` 仅供口径核对，不改）、`crates/w3-render/src/scene.rs`（`static_model_vertices` 与 `build_vertices_with_occlusion` 的逐帧只读展开），及 `crates/w3-client/examples/render_probe.rs` 离屏基线；`crates/w3-core/` 零改动，CI / 工具脚本 / `docs/` 零改动，不新增依赖（`Cargo.lock` / `NOTICE.md` 不变）。
- 确定性 / 状态所有权：纯表现层只读派生，零新增权威状态，故**无需**扩展 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION`（当前 12）定义的快照（若将来新增权威状态 MUST 同时进入二者并跑 `determinism`）；不进 `first_difference()`，`SNAPSHOT_VERSION` 不变、golden hash 不变、**零版本号 bump**；相机位姿与 billboard 展开 MUST NOT 由墙钟 / 刷新率 / 权威状态推导，表现层不得反写模拟状态，`w3-core` 不反向依赖表现层 crate（ADR 0002 §1 / §5）。
- 资产 / 法律边界：零资产入库、零 MPQ 派生 JSON / PNG / GLB / 音效，真实 glTF 与离屏 A-B 图一律留 gitignored 本机 `config.toml` / `target/` 路径；五个参考项目只读、不复制代码，`WarsmashModEngine` 为 AGPLv3 仅借鉴语义、`ConcordRTS`（GPL-3.0-only）按 `UPSTREAM.md:114` 在 T3/T4/T5 不作参考（ADR 0001）。
- 呈现管线唯一接缝：相机 / billboard 仍为只读派生，不触碰网络载荷与 lockstep 命令帧（ADR 0005）。
- 路线图阶段：P0–P6 已归档，本轮为 **1.0 迭代表现层对齐**（ADR 0003 修订后的 1.0 范围不变）。本 change 是**非玩法表现层 change**，不引用 `docs/references/WC3-MELEE-RULES.md` 的规则编号 `R-x.y`，不触及该文的 `R-x.y` 实现状态 / §13.7 / §15 / 参考项目数量，无需同步（结论落 `decision-memo.md`「## 规则文档同步」）。
- 关联 ADR：0001（零资产 / 许可证与只读参考边界）、0002（确定性契约与只读表现层）、0003（1.0 范围与阶段）、0005（呈现管线唯一接缝 / 命令帧边界）；ADR 0004 的原始 `f64` 坐标冻结输入边界不变。
