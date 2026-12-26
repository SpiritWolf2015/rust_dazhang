# 决策纪要 — `ability-residual-truth-and-ai-priority`

> 取料纪律：基于仓库 artifacts 与本机只读核实回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | C11 代码门 residual 与收尾报告把「96 个 code 无静态配对仍走 C9 语义表」「Zone / ChainBounce 等原语仍以登记为主」「AI 施法优先级」登记为后续批次 | `openspec/changes/archive/2026-12-26-ability-full-code-semantics/decision-memo.md`、`docs/roadmap/1.0-gameplay-milestones.md` §8 C11 行 |
| C2 | 现状：`CODE_ACTION_SLOTS` 117 / 213 code 静态配对；`code_slot_effects()` 只对静态表中有且 `has_meta_slot` 的槽位产出效果；`ChainBounce` 用 `constants.chain_damage`；`run_ai_casting` 按 `ability_levels` 稳定键序 | `crates/w3-core/src/ability_code_semantics.rs`、`crates/w3-core/src/ability_conditional.rs`、`crates/w3-core/src/sim_match_combat.rs:815`、`crates/w3-core/src/sim_match_ai_casting.rs:16` |
| C3 | 本机合法导出实测（仓库外）：`AbilityMetaData.json` 748 行 / 26 列，`field=Data` 且 `data` 1–9 按 `useSpecific` 展开得 597 个 code 组，其中 191 个属于项目 213 白名单并声明 Data 槽位；C11 静态表覆盖 117 个，剩余 76 个 code / 230 个声明槽位无静态配对 | 本会话 Python 只读抽取命令输出（不入库）；`crates/w3-core/src/ability_semantics.rs` 213 白名单 |
| C4 | 固定提交实测：`objectData.ts:825,829-831,929,1005-1016`（`fieldBelongsTo` 与 `case "data"` 1–9 减 1 落槽）、`abilities.ts:277-283,1031,1297,1698-1699`（九槽装载与字段含义来自 `AbilityMetaData.slk` 的 `useSpecific` 行）、`ai/casting.ts:220-226,605,613,1084`（命令卡序 / `tryCast` / `classDefault`）、`ai/plus/casting.ts:1228,1265,1269`（ROLE 优先级排序、仅 Computer+）、`spells.ts:2570,2580,2589`（弹射衰减） | `git show f66d2830:<path>`（本会话逐锚只读复核）；固定提交锚 `docs/references/UPSTREAM.md:15` |
| C5 | 上游事实边界：经典 caster `ai/casting.ts:220-226` 自承「技能间偏好未确证」、按命令卡序遍历；优先级排序只存在于 Computer+ 分支。`useSpecific` 属 WC3 数据格式语义（矩阵 T3、主参考 `godot_warcraft3`），openwar3 不作 T3/T4/T5 语义主参考 | `git show f66d2830:src/ai/casting.ts`、`docs/references/UPSTREAM.md:106`；`reference-researcher` 与 `openwar3-archaeologist` 校正补充 |
| C6 | 指纹与规格门机械校验口径 | `tools/scripts/verify_all.py:175-199,203-248` |

## 拍板决策（含被否备选与理由）

- **P1 用独立 OpenSpec change 收口 C11 登记的后续范围**（用户 2026-12-26「已推送。继续 C12 完整实现技能」放行，延续 C1→C11 批次模式）。被否：按「1.0 迭代砍流程」口径直接落盘（C8–C11 已确立后续批次走规格流程，`feedback_speed_scope` 与 `CODEBUDDY.md §8`）。
- **P2 全量真值消费改由 MetaData 槽位声明驱动**（D1）：`code_slot_effects()` 取 `defs.ability_meta_slots()` 的全部声明槽位，逐槽 `kind` 优先取 C11 静态表、无配对按 C9 `ABILITY_SEMANTICS.kinds` 顺序分配（缺失 `BuffStat`），`amount = level.data[slot]`；C10 规则优先由 `conditional_effects()` 的 `match` 保证。被否：继续扩 handler 静态配对（残差为共享 helper / `ctx` / `api.rng()` / `lvl.area` 的固有盲区）；把槽位真值写进 `ZoneState` / `ChainState`（新增权威字段、触发版本号 bump）。依据 C3 / C4 与 `objectData.ts:1005-1017`。
- **P3 `ChainBounce` 改用 `effect.amount`**（D2）、**AI 施法类别优先级为编译期常量 + 稳定排序**（D3）。被否：新增可注入 `chain_bounce_damage` 常量（改 `compute_defs_hash` 布局）；移植 `CAST_RULES` 全表 / ROLE 难度调参 / `spellValue` 权重（经验调参、含 code 词表）；新增独立 AI 施法时钟或第二套决策源。
- **P4 编译 / 测试 / 格式化 / 全量门禁在 Debian13 VM**（`feedback_dev_only_in_debian13_vm`），本机只做文件编辑与 `tar` 同步；golden hash 两次实跑复核、真窗口人工验收与 CI 双平台归人工 / VM、不代签。

