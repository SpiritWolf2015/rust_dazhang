# Design — m7-network-replay-input

## Context

M1–M6 已归档，M7 是 M0–M7 串行最后一环、依赖 M6（`docs/roadmap/1.0-gameplay-milestones.md:44,57,59`）；当前 `openspec list --json` 仅本脚手架、主 specs 54 个。本 change 的地基全部在仓库内而非从零新建：client-server 生命周期 / 席位 / 帧批 / 断线重连已有 `w3-relay` 会话令牌式席位授权与 `join`/`start`（`openspec/specs/lockstep-networking/spec.md:189-229`）、`w3_net::ReconnectController` 与 `w3-client::rejoin` 降级 / 追帧相位；回放保存 / 加载已有 `w3-app/src/replay.rs`（`REPLAY_VERSION` 3，`crates/w3-app/src/replay.rs:49` 的 37B 头含 `defs_hash` / `content_hash` / seed 与 `w3-net` protobuf 帧批），变速 / 多视角已有 `w3-client::viewing`（`PlaybackSpeed` 整数分子分母 / `ViewSeat` / `SpectatorRegistry` / `ViewingSession`）；命令卡 / 快捷键已有 `command-hotkeys` / `rts-command-hud` 表现层只读派生（`WC3-MELEE-RULES.md:412-413` 行末列留痕）。当前 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 全套 24、golden hash `0x04767bcef9797bc6`（`crates/w3-core/src/snapshot.rs:205-206` / `crates/w3-net/src/packet.rs:105` / `crates/w3-core/examples/golden_hash.rs`），M6 零新增权威字段未 bump。

因此本 change 的地基决策是「**把既有 CPU 落地能力接到 1.0 验收线并统一清人工清单**」，不是重建联机底座、另立回放线格式或新开里程碑。架构原则以 SRP / OCP / LSP / DIP / ISP / LoD / CARP 与 ADR 0002 分层边界为准：`w3-core` 唯一状态所有者、表现层只读消费、参考项目只读不复制代码。规则源为 `WC3-MELEE-RULES.md` §12 R12（`:243` 起）/ §13 R13（`:255` 起）与 §0.3 T5 已拍板三口径（`:59,251`）。

> MODIFIED delta 的身份键说明：各 MODIFIED requirement 的历史 `### Requirement:` / `#### Scenario:` 标题作 OpenSpec 归档合并身份键、字面保留不代表本 change 的行为断言；行为口径一律以各 Scenario 的 THEN 与本 change 新正文为准（参照主 `openspec/specs/gameplay-systems/spec.md:10` 与 M6 归档件先例）。

## Goals / Non-Goals

**Goals:**

- 把 client-server 生命周期 / 席位 / 帧批 / 断线重连收口到既有 `w3-net` / `w3-relay` / `w3-client::rejoin` 接缝，守住只传输入命令与 ADR 0005 canonical（S1 / R12.1 / R12.2 / R12.5 / R12.7）。
- 把回放保存加载 / 变速 / 多视角收口到 `w3-app::replay.rs` / `w3-client::viewing` 既有地基，重放逐帧哈希与原局一致、零录像样本入库（S2 / R12.3 / R12.4 / R12.6）。
- 把命令卡 / 快捷键真值核对边界写成「运行时读本机合法导出数据、`[待核]` 不冻结进权威定义」的可执行判据（R13.1 / R13.6 / §14 第 2 条）。
- 统一清「真窗口 8.x 待人工」清单并给出人工逐项给结论的验收线，未标通过如实登记（里程碑 `:57,:71-73`）。
- CPU 回归 + 形态①元断言 / 形态② A-B 对照反向验证，`cargo test -p w3-core --test determinism -- --nocapture` 与工作区回归全绿；实施期确需新增权威字段时才按 ADR 0002 §6-8 走全套。

**Non-Goals:**

