# 决策纪要 — `ability-semantics-registry`

> 取料纪律：基于仓库 artifacts 与本机只读核实回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | openwar3 口径：MIT、`README.md:48`「Original code, no copyrighted assets」、`.gitignore:6-14` 只排除暴雪资产文件 | `C:/open_rts/openwar3/LICENSE:1-3`、`README.md:48`、`.gitignore:6-14`（只读核实，锚见 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` §9） |
| C2 | 322 个 rawcode 分派键 / 216 个 `SPELL_HANDLERS` / AI 逻辑入库，数值运行时读本机表 | `src/data/abilities.ts:680,1655,1850`、`src/sim/spells.ts:1814,38`、`src/ai/casting.ts:542,663` |
| C3 | 用户 2026-12-26 拍板放宽 ADR 0001 与「按 openwar3 实现逻辑用 Rust 实现」；随后指正流程 / 文档缺失 | `docs/decisions/0001-license.md` 2026-12-26 复核记录、`WC3-MELEE-RULES.md` §15 同日行、本会话用户消息 |
| C4 | 已落地提交锚 | `2d907c6`（权威层）、`a37d3e0`（第一批实现） |
| C5 | 四件套指纹与规格门机械校验口径 | `tools/scripts/verify_all.py:175-199,203-248`；指纹 `5ae01ac1a4618fbb000b563acf0a54a5953a7ba73b19a06d1ec026ee5a833415` |

## 拍板决策（含被否备选与理由）

- **P1 按 `openwar3` 口径收窄 ADR 0001 零资产定义**（用户 2026-12-26 拍板）：只排除暴雪资产文件与导出数据目录；引擎自研逻辑代码中的 rawcode 分派键 / 行为语义表属 Original code 可入库；数值真值仍运行时读本机导出表（ADR 0004 不变）。被否：继续按旧口径把 rawcode 当 MPQ 派生名称禁止入库（导致技能语义只能结构派生、业务功能残次）。
- **P2 按 openwar3 实现逻辑用 Rust 重写、不复制 TypeScript 源文件**，MIT 与 GPLv3 单向兼容、`NOTICE.md` 登记来源与许可证。被否：直接复制 TS 源文件进 `crates/`（触发 ADR 0001 复核点补充条款）。
- **P3 追溯补规格、不改写已落地代码**（锚：M1 `2026-12-19-m1-fnv-ability-catalog` 先例）。被否：回滚 `a37d3e0` 再按 change 重做（破坏确定性基线、无收益）。
- **P4 后续批次 MUST 按 OpenSpec 流程新建 change**（用户本会话指正「没有新建 change 按照 openspec 流程来写代码」）。被否：继续按「1.0 迭代砍流程」口径直接落盘。

## 被否方向台账

- 把 `WarsmashModEngine`（AGPLv3）代码复制进仓库：被否，只读语义参考、复核点不放宽。
- 把 openwar3 的 README / docs 实测与自述结论当 WC3 玩法 / 数值 / 规则事实来源：被否，`UPSTREAM.md:46,92` T7 边界，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威。
- 以 CPU 回归 / 离屏结果代签真窗口人工验收：被否，`CODEBUDDY.md §10` 人工独占与附录三态判定。

## 参考对照记录（CODEBUDDY.md §9 串联）

- 「一次参考对照」：`reference-researcher` 按 `UPSTREAM.md` 矩阵 T7 的对照结论落 `design.md`「## 参考项目对照」与 `docs/porting/openwar3/details/01-技能语义注册表与分派.md`（`openwar3-archaeologist` 只读考古结论由 `port-doc-syncer` 按九段结构落盘）。
- 「移植文档同步」：`docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 作本项目源码分析与十维并列对照，`comparison/00-索引.md` / `reports/00-索引.md` 第 13 条 / `docs/INDEX.md` 逐文件表 / `docs/porting/00-索引.md` token 映射同步；`tools/scripts/check_porting_docs.py` 复验 `files=24 violations=0 selftest=ok`。
- `critic` 清单第 12 / 14 项复核参考对照与考古锚边界；本 change 为追溯补规格，代码门结论以 VM 全量验收 136 组 ok / `determinism` 35 passed / 各门禁通过为准。

## 待确认项

- 语义表 157 / 216 个 handler code、数值槽位统一 DataA、等级取首级、逐 code 条件逻辑（圣光对亡灵半额、暴风雪多波、闪电链衰减等）未补齐，归后续独立 change 规格门拍板；不冒充逐项对齐。
- 真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。

## 规则文档同步

- **结论：需要同步，已完成。** 本 change 属玩法 change（`design.md` 引用 `R6` / `R7.6` / `S3` / `S4`），按 §14 第 5 条与 `CODEBUDDY.md §9` 在 `WC3-MELEE-RULES.md` §15 追加同日拍板行与第一批实施行、附录 R6 / R7 行末列就地更新；同步 `docs/decisions/0002-determinism.md` 复核记录、`docs/roadmap/1.0-gameplay-milestones.md` §8、`docs/INDEX.md`、`UPSTREAM.md`、`NOTICE.md`、`CODEBUDDY.md §6 / §9`。
- 内容口径：如实登记「第一批已解决数值恒 0 / Data 列全当伤害 / 等级真值未消费 / 召唤复制施法者四项差距，但 157 / 216 code、槽位、等级、逐 code 条件逻辑属后续批次」；实现状态仍按附录三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。

## 移植文档同步

- token `openwar3`：新增 `docs/porting/openwar3/00-索引.md` 与 `details/01-技能语义注册表与分派.md`（九段结构、front matter、`openwar3/...:行号` 实测锚、`[已核]` / `[取舍]` 标记；源码可核项一律自查升 `[已核]`，不挂待核）；本项目侧对照落 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md`；最近索引 `openwar3/00-索引.md` / `comparison/00-索引.md` / `reports/00-索引.md` 第 13 条与总入口 `00-索引.md` 已登记，`docs/INDEX.md` 分层索引逐文件表同步。

## 规格门

- status: approved
- fingerprint: 5ae01ac1a4618fbb000b563acf0a54a5953a7ba73b19a06d1ec026ee5a833415
- approved_by: 用户（2026-12-26 拍板「按 openwar3 实现逻辑用 Rust 实现」并指正流程 / 文档缺失，批准本 change 追溯补规格与后续批次走 OpenSpec 流程）
- date: 2026-12-26

## 验证记录（apply 收尾）

- Debian13 VM：`cargo test --workspace --no-fail-fast` 136 组 ok / 0 failed、`cargo test -p w3-core --test determinism` 35 passed、`cargo fmt --all -- --check`、golden hash `0xaf2ac97d2437a5dc` 不变、三版本号仍 24。
- 本机只读门禁：`check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_porting_docs.py`（`files=24 violations=0`）/ 资产扫描 / 规格门 / 规则文档同步均通过。
