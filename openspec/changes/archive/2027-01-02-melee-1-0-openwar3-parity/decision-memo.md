# 决策纪要 — `melee-1-0-openwar3-parity`

> 取料纪律：基于仓库 artifacts 与只读调研回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 1.0 范围为 S1–S6（局域网联机含真人 VS AI、回放、四族、道具、野怪、中立建筑），不做 N1–N6；玩法规则唯一权威是 `WC3-MELEE-RULES.md` | `docs/references/WC3-MELEE-RULES.md:23-30`；`CODEBUDDY.md` §1 |
| C2 | 确定性硬门禁：`SimFixed` Q47.16、30 Hz 整数帧、稳定命令排序、FNV-1a、快照；新增权威状态 MUST 同时进哈希与快照，回归须改坏验红 | `CODEBUDDY.md` §5（`docs/decisions/0002-determinism.md`；`crates/w3-core/src/state_hash.rs:1-5`；`crates/w3-core/src/snapshot.rs:360-361`） |
| C3 | 零资产与数值真值口径：仓库不含暴雪资产与 MPQ 派生数据；数值真值运行时读本机合法导出表，不冻结进编译期默认常量；参考 `openwar3`（MIT）允许用 Rust 重写等价逻辑、不复制源文件 | `docs/decisions/0001-license.md`；`docs/decisions/0004-frozen-coordinates.md`；`docs/references/UPSTREAM.md:33,35,46`；`CODEBUDDY.md` §6 |
| C4 | 参考优先级：`openwar3` 高于 `W3AndroidEngine`（AGPLv3）；T4 玩法 / 技能语义主参考为 `openwar3`，其 README / docs 自述结论 `[待核]`，不作本项目已验证事实 | `docs/references/UPSTREAM.md:46,101,106`；`CODEBUDDY.md` §1 / §9 |
| C5 | 四个实测切入点与模块盘点：`input.rs:856-861` 无右键采集、`command_card.rs:293-321` 只有 Footman/Ranged、`hud_skin.rs:679-729` 为空槽非装备栏、`gameplay.rs:1853-1866` 与 `sim_match_player_economy.rs:36-48` 仅投影人口不投影金木 | `crates/w3-client/src/input.rs:856-861`；`crates/w3-client/src/melee/command_card.rs:293-321`；`crates/w3-client/src/hud_skin.rs:679-729`；`crates/w3-core/src/gameplay.rs:1853-1866`；`crates/w3-core/src/sim_match_player_economy.rs:36-48`；`crates/w3-core/src/sim_match_frame.rs:163` |
| C6 | `openwar3`（固定提交 `f66d2830`）在开局资源、采集往返、训练队列、命令卡、建造 / 升级 / 科技、技能注册表、AI、物品 / 野怪 / 中立、迷雾隐身、JASS 上均有完整实现；联机 / 回放完整但架构不兼容 | `openwar3/src/render/mapViewer.ts:5076,16680`；`openwar3/src/sim/world.ts:29490,29860`；`openwar3/src/game/authority.ts:1346`；`openwar3/src/sim/spells.ts:1696`；`openwar3/docs/multiplayer.md:15` |
| C7 | 日常开发 / 编译 / 测试在 `mint27-01` 虚拟机进行（1.0 长期记忆已记录），改动回传宿主机做本地 git 提交，push 由用户手动 | `CODEBUDDY.md` §4 / §10；本机长期记忆 `feedback_vm_dev_commit_workflow.md` |

## 拍板决策（含被否备选与理由）

- **P1 以四个实测 bug 为切入点做 1.0 全局盘点并按 `/opsx:propose` 立提案，不为四个 bug 单独立窄提案**。锚：用户 2027-01-02 会话指令原文「从这几个 bug 做完切入点查询本项目还有多少游戏业务功能模块没有实现或还是最小化闭环的实现……最终完成 1.0 版本目标」（会话证据，已登记于本文件与本 change `proposal.md - Why`；非仓库文件锚）。被否：仅修四个 bug 的窄提案（无法覆盖四族 / 道具 / 野怪 / 中立 / 迷雾交互层的系统性缺口）。
- **P2 对应功能在 `openwar3` 已完整实现时，照其源码设计用 Rust 重写实现**。锚：用户 2027-01-02 会话指令原文「如果已完整实现则照抄openwar3源码设计用rust重写实现即可」（会话证据，已登记于本文件与 `proposal.md - Why`）；`docs/references/UPSTREAM.md:46` 允许以 MIT 实现逻辑为参照用 Rust 重写等价功能。被否：复制 TS 源文件或引入 npm/TS 依赖（违反 ADR 0001 / C3）。
- **P3 开发位置切换至 `mint27-01`，停用 `debian13-xfce-01`**。锚：用户 2027-01-02 拍板并写入本机长期记忆 `project_second_vm_mint27.md` 与 `feedback_vm_dev_commit_workflow.md`。被否：继续使用 Debian 13 VM（与用户 Java 复刻项目 WarsmashModEngine 冲突）。
- **P4 开局金木采用 1.27a 原版实测 500 金 / 150 木并写入 `WC3-MELEE-RULES.md` R3.1**。锚：用户 2027-01-02 会话明确拍板「采用 1.27a 原版实测 500 金 / 150 木并写入 WC3-MELEE-RULES.md R3.1」（会话证据，已登记于本条、`docs/references/WC3-MELEE-RULES.md:134` 与 §15 变更记录）；导出表无 `StartingGold` / `StartingLumber` 字段（实测 `local_data/tables/**` / `Units/MiscGame.txt` / `Units/MiscData.txt`）。被否：`openwar3` 回退 750/500 金、200/150 木（`openwar3/src/data/gameplayConstants.ts:1050`，属上游代码常量 `[已核]`、非本项目真值）。
- **P5 按 `design.md` 四批推进实施**。锚：用户 2027-01-02 会话明确拍板「按 design.md 的四批推进」（会话证据，已登记于本条与 `design.md - Migration Plan`）：开局经济 → 采集订单与往返 → 真值命令卡 → 四族 / 物品 / 野怪 / 中立 / 迷雾 / AI / JASS 收口。被否：一次全量重写（规格锁定、确定性回归与 golden hash 风险不可控）。
- **P6 以 `openwar3/public/demoscreens` 截图对照调整当前 change，并保持四批范围**。锚：用户 2027-01-02 会话明确要求「查看 openwar3 项目里的运行画面截图，对比你之前在 vm 跑本项目的截图，通过对比截图再发现本项目现状需要补充实现最小化闭环、未实现模块的功能，调整当前 change」（会话证据，对照表见 `design.md - 截图对照补充`）；按 `CODEBUDDY.md` §9 解锁规格门并重走规格门，不自行放行。被否：另开新 change（割裂同一 1.0 收口规格与确定性门禁）；新增第五批（违背 P5 四批范围，补充项并入对应批次）。

