# 决策纪要 — `ability-alias-behavior-split`

> 取料纪律：基于仓库 artifacts、本会话只读调研与只读命令输出回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产、不写本机绝对路径。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 06 篇 §7 坑点登记「同 base code 多 alias 在 `build_ability_behaviors` 里 `out.insert(code, mask)` 会覆盖」，C13 / C14 均把 alias 覆盖细分留作后续独立项；本批只承接该缺口 | `docs/porting/comparison/06-技能系统本项目与openwar3对照.md:141,145`；`openspec/changes/archive/2026-12-26-ability-area-wave-targeting/design.md:16,34`；`openspec/changes/archive/2026-12-26-ability-target-flags-canonical/design.md:15` |
| C2 | `build_ability_behaviors` 现状以 `semantic: BTreeMap<String, DefId>`（alias → `definition_id("code:<code>")`）把 `AbilityBehaviorRow` 折为 `out.insert(code, row.behavior_mask)`，同 code 多 alias 后写覆盖；`AbilityBehaviorRow { alias, behavior_mask }` 由内容层列结构特征派生、不进 `content_hash` | `crates/w3-app/src/inject.rs:247-262`（insert 在 `:258`，语义码派生在 `:208-214`，`definition_id` 在 `:149`）；`crates/w3-content/src/definitions.rs:1032` |
| C3 | 本机合法导出 `Units/AbilityData.json` 只读统计：803 records、414 个不同 base code、186 个 code 有多 alias（最多 `AIab` 18 / `AIat` 13 / `AIrg` 10 / `Acha` 8）；4 条记录缺 `code` / `alias` 列；导出数据留在玩家本机、不入库（ADR 0001 / ADR 0004） | 本会话只读命令输出（`python -c` 读本机合法导出 `Units/AbilityData.json` 做 `Counter` 统计：`distinct base codes 414`、`multi-alias codes 186`、`top [('AIab',18),('AIat',13),('AIrg',10),('AIbl',8),('AIde',8)]`、`Acha 8`）；`docs/references/UPSTREAM.md:100`（矩阵 T3 格式语义主参考） |
| C4 | `resolve_effects_with_semantics()` 按 `def.semantic_code` 查 `ability_behaviors()` 并按 `ABILITY_BEHAVIOR_BITS` 稳定位序追加原语；`ability_behaviors` 是定义层内容、非空时经 `hash_defs_tail` 追加进 `compute_defs_hash`，键变化即改变内容身份 | `crates/w3-core/src/ability_conditional.rs:180-205`（查表在 `:194`）；`crates/w3-core/src/gameplay.rs:50,481-485,529,658-665,980-988`；`crates/w3-core/src/gameplay_meta_slots.rs:36-47` |
| C5 | 三版本号当前 24、不 bump；四处同步（`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()` / 恢复）不变；`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）、proto / 线格式（ADR 0005）逐字节不动；编译期静态表按 C9 先例不进 `compute_defs_hash` | `crates/w3-core/src/snapshot.rs:205-206`；`crates/w3-core/src/effect_kind.rs:50`；`crates/w3-core/src/gameplay.rs:529`；`openspec/changes/archive/2026-12-26-ability-behavior-primitives/decision-memo.md`「## 验证记录」；`docs/references/UPSTREAM.md` 矩阵 T7 |
| C6 | C13 已有 `SHARED_HANDLER_*` 常量与按 `code_id` 稳定序的 `AREA_WAVE_RULES` / `rule_active` / `rule_truth_shape`，可作「共享 handler 组」形状承接的复用点；静态表按 C9 先例不进 `compute_defs_hash` | `crates/w3-core/src/ability_targeting.rs:344-350,373-441`；`crates/w3-core/src/lib.rs:67-68`；`docs/porting/comparison/06-技能系统本项目与openwar3对照.md:104` |
| C7 | 固定提交 `f66d2830` 实测上游**实现结构**逐锚（`SPELL_HANDLERS` 按 base `code` 查表分派、按 row id（alias）决定 aim、w3a 按 alias REPLACE、共享绑定），两层标记：上游实现结构 `[已核]`，语义权威性按 `UPSTREAM.md:106` 不以 openwar3 作 T3/T4/T5 主参考 | 本会话 `reference-researcher`「参考对照报告」（`git show f66d2830:<path>` 逐锚）：`src/sim/spells.ts:1-9,1696,1645-1653,1689,1733-1748`、`src/data/abilities.ts:1389,1630,1667,1685`、`src/data/objectData.ts:884,990`；`docs/references/UPSTREAM.md:15,104,106`（矩阵 T7 / T4 / T3 与交叉参考注记）；复用 `docs/porting/openwar3/details/01-技能语义注册表与分派.md:30,59,60,78,138` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md:95,100,104`；结论落 `design.md`「## 参考项目对照」 |
| C8 | 规格门机械校验与四件套指纹口径（proposal / design / specs / tasks，tasks 复选框归一化）；规则文档同步结构门禁仅对过规格门且 `design.md` 引用 `R-x.y` 的玩法 change 生效 | `tools/scripts/verify_all.py:143-173,175-199,203-248,256-294`；`openspec/decision-memo.template.md:64-70` |
| C9 | 玩法规则与范围口径、三态判定、VM 纪律：规则编号 `R-x.y` 与 `S1`–`S6` 以 `WC3-MELEE-RULES.md` 为唯一权威；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步 | `CODEBUDDY.md §5,§9,§10`；`docs/references/WC3-MELEE-RULES.md` §14 第 5 条与附录「规则 → 实现覆盖对照」；`feedback_dev_only_in_debian13_vm`；`openspec/changes/ability-wave-field-settlement/tasks.md:3` |

