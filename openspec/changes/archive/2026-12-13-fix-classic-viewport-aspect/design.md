# Design

## Context

见 `proposal.md`「## Why」：本 change 起于真窗口画面不像经典，经 `reference-researcher` 两轮只读对照更正「`viewer5/Scene.java:72` 初值即运行时口径」的误读后，由用户 2026-12-12 `AskUserQuestion` 拍板「按 FOV 走规格门（推荐）」。当前状态（逐锚见 `decision-memo.md` C1–C9）：

- 本项目 `ViewportLayout` 内容区 aspect 2.505 与 Warsmash 扣除 HUD 的内容区约 2.34 仅差 7%；主 `openspec/specs/wc3-viewport-parity/spec.md:25-27` 的「内容区视区与底部 HUD 构图」契约一致，**不改**。俯角 56°、水平角 0、HUD 构图口径亦已一致（C2 / C4）。
- 生效垂直 FOV 语义为全角：Warsmash `f=1/tan(fovy/2)` 原样传入 `Camera`，目标 `toRadians(getFov()/2)`，故垂直全角 = `FOV/2` = **35°**；本项目 `crates/w3-render/src/gpu/mod.rs:61` 为 `CAMERA_VERTICAL_FOV_DEGREES=50.0`，`:444` 的区间断言为 `(50.0..=70.0)`（C3 / C5）。
- 水平视野 ∝ `eye_span × tan(fovy/2) × aspect`（`crates/w3-render/src/gpu/mod.rs:119-120`，`CAMERA_EYE_SPAN_RATIO=1.58429795` 见 `:66`）；离屏 A-B 显示本项目约为 Warsmash 的 1.79 倍（FOV 1.48、眼距 1.13、aspect 1.07），主因 FOV（C7）。
- 与 Warsmash 尺度参数口径不同：`MODEL_DISPLAY_SCALE=2`（`crates/w3-render/src/model_geometry.rs:35`）、`TILE_REPEAT_WORLD=8`（`crates/w3-render/src/scene.rs:425`）；只改 FOV 常量会过度放大、纹理显粗（C7）。
- 本 change 是 1.0 迭代表现层对齐（P0–P6 已归档），一个 owner（`client-owner`），`crates/w3-core/` 零改动（C9）。

## Goals / Non-Goals

**Goals:**

- 把 `wc3-viewport-parity` 的垂直 FOV 区间判据修订为允许 35°，并把「视野尺度不退化」判据改为眼距 / 模型显示尺度 / 纹理平铺尺度联动校准口径。
- 让离屏 A-B 与 CPU 判据共同约束「水平视野与经典内容区同量级」，保持 `ScreenProjection` 与 `Camera::matrix` 同源。
- 维持表现层只读、零权威状态、零资产入库、零版本号 bump；补齐反向验证（改坏验红）与真窗口人工验收边界。

**Non-Goals:**

- 不改 aspect 契约 / 内容区视区与底部 HUD 构图 / 相机与布局状态表现层只读 / 视角判据与反向验证三条既有 requirement 的正文与 Scenario。
- 不做 Warsmash billboard 骨骼节点局部旋转语义（`viewer5/Camera.java:241-244,280-283`、`viewer5/SkeletalNode.java:134-200`）；本项目装配期整棵树后仰（`crates/w3-client/src/model_assembly.rs` 的 `face_opening_camera`）方向不同，属**已知限制 / 后续 change**（C6）。
- 不改 `crates/w3-core/` / CI / 工具脚本 / `docs/`，不新增依赖、不引入 Java / LibGDX / Godot 实现，不实现玩法规则编号、不碰网络载荷与 lockstep 命令帧。

## Decisions

### D1 垂直 FOV 区间判据由 50°–70° 改为 35°–70°，不改 aspect 契约

