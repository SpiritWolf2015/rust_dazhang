## 决策

### D1 裁判位接线与 `can_start` 按参战席位判据

依总纲 D3，房主选 `ObserverMode::Referees` 时 `can_start()` MUST 按非观战参战席位（两个 AI）判据放宽，观战席位不进参战 slots / 不带种族 / 队伍 / 起点。业务规则 `R12.7` / `R12.5`，核实状态 `[已核]`（`openwar3/src/net/lobbySetup.ts:90-102,180-187,313-332,449-459`、`openwar3/src/ui/lobby.ts:104-115`；`openwar3/docs/multiplayer.md:15-21,50-52`）。

- **ADR 0002 影响（跨平台确定性）**：判据只读消费开局身份、不进每帧 `compute_state_hash()`；不新增权威运行态字段 / 随机流，30 Hz 整数帧与稳定排序不变；跨平台确定性待验证项不因本 change 声称达成。
- **备选**：① 裁判客户端也占一个 `Human` 席并空输入 → 否，与「房主不参战」不符且改变 `MeleeConfig` 席位表；② 把 `ObserverMode::Referees` 仅当 4 字节选项码而不接只读消费 → 否，用户明确要「裁判位」形态。
- **架构原则**：只读表现边界、唯一状态所有者、显式失败不静默降级。

### D2 迷雾权威分槽与 `bypassFog` 只读知识门

迷雾 / 视野网格为 `w3-core` 按玩家视角分槽的权威状态（`R10.5` / §0.3 T3），`bypassFog` MUST 只作基于权威分槽的只读知识门、不反写、不另立网格；裁判观战同样只经既有帧流只读消费。业务规则 `R10.5` / `R12.4`，核实状态 `[已核]`（`CODEBUDDY.md §1`、`openspec/specs/authoritative-fog-of-war/spec.md`）。

- **ADR 0002 影响（跨平台确定性）**：权威迷雾分槽仍在 FNV-1a 状态哈希 / 快照 / `first_difference()` / 恢复四处同步内，本 change 不改其集合；观战只读不产生 checksum、不反写权威状态。
- **备选**：① 为观战端另立一套表现层迷雾网格 → 否，与 `R10.5` 权威分槽口径相悖；② 把 `bypassFog` 做成可写开关 → 否，表现层不得反写模拟状态（ADR 0002 §5）。
- **架构原则**：只读表现边界、唯一状态所有者、DIP。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定排序、无第二套 AI 决策源 / 随机流；新增权威字段四处同步。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；表现层 / 裁判只读消费、不反写权威状态。
- 冻结输入边界：随机种族 / 难度 / 席位表属冻结开局输入，不进每帧运行态哈希；显式失败不静默降级。
- 只读参考不复制代码：`openwar3`（MIT）只借机制语义、用 Rust 重写等价逻辑；`vera20k`（GPLv3 + Section 7）只借 lockstep / relay 工程实践；`W3AndroidEngine`（AGPLv3）仅补充、优先级低于 `openwar3`。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T1**（`vera20k` 确定性 lockstep / 状态哈希 / 命令排序 / 快照）、**T4**（`openwar3` 玩法 / AI 语义主参考）、**T5**（`godot_warcraft3` 场景 HUD / 房间 UI / Melee 初始化格式）、**T6**（`vera20k` 网络传输 / UDP 可靠层 / relay 广播重传）、**T7**（`openwar3` 联机房间 / 重连 / 回放 / AI 与 HUD 交互工程实践）；本 change 侧重 T4（观战 / AI 席位语义）/ T5（房间 UI 格式）/ T7（观战 HUD 与重连工程实践）/ T1（只读状态边界）/ T6（观战只读接收者）。按「参考优先级」以 `openwar3`（MIT，固定提交 `f66d2830`）为主参考、`W3AndroidEngine`（AGPLv3，`99a61a06`）仅补充且优先级低于 `openwar3`；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值运行时读本机合法导出表（ADR 0004），README / docs 自述结论一律 `[待核]`，不得据其声称 ADR 0002 跨平台确定性达成。 锚均按固定提交 `vera20k 305ea3a75` / `openwar3 f66d2830` / `godot_warcraft3 18b7a70` / `W3AndroidEngine 99a61a06` 实测可打开，不引用工作树已前进 HEAD 的行号。

