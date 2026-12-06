# 决策纪要 — `p25-lan-seat-ownership`

> 仅记录依据与决策状态；用户同意发起提案不等于批准方案。本文不进入状态哈希或快照，不含游戏资产及本机绝对路径。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 联机身份由 Relay 按登记顺序授予 1 起的席位，同端点幂等；窗口却按 CLI 身份决定开局发送、在 Welcome 前上行，并把迷雾视角写成 0。不可用启动顺序或参数碰巧相同代替身份绑定。 | `crates/w3-relay/src/lib.rs:49,127,186-216`；`crates/w3-client/examples/lan_melee.rs:67,113-153,180-216` |
| C2 | 地图 `sloc` 的原始槽号不是联机 ID；旧装配直接投影到开局 Spawn。资源点、中立实体和可玩槽需区分；原始浮点仅作为冻结输入，模型与视角不反写。 | `crates/w3-client/src/melee/lan_start.rs:86-131,216-266`；`docs/references/WC3-MELEE-RULES.md:69-76,98-104,229`；`docs/decisions/0004-frozen-coordinates.md:20-39` |
| C3 | 注册即起帧、每次 Welcome 都调用可前移的 rebase、驱动捕获构造期身份，且当前 pop_ready 在实际应用前提交游标；与首帧幂等、按成功应用帧恢复冲突。 | `crates/w3-relay/src/lib.rs:186-216,260-277`；`crates/w3-net/src/session.rs:94,170-175,199-203,218-224`；`crates/w3-net/src/frame.rs:212-244`；`crates/w3-net/src/reconnect.rs:66-84`；`crates/w3-client/src/net_driver.rs:83,118,203-246` |
| C4 | 当前输入按 tick+1 发出，而 Relay 不按包帧收集、同席提交会覆盖；窗口输入仍受内核实体 owner/中立校验和规则可移动性过滤约束。 | `crates/w3-client/src/input.rs:108,672-690`；`crates/w3-client/src/net_driver.rs:301-333`；`crates/w3-net/src/frame.rs:300-336`；`crates/w3-core/src/sim_match_frame.rs:507-532`；`docs/references/WC3-MELEE-RULES.md:98-104,312-318` |
| C5 | 当前 `SetAi` 忽略目标、`run_ai` 扫全局；引入 AI 目标是权威变更，须四处同步，不把模式和视角对象写入模拟状态。当前协议/模拟/快照/回放版本为 17/17/17/1，以源码常量为准。 | `crates/w3-core/src/sim_match_world.rs:137,409,1349-1382`；`crates/w3-core/src/gameplay.rs:1678,2587,2637`；`crates/w3-core/src/snapshot.rs:138-139`；`crates/w3-net/src/packet.rs:85`；`crates/w3-app/src/replay.rs:35`；`docs/decisions/0002-determinism.md:49-72` |
| C6 | 主规格与历史规则的 AI 计算侧不一致；P23 延用各端重算但明记未裁决。本轮不得把继续采用的推荐口径写成用户已确认，也不得静默改 R12.7。 | `docs/references/WC3-MELEE-RULES.md:59,251`；`openspec/specs/ai-player-lockstep/spec.md:7-20`；`openspec/specs/lockstep-networking/spec.md:10-23`；`openspec/changes/p23-lan-playable-window/decision-memo.md:42,60` |
| C7 | P23 已完成但未归档；其窗口、入口、AI delta 的标题是后继 MODIFIED 的合并身份键。P24 的视口构图和由规则确认的可移动性过滤须继续复用。P23 的真实地图中立胜负遗留不是本期完成门槛。 | `openspec list` / `openspec list --specs`；`openspec/changes/p23-lan-playable-window/specs/lan-playable-window/spec.md:7-55`；`openspec/changes/p23-lan-playable-window/decision-memo.md:61`；`openspec/changes/p24-war3-camera-hud/specs/wc3-viewport-parity/spec.md` |
| C8 | 参考仅用于对照语义与架构，不作本项目验收，不复制代码；自动化只用合成夹具，真实导出、截图或回放均不入库。 | `docs/references/UPSTREAM.md:104-122`；`docs/decisions/0001-license.md:23-31`；`CODEBUDDY.md:57-60,92-111` |

