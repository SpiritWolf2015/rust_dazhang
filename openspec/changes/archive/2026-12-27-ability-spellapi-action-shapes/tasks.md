# Tasks

> C19 独立 change。用户 2026-12-27 本会话「已推送。继续完整实现技能」延续放行连续批次，延续 C1→C18 的独立 OpenSpec change + 规格门模式；承接 C18 `SPELLAPI_PRIMITIVE_RULES` 16 条之后的 5 类主要 `SpellApi` 动作逐 code 形状缺口；C14–C18 均已归档、本轮 CI 修复（固定工具链 1.101.0）已推送、不碰其目录。业务规则引用 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`（`R1.4` 为特别校验编号），1.0 范围 S1–S6 不变。编译 / 测试 / 格式化 / 全量门禁一律在 Debian13 VM 执行（`rust-toolchain.toml` 固定 1.101.0 / rustfmt 1.12.0，与 CI 同版），本机只做文件编辑与 `tar` 同步；真窗口人工验收 / CI 双平台归人工或 VM、不代签。

## 1. 参考对照与规格

- [x] 1.1 用固定提交 `f66d2830` 的只读核实结论复核上游锚（`src/sim/spells.ts:7-15,36,74,80,81,114,234,391-394,504-505,511-513,516-541,696,728,870-873,1004,1054-1055,1067-1098,1150-1172,1231-1236,1641,1693,1696,1705,1776-1779,1798,1813,1820,1826,2139,2363-2364` 与 `src/sim/world.ts:5238,18411,20822,23092-23098,23363,23368,23404,24545,24553,24573,24574-24598,24611-24612,24701,25873`），把本会话 `reference-researcher` 参考对照报告与 `openwar3-archaeologist` 考古对照报告（对话内产出）的结论（两层标记、不借鉴清单、参考缺口、`WarsmashModEngine` 语义边界、`UPSTREAM.md:14` 是 WarsmashModEngine / `:13` 是 rts_kernel_cs）逐条落 `design.md`「## 参考项目对照」，并复用 C18 `decision-memo.md` C3 / C6、01 篇 / 06 篇 / C18 `design.md` 既有已核锚与本项目 `ability_spellapi_rules.rs` / `ability_semantics.rs` / `ability_code_semantics.rs` / `ability_targeting.rs` / `ability_conditional.rs` 现状锚。验证：`openspec validate ability-spellapi-action-shapes --strict` 通过。
- [x] 1.2 规格门：`critic` 按清单第 7 / 10 项审四件套一致性并出报告，由用户本会话放行后把 `status: approved` + 实算四件套指纹写入 `decision-memo.md`；复核 D1–D3 方案取舍「待确认项」不冒充已拍板。验证：`python -c "import sys; sys.path.insert(0,'tools/scripts'); import verify_all as v; print(v.spec_gate_check())"` 输出 True。

## 2. 五类动作逐 code 形状静态表（D1）

- [x] 2.1 扩展 `crates/w3-core/src/ability_spellapi_rules.rs` 的 `SpellApiAction` 追加 5 变体（`ApplyBuff` / `SpellHeal` / `AddSpellField` / `LaunchWave` / `RequestSummon`），按 **code 字面量稳定序**追加 95 条动作规则 / 90 code（`applyBuff` 62 / `spellHeal` 11 / `addSpellField` 15 / `launchWave` 3 / `requestSummon` 4 合计 95 条动作规则、去重 90 code，全部在 213 真 code 白名单内、69 个有 C11 槽位真值、6 个已被 C18 覆盖），含同 code 多动作则多条、同 code MUST 相邻成连续段，与既有 16 条合并为约 111 条规则组 / 99 个 unique code（6 个 code 与 C18 重叠、C18 条目保留且同 code 连续段相邻）；`spellapi_rule()` / `spellapi_rules_by_code()` 连续段查表形状不变（沿用 C18 代码门 residual ②「code 字面量稳定序」统一措辞）。验证：`cargo check --workspace`、code 字面量稳定序与同 code 连续段专项通过、`check_code_budget.py` `over_limit_files=0`（`ability_spellapi_rules.rs` 231 行 + 95 条动作规则后须放新模块或保持规则组文件 ≤2000 行）。
- [x] 2.2 逐条映射**既有** `EffectKind`：`applyBuff`→`BuffStat`(2) / `spellHeal`→`Heal`(1) / `addSpellField`→`Zone`(4)（`WAVE_FIELDS={AHbz,ANrf}` 或 `AREA_WAVE_RULES` 命中时用 `Wave`(15)）/ `launchWave`→`Wave`(15) / `requestSummon`→`Summon`(5) 或 `SummonUnit`(17)，逐条中文注释登记 [取舍] 映射依据与「不新增 `EffectKind` 码」；C2 码表与 `effect_kind_code()`（码 0–20）逐字节不动、不引新 `EffectKind` / proto 变体 / 明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / 依赖或子模块，四字符 code 仅是引擎自研逻辑分派键（ADR 0001 2026-12-26 复核记录，`NOTICE.md` 登记）；静态表按 C9 先例不进 `compute_defs_hash` 并登记已知限制。验证：`cargo check --workspace`、五类动作映射专项通过、`effect_kind_code()` 码 0–20 逐字节不动、`check_code_budget.py` `over_limit_functions=0`。

## 3. 既有追加点消费（D2）

- [x] 3.1 `spellapi_effects()` / `spellapi_rules_by_code()` 的查表与 `EffectDef` 派生链 MUST 语义不变：`semantics_by_code()` 白名单 + `wave_chain_field()` declared 门控双条件才激活、`amount` 由 `level.data[slot]` 与 `CODE_ACTION_SLOTS` 的 `ActionSlot { kind, slot }` 真值可表达部分派生（槽位优先同 `kind`、无配对回落 `AbilitySemantic.value_slot`）、`duration_frames` 由 `level.duration_frames`，只因规则组扩充使 90 个 code 在注入真值后产出对应原语效果；`ABILITY_BEHAVIOR_BITS` 稳定位序与 C10 六条精确规则优先不变、无 `.or_else` 绕过、不改 `conditional_effects()` 签名、稳定 `EntityId` 序不变；数值真值运行时读本机合法导出、不冻结进编译期默认常量（ADR 0004）。验证：`cargo check --workspace`、双门控与槽位配对专项通过、命中追加与 `compute_defs_hash` 内容身份不变专项通过、C18 链既有回归不退化。
- [x] 3.2 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture MUST 逐字节回落 C18 链；`Settlement` / `notify_creep_death` 单一死亡登记口径不变、不新增帧阶段 / 权威运行态字段 / 独立随机源；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中且框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4）。验证：`cargo check --workspace`、命中 / 未命中回落专项（含未登记 code 反例）通过、R1.4 判据与双实例逐帧 `compute_state_hash()` / `capture_snapshot()` 一致、`first_difference()` 为 `None`。

## 4. 专项回归与形态①（D3）

- [x] 4.1 在 `crates/w3-core/tests/ability_spellapi_action_shapes.rs` 落规则组稳定 code 字面量序、同 code 多动作连续段、五类动作映射到既有码表且 `effect_kind_code()` 不变三项，含形态①「测试内构造反例 + 元断言防退化」（让规则组非稳定序 / 同 code 不连续的缺陷态必失败、新实现必通过）。验证：新增 ≥3 项通过、元断言对该缺陷态真实 `FAILED`、派生 helper 无第二套查表口径。
- [x] 4.2 补 `spellapi_effects()` 双门控与槽位配对（含反例元断言）、命中 / 未命中回落 C18 链（含未登记 code 反例）、`compute_defs_hash` 内容身份不变与反例元断言（让双门控失效、未登记 code 也追加、槽位错配的旧实现必失败）。验证：新增 ≥2 项通过、元断言防退化、中性夹具逐字节回落 C18 链、`first_difference()` 为 `None`。
- [x] 4.3 完成专项 ≥8 项：`EffectKind` 码表（C2 码 0–20）/ 三版本号仍 24 / golden hash 两次实跑一致、`compute_defs_hash` 内容身份不变、双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、R1.4 不可移动性不动；golden hash 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C18「按新实现两次实跑复核同值」口径，不冒充逐字节不变也不冒充已换值）。验证：`cargo test -p w3-core --test ability_spellapi_action_shapes` 全绿、`first_difference()` 为 `None`、专项 ≥8 项通过。
- [x] 4.4 保持 `EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动、proto / 线格式（ADR 0005）不变、`compute_defs_hash` 布局不变、四处同步与三版本号仍 24 不 bump；编译期静态表按 C9 先例不进 `compute_defs_hash` 并登记已知限制；**形态①第一证据**：测试内反例元断言覆盖规则组非稳定序 / 同 code 不连续、双门控失效、未登记 code 也追加、槽位错配四缺陷态。验证：C18 链专项回归不退化、双实例逐帧哈希 / 快照一致、golden hash 两次实跑一致、形态①元断言让四缺陷态真实 `FAILED`。

