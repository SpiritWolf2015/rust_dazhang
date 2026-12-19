# 决策纪要 — `m3-four-factions-fog-authority`

> 取料纪律：基于仓库 artifacts 回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | M3 定义与依赖：四族完整化 + 迷雾权威化，依赖 M1、M2；验收为每族 2 开局 + 2 主力组合（U3 判据）与迷雾权威态各端逐帧哈希 / 快照一致 | `docs/roadmap/1.0-gameplay-milestones.md` §8 M3 行；归档 `2026-12-19-m1-fnv-ability-catalog`、 `2026-12-19-m2-orders-behaviors-pathfinding` |
| C2 | 用户 2026-12-18 拍板「对齐上游权威化迷雾」，R10.5 由表现层只读派生改为 `w3-core` 按玩家视角分槽的权威状态 | `docs/references/WC3-MELEE-RULES.md` §15 2026-12-18 拍板行、R10.5 / §0.3 T3；`openspec/specs/fog-of-war/spec.md:197` 口径变更登记段；`docs/decisions/0002-determinism.md` 复核记录 |
| C3 | `fog-of-war` 主 spec 既有「表现层只读派生 / MUST NOT 进权威状态 / 版本保持 7 / 内核零 diff」口径待 M3 批次 `## MODIFIED Requirements` 合并收口，历史正文不追溯改写 | `openspec/specs/fog-of-war/spec.md:4,10,97-133,135-161,197` |
| C4 | M2 已确立「新增权威状态 → 四处同步 → 三版本号 bump → 旧版本拒绝 → golden hash 重取」的先例与四处同步范式 | 归档 `2026-12-19-m2-orders-behaviors-pathfinding/decision-memo.md` 验证记录；`crates/w3-core/src/sim_match_state.rs:219,310,413,527`；`docs/decisions/0002-determinism.md` M2 v22 复核记录 |
| C5 | 四族真值走运行时本机合法导出、不入库、不冻结原版真值；M1 已确立按 `DefId` FNV 派生注入 `FrozenDefinitions` | `docs/references/WC3-MELEE-RULES.md` §0.1 技能系统口径（方案 B）、§14；`docs/references/UPSTREAM.md` 矩阵 T3 / T4；ADR 0001 / ADR 0004 |
| C6 | 新增权威状态字段 MUST 走 ADR 0002 全套（四处同步 + 三版本号 bump + golden hash 重取 + `determinism` 全绿 + 反向验证） | `CODEBUDDY.md §5`；`docs/decisions/0002-determinism.md` §5-8；里程碑 §5 全程约束 |
| C7 | 规格门由人拍板，`status: pending` 期间 `verify_all.py` 报 `invalid spec gate status` 是正确信号、不是缺陷；批准记录回填后规格锁定 | `tools/scripts/verify_all.py:207-252`；`openspec/decision-memo.template.md:14`；归档 `2026-11-15-spec-gate-fingerprint-cli/decision-memo.md:52-53` |

## 拍板决策（含被否备选与理由）

- **P1 迷雾 / 视野网格移入 `w3-core` 按玩家视角分槽的权威状态**。锚：用户 2026-12-18 经 `AskUserQuestion` 明确拍板「对齐上游权威化迷雾」（`WC3-MELEE-RULES.md` §15 拍板行 / §0.3 T3 / `openspec/specs/fog-of-war/spec.md:197`）。被否：保留 P8.5e 表现层只读派生 —— 与该拍板直接冲突；各客户端各算一套网格 —— 违反唯一状态所有者硬红线、两端哈希分歧。
- **P2 四族完整化走运行时导出定义承接 + U3 判据，不做能力 / 效果层全量或 JASS AI**。锚：里程碑 M3 行依赖 M1,M2、验收 U3 判据；M4 / M6 行分别承接能力效果层与 JASS VM。被否：编译期冻结真值表入库 —— 违反 ADR 0001；只做两族 —— S3 要求四族功能做完。
- **P3 本 change 只成文、不进入 apply**。锚：用户 2026-12-19「新建M3的change」；`decision-memo.md` 规格门 `status: pending`。被否：自填 `approved_by` / `fingerprint` 冒充人拍板 —— 不拿沉默当授权（与归档 `2026-12-19-m2-orders-behaviors-pathfinding` 成文期 P4 同口径）。

## 被否方向台账

- **R1 本 change 接通能力 / 效果层全量或完整 JASS VM / 触发器** → 分别归 M4 / M6（`docs/roadmap/1.0-gameplay-milestones.md` §8 M4 / M6 行）；若里程碑范围调整 MUST 整体重估。
- **R2 实施期新增 `CommandKind` 命令变体或扩展 `WorldView` / `EntityView`** → 会改变线格式与四件套范围，MUST 回规格门重审；不静默扩范围。

## 待确认项（如实标注，不冒充已拍板）

- 规格门批准与四件套指纹回填 → 待人工拍板（按 C7 先例，`status: pending` 期间不含 `fingerprint:`）；人拍板后由 `spec-steward` 回填 `approved` + `fingerprint` + `approved_by` + `date`。
- 三版本号具体 bump 目标值、golden hash 新值 → 由实施期按 ADR 0002 全套实跑重取后如实登记，不预先写死。
- CI 双平台 `verify_all.py` 与真窗口人工验收结论 → 按 `CODEBUDDY.md §10` 归人工或 VM，AI 不代签、不标通过；`git push` 由人工执行。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免（三项均为制度性 / 实施期取值，已显式登记、不阻塞成文）。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- 本 change 属玩法 change（design 引用 S3 / R2 / R4 / R10 / R10.5），但当前仅成文、未实施，**尚未触及** `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 参考项目数量；依据 `openspec/config.yaml:72`，`tasks.md` 3.1 已列「规则文档同步核对」任务，收尾实施时需同步附录「规则 → 实现覆盖对照」R2 / R4 / R10 对应行末列实现状态与 §15 变更记录。
- 不改任何 `R-x.y` 规则条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）；`rule_doc_sync_check()` 对 `pending` 规格门状态豁免结构校验，本小节仍按内容层如实填写。

## 移植文档同步

- 本次不编辑 `docs/porting/**`：change 是玩法规格成文，复用 `docs/porting/warsmash/details/03-玩法层组织与算法.md` 与 `docs/references/UPSTREAM.md` 矩阵的既有已核 / 既有标注锚作「## 参考项目对照」依据，未产出新的考古对照报告、无新上游 token 结论需要回写。
- 未同步依据：`openspec/config.yaml` .tasks 规则只约束「新建/编辑 `docs/porting/**/*.md` 的任务」，本 change tasks 无此类任务；不跨 token 堆放、不把推导层结论写成权威事实。

## 规格门

- status: pending
- reason: 按用户 2026-12-19「新建M3的change」成文，尚未进入 apply、规格门待人工拍板；不 self-approve、不含 `fingerprint:` / `approved_by` / `date`（C7 先例，与归档 `2026-12-19-m2-orders-behaviors-pathfinding` 成文期同口径）。`verify_all.py` 在 pending 窗口报 `invalid spec gate status` 是规格门未批准的正确信号，人拍板并回填指纹后即绿。
