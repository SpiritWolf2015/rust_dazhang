## 决策

### D1 冻结 seed + 席位纯整数确定性派生、各端同源

依总纲 D4，实际种族 MUST 由冻结 seed + 席位号经纯整数确定性派生、各端同源、进 `defs_hash` / `content_hash` 内容身份；已解析形态只在开局身份侧一次派生、下游只接具体族。业务规则 `R12.4` / `R9.3`，核实状态 `[取舍]`（本项目派生算法属参考缺口；机制锚为 `openwar3/src/net/lobbySetup.ts:509-559`、`vera20k/src/net/lan_messages/setup.rs:171-199`）。

- **ADR 0002 影响（跨平台确定性）**：派生结果属冻结开局输入，不进每帧运行态哈希、不新增权威运行态字段或随机流；`w3-content` 原始 `f64` 坐标仍不进快照 / 哈希；30 Hz 整数帧、稳定命令排序与单一主 LCG 随机流不变，跨平台确定性待验证项不因本 change 声称达成。
- **备选**：① 随机种族由各端本地 RNG 决定 → 否，两端不同源即内容身份不一致；② 由 relay 权威侧掷后下发 → 否，与 §0.3 T5 各端重算相悖且新增单端状态源；③ 直接冻结进编译期默认常量 → 否，ADR 0004 数值真值运行时读本机合法导出表。
- **架构原则**：冻结输入边界、只读派生不反写权威状态、唯一状态所有者、SRP。

### D2 `race_code=5` 只追加扩码与旧码显式失败

`Race::Random` 会话码 5 按只追加方式扩码、旧 1–4 码逐字节不变、非法码显式失败；Welcome / Ready 摘要 MUST 核对已解析种族，避免「word random」跨端分叉。业务规则 `R12.2`，核实状态 `[取舍]`（本项目会话编码决定）。

- **ADR 0002 影响（跨平台确定性）**：会话描述符是冻结开局身份，不进每帧 `compute_state_hash()`；`vera20k` 的「线格式不发明默认值」只作设计对照、不复制定长文本编码（ADR 0005 §3）。
- **备选**：① 复用某个旧码兼表 Random → 否，破坏既有四族码逐字节不变；② 把 Random 值作为逐帧联机命令发送 → 否，联机命令帧流只承载真人命令。
- **架构原则**：显式失败不静默降级、冻结输入边界、ISP。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定排序、无第二套 AI 决策源 / 随机流；新增权威字段四处同步。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；表现层 / 裁判只读消费、不反写权威状态。
- 冻结输入边界：随机种族 / 难度 / 席位表属冻结开局输入，不进每帧运行态哈希；显式失败不静默降级。
- 只读参考不复制代码：`openwar3`（MIT）只借机制语义、用 Rust 重写等价逻辑；`vera20k`（GPLv3 + Section 7）只借 lockstep / relay 工程实践；`W3AndroidEngine`（AGPLv3）仅补充、优先级低于 `openwar3`。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T1**（`vera20k` 确定性 lockstep / 状态哈希 / 命令排序 / 快照）、**T4**（`openwar3` 玩法 / AI 语义主参考）、**T5**（`godot_warcraft3` 场景 HUD / 房间 UI / Melee 初始化格式）、**T6**（`vera20k` 网络传输 / UDP 可靠层 / relay 广播重传）、**T7**（`openwar3` 联机房间 / 重连 / 回放 / AI 与 HUD 交互工程实践）；本 change 侧重 T1（内容身份 / 状态哈希口径）/ T4（随机种族主参考）/ T5 / T6 / T7（联机房间工程实践）。按「参考优先级」以 `openwar3`（MIT，固定提交 `f66d2830`）为主参考、`W3AndroidEngine`（AGPLv3，`99a61a06`）仅补充且优先级低于 `openwar3`；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值运行时读本机合法导出表（ADR 0004），README / docs 自述结论一律 `[待核]`，不得据其声称 ADR 0002 跨平台确定性达成。 锚均按固定提交 `vera20k 305ea3a75` / `openwar3 f66d2830` / `godot_warcraft3 18b7a70` / `W3AndroidEngine 99a61a06` 实测可打开，不引用工作树已前进 HEAD 的行号。

