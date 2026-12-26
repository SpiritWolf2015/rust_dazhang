# 决策纪要 — `ability-area-wave-targeting`

> 取料纪律：基于仓库 artifacts 与本会话只读调研回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | C12 收尾把「共享 helper / 运行时 `ctx` / `SpellApi` 状态依赖 / `lvl.area` / `def.code` 分支等静态不可抽取部分」登记为后续独立 change，并提示「新增权威状态字段 MUST 四处同步并按 ADR 0002 bump 三版本号」 | `openspec/changes/archive/2026-12-26-ability-residual-truth-and-ai-priority/design.md`、`docs/porting/openwar3/details/01-技能语义注册表与分派.md` §8「迁移提示」 |
| C2 | `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` §7 登记「同 base code 多 alias 在 `build_ability_behaviors` 里 `out.insert(code, mask)` 会覆盖，需后续按 alias 细分」与「静态表不进 `compute_defs_hash` 属已知限制」 | `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` §7 |
| C3 | `AbilityLevelDef { area_raw, range_raw, cast_frames, duration_frames, hero_duration_frames, data[9], data_fixed[9], targs_mask, ... }` 仅在注入层写入、w3-core 内核零消费；`EffectDef { kind, amount, duration_frames }`；`ZoneState { radius_raw, remaining, beneficiaries, ... }` / `ChainState` 为既有权威运行态 | `crates/w3-core/src/gameplay.rs:319-323,353-368`、`crates/w3-app/src/inject.rs:228-232`、`crates/w3-core/src/ability_system.rs:1024-1034,1072-1079`、`crates/w3-core/src/sim_match_combat.rs:718` |
| C4 | `targs_mask` 由 FNV-1a 64 位词哈希折叠 `1 << (hash % 64)` 派生（零词表、不保留明文）；`FactionUnitRole { slot, is_building, uprootable, is_worker, is_undead }` 与权威单位 `owner` 已在内核内 | `crates/w3-content/src/definitions.rs:1675-1692`、`crates/w3-core/src/faction_neutral.rs:224-237`、`crates/w3-core/src/sim_match_combat.rs:988` 起 |
| C5 | 既有静态表：`CODE_ACTION_SLOTS`（117 code / 243 条）、`ABILITY_SEMANTICS`（213 真 code）、C10 `CONDITIONAL_RULES`（6 条，`ConditionalRule::Wave` 在 `ability_conditional.rs:137-147`）；`compute_defs_hash` 布局不因静态表变化 | `crates/w3-core/src/ability_code_semantics.rs:30`、`crates/w3-core/src/ability_semantics.rs:43`、`crates/w3-core/src/ability_conditional.rs:60,137-147`、`crates/w3-core/src/gameplay.rs:529` |
| C6 | 三版本号当前 24、不 bump；四处同步契约与 golden hash `0xaf2ac97d2437a5dc` 为 C12 链既有基线 | `crates/w3-core/src/snapshot.rs:201-211`、`openspec/changes/archive/2026-12-26-ability-residual-truth-and-ai-priority/decision-memo.md`「## 验证记录（apply 收尾）」 |
| C7 | 固定提交实测上游实现结构逐锚（`spells.ts` / `world.ts` / `sim/targeting.ts` / `data/abilities.ts` / `data/objectData.ts`），两层标记：上游实现结构 `[已核]`，语义权威性按 `UPSTREAM.md:106` 不以 openwar3 作 T3/T4/T5 主参考 | 本会话 `reference-researcher`「参考对照报告」与 `openwar3-archaeologist` 考古对照报告（`git show f66d2830:<path>` 逐锚）；`docs/references/UPSTREAM.md:15,106`；结论落 `design.md`「## 参考项目对照」 |
| C8 | 规格门机械校验与四件套指纹口径（proposal / design / specs / tasks，tasks 复选框归一化） | `tools/scripts/verify_all.py:175-199,203-248` |

## 拍板决策（含被否备选与理由）

