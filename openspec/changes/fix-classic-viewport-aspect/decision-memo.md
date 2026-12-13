# 决策纪要 — `fix-classic-viewport-aspect`

> 取料纪律：基于仓库 artifacts、`reference-researcher` 两轮只读对照报告（含对 `viewer5/Scene.java:72` 初值误读的更正，leader 转达、`spec-steward` 逐锚复核）、用户 2026-12-12 提供的真窗口截图 / War3 实机截图与离屏 A-B 命令输出，以及用户 `AskUserQuestion` 最终拍板；「拍板」项须有明确记载，找不到的一律进「待确认项」，**不把 AI 事后归纳写成「用户已确认」**。
> 合规边界：纯文档，不进 FNV-1a 状态哈希、不进 `SNAPSHOT_VERSION` 定义的快照、不含任何资产或本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md` §6）。
> 证据锚写法：参考项目 / 资产侧来源的约束锚 MUST 指向 `docs/references/UPSTREAM.md` 矩阵条目或参考项目内可核验路径；本会话用户消息 / leader 转达的对照报告与离屏命令输出非仓库文件，由人工核对。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | **Warsmash 运行时 3D 视口是扣除 HUD 的内容区**：`topHeight=0.02666*height`、`bottomHeight=0.21333*height`、`tempRect.y=bottomHeight`、`height=height-(top+bottom)`，16:9 时 aspect≈2.34；resize 由 `MeleeUI` → `GameCameraManager` 重设；`viewer5/Scene.java:71-73` 的整窗 + `perspective(PI/4,...)` **仅初值兜底**，不是运行时口径 | `WarsmashModEngine/core/src/com/etheller/warsmash/viewer5/handlers/w3x/ui/MeleeUISetupWorldFrameViewportPart1.java:219-226` / `MeleeUI.java:1521,1527-1529` / `GameCameraManager.java:153-155` / `WarsmashModEngine/core/src/com/etheller/warsmash/viewer5/Scene.java:71-73` / `docs/references/UPSTREAM.md` 矩阵 T4（:109） |
| C2 | **本项目内容区 aspect 契约一致、不改**：`ViewportLayout` 内容区 aspect 2.505 与 Warsmash 约 2.34 仅差 7%；主 `openspec/specs/wc3-viewport-parity/spec.md:27` 的内容区视区与底部 HUD 构图 requirement 已按扣除 HUD 的矩形计算 `aspect`，本 change MUST NOT 改写 | 主 `openspec/specs/wc3-viewport-parity/spec.md:25-27` / C1 / `docs/references/UPSTREAM.md` 矩阵 T4（:109）/ T5（:110） |
| C3 | **垂直 FOV 全角语义与 35°**：`f=1/tan(fovy/2)`、`M11=f` 为垂直全角透视；`Camera.java` 原样传入；`GameCameraManager` 目标 `toRadians(cameraPreset.getFov()/2)`，`getFov()` 来自 `miscData.get("Camera")` 的 `FOV` 字段。故生效垂直全角 = `FOV/2` 度 = **35°**；数据源 `FOV=70` 属 MPQ 派生数值、不入库 | `WarsmashModEngine/core/src/com/etheller/warsmash/util/RenderMathUtils.java:168-176` / `viewer5/Camera.java:113-122,244-247` / `GameCameraManager.java:119-121` / `WarsmashGdxMapScreen.java:127-128` / `docs/references/UPSTREAM.md:92`（派生数据不提交）/ 矩阵 T4（:109） |
| C4 | **角度已一致**：`toRadians(rotation-90)=0`（水平角 0）、`toRadians(aoa-270)=34°`（俯角 56°）、`Math.max(1200, Distance)` 与 NearZ / FarZ；`worldUp=(0,0,1)`；`face()` 为 `setToLookAt`。本项目俯角 56°、真窗口水平角 0，无需在角度上对齐 | `WarsmashModEngine/core/src/com/etheller/warsmash/.../GameCameraManager.java:103/:109/:52` / `CameraManager.java`（`worldUp`） / `viewer5/Camera.java:213-218` / 主 `openspec/specs/wc3-viewport-parity/spec.md:11-13` |
| C5 | **godot 50° 不是经典事实**：50° 是试验值 / 视觉校准起点，明载「尚未完成指定版本实机校准，不宣称 1:1 复刻」，不得当经典结论；本项目 `CAMERA_VERTICAL_FOV_DEGREES=50.0` 属表现层 `[待核]` 拍板值 | `godot_warcraft3/docs/design/game/CAMERA_TRIAL.md:3,7` / `godot_warcraft3/apps/game/client/camera/rts_camera.gd:39-40,98` / `crates/w3-render/src/gpu/mod.rs:60-61` / `docs/references/UPSTREAM.md` 矩阵 T5（:110） |
| C6 | **billboard 语义与本次 FOV 解耦**：Warsmash 在 dirty 时按 `inverseRotation` 重算 7 个 `billboardedVectors`，`SkeletalNode` 三分支取 `camera.billboardedVectors[6]` 求 `atan2` 后落在**骨骼节点局部旋转**，不落在投影矩阵 / 视口；本项目现为装配期把整棵树后仰，方向不同，属**已知限制 / 后续 change**，本 change 不做 | `WarsmashModEngine/core/src/com/etheller/warsmash/viewer5/Camera.java:241-244,280-283` / `viewer5/SkeletalNode.java:134-200` / `crates/w3-client/src/model_assembly.rs`（`face_opening_camera`） / `docs/references/UPSTREAM.md` 矩阵 T4（:109） |
| C7 | **离屏 A-B 证据与主因判定**：项目水平视野 ∝ `eye_span × tan(fovy/2) × aspect` ≈ Warsmash 的 **1.79 倍**（FOV 1.48、眼距 1.13、aspect 1.07），主因 FOV；FOV 单独改 35° 会因 `MODEL_DISPLAY_SCALE=2` / `TILE_REPEAT_WORLD=8` 等尺度参数与 Warsmash 不同而**过度放大、纹理显粗**，故 MUST **联动调眼距 / 模型 / 纹理尺度**而非只改一个常量。四张 A-B 图均留本机 `target/`、不入库 | 本机 `target/probe_true_window.png` / `probe_fov50_window.png` / `probe_fov35_content.png` / `probe_warsmash_fov35.png` 的 `render_probe` 离屏命令输出（非仓库文件，由人工核对）/ `crates/w3-render/src/gpu/mod.rs:61,66,119-120,444` / `crates/w3-render/src/model_geometry.rs:35` / `crates/w3-render/src/scene.rs:425` / `crates/w3-client/examples/render_probe.rs` |
| C8 | **矩阵命中与参考边界**：T5 主（`godot_warcraft3`，MIT）、T4 语义权威（`WarsmashModEngine`，**AGPLv3 仅借鉴语义、禁止复制代码**）；T3 / T4 / T5 MUST NOT 参考 `ConcordRTS`；`vera20k` / `rts_kernel_cs` 在此主题不作事实来源。**矩阵 T4 第四列缺 `viewer5/` 属路径缺口**，如实登记、不臆造 | `docs/references/UPSTREAM.md:109`（T4）/ `:110`（T5）/ `:114`（交叉参考注记）/ `:118-122`（触发时机）/ `docs/decisions/0001-license.md`（ADR 0001 复核点）/ `openspec/config.yaml` 的 `rules.design` |
| C9 | **确定性 / 资产 / 版本边界**：`w3-core` 零改动、零新增权威状态，不进状态哈希 / 快照 / `first_difference()`，`SNAPSHOT_VERSION` 不变、golden hash 不变、**零版本号 bump**；零资产入库、零 MPQ 派生数据、数据源 `FOV=70` 不入库；相机 / 布局为只读派生、不触碰网络载荷与 lockstep 命令帧 | 主 `openspec/specs/wc3-viewport-parity/spec.md:39-51` / `docs/decisions/0002-determinism.md`（ADR 0002 §1 / §5）/ `docs/decisions/0005-protobuf-payload.md`（ADR 0005）/ `docs/references/UPSTREAM.md:92` / `CODEBUDDY.md §5` / §6 |
| C10 | **规格门 fail-closed**：`status: pending` 时 `tools/scripts/verify_all.py::spec_gate_check()` 判 `invalid spec gate status` 令门禁变红，是重走规格门的正确信号；本阶段不绕过 / 不改门禁 / 不冒充 `approved` / **不回填指纹** / 不 self-approve / 不由实现方自行放行 | `tools/scripts/verify_all.py:207-246`（`spec_gate_check`）/ `:143-166`（`decision_memo_check`）/ `openspec/decision-memo.template.md:14` / `CODEBUDDY.md §8`（规格门由人拍板）与 §9（规格锁定与重审） |
| C11 | **更正前提（不冒充全程正确）**：此前用户曾拍板「走规格门改视口（整窗 aspect）」，该结论基于把 `viewer5/Scene.java:72` 的整窗 `perspective(PI/4,...)` 初值当运行时口径的**误读**；已由 `reference-researcher` 更正为 C1（扣除 HUD 的内容区），并由用户重新拍板 P1 取代 | C1 诸锚（尤其 `viewer5/Scene.java:71-73` vs `MeleeUISetupWorldFrameViewportPart1.java:219-226`）/ `reference-researcher` 更正报告与用户 2026-12-12 `AskUserQuestion` 重新拍板（非仓库文件，由人工核对） |

**归因声明**：C9 的确定性 / 只读表现层 / 零资产硬门禁出处是**本项目** ADR 0001 / 0002 / 0005 与 `CODEBUDDY.md §5 / §6`、主 `wc3-viewport-parity/spec.md`，不冒充参考项目结论；C7 的 1.79 倍与联动尺度结论来自本机离屏 A-B 命令输出与本项目已落盘常量逐锚核实。凡参考项目来源的约束（C1 / C3 / C4 / C5 / C6 / C8）锚均指向 `UPSTREAM.md` 矩阵条目或参考项目内可核验路径。**不得据本 change 声称跨平台确定性有新验证**（ADR 0002 复核记录：macOS / ARM64 / 其它 rustc 仍待验证）。

## 拍板决策（含被否备选与理由）

- **P1 用户 2026-12-12 经 `AskUserQuestion` 明确拍板「按 FOV 走规格门（推荐）」**：**不改 aspect 契约**，改为修订 `openspec/specs/wc3-viewport-parity/spec.md` 的垂直 FOV 区间判据（现 50°–70°，`godot` 试验值 50° 为当前拍板值）使其允许 **35°**，并**联动调眼距 / 模型 / 纹理尺度**；附 Warsmash 源码锚与离屏 A-B 证据，四件套同步后重走规格门。锚：**本会话用户消息 / leader 转达（非仓库文件，由人工核对）**，依 `openspec/decision-memo.template.md` 三分判据第 3 类，仓库内无可核验 `file:line` 锚，**不冒充已落库文档**；事实依据 C1–C8，落地 `proposal.md` / `specs/wc3-viewport-parity/spec.md` / `design.md`「## 参考项目对照」/ `tasks.md`。被否备选：
  - **①「走规格门改视口（整窗 aspect）」** → 前提为 C11 的误读，已由 `reference-researcher` 更正并由本次拍板取代；改整窗 aspect 会破坏 C2 的内容区契约。
  - **②「只改一个 FOV 常量到 35°、不动其它尺度」** → C7 离屏 A-B 证明会因 `MODEL_DISPLAY_SCALE=2` / `TILE_REPEAT_WORLD=8` 与 Warsmash 不同而过度放大、纹理显粗。
  - **③「改 `wc3-viewport-parity/spec.md:27` 内容区 aspect / HUD 构图契约」** → C1 / C2 证明契约已一致、仅差 7%。
- **P2 更正登记（如实、不冒充全程正确）**：用户此前「走规格门改视口（整窗 aspect）」拍板基于把 `Scene.java:72` 初值当运行时口径的误读；`reference-researcher` 两轮更正为 C1，用户经 `AskUserQuestion` 重新拍板 P1 取代。该更正 MUST 同时作为承重约束（C11）与被否方向台账（R1）登记，不静默抹去。锚 C11。

## 被否方向台账

- **R1 走规格门改视口（整窗 aspect）** → 否决：C1 / C11 证伪其前提、P1 取代；若前提后续变化 MUST 整体重估，不沿用旧否决。锚 `design.md` D1 / C11 / P2。
- **R2 只改 FOV 常量到 35°、不联动眼距 / 模型 / 纹理尺度** → 否决：C7。锚 `design.md` D2。
- **R3 改写 `wc3-viewport-parity/spec.md:27` 内容区视区与底部 HUD 构图 requirement、或改另外两条 requirement** → 否决：C1 / C2 / 本次 Capabilities 仅列一条 Modified Capability。锚 `proposal.md`「## Capabilities」。
- **R4 本期实现 Warsmash billboard 骨骼节点局部旋转语义 / 装配期后仰对齐** → 否决：C6，与本次 FOV 解耦、属**已知限制 / 后续 change**。锚 `design.md` Non-Goals / Risks。
- **R5 把 `godot` 50° 试验值当经典事实、或把数据源 `FOV=70` MPQ 派生数值写入仓库** → 否决：C3 / C5 / ADR 0001。锚 `design.md` D1 /「## 参考项目对照」。
- **R6 复制 `WarsmashModEngine` AGPLv3 代码、以 `ConcordRTS` 作 T3/T4/T5 参考、以 `vera20k` / `rts_kernel_cs` 作本主题事实来源、或凭记忆断言「WC3 是这样」** → 否决：C8 / `UPSTREAM.md:114` / ADR 0001。锚 `design.md`「## 参考项目对照」。
- **R7 用离屏 A-B 截图冒充真窗口人工验收、或把规格门写成 `approved` / 回填指纹 / self-approve / 绕过 `spec_gate_check()` 让 pending 变绿** → 否决：C10 / `CODEBUDDY.md §9`。锚本文件「## 规格门」。

## 待确认项（如实标注，不冒充已拍板）

> 规格门批准条目已由 2026-12-12 用户拍板与本文件「## 规格门」批准记录取代，保留台账以免误读为仍待拍板；其余条目（真窗口人工观感验收 / `[待核]` 常量 / 矩阵 T4 路径缺口 / 离屏 A-B 图）保持如实待确认，不因本次批准被裁定。

- **规格门重走批准拍板（已拍板，台账留存）** → **2026-12-12 用户经 `AskUserQuestion` 明确拍板「批准（推荐）」**，`critic` 规格门报告结论「有条件通过｜blocker = 0｜residual = 5」；本文件「## 规格门」已按 `openspec/decision-memo.template.md:55-61` 与 p17 / p24 先例回填 `status: approved` / `fingerprint` / `approved_by` / `date` / `reason`，指纹由 `python tools/scripts/verify_all.py --fingerprint fix-classic-viewport-aspect` 实算一致。非 AI self-approve、非沉默授权、非绕过 `spec_gate_check()` 让 pending 变绿；成文期「本阶段不回填指纹 / 不写成 `approved`」措辞属 `status: pending` 阶段口径，已由本次批准记录取代、字面失效，按 p17 先例只在此登记、不改四件套正文。5 条 residual 逐条承接、不冒充已解决。锚本文件「## 规格门」/ C10 / `CODEBUDDY.md §8 / §9` / `openspec/decision-memo.template.md:14`。
- **真窗口人工观感验收**（FOV 35° + 联动尺度后是否达到经典观感）→ 待人工，清单一律「待人工 / 不标通过」，离屏 A-B / CPU 回归不冒充已达成（C7 / `WC3-MELEE-RULES.md §14` 的人工清单边界同理适用）。
- **35° 与联动尺度的最终表现层常量值** → `[待核]` 视觉 oracle，由人拍板后写入具名常量，不冒充已核实经典事实（C3 / C5 / 主 `wc3-viewport-parity/spec.md:13`）。
- **矩阵 T4 第四列 `viewer5/` 路径缺口** → 本 change 只写 `openspec/`、不改 `docs/references/UPSTREAM.md`，由 `docs-owner` 后续独立 change 收口；本轮以参考项目内可核验路径锚补齐事实（C8），不臆造矩阵条目。
- **离屏 A-B 图与真窗口截图**均留本机 `target/`、不入库；其可核验性由人工核对，不存在仓库内 `file:line` 锚（C7）。
- **本机统一门禁与 CI 双平台裁决（已按返工更新）** → 第一轮本机 `verify_all.py` 因 wgpu / `gpu_headless` 合成顶点流崩溃未过（`VERIFY_EXIT=1` / `Verification FAILED`，环境波动、非代码回归）；**本轮返工后全量 `python tools/scripts/verify_all.py` 已 `Verification OK`、`VERIFY_EXIT=0`、本机 0xc0000005 波动未复现**，「本机 GPU 门禁未过 / 不冒充 `Verification OK`」表述已失效（见「## critic 代码门 / apply 执行登记」）。**CI Windows / Linux 双平台门禁仍待人工 push 后由 CI 给出**，本机全绿不冒充 CI 通过（C7 / `CODEBUDDY.md §4 / §9`）。
- **4% 边距常量的元断言锁定（critic 代码门 residual ②）** → `pad = height*0.04` 常量本身未被元断言锁定，由后续独立 change 补；本 change 只写 `openspec/`、不冒充已解决。锚 `crates/w3-client/tests/playable_assets_regression.rs:424-442` /「## critic 代码门 / apply 执行登记」。

## 停止条件（追加阶段 / 归档前）

1. C1–C11 逐条仍有证据锚、无一条被本轮改动证伪；参考项目来源的锚仍指向 `UPSTREAM.md` 矩阵条目或参考项目内路径；C11 更正与 R1 被否方向如实登记、不冒充全程正确。
2. 待确认项清空或显式豁免；规格门由用户重走批准、`status: approved`、新真值指纹回填，`verify_all.py::spec_gate_check()` 不报失配；不以沉默当授权、不 self-approve。
3. 四件套一致性按 `CODEBUDDY.md §8` 回查：proposal 的 Scope ↔ specs 的 `#### Scenario:` ↔ design 的 alternatives /「## 参考项目对照」↔ tasks 步骤互不打架；`openspec validate fix-classic-viewport-aspect --strict` 通过、`python tools/scripts/check_encoding.py` 全绿、指纹由 `python tools/scripts/verify_all.py --fingerprint fix-classic-viewport-aspect` 如实记录（批准态指纹已回填「## 规格门」、本轮复算一致）；**本轮返工后全量门禁 `Verification OK` / `VERIFY_EXIT=0`、`spec gate OK`，CI 双平台仍待人工 push**，见「## critic 代码门 / apply 执行登记」。
4. 真窗口人工清单未逐项勾选前不得归档；GPU 端真实画面未验证项、无证据项如实标注未执行、不冒充通过、不提供替代（C7 / R7）。
5. 归档时：delta 合并去向（仅 `wc3-viewport-parity` 一条 MODIFIED Requirement）、未勾任务原因、已知限制承接（billboard 语义、矩阵 T4 路径缺口、真窗口人工验收未执行、`[待核]` 常量）如实登记；主 `openspec/specs/` 是否变化据实说明。
6. 人工边界（非待拍板，仅登记）：本地 commit 由 AI（中文描述 + Conventional Commits 英文 type 前缀）；push / fetch / pull / clone 及任何远端同步、真窗口人工验收、归档人工独占（`CODEBUDDY.md §4 / §10`）。**apply 与第一轮 critic 代码门「有条件通过｜blocker = 0｜residual = 5」已出；实施返工本地中文提交 `8ba0ae7` 已落地（`tasks.md` 3.4 已勾 `[x]`），新 critic 代码门「有条件通过｜blocker 0｜residual 4」已出、residual 1 要求的返工登记已在「## critic 代码门 / apply 执行登记」兑现**（4 条 residual 逐条承接、不冒充已解决；CI 双平台待人工 push）；本轮 `spec-steward` 只写 `openspec/`、不改 `crates/` / CI / 工具脚本、不改四件套正文、不 archive。

