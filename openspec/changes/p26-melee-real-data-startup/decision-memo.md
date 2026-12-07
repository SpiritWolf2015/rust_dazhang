# 决策纪要 — `p26-melee-real-data-startup`

> 取料纪律：基于仓库 artifacts 与 2026-12-06 本会话 `AskUserQuestion` 明确选择回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含游戏资产、不含本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6` / §8）。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | P25 归档裁决 P6「保持规格锁定、另立 change」：本 change 由该裁决授权发起；P25 的 3.4 真数据验收未通过、规格层阻塞 1 项仍在。不得解锁 P25 四件套、不放宽预算 / 不分片、不以 CPU 合成替代真数据验收。 | `openspec/changes/archive/2026-12-06-p25-lan-seat-ownership/decision-memo.md:25`（P6）、`:54-56`（人工验收与已知限制 / 3.4 实跑记录）、`:64`（代码门结论仍保留规格层阻塞 1 项）；同目录 `tasks.md:24`（3.4 仍 `- [ ]`） |
| C2 | 帧 0 批 109 命令 / `payload=3914 > MAX_OPENING_PAYLOAD=1175`；规格为单包、超限明确失败、不追加分片协议。`MAX_UDP_PACKET_BYTES=1200`、`W3N1` 25 B 帧头、`DEFAULT_STARTUP_DEADLINE_TICKS=90` 与 `check_single_packet_budget` 是既有硬约束。 | `openspec/changes/archive/2026-12-06-p25-lan-seat-ownership/design.md:34,82`；`crates/w3-net/src/melee.rs:30-36,143-151`；`decision-memo.md:55`（3.4 实跑记录） |
| C3 | 启动期限 90 tick × 33 ms ≈ 3 s 短于真 Echo Isles 资产装配 ≈ 15 s；窗口在资产装配之后才 Hello，Relay 已按独立启动期限终止。`w3-relay` 入口未暴露期限 CLI 参数；装配在 `send_melee_hello` 之前。 | `crates/w3-relay/src/melee.rs:132-156`（`with_deadline`）、`:505-509`（`startup deadline reached`）；`crates/w3-relay/src/main.rs`（`parse_cli` 只解析 `<bind-address> <player-count> --melee`）；`crates/w3-client/examples/lan_melee.rs:75-129`；`decision-memo.md:55` |
| C4 | P25 帧 0 装配把真实摆放 `Spawn` 全量写入权威批；静态世界 / 冻结定义 / `SEED` / `content_hash` 已作为两端同源冻结输入交给 `NetSessionDriver::with_definitions`，是「静态预放本机派生」可行性的既有锚。 | `crates/w3-client/src/melee/lan_setup.rs:72-130`（`from_melee`）；`crates/w3-app/src/inject.rs:1304`（`inject_map_with_definitions`）；`crates/w3-client/examples/lan_melee.rs:219-225`（`NetSessionDriver::with_definitions`） |
| C5 | 版本基线 18/18/18/2；新增权威创建路径 MUST 同步进状态哈希 / 快照 / 恢复 / `first_difference()`，不得静默误解旧文件。 | `crates/w3-core/src/snapshot.rs:149-150`（`SNAPSHOT_VERSION=18` / `SIM_VERSION=18`）；`crates/w3-net/src/packet.rs:91`（`PROTOCOL_VERSION=18`）；`crates/w3-app/src/replay.rs:44`（`REPLAY_VERSION=2`）；`docs/decisions/0002-determinism.md` §6-8；`CODEBUDDY.md §5` |
| C6 | 帧 0 仍由席 1 上行、Relay 唯一封存并先写 `CommandLog` 再广播；Ready 摘要绑 defs / content / seed / 模式 / 席表 / 规范帧 0 批。 | `crates/w3-relay/src/melee.rs:475-495`；`crates/w3-net/src/melee.rs:155-260`；`openspec/changes/archive/2026-12-06-p25-lan-seat-ownership/design.md:30-34`（D3） |
| C7 | AI 目标合法性 `is_playable_ai_target` 要求「Spawn 确立的存活归属实体」；静态预放改派生后该判据 MUST 继续成立，各端 `run_ai` 重算口径不变。 | `crates/w3-core/src/sim_match_world.rs:144-180`；`docs/references/WC3-MELEE-RULES.md` R1.1 / R12.7；`openspec/specs/ai-player-lockstep/spec.md:8-20,120-137` |
| C8 | 资产 / 法律与规则基线：真实导出 / 录像 / 截图不入库；玩法 change 收尾按 §14 第 5 条同步规则文档；参考项目只读不复制代码（矩阵 T1–T7）。 | `docs/decisions/0001-license.md`；`docs/references/WC3-MELEE-RULES.md` §14 第 5 条、R1.1 / R1.4 / R12.1 / R12.2 / R12.4 / R12.5 / R12.6 / R12.7 / R13.6、S1 / S2 / S3；`docs/references/UPSTREAM.md:104-122` |

## 拍板决策（含被否备选与理由）

- **P1 授权发起独立 p26 提案**。锚 2026-12-06 本会话 `AskUserQuestion` 用户「新建P25说的另立change」+ C1。该授权只到提案，不授权实现 / 改主规格 / 代做规格门拍板（类比 `openspec/changes/archive/2026-12-06-p25-lan-seat-ownership/decision-memo.md:20` 的 P1）。被否：在 P25 内解锁四件套或就地补实现，违背 P6「保持规格锁定、另立 change」。
- **P2 方案裁决：改走方案 2「静态摆放内容身份派生」**。锚 2026-12-06 本会话 `AskUserQuestion` 用户明确选「改走方案2：身份派生」（先主观同意方案 1、要求先分析 vera20k，定点核查后改选）+ C2 / C4 / C5 / C6；参考同构依据 `vera20k@305ea3a75` `src/net/live_commands/startup.rs:1-10,27-45,147-168,236-280`、`docs/Networking.md:25-33,108-127`（矩阵条目 `docs/references/UPSTREAM.md:106,111`）。核心：帧 0 只留开局实体与可玩预放，静态预放由 `defs_hash` / `content_hash` / seed 各端本地派生；守住单包不分片、不改 `MAX_OPENING_PAYLOAD=1175`、`W3N1` 25 B 帧头与 ADR 0005 canonical；代价：改 `w3-core` 权威创建路径、版本 18→19、`determinism` / golden 重取。被否：**方案 1 启动期多包重组**（`PROTOCOL_VERSION` 18→19 但需新建帧 0 分片重组合同，`vera20k@305ea3a75` `services/relay-protocol/src/sequenced/pack.rs:160-180,195-235` 的分包只作用于运行期已提交历史，不作启动期依据）、**组合方案**（范围最大）、**放宽 UDP 预算**（依赖隐性 IP 分片、与「实际 UDP 字节预算」不符）、**仅调整验收数据**（推翻 P5 / Q3 验收线）。
- **P3 启动期限：先 Hello 再装配 + 可配置期限**。锚 2026-12-06 本会话 `AskUserQuestion` 用户选择 + C3；参考 `vera20k@305ea3a75` `docs/Networking.md:108-127`（加载期限是墙钟失败上界、不驱动模拟补帧）与 `src/net/reliable.rs:38-54`（重传时序）。客户端在资产装配前先上行 Melee Hello，`DEFAULT_STARTUP_DEADLINE_TICKS` 做成 CLI 可配置；不改墙钟驱动模拟、不空补帧（ADR 0002 / D3）。被否：仅调大默认期限、暂不动期限（不解决 Hello 晚于装配的次序）。
- **P4 验收线沿用 P25 / P5（Q3）**。锚 2026-12-06 本会话 `AskUserQuestion` 用户选择 + C1 / C8 + `openspec/changes/archive/2026-12-06-p25-lan-seat-ownership/decision-memo.md:24`（P5）。合成 CI + 真实 Echo Isles 同机双窗口自测；跨机 LAN、完整一局、像素 / 视觉对齐、跨平台确定性分别列未验或已知限制，不以 CPU 代签。被否：把未执行项并入本轮一并标通过、以 CPU 合成结果替代真数据验收。

## 被否方向台账

- **R1 启动期多包 / 分片重组（方案 1）** → P2 否决；vera20k 的分包对象是运行期已提交历史、启动证书只校 `world_hash`；若前提后续变化 MUST 整体重估，不沿用旧否决。
- **R2 组合方案（派生 + 分片 + 放宽预算）** → P2 否决：范围最大、同时改权威创建路径与传输合同，越过用户拍板的方案 2。
- **R3 放宽 UDP 预算 / 依赖隐性 IP 分片** → P2 否决：与 `crates/w3-net/src/melee.rs:29-34`「实际 UDP 单包字节预算」及 `check_single_packet_budget` 语义冲突。
- **R4 仅调整验收数据 / 推翻 Q3** → P2、P4 双重否决：属于改验收线而不是解帧 0 预算冲突。
- **R5 仅调大默认启动期限、或暂不动期限** → P3 否决：不解决装配先于 Hello 的次序，且墙钟不得驱动模拟补帧。
- **R6 快照联网 / 传输游戏状态** → 违 ADR 0005 §4「只传输入命令」；`ConcordRTS@32ab245` 快照传输仅作不借鉴对象，不纳入。
- **R7 复制 WarsmashModEngine（AGPLv3）代码 / 引入 RA2 事实** → 矩阵 T4 / T7 边界：只借语义、不复制代码，RA2 专属不作 WC3 事实来源。
- **R8 改 R11 判据 / R1.4 可移动性过滤 / P24 视口 / R12.7 各端重算口径** → 越出 P2–P4 授权范围，明确不改。

## 待确认项（如实标注，不冒充已拍板）

- **派生实现是否新增权威运行态字段、版本 bump 精确范围 —— 已由实施落地（已发生事实，非用户拍板）**：`crates/w3-core/src/static_placement.rs:82` 的 `StaticPlacementDerivation` 为新增权威派生状态，已按批准的四件套同步进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION`（19）定义的快照 / 恢复 / 首差异；`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` = 19（`crates/w3-core/src/snapshot.rs:159-160`、`crates/w3-net/src/packet.rs:97`）、`REPLAY_VERSION` = 3（`crates/w3-app/src/replay.rs:46`），golden 已重取。此为对应 owner 按已批准四件套实施发生的已发生事实，按「不拿沉默当授权」不写成「用户已确认」、不冒充已过代码门或人工验收；语义复核归 `critic` 代码门与清单第 13 项。
- **规格门批准 —— 已批准（2026-12-06）**：用户经 `AskUserQuestion` 拍板「批准规格门（推荐）」，`status: approved` + 四件套指纹 `8dd2ebd7…` 已由 `spec-steward` 在人拍板后回填（见「## 规格门」），AI 未 self-approve、不拿沉默当授权；`tools/verify_all.py::spec_gate_check()` 机械校验状态与指纹一致，此后改任一四件套 artifact 即视为解锁、MUST 重走规格门。
- **真窗口人工验收（本席镜头 / 资源 / 迷雾、己方键鼠命令的双方权威位置与敌 / 中立隔离）** → 未执行 / 待人工；3.1 同机双窗口 / 真人对 AI 已实际执行但仅日志级证据，GUI 画面观察仍属人工，不写「已确认 / 已通过」（见「## 人工验收与已知限制」）。
- **跨机 LAN、完整一局、像素 / 视觉对齐、跨平台确定性** → 未执行 / 待人工，分别列验收状况与复跑方式、列未验或已知限制，不以 CPU 合成 / 同机结果代签、不标通过、不声称全平台确定性已达成（P4 / Q3 / ADR 0002 跨平台确定性仍属待验证项）。
- **golden v19 双平台逐字节比对** → 待人工 push 后 Windows / Linux 双平台 CI 门禁与人工比对，不冒充已完成（`tasks.md` Workflow follow-up）。
- **参考缺口**：3914 B 承载路线、`1175` / `90` 取值、Q3 验收口径五项目无 WC3 级答案；已由 P2 / P3 / P4 拍板，不臆造为 WC3 原生规则；后续若再遇缺口回到用户拍板。

