# 决策纪要 — `p22-melee-playable-closure`

> 取料纪律：基于仓库 artifacts 回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产、不含本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。
> 本纪要不在四件套指纹集合内（`tools/verify_all.py:175-195`），改它不触发 `CODEBUDDY.md §8` 规格解锁。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | **p20/p21 已把 FNV 单路径地基铺好，但唯一 Melee 可玩入口 `melee.rs` 从未接线**：`crates/w3-client/examples/melee.rs:91` 仍用 `FixedStepClient::from_match(real.sim)`；p20 落地的 `MeleeDriver::from_real_match`（`driver.rs:56`）、`AiScript::from_definitions`（`ai.rs:89`）、`AiLayout`/`AiScriptTargets`（`setup.rs:569,594,637`）、`CommandCatalog::from_definitions` / `with_command_catalog`（`melee.rs:77-100`）接缝均未被该 example 消费 → AI 对手缺位、打不完一局 | `crates/w3-client/examples/melee.rs:91`；`crates/w3-client/src/melee/driver.rs:48-71`；`ai.rs:82-95`；`setup.rs:561-678`；归档 `openspec/changes/archive/2026-12-04-p20-fnv-melee-rewrite/decision-memo.md` 批次 A/B/C/D 证据 |
| C2 | **用户验收线是「能打完一局 1v1 Melee」**：采集→建造→训练→战斗→AI 对手→胜负结算 + 完整 HUD；不以 CI 绿灯或窗口能开为准 | 会话记忆 `project_next_iteration_goal.md`（2026-11-12 用户拍板）；`docs/references/WC3-MELEE-RULES.md:21-38`（§0.1 S1–S6） |
| C3 | **用户 2026-12-04 会话明确拍板**：「已推送。直接归档，然后新建change继续朝1.0版本迭代开发」，并经 `AskUserQuestion` 拍板方向「可玩入口闭环接线（推荐）」+ 流程口径「完整 OpenSpec（推荐）」——即新建 change 走完整 OpenSpec 流程，不外推「1.0 砍流程加速」 | 用户 2026-12-04 会话指令（**仓库外证据 / 人工拍板项**）；`AskUserQuestion` 系统回显；会话记忆 `feedback_speed_scope.md`（砍流程仅限「apply 已批准规格」、新建 change 走完整流程） |
| C4 | **主 spec 已声明「真实导出对局可打完一局」契约，但实现未落地**：`openspec/specs/fnv-melee-assembly/spec.md` 有 Requirement「真实导出对局可打完一局」（含「AI 席位由外部确定性命令源按帧冻结注入 → 摧毁敌方主城 → `resolve_victory` 唯一胜负」Scenario）；`melee-match` 主 spec 有「FNV 空间装配的一局 Melee 对战可装配并打完」；本 change 是把已声明契约落到可玩入口实现 | `openspec/specs/fnv-melee-assembly/spec.md`「### Requirement: 真实导出对局可打完一局」；`openspec/specs/melee-match/spec.md` Requirement 标题；归档 p20 `specs/fnv-melee-assembly/spec.md` |
| C5 | **`MeleeDriver::from_real_match(inner, enemy_hall, ai_commands)` 逐帧检测敌方主城存活→提交 `Leave`→既有 `resolve_victory` 结算**：`advance_ticks` 的 hook 每逻辑帧 `read_view()` 检查 `ai_hall` 是否存活，消失则按冻结帧号提交 `Leave{player:AI_PLAYER}`；AI 命令开局一次性入队、带固定 `ExecuteFrame`/`PlayerId`/`Sequence` | `crates/w3-client/src/melee/driver.rs:78-135`；`driver_tests.rs`「敌方主城摧毁产生唯一胜负」；ADR 0002 §3 排序契约 |
| C6 | **`AiScript::from_definitions(defs, layout, horizon)` 从当前对局 `FrozenDefinitions` 按「分类登记 + 稳定序」取 8 类目标**（`units` 中 `speed_raw>0` 需 ≥4、`abilities` ≥2、`upgrades` ≥2），产出帧冻结外部命令脚本：`Gather`/`Train`/`Research`/`Cast` 按 `DECISION_PERIOD` 周期，`SetAi{enabled:false}` 关内核 `run_ai`、末尾 `Leave` 结算；`AiLayout` 需 `ai_hall`/`ai_peasants`/`ai_mine`/`local_hall` 四个真实实体 `EntityId` | `crates/w3-client/src/melee/ai.rs:89-95,98-241`；`setup.rs:569-631,637-646`；`ai_fnv_tests.rs` 6 个回归 |
| C7 | **真实摆放派生 `AiLayout` 是本 change 的核心技术难点**：`inject_map` 的 `spawn_commands` 全部 `CommandKind::Spawn{unit_def:0}`（`w3-app/src/inject.rs:1268-1290`），`owner` 来自 `UnitPlacement.owner`（`owner_to_player`，`inject.rs:1225`）；`UnitPlacement` 带 `type_id`（FourCC，如 `ngol` 金矿 / `sloc` 出生点 / `htow` 主城）/`owner`/`position`（`w3-content/src/placements.rs:15-31`）；`EntityId` 由 `entities.spawn()` 从 1 递增分配（`w3-core/src/entity.rs:31-40`）、命令按 `ExecuteFrame→PlayerId→Sequence→Arrival` 排序（`Frame 0`、`Sequence=index+1`），故 EntityId 顺序≠`map.units` 原始顺序；`RtsMatch::read_view()` 返回含 `id`/`owner`/`x`/`y` 的 `EntityView`（`w3-core/src/sim_match.rs:390`）可在提交后读回精确关联，MUST NOT 硬编码合成开局 ID | `crates/w3-app/src/inject.rs:1225-1297,1315-1335`；`crates/w3-content/src/placements.rs:15-31`；`crates/w3-core/src/entity.rs:31-40`；`crates/w3-core/src/sim_match_frame.rs:306-329`；`crates/w3-client/src/real_map.rs:190-206`（FourCC 分类**方法参考**，其自身粒度较粗、只区分金矿 / 出生点 / 中立建筑 / 通用建筑，主城 / 农民细分由 `ClosureLayout` 新增，`critic` 规格门 R3）；`driver.rs:50-55`（enemy_hall MUST 按真实摆放派生） |
| C8 | **内核既有命令面足够、`w3-core` 零改动**：`enqueue_production` 校验 `is_actionable(producer, player)` + `tier_requirement_met`（`sim_match_items_faction.rs:4-55`），`complete_production` 用 `unit_def` 查 `defs.units()`（`sim_match_world.rs:1215-1244`），`gather`/`resolve_victory`/`SetAi`/`run_ai`/`Leave` 既有（`gameplay.rs` / `sim_match_world.rs`）；`FrozenDefinitions` 的 units 键是 `definition_id(&def.id)` = FNV-1a 32 over 内容层 String 主键（`inject.rs:80-93,177`），而真实摆放 Spawn 是 `unit_def:0`——训练命令的 `unit_def` 是训练目标 `DefId`（与 `defs.units()` 同源、`complete_production` 查表必命中，非与 producer「分属两个空间」），真正待实证的是 `tier_requirement_met → current_town_hall_tier(player)` 是否因主城 `unit_def:0` 登记而拒绝训练（`critic` 规格门 R2）；是否命中 MUST 由 CPU 回归实证，不臆造 | `crates/w3-core/src/sim_match_items_faction.rs:4-55`；`sim_match_world.rs:1215-1244`；`crates/w3-app/src/inject.rs:80-93,170-180` |
| C9 | **联机侧 AI 已被主 spec 锁定为 `run_ai` 单一决策源，本 change 明确只做本地开发夹具窗口**：`ai-player-lockstep` 主 spec（`:8-10,17-20`）与 `lockstep-networking` 主 spec（`:12`）明确「AI 席位决策 MUST NOT 作为独立命令注入联机 `CommandBatch`」「把 `AiScript` 外部命令经 relay 注入 / 双模式可切换 → 显式失败或不被接受」；`WC3-MELEE-RULES.md` §0.3 T5（`:59`）与 §0（`:32`）仍写「AI 注入架构待确认」，但 `R12.7`（`:251`）写「2026-11-29 已拍板：权威侧计算 AI、命令注入 lockstep 帧流、其余端重放」——**口径不一，如实登记、不静默合并**；本 change 不碰 `w3-net`/`w3-relay`/联机帧流、不做双模式、不冒充 1.0 联机验收（S1）达成 | `openspec/specs/ai-player-lockstep/spec.md:8-10,17-20,52-62`；`openspec/specs/lockstep-networking/spec.md:12`；`docs/references/WC3-MELEE-RULES.md:32,59,251`；reference-researcher 2026-12-04 报告「承重张力」段 |
| C10 | **确定性 / 资产 / 规则基线**：`w3-core` 零改动、三版本号 17、golden hash `0xdefcd1bb1abd39b1` 不变；真实导出数据留玩家本机、不入库（ADR 0001）；表现层 `entity_defs`/动态模型绑定 MUST NOT 进权威状态 / 哈希 / 快照（ADR 0002 §5 / R10.5）；R1 可移动性（金矿/树木/主城/建筑 MUST NOT 响应 `Move`）、R1.4 分层过滤、R11.1 摧毁建筑结算、R12.4 回放确定性、R12.7 AI 玩家属 1.0 | `crates/w3-core/src/snapshot.rs:138-139`（17）；`crates/w3-net/src/packet.rs:85`（17）；`cargo run -p w3-core --example golden_hash` 输出；`docs/references/WC3-MELEE-RULES.md:63-102,238,248,251,312-318`；`openspec/config.yaml:42-48` 硬红线 |