## 规则文档同步

- **结论：无需同步 `docs/references/WC3-MELEE-RULES.md`。** 本 change 是**非玩法表现层 change**（相机垂直 FOV 区间判据与视野尺度判据），不实现、不修订、不新增任何 `R-x.y` 玩法规则，故不触及该文的 `R-x.y` 实现状态、§13.7 现状（开发夹具期键位与画面差距登记）、§15 变更记录、附录「规则 → 实现覆盖对照」与参考项目数量；`design.md` / `proposal.md` / `specs` / `tasks` 通篇不引用规则编号，非玩法 change 的「规则文档同步核对」结论以本小节为准。
- 依据：`docs/references/WC3-MELEE-RULES.md §14` 第 5 条（玩法 change 收尾才需给结论并更新附录 / §15）、`openspec/config.yaml` 的 `rules.proposal`（玩法 change MUST 引用 `R-x.y` 与范围 S1–S6）、`tools/scripts/verify_all.py::rule_doc_sync_check()`（仅对 `status: approved` 且 `design.md` 引用规则编号的玩法 change 做结构门禁，`pending` / 非玩法 change 豁免）；主 `openspec/specs/wc3-viewport-parity/spec.md:7` 自述「本 capability 为表现层观感契约，不引入 `WC3-MELEE-RULES.md` 的 `R-x.y` 玩法规则断言」。
- `tools/scripts/verify_all.py::rule_doc_sync_check()` 只做结构存在性校验，结论真实性由 `critic` 清单第 13 项复核；本结论不把「design 引用规则编号」冒充「规则已实现」，真窗口人工清单仍「待人工 / 不标通过」。

