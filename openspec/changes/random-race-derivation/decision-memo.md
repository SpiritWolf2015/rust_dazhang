# 决策纪要 — random-race-derivation（总纲 §2.4）

> 取料纪律：基于仓库 artifacts 回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产或本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。

## 承重约束

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 用户 2027-01-01 本会话明确指令「按上一轮的方式新建总 change 开始实现，不要停，直到做完为止」，方向为裁判位 + 2 个令人发狂电脑 + EI 地图 + 双 AI 随机种族；本批以该指令为明确方向拍板记载，不拿沉默当授权 | 伞总纲 `decision-memo.md` P1 / C1；`CODEBUDDY.md §8 / §9` |
| C2 | 三版本号 29→30 全套（`PROTOCOL_VERSION` / `SNAPSHOT_VERSION` / `SIM_VERSION`）、旧版本显式拒绝、golden hash 连跑两次实跑重取、反向验证改坏验红，统一由子 change 2 承接 | `CODEBUDDY.md §5`；伞总纲 `design.md` D2；`tasks.md` §2.2 |
| C3 | AI 决策落在 `w3-core` 既有 `run_ai` 各端重算接缝，MUST NOT 注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流；裁判只读 | `openspec/specs/ai-player-lockstep/spec.md:7-20`；`WC3-MELEE-RULES.md` §0.3 T5 / `R12.7` |
| C4 | 新增权威状态字段 MUST 四处同步（FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照（当前 29，本批 bump 30）/ 恢复 / `AiState::first_difference()` 独立诊断名） | `CODEBUDDY.md §5`；`crates/w3-core/src/gameplay.rs:1800-1832`；`crates/w3-core/src/snapshot.rs:147-153,288` |
| C5 | 参考优先级 `openwar3`（MIT，`f66d2830`）高于 `W3AndroidEngine`（AGPLv3，`99a61a06`）；业务规则唯一权威仍是 `WC3-MELEE-RULES.md`，数值真值按 ADR 0004 运行时读本机导出表 | `docs/references/UPSTREAM.md:98,103,122-128`；本 change `design.md`「## 参考项目对照」 |
| C6 | 随机种族 MUST 由冻结 seed + 席位号纯整数确定性派生、各端同源、进 `defs_hash` / `content_hash` 内容身份；不新增随机流 | 伞总纲 `design.md` D4 / `decision-memo.md` C9；ADR 0002 / 0004；`openwar3/src/net/lobbySetup.ts:509-559` |
| C7 | 参考项目已有「一次派生、已解析跨线」机制锚，仅本项目具体算法属参考缺口；`Math.random()` 实现不采用 | `reference-researcher` 参考对照报告 K4 更正；`openwar3/src/net/lobbySetup.ts:509-518,520-559`；`vera20k/src/net/lan_messages/setup.rs:171-199` |

## 拍板决策

- **P1 随机种族由冻结 seed + 席位纯整数确定性派生、各端同源、进内容身份**（锚：伞总纲 `design.md` D4 / `tasks.md` §2.4；`crates/w3-client/src/menu/session.rs:351-402`；`reference-researcher` 参考对照报告 K4 / K6 / K8；用户 2027-01-01 本会话方向拍板记载）：`Race::Random` 会话码 5、已解析形态一次派生、下游只接具体族，不新增第二套随机流、不按墙钟 / 本机状态 / 各端本地 RNG 决定、不冻结编译期常量。**被否备选**：① 各端本地 RNG → 否，两端不同源即内容身份不一致；② relay 权威侧掷后下发 → 否，与 §0.3 T5 相悖；③ 冻结进编译期默认常量 → 否，ADR 0004。
- **P2 K4 参考对照更正：有机制锚、仅算法属参考缺口**（锚：伞总纲 `design.md` D4 / `tasks.md` §2.4；`crates/w3-client/src/menu/session.rs:351-402`；`reference-researcher` 参考对照报告 K4 / K6 / K8；用户 2027-01-01 本会话方向拍板记载）：按 `reference-researcher` 报告，`openwar3/src/net/lobbySetup.ts:509-559` 与 `vera20k/.../setup.rs:171-199` 给出「一次派生、已解析形态跨线」机制；`Math.random()` 实现不采用；本项目 `seed` + 席位具体派生算法才属参考缺口，回到用户本轮方向拍板、不臆造参考结论。**被否备选**：把「随机种族派生是本项目确定性决定、参考项目无答案」写成结论 → 否，与矩阵及已核锚不符，会被 `critic` 第 12 项判为不实对照。

## 被否方向台账

- **随机种族由各端本地 RNG 或墙钟决定**：否，两端不同源即内容身份不一致；`openwar3` 浮点 `StaggerSleep` 不借鉴；若前提后续变化 MUST 整体重估，不沿用旧否决。
- **沿用伞总纲旧 K4「参考项目无答案」措辞**：否，`reference-researcher` 报告已按固定提交核实机制锚，属不实对照、须就地更正；若前提后续变化 MUST 整体重估，不沿用旧否决。

