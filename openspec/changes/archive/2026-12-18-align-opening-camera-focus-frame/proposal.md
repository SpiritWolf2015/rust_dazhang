# Proposal

## Why

用户 2026-12-15 在上一轮 `converge-classic-camera-and-facing` 的 apply 批次报告中收到 `client-owner` 的越界发现：`SeatPlan::camera_pan` / `opening_pan()` 产出的是**绝对世界焦点**，而 `Camera::eye_and_target` 把 `pan` 当作**相对地形中心的平移**，建议单独立项；用户随即明确「虚拟机内梳理绝对焦点相对平移口径差立项」。逐锚梳理确认这**不是本轮首次发现**：`crates/w3-client/tests/p25_seat_ownership.rs:444-456` 的 `focus_seat_camera` 注释已明写该口径差并用 `CameraAction::Pan([-center])` 做夹具级换算，`crates/w3-client/tests/p26_startup_derivation.rs:664-669` 的 `focus_pan` 又按 `eye_and_target` 语义反推一次；但生产接线 `crates/w3-client/src/melee/lan_launch.rs:497` → `crates/w3-client/src/app.rs:490-491` 仍把绝对焦点直接交给相对平移口径，真窗口 `target = 地形中心 + 绝对焦点`，与「本席 `sloc` 落点 + 取景 pad」的焦点语义相差一个地形中心（合成夹具中心约 (128,128)、真窗口约 (1,33)、地图跨度约 258 世界单位），两处夹具各自补偿、生产无换算。该偏差是否构成用户所述「相机镜头角度与经典不一致」的根因仍属 `[待核]`、须真窗口人工拍板，不作已核实事实、不宣称 1:1 复刻。按 `openspec/config.yaml` 的 `rules.proposal`，本 change 为**非玩法表现层规格 change**，如实不臆造规则编号与 1.0 范围断言，结论落 `decision-memo.md`「## 规则文档同步」。

## What Changes

- **交付范围（Scope）**：本 change 只交付「逐锚取证梳理 + 修正方案规格 + 规格门（`status: pending` 由人拍板）」——四件套与 `decision-memo.md` 一次成文；本轮只写 `openspec/changes/align-opening-camera-focus-frame/`，不改 `crates/` / `docs/` / `tools/` / `.github/` / `CODEBUDDY.md`，不 archive、不 push、不回填规格门批准、不 self-approve、不 apply、不写实现代码；VM 内本地中文提交仅为保全立项产物（`8dc7ff3`），不属远端同步。
- **规格层增补（不改既有 requirement 正文与 Scenario）**：精确复用 `wc3-viewport-parity` 既有 capability，以 `## ADDED Requirements` 增补一条「开局焦点绝对坐标与相机相对平移同源换算」，每条至少一个 `#### Scenario:`（WHEN/THEN）且对应可执行验证（CPU 回归 / 反向验证 / 真窗口人工清单）；不新建近重复 / broad catch-all capability。`#### Scenario:` MUST 覆盖 `Some(pan)` / `None` 两路分支与 `sync_local_seat` 每帧入口，避免后续 apply 只修一处。
- **方案取舍与待确认项**：推荐「装配 / 接线单点换算（绝对焦点 − 地形中心 → 相对平移）」，备选「改 `eye_and_target` 为绝对焦点语义」「只更正文档命名」「在 `SeatPlan::camera_pan` 输出侧减中心」逐一给依据、代价与否决理由；**取哪套方案属待确认项、回到人拍板**，给「推荐 + 依据 + 代价 + 备选」，不拿沉默当授权、不静默冻结 `[待核]` 数值。
- **验证与验收边界**：新增规格的验证契约含 CPU 回归 + 反向验证（改坏验红）、`cargo test -p w3-core --test determinism` 零改动基线、真窗口人工清单「待人工 / 不标通过」；CI MUST NOT 声称已验证 GPU 窗口或真实画面，构图变化的观感 MUST 由真窗口人工拍板。
- **后续批次（本轮不做）**：实施 `apply` 为规格门批准后的后续批次，按批准规格由单一 owner `client-owner` 落地；在本 change 的 `tasks.md` 单列该复选框但**本轮不勾**。
- 纯表现层规格变更，无 **BREAKING**；零新增权威状态、零资产入库、零版本号 bump、`w3-core` 零改动。