## critic 代码门 / apply 执行登记

> 取料纪律：本节只登记 apply 实施与 critic 代码门的事实，不改四件套正文一个字（`decision-memo.md` 不在 `tools/scripts/verify_all.py::spec_artifact_fingerprint()` 集合内，补充不解锁规格）；本机 `target/*.log` / `target/probe_*.png` / 真窗口截图为 gitignored 本机产物、非仓库文件，可核验性由人工核对，不存在仓库内 `file:line` 锚（C7 / R7 同理）。以下按命令输出如实登记「全绿 / 未过」，不冒充通过。
> 口径更新（2026-12-13）：本节第一轮登记已由**实施返工**本地提交 `8ba0ae7`（`fix: 收窄开局农民偏移并给联机镜头补同源取景 pad`）与新 critic 代码门「**有条件通过｜blocker 0｜residual 4**」订正。旧条目中「≥4 完整可见 + 1% 边距」判据放宽属已知限制、代码门「residual = 5」、「本机统一门禁未过 / 不冒充 `Verification OK`」等表述**已被本次返工取代或按实际情况更新**，只作台账保留并显式标注失效，不与现码矛盾；residual 1 要求的返工登记即下方「实施返工登记（`8ba0ae7`）」。

### 第一轮 apply / critic 代码门（台账，部分口径已被返工取代）

