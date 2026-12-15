# Spec Delta

## ADDED Requirements

### Requirement: 专用服务器席位授权与 join/start 生命周期

`w3-relay` SHALL 以 Warsmash 式专用服务器角色提供会话令牌式席位授权：`sessionToken` 式令牌绑定授权席位，`join` 计数达到配置的预期真人数后才允许 `start`，`start` 之前不广播运行期帧批。未授权令牌、重复 `join`、满员后新端 MUST 以英文结构化原因显式失败、不静默降级；令牌与席位元数据 MUST NOT 进入模拟权威状态、FNV-1a 状态哈希或由 `SNAPSHOT_VERSION` 定义的快照（ADR 0002 / ADR 0005）。

#### Scenario: 服务器授权席位与 join/start 生命周期

- **WHEN** 两个已授权令牌依次 `join` 达到预期真人数后触发 `start`，并以 `cargo test -p w3-relay` 的会话生命周期用例回放该序列
- **THEN** 每个令牌只占一个授权席位、`start` 前无运行期帧批广播、`start` 后按既有 `MeleeRelay` 帧编排推进；断言 `git diff -- crates/w3-core/` 为空且令牌 / 席位不出现在状态哈希字段集合

#### Scenario: 未授权、重复与满员显式拒绝

- **WHEN** 未授权令牌试图 `join`、已授权端点重复 `join`、或满员后第三个端点试图登记
- **THEN** 三类输入各自以英文结构化原因被拒绝、不改变已授权席位表与 `start` 条件，且不出现「额外端静默挤入」；以 `cargo test -p w3-relay` 的拒绝用例断言

### Requirement: 服务器按帧收集并广播冻结帧批

服务器 SHALL 按帧收集各端输入、全端齐或既定截止后封存并广播冻结帧批，并以 `currentTurnTick` 式服务器侧帧节奏计数表达推进；MUST NOT 跑模拟、MUST NOT 传输游戏状态、MUST NOT 成为第二状态所有者。收集与广播 MUST 落在既有 `W3N1` 25 字节头 + protobuf payload（v19）与 `MeleeRelay` / `FrameAssembler` / `stabilize` / `broadcast_frame` 帧编排内，不另立线格式；帧批内容 MUST 仍仅为玩家输入命令、握手 / 恢复控制及校验值（ADR 0002 / ADR 0005）。

#### Scenario: 按帧收集广播不改只传输入命令

- **WHEN** 两个客户端在同一目标帧分别上行输入、服务器收齐后 `stabilize` 并 `broadcast_frame`
- **THEN** 广播帧批只含输入命令、不含游戏状态，两端 `apply_frame` 后逐帧哈希相同且 `first_difference()` 为 `None`；以 `cargo test -p w3-net` / `cargo test -p w3-relay` 的帧批内容断言与 `W3N1` 25 字节头字节布局对照验证

#### Scenario: 服务器节奏计数不驱动模拟

- **WHEN** 服务器帧节奏计数推进、某帧合法输入在截止前延迟到达或重传补齐
- **THEN** 只在原定帧执行；客户端 30 Hz 累加器、`step()` 次数与命令稳定排序不由服务器计数或包到达改变，`cargo test -p w3-core --test determinism` 作零改动基线全绿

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
