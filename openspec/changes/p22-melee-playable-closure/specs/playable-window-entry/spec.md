# Spec Delta

## ADDED Requirements

### Requirement: 可玩入口经 AI 驱动装配且不改权威状态

系统 SHALL 让 FNV 单路径可玩窗口入口经 AI 驱动装配（帧冻结 AI 脚本 + 敌方主城胜负检测）而非通用步进客户端启动；该装配只消费既有公开命令面与只读视图、MUST NOT 改权威状态 / 状态哈希 / 快照 / 三版本号、MUST NOT 出现第二套呈现管线；表现层只读派生（R10.5 / R12.4 / ADR 0002）。

#### Scenario: 入口装配只读且确定性零冲击（R10.5 / ADR 0002）

- **WHEN** 可玩窗口入口装配 AI 驱动对局并推进整数逻辑帧
- **THEN** 装配只经既有 `submit_gameplay_command` / `read_view()` 等公开只读与提交接口；`w3-core` 零 diff、三版本号 17 与 golden hash `0xdefcd1bb1abd39b1` 不变；呈现复用既有 `ClientApp`、不新增第二套管线

#### Scenario: 装配缺必需摆放显式失败（ADR 0004 / 显式失败不静默降级）

- **WHEN** 入口装配的地图摆放缺 AI 主城 / AI 农民 / 金矿任一必需项
- **THEN** 窗口启动前显式报错、不产生半初始化对局、不静默回退合成默认；元断言证明完整摆放正式态可启动、判据非恒真