| 结论 | 项目 / 许可证 / 固定提交 | 路径 | 借鉴 | 不借鉴 / 边界 | 锚 |
|---|---|---|---|---|---|
| `[已核]` ObserverSlot 不进参战 slots | `openwar3` / MIT / `f66d2830` | `src/net/lobbySetup.ts`、`src/ui/lobby.ts`、`server/rooms.mjs`、`docs/multiplayer.md` | `ObserverSlot` 无 race / team / color / start、不进 `StartMatch.slots`；`OBSERVER_PLAYER=16`；观战通道为只读接收者 | 不借 authority-side 单端 AI 决策 + `RtsController.execute` 命令下发（与 §0.3 T5 相悖）；不借 20 Hz delta snapshot | `openwar3/src/net/lobbySetup.ts:90-102,180-187,313-332,449-459,553-556`、`openwar3/src/ui/lobby.ts:104-115`、`openwar3/server/rooms.mjs:28,71-74,334-342` |
| K7 `[已核]` 人人观战 + 两个以上 AI 对战 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `docs/Networking.md`、`services/relay-protocol/src/sequenced/watch.rs`、`src/net/command_exchange.rs` | 裁判 / 观战者为不占权威席、不发命令、不产生 checksum 的只读接收者；host 可只观战、两个以上 AI 对战，AI 玩家不占网络身份 | 不借 host 权威单机模拟 + 20 Hz delta snapshot；不照搬 v3 envelope / HMAC ticket / 30 人 `MAX_PEERS`；Section 7 仅在真复制代码时进入（ADR 0001） | `vera20k/docs/Networking.md:113-118,336-359,465-505`、`vera20k/services/relay-protocol/src/sequenced/watch.rs:1-6,20-24`、`vera20k/src/net/command_exchange.rs:1-3` |
| K2 `[已核]` 联机 host 权威 / 观战 / snapshot | `openwar3` / MIT / `f66d2830` | `docs/multiplayer.md`、`docs/melee-ai.md`、`src/game/rts.ts`、`src/net/lobbySetup.ts`、`server/rooms.mjs` | 房间权威席位、观战只读接收者、同一校验门无旁路 | **不借** host-authoritative 单端模拟 + 20 Hz delta snapshot（与 ADR 0002 各端重算 / ADR 0005 §4「只传玩家输入命令」相悖）；20 Hz / 24 人等为 `[待核]` 自述、不作规格数值 | `openwar3/docs/multiplayer.md:15-21,50-51,109-114,164-165,183-185`、`openwar3/docs/melee-ai.md:509-526`、`openwar3/src/game/rts.ts:1215-1232,1890-1911,2067-2100` |
| `[已核]` host may watch / AI 对战不以观战者判胜负 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `docs/Networking.md`、`services/relay-protocol/src/sequenced/watch.rs`、`services/relay-protocol/src/envelope.rs` | 「The host may watch too」「Everyone may watch while two or more AI play」「no spectator defeat decides it」；watch 只读采样 | 仅作设计对照、不照搬 v3 envelope / HMAC 线格式；不复制其 Rust 代码 | `vera20k/docs/Networking.md:343-350,352-359`、`vera20k/services/relay-protocol/src/sequenced/watch.rs:1-6`、`vera20k/services/relay-protocol/src/envelope.rs:6-16,27-45` |
| K9 `[取舍]` 参考缺口与拍板项 | 本项目 / 参考缺口 | `docs/references/WC3-MELEE-RULES.md`、`docs/references/UPSTREAM.md` | 裁判位与 Full Observers 差异、随机种族 roll 口径、双 `SetAi` 判据、`RoomSlot` 难度进位、三版本号全套由用户本轮明确指令拍板并在总纲 D2–D5 登记 | 参考项目不能核实 C 类「待拍板范围 / 架构」，不臆造结论；固定提交与工作树 HEAD 漂移按 `UPSTREAM.md:38` 保持 `[待核]`，不按工作树行号写锚 | `docs/references/WC3-MELEE-RULES.md:61,251,253,393`、`docs/references/UPSTREAM.md:114,118-120` |

> 参考缺口如实登记：「裁判位 Referees vs Full Observers 差异」「裁判是否占 relay 令牌 / 计入 `human_count` / 独立只读通道」无 `R-x.y` 条文、属参考缺口（K9）；参考项目给出 `ObserverSlot` 无参战属性、host may watch、观战者不产生 checksum 的机制锚（OBS / K7 / WATCH），具体协议形态由本轮用户方向拍板并留子 change 6 承接。 `WC3-MELEE-RULES.md:393` 明确 C 类架构项参考项目不能核实，`UPSTREAM.md:114` 要求登记并回到人拍板；不臆造参考结论、不冒充用户已确认的条文，未决细节进 `decision-memo.md`「待确认项」。

## 验证方式

- VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言（改坏验红）；`openspec validate referee-observation`。
