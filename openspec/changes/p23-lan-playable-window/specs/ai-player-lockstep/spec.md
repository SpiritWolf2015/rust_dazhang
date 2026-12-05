# Spec Delta

## ADDED Requirements

### Requirement: 联机可玩窗口 AI 席位由 run_ai 唯一决策

联机可玩窗口 SHALL 以开局冻结命令夹具中的 `SetAi{enabled:true}` 启用 `w3-core` 既有 `run_ai` 作为 AI 席位唯一决策源；`AiScript` 外部帧冻结命令脚本 MUST 只留在本地开发夹具 `examples/melee.rs`，MUST NOT 经 relay 广播注入联机 `CommandBatch`、不启用「双模式可切换」（R12.7 / R12.2 / §0.3 T5 / S1）。

#### Scenario: 联机窗口不注入 AiScript（R12.7 / 被否台账 R1 / R2）

- **WHEN** 联机窗口装配并推进一局，AI 席位由 `run_ai` 各端确定性重算
- **THEN** 联机 `CommandBatch` 只含冻结开局夹具与真人玩家命令、无 `AiScript` 的 `Train` / `Cast` / `Leave` 命令；`SetAi{enabled:true}` 与本地夹具 `SetAi{enabled:false}` 二值互斥、不双重发命令；两端逐帧 `compute_state_hash()` 相等

#### Scenario: 注入 AiScript 被显式拒绝（改坏验红，CODEBUDDY.md §5 形态①）

- **WHEN** 缺陷态把 `AiScript` 外部命令经 relay 帧流注入联机 session
- **THEN** 联机 session 只保留 `run_ai` 单一源、该注入路径显式失败或不被接受、不产生双份 AI 命令；判据在缺陷态失败、正式态通过
