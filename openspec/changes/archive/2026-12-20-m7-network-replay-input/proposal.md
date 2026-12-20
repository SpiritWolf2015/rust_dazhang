# Proposal — m7-network-replay-input

## Why

M1「真值与定义层拓扑」至 M6「完整 JASS VM + 触发器 + AI 六类行为」已全部归档（`docs/roadmap/1.0-gameplay-milestones.md:44,57,59`），1.0 里程碑 M0–M7 串行只剩 M7 最后一环、依赖 M6。按唯一权威 `docs/roadmap/1.0-gameplay-milestones.md:57`，本 change 承接**联机 / 回放 / 操作层收口 + 1.0 人工验收**：1.0 范围 S1（局域网联机对战，含真人 VS AI 敌人玩家）、S2（保存 / 加载回放联机对战录像）与 `docs/references/WC3-MELEE-RULES.md` §12 R12（`:243` 起，R12.1 / R12.2 / R12.3 / R12.4 / R12.5 / R12.6 / R12.7）、§13 R13（`:255` 起，R13.1 / R13.6）；路线图阶段 P0–P6 已实施并归档（`CODEBUDDY.md §1`），本 change 属 M7。

现状是「各子系统 CPU 回归已过、收口与人工验收未做」：client-server 生命周期 / 席位 / 帧批 / 断线重连已有 `w3-net` / `w3-relay` / `w3-client::rejoin` 地基，回放保存 / 加载已有 `w3-app::replay.rs`、变速 / 多视角已有 `w3-client::viewing` 只读观看会话，命令卡 / 快捷键已有 `command-hotkeys` / `rts-command-hud` 表现层只读派生（`WC3-MELEE-RULES.md:412-413` 行末列留痕）；但附录覆盖对照 R12 行仍是「部分落地」、R13 行仍是「已落地（CPU 回归，三命令变体为部分落地）」，且历期 change 各自留下一串「真窗口 8.x 待人工」未勾清单。按里程碑 `:59`「M7 最后统一收人工验收，避免每个 change 各自留一串未勾清单」与 `:71-73` 验收线，本 change 必须把这些既有地基统一收口并**由人工逐项给结论；未标通过的一律如实登记，不以 CPU 回归或离屏截图代签**。

## What Changes

- **client-server 生命周期 / 席位 / 帧批 / 断线重连收口**：在既有 `w3-net` / `w3-relay` / `w3-client::rejoin` 接缝上收口专用服务器 `join`/`start` 生命周期、Relay 唯一席位授权、按帧收集与广播冻结帧批、客户端最后成功应用帧为补发依据的断线重连追帧游标；仍只传输玩家输入命令、握手 / 恢复控制及校验值，MUST NOT 传游戏状态或成为第二状态所有者，收包 / 排队 / 失败应用 MUST NOT 推进提交游标（S1 / R12.1 / R12.2 / R12.5 / R12.7 / ADR 0002 / ADR 0005）。
- **回放保存加载 / 变速 / 多视角收口**：在 `w3-app::replay.rs` / `crates/w3-core/src/snapshot.rs` / `state_hash.rs` 独有地基与 `w3-client::viewing` 只读观看会话上收口录像保存 / 加载、整数分子分母倍率变速、`ViewSeat` 多视角稳定切换与观战席位登记；录像 MUST 含冻结身份（`defs_hash` / `content_hash` / seed）与已应用帧流、重放逐帧哈希与原局一致，MUST NOT 含暴雪资产 / 导出数据 / 录像样本；变速 MUST 只用于回放观看、MUST NOT 作用于联机 lockstep 对局，多视角 / 观战 MUST 为表现层只读派生、不进权威状态 / 状态哈希 / 快照（S2 / R12.3 / R12.4 / R12.6 / R10.5 / ADR 0001 / ADR 0002）。回放 / 快照上游无载体，保存加载 / 变速 / 多视角契约细节属参考缺口、回到人拍板、不臆造（`UPSTREAM.md:106,114`）。
- **命令卡 / 快捷键真值核对**：把 `command-hotkeys` / `rts-command-hud` 的命令卡 12 格 / 经典布局键位 / 两级 chords 与本机合法导出 SLK 命令卡热键字段或原版客户端核对，运行时读取、不入库、不冻结进编译期常量 / 权威定义；具体键位字母 / grid 布局 / `CustomKeys` 支持程度 `[待核]` 由人工 / VM 用本机导出数据或原版客户端消除；键位与命令解耦、键盘与命令卡点击经同一输入翻译链产出既有命令面命令、金矿 / 树木 / 建筑 / 资源点 MUST NOT 响应 `Move`（R13.1 / R13.2 / R13.6 / R1.4 / §14 第 2 条 / ADR 0001 / ADR 0004）。
- **统一清人工验收清单 + 1.0 人工验收**：统一清所有 change 的「真窗口 8.x 待人工」清单（同机双窗、真人对 AI、跨机 LAN、完整一局、像素 / 视觉对齐、双平台 golden hash 比对、CI 双平台），人工逐项给结论，未标通过的一律如实登记；CPU 回归 / 离屏截图 / 同机结果 MUST NOT 代签，双平台 golden hash 逐字节比对 / CI 双平台 `verify_all.py` / macOS、ARM64、其它 rustc 版本确定性一律「待人工 / 待 VM」、不标通过（里程碑 `:57,:71-73` / `CODEBUDDY.md §10`）。

