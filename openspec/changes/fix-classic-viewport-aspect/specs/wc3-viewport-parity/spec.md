# Spec Delta

## MODIFIED Requirements

### Requirement: 经典六档相机参数化

`w3-render::Camera::matrix` SHALL 用显式命名的表现层常量表达经典 `UI/MiscData.txt [Camera]` 的六档联动结构（AOA → 俯角、FOV、Distance、NearZ / FarZ），并把 `distance` / `zoom` 映射到该结构；俯角 MUST 落在经典 21°–56° 区间、垂直 FOV MUST 落在 35°–70° 区间（35° 为 Warsmash 垂直全角语义、50° 试验值、70° 数据源值，非实机校准结论）。开局档位 / 具体俯角 / FOV 属 `[待核]` 表现层参数，MUST 以视觉 oracle 由人拍板后写入常量，不冒充已核实经典事实、MUST NOT 把 MPQ 派生数值写入仓库。开局视野宽度 SHALL 由眼距 / 模型显示尺度 / 纹理平铺尺度联动校准到经典内容区同量级（`crates/w3-render/src/gpu/mod.rs:119-120`），MUST NOT 因单独收窄 FOV 而过度放大模型或使纹理显粗；参数 MUST NOT 由墙钟 / 刷新率 / 权威状态推导。

#### Scenario: 六档语义与区间判据

- **WHEN** 以默认可玩入口参数构造 `Camera::matrix` 并对同一地形生成 MVP
- **THEN** 俯角 / FOV 由具名常量给出而非散落字面量、复算值分别落在 21°–56° 与 35°–70°（35° 为允许下界），且常量结构可表达六档 AOA / FOV / Distance 联动；CPU 断言直接读取常量并复算夹角，缺常量或把下界收窄回 50° 即失败；该常量为 `f32` 表现层状态，本 change 无新增权威状态、不进入 FNV-1a 状态哈希与 `SNAPSHOT_VERSION` 定义的快照

#### Scenario: 视野尺度不退化

- **WHEN** 在同一 `zoom` 与内容区 `aspect` 下对比改造前后 target 平面的可视世界宽度、模型显示尺度与纹理平铺尺度
- **THEN** 水平视野与经典内容区同量级（不因收窄 FOV 而把画面压成特写、也不放大成全图俯瞰），眼距 / 模型显示尺度 / 纹理平铺尺度 MUST 由同一组具名常量联动校准、不因单独把 FOV 常量改到 35° 而过度放大模型或使纹理显粗，且 `ScreenProjection` 与 `Camera::matrix` 由同一组参数构造、框选与拾取不出现第二套投影口径
