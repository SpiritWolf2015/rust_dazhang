# 决策纪要 — referee-dual-ai-full-completion-milestone（伞 change 总纲）

## 拍板决策

- **P1 用户 2027-01-01 明确拍板实现裁判观战 + 双令人发狂 AI + 随机种族并沿用伞 change 方法**（锚：本会话用户消息「按上一轮的方式新建总 change 开始实现，不要停，直到做完为止」，承接上一条「你现在在vm跑一次war3里的局域网建房间房主玩家选择是裁判位，然后新加2个令人发狂的电脑进行对战，EI地图，2个AI电脑都选随机种族」；`CODEBUDDY.md §8 / §9`）：本 change 定位为**子 change 总纲 / 伞 change**，只定义剩余功能分解、十类子 change 序列、每批验收判据、归档条件与进度跟踪口径；由子 change 逐个实施、最后归档总 change。业务规则 `R12.7` / `R12.2` / `R12.4` / `R10.5`，1.0 范围 `S1`；ADR 0002 / 0004 / 0005。**被否备选**：① 一次改完不建 change → 否，代码预算 / 规格锁定 / 逐批验收不允许且用户明确要总 change 序列；② 只写一条回归就 Complete → 否，用户此前已明确纠正过该定位；③ AI 代签人工验收 → 否，`CODEBUDDY.md §10` 人工独占。
- **P2 协议与权威态走三版本号 29→30 全套**（锚：本 change `design.md` D2；`crates/w3-net/src/melee.rs:81-92`、`crates/w3-core/src/gameplay.rs:1800-1832`、`crates/w3-core/src/snapshot.rs:147-153,288`；`CODEBUDDY.md §5`；ADR 0002 §6-8 / ADR 0005）：`MeleeConfig::new(0)` 扩 `[Ai, Ai]` 改变 Welcome 描述符合法值域、`AiState` 由零或一个目标扩为多目标改变权威运行态集合，MUST 走 `PROTOCOL_VERSION` / `SNAPSHOT_VERSION` / `SIM_VERSION` 29→30、旧版本显式拒绝、golden hash 连跑两次实跑重取、反向验证改坏验红；新增字段同步进哈希 / 快照 / 恢复 / `first_difference()` 四处。**被否备选**：① 复用 `pending_tasks` 键段避开 bump → 否，挤占 `JASS_TASK_KEY_BASE` / `AI_CAST_TASK_KEY_BASE` 且协议值域仍变；② 第二 AI 目标塞冻结定义只读派生 → 否，`SetAi` 目标属权威运行态。
- **P3 裁判只读与决策源唯一**（锚：本 change `design.md` D3；`openspec/specs/ai-player-lockstep/spec.md:7-20`、`WC3-MELEE-RULES.md:61` 2026-12-06 拍板记录）：房主裁判位不占权威席 / 不绑定本席 / 不提交输入，只经既有帧流只读消费；两个 AI 席位由冻结开局批两条 `SetAi` 指定，决策由 `w3-core` 既有 `run_ai` 各端确定性重算，MUST NOT 注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源或随机流。
- **P4 房间难度与随机种族按冻结输入同源派生**（锚：本 change `design.md` D4；`crates/w3-client/src/menu/session.rs:351-402`、`crates/w3-client/src/menu/state.rs:127-134,864`；ADR 0004）：`RoomSlot` 增三档难度（与 `w3_core::AiDifficulty` 同口径，双 AI 共用全对局难度档），`Race::Random` 会话码 5，实际种族由冻结 seed + 席位号纯整数确定性派生、各端同源、不新增随机流；数值真值 `[待核]` 运行时读本机合法导出表。