## 拍板决策（含被否备选与理由）

- **P1 用户拍板方向「可玩入口闭环接线」**（`AskUserQuestion` 2026-12-04）：把 `melee.rs` 改用 `MeleeDriver::from_real_match`，接 `AiScript::from_definitions` 帧冻结 AI 脚本、按真实摆放派生 `AiLayout`/`enemy_hall`/`entity_defs`、补动态模型绑定，CPU 回归证明「采集→建造→训练→战斗→AI→摧毁主城→胜负结算」闭环。锚：C1/C2/C3/C4。被否：① 联机对战 + 回放 S1/S2（重、触及 T5 张力、需先人拍板）；② 四族/道具/野怪/中立建筑 S3–S6（范围广、依赖本机真值表人工核对）；③ apply 现有 p13/p17（剩余多为人工核对真值表 / 真窗口验收 / 结构自证文档项，AI 可推进玩法代码少）。
- **P2 用户拍板流程口径「完整 OpenSpec」**（`AskUserQuestion` 2026-12-04）：新建 change → 四件套 + 决策纪要 + 参考对照 → 规格门 `critic` + 人拍板 → 分批 apply → 代码门；AI 不 self-approve、不拿沉默当授权、不外推「1.0 砍流程加速」。锚：C3 / `CODEBUDDY.md §8/§9` / `feedback_speed_scope.md`。被否：1.0 砍流程加速（省略规格门 / 多轮 critic / 合并批次）。
- **P3 采用「装配层从真实摆放派生布局」而非改 `inject_map` 的 Spawn `unit_def`**：`UnitPlacement.type_id`/`owner`/`position` 已足以在装配层按 FourCC 分类 + 提交后 `read_view()` 读回精确 `EntityId` 派生 `AiLayout`；保持 `w3-core`/`w3-app` 注入链路零改动（C8 零改动红线）。锚：C7/C8。被否：改 `inject_map` 让 Spawn 带真实 FNV `unit_def`（否决：触碰 `w3-app` 冻结输入链路与 `content_hash`/快照口径、需重取 golden hash、超出「装配层接线」范围，且 `def.id` 与摆放 `type_id` 的映射未经本机真值核对、不臆造）。
- **P4 本 change 只做本地开发夹具窗口、联机侧 AI 注入不纳入**（方案推荐，范围边界由 C9 直接支撑、非新增拍板）：`AiScript` 外部脚本只进本地 `MeleeDriver`，MUST NOT 进联机 `CommandBatch`、不做双模式。锚：C9。**注意：D3 口径差（§0.3 T5「待确认」vs R12.7「已拍板」）与 `R12.7`↔`lockstep-networking` 措辞张力属待确认项，交规格门 / 人拍板，不自行解读**（见待确认项）。

