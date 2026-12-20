# lockstep-networking Specification

## Purpose
本规范定义多端命令帧编排、可靠传输、逐帧一致性校验与断线恢复的联机契约：只传输玩家输入命令，各端按相同帧序执行相同命令；缺帧、丢包、乱序与断线恢复 MUST NOT 改变模拟确定性。

> 相关 ADR：ADR 0001（资产与法律）、ADR 0002（确定性契约）、ADR 0004（冻结坐标与定点单位）、ADR 0005（protobuf 载荷折中方案）。

## Requirements

### Requirement: Transmit only input commands

联机 SHALL 仅同步外部命令、握手/恢复控制及校验值，MUST NOT 传游戏状态。常规输入仅为已登记真人本席。唯一 Melee 跨席例外是已确认的冻结帧 0 批；AI 内部决策 MUST NOT 经 Relay 广播、进入外部批或回放。各端 SHALL 从同一冻结输入和命令流构造模拟，启用 AI 时各端用 `run_ai` 重算，MUST NOT 本地额外提交开局或 AI 命令（R12.2 / R12.4 / R12.7 / ADR 0002 / ADR 0005）。

#### Scenario: 相同命令流

- **WHEN** 两个客户端收到同一份开局和后续冻结命令流，在人机场景启用本地确定性 AI（R12.2 / R12.4 / R12.7）
- **THEN** 两端逐帧状态哈希相同且无首差异，未发送权威游戏状态

#### Scenario: AI 决策不进帧流（R12.7 / 被否台账 R1 / R2）

- **WHEN** 输入流尝试提交未经开局确认的跨席、AI 席或开局控制命令，或客户端试图另加外部 AI 决策源（R12.2 / R12.7）
- **THEN** 只有符合席位与阶段约束的输入进入权威帧批；不接纳任何以 AI 身份输出的外部决策、不出现双命令源

### Requirement: Reliable UDP delivery and ordering

系统 SHALL 提供 UDP 可靠发送队列、重传与按帧排序，MUST NOT 以包到达顺序决定执行顺序。Melee 运行期 SHALL 以有界窗口接收当前及允许的未来帧输入，按包帧和命令目标帧匹配、按登记端点和发送/命令席匹配；同帧独立命令合并，等同重传幂等，冲突不覆盖。缺失输入按既定截止处理，过期输入 MUST NOT 补到下一帧；启动例外见帧 0 门（ADR 0002 / ADR 0005）。

#### Scenario: 丢包重传

- **WHEN** 一个命令包丢失但在该帧封存前重传补齐（R12.2）
- **THEN** 命令恰好在原定帧执行一次，不改变后续帧序；已封帧才到达的包不被挪帧

#### Scenario: 双端同帧且单端独立多命令（R12.2 / R13.6）

- **WHEN** 双端在相同目标帧分别上行，其中一端独立发送多条普通/玩法命令，未来 `tick+1` 包先到且有等同重传
- **THEN** 当前帧和未来帧分别收集，各自合法命令不相互覆盖、等同重传不重复，冻结内容按既有稳定键提交，同一截止前乱序不改变结果

#### Scenario: 不收错席、错帧、过期及冲突输入（R12.2 / R12.7）

- **WHEN** 端点未绑定、发送席/命令席不匹配、包帧与命令目标帧不一致、包已过期或超窗口、同一命令键的内容冲突，或常规输入携带仅开局允许的控制命令
- **THEN** 对应非法批/重传不改变权威帧批，不覆盖已接纳命令，不会在当前或下一帧执行；当前帧仍按既定截止封存

### Requirement: Per-frame checksum comparison

多人对局 SHALL 交换并比对逐帧校验值；不一致 MUST 被检测并可定位到首个差异字段。

#### Scenario: 检测到 desync

- **WHEN** 某客户端状态哈希与对端不一致
- **THEN** 报告差异帧与 `first_difference()` 字段名，不静默继续