## 承重约束

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 用户本轮指令为明确拍板记载、不拿沉默当授权 | 本会话 2027-01-01 用户消息；`CODEBUDDY.md §8 / §9` |
| C2 | 总纲只编排、不写 Rust；子 change 2 MUST 以 `## MODIFIED Requirements` 就地更新主 spec「零或一个 AI 目标 / v18」为多目标 / v30，不得只 ADDED 让 spec 与实现相悖 | `openspec/specs/ai-player-lockstep/spec.md:22-24`；`CODEBUDDY.md §8`；本 change `proposal.md:32` / `tasks.md:9,21`、子 change `ai-multi-target-authority` 承接 Scenario；规格门 critic B1 |
| C3 | 三版本号 29→30 全套、golden hash 重取、反向验证改坏验红；新增权威字段四处同步 | `CODEBUDDY.md §5`；ADR 0002；本 change `design.md` D2 |
| C4 | AI 决策不进联机 `CommandBatch`、不新增第二套随机流、无旁路写权威状态；裁判只读 | `WC3-MELEE-RULES.md` §0.3 T5 / `R12.7`；`openspec/specs/ai-player-lockstep/spec.md:7-20` |
| C5 | 参考优先级 `openwar3` 高于 `W3AndroidEngine`，业务规则唯一权威仍是 `WC3-MELEE-RULES.md` | `docs/references/UPSTREAM.md:98,101-104,122-128` 矩阵 T1 / T4 / T5 / T6 / T7 与「参考优先级」；本 change `design.md`「## 参考项目对照」 |
| C6 | 全部子 change 归档 + 总纲 tasks 全勾 + EI 实跑证据 + 人工清单由人工 / VM 给结论后才归档总 change | `CODEBUDDY.md:120-131`；本 change `specs/ai-player-lockstep/spec.md` 归档条件 Scenario |
| C7 | 真窗口人工验收 / CI 双平台 / 双平台 golden hash 比对一律「待人工 / 待 VM」，CPU 回归不得冒充「规则已完整实现 / 已人工验收」 | `CODEBUDDY.md:52-56`；`docs/references/WC3-MELEE-RULES.md` §13.7 |
| C8 | 只读参考、不复制代码、不引入依赖 / 子模块；`W3AndroidEngine` AGPLv3 只作补充 | ADR 0001 2026-12-26 复核记录；`docs/references/UPSTREAM.md:88,127` |
| C9 | 随机种族由冻结 seed + 席位确定性派生、各端同源、不新增随机流；难度沿用 `0xA1`+码段口径 | 本 change `design.md` D4；ADR 0002 / 0004；上一轮子 change `ai-difficulty-injection` |

## 被否方向台账

- **R1 权威侧计算 AI、命令注入 lockstep 帧流、其余端重放**：否，`WC3-MELEE-RULES.md` §0.3 T5 已拍板「各端重算 + 同步规则」。
- **R2 复用 `AiState.pending_tasks` 键段或冻结定义编码第二 AI 目标以避开三版本号 bump**：否，见 P2 被否备选。
- **R3 裁判客户端占一个 `Human` 席并空输入**：否，与「房主不参战」不符且改变席位表。
- **R4 随机种族由各端本地 RNG 或墙钟决定**：否，两端不同源即内容身份不一致；`openwar3` 浮点 `StaggerSleep` 不借鉴。
- **R5 把 `ObserverMode::Referees` 仅当 4 字节选项码而不接只读消费**：否，用户明确要「裁判位」形态。

## 待确认项

