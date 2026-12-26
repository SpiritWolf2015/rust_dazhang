# 决策纪要 — `ability-semantics-anchor-reconciliation`

> 取料纪律：基于仓库 artifacts 与本机只读核实回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | C8 `critic` 代码门 2 blocker + 4 residual（只读复核报告，2026-12-26） | 本会话 `critic-1` 结果；C8 归档 `2026-12-26-ability-semantics-completion` |
| C2 | 固定提交实测：`SpellApi` `:36`、`d()` `:870`、`waveSchedule` `:1054`、`SPELL_HANDLERS` `:1696`；块内 219 命中 / 216 唯一，`kind`/`opts`/`rank` 为伪键，真 code 键 213；`d(lvl,i)` 首索引分布 0×173 / 1×24 / 2×11 / 4×3 / 5×2、40 个非 0 | `git show f66d2830:src/sim/spells.ts`（只读抽取脚本产出，逐条可复核）；固定提交锚 `docs/references/UPSTREAM.md:15` |
| C3 | 工作树 HEAD `2c779812` 行号与固定提交差 +298/-101 行；口径差按既有登记处理 | `docs/references/UPSTREAM.md:38` |
| C4 | `semantic_effects` 未钳位、静态表不进 `compute_defs_hash` | `crates/w3-core/src/ability_semantics.rs:276`、`crates/w3-core/src/gameplay.rs:522` |
| C5 | 指纹与规格门机械校验口径 | `tools/scripts/verify_all.py:175-199,203-248`；指纹 `b79fd2ddaa3248f8c6f7ff8644420c30572c6280887a5b238ee80342822c6c13` |

## 拍板决策（含被否备选与理由）

- **P1 数据源统一为固定提交 `f66d2830`**（D1）。被否：把固定提交锚改成工作树 HEAD（破坏矩阵 T7「固定提交逐锚可复核」契约）；工作树口径差按 `UPSTREAM.md:38` 登记 `[待核]`（提交口径差），不写死任一为已核。
- **P2 只取 213 个真 code 键**，显式排除 `kind` / `opts` / `rank` 伪键（D2）。被否：保留 216 条并在消费点过滤（把伪键写进权威表、断言固化错误）。
- **P3 钳位在 `semantic_effects()` 内**（D3），超范围回落末级而非零值。被否：在 `resolve_effects` 分散钳位（测试无法直接对纯函数验红）。
- **P4 静态表不进定义哈希如实登记为已知限制**（D4），不冒充 ADR 0004 已覆盖。被否：把表塞进 `FrozenDefinitions`（改定义哈希布局、触发版本号 bump 与四处同步，超出收口范围）。
- **P5 不改已归档 C8 快照**，按 `CODEBUDDY.md §9` 与历期「归档历史件残留措辞由后续独立 change 收口」先例用本 change 收口。

## 被否方向台账

- 复制 `openwar3` TypeScript 源文件进 `crates/`：被否，MIT 与 GPLv3 单向兼容但按 ADR 0001 2026-12-26 复核记录只用 Rust 重写等价逻辑、不复制源文件、不引入依赖 / 子模块，`NOTICE.md` 登记。
- 把 `WarsmashModEngine`（AGPLv3）代码复制进仓库：被否，只读语义参考、复核点不放宽。
- 把 openwar3 结论当 WC3 玩法 / 数值 / 规则事实来源：被否，`UPSTREAM.md` T7 边界，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威。
- 以 CPU 回归代签真窗口人工验收：被否，`CODEBUDDY.md §10` 人工独占与附录三态判定。

## 参考对照记录（CODEBUDDY.md §9 串联）

- 「一次参考对照」：`reference-researcher` 按 `UPSTREAM.md` 矩阵 T7 的对照结论落 `design.md`「## 参考项目对照」，逐锚复用 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md`（均按固定提交就地订正）。
- 「一次考古对照」：`openwar3-archaeologist` 结论已在 01 篇落盘，本 change 不新增考古报告文件、不虚构报告。
- 「代码门」：C8 `critic` 报告 2 blocker + 4 residual 为本 change 的输入；本 change 收口后由 `critic` 清单第 12 / 13 / 14 项复核参考对照、规则文档同步与考古锚边界。

