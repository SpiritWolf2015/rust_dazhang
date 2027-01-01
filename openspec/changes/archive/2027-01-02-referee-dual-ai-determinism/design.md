## 决策

### D1 逐帧一致性与形态①反向验证

依总纲 D3 / `CODEBUDDY.md §5`，回归 MUST 覆盖逐帧哈希 / 快照 / `first_difference()` / golden hash 与中途恢复，并用形态①反例元断言或 A-B 改坏验红证明缺陷态失败、修复态通过，经过同一生产接缝、不另建测试模拟代替验红。业务规则 `R12.4` / `R12.7`，核实状态 `[已核]`（`vera20k/src/net/live_commands/sequenced.rs:515-533,1587-1600`；`openwar3/docs/melee-ai.md:514-526`）。

- **ADR 0002 影响（跨平台确定性）**：回归只读既有权威状态接缝，30 Hz 整数帧、Q47.16、稳定 `EntityId` / 命令排序、FNV-1a 状态哈希与单一主 LCG 随机流均不变；不得据参考项目的 `(frame, checksum)` 采样声称 ADR 0002 跨平台确定性已达成（macOS / ARM64 / 其它 rustc 仍待验证）。
- **备选**：① 只跑「全绿」不构造缺陷态 → 否，`CODEBUDDY.md §5` 明确仅全绿不构成验证；② 另建测试模拟代替生产接缝验红 → 否，须经过同一生产路径；③ 借 `openwar3` authority-side 单端模拟简化回归 → 否，与 §0.3 T5 相悖。
- **架构原则**：正确性 / 确定性优先、唯一状态所有者、显式失败不静默降级。

### D2 随机种族四族回归与只读知识门

回归 MUST 覆盖不同冻结 seed / 席位号派生出的四族形态：`defs_hash` / `content_hash` 两端同源、注入值只改内容身份、未注入态中性回落逐字节不变；`bypassFog` 只作基于权威迷雾分槽的只读知识门、不反写、不另立网格。业务规则 `R10.5` / `R9.3`，核实状态 `[取舍]`（本项目确定性决定）。

- **ADR 0002 影响（跨平台确定性）**：派生属冻结开局输入、不进每帧 `compute_state_hash()`；迷雾 / 视野权威分槽仍在 FNV-1a 状态哈希 / 快照 / `first_difference()` / 恢复四处同步内，回归不改其集合。
- **备选**：① 用各端本地 RNG 生成四族夹具 → 否，两端不同源即内容身份不一致；② 为观战端另立迷雾网格做可见性断言 → 否，与 `R10.5` 相悖。
- **架构原则**：冻结输入边界、只读派生不反写权威状态、DIP。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定排序、无第二套 AI 决策源 / 随机流；新增权威字段四处同步。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；表现层 / 裁判只读消费、不反写权威状态。
- 冻结输入边界：随机种族 / 难度 / 席位表属冻结开局输入，不进每帧运行态哈希；显式失败不静默降级。
- 只读参考不复制代码：`openwar3`（MIT）只借机制语义、用 Rust 重写等价逻辑；`vera20k`（GPLv3 + Section 7）只借 lockstep / relay 工程实践；`W3AndroidEngine`（AGPLv3）仅补充、优先级低于 `openwar3`。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T1**（`vera20k` 确定性 lockstep / 状态哈希 / 命令排序 / 快照）、**T4**（`openwar3` 玩法 / AI 语义主参考）、**T5**（`godot_warcraft3` 场景 HUD / 房间 UI / Melee 初始化格式）、**T6**（`vera20k` 网络传输 / UDP 可靠层 / relay 广播重传）、**T7**（`openwar3` 联机房间 / 重连 / 回放 / AI 与 HUD 交互工程实践）；本 change 侧重 T1（状态哈希 / 命令排序 / 快照）/ T4（AI 席位语义）/ T5 / T6 / T7（回放工程实践）。按「参考优先级」以 `openwar3`（MIT，固定提交 `f66d2830`）为主参考、`W3AndroidEngine`（AGPLv3，`99a61a06`）仅补充且优先级低于 `openwar3`；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值运行时读本机合法导出表（ADR 0004），README / docs 自述结论一律 `[待核]`，不得据其声称 ADR 0002 跨平台确定性达成。 锚均按固定提交 `vera20k 305ea3a75` / `openwar3 f66d2830` / `godot_warcraft3 18b7a70` / `W3AndroidEngine 99a61a06` 实测可打开，不引用工作树已前进 HEAD 的行号。

