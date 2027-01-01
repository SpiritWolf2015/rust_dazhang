## 决策

### D1 三档难度复用既有 `AiDifficulty` 与 `0xA1`+码段口径

依总纲 D4，`RoomSlot` 增三档难度并与 `w3_core::AiDifficulty` 同口径，菜单路径折进 `LaunchConfig.ai_difficulty`，沿用 `ai-difficulty-injection` 的 `FrozenDefinitions::with_ai_difficulty` 非空才追加 `0xA1`+码段进 `defs_hash` / `content_hash` 的先例。业务规则 `R12.7` / `R9.3`，核实状态 `[已核]`（`openwar3/src/ui/playerSlots.ts:63-79`、`openwar3/src/ai/ids.ts:374-385`；`crates/w3-core/src/gameplay.rs:470-495,645-675,971-980`）。

- **ADR 0002 影响（跨平台确定性）**：非空才追加独立编码段、空段与既有构造逐字节不变，未注入态 golden hash 不受影响；不新增权威运行态字段、不新增随机流、不改 30 Hz 帧阶段；跨平台确定性待验证项不因本 change 声称达成。
- **备选**：① 房间难度做成字符串枚举另立一套 → 否，复用既有 `AiDifficulty` 避免第二套语义；② 把难度写进 `AiState` 权威运行态 → 否，须 29→30 全套 + golden hash 重取，且难度本就是开局冻结输入；③ 改 `MeleeConfig` 协议字段 → 否，ADR 0005 canonical 与三版本号代价，本批不需要。
- **架构原则**：冻结输入边界、只读派生不反写权威状态、SRP、CARP（复用既有 builder 先例）。

### D2 会话扩码与旧码显式失败

`put_slot` / `read_slot` 的会话描述符按只追加方式扩码承载难度，旧码 / 非法码 MUST 显式失败、不静默降级为零档；两 AI 共用全对局难度档，按席位独立难度留后续扩展、不静默放宽。业务规则 `R12.2` / `R12.4`，核实状态 `[取舍]`（本项目会话编码决定）。

- **ADR 0002 影响（跨平台确定性）**：会话描述符是冻结开局身份，不进每帧 `compute_state_hash()`；`vera20k` 的「线格式不发明默认值」机制只作设计对照、不照搬定长文本编码。
- **备选**：① 旧码静默映射为普通档 → 否，与「显式失败不静默降级」相悖；② 每席独立难度档一次做完 → 否，超出本批验收范围且改动面更大。
- **架构原则**：显式失败不静默降级、冻结输入边界、ISP。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定排序、无第二套 AI 决策源 / 随机流；新增权威字段四处同步。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；表现层 / 裁判只读消费、不反写权威状态。
- 冻结输入边界：随机种族 / 难度 / 席位表属冻结开局输入，不进每帧运行态哈希；显式失败不静默降级。
- 只读参考不复制代码：`openwar3`（MIT）只借机制语义、用 Rust 重写等价逻辑；`vera20k`（GPLv3 + Section 7）只借 lockstep / relay 工程实践；`W3AndroidEngine`（AGPLv3）仅补充、优先级低于 `openwar3`。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T1**（`vera20k` 确定性 lockstep / 状态哈希 / 命令排序 / 快照）、**T4**（`openwar3` 玩法 / AI 语义主参考）、**T5**（`godot_warcraft3` 场景 HUD / 房间 UI / Melee 初始化格式）、**T6**（`vera20k` 网络传输 / UDP 可靠层 / relay 广播重传）、**T7**（`openwar3` 联机房间 / 重连 / 回放 / AI 与 HUD 交互工程实践）；本 change 侧重 T4（AI 难度语义主参考）/ T5（房间 UI 格式）/ T7（AI 与 HUD 交互工程实践）。按「参考优先级」以 `openwar3`（MIT，固定提交 `f66d2830`）为主参考、`W3AndroidEngine`（AGPLv3，`99a61a06`）仅补充且优先级低于 `openwar3`；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值运行时读本机合法导出表（ADR 0004），README / docs 自述结论一律 `[待核]`，不得据其声称 ADR 0002 跨平台确定性达成。 锚均按固定提交 `vera20k 305ea3a75` / `openwar3 f66d2830` / `godot_warcraft3 18b7a70` / `W3AndroidEngine 99a61a06` 实测可打开，不引用工作树已前进 HEAD 的行号。

