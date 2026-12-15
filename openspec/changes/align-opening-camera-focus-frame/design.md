# Design

## Context

见 `proposal.md`「## Why」/「## Scope」：用户 2026-12-15 要求「虚拟机内梳理绝对焦点相对平移口径差立项」，本轮只交付逐锚取证梳理 + 修正方案规格 + 规格门，实施 `apply` 属批准后的后续批次。取证结论是**既有夹具注释已登记的口径差**，不是首次发现：`crates/w3-client/src/melee/start_locations.rs:50-62` 的 `opening_pan()` = `EI_SLOC_WORLD[0] + opening_view_pad()`（静态世界整数投影 `(-81,46)` + pad `[3,0]`），`crates/w3-client/src/melee/lan_seats.rs:207-224` 的 `camera_pan(seat)` = `focus(seat).raw()/SCALE + pad`，两者都是「本席 `sloc` 落点 + 同一 `WORKER_OFFSETS` 簇中心之半」的**绝对世界焦点**；`crates/w3-client/src/melee/lan_start.rs:72-95` 给出 pad 整数派生式与 `COORDINATE_DIVISOR=64`。另一侧 `crates/w3-render/src/gpu/mod.rs:488-503` 的 `eye_and_target` 实开 `cx = origin[0] + columns*cell_size*0.5 + pan[0]`、`cz = origin[1] + rows*cell_size*0.5 + pan[1]`，`target=[cx,ground,cz]`，即 `pan` 是**相对地形中心的平移**；`crates/w3-client/src/camera.rs:96-115` 的 `CameraState::default()` `pan=[0,0]` 与 `set_initial_view` 直接赋值进一步坐实相对语义。生产接线 `crates/w3-client/src/melee/lan_launch.rs:497` 的 `.with_local_seat(seat, seat_plan.camera_pan(seat))` → `crates/w3-client/src/app.rs:485-491` 的 `unwrap_or(OPENING_PAN)` → `set_initial_view(OPENING_ZOOM, pan)` **没有换算**，故真窗口实际 `target = 地形中心 + 绝对焦点`。`crates/w3-client/src/real_map.rs:41-46,457-470` 给出 `WORLD_SCALE=1/64` / `cell_size=2` / `centerOffset` 缩放到 `origin`，地图跨度约 258 世界单位；合成夹具中心约 `(128,128)`、真窗口中心约 `(1,33)`，故偏移量级与地图跨度同量级、并非可忽略残差。既有两处夹具已各自补偿：`crates/w3-client/tests/p25_seat_ownership.rs:444-456` 的 `focus_seat_camera` 注释明写「`SeatPlan::camera_pan(seat)` 给的是绝对世界焦点，而 `Camera::eye_and_target` 把 `pan` 定义为相对地形中心的平移」并用 `CameraAction::Pan([-center])` 换算；`crates/w3-client/tests/p26_startup_derivation.rs:664-669,728-757` 的 `focus_pan` / `entity_focus` 由 `eye_and_target` 的 target 语义反推同一增量。真窗口侧 `crates/w3-client/tests/playable_assets_regression.rs:372-382` 只断言 `true_window_pan == OPENING_PAN`（同源派生）、`:493-540` 的 6 盒 / 平面边界判据用 `state.set_opening_view()`（无换算）仍全绿，说明**现有 CPU 判据不覆盖实际取景焦点**，`:444-456` 的夹具注释才是口径差的既有登记。`crates/w3-client/src/melee/axis_alignment_tests.rs:564` 与 `lan_seats_tests.rs:140,188-189` 锁定两席 `camera_pan` 同源 / 相异，未断言实际 target。上一轮 `openspec/changes/converge-classic-camera-and-facing/design.md` D4 / `decision-memo.md` C9 把取景距离 / 裁剪面 / 夹具口径列为 `[待核]`，本轮补上「绝对焦点 vs 相对平移」这一独立口径差，不冒充既有结论已解决或实机 1:1 已校准。

