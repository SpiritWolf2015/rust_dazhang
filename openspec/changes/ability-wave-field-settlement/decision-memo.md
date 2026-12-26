# 决策纪要 — `ability-wave-field-settlement`

> 取料纪律：基于仓库 artifacts 与本会话只读调研回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | C13 代码门 residual 与 01 篇 §8 / 06 篇 §7 登记剩余固有盲区：`waveField` 的 DataB–F 槽位、`tickSpellFields` / `landWave` 波次结算、`SpellApi` 状态依赖；本批只承接波次字段结算 | `openspec/changes/archive/2026-12-26-ability-area-wave-targeting/decision-memo.md`「## 验证记录」代码门结论条；`docs/porting/openwar3/details/01-技能语义注册表与分派.md:30,59,60,78,138`；`docs/porting/comparison/06-技能系统本项目与openwar3对照.md:95,100,133` |
| C2 | `wave_schedule()` 现状只把 `d(lvl,0,6)` 折 `data[0]`、`castTime` 折 `cast_frames.max(1)`；`area_radius_raw()` / `declared_area_raw()` / `zone_radius_raw()` 只合成区域半径；`ConditionalRule::Wave` 金额为 `level.data[1]`；DataD / DataF 零消费 | `crates/w3-core/src/ability_targeting.rs:294-300,306-340,480-487`；`crates/w3-core/src/ability_conditional.rs:137-151` |
| C3 | `BehaviorKind::Zone` / `AreaDamage` / `Wave` 结算只用 `effect.amount.max(0)`（C11/C12 口径），不按 `ZoneState.beneficiaries` 数均分、不对建筑目标施加减伤；`ZoneState` / `ChainState` 与 `FactionUnitRole.is_building` 均为既有权威态 / 分类 | `crates/w3-core/src/sim_match_combat.rs:805-840,957-995,996-1026`；`crates/w3-core/src/gameplay.rs:319-323,353-368`；`crates/w3-core/src/faction_neutral.rs:224-237` |
| C4 | `sim_match_combat.rs::apply_ability_effect` 已由 C13 外置 `cast_truth()` 收口到 196 行；`check_code_budget.py` 单函数 200 行 / 单文件 2000 行（非空非注释行）为硬阈值 | `openspec/changes/archive/2026-12-26-ability-area-wave-targeting/decision-memo.md`「## 验证记录」Debian13 VM 全量验收条（`measured=209 limit=200` 报红后收口到 196）；`CODEBUDDY.md §2`；`crates/w3-core/src/sim_match_combat.rs:723` |
| C5 | `compute_defs_hash` 布局含 `write_u64(level.targs_mask)` 与 `data` / `data_fixed` 定宽编码；三版本号当前 24、不 bump；四处同步契约不变；C14 因 `targs_mask` 取值变化已按 C2 先例如实重取 `defs_hash` / golden hash，本批沿用其重取后的新值 | `crates/w3-core/src/gameplay.rs:553-571`；`crates/w3-core/src/snapshot.rs:205-206`；`openspec/changes/ability-target-flags-canonical/decision-memo.md:14,32,75`；C2 先例「按新实现两次实跑重取」见 `openspec/changes/archive/2026-12-26-ability-behavior-primitives/decision-memo.md` P5 |
| C6 | `EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）、proto / 线格式（ADR 0005）逐字节不动；编译期静态表按 C9 先例不进 `compute_defs_hash` | `openspec/changes/archive/2026-12-26-ability-behavior-primitives/decision-memo.md`「## 验证记录」；`docs/references/UPSTREAM.md` 矩阵 T7；`crates/w3-core/src/gameplay.rs:529` |
| C7 | 固定提交实测上游实现结构逐锚（`SpellFieldInit` / `WAVE_FIELDS` / `waveSchedule` / `waveField` DataB–F / `d(lvl,i,def)` / `tickSpellFields` / `landWave`），两层标记：上游实现结构 `[已核]`，语义权威性按 `UPSTREAM.md:106` 不以 openwar3 作 T3/T4/T5 主参考 | 本会话 `reference-researcher`「参考对照报告」（`git show f66d2830:<path>` 逐锚）：`src/sim/spells.ts:516-600,1004,1054-1056,1067-1097,1083,1090-1096,870-873,814,819,686,691,511`、`src/sim/world.ts:23092,23114,23368-23449,23404,23407,23817-23857,23829,23857,37982,37984`；`docs/references/UPSTREAM.md:15,104,106`（矩阵 T7 / T4 / T3 与交叉参考注记）；结论落 `design.md`「## 参考项目对照」 |
| C8 | 规格门机械校验与四件套指纹口径（proposal / design / specs / tasks，tasks 复选框归一化）；规则文档同步结构门禁仅对过规格门且 `design.md` 引用 `R-x.y` 的玩法 change 生效 | `tools/scripts/verify_all.py:143-173,175-199,203-248,256-294`；`openspec/decision-memo.template.md:64-70` |
| C9 | 玩法规则与范围口径、三态判定、VM 纪律：规则编号 `R-x.y` 与 `S1`–`S6` 以 `WC3-MELEE-RULES.md` 为唯一权威；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步 | `CODEBUDDY.md §5,§9,§10`；`docs/references/WC3-MELEE-RULES.md` §14 第 5 条与附录「规则 → 实现覆盖对照」；`feedback_dev_only_in_debian13_vm`；`openspec/changes/ability-target-flags-canonical/tasks.md:3` |

## 拍板决策（含被否备选与理由）

- **P1 用独立 OpenSpec change 放行 C15 并允许连续多批次**（用户 2026-12-26 本会话「已推送。继续完整实现技能模块功能，可以分多个 change 或 git 提交，具体你看情况拆分，中间不要再停下来问我了」放行连续批次，延续 C8–C14「后续批次走独立 OpenSpec change + 规格门」模式）。被否：按 1.0 砍流程口径直接落盘（`openspec/changes/archive/2026-12-26-ability-residual-truth-and-ai-priority/decision-memo.md` P1 与 `feedback_speed_scope`）。

## 被否方向台账

> 台账口径：只记跨批承重否决；`design.md` D1–D4 的「Alternatives considered / 被否」承载逐决策逐条被否方向，便于 `critic` 清单 10② 追溯。

- 新增定义层 `WaveField` 表 / `wave_tick_timer` / `wave_done` 等权威运行态字段并改 `compute_defs_hash` 布局：被否，触发内容身份布局变化、四处同步与三版本号 bump（ADR 0002 / C5）。
- 用 `f64` 除法 / `Math.hypot` / `tick(dt)` 浮点秒制做均分与逐帧调度：被否，违反 ADR 0002 Q47.16 整数数学与 30 Hz 整数帧冻结。
- 按非稳定序取 beneficiaries、把 `building_reduction` 施加到所有目标、把逻辑内联进已 196 行的 `apply_ability_effect`：被否，双实例哈希不一致 / `R1.2` 分类失效 / 超 `check_code_budget.py` 单函数 200 行（C4）。
- 承接 `artPerWave` / `dot` / `stun` / `halfRing` / `pctOfMax` / `spellTypeMult` / `api.rng()` / `WaveImpact` 对象展开 / `SpellApi` 状态依赖：被否，属固有盲区、本批只承接波次字段结算，如实登记已知限制 / [取舍] 不冒充已实现。
- 复制 `openwar3` TypeScript 源文件 / 引 `WarsmashModEngine`（AGPLv3）代码 / 不登记 `NOTICE.md`：被否，ADR 0001 2026-12-26 复核记录只允许用 Rust 重写等价逻辑、只读语义参考、不引依赖 / 子模块。
- 把 openwar3 实测 / 自述结论当 WC3 玩法 / 格式 / 数值 / 规则事实来源：被否，`UPSTREAM.md:106` 与矩阵 T7 边界，业务规则唯一权威仍是 `WC3-MELEE-RULES.md`。
- 沿用 C13 golden hash `0xaf2ac97d2437a5dc` 或声称逐字节不变：被否，C14 已按 C2 先例如实重取，本批沿用 C14 重取后的新值、本批若致 `defs_hash` 再变化则再次如实重取。
- 在 Windows 本机跑编译 / 测试 / 全量门禁，或以 CPU 回归代签真窗口人工验收：被否，`feedback_dev_only_in_debian13_vm` 与 `CODEBUDDY.md §10` 人工独占、三态判定不升级。

## 待确认项（如实标注，不冒充已拍板）

- **D1–D3 的详细方案取舍**（编译期 `WaveField` 结构取 `data[1]` / `data_fixed[3]` / `data[5]`、`ConditionalRule::Wave` 金额核对口径、按 beneficiaries 数 Q47.16 整数均分与定点乘减伤、`duration_frames` / `remaining` 表达逐帧、专项 ≥8 项与形态①反例形态）属本会话调研归纳，**无独立用户逐项拍板记载**；待 `critic` 规格门报告复核四件套一致性后回到用户拍板，不拿沉默当授权。
- **参考缺口**：五个参考项目无 ADR 0002 同口径「波次运行态守四处同步 / 零新增权威运行态字段」答案，按 ADR 0002 由本项目既有契约决定（C5 / C6 / C8 / C13 先例）；用户本会话已放行连续批次、中间不再停下来问，故本批不臆造补法；如需改变 C6/C9「静态表不进 `compute_defs_hash`」先例，回到人拍板。
- `UPSTREAM.md:15` 本机路径为 `.lnk` 快捷方式（真实 checkout `E:/learn/projects/ts/openwar3`）、工作树 HEAD `2c779812` 与固定提交 `f66d2830` 口径差：沿用既有 `[待核]` 登记、归 `docs-owner` 核定，本 change 不改权威矩阵；固定提交锚以该 checkout 的 `git show f66d2830:<path>` 实测。
- golden hash 新取值需 Debian13 VM 两次实跑复核 C14 重取后的新值并回填「## 验证记录（apply 收尾）」；如本批实现导致 `defs_hash` 再变化则再次如实重取，成文阶段不预填数值、不沿用 C13 值、不冒充逐字节不变。
- 真窗口人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。
- 实现状态仍按 `WC3-MELEE-RULES.md` 附录三态判定「部分落地」、不升级；不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；`artPerWave` / `dot` / `stun` / `halfRing` / `pctOfMax` / `spellTypeMult` / `Math.hypot` / `api.rng()` / `WaveImpact` 对象展开与 `SpellApi` 状态依赖属固有盲区、如实登记已知限制。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- **结论：需要同步，apply 收尾按 `WC3-MELEE-RULES.md §14` 第 5 条执行**（本轮只成文、不实施、不改 `docs/references/`）。本 change 属玩法 change（规则编号全集见 `tasks.md:3` 与 `specs/ability-system/spec.md`：`R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`），apply 收尾 MUST 在附录「规则 → 实现覆盖对照」R6 行末列就地追加结论、§15 追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「`waveField` DataB–F 槽位真值消费、`landWave` 按 beneficiaries 数 Q47.16 均分与 `buildingReduction` 仅建筑结算、逐帧调度用 30 Hz 整数帧、专项回归与形态①双证据」「零新增权威运行态字段、三版本号仍 24、`compute_defs_hash` 布局不变、沿用 C14 重取后的新 golden hash」；实现状态仍按三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。
- 结构门禁：`tools/scripts/verify_all.py::rule_doc_sync_check()` 只校验本小节存在且非空（仅对过规格门的玩法 change 生效），结论语义真实性由 `critic` 清单第 13 项复核。

- **apply 收尾已执行**：`WC3-MELEE-RULES.md` §15 追加 C15 行、附录 R6 技能独立行末列就地追加结论，`docs/decisions/0002-determinism.md` 追加 C15 复核记录，`docs/roadmap/1.0-gameplay-milestones.md` §8 追加 C15 进度行；内容含三项实现、零新增权威运行态字段、三版本号仍 24、golden hash 两次实跑同为 `0xaf2ac97d2437a5dc`（中性夹具、按新实现复核同值）、专项 11 项与三次 A-B 验红、固有盲区 / 静态表不进 `compute_defs_hash` 等已知限制、三态仍「部分落地」不升级、真窗口 / CI 双平台一律「待人工 / 待 VM」不标通过。
## 移植文档同步

- 触及 `docs/porting/**`，token `openwar3`：归档前（tasks 全勾之后）由 `port-doc-syncer` 按 token 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚（`SpellFieldInit` / `waveField` DataB–F / `tickSpellFields` / `landWave`）与结论（波次字段真值消费 / 按 beneficiaries 数均分 / `buildingReduction` 仅建筑 / 形态①双证据），四份索引 `updated` 同步、`docs/porting/reports/00-索引.md` 追加**第 21 条**（顺延 C14 第 20 条）；`docs/INDEX.md` 分层索引篇目数不变。
- 文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-26`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md`；就地更新、编号不重排；`python tools/scripts/check_porting_docs.py` `violations=0` 结论与「## 移植文档同步」执行结论在 apply 收尾回填本小节。本轮只做四件套成文，不写 `docs/porting/**`、不拿沉默当已同步、不把推导层结论写成权威事实。

- **apply 收尾已执行**：`port-doc-syncer` 按 token `openwar3` 就地更新 6 文件（01 篇 §1–§9 含新增 §5.8 与 §8 迁移提示订正、06 篇 §1–§7 就地订正 C14 剩余口径、四份索引与 `docs/porting/reports/00-索引.md` 第 21 条），把 D1 `WaveField` / D2 波次字段结算 / D3 专项结论与上游 / 本项目锚同步进知识库；`docs/INDEX.md` 分层索引篇目数不变；两层标记与既有 docs-owner residual 归口如实登记、不新造待核。VM `python3 tools/scripts/check_porting_docs.py` → `files=24 violations=0 selftest=ok`。
## 规格门

- status: approved
- fingerprint: ae05125ea6ae426cca3245223b809b26e78192625a7182ddc64ae682688dac8c
- approved_by: 用户（2026-12-26 本会话『已推送。继续完整实现技能模块功能，可以分多个 change 或 git 提交，具体你看情况拆分，中间不要再停下来问我了』放行连续批次，延续 C8–C14 规格门先例）
- date: 2026-12-26
- reason: 按 C8–C14 先例已回填，critic 规格门报告复核四件套一致性

## 验证记录（apply 收尾）

- **规格门结论（critic）**：按 C8–C14 先例回填 `status: approved` 与实算四件套指纹 `ae05125e…8dac8c`；`decision-memo.md` 不在 `spec_artifact_fingerprint` 路径集内，就地订正不触发规格解锁。四件套一致性（proposal ↔ specs ADDED requirement 与 Scenario ↔ design D1–D4 ↔ tasks 1–6）与参考对照 / 规则文档同步由 `critic` 规格门报告复核，结论回填本小节。
- **规格门结论（critic）**：`0 blocker / 3 residual、可放行`；四件套指纹 `ae05125e…8dac8c` 不变（decision-memo 不在 `spec_artifact_fingerprint` 路径集内）。3 条 residual 归口：① **C5 证据锚占位文本与 C14 实测口径表面冲突** —— C14 验证记录已回填「按新实现两次实跑复核同值 `0xaf2ac97d2437a5dc`（固定脚本中性夹具）」，故本批沿用 C14 按新实现两次实跑重取之值，数值可能同 C13、口径非沿用旧基线，不冒充逐字节不变也不冒充已换值；② **建筑减伤 `>0` 门控与 `reduction=0` 口径** —— 实施期按上游 `world.ts:23847` 落地 `building_reduction_raw > 0` 门控并补专项反例 `building_reduction_gate_only_for_positive_raw_and_buildings`，缺表 / 中性夹具 `data_fixed[3]=0` 时逐字节回落 C14 链；③ **规格门任务证据未回填** —— 本条回填，不改四件套正文、不触发规格解锁。
- **Debian13 VM 全量验收**：`cargo test --workspace --no-fail-fast` `TEST_EXIT=0` / `FAILED_COUNT=0`；`cargo test -p w3-core --test determinism -- --nocapture` 35 passed；`cargo fmt --all` 后 `cargo fmt --all -- --check` `FMT_CHECK_EXIT=0`；`python3 tools/scripts/check_code_budget.py` `Code budget OK: files=370 over_limit_files=0 over_limit_functions=0`（`sim_match_combat.rs::apply_ability_effect` 仍 196 行、未推过 200）；`python3 tools/scripts/check_porting_docs.py` `files=24 violations=0 selftest=ok`；`cargo run -p w3-core --example golden_hash` 两次实跑同为 `final_hash=0xaf2ac97d2437a5dc schema=golden-hash/1`；三版本号仍 24（`crates/w3-core/src/snapshot.rs:205-206`、`crates/w3-net/src/packet.rs:105`），不 bump、四处同步不变。本机只读 `check_encoding.py` 1144 文件 / `check_source_conventions.py` / `openspec validate --specs` 59 passed / 三个结构校验 True / `openspec validate ability-wave-field-settlement --strict` valid；统一聚合 `verify_all.py` 含 cargo 项按 VM 纪律不重跑，由分项门禁（VM）与三个结构校验（本机只读）覆盖。
- **专项回归 11 项**：`crates/w3-core/tests/ability_wave_field_settlement.rs` —— `wave_field()` DataB/D/D/F 与 `area_raw` 真值消费、`maxDamage` 按 beneficiaries 数均分（含反例元断言）、`buildingReduction > 0` 门控与 `reduction=0` 不乘反例、建筑 vs 非建筑定点乘、波数 / 间隔 30 Hz 整数帧与单一出口、生产接缝 Zone→Wave 均分、区域半径、中性夹具 / 缺表逐字节回落 C14 链、双实例逐帧哈希 / 快照一致、`EffectKind` 码表 / 三版本号 / golden 两次、形态①测试内反例元断言。
- **形态① A-B 改坏验红**（VM，刻意改坏被测代码、非只换夹具）：① 把 `wave_field()` 的 `max_damage_per_wave` 改成恒 0，专项 7 项报 `FAILED`（`4 passed; 7 failed`）；② 把 `settled_wave_amount()` 的 `is_building &&` 门控去掉，`building_reduction_gate_only_for_positive_raw_and_buildings` / `production_building_reduction_only_affects_buildings` / `settled_wave_damage_falls_back_for_neutral_and_missing_table` 报 `FAILED`（`8 passed; 3 failed`）；③ 把 `damage_per_wave` 改成恒 0，专项 7 项报 `FAILED`。三次恢复后 `11 passed; 0 failed`、`ability_wave_field.rs` md5 与备份一致。输出留档 VM `/tmp/c15_ab1.log` / `c15_ab2b.log` / `c15_ab3.log` / `c15_ab_restore.log` / `c15_test.log` / `c15_det.log` 与本纪要；按 VM 纪律不入库、本机只读无法打开核验，清单 10① 采信纪要转述，如实登记不作 blocker。
- **如实登记**：编译期 `WaveField` 结构按 C9 先例不进 `compute_defs_hash`（已知限制）；`artPerWave`（DataC）/ `dot.dps`（DataE）/ `SHARD_GAP=0.05` / `SHARD_FALL=0.8` 秒制与表现字段、`stun` / `halfRing` / `pctOfMax` / `spellTypeMult`（`world.ts:23857`）、`Math.hypot`、`api.rng()`、`WaveImpact`（`:37982`）/ `LiveSpellField`（`:37984`）对象展开与 `SpellApi` 状态依赖属固有盲区 [取舍]；`critic` C14 代码门 R2 登记的 C15 `design.md:24` 误标 `UPSTREAM.md:13`（实为 `rts_kernel_cs`、`:14` 才是 WarsmashModEngine）归归档刷新订正、不改权威矩阵、不改四件套正文以免规格解锁；不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过。代码门 `critic` 全清单复核结论：**0 blocker / 5 residual、可放行**（只读复核 `c5b234c` 全 diff 与 commit 内容一致）。通过项：确定性契约（仅 `w3-core` 6 文件改动、无 `f64` / `HashMap` / 墙钟 / 独立随机源 / 新权威态，四处同步文件 diff 空、三版本号仍 24、`EffectKind` 码表 0–20 与 proto 未动、`check_code_budget.py` over_limit=0、`apply_ability_effect()` 仍 196 行）、调用链唯一性（`wave_field()` → `settled_wave_amount()` → `wave_settled_damage()` 单一链，`Wave`/`AreaDamage` 两处同源，C10 改同源后与 C11 `effect.amount.max(0)` 回落逐字节同值）、反向验证（11 项形态①反例元断言与三次 A-B 真实 `FAILED` 输出）、编码 / 资产 / 法律 / git 权限、规格与门禁结构校验、参考对照两层标记与规则文档同步真实性、状态仍「部分落地」不升级。residual：① **参考锚误标** —— `design.md:24` 把 WarsmashModEngine 标 `UPSTREAM.md:13`（实为 `rts_kernel_cs`、`:14` 才是 Warsmash），已在 §15 / `docs/porting/00-索引.md:148` / 本纪要归口「归档刷新订正、不改四件套以免规格解锁」；② **槽位真值口径分叉** —— `ability_wave_field.rs:86-101` 激活态以 `data[1]`（DataB）均分覆盖 `effect.amount`，而 `ability_code_semantics.rs:756,831` 把 `EffectKind::Wave` 配到 `slot 2`（`code_slot_effects()` → `amount = data[2]`），专项 `ability_wave_field_settlement.rs:124-136` 令 `amount == data[1]` 无法区分该路径，归后续批次补区分性断言或登记 DataB 优先 [取舍]（清单 10③/11③）；③ **逐帧调度运行时未闭环** —— `sim_match_combat.rs:1076-1086` 的 `Wave` 用 `constants.zone_frames.max(1)` 作 `remaining`、未消费 `effect.duration_frames`（C10 链写入 5 帧），逐帧仅 `ZoneState.remaining` 递减，spec「逐帧波次调度的整数帧表达」口径宽于实现，属「部分落地」、如实登记不升级三态；④ **A-B 日志不可本机复验**（清单 10①）留档 VM `/tmp/c15_ab*.log`、按 VM 纪律不入库、采信纪要转述，用户既定口径不作 blocker；⑤ **commit 混入下一批四件套** —— 本批 `c5b234c` 因 `git add -A` 一并纳入 C16 `ability-alias-behavior-split` 的 6 个四件套文件，与 `CODEBUDDY.md §4`「一个改动一个 commit」有偏差；C16 decision-memo 的 `status: approved` + 指纹 `4f4df057…` 与 tasks 仅勾 1.1/1.2、验证记录占位均如实、无冒充，登记为流程偏差、不改 commit 历史（历史重写归人工）。无建议放宽确定性或资产约束项。
