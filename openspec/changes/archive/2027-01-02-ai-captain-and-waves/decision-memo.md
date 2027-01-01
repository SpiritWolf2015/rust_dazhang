# 决策纪要 — ai-captain-and-waves

> 取料纪律：基于仓库 artifacts 与本轮用户明确指令回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产或本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 序列第 8 项承接 captain 与波次，总纲规格门已通过 | `openspec/changes/ai-behavior-full-completion-milestone/tasks.md` §2 |
| C2 | 现有 `push_wave` 是 `SpawnWave` 计数器、形状表只存中性形状 | `crates/w3-core/src/ai_decision_pass.rs:149-189`；`crates/w3-core/src/ai_captain_rules.rs` |
| C3 | 新增权威态四处同步、三版本号按实施时权威值递增、golden hash 重取、反向验红 | `CODEBUDDY.md:50-56`；`crates/w3-core/src/snapshot.rs:310-311`；`crates/w3-core/tests/determinism.rs` |
| C4 | 迷雾是按玩家视角分槽的权威态、互补口径与不注入帧流 | `WC3-MELEE-RULES.md:59,61,231,253`；`crates/w3-core/src/sim_match_world.rs:1553-1568` |

**实施期现状翻转与锚刷新（2027-01-02，`critic` 代码门 R1；只追加不改原文）**：C2 / C3 描述的是**成文期基线缺口**——`crates/w3-core/src/ai_decision_pass.rs:149-189` 现为 `push_economy` / `push_build` 经济与建造 pass，`crates/w3-core/src/snapshot.rs:310-311` 现为 v31 建造放置注释；两处成文期锚可作「为什么决定」的成文期证据（`critic` 代码门 R1 指出其已不再是实施后现状锚），**不再作实施后现状锚**。实施后真实锚逐条 `Grep` 核实：`crates/w3-core/src/ai_decision_pass.rs:205`（`captain_plan`）、`:251`（`decision_commands`）、`:524`（`captain_plan` 调用）、`:536`（`apply_captain_plan` 调用）；`crates/w3-core/src/ai_captain_state_rules.rs:32`（`CAPTAIN_LADDER_LEVELS`）、`:35`（`CAPTAIN_PHASES`）、`:186`（`LadderKnowledge`）、`:203`（`bypass_fog_admits`）、`:311`（`pick_target`）；`crates/w3-core/src/ai_captain_state.rs:23`（`CAPTAIN_HASHED_FIELDS` 九枚诊断名）、`:90`（`hash`）、`:117`（`first_difference`）；`crates/w3-core/src/sim_match_captain.rs:235`（`apply_captain_plan`）、`:295`（`advance_captain_waves`）。**停止条件 1 结论**：C2 / C3 的「现状」被本 change 有目的地翻转（正是本子 change 要消除的 `SpawnWave` 计数器 / 形状表回落缺口与三版本号口径），C1 / C4 锚仍成立、无一条被证伪，**不构成拍板决策 / 规格门被证伪**；本注记只追加 `decision-memo.md` 正文，C2 / C3 原文与成文期锚一字不动、四件套一字未动、指纹 `5b1eb51b…` 未解锁、无需重走规格门。

## 拍板决策（含被否备选与理由）

- **P1 按序列第 8 项做 captain 状态机与编组权威态**（锚：总纲 `proposal.md` 子 change 8、正式参考对照报告 T4 / T2）：替换 `SpawnWave`、复用内部接缝、四处同步。被否：波次计数器（形状表残留）；照搬浮点 `ATTACK_PERIOD`（ADR 0002）。
- **P2 `bypassFog` 只作只读知识门**（锚：`WC3-MELEE-RULES.md:59,231`）：被否：`bypassFog` 改写迷雾网格 / 另立第二套网格。

## 被否方向台账

