# 决策纪要 — `align-opening-camera-focus-frame`

> 取料纪律：基于 VM 工作区 artifacts、用户 2026-12-15 明确拍板「虚拟机内梳理绝对焦点相对平移口径差立项」与上一轮 `client-owner` 实施报告的越界发现，以及本轮在 VM 内的逐锚只读复核。「拍板」项须有明确记载，找不到的一律进「待确认项」，**不把 AI 事后归纳写成「用户已确认」**，不拿沉默当授权。
> 合规边界：纯文档，不进 FNV-1a 状态哈希、不进 `SNAPSHOT_VERSION` 定义的快照、不含任何资产（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。本轮只在 VM 工作区立项，主机零写入。
> 锚缩写：`W/` = `WarsmashModEngine/core/src/com/etheller/warsmash/`；固定提交与本地 HEAD 口径差 **`[待核]`**（critic 实测本机 Warsmash HEAD `6dac6537` ≠ 纪要 `19b59bd6`，固定提交行号亦未复核，一律不写死任一为已核）。参考项目 / 资产侧来源的约束锚 MUST 指向 `docs/references/UPSTREAM.md` 矩阵条目或参考项目内可核验路径。
> 归属声明：参考对照结论**复用上一轮 `converge-classic-camera-and-facing` 的 `design.md`「## 参考项目对照」与本轮 VM 逐锚复核**，不冒充本会话重新委派 `reference-researcher` 产出新报告。矩阵命中 **T4 主 / T3 / T5 / T1 / T6 边界 / T2 排除 / T7 排除**。本 change 走规格门、`status: pending` 由人拍板。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | **用户拍板原文与边界**：2026-12-15 用户明确「虚拟机内梳理绝对焦点相对平移口径差立项」，承接上一轮 `converge-classic-camera-and-facing` apply 批次报告中 `client-owner` 的越界发现（「`SeatPlan::camera_pan` / `opening_pan()` 产出绝对世界焦点，而 `Camera::eye_and_target` 把 `pan` 当作相对地形中心的平移」，建议单独立项）。目标为**先梳理取证结论与修正方案规格**，实施 `apply` 属规格门批准后的后续批次、本轮不写实现代码；且明确「虚拟机内」，编译 / 门禁一律在 VM 执行 | 本会话用户消息（用户明确拍板，非仓库文件、由人工核对）；上一轮 `client-owner` 实施报告（会话内、由人工核对）；落地 `proposal.md`「## Why」/「## Scope」、`design.md` Context / D1 / `tasks.md` 组 1 |
| C2 | **绝对焦点由 `sloc` 单源派生**：`opening_pan()` = `EI_SLOC_WORLD[0] + opening_view_pad()`（静态世界整数投影 `(-81,46)` + pad `[3,0]`）；`camera_pan(seat)` = `focus(seat).raw()/SCALE + pad`，两者都是「本席 `sloc` 落点 + 同一 `WORKER_OFFSETS` 簇中心之半」的**绝对世界焦点**，不是相对平移；pad 由整数派生、不新增浮点到权威状态的路径 | `crates/w3-client/src/melee/start_locations.rs:23-28,50-62` / `crates/w3-client/src/melee/lan_seats.rs:207-224` / `crates/w3-client/src/melee/lan_start.rs:72-95,104-110` / `design.md` Context |
| C3 | **相机侧 `pan` 是相对地形中心的平移**：`eye_and_target` 实开 `cx = origin[0] + columns*cell_size*0.5 + pan[0]`、`cz = origin[1] + rows*cell_size*0.5 + pan[1]`，`target=[cx,ground,cz]`；`CameraState::default()` 的 `pan=[0,0]` 与 `set_initial_view` 直接赋值进一步坐实相对语义 | `crates/w3-render/src/gpu/mod.rs:488-503` / `crates/w3-client/src/camera.rs:96-115` / `design.md` Context / D1 |
| C4 | **生产接线无换算**：`.with_local_seat(seat, seat_plan.camera_pan(seat))` → `apply_local_seat` 的 `unwrap_or(OPENING_PAN)` → `set_initial_view(OPENING_ZOOM, pan)`，把绝对焦点直接交给相对平移口径，故真窗口 `target = 地形中心 + 绝对焦点`；两路分支与每帧入口共用该接线 | `crates/w3-client/src/melee/lan_launch.rs:497` / `crates/w3-client/src/app.rs:464,471,485-491,563,1555` / `crates/w3-client/src/camera.rs:43` / `design.md` D1 |
| C5 | **既有夹具已登记并各自补偿、现有 CPU 判据不覆盖实际 target**：`focus_seat_camera` 注释明写口径差并用 `CameraAction::Pan([-center])` 换算；`focus_pan` / `entity_focus` 由 target 语义反推同一增量；真窗口侧只断言 `true_window_pan == OPENING_PAN`，6 盒 / 平面边界判据用 `state.set_opening_view()`（无换算）仍全绿；两席 `camera_pan` 同源 / 相异被锁定但未断言实际 target。**不是本轮首次发现** | `crates/w3-client/tests/p25_seat_ownership.rs:444-456` / `crates/w3-client/tests/p26_startup_derivation.rs:638-679,728-757` / `crates/w3-client/tests/playable_assets_regression.rs:372-382,493-540` / `crates/w3-client/src/melee/axis_alignment_tests.rs:564` / `crates/w3-client/src/melee/lan_seats_tests.rs:140,188-189` / `design.md` Context / D2 |
| C6 | **偏移量级与地图跨度同量级、并非可忽略残差**：`WORLD_SCALE=1/64` / `cell_size=2` / `centerOffset` 缩放到 `origin`，地图跨度约 258 世界单位；合成夹具中心约 `(128,128)`、真窗口中心约 `(1,33)`。真窗口地形中心的精确口径与偏移量级 `[待核]`、须在 VM 用真实导出数据复核，本轮只给量级结论、不冻结数值 | `crates/w3-client/src/real_map.rs:41-46,457-470` / `design.md` Context /「## Open Questions」/ 上一轮 `client-owner` 报告（会话内、由人工核对） |
| C7 | **参考对照（复用上一轮结论）与 T1–T7 边界**：T4 主 `WarsmashModEngine`（AGPLv3 只借设计语义、**不得复制代码**、不引 Java/LibGDX、引代码须按 `ADR 0001:66-73,94-99` 复核点重评；`float`+`1/20f` delta 明确不借鉴）；T3/T5 `godot_warcraft3`（MIT 单向兼容 `ADR 0001:49`，`wc3ToGltfVec3` / `CAMERA_TRIAL.md:3,7` 对照，不复制 GDScript/Godot 宿主）；T1/T6 `vera20k` 边界不变（不触 ADR 0002 六项契约、不声称跨平台确定性新验证、Section 7 仅真复制代码才进入）；T2 排除 `rts_kernel_cs` 的 `double`；T7 排除 `ConcordRTS`（`UPSTREAM.md:33,112,114`，T3/T4/T5 MUST NOT 参考、RA2/YR 不作 WC3 事实来源、README 自述不作已验证事实）。本主题上游无「绝对焦点 vs 相对平移」直接答案，按 `UPSTREAM.md:122` 登记为参考缺口、回到用户拍板、不臆造 | `docs/references/UPSTREAM.md:14,22,33,53,106-114,118-122` / `docs/decisions/0001-license.md:17,30,49,59,66-73,94-99` / `docs/decisions/0003-scope.md` / `design.md`「## 参考项目对照」 / 上一轮 `design.md`「## 参考项目对照」 |
| C8 | **ADR 0002 确定性边界与规格门 fail-closed**：纯表现层只读派生、零新增权威状态，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 定义的快照 / `first_difference()`；`w3-core` 零 diff、`SNAPSHOT_VERSION` 不变、golden hash 不变、**零版本号 bump**、零资产入库；不触碰网络载荷与 lockstep 命令帧，**ADR 0002 契约不动**、不得据本 change 声称跨平台确定性有新验证（macOS / ARM64 / 其它 rustc 仍待验证）。`status: pending` 时 `spec_gate_check()` 报 invalid status 令门禁变红，是走规格门的正确信号，不绕过 / 不改门禁 / 不冒充 `approved` / **不回填指纹** / 不 self-approve | `docs/decisions/0002-determinism.md`（ADR 0002 §1 / §5，复核记录）/ `docs/decisions/0005-protobuf-payload.md` / `CODEBUDDY.md §5 / §6 / §8 / §9` / `openspec/config.yaml:13,74` / `tools/scripts/verify_all.py:175-191,207-246,143-166` / `openspec/decision-memo.template.md:14` |
| C9 | **合规硬边界、文档知识库与移植文档同步边界**：零资产 / MPQ 派生数据入库、无 AGPLv3 代码复制 / Java / LibGDX / Netty 依赖 / 许可证变更；`docs/INDEX.md` 登记权威等级（CODEBUDDY.md / ADR / 主 `openspec/specs/` 权威层，`docs/porting/**` 为 L3 推导层、非权威）；`docs/porting/00-索引.md` 是移植知识库唯一入口，token→目录映射 `warsmash -> docs/porting/warsmash/`；新建 / 编辑 `docs/porting/**/*.md` 受 `check_porting_docs.py` 结构门禁，归档前由 `port-doc-syncer` 按 token 回写 | `docs/decisions/0001-license.md:63,66-73,85-92,94-99` / `CODEBUDDY.md §6 / §9 / §10` / `openspec/config.yaml:50-63,84-88` / `docs/porting/00-索引.md` / `tools/scripts/check_porting_docs.py`；本文件「## 移植文档同步」 |

