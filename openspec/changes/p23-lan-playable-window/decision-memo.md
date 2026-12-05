# 决策纪要 — `p23-lan-playable-window`

> 取料纪律：基于仓库 artifacts 回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产、不含本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。
> 本纪要不在四件套指纹集合内（`tools/verify_all.py:175-195`），改它不触发 `CODEBUDDY.md §8` 规格解锁。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | **真人可玩窗口联机对战无入口**：`ClientApp::new` 生产调用点只有 `examples/melee.rs:132`（p22 本地开发夹具 `MeleeDriver`）与 `examples/playable.rs:214`（合成窗口）；`crates/w3-client/src/net_driver.rs` 的 `NetSessionDriver` 只被 `tests/lockstep.rs` / `tests/rejoin_fallback.rs` 消费，无 example 接线 | `crates/w3-client/examples/` 文件清单；`grep -rn "ClientApp::new" crates/ --include=*.rs`；`crates/w3-client/src/app.rs:5,157` |
| C2 | **唯一推进点与上行契约**：`NetSessionDriver::advance_ticks` 绝不调用 `sim.step()`，只经 `w3_net::apply_frame` 消费 `pop_ready()` 冻结帧；`enqueue` 把普通 / 玩法命令经 `ClientSession::submit_input` 上行同一 `CommandBatch`，MUST NOT 本地静默提交 | `crates/w3-client/src/net_driver.rs:8-31,148-196,231-302`；`crates/w3-net/src/session.rs:94-110`；ADR 0005 §4 |
| C3 | **用户 2026-12-05 会话指令**：上一轮答复指出「真人可玩窗口联机对战（S1 验收线）不能执行」后，用户原话「那你说个啥要我人工验收，继续新建change朝1.0版本继续迭代开发」——即不再把球踢回人工验收，直接以新建 change 把该缺口做成可执行入口；沿用 p22 用户拍板的「完整 OpenSpec」流程口径 | 用户 2026-12-05 会话指令（**仓库外证据 / 人工拍板项**）；`openspec/changes/p22-melee-playable-closure/decision-memo.md` P2；会话记忆 `feedback_speed_scope.md` |
| C4 | **主 spec 已锁定联机 AI 契约**：联机 session 启用 `w3-core` 既有 `run_ai` 作为 AI 席位唯一决策源、AI 决策 MUST NOT 作为独立命令注入联机 `CommandBatch`、帧流只承载真人命令；各端以相同开局冻结定义与相同外部命令流构造 `RtsMatch` | `openspec/specs/ai-player-lockstep/spec.md:8-20,50-62,99`；`openspec/specs/lockstep-networking/spec.md:12` |
| C5 | **跨机 UDP 绑定是硬缺口**：`lockstep_client.rs` 把客户端 socket 硬编码 `UdpTransport::bind("127.0.0.1:0")`，只能本机 loopback 三终端；relay bin 已支持 `<bind-address>` 参数化 | `crates/w3-net/examples/lockstep_client.rs:1-14,125-126`；`crates/w3-relay/src/main.rs:3-4,15-24`；`crates/w3-net/src/transport.rs:36-46,54-62` |
| C6 | **线格式 / 版本契约**：只传输入命令不传状态、`PROTOCOL_VERSION = 17`、版本不匹配 `Packet::decode` 返回 `VersionMismatch` / relay 回 `Reject`、客户端与 relay 同步发布 | `crates/w3-net/src/packet.rs:85`；`crates/w3-relay/src/lib.rs:157-176,392-409`；ADR 0005 §3-4 |
| C7 | **冻结定义与内容身份**：`w3_app::inject_map_with_definitions` 产出 `StaticWorld` / `FrozenDefinitions` / `injection.content_hash`（`combine_content_hash`）；`NetSessionDriver::new` 当前用 `RtsMatch::create_with_world`（无定义），联机窗口须新增带 `create_with_definitions` 的装配入口；三版本号 17、golden hash `0xdefcd1bb1abd39b1`、无新增权威状态字段 | `crates/w3-app/src/inject.rs:1304-1313,1319-1335`；`crates/w3-client/src/net_driver.rs:67-89`；`crates/w3-core/src/snapshot.rs:138-139`；`crates/w3-core/src/gameplay.rs:1127,1132` |
| C8 | **回放 / 规则基线**：`w3_app::save_replay` / `load_replay` 已有；1.0 范围 S1 局域网联机对战（含真人 VS AI）、S2 回放，R12.1 / R12.2 / R12.4 / R12.7 / R11.1 / R11.4；`w3-core` 零改动、三版本号 17、golden hash 不变 | `crates/w3-app/src/replay.rs:90,99,121,180,186`；`docs/references/WC3-MELEE-RULES.md:25-26,245-251,235,318`；ADR 0002 §6-8 |
| C9 | **D3 口径差如实登记、不当阻塞**：`WC3-MELEE-RULES.md:59`（§0.3 T5「待确认」）与 `:251`（R12.7「2026-11-29 已拍板」）不一致，且 R12.7「命令注入 lockstep 帧流」与 `lockstep-networking/spec.md:12` 措辞张力。本 change 按**主 spec 已锁定契约**（C4）落地联机窗口，边界不依赖口径裁决、不静默改规则；口径本身交人拍板（§14 第 2 条） | `docs/references/WC3-MELEE-RULES.md:32,59,251`；`openspec/specs/lockstep-networking/spec.md:12`；p22 `decision-memo.md` 待确认项 D3；会话记忆 `feedback_speed_and_no_false_blockers.md` |
| C10 | **确定性 / 资产 / 编码基线**：`w3-core` / `w3-app` / `w3-net` / `w3-relay` 零改动；真实导出数据留玩家本机、不入库（ADR 0001）；表现层 `entity_defs` / 动态模型绑定 MUST NOT 进权威状态 / 哈希 / 快照（ADR 0002 §5 / R10.5）；R1 可移动性、R1.4 分层过滤、R12.4 回放确定性；所有文件 UTF-8 无 BOM / LF、源码注释中文、日志英文、提交信息中文描述 | `CODEBUDDY.md §2/§3/§5/§6`；`config.toml.example`；`openspec/config.yaml:42-48` 硬红线 |