- **R1 继续用形状表 / `SpawnWave` 计数器 / `model fallback` 计数冒充真实 AI 行为**：否，用户本次批评即针对该缺口；验收线按可观测 EI 行为链判定。
- **R2 改成 host 权威侧 AI 命令下发或改 `R12.7` 已拍板 JASS 脚本解释形态**：否，`WC3-MELEE-RULES.md:61` §0.3 T5 与 `:253` 已拍板口径；本 change 只替换 `run_decision_pass` 形状表回落（互补口径）。
- **R3 新增权威态却不四处同步 / 不按实施时权威值递增一次 bump 三版本号 / 不重取 golden hash**：否，`CODEBUDDY.md §5` 硬门禁与 ADR 0002 / ADR 0005。
- **R4 复制参考项目代码或把其自述结论当经典真值**：否，ADR 0001 / ADR 0004 与 `UPSTREAM.md:122-128` 参考优先级。

## 待确认项（如实标注，不冒充已拍板）

- **【待确认】数值真值 `[待核]`**：波间隔 / 首波延迟 / ladder 阈值由 `content-owner` + 人工用本机合法导出表核对后换算整数帧、按 ADR 0004 运行时注入，不冻结编译期常量。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 一律待人工 / VM；本 change 不代签。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；`tasks.md` §1 / §2 / §3 全勾、三类文档同步结论齐全。
3. 不以「预设问题问完 / 问了 N 轮」当收敛。

## 规则文档同步

- **已同步（2027-01-02 第一批收口）**：本 change 触及玩法实现（`crates/w3-core/src/ai_captain_state.rs`、`ai_captain_state_rules.rs`、`ai_decision_pass.rs`、`sim_match_captain.rs`），按 `WC3-MELEE-RULES.md` §14 第 2 条 / 第 5 条与 `CODEBUDDY.md §9`「规则文档同步」正式规则，在 `docs/references/WC3-MELEE-RULES.md:574` §15 追加「2027-01-02（AI 行为总纲子 change 8 captain 与波次权威态规则文档同步核对）」条目（就地追加、不重排编号），并在附录「规则 → 实现覆盖对照」R1（`:403`）/ R10（`:413`）/ R12（`:415`）三行末列就地补进展登记：R1 / R10 仍 `已落地（CPU 回归）`、R12 仍 `部分落地`，三态原样不动、只登记实现覆盖进展不升级判定。
- **条文不动**：规则条文与 `R-x.y` 编号未变、M6 JASS 形态未改、`S1`–`S6` 与 `N1`–`N6` 范围 / §13.7 现状 / 参考项目数量仍五个不动；`design.md` / `proposal.md` / spec delta 引用 `R12.7` / `R12.2` / `R1.4` / `R10.5` / `S1` 只作需求依据与核对锚，金矿 / 树木 / 主基地等建筑与资源点 MUST NOT 响应 `Move`（`R1.4`）。
- **如实登记**：CPU 回归 / 权威态四处同步 MUST NOT 冒充「规则已完整实现 / 已人工验收」；ladder 阈值 / 相位帧数 / 编组名额倍率等数值真值仍 `[待核]`，按 ADR 0004 由 `content-owner` + 人工用本机合法导出表核对后运行时注入、不冻结编译期常量；真窗口 `8.x` 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、AI 不代签（`CODEBUDDY.md §10`）。
- **门禁与复核**：`python tools/scripts/verify_all.py::rule_doc_sync_check()` 返回 True（只校验小节存在且非空，`task 3.1`）；结论语义真实性（是否真同步、是否把规则编号引用冒充已实现、真窗口人工清单是否未标通过）由 `critic` 清单第 13 项内容层复核。

## 移植文档同步

