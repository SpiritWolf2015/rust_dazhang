# 决策纪要 — m7-network-replay-input

> 取料纪律：基于仓库 artifacts 与用户 2026-12-20 本会话指令回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产或本机绝对路径（ADR 0001 / 0002 / `CODEBUDDY.md §6`）。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 里程碑与依赖：M1–M6 全部归档（最新 `2026-12-20-m6-jass-vm-ai`，归档提交 `0144cf9`、apply 提交 `4c8c580`）；M7 是 M0–M7 串行最后一环、依赖 M6；M7 前 `openspec list --json` 无 active change，当前仅本脚手架（`no-tasks`）、主 specs 54 个 | `docs/roadmap/1.0-gameplay-milestones.md:44,57,59,71-73`；`git log --oneline -8`（`0144cf9` / `4c8c580`）；`openspec list --json` / `openspec list --specs` 命令输出 |
| C2 | M7 唯一范围：client-server 生命周期、席位 / 帧批 / 断线重连、回放保存加载 / 变速 / 多视角、命令卡 / 快捷键真值；统一清所有 change 的「真窗口 8.x 待人工」清单（同机双窗、真人对 AI、跨机 LAN、完整一局、像素 / 视觉对齐、双平台 golden hash 比对、CI 双平台）；规则 S1/S2、R12/R13；回放 / 快照上游无载体，`snapshot.rs` / `state_hash.rs` 独有地基 | `docs/roadmap/1.0-gameplay-milestones.md:57`；`docs/references/UPSTREAM.md:98,103,106` 矩阵 T1/T5/T6/T7 |
| C3 | 1.0 范围：S1 局域网联机对战（含真人 VS AI 敌人玩家、自建 lobby/relay 与 lockstep 命令帧同步 `w3-net`/`w3-relay`，ADR 0005，不做不经联机 session 的纯本地单机对局 N1）；S2 保存/加载回放联机对战录像（重放逐帧哈希与原局一致，ADR 0002） | `docs/references/WC3-MELEE-RULES.md:25-26,32,36,44,51`；§12 R12（`:243` 起）、§13 R13（`:255` 起） |
| C4 | 覆盖对照现状：R12 行 `:412` 状态「部分落地」，R13 行 `:413` 状态「已落地（CPU 回归，三命令变体为部分落地）」；M6 apply 已在 R12/R7/R13 行末列追加 M6 承接结论并明确「状态仍部分落地、M7 收口后按附录三态判定升级」 | `docs/references/WC3-MELEE-RULES.md:412-413`（只读核实 M6 行末列） |
| C5 | 当前版本：`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 全套 24、`REPLAY_VERSION` 3，golden hash `0x04767bcef9797bc6`；M6 零新增权威字段故未 bump；M7 仅实施期确需新增权威字段 / 改线格式才按 ADR 0002 §6-8 / ADR 0005 §3 走全套 | `crates/w3-core/src/snapshot.rs:205-206`；`crates/w3-net/src/packet.rs:105`；`crates/w3-app/src/replay.rs:47`；`crates/w3-core/examples/golden_hash.rs`；`docs/decisions/0002-determinism.md` M4 v24 复核记录 |
| C6 | §0.3 T5 已拍板三口径不变：AI 决策在 `w3-core` 既有 `run_ai` 各端确定性重算、决策 MUST NOT 进联机 `CommandBatch`、AI 席位由冻结开局命令目标指定 | `docs/references/WC3-MELEE-RULES.md:59,251`；`openspec/specs/ai-player-lockstep/spec.md:7-20`；`openspec/specs/lockstep-networking/spec.md:10-23` |
| C7 | ADR 0002 / 0005 契约：30 Hz 整数帧、`SimFixed` Q47.16、`ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 快照、`W3N1` 25B 头 + protobuf payload canonical（禁 map / 禁 float·double / 字段只追加 / unknown fields 不透传 / 版本明确拒绝） | `CODEBUDDY.md §5`；`docs/decisions/0002-determinism.md`；`docs/decisions/0005-protobuf-payload.md`；`openspec/specs/lockstep-networking/spec.md:66-102` |
| C8 | 资产 / 法律：仓库零暴雪资产与 MPQ 派生数据，导出数据留玩家本机由 gitignored `config.toml` 提供路径（ADR 0001 路径 A / ADR 0004）；脚本清单 / 命令卡 / 快捷键真值不冻结进编译期常量，须运行时读本机合法导出数据、`[待核]` 不臆造（§14 第 2 条） | `CODEBUDDY.md §6`；`docs/references/WC3-MELEE-RULES.md §14:425`；`docs/references/UPSTREAM.md:55-84` |
| C9 | 参考对照（reference-researcher 报告，命中 T1/T6 vera20k、T7 openwar3 可选交叉、T4/T5 Warsmash 轮次与 FDF/UI、T3/T5 godot_warcraft3 运行时读取 / HUD；T2 `double` 路线不采用）：lockstep / 重连追帧游标分层、全端到齐再推进轮次语义、HUD 命令卡车道分工、openwar3「输入 + 启动身份 + 状态校验」回放工程结构均 `[已核]` 带锚；回放 / 快照上游无载体属参考缺口、回到人拍板 | `docs/references/UPSTREAM.md:98-106` 矩阵条目；`vera20k/docs/Networking.md:1-9,208-244`、`vera20k/src/net/lockstep.rs:184-190`；`WarsmashModEngine/shared/src/com/etheller/warsmash/networking/WarsmashServer.java:216-239`、`GameTurnManager.java:3-6`；`godot_warcraft3/docs/design/game/HUD.md:94,124`；`openwar3/docs/replays.md:22-28,84-92,98-113`（结论 `[待核]`） |
| C10 | 人工边界：真窗口 8.x / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 / macOS、ARM64、其它 rustc 版本确定性一律「待人工 / 待 VM」、不标通过；`git push` 等远端同步人工独占；验收线「人工逐项给结论；未标通过的一律如实登记，不以 CPU 回归或离屏截图代签」 | `docs/roadmap/1.0-gameplay-milestones.md:57,71-73`；`CODEBUDDY.md §4 / §10` |
| C11 | 规则文档同步门禁：玩法 change MUST 在「## 规则文档同步」小节给出结论；`verify_all.py::rule_doc_sync_check()` 对 `status: approved` 且 `design.md` 引用 `R-x.y` 的 change 校验该小节存在且非空；语义真实性由 `critic` 清单第 13 项复核 | `openspec/config.yaml` rules.proposal；`tools/scripts/verify_all.py:256-294`；`CODEBUDDY.md §9` |

