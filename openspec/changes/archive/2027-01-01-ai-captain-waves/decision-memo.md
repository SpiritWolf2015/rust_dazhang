# 决策纪要 — ai-captain-waves（总纲 §2.5）

## 拍板决策

- **P1 沿用伞 change 逐批成文方法与形态①**（锚：本会话用户 2027-01-01 指令「还是新建一个总 change，然后多次提交、多个子 change，中途不要停下来一直做完总 change 归档为止」；伞 change `ai-computer-full-completion-milestone/tasks.md:12`、`design.md:21-24`；已归档 `openspec/changes/archive/2027-01-01-ai-difficulty-injection/decision-memo.md:5`）：本子 change 只承接总纲 §2.5 captain / 进攻波次 / 英雄与复活，难度承接固定为形态①「冻结定义只读分派」，决策落在既有 `run_ai` 各端重算接缝内。**被否备选**：① 权威侧算好波次命令注入 lockstep 帧流 → 否，`WC3-MELEE-RULES.md:61` §0.3 T5 已裁决；② 另立 captain 决策线程 → 否，第二套 AI 决策源；③ 改 `MeleeConfig` 携带波次计划 → 否，ADR 0005 canonical 代价。
- **P2 六级 ladder 与英雄复活只接语义形状、数值 `[待核]` 运行时注入**（锚：`openwar3/docs/melee-ai.md:64-98,189-205`、`openwar3/src/ai/index.ts:37-40,272-404`、`openwar3/src/ai/aiPlayer.ts:2402-2419`，固定提交 `f66d2830`）：`pickTarget` 六级稳定阶梯换算 30 Hz 整数帧；死去的英雄作为 build row 按复活价计价、复活中队列计入 census；英雄池洗牌只读既有 match-owned 主 LCG 当前值、不推进。**被否备选**：① 引入 `openwar3/src/ai/aiPlayer.ts:331-352` 的私有 Park–Miller 流 → 否，新增随机流须进哈希 / 快照；② 复活按基地价预留 → 否，上游已记为真实缺陷；③ 照搬 240 / 60 浮点秒与分数错峰 → 否，ADR 0002 整数帧、ADR 0004 `[待核]`。
- **P3 参考对照结论复用伞 change 总纲 K1–K12 与固定提交逐锚**（锚：伞 change `design.md:47-64`「## 参考项目对照」K1–K12、`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」）：T4 / T7 均取 `openwar3`（MIT）为主参考，优先级高于 `W3AndroidEngine`（AGPLv3，仅借鉴语义、禁止复制代码）；`GetMegaTarget` / `GetAllianceTarget` 一类上游明言未移植的项属参考缺口，如实登记、回到人拍板，不臆造。

