# 决策纪要 — `ability-target-flags-canonical`

> 取料纪律：基于仓库 artifacts 与本会话只读调研回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | C13 代码门 residual **R1 跨类别位碰撞**：`TARGS_WORD_BITS` 29 个词面仅 22 个不同位、5 组跨类别碰撞，注入含 `self` / `allies` 真值后 `admits` 的 Air / Structure 正判与 ALLOW-list 会误触发，专项无跨类别反例元断言 | `openspec/changes/archive/2026-12-26-ability-area-wave-targeting/decision-memo.md`「## 验证记录」代码门结论条 residual ①；`crates/w3-core/src/ability_targeting.rs:55-108,117-167` |
| C2 | C13 代码门 residual **R2 词面覆盖不全**：`vuln` / `invu` / `aliv` / `debr` / `terr` 及大写词面未入表，content 折叠不做 lowercase / alias，部分规则真值注入后静默不生效 | 同 C1 纪要 residual ②；`crates/w3-content/src/definitions.rs:1675-1692` |
| C3 | 本机合法导出 `AbilityData.json`（803 records、`targs1..4` 列）本会话只读统计得 **27 个不同词面**（`ground676 air509 neutral337 enemy330 organic271 vuln201 invu201 structure165 friend162 self136 nonhero59 debris56 ward55 tree50 dead42 nonancient38 player28 notself20 ancient13 alive11 nonsapper8 ally7 bridge4 item3 mechanical3 wall1 hero1`），远小于 64 → 可用稳定位索引无碰撞、可反查；数值 / 词面真值不入库、运行时读本机导出 | 本会话只读统计命令输出（导出表 `Units/AbilityData.json`）；`docs/references/UPSTREAM.md` 矩阵 T3；ADR 0001 2026-12-26 复核记录 / ADR 0004；结论落 `design.md`「## 参考项目对照」 |
| C4 | `targs_mask()` 现状是 FNV-1a 64 位词哈希折叠 `1 << (hash % 64)`；`TARGS_WORD_BITS` 与 `targs_word_bit()` 与 content 同口径；`admits` / `allows` 为两消费点同源单一 helper 组合判据，`mask == 0` 恒放行 | `crates/w3-content/src/definitions.rs:1675-1692`、`crates/w3-core/src/ability_targeting.rs:55-108,117-167`、`crates/w3-core/tests/ability_area_wave_targeting.rs` |
| C5 | `compute_defs_hash` 布局含 `hasher.write_u64(level.targs_mask)`；三版本号当前 24、不 bump；四处同步契约不变；C13 golden hash `0xaf2ac97d2437a5dc` 是旧 `targs_mask` 取值下的基线 | `crates/w3-core/src/gameplay.rs:553-571`、`crates/w3-core/src/snapshot.rs:205-206`、`openspec/changes/archive/2026-12-26-ability-area-wave-targeting/decision-memo.md`「## 验证记录」；C2 先例「golden hash 按新实现如实重取」见 `openspec/changes/archive/2026-12-26-ability-behavior-primitives/decision-memo.md` P5(:23) / :56（已核：按新实现连跑两次实跑重取 `0xaf2ac97d2437a5dc`、不沿用 `0x04767bcef9797bc6`；`ability-code-dispatch/decision-memo.md:55` 是「与 C2 记录逐字节一致」、未重取，不作先例） |
| C6 | 注入链与行为位口径：`targs_mask` 由 `w3-app` 注入 `AbilityLevelDef`，`BEHAVIOR_BIT_POINT_TARGET` 取 `row.range != 0 || row.targs_mask != 0`，目录注入测试断言 `assert_ne!(..., 0)` | `crates/w3-app/src/inject.rs:232`、`crates/w3-app/tests/ability_catalog_injection.rs:224`、`crates/w3-content/src/definitions.rs` `parse_ability_behaviors` |
| C7 | 固定提交实测上游实现结构逐锚（`data/abilities.ts` 别名表 / `normalizeTargetFlags` / `targetFlagSet` / `FLAG_SETS`、`sim/targeting.ts:47-98`、`sim/world.ts:18808-18853,23104-23133`），两层标记：上游实现结构 `[已核]`，语义权威性按 `UPSTREAM.md:106` 不以 openwar3 作 T3/T4/T5 主参考 | 本会话 `reference-researcher`「参考对照报告」（`git show f66d2830:<path>` 逐锚）；`docs/references/UPSTREAM.md:15,106`；结论落 `design.md`「## 参考项目对照」 |
| C8 | 规格门机械校验与四件套指纹口径（proposal / design / specs / tasks，tasks 复选框归一化）；规则文档同步结构门禁仅对过规格门且 `design.md` 引用 `R-x.y` 的玩法 change 生效 | `tools/scripts/verify_all.py:143-173,175-199,203-248,256-294` |
| C9 | 玩法规则与范围口径、三态判定、VM 纪律：规则编号 `R-x.y` 与 `S1`–`S6` 以 `WC3-MELEE-RULES.md` 为唯一权威；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步 | `CODEBUDDY.md §5,§9,§10`（本文件仅 §1–§10，无 §14）；`docs/references/WC3-MELEE-RULES.md` §14 第 5 条与附录「规则 → 实现覆盖对照」；`feedback_dev_only_in_debian13_vm`；`openspec/changes/archive/2026-12-26-ability-area-wave-targeting/tasks.md:3` |