## 拍板决策（含被否备选与理由）

- **P1 仅批准发起独立 P25 提案**。明确记录：本轮用户「同意新建联机席位与单位归属提案」；该句只授权提案，不授权实现、改主规格或代做规格门拍板。当前不直接在旧变更内补实现，因本轮授权对象是新提案。
- **P2 既有 1.0 范围继续有效**。LAN 含真人对 AI，回放属 S2，迷雾属 S3；被排除的是不经联机的纯本地对局，不是 AI 席位。锚 `docs/references/WC3-MELEE-RULES.md:25-28,44,55,251`、ADR 0003 修订记录。未另行改变 1.0 验收线。
- **P3 各端重算 + 同步规则（Q1 裁决）**。用户 2026-12-06 会话经 `AskUserQuestion` 拍板「各端重算+同步规则（推荐）」：采纳主 spec 与提案的 `run_ai` 单一源，AI 由各端确定性重算、AI 决策不进联机命令帧流；并授权按 §14 第 2 条同步 `docs/references/WC3-MELEE-RULES.md` 的 R12.7 / §0.3 T5 历史文字、注明日期与依据。锚：2026-12-06 `AskUserQuestion` 用户选择（人工拍板项）、C4 / C5 / C6、`openspec/specs/ai-player-lockstep/spec.md:7-20`、`openspec/changes/p23-lan-playable-window/decision-memo.md:42,60`。被否：仅留痕不改条文（口径张力继续悬置）、按历史文字改走权威侧 AI 命令注入（须重作联机 / 回放合同，与已归档主 spec 冲突且有双重应用风险）。**这是口径裁决授权，不等于实现态已同步或玩法已实现**：条文口径同步由 docs-owner 单独落定，实现态留痕仍按 §14 第 5 条在收尾时依据真实实现证据补。
- **P4 确认席位与启动协议边界（Q2 裁决）**。用户 2026-12-06 会话经 `AskUserQuestion` 拍板「确认提案边界（推荐）」：确认 Relay 显式 `--melee`、真人 1/2 席、CLI `<player-id>` 降级为非权威标签、帧 0 Ready 与唯一封存、按席 AI 目标、协议 / 模拟 / 快照 17→18 与回放 1→2，按提案边界实施。锚：2026-12-06 `AskUserQuestion` 用户选择、Q2 原推荐、C1–C5、`design.md` D1 / D3 / D5、`proposal.md` 的 What Changes。被否：让用户固定选人 / 槽、按端点到达立刻开帧（不能解决 C1–C4）；参考缺口不能裁定 Welcome→1/2、坏图、超时、补发边界或帧 0 契约（`docs/references/UPSTREAM.md:106,109-111,122`），具体槽位与开局配置是本项目最小选择，不推断为 WC3 原生规则。
- **P5 确认验收边界（Q3 裁决）**。用户 2026-12-06 会话经 `AskUserQuestion` 拍板「确认提案边界（推荐）」：确认以合成 CI 加真实 Echo Isles 同机双窗口自测为本期验收，跨机 LAN、完整一局、像素 / 视觉对齐、跨平台确定性分别列未验或已知限制。锚：2026-12-06 `AskUserQuestion` 用户选择、Q3 原推荐、C7 / C8、`design.md` D6、`tasks.md` 3.4 / 4.2。被否：把它们全部并入本轮（越过席位归属范围）。真实验收证据尚未产生，真窗口 / 跨机 / 整局人工清单一律「未执行 / 待人工」、不标通过。
- **P6 帧 0 单包预算规格冲突 —— 已裁决（2026-12-06）：保持规格锁定，另立 change**。用户 2026-12-06 会话经 `AskUserQuestion` 明确选择「保持规格锁定，另立 change」：本轮就此收尾，`tasks.md` 3.4 保持未勾选、如实登记「未通过」，不解锁四件套（指纹 `f9818d5b2…` 锁定）、不放宽 `MAX_OPENING_PAYLOAD` / 不分片、不以 CPU 合成替代真数据验收；真数据验收与规格修订由人另立 change 拍板后再做，push / CI 双平台 / archive 归人工（`CODEBUDDY.md §4`）。锚：2026-12-06 `AskUserQuestion` 用户选择、`decision-memo.md` 本纪要「## 人工验收与已知限制」54–56 行（3.4 实跑两阻塞 / 人工清单 / 已知限制，补登记前坐标）、`design.md:34,82`（D3 单包预算「超限明确失败、不追加分片协议」与 Risks「超单包预算不降级、不分片」）、`specs/lockstep-networking/spec.md:131,140`（开局批超限场景）、`crates/w3-net/src/melee.rs:30-34,144-148` 的 `MAX_OPENING_PAYLOAD`、「## 代码门结论与独立测试证据」小节 `critic` 最终代码门结论（`blocker = 0` 但规格层阻塞 1 项仍在）。被否：**规格解锁重审（改 D3 允许多包 / 分片）**——改四件套即视为解锁、须按 `CODEBUDDY.md §8/§9` 同步回查四份并重走规格门由人重新拍板，且违背 D3「不追加分片协议」与帧 0 原子封存，越过本轮席位归属范围；**先试实现层调整（缩减帧 0 内容 + 放宽启动期限）**——`DEFAULT_STARTUP_DEADLINE_TICKS=90` 属实现可调参数，调大不解决 `payload=3914 > 1175` 的预算冲突，缩减帧 0 内容会改动冻结开局批与权威状态、把规格硬约束当作实现细节静默放宽，仍不能替代真数据验收线。这是用户经 `AskUserQuestion` 明确选择、非 AI 自行放行，不拿沉默当授权；本裁决不等于规格层阻塞消失、不等于 3.4 通过或归档完成。