## 拍板决策（含被否备选与理由）

- **P1 用户拍板方向「联机可玩窗口（S1 验收线）」**（用户 2026-12-05 会话指令，C3）：把 `NetSessionDriver` 接进 `ClientApp` 开真人可玩窗口、参数化 UDP 绑定支持跨机 LAN、接真实导出 FNV 定义、开局冻结命令夹具经 relay 帧流同步、启用 `run_ai` AI 席位、可保存 / 加载回放，使「人工联机对战测试」真正可执行。锚：C1/C3/C5。被否：① 继续只给人工验收清单而不补入口（用户本轮明确否定）；② 转做 S3–S6 四族 / 道具 / 野怪 / 中立建筑（不是本轮指出的缺口）；③ 只做 CPU 层网络回归（已有 `w3-relay/tests/**`，不解决真人窗口）。
- **P2 流程口径「完整 OpenSpec」**（沿用 p22 用户 `AskUserQuestion` 拍板 + 本轮「继续新建change」）：新建 change → 四件套 + 决策纪要 + 参考对照 → 规格门 `critic` + 人拍板 → 分批 apply → 代码门；AI 不 self-approve、不拿沉默当授权。锚：C3 / `CODEBUDDY.md §8/§9` / `feedback_speed_scope.md`。被否：1.0 砍流程加速（省略规格门 / 多轮 critic / 合并批次）。
- **P3 联机 AI 席位走 `run_ai`、不注入 `AiScript`**（主 spec 已拍板契约，非新增拍板，由 C4 直接支撑）：`SetAi{enabled:true}` 进冻结开局命令夹具，`AiScript` 外部帧冻结脚本只留在本地夹具 `melee.rs`，不做双模式。锚：C4 / `ai-player-lockstep/spec.md:17-20,96-99`。被否：把 p22 的 `AiScript` 经 relay 广播注入联机（主 spec 明确「显式失败或不被接受」）。
- **P4 开局命令夹具经 `submit_input` 上行、参数化 UDP 绑定**（方案推荐，范围边界由 C2/C5 支撑、非新增拍板）：`injection.spawn_commands` 与 `SetAi` 经 `ClientSession::submit_input` 上行同一 `CommandBatch`，各端 `apply_frame` 唯一推进；`UdpTransport::bind` 地址由命令行提供。锚：C2/C5。被否：本地静默提交开局命令（破坏两端命令流一致性）。