### Requirement: Reconnection and replay recovery

断线客户端 SHALL 保留原身份，以最后成功应用的帧（未应用时从 0）为补发依据，续接到最新连续帧；收包、排队、取出备应用及失败应用 MUST NOT 推进提交游标。Melee 原端点重复登记 SHALL 保持席位、不重开对局，不因后续 Welcome 前移调度基准或重置游标。MUST NOT 重复应用已提交帧或历史事件；不扩展地址迁移/观战（ADR 0002 / ADR 0005）。M7 收口 SHALL 让追帧游标与回放加载走互不混淆的两条路径、降级 / 只读相位显式返回英文结构化原因而不静默本地代跑，观战 / 多视角仍为表现层只读派生（R12.3 / R12.5 / R10.5 / ADR 0002 / ADR 0005）。

#### Scenario: 短暂断线

- **WHEN** 已应用帧 0 的原端点重新登记并请求补发，先收到重复 Welcome、帧 0 或多份补发包（R12.5 / R12.4）
- **THEN** 仍为原席位，从首个未成功应用帧重接；帧 0 和历史事件不重复，追上时逐帧哈希与正常路径同源

#### Scenario: 排队和失败均不确认成功（R12.2 / R12.4 / R12.5）

- **WHEN** 某帧已收到/排队但尚未应用，或曾应用失败后选择恢复
- **THEN** 不确认该帧；重试从该帧且用最后成功的权威状态，不能跳过、带着部分失败写入继续或重复成功帧；不能安全恢复时显式失败

#### Scenario: M7 追帧与回放加载互不串流（R12.4 / R12.5 / ADR 0002 / ADR 0005）

- **WHEN** 同一端点在加载合法录像观看的同时断线重连，并按 `crates/w3-client/tests/rejoin_fallback.rs` 的相位用例注入 `ReplayUnavailable` / `GapTooLarge` 降级与只读相位输入
- **THEN** 追帧只按首个未成功应用帧续接、回放只走 `apply_replay` 独立入口，两条路径不互相注入帧流；非 `Active` 相位显式返回 `ClientError::ReadOnly`、不静默代跑；录像加载与补帧都不重复应用已提交帧、逐帧哈希与正常路径同源（R12.4 / R12.5 / ADR 0002 / ADR 0005）

### Requirement: Own frame envelope with protobuf payload

网络层 SHALL 保留 `W3N1` 固定 25 字节显式小端帧头、现有 `payload_len` / FNV-1a 覆盖语义与 canonical protobuf 编码约束；`PROTOCOL_VERSION` SHALL 为 19。旧版（18 及更早）与新版 MUST 双向可诊断地拒绝、不交付给权威命令流；`SNAPSHOT_VERSION` / `SIM_VERSION` 19 与 `REPLAY_VERSION` 3 由客户端和 Relay 同步发布，旧包 / 旧快照 / 旧录像显式拒绝、不迁移（R12.1 / R12.2 / R12.4 / ADR 0002 / ADR 0005）。

#### Scenario: 帧头字节布局不变

- **WHEN** 编码命令包或 Melee 启动控制包（R12.2）
- **THEN** 帧头各字段位置与字节序不变，仍为 25 字节，校验覆盖范围不变，载荷不包含状态 / 资产，且不出现帧 0 分片重组控制消息

#### Scenario: 版本不匹配

- **WHEN** 18 版客户端连 19 版 Relay，或 19 版客户端连 18 版 Relay；另以 18 版输入包、v18 快照或 v2 录像触达 19 版端点（R12.1 / R12.2 / R12.4）
- **THEN** 连接双方按各自角色可识别版本不符（版本诊断或既有 Reject），不解码不兼容的游戏负载、不误载旧快照或旧录像，不发生注册、帧 0 应用或静默超时降级

#### Scenario: 版本 19 联动与旧版拒绝（R12.1 / R12.4）