- **决定**：`specs/wc3-viewport-parity/spec.md` 的「经典六档相机参数化」把垂直 FOV 允许区间扩到 35°–70°，35° 由 Warsmash 运行时垂直全角语义推导（`RenderMathUtils.java:168-176` → `viewer5/Camera.java:113-122,244-247` → `GameCameraManager.java:119-121`），俯角 21°–56° 不变；`CAMERA_VERTICAL_FOV_DEGREES` 等具名常量仍为 `[待核]` 视觉 oracle、由人拍板后写入，MUST NOT 把数据源 `FOV=70` 等 MPQ 派生数值写入仓库（C3 / C5 / ADR 0001）。CPU 判据读取具名常量复算夹角，下界收窄回 50° 即失败。
- **备选方案（alternatives considered）**：① 「走规格门改视口（整窗 aspect）」——**被否**，前提是把 `Scene.java:72` 的 `perspective(PI/4,...)` 初值当运行时口径的误读，已由 `reference-researcher` 更正（C1 / C11），且会破坏 C2 内容区契约；② 保留 50°–70° 判据不动、只做实现层「特例」——**被否**，规格与实现打架、违反 `CODEBUDDY.md §8` 四件套一致性；③ 把 35° 冻结成「已核实经典事实」并写死常量——**被否**，C5 的 50° 明载未完成实机校准，35° 属参考语义推导，冒充经典事实违反 `[待核]` 纪律与 ADR 0001。
- **架构原则与分层依赖（ADR 0002）**：OCP——扩区间是判据层的开放扩展，不改「相机与布局状态保持表现层只读」的封闭契约；SRP——FOV 常量只属 `w3-render` 表现层常量模块，不渗进 `w3-core`；DIP / 唯一状态所有者——`w3-core` 不反向依赖表现层 crate，只读派生边界不变；显式失败不静默降级——CPU 判据下界收窄即失败，不给「区间外静默通过」留口子。
- **对跨平台确定性的影响**：纯 `f32` 表现层常量与 CPU 判据，零新增权威状态、不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 定义的快照 / `first_difference()`，`w3-core` 零 diff、`SNAPSHOT_VERSION` 不变、golden hash 不变、零版本号 bump；参数 MUST NOT 由墙钟 / 刷新率 / 权威状态推导。**本 change 不声称跨平台确定性有任何新验证**（ADR 0002 复核记录：macOS / ARM64 / 其它 rustc 仍待验证），`cargo test -p w3-core --test determinism` 仅作零改动回归基线。

### D2 眼距 / 模型显示尺度 / 纹理平铺尺度由同一组参数联动校准

- **决定**：把「视野尺度不退化」判据由「约 100 世界单位宽度」改为「水平视野与经典内容区同量级、且由同一组具名常量联动校准」；FOV 改到 35° 时 MUST 同步调 `CAMERA_EYE_SPAN_RATIO`（眼距）、`MODEL_DISPLAY_SCALE`（模型显示尺度）、`TILE_REPEAT_WORLD`（纹理平铺尺度），避免 C7 的过度放大 / 纹理显粗；`ScreenProjection` 与 `Camera::matrix` 继续由同一组参数构造，框选与拾取不出现第二套投影口径。具体常量值属 `[待核]` 视觉 oracle，由人拍板（`decision-memo.md` 待确认项）。
- **备选方案（alternatives considered）**：① 只改一个 FOV 常量到 35°、不动其它尺度——**被否**，C7 离屏 A-B（`probe_fov35_content.png` vs `probe_warsmash_fov35.png`）证明会因尺度参数口径不同而过度放大、纹理显粗；② 用内容区 `aspect` 反向抵消水平视野——**被否**，C2 契约已一致（仅差 7%），且会引入与窗口尺寸耦合的第二套口径；③ 为模型 / 纹理另设一套投影 / 缩放矩阵——**被否**，违反「`ScreenProjection` 与 `Camera::matrix` 同源」与 SRP / LoD，制造框选与拾取口径分裂。
- **架构原则与分层依赖（ADR 0002）**：CARP / 组合优于分散——同一组具名常量供 MVP、`ScreenProjection`、纹理平铺、模型显示共用，避免散落字面量；ISP——不给下游暴露「仅供模型 / 仅供纹理」的第二接口；LoD——联动校准在表现层常量模块内部闭环，不反向触碰 `w3-core` 或网络层；ADR 0005 呈现管线唯一接缝不变。
- **对跨平台确定性的影响**：与 D1 同——纯 `f32` 表现层常量、纯函数推导，零权威状态、不进哈希 / 快照，`w3-core` 零 diff；`SNAPSHOT_VERSION` 不变、golden hash 不变。尺度常量虽改变画面观感，但不参与任何权威状态的字节布局，故不影响 ADR 0002 的跨平台逐字节确定性契约；仍不得据本 change 声称跨平台确定性已达成或已验证。