## 待确认项

- **【待确认】参考缺口（不臆造、不冒充用户已确认）**：`WC3-MELEE-RULES.md:393` 明确 C 类架构项参考项目不能核实、`UPSTREAM.md:114` 要求登记并回人拍板；本批的裁判位 / 零真人 / 随机种族 roll / 权威态版本口径无现成 `R-x.y` 条文，按总纲 D1–D5 与本轮用户方向拍板承接，未决细节留后续子 change 与人工拍板。
- **【待确认】数值真值 `[待核]`**：三档倍率 / 波次帧 / 四族阈值按 ADR 0004 运行时注入，由 `content-owner` + 人工以本机合法导出表核对后给结论，AI 不代签。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x` 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律待人工 / VM；EI 实跑一局与 `WC3-MELEE-RULES.md` 附录覆盖判定升级属人工拍板。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- 本批只成文、未触及 `crates/**` / `docs/**`：**无需同步** `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 附录「规则 → 实现覆盖对照」（依据：本 change 只写 `openspec/changes/random-race-derivation/` 四件套与 `decision-memo.md`，不改条文、不改实现状态、不改参考项目数量；实现期收尾按 `tasks.md` 3.3 再核对）。结论由 `tools/scripts/verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核。

## 移植文档同步

- 本批**未触及** `docs/porting/**`，按 `openspec/config.yaml` 的 `rules.tasks` 豁免口径「未触及 / 未同步写明依据」登记；实现期若有考古结论由 `port-doc-syncer` 按上游 token 同步，不拿沉默当已同步。

## 源码分析同步

- 本批**未触及** `docs/analysis/**`，按豁免口径登记「无需同步 + 依据」（成文期-only，未触及 `crates/**` 实现）；实现期改动 `crates/**` 后收口按 `docs/analysis/00-索引.md` 的 `F:` owner 映射由 `analysis-doc-syncer` 完成，`verify_all.py::analysis_doc_sync_check()` 做结构门禁。

## 规格门

- status: approved
- fingerprint: 5074fa6ef1bda05bd3c22d624f75cd2f666a482e8934516f257dd63391372e07
- approved_by: 用户（2027-01-01 本会话明确指令「按上一轮的方式新建总 change 开始实现，不要停，直到做完为止」，以本轮指令为明确方向拍板记载；子 change 按总纲对应项成文）
- date: 2027-01-01
- reason: 用户本轮指令为明确方向拍板记载、不拿沉默当授权；`reference-researcher` 的 T1 / T4 / T5 / T6 / T7 参考对照报告结论（含 K4 更正「有机制锚、仅算法属参考缺口」与逐锚补锚）落进 `design.md`「## 参考项目对照」；子 change 实施与人工验收仍待后续批次，规格锁定由 `verify_all.py` 机械校验。

## 验证记录

- **Debian13 VM 实施批次实测（2027-01-01）**：`cargo fmt --all` 后 `cargo fmt --all -- --check` OK；`cargo test --workspace --no-fail-fast` EXIT=0（169 套件全绿）、`cargo test -p w3-core --test determinism -- --nocapture` 35 passed；`python3 tools/scripts/verify_all.py` → `Verification OK`（编码 / 代码预算 / 源码约定 / 提交信息 / cargo fmt / cargo test / openspec validate --all / 资产扫描 / 三个知识库门禁 / 决策纪要 / 规格门 / 规则文档同步 / 源码分析同步）；三版本号 29→30 全套、golden hash 重取 `0xe9778c94635978a1`、A-B 改坏验红与形态①反例元断言证据由 `sim-owner` 给出。**EI 地图实跑**：`lan_smoke.py --windows 0 --map-dir local_data/maps/echoisles --defs-dir local_data/tables --computer-difficulty insane --computer-race random` → `shape=referee_dual_ai`、`observer joined: token=0 seat=0`、`start_game: joined=0 expected=0`、`referee observer bound: seat=0 human_count=0 scope=read_only`、`ai difficulty injection: difficulty=Some(Insane)`、`races=[Undead, NightElf]`（随机种族冻结 seed 派生）、`melee frame zero sealed: human_count=0 digest=0xe90148facc479f5c`、`window created: 1920x1080`、`opening binding audit passed`，无 panic / `[error]`。
- **成文期**：`openspec instructions` 四个 artifact 已取模板与规则；`openspec validate random-race-derivation` → valid；`python tools/scripts/verify_all.py --fingerprint random-race-derivation` 实算指纹回填「## 规格门」；UTF-8 无 BOM / LF / 末尾换行由 `python tools/scripts/check_encoding.py` 校验。
- **如实登记**：真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签（`CODEBUDDY.md §10`）；CPU 回归不冒充「规则已完整实现 / 已人工验收」。
