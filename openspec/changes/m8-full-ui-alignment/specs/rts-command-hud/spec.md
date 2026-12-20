# Spec Delta

## MODIFIED Requirements

### Requirement: UI 文案 i18n 与可见性

UI 文案 SHALL 走 i18n 层，MUST NOT 进入日志、权威状态或状态哈希；HUD 所有文字层 SHALL 以已启用的开源内置字体正常显示；MUST NOT 向仓库提交字体文件。中文上屏（CJK 字形）SHALL 留后续独立 change（涉及新增字体依赖与许可证人工拍板）。M8 收口按用户 2026-12-20 拍板就地订正：HUD 文字层 SHALL 优先以**玩家本机合法客户端导出字体**运行时加载的 CJK 字形显示中文 i18n 文案（路径由 gitignored 本机配置提供、MUST NOT 入库、许可证与 ADR 0001 复核由人工核对登记），缺字体时中性回落到 `default_fonts` 内置开源字体与 ASCII 文案并以英文结构化 `key=value` 日志明确报告；HUD 布局 SHALL 由 FDF 布局投影只读派生，仍 MUST NOT 反写模拟状态、仍 12 格命令卡与 R1.4 分层过滤不变（R13.1 / R13.6 / R1.4 / ADR 0002 §5）。本条订正按 `WC3-MELEE-RULES.md` §14 第 2 条注明日期（2026-12-20）与依据（用户拍板），不追溯改写归档件、不放宽「不向仓库提交字体文件 / 导出数据不入库」红线。

#### Scenario: 文字层可见

- **WHEN** 在有显示设备的桌面运行
- **THEN** 命令卡、选择面板、资源与队列文字均可读，无文字层整体缺失的降级

#### Scenario: 文案不进日志与哈希

- **WHEN** HUD 刷新中文或 ASCII 文案
- **THEN** 文案不写入任何 `log` 记录，`compute_state_hash()` 与快照字节不变

#### Scenario: M8 中文上屏与 FDF 布局只读派生

- **WHEN** 以本机导出字体与 FDF 布局装配 HUD，逐帧比较中文文案 / ASCII 文案 / 缺源中性回落三路径
- **THEN** 中文文案可读且无 CJK 缺字方框，三路径 `compute_state_hash()` / `capture_snapshot()` 字节一致、`first_difference()` 为 `None`，`git diff -- crates/w3-core/` 为空、三版本号仍 24（R13.6 / ADR 0002）

#### Scenario: M8 字体与布局缺失仍显式降级

- **WHEN** 字体 / FDF 布局源数据缺失或解码失败
- **THEN** 以英文结构化日志明确报告并降级到内置字体与既有程序化皮肤，12 格命令卡与 R1.4 过滤不变、金矿 / 树木 / 建筑 / 资源点 MUST NOT 响应 `Move`，模拟推进不变（R1.4 / `CODEBUDDY.md §3`）