## 被否方向台账

- **V1 直接把 CLI ID、raw 槽号或 owner=0 当成本地身份**：不是独立权威源；C1、C2 中的命名空间冲突已反证。此为技术排除，不记作用户另行拍板。
- **V2 用 CPU 全绿替代真窗口，或根据菜单出现宣称输入生效**：不能证明实际窗口输入产生并执行了权威命令；按 `docs/references/WC3-MELEE-RULES.md` §14 分开记录。此为证据边界。

## 待确认项（Q1–Q4 已裁决 / 已批准，如实留痕）

- **Q1 AI 注入口径与规则同步 —— 已裁决（2026-12-06）**：用户经 `AskUserQuestion` 选「各端重算+同步规则（推荐）」，采纳主 spec 与提案的 `run_ai` 单一源（各端确定性重算、AI 决策不进联机命令帧流），并授权按 §14 第 2 条同步 R12.7 / §0.3 T5 历史文字、注明日期与依据；结论与锚见 P3。被否备选：仅留痕不改条文、按历史文字改走权威侧 AI 命令注入。此为口径裁决授权，不等于实现态已同步或玩法已实现。
- **Q2 席位与启动协议 —— 已裁决（2026-12-06）**：用户经 `AskUserQuestion` 选「确认提案边界（推荐）」，确认显式 `--melee`、真人 1/2 席、CLI 标签降级、帧 0 Ready/唯一封存、按席 AI 目标、17→18 / 回放 1→2；结论与锚见 P4。被否备选：让用户固定选人 / 槽、按端点到达立刻开帧。参考对照的缺口不冒充已裁定。
- **Q3 验收边界 —— 已裁决（2026-12-06）**：用户经 `AskUserQuestion` 选「确认提案边界（推荐）」，确认合成 CI + 真实 Echo Isles 同机双窗口自测，跨机 / 整局 / 像素对齐 / 跨平台列未验或已知限制；结论与锚见 P5。被否备选：全部并入本轮。真实验收证据尚未产生，不标通过。
- **Q4 规格门 —— 已批准（2026-12-06）**：用户经 `AskUserQuestion` 选「批准规格门（推荐）」，`critic` 规格门只读审查 `blocker = 0`、建议批准；`status: approved` + 四件套指纹 `f9818d5b2…` 由 `spec-steward` 在人拍板后回填（见「## 规格门」），AI 未 self-approve、不拿沉默当授权。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条有可核验锚；Q1–Q3 已于 2026-12-06 由用户经 `AskUserQuestion` 明确裁决、Q4 规格门已批准（P3–P5 与「## 规格门」），该授权条件已满足，不以沉默或问答轮数代替授权、AI 未 self-approve。
2. 实施后按任务出具逐帧、反向验红和分级人工证据，代码门、人工同步和双平台门禁完成后才能归档；P23 须先归档。

