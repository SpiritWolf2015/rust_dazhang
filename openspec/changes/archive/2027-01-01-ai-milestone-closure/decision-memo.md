# 决策纪要 — ai-milestone-closure（总纲 §2.10 / §3）

## 拍板决策

- **P1 收口 change 只做汇总验收编排，不自行实现功能或冒充完成**（锚：本会话用户 2027-01-01 指令「还是新建一个总 change，然后多次提交、多个子 change，中途不要停下来一直做完总 change 归档为止」；伞 change `ai-computer-full-completion-milestone/tasks.md:17,19-24`、`proposal.md:23` 归档条件、`design.md:32-38` D4；`CODEBUDDY.md §8 / §9 / §10`）：本子 change 定义十个子 change 归档核对、主 specs 合并、总纲 tasks 全勾、门禁复核、三类文档同步收口与人工边界；不以自身一条回归或一句「已完成」冒充 AI 功能完整 / 规则已实现 / 人工验收通过。**被否备选**：① 用一条回归宣称 AI 功能完整 → 否，用户此前已明确纠正伞 change 定位（总纲 `decision-memo.md:5` P1 被否②）；② 提前归档伞 change → 否，与「一直做完总 change 归档为止」不符；③ AI 代签人工验收 → 否，`CODEBUDDY.md §10` 人工独占。
- **P2 三类文档同步收口按 owner 分工与就地更新口径**（锚：`CODEBUDDY.md §9` 串联段、`openspec/config.yaml` context 与 `rules.tasks`、`docs/INDEX.md` 权威等级登记、`docs/references/WC3-MELEE-RULES.md` §14 第 5 条、`docs/porting/00-索引.md`、`docs/analysis/00-索引.md`）：收口时由 `docs-owner` 落 §15 / 附录覆盖对照、由 `port-doc-syncer` 按 `openwar3` token 就地刷新 `docs/porting/openwar3/**`、由 `analysis-doc-syncer` 按 `F:` owner 映射回写 `docs/analysis/core/**`，`docs/INDEX.md` 逐文件登记与「改名 / 重定向表」由主 agent / `docs-owner` 同 commit 同步。**被否备选**：① 由 `spec-steward` 越界写 `docs/**` → 否，可写范围仅 `openspec/` 与 `docs/decisions/`；② 把推导层结论写成权威事实 → 否，`docs/INDEX.md` 权威等级；③ 归档后补同步 → 否，`CODEBUDDY.md §9` 要求 tasks 全勾之后、归档之前完成。
- **P3 人工清单如实标注、AI 不代签**（锚：`CODEBUDDY.md §3 / §10`、`docs/references/WC3-MELEE-RULES.md` §13.7；伞 change `decision-memo.md:21` C7 / `:40` 待确认项、`tasks.md:24` 3.4）：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」；附录 R12.7 覆盖判定升级属人工拍板、未升级如实登记；CPU 回归不冒充「规则已完整实现 / 已人工验收」。**被否备选**：① 用 CPU 回归冒充真窗口人工清单通过 → 否，§13.7；② 把「待人工 / 待 VM」写成已通过 → 否，AI 不代签。
- **P4 参考对照结论复用伞 change 总纲 K1–K12 与固定提交逐锚**（锚：伞 change `design.md:47-64`「## 参考项目对照」K1–K12、`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」；`CODEBUDDY.md §1`）：T4 玩法 / 技能语义主参考取 `openwar3`（MIT），优先级高于 `W3AndroidEngine`（AGPLv3，仅借鉴语义、禁止复制代码）；冲突按矩阵裁决，业务规则唯一权威仍是 `WC3-MELEE-RULES.md`。

