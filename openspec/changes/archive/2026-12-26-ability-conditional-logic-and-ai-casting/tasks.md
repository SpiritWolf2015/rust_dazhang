# Tasks

> C10 独立 change。用户 2026-12-26 「继续实施 下一批（C9 Non-Goals 已登记）……继续按独立 OpenSpec change 推进」放行；收口 C9 登记的逐 code 条件逻辑（半额 / 反向 / 多波 / 弹射衰减）、`AbilityMetaData.slk` 的 `useSpecific` 字段语义、AI 施法决策。业务规则引用 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R12.7` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`，1.0 范围 S1–S6 不变。编译 / 测试 / 格式化 / 全量门禁一律在 Debian13 VM 执行，本机只做文件编辑与 `tar` 同步。

## 1. 参考对照与规格

- [x] 1.1 用 `git show f66d2830:<path>` 复核 `openwar3` 固定提交锚（`spells.ts:866,1004,1054,1067,1150,1278,1701,1722,2570,2589`、`objectData.ts:825,834,842,929,1005`、`abilities.ts:521,542,1438,1825`、`ai/casting.ts:497,605,613,618`、`ai/index.ts:232`）与本机导出 `AbilityMetaData.json` / `AbilityData.json` / `UnitBalance.json` 的列结构实测，对照结论落 `design.md`「## 参考项目对照」。验证：`openspec validate ability-conditional-logic-and-ai-casting --strict` 通过。
- [x] 1.2 规格门：`critic` 按清单第 7 / 10 项审四件套一致性并出报告，由用户本会话放行后把 `status: approved` + 四件套指纹写入 `decision-memo.md`。验证：`python -c "import sys; sys.path.insert(0,'tools/scripts'); import verify_all as v; print(v.spec_gate_check())"` 输出 True。

## 2. `useSpecific` 字段语义与定义层通道

- [x] 2.1 扩展 `w3-content::metadata::MetaDataField` 补 `use_specific` / `not_specific` / `data_slot` / `display_name`，实现 `field_belongs_to()` 与 `data_slots()` 派生；`w3-content::definitions` 新增 `AbilityMetaSlotRow` 与可选 `DefinitionTables.ability_meta`，`w3-app::inject` 新增 `build_ability_meta_slots()` 与 `FrozenDefinitions::with_ability_meta_slots()`，`compute_defs_hash()` 非空追加段。验证：`cargo check --workspace` 无 warning、内容层 / app 注入专项用例通过、`check_code_budget.py` 不超阈值。
- [x] 2.2 `w3-export::misc` 与 `tools/scripts/gen_misc_tables.py` 同口径派生 `UnitRoles.isUndead`（`UnitBalance.type` 含 `undead` 分类词）；`UnitRoleRow` / `FactionUnitRole` / `hash_faction_unit_roles()` / 注入链同步。验证：导出器与脚本单测通过、VM 端到端 `inject_export` 可加载可选 `Units/AbilityMetaData.yaml` 与 `Misc/UnitRoles.yaml`。
- [x] 2.3 `AbilityLevelRow` / `AbilityLevelDef` 补 `data_fixed: [i64;9]`（Q47.16 raw 的 `DataA..I`）并进定义哈希，既有 `data` 整数列口径不变。验证：内容层行列解析用例与注入层帧换算用例通过，缺表路径 `defs_hash` 逐字节不变。

## 3. 逐 code 条件逻辑

- [x] 3.1 新增 `crates/w3-core/src/ability_conditional.rs`：`CONDITIONAL_RULES` 按 `code_id` 稳定序登记 `Polarity` / `Wave` / `Chain`，`resolve_effects()` 按 `ability_meta_slots` 门控与施法上下文（友方 / 敌对 / `is_undead` / 已学等级）改写 / 追加效果链；半额整数除法、多波按 `DataA`/`Cast`/`DataB`、弹射按 `DataB`/`DataC` 定点乘幂。验证：`cargo check --workspace`、`check_code_budget.py` 通过，中性夹具（无 MetaData 槽位）效果链与 C9 逐字节一致。
- [x] 3.2 专项回归 `w3-app/tests/ability_conditional_logic.rs`：极性半额 / 反向、多波波数与间隔、弹射衰减逐跳、缺槽位不激活、`defs_hash` 变化与静态锚一致性，含形态①反例元断言。验证：新增 ≥6 项通过。
- [x] 3.3 形态①「改坏验红」A-B 对照：在 VM 刻意把被测条件逻辑改回无条件语义 / 把定点乘幂改成恒 1，跑专项回归得到 `FAILED`，恢复后全绿，命令输出留档 `decision-memo.md`。验证：`decision-memo.md` 登记 A-B 输出。

## 4. AI 施法决策

- [x] 4.1 在 `run_ai` 中性回落路径按 `ability_levels` 稳定键序与稳定 `EntityId` 目标序，经 `validate_gameplay_command()` + `apply_gameplay()` 发内部 `Cast`，决策计数写入既有 `AiState.pending_tasks` 独立键基址；JASS 脚本路径逐字节不变。验证：`cargo check --workspace` 通过、`check_code_budget.py` 通过。
- [x] 4.2 专项回归 `crates/w3-core/tests/ai_casting_decision.rs`：双实例逐帧哈希 / 快照一致、内部命令不入帧批 / 回放、退化态（不稳定顺序 / 内部命令入帧批 / `pending_tasks` 漏接）验红、形态①元断言。验证：新增 ≥4 项通过。

## 5. VM 全量验收与反向验证

- [x] 5.1 Debian13 VM：`cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism -- --nocapture`、`cargo fmt --all -- --check`、`check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_porting_docs.py`；复核三版本号仍 24 与 golden hash 两次实跑一致。验证：VM 全绿、输出留档 `decision-memo.md`。

## 6. 文档与规格同步

- [x] 6.1 **规则文档同步核对**：按 `WC3-MELEE-RULES.md §14` 第 5 条在 `decision-memo.md` 的「## 规则文档同步」小节给出结论，就地更新 §15 变更记录与附录「规则 → 实现覆盖对照」R6 / R12 行末列，同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8；实现状态仍按三态判定为「部分落地」、不升级。验证：`openspec validate --specs`、`check_encoding.py` 通过。
- [x] 6.2 **移植文档同步**（文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-26`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md` 追加条目）：由 `port-doc-syncer` 按 token 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md`、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚与结论，索引 `updated` 与 reports 索引同步；并把「## 移植文档同步」结论写进 `decision-memo.md`。验证：`python tools/scripts/check_porting_docs.py` `violations=0`。
- [x] 6.3 归档前核对资产与法律边界：`git ls-files` 无暴雪资产 / MPQ 派生数值真值表 / 导出数据目录入库；`critic` 代码门（全清单）复核参考对照、规则文档同步与考古锚边界。验证：资产扫描与代码门报告通过（CI 双平台与真窗口人工验收归人工或 VM、不标通过）。

## Workflow follow-up

- 归档时把两个 ADDED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
