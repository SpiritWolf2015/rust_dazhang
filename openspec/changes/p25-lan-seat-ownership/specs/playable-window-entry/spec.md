# 可玩窗口入口 — Melee Relay 增量

## MODIFIED Requirements

### Requirement: 联机窗口入口参数化且跨机 LAN 可连

系统 SHALL 保留 `lan_melee` 的 `<bind-address> <relay-addr> <player-id> <map-dir> <defs-dir>` 入口并要求匹配 `w3-relay -- <bind-address> <player-count> --melee`；`<player-count>` MUST 是 1 或 2 个真人，CLI `<player-id>` MUST 仅为兼容标签。两端各自绑定参数指定的 LAN 地址，不硬编码回环；普通 Relay 与 `lockstep_client` 的既有启用方式保持不变（S1 / R12.1 / ADR 0003 / ADR 0005）。

#### Scenario: 跨机 LAN 两端连入（R12.1）

- **WHEN** Melee Relay 绑定可达地址，两端以各自绑定地址与同一 Relay 地址连入，参数标签即使不同、反序或相同
- **THEN** 通过同一 Welcome/Ready/封帧契约运行；独立本席、权威日志和逐帧哈希满足既定判据，不复用 `lockstep_client` 的回环硬编码

#### Scenario: 人工测试命令真实可执行（§14 第 5 条）

- **WHEN** 收尾给出同机双窗口、真人对 AI 和跨机 LAN 的复跑命令（R12.1）
- **THEN** 入口与模式参数完整、路径参数只指向合法本机数据；同机、跨机和整局分别记实，未运行的不标通过（ADR 0001 / R12.6）

#### Scenario: 非法人数或模式显式拒绝（R12.1 / R12.7）

- **WHEN** 显式 Melee Relay 的人数不是 1 或 2，或 `lan_melee` 连到常规 Relay
- **THEN** 不进入对局，英文诊断区分无效人数或模式不符；普通 Relay/`lockstep_client` 原有路径不切换到 Melee