## 拍板决策（含被否备选与理由）

- **P1 用独立 OpenSpec change 放行 C14 并允许连续多批次**（用户 2026-12-26 本会话「已推送。继续完整实现技能模块功能，可以分多个 change 或 git 提交，具体你看情况拆分，中间不要再停下来问我了」放行连续批次，延续 C8–C13「后续批次走独立 OpenSpec change + 规格门」模式）。被否：按 1.0 砍流程口径直接落盘（`openspec/changes/archive/2026-12-26-ability-residual-truth-and-ai-priority/decision-memo.md` P1 与 `feedback_speed_scope`）。

## 被否方向台账

> 台账口径：只记跨批承重否决；`design.md` D1–D4 的「Alternatives considered / 被否」承载逐决策逐条被否方向，便于 `critic` 清单 10② 追溯。

- 沿用 FNV-1a 词哈希折叠 + 只在 `admits` / `allows` 加特判绕过 5 组碰撞：被否，无法按词反查、残留跨类别误判且词面覆盖仍不全（C1 / C2）。
- 新增定义层可注入词表 / 别名表并改 `compute_defs_hash` 布局：被否，触发内容身份布局变化与三版本号 bump、超范围（ADR 0002 / C5）。
- 把规范词表 / 别名表编入 `compute_defs_hash`：被否，静态表按 C9 先例不进内容身份；`defs_hash` 因 `level.targs_mask` 取值变化而变已足够表达内容身份（ADR 0004）。
- 照搬上游明文词表 `Set` / `WeakMap` 缓存 / 自建第二套 Set 绕过别名（`world.ts:23116`）：被否，上游自身不一致、本项目单一口径；且不复制 TS 源文件、不引依赖（ADR 0001）。
- 沿用 C13 golden hash `0xaf2ac97d2437a5dc` 或声称逐字节不变：被否，`targs_mask` 取值变化 → `defs_hash` / golden hash 按 C2 先例如实重取。
- 复制 `openwar3` TypeScript 源文件 / 引 `WarsmashModEngine`（AGPLv3）代码：被否，ADR 0001 2026-12-26 复核记录只允许用 Rust 重写等价逻辑、只读语义参考，`NOTICE.md` 登记来源与许可证。
- 把 openwar3 实测 / 自述结论当 WC3 玩法 / 格式 / 数值 / 规则事实来源：被否，`UPSTREAM.md:106` 与矩阵 T7 边界，业务规则唯一权威仍是 `WC3-MELEE-RULES.md`。
- 在 Windows 本机跑编译 / 测试 / 全量门禁，或以 CPU 回归代签真窗口人工验收：被否，`feedback_dev_only_in_debian13_vm` 与 `CODEBUDDY.md §10` 人工独占、三态判定不升级。

## 待确认项（如实标注，不冒充已拍板）

