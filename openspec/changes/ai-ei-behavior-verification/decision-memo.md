# 决策纪要 — ai-ei-behavior-verification

> 取料纪律：基于仓库 artifacts 与本轮用户明确指令回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产或本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 序列第 10 项承接 EI 实跑验收，总纲规格门已通过 | `openspec/changes/ai-behavior-full-completion-milestone/tasks.md` §2、`specs/ai-player-lockstep/spec.md` |
| C2 | 用户批评原话与验收线措辞 | 本会话 2027-01-01 用户消息（team-lead 转交）；总纲 `proposal.md` 验收线；`CODEBUDDY.md §3 / §10` |
| C3 | EI 日志 1360 条 `model fallback` 属转交结论、非可复核落盘日志 | team-lead 2027-01-01 转交的实证结论；总纲 `decision-memo.md` C2 |
| C4 | 互补口径与人工验收边界 | `crates/w3-core/src/sim_match_world.rs:1553-1568`；`WC3-MELEE-RULES.md` §13.7 / §14；`CODEBUDDY.md §10` |

## 拍板决策（含被否备选与理由）

- **P1 按序列第 10 项做 EI 实跑可观测行为链验收**（锚：总纲 `proposal.md` 子 change 10、用户批评原话）：四项可观测行为逐项留证。被否：形状表 / `model fallback` 计数冒充；AI 代签真窗口清单；离屏截图代签。
- **P2 表现层只读消费、决策不进帧流**（锚：`WC3-MELEE-RULES.md:61,253`）：被否：HUD 反写权威态凑验收；把 AI 决策注入帧流以便观测。

## 被否方向台账

- **R1 继续用形状表 / `SpawnWave` 计数器 / `model fallback` 计数冒充真实 AI 行为**：否，用户本次批评即针对该缺口；验收线按可观测 EI 行为链判定。
- **R2 改成 host 权威侧 AI 命令下发或改 `R12.7` 已拍板 JASS 脚本解释形态**：否，`WC3-MELEE-RULES.md:61` §0.3 T5 与 `:253` 已拍板口径；本 change 只替换 `run_decision_pass` 形状表回落（互补口径）。
- **R3 新增权威态却不四处同步 / 不按实施时权威值递增一次 bump 三版本号 / 不重取 golden hash**：否，`CODEBUDDY.md §5` 硬门禁与 ADR 0002 / ADR 0005。
- **R4 复制参考项目代码或把其自述结论当经典真值**：否，ADR 0001 / ADR 0004 与 `UPSTREAM.md:122-128` 参考优先级。

## 待确认项（如实标注，不冒充已拍板）

- **【待确认】人工验收与双平台门禁**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 一律待人工 / VM；EI 实跑行为链证据由人工 / VM 给结论、AI 不代签，本 change 不代签。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；`tasks.md` §1 / §2 / §3 全勾、三类文档同步结论齐全。
3. 不以「预设问题问完 / 问了 N 轮」当收敛。

## 规则文档同步