### D3 验证策略：CPU 区间判据 + 反向验证（改坏验红）+ 离屏 A-B + 人工验收边界

- **决定**：同步重标 `crates/w3-render/src/gpu/mod.rs:432-469` 一带的区间 / 元断言、既有 `scene_tests.rs` 投影测试与 `crates/w3-client/examples/render_probe.rs` 离屏基线；新增回归按 `CODEBUDDY.md §5` 形态①构造反例（把 FOV 常量 / 下界或联动尺度退回旧值）证明缺陷态失败、正式态通过并加元断言防退化。离屏 A-B 四图与真窗口截图均留本机 `target/`、不入库；真窗口人工观感一律「待人工 / 不标通过」，CI MUST NOT 声称已验证 GPU 或真实画面（C7 / R7）。
- **备选方案（alternatives considered）**：① 只跑 `cargo test --workspace` 全绿即放行——**被否**，违反 `CODEBUDDY.md §5` 反向验证（改坏验红）硬门禁；② 用离屏截图替代真窗口验收——**被否**，与 `CODEBUDDY.md §9` / 人工清单边界冲突；③ 把新增回归塞进 `w3-core` 一并改哈希——**被否**，C9 零 `w3-core` 改动、零新增权威状态。
- **架构原则与分层依赖（ADR 0002）**：显式失败不静默降级——反例必经真实判据路径、非旁路模拟；唯一状态所有者——回归只在表现层 crate 内注入缺陷态；中文提交信息 / rustfmt / 跨平台 Python 脚本基线照旧；ADR 0005 命令帧边界不受影响。
- **对跨平台确定性的影响**：涉及 `w3-core` 权威状态、帧序、命令排序、哈希或快照的改动为零，`cargo test -p w3-core --test determinism` 作**零改动回归基线**必须全绿；新增回归属表现层 CPU / 离屏判据，不进状态哈希与 `SNAPSHOT_VERSION` 定义的快照，不改变 golden hash，也不构成 ADR 0002 跨平台确定性的新验证。

### D4 billboard 语义解耦为已知限制、由后续独立 change 承接

- **决定**：本 change 不动 `crates/w3-client/src/model_assembly.rs` 的装配期后仰；Warsmash `billboardedVectors` 落在骨骼节点局部旋转（`viewer5/Camera.java:241-244,280-283`、`viewer5/SkeletalNode.java:134-200`），与 FOV / 视口无关，属方向不同的另一问题（C6）。
- **备选方案（alternatives considered）**：① 本期顺带把后仰改成骨骼节点局部旋转——**被否**，与 P1 拍板的「FOV 走规格门」范围不符、会扩范围并跨进模型装配语义；② 宣称两者等价、登记为已完成——**被否**，违反「不冒充通过 / 不臆造」。
- **架构原则与分层依赖（ADR 0002）**：SRP——一次 change 只解决一个判据修订；不引入 Warsmash Java 实现（ADR 0001 只读参考不复制代码）。
- **对跨平台确定性的影响**：零代码改动、零权威状态、不进哈希 / 快照；作为已知限制承接，不影响 ADR 0002 契约。

## 参考项目对照

> 逐条引用 `reference-researcher` 两轮只读对照报告（含对 `Scene.java:72` 初值误读的更正）结论，每条列「项目 / 路径（`file:line`，相对参考项目根）/ 借鉴 / 明确不借鉴（含许可证理由）/ 可核验锚」。固定提交见 `docs/references/UPSTREAM.md:9-15`，五个项目全部只读、不复制代码（ADR 0001）；`WarsmashModEngine` 为 **AGPLv3，仅借鉴设计语义、禁止复制任何代码**（`openspec/config.yaml` 的 `rules.design` 硬要求），与 GPLv3 组合有条件，引入代码须按 ADR 0001 复核点重评。矩阵条目见 `UPSTREAM.md:109`（T4）/ `:110`（T5）/ `:114`（交叉参考注记）/ `:118-122`（触发时机）。本轮为**非玩法表现层 change**，不引用 `WC3-MELEE-RULES.md` 的规则编号。