## Goals / Non-Goals

**Goals:**

- 逐锚固化「绝对焦点由 `sloc` 单源派生、`pan` 由地形中心反推、生产接线无换算、两处夹具各自补偿、现有 CPU 判据不覆盖实际 target」的事实链，停止把夹具级补偿当生产语义。
- 以 `## ADDED Requirements` 给一条可验证的表现层规格：开局焦点绝对坐标与相机相对平移同源换算，覆盖 `Some(pan)` / `None` 两路与 `sync_local_seat` 每帧入口。
- 守住 ADR 0002 只读表现层 / 零新增权威状态、ADR 0005 唯一呈现接缝、ADR 0001 零资产与 AGPLv3 语义参考边界；一次成文四件套一致。

**Non-Goals:**

- 不改玩法内核 / `w3-core` / 权威状态 / FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 网络载荷与 lockstep 命令帧（ADR 0002 / ADR 0005）；**ADR 0002 契约不动**。
- 本轮不写 `crates/` 实现、不调参、不 archive、不 push、不回填规格门批准、不 self-approve、不 apply（VM 内本地中文提交仅保全立项产物、不属远端同步）；不复制 AGPLv3 代码、不引入 Java / LibGDX / Netty 依赖、不改许可证。
- 不预设方案取舍（「## Open Questions」待确认项、回到人拍板）；不以离屏 A-B / CPU 全绿 / CI 全绿冒充真窗口人工验收，不把构图偏差升格为已核实经典事实或 1:1 复刻。
- 不引玩法规则编号 / 1.0 范围断言、不改规则文档；台账一律用「方向 A/B/C…」形式，不写会命中 `verify_all.py:40` 正则的编号形式（前几个 change 的已知知情项）。

## Decisions

### D1 推荐「装配 / 接线单点换算」，方案取舍待用户拍板

- **决定（推荐、未拍板）**：按 C1–C8 的证据链，推荐**方案 B：在生产装配 / 接线单点把绝对焦点换算成相对平移**（`pan_rel = focus - terrain_center`），`Camera::eye_and_target` 相对语义不变、`sloc` 单源派生不变；把 `p25_seat_ownership.rs:444-456` 与 `p26_startup_derivation.rs:664-669` 两处夹具各写一遍的补偿上移为单一接缝，夹具不再各自补 `-center`。规格要求两路分支与每帧入口的 `target` 等于同一绝对焦点、MUST NOT 由眼距 / FOV / 模型尺度 / 纹理平铺尺度掩盖（`specs/wc3-viewport-parity/spec.md` 唯一一条）。**取哪套方案属待确认项、由人拍板**，`[待核]` 数值不冻结进权威定义 / 常量。
- **备选方案（alternatives considered）**：① 方案 B 单点换算 → **推荐但待拍板**（用户仅拍板「立项」，未拍板方案），依据 C2–C6 与两处夹具既有换算，代价是要动 `app.rs` / `lan_launch.rs` 接线并同步重核 `playable_assets_regression` 6 盒 / 平面边界判据、`p25` / `p26` 夹具与 `camera_yaw_parity` 等回归，构图会实际改变、须真窗口人工拍板；② **方向 A：改 `Camera::eye_and_target` 为绝对焦点语义** → 被否为推荐但保留备选，波及所有 `CameraAction::Pan` 增量、默认相机 `pan=[0,0]` 与多入口，且 `CameraState::default()` 无地形参数、需把地形中心引入相机构造，改动面与回归风险显著更大；③ **方向 C：只更正文档命名 / 注释** → **被否**，`sloc` 单源派生的绝对焦点与 `center + pan` 的实际 target 差异依然存在，属掩盖而非修正；④ **方向 D：在 `SeatPlan::camera_pan` 输出侧减地形中心** → **被否**，`SeatPlan` 不持有 `TerrainMesh`、只有 `ParsedMap` 冻结坐标，跨 `w3-content` / `real_map` 边界且触碰冻结输入口径（ADR 0004）；⑤ 直接按偏差动手改 `crates/` 再补规格 → **被否**，用户明确「先立项」、且违反 `CODEBUDDY.md §8` 成文顺序与规格锁定。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：正确性 / 确定性优先——先站稳承重约束再成文；SRP / CARP——换算只在装配接缝一处、`sloc` 派生与相机矩阵各守一处；唯一状态所有者与 `w3-core` 不反向依赖上层不变；显式失败不静默降级——口径不一致登记缺口而非静默补偿；只读参考不复制代码（ADR 0001）。
- **对跨平台确定性的影响**：涉及 `w3-core` 权威状态、帧序、命令排序、哈希或快照的改动为零；取证结论是纯文档、规格是表现层契约，`f32` 表现层状态不进 FNV-1a 哈希与 `SNAPSHOT_VERSION` 定义的快照，30 Hz 整数帧与 golden hash 不变。macOS / ARM64 / 其它 rustc 仍属待验证项，**不得据本 change 声称跨平台确定性有新验证**。

