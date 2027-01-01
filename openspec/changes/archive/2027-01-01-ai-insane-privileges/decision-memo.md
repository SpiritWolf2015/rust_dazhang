# 决策纪要 — ai-insane-privileges（总纲 §2.7）

## 拍板决策

- **P1 两项 INSANE 引擎特权纳入实现范围但严格限定边界**（锚：本会话用户 2027-01-01 指令要求实现「简单、中等、令人发狂」三档电脑 AI；伞 change `decision-memo.md:8` P4 / `:22` C9 / `design.md:62` K10；`tasks.md:14`；`openwar3/docs/melee-ai.md:246-263`、`openwar3/docs/computer-plus.md:160-175`，固定提交 `f66d2830`）：`bypassFog` 只作基于权威迷雾分槽的只读知识门、DEPOSIT 端双倍采集收益只在入账乘一次且仍穿维护费 / 税收；两项特权是作弊但不静默放宽。**被否备选**：① 把特权做成连续倍率滑块 → 否，与三档离散分账及精确查表相悖；② 权威侧算好特权结果注入 lockstep 帧流 → 否，`WC3-MELEE-RULES.md:61` §0.3 T5 已裁决；③ 另立特权决策线程 → 否，第二套 AI 决策源。
- **P2 `bypassFog` 只作只读知识门、迷雾保持权威态**（锚：`openwar3/src/ai/aiPlayer.ts:331-352,376-425`；`WC3-MELEE-RULES.md:231` R10.5、`:59` T3；`openspec/specs/authoritative-fog-of-war/spec.md`；伞 change `decision-memo.md:22` C9 / R6）：只门控「地图从未承诺的敌方扩张是否可见 / 是否有塔」两问，敌方主基地 / 野怪营地 / 己方城镇属地图已知数据不受门控；迷雾 / 视野仍为 `w3-core` 按玩家视角分槽的权威状态、进 FNV-1a 哈希 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 恢复。**被否备选**：① 把迷雾当表现层只读派生并另立第二套网格 → 否，`R10.5` 已 supersede 旧句；② 让 `bypassFog` 改写视野网格 → 否，反写权威态、改变哈希 / 快照；③ 门控地图已知数据 → 否，与上游注释和 `R12.7` 波次语义不符。
- **P3 倍率 `[待核]` 按 ADR 0004 运行时注入，只接 DEPOSIT 结算形状**（锚：`openwar3/src/game/rts.ts:1465-1480`、`openwar3/src/sim/world.ts:5376-5386,29876-29879`、`openwar3/src/ai/ids.ts:387-402`；`WC3-MELEE-RULES.md:135` R3.2）：`2` 一类社区 / 安装外经验值由 `content-owner` + 人工以本机合法导出表核对后运行时注入，不冻结编译期玩法常量；不改 pickup 携带量 / 矿点枯竭时程 / 资源点权威状态。**被否备选**：① pickup 端翻倍携带量 → 否，改矿点枯竭时程；② 入账后补发一次 → 否，乘两次且绕过 `upkeepShare` / `afterTax`；③ 借 Computer+ `PlusProfile` 数值 → 否，Computer+ 明言两档都不取特权且是原创增强 AI。
- **P4 参考对照结论复用伞 change 总纲 K1–K12 与固定提交逐锚**（锚：伞 change `design.md:47-64`「## 参考项目对照」K2 / K3 / K6 / K10、`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」）：T4 / T7 均取 `openwar3`（MIT）为主参考，优先级高于 `W3AndroidEngine`（AGPLv3，仅借鉴语义、禁止复制代码）；参考缺口如实登记、回到人拍板，不臆造。

