# Spec Delta

## MODIFIED Requirements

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
