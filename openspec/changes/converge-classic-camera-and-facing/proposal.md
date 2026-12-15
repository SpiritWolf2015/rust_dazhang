# Proposal

## Why

用户 2026-12-15 在 Debian13 VM 用真实 1.27a 导出资产跑真窗口后指出「进游戏场景的主城和 5 农民的朝向还是错误的，相机镜头角度还是与 war3 或 WarsmashModEngine 不一致」「改了这么多遍还是错的」，并在逐锚分析（相机姿态公式、朝向链、视口比例、坐标系手性、两套朝向来源、缺 `[Camera]` 真值表）后明确「**启动这轮『先取证 + 规格门』的 change**」。经典 `[Camera]` 真值**并非本轮首次发现**：既有 `[待核]` 记录见 `openspec/changes/archive/2026-12-06-p24-war3-camera-hud/design.md:9`、`decision-memo.md:19`（C10）、`proposal.md:7`（来源 `godot_warcraft3/assets/.staging/wc3-assets/UI/MiscData.txt:60-70` 与 `apps/game/client/camera/rts_camera.gd:8-11,28,361-362` 的 `pitch=AOA−360`，当时已推导俯角 56°→21°），`docs/design/game/CAMERA_TRIAL.md:3,7` 明记「尚未完成指定版本 Warcraft III 的同场景实机校准、不宣称 1:1 复刻」、垂直 FOV 50° 是试验值；`openspec/changes/archive/2026-12-13-fix-classic-viewport-aspect/decision-memo.md:13,14`（C3 / C4）已推 35° / 俯角 56° / `max(1200,Distance)` / `worldUp`。本轮只是既有 `[待核]` 记录之上的**四项取证增量**：① 从玩家本机 1.27a 客户端 `War3Patch.mpq` 内 `UI\MiscData.txt` 直接实测提取（`[Camera]` `:60-78`、`[CameraRates]` `:79-86`），不再只依赖 godot staging 副本；② `CompoundDataSource.java:94-100` 末源优先 + `War3Map.java:46-51,77-78` 地图内嵌置末的来源链，以及本项目 `w3-export --extract` 多 `--mpq` 首源优先的工具口径差；③ LibGDX 1.12.1 gradle 缓存 `gdx-1.12.1-sources.jar` 的 `Quaternion.java:340-367` / `Matrix4.java:817-844` / `Quaternion.java:432-441` 源码实测（此前 `[待核]`）；④ 六档公式复算与本项目常量逐位对照。既有证据不冒充本轮新发现，四项增量也不说成首次发现全部。结论是本项目相机姿态常量的**公式与常量口径一致（数值层面）**，**不等于同场景实机画面 1:1 对齐**：p24 实机校准未完成、不宣称 1:1 复刻，`[待核]` 视觉 oracle 不升格为已核实经典事实；四处结构性差异（内容区视口比例与 aspect、坐标系手性、两套朝向来源、取景距离 / 裁剪面 / 夹具口径，含真窗口两路分支与每帧入口）仍是根因候选、非已排除项。故本次不再盲目调参，先固化取证结论与修正方案规格、走规格门，实施 `apply` 属批准后的后续批次。按 `openspec/config.yaml` 的 `rules.proposal`，`docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 规则编号只对**玩法 change** MUST 在 Why 引用；本 change 为**非玩法表现层规格 change**，如实不臆造规则编号与 1.0 范围 S1–S6 断言，结论落 `decision-memo.md`「## 规则文档同步」。

## What Changes

- **交付范围（Scope）**：本 change 只交付「取证结论固化 + 修正方案规格 + 规格门」——四件套与 `decision-memo.md` 一次成文、由 `critic` 出规格门报告后**由人拍板**；本轮 `spec-steward` 只写 `openspec/`，不改 `crates/` / `docs/` / `tools/` / `.github/` / `CODEBUDDY.md`，不 archive、不 commit、不回填规格门批准、不 self-approve、不 apply、不写实现代码。
- **规格层增补（不改既有 requirement 正文与 Scenario）**：精确复用描述视口 / 相机 / 朝向 / 3D 渲染的既有 capability，以 `## ADDED Requirements` 增补「经典相机真值取证口径」「内容区视口比例与 aspect」「朝向单源与 Z-up→Y-up 符号裁决」「真窗口与夹具单套 yaw 口径」四条 requirement，每条至少一个 `#### Scenario:`（WHEN/THEN）且对应可执行验证（CPU 回归 / 反向验证 / 真窗口人工清单）；不新建近重复 / broad catch-all capability。其中「真窗口与夹具单套 yaw 口径」的 `#### Scenario:` MUST 覆盖 `crates/w3-client/src/app.rs:485-489` 的 `Some(pan)` / `None` 两路分支与 `sync_local_seat`（`app.rs:557`）每帧入口，避免后续 apply 漏判 else 分支复现「改了多遍还是错」；「经典相机真值取证口径」的 `#### Scenario:` MUST 标既有 `[待核]` 记录与四项取证增量，不作实机画面 1:1 断言。
- **合规硬边界（必须写进 proposal / design / decision-memo）**：`[Camera]` 等 MPQ 派生数值属 ADR 0001 私有数据，**整张真值表不得逐字复制进 `openspec/` 或任何仓库文件**，`[待核]` 数值不得冻结进权威定义 / `crates/` 常量；四件套与纪要只给「证据锚 + 语义结论」（例如「经典开局档与本项目 56° / 35° / −90° 一致」）而非数据表。证据文件在 VM 本机 `/root/camera_probe/`（本机导出、gitignored、不入库、由人工核对）；`git status --short` 与 `asset scan` 不得出现任何资产；不复制 AGPLv3 代码、不引入 Java / LibGDX / Netty 依赖、不改许可证。
- **参考对照与缺口**：命中矩阵 T4 主 / T3 / T5 与 T1 / T6 边界，排除 T2 `double` 路线与 T7 `ConcordRTS`（`docs/references/UPSTREAM.md:33,112,114`）；`design.md`「## 参考项目对照」逐条列项目 / 路径 / 借鉴 / 不借鉴（含许可证理由）/ 可核验锚并复用本轮 `reference-researcher` 报告；参考缺口一律 `[待核]` / 回到用户拍板、不臆造。
- **验证与验收边界**：新增规格的验证契约含 CPU 回归 + 反向验证（改坏验红）、`cargo test -p w3-core --test determinism` 零改动基线、真窗口人工清单「待人工 / 不标通过」；CI MUST NOT 声称已验证 GPU 窗口或真实画面。
- **后续批次（本轮不做）**：实施 `apply` 为规格门批准后的后续批次，按批准规格由单一 owner `client-owner`（视口 / 朝向）落地；在本 change 的 `tasks.md` 单列该复选框但**本轮不勾**。
- 纯表现层规格变更，无 **BREAKING**；零新增权威状态、零资产入库、零版本号 bump、`w3-core` 零改动。

