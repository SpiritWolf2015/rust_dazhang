# Tasks

> 1.0 技能全量六棒的 C2。用户 2026-12-26 拍板「不升级 JASS VM、技能走 code 分派」与「按 C1→C6 连续实施」；本 change 只扩原语面，不消费语义码、不实现具名技能。编译 / 测试 / 格式化一律在 Debian13 VM（`/srv/rust_dazhang`）执行。

## 1. 效果码表扩展

- [x] 1.1 在 `crates/w3-core/src/gameplay.rs` 的 `EffectKind` 追加 8 种原语（`Dispel` / `AreaDamage` / `Wave` / `Reveal` / `SummonUnit` / `Resurrect` / `Autocast` / `Channel`），旧 13 变体与码 0–12 逐字节不动；同步 `effect_kind_code()` / `decode_effect_kind()`。验证：`cargo check -p w3-core` 通过、无 warning。
- [x] 1.2 同步 `crates/w3-core/src/ability_system.rs` 的 `BuffCategory::from_effect_kind()` 穷尽匹配，新增变体按类别映射且不改既有分类码。验证：`cargo test -p w3-core --lib` 通过。
- [x] 1.3 补码表回归：全效果码唯一且可往返、未知码显式拒绝、旧码不变、`BuffCategory` 覆盖全部 `EffectKind`；含元断言防恒真。验证：`crates/w3-core/src/gameplay_tests.rs` 新增 ≥3 项通过。

## 2. 行为原语与统一结算消费点

- [x] 2.1 在 `crates/w3-core/src/ability_system.rs` 追加 8 种 `BehaviorKind`、`BEHAVIOR_KIND_COUNT` 9→17、`ALL` / `code()` / `from_code()` / `effect_kind()` 同步；`BehaviorCatalog::synthetic()` 由 `ALL` 自动注册。验证：`cargo test -p w3-core --lib` 通过。
- [x] 2.2 在 `crates/w3-core/src/sim_match_combat.rs` 的 `apply_ability_effect()` 追加 8 个分派分支，复用既有 `AbilitySystemState` 字段与 `Settlement` 动作；零新增权威运行态字段。验证：`cargo check --workspace` 通过、`cargo fmt --all -- --check` 通过。
- [x] 2.3 补分派回归：8 个新分支各自写入对应既有权威字段、双实例逐帧哈希 / 快照一致、目录条目数与 `compute_defs_hash()` 内容敏感性（含元断言）；形态①反向验证漏接分派分支 / 漏接码表的缺陷态必被检出。验证：`crates/w3-core/tests/ability_system.rs` 或新增专项测试 ≥4 项通过，命令输出登记 `decision-memo.md`。
- [x] 2.4 Debian13 VM 全量验收：`cargo test -p w3-core --test determinism -- --nocapture`、`cargo test --workspace --no-fail-fast`、`cargo fmt --all -- --check`、`python3 tools/scripts/check_encoding.py`、`check_source_conventions.py`、`check_code_budget.py`；golden hash 按新实现连跑两次实跑重取、两次逐字节一致。验证：VM 全绿、三版本号仍 24、新 golden hash 登记在 `decision-memo.md`。

## 3. 文档与规格同步

- [x] 3.1 在 `decision-memo.md` 的「## 规则文档同步」小节给出结论，并按 §14 第 5 条就地更新附录「规则 → 实现覆盖对照」R6 技能独立行末列与 §15 变更记录：如实登记「C2 原语面已接线、语义码分派与具名技能仍未承接」，实现状态仍「部分落地」、不升级。验证：`openspec validate --specs`、`check_encoding.py` 通过。
- [x] 3.2 同步 `docs/decisions/0002-determinism.md` 复核记录（零新增权威运行态字段、不 bump 依据、golden hash 两次实跑重取、VM 验收结论）与 `docs/roadmap/1.0-gameplay-milestones.md` §8（追加 C2 行）。验证：文档与代码现状一致。
- [x] 3.3 归档前核对资产与法律边界：`git ls-files` 无导出数据 / 四字符 rawcode / MPQ 派生数值入库。验证：`python tools/scripts/verify_all.py` 资产扫描口径通过（CI 双平台与真窗口人工验收归人工或 VM、不标通过）。

## Workflow follow-up

- 归档时把 `specs/ability-system/spec.md` 的 ADDED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