## 承重约束

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 十个子 change 全部归档并合并主 specs、总纲 tasks 全勾、验收线达标、人工清单由人工 / VM 给结论后才归档伞 change | 伞 change `proposal.md:23`、`tasks.md:19-24`、`design.md:32-38` D4；`CODEBUDDY.md §9 / §10` |
| C2 | AI 决策 MUST 落在既有 `run_ai` 各端重算接缝内，MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源或随机流 | `WC3-MELEE-RULES.md:61` §0.3 T5、`:248` R12.2、`:250` R12.4、`:253` R12.7；`openspec/specs/ai-player-lockstep/spec.md:7-20` |
| C3 | 难度承接已拍板形态①；收口不新增权威运行态字段、不 bump 三版本号；若前序新增字段 MUST 按 `CODEBUDDY.md §5` 四处同步、29→30、golden hash 重取与改坏验红 | `openspec/changes/archive/2027-01-01-ai-difficulty-injection/decision-memo.md:5`；`CODEBUDDY.md §5`；`crates/w3-core/src/snapshot.rs`、`crates/w3-core/src/sim_match_tests.rs:339` |
| C4 | 未注入态 `defs_hash` / `content_hash` / golden hash 与中性 `Gather` 回落逐字节不变；整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 29 快照 | `CODEBUDDY.md §5`；`docs/decisions/0002-determinism.md`；`openspec/specs/ai-difficulty/spec.md:30-44` |
| C5 | 迷雾是按玩家视角分槽的**权威状态**、进 FNV-1a 哈希 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 恢复；`bypassFog` 只作基于权威分槽的只读知识门 | `WC3-MELEE-RULES.md:231` R10.5、`:59` T3；`openspec/specs/authoritative-fog-of-war/spec.md`；伞 change `decision-memo.md:22` C9 |
| C6 | 三类文档按权威等级：`docs/references/WC3-MELEE-RULES.md` 为需求源、`docs/porting/**` 为 L3 推导层、`docs/analysis/**` 为 L3' 推导层，均不进状态哈希 / 快照、不得覆盖权威层 | `docs/INDEX.md`；`CODEBUDDY.md §9`；`openspec/config.yaml` context；`docs/porting/00-索引.md`、`docs/analysis/00-索引.md` |
| C7 | 规则文档同步按 §14 第 5 条只追加实现状态、不改 `R-x.y` 条文正文 / S1–S6 / 参考项目数量；附录 R12.7 覆盖判定升级属人工拍板 | `docs/references/WC3-MELEE-RULES.md` §14 第 5 条、§15；`CODEBUDDY.md §9`「规则文档同步」正式规则 |
| C8 | 移植 / 源码分析文档同步由 `port-doc-syncer` / `analysis-doc-syncer` 按 token 与 `F:` 映射就地更新、编号不重排；`docs/INDEX.md` 逐文件登记与「改名 / 重定向表」同 commit 同步 | `CODEBUDDY.md §9`；`docs/porting/00-索引.md`；`docs/analysis/00-索引.md`；`openspec/config.yaml` 的 `rules.tasks` |
| C9 | 回归 MUST 含形态①反例元断言；涉及 `w3-core` 改动必跑 `cargo test -p w3-core --test determinism`；Windows 与 Debian 12 x86_64 / rustc 1.99.1 之外仍属待验证项 | `CODEBUDDY.md §5`；`docs/decisions/0002-determinism.md` 复核记录；`openspec/specs/cross-platform-determinism/spec.md`；本 change `specs/ai-player-lockstep/spec.md` 反向验证 Scenario |
| C10 | 参考优先级 `openwar3` 高于 `W3AndroidEngine`；只读参考不复制代码、不引入依赖 / 子模块；数值真值 `[待核]` 按 ADR 0004 | `docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」小节；`docs/decisions/0001-license.md`；`docs/decisions/0004-runtime-data.md`；本 change `design.md`「## 参考项目对照」 |

## 待确认项

- **【待确认】人工验收与双平台门禁**：真窗口 `8.x` 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律待人工 / 待 VM；`WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定升级属人工拍板，AI 不代签。
- **【待确认】十个子 change 实施与归档结论**：本批只成文，实施 / 归档 / 三类文档同步结论由各 owner 在收口期给证据后逐项核对；不拿沉默当已归档、不把 delta 冒充规则已完整实现。
- **【待确认】数值真值 `[待核]`**：三档倍率 / 波次帧 / 耐心次数 / 四族阈值仍按 ADR 0004 运行时注入，由 `content-owner` + 人工以本机合法导出表核对后给结论，AI 不代签。

## 规则文档同步