## 被否方向台账

- **R1 `openwar3` 的 host 单模拟权威 + 60Hz 全量快照下发，以及「Determinism not required for sync」** → 与本项目 lockstep + `W3N1` 25B 头 + protobuf payload（ADR 0002 / 0005）冲突，不借鉴；`openwar3/docs/multiplayer.md:15`、`openwar3/src/game/replayHash.ts:13`。
- **R2 按接收者裁剪迷雾、`stateHash` 不含迷雾网格** → 与 `WC3-MELEE-RULES.md` R10.5「迷雾 / 视野网格为 `w3-core` 权威态、MUST 进哈希 / 快照」冲突，不借鉴；`openwar3/src/sim/vision.ts:23,267`。
- **R3 把 500 金 / 150 木直接冻结为编译期常量** → 导出表无对应字段，违反 ADR 0004 与 `WC3-MELEE-RULES.md` §14；已拍板的 500 金 / 150 木 MUST 经 `FrozenDefinitions` 真值注入通路落地、不写死默认常量。

## 待确认项（如实标注，不冒充已拍板）

- **命令卡 / 热键真值列**：`Trains` / `Builds` / `Buttonpos` / `CustomKeys` 在 1.27a 导出表中的可用性及 `grid` 支持程度 `[待核]`（见 `WC3-MELEE-RULES.md` §0.2 R13.1）→ 实施第三批前由本机导出表实测核对，缺列则按 `UPSTREAM.md` 登记参考缺口并回到人拍板。
- **真窗口人工验收与 CI 双平台**：不代签，待人工 / VM 执行。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 规格门两项真值 / 分批决策已由用户 2027-01-02 明确拍板；余下实施期 `[待核]` 列与人工验收如实登记、不冒充已确认。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- 玩法 change，触及 `R3.1`、`R3.2`、`R3.3`、`R3.4`、`R4.1`、`R13.1–R13.3` 等实现状态与开局金木真值口径；**已同步**：按 §14 第 2 条就地更新 `docs/references/WC3-MELEE-RULES.md:134` R3.1（500 金 / 150 木、日期与依据）与 §15「2027-01-02（R3.1 开局资源真值拍板）」变更记录；实现收尾已核对附录「规则 → 实现覆盖对照」与真窗口实测（500 金 / 150 木 / 5/12 人口、时钟、菜单、采集、命令卡、英雄面板、地表混合、小地图与只读战斗表现生效），真窗口人工像素级验收与 CI 双平台仍归人工、不代签。

## 移植文档同步

- **已同步**：由 `port-doc-syncer` 按 `openwar3` token 就地更新 `docs/porting/openwar3/details/12-EI实跑行为链与真值注入链.md`、`docs/porting/openwar3/details/05-采木往返与工人负载.md`（九段结构 + mermaid 图 + 逐锚说明表，固定提交 `f66d2830`），并更新 `docs/porting/openwar3/00-索引.md`、`docs/porting/00-索引.md`、`docs/porting/comparison/00-索引.md`、`docs/porting/reports/00-索引.md`；`python3 tools/scripts/check_porting_docs.py` 退出码 0（files=38 violations=0 selftest=ok）。明确不借鉴 host 权威 / 60Hz 全量快照下发与按接收者裁剪迷雾，自述结论标 `[待核]`。

## 源码分析同步

- **已同步**：本次实现触及 `crates/**`，由 `analysis-doc-syncer` 按 `F:` owner 映射就地更新 `docs/analysis/{core,content,client,net}/` 共 12 篇（七段结构 + 7 张 mermaid 图 + 可打开 `crates/<path>:行号` 锚），并更新四个分组 `00-索引.md` 与 `docs/analysis/00-索引.md`；无新增 / 改名 / 移出篇目，`docs/INDEX.md` 逐文件登记与「改名 / 重定向表」无需追加；`python3 tools/scripts/check_analysis_docs.py` 退出码 0（files=49 violations=0 selftest=ok）。

## 规格门

- status: approved
- fingerprint: c26c34e0dec79ad3fcc8739124853d3b9851cdad0be98fc6a0e2757b0c2e0012
- approved_by: 用户（程序员本人）
- date: 2027-01-02
- reason: 用户 2027-01-02 明确要求基于 `openwar3/public/demoscreens` 截图对照调整当前 change（P6），并已拍板开局 500 金 / 150 木与四批范围；`critic` 三轮规格门重审结论「可批准，无 blocker」，三处 MODIFIED 与既有主 spec 归档一致性、全部 `[待核]` 消项与锚均已核实，`openspec validate --strict` 与 `check_encoding.py` 通过。
