# Proposal — m3-four-factions-fog-authority

## Why

M1「真值与定义层拓扑」与 M2「订单 / 行为状态机与碰撞 / 寻路玩家分槽」已归档，1.0 里程碑 M3 的两个前置已就绪。按 `docs/roadmap/1.0-gameplay-milestones.md` §8 M3 行，本 change 补上 1.0 范围 S3（四族完整化）与用户 2026-12-18 拍板的 R10.5「迷雾权威化」：四族工人 / 建筑树 / 科技 / 英雄 / 特色单位与暗夜夜间隐身 / 昼夜，以及把迷雾 / 视野网格从表现层只读派生移入 `w3-core` 按玩家视角分槽的权威态。业务规则依据 `docs/references/WC3-MELEE-RULES.md` 的 S3、R2 / R4 / R10 / R10.5；不做范围 N1–N6（自定义地图 / 战役 / Mod API / 官方战网等，ADR 0003）。路线图阶段：P0–P6 已归档，本 change 属 1.0 里程碑 M3（依赖 M1、M2）。

## What Changes

- 四族完整化：工人 / 建筑树 / 科技 / 英雄 / 特色单位按运行时本机合法导出定义承接，暗夜夜间隐身与昼夜相位落到既有权威结算；验收按 P8 §5 U3 判据「每族 2 种开局 + 2 种主力组合」补 CPU 回归，数值真值不冻结进权威定义、不入库（ADR 0001 / ADR 0004）。
- **BREAKING**：迷雾 / 视野网格由「表现层只读派生」改为 `w3-core` 按玩家视角分槽的**权威状态**，四处同步进 FNV-1a 状态哈希、`SNAPSHOT_VERSION` 定义的快照、`first_difference()` 与恢复；表现层只读消费权威派生、MUST NOT 另立第二套网格（R10.5 / §0.3 T3 / 2026-12-18 拍板行）。
- 新增权威状态字段 MUST 同时进入四处同步，bump `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 三版本号、旧版本快照 / 回放 / 包明确拒绝、golden hash 按新实现连跑两次实跑重取并写入 ADR 0002 复核记录（ADR 0002 §6-8）。
- `fog-of-war` 主 spec 中 P8.5e 的「表现层只读派生 / MUST NOT 进权威状态 / 版本保持 7 / 内核零 diff」等口径由本 change 的 `## MODIFIED Requirements` 合并收口（见该主 spec 末尾「口径变更登记」段），不改 `R-x.y` 规则条文正文。
- 新增权威状态与四族承接的 CPU 回归 + 反向验证（改坏验红），`cargo test -p w3-core --test determinism` 与 `cargo test --workspace` 全绿。

## Capabilities

- **New Capabilities**: `faction-roster-completion`（四族完整化与 U3 判据）、`authoritative-fog-of-war`（迷雾 / 视野按玩家视角分槽的权威态与四处同步）。
- **Modified Capabilities**: `fog-of-war`（既有表现层只读派生口径按 2026-12-18 拍板收口为权威态只读消费）。

## Impact

- 代码：`crates/w3-core/src/faction_mechanics.rs` / `melee_mechanisms.rs` / `sim_match*.rs` / `snapshot.rs` / `state_hash.rs`（权威态四处同步与四族承接）；`crates/w3-content` / `w3-app` / `w3-client` 只读消费，表现层 MUST NOT 反写模拟状态；`crates/w3-net/src/packet.rs` 线格式版本（若触发）。
- 验收：迷雾权威态各端逐帧哈希 / 快照一致、旧版本明确拒绝、`determinism` 全绿、四族 U3 判据 CPU 回归、`cargo fmt --all -- --check`；`python tools/scripts/verify_all.py` 门禁与 CI 双平台由人工 / VM 执行。
- 资产 / 法律：导出数据留玩家本机、不入库（ADR 0001 路径 A / ADR 0004）；WarsmashModEngine 为 AGPLv3 只读语义参考、不复制代码（`docs/references/UPSTREAM.md` 矩阵 T4）。
- 确定性：新增权威状态字段与三版本号 bump 属 ADR 0002 契约变更，MUST 走全套复核；跨平台确定性 macOS / ARM64 / 其它 rustc 版本仍属待验证项，不声称全平台达成。