**范围边界不扩**：不做 N1 纯本地单机对局、N3 自定义地图 / N4 剧情战役 / Mod API / 官方战网（ADR 0003、`WC3-MELEE-RULES.md §0.2`）；不静默纳入 C 类待拍板边界（R3.5 / R5.5 / R11.3 / R13.1 grid 布局支持程度 / R13.5 / R13.7，§14 第 2 条）；R12.5 观战 / 断线重连已于 2026-11-30 经用户拍板纳入 1.0、不再是待拍板项（`WC3-MELEE-RULES.md:390,472`）；不重建联机底座、不照搬参考项目线格式、不放宽 ADR 0002 / ADR 0005 契约。

## Capabilities

### New Capabilities

- `replay-viewing-closure`: S2 回放收口——录像保存 / 加载与冻结身份校验、整数倍率变速只用于观看、`ViewSeat` 多视角 / 观战席位只读派生、回放与断线重连追帧游标互不混淆，零资产 / 零录像样本入库。
- `manual-acceptance-closure`: 1.0 人工验收线——统一清「真窗口 8.x 待人工」清单、人工逐项给结论、未标通过如实登记、不以 CPU 回归或离屏截图代签，双平台 golden hash / CI 双平台 / macOS·ARM64 归人工或 VM。

### Modified Capabilities

- `lockstep-networking`: 把「专用服务器席位授权与 join/start 生命周期」「服务器按帧收集并广播冻结帧批」「Reconnection and replay recovery」三条收口为 M7 的 client-server 生命周期 / 席位 / 帧批 / 断线重连契约，追加与回放收口、人工验收清单一致的场景；ADR 0002 / ADR 0005 契约与 §0.3 T5 三口径不变。
- `lan-playable-window`: 把「回放与 CPU / 人工验收边界（S2 / R12.4 / §14）」收口为 M7 的回放保存加载 / 变速 / 多视角与人工验收边界，就地订正「跨机 LAN / 完整一局 / 像素视觉对齐 / 跨平台确定性不得以 CPU 或同机结果代签」的过时口径为统一人工清单收口。
- `command-hotkeys`: 把「命令卡 12 格由定义层数据派生并随选中类型切换」补上 M7 的命令卡 / 快捷键真值核对边界（运行时读本机合法导出数据、`[待核]` 不冻结进权威定义 / 不入库）与 R1.4 可移动性不变断言。
- `melee-playable-closure`: 把「一局闭环 CPU 回归与真窗口人工边界」收口为 M7 的统一人工验收清单口径，保留「CPU 回归 / 离屏截图不代签」硬约束。
- `cross-platform-determinism`: 把「CI 集成边界与门禁」补上 M7 的双平台 golden hash 逐字节比对 / CI 双平台 `verify_all.py` 归人工或 VM、不标通过、不声称全平台确定性已达成的收口结论。

## Impact

- 代码：`crates/w3-net/` / `crates/w3-relay/`（生命周期 / 席位 / 帧批 / 重连接缝）、`crates/w3-app/src/replay.rs`（保存加载）、`crates/w3-client/`（`rejoin` / `viewing` / 命令卡与 HUD 只读派生）；`crates/w3-core/` 预期零改动，表现层 MUST NOT 反写权威状态。一个 change 一个 owner，apply 由对应 owner 串行批次承接。
- 验收：client-server 生命周期 / 帧批 / 重连追帧、回放往返与逐帧哈希一致、变速 / 多视角只读、命令卡真值核对的 CPU 回归 + 形态①元断言 / 形态② A-B 对照反向验证；`cargo test -p w3-core --test determinism -- --nocapture`、`cargo test --workspace`、`cargo fmt --all -- --check` 全绿；真窗口 8.x 人工清单 / CI 双平台 / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过。
- 资产 / 法律：录像样本、导出数据、命令卡 / 快捷键真值一律不入库，运行时读玩家本机合法导出、gitignored `config.toml` 提供路径（ADR 0001 路径 A / ADR 0004）；五个参考项目只读、不复制代码，`WarsmashModEngine`（AGPLv3）仅借语义、不引入 Java / LibGDX / Netty 依赖，`openwar3`（MIT）README / docs 自述结论不作本项目已验证事实（`UPSTREAM.md` 矩阵 T1 / T3 / T4 / T5 / T6 / T7）。
- 确定性：ADR 0002 六项契约（`SimFixed` Q47.16 / 30 Hz 整数帧 / `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序 / FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照 / 唯一状态所有者）与 ADR 0005 `W3N1` 25B 头 + protobuf canonical 一律不变；当前 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 全套 24、golden hash `0x04767bcef9797bc6`。仅在实施期确需新增权威状态字段 / 改线格式时才按 ADR 0002 §6-8 / ADR 0005 §3 走四处同步、版本拒绝全套与 golden hash 实跑重取；新增权威状态 MUST 同时进入状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 24）、`first_difference()` 与恢复。跨平台确定性 macOS / ARM64 / 其它 rustc 版本仍属待验证项，不声称全平台达成。
