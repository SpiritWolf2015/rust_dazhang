# classic-menu-skin Specification

## Purpose

定义前置菜单（主菜单 → 局域网大厅 → 新建 / 加入 → 房间）用本机合法导出 UI 贴图拼装经典皮肤的系统行为契约，保持只读菜单状态与动作链路不变、零资产入库。

## Requirements

### Requirement: 前置菜单经典皮肤拼装

系统 SHALL 用玩家本机合法导出的 UI PNG 与 FDF 布局投影拼装前置菜单皮肤，替换 egui 默认控件外观；菜单 SHALL 继续只读消费菜单状态并只产出菜单动作，MUST NOT 持有窗口 / GPU / 网络句柄或改权威状态（`crates/w3-client/src/menu/ui.rs` / R13.7）。选族 / 颜色 / 队伍 / 血量百分比 / 地图选项等既有字段与 i18n 文案边界 MUST 不变（S1 / R13.1 / `CODEBUDDY.md §3`）。

#### Scenario: 经典皮肤下菜单动作链路不变

- **WHEN** 以完整本机 UI 贴图装配菜单，逐屏走主菜单 → 局域网大厅 → 新建 / 加入 → 房间并采集动作序列
- **THEN** 动作序列与无皮肤的既有行为逐字段相同、无新增命令来源标记，`compute_state_hash()` / `capture_snapshot()` 字节不变，`git diff -- crates/w3-core/` 为空

#### Scenario: 皮肤资源不入库

- **WHEN** 菜单皮肤装配完成后核对 `git ls-files` 与资产扫描门禁
- **THEN** 零 UI PNG / FDF 明文 / 字体资产被跟踪，`config.toml` 与本机导出路径不入库（ADR 0001 / R12.6）

### Requirement: 菜单皮肤缺失与非法资源显式降级

系统 SHALL 在 UI 贴图缺失 / 解码失败时以英文结构化 `key=value` 日志明确报告并降级为既有 egui 控件绘制，MUST NOT panic、MUST NOT 阻断菜单动作、MUST NOT 改变模拟推进（ADR 0002 / `CODEBUDDY.md §3`）。皮肤 MUST 为表现层只读派生，MUST NOT 进权威状态 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()`。

#### Scenario: 缺贴图降级且动作仍可用

- **WHEN** 以空 UI 贴图目录装配菜单并触发新建 / 加入 / 开始等动作
- **THEN** 菜单动作与缺源前逐字段相同、英文日志明确报告降级原因，逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节不变

#### Scenario: 非法贴图逐槽降级

- **WHEN** 注入单张解码失败的 UI 贴图并装配菜单
- **THEN** 仅该槽降级、其余槽继续加载，英文日志含槽位与 `scope=presentation_only` 一类原因，无静默整体替换
