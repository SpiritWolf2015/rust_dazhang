# Tasks

> C16 独立 change。用户 2026-12-26「已推送。继续完整实现技能模块功能，可以分多个 change 或 git 提交，具体你看情况拆分，中间不要再停下来问我了」放行连续多批次，延续 C1→C15 的独立 OpenSpec change 批次模式；承接 06 篇 §7 坑点「同 base code 多 alias 在 `build_ability_behaviors` 里 `out.insert(code, mask)` 会覆盖（`crates/w3-app/src/inject.rs:249`）」，C15 `ability-wave-field-settlement` 并行 apply 的目录不碰。业务规则引用 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`，1.0 范围 S1–S6 不变。编译 / 测试 / 格式化 / 全量门禁一律在 Debian13 VM 执行，本机只做文件编辑与 `tar` 同步；真窗口人工验收 / CI 双平台归人工或 VM、不代签。

## 1. 参考对照与规格

- [x] 1.1 用 `git show f66d2830:<path>` 复核 `openwar3` 固定提交锚（`src/sim/spells.ts:1-9,1696,1645-1653,1689,1733-1748`、`src/data/abilities.ts:1389,1630,1667,1685`、`src/data/objectData.ts:884,990`），把本会话 `reference-researcher` 对照报告（两层标记、不借鉴清单、参考缺口、WarsmashModEngine 语义边界）逐条落 `design.md`「## 参考项目对照」，并复用 01 篇 §8 / 06 篇 §7 既有已核锚与本机合法导出表 `alias` / `code` 列结构统计（803 records / 414 base code / 186 多 alias）。验证：`openspec validate ability-alias-behavior-split --strict` 通过。
- [x] 1.2 规格门：`critic` 按清单第 7 / 10 项审四件套一致性并出报告，由用户本会话放行后把 `status: approved` + 实算四件套指纹写入 `decision-memo.md`；复核 D1–D3 方案取舍「待确认项」不冒充已拍板。验证：`python -c "import sys; sys.path.insert(0,'tools/scripts'); import verify_all as v; print(v.spec_gate_check())"` 输出 True。

## 2. 行为组合按 alias 细分（D1）

- [x] 2.1 把 `crates/w3-app/src/inject.rs:247-262` 的 `build_ability_behaviors()` 改为按 `definition_id(row.alias)`（与 `CoreAbilityDef` 主键同口径、FNV 派生碰撞显式拒绝）注入 `row.behavior_mask`，消除 `out.insert(code, mask)` 覆盖；零新增权威运行态字段 / 运行时 alias 明文词表 / 定义层表，不改 `compute_defs_hash` 布局。验证：`cargo check --workspace`、`check_code_budget.py` 不超阈值、C15 链注入回归不退化。
- [x] 2.2 保留 `semantic_code` → 行为组合的回落键：同 code 的多个 alias 若无各自 `AbilityBehaviorRow`，按 `code_id` / alias 稳定序取首个非空掩码写入 code 键并登记 [取舍]；空表路径不追加任何段、逐字节不变；数值真值运行时读本机合法导出表、不冻结进编译期默认常量（ADR 0004）。验证：`cargo check --workspace`、稳定序与空表回归不退化、`AbilityBehaviorRow` 列结构专项断言通过。
- [x] 2.3 把 `w3-core::FrozenDefinitions::ability_behaviors()` 的键语义扩为「优先 alias 键、回落 code 键」，`crates/w3-core/src/ability_conditional.rs:180-205` 的 `resolve_effects_with_semantics()` 改为经单一查表 helper 先按 `ability` 查、未命中按 `def.semantic_code` 查（helper 优先放文件级 / 新模块守 `check_code_budget.py`），命中后按 `ABILITY_BEHAVIOR_BITS` 稳定位序追加原语、空表 / 缺表不追加且逐字节回落 C15 链；专项回归先在 `crates/w3-core/tests/ability_alias_behavior_split.rs` 落 alias 键优先 / code 键回落、稳定序首个非空、含形态①测试内反例元断言。验证：新增 ≥3 项通过、元断言让「恒按 `semantic_code` 查表 / 取末个非空」旧实现必失败、两处消费点同源 helper。

## 3. 同 code 多 alias 的形状承接（D2）

- [x] 3.1 按 `code_id` 稳定序登记「共享 handler 组」静态表，复用 C13 `SHARED_HANDLER_*` / `AREA_WAVE_RULES` / `RuleTruthShape` / `rule_active()`（`crates/w3-core/src/ability_targeting.rs:344-350,373-441`），把 `SPELL_HANDLERS` 共享绑定与 `ALIAS_TARGETS` / `LATER_CODE_TWINS` 的按 alias 决定 aim 形状承接为「alias → 行为组」派生规则；只在既有定义层真值可表达时激活、缺表逐字节回落 C15 链。验证：`cargo check --workspace`、C13 `AREA_WAVE_RULES` 稳定序 / 激活条件既有回归不退化、`check_code_budget.py` `over_limit_functions=0`。
- [x] 3.2 守 D2 不借鉴边界：不复制 TS 源文件 / 不引入 alias 明文词表真值 / 不做 `war3map.w3a` 覆盖 / 不引 JASS VM / 不升级 `EffectKind` 或 proto 变体 / 不引依赖或子模块；静态表按 C9 先例不进 `compute_defs_hash` 并登记已知限制；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 因本承接获得 `Move` 资格，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4）。验证：`cargo check --workspace`、R1 相关回归全绿、资产扫描无 alias 明文词表 / 导出数据入库、`first_difference()` 为 `None`。
- [x] 3.3 专项回归补共享 handler 组形状（按 `code_id` 稳定序、只在可表达时激活、缺表 / 中性夹具逐字节回落 C15 链）与非碰撞判据；`w3-app` 侧落同 code 多 alias 各自掩码不互相覆盖与派生键显式拒绝的反例元断言。验证：新增 ≥3 项通过、元断言防退化让「旧 code 键覆盖」必失败。

## 4. 专项回归与形态①（D3）

- [x] 4.1 完成 `crates/w3-app/tests/ability_alias_behavior_split.rs` ≥6 项：同 code 多 alias 各自行为掩码不再互相覆盖（含反例元断言）、alias 键优先与 code 键回落、稳定序（同 code 无各自行的回落取首个非空）、`compute_defs_hash` 随键变化、缺表 / 中性夹具逐字节回落 C15 链、FNV 派生键冲突显式拒绝。验证：专项 ≥6 项通过、`cargo test -p w3-app --test ability_alias_behavior_split` 全绿、旧覆盖实现必失败。
- [x] 4.2 完成 `crates/w3-core/tests/ability_alias_behavior_split.rs` ≥4 项：效果链按单一 helper 追加原语、双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`EffectKind` 码表（C2 码 0–20）与三版本号仍 24、golden hash 两次实跑一致。验证：专项 ≥4 项通过、`first_difference()` 为 `None`、`cargo test -p w3-core --test determinism` 纳入 5.1 重跑。
- [x] 4.3 保持 `EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动、proto / 线格式（ADR 0005）不变、`compute_defs_hash` 布局按既有 `ability_behaviors` 段、四处同步与三版本号仍 24 不 bump；`defs_hash` / golden hash 按新实现两次实跑如实重取、不沿用旧值、不冒充逐字节不变；编译期共享 handler 组静态表按 C9 先例不进 `compute_defs_hash` 并登记已知限制。验证：C15 链专项回归不退化、双实例逐帧哈希 / 快照一致、golden hash 两次实跑一致。

