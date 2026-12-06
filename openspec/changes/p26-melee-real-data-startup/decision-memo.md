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

- **派生实现是否新增权威运行态字段、版本 bump 精确范围** → 待规格门 `critic` 报告与用户拍板复核；四件套按「派生状态必进哈希 / 快照 / 恢复 / 首差异，版本 18→19、回放 2→3」写，具体字段清单以 `sim-owner` 实施与规格门复核为准，非「用户已确认」。
- **规格门批准** → `critic` 规格门报告待出、批准由人拍板（`CODEBUDDY.md §8/§9`）；AI 不 self-approve、不拿沉默当授权。`status: pending` 下 `tools/verify_all.py::spec_gate_check()` 报 `invalid spec gate status 'pending'` 属提案阶段预期 fail-closed 信号，如实标注；待用户拍板后由 `spec-steward` 回填 `status: approved` + 实算指纹 + `approved_by` + `date` + `reason`。
- **真窗口人工验收（真实 Echo Isles 同机双窗口 / 真人对 AI）** → 未执行 / 待人工，无证据项不写「已确认 / 已通过」。
- **跨机 LAN、完整一局、像素 / 视觉对齐、跨平台确定性** → 未执行 / 待人工，列未验或已知限制，不以 CPU 或同机结果代签（ADR 0002 跨平台确定性仍属待验证项）。
- **参考缺口**：3914 B 承载路线、`1175` / `90` 取值、Q3 验收口径五项目无 WC3 级答案；已由 P2 / P3 / P4 拍板，不臆造为 WC3 原生规则；后续若再遇缺口回到用户拍板。

## 停止条件（追加阶段 / 归档前）

1. 承重约束 C1–C8 逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；规格门 `status` 由用户拍板后按模板回填，AI 不 self-approve。
3. 不以「预设问题问完」「问了 N 轮」当收敛；不拿沉默当授权。

## 规则文档同步

- **结论：需同步，尚未执行**。玩法 change 收尾 MUST 按 `docs/references/WC3-MELEE-RULES.md` §14 第 5 条，依真实实现证据更新附录「规则 → 实现覆盖对照」对应行与 §15 变更记录；本次拟触及 R1.1 / R1.4 / R10.5 / R12.1 / R12.2 / R12.4 / R12.5 / R12.7 / R13.6 / §13.7 的覆盖与失败边界。
- **当前不得**：把 `design.md` / specs 的 `R-x.y` 编号引用冒充「规则已实现」、不改 R11 判据、不冒充已验；真窗口 / 跨机 / 整局 / 视觉 / 跨平台一律「未执行 / 待人工」、不标通过。
- **门禁边界**：`tools/verify_all.py::rule_doc_sync_check()` 只做「小节存在且非空」结构门禁，仅对过规格门 `status: approved` 且 `design.md` 引用 `R-x.y` 的玩法 change 生效；规格门已 `status: approved`，`rule_doc_sync_check()` 结构门禁已实际生效且本小节非空通过；结论仍为需同步、尚未执行，按 §14 第 5 条收尾依真实实现证据补，结论语义真实性由 `critic` 清单第 13 项复核。

## 规格门

- status: approved
- fingerprint: 8dd2ebd7bc88ee84265c76ea270af00faca2cf97222f0782533567a4753f0a9f
- approved_by: 用户（2026-12-06 会话，经 AskUserQuestion 拍板「批准规格门（推荐）」；critic 规格门只读审查 blocker = 0、residual 7 非阻塞、建议批准；AI 未 self-approve、不拿沉默当授权）
- date: 2026-12-06
- reason: `openspec validate p26-melee-real-data-startup --strict` valid、0 ERROR / 0 WARNING / 0 INFO；`reference-researcher` 参考对照已核（design.md「## 参考项目对照」T1/T3/T5/T6/T7 命中、T2/T4 不命中如实说明、参考缺口由 P2/P3/P4 拍板）；四件套指纹实算无漂移（8dd2ebd7…）；P1–P4 拍板记录见纪要「## 拍板决策」；`critic` 规格门报告 blocker = 0、residual 7（历史标题语义、派生字段清单待实施期、人工验收未执行、既有 config/CODEBUDDY 版本号滞后、部分场景未点名回归命令、参考项目本机 HEAD 前移、Workflow follow-up 不计入复选框）非阻塞、建议批准，交实施 / 代码门 / 归档阶段收口、不冒充已验。批准由人拍板（用户 2026-12-06 经 `AskUserQuestion` 选「批准规格门（推荐）」），字段由 `spec-steward` 在人确认后回填、AI 未 self-approve、不拿沉默当授权；`tools/verify_all.py::spec_gate_check()` 机械校验状态与指纹一致，此后改任一四件套 artifact 即视为解锁，MUST 按 `CODEBUDDY.md §8` 同步回查其余三份并重走规格门（重新出 `critic` 报告、重新由人拍板）。
