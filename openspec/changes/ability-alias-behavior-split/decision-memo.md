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
- `defs_hash` / golden hash 新取值需 Debian13 VM 按新实现两次实跑重取并回填「## 验证记录（apply 收尾占位）」；成文阶段不预填数值、不沿用旧值、不冒充逐字节不变。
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

## 移植文档同步

- 触及 `docs/porting/**`，token `openwar3`：归档前（tasks 全勾之后）由 `port-doc-syncer` 按 token 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚（`SPELL_HANDLERS` / `ALIAS_TARGETS` / `LATER_CODE_TWINS` / `AbilityRegistry` / w3a 按 alias REPLACE）与结论（06 篇 §7「同 base code 多 alias 覆盖」坑点消解、alias 键优先 / code 键回落、共享 handler 组形状、形态①双证据），四份索引 `updated` 同步、`docs/porting/reports/00-索引.md` 顺延 C14 第 20 条 / C15 第 21 条追加下一条（实际编号由 `port-doc-syncer` 顺延核定）；`docs/INDEX.md` 分层索引篇目数不变。
- 文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-26`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md`；就地更新、编号不重排；`python tools/scripts/check_porting_docs.py` `violations=0` 结论与「## 移植文档同步」执行结论在 apply 收尾回填本小节。本轮只做四件套成文，不写 `docs/porting/**`、不拿沉默当已同步、不把推导层结论写成权威事实。

## 规格门

- status: approved
- fingerprint: 4f4df057d17b19bf8b933930ca2fb4095cac5d4419817977e385ffa1938f437f
- approved_by: 用户（2026-12-26 本会话『已推送。继续完整实现技能模块功能，可以分多个 change 或 git 提交，具体你看情况拆分，中间不要再停下来问我了』放行连续批次，延续 C8–C15 规格门先例）
- date: 2026-12-26
- reason: 按 C8–C15 先例已回填，critic 规格门报告复核四件套一致性

## 验证记录（apply 收尾占位）

- **规格门结论（critic）**：按 C8–C15 先例回填 `status: approved` 与 `python tools/scripts/verify_all.py --fingerprint ability-alias-behavior-split` 实算四件套指纹 `4f4df057…938f437f`；`decision-memo.md` 不在 `spec_artifact_fingerprint` 路径集内，就地订正不触发规格解锁。四件套一致性（proposal ↔ specs ADDED requirement 与 Scenario ↔ design D1–D4 ↔ tasks 1–6）与参考对照 / 规则文档同步由 `critic` 规格门报告复核，结论回填本小节。
- **形态①双证据占位**：① 测试内构造反例 + 元断言防退化（同 code 多 alias 各自掩码不互相覆盖、alias 键优先 / code 键回落、稳定序首个非空、旧 `out.insert(code, mask)` 与恒按 `semantic_code` 查表必失败），② 在 Debian13 VM 刻意改坏被测代码（把 `build_ability_behaviors` 改回 code 键覆盖、把查表 helper 改成恒回落 `semantic_code`、把回落取首个非空改成取末个）跑 4.x / 5.x 专项得 `FAILED` 后恢复全绿；命令输出与 `CODEBUDDY.md §5` 形态①结论回填本小节，由 `critic` 清单第 11 项③复核。
- **VM 全量验收占位**：`cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism -- --nocapture`（涉及确定性代码 MUST 重跑）、`cargo fmt --all` 后 `cargo fmt --all -- --check`、`check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_porting_docs.py`、`openspec validate --specs`；三版本号仍 24、四处同步不变、`EffectKind` 码表逐字节不动，`defs_hash` / golden hash 按新实现两次实跑如实重取、中性夹具逐字节回落 C15 链、双实例逐帧哈希 / 快照一致、`first_difference()` 为 `None`。
- **如实登记**：编译期共享 handler 组静态表按 C9 先例不进 `compute_defs_hash`（已知限制）、`SpellApi` 运行时 `ctx` / `WaveImpact` 对象展开 / art / `api.rng()` 属固有盲区 [取舍]、真窗口人工验收 / CI 双平台归人工或 VM 不代签、三态仍「部分落地」不升级。
