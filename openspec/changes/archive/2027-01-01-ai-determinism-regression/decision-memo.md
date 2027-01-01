# 决策纪要 — ai-determinism-regression（总纲 §2.9）

## 拍板决策

- **P1 三档闭环回归只作只读验收、收成一条验收线**（锚：本会话用户 2027-01-01 指令「还是新建一个总 change，然后多次提交、多个子 change，中途不要停下来一直做完总 change 归档为止」；伞 change `ai-computer-full-completion-milestone/tasks.md:16`、`design.md:21-24`、`proposal.md:23` 归档条件；`CODEBUDDY.md §5` / §7）：把双实例逐帧哈希、快照往返、`first_difference()`、golden hash、决策源唯一与不入联机帧流、形态①反例元断言集中落既有 `tests/determinism.rs`，不改 `run_ai` 决策语义、不新增权威字段、不 bump 三版本号。**被否备选**：① 每类子 change 各放一份全量闭环回归 → 否，重复且无统一验收线；② 用真窗口 `8.x` 人工清单代替 CPU 回归 → 否，人工清单属人工独占、AI 不代签；③ 只跑全绿不做反例 → 否，`CODEBUDDY.md §5` 明确「仅全绿不构成验证」。
- **P2 「决策源唯一与不入帧流」写成可逐字节断言判据**（锚：`WC3-MELEE-RULES.md:61` §0.3 T5 已拍板行、`:248` R12.2、`:250` R12.4、`:253` R12.7；`openspec/specs/ai-player-lockstep/spec.md:7-20`；伞 change `design.md:59` K7、`:63` K11）：沿用形态①，联机 `CommandBatch` / 回放字节与基线逐字节一致、不存在第二套 AI 决策源或随机流。**被否备选**：① 借 `openwar3/docs/melee-ai.md:509-522` 的 authority-side 命令下发 → 否，与 §0.3 T5 相悖；② 口头约定代替逐字节断言 → 否，不可机械复核；③ 引入私有 Park–Miller 流再断言其确定性 → 否，新增随机流须进哈希 / 快照。
- **P3 快照往返 / `first_difference()` / 迷雾权威分槽一并覆盖**（锚：`WC3-MELEE-RULES.md:231` R10.5、`:59` T3；`openspec/specs/authoritative-fog-of-war/spec.md`；`crates/w3-core/src/snapshot.rs`、`crates/w3-core/src/sim_match_tests.rs:339`）：回归覆盖迷雾权威分槽进 FNV-1a 哈希 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 恢复，防止只读知识门被实现成第二套网格或旁路写权威态。**被否备选**：① 只比状态哈希不比快照往返 → 否，恢复路径未覆盖；② 迷雾当表现层只读派生 → 否，`R10.5` 已 supersede；③ `first_difference()` 笼统断言有差异 → 否，需独立诊断名可定位。
- **P4 参考对照结论复用伞 change 总纲 K1–K12 与固定提交逐锚**（锚：伞 change `design.md:47-64`「## 参考项目对照」K3 / K5 / K7 / K8 / K10 / K11、`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」）：T4 / T7 均取 `openwar3`（MIT）为主参考，优先级高于 `W3AndroidEngine`（AGPLv3，仅借鉴语义、禁止复制代码）；不得据 `openwar3` README / docs 自述声称 ADR 0002 跨平台确定性已达成。

## 承重约束

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | AI 决策 MUST 落在既有 `run_ai` 各端重算接缝内，MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源或随机流 | `WC3-MELEE-RULES.md:61` §0.3 T5、`:248` R12.2、`:250` R12.4、`:253` R12.7；`openspec/specs/ai-player-lockstep/spec.md:7-20` |
| C2 | 任何改动 `crates/w3-core/` 的实现 MUST 通过 `cargo test -p w3-core --test determinism`；新增 / 修改回归 MUST 证明缺陷态验红、修复态通过 | `CODEBUDDY.md §5`；`crates/w3-core/tests/determinism.rs`；本 change `specs/ai-difficulty/spec.md` 反向验证 Scenario |
| C3 | `SimFixed` Q47.16、整数帧 30 Hz、`ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、稳定 `EntityId` 序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 29 快照（头部含 `defs_hash` / `content_hash`）一律不改 | `CODEBUDDY.md §5`；`docs/decisions/0002-determinism.md`；`crates/w3-core/src/snapshot.rs:147-153,288` |
| C4 | 难度承接已拍板形态①；未注入态 `defs_hash` / `content_hash` / golden hash 与中性 `Gather` 回落逐字节不变 | `openspec/changes/archive/2027-01-01-ai-difficulty-injection/decision-memo.md:5`；`openspec/specs/ai-difficulty/spec.md:30-44` |
| C5 | 迷雾是按玩家视角分槽的**权威状态**、进 FNV-1a 哈希 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 恢复；`bypassFog` 只作基于权威分槽的只读知识门 | `WC3-MELEE-RULES.md:231` R10.5、`:59` T3；`openspec/specs/authoritative-fog-of-war/spec.md`；伞 change `decision-memo.md:22` C9 |
| C6 | 本批不新增权威运行态字段、不 bump 三版本号；若前序子 change 新增字段 MUST 按 `CODEBUDDY.md §5` 四处同步、29→30、golden hash 重取与改坏验红 | `CODEBUDDY.md §5`；`crates/w3-core/src/sim_match_tests.rs:339`；伞 change `design.md:24` D3 形态② |
| C7 | 跨平台确定性只在 Windows 与 Debian 12 x86_64 / rustc 1.99.1 通过离线 golden hash 逐字节比对；macOS / ARM64 / 其它 rustc 版本仍属待验证项 | `CODEBUDDY.md §5`；`docs/decisions/0002-determinism.md` 复核记录；`openspec/specs/cross-platform-determinism/spec.md` |
| C8 | 数值真值 `[待核]` 按 ADR 0004 运行时读本机合法导出表、不冻结编译期常量 | `docs/decisions/0004-runtime-data.md`；`WC3-MELEE-RULES.md:340` B 类数值口径 |
| C9 | 参考优先级 `openwar3` 高于 `W3AndroidEngine`；只读参考不复制代码、不引入依赖 / 子模块 | `docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」小节；`docs/decisions/0001-license.md`；本 change `design.md`「## 参考项目对照」 |