- **P1 用独立 OpenSpec change 放行 C13**（用户 2026-12-26 本会话「继续按照 opnewar3 业务逻辑源码用 rust 完整实现技能业务逻辑」放行，延续 C8–C12 已确立的「后续批次走独立 OpenSpec change + 规格门」模式）。被否：按 1.0 砍流程口径直接落盘（`openspec/changes/archive/2026-12-26-ability-residual-truth-and-ai-priority/decision-memo.md` P1 与 `feedback_speed_scope`）。

## 被否方向台账

> 台账口径：本台账只记跨批承重否决；`design.md` D1–D4 的「Alternatives considered / 被否」承载逐决策逐条被否方向，清单 10② 按此处索引可追溯。下列 D1④ / D2①–④ / D4② 为就地补登，不改四件套正文语义、不触发指纹失配。

- `design.md` D1④ 保持 `constants.point_radius_raw` 不动：被否，内核继续零消费、本批无收益。
- `design.md` D2① 照搬上游 `def.targetFlags` 明文词表 `Set`：被否，违反 content 层零明文词表与 ADR 0004 / ADR 0001 零资产口径。
- `design.md` D2② 新增定义层可注入目标允许表：被否，改 `compute_defs_hash` 布局、触发内容身份重算。
- `design.md` D2③ 各效果分支各自 ad-hoc 过滤：被否，判据分叉、SRP / 调用链唯一性风险、双实例哈希不一致。
- `design.md` D2④ 运行时字符串哈希反查词面：被否，`targs_mask` 有碰撞不可按词反查且引入运行时开销。
- `design.md` D4② 在 Windows 本机跑编译 / 门禁：被否，`feedback_dev_only_in_debian13_vm`，日常开发只在 Debian13 VM。
- 复制 `openwar3` TypeScript 源文件进 `crates/`：被否，ADR 0001 2026-12-26 复核记录只允许用 Rust 重写等价逻辑、不复制源文件、不引入依赖 / 子模块，`NOTICE.md` 登记来源与许可证。
- 把 `WarsmashModEngine`（AGPLv3）代码复制进仓库：被否，只读语义参考、复核点不放宽。
- 把 openwar3 结论当 WC3 玩法 / 数值 / 格式 / 规则事实来源：被否，`UPSTREAM.md:106` 与矩阵 T7 边界，业务规则唯一权威仍是 `WC3-MELEE-RULES.md`。
- 新增权威运行态字段或改 `compute_defs_hash` 布局来承载区域 / 波次 / 目标允许：被否，C1 已提示会触发三版本号 bump 与四处同步，本批零新增权威运行态字段。
- 升级 JASS VM / 引 `f64` 秒制 / 独立随机源 / `war3map.w3a` 覆盖：被否，用户「不升级 JASS VM」拍板与 ADR 0002 / ADR 0004 硬门禁。
- 以 CPU 回归代签真窗口人工验收：被否，`CODEBUDDY.md §10` 人工独占与附录三态判定。

## 待确认项（如实标注，不冒充已拍板）