**归因声明**：C8 的确定性 / 只读表现层硬门禁与 C9 的零资产 / 许可证边界出处是**本项目** ADR 0001 / 0002 / 0005 与 `CODEBUDDY.md §5 / §6 / §8`；C2–C6 的本项目现状逐锚核实（本轮 VM 只读复核）。凡参考项目来源的约束（C7）锚均指向 `UPSTREAM.md` 矩阵条目或参考项目内可核验路径；`WarsmashModEngine`（AGPLv3）仅借鉴语义、禁止复制代码（`openspec/config.yaml` 的 `rules.design` 硬要求）。**不得据本 change 声称跨平台确定性有新验证**。

## 拍板决策（含被否备选与理由）

- **P1 用户 2026-12-15 明确拍板「虚拟机内梳理绝对焦点相对平移口径差立项」**：为上一轮 apply 批次报告的口径差单独立项，先固化取证结论与修正方案规格、本轮不写实现代码，实施 `apply` 属规格门批准后的后续批次；且明确「虚拟机内」，编译 / 测试 / 门禁一律在 VM 执行（承接 `CODEBUDDY.md` 与用户当日新约束）。锚：**本会话用户消息（用户明确拍板，非仓库文件、由人工核对）**，依 `openspec/decision-memo.template.md` 三分判据第 3 类，仓库内无可核验 `file:line` 锚，**不冒充已落库文档**；事实依据 C1–C9，落地 `proposal.md` / 一份 delta / `design.md`「## 参考项目对照」/ `tasks.md`。被否备选：
  - **方向 A「把绝对焦点语义灌进 `Camera::eye_and_target`」** → 不推荐（保留备选）：波及所有 `CameraAction::Pan` 增量、默认相机与多入口，且 `CameraState::default()` 无地形参数；C3 / D1。
  - **方向 C「只更正文档命名 / 注释」** → 被否：`center + pan` 与绝对焦点的实际差异依然存在，属掩盖而非修正；C2–C5。
  - **方向 D「在 `SeatPlan::camera_pan` 输出侧减地形中心」** → 被否：`SeatPlan` 不持有 `TerrainMesh`、跨冻结输入边界（ADR 0004）；C2 / D1。
  - **方向 E「以眼距 / FOV / 模型尺度 / 纹理平铺尺度补偿取景焦点差」** → 被否：把口径差藏进补偿量、令框选 / 拾取出现第二套投影口径；C3 / `specs/wc3-viewport-parity/spec.md`。
  - **「直接按偏差动手改 `crates/` 再补规格」** → 被否：用户明确「先立项」、违反 `CODEBUDDY.md §8` 成文顺序与规格锁定。
  - **「未经拍板冻结方案或改玩法内核 / 复制 AGPLv3 代码 / 引 Java / LibGDX / Netty」** → 被否：C7 / C8 / C9，回到用户拍板、不臆造。