| # | 项目 / 许可证 | 路径（`file:line`） | 借鉴 | 不借鉴（含许可证理由） | 可核验锚 |
|---|---|---|---|---|---|
| 1 | `godot_warcraft3`（MIT，**T5 主**） | `docs/design/game/CAMERA_TRIAL.md:3,7`；`apps/game/client/camera/rts_camera.gd:39-40,98` | 50° 是**试验值 / 视觉校准起点**、明载「尚未完成指定版本实机校准，不宣称 1:1 复刻」；据此把「50° 为经典事实」从判据依据中剔除，改以 Warsmash 运行时语义推导 35° 允许下界（C5） | Godot / GDScript 相机实现不复制；其原创三族单位名 / 数值不作事实来源；MIT 与 GPLv3 单向兼容但本项目零资产、只读参考不复制代码（ADR 0001）；**不把 50° 冒充实机校准结论** | 逐锚打开 `CAMERA_TRIAL.md:3,7`、`rts_camera.gd:39-40,98`；`UPSTREAM.md:110`（T5）/ `:51`（「各自提供什么」）/ 本项目 `crates/w3-render/src/gpu/mod.rs:60-61` |
| 2 | `WarsmashModEngine`（**AGPLv3，仅语义参考、不复制代码**，**T4 语义权威**） | `core/src/com/etheller/warsmash/viewer5/handlers/w3x/ui/MeleeUISetupWorldFrameViewportPart1.java:219-226`；`MeleeUI.java:1521,1527-1529`；`GameCameraManager.java:153-155/:119-121/:103/:109/:52`；`viewer5/Scene.java:71-73`；`util/RenderMathUtils.java:168-176`；`viewer5/Camera.java:113-122,244-247,213-218,241-244,280-283`；`viewer5/SkeletalNode.java:134-200`；`WarsmashGdxMapScreen.java:127-128`；`CameraManager.java` | **仅借鉴设计语义**：① 运行时 3D 视口是扣除 HUD 的内容区（`topHeight=0.02666*height`、`bottomHeight=0.21333*height`、16:9 时 aspect≈2.34），故 C2 内容区契约一致、不改；② 垂直 FOV 全角语义（`f=1/tan(fovy/2)`、`M11=f`、`toRadians(getFov()/2)`）→ 生效垂直全角 35°；③ 角度已一致（水平角 0、俯角 56°、`worldUp=(0,0,1)`、`face()`=`setToLookAt`）；④ billboard 落在骨骼节点局部旋转、不落在投影矩阵 / 视口 → 与本次 FOV 解耦（C1 / C3 / C4 / C6） | **AGPLv3 与本项目 GPLv3 组合有条件，禁止复制任何代码 / rawcode / FDF 文本**，Java / LibGDX 依赖不引入、引入代码须按 ADR 0001 复核点重新评估；`viewer5/Scene.java:71-73` 的整窗 + `perspective(PI/4,...)` **仅初值兜底、不是运行时口径**（C11 更正前提）；`miscData.get("Camera")` 的 `FOV=70` 属 **MPQ 派生数值、不入库**（ADR 0001 / `UPSTREAM.md:92`）；不照搬其 `billboardedVectors` 实现（D4） | 逐锚打开上述 `file:line`；`UPSTREAM.md:109`（T4）/ `:53`（AGPLv3 只借设计）/ `:92`（派生数据不提交）/ `:100`（不得凭记忆下结论）/ `:114`（T3/T4/T5 不参考 ConcordRTS）；本项目 `crates/w3-render/src/gpu/mod.rs:444`、主 `wc3-viewport-parity/spec.md:25-27` |
| 3 | `ConcordRTS`（GPL-3.0-only，C++20 RA2/YR 引擎） | 本轮**零取证**（矩阵 T7 不命中） | 无 | T3 / T4 / T5 MUST NOT 以 `ConcordRTS` 为参考（`UPSTREAM.md:114`）；其 RA2/YR 专属格式 / 规则 / 数值绝不冒充 WC3 玩法 / 格式 / 数值事实，`README.md` 自述验收不作已验证事实（ADR 0002 待验证项不得据其声称达成） | `UPSTREAM.md:112`（T7）/ `:114`/ `:121`（critic 第 12 项边界） |
| 4 | `vera20k`（GPLv3 + Section 7）、`rts_kernel_cs`（MIT） | 本轮**零取证**（矩阵 T1 / T2 / T6 不命中） | 无 | 在此主题不作事实来源；`rts_kernel_cs` 的 `double` 路线与「不承诺跨平台确定性」不采用（ADR 0002），C# 实现不复制 | `UPSTREAM.md:106`（T1）/ `:107`（T2）/ `:111`（T6）/ `:52`（double 不采用） |

