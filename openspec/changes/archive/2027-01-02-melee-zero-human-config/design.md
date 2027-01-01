## 决策

### D1 零真人数席位表与同源校验口径

依总纲 D2 / §2.1，`MeleeConfig::new(0)` 产 `[Ai, Ai]`，`ai_targets()` 返回按 `PlayerId` 升序的稳定多目标；`digest_input` / `parse_welcome_melee` / `ReadyClaim::new` / `validate` 共用同一值域门，避免摘要与欢迎描述符分叉。业务规则 `R12.7` / `R12.2` / `R1.1`，核实状态 `[取舍]`（本项目协议决定；参考项目给出「一次派生、已解析形态跨线」机制，`openwar3/src/net/lobbySetup.ts:509-559`、`vera20k/src/net/lan_messages/setup.rs:154-199`）。

- **ADR 0002 影响（跨平台确定性）**：席位表是冻结开局输入，不进每帧 `compute_state_hash()`；不改 `SNAPSHOT_VERSION`（当前 29）快照 / 恢复 / `first_difference()` 集合、不新增权威运行态字段、不新增随机流，30 Hz 整数帧与 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序不变；跨平台确定性待验证项不因本 change 声称达成。
- **备选**：① 只放宽 `human_players` 校验但不提供 `ai_targets()` → 否，两 AI 目标无处稳定取得、易按遍历顺序分叉；② 四路径各写一份值域判断 → 否，摘要与 Welcome 分叉即 desync；③ 在本 change 顺手 bump `PROTOCOL_VERSION` → 否，三版本号 29→30 全套统一归子 change 2，避免半个版本态。
- **架构原则**：唯一状态所有者、显式失败不静默降级、冻结输入边界、SRP（值域门单一入口）。

### D2 决策源唯一与裁判只读边界

两 AI 席位由冻结开局批的 `SetAi` 指定、决策由 `w3-core` 既有 `run_ai` 各端重算；零真人房间不含真人输入，裁判客户端只经既有帧流只读消费、MUST NOT 占权威席 / 绑定本席 / 提交输入。业务规则 `R12.7` / §0.3 T5 / `R10.5`，核实状态 `[已核]`（`openspec/specs/ai-player-lockstep/spec.md:7-20`）。

- **ADR 0002 影响（跨平台确定性）**：AI 决策不进联机 `CommandBatch` / 回放字节；迷雾 / 视野仍为按玩家视角分槽的权威状态（`R10.5`），`bypassFog` 只作基于权威分槽的只读知识门、不反写、不另立网格。
- **备选**：① relay 权威侧算 AI 后下发 → 否，与 §0.3 T5「各端重算 + 同步规则」相悖；② 给裁判端留一个空输入 `Human` 席 → 否，改动席位表且与「房主不参战」不符。
- **架构原则**：唯一决策源、只读表现边界、DIP（决策器只读注入）。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定排序、无第二套 AI 决策源 / 随机流；新增权威字段四处同步。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；表现层 / 裁判只读消费、不反写权威状态。
- 冻结输入边界：随机种族 / 难度 / 席位表属冻结开局输入，不进每帧运行态哈希；显式失败不静默降级。
- 只读参考不复制代码：`openwar3`（MIT）只借机制语义、用 Rust 重写等价逻辑；`vera20k`（GPLv3 + Section 7）只借 lockstep / relay 工程实践；`W3AndroidEngine`（AGPLv3）仅补充、优先级低于 `openwar3`。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T1**（`vera20k` 确定性 lockstep / 状态哈希 / 命令排序 / 快照）、**T4**（`openwar3` 玩法 / AI 语义主参考）、**T5**（`godot_warcraft3` 场景 HUD / 房间 UI / Melee 初始化格式）、**T6**（`vera20k` 网络传输 / UDP 可靠层 / relay 广播重传）、**T7**（`openwar3` 联机房间 / 重连 / 回放 / AI 与 HUD 交互工程实践）；本 change 侧重 T1 / T6 / T7（协议值域与 relay 会话）与 T4（AI 席位语义）。按「参考优先级」以 `openwar3`（MIT，固定提交 `f66d2830`）为主参考、`W3AndroidEngine`（AGPLv3，`99a61a06`）仅补充且优先级低于 `openwar3`；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值运行时读本机合法导出表（ADR 0004），README / docs 自述结论一律 `[待核]`，不得据其声称 ADR 0002 跨平台确定性达成。 锚均按固定提交 `vera20k 305ea3a75` / `openwar3 f66d2830` / `godot_warcraft3 18b7a70` / `W3AndroidEngine 99a61a06` 实测可打开，不引用工作树已前进 HEAD 的行号。