## 被否方向台账

> 本台账只收**方向级**否决；各 D 的**实现级**备选（D1 备选 1/2、D2 备选 2/3、D4「只做集成测试不做改坏验红」等）见 `design.md` 各决策的 alternatives，不在此逐条重复（`critic` 规格门 R4）。

- **V1 把 `AiScript` 外部命令送进联机帧流 / 做「双模式可切换」** → p10 被否台账 R1/R2（`ai-player-lockstep/spec.md:17-20`）已明确「显式失败或不被接受」；C4/C9 为前提。若 1.0 联机 AI 架构经人拍板翻转 MUST 整体重估、不沿用旧否决。
- **V2 改 `w3-app::inject_map` 让真实摆放 Spawn 带 FNV `unit_def`** → P3 被否；零 `w3-core`/`w3-app` 改动红线（C8）与「`def.id` ↔ 摆放 `type_id` 映射未经核对」为前提。若后续独立 change 完成本机真值核对并拍板，可整体重估。
- **V3 用「1.0 砍流程加速」跳过规格门** → P2 被否；用户本次明确选完整 OpenSpec、`feedback_speed_scope.md` 为前提。若用户在 1.0 目标迭代 apply 阶段明确重开砍流程口径，另行拍板。
- **V4 用本地 `AiScript` 脚本冒充 1.0 联机验收（S1）达成** → C9/C2 为前提；本 change 只作开发夹具窗口闭环，真窗口 / 联机 / 打完一局人工验收归人工、不标通过。

## 待确认项（如实标注，不冒充已拍板）

