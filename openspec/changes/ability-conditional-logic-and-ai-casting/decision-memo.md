# 决策纪要 — `ability-conditional-logic-and-ai-casting`

> 取料纪律：基于仓库 artifacts 与本机只读核实回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | C9 已把三项范围登记为 Non-Goals / 待确认项，明示「由后续独立 change 规格门拍板」 | `openspec/changes/archive/2026-12-26-ability-semantics-anchor-reconciliation/design.md:12,40`、`decision-memo.md:39` |
| C2 | 现状缺口：`semantic_effects()` 只按 `value_slot` 取单值；`MetaDataField` 只解析 6 列；`run_ai` 中性回落只发 `Gather` | `crates/w3-core/src/ability_semantics.rs:1132`、`crates/w3-content/src/metadata.rs:17`、`crates/w3-core/src/sim_match_world.rs:1493` |
| C3 | 固定提交实测锚：`POLARITY_DAMAGE_SHARE` `:866`、`POLARITY_SPELLS` `:1278`、`AHhb` `:1701` / `AUdc` `:1722`、`waveSchedule` `:1054`、`chainFrom` `:1150`、`AOcl` `:2570` / `AOhw` `:2589`；`fieldBelongsTo` `objectData.ts:825`、`field` 路由 `:929`、`data` 1–9 落槽 `:1005`；`AbilityRegistry.meta` `abilities.ts:1438`、`:1825` | `git show f66d2830:<path>`（本会话只读复核）；固定提交锚 `docs/references/UPSTREAM.md:15` |
| C4 | 本机合法导出实测：`AbilityMetaData.json` 748 行 / 680 行含 `useSpecific`（286 组）、`data` 1–9、`displayName` `WESTRING_AEVAL_*`；`AbilityData.json` 的 `AOcl` `DataC1=0.15`、`AOhw` `DataC1=0.25`、`AHbz` `DataA1=6`/`DataB1=30`/`Cast1=1`；`UnitBalance.json` `type` 列 82 行含 `undead` | 本会话只读 Python 抽取命令输出（仓库外本机导出目录）；`crates/w3-export/src/export/mod.rs:79` |
| C5 | AI 决策分层与「AI 与玩家同一可用性门」：`ai/casting.ts:497,605,613,618`、独立 pass 时钟 `ai/index.ts:232`；本项目既有接缝 `run_ai` / `run_jass_ai` / `jass_action_to_command` | `git show f66d2830:<path>`；`crates/w3-core/src/sim_match_world.rs:1493,1609`、`crates/w3-core/src/jass_vm.rs:538` |
| C6 | 指纹与规格门机械校验口径 | `tools/scripts/verify_all.py:175-199,203-248`；指纹 `46ce12df802d727a1fa6391ba549c4dd662f28ad4a1a8f1d90bcb9a8bd092203` |

## 拍板决策（含被否备选与理由）

- **P1 用独立 OpenSpec change 收口三项范围**（用户本会话明确「继续实施 下一批（C9 Non-Goals 已登记）……继续按独立 OpenSpec change 推进」）。被否：按「1.0 迭代砍流程」口径直接落盘（C8/C9 已确立后续批次走规格流程，`feedback_speed_scope` 与 `CODEBUDDY.md §8`）。
- **P2 `useSpecific` 走定义层内容身份通道**（D1）：内容层解析四列 → app 派生键注入 → `compute_defs_hash` 非空追加。被否：Rust 常量表转录（冻结运行时语义、绕过 ADR 0004）、写进运行态（触发三版本号 bump）。
- **P3 条件逻辑为静态规则表 + MetaData 槽位门控**（D2）：缺表 / 合成夹具逐字节回落 C9。被否：消费点逐分支加 code 特判（破坏单一出口）、转录 `CAST_RULES` 全表或 `Math.pow`（浮点入权威层）。
- **P4 分数列补 `data_fixed` Q47.16 raw**（D3）、**亡灵分类走既有 `FactionUnitRole`**（D4）。被否：把 `data` 改成定点（缩放既有金额、破坏 C8/C9 回归）、新增单位运行态 `is_undead` 字段或 `DefId` 白名单。
- **P5 AI 施法决策落在 `run_ai` 中性回落路径**（D5），决策计数写既有 `pending_tasks`、内部 `Cast` 不入帧批。被否：独立 AI 施法时钟 / 第二套决策源 / AI 命令入帧批。
- **P6 编译 / 测试 / 格式化 / 全量门禁在 Debian13 VM**（`feedback_dev_only_in_debian13_vm`），本机只做文件编辑与 `tar` 同步；golden hash 两次实跑复核、真窗口人工验收与 CI 双平台归人工 / VM、不代签。

## 被否方向台账

