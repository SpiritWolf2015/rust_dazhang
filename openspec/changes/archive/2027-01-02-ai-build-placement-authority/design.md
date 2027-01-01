# Design

## Context

见 `proposal.md` 的 Why 与 What Changes。约束：ADR 0002（SimFixed Q47.16、30 Hz 整数帧、稳定命令排序、FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的完整快照，当前 30）、ADR 0005（只追加 tag、旧版拒绝）、ADR 0004、`docs/references/WC3-MELEE-RULES.md` 的 `R12.7` / `R12.2` / `R4.1` / `R1.4` / `R1.5` / `S1` 与 `S1`；§0.3 T5 三口径不变。**互补口径**（总纲规格门 `critic` B1 修订、lead 2027-01-01 拍板选①）：本 change 只替换 `run_decision_pass` 形状表回落（`crates/w3-core/src/ai_decision_pass.rs`），`run_ai_decision_chain`（`crates/w3-core/src/sim_match_world.rs:1553-1568`）注入 JASS 脚本时仍优先 `run_jass_ai`（`:1657-1698`），M6 的 `jass-vm-triggers` / `ai-jass-decisions` capability 仍是六类行为契约；MUST NOT 新增第二决策源、MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释形态（`docs/decisions/0003-scope.md:184-189`、`docs/roadmap/1.0-gameplay-milestones.md` §4 M6 行）。 本轮为成文，需求契约见 `specs/ai-player-lockstep/spec.md`。

## Goals / Non-Goals

**Goals:**

- 让 AI 建造有合法命令面与权威施工状态，替换随机 rawcode 实体堆积。
- 守确定性硬门禁与「决策不进联机 `CommandBatch`」口径，给出形态①反向验证与可执行的验收判据。

**Non-Goals:**

- 不改 `WC3-MELEE-RULES.md` 的 `R-x.y` 条文 / §15 / §0.2 N5 / 附录 R12.7 行 / `docs/roadmap` M6 行；不新增里程碑编号、不纳入 N1–N6。
- 不引入第二决策源、不改 `R12.7` 已拍板 JASS 形态；不复制参考项目代码、不入库任何资产或导出数据。

## Decisions

### D1 命令面只追加 tag 且旧版拒绝

**实施期方案对齐修订（2027-01-01，lead 拍板，核心 requirement 不变）**：不动 `GameplayTrain`（3 字段 + `reserved 4 to 8`），改为新增 `GameplayCommandKind::Build { worker: EntityId, unit_def: DefId, cell_x: i32, cell_y: i32 }` 与 `hash_gameplay_command` kind code 43（现有最大 42，`crates/w3-core/src/gameplay.rs:2573`）；`crates/w3-net/src/proto/w3net.proto` 新增 `message GameplayBuild { uint64 worker = 1; uint32 unit_def = 2; int32 cell_x = 3; int32 cell_y = 4; reserved 5 to 8; }`，`GameplayCommand.oneof` 只追加 `GameplayBuild build = 65;`（现有 tag 4–13 / 33–64、`reserved 14 to 32` 与 `GameplayTrain` 一字不动，`:300-346` / `:355-360`）。不扩 `Train` 的实证理由：`GameplayCommandKind::Train` 在 `crates/` 有 **87 处构造点**（`grep -rn "GameplayCommandKind::Train" crates/ | wc -l` 命令输出锚），多数在 `sim-owner` / `net-owner` 本批不可写范围内的夹具，直接扩字段会让全 workspace 编译失败。联动五处映射（`hash_gameplay_command` / `validate_gameplay_entities` / `apply_gameplay` / `payload.rs` 双向穷尽映射 / `packet.rs:148` `PROTOCOL_VERSION` 30→31）与 `VersionMismatch`，按 ADR 0005 §3 只追加 tag、旧版明确拒绝、无兼容垫片；仍满足「带坐标的建筑放置命令面」核心 requirement 与 `R12.7` / §0.3 T5 互补口径（只替换 `run_decision_pass` 形状表回落、不新增第二决策源）。 业务规则 `R12.7` / `R12.2` / `R4.1` / `R1.4` / `R1.5` / `S1`，核实状态 `[已核]`（逐锚见「## 参考项目对照」）/ `[取舍]`（本项目设计决定）。

- **ADR 0002 影响与跨平台确定性**：协议版本随权威态扩张递增一次（首批 30→31），kind code 43 与哈希 / 校验 / 应用 / payload 同源映射保证各端对同一命令字节有一致结果；坐标用定宽 `int32` 网格坐标、不引入浮点，不引入第二决策源，也不改稳定命令排序（`ExecuteFrame → PlayerId → Sequence → Arrival`）。