- **WHEN** 应用版本变更后核对 `PROTOCOL_VERSION`、`SNAPSHOT_VERSION`、`SIM_VERSION` 与 `REPLAY_VERSION`，并用旧版文件做恢复 / 回放反例（R12.4）
- **THEN** 前三者同为 19、回放为 3，旧版逐类以英文明确拒绝；不因版本号不一致把派生身份不同的状态静默当成同源

### Requirement: Canonical protobuf encoding constraints

系统 SHALL 对 protobuf 载荷施加确定性编码约束：MUST NOT 使用 `map` 字段；字段编号只追加、不复用、不改名且删除后保留 `reserved`；MUST NOT 透传或回显 unknown fields；MUST 锁定 `prost` / `prost-build` 版本并写入 `Cargo.lock`；MUST NOT 产生非规范 varint 编码。命令数值字段 SHALL 使用定宽 `int64` / `uint64` / `uint32` / `bool`，MUST NOT 使用 `float` / `double`；`SimFixed` SHALL 以 `raw()`（i64）传输。proto schema 变更 MUST 同步 bump `PROTOCOL_VERSION`。

#### Scenario: 禁用不确定编码

- **WHEN** 定义或生成 `.proto` schema 并编码同一批命令
- **THEN** schema 不含 `map` 字段、未知字段被丢弃且不回显、生成代码在 Windows / Linux 双平台编码结果逐字节一致

#### Scenario: 定点数值无浮点

- **WHEN** 编码含坐标 / 速度 / 攻击范围的命令
- **THEN** 该字段为 `int64` 的 `SimFixed::raw()`，无 `f32` / `f64` 参与线格式

#### Scenario: schema 变更同步版本

- **WHEN** `.proto` 字段发生增改
- **THEN** `PROTOCOL_VERSION` 同步递增，旧版本客户端被 `Reject` 明确拒绝

### Requirement: Unchanged simulation determinism boundary

网络层 MUST NOT 传游戏状态或成为模拟所有者。各端 SHALL 按整数帧和既有稳定排序一次提交同帧命令；`w3-core` MUST 保持零依赖且不反向依赖网络或呈现。AI 目标及其调度按 `ai-player-lockstep` 进入 FNV-1a 哈希、由 `SNAPSHOT_VERSION` 定义的快照（18）、恢复与首差异诊断；除此，席位传输/呈现元数据 MUST NOT 进入模拟权威状态（ADR 0002 / ADR 0005）。历史需求/场景标题仅作归档身份键，以正文为准。

#### Scenario: 双端逐帧一致

- **WHEN** 两端解码并应用同源冻结命令流（R12.2 / R12.4）
- **THEN** 逐帧哈希相同、`first_difference()` 为 `None`，每帧只经一次 `apply_frame` 推进

#### Scenario: 内核零改动

- **WHEN** 校验依赖与确定性回归（R12.2 / R12.4）
- **THEN** 内核不依赖传输、客户端或渲染；确定性测试全绿，允许有明确的权威 AI 字段变更

#### Scenario: 联机接入不新增权威状态

- **WHEN** 同一冻结输入的两端使用不同本席、镜头或窗口大小（R10.5 / R12.4）
- **THEN** 哈希字段集合与本地对局一致，快照头保留 `defs_hash` / `content_hash`，这些呈现/会话输入不进入模拟权威状态

### Requirement: Client session feeds the shared presentation pipeline

联机会话 SHALL 经同一 `FrameProducer` / `StepDriver` 与 `Scene` / `GpuContext` 呈现接缝复用 `ClientApp`，MUST NOT 建立第二套呈现代码或第二份 `RtsMatch` 权威状态。完整客户端不改用简易 `RendererApp::run()`；适配层只提交冻结帧批，不反向引入内核依赖（ADR 0002 / ADR 0005）。

#### Scenario: 联机与本地同管线

- **WHEN** 启动联机对局并接入会话（R12.1 / R12.2）
- **THEN** 使用本地与联机共享的呈现管线，全程只有一个模拟写入者