- 不做 N1 纯本地单机对局、N3 自定义地图 / N4 剧情战役 / Mod API / 官方战网；不静默纳入 C 类待拍板边界（R3.5 / R5.5 / R11.3 / R13.1 grid 布局支持程度 / R13.5 / R13.7，§14 第 2 条）；R12.5 观战 / 断线重连已于 2026-11-30 经用户拍板纳入 1.0、不再是待拍板项（`WC3-MELEE-RULES.md:390,472`）。
- 不重建联机底座、不照搬 vera20k / openwar3 线格式、不引入 host 权威 / WebRTC / `.o3r` / Java / LibGDX / Netty 依赖；ADR 0002 / ADR 0005 契约不得据参考项目放宽。
- 不把命令卡 / 快捷键具体键位字母 / grid 布局 / `CustomKeys` 支持程度冻结进编译期常量或入库（ADR 0001 路径 A / ADR 0004）。
- 不改 `w3net.proto` / 命令变体 / 帧阶段 / `WorldView` / `EntityView` 扩范围，不无条件 bump 三版本号；不以 CPU 回归 / 离屏截图 / 同机结果代签真窗口人工清单。

## Decisions

### D1 client-server 生命周期 / 席位 / 帧批 / 断线重连在既有接缝收口

`w3-relay` 专用服务器 SHALL 保持 Warsmash 式「全端到齐再推进」轮次语义与会话令牌式席位授权（`join` 计数达标才 `start`、start 前不广播运行期帧批），按帧收集各端输入后 `stabilize` / `broadcast_frame` 广播冻结帧批，客户端由 `FrameScheduler` / `pop_ready()` 按连续整数帧放行到 `apply_frame`；断线重连 SHALL 以最后成功应用帧为补发依据、追帧游标只按 `apply_frame` 成功推进，降级 / 只读相位显式失败、不静默本地代跑。帧批内容 MUST 仍仅为玩家输入命令、握手 / 恢复控制及校验值，MUST NOT 传游戏状态 / 成为第二状态所有者（S1 / R12.1 / R12.2 / R12.5 / R12.7；`[已核]` 轮次语义锚 `WarsmashServer.java:216-239` / `GameTurnManager.java:3-6` / `WarsmashClient.java:19,37-41`；`[已核]` 追帧游标分层锚 `vera20k/docs/Networking.md:208-244`；`[取舍]` 本项目 `W3N1` canonical 为准，不照搬 vera20k 线格式）。

