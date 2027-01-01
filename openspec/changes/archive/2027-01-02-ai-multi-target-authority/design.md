## 决策

### D1 三版本号 29→30 全套与旧版本显式拒绝

依总纲 D2，`MeleeConfig::new(0)` 改变 Welcome 描述符合法值域、`AiState` 由单目标扩为多目标改变权威运行态集合，二者 MUST 按 `CODEBUDDY.md §5` / ADR 0002 §6-8 走 `PROTOCOL_VERSION` / `SNAPSHOT_VERSION` / `SIM_VERSION` 29→30、旧版本显式拒绝、golden hash 连跑两次实跑重取、反向验证改坏验红。业务规则 `R12.4` / `R12.7`，核实状态 `[已核]`（`crates/w3-core/src/snapshot.rs:147-153,288`）。

- **ADR 0002 影响（跨平台确定性）**：这是本批唯一 bump 三版本号的批次；`ContentHashSchema` 口径与快照头 `defs_hash` / `content_hash` 不变，`w3-content` 的 `f64` 坐标仍不进快照 / 哈希；macOS / ARM64 / 其它 rustc 版本确定性仍属待验证项，不得声称全平台达成。
- **备选**：① 复用 `AiState.pending_tasks` 稳定键段编码第二个目标以避开 bump → 否，与 `JASS_TASK_KEY_BASE` / `AI_CAST_TASK_KEY_BASE` 挤占键序、诊断名不清且协议值域仍变；② 把第二个 AI 目标塞进冻结定义只读派生 → 否，`SetAi` 目标属权威运行态、快照恢复须逐席继续；③ 只 bump `SNAPSHOT_VERSION` → 否，三版本号须成套。
- **架构原则**：唯一状态所有者、正确性 / 确定性优先、显式失败不静默降级。

### D2 多目标四处同步、独立诊断名与 MODIFIED 收口主 spec

多目标按稳定 `PlayerId` 序进入 FNV-1a 状态哈希、`Snapshot.gameplay.ai` / `restore_snapshot()`、`AiState::first_difference()` 独立诊断名；诊断名 MUST 能区分「第一目标 / 第二目标 / 日程 / 待处理状态」首差异。主 spec 的「零或一个目标」与 v18 措辞 MUST 由本 change 的 `## MODIFIED Requirements` 就地收口、原样保留既有 2 个 Scenario 标题，避免 `ADDED` 与主 spec 冲突及归档 scenario loss。业务规则 `R12.4` / `R12.7`，核实状态 `[取舍]`（本项目诊断与收口口径，`critic` 规格门 B1）。

- **ADR 0002 影响（跨平台确定性）**：哈希段追加放既有段末尾、稳定席位序保证各端同源；30 Hz 整数帧、Q47.16、稳定 `EntityId` 序与单一主 LCG 随机流均不变；`first_difference()` 只读诊断、不反写权威状态。
- **备选**：① 用 `Option<PlayerId>` 数组但不进诊断 → 否，desync 时无法定位首差异席位；② 按遍历顺序而非稳定 `PlayerId` 序编码 → 否，各端可能分叉；③ 只写 `ADDED` 不管主 spec 旧条文 → 否，主 spec 与新契约正面冲突、`critic` 规格门 B1。
- **架构原则**：唯一状态所有者、冻结输入边界、SRP（诊断与状态分离）。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定排序、无第二套 AI 决策源 / 随机流；新增权威字段四处同步。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；表现层 / 裁判只读消费、不反写权威状态。
- 冻结输入边界：随机种族 / 难度 / 席位表属冻结开局输入，不进每帧运行态哈希；显式失败不静默降级。
- 只读参考不复制代码：`openwar3`（MIT）只借机制语义、用 Rust 重写等价逻辑；`vera20k`（GPLv3 + Section 7）只借 lockstep / relay 工程实践；`W3AndroidEngine`（AGPLv3）仅补充、优先级低于 `openwar3`。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T1**（`vera20k` 确定性 lockstep / 状态哈希 / 命令排序 / 快照）、**T4**（`openwar3` 玩法 / AI 语义主参考）、**T5**（`godot_warcraft3` 场景 HUD / 房间 UI / Melee 初始化格式）、**T6**（`vera20k` 网络传输 / UDP 可靠层 / relay 广播重传）、**T7**（`openwar3` 联机房间 / 重连 / 回放 / AI 与 HUD 交互工程实践）；本 change 侧重 T1（状态哈希 / 快照）/ T4（AI 席位语义）/ T5 / T6 / T7（回放 / relay 工程实践）。按「参考优先级」以 `openwar3`（MIT，固定提交 `f66d2830`）为主参考、`W3AndroidEngine`（AGPLv3，`99a61a06`）仅补充且优先级低于 `openwar3`；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值运行时读本机合法导出表（ADR 0004），README / docs 自述结论一律 `[待核]`，不得据其声称 ADR 0002 跨平台确定性达成。 锚均按固定提交 `vera20k 305ea3a75` / `openwar3 f66d2830` / `godot_warcraft3 18b7a70` / `W3AndroidEngine 99a61a06` 实测可打开，不引用工作树已前进 HEAD 的行号。