- **代码门结论（第一轮）**：`critic` 代码门（全清单）原结论「**有条件通过｜blocker = 0｜residual = 5**」，要求兑现 residual 1–4 的登记后方可本地中文提交；该结论与 5 条 residual 已由返工后代码门「**有条件通过｜blocker 0｜residual 4**」取代，逐条承接口径见「实施返工登记（`8ba0ae7`）」，均不冒充已解决：
  - **判据放宽 / 外围实体可见性（已被返工推翻，仅台账留存）**：原登记 `crates/w3-client/tests/playable_assets_regression.rs:405` 边距判据由「6 实体全在内容区 4% 边距」放宽为「≥4 完整可见 + 1% 正边距」、把外围开局实体出画记为已知限制归真窗口人工验收（4.x）；**该放宽已由 `8ba0ae7` 恢复「6 盒全落内容区 4% 边距」严格判据取代**，是把缺陷放行的口径、不再成立，不作为现码结论。锚 `crates/w3-client/tests/playable_assets_regression.rs:419-455` / 下方「实施返工登记（`8ba0ae7`）」/ `tasks.md` 4.1。
  - **口径误导（后续 change 订正）**：`crates/w3-client/src/melee/lan_start_tests.rs:32` 与 `crates/w3-client/src/melee/setup.rs:53` 仍写「总放大 = 2 / 放大 2×」，与最终 `MODEL_DISPLAY_SCALE=1.2` 联动尺度口径不一致，属注释 / 测试口径误导，**由后续独立 change 订正**，本 change 不改（只写 `openspec/`）。锚 `crates/w3-client/src/melee/lan_start_tests.rs:32` / `setup.rs:53` / `crates/w3-render/src/model_geometry.rs:39,54-55`。
  - 其余 residual 承接口径与「## 规格门」`reason`、本纪要「待确认项」/「停止条件」一致：逐条记为待确认项 / 已知限制 / 真窗口人工验收，不冒充已解决、不标通过。