- 复制 `openwar3` TypeScript 源文件进 `crates/`：被否，按 ADR 0001 2026-12-26 复核记录只用 Rust 重写等价逻辑、不复制源文件、不引入依赖 / 子模块，`NOTICE.md` 登记来源与许可证。
- 把 `WarsmashModEngine`（AGPLv3）代码复制进仓库：被否，只读语义参考、复核点不放宽。
- 把 openwar3 结论当 WC3 玩法 / 数值 / 规则事实来源：被否，`UPSTREAM.md` T7 边界，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威。
- 以 CPU 回归代签真窗口人工验收：被否，`CODEBUDDY.md §10` 人工独占与附录三态判定。
- 升级 JASS VM 来承接技能：被否，用户 2026-12-26 拍板「不升级 JASS VM、技能走 code 分派」。

## 参考对照记录（CODEBUDDY.md §9 串联）

- 「一次参考对照」：`reference-researcher` 按 `UPSTREAM.md` 矩阵 T7 产出对照报告（三条结论 + 参考缺口 + 许可证核对），结论落 `design.md`「## 参考项目对照」，逐锚复用 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md`。
- 「一次考古对照」：`openwar3-archaeologist` 对固定提交 `f66d2830` 产出 12 条带 `路径:行号` 锚的考古报告（只读、对话内产出、不新建报告文件）；结论 10 已就地订正为 `[已核]` 行号映射 + 口径差 `[待核]` 登记，ADR 历史锚不改写。
- 「规格门」：`critic` 按清单第 7 / 10 项审四件套一致性；「代码门」：apply 收尾后由 `critic` 全清单复核（第 12 / 13 / 14 项核参考对照 / 规则文档同步 / 考古锚边界）。

## 待确认项

- 真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。
- 逐 code 规则只覆盖极性 / 波次 / 弹射三类共 4 个 code 组，其余 209 个 code 仍走 C9 静态语义表；「213 个 code 逐项语义对齐」与「规则已完整实现」不在本 change 结论内，归后续批次或人拍板。
- 上游 tooltip / 自述数值（0.5 半额、0.15/0.25 衰减、Cast1=1 波间隔）不作 WC3 数值事实冻结；本 change 只以本机合法导出表运行时提供真值（ADR 0004），与 `WC3-MELEE-RULES.md` 的 `R-x.y` 冲突时回人拍板、不静默改规则。
- 规格门 residual：`UPSTREAM.md:90` T7 边界措辞与 2026-12-26 拍板后的 ADR 0001 / `CODEBUDDY.md §6` 口径漂移（`useSpecific` 属 T3），归 `docs-owner` 核定，本 change 不改权威矩阵、已如实登记边界与参考缺口。
- 规格门重审新 residual（非 blocker，如实登记）：`design.md:21` / `tasks.md:20` / `proposal.md:26` 仍把「A-B 对照」（`CODEBUDDY.md §5` 形态②）挂在「形态①」名下，仅措辞错位、反向验证证据未缺失，归后续收口。
- `UPSTREAM.md:15` 登记的 `C:/open_rts/openwar3` 实为 `.lnk` 快捷方式，真实 checkout 在 `E:/learn/projects/ts/openwar3`；本轮全部固定提交锚用该 checkout 的 `git show f66d2830:<path>` 实测（`C3` / `C5`），路径登记归 `docs-owner` 核定、本 change 不改权威矩阵。

## 规则文档同步

- **结论：需要同步，apply 收尾按 §14 第 5 条执行。** 本 change 属玩法 change（`proposal.md:5` / `tasks.md:3` / 两个 delta spec 与 `design.md` D1–D6 均引用 `R6` / `R7.6` / `R5.3` / `R12.7` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`；规格门 residual 已就地补齐 D1–D6 的规则号与核实状态），MUST 在 `WC3-MELEE-RULES.md` 附录 R6 / R12 行末列就地追加结论、§15 追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「`useSpecific` 四列语义与定义层内容身份、逐 code 条件逻辑三类规则、AI 施法决策复用 `run_ai`」；实现状态仍按附录三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。

## 移植文档同步

- token `openwar3`：就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚（固定提交行号）、`useSpecific` 四列路由结论、条件逻辑与 AI 施法对照；索引 `updated: 2026-12-26`、`reports/00-索引.md` 追加条目；`docs/INDEX.md` 分层索引篇目数不变。
- 归档前已由 `port-doc-syncer` 按 token 完成回写（就地更新、无新增 / 重编号），共 6 文件：`docs/porting/openwar3/details/01-技能语义注册表与分派.md`（补 `useSpecific` 四列路由、三类条件规则、AI 施法决策的 `[已核]` 锚与 §5.2–§5.4）、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md`（把「未接 MetaData / 逐 code 条件逻辑 / AI 决策」就地订正为 C10 已接）、`docs/porting/00-索引.md`、`docs/porting/openwar3/00-索引.md`、`docs/porting/comparison/00-索引.md`、`docs/porting/reports/00-索引.md`（追加第 16 条，带固定提交锚与 `[已核]` / `[取舍]` 标记）。
- 验证：`python tools/scripts/check_porting_docs.py` → `files=24 violations=0 selftest=ok`（`cases=29 failed=0`）；`check_encoding.py` OK。`UPSTREAM.md:90` T7 口径漂移在知识库如实登记为「已登记、待 docs-owner 核定」，未改权威矩阵。

