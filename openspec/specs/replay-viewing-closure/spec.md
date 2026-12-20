# replay-viewing-closure Specification

## Purpose

定义 S2 回放录像收口的系统行为契约：录像保存 / 加载与冻结身份校验、整数倍率变速只用于观看、多视角与观战席位只读派生、回放与断线重连追帧游标互不混淆；承接 R12.3 / R12.4 / R12.6 与 ADR 0002 确定性边界，零资产、零录像样本入库。

## Requirements

### Requirement: 录像保存加载与冻结身份校验（S2 / R12.4 / R12.6 / ADR 0002）

录像 SHALL 含冻结身份（`defs_hash` / `content_hash` / seed）与真实帧 0 所在的已应用帧流，MUST NOT 重造开局、录入 AI 内部决策或任何暴雪资产 / 导出数据。加载 SHALL 严格校验 magic / `REPLAY_VERSION`（当前 3）/ 长度 / 帧数 / 帧号严格递增，应用入口须独立检查目标定义、内容与种子，拒绝非法格式或异源录像；重放 MUST 经既有 `apply_frame` 逐帧推进且哈希与原局一致（R12.4 / ADR 0002）。仓库 MUST NOT 提交任何录像样本（R12.6 / ADR 0001）。

#### Scenario: 保存加载往返与原局逐帧一致（S2 / R12.4 / R12.6）

- **WHEN** 记录一场双真人或真人 VS AI 实际成功应用的帧流与哈希 / 快照检查点，保存为本机路径录像后由同一冻结身份加载重放，并以 `crates/w3-app/tests/replay_roundtrip.rs` 的往返用例复验
- **THEN** 录像只含整数命令与冻结身份、用已录帧 0 原字节重放且恰好一次、不调用新布局生成；与原局逐帧 `compute_state_hash()` 及检查点快照相等、`first_difference()` 为 `None`、快照恢复继续同轨迹；`git ls-files` 无录像样本 / MPQ 派生数据命中（R12.4 / R12.6 / ADR 0001 / ADR 0002）

#### Scenario: 合法格式但异源录像在首次应用前被拒绝（R12.4 / ADR 0002）

- **WHEN** 分别更换合法当前构建录像的 `defs_hash` / `content_hash` / seed，确认解码成功，再由 `w3-app` 的 `apply_replay` 应用到独立装配的目标对局，或注入截断 / 帧号不递增 / 版本不符的录像
- **THEN** 首个 `apply_frame` 前报告对应字段不匹配或以英文结构化原因明确拒绝；零帧应用且目标 tick、哈希及快照不变；匹配录像走同一入口、不静默迁移旧版本（R12.4 / ADR 0002 §6-8 / ADR 0005 §3）

### Requirement: 变速只用于回放观看且为整数倍率（S2 / R12.3 / ADR 0002 §2-3）

变速 SHALL 以整数分子 / 分母倍率缩放观看会话的帧累加器，只作用于回放观看，MUST NOT 作用于联机 lockstep 对局、`step()` 次数、命令稳定排序、权威状态 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照（当前 24）/ `first_difference()`。MUST NOT 引入墙钟、`f64` 或渲染帧率作为倍率来源（R12.3 / ADR 0002 §2-3 / §5 / ADR 0005）。本 capability 零新增权威状态字段；若实施期确需新增字段 MUST 同时进入状态哈希、由 `SNAPSHOT_VERSION` 定义的快照、`first_difference()` 与恢复。

#### Scenario: 变速观看不改变逐帧哈希与快照（R12.3 / R12.4 / ADR 0002）

- **WHEN** 对同一份录像分别以 1× 与整数倍率（如 2× / 1/2×）加载观看，逐帧比较 `compute_state_hash()` 与 `capture_snapshot()` 字节，并以 `crates/w3-client/tests/viewing_session.rs` 的观看用例复验
- **THEN** 各倍率下重放轨迹与哈希逐帧一致、`first_difference()` 为 `None`、倍率只改变观看消费节奏；命令排序键 / 帧阶段 / 哈希字段集合不变，无 `f64` / 墙钟参与（R12.3 / R12.4 / ADR 0002 §2-3）

#### Scenario: 变速作用于联机对局的缺陷态验红（R12.3 / ADR 0002 §5）

- **WHEN** 构造缺陷态把观看倍率接入联机 `FrameAccumulator` 或 `RtsMatch::step()`，经同一装配与推进路径注入同一判据，并加测试内反例元断言防恒真（形态①）
- **THEN** 判据「变速只影响观看、不改变权威帧推进」在缺陷态必失败、正式态必通过；`cargo test -p w3-core --test determinism -- --nocapture` 作零改动基线全绿，元断言证明判据非恒真（R12.3 / `CODEBUDDY.md §5`）

### Requirement: 多视角与观战席位为表现层只读派生（S2 / R12.3 / R12.5 / R10.5 / ADR 0002）

`ViewSeat` 多视角稳定切换与 `SpectatorRegistry` 观战席位登记 SHALL 为表现层只读派生、按稳定席位序呈现，敌方 / 中立只读查看受既有可见性限制；MUST NOT 进权威状态 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照（当前 24）/ `first_difference()`，观战席 MUST NOT 提交权威命令或成为第二状态所有者（R12.3 / R12.5 / R10.5 / §0.3 T5 / ADR 0002）。

#### Scenario: 多视角切换与观战登记不改权威态（R12.3 / R12.5 / R12.7 / ADR 0002）

- **WHEN** 在一场对局录像中依次切换多个 `ViewSeat` 并登记观战席位，同时以双实例逐帧比较哈希 / 快照，核对 `git diff -- crates/w3-core/` 与观战席命令提交记录
- **THEN** 视角 / 席位切换只改变只读呈现投影、逐帧哈希与快照相同、`first_difference()` 为 `None`；观战席零权威命令提交、AI 决策仍各端 `run_ai` 重算且不进联机 `CommandBatch`（R12.3 / R12.5 / R12.7 / §0.3 T5 / ADR 0002）

### Requirement: 回放与断线重连追帧游标互不混淆（S1 / R12.4 / R12.5 / ADR 0005）

回放加载 SHALL 走 `apply_replay` 独立入口、断线补帧 SHALL 走 `ClientSession` / `ReconnectController` 以最后成功应用帧为补发依据的追帧路径，两者 MUST NOT 互相注入帧流或重复应用已提交帧；收包、排队、取出备应用及失败应用 MUST NOT 推进提交游标，不能安全恢复时以英文结构化原因显式失败（R12.4 / R12.5 / ADR 0002 / ADR 0005）。

#### Scenario: 回放与补帧并行不串流（R12.2 / R12.4 / R12.5）

- **WHEN** 同一端点在加载合法录像观看的同时发生短暂断线重连、收到重复 Welcome / 帧 0 / 多份补发包，并以 `cargo test -p w3-net` / `crates/w3-client/tests/rejoin_fallback.rs` 用例复验
- **THEN** 观看轨迹只由录像帧流推进、追帧只按首个未成功应用帧续接到最新连续帧、原席位不变；两条路径不互相注入、帧 0 与历史事件不重复，追上时逐帧哈希与正常路径同源，只读 / 降级相位不静默本地代跑（R12.2 / R12.4 / R12.5 / ADR 0005）