| 结论 | 项目 / 许可证 / 固定提交 | 路径 | 借鉴 | 不借鉴 / 边界 | 锚 |
|---|---|---|---|---|---|
| K3 `[取舍]` 协议与权威态版本口径 | 本项目 / 参考缺口 | `openspec/specs/ai-player-lockstep/spec.md`、`openspec/specs/lockstep-networking/spec.md` | 各端 `run_ai` 重算、决策不进联机 `CommandBatch`、三版本号全套由总纲 D2 拍板 | 参考项目无本项目版本口径答案；不得据其声称 ADR 0002 跨平台确定性达成 | `openspec/specs/ai-player-lockstep/spec.md:7-20`、`openspec/specs/lockstep-networking/spec.md:10-23`、`docs/references/UPSTREAM.md:98,103` |
| `[已核]` 多 AI 席位由开局身份 arm-not-start | `openwar3` / MIT / `f66d2830` | `src/game/rts.ts`、`docs/melee-ai.md` | `prepareMeleeAI` arm-not-start、`AUTHORITY-SIDE ONLY`、按 player 建 `meleeSeats`；AI 不碰 `SimWorld.random()`、自有 Park–Miller 流按 match seed + slot index 播种 | **不借** AI 独立随机流 / authority-side 命令下发；本项目决策仍是 `w3-core` 既有 `run_ai` 各端重算、只读既有主 LCG 当前值、不推进 | `openwar3/src/game/rts.ts:1215-1255,1396-1465`、`openwar3/docs/melee-ai.md:509-526` |
| `[已核]` relay 不拥有第二套命令队列 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `services/relay-protocol/src/lib.rs`、`src/net/lockstep.rs`、`docs/Networking.md` | 一条不可变 relay command stream、`MAX_PEERS` 源校验、传输层不拥有第二套命令队列 | 不照搬 `W3N1` 之外的线格式（ADR 0005）；不复制其 Rust 代码 | `vera20k/services/relay-protocol/src/lib.rs:44,135,157,190`、`vera20k/docs/Networking.md:108-111,120-125`、`vera20k/src/net/lockstep.rs:454-484` |
| `[已核]` 逐帧一致性校验与 watcher 采样 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `src/net/live_commands/sequenced.rs`、`services/relay-protocol/src/sequenced.rs`、`docs/Networking.md` | `sources_mask` / `tick_hz` / count 一致性校验、watcher STATUS 的 `(frame, checksum)` 采样 | 不作本项目 golden hash / `SNAPSHOT_VERSION` 口径答案（ADR 0002）；不复制其 Rust 代码 | `vera20k/src/net/live_commands/sequenced.rs:515-533,1587-1600`、`vera20k/services/relay-protocol/src/sequenced.rs:316-318`、`vera20k/docs/Networking.md:120-125` |
| K9 `[取舍]` 参考缺口与拍板项 | 本项目 / 参考缺口 | `docs/references/WC3-MELEE-RULES.md`、`docs/references/UPSTREAM.md` | 裁判位与 Full Observers 差异、随机种族 roll 口径、双 `SetAi` 判据、`RoomSlot` 难度进位、三版本号全套由用户本轮明确指令拍板并在总纲 D2–D5 登记 | 参考项目不能核实 C 类「待拍板范围 / 架构」，不臆造结论；固定提交与工作树 HEAD 漂移按 `UPSTREAM.md:38` 保持 `[待核]`，不按工作树行号写锚 | `docs/references/WC3-MELEE-RULES.md:61,251,253,393`、`docs/references/UPSTREAM.md:114,118-120` |

> 参考缺口如实登记：本项目三版本号 29→30 全套、golden hash 重取与 `first_difference()` 独立诊断名属参考缺口（K3 / K9）；参考项目仅给「一条不可变 relay command stream」「逐帧 `(frame, checksum)` 采样」机制锚，不作本项目版本口径答案。 `WC3-MELEE-RULES.md:393` 明确 C 类架构项参考项目不能核实，`UPSTREAM.md:114` 要求登记并回到人拍板；不臆造参考结论、不冒充用户已确认的条文，未决细节进 `decision-memo.md`「待确认项」。

## 验证方式

- VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言（改坏验红）；`openspec validate ai-multi-target-authority`。