- **本机统一门禁（第一轮口径已被返工更新）**：第一轮实跑 `python tools/scripts/verify_all.py` → `VERIFY_EXIT=1`、`[fail] cargo test: exit 3221226356`、`Verification FAILED`；`CARGO_BUILD_JOBS=1 python tools/scripts/verify_all.py` → `[fail] cargo test: exit 3221225477`（0xc0000005，本机 wgpu / `crates/w3-render/tests/gpu_headless.rs` 合成顶点流崩溃），日志留 gitignored 本机 `target/gate_code_door.log` / `target/gate_code_door_low.log`、不入库。**「本机 GPU 门禁未过、CI 双平台为最终裁决、不冒充 `Verification OK`」已按本轮实际情况更新**：返工后全量门禁 `Verification OK` / `VERIFY_EXIT=0`、本机 wgpu 0xc0000005 波动未复现（见「实施返工登记（`8ba0ae7`）」自测证据）；CI 双平台仍待人工 push，不由本轮本机全绿冒充 CI 已过。锚 `target/gate_verify_final.log` / `CODEBUDDY.md §4 / §9`。
  - 同时如实登记已绿项：`CARGO_BUILD_JOBS=1 cargo test --workspace -j 1` 为 **117 组 `test result: ok`**；`cargo test -p w3-core --test determinism` **34 绿**；`cargo fmt --all -- --check`、`python tools/scripts/check_encoding.py`（805）、`check_source_conventions.py`（304）、`check_code_budget.py`、`openspec validate fix-classic-viewport-aspect --strict`、`spec gate OK`、`rule doc sync OK`、资产扫描、提交信息检查均全绿；`python tools/scripts/verify_all.py --fingerprint fix-classic-viewport-aspect` 实算 `f48c8aea…c7c3` 与批准态一致（见「## 规格门」）。
  - **第一轮结论（已被返工更新）**：当时本机 GPU 门禁未过属环境波动、非代码回归，以 CI Windows / Linux 双平台跑同一 `python tools/scripts/verify_all.py` 入口为最终裁决（`CODEBUDDY.md §4 / §9`）；本轮返工后本机全量门禁已 `Verification OK`、`VERIFY_EXIT=0`，该「不冒充 `Verification OK`」的口径不再是现码结论（但仍不据本机结果声称跨平台确定性有新变化，ADR 0002 / C9）。

