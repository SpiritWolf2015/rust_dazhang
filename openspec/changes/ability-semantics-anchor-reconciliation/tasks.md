# Tasks

> 代码门收口批次（C9）。用户 2026-12-26 拍板「按 openwar3 实现逻辑用 Rust 实现」与「后续批次按 OpenSpec 流程」；本 change 收口 C8 `critic` 代码门 2 blocker + 4 residual，不改已归档 C8 快照。业务规则引用 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` 与 `S3` / `S4`，1.0 范围 S1–S6 不变。编译 / 测试 / 格式化一律在 Debian13 VM 执行。

## 1. 参考对照与规格

- [x] 1.1 用 `git show f66d2830:src/sim/spells.ts` 复核固定提交锚（`:36,870,1054,1696`）、213 个真 code 键与 `d()` 槽位分布，对照结论落 `design.md`「## 参考项目对照」。验证：`openspec validate ability-semantics-anchor-reconciliation --strict` 通过。

## 2. 表重生成与钳位修复

- [x] 2.1 按固定提交重生成 `crates/w3-core/src/ability_semantics.rs` 的 `ABILITY_SEMANTICS`（213 条、排除 `kind` / `opts` / `rank` 伪键、`value_slot` 按首次 `d(lvl,i)` 索引），并给 `semantic_effects()` 增加 `level_index` 钳到 `def.levels.len()-1`。验证：`cargo check --workspace` 通过、无 warning；`check_code_budget.py` 不超阈值。
- [x] 2.2 专项回归断言改为 213 条 / 40 非 0 槽位 / 伪键不存在，补等级索引越界钳位用例；形态①用「刻意改坏被测钳位代码再恢复」的 A-B 对照并保留命令输出。验证：新增 ≥6 项通过，`decision-memo.md` 登记 A-B 输出。
- [x] 2.3 Debian13 VM 全量验收：`cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism`、`cargo fmt --all -- --check`、`check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_porting_docs.py`；复核 golden hash `0xaf2ac97d2437a5dc` 与三版本号仍 24。验证：VM 全绿。

## 3. 文档与规格同步

- [x] 3.1 就地订正 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的全部锚为固定提交实测行号、覆盖数 213、槽位分布与 `[已核]` 结论；索引 `updated: 2026-12-26`、`reports/00-索引.md` 追加第 15 条。验证：`check_porting_docs.py` `violations=0`。
- [x] 3.2 在 `decision-memo.md` 的「## 规则文档同步」小节给出结论，按 §14 第 5 条同步规则文档 §15 / 附录 R6 行末列、ADR 0002 复核记录（含粗体破损修复与静态表已知限制）、里程碑 §8。验证：`openspec validate --specs`、`check_encoding.py` 通过。
- [x] 3.3 归档前核对资产与法律边界：`git ls-files` 无暴雪资产 / MPQ 派生数值真值表 / 导出数据目录入库。验证：资产扫描通过（CI 双平台与真窗口人工验收归人工或 VM、不标通过）。

## Workflow follow-up

- 归档时把 ADDED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