- **本次 change 是否触及 `docs/porting/**`：触及，已同步（2027-01-02 第一批收口）。** 按 `CODEBUDDY.md §9` 串联「一次参考对照 → 考古对照 → 移植文档同步」与 `openspec/config.yaml:61-75` token→目录映射，上游 token **`openwar3`**（`docs/references/UPSTREAM.md:15`，固定提交 `f66d2830`，MIT，矩阵 T4 玩法 / 技能语义主参考 + T7）→ `docs/porting/openwar3/`，横向 K2 补 `rts_kernel_cs`（`edb8790`，T2）、K4 补 `vera20k`（`305ea3a75`，T1）；玩法 / 技能语义主参考按 `UPSTREAM.md:122-128`「参考优先级」取 `openwar3`，优先级高于 `W3AndroidEngine`（AGPLv3，仅借鉴语义、禁止复制代码），不跨 token 堆放。
- **回写落点（逐条仓库相对路径）**：新增唯一篇目 `docs/porting/openwar3/details/10-captain状态机与六级目标阶梯.md`（321 行，front matter 四字段 `status` / `owner` / `token` / `updated`、九段结构 + 6 张 mermaid 图与逐锚说明表、67 处上游锚 / 12 文件 `git show f66d2830:<path> | nl -ba` 实测 bad=0、本项目侧 50 锚 bad=0）；就地更新 `docs/porting/openwar3/00-索引.md` 篇目表 10 行与「最近索引登记」段、`docs/porting/00-索引.md` 目录清单两行与末段同步段、`docs/porting/comparison/00-索引.md` 本轮对照登记末条、`docs/porting/vera20k/00-索引.md` K4 对照段、`docs/porting/reports/00-索引.md` 第 48 条；`docs/INDEX.md:72` 由 `docs-owner` 就地追加 10 链接，01–09 未动、不重编号、只增不覆盖。
- **验证与登记**：`python tools/scripts/check_porting_docs.py` `files=36 violations=0 selftest=ok`（29/29）、`index_orphan` / `porting_index_orphan` / `dead_link` 消项；由 `port-doc-syncer` 按 token 在 `task 3.3` 的 tasks 全勾之后、归档之前完成 details 条目 / 最近索引 / 对照表回写并回填本结论。
- **推导层边界与缺口口径**：`docs/porting/**` 属 L3 推导层、非权威，不覆盖 `CODEBUDDY.md` / `WC3-MELEE-RULES.md` / ADR / 主 `openspec/specs`，不复制 TypeScript / C# 源文件；`【待确认】` 两类与 3 个质疑点如实登记，本文件「## 待确认项」两项不冒充已清空；`status: 在写` 按 `docs/porting/00-索引.md:38` 保留不改终态、不把推导层结论写成权威事实、不代签人工验收。

## 源码分析同步

- **本次 change 是否触及 `crates/**`：触及，已同步（2027-01-02 第一批收口）。** 按 `docs/analysis/00-索引.md` 的 `F:` owner 映射命中 `core/`（新增 / 改动 `crates/w3-core/src/ai_captain_state.rs` 等 5 文件）与 `crosscutting/`（版本号 / 门禁链），由 `analysis-doc-syncer` 以 HEAD `50beabf` vs 工作树 101 变化文件、`difflib.SequenceMatcher(autojunk=False)` equal 块对齐：**383 条锚纯平移 + 10 条 `anchor_out_of_range` 归位**（`ai_decision_pass.rs:549→538`、`:545→531`、`:554→543`）+ 20 处版本常量语义重定位（`snapshot.rs:340-341→360-361`、`packet.rs:163→173`），全层锚 `BAD=0`。
- **回写落点**：放行内容层刷新 `docs/analysis/core/18-AI形状表与决策编排.md`（captain 四态机 / 六级 ladder / `CaptainState` 九枚诊断名四处同步 / `bypassFog` 只读知识门 / 替换 `SpawnWave` 计数器 / 三版本号 32→33）与 `docs/analysis/crosscutting/01-权威状态四处同步与版本号.md`（当前 33 + v33 golden hash `0x005cec7bd6a5ed81` / 分层基线 `0x9dbeaaf4cb5fce0a` 作为 Debian13 VM 一侧实跑值、不声称全平台确定性），另 9 篇最小必要现状声明刷新；22 篇 `updated` 到 2027-01-02、`docs/analysis/core/00-索引.md` / `docs/analysis/crosscutting/00-索引.md` 覆盖登记。
- **验证与复核**：`python tools/scripts/check_analysis_docs.py` `files=49 violations=0 selftest=ok`（19/19）、`verify_all.py::analysis_doc_sync_check()` True（结构门禁，`task 3.2`）；结论语义真实性由 `critic` 内容层复核。
- **推导层边界**：`docs/analysis/` 属 L3' 推导层、非权威，锚刷新不冒充新实现或人工验收；本批无篇目增删 / 改名 / `status` 迁移，`docs/INDEX.md` 无需同步（逐文件登记未变）。