- **【待确认】数值真值 `[待核]`**：三档倍率 / 波次帧 / 四族阈值仍按 ADR 0004 运行时注入，由 `content-owner` + 人工以本机合法导出表核对后给结论，AI 不代签。
- **【待确认】各席不同难度档**：本批双 AI 共用全对局难度档（房间两个槽位都设「令人发狂」），按席位独立难度留后续扩展，不静默放宽；由人工按 `WC3-MELEE-RULES.md` 的 `R-x.y` 与本机合法导出表拍板后由 `spec-steward` 落后续 change 消项。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x` 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律待人工 / VM；`WC3-MELEE-RULES.md` 附录覆盖判定升级属人工拍板。

## 停止条件（追加阶段 / 归档前）

- 十个子 change 全部归档并合并主 specs、总纲 tasks §1 / §2 / §3 全勾。
- 双 AI CPU 回归、`cargo test -p w3-core --test determinism`、`cargo fmt --all -- --check`、三个知识库门禁与 `python3 tools/scripts/verify_all.py` 全绿；EI 地图房间路径实跑一局的日志证据齐全。
- 三类文档同步结论逐批齐全；人工清单如实标注、AI 不代签；`WC3-MELEE-RULES.md` 附录覆盖判定升级由人工拍板。

## 规则文档同步

- 本批为总纲成文，不新增玩法实现：**无需同步** `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 附录「规则 → 实现覆盖对照」（依据：本 change 只写 `openspec/changes/referee-dual-ai-full-completion-milestone/` 四件套与 `decision-memo.md`，不改条文、不改实现状态、不改参考项目数量）。结论由 `tools/scripts/verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核；各子 change 按 `CODEBUDDY.md §9`「规则文档同步」正式规则各自给出结论。

## 移植文档同步

- 本批**未触及** `docs/porting/**`，按 `openspec/config.yaml` 的 `rules.tasks` 豁免口径「未触及 / 未同步写明依据」登记；各子 change 按上游 token 经 `port-doc-syncer` 完成移植文档契约与同步。

## 源码分析同步

- 本批总纲不写 Rust 源码（`proposal.md`「## Impact」/ C2），`design.md` 内 `crates/...` 仅为证据锚；`verify_all.py::analysis_doc_sync_check()` 因 design 引用 `crates/` 判为实现型、要求本小节非空，故结论为「本批无需落盘 + 依据」而非豁免口径；各子 change 实现后按 `docs/analysis/00-索引.md` 的 `F:` owner 映射各自完成源码分析同步结论，`verify_all.py::analysis_doc_sync_check()` 做结构门禁。

## 规格门

- status: approved
- fingerprint: ab02f02ad65e3c783edcc9987cd6a4a292966d185f491eb723b95fee8c7e6f8c
- approved_by: 用户（2027-01-01 本会话明确指令「按上一轮的方式新建总 change 开始实现，不要停，直到做完为止」，以本轮指令为明确方向拍板记载；四件套按 `CODEBUDDY.md §8` 同一轮成文并同步回查，人工清单如实标注与 `verify_all.py` 门禁不可省）
- date: 2027-01-01
- reason: 用户本轮指令为明确方向拍板记载、不拿沉默当授权；`reference-researcher` 的 T1 / T4 / T5 / T6 / T7 参考对照报告结论落进 `design.md`「## 参考项目对照」K1–K9；子 change 实施与人工验收仍待后续批次。
- 规格门修订记录（2027-01-01）：按 `reference-researcher` 报告与 `critic` 规格门报告的核对，补命中 T6、补 `vera20k` / `godot_warcraft3` / `W3AndroidEngine` 固定提交行号锚，把 K4「随机种族参考项目无答案」更正为「参考项目已给一次派生 / 已解析跨线机制锚（K6 / K8），只有本项目 `seed` + 席位具体算法属参考缺口」，并给 K2 补 `openwar3/docs/melee-ai.md:509-526` 与 `src/game/rts.ts:1215-1232` 锚、显式不借 host-authoritative + 20 Hz delta snapshot；四件套按 `CODEBUDDY.md §8` 同步回查后重算指纹并回填，批准依据不变。
- 规格门重审修订记录（2027-01-01）：按 `critic` 规格门报告（1 blocker + 10 residual）修 **B1**（proposal / spec「子 change 逐个承接」Scenario / tasks 2.2·3.1 / memo C2 同步要求「子 change 2 MUST 以 `## MODIFIED Requirements` 就地更新主 spec `ai-player-lockstep` 的『零或一个目标 / v18』为多目标 / v30」，`spec-steward` 已在 `ai-multi-target-authority` delta 落 MODIFIED + ADDED）；修 **R1**（锚 `gameplay.rs:1820-1838` / `lan_launch.rs:299-303`）、**R2**（spec / C5 补 T6）、**R3**（D5 补 ADR 0002 影响 / 备选 / 架构原则与「分层依赖」条）、**R5**（C5 / C6 / C7 补 `file:line` 锚）、**R6**（源码分析同步改为「本批无需落盘 + 依据」，说明 `analysis_doc_sync_check()` 因 design 引用 `crates/` 判为实现型）、**R7**（proposal / spec / D5 补 `R12.5` 与 `R10.5` 裁判只读消费边界）、**R8**（参考对照改 `[已核]` + `路径:行号` 口径、待确认项②补「谁用什么怎么消」）、**R9**（子 change 承接 Scenario 挂 `tasks.md` 3.1 验收落点）。四份按 §8 同步回查、重算指纹并回填，批准依据不变。
- 规格门复审第 2 轮修订记录（2027-01-01）：按 `critic` 复审 B2 修两处批量替换造成的反引号剥离——`decision-memo.md` C2 证据锚列恢复 `openspec/specs/ai-player-lockstep/spec.md:22-24` / `CODEBUDDY.md §8` / `proposal.md:32` / `tasks.md:9,21` 与 `## MODIFIED Requirements` 关键字，`specs/ai-player-lockstep/spec.md`「子 change 逐个承接」Scenario 删去重复且损坏的半句；重算指纹 `ab02f02ad65e3c783edcc9987cd6a4a292966d185f491eb723b95fee8c7e6f8c` 并回填，`openspec validate --all` 与 Python 四项复核通过，批准依据不变。

## 验证记录

- **总纲成文**：`openspec validate referee-dual-ai-full-completion-milestone` → valid；`verify_all.py` 的规格门指纹与「## 规格门」一致；编码 / 源码约定 / 代码预算 / 提交信息、三个知识库门禁与 `verify_all.py` 的 Python 部分（决策纪要 / 规格门 / 规则文档同步 / 源码分析同步）通过。
- **进度登记**：十类子 change 的完成情况由 `tasks.md` §2 逐项勾选、`docs/roadmap/1.0-gameplay-milestones.md` §8 追加历期登记；未完成项一律保持未勾选、不冒充完成。
- **如实登记**：真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签（`CODEBUDDY.md §10`）。
- **总纲收口与归档授权（2027-01-01）**：十个子 change 全部归档并合并主 specs（`ai-player-lockstep` 的「AI 决策状态为权威状态并进入哈希与快照」已由 `ai-multi-target-authority` 以 `## MODIFIED Requirements` 就地更新为多目标 / v30，另新增 10 条 requirements），总纲 `tasks.md` §1 / §2 / §3 全勾；`cargo test --workspace --no-fail-fast`（EXIT=0，169 套件）、`determinism` 35 passed、`cargo fmt --all -- --check`、三个知识库门禁与 `python3 tools/scripts/verify_all.py` → `Verification OK` 全绿。**EI 地图实跑证据**：`lan_smoke.py --windows 0 --computer-difficulty insane --computer-race random` 在 Debian13 VM 跑出 `shape=referee_dual_ai`、`observer joined: token=0 seat=0`、`start_game: joined=0 expected=0`、`referee observer bound: seat=0 human_count=0 scope=read_only`、`ai difficulty injection: difficulty=Some(Insane)`、`races=[Undead, NightElf]`（随机种族冻结 seed 派生）、`melee frame zero sealed: human_count=0 digest=0xe90148facc479f5c`、`window created: 1920x1080`、`opening binding audit passed`，无 panic。**归档授权**：用户 2027-01-01 本会话明确要求「按上一轮的方式新建总 change 开始实现，不要停，直到做完为止」，以本轮指令为明确拍板记载（沿用 `ai-computer-full-completion-milestone` 归档先例）；`WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定升级属人工拍板、未升级并如实登记，三档倍率 / 波次帧 / 四族阈值数值真值仍 `[待核]` 按 ADR 0004 运行时注入，真窗口 `8.x` 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 / macOS · ARM64 · 其它 rustc 版本确定性一律「待人工 / 待 VM」、AI 不代签，CLI 夹具实跑 `session_id=0` 绕过房间会话 / 发现层 / 导出身份校验 / 倒计时 / LoadComplete，CPU 回归与脚本化实跑 MUST NOT 冒充「规则已完整实现 / 已人工验收」。
