# Spec Delta

## ADDED Requirements

### Requirement: 真实小地图底图与显式降级（S3 / R10.1 / R10.5 / R13.4 / R13.7 / ADR 0001）

HUD 小地图 SHALL 以本机合法导出地形 / 地表数据栅格化的**真实底图**作为首选底图，MUST NOT 把 `MINIMAP_PROCEDURAL_GRID=32` 的逐格 `rect_filled` 纯色程序化底当作真地图呈现。缺真图时 MUST 显式降级到程序化底并以英文结构化 `key=value` 记录 `reason=` / `fallback=procedural_backdrop`，MUST NOT 静默画黑块（ADR 0002 §5）。底图 MUST 为表现层只读派生、栅格化产物不入库（S3 / R10.1 / R10.5 / R13.4 / R13.7 / ADR 0001）。

#### Scenario: 真实底图替代模糊纯色格底（R10.1 / R13.7）

- **WHEN** 以真实导出 Echo Isles 地形高度场 / `groundTextures` / `mainGroundType="L"` 与 `TerrainArt/Terrain.yaml` 的 `minimap_color` 栅格化并在可玩窗口刷新小地图
- **THEN** 小地图呈现 256 画布、Nearest、写入 Y 翻转的真实底图（崖灰 / 地表色 / 水深浅 / 不可玩区暗化可分辨），不再由 32×32 逐格 `rect_filled` 生成模糊底；`git ls-files` 无 MPQ 派生 PNG / JSON / `minimap.json` 入库、`python tools/verify_all.py` 资产扫描通过（ADR 0001 / `UPSTREAM.md:92`）

#### Scenario: 缺真图时显式降级且不改确定性（R10.1 / R10.5 / R13.4）

- **WHEN** `minimap_image` 未配置且栅格化输入缺失，冒烟入口以 `minimap image unavailable: reason=export_has_no_war3mapMap_png fallback=procedural_backdrop` 降级，随后玩家点击小地图或 `Alt`+`G` 发信号
- **THEN** 日志为英文 `key=value`、程序化底不冒充真地图；点击小地图只平移表现层相机、MUST NOT 生成 `Move` / 任何权威命令，`Alt`+`G` 信号为表现层只读（R13.4 / R1.1 / R1.4）；逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节不变（R10.5 / ADR 0002 §5）

### Requirement: 小地图归一化轴与权威坐标对齐（S3 / R10.1 / R10.5 / R13.6 / ADR 0004）

小地图底图、单位点 / 金矿 / `sloc` 图标、相机视口框与迷雾叠加 SHALL 共用同一归一化轴与同一 WC3 水平 X/Y 坐标系（UV 北朝上、`centerOffset` 由 `origin` 承担、`v=1.0-v` 至多一次翻转），并 SHALL 与 `lan-playable-window` 的「CPU 回归锁定轴向口径」判据逐项对齐。迷雾三态网格 / 已探索层 / 当前可见 MUST 保持表现层只读派生，MUST NOT 进权威状态 / 状态哈希 / 快照 / `first_difference()`（R10.5 / `fog-of-war/spec.md`「迷雾 MUST NOT 进权威状态、状态哈希、快照与差异诊断」）。四层轴向口径属 `[待核]`：是否 y 翻转 / `centerOffset` 符号 / 留边锚冲突须由人拍板，MUST NOT 由实现方臆造（`decision-memo.md` 待确认项 Q1 / Q2）。

#### Scenario: 归一化轴一致与迷雾叠加只读（R10.1 / R10.5 / ADR 0004）

- **WHEN** 同时存在 VISIBLE / FOGGED / MASKED 格内的己方 / 敌方单位、野怪、中立商店并刷新小地图底图、图标、视口框与 `draw_fog_overlay` 黑色 alpha
- **THEN** 底图像素、单位点 / 图标、视口框与迷雾遮罩在同一归一化轴下逐项对齐（Y 翻转至多一次），只有 VISIBLE 格敌方单位点进入 `MinimapModel.points`（R10.1 / `rts-command-hud/spec.md`「小地图」）；迷雾遮罩独立于底图、不反写 `RtsMatch`、逐帧哈希与快照字节不变（R10.5 / ADR 0002 §5）

#### Scenario: 轴向口径改坏验红（R13.6 / CODEBUDDY.md §5 形态①）

- **WHEN** 在 CPU 回归缺陷态把小地图归一化轴单独翻 Y、把图标 / 视口框改用另一套缩放，或把迷雾网格塞进 `Snapshot`
- **THEN** 轴向对齐判据 / 隔离回归断言在缺陷态返回失败、恢复正式态后通过，元断言防恒真；`cargo test -p w3-core --test determinism` 全绿、`git diff -- crates/w3-core/` 为空（R13.6 / ADR 0002）