## 被否方向台账

- 复制 `openwar3` TypeScript 源文件进 `crates/`：被否，按 ADR 0001 2026-12-26 复核记录只用 Rust 重写等价逻辑、不复制源文件、不引入依赖 / 子模块，`NOTICE.md` 登记来源与许可证。
- 把 `WarsmashModEngine`（AGPLv3）代码复制进仓库：被否，只读语义参考、复核点不放宽。
- 把 openwar3 结论当 WC3 玩法 / 数值 / 格式 / 规则事实来源：被否，`UPSTREAM.md` T7 与 `:106` T3 边界，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威、格式语义主参考仍是 T3 `godot_warcraft3`。
- 以 CPU 回归代签真窗口人工验收：被否，`CODEBUDDY.md §10` 人工独占与附录三态判定。
- 升级 JASS VM 来承接技能：被否，用户 2026-12-26 拍板「不升级 JASS VM、技能走 code 分派」。

## 参考对照记录（CODEBUDDY.md §9 串联）

- 「一次参考对照」：`reference-researcher` 按 `UPSTREAM.md` 矩阵 T7 产出对照报告（4 条结论 + 参考缺口 + 许可证核对）与两处措辞补强（Computer+ 分支 / T3 边界），结论落 `design.md`「## 参考项目对照」。
- 「一次考古对照」：`openwar3-archaeologist` 对固定提交 `f66d2830` 产出 8 条带 `路径:行号` 锚的考古报告（只读、对话内产出、不新建报告文件）。
- 「规格门」：`critic` 按清单第 7 / 10 项审四件套一致性；「代码门」：apply 收尾后由 `critic` 全清单复核（第 12 / 13 / 14 项核参考对照 / 规则文档同步 / 考古锚边界）。

## 待确认项

- 考古报告【待确认】：「C12 类别权重属本项目新增设计、非上游事实」（经典 caster 按命令卡序、优先级排序只在 Computer+），已按 [取舍] 在 `design.md` D3 与「## 参考项目对照」登记、不静默改规则；`WorldEditStrings.txt` 字段可读名未纳入本机导出编排、槽位真值消费范围沿用 C10 已落地的 `ability_meta_slots` 定义层表，属既有契约延伸、不作为新拍板；若后续要改变该先例则回到人拍板。
- 静态抽取固有盲区（共享 helper / 运行时 `ctx` / `SpellApi` 状态依赖 / `lvl.area` / `def.code` 分支）与「静态表不进 `compute_defs_hash`」属已知限制，不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定「部分落地」、不升级。
- `UPSTREAM.md:90` T7 边界措辞漂移、`UPSTREAM.md:15` 本地路径为 `.lnk` 快捷方式（真实 checkout 在 `E:/learn/projects/ts/openwar3`）、固定提交与工作树 HEAD 口径差：归 `docs-owner` 核定，本 change 不改权威矩阵；全部固定提交锚以该 checkout 的 `git show f66d2830:<path>` 实测。
- 真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。

## 规则文档同步

- **结论：需要同步，apply 收尾按 §14 第 5 条执行。** 本 change 属玩法 change（规则编号全集见两个 delta spec 与 `tasks.md:3`；`design.md` D1–D4 与 `proposal.md:5` 只引用其中与本批决策直接相关的编号），MUST 在 `WC3-MELEE-RULES.md` 附录 R6 / R12 行末列就地追加结论、§15 追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「MetaData 槽位声明驱动的全量真值消费（191 / 213 code、76 code / 230 槽位补齐）、`ChainBounce` 真值结算、AI 类别优先级」；实现状态仍按附录三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。

## 移植文档同步

- token `openwar3`：就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚（固定提交行号）、MetaData 槽位驱动补全 / `ChainBounce` 真值 / AI 类别优先级结论；索引 `updated: 2026-12-26`、`reports/00-索引.md` 追加条目；`docs/INDEX.md` 分层索引篇目数不变。
- 归档前由 `port-doc-syncer` 按 token 完成 details / 最近索引 / 对照表回写（就地更新、编号不重排），`python tools/scripts/check_porting_docs.py` `violations=0`，结论回填本小节。

## 规格门

- status: approved
- fingerprint: abb62df522cdf5246c082ad981d620baaffe739a2752e0b6b995d21c265ce105
- approved_by: 用户（2026-12-26 本会话「已推送。继续 C12 完整实现技能」放行；按 C8–C11 规格门先例由 spec-steward 回填，critic 规格门报告复核四件套一致性）
- date: 2026-12-26

## 验证记录（apply 收尾）