- **P2 走规格门、`status: pending` 由人拍板**：本 change 不为「小改动」写「## 省略说明」，按 `CODEBUDDY.md §8 / §9` 一次成文产四件套 + 决策纪要 + 参考对照，规格门由人拍板；AI 不 self-approve、不回填指纹（C8）。锚 C8 / 本文件「## 规格门」。
- **P3 精确复用一条既有 Modified Capability**：`wc3-viewport-parity`（开局焦点绝对坐标与相机相对平移同源换算一条 `## ADDED Requirements`）；不新建近重复 / broad catch-all capability、不改既有 requirement 正文与 Scenario；`lan-playable-window` / `playable-window-entry` / `3d-rendering` 不作 delta 去向（理由见 `proposal.md`「## Capabilities」）。锚 `openspec/specs/wc3-viewport-parity/spec.md` / `openspec list --specs` 输出。
- **P4 合规硬边界按 C9 落地**：四件套与纪要只给「证据锚 + 语义结论」，零资产入库、证据文件不入库、`git status --short` 与 `asset scan` 无资产，不复制 AGPLv3 代码、不引入 Java / LibGDX / Netty 依赖、不改许可证。锚 `proposal.md`「## What Changes」/「## Impact」、`design.md` D1 / Non-Goals、`tasks.md` 1.4。