### D2 验证策略与规格门：CPU 回归 + 反向验证 + 真窗口人工边界

- **决定**：新增规格的验证契约含 CPU 回归（`focus - center` 与 `eye_and_target` 的 `target` 一致、两路分支与每帧入口同源、逐帧哈希 / 快照字节一致）、按 `CODEBUDDY.md §5` 形态① / ② 的反向验证（改坏验红：不换算 / 换算重复叠加中心 / 把中心或眼距当补偿量，缺陷态真经生产展开路径注入、元断言防恒真、A-B 输出留档）、`cargo test -p w3-core --test determinism` 零改动基线、真窗口人工观感「待人工 / 不标通过」、CI MUST NOT 声称已验证 GPU 或真实画面。全量门禁含 `cargo fmt --all -- --check`、`cargo test --workspace`、`python tools/scripts/check_encoding.py`、`openspec validate align-opening-camera-focus-frame --strict`、`python tools/scripts/verify_all.py --fingerprint align-opening-camera-focus-frame`（如实记录、不回填门禁）、`openspec status --change align-opening-camera-focus-frame --json`。规格门 `status: pending`、不回填指纹、不 self-approve（C8）。
- **备选方案（alternatives considered）**：① 上述组合 → **采纳**，依据 `CODEBUDDY.md §5 / §8 / §9`、`openspec/config.yaml` 的 `rules.tasks`；② 只跑 `cargo test --workspace` 全绿即放行 → **被否**，现有判据已证明不覆盖实际 target（C5），违反反向验证硬门禁；③ 用离屏截图 / CPU 全绿替代真窗口验收 → **被否**，与人工清单边界冲突；④ 把新增回归塞进 `w3-core` 一并改哈希 → **被否**，零 `w3-core` 改动、零新增权威状态；⑤ 把规格门写成 `approved` / 回填指纹绕过 `pending` 报红 → **被否**，规格门由人拍板。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：显式失败不静默降级——反例必经真实判据路径；唯一状态所有者——回归只在表现层 crate 内注入缺陷态；中文提交信息 / rustfmt / 跨平台 Python 脚本基线照旧；ADR 0005 命令帧边界不受影响。
- **对跨平台确定性的影响**：涉及 `w3-core` 权威状态、帧序、命令排序、哈希或快照的改动为零，`cargo test -p w3-core --test determinism` 作**零改动回归基线**必须全绿；新增回归属表现层 CPU / 真窗口判据，不进状态哈希与 `SNAPSHOT_VERSION` 定义的快照，不改变 golden hash，也不构成 ADR 0002 跨平台确定性的新验证。

## 被否方向台账

> 口径说明：本台账用「方向 A/B/C…」而非旧式数字编号形式，避免命中 `tools/scripts/verify_all.py:40` 的 `RULE_REF_PATTERN` 在 approved 后误触发玩法 change 的「规则文档同步」结构检查（前几个 change 的已知知情项）；本 change 非玩法、不引规则编号。