## 规则文档同步

- **结论：需同步，本轮构成实现态增量**：本轮依据真实实现证据构成 `docs/references/WC3-MELEE-RULES.md` 的 R1.4 / R10.5 / R12.1 / R12.2 / R12.4 / R12.5 / R12.7 / R13.6 **实现态增量**；按 §14 第 5 条由 docs-owner 更新附录「规则 → 实现覆盖对照」对应行末列与 §15 一行，登记实际证据、测试范围及限制（文档同步由 docs-owner 落定，本纪要只登记结论与证据锚，不改条文、不代做语义复核）。不改任何 `R-x.y` 条文正文、`[已核]` / `[取舍]` / `[待核]` 状态标记与 S1–S6 范围编号；§13.7 现状无变化、参考项目数量仍五个、R11 胜负判据未改、真实地图中立胜负遗留不静默修正。R12.7 / §0.3 T5 历史文字按用户 Q1 拍板（2026-12-06「各端重算+同步规则（推荐）」）单独同步，锚 `docs/references/WC3-MELEE-RULES.md:59,251,488` 与 P3 / Q1；口径裁决不等于实现态已同步或玩法已实现。
- **实现态证据锚（本轮真实证据，不冒充已验）**：`crates/w3-core/tests/p25_ai_target.rs`、`crates/w3-core/tests/p25_ai_target_reverse_validation.rs`、`crates/w3-net/src/melee.rs`、`crates/w3-relay/src/melee.rs`、`crates/w3-client/src/melee/lan_seats.rs`、`crates/w3-client/tests/p25_seat_ownership.rs`、`crates/w3-app/tests/replay_roundtrip.rs`、`crates/w3-client/src/melee/lan_replay_tests.rs`；版本号 18（`crates/w3-core/src/snapshot.rs:149-150`、`crates/w3-net/src/packet.rs:91`）、回放 2（`crates/w3-app/src/replay.rs:44`）。命令输出：`cargo test -p w3-core --test determinism` 31 项、`cargo test -p w3-net` 138 passed（B1 修复后）、`cargo check -p w3-net --examples`、`w3-relay` 65 项、`cargo test --workspace` 113 个 target 全绿；`openspec validate --strict` valid（3 INFO 为 P23 未归档依赖）；`python tools/verify_all.py` 45 passed / 0 failed，唯一整体 FAILED 项是既有 HEAD `bb3d0a72` 缺 Conventional Commits 前缀（历史提交、非本轮实现）。
- **门禁边界**：`tools/verify_all.py::rule_doc_sync_check()` 只做「小节存在且非空」的结构门禁，结论的语义真实性（是否真同步、是否把 `R-x.y` 引用冒充已实现、真窗口人工清单是否未标通过）由 `critic` 清单第 13 项复核；本小节不构成语义验证或人工验收通过。CPU 回归与命令清单 MUST NOT 冒充「规则已完整实现 / 已人工验收」，真窗口 / 跨机 / 整局 / 视觉对齐 / 跨平台确定性一律「未执行 / 待人工」、不标通过（见「## 人工验收与已知限制」）。