## 被否方向台账

> 口径说明：台账用「方向 A/B/C…」而非旧式数字编号形式，避免命中 `tools/scripts/verify_all.py:40` 的 `RULE_REF_PATTERN` 在 approved 后误触发玩法 change 的「规则文档同步」结构检查（前几个 change 的已知知情项）；本 change 非玩法、不引规则编号。

- **方向 A 改 `Camera::eye_and_target` 为绝对焦点语义** → 不推荐（保留备选）：C3 / D1。锚 `crates/w3-render/src/gpu/mod.rs:488-503`。若前提后续变化 MUST 整体重估，不沿用旧否决。
- **方向 C 只更正文档命名 / 注释** → 否决：C2–C5。锚 `crates/w3-client/tests/p25_seat_ownership.rs:444-456`。
- **方向 D 在 `SeatPlan::camera_pan` 输出侧减地形中心** → 否决：C2 / ADR 0004。锚 `crates/w3-client/src/melee/lan_seats.rs:207-224`。
- **方向 E 以眼距 / FOV / 尺度补偿取景焦点差** → 否决：C3 / 唯一接缝。锚 `specs/wc3-viewport-parity/spec.md`。
- **方向 F 改玩法内核 / ADR 0002 帧同步契约 / `w3-core` 权威状态 / 网络载荷** → 否决：C8。锚 `proposal.md`「## Impact」。
- **方向 G 复制 AGPLv3 代码、引入 Java / LibGDX / Netty、以 `ConcordRTS` 作 T3/T4/T5 参考、或凭记忆断言「经典是这样」** → 否决：C7 / `UPSTREAM.md:114` / C9。锚 `design.md`「## 参考项目对照」。
- **方向 H 用离屏 A-B / CPU 全绿冒充真窗口人工验收，或把规格门写成 `approved` / 回填指纹 / self-approve / 绕过 `spec_gate_check()`** → 否决：C8 / `CODEBUDDY.md §9`。锚本文件「## 规格门」/ `tasks.md` 组 5。

## 待确认项（如实标注，不冒充已拍板）

