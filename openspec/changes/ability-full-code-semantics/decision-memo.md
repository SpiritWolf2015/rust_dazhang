# 决策纪要 — `ability-full-code-semantics`

> 取料纪律：基于仓库 artifacts 与本机只读核实回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | C10 已把「规则只覆盖少数 code 组、绝大多数 code 仍走 C9 静态语义表」登记为后续批次 | `openspec/changes/archive/2026-12-26-ability-conditional-logic-and-ai-casting/design.md:32`、`decision-memo.md:43` |
| C2 | 现状：`ABILITY_SEMANTICS` 213 条、每条单个 `value_slot`；`Wave` 用合成常量；AI 固定取第一个敌对目标 | `crates/w3-core/src/ability_semantics.rs:42`、`crates/w3-core/src/sim_match_combat.rs:900`、`crates/w3-core/src/sim_match_ai_casting.rs:16` |
| C3 | 固定提交实测：`SPELL_HANDLERS` `:1696` 219 命中 / 216 唯一，`kind`/`opts`/`rank` 伪键后与项目 213 白名单一致；`d(lvl,i)` 助手 `:870`、共享 handler `:1645,1659,1067,1150`、多槽位 `:1670,1674,1071-1095,2574,2580`；`objectData.ts:1005` `case "data"` 1–9 减 1 落槽 | `git show f66d2830:<path>`（本会话只读抽取，仓库外 `C:/tmp/c11_spells.ts`）；固定提交锚 `docs/references/UPSTREAM.md:15` |
| C4 | 本机只读抽取统计（213 白名单 + 共享函数展开）：按 code 键切块的 handler body 内 `d(lvl,i)` 逐次出现 240 次、分布 `0×100 / 1×70 / 2×41 / 3×13 / 4×10 / 5×6`；按 `(code, slot)` 去重并配对邻近 `api.*` 动作后得 117 个 code / 243 条 `ActionSlot`（槽位分布 `0×102 / 1×69 / 2×42 / 3×15 / 4×9 / 5×6`），63 个 code 块用多个不同槽位 | 本会话 Python 抽取命令输出（脚本与中间产物不入库，命令与输出见「## 验证记录」）；`crates/w3-core/src/ability_semantics.rs` 白名单；产物 `crates/w3-core/src/ability_code_semantics.rs` 可逐条复核 |
| C5 | AI 目标选择上游锚：`ai/casting.ts:226` `CAST_RULES`、`:627` `wants`、`:681` `pickTarget`（`:690-691` 友敌池分离）、`:715-731` `score`；`ai/plus/casting.ts:46-70` ROLE 优先级 | `git show f66d2830:<path>`；本项目 `crates/w3-core/src/sim_match_ai_casting.rs:16` |
| C6 | 指纹与规格门机械校验口径 | `tools/scripts/verify_all.py:175-199,203-248`；指纹 `991b9772fe9afcca50eb98cb9521ca0cf408cb1f33e9b370268f374d7a2305bd` |

## 拍板决策（含被否备选与理由）

- **P1 用独立 OpenSpec change 收口 C10 登记的后续范围**（用户 2026-12-26「已推送。继续完整实现技能」放行，延续 C1→C10 批次模式）。被否：按「1.0 迭代砍流程」口径直接落盘（C8/C9/C10 已确立后续批次走规格流程，`feedback_speed_scope` 与 `CODEBUDDY.md §8`）。
- **P2 全量表由只读抽取脚本生成、以 213 白名单为界**（D1）：展开共享 handler 函数体、按 `d(lvl,i)` 与邻近 `api.*` 动作配对，按 `(code, slot)` 稳定序登记 `ActionSlot { kind, slot }`；静态可抽取边界如实登记、不冒充 213 个 code 逐项对齐。被否：逐条手工写 213 个 handler（易与固定提交漂移、违背「能自查先自查」）；只靠键表静态配对（共享函数体无法覆盖）。
- **P3 效果链按表 + MetaData 槽位声明消费真值**（D2）：C10 六条精确规则优先且逐字节不回退；未命中时按全量表为每个声明槽位追加 `EffectDef`；未登记 / 缺表 / 合成夹具回落 C9。被否：让全量表替换 C8 的 `value_slot`（破坏既有回归与中性夹具）；把槽位真值塞进运行态字段（触发三版本号 bump 与四处同步）。
- **P4 `Wave` 改用 `effect.amount`**（D3）、**AI 施法目标选择为友敌池分离 + 整数评分**（D4）。被否：新增可注入 `chain_damage` 常量（改 `compute_defs_hash` 布局、超范围）；移植 `CAST_RULES` 全表与 `-Infinity` / `Math.hypot` 浮点评分（经验调参 + 浮点入权威层）；新增独立 AI 施法时钟或第二套决策源。
- **P5 编译 / 测试 / 格式化 / 全量门禁在 Debian13 VM**（`feedback_dev_only_in_debian13_vm`），本机只做文件编辑与 `tar` 同步；golden hash 两次实跑复核、真窗口人工验收与 CI 双平台归人工 / VM、不代签。