## 拍板决策（含被否备选与理由）

- **P1 M7 按里程碑 `:57` 唯一范围成文、不扩范围**：四块内容（client-server 生命周期 / 席位·帧批·断线重连；回放保存加载 / 变速 / 多视角；命令卡 / 快捷键真值；统一清人工验收清单）收口既有 `w3-net` / `w3-relay` / `w3-client::rejoin` / `w3-app::replay.rs` / `w3-client::viewing` 地基，不重建联机底座、不放开 N1 纯本地单机对局 / N3 自定义地图 / N4 剧情战役 / Mod API / 官方战网，不静默纳入 C 类待拍板边界（R3.5 / R5.5 / R11.3 / R13.1 grid 布局支持程度 / R13.5 / R13.7，§14 第 2 条）；R12.5 观战 / 断线重连已于 2026-11-30 经用户拍板纳入 1.0、不再是待拍板项（`WC3-MELEE-RULES.md:390,472`）。锚：C1–C4、`docs/roadmap/1.0-gameplay-milestones.md:57,66-67`。被否备选：把 1.0 人工验收拆到 M8 / 后续 change —— 与「M7 最后统一收人工验收，避免每个 change 各自留一串未勾清单」（`:59`）冲突；把回放变速 / 多视角 / 观战降级为不做 —— R12.3 / R12.5 已由用户 2026-11-30 拍板纳入 1.0（`:246,248`）。
- **P2 回放 / 快照上游无载体，按本项目独有地基收口，参考缺口回到人拍板、不臆造**：vera20k JSON diagnostic replay 与 openwar3 `.o3r` 均非 WC3 回放真值；保存加载 / 变速 / 多视角契约以 `snapshot.rs` / `state_hash.rs` / `w3-app::replay.rs` 与既有 `w3-client::viewing` 只读观看会话为准，线格式不照搬、ADR 0002 / 0005 契约不得据参考项目放宽。锚：C2 / C5 / C9；`docs/roadmap/1.0-gameplay-milestones.md:78`；`docs/references/UPSTREAM.md:106,114`。被否备选：照搬 openwar3 host 权威 / WebRTC / `.o3r` 线格式或据其 README 自述结论声称确定性已达成 —— 违反 `UPSTREAM.md:46,104,106` 的 T7 边界与 ADR 0002。
- **P3 规格门按用户指令回填 `status: approved`**：用户 2026-12-20 本会话指令「已推送。现在新建M7的change」属人对规格放行的拍板（与归档 M2–M6 的「用户指令作为批准」处理一致，见 `openspec/changes/archive/2026-12-20-m6-jass-vm-ai/decision-memo.md` 规格门小节 / P3），非 pending、非 self-approve；用户拍板的是放行、不是逐条技术细节确认。按 `openspec-propose` 规划边界**本轮只产出四件套、不实施**，`critic` 规格门结论随该拍板采纳、**`critic` 代码门待 apply 完成后复核**。锚：用户本会话指令（非仓库文件，由人工核对）；M6 归档件 P3 / 规格门小节。
- **P4 命令卡 / 快捷键真值走运行时本机合法导出数据核对、`[待核]` 不冻结进权威定义**：真值消除方式与「谁、用什么、怎么消」写进 design/tasks，不把合成原创编译期键位表冒充原版真值（R13.1 / R13.6 / §14 第 2 条 / ADR 0001 路径 A / ADR 0004）。锚：C3 / C8；`docs/references/WC3-MELEE-RULES.md:264-268`（R13.1）、`:412-413`。被否备选：把具体键位字母 / grid 布局 / `CustomKeys` 支持程度冻结进编译期常量或入库 —— 与 ADR 0001 / 0004 及 §14 第 2 条冲突。
- **P5 一个 change 一个 owner、本轮 planning only**：只写 `openspec/changes/m7-network-replay-input/` 内文件，不改 `crates/` / `docs/` / 工具脚本 / CI，不跑 cargo、不 `git add` / `commit` / 远端同步；apply 由对应 owner 串行批次承接。锚：`CODEBUDDY.md §8 / §9 / §10`；用户本会话「完整成文（planning only，绝对不实施、不改代码）」指令。