- **D1–D3 的详细方案取舍**（`ZoneState.radius_raw` 承载 `lvl.area`、波次折 `EffectDef.duration_frames` / `remaining` / `beneficiaries`、编译期 FNV 词面稳定位表、按 `code_id` 稳定序追加规则组、`targs_mask` 碰撞不可按词反查登记 `[取舍]`）属本会话调研已定与 AI 归纳，**无独立用户拍板逐项记载**；待 `critic` 规格门报告复核四件套一致性后由用户拍板，不拿沉默当授权。
- **参考缺口**：五个参考项目对「定义层区域真值如何守内容身份、区域 / 多波运行态如何守 ADR 0002 四处同步」无同口径答案，按 ADR 0002 由本项目既有契约决定；`docs/porting/**` 已登记「同 base code 多 alias 覆盖」与「静态表不进 `compute_defs_hash`」为已知限制，本批按 C9 先例承接、不臆造补法，如需改变该先例回到人拍板。
- `UPSTREAM.md:15` 本机路径为 `.lnk` 快捷方式（真实 checkout `E:/learn/projects/ts/openwar3`）、工作树 HEAD `2c779812` 与固定提交 `f66d2830` 口径差：沿用既有 `[待核]` 登记、归 `docs-owner` 核定，本 change 不改权威矩阵；固定提交锚以该 checkout 的 `git show f66d2830:<path>` 实测。
- 真窗口人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。
- 实现状态仍按 `WC3-MELEE-RULES.md` 附录三态判定「部分落地」、不升级；不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- **结论：需要同步，apply 收尾按 `WC3-MELEE-RULES.md §14` 第 5 条执行。** 本 change 属玩法 change（规则编号全集见 `tasks.md:3` 与 `specs/ability-system/spec.md`：`R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`），MUST 在附录「规则 → 实现覆盖对照」R6 / R12 行末列就地追加结论、§15 追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「`lvl.area` / `range_raw` 与多波字段调度承接、KIND / ALLEGIANCE 目标允许判据、`def.code` 分支与共享 handler 形状的静态表承接」；实现状态仍按附录三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。
- **apply 收尾已执行**：`WC3-MELEE-RULES.md` §15 追加 C13 行、附录 R6 技能独立行与 R12 行末列就地追加结论，`docs/decisions/0002-determinism.md` 追加 C13 复核记录（历期体例只追加），`docs/roadmap/1.0-gameplay-milestones.md` §8 追加 C13 进度行；内容含三项实现、零新增权威运行态字段、三版本号仍 24、golden hash `0xaf2ac97d2437a5dc` 两次实跑不变、专项 12 项与三次 A-B 验红、静态表不进 `compute_defs_hash` 等已知限制、三态仍「部分落地」不升级、真窗口 / CI 双平台一律「待人工 / 待 VM」不标通过。`python tools/scripts/check_encoding.py` 1122 文件通过。

## 移植文档同步

- token `openwar3`：由 `port-doc-syncer` 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚（固定提交行号）与结论（区域 / 多波 / 目标允许 / 共享 handler 形状），四份索引 `updated` 与 `docs/porting/reports/00-索引.md` 追加条目；`docs/INDEX.md` 分层索引篇目数不变。
- 文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-26`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md`。归档前（tasks 全勾之后）由 `port-doc-syncer` 按 token 完成 details / 最近索引 / 对照表回写（就地更新、编号不重排），`python tools/scripts/check_porting_docs.py` `violations=0`，结论回填本小节。
- **apply 收尾已执行**：`port-doc-syncer` 按 token `openwar3` 就地更新 6 文件（01 篇 §1–§9 含新增 §5.6 与 §8 迁移提示订正、06 篇 §1–§7 就地订正 C12 剩余口径、四份索引与 `docs/porting/reports/00-索引.md` 第 19 条），把 D1 `lvl.area` / 多波、D2 KIND / ALLEGIANCE、D3 静态规则组结论与上游 / 本项目锚同步进知识库；`docs/INDEX.md` 分层索引篇目数不变；两层标记（上游实现结构 `[已核]` + 语义权威性按 `UPSTREAM.md:106` 不作主参考）与既有 docs-owner residual 归口如实登记、不新造待核。VM `python3 tools/scripts/check_porting_docs.py` → `files=24 violations=0 selftest=ok`。

## 规格门

- status: approved
- fingerprint: 211e8e013da54b6d41f8d7c7b1c0ed1d174a24cb74d626b01994ff4e8985b830
- approved_by: 用户（2026-12-26 本会话「继续按照 opnewar3 业务逻辑源码用 rust 完整实现技能业务逻辑」放行，延续 C8–C12 规格门先例）
- date: 2026-12-26
- reason: 按 C8–C12 先例已回填，`critic` 规格门报告复核四件套一致性（清单第 7 / 10 项）；结论「0 blocker / 4 residual、可放行」，4 条 residual 归口见「## 验证记录」规格门结论条。

## 验证记录（apply 收尾）