## 人工验收与已知限制

> 配合 `tasks.md` 3.4 / 4.2 / 4.3 / 4.4 的收尾登记；如实登记已发生的证据，不冒充已验。`critic` 最终代码门结论（`blocker = 0`）、B1 修复与验红证据、独立测试范围与限制已登记于「## 代码门结论与独立测试证据」小节；3.4 仍「未通过、不标通过」，人工清单逐项「未执行 / 待人工」，规格层阻塞 1 项已裁决：保持规格锁定、另立 change（P6），不放行规格解锁。

- **跨机 LAN 复跑命令清单（证据项，配合 3.4）**：两端入口与模式参数完整、路径参数只指向合法本机数据：`cargo run -p w3-relay -- 192.168.1.20:9000 2 --melee`；`cargo run -p w3-client --example lan_melee -- 192.168.1.10:0 192.168.1.20:9000 2 local_data/maps/echoisles local_data/tables`；`cargo run -p w3-client --example lan_melee -- 192.168.1.30:0 192.168.1.20:9000 1 local_data/maps/echoisles local_data/tables`。真人对 AI 改为 `cargo run -p w3-relay -- 192.168.1.20:9000 1 --melee` + 单客户端；同机双窗口用 `127.0.0.1:9000 2 --melee` + 两个 `lan_melee` 绑定 `127.0.0.1:0`（标签反序 / 相同）。路径为 gitignored 的玩家本机合法导出数据，资产 / 录像 / 截图不入库（ADR 0001）。以上仅为命令清单证据项，未执行 / 待人工、不标通过。
- **3.4 实跑记录（未通过、不标通过）**：同机 `RUST_LOG=info ./target/debug/w3-relay.exe 127.0.0.1:9000 2 --melee` → `listening: ... mode=melee` → `melee session failed: reason=startup deadline reached: ticks=90 deadline=90 readies=0 opening_candidate=false`；`RUST_LOG=info timeout 60 ./target/debug/examples/lan_melee.exe 127.0.0.1:0 127.0.0.1:9000 1 local_data/maps/echoisles local_data/tables` → `models assembled: placements=2491 resolved=2491 ...`、`hud skin images loaded: loaded=31`、`lan match assembled: label=1 spawns=97 content_hash=0x2b8bbd68b579c065`，随后 `welcome timeout: polls=256`。两个阻塞：① `DEFAULT_STARTUP_DEADLINE_TICKS=90` × 33 ms ≈ 3 s 短于真数据资产装配 ≈ 15 s，窗口尚未 Hello、Relay 已按 D3 独立启动期限终止；② 真实帧 0 批 `commands=109 gameplay=0 payload=3914 > MAX_OPENING_PAYLOAD=1175`（`crates/w3-net/src/melee.rs:30-34`），规格 D3 明确「超限失败、不分片」，属**规格硬约束与真数据验收线冲突**、不是环境不可用，已裁决：保持规格锁定、另立 change（P6），本轮不放宽预算 / 不分片；无权威观测帧 / 位置，不以 CPU 合成替代。
- **人工清单逐项「未执行 / 待人工」，不标通过**：同机双窗口、真人对 AI、跨机 LAN、完整一局、像素 / 视觉对齐、跨平台确定性。分别列验收状况：跨机 LAN 未执行 / 待人工（无双机实跑证据）；完整一局未执行 / 待人工（无打完一局证据）；像素 / 视觉对齐未执行 / 待人工（无对齐验收证据）；跨平台确定性未执行 / 待人工（不声称双平台矩阵已完成）。本机 `w3-render --test gpu_headless` 曾在全量并行时一次偶发失败、单独重跑 3 passed、全量复跑全绿（环境波动）；P23 须先归档；push / CI 双平台 / archive 归人工（`CODEBUDDY.md §4`）。
- **已知限制**：真实地图中立胜负遗留（CPU fixture 把金矿登记在 AI 席），不静默修正、不在本期完成门槛内；真数据帧 0 单包预算与启动期限冲突如上、已裁决保持规格锁定并另立 change（P6）后再做，本轮不修订；不做观战 / 地址迁移 / 通用可靠层（D4 / Risks）；R12.7 / §0.3 T5 历史文字口径已按用户 Q1 拍板同步，实现态增量不冒充「规则已完整实现 / 玩法已实现 / 已人工验收」。

