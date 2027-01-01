## 决策

### D1 实跑沿用既有 EI 身份、T3 不命中

依总纲归档条件，实跑 MUST 沿用既有 EI 地图身份与既有导出读取（`crates/w3-client/src/melee/lan_launch.rs:276-290,340-348`），不改地图解析 / 导出 schema，故矩阵 T3 条件不命中、无新增参考锚；沿用 `godot_warcraft3/docs/design/game/ROADMAP.md:10,12,74-93` 的 Melee Bootstrap 动作表语义与 `UPSTREAM.md:63-84` 的本机导出数据目录形状作 `[取舍]` 对照。业务规则 `R12.7`，核实状态 `[取舍]`。

- **ADR 0002 影响（跨平台确定性）**：实跑不改 `crates/` 权威状态 / 帧序 / 命令排序 / 哈希编码 / 快照字段集合；`w3-content` 原始 `f64` 坐标仍不进快照 / 哈希；不得据实跑声称 ADR 0002 全平台确定性达成。
- **备选**：① 为实跑改地图解析 / 导出 schema 以「更贴合」EI → 否，超出本批范围且条件命中 T3 须先委派 `reference-researcher` 复核；② 把本机导出 JSON 复制进仓库当测试夹具 → 否，ADR 0001 零资产红线。
- **架构原则**：只读表现边界、冻结输入边界、显式失败不静默降级。

### D2 验收证据与人工边界

VM 验收记录 MUST 登记命令 / 退出码 / 输出要点与逐帧哈希一致的日志证据；真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS / ARM64 / 其它 rustc 一律「待人工 / 待 VM」、AI 不代签。业务规则 `R12.7` / `R12.4`，核实状态 `[已核]`（`CODEBUDDY.md §3 / §10`；`WC3-MELEE-RULES.md` §13.7）。

- **ADR 0002 影响（跨平台确定性）**：CPU / VM 判据不改权威状态 / 哈希 / 快照集合、不冒充人工验收；附录覆盖判定升级属人工拍板，未升级如实登记。
- **备选**：① 把 VM 日志写成「真窗口人工验收已通过」→ 否，`CODEBUDDY.md §10` 人工独占；② 由 AI 代签人工清单 → 否，同上。
- **架构原则**：正确性 / 确定性优先、显式失败不静默降级、只读参考不复制代码。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定排序、无第二套 AI 决策源 / 随机流；新增权威字段四处同步。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；表现层 / 裁判只读消费、不反写权威状态。
- 冻结输入边界：随机种族 / 难度 / 席位表属冻结开局输入，不进每帧运行态哈希；显式失败不静默降级。
- 只读参考不复制代码：`openwar3`（MIT）只借机制语义、用 Rust 重写等价逻辑；`vera20k`（GPLv3 + Section 7）只借 lockstep / relay 工程实践；`W3AndroidEngine`（AGPLv3）仅补充、优先级低于 `openwar3`。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T1**（`vera20k` 确定性 lockstep / 状态哈希 / 命令排序 / 快照）、**T4**（`openwar3` 玩法 / AI 语义主参考）、**T5**（`godot_warcraft3` 场景 HUD / 房间 UI / Melee 初始化格式）、**T6**（`vera20k` 网络传输 / UDP 可靠层 / relay 广播重传）、**T7**（`openwar3` 联机房间 / 重连 / 回放 / AI 与 HUD 交互工程实践）；本 change 侧重 T5（场景 / Melee 初始化格式）/ T7（联机房间工程实践）/ T1 / T4 / T6；T3 条件不命中（沿用既有 EI 地图身份 / 既有导出读取）。按「参考优先级」以 `openwar3`（MIT，固定提交 `f66d2830`）为主参考、`W3AndroidEngine`（AGPLv3，`99a61a06`）仅补充且优先级低于 `openwar3`；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值运行时读本机合法导出表（ADR 0004），README / docs 自述结论一律 `[待核]`，不得据其声称 ADR 0002 跨平台确定性达成。 锚均按固定提交 `vera20k 305ea3a75` / `openwar3 f66d2830` / `godot_warcraft3 18b7a70` / `W3AndroidEngine 99a61a06` 实测可打开，不引用工作树已前进 HEAD 的行号。