- **apply 实施证据（`client-owner`，第一轮；常量与公式本轮返工未改）**：最终常量 `CAMERA_VERTICAL_FOV_DEGREES=35.0`（FOV 35°）、`CAMERA_EYE_SPAN_RATIO=1.45`、`MODEL_DISPLAY_SCALE=1.2`、`TILE_REPEAT_WORLD=4.0`，**均 `[待核]` 视觉 oracle**、不冒充已核实经典事实（C3 / C5 / 本纪要「待确认项」）；新增 `camera_visible_width` **唯一公式**（`crates/w3-render/src/gpu/mod.rs:145`），`ScreenProjection` 与 `Camera::matrix` 仍由同一组具名常量构造、不出现第二套投影口径；回归 `fov35_lower_bound_and_linkage_scales_keep_classic_field_of_view`（`crates/w3-render/src/scene_tests.rs:682`，**四判据 + 5 缺陷态注入**）；改坏验红 `target/defect_fov50.log`（3 红）、`target/defect_legacy_scales.log`（2 红）、`target/defect_restored.log`（68 绿）为 `CODEBUDDY.md §5` 形态①/② 的 A-B 对照证据；离屏 A-B `target/probe_fov35_formal.png` 等留本机、不入库（C7 / R7）。锚 `crates/w3-render/src/gpu/mod.rs:66,75,145` / `model_geometry.rs:39` / `scene.rs:423` / `scene_tests.rs:682` 与上述本机日志（命令输出，人工核对）。

### 实施返工登记（`8ba0ae7` / critic 代码门「有条件通过｜blocker 0｜residual 4」）

- **返工根因（真窗口证据 + 代码口径）**：用户真窗口截图 `target/Snipaste_2026-12-13_15-19-45.png` **看不到 5 个农民**。逐锚核实：① `WORKER_OFFSETS` 旧 raw `1280~2048` 经 `COORDINATE_DIVISOR=64` 投影为 **20~32 世界单位（10~16 tile）**，远超经典开局 **3~5 tile** 量级，大半农民超出约 21 世界单位的水平视野半宽；② 联机 `SeatPlan::camera_pan` 原返回纯 `sloc` 落点**无取景 pad**（`start_locations::opening_pan()` 的 pad 只用于单机夹具），两席焦点与夹具不同源；且上一轮把 `playable_assets_regression` 的「6 实体完整入镜」判据放宽为「≥4 完整可见 + 1% 边距」，等于把该缺陷放行。锚 `crates/w3-client/src/melee/lan_start.rs:60-73` / `lan_seats.rs:206-225` / `start_locations.rs:56` / `crates/w3-client/tests/playable_assets_regression.rs:419-424` / `target/Snipaste_2026-12-13_15-19-45.png`（本机截图，人工核对）/ 本纪要「待确认项」。
- **返工内容（本地提交 `8ba0ae7`，`client-owner`）**：
  - `WORKER_OFFSETS` 收窄为 `(384,-192),(384,0),(384,192),(640,-192),(640,192)`，即世界 `(6,-3),(6,0),(6,3),(10,-3),(10,3)`（相对主城 3–5 tile）；锚 `crates/w3-client/src/melee/lan_start.rs:72-73`。
  - 取景 pad `[3,0]` 抽成单点派生 `lan_start::opening_view_pad()`（同一 `WORKER_OFFSETS` 簇中心 `/COORDINATE_DIVISOR/2`，即 `/64/2`），`start_locations::opening_pan()` 与 `SeatPlan::camera_pan(seat)` **共用同一来源**、不写死第二套焦点偏移；真窗口焦点 `-81,46 → -78,46`。锚 `crates/w3-client/src/melee/lan_start.rs:77-93` / `lan_seats.rs:29,208-225` / `start_locations.rs:56` / `crates/w3-client/src/camera.rs:34-40`。
  - 重标保守半跨度 `WORKER_HALF_EXTENT=(2,1)` / `HALL_HALF_EXTENT=(4,4)`（当前 `MODEL_DISPLAY_SCALE=1.2`；旧 `(3,2)` / `(6,6)` 是 `=2` 时代量测、随 FOV 联动失效），同步 `offset_world_centers`、axis D1 落点判据与同源取景断言。锚 `crates/w3-client/src/melee/lan_start_tests.rs:29-42,678-680` / `axis_alignment_tests.rs:512,532,592-611`。
  - **恢复「6 盒全落内容区 4% 边距」严格判据**：`pad = height*0.04`、6 个实体屏幕盒逐一 `fits`、`fully_visible == 6`，补**越界盒元断言**（`pad_must_stay_positive` / `edge_box_must_fail`，防重标退化成恒真），并补 `yaw=0` 联机真窗口相机（`set_initial_view(OPENING_ZOOM, true_window_pan)`）同判据复核；`critic` 确认 `Scene::entity_screen_boxes` 装配**动态实体**、非 `render_probe` 的静态摆放 probe，故该 CPU 屏幕盒判据能测出农民出画。锚 `crates/w3-client/tests/playable_assets_regression.rs:417-490` / `crates/w3-render/src/scene.rs:1348` / `scene_tests.rs:901,960` / `crates/w3-client/src/hud.rs:1547` / `examples/render_probe.rs:199`。