## 代码门结论与独立测试证据

> `critic` 最终只读代码门第 1 轮复审结论与独立测试范围 / 限制的收尾登记（配合 `tasks.md` 4.4）。`decision-memo.md` 不在 `tools/verify_all.py::spec_artifact_fingerprint()` 文件集内，本补登记不构成规格解锁、不重走规格门，四件套指纹 `f9818d5b2…` 及「## 规格门」字段保持原样；只登记已发生的证据，不冒充已验。

- **代码门结论（最终 blocker = 0）**：`critic` 只读代码门第 1 轮复审「最终代码门 blocker = 0」，上轮唯一 B1（`crates/w3-net/examples/lockstep_client.rs:164-171` 漏接 `confirm_applied`、普通入口恢复游标退化）已由 net-owner 修复并复审通过；全清单逐项通过：确定性（ADR 0002）、状态所有权、编码与语言、资产与法律（ADR 0001）、Git 边界、测试与门禁、规范一致性、工具脚本跨平台、架构原则、纪要 / Spec 质量、调用路径与集成一致性、参考项目对照、WC3 规则编号与规则文档同步、P24 视口不退化。
- **仍保留规格层阻塞 1 项（已裁决：保持规格锁定、另立 change，不放行规格解锁）**：帧 0 `MAX_OPENING_PAYLOAD=1175` 与真 Echo Isles `payload=3914` 冲突，`design.md:34,82` 与 `specs/lockstep-networking/spec.md:131,140` 明确「超限失败、不分片」，属与 Q3 验收线冲突，已裁决：保持规格锁定、另立 change（P6）、不放行规格解锁，真数据验收与规格修订由人另立 change 拍板后再做；`DEFAULT_STARTUP_DEADLINE_TICKS=90` ≈ 3 s 属实现可调参数，调大不解决预算冲突。该项不因 `blocker = 0` 而消失、不静默改规则。
- **residual 7 项要点（按 critic 报告登记，如实留痕、不冒充已清理）**：`tools/lan_smoke.py` 为 p23 遗留的未跟踪临时脚本、调用普通 Relay 且无 `--melee`，明确排除本轮提交；`openspec/config.yaml` 与 ADR 0003 修订记录中「当前 12 / 保持 17」属既有滞后描述、非本轮引入；参考项目锚基于 `docs/references/UPSTREAM.md` 固定提交，后续核验用 `git show <fixed-commit>:<path>`；其余项按 critic 报告如实登记、不擅自清理或扩范围。
- **B1 修复与验红证据**：`crates/w3-net/examples/lockstep_client.rs:167-205`（成功 `report_checksum` 后 `confirm_applied`，失败 `fail_apply` → `recover_apply` / `terminate_apply`，与 `w3-client/src/net_driver.rs::consume_ready_frames` 同口径）；`crates/w3-relay/tests/network_faults.rs`（10 处）、`two_clients.rs:351-352`、`ai_lockstep_match.rs:574-583` 补齐确认；`melee_session.rs` 批次 2 已覆盖；`ai_lockstep_match.rs:683,689` 重建新 `RtsMatch` 不经 `ClientSession`、无需确认。新回归 `crates/w3-net/src/session_tests.rs:302-365` `ordinary_entry_resync_starts_at_first_unapplied_frame`：断言补发从首个未成功应用帧（2）、不重复已应用帧、`cursor.next_frame==2`、`scheduler.next_applied_frame()==Some(2)`。`CODEBUDDY.md §5` 形态② A-B 改坏验红（去掉 `confirm_applied` → `session_tests.rs:322` FAILED，`0 passed; 1 failed`；恢复后 `1 passed`）已由 net-owner 实跑、补丁恢复。
- **独立测试范围（critic 最终口径，已执行）**：`cargo test --workspace` 113 个 test result 全绿、`cargo test -p w3-core --test determinism` 31 passed、`cargo test -p w3-net` 138 passed、`cargo test -p w3-relay` 65 项、`cargo fmt --all -- --check`、`python tools/check_encoding.py` 715 文件、`python tools/check_source_conventions.py` 279 Rust、`python tools/check_code_budget.py` 零超限、`cargo check --workspace --all-targets`、`cargo check -p w3-net --examples`、`openspec validate --strict` valid（3 INFO 为 P23 未归档）、`python tools/verify_all.py --fingerprint p25-lan-seat-ownership` 一致、`python tools/verify_all.py` 四项结构门禁 OK、`python tools/verify_all.py` 45 passed / 0 failed（唯一整体 FAILED 为既有 HEAD `bb3d0a72` 缺 Conventional Commits 前缀，critic 判定不构成本轮 blocker，本轮本地中文提交后应转绿）；CPU 合成端到端以同工作区 dev-dep `w3-relay` 为测试夹具（`crates/w3-client/Cargo.toml:52-54`），非生产依赖、无 crate 环。
- **独立测试限制（不冒充人工验收）**：3.4 真 Echo Isles 同机双窗口 / 真人对 AI 自测未通过（两阻塞见「## 人工验收与已知限制」）、无权威观测帧 / 位置；跨机 LAN / 完整一局 / 像素 / 视觉对齐 / 跨平台确定性一律「未执行 / 待人工」；`w3-render --test gpu_headless` 全量并行一次偶发失败属环境波动（已知限制、非回归）；真实地图中立胜负遗留不静默修正；golden hash 未做新平台逐字节比对、不得表述为跨平台确定性已达成；P23 未归档依赖；push / CI 双平台 / archive 归人工（`CODEBUDDY.md §4`）；不把 CPU 回归冒充人工验收，归档、规格解锁与 3.4 通过一类结论均不属于本补登记范围。

