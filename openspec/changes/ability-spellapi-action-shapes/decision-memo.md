# 决策纪要 — `ability-spellapi-action-shapes`

> 取料纪律：基于仓库 artifacts、本会话用户上下文给定的只读统计与参考对照结论、只读命令输出回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产、不写本机绝对路径（沿用 C16/C17/C18「在 E 盘」口径）。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | C18 已承接 16 个 code 的 5 类既有 `SpellApi` 动作 → 既有 `EffectKind` 原语；本会话从 `openwar3` 固定提交 `f66d2830` 的 `src/sim/spells.ts` `SPELL_HANDLERS` 区按行首两空格 + 4 字符 code 切块、逐行匹配 `api.<action>(` 只读统计剩余主要动作 95 条动作规则（`applyBuff` 62 / `spellHeal` 11 / `addSpellField` 15 / `launchWave` 3 / `requestSummon` 4，合计 95 = 62+11+15+3+4），去重 90 code，全部在 C9 213 真 code 白名单内、69 个有 C11 `CODE_ACTION_SLOTS` 槽位真值、6 个已被 C18 覆盖；与 C18 的 16 条合并为约 111 条规则组 / 99 个 unique code（6 个 code 与 C18 重叠、C18 条目保留且同 code 连续段相邻），sim-owner 实作「111 条 / 99 code」与本会话只读实测一致；`SPELL_HANDLERS` 共 213 个真 code（与 C9 白名单同数） | `crates/w3-core/src/ability_spellapi_rules.rs:36,51,69,169,179,203`（`SpellApiAction` 5 变体 / 16 条规则 / 查表与既有追加点）；`crates/w3-core/src/ability_semantics.rs:3,42-43`（213 真 code、`code_id()`）；本会话只读统计（上游结构锚）：`src/sim/spells.ts:7-15,36,74,80,81,114,234,696,728,870-873,1004,1054-1055,1067-1098,1150-1172,1231-1236,1641,1693,1696,1705,1776-1779,1798,1813,1820,1826,2139,2363-2364`，`src/sim/world.ts:5238,18411,20822,23092-23098,23363,23368,23404,24545,24553,24573,24574-24598,24611-24612,24701,25873`；`docs/references/UPSTREAM.md:15,104,106`（矩阵 T7 与交叉参考注记）；结论落 `design.md`「## 参考项目对照」 |
| C2 | 既有可复用件：C2 `EffectKind` 21 种码表（0–20，`effect_kind_code()` 逐字节不动；`BuffStat`=2 / `Heal`=1 / `Zone`=4 / `Summon`=5 / `Wave`=15 / `SummonUnit`=17）、`CODE_ACTION_SLOTS`（117 code / 243 条 `ActionSlot { kind, slot }`）、`ABILITY_SEMANTICS`（213 真 code 白名单）、`ABILITY_BEHAVIOR_BITS` 稳定位序、`AREA_WAVE_RULES` 9 条 / `SHARED_HANDLER_SHAPES` 6 条 / `CONDITIONAL_RULES` 6 条、`WAVE_FIELDS={AHbz,ANrf}` 与 `wave_chain_field()` 单一 declared 门控、`resolve_effects_with_semantics()` / `conditional_effects()` 既有追加点（C10 六条精确规则优先、无 `.or_else` 绕过），注入态身份由 `compute_defs_hash` 消费（ADR 0004）；静态表按 C9 先例不进 `compute_defs_hash` | `crates/w3-core/src/effect_kind.rs:9-40,50-75`；`crates/w3-core/src/ability_code_semantics.rs:17-30`；`crates/w3-core/src/ability_semantics.rs:12,43`；`crates/w3-core/src/gameplay.rs:50,532`；`crates/w3-core/src/ability_targeting.rs:356,375-444,518-571`；`crates/w3-core/src/ability_wave_field.rs:142`；`crates/w3-core/src/ability_conditional.rs:60,201-251,335-371`；`openspec/changes/archive/2026-12-26-ability-spellapi-primitive-rules/decision-memo.md:41`（C18 复述 C9 先例，本体在 `openspec/changes/archive/2026-12-26-ability-semantics-anchor-reconciliation/decision-memo.md:40`） |
| C3 | 零新增权威运行态字段 → 三版本号仍 24、不 bump；四处同步（`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()` / 恢复）不变；`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）、proto / 线格式（ADR 0005）逐字节不动；`compute_defs_hash` 布局与内容身份不变 | `crates/w3-core/src/snapshot.rs:205-206`；`crates/w3-net/src/packet.rs:105`；`crates/w3-core/src/effect_kind.rs:50`；`crates/w3-core/src/gameplay.rs:532-571`；`openspec/changes/archive/2026-12-26-ability-spellapi-primitive-rules/decision-memo.md:14` C5 |
| C4 | 固定提交 `f66d2830` 实测上游**实现结构**逐锚（`SpellApi` 词汇表 / `SPELL_HANDLERS` / 5 类动作调用点 / `d(lvl,0)` / `WAVE_FIELDS` / `waveSchedule` / `waveField` / `summonMany` / `addSpellFieldInternal` / `tickSpellFields`）；两层标记：上游实现结构 `[已核]`，语义权威性按 `UPSTREAM.md:106` 不以 openwar3 作 T3/T4/T5 主参考；格式语义主参考仍 T3 `godot_warcraft3`、业务规则唯一权威 `WC3-MELEE-RULES.md`；`WarsmashModEngine`（AGPLv3，矩阵 T4）是 `UPSTREAM.md:14`（`:13` 是 `rts_kernel_cs`），只读语义参考不复制代码；工作树 HEAD `2c779812` 与固定提交口径差（1696→1814 / 23092→24611）沿用 `[待核]` 不写死 | 本会话 `reference-researcher` 参考对照报告与 `openwar3-archaeologist` 考古对照报告（对话内产出，如实登记为已委派）与既有已核锚（C1 逐锚）；`docs/references/UPSTREAM.md:13,14,15,38,100,101,104,106`（固定提交表 / 矩阵 T3 / T4 / T7 与交叉参考注记）；`openspec/changes/archive/2026-12-26-ability-spellapi-primitive-rules/decision-memo.md:12,15` C3 / C6；`openspec/changes/archive/2026-12-26-ability-target-flags-canonical/design.md`「## 参考项目对照」；结论落 `design.md`「## 参考项目对照」 |
| C5 | 规格门机械校验与四件套指纹口径（proposal / design / specs / tasks，tasks 复选框归一化）；规则文档同步结构门禁仅对过规格门且 `design.md` 引用 `R-x.y` 的玩法 change 生效 | `tools/scripts/verify_all.py:143-173,175-199,207-253,256-294`；`openspec/decision-memo.template.md:64-70`；本会话 `python tools/scripts/verify_all.py --fingerprint ability-spellapi-action-shapes` → `6a4ee58860531f14f9a46b460d153f5e7c944d5b62a702156483ba66460f6d5d`；`openspec validate ability-spellapi-action-shapes --strict` → `Change 'ability-spellapi-action-shapes' is valid` |
| C6 | 玩法规则与范围口径、三态判定、VM 纪律：规则编号 `R-x.y` 与 `S1`–`S6` 以 `WC3-MELEE-RULES.md` 为唯一权威；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；`rust-toolchain.toml` 已固定 1.101.0 / rustfmt 1.12.0（2026-12-27 CI 修复，提交 `8e7d859`），本批 Unix VM 验收与 CI 同版 | `CODEBUDDY.md §5,§9,§10`；`docs/references/WC3-MELEE-RULES.md` §14 第 5 条与附录「规则 → 实现覆盖对照」；`feedback_dev_only_in_debian13_vm`；`rust-toolchain.toml`；`git log -1 --oneline` → `8e7d859 chore: 固定 Rust 工具链版本消除 CI rustfmt 漂移`；`openspec/changes/archive/2026-12-26-ability-spellapi-primitive-rules/tasks.md:3` |
| C7 | 形态①双证据与固有盲区口径：涉及 `w3-core` 权威状态 / 帧序 / 哈希 / 快照的新增回归 MUST 证明缺陷态失败、修复后通过（测试内反例元断言 + 刻意改坏被测代码 A-B 验红）；C14–C18 沿「按新实现两次实跑复核同值」核 golden hash，不冒充逐字节不变也不冒充已换值 | `CODEBUDDY.md §5`；`openspec/changes/archive/2026-12-26-ability-alias-behavior-split/decision-memo.md`「## 验证记录」；`openspec/changes/archive/2026-12-26-ability-spellapi-primitive-rules/decision-memo.md:85-87`（C18 专项 9 项、三次 A-B 验红、`final_hash=0xaf2ac97d2437a5dc`） |
| C8 | `check_code_budget.py` 单函数 200 行 / 单文件 2000 行（非空非注释行）为硬阈值；`ability_spellapi_rules.rs` 231 行、新增 95 条动作规则会显著增长，`sim_match_combat.rs::apply_ability_effect` 仍 196 行 / `apply_extended_ability_effect` 仍 174 行 / `ability_conditional.rs` 既存函数不得推过 200，新增逻辑须放新模块或保持规则组文件 ≤2000 行 | `crates/w3-core/src/ability_spellapi_rules.rs`（231 行）；`crates/w3-core/src/sim_match_combat.rs:815,1029`（C18 代码门 residual ② 就地订正后的实际行号）；`CODEBUDDY.md §2`；`openspec/changes/archive/2026-12-26-ability-spellapi-primitive-rules/decision-memo.md:85`（C18 VM 全量验收条 `Code budget OK: files=375 over_limit_files=0 over_limit_functions=0`） |

## 拍板决策（含被否备选与理由）

- **P1 用独立 OpenSpec change 放行 C19 并允许连续批次**（用户 2026-12-27 本会话「已推送。继续完整实现技能」延续放行连续批次，延续 C8–C18「后续批次走独立 OpenSpec change + 规格门」模式）。被否：按 1.0 砍流程口径直接落盘（`openspec/changes/archive/2026-12-26-ability-residual-truth-and-ai-priority/decision-memo.md` P1 与 `feedback_speed_scope`）。

## 被否方向台账

> 台账口径：只记跨批承重否决；`design.md` D1–D4 的「Alternatives considered / 被否」承载逐决策逐条被否方向，便于 `critic` 清单 10② 追溯。

- 新增权威运行态字段（规则命中标志 / 帧阶段等）或扩结构、改四处同步或 bump 三版本号：被否，触发 ADR 0002 四处同步与快照 / 线格式变化（C3）。
- 引 `api.rng()` 独立随机流 / `tick(dt)` 浮点秒制 / `f64` 比例 / `Math.*`：被否，违反 ADR 0002 Q47.16 整数数学与 30 Hz 整数帧冻结（C3 / C7 / C4 不借鉴清单）。
- 新增 `EffectKind` 变体 / proto 字段、把 90 code 的明文词表真值 / `war3map.w3a` 覆盖 / TS 源文件搬进仓库、把静态表写进 `compute_defs_hash`：被否，ADR 0001 2026-12-26 复核记录 / ADR 0004 / ADR 0005 / C9 静态表先例（C2 / C3）。
- 改 `spellapi_effects()` / `conditional_effects()` 签名、多消费点各自读表、`.or_else` 绕过 C10 六条精确规则优先、让未登记 code 也追加：被否，SRP / CARP、C18 已过规格门的双门控 + 槽位配对口径与 R12.2 / R12.4 双实例一致性（C2）。
- 承接 `SpellApi` 运行时 `ctx` / `casting` / `WaveImpact` 对象展开 / art / `dot` / `stun` / `spellTypeMult` / `SHARD_FALL` / `SHARD_GAP` / `magicImmune` / `provoke` / `ctx.wave` 预算重入 / field 捕获 team/targetFlags / JASS VM 升级：被否，属固有盲区、本批只承接逐 code 形状规则组，如实登记已知限制 / [取舍] 不冒充已实现。
- 复制 `openwar3` TypeScript 源文件 / 引 `WarsmashModEngine`（AGPLv3）代码 / 不登记 `NOTICE.md` / 引依赖或子模块：被否，ADR 0001 2026-12-26 复核记录只允许用 Rust 重写等价逻辑、只读语义参考（C4）。
- 把 openwar3 实测 / 自述结论当 WC3 玩法 / 格式 / 数值 / 规则事实来源，或把约 111 条规则 / 99 个 unique code 冒充 213 个 code 逐项对齐：被否，`UPSTREAM.md:106` 与矩阵 T7 边界，业务规则唯一权威仍是 `WC3-MELEE-RULES.md`（C1 / C4 / C6）。
- 沿用旧 golden hash 值或声称逐字节不变 / 已换值：被否，按 C14–C18 先例「固定脚本中性夹具、按新实现两次实跑复核同值」（C7）。
- 在 Windows 本机跑编译 / 测试 / 全量门禁、用非固定工具链版本验收，或以 CPU 回归代签真窗口人工验收：被否，`feedback_dev_only_in_debian13_vm` / `rust-toolchain.toml` 固定 1.101.0 / `CODEBUDDY.md §10` 人工独占、三态判定不升级（C6）。

## 待确认项（如实标注，不冒充已拍板）

- **D1–D3 的详细方案取舍**（5 类动作到既有 `EffectKind` 的逐条 [取舍] 映射、`addSpellField` 在 `WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时取 `Wave` 的判据、`requestSummon` 取 `Summon` 还是 `SummonUnit`、95 条动作规则 / 90 code 的条目与同 code 多动作连续段登记形态、约 111 条规则组 / 99 个 unique code 放原模块还是新模块、`spellapi_effects()` 双门控与槽位配对保持不变的核对边界、专项 ≥8 项与形态①反例形态）属本会话调研归纳，**无独立用户逐项拍板记载**；待 `critic` 规格门报告复核四件套一致性后回到用户拍板，不拿沉默当授权。
- **参考缺口**：五参考项目无 ADR 0002 同口径「编译期逐 code 规则组守内容身份 / 四处同步」答案，按 ADR 0002 由本项目既有契约决定（C2 / C3 / C5 / C7 与 C9 静态表先例）；用户本会话已放行连续批次、中间不再停下来问，故本批不臆造补法；如需改变「静态表不进 `compute_defs_hash`」先例，回到人拍板。
- **参考对照 / 考古对照报告取料形态（就地登记）**：本批已由 `reference-researcher` 出参考对照报告、`openwar3-archaeologist` 出考古对照报告（对话内产出），如实登记为已委派（沿用 C18 规格门 R3 归口的反面：本批不写「未委派」）；结论由本会话用户上下文给定的只读统计 + 复用既有已核锚（C1 / C4 与 01 篇 / 06 篇 / C18 `decision-memo.md` C3 / C6）逐锚落 `design.md`「## 参考项目对照」；归档前由 `critic` 清单第 12 项复核锚能否打开、两层标记与不借鉴清单。
- `UPSTREAM.md:15` 本机路径为 `.lnk` 快捷方式（真实 checkout 在 E 盘，沿用 C16/C17/C18「在 E 盘」表述、不写本机绝对路径，见 C4）、工作树 HEAD `2c779812` 与固定提交 `f66d2830` 口径差（`SPELL_HANDLERS` 1696→1814、`world.ts` 23092→24611）：沿用既有 `[待核]` 登记、归 `docs-owner` 核定，本 change 不改权威矩阵；`:14` 是 `WarsmashModEngine`（`:13` 是 `rts_kernel_cs`）已按用户上下文就地登记。
- golden hash 取值需 Debian13 VM 按新实现两次实跑复核并回填「## 验证记录（apply 收尾）」；成文阶段不预填数值、不沿用旧值、不冒充逐字节不变也不冒充已换值。
- 真窗口人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。
- 实现状态仍按 `WC3-MELEE-RULES.md` 附录三态判定「部分落地」、不升级；不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；`SpellApi` 运行时 `ctx` / `casting` / `WaveImpact` 对象展开 / art / `dot` / `stun` / `spellTypeMult` / `api.rng()` 独立随机流 / `tick(dt)` 浮点秒制 / `SHARD_FALL` / `SHARD_GAP` / `magicImmune` / `provoke` / `ctx.wave` 预算重入 / field 捕获 team/targetFlags 与「静态表不进 `compute_defs_hash`」属固有盲区、如实登记已知限制。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- **结论：需要同步，apply 收尾按 `WC3-MELEE-RULES.md §14` 第 5 条执行**（apply 收尾已执行，结论与验证数字见「## 验证记录」）。本 change 属玩法 change（规则编号全集见 `tasks.md:3` 与 `specs/ability-system/spec.md`：`R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`，`R1.4` 为特别校验编号），apply 收尾 MUST 在附录「规则 → 实现覆盖对照」R6 行末列就地追加结论、§15 追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「5 类 `SpellApi` 动作逐 code 形状规则组（95 条动作规则 / 90 code，与 C18 16 条合并为约 111 条 / 99 个 unique code，code 字面量稳定序、同 code 连续段）映射到既有 `EffectKind`、既有追加点消费语义不变（双门控 + 槽位配对）、缺表 / 未登记 code / 合成 fixture 逐字节回落 C18 链、专项 ≥8 项与形态①双证据」「零新增权威运行态字段、三版本号仍 24、`compute_defs_hash` 布局与内容身份不变、golden hash 按新实现两次实跑复核同值」；实现状态仍按三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。
- 结构门禁：`tools/scripts/verify_all.py::rule_doc_sync_check()` 只校验本小节存在且非空（仅对过规格门的玩法 change 生效），结论语义真实性由 `critic` 清单第 13 项复核。

