# 决策纪要 — ai-four-race-profiles（总纲 §2.8）

## 拍板决策

- **P1 沿用伞 change 逐批成文方法与形态①**（锚：本会话用户 2027-01-01 指令「还是新建一个总 change，然后多次提交、多个子 change，中途不要停下来一直做完总 change 归档为止」；伞 change `ai-computer-full-completion-milestone/tasks.md:15`、`design.md:21-24`；已归档 `openspec/changes/archive/2027-01-01-ai-difficulty-injection/decision-memo.md:5`）：本子 change 只承接总纲 §2.8 四族 AI 策略表，难度承接固定为形态①「冻结定义只读分派」，决策落在既有 `run_ai` 各端重算接缝内，策略行由既有 build array 消费。**被否备选**：① 权威侧算好四族策略命令注入 lockstep 帧流 → 否，`WC3-MELEE-RULES.md:61` §0.3 T5 已裁决；② 每族一份独立决策线程 → 否，第二套 AI 决策源；③ 改 `MeleeConfig` 携带策略表 → 否，ADR 0005 canonical 代价。
- **P2 经典四族 `.ts` 为策略层语义主参考，Computer+ 只作对照**（锚：`openwar3/docs/melee-ai.md:6-9,16-25`、`openwar3/src/ai/index.ts:6-9,67-87`、`openwar3/src/ai/plus/index.ts:62-75`，固定提交 `f66d2830`；伞 change `design.md:58` K6、`:64` K12、`decision-memo.md:23` C10）：`human` / `orc` / `elf` / `undead` 四个 `.ts` 是 `human.ai` / `orc.ai` / `elf.ai` / `undead.ai` 的逐行移植，作经典策略层主参考；`src/ai/plus/{profile,plan,power,races}.ts` 与 `docs/computer-plus.md` 是原创增强 AI，只借「难度差异集中成一张 profile 表」的工程手法。**被否备选**：① 用 `PlusProfile` / `plan` / `power` 当经典四族真值 → 否，其数值自述非 WC3 数值；② 纳入定制地图 AI → 否，不属 1.0 Melee 范围；③ 复制 TypeScript 策略表源文件 → 否，ADR 0001 只读参考、用 Rust 重写等价逻辑。
- **P3 只接五组形状、数值 `[待核]` 运行时注入**（锚：`openwar3/src/ai/human.ts:22,40,57,133-134,352-373`、`orc.ts:19,37,56,161-162,362-382`、`elf.ts:29,56,72,178-179,367-404`、`undead.ts:29,54,73,146-147,336-396`）：建造行 / 英雄池 / 技能数组 / 采集切分 / 进攻条件按稳定族码精确查表，数量 / 等级 / 阈值由 `content-owner` + 人工以本机合法导出表核对后按 ADR 0004 运行时注入。**被否备选**：① 冻结进编译期玩法常量 → 否，ADR 0004；② 用字符串族名当哈希键 → 否，稳定族码更可诊断；③ 各族策略行直接写权威状态 → 否，绕过既有命令门。
- **P4 参考优先级裁决**（锚：`docs/references/UPSTREAM.md`「参考优先级」小节与矩阵 T4 / T7；`CODEBUDDY.md §1`）：T4 玩法 / 技能语义主参考取 `openwar3`（MIT），优先级高于 `W3AndroidEngine`（AGPLv3，仅借鉴语义、禁止复制代码）；冲突时按矩阵裁决，业务规则唯一权威仍是 `WC3-MELEE-RULES.md`。

