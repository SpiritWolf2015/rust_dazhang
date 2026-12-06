# Design — 真数据 Melee 启动的静态摆放身份派生

## Context

见 `proposal.md` 的 Why 与 `decision-memo.md` C1–C8，此处不复述动机。设计层基线：帧 0 批与静态摆放当前走同一条权威 `Spawn` 创建路径，冻结定义 / 静态世界 / seed / 内容身份已经作为两端同源冻结输入交给 `NetSessionDriver::with_definitions`，因此「大批量开局实体由本机安装 / 地图数据本地构造、联机只校身份摘要」具备同构可行性。协议 / 模拟 / 快照版本 18、回放 2；`W3N1` 25 B 帧头、单包预算与 canonical protobuf 约束不因本 change 放宽。以下为待规格门批准的推荐方案，批准由人拍板（纪要「## 规格门」`status: pending`）。

## Goals / Non-Goals

**Goals：**

- 在不动 `MAX_OPENING_PAYLOAD=1175`、不分片 / 不多包、不改 `W3N1` 帧头与 ADR 0005 canonical 的前提下，让真 Echo Isles 数据能通过帧 0 握手并进入对局。
- 把静态预放从「权威命令批」搬回「冻结输入的确定性派生」，并把派生状态纳入 ADR 0002 四处同步（哈希 / 快照 / 恢复 / 首差异）。
- 让启动期限不再与资产装配耗时竞争，且仍只作失败上界、不成为模拟时间源。
- 沿用 P25 / P5（Q3）的分层验收，真数据证据与 CPU 证据分开记录。

**Non-Goals：**

- 不新建帧 0 分片重组协议、不放宽 UDP 预算、不传游戏状态或快照（ADR 0005 §4）。
- 不改 R11 胜负判据、R1.4 可移动性过滤、P24 视口 / 投影、R12.7 各端 `run_ai` 重算口径。
- 不做观战 / 地址迁移 / 通用可靠层、不扩 N1–N6、不改 `docs/references/WC3-MELEE-RULES.md` 条文与状态标记。
- 不宣布跨机 LAN、完整一局、像素 / 视觉对齐或跨平台确定性已达成；不以 CPU 合成代签人工验收。

## Decisions

### D1：静态预放由冻结定义 / 内容身份 / seed 在 `RtsMatch` 创建时确定性派生

`w3-core` 是唯一模拟所有者：在 `RtsMatch` 创建路径上，按 `defs_hash` / `content_hash` / seed 与冻结静态世界，以稳定来源顺序派生静态摆放实体、存活归属与 `EntityId` 生成顺序；`w3-client` 装配层只把同一冻结输入交给创建接缝，MUST NOT 再为静态摆放产出 `Spawn` 或本地注入。派生结果进入 FNV-1a 状态哈希、v19 快照、恢复与 `first_difference()`；`w3-content` 的原始 `f64` 坐标继续只作冻结输入、不进哈希 / 快照。帧 0 批因此只剩开局实体与可玩预放（席位映射与中立归属保留）。

- **备选**：① 维持帧 0 全量 `Spawn`（现状，C2 已实跑失败：`payload=3914 > 1175`）；② 启动期多包 / 分片重组（P2 被否，vera20k 的分包对象是运行期已提交历史）；③ 快照 / 状态传输（违 ADR 0005 §4「只传输入命令」，且 `ConcordRTS` 快照会话只作不借鉴对象）；④ 放宽 UDP 预算（依赖隐性 IP 分片）。均不选。
- **ADR 0002 与跨平台确定性**：派生输入全为整数 / 冻结哈希与稳定顺序，不含墙钟、宿主 locale、文件系统遍历顺序或本机绝对路径；30 Hz、Q47.16、稳定命令排序、FNV-1a 与既有随机流不变。派生身份是跨平台确定性的**新增待验项**：ADR 0002 已在 Windows 与 Debian 12 x86_64 / rustc 1.99.1 通过离线 golden 比对，但 v19 派生路径的 golden 需重取、双平台逐字节比对仍待人工，不得声称全平台达成。
- **架构原则与分层**：SRP（派生逻辑只在 `w3-core` 创建路径）、DIP（`w3-client` 依赖抽象冻结输入，不反向引入内核状态写入）、CARP（复用既有 `FrozenDefinitions` / 静态世界而非新造装配表）、LoD（装配层不触碰派生实体内部）；硬红线「唯一状态所有者」「`w3-core` 不反向依赖上层」「显式失败不静默降级」逐条保持。
- **规则与核实状态**：R1.1 [已核]（实体分类与可移动性按冻结定义绑定）、R12.4 [已核]（同源冻结定义 / 内容身份 / seed）、R12.2 [取舍]（帧 0 例外范围收缩）、R1.4 [取舍]（过滤口径沿用不改）；静态摆放数值一律 [待核]（运行时读本机合法导出数据、不入库），`[待核]` 数值 MUST NOT 冻结进权威定义或编译期常量表。