- **规格门结论**：`critic` 复核「无 blocker、6 residual 可放行」，指纹 `abb62df5…` 与 C6 / 规格门小节一致，`decision_memo_check()` / `spec_gate_check()` / `rule_doc_sync_check()` 全 True、`openspec validate --strict` valid。R1 计数口径已在规则文档 §15 / 附录 R6、ADR 0002、里程碑 §8 与知识库写清「117 中仅 115 落在 191 内，191−115=76」；R3 纪要「均引用」已改为「规则编号全集见两 delta spec 与 tasks.md:3」（`decision-memo.md` 不在四件套指纹文件集、不触发解锁）；R2 / R5 / R6 归代码门如实登记；R4 统一聚合门禁 `python tools/scripts/verify_all.py` 含 cargo 项，按 VM 纪律不重跑，分项门禁（VM）与三个结构校验（本机只读）已覆盖、`check_commit_messages.py` 本机通过。
- **Debian13 VM 全量验收**（`/tmp/c12_final.log`）：`cargo test --workspace --no-fail-fast` `EXIT=0` / 144 组 ok / 0 failed；`cargo test -p w3-core --test determinism` 35 passed；`cargo fmt --all -- --check` `FMT_EXIT=0`；`check_code_budget.py` `files=364 over_limit_files=0 over_limit_functions=0`；golden hash 两次实跑同为 `0xaf2ac97d2437a5dc`。`check_encoding.py`（1114 文件）/ `check_source_conventions.py`（364 Rust 文件）/ `check_porting_docs.py`（`files=24 violations=0 selftest=ok`）/ `openspec validate --specs`（59 passed 0 failed）/ 三个结构校验在本机只读执行通过。既存 `gameplay_tests.rs` 的 unused import warning 非本 change 引入。
- **专项回归 9 项**：`crates/w3-app/tests/ability_residual_truth.rs` 5 项（声明槽位逐个产出 / kinds 顺序回落、静态配对优先、C10 规则存在但槽位不全仍回落 C9、未登记 code 与中性夹具回落、声明槽位稳定序）、`crates/w3-core/tests/ability_chain_truth.rs` 1 项（`ChainBounce` 真值结算与合成常量反例）、`crates/w3-core/tests/ai_casting_priority.rs` 3 项（高权重先施放 / 双实例一致 / `pending_tasks` 漏接验红）。
- **形态① A-B 改坏验红**（VM，改坏被测代码、非只换夹具）：① 把 `ChainBounce` 结算改回 `constants.chain_damage`，`ability_chain_truth` 报 `reason=bounce_amount_consumed left: 95 right: 63` 并 `FAILED`，恢复后 1 passed；② 把 `code_slot_effects()` 的声明槽位过滤改成恒假，`declared_slots_produce_one_effect_each_with_kinds_fallback` 报 `reason=one_effect_per_declared_slot left: 1 right: 3` 并 `FAILED`，恢复后 5 passed；③ 把 `cast_priority()` 改成恒返回 0，`higher_priority_spells_are_cast_first` 报 `left: [9602, 9603, 9604, 9605] right: [9605, 9604, 9603, 9602]` 并 `FAILED`，恢复后 3 passed。输出留档 `/tmp/c12_combat.bak` / `/tmp/c12_cond.bak` / `/tmp/c12_ai.bak` 与本纪要。
- **移植文档同步**：`port-doc-syncer` 按 token `openwar3` 就地更新 6 文件（01 篇 §1–§9 刷新与 C12 三节、06 篇对照行订正、四份索引与 `reports/00-索引.md` 第 18 条），`check_porting_docs.py` `files=24 violations=0 selftest=ok`；两层标记（上游实现结构 `[已核]` + 语义权威性按 `UPSTREAM.md:106` 不作主参考）与既有 docs-owner residual 归口均如实登记，不新造待核。
- **如实登记**：静态抽取固有盲区（共享 helper / `ctx` / `SpellApi` 状态依赖 / `lvl.area` / `def.code` 分支）、静态表不进 `compute_defs_hash`（C9 先例）、`kind` 按 kinds 顺序分配与 AI 类别权重均属 [取舍]、不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过。代码门 `critic` 全清单复核结论：**0 blocker / 8 residual、可放行**（只读复核归档态 `1b90c49` / `b52b2dc` / `b6882a1` 全 diff 与 commit 内容一致、工作树干净）。通过项：确定性契约（仅 3 个 `w3-core/src` 文件改动、无 `f64` / `HashMap` / 墙钟 / 独立随机源，三版本号仍 24、静态表不进 `compute_defs_hash` 与 `compute_state_hash`）、调用链唯一性（`code_slot_effects` 仅由 `match conditional_rule` 的 `None` 分支调用、C10 规则优先无 `.or_else`、`cast_priority` 仅被 `sort_by` 调用）、反向验证（三次 A-B 真实 `FAILED` 输出与双实例逐帧哈希 / `first_difference`）、编码 / 资产 / 法律 / git 权限、规格与门禁结构校验、参考对照两层标记与规则文档同步真实性、状态仍「部分落地」不升级。residual 1–6 为规格门预登记项（本纪要「规格门结论」已承接）；residual 7 即本条回填；residual 8 为 VM 内 `/tmp/c12_*.bak` 与 `/tmp/c12_final.log` 留档按 VM 纪律不入库、本机只读无法打开核验，清单 10① 采信纪要转述，如实登记不作 blocker。无建议放宽确定性或资产约束项。