## 被否方向台账

- 复制 `openwar3` TypeScript 源文件进 `crates/`：被否，按 ADR 0001 2026-12-26 复核记录只用 Rust 重写等价逻辑、不复制源文件、不引入依赖 / 子模块，`NOTICE.md` 登记来源与许可证。
- 把 `WarsmashModEngine`（AGPLv3）代码复制进仓库：被否，只读语义参考、复核点不放宽。
- 把 openwar3 结论当 WC3 玩法 / 数值 / 规则事实来源：被否，`UPSTREAM.md` T7 边界，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威。
- 以 CPU 回归代签真窗口人工验收：被否，`CODEBUDDY.md §10` 人工独占与附录三态判定。
- 升级 JASS VM 来承接技能：被否，用户 2026-12-26 拍板「不升级 JASS VM、技能走 code 分派」。

## 参考对照记录（CODEBUDDY.md §9 串联）

- 「一次参考对照」：`reference-researcher` 按 `UPSTREAM.md` 矩阵 T7 产出对照报告（5 条结论 + 参考缺口 + 许可证核对），结论落 `design.md`「## 参考项目对照」。
- 「一次考古对照」：`openwar3-archaeologist` 对固定提交 `f66d2830` 产出 7 条带 `路径:行号` 锚的考古报告（只读、对话内产出、不新建报告文件）。
- 「规格门」：`critic` 按清单第 7 / 10 项审四件套一致性；「代码门」：apply 收尾后由 `critic` 全清单复核（第 12 / 13 / 14 项核参考对照 / 规则文档同步 / 考古锚边界）。

## 待确认项

- 考古报告「动作表是否进 `compute_defs_hash` / 状态哈希」与「R7.6 效果组合边界解释」：按 C9 静态表先例（`openspec/changes/archive/2026-12-26-ability-semantics-anchor-reconciliation/decision-memo.md:40`）与 `WC3-MELEE-RULES.md:186` R7.6 条文，本 change 把静态全量表登记为**不进定义哈希 / 每帧状态哈希**的已知限制、效果仍走 `EffectDef` 组合，属可由仓库自查的既有契约口径，不静默改规则、不冒充用户已拍板；若后续要改变先例则回到人拍板。
- 真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。
- 静态可抽取边界（共享 helper / 运行时 `ctx` / `SpellApi` 状态依赖）与「213 个 code 逐项语义对齐」：如实登记为已知限制，不冒充「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定「部分落地」、不升级。
- `UPSTREAM.md:90` T7 边界措辞漂移、`UPSTREAM.md:15` 本地路径为 `.lnk` 快捷方式（真实 checkout 在 `E:/learn/projects/ts/openwar3`）：归 `docs-owner` 核定，本 change 不改权威矩阵；全部固定提交锚以该 checkout 的 `git show f66d2830:<path>` 实测。

## 规则文档同步