- ~~**规格门批准拍板**~~ → **已批准（2026-12-15）如实登记**：用户经本会话选项拍板「批准方案 B + approved（推荐）」，已置 `status: approved` + `fingerprint` / `approved_by` / `date` 五字段（见「## 规格门」）；`critic` 规格门初报 blocker=1（方向字母体系错位）已在成文期（`pending`、未锁定）按 `CODEBUDDY.md §8` 同步回查并修正、如实重算指纹，`critic` 定向复核 blocker=0，residual 由用户显式承接；不拿沉默当授权、不冒充 `[待核]` 项或真窗口人工清单已通过（C8 / P2）。
- ~~**取哪套方案**~~ → **已拍板方案 B（2026-12-15）如实登记**：用户明确选择「批准方案 B + approved（推荐）」，锁定「装配 / 接线单点换算（`pan_rel = focus - terrain_center`）」为后续 apply 的规格方向；依据 C2–C6 与两处夹具既有换算，代价仍是要动 `app.rs` / `lan_launch.rs` 接线并同步重核 6 盒 / 平面边界判据与两处夹具，且构图会实际改变、须真窗口人工拍板，备选方向 A（改动面更大）与已否方向 C / D 不变。`design.md` D1 /「## Open Questions」的「推荐但待拍板」为成文期历史口径，拍板结论以本纪要「## 规格门」为准，不改四件套以免指纹漂移与规格解锁；实施期实测结论若改变四件套任一 artifact，MUST 按 `CODEBUDDY.md §8` 同步回查其余三份、重算指纹并重走规格门。
- **真窗口地形中心的精确口径与偏移量级** → `[待核]`：`centerOffset` 缩放与 `origin` 语义须在 VM 用真实导出数据复核，本轮只给量级结论、不冻结数值（C6）。
- **构图偏差是否构成用户所述「镜头角度与经典不一致」的根因** → `[待核]` 视觉 oracle、回到人拍板：上一轮 `docs/design/game/CAMERA_TRIAL.md:3,7` 与 `openspec/changes/converge-classic-camera-and-facing/design.md` D4 已明记实机校准未完成、不宣称 1:1 复刻，本轮取证只支撑口径差存在，不升格为已核实经典事实（C5 / C6）。
- **内容区比例（约 76% vs 71%）与取景距离 / 近远裁剪面口径的裁决** → `[待核]`、须真窗口人工拍板；不作已核实经典事实、不冻结进权威定义（上一轮 `decision-memo.md` C6 / C9）。
- **固定提交与本地 HEAD 口径差** → `[待核]`：critic 实测本机 Warsmash HEAD `6dac6537` ≠ 纪要 `19b59bd6`、固定提交行号亦未复核，一律不写死任一为已核；涉及 `W/` 锚的结论一律标 `[待核]`、不冒充已核；换提交 / 升级时 MUST 回查全部锚（C7）。
- **`UPSTREAM.md` 矩阵路径缺口 / 上游无「绝对焦点 vs 相对平移」直接答案** → 按 `:122`「参考项目也没有答案」如实登记为参考缺口、回到用户拍板、不臆造（C7）。
- **真窗口人工观感验收**（主城与 5 农民入镜构图、相机镜头角度与经典 / Warsmash 对照、内容区构图）→ 待人工，清单一律「待人工 / 不标通过」，离屏 A-B / CPU 回归不冒充已达成（`tasks.md` 组 5）。
- **CI 双平台门禁裁决** → 待人工 push 后由 CI Windows / Linux 跑同一 `python tools/scripts/verify_all.py` 入口给出，VM 全绿不冒充 CI 通过（`CODEBUDDY.md §4 / §9`）。
- ~~**移植知识库回写是否完成**~~ → **已同步（2026-12-15 apply 批次）如实登记**：成文期本轮只写 `openspec/`、`docs/porting/**` 零改动；apply 批次已由 `port-doc-syncer` 按 token `warsmash` / `comparison` 完成回写（新增 2 篇 details / 对照 + 5 处索引登记），`check_porting_docs.py` 退出码 0、`check_encoding.py` 通过、四件套指纹未漂移，详见「## 移植文档同步」回填结论；不把推导层结论写成权威事实、不冒充 `W/` 上游锚已复核或参考缺口已解决（C9）。
- **后续批次 `apply` 的实施与结论** → 规格门 `status: approved` + 指纹回填后由 `client-owner` 单一 owner 落地，本轮不勾 `tasks.md` 3.4、不冒充已实施。

