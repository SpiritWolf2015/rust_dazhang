# fdf-ui-layout Specification

## Purpose

定义从玩家本机合法导出的 FDF / 界面明文解析出经典 UI 布局、并作为表现层只读派生的系统行为契约；承接 R13.7 差距 `[取舍]` 与里程碑 `:72` 像素 / 视觉对齐人工验收线，零资产、零权威状态增量。

## Requirements

### Requirement: FDF 与界面明文的本机合法导出

系统 SHALL 扩展自研离线导出器，从玩家本机合法 MPQ 归档导出 FDF / 界面明文本机数据到 `local_data/` 下新增的可选导出目录；导出过程 MUST NOT 运行 war3 游戏、MUST NOT 依赖上游导出工具，产物 MUST NOT 提交进仓库或随发行物分发（ADR 0001 路径 A / ADR 0004 / `native-asset-export`）。导出目录路径 SHALL 由 gitignored 本机配置提供，MUST NOT 冻结进编译期常量或权威定义。

#### Scenario: 完整导出落盘且零入库

- **WHEN** 对本机合法 MPQ 运行一次含 FDF / 界面明文的完整导出，并以 `git ls-files` / `git status --short` 核对
- **THEN** `local_data/` 下产出对应明文文件、导出器自测与端到端加载用例全绿，仓库无任何 FDF 明文 / UI PNG / 字体资产被跟踪，`w3-core` 零改动

#### Scenario: 导出器不依赖上游工具链

- **WHEN** 在仅能读取 MPQ 文件字节的 Linux 环境运行导出器并核对依赖清单
- **THEN** 导出成功、不调用平台专属 API / 上游 `dev-setup` / Godot 工具链，`Cargo.lock` 无新增 Java / LibGDX / Netty 依赖

### Requirement: FDF 布局解析为表现层只读派生

系统 SHALL 自研解析 FDF / 界面明文的框架节点、锚点、继承与分辨率无关布局，产出稳定的表现层只读布局投影；解析结果 MUST NOT 进入权威状态、FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照（当前 24）或 `first_difference()`，MUST NOT 反写 `RtsMatch`（ADR 0002 §5 / R13.7）。布局消费 MUST 按稳定序，MUST NOT 引入 `HashMap` 迭代顺序、墙钟或 `f64` 权威坐标（ADR 0002）。

#### Scenario: 同一份 FDF 两次解析布局一致

- **WHEN** 对同一份本机导出 FDF 明文以双实例各解析一次并逐项比对锚点 / 父子继承 / 屏幕矩形投影
- **THEN** 两次布局投影逐字段相同、`compute_state_hash()` / `capture_snapshot()` 字节不变、`first_difference()` 为 `None`；以 CPU 回归与元断言防恒真验证

#### Scenario: 布局派生不触碰权威态

- **WHEN** 装配含 FDF 布局的对局并推进整数逻辑帧，同时核对 `git diff -- crates/w3-core/`
- **THEN** 布局只改变只读呈现投影、内核零改动，三版本号仍 24、golden hash `0x04767bcef9797bc6` 不变（R13.6 / ADR 0002）

### Requirement: 缺源数据与非法格式显式降级

系统 SHALL 在 FDF 明文缺失 / 解码失败 / 字段非法时以英文结构化 `key=value` 日志明确报告并降级到既有程序化皮肤布局，既有行为逐字节不变；MUST NOT 静默伪造布局、MUST NOT panic、MUST NOT 改变 30 Hz 帧推进或命令稳定排序（ADR 0002 / `CODEBUDDY.md §3`）。具体字段语义 / 锚点数值 `[待核]` 由人工或 VM 用本机合法导出数据或原版客户端核对消除，不冻结进权威定义（§14 第 2 条）。

#### Scenario: 缺 FDF 时中性回落

- **WHEN** 分别以完整 FDF 明文与缺失 FDF 目录装配同一对局并逐帧比较
- **THEN** 缺源路径产出与既有程序化皮肤一致的只读投影、逐帧 `compute_state_hash()` / `capture_snapshot()` 字节相同，英文日志含 `fallback=procedural_skin` 一类原因且模拟推进不变

#### Scenario: 非法 FDF 被显式拒绝

- **WHEN** 注入截断 / 未知字段 / 锚点循环继承的 FDF 明文
- **THEN** 以英文结构化原因显式拒绝该布局并降级，零权威状态写入、不静默迁移、不把 `[待核]` 合成值冒充原版真值