## 拍板决策（含被否备选与理由）

- **P1 用独立 OpenSpec change 放行 C16 并允许连续多批次**（用户 2026-12-26 本会话「已推送。继续完整实现技能模块功能，可以分多个 change 或 git 提交，具体你看情况拆分，中间不要再停下来问我了」放行连续批次，延续 C8–C15「后续批次走独立 OpenSpec change + 规格门」模式）。被否：按 1.0 砍流程口径直接落盘（`openspec/changes/archive/2026-12-26-ability-residual-truth-and-ai-priority/decision-memo.md` P1 与 `feedback_speed_scope`）。

## 被否方向台账

> 台账口径：只记跨批承重否决；`design.md` D1–D4 的「Alternatives considered / 被否」承载逐决策逐条被否方向，便于 `critic` 清单 10② 追溯。

- 新增权威运行态字段 / 定义层 alias 表并改 `compute_defs_hash` 布局或 bump 三版本号：被否，触发四处同步与三版本号 bump（ADR 0002 / C5）。
- 保留 `out.insert(code, mask)` 只改迭代序、或改「最后一个非空胜出」：被否，同 code 多 alias 覆盖未消除（C1 / C2 / C3）。
- 引入 alias 明文词表真值 / 把数值真值冻结进编译期默认常量 / 复制 `openwar3` TypeScript 源文件：被否，违反 ADR 0004 与 ADR 0001 2026-12-26 复核记录（C3 / C7）。
- 做 `war3map.w3a` 覆盖 / 升级 JASS VM / 新增 `EffectKind` 或 proto 变体：被否，超出本批形状承接范围、破坏 ADR 0005 canonical 线格式（C5）。
- 引第二套查表口径（消费点各自 alias / code 判定）：被否，SRP / CARP 与 ADR 0002 双实例一致性要求单一 helper（C4）。
- 沿用旧 `defs_hash` / golden hash 值或冒充逐字节不变：被否，键由 code 改 alias 后 `defs_hash` 按新实现如实重取 / 复核（ADR 0004 / C4）。
- 把 openwar3 实测 / 自述结论当 WC3 玩法 / 格式 / 数值 / 规则事实来源：被否，`UPSTREAM.md:106` 与矩阵 T7 边界，业务规则唯一权威仍是 `WC3-MELEE-RULES.md`。
- 在 Windows 本机跑编译 / 测试 / 全量门禁，或以 CPU 回归代签真窗口人工验收：被否，`feedback_dev_only_in_debian13_vm` 与 `CODEBUDDY.md §10` 人工独占、三态判定不升级。

## 待确认项（如实标注，不冒充已拍板）

