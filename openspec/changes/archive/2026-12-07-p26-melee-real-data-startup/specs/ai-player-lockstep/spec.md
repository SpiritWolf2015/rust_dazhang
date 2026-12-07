# 派生实体下 AI 目标合法性增量

## MODIFIED Requirements

### Requirement: 联机可玩窗口 AI 席位由 run_ai 唯一决策

Melee 真人对 AI SHALL 只以冻结开局帧 0 的 `SetAi{enabled:true}` 启用对手席 2；双真人 MUST NOT 发 `SetAi`、MUST 无 AI 目标。`SetAi` 的 `GameplayCommand.player_id` SHALL 是目标；未分配 / 中立目标不得开启，错席关闭不得清除他席。`is_playable_ai_target` 的「Spawn 确立的存活归属实体」判据 MUST 在静态预放改派生后继续成立：派生实体 MUST 由同一冻结身份在 `RtsMatch` 创建时按稳定顺序确立存活归属，未确立者不得成为 AI 目标。各端 `run_ai` 重算口径 MUST NOT 改变、只择该席实体，AI 决策 MUST NOT 进联机命令帧流或回放（R1.1 / R12.2 / R12.4 / R12.7 / ADR 0002 / ADR 0005）。

#### Scenario: 联机窗口不注入 AiScript（R12.7 / 被否台账 R1 / R2）

- **WHEN** 双真人和人机 Melee 开局后，在两席与中立方各设能触发旧 AI 扫描的空闲实体，静态摆放由派生建立
- **THEN** 双真人没有对战玩家 AI 决策；人机只有席 2 被 `run_ai` 控制，席 1 和中立不受该逻辑操作；命令批不含外部 `AiScript` 的训练、施法或退出命令，既有本地夹具仍不双重发命令

#### Scenario: 注入 AiScript 被显式拒绝（改坏验红，CODEBUDDY.md §5 形态①）

- **WHEN** 生产联机输入尝试用未登记的 AI 席上行 `AiScript`，或从真人常规输入发 `SetAi`（R12.2 / R12.7）
- **THEN** 均不进入联机权威批，反例经接入旧逻辑验红；不改仅本地开发夹具的外部脚本入口

#### Scenario: 错席关闭与无效目标不影响已启用席（R1.1 / R12.4 / R12.7）

- **WHEN** 在内核命令路径为合法敌席开启 AI 后，对其他席发关闭，再尝试为中立 / 未分配席开启，最后关闭原目标
- **THEN** 错席关闭不影响原目标及日程，无效开启不获得目标；关闭原目标使其停算，不改变实体本身的 owner，断言能识别旧实现忽略目标的缺陷

#### Scenario: 派生实体下 AI 目标合法性不退化（R1.1 / R12.4 / R12.7）

- **WHEN** 静态预放改由冻结身份派生后，以同一 seed 构造两台同源对局并启用席 2 的 AI，另以缺陷态让派生实体未确立存活归属却尝试成为 AI 目标
- **THEN** 正式态 `is_playable_ai_target` 仍只接受由 Spawn / 派生创建路径确立的存活归属实体，两台逐帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`、各端 `run_ai` 重算一致；缺陷态对应回归验红，不出现中立 / 无主实体被 AI 接管
