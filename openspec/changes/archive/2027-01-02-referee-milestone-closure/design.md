## 决策

### D1 汇总验收与不冒充完成

依总纲 D5 / `CODEBUDDY.md §8`，收口 MUST 逐项核对十个子 change 归档状态、主 specs 合并、总纲 tasks 全勾、双 AI CPU 回归 / `determinism` / `verify_all.py` 全绿与三类文档同步结论，MUST NOT 以本 change 自身一条回归冒充十个子 change 已实施 / 已归档 / 规则已完整实现 / 人工验收通过。业务规则 `R12.7` / `R12.4`，核实状态 `[取舍]`（本项目流程决定）。

- **ADR 0002 影响（跨平台确定性）**：收口只读既有门禁与 delta 合并结果，不改权威状态 / 帧序 / 命令排序 / 哈希编码 / 快照字段集合、不新增权威运行态字段、不再 bump 三版本号；跨平台确定性待验证项如实保留。
- **备选**：① 只写一条回归就 Complete → 否，用户此前已明确纠正过该定位；② 提前归档伞 change → 否，与「直到做完为止」不符；③ AI 代签人工验收 → 否，`CODEBUDDY.md §10` 人工独占。
- **架构原则**：单一职责（收口只编排与合并）、显式失败不静默降级、正确性 / 确定性优先。

### D2 三类文档同步收口与人工边界

收口 MUST 由对应 owner 完成三类文档同步并给出逐批结论：`WC3-MELEE-RULES.md` §15 / 附录覆盖对照按 §14 第 5 条只追加实现状态；`docs/porting/**` 按上游 token 就地刷新（九段结构、front matter、编号不重排）；`docs/analysis/**` 按 `F:` owner 映射回写七段结构篇目，`docs/INDEX.md` 逐文件登记与「改名 / 重定向表」同步。业务规则 `R12.7`，核实状态 `[已核]`（`CODEBUDDY.md §9`；`docs/analysis/00-索引.md`）。

- **ADR 0002 影响（跨平台确定性）**：文档同步属推导层 / 需求源结论，不进 FNV-1a 状态哈希 / 快照、不含资产；附录覆盖判定升级属人工拍板、未升级如实登记，CPU 回归不冒充已人工验收。
- **备选**：① 把参考对照结论写进权威层覆盖 ADR / 主 specs → 否，`docs/porting/**` 是 L3 推导层、非权威；② 重排既有编号 / 改写历史归档件 → 否，就地更新、编号不重排。
- **架构原则**：只读参考不复制代码、冻结输入边界、SRP。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定排序、无第二套 AI 决策源 / 随机流；新增权威字段四处同步。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；表现层 / 裁判只读消费、不反写权威状态。
- 冻结输入边界：随机种族 / 难度 / 席位表属冻结开局输入，不进每帧运行态哈希；显式失败不静默降级。
- 只读参考不复制代码：`openwar3`（MIT）只借机制语义、用 Rust 重写等价逻辑；`vera20k`（GPLv3 + Section 7）只借 lockstep / relay 工程实践；`W3AndroidEngine`（AGPLv3）仅补充、优先级低于 `openwar3`。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T1**（`vera20k` 确定性 lockstep / 状态哈希 / 命令排序 / 快照）、**T4**（`openwar3` 玩法 / AI 语义主参考）、**T5**（`godot_warcraft3` 场景 HUD / 房间 UI / Melee 初始化格式）、**T6**（`vera20k` 网络传输 / UDP 可靠层 / relay 广播重传）、**T7**（`openwar3` 联机房间 / 重连 / 回放 / AI 与 HUD 交互工程实践）；本 change 侧重 T1 / T4 / T5 / T6 / T7（汇总复用逐批参考对照结论）。按「参考优先级」以 `openwar3`（MIT，固定提交 `f66d2830`）为主参考、`W3AndroidEngine`（AGPLv3，`99a61a06`）仅补充且优先级低于 `openwar3`；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值运行时读本机合法导出表（ADR 0004），README / docs 自述结论一律 `[待核]`，不得据其声称 ADR 0002 跨平台确定性达成。 锚均按固定提交 `vera20k 305ea3a75` / `openwar3 f66d2830` / `godot_warcraft3 18b7a70` / `W3AndroidEngine 99a61a06` 实测可打开，不引用工作树已前进 HEAD 的行号。