- **D1–D3 的详细方案取舍**（alias 派生键 + FNV 碰撞显式拒绝、code 键回落取「稳定序首个非空掩码」、单一查表 helper 落点、共享 handler 组静态表按 `code_id` 稳定序与「只在既有定义层真值可表达时激活」、w3-app ≥6 / w3-core ≥4 专项用例形态）属本会话调研归纳，**无独立用户逐项拍板记载**；待 `critic` 规格门报告复核四件套一致性后回到用户拍板，不拿沉默当授权。
- **参考缺口**：五参考项目无 ADR 0002 同口径「定义层 alias 行为表守内容身份 / 四处同步」答案，按 ADR 0002 由本项目既有契约决定（C4 / C5 / C6 / C8 先例）；用户本会话已放行连续批次、中间不再停下来问，故本批不臆造补法；如需改变「静态表不进 `compute_defs_hash`」先例，回到人拍板。
- `UPSTREAM.md:15` 本机路径为 `.lnk` 快捷方式（真实 checkout 在 E 盘）、工作树 HEAD `2c779812` 与固定提交 `f66d2830` 口径差：沿用既有 `[待核]` 登记、归 `docs-owner` 核定，本 change 不改权威矩阵；固定提交锚以该 checkout 的 `git show f66d2830:<path>` 实测。
- `defs_hash` / golden hash 新取值需 Debian13 VM 按新实现两次实跑重取并回填「## 验证记录（apply 收尾）」；成文阶段不预填数值、不沿用旧值、不冒充逐字节不变。
- 真窗口人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。
- 实现状态仍按 `WC3-MELEE-RULES.md` 附录三态判定「部分落地」、不升级；不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；`SpellApi` 运行时 `ctx` / `WaveImpact` 对象展开 / art / `api.rng()` 与「静态表不进 `compute_defs_hash`」属固有盲区、如实登记已知限制。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- **结论：需要同步，apply 收尾按 `WC3-MELEE-RULES.md §14` 第 5 条执行**（本轮只成文、不实施、不改 `docs/references/`）。本 change 属玩法 change（规则编号全集见 `tasks.md:3` 与 `specs/ability-system/spec.md`：`R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`），apply 收尾 MUST 在附录「规则 → 实现覆盖对照」R6 行末列就地追加结论、§15 追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「行为组合按 alias 派生键注入 + code 键回落、单一查表 helper、共享 handler 组静态表形状承接、专项回归与形态①双证据」「零新增权威运行态字段、三版本号仍 24、`compute_defs_hash` 布局按既有 `ability_behaviors` 段、`defs_hash` 随键变化如实重取」；实现状态仍按三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。
- 结构门禁：`tools/scripts/verify_all.py::rule_doc_sync_check()` 只校验本小节存在且非空（仅对过规格门的玩法 change 生效），结论语义真实性由 `critic` 清单第 13 项复核。

- **apply 收尾已执行**：`WC3-MELEE-RULES.md` §15 追加 C16 行、附录 R6 技能独立行末列就地追加结论，`docs/decisions/0002-determinism.md` 追加 C16 复核记录，`docs/roadmap/1.0-gameplay-milestones.md` §8 追加 C16 进度行；内容含三项实现、零新增权威运行态字段、三版本号仍 24、golden hash 两次实跑同为 `0xaf2ac97d2437a5dc`（中性夹具、按新实现复核同值）、专项 13 项与三次 A-B 验红、固有盲区 / 静态表不进 `compute_defs_hash` 等已知限制、三态仍「部分落地」不升级、真窗口 / CI 双平台一律「待人工 / 待 VM」不标通过。
## 移植文档同步

- 触及 `docs/porting/**`，token `openwar3`：归档前（tasks 全勾之后）由 `port-doc-syncer` 按 token 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚（`SPELL_HANDLERS` / `ALIAS_TARGETS` / `LATER_CODE_TWINS` / `AbilityRegistry` / w3a 按 alias REPLACE）与结论（06 篇 §7「同 base code 多 alias 覆盖」坑点消解、alias 键优先 / code 键回落、共享 handler 组形状、形态①双证据），四份索引 `updated` 同步、`docs/porting/reports/00-索引.md` 顺延 C14 第 20 条 / C15 第 21 条追加下一条（实际编号由 `port-doc-syncer` 顺延核定）；`docs/INDEX.md` 分层索引篇目数不变。
- 文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-26`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md`；就地更新、编号不重排；`python tools/scripts/check_porting_docs.py` `violations=0` 结论与「## 移植文档同步」执行结论在 apply 收尾回填本小节。本轮只做四件套成文，不写 `docs/porting/**`、不拿沉默当已同步、不把推导层结论写成权威事实。

