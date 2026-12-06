# Spec Delta

## ADDED Requirements

### Requirement: FNV 一局对战的可玩入口接上 AI 驱动与胜负检测

系统 SHALL 让「FNV 空间装配的一局 Melee 对战可装配并打完」既有 Requirement 对应的唯一可玩入口实际接上 AI 驱动装配：帧冻结 AI 命令脚本、按真实摆放派生的敌方主城逐帧存活检测、摧毁后经既有 `resolve_victory` 结算；不改既有 Requirement 语义（R11.1 / R11.4 / R12.7 / ADR 0002 §3 §4）。

#### Scenario: 唯一入口由 AI 驱动装配并打完一局（R11.1 / R12.7）

- **WHEN** FNV 空间一局对战经唯一可玩入口（AI 驱动装配）推进至敌方主城被摧毁
- **THEN** 产生唯一胜者与结算帧、只结算一次且按稳定顺序；AI 命令目标落在当前对局 `FrozenDefinitions`；逐帧哈希一致、`first_difference()` 为 `None`（R12.4）

#### Scenario: A 组夹具入口不退化（CODEBUDDY.md §5）

- **WHEN** 既有 `playable.rs` 冒烟窗口与 `tests/**` 集成夹具分别运行
- **THEN** 各自既有产出逐字节不变、回归全绿；A 组夹具不构成本 change 的第二条可玩路径、不被改成 AI 驱动装配