| 结论 | 项目 / 许可证 / 固定提交 | 路径 | 借鉴 | 不借鉴 / 边界 | 锚 |
|---|---|---|---|---|---|
| `[取舍]` EI 地图身份沿用既有导出读取 | `godot_warcraft3` / MIT / `18b7a70` | `docs/design/game/ROADMAP.md`、`docs/references/UPSTREAM.md` | Melee Bootstrap 原生动作表语义与批次判据、本机 Echo Isles 导出数据目录形状 | T3 只在真改地图解析 / 导出 schema 时条件命中；导出 JSON / PNG 一律不入库（ADR 0001）；不据其声称验收通过 | `godot_warcraft3/docs/design/game/ROADMAP.md:10,12,74-93`、`docs/references/UPSTREAM.md:63-84`、`crates/w3-client/src/melee/lan_launch.rs:276-290,340-348` |
| K4 `[取舍]` 房间 UI 与随机种族 | `godot_warcraft3` / MIT / `18b7a70`；`openwar3` / MIT / `f66d2830` | `docs/design/game/ROADMAP.md`、`crates/w3-client/src/menu/{state,session,ui}.rs` | 房间槽位 / 观察者选项的组织形状、Melee Bootstrap 原生动作表语义与批次判据 | 参考项目**已有**「一次派生、已解析跨线」机制锚（见 K6 / K8），只有本项目 `seed` + 席位的具体派生算法属参考缺口；`W3AndroidEngine`（AGPLv3，`99a61a06`）只作 FDF / JASS UI 格式补充、本轮不取实质结论 | `godot_warcraft3/docs/design/game/ROADMAP.md:10,12,74-93`、`docs/references/UPSTREAM.md:63-84,99-100` |
| K2 `[已核]` 联机 host 权威 / 观战 / snapshot | `openwar3` / MIT / `f66d2830` | `docs/multiplayer.md`、`docs/melee-ai.md`、`src/game/rts.ts`、`src/net/lobbySetup.ts`、`server/rooms.mjs` | 房间权威席位、观战只读接收者、同一校验门无旁路 | **不借** host-authoritative 单端模拟 + 20 Hz delta snapshot（与 ADR 0002 各端重算 / ADR 0005 §4「只传玩家输入命令」相悖）；20 Hz / 24 人等为 `[待核]` 自述、不作规格数值 | `openwar3/docs/multiplayer.md:15-21,50-51,109-114,164-165,183-185`、`openwar3/docs/melee-ai.md:509-526`、`openwar3/src/game/rts.ts:1215-1232,1890-1911,2067-2100` |
| K9 `[取舍]` 参考缺口与拍板项 | 本项目 / 参考缺口 | `docs/references/WC3-MELEE-RULES.md`、`docs/references/UPSTREAM.md` | 裁判位与 Full Observers 差异、随机种族 roll 口径、双 `SetAi` 判据、`RoomSlot` 难度进位、三版本号全套由用户本轮明确指令拍板并在总纲 D2–D5 登记 | 参考项目不能核实 C 类「待拍板范围 / 架构」，不臆造结论；固定提交与工作树 HEAD 漂移按 `UPSTREAM.md:38` 保持 `[待核]`，不按工作树行号写锚 | `docs/references/WC3-MELEE-RULES.md:61,251,253,393`、`docs/references/UPSTREAM.md:114,118-120` |
| `[已核]` 逐帧一致性校验与 watcher 采样 | `vera20k` / GPLv3 + Section 7 / `305ea3a75` | `src/net/live_commands/sequenced.rs`、`services/relay-protocol/src/sequenced.rs`、`docs/Networking.md` | `sources_mask` / `tick_hz` / count 一致性校验、watcher STATUS 的 `(frame, checksum)` 采样 | 不作本项目 golden hash / `SNAPSHOT_VERSION` 口径答案（ADR 0002）；不复制其 Rust 代码 | `vera20k/src/net/live_commands/sequenced.rs:515-533,1587-1600`、`vera20k/services/relay-protocol/src/sequenced.rs:316-318`、`vera20k/docs/Networking.md:120-125` |

> 参考缺口如实登记：参考项目无「EI 两席 + 双令人发狂 AI + 房主只观战」的 `R-x.y` 条文、属 C 类参考缺口（K9）；本 change 只沿用既有地图身份，若真改地图解析 / 导出 schema 则条件命中 T3、MUST 先委派 `reference-researcher` 复核 `godot_warcraft3` 锚，不凭记忆给行号。 `WC3-MELEE-RULES.md:393` 明确 C 类架构项参考项目不能核实，`UPSTREAM.md:114` 要求登记并回到人拍板；不臆造参考结论、不冒充用户已确认的条文，未决细节进 `decision-memo.md`「待确认项」。

## 验证方式

- VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言（改坏验红）；`openspec validate referee-lan-ei-verification`。