## 停止条件（追加阶段 / 归档前）

1. 承重约束 C1–C8 逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；规格门 `status` 由用户拍板后按模板回填，AI 不 self-approve。
3. 不以「预设问题问完」「问了 N 轮」当收敛；不拿沉默当授权。

## 规则文档同步

- **结论：需同步，已执行**。玩法 change 收尾按 `docs/references/WC3-MELEE-RULES.md` §14 第 5 条，docs-owner 已依实际实现证据更新附录「规则 → 实现覆盖对照」对应四行末列（R1 / R10 / R12 / R13，仅末列追加实现状态留痕、不改三态判定与既有行结构），并在 §15 新增一行 `2026-12-06（p26-melee-real-data-startup 真数据开局派生实现状态同步）`。实际证据锚：`docs/references/WC3-MELEE-RULES.md:400`（R1）、`:410`（R10）、`:412`（R12）、`:413`（R13）、`:490`（§15 新增行）；覆盖 R1.1 / R1.4 / R10.5 / R12.1 / R12.2 / R12.4 / R12.5 / R12.6 / R12.7 / R13.6 的实现态增量与失败边界，§13.7 现状本轮无变化。§15 该行依据中引用本纪要结论「需同步、尚未执行」属**当时状态的历史记录**，按 §14 第 5 条不追溯改写；本小节结论自本轮补登记起为「需同步，已执行」，两处不矛盾、不静默改规则。
- **当前不得**：把 `design.md` / specs 的 `R-x.y` 编号引用冒充「规则已实现」、不改条文正文 / `[已核]` / `[取舍]` / `[待核]` 状态标记 / S1–S6 / N1–N6 编号 / §15 既有行 / 参考项目数量（仍五个）、不改 R11 判据与 R1.4 过滤口径 / P24 视口 / R12.7 各端 `run_ai` 重算口径、不冒充已验；真窗口 / 跨机 / 整局 / 视觉 / 跨平台一律「未执行 / 待人工」、不标通过（见「## 人工验收与已知限制」）。
- **门禁边界**：`tools/verify_all.py::rule_doc_sync_check()` 只做「小节存在且非空」结构门禁，仅对过规格门 `status: approved` 且 `design.md` 引用 `R-x.y` 的玩法 change 生效；规格门已 `status: approved`，`rule_doc_sync_check()` 结构门禁已实际生效且本小节非空通过；结论语义真实性（是否真同步、是否把 `R-x.y` 引用冒充已实现、真窗口人工清单是否未标通过）由 `critic` 清单第 13 项复核，本小节不构成语义验证或人工验收通过。