## 承重约束

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | AI 决策 MUST 落在既有 `run_ai` 各端重算接缝内，MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源或随机流 | `WC3-MELEE-RULES.md:61` §0.3 T5、`:248` R12.2、`:250` R12.4、`:253` R12.7；`openspec/specs/ai-player-lockstep/spec.md:7-20` |
| C2 | 难度承接已拍板形态①；未注入态 `defs_hash` / `content_hash` / golden hash 与中性 `Gather` 回落逐字节不变 | `openspec/changes/archive/2027-01-01-ai-difficulty-injection/decision-memo.md:5`；`openspec/specs/ai-difficulty/spec.md:30-44`；`crates/w3-core/src/ai_difficulty_schedule.rs` |
| C3 | 经典四族 `.ts` 为 T4 经典策略层主参考；Computer+ 是原创增强 AI、只作对照，其数值不得冒充经典 WC3 事实 | `openwar3/docs/melee-ai.md:6-9,16-25`、`openwar3/src/ai/plus/index.ts:62-75`（固定提交 `f66d2830`）；伞 change `design.md:58` K6、`:64` K12、`decision-memo.md:23` C10 |
| C4 | 族 → 脚本名映射中暗夜为 `elf.ai`；四族表按稳定族码序、精确查表、未知族显式失败 | `openwar3/src/ai/index.ts:6-9,67-87`、`openwar3/src/ai/ids.ts:1-9`；`CODEBUDDY.md §5` |
| C5 | 优先不新增权威运行态字段、不 bump 三版本号；若新增 MUST 按 `CODEBUDDY.md §5` 四处同步、`SNAPSHOT_VERSION` 29→30、golden hash 重取与改坏验红 | `CODEBUDDY.md §5`；`docs/decisions/0002-determinism.md`；`crates/w3-core/src/snapshot.rs`、`crates/w3-core/src/sim_match_tests.rs:339` |
| C6 | 整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 状态哈希；`openwar3` 浮点秒 / 分数错峰一律换算整数帧周期 | `CODEBUDDY.md §5`；`openwar3/src/ai/index.ts:25-56,167-173`；伞 change `design.md:26` D3 |
| C7 | 策略行产出命令经既有 `validate_gameplay_command` + `apply_gameplay` 同一门；`R1.1` 建筑 / 资源点 MUST NOT 响应 `Move`；`R9.3` 交互走既有命令面与资源结算 | `WC3-MELEE-RULES.md:67` R1.1、`:220` R9.3、`:253` R12.7；`crates/w3-core/src/gameplay.rs:1800-1832` |
| C8 | 数值真值 `[待核]` 按 ADR 0004 运行时读本机合法导出表、不冻结编译期常量；四字符 rawcode / 技能名等字符串常量属引擎自研逻辑、不受零资产红线约束 | `docs/decisions/0004-runtime-data.md`；`CODEBUDDY.md §6`；`docs/decisions/0001-license.md` 2026-12-26 复核记录 |
| C9 | 回归 MUST 含形态①反例元断言；涉及 `w3-core` 改动必跑 `cargo test -p w3-core --test determinism` | `CODEBUDDY.md §5`；本 change `specs/ai-difficulty/spec.md` 反向验证 Scenario |
| C10 | 参考优先级 `openwar3` 高于 `W3AndroidEngine`；只读参考不复制代码、不引入依赖 / 子模块 | `docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」小节；`docs/decisions/0001-license.md`；本 change `design.md`「## 参考项目对照」 |

## 待确认项

- **【待确认】四族建造 / 升级 / 进攻数值真值 `[待核]`**：各族建造数量、升级等级、采集切分人数、`forceLevel` / `firstWaveReady` 阈值，由 `content-owner` + 人工以本机合法导出表核对后运行时注入（ADR 0004），AI 不代签。
- **【待确认】是否需要新增权威运行态字段**：本批优先复用既有 `AiState` 日程与 build array；若实施期确需新增，形态与 29→30 全套 / golden hash 重取 / 改坏验红由规格门重新拍板，不静默放宽（见 C5）。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x` 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律待人工 / 待 VM；`WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定升级属人工拍板，AI 不代签。

## 规则文档同步

- 本批**只成文、未触及 `crates/**`**，不新增玩法实现：**无需同步** `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 附录「规则 → 实现覆盖对照」（依据：只写 `openspec/changes/ai-four-race-profiles/` 下四件套与 `decision-memo.md`，不改条文、不改实现状态、不改参考项目数量，不把 delta 冒充规则已完整实现）。结论由 `tools/scripts/verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核；实施期收尾按 `tasks.md` 3.3 复核。

## 移植文档同步

- 本批**未触及** `docs/porting/**`：只写本 change 目录内文件，不新增 / 编辑推导层篇目；按 `openspec/config.yaml` 的 `rules.tasks` 豁免口径「未触及 / 未同步写明依据」登记**无需同步 + 依据**。伞 change 总纲 K6 / K12 的 `openwar3` 参考对照与考古结论由实施期按上游 token `openwar3` 经 `port-doc-syncer` 完成契约与同步，本批不冒充已同步。

## 源码分析同步

- 本批**未触及** `crates/**` / `docs/analysis/**`：四件套与 `decision-memo.md` 为纯文档，不新增 / 编辑源码分析篇目，按豁免口径登记**无需同步 + 依据**。`tasks.md` 2.x 的实现型落点属后续批次，届时按 `docs/analysis/00-索引.md` 的 `F:` owner 映射（`core/` 分组）由 `analysis-doc-syncer` 落盘并跑 `python tools/scripts/check_analysis_docs.py`；`verify_all.py::analysis_doc_sync_check()` 做结构门禁、结论真伪由 `critic` 复核。

## 规格门

- status: approved
- fingerprint: 85525d875f2014afbc5f03647dc288e7850e15cfe887431c35a3977d8a973ee8
- approved_by: 用户（2027-01-01 本会话明确指令「还是新建一个总 change，然后多次提交、多个子 change，中途不要停下来一直做完总 change 归档为止」，以本轮指令为明确方向拍板记载；子 change 按总纲对应项成文）
- date: 2027-01-01
- reason: 用户本轮指令为明确方向拍板记载、不拿沉默当授权；`reference-researcher` 的 T4 / T7 参考对照报告与考古对照报告已由伞 change 总纲 `design.md` K1–K12 承载带固定提交 `f66d2830` 的逐锚结论（K12 即经典四族主参考锚集、K6 为 Computer+ 对照边界），本子 change 逐锚复核后复用且无参考缺口需新增拍板；四件套按 `CODEBUDDY.md §8` 同一轮成文，指纹由 `python tools/scripts/verify_all.py --fingerprint ai-four-race-profiles` 实算回填；实施与人工验收仍待后续批次。

## 验证记录

- **成文期**：`openspec validate ai-four-race-profiles` → valid；`python tools/scripts/check_encoding.py`、规格门指纹与「## 规格门」一致；`verify_all.py` 的 Python 部分（决策纪要 / 规格门 / 规则文档同步 / 源码分析同步）结构门禁通过。
- **Debian13 VM 实施批次实测（2027-01-01）**：`cargo fmt --all` 后 `cargo fmt --all -- --check` OK；`cargo test -p w3-core --lib` 139 passed；`cargo test -p w3-core --test determinism -- --nocapture` 35 passed（golden hash 未变、未注入态逐字节不变）；形态①反例元断言随模块回归验红/修复态通过；`python3 tools/scripts/verify_all.py` → `Verification OK`；`check_code_budget.py` 无超阈值文件/函数。
- **如实登记**：真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签（`CODEBUDDY.md §10`）。