## 停止条件（追加阶段 / 归档前）

1. C1–C9 逐条仍有证据锚、无一条被本轮改动证伪；参考项目来源的锚仍指向 `UPSTREAM.md` 矩阵条目或参考项目内路径，零资产入库。
2. 待确认项已清空或显式豁免；规格门已由人拍板 `status: approved`、`fingerprint` 回填、四件套指纹锁定，不以沉默当授权、不 self-approve；四件套任一改动致指纹失配即解锁，MUST 按 `CODEBUDDY.md §8` 回查四件套并重走规格门。
3. 四件套一致性按 `CODEBUDDY.md §8` 回查：proposal 的 Scope ↔ 一份 delta 的 `#### Scenario:` ↔ design 的 alternatives /「## 参考项目对照」↔ tasks 步骤互不打架；`openspec validate align-opening-camera-focus-frame --strict` 通过、`python tools/scripts/check_encoding.py` 全绿、指纹由 `python tools/scripts/verify_all.py --fingerprint align-opening-camera-focus-frame` 如实记录为 `ff6aaab0e905adef2db22fdd92d8d0c7c6763601cfc000799e9d1b57d976eb8d`，已按 `status: approved` 五字段回填、四件套指纹锁定（决策纪要不在指纹集合内、回填不自指死锁）。
4. 真窗口人工清单未逐项勾选前不得归档；GPU 端真实画面未验证项、无证据项如实标注未执行、不冒充通过、不提供替代。
5. 归档时：delta 合并去向（`wc3-viewport-parity` 的 `## ADDED Requirements`）、未勾任务原因、已知限制承接（参考缺口、待确认项、真窗口人工验收未执行）如实登记；主 `openspec/specs/` 是否变化据实说明。
6. 人工边界（非待拍板，仅登记）：本地 commit 由 AI（中文描述 + Conventional Commits 英文 type 前缀）；push / fetch / pull / clone 及任何远端同步、许可证变更、真窗口人工验收、归档人工独占（`CODEBUDDY.md §4 / §10`）。本轮只写 `openspec/changes/align-opening-camera-focus-frame/`、不 archive、不 apply（VM 内本地中文提交 `8dc7ff3` 仅保全立项产物、不属远端同步）；且编译 / 测试 / 门禁一律只在 VM 执行。

## 规则文档同步

- **结论：不适用（非玩法表现层 change）+ 依据**。本 change 只固化相机开局焦点框的取证结论与修正方案规格，不实现、不修订、不新增任何 `docs/references/WC3-MELEE-RULES.md` 的玩法规则，故不触及该文的实现状态、现状、变更记录、附录「规则 → 实现覆盖对照」与参考项目数量；按 `openspec/config.yaml:69` 的 `rules.proposal`，玩法 change 才 MUST 在 Why 引用规则编号与 1.0 范围断言，本 change 如实不臆造，`proposal.md` / `design.md` / `specs` / `tasks` 通篇不引用规则编号。
- 依据：`docs/references/WC3-MELEE-RULES.md §14` 第 5 条（玩法 change 收尾才需给结论并更新附录 / §15）、`openspec/config.yaml:71`（`rules.proposal`）、`tools/scripts/verify_all.py::rule_doc_sync_check()`（仅对 `status: approved` 且 `design.md` 引用规则编号的玩法 change 做结构门禁，`pending` / 非玩法 change 豁免）；主 `openspec/specs/wc3-viewport-parity/spec.md:7` 亦自述其为表现层观感契约、不引入玩法规则断言，本 change 同理。
- `design.md` 台账一律用「方向 A/B/C…」而非旧式数字编号形式，避免命中 `verify_all.py:40` 的 `RULE_REF_PATTERN`；`rule_doc_sync_check()` 只做结构存在性校验，结论真实性由 `critic` 清单第 13 项复核；本结论不把「design 引用规则编号」冒充「规则已实现」，真窗口人工清单仍「待人工 / 不标通过」。

