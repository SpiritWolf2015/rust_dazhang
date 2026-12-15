# Spec Delta

## ADDED Requirements

### Requirement: 经典相机真值取证口径

系统 SHALL 以「证据锚 + 语义结论」而非逐字数据表固化经典相机姿态取证口径：取证链 MUST 覆盖本机合法客户端的 MiscData 段、上游六档读取链与姿态公式复算，并给出本项目具名常量与经典开局档的**公式与常量口径一致（数值层面）**结论；取证口径 SHALL 标明既有 `[待核]` 记录复用与四项取证增量，MUST NOT 把既有证据冒充本轮新发现、MUST NOT 把口径一致升格为同场景实机画面 1:1 已对齐或已核实经典事实；MPQ 派生真值表 MUST NOT 逐字写入仓库文件，`[待核]` 数值 MUST NOT 冻结进权威定义（ADR 0001 / ADR 0002）。零新增权威状态、不进 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION`（`openspec/config.yaml` 口径当前 12，以 `crates/w3-core/src/snapshot.rs` 实测为准、本 change 零 bump）定义的快照。

#### Scenario: 姿态公式与常量口径一致（非实机 1:1）

- **WHEN** 以默认可玩入口参数构造 `Camera::matrix` 并复算俯角 / FOV / 水平方位 / 六档步长 / 归一化眼位方向，同时复核既有 `[待核]` 归档记录与本轮四项取证增量的标注
- **THEN** 复算值由具名常量给出、与经典开局档的语义结论一致（开局俯角 56°、垂直全角 35°、水平方位 −90°），判据只覆盖**公式与常量口径一致（数值层面）**、不由墙钟 / 刷新率 / 权威状态推导；既有记录 MUST 标为复用、四项增量 MUST 标为增量，把既有证据冒充首次发现或把口径一致升格为同场景实机画面 1:1 对齐（`[待核]` 视觉 oracle）即失败；CPU 回归直接读取常量并复算夹角与眼位方向，缺常量或把已收敛常量改回旧值即失败，且该常量为 `f32` 表现层状态、无新增权威状态、不进状态哈希 / 快照

#### Scenario: 取证结论只给锚与语义、不入库

- **WHEN** 核对四件套、决策纪要与 `git status --short` / `asset scan` 输出，并复核既有 `[待核]` 归档记录（`openspec/changes/archive/2026-12-06-p24-war3-camera-hud/design.md:9`、`decision-memo.md:19`（C10）、`proposal.md:7` 与 `openspec/changes/archive/2026-12-13-fix-classic-viewport-aspect/decision-memo.md:13,14`（C3 / C4））、`docs/design/game/CAMERA_TRIAL.md:3,7` 与四项取证增量（本机 1.27a 客户端 MiscData 的 `[Camera]` / `[CameraRates]` 直接实测提取、`CompoundDataSource.java:94-100` 末源优先与 `War3Map.java:46-51,77-78` 来源链及 `w3-export --extract` 多 `--mpq` 首源优先的工具口径差、LibGDX 1.12.1 `gdx-1.12.1-sources.jar` 源码实测、六档公式复算与本项目常量对照）的标注
- **THEN** 只出现「证据锚 + 语义结论」（既有 `[待核]` 归档记录复用、四项取证增量、取证链、工具口径差异、公式与常量口径一致性判定，且不作实机 1:1 断言），既有记录 MUST 标为复用、四项增量 MUST 标为增量、不冒充首次发现全部，实机校准未完成 / 不宣称 1:1 复刻使口径一致 MUST NOT 升格为已核实经典事实，不出现整张 `[Camera]` 逐字数据表、不出现 VM 本机 `/root/camera_probe/` 导出证据文件被跟踪，仓库零 MPQ 派生数据 / 真实导出 JSON / PNG / GLB / 音效（ADR 0001）；`[待核]` 数值不进权威定义 / 常量，无法构造缺陷态时在 `design.md` 登记理由与替代证据

### Requirement: 内容区视口比例与 aspect 同源

3D 内容区 SHALL 按扣除顶部条与底部 HUD 后的矩形计算 `aspect`，投影矩阵 / 视口 / 裁剪 MUST 与同一矩形同源；内容区比例与经典构图的差异 MUST 以视口口径修正，MUST NOT 用眼距 / 模型显示尺度 / 纹理平铺尺度等补偿量掩盖比例差。比例的裁决结论属 `[待核]` 表现层参数，须经真窗口人工拍板后写入常量、不冻结进权威定义（ADR 0002 §5 / ADR 0005）。

#### Scenario: 视区与 aspect 随窗口尺寸同源变化

- **WHEN** `WindowEvent::Resized` 到达或 HUD 高度参数变化，且以 16:9 / 4:3 逻辑尺寸分别完成一次布局
- **THEN** 内容区矩形、`aspect`、`Camera::matrix` 与 `ScreenProjection` 由同一组参数构造、框选与拾取不出现第二套投影口径，仅更新内容区 `aspect` 与交换链尺寸、`step()` 不被触发、帧号与状态哈希不变；CPU 回归直接复算内容区高比与 aspect，缺同源构造或两处比例不一致即失败

#### Scenario: 不以眼距补偿掩盖视口比例差

- **WHEN** 在同一 `zoom` 与内容区 `aspect` 下对比视口口径修正前后 target 平面的可视世界宽度、模型显示尺度与纹理平铺尺度
- **THEN** 差异由内容区比例本身吸收、不靠眼距比率常量做等价补偿，水平视野与经典内容区同量级、不压成特写也不放大成全图俯瞰；CPU 回归断言内容区高比与 aspect 的联动关系，把比例差退回旧值而保留眼距补偿即失败，元断言防止判据退化为恒真

#### Scenario: 视口口径改坏验红

- **WHEN** 在测试内把内容区比例退回旧值、令 `aspect` 与投影矩阵不同源，或重新启用眼距补偿量掩盖比例差
- **THEN** 「视区与 aspect 随窗口尺寸同源变化」「不以眼距补偿掩盖视口比例差」判据在缺陷态失败、正式态通过，元断言证明判据非恒真；缺陷态 / 修复态命令输出留 gitignored 本机 `target/`，无法构造缺陷态时在 `design.md` 登记理由与替代证据（`CODEBUDDY.md §5`）

### Requirement: 真窗口与夹具单套 yaw 口径

真窗口与单机 / 离屏夹具 SHALL 共用同一套相机 yaw / 初始视角口径，夹具专用开局 yaw MUST NOT 经由 `crates/w3-client/src/app.rs:485-489` 的两路分支、`sync_local_seat` 每帧调用链等任一入口进入真窗口呈现路径（`None` 经 `camera.rs:126-128` 设 `yaw=OPENING_YAW=−52°`）；开局取景距离 / 近远裁剪面口径 MUST 以取证结论的 `[待核]` 语义登记、不冻结进常量。相机位姿仍 SHALL 是 `f32` / `f64` 表现层只读派生，MUST NOT 反写 `RtsMatch` / 进状态哈希 / 进 `SNAPSHOT_VERSION` 定义的快照（ADR 0002 §1 / §5 / ADR 0005）。

#### Scenario: 真窗口与夹具共用单套 yaw（两路分支 + 每帧入口）

- **WHEN** 分别以 `app.rs:485-489` 的 `Some(pan)` 分支与 `None` 分支构造开局相机，并额外经 `with_local_seat`（`app.rs:464`）/ `apply_local_seat`（`app.rs:469`）/ `sync_local_seat`（`app.rs:557`）与 `app.rs:1567` 每帧调用链推进若干整数逻辑帧，与单机 / 离屏夹具入口一并复核
- **THEN** 两路分支与每帧入口的 yaw / 初始视角均由同一组具名参数给出，夹具专用开局 yaw（`camera.rs:126-128` 的 `OPENING_YAW=−52°`）不出现在真窗口呈现路径；`seat_camera_pan=None` 的 else 分支 MUST NOT 把夹具 −52° 带进真窗口，CPU 回归 MUST 复算两路与每帧路径的 yaw 并断言相等、只修 `Some(pan)` 而漏判 else 即失败（元断言防恒真，避免 apply 后复现「改了多遍还是错」）；逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节和未操作相机的实例一致、`cargo test -p w3-core --test determinism` 全绿、`git diff -- crates/w3-core/` 为空

#### Scenario: 取景距离与裁剪面口径不冻结待核数值

- **WHEN** 复核开局取景距离、近远裁剪面与 `[待核]` 语义登记
- **THEN** 只出现「经典取值与本项目口径的量级差异」语义结论与证据锚、不出现逐字数据表或把 `[待核]` 数值写进常量 / 权威定义；裁决前保持既有具名常量、结论改变四件套任一 artifact 时按 `CODEBUDDY.md §8` 同步回查其余三份并重走规格门

#### Scenario: 真窗口人工清单待人工

- **WHEN** 复核真窗口人工观感清单（主城与农民朝向、相机镜头角度与经典 / Warsmash 对照、内容区构图、框选与拾取、`WindowEvent::Resized` 后 aspect、30 Hz 冻结帧）
- **THEN** 逐项保持 `- [ ]` 与「待人工 / 不标通过」，不以 CPU 回归、离屏 A-B 截图或 CI 全绿覆盖人工验收，CI MUST NOT 声称已验证 GPU 窗口或真实画面，已知限制 / 无证据项如实标注未执行、不冒充通过