- **备选**：① 扩 `GameplayTrain` 字段（tag 9 起）承载坐标 → 否，87 处构造点跨多 crate / 夹具，全 workspace 编译失败；② 复用旧 tag 语义 → 否，破坏旧版；③ 加兼容垫片让旧版静默忽略 → 否，ADR 0005 明确拒绝；④ 把放置命令作为外部 AI 命令注入帧流 → 否，§0.3 T5。

- **架构原则**：显式失败不静默降级、DIP（只读注入校验门）、ISP。

### D2 建造占位与施工进度进权威态

借 `openwar3/src/sim/world.ts:1424 BuildingState` 的 `constructionLeft` / `buildTimeTotal` 与 `:2440-2446 buildPending` 字段形状对照，用整数帧表达施工进度；建筑未完工不得产兵。D1 改为新增 `GameplayBuild` 变体后本决策形状不变：放置命令经同一 `validate_gameplay_command` 校验门进入 `apply_gameplay` 时登记选定工人 / 选址占位与施工进度，坐标从 `cell_x` / `cell_y` 定宽整数读入，不新增第二决策源、不让表现层反写权威态。 业务规则 `R12.7` / `R12.2` / `R4.1` / `R1.4` / `R1.5` / `S1`，核实状态 `[已核]`（逐锚见「## 参考项目对照」）/ `[取舍]`（本项目设计决定）。

- **ADR 0002 影响与跨平台确定性**：新增字段 MUST 四处同步并 bump 三版本号（按实施时权威值递增一次，首批 30→31）、golden hash 重取与反向验红；不照搬其秒制计时 / `Map` 组织。

- **备选**：① 施工进度放表现层只读派生 → 否，权威态不得由表现层推导；② 用浮点秒计时或把 `cell_x` / `cell_y` 按 `f64` 冻结输入带入权威态 → 否，ADR 0002 整数帧 / `SimFixed` Q47.16；③ 完工瞬间直接生成实体不记录占位 → 否，会重现坐标堆积；④ 借扩 `Train` 字段顺带改施工状态登记点 → 否，D1 的 87 处构造点代价与权威态形状无关。

- **架构原则**：唯一状态所有者、正确性 / 确定性优先、CARP。

## 架构设计原则对照

- 正确性 / 确定性优先；唯一状态所有者；`w3-core` 零依赖与冻结输入边界；表现层只读不反写权威状态。
- SRP / OCP / DIP / CARP：按稳定语义边界接线、不用名字 / rawcode 白名单分派；只读参考不复制代码（`openwar3` MIT 用 Rust 重写等价逻辑、`W3AndroidEngine` AGPLv3 只读语义）；显式失败不静默降级。

## 参考项目对照

本 change 命中 `docs/references/UPSTREAM.md` 矩阵 **T6（主）/ T4 / T1（总纲矩阵映射②命令面与协议、③权威态）**（按总纲 `design.md`「子 change 序列的参考矩阵映射」表与 `reference-researcher` 正式参考对照报告）。按 `UPSTREAM.md:122-128`「参考优先级」，T4 玩法语义主参考取 `openwar3`（MIT，固定提交 `f66d2830`），`W3AndroidEngine`（AGPLv3）只作补充且优先级更低、只借鉴语义不复制代码；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威、数值真值仍按 ADR 0004 运行时读本机合法导出表，`openwar3` README / docs 自述与 Computer+ 原创数值（`openwar3/src/ai/plus/profile.ts:20-22`）一律 `[待核]`。**锚一律用固定提交行号**（`git show f66d2830:<path> | nl -ba` 实测），不用工作树 `9eea70c3` 行号；表内 `[已核]` 只表示固定提交锚可打开 + 上游自身机制 / 边界已读，不作本项目已验证事实或 WC3 规则 / 数值事实，不得据参考项目声称 ADR 0002 跨平台确定性达成。