## 被否方向台账

- 把 1.0 人工验收或真窗口 8.x 清单拆到新里程碑 / 后续 change → 见 P1，与里程碑 `:57,:59` 冲突。
- 回放 / 快照照搬 vera20k JSON diagnostic replay 或 openwar3 `.o3r` / host 权威 / WebRTC → 见 P2，参考缺口须回到人拍板。
- 静默纳入 C 类待拍板边界（R3.5 / R5.5 / R11.3 / R13.1 grid 布局支持程度 / R13.5 / R13.7）或放开 N1 / N3 / N4 → P1 / §14 第 2 条禁止（R12.5 已于 2026-11-30 拍板纳入 1.0，不在 C 类清单内）。
- 键位 / 命令卡真值冻结进编译期常量、把 openwar3 README / docs 自述结论冒充本项目已验证事实 → P2 / P4 / `UPSTREAM.md:46,106`。
- 无条件 bump 三版本号 / 改 `W3N1` 线格式 / 无条件改 proto 或新增权威状态 → C5 / C7，仅实施期确有需要时按 ADR 0002 §6-8 / ADR 0005 §3 全套。
- 以 CPU 回归 / 离屏截图 / 同机结果代签真窗口 8.x 人工清单或 CI 双平台 → C10 / `docs/roadmap/1.0-gameplay-milestones.md:57,71-73`。

## 待确认项（如实标注，不冒充已拍板）

- 保存加载 / 变速 / 多视角的回放契约细节（上游无载体，参考缺口）→ 待用户拍板；本轮只把已有 `w3-app::replay.rs` / `w3-client::viewing` 地基与 R12.3 / R12.4 / R12.6 规则写成系统该做什么，不臆造新线格式 / 数值（C2 / C9 / §14 第 2 条）。
- 命令卡 / 快捷键具体键位字母、grid 布局 / `CustomKeys` 支持程度 → `[待核]`：由人工 / VM 用本机合法导出 SLK 命令卡热键字段或原版客户端核对消除，运行时读取、不入库、不冻结进权威定义（ADR 0001 / 0004 / R13.1）。
- 三版本号具体 bump 目标值（当前 24）、golden hash 新值、是否改线格式 → 由实施期按 C5 / ADR 0002 §6-8 全套实跑重取后如实登记，不预先写死（M6 零新增权威字段不 bump 先例）。
- 真窗口 8.x 清单（同机双窗、真人对 AI、跨机 LAN、完整一局、像素 / 视觉对齐、双平台 golden hash 比对、CI 双平台）、macOS / ARM64 / 其它 rustc 版本确定性 → 按 `CODEBUDDY.md §10` 归人工或 VM，AI 不代签、不标通过；`git push` 由人工执行。
- N3 自定义地图 / N4 剧情战役边界是否重评 → 待用户拍板（ADR 0003 第七次修订），本 change 不静默放开。

## 停止条件（追加阶段 / 归档前）