- **D1–D3 的详细方案取舍**（lowercase + `TARGS_ALIASES` 归一 + `TARGS_CANON_WORDS` 按字母序稳定位、content 与 core 同表同序、`admits` / `allows` 判据补齐项、`neutral` / `neutralPassive` 最近判据、专项反例形态①）属本会话调研归纳，**无独立用户逐项拍板记载**；待 `critic` 规格门报告复核四件套一致性后回到用户拍板，不拿沉默当授权。
- **参考缺口**：五个参考项目无 ADR 0002 同口径「定义层词表如何守 `defs_hash` / 四处同步」答案，按 ADR 0002 由本项目既有契约决定（C5 / C8）；用户本会话已放行连续批次、中间不再停下来问，故本批不臆造补法；如需改变 C9「静态表不进 `compute_defs_hash`」先例，回到人拍板。
- `UPSTREAM.md:15` 本机路径为 `.lnk` 快捷方式（真实 checkout `E:/learn/projects/ts/openwar3`）、工作树 HEAD `2c779812` 与固定提交 `f66d2830` 口径差：沿用既有 `[待核]` 登记、归 `docs-owner` 核定，本 change 不改权威矩阵；固定提交锚以该 checkout 的 `git show f66d2830:<path>` 实测。
- `defs_hash` / `content_hash` / golden hash 新取值需 Debian13 VM 两次实跑如实重取并回填「## 验证记录（apply 收尾）」，成文阶段不预填数值、不沿用 C13 值。
- 真窗口人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。
- 实现状态仍按 `WC3-MELEE-RULES.md` 附录三态判定「部分落地」、不升级；不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- **结论：需要同步，apply 收尾按 `WC3-MELEE-RULES.md §14` 第 5 条执行**（本轮只成文、不实施、不改 `docs/references/`）。本 change 属玩法 change（规则编号全集见 `tasks.md:3` 与 `specs/ability-system/spec.md`：`R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`），apply 收尾 MUST 在附录「规则 → 实现覆盖对照」R6 行末列就地追加结论、§15 追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「规范词表与别名归一、KIND / ALLEGIANCE 判据补齐与跨类别碰撞消除、跨类别反例元断言与词面全集回归」「`compute_defs_hash` 布局不变但 `targs_mask` 取值变化 → `defs_hash` / golden hash 如实重取、三版本号仍 24」；实现状态仍按三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。
- 结构门禁：`tools/scripts/verify_all.py::rule_doc_sync_check()` 只校验本小节存在且非空（仅对过规格门的玩法 change 生效），结论语义真实性由 `critic` 清单第 13 项复核。

## 移植文档同步

- 触及 `docs/porting/**`，token `openwar3`：归档前（tasks 全勾之后）由 `port-doc-syncer` 按 token 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚（`normalizeTargetFlags` / `targetFlagSet` / `targsKindError` / `targetAllowedAfterKind` / `allegianceAdmits`）与结论（规范词表 / 别名归一 / 无碰撞目标允许判据 / 内容身份重取），四份索引 `updated` 同步、`docs/porting/reports/00-索引.md` 追加**第 20 条**（顺延 C13 第 19 条）；`docs/INDEX.md` 分层索引篇目数不变。
- 文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-26`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md`；就地更新、编号不重排；`python tools/scripts/check_porting_docs.py` `violations=0` 结论与「## 移植文档同步」执行结论在 apply 收尾回填本小节。本轮只做四件套成文，不写 `docs/porting/**`、不拿沉默当已同步、不把推导层结论写成权威事实。

## 规格门

- status: approved
- fingerprint: 48f28c2951e94b68ed8094fc68cc0083410f4762ea77f97ffb9bb32fde6b08da
- approved_by: 用户（2026-12-26 本会话『已推送。继续完整实现技能模块功能，可以分多个 change 或 git 提交，具体你看情况拆分，中间不要再停下来问我了』放行连续批次，延续 C8–C13 规格门先例）
- date: 2026-12-26
- reason: 按 C8–C13 先例已回填，critic 规格门报告复核四件套一致性

## 验证记录（apply 收尾）

