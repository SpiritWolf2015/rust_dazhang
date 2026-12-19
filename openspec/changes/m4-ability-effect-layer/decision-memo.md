# 决策纪要 — `m4-ability-effect-layer`

> 取料纪律：基于仓库 artifacts 回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | M4 定义与依赖：能力 / 效果层全量（效果组合、技能点 / 等级 / 学习 / 升级、buff / 冷却 / 区域 / 召唤 / 链式 / 被动、R5 克制与空中 / 高地 / 溅射真值消费），依赖 M1、M3；验收为四族技能全量 CPU 回归 + 反向验证 | `docs/roadmap/1.0-gameplay-milestones.md` §8 M4 行；归档 `2026-12-19-m1-fnv-ability-catalog`、`2026-12-19-m3-four-factions-fog-authority` |
| C2 | 四族技能清单真值走运行时本机合法导出表 FNV 空间派生、不入库、不冻结原版真值；M1 已确立按 `DefId` FNV 派生注入 `FrozenDefinitions` | `docs/references/WC3-MELEE-RULES.md` §0.1 方案 B 口径、§14；`openspec/specs/ability-system/spec.md:10`；归档 `2026-12-19-m1-fnv-ability-catalog/decision-memo.md`；ADR 0001 路径 A / ADR 0004 |
| C3 | 道具 abilList / 效果 MUST 走既有 `EffectDef` 组合，MUST NOT 直接执行任意 JASS 技能；完整 JASS VM / 触发器归 M6、不借本 change 提前引入 | `docs/references/WC3-MELEE-RULES.md:184`（R7.6 边界）；`openspec/specs/ability-system/spec.md:56`；里程碑 §8 M6 行；ADR 0003 |
| C4 | 现有能力层结构已落地：`EffectKind` 13 类原语、`BehaviorCatalog` 注册表、`AbilitySystemState` 权威运行态与四处同步、技能清单派生；M4 是承接与全量化，不是重做内核 | `crates/w3-core/src/gameplay.rs:301`、`crates/w3-core/src/ability_system.rs:497,769,1084`；`openspec/specs/ability-system/spec.md:24,33,65,79,133` |
| C5 | 新增权威状态字段 MUST 走 ADR 0002 全套（四处同步 + 三版本号 bump + 旧版本拒绝 + golden hash 重取 + `determinism` 全绿 + 反向验证） | `CODEBUDDY.md §5`；`docs/decisions/0002-determinism.md` §5-8；归档 `2026-12-19-m3-four-factions-fog-authority/decision-memo.md` v23 复核记录；里程碑 §5 全程约束 |
| C6 | R5.3 克制矩阵 7×8 固定行列序与真值投射已由 M1 打通；R5.5 高地加成 1.0 是否纳入仍属待拍板项，MUST NOT 静默纳入 | `docs/references/WC3-MELEE-RULES.md` §15 2026-12-18 M1 第一块 / 第二块行；`openspec/specs/full-melee-mechanisms/spec.md:41`；`crates/w3-core/src/melee_mechanisms.rs` |
| C7 | 规格门由人拍板；「用户指令作为批准」先例允许把明确实施 / 执行指令回填为 `status: approved` + 四件套指纹，不 self-approve、不拿沉默当授权 | `tools/scripts/verify_all.py:207-252`；`openspec/decision-memo.template.md:14`；归档 `2026-12-19-m2-orders-behaviors-pathfinding/decision-memo.md`「## 规格门」、归档 `2026-12-19-m3-four-factions-fog-authority/decision-memo.md`「## 规格门」 |

## 拍板决策（含被否备选与理由）