- 备选 A（被否）：另立 client-server 生命周期框架 / 第二套线格式 —— 与 LSP（既有 `MeleeRelay` / `FrameAssembler` 契约）和 ADR 0005 §3 冲突。
- 备选 B（被否）：把服务器节奏计数 / 包到达接入 30 Hz 累加器或 `step()` —— 违反 ADR 0002 §2-3 唯一帧推进接缝。
- 备选 C（被否）：断线重连走地址迁移 / 新增权威观战席位 —— 原 requirement 明确不扩展，且会引入第二状态所有者。
- ADR 0002 关联 / 跨平台确定性：30 Hz 整数帧、`SimFixed` Q47.16、`ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、FNV-1a 状态哈希不变；会话令牌 / 席位元数据 / 服务器计数 MUST NOT 进权威状态 / 哈希 / 由 `SNAPSHOT_VERSION` 定义的快照（当前 24）/ `first_difference()`，故不引入新的 `f64` / 墙钟 / `HashMap` 迭代顺序风险，macOS / ARM64 / 其它 rustc 仍属待验证项。
- 架构原则：SRP（传输层只编排命令帧）、LSP（既有 `MeleeRelay` / `ClientSession` 契约不被破坏）、DIP（内核依赖注入冻结定义而非网络会话）、CARP（复用既有帧编排与追帧接缝）。

### D2 回放保存 / 加载 / 变速 / 多视角在独有地基收口，参考缺口回到人拍板

录像 SHALL 保持 `w3-app::replay.rs` 的头部身份 + 已应用帧流结构，加载严格校验 magic / `REPLAY_VERSION` / 长度 / 帧数 / 帧号严格递增与 `defs_hash` / `content_hash` / seed 同源，拒绝非法格式或异源录像；重放经既有 `apply_frame` 且逐帧哈希与原局一致（R12.4 / ADR 0002）。变速 SHALL 以 `w3-client::viewing` 整数分子 / 分母倍率只作用于观看会话、MUST NOT 作用于联机 lockstep 对局；`ViewSeat` 多视角 / `SpectatorRegistry` 观战席位 MUST 为表现层只读派生、不进权威状态 / 哈希 / 快照。回放加载走 `apply_replay`、断线补帧走 `ClientSession`，两条路径互不注入（S2 / R12.3 / R12.4 / R12.5 / R12.6 / R10.5；`[取舍]` 项目独有地基；契约细节属参考缺口·待用户拍板）。

- 备选 A（被否）：照搬 openwar3 `.o3r` / host 权威 / WebRTC 或 vera20k JSON diagnostic replay 作 WC3 回放真值 —— 两者均非 WC3 回放真值载体（`docs/roadmap/1.0-gameplay-milestones.md:78` / `UPSTREAM.md:106,114`），且会放宽 ADR 0005 canonical。
- 备选 B（被否）：把变速倍率接进权威帧推进或把观战视角做成第二份权威状态 —— 违反 ADR 0002 §2-3 / §5 与 R10.5 表现层只读边界。
- 备选 C（被否）：凭参考项目硬编码值臆造保存加载 / 变速 / 多视角契约 —— 参考缺口 MUST 如实登记并回到人拍板（`UPSTREAM.md:114`）。
- ADR 0002 关联 / 跨平台确定性：倍率 / 视角 / 观战席位全为纯整数表现层只读派生，不新增权威字段、不扩展哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 24）、不新增 `f64` / 墙钟 / 独立随机源；跨平台风险与既有只读观看态同量级，双平台 golden hash 比对仍归人工 / VM、不声称全平台达成。
- 架构原则：SRP（录像身份由 `snapshot.rs` / `state_hash.rs` 同源校验）、OCP（版本拒绝为显式契约而非静默迁移）、ISP（不扩展表现层接口）、LoD（表现层只消费 owned 投影）。

### D3 命令卡 / 快捷键真值走运行时本机合法导出核对，`[待核]` 不冻结

命令卡 12 格 / 经典布局键位 / 两级 chords SHALL 由定义层数据派生，具体绑定由运行时读玩家本机合法导出 SLK 命令卡热键字段或原版客户端核对消除，人工 / VM 用本机导出数据或原版客户端核对；MUST NOT 冻结进编译期常量 / 权威定义 / 仓库，缺源数据中性回落且既有行为逐字节不变。键盘与命令卡点击继续经同一输入翻译链产出既有命令面命令、不新增「命令来源标记」；金矿 / 树木 / 建筑 / 资源点 MUST NOT 响应 `Move`、框选含建筑时只为可移动单位生成 `Move`（R13.1 / R13.2 / R13.6 / R1.4；`[已核]` HUD 车道分工锚 `godot_warcraft3/docs/design/game/HUD.md:94,124`；`[待核]` 具体键位字母 / grid 布局 / `CustomKeys` 支持程度，由人工 / VM 用本机导出数据或原版客户端核对消除；`[取舍]` 经典布局为 1.0 基线）。

- 备选 A（被否）：把 `R13.1` 键位表 / grid 布局 / `CustomKeys` 支持程度写进编译期常量或提交导出表 —— 违反 ADR 0001 路径 A / ADR 0004 与 §14 第 2 条，把真值冻结进 `defs_hash`。
- 备选 B（被否）：把 openwar3 `docs/hotkeys.md` 的实测 / 自述结论作 WC3 键位真值来源 —— 违反 T7 边界，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威（`UPSTREAM.md:46,104,106`）。
- 备选 C（被否）：为真值核对新增命令变体 / 表现层假命令 —— 与 R13.6 既有命令面 / ADR 0002 §5 冲突。
- ADR 0002 关联 / 跨平台确定性：真值只改变运行时只读派生、注入内容身份经 `defs_hash` / `content_hash` 同源校验；键位 / 命令卡 MUST NOT 进权威状态 / 哈希 / 由 `SNAPSHOT_VERSION` 定义的快照，R1.4 分层过滤与稳定命令排序不变，不引入新的跨平台风险。
- 架构原则：DIP（输入翻译链依赖冻结定义而非本机路径常量）、OCP（真值注入不改命令面）、CARP（复用既有 `RACE_TRAIN_TARGETS` / `race_row()` 单一查表处）。

### D4 统一清人工验收清单，人工逐项给结论、不代签

系统 SHALL 把同机双窗、真人对 AI、跨机 LAN、完整一局、像素 / 视觉对齐、双平台 golden hash 比对、CI 双平台七类汇总为一份人工逐项给结论的清单，每项标「通过 / 未执行 / 待人工」三态之一并给复跑方式；CPU 回归 / 离屏 `render_headless_rgba` 截图 / 同机结果 MUST NOT 冒充真窗口验收通过或「规则已完整实现 / 已人工验收」，双平台 golden hash / CI 双平台 / macOS / ARM64 / 其它 rustc 一律「待人工 / 待 VM」（S1 / S2 / R12.4 / R13.6 / §14 第 5 条 / 里程碑 `:57,:71-73`；`[已核]` 验收线锚 `docs/roadmap/1.0-gameplay-milestones.md:57,71-73`；`[取舍]` 人工责任边界按 `CODEBUDDY.md §10`）。

- 备选 A（被否）：把人工验收拆到 M8 / 后续 change 或每个 change 各自留一串未勾清单 —— 与里程碑 `:59`「M7 最后统一收人工验收」冲突。
- 备选 B（被否）：以 CPU 回归全绿 / 离屏截图 / 同机双窗结果代签「完整一局」「像素 / 视觉对齐」 —— 违反 §14 第 5 条与里程碑 `:57` 验收线。
- 备选 C（被否）：把 CI 双平台 `verify_all.py` 表述为模拟内核跨平台确定性已验证 —— `CODEBUDDY.md §2 / §4` 明确只验证工具链跨平台。
- ADR 0002 关联 / 跨平台确定性：清单是纯文档、不进状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照；ADR 0002 复核记录只追加「Windows 与 Debian 12 x86_64 / rustc 1.99.1 已验证」并明确 macOS / 其它 CPU 架构待验证，不据本 change 声称全平台达成。
- 架构原则：SRP（验收结论由人拍板、AI 只做本地门禁与如实登记）、诚实边界（不拿沉默当授权 / 不代签，`CODEBUDDY.md §8 / §10`）。

### D5 ADR 0002 / 0005 契约零改动、零资产；仅实施期确有需要才走全套

`SimFixed` Q47.16、30 Hz 整数帧、`ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 快照、唯一状态所有者与 `W3N1` 25B 头 + protobuf canonical（禁 map / 禁 float·double / 字段只追加 / unknown fields 不透传 / 版本明确拒绝）一律不变；当前三版本号全套 24、golden hash `0x04767bcef9797bc6`。仅在实施期确需新增权威状态字段 / 改线格式时，MUST 同时进入 `compute_state_hash()` / `capture_snapshot()` / `restore_snapshot()` / `first_difference()` 四处，按 ADR 0002 §6-8 / ADR 0005 §3 bump 全套、旧版本明确拒绝、golden hash 两次实跑重取并写复核记录；否则按 M1 第八块 / M6「内核零改动不 bump」先例不 bump 并登记理由。录像样本 / 导出数据 / 资产 / 密钥 MUST NOT 入库（S2 / R12.6 / ADR 0001 路径 A / ADR 0004；`[已核]` 版本值锚 `crates/w3-core/src/snapshot.rs:205-206` / `crates/w3-net/src/packet.rs:105`；`[取舍]` 版本拒绝不提供垫片）。