- **自测证据（`CODEBUDDY.md §5` 形态①/② 改坏验红；日志 gitignored 本机 `target/`、人工核对）**：
  - **A 旧偏移**（`target/defect_legacy_offsets.log`）→ **双红**：`opening_cluster_centers_clear_measured_model_footprints` 与 `lan_opening_models_fit_both_content_viewports` 两处 FAILED；**B `camera_pan` 无 pad**（`target/defect_camera_pan_no_pad.log`）→ D1 / 反向验证 / 同源断言红（`reverse_validation_legacy_offsets_fail_landing_criterion` 与真窗口相机判据）；**C 全局无 pad**（`target/defect_no_pad.log`）→ pad 判据红；正式态 `target/defect_formal_pass.log` 全绿。
  - 全量：`CARGO_BUILD_JOBS=1 cargo test --workspace -j 1`、`cargo test -p w3-core --test determinism`（34 绿）、`cargo fmt --all -- --check`、`python tools/scripts/check_encoding.py`（805）、`check_source_conventions.py`（304）、`check_code_budget.py`、`openspec validate fix-classic-viewport-aspect --strict`；**全量 `python tools/scripts/verify_all.py` 本次 `Verification OK`、`VERIFY_EXIT=0`**（`decision memo OK` / `spec gate OK` / `rule doc sync OK` / 资产扫描 / 提交信息检查全绿），本机 wgpu 0xc0000005 波动**未复现**，取代第一轮「本机 GPU 门禁未过」口径。锚 `target/gate_verify_final.log` / `target/defect_formal_pass.log`。
  - 确定性与合规边界：`git diff -- crates/w3-core/` 与 `Cargo.lock` 均空，三版本号 `SIM_VERSION` / `SNAPSHOT_VERSION` / `PROTOCOL_VERSION` **19/19/19 不变**（`crates/w3-core/src/snapshot.rs:159-160` / `crates/w3-net/src/packet.rs:97`）、golden hash 不变，零资产入库、零 MPQ 派生数据，纯只读表现层派生不进状态哈希 / 快照（C9 / ADR 0001 / ADR 0002）；本地提交描述中文、Conventional Commits 英文 type 前缀（`CODEBUDDY.md §3 / §4`）。

- **critic 代码门「有条件通过｜blocker 0｜residual 4」逐条承接**（不冒充已解决）：
  - **① pad 是同源一致性修复、非入镜必要条件**：residual 1 要求的返工登记即本节；critic 复核结论为全局无 pad 时「6 盒全落内容区 4% 边距」严格判据仍 ok，农民入镜**主因是 `WORKER_OFFSETS` 收窄**（20~32 → 3~5 tile 世界量级），pad 只让联机 `SeatPlan::camera_pan` 与单机夹具 `opening_pan()` 同源、消除第二套焦点偏移，不记为入镜必要条件。锚 `target/defect_no_pad.log` / `crates/w3-client/tests/playable_assets_regression.rs:417-490` / `crates/w3-client/src/melee/lan_start.rs:77-93`。
  - **② 4% 常量缺元断言锁定**：`pad = height*0.04` 的 4% 常量本身未被元断言锁定（越界盒元断言锁定的是 `fits` 判据可真可假、非 4% 数值），**由后续独立 change 补**，本 change 不改（只写 `openspec/`）；如实登记为已知限制、不冒充已解决。锚 `crates/w3-client/tests/playable_assets_regression.rs:424-442`。
  - **③ 真窗口复核仍是 fixture 地图 + CPU 屏幕盒**：恢复的严格判据与 `yaw=0` 真窗口相机复核都是 CPU 投影屏幕盒、基于 fixture 地图，**不冒充真窗口 GPU 画面人工验收**；`tasks.md` 4.1 / 4.2 仍「待人工 / 不标通过」，清单一律不标通过、不提供替代（C7 / R7 / `WC3-MELEE-RULES.md §14` 第 5 条人工清单边界同理适用）。锚 `crates/w3-client/tests/playable_assets_regression.rs:417-490` / 本纪要「待确认项」/「停止条件」第 4 条。
  - **④ CI 双平台待人工 push**：本机全量 `Verification OK` 不等于 CI 通过，`CODEBUDDY.md §4 / §9` 的 Windows / Linux 双平台 `python tools/scripts/verify_all.py` 门禁待人工 push 后由 CI 给出；push / fetch / pull / clone 属人工独占（本轮 `spec-steward` 只写 `openspec/`）。
  - 其余承接口径与「## 规格门」`reason` 一致：逐条记为待确认项 / 已知限制 / 真窗口人工验收，不冒充已解决、不标通过。