**参考缺口登记（按 `UPSTREAM.md:122` 如实登记、回到人拍板、不臆造）**：① 矩阵 **T4 第四列「具体路径」缺 `viewer5/` 目录**——本轮全部 Warsmash 语义锚位于 `core/src/com/etheller/warsmash/viewer5/`，矩阵条目未列该路径，属路径缺口；本 change 只写 `openspec/`、不改 `UPSTREAM.md`，由 `docs-owner` 后续独立 change 收口，本轮以参考项目内可核验路径锚补齐事实、不虚构矩阵条目。② 此前「整窗 aspect」方向基于 `Scene.java:72` 初值误读，已由 `reference-researcher` 更正、用户 P1 重新拍板取代（`decision-memo.md` C11 / P2 / R1），**不冒充全程正确**。③ 35° 与联动尺度的最终常量值、`godot` 试验值到经典实机的校准结论在参考项目中无权威答案，登记为 `[待核]` 视觉 oracle / 待确认项，不臆造经典事实。④ 真窗口人工观感无替代证据，待人工验收、不标通过。

## Risks / Trade-offs

- **[Risk] 只改 FOV 常量、忘记联动尺度 → 过度放大 / 纹理显粗** → Mitigation：D2 判据要求同一组具名常量联动校准，离屏 A-B 与 `scene_tests.rs` 投影 / 平铺回归共同覆盖；反向验证把尺度退回旧值必红。
- **[Risk] 把 35° 或 `FOV=70` 当经典事实冻结进常量 / 入库** → Mitigation：C3 / C5 / D1，区间只写判据与语义推导，数值属 `[待核]` 视觉 oracle，MPQ 派生数值不入库（ADR 0001）。
- **[Risk] 误把 `Scene.java:72` 整窗初值当运行时口径、回头改 aspect 契约** → Mitigation：C1 / C11 更正登记为承重约束与 R1 被否方向，`wc3-viewport-parity/spec.md:25-27` 不改；若前提后续变化 MUST 整体重估。
- **[Risk] 规格门 `status: pending` 令 `spec_gate_check()` 报红** → Mitigation：C10——这是重走规格门的正确 fail-closed 信号，不绕过、不改门禁、不回填指纹、不 self-approve；指纹由 `python tools/scripts/verify_all.py --fingerprint fix-classic-viewport-aspect` 如实记录供人拍板后回填。
- **[Risk] 离屏截图 / CPU 全绿被当作真窗口验收已通过** → Mitigation：D3，一律「待人工 / 不标通过」，CI MUST NOT 声称已验证 GPU 或真实画面。
- **[Risk] 跨平台确定性被据本 change 声称达成或新验证** → Mitigation：D1 / D2 / D3 明确零 `w3-core` 改动、零权威状态、golden hash 不变；ADR 0002 复核记录的待验证项（macOS / ARM64 / 其它 rustc）不变。
- **[Trade-off] 判据由「约 100 世界单位」改为「同量级 + 联动校准」后精度下降** → 换取「不把表现层试验口径冻结成权威数值」与 FOV 可调空间；CPU 判据以具名常量复算 + 元断言保证可执行验证，不退化成恒真。

## Migration Plan

无数据迁移、无快照格式变更（`SNAPSHOT_VERSION` 不变、零版本号 bump）。实现分步：先修订具名常量与区间判据（D1），再联动眼距 / 模型 / 纹理尺度（D2），随后重标 CPU 回归与反向验证、补离屏 A-B（D3）；每步自带门禁与本地中文提交。回滚 = 恢复具名常量旧值并重标 CPU 判据 / 离屏基线，不涉及 `w3-core` / 快照 / 网络线格式。任何四件套 artifact 改动按 `CODEBUDDY.md §8 / §9` 同步回查其余三份、重算指纹并重走规格门（重新出 `critic` 报告、由人拍板），不得由实现方自行放行。

## Open Questions

无阻塞性未知：会改变 specs / 方案 / 任务分解的取舍已由用户 P1 拍板或进 `decision-memo.md`「待确认项」（35° 与联动尺度的最终常量值、真窗口人工验收、矩阵 T4 路径缺口收口、规格门重走批准）；这些不改变本轮方案与任务分解，按 `UPSTREAM.md:122` 与 `CODEBUDDY.md §8` 如实登记、不臆造。