- 备选 A（被否）：无条件 bump 三版本号与重取 golden hash —— 无哈希布局变化时违反 M6 先例且牵动全仓版本断言。
- 备选 B（被否）：实施期自行放宽四件套或跳过规格门 —— `verify_all.py` 指纹失配即触发规格解锁重审（`CODEBUDDY.md §9`）。
- 备选 C（被否）：把录像样本 / 导出表提交进仓库做回归 fixture —— 违反 ADR 0001 / R12.6。
- ADR 0002 关联 / 跨平台确定性：零新增权威字段时哈希字段集合与本地对局一致、无需扩展哈希 / 快照；若触发 bump，双平台逐字节比对与 macOS / ARM64 仍「待人工 / 待 VM」，不标通过。
- 架构原则：LSP（既有快照 / 命令契约不被破坏）、OCP（版本拒绝为显式契约）、SRP（唯一状态所有者）。

### D6 参考对照与文档同步边界、MODIFIED 合并收口历史口径

`design.md`「## 参考项目对照」按 `UPSTREAM.md` 矩阵 T1 / T6（vera20k）、T7（openwar3 可选交叉）、T4 / T5（Warsmash）、T3 / T5（godot_warcraft3）逐条复用已核锚；T2 `double` 路线不命中、不采用（`[已核]` `UPSTREAM.md:99` / ADR 0002）。五份 MODIFIED delta 归档时合并进主 specs 并就地订正与收口冲突的过时口径，不追溯改写归档件（M3–M6 归档先例，`[取舍]`）。`decision-memo.md` 的「## 规则文档同步」在 apply 收尾更新附录 R12 / R13 行末列与 §15 变更记录；本轮不编辑 `docs/porting/**`（无新上游 token 结论需回写，`[取舍]`）。