## 被否方向台账

> 本台账只收**方向级**否决；各 D 的**实现级**备选见 `design.md` 各决策的 alternatives，不在此逐条重复（p22 `critic` 规格门 R4）。

- **V1 复用 `lockstep_client.rs` 回环硬编码冒充跨机联机** → C5 为前提；只能本机 loopback 演示、不满足 S1 局域网联机对战（R12.1）。若后续独立 change 完成跨机绑定与真窗口接线，可整体重估。
- **V2 把 `AiScript` 外部命令送进联机帧流 / 做「双模式可切换」** → p10 被否台账 R1/R2（`ai-player-lockstep/spec.md:17-20`）已明确「显式失败或不被接受」；C4 为前提。
- **V3 本地静默 `submit_command` / `submit_gameplay_command` 提交开局 Spawn / SetAi** → C2 / ADR 0005 §4 为前提，会破坏两端 `CommandBatch` 一致性导致 desync。
- **V4 改 `w3-core` / `w3-app` / `w3-net` / `w3-relay` 或 bump 三版本号** → C6/C7/C10 零改动红线；本 change 只在 `w3-client` 装配层与 example 接线。
- **V5 把 D3 口径差未裁决当成「不能实现联机玩法」的理由** → C9 / 会话记忆 `feedback_speed_and_no_false_blockers.md` 为前提；主 spec 契约已锁定，本 change 边界不依赖裁决、不当挡箭牌。

## 待确认项（如实标注，不冒充已拍板）

- **规格门批准记录** → 「## 规格门」保持 `status: pending`，由人在 `critic` 规格门报告后拍板回填 `approved` + 四件套指纹 + `approved_by` + `date`；AI 未 self-approve、不拿沉默当授权（`CODEBUDDY.md §8/§9`）。**拍板前不得开工**（`tasks.md` 抬头）。
- **D3 口径差（AI × lockstep 接合）** → C9 已如实登记：主 spec 契约与 R12.7 拍板结论并非已统一口径、联机侧口径仍未裁决、本 change 边界不依赖该裁决，张力交规格门 / 人拍板、不自行解读、不改规则条文（§14 第 2 条）。
- **联机窗口 `entity_defs` / 动态模型绑定派生口径** → 联机窗口启动时 `read_view()` 为空（帧流未推进），p22 `ClosureLayout::derive` 依赖提交 Spawn 后读回视图，不能直接复用；本 change 拟沿用既有表现层显式回退、或开局首帧后运行时注入，不预测 `EntityId`、不硬编码合成开局 ID（design D6 诚实边界）。具体口径由 apply 阶段 CPU 回归实证，若判需调整回到人拍板、注明日期与依据。**收口（2026-12-05）**：apply 已实证沿用既有显式回退、启动期不预派生 `entity_defs`、不预测 `EntityId`，登记为已知限制、无需拍板、不静默改 `ClientApp` 契约（`critic` 代码门 residual 5）。
- **回放接线口径** → `w3_app::save_replay` / `load_replay` 已有；联机命令真值源应取自 `ClientSession` / relay 帧流、MUST NOT 新建第二份命令序列。若接线需触碰 `w3-net` / `w3-relay`，按 C10 零改动红线回到人拍板或登记为已知限制。
- **规则文档同步结论** → 规格门预置「倾向需同步」（本 change 明显构成 S1 / R12 / R11 的实现态增量），以 `tasks.md` 4.3 收尾复核为准；若判需同步须按 §14 第 2 条回到人拍板、注明日期与依据。
- **真窗口 / 跨机 LAN / 打完一局 1v1 Melee 人工验收** → 一律「未执行 / 待人工」，CPU 回归与离屏截图 MUST NOT 冒充（p13 8.x / `WC3-MELEE-RULES.md` §14 第 5 条）。
- **push / CI 双平台 / 归档** → 归人工，不标通过（`CODEBUDDY.md §4`）。