- **规格门批准记录** → 「## 规格门」保持 `status: pending`，由人在 `critic` 规格门报告后拍板回填 `approved` + 四件套指纹 + `approved_by` + `date`；AI 未 self-approve、不拿沉默当授权（`CODEBUDDY.md §8/§9`）。**拍板前不得开工**（`tasks.md` 抬头）。
- **D3 口径差（AI × lockstep 接合）** → `WC3-MELEE-RULES.md:59`（§0.3 T5「架构未定 / 待确认」）与 `:251`（R12.7「2026-11-29 已拍板：权威侧计算 AI、命令注入 lockstep 帧流、其余端重放」）不一致；另 `R12.7:251` 的「命令注入 lockstep 帧流」与 `lockstep-networking/spec.md:12`「AI 决策 MUST NOT 作为独立命令注入 `CommandBatch`」措辞张力。第一轮 `reference-researcher` 曾建议 design 按「主 spec + R12.7 已拍板口径」并列表述，经规格门 R7 订正后明确：主 spec 契约与 R12.7 拍板结论**并非已统一口径**、联机侧口径**仍未裁决**、**本 change 边界不依赖该裁决**（见 `design.md` D5 / Open Questions），张力交规格门 / 人拍板、不自行解读。**本 change 不改写规则条文**（§14 第 2 条回到人拍板、注明日期与依据、不静默改规则），只在 design 如实登记。
- **主城 `unit_def:0` 登记下 `tier_requirement_met` 是否命中** → 训练命令的 `unit_def` 是训练目标 `DefId`（与 `defs.units()` 同源、`complete_production` 查表必命中，C8 / 规格门 R2）；真正待实证的是 `tier_requirement_met → current_town_hall_tier(player)` 是否因主城定义登记而拒绝训练，由 apply 阶段 CPU 回归按代码实际口径精确化（`TownHallTier` 值域仅 T1/T2/T3、默认 T1、`tier_requirement` 为 `Some` 时才比对，规格门 R-b，不用「tier 计为 0」措辞）。若命中显式拒绝，属实现期发现，须如实登记为已知限制或回到人拍板，不静默改 `w3-core`。
- **参考缺口（五参考项目无直接答案）** → FNV 空间接线 / `EntityId→DefId` 关联 / 从真实 `Spawn` 反查主城 / 两 AI 路径长期关系 / 「打完一局」ADR 0002 逐帧哈希口径的 CPU 验收结构；按 reference-researcher 报告如实登记、回规格门由人拍板、不臆造。
- **规则文档同步结论** → 规格门预置「倾向无需同步」，以 `tasks.md` 收尾复核为准；若判需同步须按 §14 第 2 条回到人拍板、注明日期与依据。
- **真窗口 / 打完一局人工验收** → 一律「未执行 / 待人工」，CPU 回归与离屏截图 MUST NOT 冒充（p13 8.x / `WC3-MELEE-RULES.md` §14 第 5 条）。
- **push / CI 双平台 / 归档** → 归人工，不标通过（`CODEBUDDY.md §4`）。

## 停止条件（追加阶段 / 归档前）

1. 承重约束 C1–C10 逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；规格门批准由用户拍板、AI 未 self-approve。
3. 不以「预设问题问完」「问了 N 轮」当收敛；批准由用户拍板、不拿沉默当授权。
4. 可玩入口接线 + CPU 回归（含形态①改坏验红）+ 全量门禁 + 本地中文提交完成，`critic` 代码门 `blocker = 0`。
5. 不把「CPU 回归全绿」写成「真窗口 / 联机 / 打完一局已验收」；不把「design 引用 `R-x.y`」冒充「规则已实现」；不把「本地开发夹具窗口闭环」冒充「1.0 联机验收达成」。

## 规则文档同步