## 人工验收与已知限制

> 配合 `tasks.md` 3.1 / 3.2 的收尾登记；如实登记已发生的证据，不冒充已验。3.1 已实际执行（日志级自测），3.2 人工清单逐项仍「未执行 / 待人工」、不标通过；`decision-memo.md` 不在 `tools/verify_all.py::spec_artifact_fingerprint()` 文件集内，本补登记不构成规格解锁、不重走规格门，四件套指纹 `8dd2ebd7…` 及「## 规格门」字段保持原样；「## 代码门结论与独立测试证据」小节留待 `critic` 代码门结论出来后另行委派，本轮不伪造。承重约束 C1–C8 是提案阶段前提，本轮实施承接、不改其证据锚、不新增未验证结论。

- **3.1 双真人同机双窗口自测（已执行、日志级证据）**：`RUST_LOG=info ./target/debug/w3-relay.exe 127.0.0.1:9000 2 --melee --startup-deadline 900` → `INFO target=w3_relay listening: ... human_players=2 mode=melee startup_deadline_ticks=900`、`INFO target=w3_relay melee frame zero sealed: human_count=2 digest=0x83d8f70ad355b7d4`；两窗口 `RUST_LOG=info timeout 120 ./target/debug/examples/lan_melee.exe 127.0.0.1:0 127.0.0.1:9000 <1|2> local_data/maps/echoisles local_data/tables`（限时按预期终止，非失败）→ `udp transport bound`、`welcome bound seat: label=1 seat=1 human_count=2` / `label=2 seat=2 human_count=2`、`models assembled: placements=2491 resolved=2491 ...`、`lan match assembled: derived_placements=95 static_spawn_commands=0 content_hash=0x18ebef431ef599e0`（两端同源）、`melee opening batch ready: commands=12 payload_bytes=480 max_payload=1175 scope=single_packet`、`melee opening commands assembled: total=12 real_placements=0`、`opening entity bindings assembled: bound=107`、`opening binding audit passed: tick=1 verified=107`、窗口创建并推进到 frame 329 / 155；`content_hash` 与派生数两端一致。
- **3.1 真人对 AI 自测（已执行、日志级证据）**：`RUST_LOG=info ./target/debug/w3-relay.exe 127.0.0.1:9000 1 --melee --startup-deadline 900` → `human_players=1`、`melee frame zero sealed: human_count=1 digest=0x9cc6de54164b2c82`；单窗口 `RUST_LOG=info timeout 60 ./target/debug/examples/lan_melee.exe 127.0.0.1:0 127.0.0.1:9000 1 local_data/maps/echoisles local_data/tables` → `welcome bound seat: label=1 seat=1 human_count=1`、`derived_placements=95 static_spawn_commands=0`、`melee opening batch ready: commands=12 payload_bytes=494 max_payload=1175`、`opening binding audit passed: tick=3 verified=107`。对照 P25 归档 `decision-memo.md` 3.4 实跑记录的两个阻塞（`payload=3914 > 1175` 与 `startup deadline reached: ticks=90`），本轮 480 / 494 B 与可配置期限 900 已解除这两个规格层阻塞。
- **诚实边界（日志级，不冒充已人工验收）**：以上是日志级自测证据（Hello 次序、帧 0 单包预算、静态摆放派生一致性、两端进入对局窗口）；GUI 画面中「本席镜头 / 资源 / 迷雾、己方键鼠命令的双方权威位置与敌 / 中立隔离」仍属人工观察，不冒充已人工验收；不带资产 / 录像 / 截图入库（ADR 0001），路径为 gitignored 的玩家本机合法导出数据；CPU 合成回归不代签人工验收。
- **3.2 人工清单逐项「未执行 / 待人工」，不标通过，分别列验收状况与复跑方式**：① **跨机 LAN** —— 无双机实跑证据；复跑方式见下「跨机 LAN 复跑命令清单（证据项）」，两端分别执行并观察席位绑定 / 帧 0 封存 / 双方权威位置。② **完整一局** —— 无打完一局证据；复跑方式为在上述启动命令下由人工打完一局 1v1 Melee 并记录结果，不以 CPU 合成 / 同机结果代签。③ **像素 / 视觉对齐** —— 无对齐验收证据；复跑方式为人工比对窗口画面与 P24 视口 / HUD 呈现并记录差异，不标通过。④ **跨平台确定性** —— 不声称双平台矩阵已完成、不声称全平台确定性已达成；复跑方式为人工 push 后 Windows / Linux 双平台 CI 门禁与 golden v19 双平台逐字节比对（`tasks.md` Workflow follow-up），ADR 0002 跨平台确定性仍属待验证项（P4 / Q3）。以上不以 CPU 合成 / 同机结果代签、不标通过。
- **跨机 LAN 复跑命令清单（证据项，未执行）**：`cargo run -p w3-relay -- 192.168.1.20:9000 2 --melee --startup-deadline 900`；`cargo run -p w3-client --example lan_melee -- 192.168.1.10:0 192.168.1.20:9000 2 local_data/maps/echoisles local_data/tables`；`cargo run -p w3-client --example lan_melee -- 192.168.1.30:0 192.168.1.20:9000 1 local_data/maps/echoisles local_data/tables`；真人对 AI 用 `1 --melee` + 单客户端。路径为 gitignored 本机合法导出数据，资产 / 录像 / 截图不入库（ADR 0001）。以上仅为命令清单证据项，未执行 / 待人工、不标通过。
- **已知限制（如实登记）**：client-owner 报告「两个窗口同一瞬间启动」存在 Relay 侧登记竞态（越出其可写范围、未扩范围处理），错峰启动可成功；本机 `w3-render --test gpu_headless` 曾有 wgpu 环境波动（历史已知，单独重跑 3 passed）；`--startup-deadline` 默认 90 未放宽，本轮实跑显式传 900。push / CI 双平台 / archive 归人工（`CODEBUDDY.md §4`）。