## 规格门

- status: approved
- fingerprint: 46ce12df802d727a1fa6391ba549c4dd662f28ad4a1a8f1d90bcb9a8bd092203
- approved_by: 用户（2026-12-26 本会话「继续实施 下一批（C9 Non-Goals 已登记）……继续按独立 OpenSpec change 推进」放行；按 C9 规格门先例由 spec-steward 回填，critic 规格门报告复核四件套一致性）
- date: 2026-12-26

## 验证记录（apply 收尾）

- Debian13 VM 全量验收（重构后复跑 `/tmp/c10_final2.log`）：`cargo test --workspace --no-fail-fast` `EXIT=0` / 138 组 ok / 0 failed；`cargo test -p w3-core --test determinism` 35 passed；`cargo fmt --all -- --check` `FMT_EXIT=0`；`check_code_budget.py` `Code budget OK files=357 over_limit_files=0 over_limit_functions=0`；golden hash 两次实跑同为 `0xaf2ac97d2437a5dc`。`check_encoding.py`（1093 文件）/ `check_source_conventions.py`（355 Rust 文件）/ `check_porting_docs.py`（`files=24 violations=0 selftest=ok`）/ `openspec validate --strict` / `decision_memo_check()` / `spec_gate_check()` / `rule_doc_sync_check()` 全过（本机只读执行；VM 无 `.git` 数据，`check_encoding.py` / `check_source_conventions.py` 在 VM 内因 `git ls-files` 不可用以既有预期退出，不冒充通过）。`inject_export` 端到端（VM `local_data/tables/Units/AbilityMetaData.yaml` 为仓库外本机导出）：`ability_catalog=799 ability_levels=978 ability_semantic_codes=799 ability_behaviors=367`，只输出聚合计数。
- 专项回归 14 项：`crates/w3-app/tests/ability_conditional_logic.rs` 9 passed（`useSpecific` 归属判定 / 槽位派生 / 定义层身份 / 极性半额与反转 / 多波 / 弹射衰减，含形态①反例元断言）、`crates/w3-core/tests/ai_casting_decision.rs` 5 passed（双实例逐帧一致 / 内部命令不入帧批 / 快照往返 / `pending_tasks` 漏接验红）。
- **形态① A-B 改坏验红**（VM，改坏被测代码、非只换夹具）：① 把 `ability_conditional.rs` 的 `decay_amount` 衰减因子改成恒 `SCALE`（`let factor_raw = SCALE;`），`chain_rule_decays_each_hop_with_fixed_point_math` 输出 `FAILED. 0 passed; 1 failed`，恢复后 9 passed；② 把 `ConditionalRule::active` 的槽位门控改成 `.all(|_| true)`，`polarity_half_damage_and_reverse` 报 `reason=c9_damage_and_heal_chain` 并 `FAILED. 0 passed; 1 failed`，恢复后 9 passed。输出留档 `/tmp/c10_ability_conditional.bak` 与本纪要。
- **如实登记**：`hash_faction_unit_roles` 追加 `is_undead` 定义层字节使 `gameplay_architecture_reverse_validation.rs` 的分层哈希链基线按新实现两次实跑重取 `0x4cc355ac5ed4d2a8`（golden hash 不变、三版本号仍 24）；首轮 `check_code_budget.py` 曾报 `gameplay.rs=2022` / `sim_match_world.rs=2016` 超 2000 硬阈值，按 §2 把 `run_ai_casting` 外置到 `sim_match_ai_casting.rs`、把 MetaData 槽位构造与定义哈希尾段外置到 `gameplay_meta_slots.rs` 后复跑 `over_limit_files=0`，不冒充一次通过。存在既存 `gameplay_tests.rs` unused import warning（非本 change 引入）。
- 规格门 `critic` 复核：首报 2 blocker + 3 residual，就地收敛后重审「2 blocker 已消、无新 blocker」；重审新 residual（非 blocker）为三处把形态② A-B 挂在形态①名下的措辞错位，反向验证证据未缺失，已登记归后续收口。代码门 `critic` 全清单复核结论待回填。