#### Scenario: 联机适配层内核零改动

- **WHEN** 对记录的同一命令流更换窗口呈现条件或还原后继续运行（R12.2 / R12.4）
- **THEN** 呈现不写权威状态；联机 `apply_frame` 是唯一推进接缝，零额外 `step()`，哈希一致且不引入内核反向依赖

### Requirement: Network timing MUST NOT drive the fixed timestep

网络到达、重传、乱序、恢复、启动期限 MUST NOT 驱动客户端 30 Hz 累加器、改变每帧 `step()` 次数或命令排序。启动期限 `DEFAULT_STARTUP_DEADLINE_TICKS` SHALL 可经 CLI 配置、墙钟只给失败上界；客户端 MUST 在资产装配前先上行 Melee Hello，使装配耗时不占用启动期限。启动只等明确开局条件、到期以英文结构化原因失败，不按墙钟补帧、不空补。逐帧校验与差异诊断 SHALL 保留，`W3N1` 布局与 canonical 约束不变（R12.2 / R12.4 / R12.5 / ADR 0002 / ADR 0005）。

#### Scenario: 网络抖动

- **WHEN** 某帧的合法输入在截止前延迟到达或被重传补齐（R12.2 / R12.4）
- **THEN** 只在原定帧执行；客户端累加器帧预算不由包到达改变，逐帧模拟哈希一致

#### Scenario: 断线恢复不重放

- **WHEN** 短暂断线后重新接入（R12.4 / R12.5）
- **THEN** 仅应用未成功提交的连续帧，不随恢复包额外步进或重复历史事件，成功提交游标只按 `apply_frame` 成功推进

#### Scenario: 线格式不变

- **WHEN** 监察混合命令批和其启动控制包（R12.2）
- **THEN** 固定帧头、canonical 编码和校验覆盖语义不变，协议 / 快照 / 模拟 / 回放版本按各自常量与权威字段变更显式升级

#### Scenario: Hello 先于装配且期限可配置（R12.1 / R12.2 / R12.4）

- **WHEN** 客户端以可配置 `DEFAULT_STARTUP_DEADLINE_TICKS` 启动，资产装配耗时超过默认值，并在 Hello 前先完成完整装配作为缺陷态反例（R12.2 / R12.4）
- **THEN** 正式态 Hello 先于装配上行、Relay 在装配期间不累计启动期限至失败，期限到期仍以 `startup deadline reached` 英文结构化失败；缺陷态在启动期限到达时无法完成握手且验红，两种次序都不驱动模拟补帧或改变命令排序

### Requirement: Melee 真人席位由 Relay 唯一分配（R12.1 / R12.5 / R12.7）

Melee Relay SHALL 显式配置 1 或 2 个真人，分别冻结 `1=真人, 2=AI` 与 `1=真人, 2=真人`；0 和中立归属不得作为真人席。按端点首次登记顺序分配真人席，重复登记原席不变，满员拒绝新端。客户端 MUST 只接受配置 Relay 的有效 Welcome 绑定本席，且不把 CLI 标签当身份或游标（ADR 0002 / ADR 0003 / ADR 0005）。

#### Scenario: 反序和相同标签不决定席位（R12.1 / R12.5）

- **WHEN** 两端反序登记或带相同标签，已有端点重发 Hello，另一个新端点试图在满员后登记
- **THEN** 新对局真人仍仅各占 1/2，原端点保持同席；额外端被拒；客户端忽略非配置 Relay 的 Welcome，本席不被标签、未知端或相冲突 Welcome 覆盖

### Requirement: Melee 开局只封存一次完整帧 0（R12.1 / R12.2 / R12.4 / R12.7）