## 停止条件（追加阶段 / 归档前）

1. 承重约束 C1–C10 逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；规格门批准由用户拍板、AI 未 self-approve。
3. 不以「预设问题问完」「问了 N 轮」当收敛；批准由用户拍板、不拿沉默当授权。
4. 联机可玩窗口接线 + CPU 回归（含形态①改坏验红）+ 全量门禁 + 本地中文提交完成，`critic` 代码门 `blocker = 0`。
5. 不把「CPU 回归全绿」写成「真窗口 / 跨机 LAN / 打完一局已验收」；不把「design 引用 `R-x.y`」冒充「规则已实现」；不声称跨平台确定性达成。

## 规则文档同步

- **收尾复核结论（tasks 4.3，2026-12-05；规格门预置「倾向需同步」已确认）**：**判需同步且已同步** `docs/references/WC3-MELEE-RULES.md`。判据：不以「未改条文」一律判无需同步——本 change 把 `NetSessionDriver` 接进真人可玩窗口、参数化跨机 UDP 入口、开局冻结命令夹具与 `run_ai` AI 席位、回放与 CPU 闭环回归落地，构成 S1 / R12（R12.1 / R12.2 / R12.4 / R12.7）/ R11（R11.1 / R11.4）/ S2 的**实现态增量**，按 §14 第 5 条与附录三态判定应在对应覆盖行末列留痕。已在附录 R11（`:411`）/ R12（`:412`）覆盖行末列**闭合 `|` 之内**追加 `；2026-12-05 ...` 留痕、在 §15（`:487`）追加 1 行「联机可玩窗口实现状态」；字节级 `Path.write_bytes` 写入，复核 `prefix_unchanged=True` / `suffix_in_last_cell=True` / `only_one_new_line=True`、`pipe_count=6` / `ends_with_pipe=True`、`git diff --numstat` = 3 insertions / 2 deletions、`python tools/check_encoding.py` → 679 text files OK（避免 p22 代码门 B1 的「留痕落在闭合 `|` 之外」复发）。R11 保持「已落地」（既有能力登记）、R12 保持「部分落地」，CPU 回归与代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」；真窗口 8.x 人工清单「未执行 / 待人工」、跨机 LAN / 打完一局 1v1 Melee 人工验收归人工、不标通过。
- **同步范围（严格最小）**：MUST NOT 改任何 `R-x.y` 条文 / `[已核]` / `[取舍]` / `[待核]` 状态标记 / 编号、不改 §13.7 现状、不改参考项目数量（仍五个）；四件套 `design.md` 引用 `R1.4` / `R10.5` / `R11.1` / `R11.4` / `R12.1` / `R12.2` / `R12.4` / `R12.7` / `R13.1` 只作**需求依据**（`CODEBUDDY.md §9` / 附录三态判定）。上述末列留痕与 §15 行是 §14 第 5 条已固化的机械同步、不修订任何规则条文、不新开拍板；**D3 口径差**（§0.3 T5「待确认」vs R12.7「已拍板」、R12.7 ↔ `lockstep-networking/spec.md:12` 措辞张力）按 §14 第 2 条**回到人拍板**、本 change 不裁决、不静默改规则，仍留待确认项（`critic` 规格门 R3 拍板注意事项）。
- **如实遗留**：真实导出数据的中立席位 12 会进 `gameplay.players`，使 `resolve_victory` 的 `active.len()==1` 判据不成立；CPU 闭环 fixture 把金矿登记在 AI 席位规避、该口径差登记为已知限制，MUST NOT 静默改 `w3-core`（附录 R11 行末列已留痕）。
- 结构门禁：`tools/verify_all.py::rule_doc_sync_check()` 仅对过规格门 `status: approved` 且 `design.md` 含 `R\d+` 的玩法 change 校验本小节存在且非空；本 change 已按 C10 引用规则编号，`status` 拍板后为 `approved`，本小节保持非空。语义真实性由 `critic` 清单第 13 项复核，机械门禁只校验结构、不冒充语义验证。