- 结论（**规格门预置，以 `tasks.md` 收尾复核为准**）：倾向**无需同步** `docs/references/WC3-MELEE-RULES.md`。依据：本 change 是装配层可玩入口接线，不改任何 `R-x.y` 规则条文 / 状态标记 / 编号、不新增 / 重排 S / `R-x.y` 编号、不改 §15 变更记录、不改参考项目数量（仍五个）；四件套 `design.md` 引用 `R1` / `R1.4` / `R11.1` / `R12.4` / `R12.7` / `R10.5` / `R13.1` 只作**需求依据**（`CODEBUDDY.md §9` / 附录三态判定），MUST NOT 冒充「规则已完整实现 / 已人工验收」。收尾复核（tasks 4.3）MUST 额外明确判据「可玩入口 AI 接线是否构成 R11 / R12 的**实现态增量**、需按附录三态判定在对应覆盖行末列留痕」，不以「未改条文」一律判无需同步（`critic` 规格门 R6）；若判构成增量须按 §14 第 2 条回到人拍板、注明日期与依据。D3 口径差（§0.3 T5 / R12.7）按 §14 第 2 条**回到人拍板**、本 change 不改条文、不静默改规则；真窗口 8.x 人工清单保持「未执行 / 待人工」、不标通过。
- 预置结论若为收尾复核推翻（判需同步）：**仅在相关 R 覆盖行末列与 §15 变更记录追加「可玩入口 AI 闭环实现状态」**，MUST NOT 改任何 `R-x.y` 条文 / 状态标记 / 编号；按 `WC3-MELEE-RULES.md` §14 第 2 条回到人拍板、注明日期与依据、不静默改规则。
- 结构门禁：`tools/verify_all.py::rule_doc_sync_check()` 仅对过规格门 `status: approved` 且 `design.md` 含 `R\d+` 的玩法 change 校验本小节存在且非空；本 change 已按 C10 引用规则编号，`status` 拍板后为 `approved`，本小节保持非空。语义真实性由 `critic` 清单第 13 项复核，机械门禁只校验结构、不冒充语义验证。

## 成文修订台账（第一轮 critic 复核，2026-12-04）

> 小节命名约束：本标题 MUST NOT 以 `规格门` / `规则文档同步` / `承重约束` / `拍板决策` / `待确认项` / `省略说明` 任一门禁前缀开头——`tools/verify_all.py:135-140` 的 `memo_section_body()` 按 `startswith(prefix)` 返回**首个**匹配小节，以 `规格门` 开头的附加小节会遮蔽规范「## 规格门」小节、使 `spec_gate_check()` 把 `status` 读成 `None`（与归档 `2026-12-04-p21-keybt-fnv-normalization` B1 同源）。规范「## 规格门」小节须保持为文件内首个 `规格门` 前缀小节。

只读 `critic` 第一轮规格门报告结论 **`blocker = 0`**（四件套一致、C1–C10 证据锚逐条真实可打开、无裸 `C11`、无把 AI 归纳写成「用户已确认」、alternatives↔台账一致、14 个 Scenario 全有可执行验证、人工清单诚实、`status: pending` 未 self-approve、参考对照第 12 项合规、架构硬红线未触及、规格锁定机械约束成立）。7 条 residual 均为内容层精确化、非阻断；按 `CODEBUDDY.md §8` 在批准回填前同步订正四件套与纪要：

- **R1（编译风险，必改）**：`design.md` / `specs/melee-playable-closure/spec.md` / `tasks.md` 的 `entity_defs` 由 `BTreeMap<EntityId, DefId>` 统一为 `BTreeMap<u64, DefId>`（键 = `EntityView.id` 的 `u64`、`AiLayout` 的 `EntityId` 经 `.value()` 投影），与 `ClientApp::with_entity_defs`（`app.rs:325`）签名一致，避免 apply 组 2 编译失败诱发规格解锁。
- **R2（C8 措辞精确化）**：`decision-memo.md` C8、`design.md` 诚实边界 / Risks 第 1 条把「AI 训练目标与 producer 分属两个空间」订正为「训练命令 `unit_def` 是训练目标 `DefId`（与 `defs.units()` 同源、`complete_production` 查表必命中），真正待实证的是 `tier_requirement_met → current_town_hall_tier(player)` 是否因主城 `unit_def:0` 登记而拒绝训练」；结论（CPU 回归实证、不静默改 `w3-core`）不变。
- **R3（FourCC 先例不拔高）**：`design.md` D2 / `decision-memo.md` C7 锚 / `tasks.md` 1.1 明确 `real_map.rs:190-206` `unit_marker` 只提供粗粒度 FourCC 分类**方法**（不区分主城 / 农民），主城 / 农民细分由 `ClosureLayout` **新增**。
- **R4（台账边界）**：「## 被否方向台账」抬头声明只收方向级否决、实现级备选见 `design.md` 各 D alternatives。
- **R5（WARNING 归因）**：`tasks.md` 3.4 注明 `>500 字 requirement` 类 WARNING 属存量主 spec、与本 change delta 无关。
- **R6（收尾判据）**：「## 规则文档同步」与 `tasks.md` 4.3 追加明确判据「可玩入口 AI 接线是否构成 R11 / R12 实现态增量、需按附录三态判定在对应覆盖行末列留痕」，不以「未改条文」一律判无需同步。
- **R7（口径不并列表述）**：`design.md` D5 / Open Questions 明确主 spec 契约与 R12.7 拍板结论**并非已统一口径**、联机侧口径仍未裁决、**本 change 边界不依赖该裁决**，交规格门 / 人拍板。