- **apply 收尾已执行**：`port-doc-syncer` 按 token `openwar3` 就地更新 6 文件（01 篇 §1–§9 含新增 §5.9 与 §7「alias 覆盖细分需后续」就地订正为已收口、06 篇 §1–§7 订正 C15→C16、四份索引与 `docs/porting/reports/00-索引.md` 第 22 条），把 D1 alias 派生键 / D2 `SHARED_HANDLER_SHAPES` / D3 专项结论与上游 / 本项目锚同步进知识库；`docs/INDEX.md` 分层索引篇目数不变；两层标记与 critic 三条 residual 归口如实登记、不新造待核。VM `python3 tools/scripts/check_porting_docs.py` → `files=24 violations=0 selftest=ok`。
- **代码门 residual ① 锚漂移归口**：`decision-memo.md` C1 / `design.md`「## 参考项目对照」复用 06 篇 `:141,145`（design 另 `:100`）作 §7 坑点锚，属**成文时锚**；C16 `port-doc-syncer` 就地更新后坑点登记现位于**`docs/porting/comparison/06-技能系统本项目与openwar3对照.md:169`**，就地更新后见 `:169`。按 C11–C15 归档先例**不改四件套正文、不追溯改写归档快照**，四件套指纹保持 `4f4df057…938f437f`；权威矩阵 / `docs/porting/**` 本轮不因该归口再改，锚刷新由 `docs-owner` 后续核定。
## 规格门

- status: approved
- fingerprint: 4f4df057d17b19bf8b933930ca2fb4095cac5d4419817977e385ffa1938f437f
- approved_by: 用户（2026-12-26 本会话『已推送。继续完整实现技能模块功能，可以分多个 change 或 git 提交，具体你看情况拆分，中间不要再停下来问我了』放行连续批次，延续 C8–C15 规格门先例）
- date: 2026-12-26
- reason: 按 C8–C15 先例已回填，critic 规格门报告复核四件套一致性

## 验证记录（apply 收尾）