## 规格门

- status: approved
- fingerprint: c10c3eb4ae2164d4c1edff2a1d83a9de3213040732f945695351447fd8529b38
- approved_by: 用户（2026-12-05 会话，经 `AskUserQuestion` 拍板「批准规格门（推荐）」+「确认边界并连续 apply（推荐）」）
- date: 2026-12-05
- reason: 四件套成文 + `reference-researcher` 参考对照报告 + 两轮 `critic` 规格门复审（最终 `blocker = 0`、`residual = 6`）已完成；第 1 轮 B1「`#### Scenario:` 无可执行验证、tasks 漏承接」已按 §8 同步修订四件套与纪要（tasks 3.4 CPU 断言与形态①、4.6 人工命令交付），第 2 轮只复审改过部分、确认 B1 / R1 / R2 消除、无新引入 blocker，`openspec validate --strict` valid、编码 673 files OK、四件套指纹 `c10c3eb4…` 实算无漂移、`tasks.md` 19 项全 `[ ]` 未 apply 代码。批准记录由用户回填，AI 未 self-approve、不拿沉默当授权（`tools/verify_all.py::spec_gate_check()`）。**批准范围仅为本 change 边界**：`WC3-MELEE-RULES.md:59`（§0.3 T5「待确认」）与 `:251`（R12.7「已拍板」）口径差、以及 R12.7 ↔ `lockstep-networking/spec.md:12` 措辞张力**本身仍待裁决**，不因本次批准被裁定、不静默改规则条文（§14 第 2 条 / `critic` 规格门 R3）；本 change 边界按 `ai-player-lockstep` 主 spec 契约表述且不依赖该裁决。批准前 `spec gate: invalid spec gate status 'pending'` 属 fail-closed 预期信号、非文档缺陷。

## 实施证据

> 本小节标题不以 `规格门` / `规则文档同步` / `承重约束` / `拍板决策` / `待确认项` / `省略说明` 任一门禁前缀开头，不遮蔽 `memo_section_body()` 的首个匹配（`p21` B1 / 成文修订台账命名约束）。纪要不在四件套指纹集合内。