### D2：派生状态进哈希 / 快照 / 恢复 / 首差异与版本 19 / 回放 3

新增权威派生状态 MUST 四处同步；`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 18→19、`REPLAY_VERSION` 2→3 全套升级，protobuf 只追加控制字段 / 消息、沿用 `reserved` 与 canonical 约束；golden hash 按 v19 权威契约如实重取，旧包 / 旧快照 / 旧录像显式拒绝、不迁移。回放仍只记录实际成功应用的外部命令序列（含唯一帧 0），`w3-app` 处理文件编解码但不成为模拟所有者。

- **备选**：不 bump 版本号而静默复用 18 / 2（会把 v18 快照误加载为无派生状态、旧录像静默误解）；只 bump 协议不动快照 / 回放（版本联动失配）；把派生状态仅写哈希不写快照（恢复分叉）。均不选。
- **ADR 0002 与跨平台确定性**：四处同步是 ADR 0002 §6-8 的硬要求；`SNAPSHOT_VERSION`（19）定义的快照头仍含 `defs_hash` / `content_hash`，显式小端编码与稳定 `EntityId` 顺序保证 Windows / Linux 编码结果同源。改权威状态后 MUST 重跑 `cargo test -p w3-core --test determinism` 并做「改坏验红」反向验证（形态①元断言或 A-B 对照）；跨平台逐字节比对待人工。
- **架构原则与分层**：OCP（只追加 proto 字段、不改既有标签 / 帧头）、LSP（普通 Relay 与 `lockstep_client` 同版入口行为等价）、SRP（回放编解码在 `w3-app`）；依赖方向 `w3-core` ← `w3-net` / `w3-client` ← `w3-app` 不变，不引入新依赖。
- **规则与核实状态**：R12.4 [已核]、R12.5 [已拍板 纳入 1.0]、R12.6 [取舍]（回放只含外部批）、R12.7 [取舍]（AI 内部决策不由外部批承载）；golden 具体值 [待核]（按实跑结果登记，不预写在权威定义里）。

### D3：帧 0 批只留开局实体与可玩预放、席位映射与中立保留、Ready 摘要与单包预算不退化

帧 0 批的范围收缩不改变 Ready 摘要的绑定项（`defs_hash` / `content_hash` / seed / 模式 / 有序席位表 / 规范帧 0 批字节）；席位 1 上行、Relay 唯一封存、先写 `CommandLog` 再广播、成功提交游标只按 `apply_frame` 成功推进，均沿用 P25 D3 / D4。编码后批仍须装入同一个 `W3N1` 包并满足 `MAX_OPENING_PAYLOAD=1175` / `MAX_UDP_PACKET_BYTES=1200`，客户端发送前与 Relay 封存前各检查一次，超限以英文明确失败、不追加分片协议。`sloc` 只作元数据、恰好两个合法槽升序映射 1/2、已确认中立归属不变；开局实体与可玩预放的可移动性继续由冻结 `UnitDef` 绑定与 R1.4 双口径过滤。

- **备选**：把帧 0 缩到只发 `SetAi`（会丢开局实体与席位归属，破坏 R12.1）；让双方各发半批（双输入源、原子开局丢失）；由 Relay 加载地图 / 模拟（越出传输层职责）；追加帧 0 分片消息（P2 被否）。均不选。
- **ADR 0002 与跨平台确定性**：帧 0 摘要仍复用 FNV-1a 作一致性检查（不当签名 / 认证）；批字节用确定字段 / 宽度 / 小端与稳定排序，包到达顺序只影响何时同意、不影响帧 0 结果；`W3N1` 布局不变使 Windows / Linux canonical 编码前提不变。
- **架构原则与分层**：ISP（启动控制与运行期输入分离）、SRP（Relay 只有席位 / 帧权威，不加载地图）、显式失败不静默降级；`w3-relay` 不反向依赖 `w3-core` 权威构造。
- **规则与核实状态**：R1.1 [已核]、R1.4 [已核 + 取舍]（不改过滤、金矿 / 树木 / 建筑 / 资源点 MUST NOT 生成 `Move`）、R12.1 [已核 / 本项目取舍]、R12.2 / R12.4 [取舍]、R12.7 [取舍]（历史口径已按 P25 / Q1 拍板各端重算）；`1175` / `1200` 是本项目既有单包预算取值 [取舍]，非 WC3 原生规则，参考缺口已由 P2 拍板、不臆造。

### D4：Hello 先于装配 + 期限 CLI 可配置、墙钟只给失败上界

`lan_melee` 入口在加载地图 / 模型 / HUD 贴图等资产装配之前先 `send_melee_hello` 并等有效 Welcome 绑定本席；装配完成后再由席位 1 提交帧 0。`w3-relay` 入口把 `DEFAULT_STARTUP_DEADLINE_TICKS` 暴露为 CLI 可配置参数（默认沿用 90），`with_deadline` / `tick()` 的启动期限仍只累计认证时钟、到期以 `startup deadline reached` 英文结构化 `key=value` 失败；墙钟只给失败上界，不驱动客户端 30 Hz 累加器、不改每帧 `step()` 次数、不按墙钟补帧或空补。

- **备选**：仅调大默认期限（P3 被否，不解决次序且掩盖问题）；暂不动期限（同）；按墙钟补帧或让加载期间继续服务传输并让缺输入空帧（违 ADR 0002 / D3）；把期限做成动态自适应资产耗时（引入宿主时间到启动合同）。均不选。
- **ADR 0002 与跨平台确定性**：CLI 期限是传输 / 启动会话参数，MUST NOT 进入权威状态、哈希或快照；不同机器装配快慢只影响何时达成开局条件，一旦封存帧 0 后两端走相同命令流，逐帧哈希一致；墙钟抖动不得改变命令排序或帧边界。
- **架构原则与分层**：SRP（装配与会话握手分离）、DIP（装配层依赖会话接口，不自建身份）、LoD（Relay 不感知资产装配）；CLI 解析严格、非法值以英文失败，不改普通 Relay 的既有宽松解析。
- **规则与核实状态**：R12.1 / R12.2 [取舍]（Hello→Welcome→Ready 顺序）、R12.4 [已核]、R12.5 [已拍板 纳入 1.0]；`90` 与 60 s / 3 min 之类上游取值一律 [待核] / [取舍]、不作本项目真值、不冻结进权威定义（参考缺口已由 P3 拍板）。

### D5：帧 0 唯一封存 / 写日志 / 广播与成功提交游标不退化、版本双向拒绝

沿用 P25 D3 / D4 的「登记 / 等 Ready 与候选开局 → 封存帧 0 → 运行」阶段：Hello/Welcome/Ready 与帧 0 入站各自可重发，等同重传幂等、冲突不覆盖已接受候选；只在所有确认同源、完整批匹配、角色合法、单包预算通过时一次提交并先记 `CommandLog` 后广播。收齐人数或广播节拍不构成封帧条件；接收去重 / 调度游标与应用提交游标分离，重复 Welcome 不 rebase、不清已建立的身份 / 游标。新旧版本两端双向可诊断拒绝，版本诊断只按公共封套规则、不按本版业务 schema 解释旧命令。

- **备选**：登记齐即起帧（会丢原子开局）；以 ACK / 入队 / pop 成功冒充应用（成功提交游标退化）；仅按包序号覆盖或迟包挪到下帧（确定性重放被破坏）。均不选。
- **ADR 0002 与跨平台确定性**：帧 0 仍由各端 `apply_frame` 执行、之后普通运行从帧 1 开始；UDP 控制只负责传输，不成为内核时间来源；版本双向拒绝保证不同版端点不会以不同派生语义静默分叉。
- **架构原则与分层**：SRP / ISP（控制与表现、接收与应用分离）、显式失败不静默降级；`w3-net` 封装可靠收集 / 会话，`w3-relay` 只有席位 / 帧权威，无跨 crate 重复权威状态。
- **规则与核实状态**：R12.1 / R12.2 / R12.4 [取舍]、R12.5 [已拍板 纳入 1.0]、R12.7 [取舍]；无新增待核数值。

### D6：分层验收与所有权

以合成数据让双窗口驱动或受控 CPU 输入走「窗口输入翻译 → 会话 → Relay → `apply_frame` → 位置 / 哈希 / 回放」的真路径；CPU 再用不同时序、丢包、重复、收包 / 应用失败与派生身份分叉验证完整帧序。真窗口仅用玩家本机合法 Echo Isles 数据验证同机双窗口 / 真人对 AI、Hello 次序、帧 0 单包预算与己方农民实位移，另验 R1.4 过滤。位置判据不依赖费用，不以菜单 / 动画 / 发送日志代替已执行；缺陷态 / 正式态通过生产入口保留可复跑验红。跨机 LAN、完整一局、像素 / 视觉对齐、跨平台确定性分别列未验或已知限制，未执行 / 待人工、不标通过。

- **备选**：仅比最终画面、直接改核心状态、手写一条移动命令冒充窗口输入、把真实导出素材加入 CI、或以 CPU 全绿替代真窗口（V2 证据边界）。均不选。
- **ADR 0002 与跨平台确定性**：CPU 逐帧验证有因果可复现性；平台门禁与同机真窗不推出全平台确定性，golden v19 双平台逐字节比对与 CI 双平台 `verify_all.py` 待人工 / 待 VM。
- **架构原则与分层**：`w3-core` 唯一模拟所有者（`sim-owner`）、`w3-net` / `w3-relay` 传输（`net-owner`）、`w3-client` 装配与只读呈现（`client-owner`）、`w3-app` 回放编解码（对应所有者）；每批一个唯一所有者、配只读 `critic` 代码门，不跨 owner 混改文件。
- **规则与核实状态**：R1.4 / R13.6 [取舍]、R10.5 [取舍]、R11.1 / R11.4 既有验收边界（判据不改）、R12.1 / R12.2 / R12.4 / R12.7（同前）、§14 第 5 条规则文档同步结论（需同步、尚未执行）；Q3 验收线由 P4 拍板 [已核 决策]、验收证据本身 [待核 / 待人工]。

## 参考项目对照

独立 `reference-researcher` 本轮参考对照报告按 `docs/references/UPSTREAM.md:98-122`「按任务类型的强制参考矩阵」出具；锚均为参考项目内相对路径或矩阵条目，五个项目只读、不复制代码、不引入依赖（ADR 0001）。命中 T1 / T3 / T5 / T6 / T7；T2（移动 / 寻路 / 编队 / 帧阶段语义）与 T4（玩法语义 / JASS / 技能 / FDF UI / 经典规则）本 change 不命中，如实说明、不硬凑条目。

| 矩阵条目 / 项目 / 许可证 | 固定提交与证据锚（项目内相对路径） | 借鉴 | 不借鉴（含许可证理由） |
|---|---|---|---|
| T1 / T6 `vera20k`，GPLv3 + Section 7 附加条款 | `305ea3a75`；`src/net/live_commands/startup.rs:1-10,27-45,147-168`（`StartupAgreement` 只封 houses/active/seed/max_ahead/fps/send_rate/world_hash、`identity()` 固定 `24+2N` 显式小端）、`:236-280`（HELLO 先于 READY、`receive()` 要求 Reliable + source 匹配 + identity 逐字节一致）、`docs/Networking.md:25-33`（"verify build, rules and effective-map agreement before start" / "nothing new is exchanged"）、`:108-127`（加载期限是墙钟失败上界、不驱动模拟补帧）、`:245-256`（`--replay-verify` 校 startup version/rules/map bytes/seed/initial state）；矩阵 `docs/references/UPSTREAM.md:106,111` | **方案 2 同构依据**：启动期只校 `world_hash` / 身份摘要，大批量开局实体由本机安装 / 地图数据本地构造；固定上限 + 显式失败 + 身份摘要 + 重传时序的措辞（`services/relay-protocol/src/envelope.rs:43-49` `MAX_PAYLOAD=720` / `PACK_LIMIT=681`；`services/relay-protocol/src/sequenced/pack.rs:160-180,195-235` `encode_pack_v2` 贪心分包 / 「Every record fits a pack alone」超长单记录显式失败；`src/net/reliable.rs:38-54` `RetryTiming`；`src/net/lan_messages/setup.rs:11-14,36-40` 容量上限 + `TextTooLong`） | 不借鉴 RA2 线格式、启动证书具体字段、运行期已提交历史的分包 / 快照传输（启动期不传开局批；ADR 0005 §4 只传输入命令）；60 s / 3 min 属 RA2 原生取值、不作本项目真值。GPLv3 + Section 7 附加条款**只有真的复制其代码时**才随之进入（`docs/references/UPSTREAM.md:106` / ADR 0001），本项目不复制代码、不引入依赖 |
| T3 / T5 `godot_warcraft3`，MIT | `18b7a70`；`docs/design/game/ROADMAP.md:74-90`、`packages/gameplay/match/melee_bootstrap.gd`（`melee_bootstrap.gd`）、`apps/game/app/match/match_bootstrap_module.gd:50,80,88,103`、`docs/data/PIPELINE.md:253`、`docs/architecture/ASSET_LANES.md:13-17,27`；矩阵 `docs/references/UPSTREAM.md:108,110` | 开局批本机派生、装配（资产车道）与启动（match bootstrap）分离，D1 / D4 的分层措辞；`melee.jui` 类初始化语义只作对照 | 不采用 Godot / GDScript 实现、原创三族单位名 / 数值、浮点路线、派生 JSON / PNG 入库（ADR 0001）；MIT 与 GPLv3 兼容但只读、不复制代码，不作经典规则权威 |
| T7 `ConcordRTS`，GPL-3.0-only（与本项目 GPLv3 同许可族） | `32ab245`；`src/network/snapshots/RuntimeMultiplayerSnapshotTransfer.h:20-28,47-55,80-92`（chunk + ACK、256KiB / 64MiB / 128MiB）、`src/network/snapshots/RuntimeMultiplayerSnapshotSession.h:21-38,62-85`（暂存 → 候选 → 提交）、`API.md:492-498,848`、`src/network/protocol/RuntimeMultiplayerMatchSetup.h:15,85,104,198`（payload 8192、contentFingerprint / randomSeed、FNV-1a canonical wire）；矩阵 `docs/references/UPSTREAM.md:112` | 借内容指纹（`contentFingerprint` / `randomSeed` 作同源身份）与「暂存 → 候选 → 提交」的分层验收措辞、通用 RTS 引擎架构与平台工程方法论 | **不借**快照 / 状态传输（chunk + ACK、大容量上限违 ADR 0005 §4 只传输入命令）、C++ / 依赖 / 子模块；RA2/YR 专属格式 / 规则 / 数值 / 玩法 MUST NOT 作 WC3 事实来源（WC3 以 `WC3-MELEE-RULES.md` 为唯一权威）；`README.md` 自述「开发验收完成 N 项」「逐字节一致」不作本项目已验证事实、不得据其声称跨平台确定性已达成。GPL-3.0-only 同许可族只读不复制即合规，无需 ADR 0001 复核点重评 |
| T2 命中检查：`rts_kernel_cs`，MIT | `edb8790`；矩阵 `docs/references/UPSTREAM.md:107` | 无（本 change 不改移动 / 寻路 / 帧阶段） | 其 `double` 路线与「不承诺跨平台确定性」不采用（ADR 0002）；本轮不命中 T2、未从该项目取证 |
| T4 命中检查：`WarsmashModEngine`，AGPLv3 | `f9e0aeed4`；`resources/Scripts/melee.jui`、`MeleeLobbySlot.java`；矩阵 `docs/references/UPSTREAM.md:109` | 仅 `melee.jui` / 大厅槽位语义（无 Melee 初始化动作表）作背景对照 | **AGPLv3 与 GPLv3 组合有条件，仅借鉴语义、禁止复制代码、不引入 Java / LibGDX 依赖**；`resources/Scripts/melee.jui` 不是初始化动作证据；本轮不命中 T4 |

**参考缺口与拍板**：3914 B 承载路线、`1175` / `90` 取值、Q3 验收口径，五个项目无 WC3 级答案（矩阵 `docs/references/UPSTREAM.md:116-122` 触发时机第 5 条），已由 P2（方案 2）、P3（Hello 次序 + 可配置期限）、P4（沿用 Q3）回到用户拍板，不臆造为 WC3 原生规则、不把参考项目自述当验收证据。`vera20k` 的 `StartupAgreement` 只证明「启动不传开局批」的架构同构性，不证明本项目帧 0 命令集或席位编号；`ConcordRTS` 只借通用架构 / 平台工程，RA2 专属不作 WC3 事实。调研未运行参考构建、未改参考仓库。

## Risks / Trade-offs

- **[Risk] 派生路径改变 `w3-core` 权威创建与状态形状，可能引入难以察觉的分叉** → 四处同步（哈希 / v19 快照 / 恢复 / 首差异）+ 派生身份分叉显式拒绝 + `cargo test -p w3-core --test determinism` 与「改坏验红」反向验证；golden 按新契约重取、不以旧 golden 固定新状态。
- **[Risk] 帧 0 批范围收缩遗漏开局实体或中立归属，破坏 R12.1 / R1.1** → 只保留开局实体与可玩预放，席位映射与中立归属沿用 P25 D2 验证；合成反例覆盖缺槽 / 重复槽 / 歧义归属 / 静态摆放被塞回批。
- **[Risk] Hello 提前后 Welcome 身份尚未确立就装配，产生第二份状态或竞态** → 装配只读派生、不写权威状态；有效 Welcome 前不设置本席、不应用帧 0，缺席以英文失败；成功提交游标退化回归沿用 P25 D4。
- **[Risk] 版本 19 / 回放 3 与客户端 / Relay 发布不同步，旧文件被静默误解** → 客户端 + Relay 同步发布、旧包 / 旧快照 / 旧录像双向显式拒绝、不迁移；回退需同版本配套。
- **[Risk] 可配置期限被误用作模拟时间源或掩盖真数据问题** → 期限只作失败上界、CLI 参数不进权威状态；默认 90 不静默放宽，验收仍以真 Echo Isles 数据与 Q3 分层证据为准。
- **[Risk] 真窗口 / 跨机 / 整局 / 视觉 / 跨平台被 CPU 结果代签** → 一律「未执行 / 待人工」、不标通过；`critic` 清单第 13 项与 §14 第 5 条复核规则文档同步结论的语义真实性。
- **[Risk] 参考项目 RA2 专属事实或 AGPLv3 代码被带入** → 「## 参考项目对照」逐条登记不借鉴与许可证理由，`critic` 清单第 12 项复核；只读、不复制、不引依赖。

## Migration Plan

1. 规格经人批准后按所有者顺序实施（D6）：`w3-core` 派生与版本 19 → `w3-net` / `w3-relay` 帧 0 范围、期限 CLI、版本双向拒绝 → `w3-client` Hello 次序与派生装配 → `w3-app` 回放 3 → 整合门禁与 `critic` 代码门。
2. 版本 19（`PROTOCOL_VERSION` / `SNAPSHOT_VERSION` / `SIM_VERSION`）与 `REPLAY_VERSION` 3 的客户端和 Relay 一并发布；旧包、v18 及更早快照、v2 及更早录像均明确拒绝，不自动迁移、不提供兼容垫片。必要回退 MUST 同时回退同一版本的客户端 / Relay 与相应本机数据，不能拿 v19 快照 / v3 录像向旧版本回放。
3. 归档前复核四个 capability 的 MODIFIED 标题与主 `openspec/specs/<cap>/spec.md` 一致（历史标题仅作合并身份键、正文按新语义），核对主 specs 确已更新；P26 归档、人工 push 与 Windows / Linux 双平台 CI 属 `tasks.md` 的 `## Workflow follow-up`，不计作本设计内步骤。