Relay SHALL 分离登记和封帧；所有预期真人在有效 Welcome 后以 Ready 确认同一冻结开局摘要（定义、内容、种子、模式、席位表、规范帧 0 批）。帧 0 批 SHALL 只含开局实体与可玩预放，席位映射与既有中立归属保留；静态摆放 MUST NOT 由该批全量 `Spawn` 上行，改由各端从同一冻结定义 / 内容身份 / seed 本地确定性派生。编码后批 MUST 装入同一个 `W3N1` 包并满足 `MAX_OPENING_PAYLOAD=1175` 与实际 UDP 字节预算；超限明确失败、MUST NOT 追加分片或多包重组协议。仅授席 1 的原端点经输入入口提交完整匹配的帧 0，Relay 唯一封存、先写 `CommandLog` 再广播，成功提交游标不退化；超时或失配以英文显式失败，不用普通空补。版本 19 两端同步、旧版双向可诊断拒绝（R12.1 / R12.2 / R12.4 / R12.7 / ADR 0002 / ADR 0005）。

#### Scenario: 确认与开局乱序重传（R12.2 / R12.4）

- **WHEN** 席位 1 的收缩后开局批先于末位 Ready 到达，初次 Hello/Welcome/Ready 或帧 0 丢失后重传，或客户端先收到 Frame 后收到有效 Welcome
- **THEN** 同一 Ready 与批幂等；封存前无模拟帧，满足所有条件后日志中只有一次完整帧 0；接收端未绑定时不应用也不跳过，之后以连续序列只应用一次帧 0，派生身份与各端一致

#### Scenario: 缺失、冲突或不匹配开局不推进（R12.2 / R12.4 / R12.7）

- **WHEN** 未收齐 Ready、开局批缺失 / 超限 / 混入静态摆放 `Spawn`、来源未授席 1、摘要 / 角色 / 批不符、派生身份不一致或重传内容冲突
- **THEN** 无不合法开局写入，无帧 0 空补；合法候选不被冲突覆盖，确认冲突或启动期限到期以英文明确失败，不启动普通帧流

#### Scenario: 派生身份与单包预算不退化（R12.1 / R12.2 / R12.4 / R12.7）

- **WHEN** 用真实导出的摆放数据装配帧 0 批并编码，另以只改 `defs_hash` / `content_hash` / seed 之一构造反例
- **THEN** 帧 0 批只含开局实体与可玩预放、`payload <= MAX_OPENING_PAYLOAD=1175` 且不追加分片协议；两端从同一冻结身份派生出相同静态摆放，Ready 摘要一致，反例在帧 0 前可诊断失败、不进入模拟

### Requirement: 专用服务器席位授权与 join/start 生命周期

`w3-relay` SHALL 以 Warsmash 式专用服务器角色提供会话令牌式席位授权：`sessionToken` 式令牌绑定授权席位，`join` 计数达到配置的预期真人数后才允许 `start`，`start` 之前不广播运行期帧批。未授权令牌、重复 `join`、满员后新端 MUST 以英文结构化原因显式失败、不静默降级；令牌与席位元数据 MUST NOT 进入模拟权威状态、FNV-1a 状态哈希或由 `SNAPSHOT_VERSION` 定义的快照（ADR 0002 / ADR 0005）。M7 收口 SHALL 把该生命周期与帧批广播、断线重连追帧、回放加载放在同一验收序列内验证，席位 / 令牌元数据仍为会话层只读编排、MUST NOT 进权威状态 / 哈希 / 快照（当前 24）；AI 席位仍由冻结开局命令目标指定、§0.3 T5 三口径不变（R12.1 / R12.5 / R12.7）。

#### Scenario: 服务器授权席位与 join/start 生命周期

- **WHEN** 两个已授权令牌依次 `join` 达到预期真人数后触发 `start`，并以 `cargo test -p w3-relay` 的会话生命周期用例回放该序列
- **THEN** 每个令牌只占一个授权席位、`start` 前无运行期帧批广播、`start` 后按既有 `MeleeRelay` 帧编排推进；断言 `git diff -- crates/w3-core/` 为空且令牌 / 席位不出现在状态哈希字段集合