## 待确认项

- **【待确认】人工验收与双平台门禁**：真窗口 `8.x` 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律待人工 / 待 VM；`WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定升级属人工拍板，CPU 回归不冒充「规则已完整实现 / 已人工验收」，AI 不代签。
- **【待确认】前序子 change 是否新增权威运行态字段**：本批按形态①不新增；若前序实施期新增并 bump 29→30，本回归的 golden hash / `sim_match_tests.rs:339` 断言与改坏验红由规格门重新核对，不静默放宽（见 C6）。
- **【待确认】数值真值 `[待核]`**：三档倍率 / 波次帧 / 耐心次数仍按 ADR 0004 运行时注入，由 `content-owner` + 人工以本机合法导出表核对后给结论，AI 不代签。

## 规则文档同步

- 本批**只成文、未触及 `crates/**`**，不新增玩法实现：**无需同步** `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 附录「规则 → 实现覆盖对照」（依据：只写 `openspec/changes/ai-determinism-regression/` 下四件套与 `decision-memo.md`，不改条文、不改实现状态、不改参考项目数量，CPU 回归不冒充规则已完整实现）。结论由 `tools/scripts/verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核；实施期收尾按 `tasks.md` 3.3 复核。

## 移植文档同步

- 本批**未触及** `docs/porting/**`：只写本 change 目录内文件，不新增 / 编辑推导层篇目；按 `openspec/config.yaml` 的 `rules.tasks` 豁免口径「未触及 / 未同步写明依据」登记**无需同步 + 依据**。伞 change 总纲 K1–K12 的 `openwar3` 参考对照与考古结论由实施期按上游 token `openwar3` 经 `port-doc-syncer` 完成契约与同步，本批不冒充已同步。

## 源码分析同步

- 本批**未触及** `crates/**` / `docs/analysis/**`：四件套与 `decision-memo.md` 为纯文档，不新增 / 编辑源码分析篇目，按豁免口径登记**无需同步 + 依据**。`tasks.md` 2.x 的实现型落点属后续批次，届时按 `docs/analysis/00-索引.md` 的 `F:` owner 映射（`core/` 分组）由 `analysis-doc-syncer` 落盘并跑 `python tools/scripts/check_analysis_docs.py`；`verify_all.py::analysis_doc_sync_check()` 做结构门禁、结论真伪由 `critic` 复核。

## 规格门

- status: approved
- fingerprint: 9271bac59dc6e1585abaa17946053347b263e4991deb0323a41addcd1b3f56fd
- approved_by: 用户（2027-01-01 本会话明确指令「还是新建一个总 change，然后多次提交、多个子 change，中途不要停下来一直做完总 change 归档为止」，以本轮指令为明确方向拍板记载；子 change 按总纲对应项成文）
- date: 2027-01-01
- reason: 用户本轮指令为明确方向拍板记载、不拿沉默当授权；`reference-researcher` 的 T4 / T7 参考对照报告与考古对照报告已由伞 change 总纲 `design.md` K1–K12 承载带固定提交 `f66d2830` 的逐锚结论，本子 change 逐锚复核后复用且无参考缺口需新增拍板；四件套按 `CODEBUDDY.md §8` 同一轮成文，指纹由 `python tools/scripts/verify_all.py --fingerprint ai-determinism-regression` 实算回填；实施与人工验收仍待后续批次。

## 验证记录

- **成文期**：`openspec validate ai-determinism-regression` → valid；`python tools/scripts/check_encoding.py`、规格门指纹与「## 规格门」一致；`verify_all.py` 的 Python 部分（决策纪要 / 规格门 / 规则文档同步 / 源码分析同步）结构门禁通过。
- **Debian13 VM 实施批次实测（2027-01-01）**：新增 `crates/w3-core/tests/ai_three_tier_determinism.rs`（crate 根集成测试，5 个测试）：`cargo test -p w3-core --test ai_three_tier_determinism -- --nocapture` 5 passed（三档双实例 120 帧逐帧哈希 / 快照 / `first_difference()` 一致、决策源唯一不入帧流、未注入态逐字节不变、两组形态①反例元断言）；A-B 改坏验红：右实例改 Insane 得 `reason=interleaved_state_hash frame=0 diff=Some("content_hash")`、恢复后 5 passed；`cargo fmt --all -- --check` OK、`cargo test -p w3-core --lib` 139 passed、`determinism` 35 passed、`cargo test --workspace` 与 `python3 tools/scripts/verify_all.py` → `Verification OK`。**三类文档同步核对**：规则文档 §15 / 附录覆盖对照由 `docs-owner` 已同步、`docs/porting/openwar3/**` 由 `port-doc-syncer` 已同步、`docs/analysis/core/**` 由 `analysis-doc-syncer` 已同步，三个知识库门禁 `violations=0`。
- **如实登记**：真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签（`CODEBUDDY.md §10`）。
