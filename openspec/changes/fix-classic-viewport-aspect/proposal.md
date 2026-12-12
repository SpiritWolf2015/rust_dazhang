# Proposal

## Why

用户 2026-12-12 提供真窗口截图与 War3 实机截图，判定本项目 3D 相机画面不像经典，并要求先只读分析用户本机编译运行过、判定与 War3 基本一致的 `WarsmashModEngine` 源码。经 `reference-researcher` 两轮只读对照更正「把 `viewer5/Scene.java:72` 初值当运行时口径」的误读后，逐锚核实的事实是：运行时 3D 视口本就是扣除 HUD 的内容区，本项目 `ViewportLayout` 内容区 aspect 2.505 与 Warsmash 约 2.34 仅差 7%，`wc3-viewport-parity/spec.md:27` 的内容区契约一致、无需改动；真正的差距在**垂直 FOV**——Warsmash 生效垂直全角为 35°，本项目为 50°（godot 试验值 / 当前拍板值）。用户最终经 `AskUserQuestion` 拍板「按 FOV 走规格门（推荐）」：不改 aspect 契约，改为修订 `openspec/specs/wc3-viewport-parity/spec.md` 的垂直 FOV 区间判据使其允许 35°，并联动调眼距 / 模型 / 纹理尺度，四件套同步后重走规格门。

## What Changes

- **修订垂直 FOV 区间判据**：`wc3-viewport-parity` 的「经典六档相机参数化」把垂直 FOV 判据由 50°–70° 改为允许 35°（35° 为 Warsmash 运行时垂直全角语义推导；50° 为 `godot_warcraft3` 试验值、当前拍板值；70° 为数据源值），俯角 21°–56° 判据不变；表现层具名常量仍须以视觉 oracle 由人拍板，MUST NOT 把 MPQ 派生数值写入仓库。
- **修订「视野尺度不退化」判据口径**：由「宽度仍在约 100 世界单位量级」改为「水平视野与经典内容区同量级且由同一组参数联动校准」——FOV 单独改 35° 会因 `MODEL_DISPLAY_SCALE=2` / `TILE_REPEAT_WORLD=8` 等尺度参数与 Warsmash 不同而过度放大、纹理显粗，故眼距 / 模型显示尺度 / 纹理平铺尺度 MUST 联动调，不是只改一个常量；`ScreenProjection` 与 `Camera::matrix` 仍同源、框选与拾取不出现第二套投影口径。
- **不改三条既有 requirement**：「内容区视区与底部 HUD 构图」（`wc3-viewport-parity/spec.md:27`）、「相机与布局状态保持表现层只读」、「视角判据与反向验证」正文与 Scenario 一律不改；aspect 契约、俯角 56°、水平角 0、HUD 构图口径不变。
- **billboard 语义与本次 FOV 解耦**：Warsmash 的 `billboardedVectors` 落在骨骼节点局部旋转、不落在投影矩阵 / 视口，本项目现为装配期整棵树后仰（方向不同），登记为**已知限制 / 后续 change**，本 change 不做。
- **证据与验证**：同步重标 FOV 区间 CPU 断言、反向验证（改坏验红）、离屏 A-B 对照；离屏图与 A-B 证据均留本机 `target/`、不入库；真窗口人工观感归人工验收，一律「待人工 / 不标通过」。
- 纯表现层变更，无 **BREAKING**，不新增 capability。

## Capabilities

### New Capabilities

（无。本 change 是既有表现层 capability 的判据修订，不引入新系统行为。）

### Modified Capabilities

- `wc3-viewport-parity`: 修订「经典六档相机参数化」的垂直 FOV 区间判据（允许 35°）与其下的「视野尺度不退化」判据口径（眼距 / 模型 / 纹理尺度联动校准）；其余三条 requirement 不变。精确复用既有路径，不新建近重复 capability。

## Impact

- 代码：`crates/w3-render/` 的相机几何常量与区间判据（`gpu/mod.rs`）、纹理平铺（`scene.rs`）、模型显示尺度（`model_geometry.rs`），以及 `crates/w3-client/examples/render_probe.rs` 离屏基线；`crates/w3-client/src/model_assembly.rs` 的 billboard 后仰不动、**`crates/w3-core/` 零改动**。表现层对齐属 `client-owner` 单一 owner。
- 确定性 / 状态所有权：纯表现层参数与纯函数常量，零新增权威状态，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 定义的快照 / `first_difference()`，`w3-core` 零 diff、`SNAPSHOT_VERSION` 不变、golden hash 不变、**零版本号 bump**；参数 MUST NOT 由墙钟 / 刷新率 / 权威状态推导，表现层不得反写模拟状态（ADR 0002 §1 / §5）。`w3-core` 不反向依赖表现层 crate。
- 资产 / 法律边界：零资产入库、零 MPQ 派生 JSON / PNG / GLB / 音效，数据源 `FOV=70` 属 MPQ 派生数值不入库；离屏 A-B 图留 gitignored 本机 `target/`；五个参考项目只读、不复制代码，`WarsmashModEngine` 为 AGPLv3 仅借鉴语义（ADR 0001）；不新增依赖、`Cargo.lock` / `NOTICE.md` 不变。
- 呈现管线唯一接缝：相机 / 布局仍为只读派生、不触碰网络载荷与 lockstep 命令帧（ADR 0005）。
- 路线图阶段：P0–P6 已归档，本轮为 **1.0 迭代表现层对齐**（ADR 0003 修订后的 1.0 范围不变），非玩法 change，不触及 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 / §15 / 参考项目数量。
- 关联 ADR：0001（零资产 / 许可证）、0002（确定性契约与只读表现层）、0003（1.0 范围）、0005（呈现管线唯一接缝 / 命令帧边界）。