- **需同步，实施批次已按 `CODEBUDDY.md §9` 给出结论并落盘**：`docs/references/WC3-MELEE-RULES.md` §15 追加 1 行（`:576`）变更记录，附录「规则 → 实现覆盖对照」R1 / R4 / R6 / R12 四行末列就地登记「部分落地」进展，`docs/references/EXPORT-YAML-SCHEMA.md:106-107` 补登 `Misc/UnitRoles.yaml` 6 新列（`isAltar` / `isProducer` / `trains` / `builds` / `isBuilding` / `isTownHall`）与「不新增」参考缺口口径；规则条文三态（`[已核]` / `[待核]` / `[取舍]`）不升级、覆盖判定升级仍属人工拍板，不把 `R-x.y` 引用冒充已实现，真值缺列（AI 难度 / 每趟采木量 / 金矿储量 / T2–T3 tier 门槛 / 起始人口）按 ADR 0004 留合法 `[待核]` 参考缺口、不臆造冻结编译期常量；结论由 `verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核，成文 / 实施 / 收口批次按 `CODEBUDDY.md §9` 各自给出结论。

## 移植文档同步

- **触及并已落盘，实施 / 收口批次已按 `CODEBUDDY.md §9` 由 `port-doc-syncer` 给出结论**：新增 `docs/porting/openwar3/details/12-EI实跑行为链与真值注入链.md`（307 行、九段结构 + 6 张 mermaid + 逐锚说明表），四份索引就地登记、`docs/INDEX.md:72` 第 12 篇登记，按上游 token `openwar3` 落点不跨 token 堆放、就地更新不重编号；`python tools/scripts/check_porting_docs.py` 门禁 `files=38 violations=0 selftest=ok`（cases=29 failed=0）；`docs/porting/**` 是 L3 推导层、非权威，不把推导层结论写成权威事实、不覆盖 `CODEBUDDY.md` / `WC3-MELEE-RULES.md` / ADR / `openspec/specs`；结论由 `verify_all.py` 移植知识库结构门禁与 `critic` 复核，成文 / 实施 / 收口批次按 `CODEBUDDY.md §9` 各自给出结论。

## 源码分析同步

- **触及 `crates/**` 实现并已就地刷新，实施 / 收口批次已按 `CODEBUDDY.md §9` 由 `analysis-doc-syncer` 给出结论**：按 `docs/analysis/00-索引.md` 的 `F:` owner 映射刷新 `docs/analysis/**` 35 文件（`core/18` 主刷新、锚平移 492 / 重锚 2 / 新增锚 85），`docs/INDEX.md` 逐文件登记与分组索引回查，无新增篇目 / 重编号；`python tools/scripts/check_analysis_docs.py` 门禁 `files=49 violations=0 selftest=ok`；`docs/analysis/**` 是 L3' 推导层、非权威，与 `docs/porting/**` 的上游考古互不替代，不把推导层结论写成权威事实；结论由 `verify_all.py::analysis_doc_sync_check()` 做结构门禁、结论真伪由 `critic` 复核，成文 / 实施 / 收口批次按 `CODEBUDDY.md §9` 各自给出结论。

## 规格门

- status: approved
- fingerprint: 1776519f6f7e942e8151dadc87feb603b3fb3199e13c40b66314ef71040ba19d
- approved_by: 用户 2027-01-01 明确方向拍板「按上一轮方式新建总 change 开始实现，不要停，直到做完为止」+ 总纲 `ai-behavior-full-completion-milestone` 规格门通过（`critic` 第二轮复审 0 blocker、B1 与 R1–R5 全核销 + lead 拍板①互补口径 + 用户方向指令）；本子 change 按总纲 `tasks.md` §2 第 10 项与 `design.md`「子 change 序列的参考矩阵映射」编排，四件套按 `CODEBUDDY.md §8` 同一轮成文。
- date: 2027-01-01
- reason: 方向拍板与总纲规格门批准在先、子 change 成文在后；人工清单如实标注、`verify_all.py` 门禁不可省，子 change 实施与人工验收仍待后续批次。

## 验证记录

- **成文**：`openspec validate ai-ei-behavior-verification` 与 `openspec validate --all` 通过、`python tools/scripts/check_encoding.py` 通过；`python tools/scripts/verify_all.py --fingerprint ai-ei-behavior-verification` 实算指纹回填「## 规格门」，宿主机 Python 结构门禁通过；完整 `verify_all.py` 的 cargo 两步待 VM、由实施 / 收口批次回传输出，不冒充已跑。
- **主 specs 变化**：收口批次只回填决策纪要 / 勾选 `tasks.md`、未归档、未合并 delta，主 `openspec/specs/` 无变化。
- **实施 / 收口（宿主机）**：`check_encoding.py` 1751 文件、`check_source_conventions.py` 486、`check_code_budget.py` `over_limit=0`、`check_porting_docs.py` / `check_analysis_docs.py` / `check_development_docs.py` `violations=0`、`openspec validate --all` 63 passed；`python tools/scripts/verify_all.py --fingerprint ai-ei-behavior-verification` = `1776519f6f7e942e8151dadc87feb603b3fb3199e13c40b66314ef71040ba19d`，与「## 规格门」一致，勾选 `tasks.md` 复选框按 `TASKS_CHECKBOX_RE` 归一化、不解锁规格门。
- **实施 / 收口（VM 完整入口，由 VM 回传、不冒充宿主机已跑）**：`cargo fmt --all -- --check` / `cargo test --workspace` / `cargo test -p w3-core --test determinism -- --nocapture`（35 passed）/ `python3 tools/scripts/verify_all.py` → `Verification OK`；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 33/33/33、golden hash `0x005cec7bd6a5ed81` 与整份文本 sha256 `4f28530b…` 逐字节不变、无新增权威运行态字段。
- **EI 实跑行为链（VM `/tmp/ai_behavior_acceptance3.log`，240 秒双 AI）**：`building_complete` 2 条 `category=altar`（frame 241/363）、`unit_trained` 非开局帧 2 条 `category=hero`（frame 418/538）、`lumber_worker` 4 条、`army_attack` 82 条，由 `crates/w3-client/src/behavior_evidence.rs` 从 `Snapshot` 权威态只读派生、去重、不反写；日志属 VM 实跑证据，不冒充形状表 / `select_def` / `SpawnWave` 源码级判据 / `model fallback` 计数。
- **形态①反向验证（改坏验红）**：`/tmp/ai_behavior_defect.log` 临时禁用 `run_decision_pass` 缺陷态只剩 9 条开局实体、四类全缺，恢复实现后四类齐全，A-B 对照证明旧形状表 / 缺陷态必失败、新实现必通过（`CODEBUDDY.md §5`）。
- **如实登记**：真窗口 `8.x` 人工验收 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」。

## 已知限制

> 以下为 `critic` 代码门（代码层 0 blocker）残留项，如实登记、不解锁规格门：四件套已锁定，改任一 artifact 即需按 `CODEBUDDY.md §9` 重走规格门与人工拍板，故仅登记不改 `proposal.md` / `design.md` / `specs/**`。

- ① **陈旧版本号口径**：`proposal.md:26` / `design.md:5,60` 仍写「当前 30」「首批 30→31」，实施期权威值为 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 33/33/33（`CODEBUDDY.md §5`、`openspec/config.yaml` context），以代码权威值为准、四件套锁定不改。
- ② **K2 锚偏差**：`design.md:53` K2 锚 `index.ts:6-9` 与 `AI_SCRIPT_RACES` 实测 `:72-77` 的偏差，沿用同伞 change 第 9 项子 change 口径登记，不改四件套。
- ③ **符号锚行号漂移**：`crates/w3-core/src/sim_match_world.rs:1553-1568` / `:1657-1698` 在 `decision-memo.md:13`（C4）、四件套、4 份 porting 索引及新篇共 9 处被标作 `run_ai_decision_chain` / `run_jass_ai`，实际符号位于 `:1594` / `:1706`；机械门禁只校验行号在范围内（`check_analysis_docs.py` / `check_porting_docs.py`），L3 按符号名定位仍可读（`CODEBUDDY.md §9` 知识库图形化表达），登记不改四件套。
- ④ **移植索引中间态叙述**：`docs/porting/00-索引.md` 本轮同步段仍写「落盘后门禁仍如实报一次性 `index_orphan`」的中间态，实际 `docs/INDEX.md:72` 登记第 12 篇后 `check_porting_docs.py` 已 `violations=0`，以最终门禁输出为准。
- ⑤ **EI 实跑证据非落盘锚**：EI 实跑与形态①反向验证日志属 VM 会话转交结论（`/tmp/ai_behavior_acceptance3.log` / `/tmp/ai_behavior_defect.log`），非可复核落盘锚，验收归人工 / VM、AI 不代签；真值缺列按 ADR 0004 留 `[待核]`，不冻结编译期常量。
- ⑥ **重复待确认项已合并**：`critic` 代码门 B1 指出的 `decision-memo.md:29-30` 两条近乎重复「【待确认】人工验收与双平台门禁」已合并为一条，人工验收边界口径不变、「## 待确认项」仍非空。