- **规格门批准与成文提交**：`AskUserQuestion` 2026-12-05 用户拍板「批准规格门（推荐）」+「确认边界并连续 apply（推荐）」；回填 `status: approved` / `fingerprint: c10c3eb4…` / `approved_by` / `date: 2026-12-05`；`CARGO_BUILD_JOBS=1 python tools/verify_all.py` → `[check] spec gate OK`、`[check] rule doc sync OK`、`[check] decision memo OK`、`Verification OK`；本地中文提交 `de5ff9c docs: 新建 p23 联机可玩窗口规格并通过规格门`（10 files / 387 insertions）。
- **组 1（`455b846`）**：`net_driver.rs` 新增 `with_definitions(seed, content_hash, world, defs, session)`（内部 `RtsMatch::create_with_definitions`）、`net_driver_tests.rs` 3 个零资产回归（双实例身份一致、`new` 零退化、形态①三种缺陷态）；源码级 A-B 改坏验红：临时把 `create_with_definitions` 改回 `create_with_world` → `FAILED. 1 passed; 2 failed`、`exit=101`，字节级恢复后 `3 passed; 0 failed`、`grep -c` 确认恢复为 1 处。门禁：lib 151 passed、编码 674 files OK、源码约定 254 Rust files OK、代码规模零超标。
- **组 2（`decbb21`）**：新增 `melee/lan_setup.rs`（`LanOpening::from_injection` / `uplink` 经 `ClientSession::submit_input` 上行同一 `CommandBatch` / `gameplay_is_only_set_ai` 判据）与 `lan_setup_tests.rs` 3 个回归：`opening_uplink_uses_submit_input_only`（解码 Input 包断言两类命令与夹具一致）、`opening_frame_is_synchronized_across_two_endpoints`（双端点经 `LoopbackBus` 帧流 `apply_frame` 消费开局帧，`applied_trace` 相等、`first_difference()==None`、`snapshot.gameplay.ai.enabled==true`、实体同源）、形态① `defect_state_fails_synchronization_criterion`（只注入一端 / 注入 `AiScript` 风格 `Train` 两缺陷态必红 + 元断言）。门禁：lib 154 passed、编码 676 files OK。
- **组 3（`0647d0a`）**：`net_driver.rs` 新增 `applied_frames: Vec<FrameCommands>` 诊断记录（与 `apply_frame` 同源、不进哈希/快照）与 getter；新增 `examples/lan_melee.rs`（参数 `<bind-address> <relay-addr> <player-id> <map-dir> <defs-dir>`，参数化 `UdpTransport::bind`、`ClientSession::with_timeout`、`NetSessionDriver::with_definitions`、`ClientApp::new` 完整 builder 链、`CommandCatalog::from_definitions`；player 1 用主会话上行开局夹具；启动期空视图不预派生 `entity_defs`、沿用既有回退）；新增 `melee/lan_replay.rs`（`replay_from_driver` 从 `applied_frames` 构造 `Replay`）与 `lan_replay_tests.rs` 5 个回归（回放 encode/decode/save/load 往返 + 逐帧哈希一致、形态①帧号乱序 / 单端注入、一局胜负闭环、参数显式性与静默回退缺陷态）。门禁：`lan_` 9 passed、lib 159 passed、`cargo check -p w3-client --example lan_melee` exit 0、`cargo test --workspace` 全绿、编码 679 files OK。
- **组 3 一局闭环口径**：沿用 p10 `crates/w3-relay/tests/ai_lockstep_match.rs:14-19` 先例——冻结真人命令流（首帧 `Gather` 采集登记席位 → 逐帧 `Attack` 摧毁 AI 席位主城）→ 建筑全毁后在既定点提交既有 `Leave{player:AI_PLAYER}` 结算命令面，由 `leave()` 置 `active=false` 再由 `resolve_victory` 产生唯一胜者（`winner==Some(1)`、`resolved_frame>0`、再推进 10 帧只结算一次）；**不冒充「建筑全毁自动结算」、不采用 `AiScript` 提前认输**。如实遗留：真实导出数据的中立席位 12 会进 `gameplay.players`、使 `active.len()==1` 不成立；CPU fixture 把金矿登记在 AI 席位规避、该口径差登记为已知限制、不静默改内核（附录 R11 行末列已留痕）。
- **组 4 门禁实跑**：`cargo test -p w3-client --test interaction --test melee_loop --test melee_loop_stages --test command_hotkeys --test p8_hud_presentation --test fog_of_war_hud --test gold_mine_assembly --test lockstep --test rejoin_fallback` 全绿（A 组零退化）、lib 159 passed、`cargo fmt --all -- --check`、`cargo test --workspace`、`cargo test -p w3-core --test determinism` 31 passed、`golden_hash` `0xdefcd1bb1abd39b1`、编码 679 files OK、源码约定 259 Rust files OK、代码规模 `over_limit_files=0 over_limit_functions=0`、`verify_all.py --fingerprint` `c10c3eb4…`、全量 `verify_all.py` `Verification OK`。`openspec validate --all` 的 `>500 字 requirement` 类 WARNING 属**存量主 spec**，`validate p23 --strict` 干净无 warning，如实标注、不冒充无告警。四件套指纹与规格门记录一致，未触发 §8 规格解锁。
- **4.6 人工联机对战测试命令与观察项**（仓库内真实可执行入口，非占位）：
  ```
  # 终端 1：relay（帧时钟权威，保持运行；跨机时绑可达地址）
  cargo run -p w3-relay -- 0.0.0.0:9000 2

  # 终端 2：玩家 1（本机 LAN 地址 + relay 可达地址 + 同一份导出目录）
  cargo run -p w3-client --example lan_melee -- 192.168.1.10:0 192.168.1.20:9000 1 <map-dir> <defs-dir>

  # 终端 3（另一台机器）：玩家 2
  cargo run -p w3-client --example lan_melee -- 192.168.1.30:0 192.168.1.20:9000 2 <map-dir> <defs-dir>
  ```
  `<map-dir>` / `<defs-dir>` 与 `config.toml.example` 的 `map_dir` / `slk_dir` 同值（本机导出数据、不入库），两端 MUST 同源；`<bind-address>` 用各自本机 LAN 地址、端口 0 由 OS 分配，`<relay-addr>` 用 relay 所在机器地址。**启动顺序 MUST 按终端 1 → 终端 2（player 1）→ 终端 3（player 2）**：relay lobby 按 `Hello` 顺序分配身份、`Welcome` 覆写 `session.player_id`，先连入的非 player 1 端点会造成 CLI `<player-id>` 与实际身份偏移（`critic` 代码门 residual 2）。观察项：relay `listening: address=... players=2`；两端 `lan match assembled: player_id=... spawns=... content_hash=...` 且 `content_hash` 一致；窗口能开、真实地形 / HUD 可见；两端逐帧 `compute_state_hash()` 与 `first_difference()` 经既有 checksum 交换一致（无 `lockstep frame rejected` / 持续 `frame input timeout`）；真人键鼠命令经 `submit_input` 上行、AI 席位由 `run_ai` 行动；摧毁 AI 席位主城后胜负唯一结算；回放可经 `w3_app::save_replay` / `load_replay` 往返。人工清单：真窗口 / 跨机 LAN / 打完一局 1v1 Melee 一律「未执行 / 待人工」、不标通过；D3 口径差仍待裁决、不因本 change 批准被裁定（R3）；不声称跨平台确定性达成。