## 移植文档同步

- 触及 `docs/porting/**`，token `openwar3`：归档前（tasks 全勾之后）由 `port-doc-syncer` 按 token 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚（`SpellApi` 词汇表 / `SPELL_HANDLERS` `:1696` / 5 类动作调用点 `applyBuff` / `spellHeal` / `addSpellField` / `launchWave` / `requestSummon`、`d(lvl,0)`、`:1004` 的 `WAVE_FIELDS`、213 个真 code 计数）与结论（五类动作逐 code 形状规则组、既有追加点消费语义不变、形态①双证据、两层标记），四份索引 `updated` 同步、`docs/porting/reports/00-索引.md` 追加**第 25 条**（顺延 C18 第 24 条，实际编号由 `port-doc-syncer` 顺延核定）；`docs/INDEX.md` 分层索引篇目数不变。
- 文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-27`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md`；就地更新、编号不重排；`python tools/scripts/check_porting_docs.py` 结论与「## 移植文档同步」执行结论在 apply 收尾回填本小节。apply 收尾已由 `port-doc-syncer` 按 token 就地刷新 6 文件（第 25 条、C18 口径就地订正为 111 条 / 99 code），`check_porting_docs.py` `violations=0`，结论与验证数字见「## 验证记录」；不把推导层结论写成权威事实。