## 移植文档同步

- **本次 change 是否触及 `docs/porting/**`：触及（语义结论层面），成文期尚未同步、apply 批次已完成同步（2026-12-15）。** 本轮只写 `openspec/changes/align-opening-camera-focus-frame/`（用户任务书边界 + `CODEBUDDY.md §9` 可写范围），`design.md`「## 参考项目对照」与 `decision-memo.md` C7 / C9 已逐锚引用 Warsmash / godot 的相机目标与开局焦点语义结论，并复用 L3 推导层 `docs/porting/warsmash/details/05-经典相机真值链与朝向链.md` 与 `docs/porting/comparison/02-经典相机与朝向对照.md`（非权威、`[待核]`）；`docs/porting/**` 成文期零改动、apply 批次已由 `port-doc-syncer` 按 token 完成同步（详见本节回填结论），**不拿沉默当已同步、不把推导层结论写成权威事实**（C9）。
- **依据与落点**：按 `CODEBUDDY.md §9` 串联「一次考古对照 → 移植文档同步」与 `openspec/config.yaml:50-63` 的 token→目录映射，上游 token **`warsmash`** → `docs/porting/warsmash/`、横向对照 **`comparison`** → `docs/porting/comparison/`，不跨 token 堆放；`vera20k` 本主题无新命中（`UPSTREAM.md:106` / `:112`），不虚构条目。本轮属 `status: pending` 成文期、`rules.tasks` 的移植文档契约由 `tasks.md` 2.2 核对、归档前由 `tasks.md` 4.3 承接，成文期如实写「尚未同步」、apply 批次已回填「已同步」结论。
- **归档前由 `port-doc-syncer` 按 token 回写取证结论**（tasks 全部勾选后、归档之前）：按 `docs/porting/00-索引.md` 九段结构与 front matter 四字段（`status` / `owner: port-doc-syncer` / `token` / `updated`）新建 / 编辑 details 条目与横向对照，逐条给 `路径:行号` 锚，**只增不覆盖、不重编号、全锚 `[待核]`（本地 HEAD 口径差：critic 实测 `6dac6537` ≠ 纪要 `19b59bd6`，固定提交行号未复核，不写死任一为已核）、不贴上游代码片段**；回写 details 条目到最近 `docs/porting/warsmash/00-索引.md` 篇目表 / 最近索引条目、`docs/porting/comparison/00-索引.md` 对照表、`docs/porting/reports/00-索引.md` 报告归档、`docs/porting/00-索引.md` 目录清单与 `docs/INDEX.md` 分层索引。验证：复跑 `python tools/scripts/check_porting_docs.py` 退出码 0，并把「已同步」结论回填本小节；该结论不冒充 `W/` 上游锚已复核或参考缺口已解决。
- **推导层边界与缺口口径**：`docs/porting/**` 属 L3 推导层、非权威，不覆盖 CODEBUDDY.md / 规则文档 / ADR / `openspec/specs`，与权威层冲突时回到人拍板、不静默改写（C9 / `docs/porting/00-索引.md`）；参考缺口与所有 `W/` 锚仍 `[待核]`、不冒充已核，`tasks.md` 组 5 真窗口人工清单仍「待人工 / 不标通过」。复用豁免口径（`pending` / `waived` / `legacy-exempt` / 省略说明 / 非玩法 change 不误伤），但本 change 走规格门、不属豁免。

