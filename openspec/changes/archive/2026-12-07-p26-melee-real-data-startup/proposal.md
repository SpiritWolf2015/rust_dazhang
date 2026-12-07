# Proposal — 真数据 Melee 启动的静态摆放身份派生

## Why

P25 的 P6 裁决「保持规格锁定、另立 change」（C1）之后，真实 Echo Isles 的帧 0 批 109 命令 / 3914 B 仍超 `MAX_OPENING_PAYLOAD=1175` 单包预算、且 90 tick ≈ 3 s 启动期限短于 ≈ 15 s 资产装配（C2 / C3），Q3 真数据验收线因此无法达成；现在由人拍板方案 2「静态摆放内容身份派生」，守住单包不分片、不推翻验收线。本 change 是路线图 P0–P6 全部归档之后、P6 之后的 1.0 竖切（P0–P5 分期见 ADR 0003），玩法依据为 `docs/references/WC3-MELEE-RULES.md` 的 1.0 范围 S1 / S2 / S3 与规则编号 R1.1 / R1.4 / R12.1 / R12.2 / R12.4 / R12.5 / R12.6 / R12.7 / R13.6（不纳入 N1–N6）；相关 ADR 为 0001（资产与法律）、0002（确定性契约）、0003（范围与分期）、0004（冻结坐标）、0005（canonical 载荷）。对资产/法律边界零放宽（真实导出、录像、截图仍不入库）；对确定性契约构成权威创建路径变更，新增派生状态 MUST 进入 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION`（19）定义的快照、恢复与 `first_difference()`，并同步 bump 版本、重取 golden。

## What Changes

- **BREAKING**：帧 0 批范围收缩为「开局实体与可玩预放」，静态预放改由 `defs_hash` / `content_hash` / seed 各端在 `RtsMatch` 创建时本地确定性派生，不再全量 `Spawn` 上行；席位映射与既有中立归属保留。
- **BREAKING**：`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 18→19、回放 2→3；旧包 / 旧快照 / 旧录像显式拒绝、不迁移，客户端与 Relay 同步发布。
- 客户端在资产装配之前先上行 Melee Hello；`DEFAULT_STARTUP_DEADLINE_TICKS` 做成 CLI 可配置，墙钟只给失败上界，不改墙钟驱动模拟、不空补帧（ADR 0002 / D3）。
- 守住单包不分片：不改 `MAX_OPENING_PAYLOAD=1175`、`MAX_UDP_PACKET_BYTES=1200`、`W3N1` 25 B 帧头与 ADR 0005 canonical 约束；Ready 摘要、席 1 上行、Relay 唯一封存并先写 `CommandLog` 再广播、成功提交游标不退化。
- 真数据验收沿用 P25 / P5（Q3）：合成 CI + 真实 Echo Isles 同机双窗口 / 真人对 AI 自测；跨机 LAN、完整一局、像素 / 视觉对齐、跨平台确定性分别列未验或已知限制，不以 CPU 代签。
- 明确不改：R11 胜负判据、R1.4 可移动性过滤（金矿 / 树木 / 建筑 / 资源点 MUST NOT 生成 `Move`）、P24 视口、R12.7 各端 `run_ai` 重算口径、观战与地址迁移、通用可靠层；不扩 N1–N6。

## Capabilities

### New Capabilities

无。

### Modified Capabilities

- `lockstep-networking`：帧 0 批范围、版本 19 与启动期限（帧头 / canonical / 唯一封存不退化）。
- `lan-playable-window`：静态摆放派生、Hello 先于装配、回放 3 与真数据分层验收。
- `ai-player-lockstep`：AI 目标合法性判据在派生实体下继续成立、各端重算口径不变。
- `deterministic-simulation`：新增权威派生状态进状态哈希 / 快照 / 恢复 / 首差异诊断。

## Impact

- 预计触及 `w3-core`（权威创建路径与四处同步、版本 19）、`w3-net` / `w3-relay`（帧 0 批范围、期限 CLI、版本双向拒绝）、`w3-client`（Hello 次序与派生装配）、`w3-app`（回放 3 与注入接缝）；由对应唯一所有者分别接手，层级依赖方向不变、无新增依赖。
- 确定性：保持 30 Hz、Q47.16、稳定命令排序、FNV-1a 与单一 `apply_frame` 推进；派生身份来自冻结定义 / 内容哈希 / seed，不引入墙钟、宿主平台或本机绝对路径输入。计划重跑 `cargo test -p w3-core --test determinism -- --nocapture` 并按新权威契约重取 golden、做「改坏验红」反向验证；跨平台确定性仍是 ADR 0002 待验证项，不声称已达成。
- 资产 / 法律：按 ADR 0001，自动化用合成数据、真机只用玩家本机合法导出数据，导出 JSON / 录像 / 截图不入库；五个只读参考项目只借语义与架构、不复制代码（`WarsmashModEngine` 为 AGPLv3 仅借鉴语义，`ConcordRTS` 为 GPL-3.0-only 只读参考），未引入其依赖。
- 流程：本提案只成文，规格门 `status: pending` 待 `critic` 报告与人拍板；不改主 `openspec/specs/`、ADR、规则文档或其它 change。规则文档同步结论见 `decision-memo.md`「## 规则文档同步」（需同步、尚未执行）。