## 承重约束

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | AI 决策 MUST 落在既有 `run_ai` 各端重算接缝内，MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源或随机流 | `WC3-MELEE-RULES.md:61` §0.3 T5、`:248` R12.2、`:250` R12.4、`:253` R12.7；`openspec/specs/ai-player-lockstep/spec.md:7-20` |
| C2 | 难度承接已拍板形态①；未注入态 `defs_hash` / `content_hash` / golden hash 与中性 `Gather` 回落逐字节不变 | `openspec/changes/archive/2027-01-01-ai-difficulty-injection/decision-memo.md:5`；`openspec/specs/ai-difficulty/spec.md:30-44`；`crates/w3-core/src/ai_difficulty_schedule.rs` |
| C3 | 优先不新增权威运行态字段、不 bump 三版本号；若新增 MUST 按 `CODEBUDDY.md §5` 四处同步、`SNAPSHOT_VERSION` 29→30、golden hash 重取与改坏验红 | `CODEBUDDY.md §5`；`docs/decisions/0002-determinism.md`；`crates/w3-core/src/snapshot.rs`、`crates/w3-core/src/sim_match_tests.rs:339` |
| C4 | 整数帧 30 Hz、稳定 `EntityId` / `PlayerId` 序、FNV-1a 状态哈希；`ATTACK_PERIOD=1` 与 `BUILD_PERIOD=2` 浮点秒 / 分数错峰一律换算整数帧周期 | `CODEBUDDY.md §5`；`openwar3/src/ai/index.ts:25-56,167-173`；伞 change `design.md:26` D3 |
| C5 | 六级 `pickTarget` 阶梯按稳定次序短路求值；编队 / 进攻 / 复活命令经既有 `validate_gameplay_command` + `apply_gameplay` 同一门；`R1.1` 建筑 / 资源点 MUST NOT 响应 `Move` | `openwar3/docs/melee-ai.md:189-205`、`openwar3/src/ai/index.ts:272-404`；`WC3-MELEE-RULES.md:67` R1.1、`:220` R9.3、`:253` R12.7；`crates/w3-core/src/gameplay.rs:1800-1832` |
| C6 | 英雄按复活价计价、复活中队列计入 census；不得引入私有随机流，英雄池洗牌只读主 LCG 当前值 | `openwar3/docs/melee-ai.md:64-98`、`openwar3/src/ai/aiPlayer.ts:2402-2419,331-352`；伞 change `design.md:29` D3 备选③ |
| C7 | 数值真值 `[待核]` 按 ADR 0004 运行时读本机合法导出表、不冻结编译期常量；迷雾为按玩家视角分槽的权威状态 | `docs/decisions/0004-runtime-data.md`；`WC3-MELEE-RULES.md:231` R10.5、`:59` T3；`openspec/specs/authoritative-fog-of-war/spec.md` |
| C8 | 回归 MUST 含形态①反例元断言；涉及 `w3-core` 改动必跑 `cargo test -p w3-core --test determinism` | `CODEBUDDY.md §5`；本 change `specs/ai-difficulty/spec.md` 反向验证 Scenario |
| C9 | 参考优先级 `openwar3` 高于 `W3AndroidEngine`；只读参考不复制代码、不引入依赖 / 子模块 | `docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」小节；`docs/decisions/0001-license.md` 2026-12-26 复核记录；本 change `design.md`「## 参考项目对照」 |

## 待确认项

- **【待确认】波次 / 复活数值真值 `[待核]`**：newbie 首波 240 秒 / 波间隔 60 秒、`expSeen` 耐心次数、编队门槛、撤退 35% / 复原 70%、复活系数与等级上限，由 `content-owner` + 人工以本机合法导出表核对后运行时注入（ADR 0004），AI 不代签。
- **【待确认】参考缺口**：`GetMegaTarget`（敌方军力估计）/ `GetAllianceTarget`（AI 间协商通道）/ `PurchaseZeppelin` 上游明言未移植（`openwar3/src/ai/index.ts:335-370` 注释），本项目不臆造；若 1.0 需要由人拍板单独立项。
- **【待确认】是否需要新增权威运行态字段**：本批优先复用 `AiState` 既有日程 / 队列字段；若实施期确需新增，形态与 29→30 全套 / golden hash 重取 / 改坏验红由规格门重新拍板，不静默放宽（见 C3）。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x` 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律待人工 / 待 VM；`WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定升级属人工拍板，AI 不代签。

## 规则文档同步

- 本批**只成文、未触及 `crates/**`**，不新增玩法实现：**无需同步** `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 附录「规则 → 实现覆盖对照」（依据：只写 `openspec/changes/ai-captain-waves/` 下四件套与 `decision-memo.md`，不改条文、不改实现状态、不改参考项目数量，不把 delta 冒充规则已完整实现）。结论由 `tools/scripts/verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核；实施期收尾按 `tasks.md` 3.3 复核。

## 移植文档同步

- 本批**未触及** `docs/porting/**`：只写本 change 目录内文件，不新增 / 编辑推导层篇目；按 `openspec/config.yaml` 的 `rules.tasks` 豁免口径「未触及 / 未同步写明依据」登记**无需同步 + 依据**。伞 change 总纲 K1–K12 的 `openwar3` 参考对照与考古结论由实施期按上游 token `openwar3` 经 `port-doc-syncer` 完成契约与同步，本批不冒充已同步。

## 源码分析同步

- 本批**未触及** `crates/**` / `docs/analysis/**`：四件套与 `decision-memo.md` 为纯文档，不新增 / 编辑源码分析篇目，按豁免口径登记**无需同步 + 依据**。`tasks.md` 2.x 的实现型落点属后续批次，届时按 `docs/analysis/00-索引.md` 的 `F:` owner 映射（`core/` 分组）由 `analysis-doc-syncer` 落盘并跑 `python tools/scripts/check_analysis_docs.py`；`verify_all.py::analysis_doc_sync_check()` 做结构门禁、结论真伪由 `critic` 复核。

## 规格门

- status: approved
- fingerprint: 2e35b2c86ad6897cb283ca171f0ab88bda450b682fcffbd9d5334ade947fa195
- approved_by: 用户（2027-01-01 本会话明确指令「还是新建一个总 change，然后多次提交、多个子 change，中途不要停下来一直做完总 change 归档为止」，以本轮指令为明确方向拍板记载；子 change 按总纲对应项成文）
- date: 2027-01-01
- reason: 用户本轮指令为明确方向拍板记载、不拿沉默当授权；`reference-researcher` 的 T4 / T7 参考对照报告与考古对照报告已由伞 change 总纲 `design.md` K1–K12 承载带固定提交 `f66d2830` 的逐锚结论，本子 change 逐锚复核后复用，参考缺口（上游未移植的 mega target / alliance target）如实登记、不臆造；四件套按 `CODEBUDDY.md §8` 同一轮成文，指纹由 `python tools/scripts/verify_all.py --fingerprint ai-captain-waves` 实算回填；实施与人工验收仍待后续批次。

## 验证记录

- **成文期**：`openspec validate ai-captain-waves` → valid；`python tools/scripts/check_encoding.py`、规格门指纹与「## 规格门」一致；`verify_all.py` 的 Python 部分（决策纪要 / 规格门 / 规则文档同步 / 源码分析同步）结构门禁通过。
- **Debian13 VM 实施批次实测（2027-01-01）**：`cargo fmt --all` 后 `cargo fmt --all -- --check` OK；`cargo test -p w3-core --lib` 139 passed；`cargo test -p w3-core --test determinism -- --nocapture` 35 passed（golden hash 未变、未注入态逐字节不变）；形态①反例元断言随模块回归验红/修复态通过；`python3 tools/scripts/verify_all.py` → `Verification OK`；`check_code_budget.py` 无超阈值文件/函数。
- **如实登记**：真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签（`CODEBUDDY.md §10`）。