| 结论 | 项目 / 许可证 / 固定提交 | 路径 | 借鉴 | 不借鉴 / 边界 | 锚 |
|---|---|---|---|---|---|
| K9 `[取舍]` 参考缺口与拍板项 | 本项目 / 参考缺口 | `docs/references/WC3-MELEE-RULES.md`、`docs/references/UPSTREAM.md` | 裁判位与 Full Observers 差异、随机种族 roll 口径、双 `SetAi` 判据、`RoomSlot` 难度进位、三版本号全套由用户本轮明确指令拍板并在总纲 D2–D5 登记 | 参考项目不能核实 C 类「待拍板范围 / 架构」，不臆造结论；固定提交与工作树 HEAD 漂移按 `UPSTREAM.md:38` 保持 `[待核]`，不按工作树行号写锚 | `docs/references/WC3-MELEE-RULES.md:61,251,253,393`、`docs/references/UPSTREAM.md:114,118-120` |
| K3 `[取舍]` 协议与权威态版本口径 | 本项目 / 参考缺口 | `openspec/specs/ai-player-lockstep/spec.md`、`openspec/specs/lockstep-networking/spec.md` | 各端 `run_ai` 重算、决策不进联机 `CommandBatch`、三版本号全套由总纲 D2 拍板 | 参考项目无本项目版本口径答案；不得据其声称 ADR 0002 跨平台确定性达成 | `openspec/specs/ai-player-lockstep/spec.md:7-20`、`openspec/specs/lockstep-networking/spec.md:10-23`、`docs/references/UPSTREAM.md:98,103` |
| K6 `[已核]` 随机种族 host 侧一次派生 | `openwar3` / MIT / `f66d2830` | `src/data/races.ts`、`src/net/lobbySetup.ts`、`src/ui/lobby.ts`、`src/net/advancedOptions.ts`、`docs/melee-ai.md` | Random 在开局身份侧一次确定性派生、与 `seed` 同源，已解析形态随 Welcome / Ready 摘要跨端核对，下游只接具体族 | **绝不借** `Math.random()` / 墙钟 / 独立随机源（ADR 0002）；不冻结进编译期默认常量、不作逐帧联机命令发送 | `openwar3/src/net/lobbySetup.ts:509-518,520-559`、`openwar3/src/data/races.ts:6,8,20,23,258-266,329-332`、`openwar3/src/ui/lobby.ts:94-96`、`openwar3/docs/melee-ai.md:520-522` |
| K8 `[已核]` 会话元数据只承载已解析值 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `src/net/lan_messages/setup.rs`、`src/net/lan_messages/cooperative.rs`、`crates/w3-net/src/proto/w3net.proto` | 席位角色 / 难度 / `seed: u32` / 地图容量作为开局身份跨端一致；线格式不发明默认值 | 不采用 RA2 三档 AI 名称 / 数值、不复制 `LanGameOptions` 定长文本编码；改 `MeleeDescriptor` 须按 ADR 0005 §3 只追加字段并 bump `PROTOCOL_VERSION` | `vera20k/src/net/lan_messages/setup.rs:154-199,171-199`、`vera20k/src/net/lan_messages/cooperative.rs:97-142`、`crates/w3-net/src/proto/w3net.proto:253-259` |
| K7 `[已核]` 人人观战 + 两个以上 AI 对战 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `docs/Networking.md`、`services/relay-protocol/src/sequenced/watch.rs`、`src/net/command_exchange.rs` | 裁判 / 观战者为不占权威席、不发命令、不产生 checksum 的只读接收者；host 可只观战、两个以上 AI 对战，AI 玩家不占网络身份 | 不借 host 权威单机模拟 + 20 Hz delta snapshot；不照搬 v3 envelope / HMAC ticket / 30 人 `MAX_PEERS`；Section 7 仅在真复制代码时进入（ADR 0001） | `vera20k/docs/Networking.md:113-118,336-359,465-505`、`vera20k/services/relay-protocol/src/sequenced/watch.rs:1-6,20-24`、`vera20k/src/net/command_exchange.rs:1-3` |
| K2 `[已核]` 联机 host 权威 / 观战 / snapshot | `openwar3` / MIT / `f66d2830` | `docs/multiplayer.md`、`docs/melee-ai.md`、`src/game/rts.ts`、`src/net/lobbySetup.ts`、`server/rooms.mjs` | 房间权威席位、观战只读接收者、同一校验门无旁路 | **不借** host-authoritative 单端模拟 + 20 Hz delta snapshot（与 ADR 0002 各端重算 / ADR 0005 §4「只传玩家输入命令」相悖）；20 Hz / 24 人等为 `[待核]` 自述、不作规格数值 | `openwar3/docs/multiplayer.md:15-21,50-51,109-114,164-165,183-185`、`openwar3/docs/melee-ai.md:509-526`、`openwar3/src/game/rts.ts:1215-1232,1890-1911,2067-2100` |

> 参考缺口如实登记：收口无新增参考锚，复用逐批已核锚与 K1–K9；参考项目不能核实 C 类「待拍板范围 / 架构」（K9），固定提交与工作树 HEAD 漂移按 `UPSTREAM.md:38` 保持 `[待核]`，不按工作树行号写锚、只登记许可证与固定提交漂移。 `WC3-MELEE-RULES.md:393` 明确 C 类架构项参考项目不能核实，`UPSTREAM.md:114` 要求登记并回到人拍板；不臆造参考结论、不冒充用户已确认的条文，未决细节进 `decision-memo.md`「待确认项」。

## 验证方式

- VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言（改坏验红）；`openspec validate referee-milestone-closure`。