#### Scenario: 未授权、重复与满员显式拒绝

- **WHEN** 未授权令牌试图 `join`、已授权端点重复 `join`、或满员后第三个端点试图登记
- **THEN** 三类输入各自以英文结构化原因被拒绝、不改变已授权席位表与 `start` 条件，且不出现「额外端静默挤入」；以 `cargo test -p w3-relay` 的拒绝用例断言

#### Scenario: M7 生命周期收口与回放 / 重连同序列（R12.1 / R12.2 / R12.5 / R12.7 / ADR 0002）

- **WHEN** 按「授权席位 → `start` → 唯一帧 0 封存 → 按帧广播冻结帧批 → 断线重连追帧 → 回放保存加载」同一序列推进一场真人 VS AI 对局，并核对逐帧哈希与 `git diff -- crates/w3-core/`
- **THEN** 全程只有一次 `start`、一个 `MeleeRelay` 帧编排与一个 `apply_frame` 推进接缝、帧批仍只含玩家输入命令 / 握手恢复控制 / 校验值；各阶段逐帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`；会话令牌 / 席位表不进权威状态 / 哈希 / 快照，AI 决策各端 `run_ai` 重算且不进联机 `CommandBatch`（R12.1 / R12.2 / R12.4 / R12.5 / R12.7 / §0.3 T5 / ADR 0002 / ADR 0005）

### Requirement: 服务器按帧收集并广播冻结帧批

服务器 SHALL 按帧收集各端输入、全端齐或既定截止后封存并广播冻结帧批，并以 `currentTurnTick` 式服务器侧帧节奏计数表达推进；MUST NOT 跑模拟、MUST NOT 传输游戏状态、MUST NOT 成为第二状态所有者。收集与广播 MUST 落在既有 `W3N1` 25 字节头 + protobuf payload与 `MeleeRelay` / `FrameAssembler` / `stabilize` / `broadcast_frame` 帧编排内，不另立线格式；帧批内容 MUST 仍仅为玩家输入命令、握手 / 恢复控制及校验值（ADR 0002 / ADR 0005）。M7 收口 SHALL 保持「全端到齐再推进」轮次语义与席位→订单执行器映射、`W3N1` 25B 头 + protobuf canonical 与 `PROTOCOL_VERSION`（当前 24）、`ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序一律不变；仅实施期确需改线格式才按 ADR 0005 §3 走全套（R12.2 / R12.4 / ADR 0002 / ADR 0005）。

#### Scenario: 按帧收集广播不改只传输入命令

- **WHEN** 两个客户端在同一目标帧分别上行输入、服务器收齐后 `stabilize` 并 `broadcast_frame`
- **THEN** 广播帧批只含输入命令、不含游戏状态，两端 `apply_frame` 后逐帧哈希相同且 `first_difference()` 为 `None`；以 `cargo test -p w3-net` / `cargo test -p w3-relay` 的帧批内容断言与 `W3N1` 25 字节头字节布局对照验证

#### Scenario: 服务器节奏计数不驱动模拟

- **WHEN** 服务器帧节奏计数推进、某帧合法输入在截止前延迟到达或重传补齐
- **THEN** 只在原定帧执行；客户端 30 Hz 累加器、`step()` 次数与命令稳定排序不由服务器计数或包到达改变，`cargo test -p w3-core --test determinism` 作零改动基线全绿

#### Scenario: M7 帧批收口与线格式零改动（R12.2 / R12.4 / ADR 0005 §3）

- **WHEN** 收尾核对 `git diff -- crates/w3-core/`、`W3N1` 25 字节头与 canonical protobuf 编码逐字节对照、`PROTOCOL_VERSION` / `SNAPSHOT_VERSION` / `SIM_VERSION` 当前值（24）
- **THEN** 六项 ADR 0002 契约、稳定排序、逐帧校验比对与线格式零改动；零新增权威状态字段故无需扩展哈希 / 快照，仅在实施期确有字段新增时按 ADR 0002 §6-8 四处同步与版本拒绝全套；不照搬 vera20k / openwar3 线格式、不据参考项目声称确定性新验证（R12.2 / R12.4 / ADR 0002 / `UPSTREAM.md` 矩阵 T1 / T6 / T7）

