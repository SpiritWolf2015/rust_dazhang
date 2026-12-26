# Tasks

> C12 独立 change。用户 2026-12-26 「已推送。继续 C12 完整实现技能」放行，延续 C1→C11 的独立 OpenSpec change 批次模式；收口 C11 代码门 residual 与收尾报告登记的剩余技能缺口。业务规则引用 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R12.7` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`，1.0 范围 S1–S6 不变。编译 / 测试 / 格式化 / 全量门禁一律在 Debian13 VM 执行，本机只做文件编辑与 `tar` 同步。

## 1. 参考对照与规格

- [x] 1.1 用 `git show f66d2830:<path>` 复核 `openwar3` 固定提交锚（`objectData.ts:816-831,1005-1017`、`abilities.ts:30,1031`、`ai/casting.ts:150,169,220-226,605,613,959,1084`、`ai/plus/casting.ts:67,377,1228,1265,1269`、`ai/plus/targeting.ts:261`、`spells.ts:37,1054-1055,1067-1097,1653,1888-1895,2570,2580,2589,5142`），并用本机合法导出 `Units/AbilityMetaData.json` 复核「191 code 有 MetaData 声明槽位、76 code / 230 槽位无静态配对」计数，对照结论落 `design.md`「## 参考项目对照」。验证：`openspec validate ability-residual-truth-and-ai-priority --strict` 通过。
- [x] 1.2 规格门：`critic` 按清单第 7 / 10 项审四件套一致性并出报告，由用户本会话放行后把 `status: approved` + 四件套指纹写入 `decision-memo.md`。验证：`python -c "import sys; sys.path.insert(0,'tools/scripts'); import verify_all as v; print(v.spec_gate_check())"` 输出 True。

## 2. MetaData 槽位声明驱动的全量真值消费

- [x] 2.1 扩展 `code_slot_effects()`：从 `defs.ability_meta_slots()` 取该语义码的全部声明槽位（稳定键序），逐槽 `kind` 优先取 `CODE_ACTION_SLOTS` 的 `ActionSlot.kind`、无配对时按 C9 `ABILITY_SEMANTICS.kinds` 顺序分配（缺失回落 `BuffStat`），`amount = level.data[slot]`、`duration_frames = level.duration_frames`；声明为空 / 未登记 code 返回 `None`。验证：`cargo check --workspace`、C10/C11 既有专项回归不退化、`check_code_budget.py` 不超阈值。
- [x] 2.2 确认 `conditional_effects()` 的 C10 规则优先不回退：`match conditional_rule(...)` 保持「规则存在但不激活时回落 C9 基础链、不调用 `code_slot_effects`」。验证：C11 `ability_full_code_semantics.rs` 6 项与 C10 `ability_semantics_dispatch.rs` 8 项全绿。
- [x] 2.3 专项回归 `w3-app/tests/ability_residual_truth.rs`：声明槽位逐个产出效果、静态配对优先、无静态配对按 kinds 顺序分配、C10 规则存在但槽位不全仍回落 C9、中性夹具逐字节回落，含形态①反例元断言。验证：新增 ≥5 项通过。

## 3. 链式弹射真值结算

- [x] 3.1 `apply_ability_effect()` 的 `ChainBounce` 分支把 `constants.chain_damage` 改为 `effect.amount.max(0)`，`ChainState` 登记逐字节不动；`constants.chain_damage` 保留为定义层常量。验证：`cargo check --workspace`、`check_code_budget.py` 通过，专项用例证明 C10 弹射衰减真值生效。
- [x] 3.2 形态①「改坏验红」A-B 对照：在 VM 刻意把 `ChainBounce` 改回合成常量 / 把槽位声明遍历改成恒空，跑专项回归得到 `FAILED`，恢复后全绿，命令输出留档 `decision-memo.md`。验证：`decision-memo.md` 登记 A-B 输出。

## 4. AI 施法确定性类别优先级

- [x] 4.1 `run_ai_casting` 新增纯函数 `cast_priority(defs, ability) -> u8`（`SummonUnit`=3 > `Heal`/`BuffStat`=2 > `Damage`=1 > 其它=0），对 `learned` 以「权重降序 + 原键序升序」稳定排序后遍历，沿用既有门控与 `pending_tasks` 独立键基址；权重为编译期常量、不进权威运行态。验证：`cargo check --workspace`、`check_code_budget.py` 通过，C10/C11 AI 专项回归不退化。
- [x] 4.2 专项回归 `crates/w3-core/tests/ai_casting_priority.rs`：高权重技能先施放、稳定键序破平局、双实例逐帧哈希 / 快照一致、退化态（不稳定排序 / `pending_tasks` 漏接）验红、形态①元断言。验证：新增 ≥4 项通过。

## 5. VM 全量验收与反向验证

- [x] 5.1 Debian13 VM：`cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism -- --nocapture`、`cargo fmt --all -- --check`、`check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_porting_docs.py`；复核三版本号仍 24 与 golden hash 两次实跑一致。验证：VM 全绿、输出留档 `decision-memo.md`。

## 6. 文档与规格同步

- [x] 6.1 **规则文档同步核对**：按 `WC3-MELEE-RULES.md §14` 第 5 条在 `decision-memo.md` 的「## 规则文档同步」小节给出结论，就地更新 §15 变更记录与附录「规则 → 实现覆盖对照」R6 / R12 行末列，同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8；实现状态仍按三态判定为「部分落地」、不升级。验证：`openspec validate --specs`、`check_encoding.py` 通过。
- [x] 6.2 **移植文档同步**（文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-26`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md` 追加条目）：由 `port-doc-syncer` 按 token 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md`、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚与结论，索引 `updated` 与 reports 索引同步；并把「## 移植文档同步」结论写进 `decision-memo.md`。验证：`python tools/scripts/check_porting_docs.py` `violations=0`。
- [x] 6.3 归档前核对资产与法律边界：`git ls-files` 无暴雪资产 / MPQ 派生数值真值表 / 导出数据目录入库；`critic` 代码门（全清单）复核参考对照、规则文档同步与考古锚边界。验证：资产扫描与代码门报告通过（CI 双平台与真窗口人工验收归人工或 VM、不标通过）。

## Workflow follow-up

- 归档时把两个 ADDED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
