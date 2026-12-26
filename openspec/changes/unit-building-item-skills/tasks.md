# Tasks

> 1.0 技能全量六棒的 C6（收口）。用户 2026-12-26 拍板「不升级 JASS VM、技能走 code 分派」与「按 C1→C6 连续实施」；本 change 只补余下分类收口判据、人工验收清单与规则文档，零内核实现改动。编译 / 测试 / 格式化一律在 Debian13 VM 执行。

## 1. 兵种 / 建筑 / 物品技能收口判据

- [x] 1.1 新增 `crates/w3-core/tests/unit_building_item_skills.rs`：按 `SYNTHETIC_ABILITY_CATALOG` 的 `Unit` / `Item` / `NeutralItem` 分类构造施法帧流，复用 `ability_common` 夹具。验证：`cargo test -p w3-core --test unit_building_item_skills` 通过。
- [x] 1.2 补双实例逐帧哈希 / 快照 / `first_difference` / 恢复一致、R7.6 道具效果走 `EffectDef` 组合的静态边界判据。验证：新增 ≥3 项通过。
- [x] 1.3 形态①反向验证：剔除道具条目、乱序提交的缺陷态断言必被检出 + 元断言，恢复后全绿。验证：`decision-memo.md` 登记命令输出。
- [x] 1.4 Debian13 VM 全量验收：`cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism`、`cargo fmt --all -- --check`、`check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py`；复核 golden hash 与 `0xaf2ac97d2437a5dc` 一致。验证：VM 全绿、三版本号仍 24。

## 2. 文档与规格同步

- [x] 2.1 在 `decision-memo.md` 的「## 规则文档同步」小节给出结论，并按 §14 第 5 条就地更新附录「规则 → 实现覆盖对照」R6 / R7 行末列与 §15 变更记录：如实登记「六棒 apply 已实施、CPU 回归全绿，真窗口 8.x 人工清单 / CI 双平台门禁 / 双平台 golden hash 比对仍待人工 / VM」，状态仍「部分落地」、不升级、不代签。验证：`openspec validate --specs`、`check_encoding.py` 通过。
- [x] 2.2 同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8（追加 C6 收口行）。验证：文档与代码现状一致。
- [x] 2.3 归档前核对资产与法律边界：`git ls-files` 无导出数据 / 四字符 rawcode / MPQ 派生数值入库。验证：资产扫描通过（CI 双平台与真窗口人工验收归人工或 VM、不标通过）。

## Workflow follow-up

- 归档时把 ADDED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