## 5. VM 全量验收与反向验证

- [x] 5.1 Debian13 VM（`rust-toolchain.toml` 固定 1.101.0 / rustfmt 1.12.0，与 CI 同版）：`cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism -- --nocapture`（涉及确定性代码 MUST 重跑）、`cargo fmt --all` 后 `cargo fmt --all -- --check`、`python tools/scripts/check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_porting_docs.py`、`openspec validate --specs`；复核三版本号仍 24、四处同步不变、`EffectKind` 码表逐字节不动、`apply_ability_effect` 仍 196 行 / `apply_extended_ability_effect` 仍 174 行 / `ability_conditional.rs` 既存函数不超 200 / 规则组文件 ≤2000 行、golden hash 按新实现两次实跑复核同值、中性夹具逐字节回落 C18 链。验证：VM 全绿、输出留档 `decision-memo.md`「## 验证记录（apply 收尾占位）」。
- [x] 5.2 **形态①「改坏验红」A-B 双证据第二证据**：在 VM 刻意改坏被测代码（把规则组改成非稳定序 / 同 code 不连续、把 `spellapi_effects()` 双门控去掉或令未登记 code 也追加、把槽位配对改成固定 `slot 0`），跑 4.1 / 4.2 / 4.3 专项回归得到 `FAILED`，恢复后全绿；与「测试内反例元断言」共同构成 `CODEBUDDY.md §5` 形态①双证据，命令输出回填 `decision-memo.md`。验证：`decision-memo.md` 登记 A-B 输出与 §5 形态①结论、由 `critic` 清单第 11 项③复核。

