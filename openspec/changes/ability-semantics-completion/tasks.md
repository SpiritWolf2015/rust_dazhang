# Tasks

> 1.0 技能语义补齐批次（C8）。用户 2026-12-26 拍板「按 openwar3 实现逻辑用 Rust 实现」与「后续批次 MUST 按 OpenSpec 流程新建 change」；编译 / 测试 / 格式化一律在 Debian13 VM 执行。

## 1. 参考对照与规格

- [x] 1.1 只读抽取 `openwar3` `SPELL_HANDLERS` 的 216 个 code 键与 `d(lvl,i)` 首索引，产出对照结论落 `design.md`「## 参考项目对照」。验证：`openspec validate ability-semantics-completion --strict` 通过。

## 2. 全量表与等级消费实现

- [x] 2.1 重生成 `crates/w3-core/src/ability_semantics.rs` 的 `ABILITY_SEMANTICS`（216 条、`value_slot` 按首次 `d(lvl,i)` 索引）。验证：`cargo check -p w3-core` 通过、无 warning；`check_code_budget.py` 不超阈值。
- [x] 2.2 把 `semantic_effects` 改为接收 `level_index`，`resolve_effects` 增加 `caster: EntityId` 参数并从 `world.abilities.ability_levels` 换算索引；4 处调用点同步、`EntityId::NONE` 回落首级。验证：`cargo check --workspace` 通过。
- [x] 2.3 补专项回归：216 条唯一性 / 槽位分布与上游一致、动态等级取 `levels[rank-1]` 数值、缺等级中性回落、`code_id` 一致性；形态①反向验证（漏接等级索引 / 槽位改错的缺陷态必被检出 + 元断言）。验证：新增 ≥4 项通过，命令输出登记 `decision-memo.md`。
- [x] 2.4 Debian13 VM 全量验收：`cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism`、`cargo fmt --all -- --check`、`check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_porting_docs.py`；复核 golden hash `0xaf2ac97d2437a5dc` 与三版本号仍 24。验证：VM 全绿。

## 3. 文档与规格同步

- [x] 3.1 就地更新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的覆盖数 / 槽位 / 等级维度结论与锚（不追加订正段、不重编号），同步最近索引。验证：`check_porting_docs.py` `violations=0`。
- [x] 3.2 在 `decision-memo.md` 的「## 规则文档同步」小节给出结论，按 §14 第 5 条同步规则文档 §15 / 附录 R6 行末列、ADR 0002 复核记录、里程碑 §8。验证：`openspec validate --specs`、`check_encoding.py` 通过。
- [x] 3.3 归档前核对资产与法律边界：`git ls-files` 无暴雪资产 / MPQ 派生数值真值表 / 导出数据目录入库。验证：资产扫描通过（CI 双平台与真窗口人工验收归人工或 VM、不标通过）。

## Workflow follow-up

- 归档时把 ADDED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