- **回填结论（2026-12-15 apply 批次，已同步 + 依据）**：按 `docs/porting/00-索引.md` 九段结构与 front matter 四字段（`status` / `owner: port-doc-syncer` / `token` / `updated`），以 `warsmash` / `comparison` 两 token 新增 `docs/porting/warsmash/details/06-开局焦点与相对平移口径.md` 与 `docs/porting/comparison/03-开局焦点与相机平移口径对照.md`（取下一个空号、只增不覆盖、不重编号、全锚 `[待核]`、不贴上游代码片段），并登记到 `warsmash/00-索引.md` 篇目表 / 最近索引条目、`comparison/00-索引.md` 对照表、`reports/00-索引.md` 第 08 条、`docs/porting/00-索引.md` 目录清单与 `docs/INDEX.md` 分层索引逐文件登记。依据：`CODEBUDDY.md §9` 串联「一次考古对照 → 移植文档同步」、`openspec/config.yaml:50-63` token→目录映射与 `tasks.md` 4.3；验证：`python3 tools/scripts/check_porting_docs.py` 退出码 0（`files=16 violations=0 selftest=ok`）、`python3 tools/scripts/check_encoding.py` 通过、四件套正文零改且指纹 `ff6aaab0…` 未漂移（`openspec/` 仅 `tasks.md` 复选框与本纪要回填）。并行 `apply` 批次导致的 `crates/` 取证期锚行号漂移已按 2026-12-16 拍板的就地更新约定刷新到当前代码（`62a6358`）、`### 9.1` 订正段同步改为锚刷新记录，变更历史由 git 提供，不影响本轮同步完成结论；固定提交与本地 HEAD 口径差（`6dac6537` ≠ 纪要 `19b59bd6`）及 `UPSTREAM.md:122` 参考缺口仍 `[待核]`、不冒充已核或规则已实现；真窗口人工清单仍「待人工 / 不标通过」；C1–C9 的 `crates/` 锚已从取证期行号就地刷新到当前代码行号（`62a6358`），不再保留旧锚或「订正」段。

## 规格门

- status: approved
- fingerprint: ff6aaab0e905adef2db22fdd92d8d0c7c6763601cfc000799e9d1b57d976eb8d
- approved_by: 用户（2026-12-15 本会话选项「批准方案 B + approved（推荐）」）
- date: 2026-12-15
- reason: 用户 2026-12-15 拍板「虚拟机内梳理绝对焦点相对平移口径差立项」并批准规格门；经本会话选项明确拍板「批准方案 B + approved（推荐）」，锁定「装配 / 接线单点换算」为后续 apply 的规格方向。`critic` 规格门初报 blocker=1（design.md 与 decision-memo.md 方向字母体系错位、`方案 B` 与 `方向 B` 语义冲突）已在成文期（`status: pending`、未锁定）按 `CODEBUDDY.md §8` 同步回查并统一字母体系（A/C/D/E/F/G/H，`方案 B` 专指推荐方案）、订正「不 commit」/「两份 delta」措辞、如实重算指纹（旧 `880fc230…` 作废，现 `ff6aaab0e905adef2db22fdd92d8d0c7c6763601cfc000799e9d1b57d976eb8d`），`critic` 定向复核 blocker=0、清单 7/10/11③/12/13 与 ADR 0002 边界结论不变，由用户显式承接 residual：方案取舍已拍板但真窗口地形中心精确口径 / 构图偏差是否为症状根因与实机 1:1 视觉 oracle / 固定提交与本地 HEAD 口径差（critic 实测 `6dac6537` ≠ 纪要 `19b59bd6`）`[待核]`、`UPSTREAM.md:122` 参考缺口、真窗口人工清单待人工、移植文档尚未同步、`config.yaml` 与实测 `SNAPSHOT_VERSION` 12/19 口径差。`design.md` D1 的「推荐但待拍板」为成文期历史口径、拍板结论以本节为准，不改四件套以免指纹漂移与规格解锁；决策纪要不在 `spec_artifact_fingerprint()` 四件套集合内、回填不自指死锁；`status: approved` 后 `spec_gate_check()` 不再报 pending 红，验证由 `verify_all.py` 给出。零改动结论若翻转或四件套任一改动致指纹失配须按 `CODEBUDDY.md §8` 回查四件套并重走规格门；本轮交付到规格门批准、不 apply / 不写 `crates/`；ADR 0002 契约不动、零资产入库、AGPLv3 只借语义不复制代码 / GPLv3 不变、非玩法 change 不引规则编号；编译 / 测试 / 门禁一律只在 VM 执行。