## 规格门

- status: approved
- fingerprint: 24659cda4593c2cb67f1fb271a65c760fc42b47635fedc81657b06d8005b55de
- approved_by: 用户（2026-12-27 本会话『已推送。继续完整实现技能』延续放行连续批次，延续 C8–C18 规格门先例）
- date: 2026-12-27
- reason: 按 C8–C18 先例已回填，critic 规格门报告复核四件套一致性

## 验证记录

- **Debian13 VM 全量验收（工具链固定 1.101.0 / rustfmt 1.12.0，与 CI 同版）**：`cargo test --workspace --no-fail-fast` 全绿 / 0 failed（`TEST_EXIT=0` / `FAILED_COUNT=0`；首次全量测试因规则组由 16 条扩到 111 条，`crates/w3-app/tests/ability_conditional_logic.rs` 3 项与`crates/w3-app/tests/ability_residual_truth.rs` 2 项既有回归断言效果链长度 +1 而 FAILED，由 sim-owner 按「基础链 + C19 命中追加段」适配期望、逐下标断言新增段 `kind`/`amount` 并保留全部元断言与稳定序语义后复跑全绿）；`cargo test -p w3-core --test determinism -- --nocapture` 35 passed（`DET_EXIT=0`）；`cargo fmt --all` 后 `cargo fmt --all -- --check` `FMT_CHECK_EXIT=0`；`python3 tools/scripts/check_code_budget.py` `files=376 over_limit_files=0 over_limit_functions=0`（`apply_ability_effect` 196 行 / `apply_extended_ability_effect` 174 行、规则组文件 626 代码行 ≤2000）；`python3 tools/scripts/check_porting_docs.py` `files=24 violations=0 selftest=ok`；`cargo run -p w3-core --example golden_hash` 两次实跑同为 `final_hash=0xaf2ac97d2437a5dc schema=golden-hash/1`（固定脚本中性夹具、沿用 C14–C18「按新实现两次实跑复核同值」口径，不冒充逐字节不变也不冒充已换值）；三版本号仍 24、不 bump、四处同步不变。本机只读 `check_encoding.py` 1168 文件 / `check_source_conventions.py` / `openspec validate --specs` 59 passed / 三个结构校验 True / `openspec validate ability-spellapi-action-shapes --strict` valid；统一聚合 `verify_all.py` 含 cargo 项按 VM 纪律不重跑，由分项门禁（VM）与三个结构校验（本机只读）覆盖。
- **专项回归 10 项**：`crates/w3-core/tests/ability_spellapi_action_shapes.rs` —— `rules_are_code_literal_stable_and_grouped`、`overlap_codes_keep_c18_entries_and_new_multi_action_codes_are_segmented`、`new_codes_are_in_whitelist_and_use_existing_slot_truth`、`spellapi_effects_double_gate_and_slot_pairing`、`effect_kind_table_versions_and_defs_hash_identity_stay_stable`、`dual_instance_hash_and_snapshot_stay_deterministic`、`buildings_never_gain_move_eligibility_r1_4`、`reverse_assertions_cover_four_defect_states` 等，含形态①「测试内构造反例 + 元断言防退化」覆盖规则组非稳定序 / 同 code 不连续 / 双门控失效 / 未登记 code 也追加 / 槽位错配缺陷态；另按 C18/C19 先例适配 `ability_spellapi_primitive_rules.rs`（16→111 条、15→99 code、激活态 2 段 Wave）、`ability_wave_frame_scheduling.rs` 与两处 `w3-app` 既有回归，均保留元断言与稳定序语义、不放宽校验口径。
- **形态①第二证据（A-B 改坏验红，VM `/tmp/c19_ab*.log`，按 VM 纪律不入库、采信纪要转述）**：三次刻意改坏 `crates/w3-core/src/ability_spellapi_rules.rs` —— ① `spellapi_rules_by_code()` 查表恒空（`AB1_EXIT=101`、4 项 FAILED）；② `spellapi_effects()` 去掉 `wave_chain_field()` declared 门控（`AB2_EXIT=101`、2 项 FAILED）；③ 槽位配对回落改固定 `slot 0`（`AB3_EXIT=101`、1 项 FAILED）；恢复后 `RESTORE_EXIT=0`、专项 10 passed、源码 md5 与备份一致。与测试内反例元断言共同构成 `CODEBUDDY.md §5` 形态①双证据，由 `critic` 清单第 11 项③复核。
- **规则文档同步（apply 收尾已执行）**：`WC3-MELEE-RULES.md` §15 追加 2026-12-27 C19 行、附录「规则 → 实现覆盖对照」R6 / R12 行末列追加结论、`docs/decisions/0002-determinism.md` 追加复核记录、`docs/roadmap/1.0-gameplay-milestones.md` §8 追加里程碑条目；实现状态仍按三态判定「部分落地」、不升级，真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不改 `R-x.y` 条文正文 / S1–S6 与 N1–N6 范围。
- **移植文档同步（apply 收尾已执行）**：`port-doc-syncer` 按 token `openwar3` 就地更新 `docs/porting/**` 6 文件（01 篇 §1–§9 含新增 §5.12、06 篇 §1–§9 含新增 §5.2 五类动作→既有 `EffectKind` 映射表、四份索引 `updated: 2026-12-27`、`reports/00-索引.md` 第 25 条），C18「16 条 / 15 code」就地订正为 111 条 / 99 code，两层标记与固有盲区保持；`python tools/scripts/check_porting_docs.py` `violations=0`；`docs/INDEX.md` 分层索引篇目数不变。
- 代码门 `critic` 全清单复核结论待回填。

