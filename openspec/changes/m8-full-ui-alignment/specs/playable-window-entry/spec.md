# Spec Delta

## MODIFIED Requirements

### Requirement: 内置开源字体与 HUD 文字可见

系统 SHALL 启用 egui 0.37 的 `default_fonts` feature，使用编译期内嵌的开源字体让 HUD 文字层（含按键提示）正常显示；MUST NOT 复制任何字体文件进仓库。M8 收口按用户 2026-12-20 拍板就地订正：系统 SHALL 允许**可选**运行时读取玩家本机合法客户端导出字体（路径由 gitignored 本机配置提供、MUST NOT 入库），为 i18n 中文文案提供 CJK 字形；缺字体时 SHALL 中性回落 `default_fonts` 内置开源字体与 ASCII 文案，MUST NOT 改变模拟推进。字体许可证 SHALL 在 `NOTICE.md` 登记，本机导出字体的许可证与 GPLv3 兼容性、ADR 0001 复核结论由程序员本人拍板（`CODEBUDDY.md §10` 人工独占）。字体数据为空时 MUST 走 `HudAssets::degraded()` + 英文结构化 `key=value` 降级日志。本条订正按 `WC3-MELEE-RULES.md` §14 第 2 条注明日期（2026-12-20）与依据（用户拍板），不追溯改写归档件、不放宽「不复制任何字体文件进仓库 / 导出数据不入库」红线（R13.1 / R13.6 / R13.7）。

#### Scenario: HUD 文字与按键提示可见

- **WHEN** 在有显示设备的桌面运行 example
- **THEN** HUD 窗口显示资源 / 人口 / 生产队列与 `LMB drag` / `RMB` / `Q` / `T` / `C` / `WASD` / `Wheel` / `Z/X` 操作提示，无 `hud font unavailable` 降级日志

#### Scenario: 资源缺失仍显式降级

- **WHEN** `FontDefinitions::default()` 的 `font_data` 为空
- **THEN** `HudAssets::prepare` 返回 `EmptyFontData`，文字元素不绘制、英文日志明确报告，模拟推进不变

#### Scenario: 字体许可证边界

- **WHEN** 校验 `w3-client/Cargo.toml`、`Cargo.lock` 与 `NOTICE.md`
- **THEN** `default_fonts` 已启用、`Cargo.lock` 仅新增 `epaint_default_fonts` 传递包、`NOTICE.md` 登记 `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0`，仓库无任何字体资产文件

#### Scenario: M8 本机导出字体可选加载与零入库

- **WHEN** 配置指向本机合法导出字体并运行 example，随后核对 `git ls-files` / `NOTICE.md`
- **THEN** 中文 HUD 文案可读且无 CJK 缺字方框，`default_fonts` 仍启用为中性回落，仓库零字体资产、许可证登记与人工核对结论一致；逐帧 `compute_state_hash()` / `capture_snapshot()` 字节不变（ADR 0002）

#### Scenario: M8 缺源中性回落逐字节不变

- **WHEN** 不配置字体目录时运行同一 example 并与既有 ASCII 基线比较
- **THEN** 文字层与既有行为逐字节相同、英文日志明确报告降级原因，30 Hz 整数帧推进与命令稳定排序不变（ADR 0002 §2-3）