| 结论 | 项目 / 许可证 / 固定提交 | 路径 | 借鉴 | 不借鉴 / 边界 | 锚 |
|---|---|---|---|---|---|
| K5 `[已核]` 三档难度是席位字段 + 开局冻结输入 | `openwar3` / MIT / `f66d2830` | `src/ui/playerSlots.ts`、`src/ai/ids.ts`、`docs/melee-ai.md`、`src/ui/lobby.ts`、`src/net/lobbySetup.ts` | 难度随席位在开局身份中一次确定、下游只读分派；`aiDifficulty` 字段随 `StartMatch` 发 | 不借 Computer+（原创增强 AI）；`INSANE_HARVEST_FACTOR=2` `[待核]`、不作经典数值真值 | `openwar3/src/ui/playerSlots.ts:35-46,63-79`、`openwar3/src/ai/ids.ts:374-402`、`openwar3/docs/melee-ai.md:221-265`、`openwar3/src/ui/lobby.ts:58-67`、`openwar3/src/net/lobbySetup.ts:545-548` |
| K1 `[已核]` 三档电脑与落席 | `openwar3` / MIT / `f66d2830` | `src/ai/ids.ts`、`src/ui/playerSlots.ts`、`docs/melee-ai.md`、`src/game/rts.ts` | 席位难度码与开局落席冻结输入形状、SLOT_OPTIONS 标签出处 | 数值 `[待核]` 按 ADR 0004；不照搬 TypeScript 类结构；`INSANE_HARVEST_FACTOR=2` 属自述社区经验值、非经典数值真值 | `openwar3/src/ai/ids.ts:383-385,387-402`、`openwar3/src/ui/playerSlots.ts:56-58,63-79`、`openwar3/docs/melee-ai.md:365-386`、`openwar3/src/game/rts.ts:1396,1465,1480` |
| K8 `[已核]` 会话元数据只承载已解析值 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `src/net/lan_messages/setup.rs`、`src/net/lan_messages/cooperative.rs`、`crates/w3-net/src/proto/w3net.proto` | 席位角色 / 难度 / `seed: u32` / 地图容量作为开局身份跨端一致；线格式不发明默认值 | 不采用 RA2 三档 AI 名称 / 数值、不复制 `LanGameOptions` 定长文本编码；改 `MeleeDescriptor` 须按 ADR 0005 §3 只追加字段并 bump `PROTOCOL_VERSION` | `vera20k/src/net/lan_messages/setup.rs:154-199,171-199`、`vera20k/src/net/lan_messages/cooperative.rs:97-142`、`crates/w3-net/src/proto/w3net.proto:253-259` |
| K4 `[取舍]` 房间 UI 与随机种族 | `godot_warcraft3` / MIT / `18b7a70`；`openwar3` / MIT / `f66d2830` | `docs/design/game/ROADMAP.md`、`crates/w3-client/src/menu/{state,session,ui}.rs` | 房间槽位 / 观察者选项的组织形状、Melee Bootstrap 原生动作表语义与批次判据 | 参考项目**已有**「一次派生、已解析跨线」机制锚（见 K6 / K8），只有本项目 `seed` + 席位的具体派生算法属参考缺口；`W3AndroidEngine`（AGPLv3，`99a61a06`）只作 FDF / JASS UI 格式补充、本轮不取实质结论 | `godot_warcraft3/docs/design/game/ROADMAP.md:10,12,74-93`、`docs/references/UPSTREAM.md:63-84,99-100` |
| K9 `[取舍]` 参考缺口与拍板项 | 本项目 / 参考缺口 | `docs/references/WC3-MELEE-RULES.md`、`docs/references/UPSTREAM.md` | 裁判位与 Full Observers 差异、随机种族 roll 口径、双 `SetAi` 判据、`RoomSlot` 难度进位、三版本号全套由用户本轮明确指令拍板并在总纲 D2–D5 登记 | 参考项目不能核实 C 类「待拍板范围 / 架构」，不臆造结论；固定提交与工作树 HEAD 漂移按 `UPSTREAM.md:38` 保持 `[待核]`，不按工作树行号写锚 | `docs/references/WC3-MELEE-RULES.md:61,251,253,393`、`docs/references/UPSTREAM.md:114,118-120` |

> 参考缺口如实登记：「房间难度是否进 `RoomSlot` 与 `menu/session.rs` 槽位编码、`W3_AI_DIFFICULTY` 是否仅 CLI 夹具」属 C 类架构拍板项、参考项目不能核实（K9）；参考项目给出「难度随席位在开局身份中一次确定」机制锚（K5 / K8），具体编码形状由本轮用户方向拍板承接。 `WC3-MELEE-RULES.md:393` 明确 C 类架构项参考项目不能核实，`UPSTREAM.md:114` 要求登记并回到人拍板；不臆造参考结论、不冒充用户已确认的条文，未决细节进 `decision-memo.md`「待确认项」。

## 验证方式

- VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言（改坏验红）；`openspec validate computer-slot-difficulty`。