## Scope

- **本轮交付**：取证结论固化（相机真值链、工具口径差异、四处结构差异、参考对照）、修正方案规格（四条 `## ADDED Requirements` 与验证契约）、规格门（`status: pending` 由人拍板）。`tasks.md` 组 1 取证项本轮已完成、成文后可勾；组 2 参考对照 / 文档契约核对；组 3 修正方案规格与验证契约（**规格层，不改 `crates/`**）；组 4 规格门 / 代码门 / 本地中文提交；组 5 真窗口人工验收（待人工 / 不标通过）。取证口径只承接既有 `[待核]` 归档记录与本轮四项增量（`design.md`「## 参考项目对照」复用声明）；真窗口调用链按「两路分支 + 每帧入口」如实口径（`app.rs:485-489,557,1567,464,469` 与 `camera.rs:126-128`），不写成「只调 `set_initial_view`、yaw 停在 0」；实机画面 1:1 对齐仍 `[待核]`、不升格为已核实经典事实。
- **本轮不做**：任何 `crates/` 实现、调参、archive、commit、规格门批准回填、self-approve、apply、规则文档改动、许可证 / 依赖变更。

## Capabilities

### New Capabilities

（无。经典相机真值口径、内容区视口 / aspect、朝向单源与 yaw 符号裁决、真窗口与夹具 yaw 口径均属既有表现层 capability 的行为增补，不新建 broad catch-all 或近重复 capability。）

### Modified Capabilities

- `wc3-viewport-parity`: 精确复用既有路径。其 Purpose 明定「可玩窗口的经典 WC3 斜俯视相机几何、内容区视区与底部 HUD 构图的呈现层契约，使画面观感与经典对战画面一致」，且 `spec.md:7` 自述为表现层观感契约、不引入 `R-x.y` 玩法规则断言；已含「经典六档相机参数化」「内容区视区与底部 HUD 构图」「相机与布局状态保持表现层只读」「视角判据与反向验证」四条 requirement。本 change 的「经典相机真值取证口径」「内容区视口比例与 aspect」「真窗口与夹具单套 yaw 口径」三条 `## ADDED Requirements` 落在同一 capability，补齐取证口径、视口比例同源与单套 yaw 口径的行为契约。
- `3d-rendering`: 精确复用既有路径。其 Purpose 明定「从只读模拟视图渲染 3D 地形与单位的表现层契约」，已含静态模型逐帧节点 billboard 呈现、模型几何 / 只读确定性边界与反向验证等 requirement；「朝向单源与 Z-up→Y-up 符号裁决」属静态摆放与动态实体朝向 / 坐标系手性的呈现层行为，落此 capability 一条 `## ADDED Requirements`。
- 不采用 `rts-command-hud`：其 Purpose 只管命令卡 / 选择面板 / 小地图 / 编队与生产队列，与相机姿态 / 视口比例 / 朝向链无关。两份 delta 均只追加 `## ADDED Requirements`、不改既有 requirement 正文与 Scenario、不新建 capability。