- **回放能力边界（`critic` 代码门 residual 1）**：`replay_from_driver` 与 `w3_app::save_replay` / `load_replay` 目前只被 `lan_replay_tests.rs` 消费，`examples/lan_melee.rs` 无真窗口回放触发入口；4.6 观察项「回放可经 `save_replay` / `load_replay` 往返」应理解为装配层 / CPU 能力，真窗口回放 UI / 自动录制属后续或人工，不冒充窗口已具备（参考缺口④ / `ConcordRTS/API.md:308` 同口径）；参数显式性为 `include_str!` 源码级 CPU 断言、真窗口失败分支归人工（residual 3），组 1 A-B 改坏验红输出无法只读复跑、以纪要转述为据（residual 4）。
- **如实边界**：以上均为零资产、CI 可复现的 CPU 回归 + 装配层接线，`w3-core` / `w3-app` / `w3-net` / `w3-relay` 零改动、三版本号 17 与 golden hash 不变；CPU 闭环 MUST NOT 冒充真窗口 / 跨机 LAN / 打完一局 1v1 Melee 人工验收或 S1 验收达成；`applied_frames` 纯表现层诊断、不进权威状态 / 哈希 / 快照；`AiScript` 只留本地夹具 `melee.rs`、不进联机帧流。`critic` 规格门 6 条 residual 中 R8（4.6 证据只走 memo 安全分支、MUST NOT 改 `tasks.md` 正文）、R9（4.6 证据并入 4.4 memo 提交）已遵守；R4（`CODEBUDDY.md:51` / `config.yaml:13,59` 存量「当前 12」漂移）、R7（design 表约 40 处参考锚未逐条打开）留记录交 owner / 人处置。