- 备选 A（被否）：把参考结论写成新的考古对照报告并回写 `docs/porting/**` —— 本轮无新 token 考古结论，且 `CODEBUDDY.md §9` 要求 `port-doc-syncer` 只写推导层、不跨 token 堆放。
- 备选 B（被否）：追溯改写归档 change 四件套与历史主 spec 文字 —— 历期先例零改动、不追溯回填。
- ADR 0002 关联 / 跨平台确定性：参考项目只读、不复制代码、不引入依赖，openwar3 README / docs 自述结论 MUST NOT 冒充本项目已验证事实，ADR 0002 / 0005 契约不得据此放宽；对确定性契约与分层依赖零影响。
- 架构原则：DIP（权威层与推导层分离）、诚实边界（参考缺口如实登记、回到人拍板）。

## 参考项目对照

按 `docs/references/UPSTREAM.md`「按任务类型的强制参考矩阵」与 reference-researcher 报告，本 change 命中 T1 / T6（vera20k）、T7（openwar3，按 `UPSTREAM.md:106` 作可选交叉）、T4 / T5（WarsmashModEngine 轮次与 FDF/UI 格式语义）、T3 / T5（godot_warcraft3 运行时读取 / HUD）；**T2 不命中**（`double` 路线不采用，ADR 0002）。逐条复用既有已核锚，不臆造、不堆免责套话：

