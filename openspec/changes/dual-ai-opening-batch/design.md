## 决策

### D1 双 `SetAi` 沿用既有接缝与稳定排序

依总纲 D3，两个 AI 席位由冻结开局批的两条 `SetAi` 指定，沿用既有 `SetAi` 目标校验 / `validate_gameplay_command` 同源校验 / `run_ai` 各端重算，只把「零或一个目标」扩为稳定席位序的两目标。业务规则 `R12.7` / `R12.4`，核实状态 `[已核]`（`openwar3/docs/melee-ai.md:365-387`「Who seats a computer: the MAP does」；`openspec/specs/ai-player-lockstep/spec.md:125-147`）。

- **ADR 0002 影响（跨平台确定性）**：两条命令按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、各端同源重算；不新增权威运行态字段 / 随机流、不改 `step()` 帧阶段；多目标权威态的哈希 / 快照 / 恢复 / `first_difference()` 四处同步由子 change 2 承接。
- **备选**：① 把 AI 决策由 relay 权威侧计算后下发 → 否，与 §0.3 T5 已拍板「各端重算 + 同步规则」相悖；② 每条 `SetAi` 用墙钟帧号 → 否，破坏 30 Hz 整数帧与回放一致性。
- **架构原则**：唯一状态所有者、冻结输入边界、显式失败不静默降级。

### D2 房间路径接线与开局身份同源

`lan_launch` / `war3_lan` 房间路径 MUST 把两条 `SetAi` 与已解析种族 / 难度 / seed 的冻结开局身份同源装配，Welcome / Ready 摘要一致；双真人形态 MUST NOT 发 `SetAi`。业务规则 `R12.2` / `R12.4`，核实状态 `[取舍]`（本项目房间接线决定）。

- **ADR 0002 影响（跨平台确定性）**：已解析形态一次派生、下游只接具体族（`openwar3/src/net/lobbySetup.ts:520-559`）；不改 `defs_hash` 段字节链之外的每帧运行态哈希，不据参考项目声称 ADR 0002 跨平台确定性达成。
- **备选**：① 房间路径各自本地拼两条 `SetAi` → 否，摘要分叉即 desync；② 把已解析种族 / 难度作为逐帧联机命令发送 → 否，联机命令帧流只承载真人命令。
- **架构原则**：冻结输入边界、唯一状态所有者、SRP。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定排序、无第二套 AI 决策源 / 随机流；新增权威字段四处同步。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；表现层 / 裁判只读消费、不反写权威状态。
- 冻结输入边界：随机种族 / 难度 / 席位表属冻结开局输入，不进每帧运行态哈希；显式失败不静默降级。
- 只读参考不复制代码：`openwar3`（MIT）只借机制语义、用 Rust 重写等价逻辑；`vera20k`（GPLv3 + Section 7）只借 lockstep / relay 工程实践；`W3AndroidEngine`（AGPLv3）仅补充、优先级低于 `openwar3`。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T1**（`vera20k` 确定性 lockstep / 状态哈希 / 命令排序 / 快照）、**T4**（`openwar3` 玩法 / AI 语义主参考）、**T5**（`godot_warcraft3` 场景 HUD / 房间 UI / Melee 初始化格式）、**T6**（`vera20k` 网络传输 / UDP 可靠层 / relay 广播重传）、**T7**（`openwar3` 联机房间 / 重连 / 回放 / AI 与 HUD 交互工程实践）；本 change 侧重 T1（帧序 / 命令排序）/ T4（开局落席语义）/ T5 / T6 / T7（联机房间工程实践）。按「参考优先级」以 `openwar3`（MIT，固定提交 `f66d2830`）为主参考、`W3AndroidEngine`（AGPLv3，`99a61a06`）仅补充且优先级低于 `openwar3`；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值运行时读本机合法导出表（ADR 0004），README / docs 自述结论一律 `[待核]`，不得据其声称 ADR 0002 跨平台确定性达成。 锚均按固定提交 `vera20k 305ea3a75` / `openwar3 f66d2830` / `godot_warcraft3 18b7a70` / `W3AndroidEngine 99a61a06` 实测可打开，不引用工作树已前进 HEAD 的行号。