| 结论 | 项目 / 路径 / 锚（固定提交） | 借鉴 | 不借鉴 / 边界 | 许可证 |
|---|---|---|---|---|
| K1 `[已核]` 放置选址与 `placeStructure` | `openwar3/src/ai/aiPlayer.ts:1372-1384`（固定提交 `f66d2830` 单点锚 `:1372 placeStructure`）、`:1110 setProduce` | 选工人 / 选址 / 一次一处的放置语义 | `:1382` 的 `c: "build"` host 权威侧命令注入明确不借鉴；本项目命令面按 ADR 0005 新增 `GameplayBuild` message 与 `GameplayCommand.oneof` tag 65 表达（`reserved 14 to 32` 保留、旧版 `VersionMismatch` 明确拒绝），不复制 TypeScript | MIT |
| K2 `[已核]` 世界侧施工状态字段形状 | `openwar3/src/sim/world.ts:1424 BuildingState`、`:1302 WorkerState`、`:2440-2446 buildPending`（`f66d2830`） | 施工剩余 / 总时长 / 建造待办 / 工人负载的字段形状对照 | 不照搬秒制计时与 `Map` 组织；本项目施工进度 MUST 用整数帧并进四处同步、不复制代码 | MIT |
| K3 `[已核]` 版本拒绝与帧编排对照 | `vera20k`（固定提交 `305ea3a75`）`src/net/`、`services/relay-protocol/`；矩阵 `UPSTREAM.md:103` | `PROTOCOL_VERSION` bump 与版本拒绝的序列号 / 校验设计对照（本批 30→31、oneof tag 65 只追加） | 本项目自有 `W3N1` 25 字节帧头与 protobuf payload 契约（`ADR 0005 §3` / `crates/w3-net/src/packet.rs:148`）为准，不照搬线格式；只有真的复制代码时 Section 7 才进入 | GPLv3 + Section 7 |
| K4 `[已核]` T4 补充参考边界 | `W3AndroidEngine`（AGPLv3，固定提交 `99a61a06`）`jassparser/`、`fdfparser/`；`UPSTREAM.md:122-128` | 仅 JASS2 / FDF / 对象数据分层的补充语义 | 优先级低于 `openwar3`；只借鉴语义、不得复制 Java 代码、不引入依赖 / 子模块 | AGPLv3 |

**参考缺口与实施期方案对齐（回归人拍板，不臆造）**：「扩 `GameplayTrain` 字段」vs「新增 `GameplayBuild` 变体」是本项目自有线格式契约问题，五个参考项目均无答案（正式报告「四、参考缺口」②，矩阵条目 `UPSTREAM.md:103` T6）；lead 2027-01-01 拍板取「新增 `GameplayBuild` 变体与 oneof tag 65」，核心 requirement 不变。可自查锚：`crates/w3-net/src/proto/w3net.proto:300-346`（`GameplayCommand.oneof` tag 4–13 / 33–64、`GameplayBuybackHero buyback_hero = 64;` 为现有最大 tag、`reserved 14 to 32`）、`:355-360`（`GameplayTrain` 3 字段 + `reserved 4 to 8`）、`crates/w3-core/src/gameplay.rs:2573`（现有最大 kind code 42）、`crates/w3-net/src/packet.rs:148`（`PROTOCOL_VERSION` 30）、`crates/w3-net/src/error.rs:18`（`VersionMismatch`），以及 `grep -rn "GameplayCommandKind::Train" crates/ | wc -l` = 87 的命令输出锚；以上均为 `[已核]` 自查结论 + `[取舍]` 本项目契约决定，不冒充参考项目事实或 WC3 规则 / 数值真值；`crates/` 锚是成文时 HEAD 基线（`git show HEAD:<path>` 可打开，值 `PROTOCOL_VERSION` 30 / 最大 tag 64 / 最大 kind code 42 均为修订前现状），实施后的权威值以 `proto` / `packet.rs` / `payload.rs` 的 31 / tag 65 / kind code 43 为准，不据基线锚声称实施已完成。

## Risks / Trade-offs

- [形状表 / 源码级判据被误当真实行为] → 验收线按可观测行为 + CPU 回归 + 形态①反向验证，不用形状表、`select_def` / `SpawnWave` 源码级判据或 `model fallback` 计数冒充。
- [权威态扩张引发 desync 或版本漂移] → 四处同步 + 三版本号按实施时权威值递增一次（首批 30→31）+ golden hash 重取 + 旧版拒绝 + 反向验红 + `tests/determinism.rs` 重跑；双平台离线比对由 VM 给结论。
- [参考项目许可证 / 事实来源边界被放宽] → 逐条登记 MIT / GPLv3 + Section 7 / AGPLv3 边界与「只读、不复制」，冲突按 `UPSTREAM.md` 参考优先级裁决并回到人拍板。

## 验证方式

- `openspec validate ai-build-placement-authority`、`python tools/scripts/check_encoding.py`、`python tools/scripts/verify_all.py --fingerprint ai-build-placement-authority` 与 `python tools/scripts/verify_all.py` 的 Python 部分（宿主机；cargo 两步待 VM）。
- Debian13 VM 侧：`cargo fmt --all -- --check`、`cargo test -p w3-core --test determinism -- --nocapture`、对应新增回归与形态①反向验证；双平台 golden hash 比对与真窗口 `8.x` 由人工 / VM 给结论。