## 待确认项

- 逐 code 条件逻辑（半额 / 反向 / 多波 / 弹射衰减）、`AbilityMetaData.slk` 的 `useSpecific` 字段语义、AI 施法决策归后续独立 change 规格门拍板；不冒充已逐项对齐。
- 静态表不进 `content_hash` 导致两端静态表不同无法显式拒绝，属已知限制（D4），不冒充 ADR 0004 已覆盖。
- 真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；不拿沉默当授权。

## 规则文档同步

- **结论：需要同步，apply 收尾按 §14 第 5 条执行。** 本 change 属玩法 change（`design.md` 引用 `R6` / `R7.6` / `S3` / `S4`），MUST 在 `WC3-MELEE-RULES.md` 附录 R6 技能独立行末列就地追加结论、§15 追加一行，并同步 `docs/decisions/0002-determinism.md` 复核记录（含粗体破损修复与静态表已知限制）与 `docs/roadmap/1.0-gameplay-milestones.md` §8。
- 内容口径：如实登记「213 个真 code 键、固定提交锚全部订正、等级索引钳位已修、静态表不进定义哈希属已知限制」；实现状态仍按附录三态判定为「部分落地」、不升级；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」。不改任何 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。

## 移植文档同步

- token `openwar3`：就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚（固定提交行号）、覆盖数 213、槽位分布与 `[已核]` 结论；索引 `updated: 2026-12-26`、`reports/00-索引.md` 追加第 15 条；`docs/INDEX.md` 分层索引篇目数不变。

## 规格门

- status: approved
- fingerprint: b79fd2ddaa3248f8c6f7ff8644420c30572c6280887a5b238ee80342822c6c13
- approved_by: 用户（2026-12-26 拍板「按 openwar3 实现逻辑用 Rust 实现」与「后续批次按 OpenSpec 流程」，本会话「继续实施 change」放行代码门收口）
- date: 2026-12-26

## 验证记录（apply 收尾）

- Debian13 VM：`cargo test -p w3-app --test ability_semantics_dispatch` 8 passed（213 条唯一性 / 40 非 0 槽位 / `kind`·`opts`·`rank` 伪键排除 / 越界钳位 / `AAns` 槽位 5 / `AHwe` `requestSummon` 语义 / `code_id` 一致性）；`cargo fmt --all -- --check` 通过、golden hash `0xaf2ac97d2437a5dc` 不变、三版本号仍 24。
- 形态① A-B（改坏被测代码、非只换夹具）：在 VM 把 `crates/w3-core/src/ability_semantics.rs` 的 `def.levels.get(level_index.min(last))` 改回 `def.levels.get(level_index)`，`cargo test -p w3-app --test ability_semantics_dispatch semantic_effects_clamp_out_of_range_level_index` 输出 `FAILED. 0 passed; 1 failed`（`reason=out_of_range_index_clamps_to_last_level`）；恢复文件后全量专项 `test result: ok. 8 passed; 0 failed`。输出留档 `/tmp/as_backup.rs` 与本纪要。
- 本机只读门禁：`check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_porting_docs.py`（`files=24 violations=0`）/ 资产扫描 / 规格门 / 规则文档同步均通过。
- 全量 `cargo test --workspace --no-fail-fast`：`EXIT=0`、136 组 ok / 0 failed（`/tmp/c9_final.log`），`cargo fmt --all -- --check` 通过、golden hash `0xaf2ac97d2437a5dc` 不变。过程记录：首次干净全量因本机未格式化文件覆盖 VM 导致 `cargo fmt --all -- --check` 短路（`EXIT=1`），在 VM 格式化并把结果同步回本机后复跑通过，不冒充一次通过。