## 代码门结论与独立测试证据

> `critic` 最终只读代码门结论与独立测试范围 / 限制的收尾登记（配合 `tasks.md` 4.2 / 4.3）。`decision-memo.md` 不在 `tools/verify_all.py::spec_artifact_fingerprint()` 文件集内，本补登记不构成规格解锁、不重走规格门，四件套指纹 `8dd2ebd7…` 及「## 规格门」字段保持原样；「## 人工验收与已知限制」引言中「小节留待 `critic` 代码门结论出来后另行委派，本轮不伪造」属当时状态的历史记录，本次即该另行委派的收尾补登记、不追溯改写（同 R2 / R3 的历史记录口径）；`tasks.md` 4.2 / 4.3 复选框状态以文件为准、本轮不改四件套；只登记已发生的证据，不冒充已验、不代签人工验收、不冒充已过人工 push / CI / archive。

- **代码门结论（最终 blocker = 0）**：`critic` 只读代码门最终结论「blocker = 0、residual 13 条均非阻塞」，建议放行代码门并允许 `tasks.md` 4.3 本地中文描述提交（建议不等于用户拍板、不等于 4.3 已执行或已提交，复选框状态以文件为准）。全清单逐项通过：确定性四处同步与反向验证（ADR 0002）、状态所有权与分层、编码与语言、资产与法律（ADR 0001）、Git 边界、测试与门禁、规范一致性、工具脚本跨平台、架构原则、纪要 / Spec 质量、调用路径与集成一致性、参考项目对照（清单第 12 项，固定提交锚逐条打开核验）、WC3 规则编号与规则文档同步（清单第 13 项）、P24 视口与 R1.4 过滤不退化；确定性四处同步（FNV-1a 状态哈希 / `SNAPSHOT_VERSION=19` 快照 / `restore_snapshot` / `first_difference()`）与 `CODEBUDDY.md §5` 反向验证按形态① 元断言复核，形态② 边界见下「独立测试限制」。
- **两条必须写清的边界（critic residual 编号 R1 / R13，与「## 被否方向台账」的 R 编号不同）**：**R1** —— `tasks.md:23` 3.1 的 `- [x]` **仅指日志级自测完成**（同机双真人 / 真人对 AI 的 Hello 次序、帧 0 单包预算、静态摆放派生一致性、两端进入对局窗口），GUI 画面中「本席镜头 / 资源 / 迷雾、己方键鼠命令的双方权威位置与敌 / 中立隔离」仍属人工观察，不构成 `docs/references/WC3-MELEE-RULES.md` §14 第 5 条禁止的「真窗口人工清单标为通过」；证据见「## 人工验收与已知限制」3.1 两条实跑记录与「诚实边界」条。**R13** —— 验收边界不标通过、不代签：两窗口同瞬间启动的 Relay 登记竞态、本机 `wgpu` 波动为已知限制（见「## 人工验收与已知限制」已知限制条）；跨机 LAN / 完整一局 / 像素视觉对齐 / 跨平台确定性一律「未执行 / 待人工」；人工 push / Windows-Linux 双平台 CI / golden v19 双平台逐字节比对 / archive 归人（`CODEBUDDY.md §4`），AI 不代劳、不执行任何远端同步命令。
- **residual 13 项要点（按 critic 报告登记，如实留痕、不冒充已清理）**：R1 3.1 勾选语义（见上）；R2 `docs/references/WC3-MELEE-RULES.md` §15 行「需同步、尚未执行」属当时状态历史记录、按 §14 第 5 条不追溯改写；R3 §15 行「decision-memo / 四件套未改」应理解为「四件套实质内容 / 指纹未改」（本补登记改 `decision-memo.md` 不构成规格解锁）；R4 `openspec/config.yaml` / `CODEBUDDY.md §5` / ADR 0002 复核记录 / ADR 0005 修订记录的版本号滞后于 19（既有滞后、非本轮引入、不在本 change 内改）；R5 纪要 C3/C4/C5 证据锚行号随实施漂移（提案阶段历史锚、不改）；R6 帧 0 接纳范围无 `unit_def` 白名单、依赖「注入器清空 + 装配层守卫 + 1175 B 预算」三层守卫（后续涉及预算 / 分批须重估）；R7 客户端握手轮询上界（`256×33ms≈8.4s`）与 Relay 期限独立、跨机需人工配套；R8 `real_match` 模块文档 / `spawn_count` 统计语义滞后（不影响权威状态）；R9 部分断言 `reason=` 字符串残留 18 命名（诊断文本误导、无功能影响）；R10 `design.md` / `tasks.md`「proto 只追加控制字段 / 消息」与实现「只追加注释」措辞差异（实现更保守、不改四件套）；R11 形态② A-B 输出未入库、以形态① 为依据；R12 参考项目本机工作区 HEAD 前移致锚路径漂移、复核按固定提交（`git show <fixed-commit>:<path>`）；R13 验收边界与已知限制（见上）。以上按 critic 报告如实登记、不擅自清理或扩范围，不因 `blocker = 0` 而消失。
- **独立测试范围（`critic` 最终口径，已执行）**：`cargo fmt --all -- --check`、`python tools/check_encoding.py`（732 文件）、`python tools/check_source_conventions.py`（283 Rust 文件）、`python tools/check_commit_messages.py`、`openspec validate p26-melee-real-data-startup --strict`、`python tools/verify_all.py --fingerprint p26-melee-real-data-startup`（`8dd2ebd7…` 一致）、`python tools/verify_all.py`（`Verification OK`，45 passed / 0 failed）、`cargo test -p w3-core --test determinism -- --nocapture`（34 passed）、`cargo test --workspace`（exit 0，116 个 `test result: ok`，含 `w3-render --test gpu_headless` 3 passed）、`cargo run -q -p w3-core --example golden_hash`（`0xe0710a1e0964aeef`）、`git diff --check`、`git ls-files` 资产扫描、`git check-ignore -v config.toml`、打开核验 95 个改动文件与 4 个未跟踪文件的关键路径、参考项目固定提交锚 `git show` 逐条打开核验（清单第 12 项）。
- **leader 复跑证据（会话内，仅可参考、不入库）**：`cargo test -p w3-core --test determinism` 34 passed、`cargo test --workspace` exit 0 / 116 ok、`cargo fmt --all -- --check` FMT_OK、`python tools/check_encoding.py` 732、`openspec validate --strict` valid、`python tools/verify_all.py --fingerprint p26-melee-real-data-startup` 一致、`python tools/verify_all.py` Verification OK；证据 `/tmp/p26_final_workspace.log`、`/tmp/p26_final_verify_all.log` 仅会话内可参考、日志文件不入库（不含资产，ADR 0001 / 纪要「合规边界」）。
- **独立测试限制（不冒充人工验收）**：本轮 `critic` 只读，未执行真窗口 / 双窗口 / Relay 实进程启动；同机双真人 / 真人对 AI 自测证据采自纪要「## 人工验收与已知限制」登记（日志级）、非本轮亲自实跑，GUI 画面观察仍属人工；未执行跨机 LAN / 完整一局 / 像素视觉对齐 / 跨平台确定性，`golden v19` 双平台逐字节比对待人工 / VM，不声称全平台确定性已达成（ADR 0002 跨平台确定性仍属待验证项、P4 / Q3）；未亲自改坏内核复现 `CODEBUDDY.md §5` 形态② A-B 输出（**形态② 输出未入库、不以转述冒充已核**），反向验证以形态① 元断言（已实跑、可复跑、真能失败）为依据；未运行参考项目构建、未改参考仓库（五个参考项目只读）；未执行任何远端同步命令，4.3 本地提交后 push / CI / archive 归人工（`CODEBUDDY.md §4`）；CPU 合成回归与同机日志级结果不代签人工验收，归档、规格解锁与人工清单标通过一类结论均不属于本补登记范围。