### Requirement: 客户端排队语义落在既有的整数帧接缝内

`w3-net` SHALL 承接 `GameTurnManager` / `QueuedMessage` 的「按帧 / turn 排队、本地追到才放行」语义：由既有 `FrameScheduler` / `pop_ready()` 按帧号排序、去重、放行到 `apply_frame`，`ClientSession` 只编排输入命令与校验值、不持有模拟。MUST NOT 引入 delta、墙钟、渲染帧率、`Gdx.graphics.getDeltaTime()` 或 `float` 数值；`crates/w3-net/src/reliable.rs:1-3` 逻辑 tick 驱动重传不变；`NetSessionDriver` 继续 `pop_ready()` → `apply_frame`，`w3-client` 零改动（ADR 0002 / ADR 0005）。

#### Scenario: 客户端排队语义落在既有 30 Hz / apply_frame 内

- **WHEN** 客户端收到乱序、重复与未来帧批，经 `FrameScheduler` 排队后由 `NetSessionDriver` 的 `pop_ready()` 取出
- **THEN** 只按连续整数帧恰好一次 `apply_frame` 推进、重放不重复执行，逐帧模拟哈希一致；以 `cargo test -p w3-net` 的排队用例与 `git diff -- crates/w3-client/` 为空验证

#### Scenario: 不引入 delta / 墙钟 / float

- **WHEN** 监察客户端排队与放行路径的驱动源，并尝试注入墙钟 / delta / `float` 缺陷态
- **THEN** 放行仍只由整数帧号与既有 `apply_frame` 成功游标决定、逻辑 tick 驱动重传不变；缺陷态被回归断言检出（改坏验红），`cargo test -p w3-core --test determinism` 零改动基线全绿

### Requirement: 确定性契约与线格式零改动

本 change MUST NOT 改动 ADR 0002 六项契约（`SimFixed` Q47.16、30 Hz 整数帧、`Frame` 整数帧 +1、`RtsMatch::step()` 无 delta、`ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、FNV-1a 状态哈希）与唯一状态所有者 `RtsMatch`；由 `SNAPSHOT_VERSION` 定义的快照、`first_difference()`、`w3-core` 零依赖零上层依赖、AI 各端 `run_ai` 重算、逐帧校验比对、`W3N1` 25 字节头 + protobuf v19 与 `PROTOCOL_VERSION` 一律不变。零新增权威状态字段，故无需扩展状态哈希与快照；golden hash 据实登记（预期不变但不得声称必然不变），不得据本 change 声称跨平台确定性有新验证（ADR 0002 / ADR 0005）。

#### Scenario: 六项契约与 W3N1 线格式零改动

- **WHEN** 实施完成后核对 `git diff -- crates/w3-core/` 为空、`PROTOCOL_VERSION` 不 bump、`W3N1` 25 字节头与 canonical protobuf 编码逐字节对照
- **THEN** 六项契约、稳定排序、逐帧校验比对与线格式零改动，`first_difference()` 行为不变，旧 / 新版本双向可诊断拒绝的既有语义不退化

#### Scenario: 零新增权威状态与 golden hash 据实登记

- **WHEN** 用同一冻结输入跑 `cargo test -p w3-core --test determinism -- --nocapture` 并比对 golden hash 与哈希字段集合
- **THEN** `determinism` 全绿作零改动基线、哈希字段集合与本地对局一致（无需扩展哈希 / 快照），golden hash 变化如实登记而不预设结论；不把本机全绿冒充 macOS / ARM64 / 其它 rustc 的跨平台确定性新验证
