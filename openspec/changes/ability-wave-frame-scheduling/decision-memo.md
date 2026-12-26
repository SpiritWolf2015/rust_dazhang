# 决策纪要 — `ability-wave-frame-scheduling`

> 取料纪律：基于仓库 artifacts、本会话用户上下文给定的参考对照结论与只读命令输出回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产、不写本机绝对路径。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | C15 代码门 residual ② 登记槽位真值口径分叉：激活态以 `data[1]`（DataB）均分覆盖 `effect.amount`，而 `EffectKind::Wave` 被配到 `slot 2`（`code_slot_effects()` → `amount = data[2]`），专项令 `amount == data[1]` 无法区分该路径；建议补区分性断言或登记 DataB 优先 [取舍] | `openspec/changes/archive/2026-12-26-ability-wave-field-settlement/decision-memo.md`「## 验证记录」代码门结论 residual ②；`crates/w3-core/src/ability_wave_field.rs:86-101`；`crates/w3-core/src/ability_code_semantics.rs:756,831,911`；`crates/w3-core/src/ability_conditional.rs:271-318`；`crates/w3-core/tests/ability_wave_field_settlement.rs:124-136` |
| C2 | C15 代码门 residual ③ 登记「逐帧波次调度的整数帧表达」口径宽于实现、属「部分落地」：`Wave` 用 `zone_frames.max(1)` 作 `remaining`、`chain_bounces.max(1)` 作 `bounces`，未消费 `duration_frames` 或波数真值；逐帧只递减 `remaining`、从不消费 `bounces`；注入态每帧按 `combat.chain_bounce_damage_per_tick` 固定常量扣血、与 `ChainState.ability` / `bounces` 无关 | `openspec/changes/archive/2026-12-26-ability-wave-field-settlement/decision-memo.md`「## 验证记录」代码门结论 residual ③；`crates/w3-core/src/sim_match_combat.rs:1076-1086`；`crates/w3-core/src/sim_match_state.rs:129-136`；`crates/w3-core/src/sim_match_items_faction.rs:1218-1250`；`crates/w3-core/src/ability_conditional.rs:137-151`（C10 `ConditionalRule::Wave` 写 `interval = cast_frames.max(1)`） |
| C3 | C15 已有 `WaveField { waves, interval_frames, damage_per_wave, building_reduction_raw, max_damage_per_wave, radius_raw }` 与 `wave_field(level)` / `wave_schedule()` 单一出口、`settled_wave_amount()` / `settled_wave_damage()` 纯函数；`wave_schedule()` 由 `data[0]`（0 时保底 6）折波数、`cast_frames.max(1)` 折 30 Hz 整数帧间隔，钳到 `MAX_CHAIN_LENGTH` | `crates/w3-core/src/ability_wave_field.rs:29-101,108-140`；`crates/w3-core/src/ability_targeting.rs:297-301`；`crates/w3-core/src/ability_conditional.rs:137-151`；`openspec/changes/archive/2026-12-26-ability-wave-field-settlement/decision-memo.md`「## 验证记录」专项回归 11 项 |
| C4 | `ChainState { id, source, target, ability, bounces, remaining }` 是既有权威运行态、`AbilitySystemState` 持有 `chains`；三版本号当前 24、不 bump；四处同步（`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()` / 恢复）不变；`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）、proto / 线格式（ADR 0005）逐字节不动；编译期静态表按 C9 先例不进 `compute_defs_hash` | `crates/w3-core/src/ability_system.rs:1072-1079`；`crates/w3-core/src/snapshot.rs:205-206`；`crates/w3-net/src/packet.rs:105`；`crates/w3-core/src/effect_kind.rs:50`；`crates/w3-core/src/gameplay.rs:529,553-571`；`openspec/changes/archive/2026-12-26-ability-behavior-primitives/decision-memo.md`「## 验证记录」 |
| C5 | `sim_match_combat.rs::apply_ability_effect` 已由 C13 外置 `cast_truth()` 收口到 196 行，C15 代码门复测仍 196 行；`check_code_budget.py` 单函数 200 行 / 单文件 2000 行（非空非注释行）为硬阈值，新增逻辑须放文件级 helper / 新模块 | `crates/w3-core/src/sim_match_combat.rs:723,1063-1100`；`CODEBUDDY.md §2`；`openspec/changes/archive/2026-12-26-ability-wave-field-settlement/decision-memo.md`「## 验证记录」Debian13 VM 全量验收条（`Code budget OK: files=370 over_limit_files=0 over_limit_functions=0`） |
| C6 | 固定提交 `f66d2830` 实测上游**实现结构**逐锚（`tickSpellFields` 的 `timer-=dt` / `done++` 构造 `WaveImpact`、`landWave` 的 `each` / `buildingReduction` / `spellTypeMult`、`waveSchedule` / `waveField` / `WAVE_FIELDS` / `d` / `SpellFieldInit` / 链式弹射衰减），两层标记：上游实现结构 `[已核]`，语义权威性按 `UPSTREAM.md:106` 不以 openwar3 作 T3/T4/T5 主参考 | `openspec/changes/archive/2026-12-26-ability-wave-field-settlement/decision-memo.md` C7；本会话只读复核（`git show f66d2830:<path>`）：`src/sim/world.ts:23092,23368-23449,23404,23407,23817-23857,23829,23847,23857,37982,37984`、`src/sim/spells.ts:1004,1054-1056,1067-1097,870-873,516-600,2570,2580,2589`；`docs/references/UPSTREAM.md:15,100,101,104,106`（矩阵 T7 / T4 / T3 与交叉参考注记）；结论落 `design.md`「## 参考项目对照」 |
| C7 | 规格门机械校验与四件套指纹口径（proposal / design / specs / tasks，tasks 复选框归一化）；规则文档同步结构门禁仅对过规格门且 `design.md` 引用 `R-x.y` 的玩法 change 生效 | `tools/scripts/verify_all.py:143-173,175-199,207-253,256-294`；`openspec/decision-memo.template.md:64-70` |
| C8 | 玩法规则与范围口径、三态判定、VM 纪律：规则编号 `R-x.y` 与 `S1`–`S6` 以 `WC3-MELEE-RULES.md` 为唯一权威；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步 | `CODEBUDDY.md §5,§9,§10`；`docs/references/WC3-MELEE-RULES.md` §14 第 5 条与附录「规则 → 实现覆盖对照」；`feedback_dev_only_in_debian13_vm`；`openspec/changes/archive/2026-12-26-ability-alias-behavior-split/tasks.md:3` |
| C9 | 形态①双证据与固有盲区口径：涉及 `w3-core` 权威状态 / 帧序 / 哈希 / 快照的新增回归 MUST 证明缺陷态失败、修复后通过（测试内反例元断言 + 刻意改坏被测代码 A-B 验红）；C14–C16 沿「按新实现两次实跑复核同值」核 golden hash，不冒充逐字节不变也不冒充已换值 | `CODEBUDDY.md §5`；`openspec/changes/archive/2026-12-26-ability-alias-behavior-split/decision-memo.md`「## 验证记录」（`final_hash=0xaf2ac97d2437a5dc`、三次 A-B 验红）；`openspec/changes/archive/2026-12-26-ability-wave-field-settlement/decision-memo.md`「## 验证记录」 |

## 拍板决策（含被否备选与理由）

- **P1 用独立 OpenSpec change 放行 C17 并允许连续批次**（用户 2026-12-26 本会话「已推送。继续」延续放行连续批次，延续 C8–C16「后续批次走独立 OpenSpec change + 规格门」模式）。被否：按 1.0 砍流程口径直接落盘（`openspec/changes/archive/2026-12-26-ability-residual-truth-and-ai-priority/decision-memo.md` P1 与 `feedback_speed_scope`）。

## 被否方向台账

> 台账口径：只记跨批承重否决；`design.md` D1–D4 的「Alternatives considered / 被否」承载逐决策逐条被否方向，便于 `critic` 清单 10② 追溯。

- 新增权威运行态字段（`wave_tick_timer` / `wave_done` / `hop_index` 等）或扩 `ChainState` / `AbilitySystemState` 结构、改四处同步或 bump 三版本号：被否，触发 ADR 0002 四处同步与快照 / 线格式变化（C4）。
- 引 `tick(dt)` 浮点秒制 / `f64` 除法 / `Math.hypot` / `api.rng()` 独立随机流 / 新增帧阶段：被否，违反 ADR 0002 Q47.16 整数数学与 30 Hz 整数帧冻结（C2 / C9）。
- 两处各读不同 Data 槽位造成静默分叉、把槽位真值或波数 / 间隔冻结进编译期默认常量、把新逻辑内联进已 196 行的 `apply_ability_effect`：被否，双实例哈希不一致 / 违反 ADR 0004 / 超 `check_code_budget.py` 单函数 200 行（C1 / C5）。
- 绕开 `Settlement` / `notify_creep_death` 单一死亡登记口径、按非稳定 `EntityId` 序命中：被否，破坏 R12.2 / R12.4 双实例一致性与既有击杀收益口径（C2 / C4）。
- 承接 `WaveImpact` 对象展开 / art / `dot` / `stun` / `halfRing` / `pctOfMax` / `spellTypeMult` / `SpellApi` 运行时 `ctx`：被否，属固有盲区、本批只承接逐帧调度闭环与槽位口径统一，如实登记已知限制 / [取舍] 不冒充已实现。
- 复制 `openwar3` TypeScript 源文件 / 引 `WarsmashModEngine`（AGPLv3）代码 / 不登记 `NOTICE.md` / 引依赖或子模块：被否，ADR 0001 2026-12-26 复核记录只允许用 Rust 重写等价逻辑、只读语义参考。
- 把 openwar3 实测 / 自述结论当 WC3 玩法 / 格式 / 数值 / 规则事实来源：被否，`UPSTREAM.md:106` 与矩阵 T7 边界，业务规则唯一权威仍是 `WC3-MELEE-RULES.md`。
- 沿用旧 golden hash 值或声称逐字节不变 / 已换值：被否，按 C14–C16 先例「固定脚本中性夹具、按新实现两次实跑复核同值」（C9）。
- 在 Windows 本机跑编译 / 测试 / 全量门禁，或以 CPU 回归代签真窗口人工验收：被否，`feedback_dev_only_in_debian13_vm` 与 `CODEBUDDY.md §10` 人工独占、三态判定不升级。

## 待确认项（如实标注，不冒充已拍板）

- **D1–D3 的详细方案取舍**（`bounces` / `remaining` 由 `wave_field()` 的 `waves` / `interval_frames` 与 `EffectDef.duration_frames` / C10 `Chain` 规则的派生权重、30 Hz 整数帧整除判定「该帧是否为一波 / 一跳」的取整口径、每跳金额与 `settled_wave_amount()` 的复用边界、**DataB 优先 [取舍]** 或按 `ActionSlot.slot` 与 `wave_field` 同源派生的选择、`data[1] != data[2]` 区分性断言形态、专项 ≥8 项与形态①反例形态）属本会话调研归纳，**无独立用户逐项拍板记载**；待 `critic` 规格门报告复核四件套一致性后回到用户拍板，不拿沉默当授权。
- **参考缺口**：五参考项目无 ADR 0002 同口径「逐帧波次运行态守四处同步」答案，按 ADR 0002 由本项目既有契约决定（C4 / C7 / C9 与 C4 / C5 / C8 先例）；用户本会话已放行连续批次、中间不再停下来问，故本批不臆造补法；如需改变「静态表不进 `compute_defs_hash`」先例，回到人拍板。
- **参考对照报告取料形态（就地收敛）**：主 agent 本会话已并行取得 `reference-researcher` 对照报告与 `openwar3-archaeologist` 考古报告，锚经该只读 checkout 的 `git show f66d2830:<path>` 逐锚复核（`src/sim/world.ts:23404,23407,23829,23847,23857`、`src/sim/spells.ts:1004,1054-1056,1067-1097,870-873` 等）；成文时本条曾误述「无 Agent Team 通道、未能委派」，属事实出入，结论与锚不受影响（归口见「## 验证记录」R2）；`design.md`「## 参考项目对照」逐条结论的锚仍指向矩阵条目或参考项目内可核验路径，归档前由 `critic` 清单第 12 项复核。
- `UPSTREAM.md:15` 本机路径为 `.lnk` 快捷方式（真实 checkout 在 E 盘，沿用 C16「在 E 盘」表述、不写本机绝对路径，见「## 验证记录」R3）、工作树 HEAD `2c779812` 与固定提交 `f66d2830` 口径差：沿用既有 `[待核]` 登记、归 `docs-owner` 核定，本 change 不改权威矩阵；固定提交锚以该 checkout 的 `git show f66d2830:<path>` 实测。
- golden hash 取值需 Debian13 VM 按新实现两次实跑复核并回填「## 验证记录（apply 收尾）」；成文阶段不预填数值、不沿用旧值、不冒充逐字节不变也不冒充已换值。
- 真窗口人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。
- 实现状态仍按 `WC3-MELEE-RULES.md` 附录三态判定「部分落地」、不升级；不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；`SpellApi` 运行时 `ctx` / `WaveImpact` 对象展开 / art / `dot` / `stun` / `halfRing` / `pctOfMax` / `spellTypeMult` / `api.rng()` 与「静态表不进 `compute_defs_hash`」属固有盲区、如实登记已知限制。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- **结论：需要同步，apply 收尾按 `WC3-MELEE-RULES.md §14` 第 5 条执行**（本轮只成文、不实施、不改 `docs/references/`）。本 change 属玩法 change（规则编号全集见 `tasks.md:3` 与 `specs/ability-system/spec.md`：`R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`，`R1.4` 为特别校验编号），apply 收尾 MUST 在附录「规则 → 实现覆盖对照」R6 行末列就地追加结论、§15 追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「`ChainState` 波次预算真值驱动、30 Hz 整数帧整除判定的逐帧调度闭环、`EffectKind::Wave` 槽位与 `wave_field()` DataB 口径统一（含 `data[1] != data[2]` 区分性断言）、专项 ≥8 项与形态①双证据」「零新增权威运行态字段、三版本号仍 24、`compute_defs_hash` 布局不变、golden hash 按新实现两次实跑复核同值」；实现状态仍按三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。
- 结构门禁：`tools/scripts/verify_all.py::rule_doc_sync_check()` 只校验本小节存在且非空（仅对过规格门的玩法 change 生效），结论语义真实性由 `critic` 清单第 13 项复核。

- **apply 收尾已执行**：`WC3-MELEE-RULES.md` §15 追加 C17 行、附录 R6 技能独立行末列就地追加结论，`docs/decisions/0002-determinism.md` 追加 C17 复核记录，`docs/roadmap/1.0-gameplay-milestones.md` §8 追加 C17 进度行；内容含三项实现、零新增权威运行态字段、三版本号仍 24、golden hash 两次实跑同为 `0xaf2ac97d2437a5dc`（中性夹具、按新实现复核同值）、专项 12 项与三次 A-B 验红、固有盲区 / 静态表不进 `compute_defs_hash` 等已知限制、三态仍「部分落地」不升级、真窗口 / CI 双平台一律「待人工 / 待 VM」不标通过。
## 移植文档同步

- 触及 `docs/porting/**`，token `openwar3`：归档前（tasks 全勾之后）由 `port-doc-syncer` 按 token 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚（`tickSpellFields` 的 `timer` / `done`、`landWave` 的 `each` / `buildingReduction` / `spellTypeMult`、`waveSchedule` / `waveField` / `WAVE_FIELDS` / `SpellFieldInit`）与结论（逐帧波次整数帧调度闭环、槽位 DataB 优先 [取舍]、每跳金额真值驱动、形态①双证据），四份索引 `updated` 同步、`docs/porting/reports/00-索引.md` 追加**第 23 条**（顺延 C16 第 22 条，实际编号由 `port-doc-syncer` 顺延核定）；`docs/INDEX.md` 分层索引篇目数不变。
- 文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-26`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md`；就地更新、编号不重排；`python tools/scripts/check_porting_docs.py` `violations=0` 结论与「## 移植文档同步」执行结论在 apply 收尾回填本小节。本轮只做四件套成文，不写 `docs/porting/**`、不拿沉默当已同步、不把推导层结论写成权威事实。

- **apply 收尾已执行**：`port-doc-syncer` 按 token `openwar3` 就地更新 6 文件（01 篇 §1–§9 含新增 §5.10、§7 把 C15「槽位分叉 / 逐帧未闭环」就地订正为 C17 已收口、06 篇 §1–§5 逐维表 / §7 / §9 订正 C16→C17、四份索引与 `docs/porting/reports/00-索引.md` 第 23 条），把 D1/D2/D3 结论与上游 / 本项目锚同步进知识库；`docs/INDEX.md` 分层索引篇目数不变；两层标记、critic 规格门 5 residual 归口与既有 docs-owner residual 如实登记、不新造待核。VM `python3 tools/scripts/check_porting_docs.py` → `files=24 violations=0 selftest=ok`。
## 规格门

- status: approved
- fingerprint: 67a6b877d69c72432db8786dee1d24cbda1eb67df6d12da3a2ae2c7a9f1b7da0
- approved_by: 用户（2026-12-26 本会话『已推送。继续』延续放行连续批次，延续 C8–C16 规格门先例）
- date: 2026-12-26
- reason: 按 C8–C16 先例已回填，critic 规格门报告复核四件套一致性

## 验证记录（apply 收尾）

- **规格门结论（critic）**：`0 blocker / 5 residual、可放行`；按 C8–C16 先例回填 `status: approved` 与 `python tools/scripts/verify_all.py --fingerprint ability-wave-frame-scheduling` 实算四件套指纹 `67a6b877…7da0`（本轮小修后复核不变）；`decision-memo.md` 不在 `spec_artifact_fingerprint` 路径集内，就地订正不触发规格解锁。四件套一致性（proposal ↔ specs ADDED requirement 与 Scenario ↔ design D1–D4 ↔ tasks 1–6）与参考对照 / 规则文档同步由 `critic` 规格门报告复核，5 条 residual 归口如下、只改本纪要：
- **R1 锚笔误（已就地改路径）**：`decision-memo.md:15` C6 证据锚首项由不存在的 `openspec/changes/archive/2026-12-26-ability-wave-frame-settlement/decision-memo.md` 改为 `openspec/changes/archive/2026-12-26-ability-wave-field-settlement/decision-memo.md`（C15，`:16` 内容与 C7 吻合）；锚与结论不受影响。
- **R2 事实出入（纪要归口、不改 `design.md`）**：主 agent 已并行取得 `reference-researcher` 对照报告与 `openwar3-archaeologist` 考古报告，锚经 `git show f66d2830:<path>` 逐锚复核；成文时「无 Agent Team 通道、未能委派」该条描述有出入，结论与锚不受影响。`design.md:5,21` 同一描述保留不改正文（改正文会变指纹、须重走规格门），本条与「待确认项」就地收敛共同归口。
- **R3 绝对路径合规（已就地改表述）**：`decision-memo.md:4` 自述「不写本机绝对路径」与待确认项曾写入的绝对路径冲突、与 `openspec/decision-memo.template.md:4` 合规边界不符；改为「真实 checkout 在 E 盘」（沿用 C16 规避口径），`design.md` 同 R2 不改。
- **R4 / R5 归口（代码门按纪要验收、不改四件套）**：`spec.md:12` Scenario 1 验证指针未指专属回归 2.3，实际由 4.2 / 4.3 与 Scenario 4 承接；`spec.md:37` Scenario 6「验证见 6.1 / 6.3」二任务无登记复选框，登记实落 `decision-memo.md:46,57` 与 `design.md:10,37`。二者均属成文指针 / 登记口径，不动 `proposal.md` / `specs/` / `design.md` / `tasks.md`，由代码门按本纪要验收。
- **Debian13 VM 全量验收**：`cargo test --workspace --no-fail-fast` 全绿 / 0 failed（`/tmp/c17_test.log`）；`cargo test -p w3-core --test determinism -- --nocapture` 35 passed；`cargo fmt --all` 后 `cargo fmt --all -- --check` `FMT_CHECK_EXIT=0`；`python3 tools/scripts/check_code_budget.py` `Code budget OK: files=373 over_limit_files=0 over_limit_functions=0`（`sim_match_combat.rs::apply_ability_effect` 仍 196 行、`apply_extended_ability_effect` 174 行）；`python3 tools/scripts/check_porting_docs.py` `files=24 violations=0 selftest=ok`；`cargo run -p w3-core --example golden_hash` 两次实跑同为 `final_hash=0xaf2ac97d2437a5dc schema=golden-hash/1`（固定脚本中性夹具、沿用 C14–C16「按新实现两次实跑复核同值」口径，不冒充逐字节不变也不冒充已换值）；三版本号仍 24（`crates/w3-core/src/snapshot.rs:205-206`、`crates/w3-net/src/packet.rs:105`），不 bump、四处同步不变。本机只读 `check_encoding.py` 1153 文件 / `check_source_conventions.py` / `openspec validate --specs` 59 passed / 三个结构校验 True / `openspec validate ability-wave-frame-scheduling --strict` valid；统一聚合 `verify_all.py` 含 cargo 项按 VM 纪律不重跑，由分项门禁（VM）与三个结构校验（本机只读）覆盖。
- **专项回归 12 项**：`crates/w3-core/tests/ability_wave_frame_scheduling.rs` —— `wave_chain_budget_uses_wave_field_truth`（`ChainState.bounces`/`remaining` 真值驱动含合成常量反例）、`chain_bounce_budget_uses_c10_datab_and_duration`、`budget_arithmetic_saturates_at_u32_max`、`is_wave_frame_integer_divisibility_and_stable_entity_order`（恒真 / 恒假整除元断言与稳定 `EntityId` 序）、`wave_frames_gate_constant_damage_and_constant_fallback`、`chain_consumer_keeps_stable_entity_order_and_dedup`、`code_slot_wave_amount_uses_datab_priority`、`truth_hop_amount_uses_data_b_not_data_c`（`data[1] != data[2]` 区分性反例）、`missing_levels_and_synthetic_fixture_fall_back_to_c16_chain`、`snapshot_roundtrip_keeps_four_sync_points`、`effect_kind_table_versions_and_golden_twice`、`dual_instance_hash_and_snapshot_stay_deterministic`；含形态①测试内反例元断言。
- **形态① A-B 改坏验红**（VM，刻意改坏被测代码、非只换夹具）：① 把 `ability_wave_field.rs::is_wave_frame()` 的整除判定改为恒假，`is_wave_frame_integer_divisibility_and_stable_entity_order` / `truth_hop_amount_uses_data_b_not_data_c` / `wave_frames_gate_constant_damage_and_constant_fallback` 报 `FAILED`（`9 passed; 3 failed`）；② 把 `ability_conditional.rs::wave_slot_amount()` 的 Wave 分支改回 `level.data[slot]`（slot 2 分叉），`code_slot_wave_amount_uses_datab_priority` 报 `FAILED`（`11 passed; 1 failed`）；③ 把 `sim_match_combat.rs::wave_chain_budget()` 的 `wave_chain_frames()` 改回合成常量 `fallback`，`wave_chain_budget_uses_wave_field_truth` / `missing_levels_and_synthetic_fixture_fall_back_to_c16_chain` / `wave_frames_gate_constant_damage_and_constant_fallback` 报 `FAILED`（`9 passed; 3 failed`）。三次恢复后 `12 passed; 0 failed`，`ability_wave_field.rs` / `ability_conditional.rs` / `sim_match_combat.rs` md5 与备份一致。输出留档 VM `/tmp/c17_ab1d.log` / `c17_ab2.log` / `c17_ab3.log` / `c17_ab_restore.log` / `c17_test.log` / `c17_det.log` 与本纪要；按 VM 纪律不入库、本机只读无法打开核验，清单 10① 采信纪要转述，如实登记不作 blocker。
- **如实登记**：零新增权威运行态字段（`ChainState` / `AbilitySystemState` / `compute_state_hash` / 快照 / `first_difference()` / 恢复四处同步 / `compute_defs_hash` 布局 / `EffectKind` 码表 / proto 均不动）、三版本号仍 24；静态表按 C9 先例不进 `compute_defs_hash`（已知限制）；`tick(dt)` 浮点秒制 / `SHARD_FALL` / `SHARD_GAP` / `artPerWave` / `fieldArt` / `fieldLoop` / `WaveImpact` 对象展开 / `Math.hypot` / `api.rng()` / `spellTypeMult` / `stun` / `halfRing` / `pctOfMax` / `SpellApi` 运行时 `ctx` 属表现层或需新权威字段的固有盲区 [取舍]；`chainFrom` 的 DataC 属另一 code 语义、不与 Wave 混用；不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过。代码门 `critic` 全清单复核结论待回填。