- **规格门结论（critic）**：按 C8–C15 先例回填 `status: approved` 与 `python tools/scripts/verify_all.py --fingerprint ability-alias-behavior-split` 实算四件套指纹 `4f4df057…938f437f`；`decision-memo.md` 不在 `spec_artifact_fingerprint` 路径集内，就地订正不触发规格解锁。四件套一致性（proposal ↔ specs ADDED requirement 与 Scenario ↔ design D1–D4 ↔ tasks 1–6）与参考对照 / 规则文档同步由 `critic` 规格门报告复核，结论回填本小节。
- **规格门结论（critic）**：`0 blocker / 3 residual、可放行`；四件套指纹 `4f4df057…938f437f` 不变（decision-memo 不在 `spec_artifact_fingerprint` 路径集内）。3 条 residual 归口：① **规格门措辞与放行口径冲突** —— `decision-memo.md:39,69` / `design.md:28,44` 仍写「复核后回到用户拍板」，而用户本会话明确「不要再停下来问我」放行连续批次、`status: approved` 已回填，登记为「已由本会话明确授权一次性放行」、保留「不拿沉默当授权」，不改四件套正文以免规格解锁；② **C8 锚行号不精确** —— `decision-memo.md:17` 记 `verify_all.py:203-248`，实际 `spec_gate_check()` 在 207-253（`gate_field` 198-204），归口登记、不改权威文件；③ **规则编号「全集」漏 `R1.4`** —— `decision-memo.md:54` / `proposal.md:5` / `tasks.md:3` 枚举 6 个 `R-x.y`，而 `spec.md:22` / `design.md:15` 已落 R1.4 特别校验，归口登记为「特别校验编号」、不改四件套正文。
- **Debian13 VM 全量验收**：`cargo test --workspace --no-fail-fast` `TEST_EXIT=0` / `FAILED_COUNT=0`；`cargo test -p w3-core --test determinism -- --nocapture` 35 passed；`cargo fmt --all` 后 `cargo fmt --all -- --check` `FMT_CHECK_EXIT=0`；`python3 tools/scripts/check_code_budget.py` `Code budget OK: files=372 over_limit_files=0 over_limit_functions=0`；`python3 tools/scripts/check_porting_docs.py` `files=24 violations=0 selftest=ok`；`cargo run -p w3-core --example golden_hash` 两次实跑同为 `final_hash=0xaf2ac97d2437a5dc schema=golden-hash/1`（固定脚本中性夹具、沿用 C14/C15「按新实现两次实跑复核同值」口径，不冒充逐字节不变也不冒充已换值）；三版本号仍 24（`crates/w3-core/src/snapshot.rs:205-206`、`crates/w3-net/src/packet.rs:105`），不 bump、四处同步不变。本机只读 `check_encoding.py` 1146 文件 / `check_source_conventions.py` / `openspec validate --specs` 59 passed / 三个结构校验 True / `openspec validate ability-alias-behavior-split --strict` valid；统一聚合 `verify_all.py` 含 cargo 项按 VM 纪律不重跑，由分项门禁（VM）与三个结构校验（本机只读）覆盖。
- **专项回归 13 项**：`crates/w3-app/tests/ability_alias_behavior_split.rs` 7 项（同 code 多 alias 各自掩码不互相覆盖、`defs_hash` 随键空间变化且布局不变、alias 键优先 / code 回落首个非空、稳定序跳过空掩码与 keep-first、FNV 派生碰撞显式拒绝、中性 / 缺表回落）与 `crates/w3-core/tests/ability_alias_behavior_split.rs` 6 项（`behavior_mask` alias 优先 / code 回落、效果链单一 helper 与稳定位序、`EffectKind` 码表 / 三版本号 / golden 两次、共享 handler 形状稳定序与真值门控、中性回落、双实例逐帧哈希 / 快照一致），含形态①测试内反例元断言。
- **形态① A-B 改坏验红**（VM，刻意改坏被测代码、非只换夹具）：① 把 `build_ability_behaviors` 的 alias 派生键改回 code 键，`w3-app` 专项 6 项报 `FAILED`（`1 passed; 6 failed`）；② 把 `behavior_mask()` 的 alias 键查表改成恒查 code 键，`w3-core` 专项 2 项报 `FAILED`（`4 passed; 2 failed`）；③ 把 `shared_handler_shape()` 查表改成恒空，`shared_handler_shapes_are_ordered_grouped_and_truth_gated` 报 `FAILED`（`5 passed; 1 failed`）。三次恢复后 `6 passed; 0 failed`、`inject.rs` / `ability_conditional.rs` / `ability_targeting.rs` md5 与备份一致。输出留档 VM `/tmp/c16_ab1b.log` / `c16_ab2.log` / `c16_ab3b.log` / `c16_ab_final.log` / `c16_test.log` / `c16_det.log` 与本纪要；按 VM 纪律不入库、本机只读无法打开核验，清单 10① 采信纪要转述，如实登记不作 blocker。
- **如实登记**：编译期共享 handler 组静态表按 C9 先例不进 `compute_defs_hash`（已知限制）；`SpellApi` 运行时 `ctx` / `WaveImpact` 对象展开 / art / `api.rng()` 属固有盲区 [取舍]；不引入 alias 明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / `EffectKind` 或 proto 变体；不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过。代码门 `critic` 全清单复核结论：**0 blocker / 3 residual、可放行**（只读复核 `20f4e10` 全 diff 18 文件与 commit 内容一致、工作树干净）。通过项：确定性契约（仅 `w3-app` 2 / `w3-core` 4 文件改动、无 `f64` / `HashMap` / 墙钟 / 独立随机源 / 反向依赖，四处同步 / `EffectKind` 码表 / 三版本号仍 24 未动，`SHARED_HANDLER_SHAPES` 经 `code_id` 实测严格升序、`shared_handler_shape_active` 与 `rule_active` 同源门控、不进 `compute_defs_hash`）、调用链唯一性（`build_ability_behaviors` → `insert_behavior_key`（碰撞真 `Err`）→ `with_ability_behaviors` → `behavior_mask()` 单一 helper，`resolve_effects_with_semantics` 三处调用与 `sim_match_combat.rs:1213` 全部经其、无第二套口径，R1.4 过滤文件未改）、反向验证（13 项形态①反例元断言与三次 A-B 真实 `FAILED` 输出）、编码 / 资产 / 法律 / git 权限、规格与门禁结构校验、参考对照两层标记与规则文档同步真实性、状态仍「部分落地」不升级。residual：① **锚漂移** —— `decision-memo.md:10` / `design.md:23` 复用 06 篇 `:141,145`（design 另 `:100`）作 §7 坑点锚，C16 就地更新后坑点登记现位于 `:169`；归 `spec-steward` / `docs-owner` 在归口小节注明「成文时锚、就地更新后见 :169」，不改四件套正文（指纹须保持 `4f4df057…938f437f`）；② **A-B 证据属转述**（清单 10①）留档 VM `/tmp/c16_ab*.log`、文件名与转述一致、测试内形态①反例元断言可真实失败，按用户归口采信转述、不作 blocker，建议人工在 VM 附一次输出；③ **命名残留** —— `crates/w3-core/src/gameplay_meta_slots.rs:44` 变量 `semantic_code` 现承载 alias 派生键，布局 `write_u64(len)/write_u32(key)/write_u64(mask)` 不变、专项 `defs_hash_follows_key_space_with_unchanged_layout` 断言之，纯命名、建议后续批次改名不动哈希布局与版本号。规格门 3 条 residual 已在 `decision-memo.md:69` 归口、代码门不重复计数。无建议放宽确定性或资产约束项。