- **规格门结论（critic）**：`0 blocker / 4 residual、可放行`；四件套指纹 `211e8e01…8830` 不变、就地收敛不触发规格解锁。4 条 residual 归口：① **R1 本条收敛** —— `tasks.md` 1.1 / 1.2 勾选为 `[x]`（复选框归一化，C12 先例）、规格门 reason 改为「按 C8–C12 先例已回填、`critic` 规格门报告复核四件套一致性」并登记本结论；② **R2 本条补台账** —— 「## 被否方向台账」补登 `design.md` D1④ / D2①–④ / D4② 并声明台账只记跨批承重否决、逐条被否方向由 `design.md` alternatives 承载，使清单 10② 可追溯；③ **R3 会话内报告锚** —— `reference-researcher` / `openwar3-archaeologist` 报告只在会话内产出、不新建报告文件，以 `design.md`「## 参考项目对照」已落结论 + 抽查 `git show f66d2830:<path>` 代核，不臆造新锚、不改权威矩阵；④ **R4 `SNAPSHOT_VERSION` 活文档漂移** —— 归 `docs-owner` 核定、非本 change 引入，四件套按 `crates/w3-core/src/snapshot.rs:205` 代码现状写 24，不改动正文语义与指纹。
- **Debian13 VM 全量验收**：`cargo test --workspace --no-fail-fast` `TEST_EXIT=0` / `FAILED_COUNT=0`；`cargo test -p w3-core --test determinism -- --nocapture` 35 passed 两次实跑；`cargo fmt --all` 后 `cargo fmt --all -- --check` `FMT_CHECK_EXIT=0`；`python3 tools/scripts/check_code_budget.py` `Code budget OK: files=366 over_limit_files=0 over_limit_functions=0`（实施期 `sim_match_combat.rs::apply_ability_effect` 曾 `measured=209 limit=200` 由 `check_code_budget.py` 报红，以外置 `cast_truth()` 纯只读派生收口到 196 行、未改 `code_budget_baseline.json`）；`python3 tools/scripts/check_porting_docs.py` `files=24 violations=0 selftest=ok`；`cargo run -p w3-core --example golden_hash` 两次实跑同为 `final_hash=0xaf2ac97d2437a5dc schema=golden-hash/1`；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24（`crates/w3-core/src/snapshot.rs:205-206`、`crates/w3-net/src/packet.rs:105`），不 bump、四处同步不变。本机只读 `check_encoding.py` 1122 文件 / `check_source_conventions.py` 366 文件 / `openspec validate --specs` 59 passed / `check_commit_messages.py` 通过；统一聚合 `verify_all.py` 含 cargo 项按 VM 纪律不重跑，由分项门禁（VM）与三个结构校验（本机只读）覆盖。VM 无 `.git` 导致 `check_encoding.py` / `check_source_conventions.py` 在 VM 内 `git ls-files` 返回 128，故这两项在本机只读执行（C12 先例）。
- **专项回归 12 项**：`crates/w3-core/tests/ability_area_wave_targeting.rs` —— 区域半径真值生效与点目标优先、波数 / 波间隔整数帧调度、波次金额取 `level.data[slot]`、KIND 位与 ALLEGIANCE 位分别命中 / 不命中、两消费点判据一致、编译期词面位表与 `w3-content` 折叠口径逐词比对一致、建筑不可移动反例（R1.4）、静态规则组命中 / 未命中回落 C12 链、静态表不计入 `compute_defs_hash`、双实例逐帧哈希 / 快照一致、中性夹具逐字节回落。含形态①「测试内构造反例 + 元断言防退化」。
- **形态① A-B 改坏验红**（VM，刻意改坏被测代码、非只换夹具）：① 把 `declared_area_raw()` 的 `if level.area_raw > 0` 改成 `if false`，`area_radius_truth_activates_and_point_radius_wins` 报 `FAILED`、`11 passed; 1 failed`；② 把 `admits()` 的 `if mask == 0` 改成 `if true`，`buildings_never_gain_move_eligibility_r1_4` 与 `kind_words_admit_or_refute_targets` 报 `FAILED`、`10 passed; 2 failed`；③ 把 `area_wave_rule()` 的查表改成 `find(|_| false)`，`static_rules_are_ordered_gated_and_outside_defs_hash` 报 `FAILED`、`11 passed; 1 failed`。三次恢复后专项 `12 passed; 0 failed`。输出留档 VM `/tmp/c13_ab1.log` / `c13_ab2.log` / `c13_ab3.log` / `c13_ab_restore.log` / `c13_test.log` / `c13_det.log` / `c13_det2.log` 与本纪要；按 VM 纪律不入库、本机只读无法打开核验，清单 10① 采信纪要转述，如实登记不作 blocker。
- **如实登记**：静态表不进 `compute_defs_hash`（C9 先例）、`targs_mask` 碰撞不可按词反查、权威单位无 `is_flying` 字段用攻击类型码最近判据、`d(lvl,0,6)` 的 6 保底、同 base code 多 alias 覆盖细分、共享 helper / 运行时 `ctx` / `SpellApi` 状态依赖 / `api.rng()` 剩余固有盲区均属 [取舍] / 已知限制，不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过。代码门 `critic` 全清单复核结论：**0 blocker / 4 residual、可放行**（只读复核 `a2c021c` 全 diff 与 commit 内容一致、工作树干净）。通过项：确定性契约（仅 5 个 `crates/w3-core/src` 文件改动、无 `f64` / `HashMap` / 墙钟 / 独立随机源，权威态文件 / `compute_defs_hash` / `compute_state_hash` / 快照 / `first_difference()` / 恢复四处未动，三版本号仍 24、静态表按 C9 先例不进 `compute_defs_hash`、中性夹具逐字节回落）、调用链唯一性（`admitted_target()` 单一 helper、`cast_truth` / `cast_targs_mask` / `cast_level` 同源 `learned_level_at`、`zone_radius_raw()` 在 Zone / AreaDamage 两处同参、C10 六条规则优先未动、`.or_else` 仍为 C2 分派、R1.4 `movable_selection` 不动）、反向验证（三次 A-B 真实 `FAILED` 输出与双实例逐帧哈希 / 快照 / `first_difference()`）、编码 / 资产 / 法律 / git 权限、规格与门禁结构校验、参考对照两层标记与规则文档同步真实性、状态仍「部分落地」不升级。residual：① **跨类别位碰撞**（`ability_targeting.rs:55-108,117-167`）—— 29 个词面仅 22 个不同位、5 组跨类别碰撞（bit55 `air`/`self`、bit63 `allies`/`stru`、bit44 `mech`/`nonhero`/`notself`、bit13 `friend`/`neut`、bit0 `nonancient`/`player`），注入含 `self` / `allies` 的真值后 `admits` 的 Air / Structure 正判与 ALLOW-list 可能误触发；现有 [取舍] 只登记「碰撞不可按词反查」、未覆盖正向成员测试误判，专项无跨类别反例元断言，归后续 change 补并如实扩登记（各端重算一致、中性回落、双实例哈希不变，不放宽 ADR 0002、不升 blocker）；② **词面覆盖不全** —— 对照 `abilities.ts:60-67` 的 `vuln` / `invu` / `aliv` / `debr` / `terr` 及大写词面未入表、content 折叠不做 lowercase / alias，部分规则真值注入后静默不生效，由「不冒充 213 code 逐项对齐 / 部分落地」兜住，建议按本机合法导出表核词面全集再扩表；③ **VM 证据不可本机打开**（清单 10①）—— 三次 A-B `FAILED` 输出 / golden hash 两次 / determinism 35 passed / `cargo fmt --all -- --check` 留档 VM `/tmp/c13_*.log` 按 VM 纪律不入库、采信纪要转述，建议人工 push / CI 时在 VM 抽查一次留痕，按用户既定口径不作 blocker；④ **四件套行号锚漂移** —— `design.md` / delta spec 的 `sim_match_combat.rs:718,988 起` 实施后为 `:815,:1111`，规格锁定下就地改正文会触发指纹失配与重走规格门，归 docs-owner 于归档刷新（C12 先例 `b6882a1`）、本批不改。无建议放宽确定性或资产约束项。