- **规格门结论（critic）**：`0 blocker / 4 residual、可放行`；四件套指纹 `48f28c29…08da` 不变（`decision-memo.md` 不在 `spec_artifact_fingerprint` 路径集内，就地订正不触发规格解锁）。4 条 residual 归口：① **本条就地订正** —— C5 误指 `ability-code-dispatch`（该文件 `:55` 记「`0xaf2ac97d2437a5dc` 与 C2 记录逐字节一致」、未重取），改锚 `openspec/changes/archive/2026-12-26-ability-behavior-primitives/decision-memo.md` P5 `:23` / `:56`，已核该 C2 纪要确为「按新实现连跑两次实跑重取 `0xaf2ac97d2437a5dc`」；② **本条就地订正** —— C9 误指 `CODEBUDDY.md §14`（该文件仅 §1–§10），删该锚、§14 第 5 条正确归 `docs/references/WC3-MELEE-RULES.md`；③ **归归档刷新 / 重走规格门**（C13 residual ④ 先例）—— `specs/ability-system/spec.md:31` 的 Scenario 验证指向漏项（可执行验证在 `tasks.md:24` 4.2），本轮不改四件套正文以免指纹失配；④ **归口登记、不改正文** —— `design.md` / `proposal.md` / `spec.md` / `tasks.md` 把 `TARGET_FLAG_ALIASES` 的 key 称「别名目标词」，实测右值才是归一目标且不在本机 27 词内，实施期由 `content-owner` 核（已核：规范词表右值在词表内、别名 key 不当规范词），改正文会触发规格解锁。
- **Debian13 VM 全量验收**：`cargo test --workspace --no-fail-fast` `TEST_EXIT=0` / `FAILED_COUNT=0`；`cargo test -p w3-core --test determinism -- --nocapture` 35 passed；`cargo fmt --all` 后 `cargo fmt --all -- --check` `FMT_CHECK_EXIT=0`；`python3 tools/scripts/check_code_budget.py` `Code budget OK: files=368 over_limit_files=0 over_limit_functions=0`；`python3 tools/scripts/check_porting_docs.py` `files=24 violations=0 selftest=ok`；`cargo run -p w3-core --example golden_hash` 两次实跑同为 `final_hash=0xaf2ac97d2437a5dc schema=golden-hash/1`；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24（`crates/w3-core/src/snapshot.rs:205-206`、`crates/w3-net/src/packet.rs:105`），不 bump、四处同步不变。本机只读 `check_encoding.py` 1136 文件 / `check_source_conventions.py` / `openspec validate --specs` 59 passed / 三个结构校验 True；统一聚合 `verify_all.py` 含 cargo 项按 VM 纪律不重跑，由分项门禁（VM）与三个结构校验（本机只读）覆盖（VM 无 `.git` 导致 `check_encoding.py` / `check_source_conventions.py` 在 VM 内 `git ls-files` 返回 128，故这两项在本机只读执行，C12/C13 先例）。
- **golden hash 口径如实订正**：`compute_defs_hash` 的 `write_u64(level.targs_mask)` 布局不变但取值按规范词变化，注入真值时 `defs_hash` / `content_hash` 随内容身份变化由专项 `defs_hash_follows_canonical_targs_mask_and_versions_stay_24` 证明（ADR 0004）；固定 17 条命令脚本为中性夹具、未注入 `targs` 真值，故 golden hash 按新实现两次实跑**仍同为 `0xaf2ac97d2437a5dc`**。如实登记为「按新实现两次实跑复核同值」，**不冒充「逐字节不变」也不冒充「已换值」**；C15 纪要 C5 的「C14 已按 C2 先例如实重取」按此口径理解。
- **专项回归**：`crates/w3-core/tests/ability_target_flags_canonical.rs` 11 项（5 组旧 FNV 碰撞组跨类别反例元断言、规范词表与 content 逐词稳定位一致、词面全集 / 别名归一、KIND / ALLEGIANCE 判据分项、两消费点同源、R1.4 建筑不可移动、`defs_hash` 随规范 `targs_mask` 变化与三版本号仍 24、双实例逐帧哈希 / 快照一致、中性夹具逐字节回落）与 `crates/w3-content` 7 项（规范词表无碰撞、别名归一、27 本机词面逐个稳定位、未知词跳过、旧碰撞组消除、位或组合、空串中性）；`w3-app/tests/ability_catalog_injection.rs` 合成 fixture 的 `alpha,beta` 改为规范词 `air,ground` / `ground`。
- **形态① A-B 改坏验红**（VM，刻意改坏被测代码、非只换夹具）：① 把 `crates/w3-content/src/targs_words.rs::canon_targs_word()` 的别名归一改为恒返回原词，`w3-core`/`w3-content` 的 `targs_aliases_point_to_canon_words_and_normalize` 与 `targs_mask_maps_every_local_word_to_its_stable_bit` 报 `FAILED`（`6 passed; 2 failed`）；② 把 `crates/w3-core/src/ability_targeting.rs::targs_word_bit()` 改为恒返回 1，`ability_target_flags_canonical` 9 项报 `FAILED`（`2 passed; 9 failed`）；③ 把 `allows()` 的「无 allegiance 词恒放行」改为恒真，`allegiance_criteria_hit_and_refute_after_c14` / `both_consumption_points_share_stable_bit_criterion` / `five_legacy_collision_groups_never_cross_trigger_allegiance` 报 `FAILED`（`8 passed; 3 failed`）。三次恢复后专项 `11 passed; 0 failed`，`ability_targeting.rs` 与备份 md5 一致。输出留档 VM `/tmp/c14_ab1.log` / `c14_ab2.log` / `c14_ab3b.log` / `c14_ab3_restore.log` / `c14_test.log` / `c14_det.log` 与本纪要；按 VM 纪律不入库、本机只读无法打开核验，清单 10① 采信纪要转述，如实登记不作 blocker。
- **如实登记**：稳定词表 / 别名表按 C9 先例不进 `compute_defs_hash`（已知限制）、`resistant` / `ancient` / `sapper` / `neutralPassive` 无权威字段用最近判据、上游 `world.ts:23116` 自建 Set 绕过别名归一属自身不一致（本项目禁第二套口径），均属 [取舍]；不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过。代码门 `critic` 全清单复核结论：**0 blocker / 4 residual、可放行**（只读复核 `8af5be2..7f8058c` 全部 29 文件 diff 与 commit 内容一致、工作树干净）。通过项：确定性契约（仅 content 4 / core 2 / app tests 1 文件改动、无 `f64` / `HashMap` / 墙钟 / 独立随机源，`compute_defs_hash` 布局不变、三版本号仍 24、四处同步 / `EffectKind` 码表 / proto 未动、静态表按 C9 先例不进 `compute_defs_hash`、中性夹具逐字节回落 C13 链）、调用链唯一性（`targs_mask()` → `inject.rs:232` → `write_u64(level.targs_mask)`，`admits`/`allows` 唯一经 `target_admitted()` → `admitted_target()` → 四处消费点，无第二套口径、R1.4 `movable_selection` 不动）、词表同表同序（content 29 词与 core 逐词一致、19 组别名右值全在词表内、`ally` 归一 `allies`、5 组跨类别反例元断言）、反向验证（三次 A-B 真实 `FAILED` 输出与恢复后 11 passed、源码 md5 与备份一致）、编码 / 资产 / 法律 / git 权限、规格与门禁结构校验、参考对照两层标记与规则文档同步真实性、状态仍「部分落地」不升级。residual：① **规格正文与实测 golden hash 口径冲突**（`specs/ability-system/spec.md:24-27`、`design.md:17`、`tasks.md:28`、`targs_words.rs:16-17`、`ability_targeting.rs:23` 写「MUST NOT 沿用 C13 的 `0xaf2ac97d2437a5dc`」，而实测两次实跑仍同值，本纪要与 `WC3-MELEE-RULES.md` §15 / 附录 R6 已就地订正为「按新实现两次实跑复核同值」）；四件套指纹已锁定、改正文须重走规格门，故归归档刷新就地订正，C15 apply 前先订正其 design / 纪要前提与源码 rustdoc，本批不改四件套正文；② **C15 design 固定提交锚错位**（`openspec/changes/ability-wave-field-settlement/design.md:24` 把 WarsmashModEngine 标 `UPSTREAM.md:13`，实际 `:13` 是 `rts_kernel_cs`、`:14` 才是 WarsmashModEngine），C15 未 apply、无 AGPLv3 完整实现入库，归 C15 收尾 / 归档刷新订正、不作 blocker；③ **A-B 日志无法本机打开核验**（清单 10①）按 VM 纪律不入库、形态①反例元断言实际可读且可失败，满足 §5 二选一，如实登记不作 blocker；④ **轻量数值口径不一致**（`WC3-MELEE-RULES.md` §15 C14 行记 `check_encoding.py` 1128 文件、本纪要为 1136），归归档刷新统一。无建议放宽确定性或资产约束项。