修订只动 `proposal.md` / `design.md` / `specs/**` / `tasks.md` 与 `decision-memo.md`（纪要不在指纹集合），未 apply 任何实现代码；**四件套正文已改 → 指纹从成文初版 `e32bfb28…` 变为 `17550d0c6442540f1fe9054f672efe0f11ac8cd94c23b3cbe8b8d717a7937fa6`**（实跑 `verify_all.py --fingerprint`）。另修本轮主 agent 新引入的 **B1**：新增台账小节标题初稿「## 规格门第一轮 critic 复核与成文修订」以 `规格门` 开头且排在规范「## 规格门」之前，`memo_section_body()`（`verify_all.py:135-140`）按 `startswith(prefix)` 取首个匹配 → `spec_gate_check()` 把 `status` 读成 `None`；已把标题改为「## 成文修订台账…」（不以任何门禁前缀开头）+ 加命名约束说明，规范「## 规格门」恢复为首个 `规格门` 前缀小节。B1 验证：全量 `verify_all.py` 唯一 `[fail]` 回到 `invalid spec gate status 'pending'`（fail-closed 预期）、指纹 `17550d0c…` 不变；临时副本反事实验证 `approved` + 指纹回填后 `spec_gate_check()` 转绿、`fpr matches = True`（仓库文件 `status: pending` 原样未动、未 self-approve）。

**第二轮 `critic` 规格门复审（只复审改过的部分，§9 两轮上限已用满）结论 `blocker = 0`**：7 条 residual 在各自指定位置均已订正且准确消除（R1 类型一致经 `app.rs:325` 逐字核对、R2 机制与 `sim_match_items_faction.rs` / `sim_match_world.rs:1215-1244` 一致、R3 `real_map.rs:191-208` 粒度核实、R4–R7 落地）；B1 已修复；`openspec validate --strict` valid、6 条 Requirement / 14 个 Scenario WHEN/THEN 齐全、正文全部 ≤500 字、规则文档同步与参考对照小节未被破坏、`status: pending` 如实、无 self-approve。按 §9 不再开第三轮完整 `critic`，可交人拍板批准规格门。

- **R-a（proposal.md:9 第 4 处口径）**：`proposal.md:9` 仍写「`entity_defs`（`EntityId → DefId`）」概念描述、`design.md` / `spec.md` / `tasks.md` 三处已统一为 `BTreeMap<u64, DefId>`；critic 明确「该处是中文箭头概念描述、非类型声明，编译风险已由 R1 消除、改它会使 `17550d0c…` 漂移」，**本轮不改正文**。此处如实登记：**类型签名以 design / spec / tasks 三处为准**；若 apply 期按 §8 动四件套，再统一 proposal 措辞并重算指纹、重走规格门。
- **R-b（design.md Risks「tier 计为 0」措辞）**：`TownHallTier` 值域仅 T1/T2/T3、默认 T1、`tier_requirement` 为 `Some` 才比对；该数字明确标「待实证、不臆造」、应用期精确化即可，**本轮不改正文**（改 design.md 会使指纹漂移、且两轮复审已用满），登记为 apply 期按代码实际口径表述、不要求再复审。
- **R-c（待确认项历史输入记录）**：已把本纪要「D3 口径差」待确认项里「reference-researcher 建议按主 spec + R12.7 已拍板口径表述」订正为 R7 口径（并非已统一、联机侧仍未裁决、本 change 边界不依赖裁决、交人拍板）；纯 memo 改动不触发 §8 解锁、指纹 `17550d0c…` 不变。

上述 3 条为第二轮新发现的字面 / 精度残留、均非阻断、如实登记不冒充已解决。`critic` 代码门另在 apply 后按全清单复核。

## 规格门

- status: approved
- fingerprint: 17550d0c6442540f1fe9054f672efe0f11ac8cd94c23b3cbe8b8d717a7937fa6
- approved_by: 用户（2026-12-05 会话，经 `AskUserQuestion` 拍板「批准规格门（推荐）」+「确认边界（推荐）」）
- date: 2026-12-05
- reason: 四件套成文 + `reference-researcher` 参考对照报告 + 两轮 `critic` 规格门复审（`blocker = 0`）已完成；7 条 residual 已订正、小节标题遮蔽门禁的 B1 已修复并经反事实验证，四件套指纹 `17550d0c…` 实算无漂移、`tasks.md` 17 项全 `[ ]` 未 apply 任何实现代码。批准记录由用户回填，AI 未 self-approve、不拿沉默当授权（`tools/verify_all.py::spec_gate_check()`）。apply 边界经用户一并确认：只做本地开发夹具窗口 AI 接线，不碰联机 `CommandBatch` / `w3-net` / `w3-relay` / 双模式，不裁决 §0.3 T5「待确认」与 R12.7「已拍板」口径差，不把本地闭环冒充 1.0 联机验收，真窗口 / 打完一局人工验收归人工、不标通过。批准前 `spec gate: invalid spec gate status 'pending'` 属 fail-closed 预期信号、非文档缺陷。