| 结论 | 项目 / 许可证 / 固定提交 | 路径 | 借鉴 | 不借鉴 / 边界 | 锚 |
|---|---|---|---|---|---|
| `[已核]` 逐帧一致性校验与 watcher 采样 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `src/net/live_commands/sequenced.rs`、`services/relay-protocol/src/sequenced.rs`、`docs/Networking.md` | `sources_mask` / `tick_hz` / count 一致性校验、watcher STATUS 的 `(frame, checksum)` 采样 | 不作本项目 golden hash / `SNAPSHOT_VERSION` 口径答案（ADR 0002）；不复制其 Rust 代码 | `vera20k/src/net/live_commands/sequenced.rs:515-533,1587-1600`、`vera20k/services/relay-protocol/src/sequenced.rs:316-318`、`vera20k/docs/Networking.md:120-125` |
| `[已核]` 多 AI 席位由开局身份 arm-not-start | `openwar3` / MIT / `f66d2830` | `src/game/rts.ts`、`docs/melee-ai.md` | `prepareMeleeAI` arm-not-start、`AUTHORITY-SIDE ONLY`、按 player 建 `meleeSeats`；AI 不碰 `SimWorld.random()`、自有 Park–Miller 流按 match seed + slot index 播种 | **不借** AI 独立随机流 / authority-side 命令下发；本项目决策仍是 `w3-core` 既有 `run_ai` 各端重算、只读既有主 LCG 当前值、不推进 | `openwar3/src/game/rts.ts:1215-1255,1396-1465`、`openwar3/docs/melee-ai.md:509-526` |
| K3 `[取舍]` 协议与权威态版本口径 | 本项目 / 参考缺口 | `openspec/specs/ai-player-lockstep/spec.md`、`openspec/specs/lockstep-networking/spec.md` | 各端 `run_ai` 重算、决策不进联机 `CommandBatch`、三版本号全套由总纲 D2 拍板 | 参考项目无本项目版本口径答案；不得据其声称 ADR 0002 跨平台确定性达成 | `openspec/specs/ai-player-lockstep/spec.md:7-20`、`openspec/specs/lockstep-networking/spec.md:10-23`、`docs/references/UPSTREAM.md:98,103` |
| K6 `[已核]` 随机种族 host 侧一次派生 | `openwar3` / MIT / `f66d2830` | `src/data/races.ts`、`src/net/lobbySetup.ts`、`src/ui/lobby.ts`、`src/net/advancedOptions.ts`、`docs/melee-ai.md` | Random 在开局身份侧一次确定性派生、与 `seed` 同源，已解析形态随 Welcome / Ready 摘要跨端核对，下游只接具体族 | **绝不借** `Math.random()` / 墙钟 / 独立随机源（ADR 0002）；不冻结进编译期默认常量、不作逐帧联机命令发送 | `openwar3/src/net/lobbySetup.ts:509-518,520-559`、`openwar3/src/data/races.ts:6,8,20,23,258-266,329-332`、`openwar3/src/ui/lobby.ts:94-96`、`openwar3/docs/melee-ai.md:520-522` |
| K9 `[取舍]` 参考缺口与拍板项 | 本项目 / 参考缺口 | `docs/references/WC3-MELEE-RULES.md`、`docs/references/UPSTREAM.md` | 裁判位与 Full Observers 差异、随机种族 roll 口径、双 `SetAi` 判据、`RoomSlot` 难度进位、三版本号全套由用户本轮明确指令拍板并在总纲 D2–D5 登记 | 参考项目不能核实 C 类「待拍板范围 / 架构」，不臆造结论；固定提交与工作树 HEAD 漂移按 `UPSTREAM.md:38` 保持 `[待核]`，不按工作树行号写锚 | `docs/references/WC3-MELEE-RULES.md:61,251,253,393`、`docs/references/UPSTREAM.md:114,118-120` |

> 参考缺口如实登记：本项目 golden hash / `SNAPSHOT_VERSION` 口径与形态①反向验证无参考项目答案（K3 / K9）；参考项目只给 `sources_mask` / `tick_hz` 一致性校验与 watcher `(frame, checksum)` 采样机制锚（CHECKSUM），不作本项目规格数值或已验证事实。 `WC3-MELEE-RULES.md:393` 明确 C 类架构项参考项目不能核实，`UPSTREAM.md:114` 要求登记并回到人拍板；不臆造参考结论、不冒充用户已确认的条文，未决细节进 `decision-memo.md`「待确认项」。

## 验证方式

- VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言（改坏验红）；`openspec validate referee-dual-ai-determinism`。