- **本批（成文期）**：只写 `openspec/changes/ai-milestone-closure/` 下四件套与 `decision-memo.md`，未触及 `crates/**` 与 `docs/**`，按「无需同步 + 依据」豁免口径登记（依据：不改条文、不改实现状态、不改参考项目数量、不把收口 delta 冒充规则已完整实现）。
- **收口期（例外，MUST 同步）**：由 `docs-owner` 按 `docs/references/WC3-MELEE-RULES.md` §14 第 5 条在 §15 变更记录与附录「规则 → 实现覆盖对照」追加十个子 change 的实现状态（主要 `R12.7` / `R12.2` / `R12.4` / `R10.5`），不改 `R-x.y` 条文正文 / S1–S6 / 参考项目数量；附录 R12.7 覆盖判定**升级属人工拍板**、未升级如实登记；CPU 回归不冒充「规则已完整实现 / 已人工验收」。结论由 `tools/scripts/verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核；执行项见 `tasks.md` 2.3 / 3.2。

## 移植文档同步

- **本批（成文期）**：未触及 `docs/porting/**`，只写本 change 目录内文件，按 `openspec/config.yaml` 的 `rules.tasks` 豁免口径「未触及 / 未同步写明依据」登记。
- **收口期（例外，MUST 同步）**：由 `port-doc-syncer` 按上游 token `openwar3` 就地刷新 `docs/porting/openwar3/**` 的 details 条目、最近 `docs/porting/00-索引.md` 登记与对照表，承载总纲 K1–K12 与考古对照报告结论（固定提交 `f66d2830` 的 `openwar3/<path>:<行号>` 锚、九段结构、front matter `status` / `owner` / `token` / `updated`、编号不重排、mermaid 围栏），并跑 `python tools/scripts/check_porting_docs.py`；推导层结论不冒充权威事实，执行项见 `tasks.md` 2.4 / 3.1。

## 源码分析同步

- **本批（成文期）**：未触及 `crates/**` / `docs/analysis/**`，四件套与 `decision-memo.md` 为纯文档，按豁免口径登记「无需同步 + 依据」。
- **收口期（例外，MUST 同步）**：由 `analysis-doc-syncer` 按 `docs/analysis/00-索引.md` 的 `F:` owner 映射把十个子 change 的 `crates/w3-core/src/ai*.rs` 实现落 `docs/analysis/core/**` 七段结构篇目与分组 `00-索引.md` 登记（front matter `status` / `owner` / `crates` / `updated`、mermaid 围栏、`crates/<path>:行号` 可打开锚、就地更新、编号不重排），`docs/INDEX.md` 逐文件登记与「改名 / 重定向表」由主 agent / `docs-owner` 同 commit 同步，并跑 `python tools/scripts/check_analysis_docs.py`；`verify_all.py::analysis_doc_sync_check()` 做结构门禁、结论真伪由 `critic` 复核；执行项见 `tasks.md` 2.5 / 3.1。

## 规格门

- status: approved
- fingerprint: 0b1aab432a40fa562a5983c129567d1e7f3260ef3fd90396d72fee679731c4dc
- approved_by: 用户（2027-01-01 本会话明确指令「还是新建一个总 change，然后多次提交、多个子 change，中途不要停下来一直做完总 change 归档为止」，以本轮指令为明确方向拍板记载；子 change 按总纲对应项成文）
- date: 2027-01-01
- reason: 用户本轮指令为明确方向拍板记载、不拿沉默当授权；`reference-researcher` 的 T4 / T7 参考对照报告与考古对照报告已由伞 change 总纲 `design.md` K1–K12 承载带固定提交 `f66d2830` 的逐锚结论，本子 change 逐锚复核后复用且无参考缺口需新增拍板；四件套按 `CODEBUDDY.md §8` 同一轮成文，指纹由 `python tools/scripts/verify_all.py --fingerprint ai-milestone-closure` 实算回填；三类文档同步收口、十个子 change 实施 / 归档与人工验收仍待收口期由对应 owner / 人工给结论，AI 不代签。

## 验证记录

- **成文期**：`openspec validate ai-milestone-closure` → valid；`python tools/scripts/check_encoding.py`、规格门指纹与「## 规格门」一致；`verify_all.py` 的 Python 部分（决策纪要 / 规格门 / 规则文档同步 / 源码分析同步）结构门禁通过。
- **收口期实测（2027-01-01）**：`openspec list` 十个子 change 归档状态与主 `openspec/specs/ai-difficulty/spec.md` 合并结果逐项核对；总纲 tasks §1 / §2 / §3 全勾；`cargo fmt --all -- --check`、`cargo test --workspace`（EXIT=0）、`cargo test -p w3-core --test determinism -- --nocapture`（35 passed）、`cargo test -p w3-core --test ai_three_tier_determinism`（5 passed）、三个知识库门禁 `violations=0`、`python3 tools/scripts/verify_all.py` → `Verification OK`。**三类文档同步收口已执行**：`docs-owner` 落 `WC3-MELEE-RULES.md` §15 / 附录 R12 行末列与 `docs/roadmap/1.0-gameplay-milestones.md` §8 / `docs/INDEX.md` 六篇登记；`port-doc-syncer` 落 `docs/porting/openwar3/details/02` 与 `docs/porting/comparison/07` 两篇 + 四处索引；`analysis-doc-syncer` 落 `docs/analysis/core/16–19` 四篇 + 五篇就地更新；主 agent 就地刷新五处迷雾旧句为 R10.5 权威态口径。形态①反例元断言由各子 change 回归与 `ai_three_tier_determinism.rs` 承担，A-B 改坏验红证据见子 change 9 纪要。
- **如实登记**：真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」；`WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定升级属人工拍板，AI 不代签（`CODEBUDDY.md §10`）。