- **方向 A：改 `Camera::eye_and_target` 为绝对焦点语义** → 不推荐（保留备选）：波及 Pan 增量 / 默认相机 / 多入口且 `CameraState::default()` 无地形参数。锚 `design.md` D1 / `crates/w3-render/src/gpu/mod.rs:488-503`。
- **方向 C：只更正文档命名 / 注释** → 否决：掩盖 `center + pan` 与绝对焦点的实际差异。锚 `design.md` D1 / C2–C5。
- **方向 D：在 `SeatPlan::camera_pan` 输出侧减地形中心** → 否决：`SeatPlan` 不持有 `TerrainMesh`、跨冻结输入边界（ADR 0004）。锚 `design.md` D1 / `crates/w3-client/src/melee/lan_seats.rs:207-224`。
- **方向 E：以眼距 / FOV / 模型显示尺度 / 纹理平铺尺度补偿取景焦点差** → 否决：会把口径差藏进补偿量、令框选 / 拾取出现第二套投影口径。锚 `specs/wc3-viewport-parity/spec.md`。
- **方向 F：改玩法内核 / ADR 0002 帧同步契约 / `w3-core` 权威状态 / 网络载荷** → 否决：零 `w3-core` 改动、零权威状态。锚 `design.md` D1 / `proposal.md`「## Impact」。
- **方向 G：复制 AGPLv3 代码、引入 Java / LibGDX / Netty、以 `ConcordRTS` 作 T3/T4/T5 参考、或凭记忆断言「经典是这样」** → 否决：C7 / `UPSTREAM.md:114` / C8。锚「## 参考项目对照」。
- **方向 H：用离屏 A-B / CPU 全绿冒充真窗口人工验收，或把规格门写成 `approved` / 回填指纹 / self-approve** → 否决：C8 / `CODEBUDDY.md §9`。锚 `decision-memo.md`「## 规格门」/ `tasks.md` 组 5。

## 参考项目对照

> 归属声明：本小节**复用并标明**上一轮 `converge-classic-camera-and-facing/design.md`「## 参考项目对照」与其 `reference-researcher` 对照报告的矩阵结论，以及本轮在 VM 内的逐锚只读复核，**不冒充本会话重新委派产出新报告**。矩阵命中 **T4 主 / T3 / T5 / T1 / T6 边界 / T2 排除 / T7 排除**（`UPSTREAM.md:106-114`、触发 `:118-122`）；本主题上游无「绝对焦点 vs 相对平移」直接答案，按 `UPSTREAM.md:122`「参考项目也没有答案」如实登记为参考缺口、回到用户拍板，不臆造。固定提交与本地 HEAD 口径差 `[待核]`（critic 实测 `6dac6537` ≠ 纪要 `19b59bd6`，不写死任一为已核），凡涉及 `W/` 锚的结论一律标 `[待核]`。

