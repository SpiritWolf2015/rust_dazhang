## 决策

### D1 零真人大厅与单一不可变命令流

依总纲 D3 / §2.6，`Lobby::with_capacity(0)` 放开零真人但其它非法值仍显式失败；relay MUST 仍是一条不可变 command stream，观战者不产生 checksum、不新增第二套命令队列。业务规则 `R12.7` / `R12.1`，核实状态 `[已核]`（`vera20k/docs/Networking.md:343-350,352-359`、`vera20k/services/relay-protocol/src/lib.rs:44,135,157,190`）。

- **ADR 0002 影响（跨平台确定性）**：零真人数 / 观战令牌不进每帧 `compute_state_hash()`、不新增权威运行态字段 / 随机流；`W3N1` 线格式与 30 Hz 整数帧不变；不照搬 `vera20k` v3 envelope / HMAC ticket / `MAX_PEERS=30` 线格式（ADR 0005）。
- **备选**：① 保留 `human_players=0` 拒绝、只让裁判端伪装成一个 `Human` → 否，与「房主不参战」不符且改席位表；② 为观战者另开一条权威命令通道 → 否，新增第二套命令队列即破坏单一状态源。
- **架构原则**：唯一状态所有者、显式失败不静默降级、只读表现边界。

### D2 观战令牌 / 启动期限与帧 0 封存一次

观战令牌与启动期限只承载只读接收者登记、超时显式失败；冻结开局 MUST 只封存一次完整帧 0，帧 0 之后联机 `CommandBatch` 只承载真人命令。业务规则 `R12.1` / `R12.2` / `R12.4`，核实状态 `[取舍]`（本项目会话生命周期决定；`openwar3/server/rooms.mjs:80-82,243-248,391-392` 给重连令牌形状作对照）。

- **ADR 0002 影响（跨平台确定性）**：帧 0 封存是冻结开局身份，不进每帧运行态哈希 / 快照；不按墙钟补帧、不改 `step()` 帧阶段，回放字节与既有基线逐字节一致。
- **备选**：① 按墙钟给观战令牌续期并影响帧推进 → 否，与 30 Hz 整数帧 / ADR 0002 相悖；② 允许帧 0 二次封存 → 否，破坏「只封存一次完整帧 0」既有判据。
- **架构原则**：冻结输入边界、显式失败不静默降级、唯一状态所有者。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定排序、无第二套 AI 决策源 / 随机流；新增权威字段四处同步。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；表现层 / 裁判只读消费、不反写权威状态。
- 冻结输入边界：随机种族 / 难度 / 席位表属冻结开局输入，不进每帧运行态哈希；显式失败不静默降级。
- 只读参考不复制代码：`openwar3`（MIT）只借机制语义、用 Rust 重写等价逻辑；`vera20k`（GPLv3 + Section 7）只借 lockstep / relay 工程实践；`W3AndroidEngine`（AGPLv3）仅补充、优先级低于 `openwar3`。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T1**（`vera20k` 确定性 lockstep / 状态哈希 / 命令排序 / 快照）、**T4**（`openwar3` 玩法 / AI 语义主参考）、**T5**（`godot_warcraft3` 场景 HUD / 房间 UI / Melee 初始化格式）、**T6**（`vera20k` 网络传输 / UDP 可靠层 / relay 广播重传）、**T7**（`openwar3` 联机房间 / 重连 / 回放 / AI 与 HUD 交互工程实践）；本 change 侧重 T6（`vera20k` 网络传输 / relay 广播重传主参考）/ T1 / T5 / T7（重连 / 回放工程实践）。按「参考优先级」以 `openwar3`（MIT，固定提交 `f66d2830`）为主参考、`W3AndroidEngine`（AGPLv3，`99a61a06`）仅补充且优先级低于 `openwar3`；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值运行时读本机合法导出表（ADR 0004），README / docs 自述结论一律 `[待核]`，不得据其声称 ADR 0002 跨平台确定性达成。 锚均按固定提交 `vera20k 305ea3a75` / `openwar3 f66d2830` / `godot_warcraft3 18b7a70` / `W3AndroidEngine 99a61a06` 实测可打开，不引用工作树已前进 HEAD 的行号。