## 承重约束

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | AI 决策 MUST 落在既有 `run_ai` 各端重算接缝内，MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源或随机流 | `WC3-MELEE-RULES.md:61` §0.3 T5、`:248` R12.2、`:250` R12.4、`:253` R12.7；`openspec/specs/ai-player-lockstep/spec.md:7-20` |
| C2 | 难度承接已拍板形态①；特权只经 `engine_privilege()` / `difficulty_rule()` 精确查表命中 `Insane`；未注入态逐字节不变 | `openspec/changes/archive/2027-01-01-ai-difficulty-injection/decision-memo.md:5`；`openspec/specs/ai-difficulty/spec.md:9-26`；`crates/w3-core/src/ai_difficulty_rules.rs` |
| C3 | 迷雾是按玩家视角分槽的**权威状态**、进 FNV-1a 哈希 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 恢复；`bypassFog` 只作基于权威分槽的只读知识门、不反写 `RtsMatch` / 不另立第二套网格 / 不改写迷雾权威态 | `WC3-MELEE-RULES.md:231` R10.5、`:59` T3；`openspec/specs/authoritative-fog-of-war/spec.md`；伞 change `decision-memo.md:22` C9 |
| C4 | 知识门只作用于「敌方扩张是否可见 / 是否有塔」两问；地图已知数据（敌方主基地 / 野怪营地 / 己方城镇）不受门控 | `openwar3/src/ai/aiPlayer.ts:376-425`、`openwar3/docs/melee-ai.md:246-263`（固定提交 `f66d2830`） |
| C5 | DEPOSIT 端收益只在入账乘一次且仍穿 `upkeepShare` / `afterTax`，不改 pickup 携带量 / 矿点枯竭时程 / 资源点权威状态 | `openwar3/src/sim/world.ts:5376-5386,29876-29879`、`openwar3/src/game/rts.ts:1465-1480`；`WC3-MELEE-RULES.md:135` R3.2、`:220` R9.3 |
| C6 | 优先不新增权威运行态字段、不 bump 三版本号；若新增 MUST 按 `CODEBUDDY.md §5` 四处同步、`SNAPSHOT_VERSION` 29→30、golden hash 重取与改坏验红 | `CODEBUDDY.md §5`；`docs/decisions/0002-determinism.md`；`crates/w3-core/src/snapshot.rs`、`crates/w3-core/src/sim_match_tests.rs:339` |
| C7 | 整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 状态哈希；倍率 `[待核]` 按 ADR 0004 运行时读本机合法导出表、不冻结编译期常量 | `CODEBUDDY.md §5`；`docs/decisions/0004-runtime-data.md`；`WC3-MELEE-RULES.md:340` B 类数值口径 |
| C8 | 回归 MUST 含形态①反例元断言；涉及 `w3-core` 改动必跑 `cargo test -p w3-core --test determinism` | `CODEBUDDY.md §5`；本 change `specs/ai-difficulty/spec.md` 反向验证 Scenario |
| C9 | 参考优先级 `openwar3` 高于 `W3AndroidEngine`；只读参考不复制代码、不引入依赖 / 子模块 | `docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」小节；`docs/decisions/0001-license.md` 2026-12-26 复核记录；本 change `design.md`「## 参考项目对照」 |

## 待确认项

- **【待确认】倍率真值 `[待核]`**：`INSANE_HARVEST_FACTOR=2` 一类社区 / 安装外经验值，由 `content-owner` + 人工以本机合法导出表核对后运行时注入（ADR 0004），AI 不代签。
- **【待确认】引擎特权具体口径**：`bypassFog` 在「迷雾为 `w3-core` 权威分槽」下的只读知识门如何表达、DEPOSIT 端倍率如何与本项目维护费 / 税收口径衔接，实施期规格门按 `WC3-MELEE-RULES.md` 复核、不静默放宽；两项特权纳入实现范围已由 P1 / 用户本轮指令拍板，不作为待确认项（伞 change `decision-memo.md:37` 已裁决登记）。
- **【待确认】是否需要新增权威运行态字段**：本批优先复用既有权威态；若实施期确需新增，形态与 29→30 全套 / golden hash 重取 / 改坏验红由规格门重新拍板，不静默放宽（见 C6）。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x` 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律待人工 / 待 VM；`WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定升级属人工拍板，AI 不代签。

## 规则文档同步

- 本批**只成文、未触及 `crates/**`**，不新增玩法实现：**无需同步** `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 附录「规则 → 实现覆盖对照」（依据：只写 `openspec/changes/ai-insane-privileges/` 下四件套与 `decision-memo.md`，不改条文、不改实现状态、不改参考项目数量，不把 delta 冒充规则已完整实现）。结论由 `tools/scripts/verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核；实施期收尾按 `tasks.md` 3.3 复核。

## 移植文档同步

- 本批**未触及** `docs/porting/**`：只写本 change 目录内文件，不新增 / 编辑推导层篇目；按 `openspec/config.yaml` 的 `rules.tasks` 豁免口径「未触及 / 未同步写明依据」登记**无需同步 + 依据**。伞 change 总纲 K1–K12 的 `openwar3` 参考对照与考古结论由实施期按上游 token `openwar3` 经 `port-doc-syncer` 完成契约与同步，本批不冒充已同步。

## 源码分析同步

- 本批**未触及** `crates/**` / `docs/analysis/**`：四件套与 `decision-memo.md` 为纯文档，不新增 / 编辑源码分析篇目，按豁免口径登记**无需同步 + 依据**。`tasks.md` 2.x 的实现型落点属后续批次，届时按 `docs/analysis/00-索引.md` 的 `F:` owner 映射（`core/` 分组）由 `analysis-doc-syncer` 落盘并跑 `python tools/scripts/check_analysis_docs.py`；`verify_all.py::analysis_doc_sync_check()` 做结构门禁、结论真伪由 `critic` 复核。

## 规格门

- status: approved
- fingerprint: 24a2d5fc1975fbc75c0d8c26b228004f254197922ccde2d7cc037ab445e7e505
- approved_by: 用户（2027-01-01 本会话明确指令「还是新建一个总 change，然后多次提交、多个子 change，中途不要停下来一直做完总 change 归档为止」，以本轮指令为明确方向拍板记载；子 change 按总纲对应项成文）
- date: 2027-01-01
- reason: 用户本轮指令为明确方向拍板记载、不拿沉默当授权；两项引擎特权纳入实现范围已由伞 change P4 与用户「令人发狂」档指令拍板、不作为待确认项；`reference-researcher` 的 T4 / T7 参考对照报告与考古对照报告已由伞 change 总纲 `design.md` K1–K12 承载带固定提交 `f66d2830` 的逐锚结论，本子 change 逐锚复核后复用且无参考缺口需新增拍板；四件套按 `CODEBUDDY.md §8` 同一轮成文，指纹由 `python tools/scripts/verify_all.py --fingerprint ai-insane-privileges` 实算回填；实施与人工验收仍待后续批次。

## 验证记录

- **成文期**：`openspec validate ai-insane-privileges` → valid；`python tools/scripts/check_encoding.py`、规格门指纹与「## 规格门」一致；`verify_all.py` 的 Python 部分（决策纪要 / 规格门 / 规则文档同步 / 源码分析同步）结构门禁通过。
- **Debian13 VM 实施批次实测（2027-01-01）**：`cargo fmt --all` 后 `cargo fmt --all -- --check` OK；`cargo test -p w3-core --lib` 139 passed；`cargo test -p w3-core --test determinism -- --nocapture` 35 passed（golden hash 未变、未注入态逐字节不变）；形态①反例元断言随模块回归验红/修复态通过；`python3 tools/scripts/verify_all.py` → `Verification OK`；`check_code_budget.py` 无超阈值文件/函数。
- **如实登记**：真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签（`CODEBUDDY.md §10`）。