| 参考项目 / 路径 | 借鉴了什么 | 明确不借鉴什么（含许可证理由） | 可核验锚 |
|---|---|---|---|
| `vera20k`（GPLv3 + Section 7）`docs/Networking.md`、`src/net/lockstep.rs` / `reliable.rs`、`services/relay-protocol/src/journal.rs`（T1 / T6，`[已核]`） | lockstep / 断线重连职责分层与追帧游标语义（席位 / 帧批 / 重连追帧游标的机制分层） | 不借鉴 RA2 专属（gamemd 原生地址 / IPX / INI / SHP·VXL / 2D 等距）；线格式不照搬（ADR 0005）；GPLv3 + Section 7 附加条款**只有真的复制代码时**才进入，本轮只读不复制；固定提交下是 `docs/Networking.md`（非 HEAD 新增 `docs/en/Networking.md`） | `docs/references/UPSTREAM.md:98,103`（矩阵 T1 / T6）；`vera20k/docs/Networking.md:1-9,208-244`；`src/net/reliable.rs:1-7`；`services/relay-protocol/src/journal.rs:1-2`；`src/net/lockstep.rs:184-190` |
| `openwar3`（MIT）`docs/multiplayer.md` / `replays.md` / `hotkeys.md`、`src/game/replay.ts` / `replayState.ts` / `replayHash.ts`、`server/rooms.mjs` / `relay.mjs`、`docs/REFERENCES.md`（T7 可选交叉，结论 `[待核]`） | 仅借「输入 + 启动身份 + 状态校验」回放工程结构、变速 / 回退 / observer HUD、命令卡热键方案来源、drop/leave 分型 | 不照搬 host 权威 / WebRTC / `.o3r` 线格式；MIT 与 GPLv3 单向兼容、只读不复制不引入依赖不作子模块；其 README / docs 实测与自述结论不作本项目已验证事实 / 不作 WC3 玩法 / 格式 / 数值 / 规则来源，**ADR 0002 / ADR 0005 契约不得据此放宽** | `docs/references/UPSTREAM.md:104,106`（矩阵 T7 / 交叉参考注记）；`openwar3/docs/multiplayer.md:23-54,492-505,1430`；`docs/replays.md:22-28,84-92,98-113`；`src/game/replay.ts:44,46`；`replayState.ts:27`；`replayHash.ts:4-8`；`server/rooms.mjs:80-98,241-248`；`server/relay.mjs:12-24`；`docs/hotkeys.md:27-40`；`docs/REFERENCES.md:3-5` |
| `WarsmashModEngine`（AGPLv3）`shared/.../networking/WarsmashServer.java` / `GameTurnManager.java`、`core/.../networking/WarsmashClient.java`、`resources/Scripts/melee.jui`、`fdfparser/`（T4 / T5 轮次与 FDF/UI 格式语义，`[已核]`） | 「全端到齐再推进」轮次语义与席位→订单执行器映射（即里程碑 `:57` 所列上游锚） | **AGPLv3 只借语义、不复制代码**、不引入 Java / LibGDX / Netty 依赖；`1/20f` float delta / `MAX_PLAYERS=28` 不采用（ADR 0002 整数帧） | `docs/roadmap/1.0-gameplay-milestones.md:32,57`；`docs/references/UPSTREAM.md:101-102`（矩阵 T4 / T5）；`WarsmashServer.java:216-239`；`GameTurnManager.java:3-6`；`WarsmashClient.java:19,37-41`；`resources/Scripts/melee.jui:2-25` |
| `godot_warcraft3`（MIT）`docs/design/game/HUD.md`、`docs/architecture/ASSET_LANES.md`、`docs/data/PIPELINE.md`（T3 / T5 HUD/命令卡结构与运行时读取车道分工，`[已核]`） | HUD / 命令卡结构与运行时读取车道分工 | 不借其原创三族单位名 / 数值；派生 JSON / PNG 不入库；Godot / GDScript 实现不复制（ADR 0001） | `docs/references/UPSTREAM.md:100,102`（矩阵 T3 / T5）；`godot_warcraft3/docs/design/game/HUD.md:94,124`；`docs/architecture/ASSET_LANES.md:17,53-57`；`docs/data/PIPELINE.md:1-33` |

**参考缺口（如实登记、回到人拍板、不臆造）**：回放 / 快照上游无载体（vera20k JSON diagnostic replay 与 openwar3 `.o3r` 均非 WC3 回放真值），本项目 `crates/w3-core/src/snapshot.rs` / `state_hash.rs` / `w3-app::replay.rs` 是独有地基，保存加载 / 变速 / 多视角契约需人拍板（`docs/roadmap/1.0-gameplay-milestones.md:78` / `UPSTREAM.md:114`）；命令卡 / 快捷键真值需本机导出数据核对消除（ADR 0001 / ADR 0004 / §14 第 2 条，`[待核]` 由人工 / VM 用本机合法导出 SLK 命令卡热键字段或原版客户端核对）；真窗口 8.x 清单归人工（`CODEBUDDY.md §10`），不声称跨平台确定性已达成。本 change 未产出新的考古对照报告、无新上游 token 结论需要回写 `docs/porting/**`。

