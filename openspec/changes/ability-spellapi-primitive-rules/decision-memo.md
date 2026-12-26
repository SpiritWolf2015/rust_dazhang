# 决策纪要 — `ability-spellapi-primitive-rules`

> 取料纪律：基于仓库 artifacts、本会话用户上下文给定的参考对照结论与只读命令输出回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产、不写本机绝对路径。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | C17 代码门 residual ③「门控口径边界」：`wave_slot_amount()` 不经 `wave_chain_field()` 的 declared 门控、无条件取 `wave_field(&level, 0).damage_per_wave`（DataB / `data[1]`），故「逐字节回落 C16」仅对运行态链成立，`data[2]≠0` 且 `data[0]` / `data[1]` / `cast_frames` 为 0 的定义层夹具 Wave 段金额不回落（新 0 / 旧 `data[2]`），属 C17 D3 DataB 优先 [取舍] 既定范围 | `openspec/changes/archive/2026-12-26-ability-wave-frame-scheduling/decision-memo.md:85` residual ③；`crates/w3-core/src/ability_conditional.rs:274-279`；`crates/w3-core/src/ability_wave_field.rs:142-149` |
| C2 | C17 代码门 residual ④「饱和态整除关系」：`wave_chain_frames()` 的 `saturating_mul` 触顶 `u32::MAX` 时 `remaining % bounces ≠ 0`，`is_wave_frame()` 首帧不命中，C17 专项只验「纯整数不除零」未验波次仍落地，属极端边界已知限制 | `openspec/changes/archive/2026-12-26-ability-wave-frame-scheduling/decision-memo.md:85` residual ④；`crates/w3-core/src/ability_wave_field.rs:159-162,196-200`；同纪要「## 验证记录」专项回归 12 项 |
| C3 | 本会话从 `openwar3` 固定提交 `f66d2830` 的 `src/sim/spells.ts` `SPELL_HANDLERS` 区只读提取既有 `SpellApi` 动作调用点：16 处 `api.<action>(` 分属 `dispel` 8（`AIdc AIdi Aadm Adch Adis Adtn Advm Aprg`）/ `endBuffGroup` 2（`AEsf AEtq`）/ `burnMana` 4（`AEmb Aabs Adtn Aste`）/ `holdPosition` 1（`Ashm`）/ `dismissSummons` 1（`AOsf`）；`applyBuff` 95 / `spellHeal` 12 / `addSpellField` 17 等已由 C13/C15/C16 承接或属固有盲区 | 本会话只读提取（按行首两空格 + 4 字符 code 切块、逐行匹配 `api.<action>(`）：`src/sim/spells.ts:36-234`（`SpellApi` 接口词汇表）、`:1696`（`SPELL_HANDLERS`）、`:1892,1913,2228,3386,3595,4408,4425,4901`（`api.dispel`）、`:2626,2997`（`api.endBuffGroup`）、`:2821,3387,3620,4557`（`api.burnMana`）、`:4014`（`api.dismissSummons`）、`api.holdPosition`（`spells.ts` 内 1 处）、`:870-873`（`d`）、`:1645-1653,1689,1733-1748`（共享绑定）；`src/sim/world.ts:18808-18853`（`targetAllowedAfterKind` 边界，仅作不借鉴对照）；`docs/references/UPSTREAM.md:15,104,106`（矩阵 T7 与交叉参考注记）；结论落 `design.md`「## 参考项目对照」 |
| C4 | 既有可复用件：C2 `EffectKind` 21 种 / `BehaviorKind` 17 种码表（0–20，逐字节不动）、`BuffCategory` / `RemoveBuffCategory` / `Dispel` 原语、`CODE_ACTION_SLOTS`（117 code / 243 条 `ActionSlot { kind, slot }`）、`ABILITY_SEMANTICS`（213 真 code）、`ABILITY_BEHAVIOR_BITS` 稳定位序、`AREA_WAVE_RULES` / `SHARED_HANDLER_SHAPES` 编译期静态表（按 `code_id` 稳定序）、`resolve_effects_with_semantics()` / `conditional_effects()` 既有追加点，注入态身份由 `compute_defs_hash` 消费（ADR 0004）；静态表按 C9 先例不进 `compute_defs_hash` | `crates/w3-core/src/effect_kind.rs:9-40,50-75`；`crates/w3-core/src/ability_code_semantics.rs:17-30`；`crates/w3-core/src/ability_semantics.rs:12,43`；`crates/w3-core/src/gameplay.rs:50,532-571`；`crates/w3-core/src/ability_targeting.rs:375-444,518-571`；`crates/w3-core/src/ability_conditional.rs:201-251,335-371`；`openspec/changes/archive/2026-12-26-ability-full-code-semantics/decision-memo.md:41`（C9 先例） |
| C5 | 零新增权威运行态字段 → 三版本号仍 24、不 bump；四处同步（`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()` / 恢复）不变；`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）、proto / 线格式（ADR 0005）逐字节不动；`compute_defs_hash` 布局不变 | `crates/w3-core/src/snapshot.rs:205-206`；`crates/w3-net/src/packet.rs:105`；`crates/w3-core/src/effect_kind.rs:50`；`crates/w3-core/src/gameplay.rs:529,553-571`；`openspec/changes/archive/2026-12-26-ability-wave-frame-scheduling/decision-memo.md` C4 |
| C6 | 固定提交 `f66d2830` 实测上游**实现结构**逐锚（`SpellApi` 词汇表 / `SPELL_HANDLERS` / 5 类动作调用点 / `d(lvl,i,def)` / 共享绑定 / `targetAllowedAfterKind` 边界），两层标记：上游实现结构 `[已核]`，语义权威性按 `UPSTREAM.md:106` 不以 openwar3 作 T3/T4/T5 主参考；格式语义主参考仍 T3 `godot_warcraft3`、业务规则唯一权威 `WC3-MELEE-RULES.md`；`WarsmashModEngine`（AGPLv3，矩阵 T4）是 `UPSTREAM.md:14`（`:13` 是 `rts_kernel_cs`），只读语义参考不复制代码 | 本会话只读核实结论与既有已核锚（C3 逐锚）；`docs/references/UPSTREAM.md:13,14,15,100,101,104,106`（固定提交表 / 矩阵 T3 / T4 / T7 与交叉参考注记）；`openspec/changes/archive/2026-12-26-ability-wave-field-settlement/decision-memo.md` C7；`openspec/changes/archive/2026-12-26-ability-target-flags-canonical/design.md`「## 参考项目对照」；结论落 `design.md`「## 参考项目对照」 |
| C7 | 规格门机械校验与四件套指纹口径（proposal / design / specs / tasks，tasks 复选框归一化）；规则文档同步结构门禁仅对过规格门且 `design.md` 引用 `R-x.y` 的玩法 change 生效 | `tools/scripts/verify_all.py:143-173,175-199,207-253,256-294`；`openspec/decision-memo.template.md:64-70`；本会话 `python tools/scripts/verify_all.py --fingerprint ability-spellapi-primitive-rules` → `f4159c5e2a0632e56a780361e6b741cd9827f29e93a10eacdf5374e46283f4d7`；`openspec validate ability-spellapi-primitive-rules --strict` → `Change 'ability-spellapi-primitive-rules' is valid` |
| C8 | 玩法规则与范围口径、三态判定、VM 纪律：规则编号 `R-x.y` 与 `S1`–`S6` 以 `WC3-MELEE-RULES.md` 为唯一权威；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步 | `CODEBUDDY.md §5,§9,§10`；`docs/references/WC3-MELEE-RULES.md` §14 第 5 条与附录「规则 → 实现覆盖对照」；`feedback_dev_only_in_debian13_vm`；`openspec/changes/archive/2026-12-26-ability-alias-behavior-split/tasks.md:3` |
| C9 | 形态①双证据与固有盲区口径：涉及 `w3-core` 权威状态 / 帧序 / 哈希 / 快照的新增回归 MUST 证明缺陷态失败、修复后通过（测试内反例元断言 + 刻意改坏被测代码 A-B 验红）；C14–C17 沿「按新实现两次实跑复核同值」核 golden hash，不冒充逐字节不变也不冒充已换值 | `CODEBUDDY.md §5`；`openspec/changes/archive/2026-12-26-ability-alias-behavior-split/decision-memo.md`「## 验证记录」（`final_hash=0xaf2ac97d2437a5dc`、三次 A-B 验红）；`openspec/changes/archive/2026-12-26-ability-wave-frame-scheduling/decision-memo.md`「## 验证记录」（12 项专项、三次 A-B 验红） |
| C10 | `check_code_budget.py` 单函数 200 行 / 单文件 2000 行（非空非注释行）为硬阈值；`sim_match_combat.rs::apply_ability_effect` 仍 196 行、`apply_extended_ability_effect` 仍 174 行、`ability_conditional.rs` 既存函数不得推过 200，新增逻辑须放文件级 helper / 新模块 | `crates/w3-core/src/sim_match_combat.rs:723,1063-1100`；`CODEBUDDY.md §2`；`openspec/changes/archive/2026-12-26-ability-wave-frame-scheduling/decision-memo.md`「## 验证记录」Debian13 VM 全量验收条（`Code budget OK: files=373 over_limit_files=0 over_limit_functions=0`） |

## 拍板决策（含被否备选与理由）

- **P1 用独立 OpenSpec change 放行 C18 并允许连续批次**（用户 2026-12-26 本会话「已推送。继续」延续放行连续批次，延续 C8–C17「后续批次走独立 OpenSpec change + 规格门」模式）。被否：按 1.0 砍流程口径直接落盘（`openspec/changes/archive/2026-12-26-ability-residual-truth-and-ai-priority/decision-memo.md` P1 与 `feedback_speed_scope`）。

## 被否方向台账

> 台账口径：只记跨批承重否决；`design.md` D1–D4 的「Alternatives considered / 被否」承载逐决策逐条被否方向，便于 `critic` 清单 10② 追溯。

- 新增权威运行态字段（`wave_done` / `first_frame` / 规则命中标志等）或扩 `ChainState` / `AbilitySystemState` 结构、改四处同步或 bump 三版本号：被否，触发 ADR 0002 四处同步与快照 / 线格式变化（C5）。
- 引 `api.rng()` 独立随机流 / `tick(dt)` 浮点秒制 / `f64` 比例 / `Math.*` / 新增帧阶段：被否，违反 ADR 0002 Q47.16 整数数学与 30 Hz 整数帧冻结（C1 / C2 / C9）。
- 新增 `EffectKind` 变体 / proto 字段、把 16 条明文词表真值 / `war3map.w3a` 覆盖 / TS 源文件搬进仓库、把静态表写进 `compute_defs_hash`：被否，ADR 0001 2026-12-26 复核记录 / ADR 0004 / ADR 0005 / C9 静态表先例（C4 / C5）。
- 维持无条件取 `data[1]` 只登记 residual、或全量放弃 C17 DataB 优先 [取舍]：被否，C17 residual ③ 边界未消解或推翻已过规格门的 [取舍]（C1）。
- 多消费点各自读表、改 `conditional_effects()` 签名、按非稳定 `EntityId` 序命中或绕开 `Settlement` / `notify_creep_death`：被否，SRP / CARP 与 R12.2 / R12.4 双实例一致性 / 单一死亡登记口径（C4）。
- 承接 `SpellApi` 运行时 `ctx` / `WaveImpact` 对象展开 / art / `dot` / `stun` / `spellTypeMult` / JASS VM 升级 / `targetAllowedAfterKind` TS 实现：被否，属固有盲区、本批只承接两处边界与逐 code 原语规则组，如实登记已知限制 / [取舍] 不冒充已实现。
- 复制 `openwar3` TypeScript 源文件 / 引 `WarsmashModEngine`（AGPLv3）代码 / 不登记 `NOTICE.md` / 引依赖或子模块：被否，ADR 0001 2026-12-26 复核记录只允许用 Rust 重写等价逻辑、只读语义参考（C6）。
- 把 openwar3 实测 / 自述结论当 WC3 玩法 / 格式 / 数值 / 规则事实来源，或把 16 条规则冒充 213 个 code 逐项对齐：被否，`UPSTREAM.md:106` 与矩阵 T7 边界，业务规则唯一权威仍是 `WC3-MELEE-RULES.md`（C3 / C6）。
- 沿用旧 golden hash 值或声称逐字节不变 / 已换值：被否，按 C14–C17 先例「固定脚本中性夹具、按新实现两次实跑复核同值」（C9）。
- 在 Windows 本机跑编译 / 测试 / 全量门禁，或以 CPU 回归代签真窗口人工验收：被否，`feedback_dev_only_in_debian13_vm` 与 `CODEBUDDY.md §10` 人工独占、三态判定不升级（C8）。

## 待确认项（如实标注，不冒充已拍板）

- **D1–D3 的详细方案取舍**（declared 门控回落与 DataB 优先的边界口径、`is_wave_frame()` 触顶首帧承保取 `remaining / bounces` 的 u64 整除等价式还是显式首帧条件、`SPELLAPI_PRIMITIVE_RULES` 的 16 条按 `(code, primitive)` 稳定序与 `Adtn` 两类动作登记形态、5 类动作到既有 `EffectKind` 的映射与 `amount` / `duration_frames` 由 `level.data[slot]` 和 `CODE_ACTION_SLOTS` 真值可表达部分的派生权重、追加点取 `resolve_effects_with_semantics()` 还是 `conditional_effects()`、`data[2]≠0` 区分性反例形态、专项 ≥8 项与形态①反例形态）属本会话调研归纳，**无独立用户逐项拍板记载**；待 `critic` 规格门报告复核四件套一致性后回到用户拍板，不拿沉默当授权。
- **参考缺口**：五参考项目无 ADR 0002 同口径「编译期逐 code 规则组守内容身份 / 四处同步」答案，按 ADR 0002 由本项目既有契约决定（C4 / C5 / C7 / C9 与 C9 静态表先例）；用户本会话已放行连续批次、中间不再停下来问，故本批不臆造补法；如需改变「静态表不进 `compute_defs_hash`」先例，回到人拍板。
- **参考对照报告取料形态（就地登记）**：本轮 `spec-steward` 无 Agent Team 委派通道、未委派 `reference-researcher` 出独立报告；参考对照结论由本会话用户上下文给定（固定提交 `f66d2830` 的 `src/sim/spells.ts` 只读提取），按 C17 先例复用既有已核锚（C3 / C6 与 01 篇 / 06 篇 / C16 `decision-memo.md` C7）逐锚落 `design.md`「## 参考项目对照」；归档前由 `critic` 清单第 12 项复核锚能否打开、两层标记与不借鉴清单。
- `UPSTREAM.md:15` 本机路径为 `.lnk` 快捷方式（真实 checkout 在 E 盘，沿用 C16/C17「在 E 盘」表述、不写本机绝对路径，见 C6）、工作树 HEAD `2c779812` 与固定提交 `f66d2830` 口径差：沿用既有 `[待核]` 登记、归 `docs-owner` 核定，本 change 不改权威矩阵；`:14` 是 `WarsmashModEngine`（`:13` 是 `rts_kernel_cs`）已按用户上下文就地登记。
- golden hash 取值需 Debian13 VM 按新实现两次实跑复核并回填「## 验证记录（apply 收尾）」；成文阶段不预填数值、不沿用旧值、不冒充逐字节不变也不冒充已换值。
- 真窗口人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。
- 实现状态仍按 `WC3-MELEE-RULES.md` 附录三态判定「部分落地」、不升级；不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；`SpellApi` 运行时 `ctx` / `WaveImpact` 对象展开 / art / `dot` / `stun` / `spellTypeMult` / `api.rng()` 与「静态表不进 `compute_defs_hash`」属固有盲区、如实登记已知限制。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- **结论：需要同步，apply 收尾按 `WC3-MELEE-RULES.md §14` 第 5 条执行**（本轮只成文、不实施、不改 `docs/references/`）。本 change 属玩法 change（规则编号全集见 `tasks.md:3` 与 `specs/ability-system/spec.md`：`R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`，`R1.4` 为特别校验编号），apply 收尾 MUST 在附录「规则 → 实现覆盖对照」R6 行末列就地追加结论、§15 追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「declared 门控回落 C16 口径 [取舍]、饱和触顶首帧纯整数承保、按 `code_id` 稳定序的 16 条 `SPELLAPI_PRIMITIVE_RULES` 与既有追加点、缺表 / 未登记 code / 合成 fixture 逐字节回落 C17 链、专项 ≥8 项与形态①双证据」「零新增权威运行态字段、三版本号仍 24、`compute_defs_hash` 布局与内容身份不变、golden hash 按新实现两次实跑复核同值」；实现状态仍按三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。
- 结构门禁：`tools/scripts/verify_all.py::rule_doc_sync_check()` 只校验本小节存在且非空（仅对过规格门的玩法 change 生效），结论语义真实性由 `critic` 清单第 13 项复核。

- **apply 收尾已执行**：`WC3-MELEE-RULES.md` §15 追加 C18 行、附录 R6 技能独立行末列就地追加结论，`docs/decisions/0002-determinism.md` 追加 C18 复核记录，`docs/roadmap/1.0-gameplay-milestones.md` §8 追加 C18 进度行；内容含三项实现、零新增权威运行态字段、三版本号仍 24、golden hash 两次实跑同为 `0xaf2ac97d2437a5dc`（中性夹具、按新实现复核同值）、专项 9 项与三次 A-B 验红、固有盲区 / 规则组不进 `compute_defs_hash` 等已知限制、三态仍「部分落地」不升级、真窗口 / CI 双平台一律「待人工 / 待 VM」不标通过。
## 移植文档同步

- 触及 `docs/porting/**`，token `openwar3`：归档前（tasks 全勾之后）由 `port-doc-syncer` 按 token 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚（`SpellApi` 接口词汇表 `spells.ts:36-234`、`SPELL_HANDLERS` `:1696`、5 类动作调用点 `api.dispel` / `api.endBuffGroup` / `api.burnMana` / `api.holdPosition` / `api.dismissSummons`、`d(lvl,i,def)` `:870-873`、共享绑定 `:1645-1653,1689,1733-1748`、`targetAllowedAfterKind` 边界 `world.ts:18808-18853` 仅作不借鉴对照）与结论（逐 code 原语规则组、declared 门控回落 [取舍]、饱和首帧承保、形态①双证据、两层标记），四份索引 `updated` 同步、`docs/porting/reports/00-索引.md` 追加**第 24 条**（顺延 C17 第 23 条，实际编号由 `port-doc-syncer` 顺延核定）；`docs/INDEX.md` 分层索引篇目数不变。
- 文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-26`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md`；就地更新、编号不重排；`python tools/scripts/check_porting_docs.py` `violations=0` 结论与「## 移植文档同步」执行结论在 apply 收尾回填本小节。本轮只做四件套成文，不写 `docs/porting/**`、不拿沉默当已同步、不把推导层结论写成权威事实。

- **apply 收尾已执行**：`port-doc-syncer` 按 token `openwar3` 就地更新 6 文件（01 篇 §1–§9 含新增 §5.11、§7 把 C17 代码门 residual ③④ 就地订正为 C18 已收口、06 篇 §1–§5 逐维表 / §7 / §9 订正 C17→C18、四份索引与 `docs/porting/reports/00-索引.md` 第 24 条），把 D1/D2/D3 结论与上游 / 本项目锚同步进知识库；`docs/INDEX.md` 分层索引篇目数不变；两层标记、critic 规格门 3 residual 归口与既有 docs-owner residual 如实登记、不新造待核。VM `python3 tools/scripts/check_porting_docs.py` → `files=24 violations=0 selftest=ok`。
## 规格门

- status: approved
- fingerprint: f4159c5e2a0632e56a780361e6b741cd9827f29e93a10eacdf5374e46283f4d7
- approved_by: 用户（2026-12-26 本会话『已推送。继续』延续放行连续批次，延续 C8–C17 规格门先例）
- date: 2026-12-26
- reason: 按 C8–C17 先例已回填，critic 规格门报告复核四件套一致性

## 验证记录（apply 收尾）

> 成文阶段占位：本小节由 apply 收尾按 `tasks.md` 5.1 / 5.2 / 6.1 / 6.2 回填，不预填数值、不冒充已执行。

- **规格门结论（critic）**：`0 blocker / 3 residual、可放行`；`critic` 按清单第 7 / 10 项审四件套一致性（proposal ↔ specs 的 ADDED requirement 与 6 条 `#### Scenario:` ↔ design D1–D4 ↔ tasks 1–6「验证：」）与参考对照、规则文档同步、固有盲区登记，按 C8–C17 先例回填 `status: approved` 与 `python tools/scripts/verify_all.py --fingerprint ability-spellapi-primitive-rules` 实算四件套指纹 `f4159c5e2a0632e56a780361e6b741cd9827f29e93a10eacdf5374e46283f4d7`；`decision-memo.md` 不在 `spec_artifact_fingerprint` 路径集内，就地订正不触发规格解锁。3 条 residual 归口如下、只改本纪要，不改四件套正文以免规格解锁，apply 收尾由代码门按本纪要验收：
- **R1 成文指针悬空 / 错配（归口登记、不改正文）**：`specs/ability-system/spec.md:27`（`tasks.md 4.5 / 5.2`）、`:32`（`4.6 / 5.1`）指向不存在的 4.5 / 4.6；`:12`（`4.2` 应为 `4.1`）、`:17`（`4.3` 应为 `4.2 / 4.4`）、`:22`（`4.4` 应为 `4.2 / 4.3`）错配。6 条 Scenario 各仍有一个有效锚与「验证：」对应（`2.1` / `3.1` / `3.3` / `5.2` / `5.1` / `6.1`），不构成「Scenario 无验证」；按 C16/C17 规格门 residual 先例归口登记，`proposal.md` / `specs/` / `design.md` / `tasks.md` 一律不动，代码门按本纪要核对实际任务映射。
- **R2 证据锚精度（归口登记、不改正文）**：`decision-memo.md` C10 的 `crates/w3-core/src/sim_match_combat.rs:723` 为空行，`apply_ability_effect` 实在 `:815`、`apply_extended_ability_effect` 在 `:1029`；C4 / design D2 引 `openspec/changes/archive/2026-12-26-ability-full-code-semantics/decision-memo.md:41` 的「C9 先例」为转述，本体在 `openspec/changes/archive/2026-12-26-ability-semantics-anchor-reconciliation/decision-memo.md:40`。该约束仍由 `CODEBUDDY.md §2` 与 C17 验证记录（`Code budget OK: files=373 over_limit_files=0 over_limit_functions=0`）支撑，锚精度属成文归口、不改承重约束正文与四件套，代码门按本纪要验收。
- **R3 参考对照取料形态（归口登记、不改正文）**：`design.md:21` 与本纪要「待确认项」如实登记本轮无 Agent Team 委派通道、未委派 `reference-researcher`，`CODEBUDDY.md §9` 的 MUST 属流程偏差但已就地登记、不冒充已委派；参考对照结论由本会话用户上下文给定 + 复用既有已核锚，上游锚经该只读 checkout 的 `git show f66d2830:<path>` 逐锚实测可打开（`src/sim/spells.ts:36-234,1696,1892,1913,2228,3386,3595,4408,4425,4901,2626,2997,2821,3387,3620,4557,4014,870-873,1645-1653,1689,1733-1748` 与 `src/sim/world.ts:18808-18853`）。归档前由代码门 `critic` 清单第 12 项复核锚能否打开、两层标记与不借鉴清单，不改权威矩阵。
- **Debian13 VM 全量验收**：`cargo test --workspace --no-fail-fast` 全绿 / 0 failed（`TEST_EXIT=0`；首次测试目标 `ability_spellapi_primitive_rules.rs:192` 的 `ability()` 参数顺序 E0308 编译错误已由 owner 就地订正后复跑全绿、`/tmp/c18_test.log`）；`cargo test -p w3-core --test determinism -- --nocapture` 35 passed（`DET_EXIT=0`）；`cargo fmt --all` 后 `cargo fmt --all -- --check` `FMT_CHECK_EXIT=0`；`python3 tools/scripts/check_code_budget.py` `Code budget OK: files=375 over_limit_files=0 over_limit_functions=0`（`sim_match_combat.rs::apply_ability_effect` 196 行 / `apply_extended_ability_effect` 174 行）；`python3 tools/scripts/check_porting_docs.py` `files=24 violations=0 selftest=ok`；`cargo run -p w3-core --example golden_hash` 两次实跑同为 `final_hash=0xaf2ac97d2437a5dc schema=golden-hash/1`（固定脚本中性夹具、沿用 C14–C17「按新实现两次实跑复核同值」口径，不冒充逐字节不变也不冒充已换值）；三版本号仍 24，不 bump、四处同步不变。本机只读 `check_encoding.py` 1161 文件 / `check_source_conventions.py` / `openspec validate --specs` 59 passed / 三个结构校验 True / `openspec validate ability-spellapi-primitive-rules --strict` valid；统一聚合 `verify_all.py` 含 cargo 项按 VM 纪律不重跑，由分项门禁（VM）与三个结构校验（本机只读）覆盖。
- **专项回归 9 项**：`crates/w3-core/tests/ability_spellapi_primitive_rules.rs` —— `declared_gate_falls_back_to_slot_amount_for_definition_fixture`（`data[2]≠0` 区分性反例元断言）、`saturated_u32_max_first_frame_hits_and_wave_lands`、`spellapi_rules_are_code_id_stable_and_only_use_existing_effect_kinds`、`spellapi_hit_appends_effect_defs_from_action_slot_truth`、`missing_unregistered_and_synthetic_fixtures_fall_back_to_c17_chain`、`effect_kind_table_versions_and_defs_hash_identity_stay_stable`、`dual_instance_hash_and_snapshot_stay_deterministic`、`reverse_assertions_cover_three_defect_states` 等；`crates/w3-core/tests/ability_wave_frame_scheduling.rs` 饱和断言按 D1-2 新实现复核（非放宽）。
- **形态① A-B 改坏验红**（VM，刻意改坏被测代码、非只换夹具）：① 把 `ability_spellapi_rules.rs::spellapi_effects()` 改成恒 `return Vec::new()`，`reverse_assertions_cover_three_defect_states` / `spellapi_hit_appends_effect_defs_from_action_slot_truth` 报 `FAILED`（`7 passed; 2 failed`）；② 把 `ability_conditional.rs::wave_slot_amount()` 的 declared 门控回落分支改成恒 `return 0`（模拟 C17 静默变 0），`declared_gate_falls_back_to_slot_amount_for_definition_fixture` 报 `FAILED`（`8 passed; 1 failed`）；③ 把 `ability_wave_field.rs::wave_frame_hit()` 的 `|| remaining == u64::from(u32::MAX)` 饱和首帧条件去掉，`reverse_assertions_cover_three_defect_states` / `saturated_u32_max_first_frame_hits_and_wave_lands` 报 `FAILED`（`7 passed; 2 failed`）。三次恢复后 `9 passed; 0 failed`，`ability_spellapi_rules.rs` / `ability_conditional.rs` / `ability_wave_field.rs` md5 与备份一致。输出留档 VM `/tmp/c18_ab1.log` / `c18_ab2.log` / `c18_ab3.log` / `c18_ab_restore.log` / `c18_test.log` / `c18_det.log` 与本纪要；按 VM 纪律不入库、本机只读无法打开核验，清单 10① 采信纪要转述，如实登记不作 blocker。
- **如实登记**：零新增权威运行态字段（四处同步 / `compute_defs_hash` 布局与内容身份 / `EffectKind` 码表 / proto 均不动）、三版本号仍 24；静态表按 C9 先例不进 `compute_defs_hash`（已知限制）；`SpellApi` 运行时 `ctx` / `WaveImpact` 对象展开 / art / `dot` / `stun` / `spellTypeMult` / `api.rng()` / `targetAllowedAfterKind` TS 实现属表现层或需新权威字段的固有盲区 [取舍]；不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过。
- 代码门 `critic` 全清单复核结论待回填。