## Capabilities

### New Capabilities

（无。开局焦点框换算属既有表现层 capability 的行为增补，不新建 broad catch-all 或近重复 capability。）

### Modified Capabilities

- `wc3-viewport-parity`: 精确复用既有路径。其 Purpose 明定「可玩窗口的经典 WC3 斜俯视相机几何、内容区视区与底部 HUD 构图的呈现层契约」，且自述为表现层观感契约、不引入玩法规则断言；本 change 的「开局焦点绝对坐标与相机相对平移同源换算」一条 `## ADDED Requirements` 落在同一 capability，补齐焦点语义与相机平移口径的行为契约。
- 不采用 `lan-playable-window`（联机装配 / 帧同步契约、其既有 requirement 带玩法规则编号）/ `playable-window-entry`（窗口入口与拾取）/ `3d-rendering`（模型与朝向呈现）：本主题是相机取景焦点的表现层几何口径，不涉装配、入口、模型语义；该 delta 只追加 `## ADDED Requirements`、不改既有正文与 Scenario。

## Impact

- 路线图阶段：P0–P6 全部已实施归档，本轮为 **1.0 迭代表现层「先取证 + 规格门」规格层 change**（ADR 0003 修订后的 1.0 范围不变），不新开阶段。关联 ADR：0001（零资产 / 许可证与只读参考边界）、0002（确定性契约与只读表现层）、0003（1.0 范围与阶段）、0004（原始 `f64` 坐标冻结输入边界不变）、0005（呈现管线唯一接缝 / 命令帧边界）。
- 代码：本轮只写 `openspec/changes/align-opening-camera-focus-frame/`（四件套 + `decision-memo.md`）；`crates/` / `docs/` / `tools/` / `.github/` / `.codebuddy/` / `CODEBUDDY.md` / `Cargo.lock` / `NOTICE.md` 一律零改动。规格门批准后的实施批次由单一 owner `client-owner` 独占 `crates/w3-client/`；不新增依赖、不改许可证。
- 确定性 / 状态所有权：纯表现层只读派生，零新增权威状态，故**无需**扩展 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION`（当前 19）定义的快照；不进 `first_difference()`，30 Hz 整数帧 / 稳定命令排序 / golden hash 不变、零版本号 bump，表现层不得反写模拟状态，`w3-core` 不反向依赖表现层 crate（ADR 0002 §1 / §5）。**ADR 0002 契约不动**；macOS / ARM64 / 其它 rustc 仍属待验证项，不得据本 change 声称跨平台确定性有新验证。
- 资产 / 法律边界：零资产入库、零 MPQ 派生数据；五个参考项目只读、不复制代码，`WarsmashModEngine` 为 AGPLv3 仅借鉴语义、`ConcordRTS`（GPL-3.0-only）按 `UPSTREAM.md:114` 在 T3 / T4 / T5 不作参考；不引入 Java / LibGDX / Netty 依赖、不改许可证（ADR 0001 / CODEBUDDY.md §10）。
- 呈现管线唯一接缝：焦点 / 视口 / 朝向仍只读派生，框选 / 拾取不出现第二套投影口径，网络载荷与 lockstep 命令帧不受影响（ADR 0005）。
- 文档知识库：复用 L3 推导层 `docs/porting/warsmash/details/05-经典相机真值链与朝向链.md` 与 `docs/porting/comparison/02-经典相机与朝向对照.md`（非权威、`[待核]`）；`decision-memo.md`「## 移植文档同步」写「触及 + 尚未同步 + 依据 + 归档前由 `port-doc-syncer` 按 token 回写」。本轮不新建 / 编辑 `docs/porting/**/*.md`。
- 规则文档：`docs/references/WC3-MELEE-RULES.md` 的实现状态 / 现状 / 变更记录 / 附录「规则 → 实现覆盖对照」一律不触及，无需同步（结论落 `decision-memo.md`「## 规则文档同步」，按 `openspec/config.yaml:71` 与 `verify_all.py::rule_doc_sync_check()` 豁免口径写「不适用 + 依据」）。
- 规格门：`status: pending` 由人拍板，AI 不 self-approve、不回填指纹；`verify_all.py::spec_gate_check()` 报红属预期 fail-closed 信号，不绕过、不改门禁。