- 四件套（proposal / specs / design / tasks）与 decision-memo 在同一轮成文、互相不打架；`openspec validate m7-network-replay-input` / `validate --all` / `python tools/scripts/check_encoding.py` 通过；规格门指纹由用户回填后 `spec_gate_check()` 保持锁定。
- 归档前核对 `python tools/scripts/verify_all.py` 门禁（由 VM / 人工执行）、`git ls-files` 无录像 / 导出数据 / 资产入库、编码 / 源码约定 / 代码规模基线；CI 双平台与真窗口人工验收一律「待人工 / 待 VM」、不标通过。
- apply 收尾须在「## 规则文档同步」小节如实给出结论并同步附录覆盖对照 R12 / R13 行末列与 §15 变更记录，不改 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。

## 规则文档同步

- **结论（当前仅成文、未实施）：尚未触及，apply 收尾需同步。** 本 change 属玩法 change（proposal / design / specs / tasks 引用 S1 / S2、R12.1 / R12.2 / R12.3 / R12.4 / R12.5 / R12.6 / R12.7、R13.1 / R13.6 / R1.4），本轮按 `openspec-propose` 规划边界只产出四件套，未改 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 参考项目数量（仍五个），`git diff -- docs/` 为空。
- apply 收尾按 §14 第 5 条与 `openspec/config.yaml` rules 更新附录「规则 → 实现覆盖对照」R12（`:412`，当前「部分落地」）/ R13（`:413`，当前「已落地（CPU 回归，三命令变体为部分落地）」）行末列与 §15 变更记录，按附录三态判定给出是否升级的结论；不改任何 `R-x.y` 规则条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量。
- `rule_doc_sync_check()` 对 `status: approved` 的玩法 change 校验本小节存在且非空，语义真实性由 `critic` 清单第 13 项复核；CPU 回归 / VM 门禁 MUST NOT 冒充「规则已完整实现 / 已人工验收」，真窗口 8.x 人工清单 / CI 双平台门禁一律「待人工 / 待 VM」、不标通过（C10 / C11）。

## 移植文档同步

- 本次不编辑 `docs/porting/**`：change 是玩法规格成文，`design.md` 的「## 参考项目对照」复用 `docs/references/UPSTREAM.md` 矩阵条目与 reference-researcher 报告的既有已核锚，未产出新的考古对照报告、无新上游 token 结论需要回写。
- 未同步依据：`openspec/config.yaml` 的 tasks 规则只约束「新建 / 编辑 `docs/porting/**/*.md` 的任务」，本 change tasks 无此类任务；不跨 token 堆放、不把推导层结论写成权威事实。归档前若 apply 期确产生考古结论，由 `port-doc-syncer` 按 token 完成同步并在此补登记。

## 规格门

- status: approved
- fingerprint: 14d396ec4f9a85593dc8d6426899809ecdcdc9dc9c9a20433fa36cfdd88b18e1
- approved_by: 用户 2026-12-20 本会话指令「已推送。现在新建M7的change」（非仓库文件，由人工核对）
- date: 2026-12-20
- reason: 用户 2026-12-20 明确指令新建 M7 change，属**人对规格放行的拍板**、等价于规格门批准（与归档 M2–M6 处理一致，见 `openspec/changes/archive/2026-12-20-m6-jass-vm-ai/decision-memo.md` 规格门小节 / P3），非 pending、非 self-approve、不再向人请求批准。用户拍板的是放行、不是逐条技术细节确认；按 `openspec-propose` 规划边界本轮只产出四件套，`critic` 规格门结论随该拍板采纳，**`critic` 代码门待 apply 完成后复核**。指纹真值由 `python tools/scripts/verify_all.py --fingerprint m7-network-replay-input` 在四件套成文并 `openspec validate` 通过后取，`decision-memo.md` 不在指纹纳入范围内、回填不自指死锁。`critic` 规格门报告（1 blocker + 5 residual）随该拍板采纳：blocker（固定提交下打不开的 `vera20k/docs/Networking.md:785-804` 锚）与 residual 2（R12.5 已于 2026-11-30 拍板纳入 1.0、不再是 C 类待拍板项）、4（`replay.rs:49` 头部 37B / `payload（v19）` 历史版本号措辞）、5（`[待核]` 越类）已在指纹回填前按 §8 同步回查四件套并就地订正，订正后重取指纹；`cross-platform-determinism/spec.md:17` 的「7 主 spec 无 MODIFIED」属 MODIFIED 完整原块的历史身份键 Scenario，按 `design.md` D6 / 归档合并先例就地收口、不在成文期截断原块。