## 5. VM 全量验收与反向验证

- [x] 5.1 Debian13 VM：`cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism -- --nocapture`（涉及确定性代码 MUST 重跑）、`cargo fmt --all` 后 `cargo fmt --all -- --check`、`python tools/scripts/check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_porting_docs.py`、`openspec validate --specs`；复核三版本号仍 24、四处同步不变、`EffectKind` 码表逐字节不动、`defs_hash` / golden hash 按新实现两次实跑如实重取（不冒充逐字节不变），中性夹具逐字节回落 C15 链。验证：VM 全绿、输出留档 `decision-memo.md`「## 验证记录（apply 收尾占位）」。
- [x] 5.2 **形态①「改坏验红」A-B 双证据**：在 VM 刻意改坏被测代码（把 `build_ability_behaviors()` 改回 code 键覆盖、把查表 helper 改成恒回落 `semantic_code`、把回落取首个非空改成取末个），跑 2.3 / 3.3 / 4.1 / 4.2 专项回归得到 `FAILED`，恢复后全绿；与「测试内反例元断言」共同构成 `CODEBUDDY.md §5` 双证据，命令输出回填 `decision-memo.md`。验证：`decision-memo.md` 登记 A-B 输出与 §5 形态①结论、由 `critic` 清单第 11 项③复核。

## 6. 文档与规格同步

- [x] 6.1 **规则文档同步核对**：按 `WC3-MELEE-RULES.md §14` 第 5 条在 `decision-memo.md` 的「## 规则文档同步」小节给出结论，就地更新 §15 变更记录与附录「规则 → 实现覆盖对照」R6 行末列，同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8；实现状态仍按三态判定为「部分落地」、不升级，不改 `R-x.y` 条文 / S1–S6 与 N1–N6 范围 / 参考项目数量。验证：`openspec validate --specs`、`check_encoding.py` 通过。
- [x] 6.2 **移植文档同步**（文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-26`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md` 顺延 C14 第 20 条 / C15 第 21 条后的下一条，实际编号由 `port-doc-syncer` 顺延核定）：tasks 全勾之后、归档之前由 `port-doc-syncer` 按 token 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚（`SPELL_HANDLERS` / `ALIAS_TARGETS` / `LATER_CODE_TWINS` / `AbilityRegistry` / w3a 按 alias REPLACE）与结论（§7 坑点消解、alias 键优先 / code 键回落、共享 handler 组形状、形态①），四份索引 `updated` 与 reports 索引同步（就地更新、编号不重排），并把「## 移植文档同步」结论写进 `decision-memo.md`。验证：`python tools/scripts/check_porting_docs.py` `violations=0`。
- [ ] 6.3 归档前核对资产与法律边界：`git ls-files` 无暴雪资产 / MPQ 派生数值真值表 / 导出数据目录 / alias 明文词表入库、`NOTICE.md` 登记来源与许可证；`critic` 代码门（全清单）复核参考对照、规则文档同步、考古锚边界与 §5 反向验证双证据；真窗口人工验收 / CI 双平台归人工或 VM、不标通过。验证：资产扫描与代码门报告通过（CI 双平台与真窗口人工验收归人工或 VM、不代签）。

## Workflow follow-up

- 归档时把 `ability-system` 的 ADDED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成（提交信息描述中文），`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