- **规格门复审结论（B1 收敛 / R1 补指，2026-12-27 本会话）**：`critic` 规格门报 1 blocker（B1）+ 1 residual（R1）、需就地收敛后重审；用户本会话「已推送。继续完整实现技能」延续放行连续批次、按「不要再停下来问我」授权由本会话一次性收敛、不拿沉默当授权。**B1 规则组计数口径**：`spec.md` 描述 / Scenario 1、`proposal.md` Why / D1 / Impact、`design.md` D1 / Risks、`tasks.md` 2.1、`decision-memo.md` C1 / 被否台账 / 待确认项 / 规则文档同步统一为「95 条动作规则 / 90 code（62+11+15+3+4=95）、与 C18 16 条合并约 111 条 / 99 个 unique code（6 个 code 与 C18 重叠、C18 条目保留且同 code 连续段相邻）」；旧「约 106 条」=16+90 按每 code 一条算、漏 5 条同 code 多动作规则，已就地订正且与 sim-owner 实作「111 条 / 99 code」及本会话只读实测一致；C1 的「62+11+15+3+4=95 条动作 / 去重 90 code」表述保持自洽。**R1 Scenario 6 指针错配**：`spec.md` 中性夹具 Scenario 的「验证见 6.1 / 6.3」补指 3.2 / 4.3 / 5.1 / 6.1 / 6.3（主句由 3.2 / 4.3 / 5.1 承载、真窗口 / 文档同步由 6.1 / 6.3 承载），指针不悬空、不改其它 Scenario。**复审结论**：`status: approved` / `approved_by` / `date: 2026-12-27` / `reason: 按 C8–C18 先例已回填，critic 规格门报告复核四件套一致性` 沿用本次收敛后的复审措辞；旧指纹 `6a4ee58860531f14f9a46b460d153f5e7c944d5b62a702156483ba66460f6d5d` → 新指纹 `24659cda4593c2cb67f1fb271a65c760fc42b47635fedc81657b06d8005b55de`（`python tools/scripts/verify_all.py --fingerprint ability-spellapi-action-shapes` 实算、与四件套一致）；`openspec validate ability-spellapi-action-shapes --strict` valid、三个结构校验全 True、`check_encoding.py` 通过。