## Impact

- 路线图阶段：P0–P6 全部已实施归档，本轮为 **1.0 迭代表现层「先取证 + 规格门」规格层 change**（ADR 0003 修订后的 1.0 范围不变），不新开阶段。关联 ADR：0001（零资产 / 许可证与只读参考边界）、0002（确定性契约与只读表现层）、0003（1.0 范围与阶段）、0004（原始 `f64` 坐标冻结输入边界不变）、0005（呈现管线唯一接缝 / 命令帧边界）。
- 代码：本轮 `spec-steward` 只写 `openspec/changes/converge-classic-camera-and-facing/`（四件套 + `decision-memo.md`）；`crates/` / `docs/` / `tools/` / `.github/` / `.codebuddy/` / `CODEBUDDY.md` / `Cargo.lock` / `NOTICE.md` 一律零改动。规格门批准后的实施批次由单一 owner `client-owner` 独占 `crates/w3-client/`（视口 / yaw 接线）与 `crates/w3-render/`（朝向 / 相机矩阵）；不新增依赖、不改许可证。
- 确定性 / 状态所有权：纯表现层只读派生，零新增权威状态，故**无需**扩展 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION`（`openspec/config.yaml` 口径当前 12）定义的快照（若将来新增权威状态 MUST 同时进入二者并跑 `determinism`）；不进 `first_difference()`，30 Hz 整数帧 / 稳定命令排序 / golden hash 不变、零版本号 bump，表现层不得反写模拟状态，`w3-core` 不反向依赖表现层 crate（ADR 0002 §1 / §5）。**ADR 0002 契约不动**；ADR 0002 复核记录中 macOS / ARM64 / 其它 rustc 仍属待验证项，不得据本 change 声称跨平台确定性有新验证。
- 资产 / 法律边界（合规硬边界）：零资产入库、零 MPQ 派生 JSON / PNG / GLB / 音效，整张 `[Camera]` 真值表不逐字复制进 `openspec/`，证据文件只留 VM 本机 `/root/camera_probe/`，`git status --short` 与 `asset scan` 无资产；五个参考项目只读、不复制代码，`WarsmashModEngine` 为 AGPLv3 仅借鉴语义（引代码须按 `ADR 0001:66-73,94-99` 复核点重评）、`ConcordRTS`（GPL-3.0-only）按 `UPSTREAM.md:114` 在 T3 / T4 / T5 不作参考；`godot_warcraft3` MIT 与 GPLv3 单向兼容（`ADR 0001:49`）；不引入 Java / LibGDX / Netty 依赖、不改许可证（ADR 0001 / CODEBUDDY.md §10）。
- 呈现管线唯一接缝：相机 / 视口 / 朝向仍只读派生，框选 / 拾取不出现第二套投影口径，网络载荷与 lockstep 命令帧不受影响（ADR 0005）。
- 文档知识库：复用 L3 推导层 `docs/porting/warsmash/details/01-相机与场景组织.md` 与 `04-联机与帧同步组织.md`（非权威、`[待核]`）；`decision-memo.md`「## 移植文档同步」写「触及 + 尚未同步 + 依据 + 归档前由 `port-doc-syncer` 按 token `warsmash` / `comparison` 回写取证结论（只增不覆盖、全锚 `[待核]`、不贴上游代码片段）」。本轮不新建 / 编辑 `docs/porting/**/*.md`。
- 规则文档：`docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 附录「规则 → 实现覆盖对照」与参考项目数量一律不触及，无需同步（结论落 `decision-memo.md`「## 规则文档同步」，按 `openspec/config.yaml:71` 与 `verify_all.py::rule_doc_sync_check()` 豁免口径写「不适用 + 依据」）。
- 规格门：`status: pending` 由人拍板，AI 不 self-approve、不回填指纹；`tools/scripts/verify_all.py::spec_gate_check()` 报红属预期 fail-closed 信号，不绕过、不改门禁。