| 结论 | 项目 / 许可证 / 固定提交 | 路径 | 借鉴 | 不借鉴 / 边界 | 锚 |
|---|---|---|---|---|---|
| K8 `[已核]` 会话元数据只承载已解析值 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `src/net/lan_messages/setup.rs`、`src/net/lan_messages/cooperative.rs`、`crates/w3-net/src/proto/w3net.proto` | 席位角色 / 难度 / `seed: u32` / 地图容量作为开局身份跨端一致；线格式不发明默认值 | 不采用 RA2 三档 AI 名称 / 数值、不复制 `LanGameOptions` 定长文本编码；改 `MeleeDescriptor` 须按 ADR 0005 §3 只追加字段并 bump `PROTOCOL_VERSION` | `vera20k/src/net/lan_messages/setup.rs:154-199,171-199`、`vera20k/src/net/lan_messages/cooperative.rs:97-142`、`crates/w3-net/src/proto/w3net.proto:253-259` |
| K7 `[已核]` 人人观战 + 两个以上 AI 对战 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `docs/Networking.md`、`services/relay-protocol/src/sequenced/watch.rs`、`src/net/command_exchange.rs` | 裁判 / 观战者为不占权威席、不发命令、不产生 checksum 的只读接收者；host 可只观战、两个以上 AI 对战，AI 玩家不占网络身份 | 不借 host 权威单机模拟 + 20 Hz delta snapshot；不照搬 v3 envelope / HMAC ticket / 30 人 `MAX_PEERS`；Section 7 仅在真复制代码时进入（ADR 0001） | `vera20k/docs/Networking.md:113-118,336-359,465-505`、`vera20k/services/relay-protocol/src/sequenced/watch.rs:1-6,20-24`、`vera20k/src/net/command_exchange.rs:1-3` |
| `[已核]` relay 不拥有第二套命令队列 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `services/relay-protocol/src/lib.rs`、`src/net/lockstep.rs`、`docs/Networking.md` | 一条不可变 relay command stream、`MAX_PEERS` 源校验、传输层不拥有第二套命令队列 | 不照搬 `W3N1` 之外的线格式（ADR 0005）；不复制其 Rust 代码 | `vera20k/services/relay-protocol/src/lib.rs:44,135,157,190`、`vera20k/docs/Networking.md:108-111,120-125`、`vera20k/src/net/lockstep.rs:454-484` |
| K3 `[取舍]` 协议与权威态版本口径 | 本项目 / 参考缺口 | `openspec/specs/ai-player-lockstep/spec.md`、`openspec/specs/lockstep-networking/spec.md` | 各端 `run_ai` 重算、决策不进联机 `CommandBatch`、三版本号全套由总纲 D2 拍板 | 参考项目无本项目版本口径答案；不得据其声称 ADR 0002 跨平台确定性达成 | `openspec/specs/ai-player-lockstep/spec.md:7-20`、`openspec/specs/lockstep-networking/spec.md:10-23`、`docs/references/UPSTREAM.md:98,103` |
| K9 `[取舍]` 参考缺口与拍板项 | 本项目 / 参考缺口 | `docs/references/WC3-MELEE-RULES.md`、`docs/references/UPSTREAM.md` | 裁判位与 Full Observers 差异、随机种族 roll 口径、双 `SetAi` 判据、`RoomSlot` 难度进位、三版本号全套由用户本轮明确指令拍板并在总纲 D2–D5 登记 | 参考项目不能核实 C 类「待拍板范围 / 架构」，不臆造结论；固定提交与工作树 HEAD 漂移按 `UPSTREAM.md:38` 保持 `[待核]`，不按工作树行号写锚 | `docs/references/WC3-MELEE-RULES.md:61,251,253,393`、`docs/references/UPSTREAM.md:114,118-120` |

> 参考缺口如实登记：本 change 的「`human_count=0` 是否进 `MeleeConfig` 值域、四路径同源校验形状」无 `R-x.y` 条文；参考项目给出「已解析形态跨线 / AI 玩家不占网络身份」机制锚（K7 / K8），值域门形状属本项目拍板；按总纲 D1–D5 与本轮用户方向承接。 `WC3-MELEE-RULES.md:393` 明确 C 类架构项参考项目不能核实，`UPSTREAM.md:114` 要求登记并回到人拍板；不臆造参考结论、不冒充用户已确认的条文，未决细节进 `decision-memo.md`「待确认项」。

## 验证方式

- VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言（改坏验红）；`openspec validate melee-zero-human-config`。
