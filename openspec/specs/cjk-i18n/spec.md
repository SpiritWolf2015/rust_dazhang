# cjk-i18n Specification

## Purpose

定义本机合法导出字体的运行时加载与中文 i18n 文案上屏的系统行为契约，承接 `i18n.rs:9-10`「中文上屏留后续独立 change」与 R13.7 差距 `[取舍]`，保持 UI 文案不进日志 / 权威状态 / 哈希 / 快照。

## Requirements

### Requirement: 本机客户端导出字体运行时加载

系统 SHALL 运行时加载玩家本机合法客户端导出的字体文件（路径由 gitignored 本机配置提供），为 egui 文字层提供 CJK 字形；字体文件 MUST NOT 提交进仓库、MUST NOT 随发行物分发、MUST NOT 冻结进编译期常量或权威定义（ADR 0001 路径 A / ADR 0004）。字体许可证与 GPLv3 兼容性、ADR 0001 复核结论 SHALL 由人工核对并登记（许可证变更属 `CODEBUDDY.md §10` 人工独占），MUST NOT 由 AI 代签。

#### Scenario: 中文上屏且零资产入库

- **WHEN** 以本机导出字体装配窗口并核对 `git ls-files` / `NOTICE.md` 登记
- **THEN** 菜单与 HUD 中文文案可读、无 CJK 缺字方框，仓库零字体资产文件、许可证登记与人工核对结论一致

#### Scenario: 字体不可用显式降级

- **WHEN** 字体路径未配置 / 文件缺失 / 解码失败
- **THEN** 以英文结构化 `key=value` 日志明确报告并降级到 `default_fonts` 内置开源字体与 ASCII 文案，文字元素按既有 `HudAssets::degraded()` 口径不绘制或降级，模拟推进不变

### Requirement: 中文 i18n 文案的只读边界

系统 SHALL 把 i18n 文案由 ASCII 扩为中文，文案 SHALL 只存在于表现层，MUST NOT 进入任何 `log` 记录、权威状态、FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照（当前 24）或 `first_difference()`（`CODEBUDDY.md §3` / R13.6 / ADR 0002 §5）。键位 / 命令卡 / 输入翻译链 MUST NOT 因文案语言变化而新增命令来源标记或改变 R1.4 分层可移动性过滤（R1.4 / R13.1）。

#### Scenario: 文案语言不改逐帧哈希

- **WHEN** 分别以 ASCII 与中文 i18n 文案装配同一对局并逐帧比较
- **THEN** 两者 `compute_state_hash()` / `capture_snapshot()` 字节一致、`first_difference()` 为 `None`，命令面命令逐字段相同、不带命令来源标记

#### Scenario: 文案不进日志与权威态

- **WHEN** HUD / 菜单刷新中文文案并触发键盘与命令卡点击
- **THEN** 中文文案不写入任何 `log` 记录（日志仍英文结构化），金矿 / 树木 / 建筑 / 资源点 MUST NOT 响应 `Move`、框选含建筑时只为可移动单位生成 `Move`（R1.4 / `CODEBUDDY.md §3`）
