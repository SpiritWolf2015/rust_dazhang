# Tasks

> 追溯补规格：本 change 的实施已于 2026-12-19 完成并提交 `f6eb224`，下列任务均已完成勾选，仅作为规格与验收记录的对照，不表示待实施工作。

## 1. 内容层落位行派生

- [x] 1.1 在 `crates/w3-content/src/definitions.rs` 新增 `AbilityCatalogRow` 与 `parse_ability_catalog`，由 `AbilityData` + `UnitAbilities` 组合派生席位 / 族别 / 分类 / 英雄槽位 / 等级 / 等级需求，按 `alias` 升序、keep-first 去重、缺任一源表返回空集；`FrozenDefinitions.ability_catalog` 不进内容层 `content_hash`。验证：`cargo test -p w3-content --lib` 80 项通过。
- [x] 1.2 在 `crates/w3-content/src/lib.rs` 导出 `AbilityCatalogRow`，并给 `DefinitionKind` 增加 `AbilityCatalog` 错误定位标签。验证：`cargo test -p w3-content --lib` 无未使用导入 warning。
- [x] 1.3 补 5 项回归：列组合落位、缺任一源表为空、字段不进内容哈希（含元断言）、`heroAbilList` 顺序决定槽位、`reqLevel=6` 大招边界。验证：`crates/w3-content/src/definitions_tests.rs` 5 项通过。
- [x] 1.4 反向验证（改坏验红）：调换 `heroAbilList` 顺序与把 `reqLevel` 从 6 改成 1，断言槽位 / 分类必变化，并加元断言防恒真。验证：形态①缺陷态断言 `assert_ne!` 通过、恢复后 5 项全绿。

## 2. app 注入与端到端

- [x] 2.1 在 `crates/w3-app/src/inject.rs` 新增 `build_ability_catalog` 与三个码映射，`definition_id(alias)` FNV-1a 32 派生 `DefId`，`behavior_id` 稳定派生中性键，FNV 碰撞经 `InjectError::Definition(DuplicateId)` 显式拒绝；仅当落位行非空时经 `with_ability_system` 注入、保留已注入技能常量与合成行为目录。验证：`cargo test -p w3-app` 全绿、无 warning。
- [x] 2.2 补 `crates/w3-app/tests/ability_catalog_injection.rs` 5 项回归：缺表回落合成清单、`defs_hash` 内容敏感性（含 `first_difference()` 返回 `Some("ability_catalog")` 与元断言）、FNV 键控与落位字段、`MatchConfig.content_hash` 一致。验证：5 项通过。
- [x] 2.3 在 `crates/w3-app/examples/inject_export.rs` 增加 `ability_catalog` 聚合计数输出（不打印条目 / 名称 / 数值）。验证：`cargo run -p w3-app --example inject_export -- local_data/maps/echoisles local_data/tables` 输出 `ability_catalog=799`，与 `AbilityAudit.yaml` 的 `distinctAliases: 799` 一致。
- [x] 2.4 重跑确定性测试与全量测试：`cargo test -p w3-core --test determinism`、`cargo test --workspace --no-fail-fast`、`cargo fmt --all -- --check`；复核 `cargo run -p w3-core --example golden_hash` 的 `final_hash=0x64b716e1af322186` 与既有记录逐字节一致。验证：Debian13 VM 全绿、无 warning、三版本号仍 21 不 bump。

## 3. 文档与规格同步

- [x] 3.1 规则文档同步核对：本次触及 `WC3-MELEE-RULES.md` 的 R6 实现状态与 §15 变更记录，已就地订正附录 R6 行末列「尚未实施」为已实施口径、追加 §15 M1 第八块行；不改 `R-x.y` 条文正文 / 状态标记 / S 编号 / 参考项目数量。验证：`openspec validate --specs` 47 passed / 0 failed，编码基线自查通过。
- [x] 3.2 同步 `docs/decisions/0002-determinism.md` 复核记录（内核零改动、不 bump 依据、golden hash 复核、验收结论）、`docs/roadmap/1.0-gameplay-milestones.md` §8（就地订正方案 B 收口行 + 追加 M1 第八块行）、主 spec `ability-system` 的落位规则与 Scenario 口径。验证：三份文档与代码现状一致、无「待拍板落位规则 / 尚未实施」残留。
- [x] 3.3 归档前核对资产与法律边界：`git ls-files` 无导出数据 / MPQ 派生资产入库，`local_data/` 产物 gitignored。验证：`python tools/scripts/verify_all.py` 资产扫描口径通过（CI 双平台与真窗口人工验收归人工或 VM、不标通过）。

## Workflow follow-up

- 归档时把 `specs/ability-system/spec.md` 的 MODIFIED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