- **P1 效果组合走既有 `BehaviorCatalog` 注册表 + `EffectDef` 组合结算，不新造第二套行为运行时**。锚：C3 / C4、`openspec/specs/ability-system/spec.md:33`（OCP 注册表与四处同步）、里程碑 §8 M4 行「`abilitybuilder` + `abilities` 量级语义」。被否：另立一套效果 VM / 触发器 —— 与 R7.6 边界冲突且归 M6；把行为原语散落成 `if kind == ...` 分支 —— 违反 OCP 与既有注册表口径。
- **P2 四族技能全量走运行时导出定义承接 + 四族技能全量 CPU 判据，不做能力 / 效果层以外的世界内容或 AI 行为原语**。锚：C1 / C2、里程碑 §8 M4 / M5 / M6 行。被否：编译期冻结四族技能真值表入库 —— 违反 ADR 0001；只做既有两族 —— S3 要求四族功能做完。
- **P3 若实施期确需新增权威字段，按 ADR 0002 全套同步与三版本号 bump 处置，不预设 bump 目标值与 golden hash 新值**。锚：C5、M3 v23 全套先例（`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 22→23、旧 v22 明确拒绝、`final_hash=0xa5d7b3a7732ded86` 两次实跑重取）。被否：沿用当前 23 不 bump —— 新增权威字段会让旧快照 / 回放静默进入新权威流；预先写死 bump 值 / golden hash —— 无实跑证据。
- **P4 成文（planning）与 apply 分离**：用户 2026-12-19「新建change执行M4」指令放行本 change 的规格与实施方向，按 C7 先例回填规格门 `status: approved`；本次按 `openspec-propose` 规划边界只产出四件套与决策纪要，实施须由用户显式启动 apply 工作流。锚：用户同日指令；归档 M3 成文期 P3 与 M2 成文期 P4 的「成文后由用户指令进入 apply」先例。

## 被否方向台账

- **R1 本 change 接通完整 JASS VM / 触发器、AI 六类行为或世界内容余项** → 分别归 M5 / M6（里程碑 §8 M5 / M6 行）；若里程碑范围调整 MUST 整体重估。
- **R2 实施期新增 `CommandKind` 命令变体、扩展 `WorldView` / `EntityView` 或改命令排序键** → 会改变线格式与四件套范围，MUST 回规格门重审；不静默扩范围。
- **R3 把 R5.5 高地加成 / 待拍板数值真值静默纳入** → 违反 §14 第 2 条「先标 `[待核]`、由用户拍板后修订」，不静默改规则。

## 待确认项（如实标注，不冒充已拍板）

- 三版本号具体 bump 目标值（当前 23）、golden hash 新值 → 由实施期按 ADR 0002 全套实跑重取后如实登记，不预先写死（仅在实施期确实新增权威字段时触发）。
- 效果组合 / 技能升级链 / R5 真值消费的具体字段名与 `[待核]` 数值口径 → 实施期按运行时本机合法导出表与既有分层查表承接，不冻结原版真值、不入库；无导出数据的夹具保持合成中性并如实标注。
- CI 双平台 `verify_all.py` 与真窗口人工验收结论 → 按 `CODEBUDDY.md §10` 归人工或 VM，AI 不代签、不标通过；`git push` 由人工执行。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免（三项均为实施期取值 / 制度性事项，已显式登记、不阻塞成文）。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- 本 change 属玩法 change（proposal / design 引用 S3 / R5 / R6 / R7.6 / R1 / R12.4 / R13.6），但当前仅成文、未实施，**尚未触及** `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 参考项目数量；依据 `openspec/config.yaml` 的 `rules.tasks`，`tasks.md` 已列「规则文档同步核对」任务，apply 收尾时需同步附录「规则 → 实现覆盖对照」R5 / R6 对应行末列实现状态与 §15 变更记录。
- 不改任何 `R-x.y` 规则条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）；`rule_doc_sync_check()` 对 `status: approved` 的玩法 change 校验本小节存在且非空，语义真实性由 `critic` 复核。

## 移植文档同步

- 本次不编辑 `docs/porting/**`：change 是玩法规格成文，design 的「## 参考项目对照」复用 `docs/references/UPSTREAM.md` 矩阵与 `WC3-MELEE-RULES.md` 附录「参考项目佐证锚」的既有已核锚，未产出新的考古对照报告、无新上游 token 结论需要回写。
- 未同步依据：`openspec/config.yaml` .tasks 规则只约束「新建/编辑 `docs/porting/**/*.md` 的任务」，本 change tasks 无此类任务；不跨 token 堆放、不把推导层结论写成权威事实。

## 规格门

- status: approved
- fingerprint: dc386ff38e4605093c0eed00f000d915ceb6df18edb2579793900d7946d1503a
- approved_by: 用户 2026-12-19 本会话指令「新建change执行M4」（非仓库文件，由人工核对）
- date: 2026-12-19
- reason: 用户 2026-12-19 明确指令执行 M4，属**人对规格与实施放行的拍板**、等价于规格门批准（与归档 `2026-12-19-m2-orders-behaviors-pathfinding`、`2026-12-19-m3-four-factions-fog-authority` 的「用户指令作为批准」处理一致），非 pending、非 self-approve。用户拍板的是放行、不是逐条技术细节确认；按 `openspec-propose` 规划边界本轮只产出四件套，`critic` 规格门结论随该拍板采纳，**`critic` 代码门待 apply 完成后复核**。指纹真值由 `python tools/scripts/verify_all.py --fingerprint m4-ability-effect-layer` 在四件套成文并 `openspec validate` 通过后取，`decision-memo.md` 不在指纹纳入范围内、回填不自指死锁。