## 6. 文档与规格同步

- [x] 6.1 **规则文档同步核对**：按 `WC3-MELEE-RULES.md §14` 第 5 条在 `decision-memo.md` 的「## 规则文档同步」小节给出结论，就地更新 §15 变更记录与附录「规则 → 实现覆盖对照」R6 行末列，同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8；实现状态仍按三态判定为「部分落地」、不升级，不改 `R-x.y` 条文 / S1–S6 与 N1–N6 范围 / 参考项目数量。验证：`openspec validate --specs`、`check_encoding.py` 通过。
- [x] 6.2 **移植文档同步**（文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-27`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md` 第 25 条，顺延 C18 第 24 条，实际编号由 `port-doc-syncer` 顺延核定）：tasks 全勾之后、归档之前由 `port-doc-syncer` 按 token 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚（`SpellApi` 词汇表 / `SPELL_HANDLERS` / 5 类动作调用点 / `d(lvl,0)` / `WAVE_FIELDS` / `SPELL_HANDLERS` 213 真 code 计数）与结论（五类动作逐 code 形状规则组、既有追加点消费语义不变、形态①双证据、两层标记），四份索引 `updated` 与 reports 索引同步（就地更新、编号不重排），并把「## 移植文档同步」结论写进 `decision-memo.md`。验证：`python tools/scripts/check_porting_docs.py` `violations=0`。
- [x] 6.3 归档前核对资产与法律边界：`git ls-files` 无暴雪资产 / MPQ 派生数值真值表 / 导出数据目录入库、`NOTICE.md` 登记来源与许可证；`critic` 代码门（全清单）复核参考对照、规则文档同步、考古锚边界与 §5 反向验证双证据；真窗口人工验收 / CI 双平台归人工或 VM、不标通过。验证：资产扫描与代码门报告通过（CI 双平台与真窗口人工验收归人工或 VM、不代签）。

## Workflow follow-up

- 归档时把 `ability-system` 的 ADDED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成（提交信息描述中文），`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