- **项目 `WarsmashModEngine`（AGPLv3，T4 主 / T5 语义）**：`W/viewer5/handlers/w3x/camera/GameCameraManager.java:95-124` 的 `target` / `position` 公式与 `W/MeleeUIMeleeUIPart1.java:244-250` 开局 `target=startLocation` 只借鉴「开局焦点由起始点给出的设计语义」；AGPLv3 只借设计语义、**不得复制代码**、不引入 Java / LibGDX 依赖（`UPSTREAM.md:53,109` / `ADR 0001:17,59,71`），引代码须按 `ADR 0001:66-73,94-99` 复核点重评，本 change 只读 `openspec/` 不引代码片段；`float` + `1/20f` delta 的帧率驱动逼近明确不借鉴（ADR 0002 的 30 Hz 整数帧）。锚 `UPSTREAM.md:14,53,109,110,114,118-122` / `docs/decisions/0001-license.md:66-73,94-99` / `decision-memo.md` C7。
- **项目 `godot_warcraft3`（MIT，T3/T5）**：`godot_warcraft3/tools/asset-convert/src/mat4.js:138-141` 的 `wc3ToGltfVec3` 轴转换与 `docs/design/game/CAMERA_TRIAL.md:3,7` 的「实机校准未完成、不宣称 1:1 复刻」作方向性对照；MIT 与 GPLv3 单向兼容（`ADR 0001:49`），但不复制 GDScript / Godot 宿主、资产与派生 JSON / PNG 不入库，其试验值不作已验证经典事实。锚 `UPSTREAM.md:108,110,114` / `docs/decisions/0001-license.md:49` / `docs/decisions/0003-scope.md`。
- **项目 `vera20k`（GPLv3 + Section 7 附加条款，T1/T6）—— 边界不变、本主题无新命中**：不触 ADR 0002 六项契约、不声称跨平台确定性新验证；Section 7 仅真复制代码才进入（`ADR 0001:30`）。锚 `UPSTREAM.md:22,106,112` / `docs/decisions/0002-determinism.md`。
- **项目 `rts_kernel_cs`（MIT，T2）—— 排除**：本 change 属表现层相机取景，不涉移动 / 寻路 / 帧阶段语义；其 `double` 路线与「不承诺跨平台确定性」不采用。锚 `UPSTREAM.md:107`。
- **项目 `ConcordRTS`（GPL-3.0-only，T7）—— 明确不借鉴**：`UPSTREAM.md:114` 明定 T3 / T4 / T5 MUST NOT 参考，其 RA2/YR 专属格式 / 规则 / 数值不作 WC3 事实来源，`README.md` 自述验收不作已验证事实；只读、不复制代码、不引入依赖。锚 `UPSTREAM.md:33,112,114` / `openspec/config.yaml` 的 `rules.design`。
- **复用声明与缺口登记**：复用 L3 推导层 `docs/porting/warsmash/details/05-经典相机真值链与朝向链.md` 与 `docs/porting/comparison/02-经典相机与朝向对照.md`（非权威、全锚 `[待核]`），不把推导层结论写成权威事实；上游没有「绝对焦点 vs 相对平移」的现成答案，构图是否因此与经典一致属 `[待核]` 视觉 oracle；取哪套方案、内容区比例与取景距离 / 裁剪面裁决、真窗口人工验收一律回到用户拍板、不臆造。按 `UPSTREAM.md:122`，结论改变四件套任一 artifact MUST 按 `CODEBUDDY.md §8` 同步回查其余三份、重算指纹并重走规格门。

## Risks / Trade-offs

- **[Risk] 把夹具级 `-center` 补偿当生产语义，令真窗口取景焦点长期偏移一个地形中心** → Mitigation：Context / C2–C6 逐锚取证、`specs/wc3-viewport-parity/spec.md`「两路分支与每帧入口的取景焦点同源」Scenario、方案 B 单点换算。
- **[Risk] 现有 CPU 判据不覆盖实际 target，改坏不验红** → Mitigation：D2 反向验证三类缺陷态、元断言防恒真、`playable_assets_regression` 6 盒 / 平面边界判据同步重核。
- **[Risk] 构图改变被 CPU 全绿 / 离屏 A-B 冒充真窗口已通过** → Mitigation：D2 人工清单一律「待人工 / 不标通过」、CI MUST NOT 声称已验证 GPU 或真实画面。
- **[Risk] 方案取舍未经拍板即冻结进规格 / 常量** → Mitigation：「## Open Questions」待确认项给「推荐 + 依据 + 代价 + 备选」，`[待核]` 数值不冻结、`status: pending` 由人拍板。
- **[Risk] 台账写成旧式数字编号形式，approved 后误触发玩法 change 结构检查** → Mitigation：本台账用「方向 A/B/C…」、`design.md` 不引规则编号（`verify_all.py:40`）。
- **[Risk] 规格门 `status: pending` 令 `spec_gate_check()` 报红** → Mitigation：C8——这是走规格门的正确 fail-closed 信号，不绕过、不改门禁、不回填指纹、不 self-approve。
- **[Trade-off] 本轮只固化取证与规格、不产出可玩性改善** → 换取「不再靠夹具补偿掩盖生产口径差」；代价是修正效果须等规格门批准后的 apply 批次与真窗口人工验收。
- **[Trade-off] 推荐方案 B 会改变真窗口实际构图** → 换取焦点语义与 `sloc` 单源派生一致；代价是既有 6 盒 / 平面边界判据与人工观感基线须重核，逐项登记为取舍、不冒充已解决。

