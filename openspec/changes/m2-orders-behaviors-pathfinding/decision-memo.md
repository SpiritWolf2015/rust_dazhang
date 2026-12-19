# 决策纪要 — `m2-orders-behaviors-pathfinding`

> 取料纪律：基于仓库 artifacts 回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | M2 定义与依赖：从 `OrderPhase` 骨架补 `COrder → CBehavior` 逐帧状态机、订单执行器归属校验、碰撞 / 寻路玩家分槽，依赖 M1 | `docs/roadmap/1.0-gameplay-milestones.md` §8 M2 行；归档 `2026-12-19-m1-fnv-ability-catalog` |
| C2 | 现有骨架只有五相位编译期常量，尚未落逐帧状态迁移 | `crates/w3-core/src/gameplay_architecture.rs:445-469`；`crates/w3-core/src/ability_runtime.rs:31-35` |
| C3 | R1.4 / R13.6 已有「建筑 / 资源点不响应 Move、资格为只读派生」的既有契约与回归 | `openspec/specs/unit-orders/spec.md` 群体 Move 与 M / A 相关 requirement；`openspec/specs/runtime-entity-orders/spec.md` 4 条 requirement |
| C4 | `pathfinding` 主 spec 已有三条契约，新增分槽 requirement 不得破坏之 | `openspec/specs/pathfinding/spec.md:9-34` |
| C5 | Warsmash 订单 / 行为分层与 `worldCollision` 集中持有的既有锚（固定提交 `f9e0aeed`，锚已实测） | `docs/porting/warsmash/details/03-玩法层组织与算法.md:20,33,45,48`；`docs/references/UPSTREAM.md:101` 矩阵 T4 |
| C6 | 新增权威状态字段 MUST 走 ADR 0002 四处同步 + 三版本号 bump + golden hash 重取 + `determinism` 全绿 | `CODEBUDDY.md §5`；`docs/decisions/0002-determinism.md` 复核记录；`openspec/specs/unit-orders/spec.md` v11→v12 先例 |
| C7 | 规格门由人拍板，`status: pending` 期间 `verify_all.py` 报 `invalid spec gate status` 是正确信号、不是缺陷 | `openspec/changes/archive/2026-11-15-spec-gate-fingerprint-cli/design.md:70`；`decision-memo.md:52-53`；`tools/scripts/verify_all.py:237-239` |

## 拍板决策（含被否备选与理由）

- **P1 在既有 `OrderPhase` 骨架上扩展状态机**。锚：`crates/w3-core/src/gameplay_architecture.rs:459-465`；`openspec/specs/gameplay-systems/spec.md` 订单 / 行为骨架 requirement。被否：另建独立帧循环 —— 会引入第二处帧推进与竞争状态所有者，违反唯一状态所有者硬红线。
- **P2 碰撞 / 寻路按 `PlayerId` 分槽**。锚：里程碑 M2 行 `@S/CWorldCollision.java:11` / `@S/pathing/CPathfindingProcessor.java:19`；`docs/porting/warsmash/details/03-玩法层组织与算法.md:48`。被否：全局单槽按 `EntityId` 排序 —— 无法表达多玩家同帧交错规划的分槽确定性。
- **P3 归属校验走定义层资格、不用白名单，提交与执行各一次**。锚：`WC3-MELEE-RULES.md` R1.4 / R13.6；`openspec/specs/unit-orders/spec.md`。被否：只在提交时校验 —— 目标帧到来时存活 / 归属可能已变。
- **P4 本 change 只成文、不进入 apply**。锚：用户 2026-12-19「然后新建M2的change」；`decision-memo.md` 规格门 `status: pending`。被否：自填 `approved_by` / `fingerprint` 冒充人拍板 —— 不拿沉默当授权。

## 被否方向台账

- **R1 本 change 接通 `CBehavior` 行为原语真值** → 归 M6 完整 JASS VM + 触发器批次（`docs/roadmap/1.0-gameplay-milestones.md` §8 M6 行）；若 M6 范围调整 MUST 整体重估。
- **R2 实施期新增 `CommandKind` 命令变体** → 会改变线格式与四件套范围，MUST 回规格门重审；不静默扩范围。

## 待确认项（如实标注，不冒充已拍板）

- 规格门批准与四件套指纹回填 → 待人工拍板（按 C7 先例，`status: pending` 期间不含 `fingerprint:`）；人拍板后由 `spec-steward` 回填 `approved` + `fingerprint` + `approved_by` + `date`。
- 三版本号具体 bump 目标值、golden hash 新值 → 由实施期按 ADR 0002 全套实跑重取后如实登记，不预先写死。
- CI 双平台 `verify_all.py` 与真窗口人工验收结论 → 按 `CODEBUDDY.md §10` 归人工或 VM，AI 不代签、不标通过；`git push` 由人工执行。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免（三项均为制度性 / 实施期取值，已显式登记、不阻塞成文）。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- 本 change 属玩法 change（design 引用 R1.3 / R1.4 / R5 / R13），但当前仅成文、未实施，**尚未触及** `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 参考项目数量；依据 `openspec/config.yaml:89`，`tasks.md` 3.1 已列「规则文档同步核对」任务，收尾实施时需同步附录「规则 → 实现覆盖对照」R1 / R5 / R13 对应行末列实现状态与 §15 变更记录。
- 不改任何 `R-x.y` 规则条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）；`rule_doc_sync_check()` 对 `pending` 规格门状态豁免结构校验，本小节仍按内容层如实填写。

## 移植文档同步

- 本次不编辑 `docs/porting/**`：change 是玩法规格成文，复用 `docs/porting/warsmash/details/03-玩法层组织与算法.md` 的既有已核 / 既有标注锚作「## 参考项目对照」依据，未产出新的考古对照报告、无新上游 token 结论需要回写。
- 未同步依据：`openspec/config.yaml:90` .tasks 规则只约束「新建/编辑 `docs/porting/**/*.md` 的任务」，本 change tasks 无此类任务；不跨 token 堆放、不把推导层结论写成权威事实。

## 规格门

- status: pending
- reason: 按用户 2026-12-19「然后新建M2的change」成文，尚未进入 apply、规格门待人工拍板；不 self-approve、不含 `fingerprint:` / `approved_by` / `date`（C7 先例）。`verify_all.py` 在 pending 窗口报 `invalid spec gate status` 是规格门未批准的正确信号，人拍板并回填指纹后即绿。