## 实施证据

> 本小节标题不以 `规格门` / `规则文档同步` / `承重约束` / `拍板决策` / `待确认项` / `省略说明` 任一门禁前缀开头，不遮蔽 `memo_section_body()` 的首个匹配（`p21` B1 / 成文修订台账命名约束）。纪要不在四件套指纹集合内。

- **规格门批准与成文提交**：`AskUserQuestion` 2026-12-05 用户拍板「批准规格门（推荐）」+「确认边界（推荐）」；回填 `status: approved` / `fingerprint: 17550d0c…` / `approved_by` / `date: 2026-12-05`；`CARGO_BUILD_JOBS=1 python tools/verify_all.py` → `[check] spec gate OK`、`[check] rule doc sync OK`、`[check] decision memo OK`、`Verification OK`；编码 661 files OK、`openspec validate --strict` valid；本地中文提交 `c074048 docs: 新建 p22 可玩入口闭环接线规格并通过规格门`（9 files / 382 insertions）。
- **组 1（tasks 1.1–1.4）**：新增 `crates/w3-client/src/melee/closure_layout.rs`（装配层纯函数 `ClosureLayout::derive(map, view, defs)` / `into_ai_layout()`）+ `closure_layout_tests.rs`（3 个零资产合成 fixture 回归），`melee/mod.rs` 注册 `pub mod closure_layout;`。`ClosureLayout` 输出 `{ai_hall, ai_peasants, ai_mine, local_hall, enemy_hall, entity_defs: BTreeMap<u64, DefId>}`；按 FourCC 分类（`real_map.rs::unit_marker` 方法参考、主城 / 农民细分新增）+ `owner_to_player` 同口径席位投影 + 冻结坐标（`w3_app::freeze_f64`）与 `read_view()` 的 `EntityView` 精确关联，同坐标多摆放按 `(creation_number, 原始索引)` 稳定序与读回实体按 `EntityId` 稳定序一一配对、数量不等显式报错；缺 AI 主城 / AI 农民 / 金矿 / 双方主城不可区分 MUST 显式报错（`ADR 0004`）。`entity_defs` 只登记 `definition_id(type_id)` 命中当前对局 `defs.units()` 的 FNV 键、缺关联沿用既有 `kind_of` 显式回退、不冒充权威关联（D2 诚实边界）。金矿按到 AI 主城冻结坐标的曼哈顿距离取最近、平局按稳定 ID 序。`w3-core` / `w3-app` / `w3-net` / `w3-relay` 零改动。
- **组 1 门禁实跑**：`cargo check -p w3-client --lib` exit 0；`CARGO_BUILD_JOBS=1 cargo test -p w3-client --lib closure_layout` → 3 passed / 0 failed / 零 warning；`cargo fmt --all` / `--check`、`CARGO_BUILD_JOBS=1 cargo test -p w3-client --lib` → 141 passed / 0 failed；`python tools/check_encoding.py` → 663 text files OK；`python tools/check_source_conventions.py` → 253 Rust files OK；`python tools/check_code_budget.py` → `over_limit_files=0 over_limit_functions=0`。
- **形态① / 改坏验红 A-B 对照（tasks 1.3）**：测试内 `defect_state_fails_real_entity_criterion` 构造缺陷态把 AI 主城 / AI 农民读回 ID 换成合成整数段常量 `[9001, 9002, 9003]`，经同一生产装配路径 `derive` 注入同一判据 `layout_entities_are_real`，元断言证明缺陷 ID 不在真实实体集合、判据非恒真；正式态判据通过、缺陷态必失败。另做源码级 A-B 改坏验红留档：临时把 `closure_layout.rs` 的 `let (ai_hall, ai_pos) = ai_halls[0];` 改为 `local_halls[0];`（敌方主城误用本地主城），`cargo test -p w3-client --lib closure_layout` → `FAILED. 1 passed; 2 failed`，两条失败均 `closure layout: reason=town_halls_not_distinguishable local=ai`（`exit=101`）；字节级恢复后复跑 → `3 passed; 0 failed`，`grep -c` 确认 `ai_halls[0]` 恢复为 1 处、`git status --short` 无残留。
- **规格锁定**：本批只改 `crates/w3-client/**`、`tasks.md` 复选框 `[ ]→[x]` 与 `decision-memo.md`（纪要不在指纹集合），`tasks.md` 复选框归一化后四件套指纹仍为 `17550d0c…`、不触发 §8 规格解锁。
- **如实边界**：FourCC 主城 / 农民集合按 melee 常用 `htow`/`hkee`/`hcas`/`ogre`/`unpl`/`etol` 等与 `hpea`/`opeo`/`uaco`/`ewsp` 登记，`definition_id(type_id)` 与本机 SLK 表 `def.id` 主键口径未必一致（D2 诚实边界 / Risks 第 2 条），`entity_defs` 未命中部分不登记、由既有表现层回退处理，不静默造假关联；组 2 才把本布局接进 `melee.rs` 可玩入口，本批不接线、不声称一局闭环已达成。
- **组 2（tasks 2.1–2.4）**：`crates/w3-client/examples/melee.rs` 由 `FixedStepClient::from_match(real.sim)` 单一装配改为 `MeleeDriver::from_real_match(FixedStepClient::from_match(real.sim), layout.enemy_hall, ai_commands)`；`FixedStepClient::from_match` / `ClientApp::new` / `MeleeDriver::new` 签名行为一字不改（A 组夹具零退化）。装配顺序：先 `real.sim.step()` 执行第 0 帧已提交的真实摆放 `Spawn`，再 `ClosureLayout::derive(&parsed, &view.entities, real.sim.definitions())` 按提交后只读视图派生布局，再 `AiScript::from_definitions(real.sim.definitions(), layout.clone().into_ai_layout(), AI_HORIZON_FRAMES)` 产帧冻结外部命令脚本，`AI_HORIZON_FRAMES = 30 * 60 * 30`（30 分钟逻辑帧，末尾确定性 `Leave` 结算兜底）。builder 链新增 `.with_entity_defs(layout.entity_defs)`，注入点在装配层仅 1 处；`.with_entity_models(real_map.entity_models)` 保持既有，缺键沿用 `default` 程序化几何回退。模块级文档补 AI / 胜负装配链路与「只做本地开发夹具窗口、AI 脚本 MUST NOT 进联机 `CommandBatch`」（C9）。`w3-core` / `w3-app` / `w3-net` / `w3-relay` 零改动。
- **组 2 回归（tasks 2.3）**：`closure_layout_tests.rs` 追加 3 个入口接线测试 `entry_ai_commands_hit_same_definitions_and_fixed_tuples` / `entry_driver_definitions_are_same_source` / `entry_melee_example_is_wired_to_driver_and_entity_defs`（复用组 1 零资产 fixture 与同源 `FrozenDefinitions`）：断言 AI 命令定义目标全落在当前对局 `units/abilities/upgrades/items` 键集合、实体目标全落在真实 `read_view()` 实体集合、帧冻结 `(execute_frame, player_id, sequence)` 四元组固定且无重复、脚本本身按稳定序、`SetAi{false}` 恰好 1 条（单一命令源）、`player_id == AI_PLAYER`、`MeleeDriver::definitions()` 与装配期 `defs` 同源且 `content_hash()` 一致；源码级断言为辅助判据并带 `.with_entity_defs(` 出现次数与 inner 存在的元断言，主判据为真实 CPU 回归。`cargo test -p w3-client --lib closure_` → 6 passed / 0 failed / 零 warning。
- **组 2 门禁实跑**：`cargo fmt --all` / `--check`、`CARGO_BUILD_JOBS=1 cargo test -p w3-client --lib` → 144 passed / 0 failed、`CARGO_BUILD_JOBS=1 cargo check -p w3-client --example melee` exit 0、`python tools/check_encoding.py` → 663 text files OK、`python tools/check_source_conventions.py` → 253 Rust files OK、`python tools/check_code_budget.py` → `over_limit_files=0 over_limit_functions=0`。四件套指纹 `17550d0c…` 不变（`tasks.md` 复选框归一化 + 纪要不进指纹集合），未触发 §8 规格解锁。
- **组 2 如实边界**：`real_map::assemble_from` 返回的 `entity_models` 在无本机模型资产时为空表，动态模型段键解析沿用既有 `Scene` + `ModelLibrary::resolve_with_reason` 链路并以 `default` 程序化几何回退；`type_id → entity_models` 的精确绑定属既有表现层能力，本 change 只注入 `entity_defs`（FourCC → FNV `DefId` 的只读关联）供 HUD / 输入翻译 / 迷雾派生，MUST NOT 新建第二条模型绑定、不进权威状态 / 哈希 / 快照（R10.5）。`real.sim.step()` 在窗口启动前执行 frame-0 spawn、使窗口从 tick 1 起，属装配层接线且不动 `w3-core`；AI 脚本只进本地 `MeleeDriver`、不进联机 `CommandBatch`。真窗口 / 打完一局人工验收仍未执行、不标通过；一局闭环 CPU 回归由组 3 交付。
