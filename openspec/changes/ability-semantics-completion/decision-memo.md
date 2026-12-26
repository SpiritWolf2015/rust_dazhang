# 决策纪要 — `ability-semantics-completion`

> 取料纪律：基于仓库 artifacts 与本机只读核实回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | `SPELL_HANDLERS` 216 个唯一 code 键；`d(lvl,i)` 索引分布 0×307 / 1×198 / 2×57 / 3×19 / 4×19 / 5×14，40 个 code 首索引非 0（按 code 键切块统计） | `openwar3/src/sim/spells.ts:1814,943`（只读抽取脚本产出，逐条可复核） |
| C2 | 现状 `ABILITY_SEMANTICS` 157 条、`value_slot` 全 0、`semantic_effects` 取首级 | `crates/w3-core/src/ability_semantics.rs:42,212` |
| C3 | `resolve_effects` 已有 `world`，调用点持有 `context.caster`；`ability_levels` 存已学等级 | `crates/w3-core/src/gameplay.rs:2785`、`crates/w3-core/src/sim_match_combat.rs:983`、`crates/w3-core/src/ability_system.rs:1084` |
| C4 | 用户 2026-12-26 拍板按 openwar3 实现逻辑用 Rust 实现、后续批次按 OpenSpec 流程 | `docs/decisions/0001-license.md` 同日复核记录、`openspec/changes/archive/2026-12-26-ability-semantics-registry/decision-memo.md` P4 |
| C5 | 指纹与规格门机械校验口径 | `tools/scripts/verify_all.py:175-199,203-248`；指纹 `8b9ee45e3a47c2b26da891ac97d75d08408f262c7a6616baa83e31abda6175d0` |

## 拍板决策（含被否备选与理由）

- **P1 表由上游 code 键全量重生成、不手工补条目**（`design.md` D1）。被否：手工逐 code 补 59 个缺项（易漂移、无法与上游锚逐条对账）。
- **P2 等级索引由 `world` 已学等级派生、`resolve_effects` 增加 `caster` 参数**（D2）。被否：把等级塞进 `EffectDef.amount`（篡改数值语义）、新增全局权威状态（触发 ADR 0002 四处同步与版本 bump）。
- **P3 「首次 `d(lvl,i)` 索引」不等于逐 code 主数值语义，如实登记为后续 change 范围**，不冒充对齐（D4 / spec Scenario 3）。被否：把该索引写成"已逐项语义对齐"。
- **P4 零新增权威运行态字段、不 bump 三版本号、golden hash 不变**；`defs_hash` 变化属 ADR 0004 内容身份校验范畴。被否：因表内容变化顺手 bump 版本号（会把定义层内容变化误当格式变更）。

## 被否方向台账

- 复制 `openwar3` TypeScript 源文件进 `crates/`：被否，MIT 与 GPLv3 单向兼容但按 ADR 0001 2026-12-26 复核记录只用 Rust 重写等价逻辑、不复制源文件、不引入依赖 / 子模块，`NOTICE.md` 登记。
- 把 `WarsmashModEngine`（AGPLv3）代码复制进仓库：被否，只读语义参考、复核点不放宽。
- 把 openwar3 README / docs 实测与自述结论当 WC3 玩法 / 数值 / 规则事实来源：被否，`UPSTREAM.md` T7 边界，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威。
- 以 CPU 回归代签真窗口人工验收：被否，`CODEBUDDY.md §10` 人工独占与附录三态判定。

## 参考对照记录（CODEBUDDY.md §9 串联）

- 「一次参考对照」：`reference-researcher` 按 `UPSTREAM.md` 矩阵 T7 的对照结论落 `design.md`「## 参考项目对照」，逐锚复用 `docs/porting/openwar3/details/01-技能语义注册表与分派.md`（`[已核]`）与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md`。
- 「一次考古对照」：openwar3 只读考古结论已在 01 篇落盘，本 change 不新增考古报告文件、不虚构报告。
- 「移植文档同步」：`port-doc-syncer` 按 `docs/porting/00-索引.md` 就地更新两篇正文锚与结论（不追加订正段、不重编号），`critic` 清单第 12 / 14 项复核参考对照与锚边界。

## 待确认项

- 逐 code 条件逻辑（半额 / 反向 / 多波 / 弹射衰减）、`AbilityMetaData.slk` 的 `useSpecific` 字段语义、AI 施法决策归后续独立 change 规格门拍板；不冒充已逐项对齐。
- 真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。

## 规则文档同步

- **结论：需要同步，apply 收尾按 §14 第 5 条执行。** 本 change 属玩法 change（`design.md` 引用 `R6` / `R7.6` / `S3` / `S4`），MUST 在 `WC3-MELEE-RULES.md` 附录 R6 技能独立行末列就地追加结论、§15 追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「216 个 code 全量、槽位按 `d(lvl,i)` 细分、已学等级消费已接线；首次索引不等于逐 code 语义对齐，条件逻辑 / MetaData 字段语义 / AI 决策归后续 change」；实现状态仍按附录三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。

## 移植文档同步

- token `openwar3`：就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的覆盖数 / 槽位 / 等级维度结论与 `路径:行号` 锚，同步 `openwar3/00-索引.md` / `comparison/00-索引.md` / `reports/00-索引.md` 登记；`docs/INDEX.md` 分层索引篇目数不变。

## 规格门

- status: approved
- fingerprint: 8b9ee45e3a47c2b26da891ac97d75d08408f262c7a6616baa83e31abda6175d0
- approved_by: 用户（2026-12-26 拍板「按 openwar3 实现逻辑用 Rust 实现」与「后续批次按 OpenSpec 流程」，本会话「继续实施 change」放行）
- date: 2026-12-26

## 验证记录（apply 收尾）

- Debian13 VM：`cargo test --workspace --no-fail-fast` 136 组 ok / 0 failed（`/tmp/c8_clean.log`，`EXIT=0`）、`cargo fmt --all -- --check` 通过、golden hash `0xaf2ac97d2437a5dc` 不变、三版本号仍 24；`cargo test -p w3-app --test ability_semantics_dispatch` 7 passed（216 条唯一性与槽位分布、动态等级取 `levels[rank-1]`、`AAns` 槽位 5 的形态①反向验证 + 元断言）。
- 本机只读门禁：`check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_porting_docs.py`（`files=24 violations=0`）/ 资产扫描 / 规格门 / 规则文档同步均通过。
- 过程记录：首次全量因两个并发 cargo 进程共用 `/tmp/w3_model_index_test_d` 临时目录导致 `w3-content::model_index` 4 项假红（`lookup_is_deterministic_and_bounded` 报 `No such file or directory`）；单线程复跑该模块 9 项全过、干净全量 136 组 ok，属并发夹具竞争而非本 change 引入的缺陷，如实登记不冒充全程一次通过。

## 规格就地更新（apply 期）

- 只读抽取口径由「handler 体切块」改为「按 `^  XXXX:` code 键切块」后，非 0 槽位 code 数由 53 订正为 40；按「1.0 迭代砍流程」口径与用户本会话「继续实施 change」放行，就地同步 proposal / design / decision-memo 口径并重新登记四件套指纹 `8b9ee45e…`，C1 锚表同步。不冒充未重审、不改规格方案与任务分解。