## 规格门

- status: approved
- fingerprint: f9818d5b2d1731e09650af215eaf6c30e56bc8d3bab5f5243b3180bea07570f1
- approved_by: 用户（2026-12-06 会话，经 AskUserQuestion 拍板「批准规格门（推荐）」+「各端重算+同步规则（推荐）」+「确认提案边界（推荐）」）
- date: 2026-12-06
- reason: `critic` 规格门只读审查 `blocker = 0`、建议批准；`openspec validate p25-lan-seat-ownership --strict --json` valid:true、0 ERROR / 0 WARNING（3 INFO 为 P23 未归档的已知依赖）；`reference-researcher` 参考对照已核（`design.md` 的「## 参考项目对照」T1/T5/T6 命中、T4 补核语义、T7 交叉对照，参考缺口已按 Q1/Q2/Q3 回到人拍板、未臆造）；四件套指纹 `f9818d5b2…` 实算无漂移。批准记录由用户在 2026-12-06 `AskUserQuestion` 明确拍板三项后由 `spec-steward` 回填，AI 未 self-approve、不拿沉默当授权（`tools/verify_all.py::spec_gate_check()`）。Q1–Q3 裁决见 P3–P5；批准不等于实现态已同步或玩法已实现，规则条文口径同步由 docs-owner 单独落定、实现态留痕按 §14 第 5 条收尾补。