## 规格门

- status: approved
- fingerprint: 8dd2ebd7bc88ee84265c76ea270af00faca2cf97222f0782533567a4753f0a9f
- approved_by: 用户（2026-12-06 会话，经 AskUserQuestion 拍板「批准规格门（推荐）」；critic 规格门只读审查 blocker = 0、residual 7 非阻塞、建议批准；AI 未 self-approve、不拿沉默当授权）
- date: 2026-12-06
- reason: `openspec validate p26-melee-real-data-startup --strict` valid、0 ERROR / 0 WARNING / 0 INFO；`reference-researcher` 参考对照已核（design.md「## 参考项目对照」T1/T3/T5/T6/T7 命中、T2/T4 不命中如实说明、参考缺口由 P2/P3/P4 拍板）；四件套指纹实算无漂移（8dd2ebd7…）；P1–P4 拍板记录见纪要「## 拍板决策」；`critic` 规格门报告 blocker = 0、residual 7（历史标题语义、派生字段清单待实施期、人工验收未执行、既有 config/CODEBUDDY 版本号滞后、部分场景未点名回归命令、参考项目本机 HEAD 前移、Workflow follow-up 不计入复选框）非阻塞、建议批准，交实施 / 代码门 / 归档阶段收口、不冒充已验。批准由人拍板（用户 2026-12-06 经 `AskUserQuestion` 选「批准规格门（推荐）」），字段由 `spec-steward` 在人确认后回填、AI 未 self-approve、不拿沉默当授权；`tools/verify_all.py::spec_gate_check()` 机械校验状态与指纹一致，此后改任一四件套 artifact 即视为解锁，MUST 按 `CODEBUDDY.md §8` 同步回查其余三份并重走规格门（重新出 `critic` 报告、重新由人拍板）。