- **结论：需要同步，apply 收尾按 §14 第 5 条执行。** 本 change 属玩法 change（`design.md` D1–D5 与 `proposal.md:5` / `tasks.md:3` / 两个 delta spec 均引用 `R6` / `R7.6` / `R5.3` / `R12.7` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`），MUST 在 `WC3-MELEE-RULES.md` 附录 R6 / R12 行末列就地追加结论、§15 追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「全量逐 code 动作 × 槽位语义表、MetaData 槽位声明驱动真值消费、`Wave` 真值结算、AI 友敌池分离」；实现状态仍按附录三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。

## 移植文档同步

- token `openwar3`：就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚（固定提交行号）、全量动作 × 槽位结论与 AI 目标选择对照；索引 `updated: 2026-12-26`、`reports/00-索引.md` 追加条目；`docs/INDEX.md` 分层索引篇目数不变。
- 归档前由 `port-doc-syncer` 按 token 完成 details / 最近索引 / 对照表回写（就地更新、编号不重排），`python tools/scripts/check_porting_docs.py` `violations=0`，结论回填本小节。

## 规格门

- status: approved
- fingerprint: 991b9772fe9afcca50eb98cb9521ca0cf408cb1f33e9b370268f374d7a2305bd
- approved_by: 用户（2026-12-26 本会话「已推送。继续完整实现技能」放行；按 C8/C9/C10 规格门先例由 spec-steward 回填，critic 规格门报告复核四件套一致性）
- date: 2026-12-26

## 验证记录（apply 收尾）

- **C4 抽取命令与输出**（脚本与中间产物不入库，`C:/tmp/c11_spells.ts` 由 `git show f66d2830:src/sim/spells.ts` 只读导出）：以 `^  ([A-Za-z0-9]{4}):` 按 code 键切块、以 `crates/w3-core/src/ability_semantics.rs` 的 `code_id("XXXX")` 213 键为白名单、排除 `kind` / `opts` / `rank`，别名 code 追加共享 `const <fn>: Handler` 函数体；统计 `d(lvl, i)` 逐次出现 240 次、分布 `0×100 / 1×70 / 2×41 / 3×13 / 4×10 / 5×6`、`spells.ts` 全文件 265 次、`SPELL_HANDLERS` 块 `:1696+` 240 次；按 `(code, slot)` 去重 + 邻近 2 行 `api.*` 动作配对（未配对回落 `BuffStat`）得 117 个 code / 243 条 `ActionSlot`，产物 `crates/w3-core/src/ability_code_semantics.rs` 可逐条复核。口径差异来自「逐次出现」与「按 code/slot 去重」两种计数，不写死任一为唯一真值。
- **规格门收敛**：`critic` 规格门首报 2 blocker（C1 计数转述 207 与归档件 209 不符、`sim_match_combat.rs:829` 非 Wave 锚）+ 4 residual，已就地订正为「绝大多数 code 仍走 C9 静态语义表」、Wave 锚 `:900`、槽位分布按明确口径重写、C4 补抽取命令与输出、tasks 1.1 补齐锚表；新文件末尾换行与 `lib.rs` 超长 `pub use` 已修（`check_encoding.py` / `check_source_conventions.py` 通过）。订正后重算指纹并重走规格门。
- **规格门重审**：`critic` 复核「2 blocker 已消、无新 blocker」，指纹 `991b9772…` 与 C6 / 规格门小节一致，`decision_memo_check()` / `spec_gate_check()` / `rule_doc_sync_check()` 全 True、`openspec validate --strict` valid、`check_encoding.py`（1103）/ `check_source_conventions.py`（360）/ `check_code_budget.py` 通过。重审新 residual（非 blocker、归 owner）：`proposal.md:24` / `tasks.md:24` 提 `ai_casting_target.rs` 而 Impact 另列 `ability_wave_truth.rs`（两者均已新增）、`design.md:5` 的 `conditional_effects()` 锚 `:247` 与 Wave 结算锚 `:900` 存在行号漂移，改四件套会解锁规格门故未擅动。
- **Debian13 VM 全量验收**（`/tmp/c11_final.log`）：`cargo test --workspace --no-fail-fast` `EXIT=0` / 141 组 ok / 0 failed；`cargo test -p w3-core --test determinism` 35 passed；`cargo fmt --all -- --check` `FMT_EXIT=0`；`check_code_budget.py` `files=361 over_limit_files=0 over_limit_functions=0`；golden hash 两次实跑同为 `0xaf2ac97d2437a5dc`。`check_encoding.py`（1104 文件）/ `check_source_conventions.py`（361 Rust 文件）/ `check_porting_docs.py`（`files=24 violations=0 selftest=ok`）/ `openspec validate --specs`（59 passed 0 failed）/ 三个结构校验在本机只读执行通过。既存 `gameplay_tests.rs` 的 unused import warning 非本 change 引入。
- **专项回归 10 项**：`crates/w3-app/tests/ability_full_code_semantics.rs` 5 项（全量表规模 / 稳定序 / 伪键排除、多槽位分别取真值、MetaData 槽位门控、C10 规则优先级、未登记 code 回落）、`crates/w3-core/tests/ability_wave_truth.rs` 1 项（`Wave` 真值结算与合成常量反例）、`crates/w3-core/tests/ai_casting_target.rs` 4 项（友方池最缺血优先 / 敌对池选敌席 / 双实例一致 / `pending_tasks` 漏接验红）。
- **形态① A-B 改坏验红**（VM，改坏被测代码、非只换夹具）：① 把 `sim_match_combat.rs` Wave 结算改回 `constants.chain_damage`，`ability_wave_truth` 报 `reason=wave_amount_consumed left: 95 right: 58` 并 `FAILED. 0 passed; 1 failed`，恢复后 1 passed；② 把 `ability_conditional.rs::code_slot_effects` 的 MetaData 槽位门控删掉，`meta_slot_gate_controls_each_action_and_neutral_fixture_falls_back` 报 `reason=only_declared_slot_active left: 3 right: 1` 并 `FAILED`，恢复后 5 passed。输出留档 `/tmp/c11_combat.bak` / `/tmp/c11_cond.bak` 与本纪要。
- **移植文档同步**：`port-doc-syncer` 按 token `openwar3` 就地更新 6 文件（`openwar3/details/01` 新增 §5.5 与 §1–§9 刷新、`comparison/06` 订正 C10 6/207 为 C11 117/243 并补 `Wave` / AI 友敌池行、四份索引与 `reports/00-索引.md` 第 17 条），`check_porting_docs.py` `files=24 violations=0 selftest=ok`；其越界发现「`sim_match_ai_casting.rs` 模块/函数注释仍写 C10 固定取第一敌对目标」已就地订正为 C11 友敌池口径。
- **如实登记**：静态可抽取边界（共享 helper / 运行时 `ctx` / `SpellApi` 状态依赖）与静态表不进 `compute_defs_hash` 属已知限制，不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过。代码门 `critic` 全清单复核结论待回填。