## 规格门

- status: approved
- fingerprint: 5b1eb51bc9119e36053d7de742d7d89fe2115b66e5531319e7f1cf1bce36672f
- approved_by: 用户 2027-01-01 明确方向拍板「按上一轮方式新建总 change 开始实现，不要停，直到做完为止」+ 总纲 `ai-behavior-full-completion-milestone` 规格门通过（`critic` 第二轮复审 0 blocker、B1 与 R1–R5 全核销 + lead 拍板①互补口径 + 用户方向指令）；本子 change 按总纲 `tasks.md` §2 第 8 项与 `design.md`「子 change 序列的参考矩阵映射」编排，四件套按 `CODEBUDDY.md §8` 同一轮成文。
- date: 2027-01-01
- reason: 方向拍板与总纲规格门批准在先、子 change 成文在后；人工清单如实标注、`verify_all.py` 门禁不可省，子 change 实施与人工验收仍待后续批次。

## 验证记录

- **成文（R2 就地更正）**：`openspec validate ai-captain-and-waves` 与 `openspec validate --all` 通过、`python tools/scripts/check_encoding.py` 通过；`python tools/scripts/verify_all.py --fingerprint ai-captain-and-waves` 实算指纹回填「## 规格门」，宿主机 Python 结构门禁通过；完整 `verify_all.py` 的 cargo 两步**已由 VM 侧实施 / 收口批次回传**（见下条），原「待 VM、不冒充已跑」与旧「无需同步」三句均就地改为与本批实施结论一致、不自相矛盾。
- **本批实施与回归（VM / 宿主机回传）**：VM Debian13 侧 `cargo fmt --all -- --check` 退出码 0、`cargo test -p w3-core --lib` 169 passed、`cargo test -p w3-core --test determinism -- --nocapture` 35 passed、`cargo test -p w3-core --test ai_captain_and_waves` 7 passed、`cargo test --workspace` 180 组全绿、`python3 tools/scripts/verify_all.py` `Verification OK`（lead 最终树 130+ 文件全量同步 VM 后复跑亦 OK）；宿主机 `python tools/scripts/check_encoding.py` 1737、`check_code_budget.py` 0 超标（474 files）、`check_source_conventions.py` 474、`check_commit_messages.py` 全绿；三知识库门禁 `check_porting_docs.py`（36 / 0）、`check_analysis_docs.py`（49 / 0）、`check_development_docs.py`（6 / 0）violations=0；host↔VM `crates/w3-core` 217 文件、`w3-net` + `w3-relay` 34 文件、三 crate 24 文件 sha256 一致。
- **确定性与版本口径**：三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 33/33/33；golden hash 连跑两次重取 `0x005cec7bd6a5ed81`（41 行 / 1371 字节、sha256 `4f28530b…`）、分层哈希链基线 `0x9dbeaaf4cb5fce0a`（原 `0x03fd004ea799a00a` 作历史）；旧 v32 快照 `UnsupportedVersion` / 网络包 `VersionMismatch` 明确拒绝、无兼容垫片；`w3net.proto` 一字不动、不新增 message / tag / 命令变体（ADR 0002 / ADR 0005）。
- **形态① A-B 改坏验红（实施证据，`CODEBUDDY.md §5` / `critic` 清单 11③）**：缺陷态 A「`SpawnWave` 计数器接回」→ `reason=spawn_wave_counter_removed` 判红；缺陷态 B「`self.captains.hash` 移除」→ `reason=ladder_hashed` 判红且分层基线回退 `0x03fd004ea799a00a`；缺陷态 C「快照里抹掉 captains」→ 6 项全红（含 `reason=resumed_frame_hash`）；恢复后 `ai_captain_and_waves` 7 passed、`determinism` 35 passed。证明旧形状表 / 缺陷态必失败、新实现必通过，上列 A-B 对照输出只作额外留痕、不冒充人工验收。
- **`critic-9` 代码门结论与 residual 如实登记**：结论 **0 代码 blocker、可提交**；其归档 blocker 正是「三类同步结论 / tasks 勾选 / memo 验证记录」未收口，由本批解决。**R1**（`decision-memo.md:11` C2 锚 `ai_decision_pass.rs:149-189` 现为 push_economy / push_build、`:12` C3 锚 `snapshot.rs:310-311` 现为 v31 注释）属成文期基线锚，按先例只追加「实施期现状翻转与锚刷新（2027-01-02，`critic` 代码门 R1）」段：C2 / C3 原文与成文期锚一字不动，注明可作「为什么决定」证据但不再作实施后现状锚，给实施后真实锚并逐条 `Grep` 核实，结论「现状被本 change 有目的地翻转、不构成拍板决策 / 规格门被证伪、指纹未解锁」。**R2**（memo 旧「无需同步」/「cargo 两步待 VM」过时句）已就地改为与实施批次一致（见「成文」条）。**R3**（`sim_match_captain.rs:363` 阶段 8 二次 `resolve_attacks` 冷却双减）/ **R4**（`sim_match_captain.rs:197` 营地 `visible` 取 `slot(unit.owner)` 死字段）已派 `sim-owner` 修根因并补回归，落地后在本节补一条结论，不冒充已修。**R5**（JASS 注入态仍由 `jass_vm.rs:550` 发 `SpawnWave`、`run_jass_ai` 优先，captain 四态机不生效）属已拍板互补口径，`design.md:5` / `WC3-MELEE-RULES.md:61` §0.3 T5：如实标注覆盖范围、**不冒充「AI 全形态完成」**。
- **R3 / R4 收口结论（`sim-owner` 修根因后按上条预留补记，2027-01-02）**：`critic-9` 代码门的 R3 / R4 语义偏差已按修根因方案落地并全绿，不再属 residual、也不冒充人工验收。**R3**（阶段 8 二次 `resolve_attacks` → 冷却双减 / `pending_deaths` 延后）：captain 作业推进从阶段 8 迁到 `step()` 既有阶段 5 的攻击汇入族 5d（`crates/w3-core/src/sim_match_frame.rs:448-456`，`:456` 仍是全文件唯一 `self.resolve_attacks(frame, &attacks);`），`advance_captain_waves` 改为接收 `&mut Vec<(EntityId, EntityId)>`，攻击对只经 `order_attack(..., attacks)` 追加到本帧同一 `attacks`、由阶段 6 唯一 `resolve_attacks` 结算；`crates/w3-core/src/sim_match_world.rs:1392-1395` 移除阶段 8 调用并留中文 `[取舍]` 说明，`crates/w3-core/src/sim_match_captain.rs:19-26` 模块级 `[取舍]`。不新增权威字段 / 帧阶段编号 / 随机流 / 排序键 / 命令变体，三版本号 33/33/33 与 golden hash 未动。**R4**（营地 `visible` 取中立席死字段）：改为 `slot(target)` 目标席权威迷雾分槽只读派生（`sim_match_captain.rs:84/170/216`），营地候选经既有 `expansion_is_known(&candidate, knowledge)` 同一只读知识门（`:219`）被 ladder 真实消费；`bypassFog` 只放宽知识判据、不反写分槽；`crates/w3-core/src/ai_captain_state_rules.rs:297-304` 补中文 `[取舍]` 文档。
- **两处 `[取舍]` 明确登记（`sim-owner` 要求）**：① captain 作业由阶段 8 迁到 5d 是 R3 根因修法，`design.md` 未写死阶段号、四件套一字未改（指纹 `5b1eb51b…` 未解锁、无需重走规格门）；② 营地候选与扩张共用只读知识门（非作弊档受目标席权威迷雾约束、`Insane` 的 `bypassFog` 只读放宽），与 `crates/w3-core/src/ai_insane_rules.rs:95` 的 `knows_gate` 形状并列登记，只作实现取舍、不冒充 `WC3-MELEE-RULES.md` 规则事实。**R5**（`crates/w3-core/src/jass_vm.rs:550` 仍发 `SpawnWave`、`run_jass_ai` 优先）维持原「已拍板互补口径、不冒充 AI 全形态完成」结论不变。
- **回归与形态① A-B 改坏验红（共 10 项）**：新增 `crates/w3-core/tests/ai_captain_and_waves.rs` 3 项回归——`injected_attack_interval_gates_captain_waves_once_per_frame`（`base_attack_interval_frames=3` 冷却 `2→1→0→2` 不双减）、`captain_wave_creep_death_is_settled_in_the_same_frame`（`pending_deaths` 不延后）、`camp_visibility_uses_target_fog_slot_and_bypass_fog_is_read_only`（A/B/C 三档 + 网格不反写）；R3 缺陷态 `reason=cooldown_never_double_decrements` / `reason=death_notice_not_delayed_one_frame` / `reason=no_second_resolve_in_captain` → 2 failed / 8 passed，R4 缺陷态 `reason=neutral_slot_must_not_admit_camp` FAILED，修复态 10 passed，满足 `CODEBUDDY.md §5` 与 `critic` 清单第 11 项③。
- **最终门禁与归档 blocker 消项**：VM `cargo fmt --all -- --check` 退出码 0、`cargo check -p w3-core` 零 warning、`cargo test -p w3-core --lib` 169 passed、`--test determinism` 35 passed、`--test ai_captain_and_waves` 10 passed、`cargo test --workspace` 180 组全绿、`python3 tools/scripts/verify_all.py` `Verification OK`；宿主 `python tools/scripts/check_encoding.py` 1737、`check_code_budget.py` 0 超标、`check_source_conventions.py` 474；host↔VM `crates/w3-core` 整树摘要一致 `3416000d…cf`；VM tar 恢复后已 `touch` 强制重编译、无残留调试代码。`critic-9` 归档 blocker（三类同步结论 / tasks 勾选 / memo 验证记录）至此全部消项，具备归档条件。
- **本批收口校验**：`openspec validate ai-captain-and-waves --strict` 与 `openspec validate --all` 通过、`python tools/scripts/check_encoding.py` / `check_commit_messages.py` 通过；`python tools/scripts/verify_all.py --fingerprint ai-captain-and-waves` 仍为 `5b1eb51bc9119e36053d7de742d7d89fe2115b66e5531319e7f1cf1bce36672f`（规格门未解锁）；宿主机 Python 四项结构门禁 `decision_memo_check` / `spec_gate_check` / `rule_doc_sync_check` / `analysis_doc_sync_check` 全 OK；`tasks.md` §1 / §2 / §3 共 11 项全勾（含 `- - [x] 2.1` / `- - [x] 2.2` 双层列表），`TASKS_CHECKBOX_RE` 归一化后不改变四件套指纹。
- **主 specs 变化**：本批（成文 + 实施 + 第一批收口）未归档、未合并 delta，主 `openspec/specs/` 无变化；归档由后续指令承接。
- **如实登记**：真窗口 `8.x` / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签；ladder 阈值 / 状态机帧数 / 编组名额倍率 `[待核]` 按 ADR 0004 运行时注入；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」。
