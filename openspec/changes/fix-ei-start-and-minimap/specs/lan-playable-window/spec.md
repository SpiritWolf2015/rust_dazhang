# Spec Delta

## ADDED Requirements

### Requirement: 初始主城与开局镜头落在真实 sloc 出生点（S1 / R1.1 / R4.1 / R11.5 / R12.1 / R12.7）

联机可玩窗口 SHALL 由本机合法导出地图的**两个初始 `sloc` 出生点**（非分矿 `ngol` 位置）派生两席初始主城落点，并 SHALL 由同一落点单源派生一次性开局镜头焦点；主城与镜头 MUST NOT 落在单机 `melee` 夹具硬编码的 `LOCAL_START` / `AI_START` / `OPENING_PAN` 偏移上。主城是建筑、金矿是资源点（R1.1），主基地为资源送回点（R4.1）；重开沿用相同冻结定义与开局脚本（R11.5）；席位映射与冻结开局命令仍按 R12.1 / R12.7 / ADR 0004。落点与镜头取景 MUST 为表现层 / 装配层只读派生，MUST NOT 新增权威状态、进状态哈希或由 `SNAPSHOT_VERSION`（当前 19）定义的快照（R10.5 / ADR 0002 §5）。

#### Scenario: 两席主城落在 sloc 而非分矿（R1.1 / R4.1 / R12.1）

- **WHEN** 以真实导出 Echo Isles（两个 `sloc`、四个 `ngol`）经 `tools/lan_smoke.py` → `w3-client --example lan_melee` → `assemble_for_lan` / `LanOpening::from_melee` / `SeatPlan::from_map` 装配并读取两席主城与开局镜头焦点
- **THEN** 两席主城落点与两个 `sloc` 的 `/64` 投影一致、与任一 `ngol` 位置不一致，镜头焦点由该主城落点单源派生；主城（建筑）与金矿（资源点）不因取景变化改变位置、不生成 `Move`（R1.1 / R1.4）；`git diff -- crates/w3-core/` 为空、三版本号仍 19、逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节不变（ADR 0002 §6-8）

#### Scenario: 联机与夹具路径口径一致（R11.5 / R12.7 / R13.5）

- **WHEN** 分别以联机路径与单机 `melee` 夹具路径装配，并核对开局脚本、席位目标与界面键镜头平移 / 旋转 / 缩放
- **THEN** 两条路径的落点口径一致（不再出现 `setup.rs:34-60` / `camera.rs:31-35` 的硬编码偏移口径差），重开后不残留上一局权威状态（R11.5）；AI 席位仍由冻结开局命令目标指定（R12.7）；镜头操作只改表现层参数、逐帧状态哈希不变（R13.5 / R10.5 / `wc3-viewport-parity/spec.md`「相机与布局状态保持表现层只读」）

### Requirement: CPU 回归锁定轴向口径（S1 / S2 / R1.1 / R10.5 / R13.6 / ADR 0004）

系统 SHALL 提供一条可执行 CPU 回归，断言「权威坐标 ↔ 地形高度场 / 树 / 金矿 ↔ 相机 ↔ 小地图归一化轴」共用同一 WC3 水平 X/Y 坐标系、`centerOffset` 由 `origin` 承担、`tileSize=128` 与 `WORLD_SCALE=1/64` 缩放口径一致、Y 翻转至多一次（ADR 0004:24-26 f64 原样冻结不平移）；回归 MUST 含 `CODEBUDDY.md §5` 形态①反向验证（改坏验红）与元断言防恒真。该 CPU 判据 SHALL 取代「拉远相机人工复核」（用户 2026-12-09 明确否定，人工确认项），MUST NOT 把人工观感当作轴向正确性依据。回归本身 MUST NOT 新增权威状态、不进状态哈希 / 快照 / `first_difference()`（R10.5 / R13.6 / ADR 0002）。

#### Scenario: 四层轴向对齐断言与改坏验红（R1.1 / R10.5 / ADR 0004）

- **WHEN** 以本机导出的 `centerOffset` / `tileSize` / 129×97 高度场与两个 `sloc` 构造地形顶点、装饰物、金矿、相机焦点与小地图归一化像素，并在缺陷态故意给小地图或相机单独加一次 Y 翻转 / 平移
- **THEN** 正式态四层坐标在同一坐标系下逐项对齐、断言通过；缺陷态断言返回失败、恢复正式态后通过，元断言防止判据恒真；`compute_state_hash()` 与 `capture_snapshot()` 字节不变、`first_difference()` 为 `None`（R10.5 / R13.6 / ADR 0002 §6-8）

#### Scenario: 回放与同源装配不受轴向修正影响（S2 / R12.4 / R12.7）

- **WHEN** 以相同冻结定义 / 内容哈希 / 种子在两端派生装配并逐帧重放同一命令序列
- **THEN** 两端派生落点与轴向口径一致、`defs_hash` / `content_hash` 相等、逐帧哈希一致（R12.4）；回放录像不含导出数据 / 资产（R12.6）；轴向修正不引入第二套坐标系或第二份权威状态（ADR 0002 / ADR 0005 canonical 约束）