| 结论 | 项目 / 许可证 / 固定提交 | 路径 | 借鉴 | 不借鉴 / 边界 | 锚 |
|---|---|---|---|---|---|
| K7 `[已核]` 人人观战 + 两个以上 AI 对战 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `docs/Networking.md`、`services/relay-protocol/src/sequenced/watch.rs`、`src/net/command_exchange.rs` | 裁判 / 观战者为不占权威席、不发命令、不产生 checksum 的只读接收者；host 可只观战、两个以上 AI 对战，AI 玩家不占网络身份 | 不借 host 权威单机模拟 + 20 Hz delta snapshot；不照搬 v3 envelope / HMAC ticket / 30 人 `MAX_PEERS`；Section 7 仅在真复制代码时进入（ADR 0001） | `vera20k/docs/Networking.md:113-118,336-359,465-505`、`vera20k/services/relay-protocol/src/sequenced/watch.rs:1-6,20-24`、`vera20k/src/net/command_exchange.rs:1-3` |
| `[已核]` host may watch / AI 对战不以观战者判胜负 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `docs/Networking.md`、`services/relay-protocol/src/sequenced/watch.rs`、`services/relay-protocol/src/envelope.rs` | 「The host may watch too」「Everyone may watch while two or more AI play」「no spectator defeat decides it」；watch 只读采样 | 仅作设计对照、不照搬 v3 envelope / HMAC 线格式；不复制其 Rust 代码 | `vera20k/docs/Networking.md:343-350,352-359`、`vera20k/services/relay-protocol/src/sequenced/watch.rs:1-6`、`vera20k/services/relay-protocol/src/envelope.rs:6-16,27-45` |
| `[已核]` relay 不拥有第二套命令队列 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `services/relay-protocol/src/lib.rs`、`src/net/lockstep.rs`、`docs/Networking.md` | 一条不可变 relay command stream、`MAX_PEERS` 源校验、传输层不拥有第二套命令队列 | 不照搬 `W3N1` 之外的线格式（ADR 0005）；不复制其 Rust 代码 | `vera20k/services/relay-protocol/src/lib.rs:44,135,157,190`、`vera20k/docs/Networking.md:108-111,120-125`、`vera20k/src/net/lockstep.rs:454-484` |
| `[已核]` 重连令牌与 peer-rejoin | `openwar3` / MIT / `f66d2830` | `server/rooms.mjs`、`docs/multiplayer.md` | 房间重连令牌 / `peer-rejoin` 与只读重连登记的工程形状 | 不借 WebRTC 信令 / 云端 relay 部署形态；不引入依赖 | `openwar3/server/rooms.mjs:80-82,243-248,391-392`、`openwar3/docs/multiplayer.md:109-114` |
| K9 `[取舍]` 参考缺口与拍板项 | 本项目 / 参考缺口 | `docs/references/WC3-MELEE-RULES.md`、`docs/references/UPSTREAM.md` | 裁判位与 Full Observers 差异、随机种族 roll 口径、双 `SetAi` 判据、`RoomSlot` 难度进位、三版本号全套由用户本轮明确指令拍板并在总纲 D2–D5 登记 | 参考项目不能核实 C 类「待拍板范围 / 架构」，不臆造结论；固定提交与工作树 HEAD 漂移按 `UPSTREAM.md:38` 保持 `[待核]`，不按工作树行号写锚 | `docs/references/WC3-MELEE-RULES.md:61,251,253,393`、`docs/references/UPSTREAM.md:114,118-120` |

> 参考缺口如实登记：「裁判是否占 relay 令牌 / 计入 `human_count` / 独立只读通道」属 C 类参考缺口（K9）；参考项目给出「The host may watch too」「Everyone … may watch while two or more AI play」「no spectator's defeat decides it」机制锚（K7 / WATCH），本项目观战令牌 / 启动期限的具体协议形态由本轮用户方向拍板承接。 `WC3-MELEE-RULES.md:393` 明确 C 类架构项参考项目不能核实，`UPSTREAM.md:114` 要求登记并回到人拍板；不臆造参考结论、不冒充用户已确认的条文，未决细节进 `decision-memo.md`「待确认项」。

## 验证方式

- VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言（改坏验红）；`openspec validate relay-zero-human-lobby`。