| 结论 | 项目 / 许可证 / 固定提交 | 路径 | 借鉴 | 不借鉴 / 边界 | 锚 |
|---|---|---|---|---|---|
| K6 `[已核]` 随机种族 host 侧一次派生 | `openwar3` / MIT / `f66d2830` | `src/data/races.ts`、`src/net/lobbySetup.ts`、`src/ui/lobby.ts`、`src/net/advancedOptions.ts`、`docs/melee-ai.md` | Random 在开局身份侧一次确定性派生、与 `seed` 同源，已解析形态随 Welcome / Ready 摘要跨端核对，下游只接具体族 | **绝不借** `Math.random()` / 墙钟 / 独立随机源（ADR 0002）；不冻结进编译期默认常量、不作逐帧联机命令发送 | `openwar3/src/net/lobbySetup.ts:509-518,520-559`、`openwar3/src/data/races.ts:6,8,20,23,258-266,329-332`、`openwar3/src/ui/lobby.ts:94-96`、`openwar3/docs/melee-ai.md:520-522` |
| K8 `[已核]` 会话元数据只承载已解析值 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `src/net/lan_messages/setup.rs`、`src/net/lan_messages/cooperative.rs`、`crates/w3-net/src/proto/w3net.proto` | 席位角色 / 难度 / `seed: u32` / 地图容量作为开局身份跨端一致；线格式不发明默认值 | 不采用 RA2 三档 AI 名称 / 数值、不复制 `LanGameOptions` 定长文本编码；改 `MeleeDescriptor` 须按 ADR 0005 §3 只追加字段并 bump `PROTOCOL_VERSION` | `vera20k/src/net/lan_messages/setup.rs:154-199,171-199`、`vera20k/src/net/lan_messages/cooperative.rs:97-142`、`crates/w3-net/src/proto/w3net.proto:253-259` |
| K4 `[取舍]` 房间 UI 与随机种族 | `godot_warcraft3` / MIT / `18b7a70`；`openwar3` / MIT / `f66d2830` | `docs/design/game/ROADMAP.md`、`crates/w3-client/src/menu/{state,session,ui}.rs` | 房间槽位 / 观察者选项的组织形状、Melee Bootstrap 原生动作表语义与批次判据 | 参考项目**已有**「一次派生、已解析跨线」机制锚（见 K6 / K8），只有本项目 `seed` + 席位的具体派生算法属参考缺口；`W3AndroidEngine`（AGPLv3，`99a61a06`）只作 FDF / JASS UI 格式补充、本轮不取实质结论 | `godot_warcraft3/docs/design/game/ROADMAP.md:10,12,74-93`、`docs/references/UPSTREAM.md:63-84,99-100` |
| K9 `[取舍]` 参考缺口与拍板项 | 本项目 / 参考缺口 | `docs/references/WC3-MELEE-RULES.md`、`docs/references/UPSTREAM.md` | 裁判位与 Full Observers 差异、随机种族 roll 口径、双 `SetAi` 判据、`RoomSlot` 难度进位、三版本号全套由用户本轮明确指令拍板并在总纲 D2–D5 登记 | 参考项目不能核实 C 类「待拍板范围 / 架构」，不臆造结论；固定提交与工作树 HEAD 漂移按 `UPSTREAM.md:38` 保持 `[待核]`，不按工作树行号写锚 | `docs/references/WC3-MELEE-RULES.md:61,251,253,393`、`docs/references/UPSTREAM.md:114,118-120` |
| `[已核]` 逐帧一致性校验与 watcher 采样 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `src/net/live_commands/sequenced.rs`、`services/relay-protocol/src/sequenced.rs`、`docs/Networking.md` | `sources_mask` / `tick_hz` / count 一致性校验、watcher STATUS 的 `(frame, checksum)` 采样 | 不作本项目 golden hash / `SNAPSHOT_VERSION` 口径答案（ADR 0002）；不复制其 Rust 代码 | `vera20k/src/net/live_commands/sequenced.rs:515-533,1587-1600`、`vera20k/services/relay-protocol/src/sequenced.rs:316-318`、`vera20k/docs/Networking.md:120-125` |

> 参考缺口如实登记：参考项目**已有**「一次派生、已解析跨线」机制锚（K6 / K8），只有本项目 `MeleeOpening.seed` + 席位的具体派生算法属参考缺口；不得把「参考项目无答案」写成结论，也不得把 `Math.random()` / 墙钟 / 独立随机源当可借鉴实现。 `WC3-MELEE-RULES.md:393` 明确 C 类架构项参考项目不能核实，`UPSTREAM.md:114` 要求登记并回到人拍板；不臆造参考结论、不冒充用户已确认的条文，未决细节进 `decision-memo.md`「待确认项」。

## 验证方式

- VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言（改坏验红）；`openspec validate random-race-derivation`。