| 结论 | 项目 / 许可证 / 固定提交 | 路径 | 借鉴 | 不借鉴 / 边界 | 锚 |
|---|---|---|---|---|---|
| K1 `[已核]` 三档电脑与落席 | `openwar3` / MIT / `f66d2830` | `src/ai/ids.ts`、`src/ui/playerSlots.ts`、`docs/melee-ai.md`、`src/game/rts.ts` | 席位难度码与开局落席冻结输入形状、SLOT_OPTIONS 标签出处 | 数值 `[待核]` 按 ADR 0004；不照搬 TypeScript 类结构；`INSANE_HARVEST_FACTOR=2` 属自述社区经验值、非经典数值真值 | `openwar3/src/ai/ids.ts:383-385,387-402`、`openwar3/src/ui/playerSlots.ts:56-58,63-79`、`openwar3/docs/melee-ai.md:365-386`、`openwar3/src/game/rts.ts:1396,1465,1480` |
| `[已核]` 多 AI 席位由开局身份 arm-not-start | `openwar3` / MIT / `f66d2830` | `src/game/rts.ts`、`docs/melee-ai.md` | `prepareMeleeAI` arm-not-start、`AUTHORITY-SIDE ONLY`、按 player 建 `meleeSeats`；AI 不碰 `SimWorld.random()`、自有 Park–Miller 流按 match seed + slot index 播种 | **不借** AI 独立随机流 / authority-side 命令下发；本项目决策仍是 `w3-core` 既有 `run_ai` 各端重算、只读既有主 LCG 当前值、不推进 | `openwar3/src/game/rts.ts:1215-1255,1396-1465`、`openwar3/docs/melee-ai.md:509-526` |
| K6 `[已核]` 随机种族 host 侧一次派生 | `openwar3` / MIT / `f66d2830` | `src/data/races.ts`、`src/net/lobbySetup.ts`、`src/ui/lobby.ts`、`src/net/advancedOptions.ts`、`docs/melee-ai.md` | Random 在开局身份侧一次确定性派生、与 `seed` 同源，已解析形态随 Welcome / Ready 摘要跨端核对，下游只接具体族 | **绝不借** `Math.random()` / 墙钟 / 独立随机源（ADR 0002）；不冻结进编译期默认常量、不作逐帧联机命令发送 | `openwar3/src/net/lobbySetup.ts:509-518,520-559`、`openwar3/src/data/races.ts:6,8,20,23,258-266,329-332`、`openwar3/src/ui/lobby.ts:94-96`、`openwar3/docs/melee-ai.md:520-522` |
| `[已核]` relay 不拥有第二套命令队列 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `services/relay-protocol/src/lib.rs`、`src/net/lockstep.rs`、`docs/Networking.md` | 一条不可变 relay command stream、`MAX_PEERS` 源校验、传输层不拥有第二套命令队列 | 不照搬 `W3N1` 之外的线格式（ADR 0005）；不复制其 Rust 代码 | `vera20k/services/relay-protocol/src/lib.rs:44,135,157,190`、`vera20k/docs/Networking.md:108-111,120-125`、`vera20k/src/net/lockstep.rs:454-484` |
| K9 `[取舍]` 参考缺口与拍板项 | 本项目 / 参考缺口 | `docs/references/WC3-MELEE-RULES.md`、`docs/references/UPSTREAM.md` | 裁判位与 Full Observers 差异、随机种族 roll 口径、双 `SetAi` 判据、`RoomSlot` 难度进位、三版本号全套由用户本轮明确指令拍板并在总纲 D2–D5 登记 | 参考项目不能核实 C 类「待拍板范围 / 架构」，不臆造结论；固定提交与工作树 HEAD 漂移按 `UPSTREAM.md:38` 保持 `[待核]`，不按工作树行号写锚 | `docs/references/WC3-MELEE-RULES.md:61,251,253,393`、`docs/references/UPSTREAM.md:114,118-120` |

> 参考缺口如实登记：「双 AI 是否仍固定两席、帧 0 `SetAi` 目标 1→2 判据」属 C 类参考缺口（K9）；参考项目给出「Who seats a computer: the MAP does」「一条不可变 relay command stream」机制锚（K1 / AISEAT / RELAY），本项目两席稳定序由本轮用户方向拍板承接。 `WC3-MELEE-RULES.md:393` 明确 C 类架构项参考项目不能核实，`UPSTREAM.md:114` 要求登记并回到人拍板；不臆造参考结论、不冒充用户已确认的条文，未决细节进 `decision-memo.md`「待确认项」。

## 验证方式

- VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言（改坏验红）；`openspec validate dual-ai-opening-batch`。
