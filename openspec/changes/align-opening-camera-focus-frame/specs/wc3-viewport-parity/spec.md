# Spec Delta

## ADDED Requirements

### Requirement: 开局焦点绝对坐标与相机相对平移同源换算

系统 SHALL 把本席 `sloc` 落点 + 同一取景 pad 派生的**绝对世界焦点**与 `Camera::eye_and_target` 的**相对地形中心平移**口径显式换算到单一接缝，真窗口、单机 / 离屏夹具与每帧入口 MUST 由同一组参数给出相同的实际取景 `target`；MUST NOT 把绝对焦点直接当相对平移、MUST NOT 由各夹具各自重复补偿一次地形中心，且 MUST NOT 以眼距 / FOV / 模型显示尺度 / 纹理平铺尺度等补偿量掩盖取景焦点偏差。焦点与换算全是 `f32` 表现层只读派生，零新增权威状态、不进 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION`（当前 19，以 `crates/w3-core/src/snapshot.rs` 实测为准、本 change 零 bump）定义的快照（ADR 0002 §5 / ADR 0005）。取景构图是否因此与经典画面一致属 `[待核]` 视觉 oracle、须真窗口人工拍板，不冻结进权威定义、不冒充 1:1 复刻。

#### Scenario: 两路分支与每帧入口的取景焦点同源

- **WHEN** 分别以 `crates/w3-client/src/app.rs:485-491` 的 `Some(pan)` 分支与 `None` 分支构造开局相机，并额外经 `with_local_seat`（`app.rs:464`）/ `apply_local_seat`（`app.rs:471`）/ `sync_local_seat`（`app.rs:563`）与 `app.rs:1555` 每帧调用链推进若干整数逻辑帧，与单机 / 离屏夹具入口一并复核
- **THEN** 各入口 `Camera::eye_and_target` 的 `target` 均等于同一绝对焦点（本席 `sloc` 投影 + `opening_view_pad()`），`target` 与 `地形中心 + pan` 的换算由同一接缝给出、不由夹具各自补一次 `-center`；CPU 回归直接复算 `focus - center` 并断言与 `target` 一致，漏掉换算或把 `center` 当补偿量即失败，元断言防止判据恒真；逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节和未操作相机的实例一致、`cargo test -p w3-core --test determinism` 全绿、`git diff -- crates/w3-core/` 为空

#### Scenario: 换算改坏验红

- **WHEN** 在测试内经生产展开路径注入三类缺陷态：① 不换算（绝对焦点直接当相对平移）；② 换算重复叠加地形中心；③ 把地形中心 / 眼距比率当连续补偿量注入
- **THEN** 「两路分支与每帧入口的取景焦点同源」判据在三类缺陷态失败、正式态通过，元断言证明判据非恒真；缺陷态 / 修复态命令输出留 gitignored 本机 `target/`，无法构造缺陷态时在 `design.md` 登记理由与替代证据（`CODEBUDDY.md §5` 形态① / ②）

#### Scenario: 真窗口人工清单待人工

- **WHEN** 复核真窗口人工观感清单（主城与 5 农民入镜构图、镜头角度与经典 / Warsmash 对照、内容区 aspect 与框选拾取、`WindowEvent::Resized` 后构图、30 Hz 冻结帧）
- **THEN** 逐项保持 `- [ ]` 与「待人工 / 不标通过」，不以 CPU 回归、离屏 A-B 截图或 CI 全绿覆盖人工验收，CI MUST NOT 声称已验证 GPU 窗口或真实画面，构图变化与实机 1:1 未校准如实标注、不冒充通过
