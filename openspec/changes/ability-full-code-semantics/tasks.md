# Tasks

> C11 独立 change。用户 2026-12-26 「已推送。继续完整实现技能」放行，延续 C1→C10 的独立 OpenSpec change 批次模式；收口 C10 登记的「规则只覆盖少数 code 组、绝大多数 code 仍走 C9 静态语义表」后续范围。业务规则引用 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R12.7` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`，1.0 范围 S1–S6 不变。编译 / 测试 / 格式化 / 全量门禁一律在 Debian13 VM 执行，本机只做文件编辑与 `tar` 同步。

## 1. 参考对照与规格

- [x] 1.1 用 `git show f66d2830:<path>` 复核 `openwar3` 固定提交锚（`spells.ts:36-234,870,1067,1071-1095,1150,1491,1637,1645,1659,1670,1674,1689,1696,1733,1744,1813,1820,2505,2570,2574,2580,2589`、`objectData.ts:1005,1009`、`abilities.ts:296,1698-1699`、`ai/casting.ts:226,627,681,691,715-731`、`ai/plus/casting.ts:46-70,1228`），对照结论落 `design.md`「## 参考项目对照」。验证：`openspec validate ability-full-code-semantics --strict` 通过。
- [x] 1.2 规格门：`critic` 按清单第 7 / 10 项审四件套一致性并出报告，由用户本会话放行后把 `status: approved` + 四件套指纹写入 `decision-memo.md`。验证：`python -c "import sys; sys.path.insert(0,'tools/scripts'); import verify_all as v; print(v.spec_gate_check())"` 输出 True。

## 2. 全量逐 code 动作 × 槽位语义表与效果链消费

- [x] 2.1 以 `ABILITY_SEMANTICS` 的 213 个真 code 键为白名单，由只读抽取脚本（`git show f66d2830:src/sim/spells.ts`，展开共享 handler 函数体、按 `d(lvl,i)` 与邻近 `api.*` 动作配对）生成 `crates/w3-core/src/ability_code_semantics.rs` 的 `ActionSlot { kind, slot }` 全量表，按 `(code, slot)` 稳定序；表只含分派键 / 动作码 / 槽位、不含数值真值。验证：`cargo check --workspace` 通过、表条目与固定提交抽取产物逐条可复核、`check_code_budget.py` 不超阈值。
- [x] 2.2 扩展 `conditional_effects()`：C10 六条精确规则优先且逐字节不回退；未命中时按语义码查全量表，对每个 `(kind, slot)` 且 `defs.has_meta_slot(code, slot)` 的项追加 `EffectDef { kind, amount: level.data[slot], duration_frames }`；未登记 code / 缺表 / 合成夹具回落 C9 基础链。验证：`cargo check --workspace`、专项用例通过，C10 既有 15 项回归不退化。
- [x] 2.3 专项回归 `w3-app/tests/ability_full_code_semantics.rs`：全量表规模 / 稳定序 / 伪键排除、多槽位分别取真值（如 `AHtc` 槽位 0/2/3）、MetaData 槽位门控、C10 规则优先级、中性夹具逐字节回落，含形态①反例元断言。验证：新增 ≥6 项通过。

## 3. 扩展原语真值结算

- [x] 3.1 `apply_extended_ability_effect()` 的 `Wave` 分支把 `constants.chain_damage` 改为 `effect.amount.max(0)`，其余扩展原语既有真值消费点逐字节不动；中性夹具（无 MetaData 槽位 / 无全量表命中）字节链不变。验证：`cargo check --workspace`、`check_code_budget.py` 通过，专项用例证明真值生效。
- [x] 3.2 形态①「改坏验红」A-B 对照：在 VM 刻意把 `Wave` 改回合成常量 / 把全量表门控改成恒激活，跑专项回归得到 `FAILED`，恢复后全绿，命令输出留档 `decision-memo.md`。验证：`decision-memo.md` 登记 A-B 输出。

## 4. AI 施法按技能语义选目标

- [x] 4.1 `run_ai_casting` 按全量表动作是否含 `Heal` / `BuffStat` 分离友敌池：友方池按整数 HP 缺口比例（`SimFixed` Q47.16）评分、稳定 `EntityId` 序破平局；敌对池按稳定 `EntityId` 序；复用既有法力 / 冷却 / 同源校验与 `pending_tasks` 独立键基址。验证：`cargo check --workspace`、`check_code_budget.py` 通过，C10 `ai_casting_decision.rs` 5 项不退化。
- [x] 4.2 专项回归 `crates/w3-core/tests/ai_casting_target.rs`：友方池治疗 / 增益技能选同席最低 HP、敌对池伤害技能选敌席、双实例逐帧哈希 / 快照一致、退化态（友敌池混用 / 不稳定顺序 / `pending_tasks` 漏接）验红、形态①元断言。验证：新增 ≥4 项通过。

## 5. VM 全量验收与反向验证

- [x] 5.1 Debian13 VM：`cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism -- --nocapture`、`cargo fmt --all -- --check`、`check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_porting_docs.py`；复核三版本号仍 24 与 golden hash 两次实跑一致。验证：VM 全绿、输出留档 `decision-memo.md`。

## 6. 文档与规格同步

- [x] 6.1 **规则文档同步核对**：按 `WC3-MELEE-RULES.md §14` 第 5 条在 `decision-memo.md` 的「## 规则文档同步」小节给出结论，就地更新 §15 变更记录与附录「规则 → 实现覆盖对照」R6 / R12 行末列，同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8；实现状态仍按三态判定为「部分落地」、不升级。验证：`openspec validate --specs`、`check_encoding.py` 通过。
- [x] 6.2 **移植文档同步**（文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-26`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md` 追加条目）：由 `port-doc-syncer` 按 token 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md`、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚与结论，索引 `updated` 与 reports 索引同步；并把「## 移植文档同步」结论写进 `decision-memo.md`。验证：`python tools/scripts/check_porting_docs.py` `violations=0`。
- [x] 6.3 归档前核对资产与法律边界：`git ls-files` 无暴雪资产 / MPQ 派生数值真值表 / 导出数据目录入库；`critic` 代码门（全清单）复核参考对照、规则文档同步与考古锚边界。验证：资产扫描与代码门报告通过（CI 双平台与真窗口人工验收归人工或 VM、不标通过）。

## Workflow follow-up

- 归档时把两个 ADDED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