## Migration Plan

1. **本轮止于规格门**：四件套 + `decision-memo.md` 一次成文 → `critic` 按清单第 7 / 10 / 12 / 13 项（含 ADR 0002 边界）出规格门报告 → **由人拍板**；`status: pending` 期不得开工、不回填指纹、不 self-approve（C8）。本轮交付到此为止。
2. **批准后的后续批次（本轮不做）**：`status: approved` + 指纹回填后，按批准规格由单一 owner `client-owner` 在 `crates/w3-client/` 落地，按 `tasks.md` 组 3 / 组 4 顺序推进；每完成一项勾对应复选框。
3. 移植文档同步（`port-doc-syncer` 按 token `warsmash` / `comparison` 回写 `docs/porting/**`，只增不覆盖、全锚 `[待核]`、不贴上游代码片段）→ `critic` 代码门（全清单）→ 本地中文提交 → **人工 push** → CI 双平台 `python tools/scripts/verify_all.py` → 真窗口人工清单逐项由人工观察 → `/opsx:archive`（人工）。
4. 回滚策略：修正全在表现层、不改公开权威 API 与 `w3-core`，可整批回退 `w3-client` 改动而不影响状态哈希 / 快照 / 存档兼容性；`docs/porting/**` 属只增不覆盖的推导层，回退实现不删除既有篇目。
5. 任何四件套 artifact 改动按 `CODEBUDDY.md §8` 同步回查其余三份并一起更新、重算指纹并重走规格门（重新出 `critic` 报告、由人拍板），不得由实现方自行放行。

## Open Questions

- **取哪套方案**（方案 B 单点换算 / 方向 A 改 `eye_and_target` 语义 / 方向 C 只改文档 / 方向 D 在 `SeatPlan` 输出侧减中心）：**待确认项、回到人拍板、不预设结论**（用户只拍板「立项」、未拍板方案）。推荐「方案 B：装配 / 接线单点换算」，依据 C2–C6 与两处夹具既有换算；代价是要动 `app.rs` / `lan_launch.rs` 接线并同步重核 6 盒 / 平面边界判据与两处夹具，且构图会实际改变、须真窗口人工拍板；备选为方向 A（改动面更大）、方向 C / D 已在 D1 否决。结论若改变四件套任一 artifact，MUST 按 `CODEBUDDY.md §8` 同步回查其余三份、重算指纹并重走规格门。
- **真窗口地形中心的精确口径与偏移量级**：`[待核]`，`real_map::scale_heightfield` 的 `centerOffset` 缩放与 `origin` 语义（`real_map.rs:41-46,457-470`）须在 VM 用真实导出数据复核，本轮只给量级结论、不冻结数值。
- **构图偏差是否构成用户所述「镜头角度与经典不一致」的根因**：`[待核]` 视觉 oracle，须真窗口人工拍板；不把公式 / 常量口径一致或 CPU 全绿升格为同场景实机画面 1:1 对齐。
- **固定提交与本地 HEAD 口径差**：`[待核]`（critic 实测 `6dac6537` ≠ 纪要 `19b59bd6`、固定提交行号未复核），换提交 / 升级时 MUST 回查全部锚（C7）。
- **真窗口人工观感验收、离屏 A-B 图可核验性、CI 双平台裁决**：待人工，清单一律「待人工 / 不标通过」，本机全绿不冒充 CI 通过。