- **取代与边界声明**：此前「≥4 完整可见 + 1% 边距」判据放宽、「本机 GPU 门禁未过 / 不冒充 `Verification OK`」、第一轮代码门「residual = 5」等表述已由本次返工取代或按实际情况更新（见「口径更新」与台账标注），消除与现码矛盾；**逐帧节点 billboard 语义（`WarsmashModEngine/core/src/com/etheller/warsmash/viewer5/SkeletalNode.java:142-200` 的骨骼节点局部旋转）仍是 C6 / R4 登记的后续 change，本轮未做、不冒充已解决**；`WarsmashModEngine`（AGPLv3）仅借鉴语义、禁止复制代码（C8 / `openspec/config.yaml` 的 `rules.design`）。

- **真窗口人工清单 4.x 仍「待人工 / 不标通过」**：不以离屏 A-B 截图、CPU 屏幕盒回归或 `yaw=0` 相机复核代替真窗口观感验收，CI MUST NOT 声称已验证 GPU 或真实画面（`tasks.md` 4.1 / 4.2、本纪要「待确认项」/「停止条件」第 4 条 / `WC3-MELEE-RULES.md §14` 第 5 条人工清单边界同理适用）；本轮返工本地中文提交 `8ba0ae7` 已落地（`tasks.md` 3.4 已勾 `[x]`），4.x 保持 `- [ ]`。

- **指纹与规格锁定**：本小节与 `tasks.md` 复选框翻转均不改四件套正文（`spec_artifact_fingerprint()` 对 `tasks.md` 做复选框归一化），指纹仍 `f48c8aea…c7c3`、`spec gate OK`；「## 规格门」5 字段不动、仍是末尾唯一以该前缀开头的小节（`memo_section_body()` 按前缀匹配、`status` 以规格门小节为准）。

## 规格门

- status: approved
- fingerprint: f48c8aea9c8d7540d89c84697e63983882276116e7e4dcb1930d94ca7e7ac7c3
- approved_by: 用户（2026-12-12 经 AskUserQuestion 拍板「批准（推荐）」；critic 规格门「有条件通过、blocker 0、residual 5」；非 AI self-approve、非沉默授权）
- date: 2026-12-12
- reason: 用户 2026-12-12 经 `AskUserQuestion` 明确拍板「批准（推荐）」，`critic` 规格门报告「有条件通过｜blocker = 0｜residual = 5」，规格门由人拍板、AI 不 self-approve（`CODEBUDDY.md §8 / §9`）；四件套按 `CODEBUDDY.md §8` 一次成文同步回查一致（proposal 的 Scope ↔ specs 的 `#### Scenario:` ↔ design 的 alternatives 与「## 参考项目对照」↔ tasks 步骤互不打架），`openspec validate fix-classic-viewport-aspect --strict` 与 `python tools/scripts/check_encoding.py` 通过，指纹由 `python tools/scripts/verify_all.py --fingerprint fix-classic-viewport-aspect` 实算一致；参考项目对照 T5 主（`godot_warcraft3`，MIT）与 T4 语义权威（`WarsmashModEngine`，**AGPLv3 仅借鉴语义、禁止复制代码**）逐条落 `design.md`「## 参考项目对照」并如实登记 T4 路径缺口、不臆造；C11 更正前提（`Scene.java:72` 整窗初值误读）已在承重约束 / P2 / R1 与本纪要如实登记、不冒充全程正确；5 条 residual 逐条承接为「待确认项」/ 已知限制 / 真窗口人工验收，不冒充已解决、不标通过。此后改任一四件套 artifact 即视为规格解锁，MUST 按 `CODEBUDDY.md §8` 同步回查其余三份并**重走规格门**（重新出 `critic` 报告、重新由人拍板），不得由实现方自行放行。

说明：本次批准记录由 `spec-steward` 在用户 2026-12-12 经 `AskUserQuestion` 明确拍板后回填，字段格式依 `openspec/decision-memo.template.md:55-61` 与 p17 / p24 先例；`decision-memo.md` 不在 `tools/scripts/verify_all.py::spec_artifact_fingerprint()` 集合内，回填不自指死锁、不改四件套正文一个字。此前 `status: pending` 阶段的 `invalid spec gate status 'pending'` 属预期 fail-closed 信号、如实登记、从未绕过。C10 / R7 /「停止条件」第 3 条中「本阶段不回填指纹 / 不写成 approved / 不绕过门禁」均为 `pending` 成文期口径，针对「未经人拍板即自行放行」；批准后的合规回填不属其禁止情形，按 p17 先例保留台账、只在此登记其字面失效（订正四件套正文会改变指纹并触发 `CODEBUDDY.md §8` 解锁）。`spec_gate_check()` 现以 `status: approved` + 四件套指纹一致放行，指纹失配即 fail-closed 判定规格解锁；真窗口人工观感验收 / `[待核]` 常量 / 矩阵 T4 路径缺口 / 离屏 A-B 图仍待人工或后续 change，不标通过、不声称全平台确定性有新验证（ADR 0002）。