## Risks / Trade-offs

- **参考缺口与零资产张力** → 回放 / 快照上游无载体，保存加载 / 变速 / 多视角契约细节回到人拍板、不臆造；命令卡真值运行时读本机合法导出、注入内容身份经 `defs_hash` / `content_hash` 校验，缺源数据中性回落保证既有行为逐字节不变，但注入真值下的完整回归须待本机导出数据可用时由人工 / VM 执行。
- **ADR 0002 全套成本** → 若实施期确需新增权威字段 / 改线格式，三版本号 24→25 与 golden hash 重取会牵动全仓版本断言与包版本字节断言（M3 / M4 先例），反向验证（形态① / ②）不可省；否则按 M6 先例不 bump 并登记理由。
- **人工验收边界** → 里程碑 `:57` 验收线「人工逐项给结论」含真窗口人工成分，CPU 回归与离屏截图不代签；真窗口 8.x 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 一律「待人工 / 待 VM」、不标通过。
- **历史口径就地订正** → 五份 MODIFIED delta 归档合并时按 M3–M6 先例就地订正与收口冲突措辞，不追溯改写归档件；归档历史快照残留的历史版本号（v3 / v8 / v18 / v19）按身份键说明不作本 change 的行为断言。
- **许可证边界** → `WarsmashModEngine` 为 AGPLv3 只读语义参考、零代码复制；`openwar3` 为 MIT 只读参考、不作 WC3 玩法 / 格式 / 数值 / 规则事实来源，五个参考项目均不引入依赖、不作子模块。

## Migration Plan

- 无需跨版本迁移：旧 v24 及更早快照 / 回放 / 网络包在触发版本 bump 时按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供垫片（ADR 0002 §7-8 / ADR 0005 §3）。
- 归档时把七份 delta spec（新增 `replay-viewing-closure` / `manual-acceptance-closure`，MODIFIED `lockstep-networking` / `lan-playable-window` / `command-hotkeys` / `melee-playable-closure` / `cross-platform-determinism`）合并进主 specs 并就地收口历史口径；`decision-memo.md` 的「## 规则文档同步」在 apply 收尾更新附录 R12 / R13 行末列与 §15 变更记录。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行（`CODEBUDDY.md §4 / §10`）。

## Open Questions

- 保存加载 / 变速 / 多视角的回放契约细节（参考缺口）→ 待用户拍板；本轮只把已有 `w3-app::replay.rs` / `w3-client::viewing` 地基与 R12.3 / R12.4 / R12.6 规则写成「系统该做什么」，不臆造新线格式 / 数值（`UPSTREAM.md:114` / §14 第 2 条）。
- 命令卡 / 快捷键具体键位字母、grid 布局 / `CustomKeys` 支持程度 → 由人工 / VM 用本机合法导出 SLK 命令卡热键字段或原版客户端核对消除，属制度性 `[待核]`、不冻结进权威定义 / 不入库（ADR 0001 / 0004）。
- 三版本号具体 bump 目标值、golden hash 新值、是否改线格式 → 由实施期按 ADR 0002 §6-8 / ADR 0005 §3 全套实跑重取后如实登记，不预先写死。
- 真窗口 8.x 七类清单、CI 双平台 / 双平台 golden hash 比对、macOS / ARM64 / 其它 rustc 版本确定性 → 按 `CODEBUDDY.md §10` 归人工或 VM，AI 不代签、不标通过。
- N3 自定义地图 / N4 剧情战役边界是否重评 → 待用户拍板（ADR 0003 第七次修订），本 change 不静默放开。

以上均属制度性真值核对、参考缺口与人工验收两类，不构成需要在成文期拍板的方案分歧；范围、方案与真值口径已由里程碑 `:57`、§0.3 T5 已拍板三口径与 ADR 0001–0005 站稳。
