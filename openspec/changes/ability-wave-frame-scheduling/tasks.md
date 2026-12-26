# Tasks

> C17 独立 change。用户 2026-12-26 本会话「已推送。继续」延续放行连续批次，延续 C1→C16 的独立 OpenSpec change + 规格门模式；承接 C15 代码门 residual ②（槽位真值口径分叉）与 ③（逐帧波次调度的整数帧表达宽于实现），C14/C15/C16 均已归档、不碰其目录。业务规则引用 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`（`R1.4` 为特别校验编号），1.0 范围 S1–S6 不变。编译 / 测试 / 格式化 / 全量门禁一律在 Debian13 VM 执行，本机只做文件编辑与 `tar` 同步；真窗口人工验收 / CI 双平台归人工或 VM、不代签。

## 1. 参考对照与规格

- [x] 1.1 用 `git show f66d2830:<path>` 复核 `openwar3` 固定提交锚（`src/sim/world.ts:23092,23368-23449,23404,23407,23817-23857,23829,23847,23857,37982,37984`、`src/sim/spells.ts:1004,1054-1056,1067-1097,870-873,516-600,2570,2580,2589`），把本会话参考对照结论（两层标记、不借鉴清单、参考缺口、WarsmashModEngine 语义边界）逐条落 `design.md`「## 参考项目对照」，并复用 C15 `decision-memo.md` C7 / 01 篇 / 06 篇既有已核锚与本项目 `wave_field()` / `wave_schedule()` 现状锚。验证：`openspec validate ability-wave-frame-scheduling --strict` 通过。
- [x] 1.2 规格门：`critic` 按清单第 7 / 10 项审四件套一致性并出报告，由用户本会话放行后把 `status: approved` + 实算四件套指纹写入 `decision-memo.md`；复核 D1–D3 方案取舍「待确认项」不冒充已拍板。验证：`python -c "import sys; sys.path.insert(0,'tools/scripts'); import verify_all as v; print(v.spec_gate_check())"` 输出 True。

## 2. `ChainState` 波次预算真值驱动（D1）

- [x] 2.1 把 `crates/w3-core/src/sim_match_combat.rs:1076-1086` 的 `BehaviorKind::Wave` / `BehaviorKind::ChainBounce` 分支的 `bounces` / `remaining` 由 `constants.chain_bounces.max(1)` / `constants.zone_frames.max(1)` 改为经文件级 helper / 新模块由 `wave_field(level)` 的 `waves` / `interval_frames`、`wave_schedule()`、`EffectDef.duration_frames` 与 C10 `Chain` 规则真值派生（按 30 Hz 整数帧与既有引擎预算钳制）；`ChainState` 结构 / `AbilitySystemState` / `compute_state_hash` / 快照 / `first_difference()` / 恢复四处同步一律不动、零新增权威运行态字段。验证：`cargo check --workspace`、`check_code_budget.py` `over_limit_functions=0` 且 `apply_ability_effect` 仍 196 行、C16 链注入回归不退化。
- [x] 2.2 派生收益单一出口：预算 helper 只在 `wave_field(level)` / `wave_schedule()` 同源派生，无等级真值 / 缺表 / 合成 fixture MUST 逐字节回落 C16 链；数值真值运行时读本机合法导出表、不冻结进编译期默认常量（ADR 0004）；不新增帧阶段 / 权威字段 / 独立随机源、不引 `tick(dt)` 浮点秒制。验证：`cargo check --workspace`、缺表 / 空表回落回归不退化、`first_difference()` 为 `None`。
- [x] 2.3 专项回归先在 `crates/w3-core/tests/ability_wave_frame_scheduling.rs` 落 `ChainState.bounces` / `remaining` 真值驱动与稳定 `EntityId` 序判据，含形态①「测试内构造反例 + 元断言防退化」（让旧常量预算实现必失败、新实现必通过）。验证：新增 ≥2 项通过、元断言对 `constants.*.max(1)` 旧实现真实 `FAILED`、派生 helper 无第二套口径。

## 3. 逐帧调度闭环（D2）

- [x] 3.1 把 `crates/w3-core/src/sim_match_state.rs:129-136` 的 `chains` 逐帧递减与 `crates/w3-core/src/sim_match_items_faction.rs:1218-1250` 的 `advance_faction_mechanics_abilities` 链式扣血改为按 `ChainState.bounces` / `remaining` 的 30 Hz 整数帧整除关系判定「该帧是否为一波 / 一跳」，逐帧波次 ≤ 预算且 `BTreeSet<EntityId>` 稳定序不变；`Settlement` / `notify_creep_death` 单一死亡登记口径不变。验证：`cargo check --workspace`、逐帧波次 ≤ 预算与稳定 `EntityId` 序专项通过、C16 链既有逐帧回归不退化。
- [x] 3.2 命中时用 `chain.ability` 查 `FrozenDefinitions.abilities()` 的 `levels` 与 `wave_field()` 派生每跳金额，复用 `settled_wave_amount()` 的 Q47.16 整数均分与建筑减伤纯函数；无真值 MUST 回落既有 `combat.chain_bounce_damage_per_tick` 常量、中性夹具逐字节回落 C16 链；不引 `f64` / `Math.hypot` / `api.rng()` / `WaveImpact` 对象展开 / art / `dot` / `stun` / `halfRing` / `pctOfMax` / `spellTypeMult`。验证：`cargo check --workspace`、每跳金额真值与中性回落专项通过、建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中且框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4）、`check_code_budget.py` `over_limit_functions=0`。
- [x] 3.3 专项回归补逐帧波次 ≤ 预算且稳定 `EntityId` 序、`combat.chain_bounce_damage_per_tick` 中性回落、缺表 / 合成 fixture 逐字节回落 C16 链与反例元断言（让恒常量扣血、每帧无判定全额扣血旧实现必失败）。验证：新增 ≥2 项通过、元断言防退化、双实例逐帧 `compute_state_hash()` / `capture_snapshot()` 一致。

## 4. 槽位真值口径统一与专项回归含形态①（D3）

- [x] 4.1 把 `crates/w3-core/src/ability_conditional.rs::code_slot_effects()` 对 `EffectKind::Wave` 的槽位金额与 `wave_field()` 的 DataB（`level.data[1]`）统一到单一派生源（登记 **DataB 优先 [取舍]**，或按 `CODE_ACTION_SLOTS` 的 `ActionSlot.slot` 与 `wave_field` 同源派生），不得两处各读不同槽位造成静默分叉；不复制 TS 源文件 / 不引依赖或子模块 / 不升级 `EffectKind` 或 proto 变体 / 不冻结槽位真值进编译期默认常量。验证：`cargo check --workspace`、`data[1] != data[2]` 区分性专项断言证明激活态走 DataB、C15 槽位与效果链既有回归不退化。
- [x] 4.2 完成 `crates/w3-core/tests/ability_wave_frame_scheduling.rs` ≥8 项：`ChainState.bounces` / `remaining` 真值驱动、逐帧波次 ≤ 预算且稳定 `EntityId` 序、每跳金额按 `wave_field` 真值（含反例元断言）、`combat.chain_bounce_damage_per_tick` 中性回落、缺表 / 合成 fixture 逐字节回落 C16 链、双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`EffectKind` 码表（C2 码 0–20）与三版本号仍 24 / golden hash 两次实跑一致、`data[1] != data[2]` 区分性断言。验证：专项 ≥8 项通过、`cargo test -p w3-core --test ability_wave_frame_scheduling` 全绿、`first_difference()` 为 `None`。
- [x] 4.3 保持 `EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动、proto / 线格式（ADR 0005）不变、`compute_defs_hash` 布局不变、四处同步与三版本号仍 24 不 bump；golden hash 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C16「按新实现两次实跑复核同值」口径，不冒充逐字节不变也不冒充已换值）；编译期静态表按 C9 先例不进 `compute_defs_hash` 并登记已知限制；**形态①第一证据**：测试内反例元断言覆盖旧常量预算 / 恒常量扣血 / 两处各读不同槽位三缺陷态。验证：C16 链专项回归不退化、双实例逐帧哈希 / 快照一致、golden hash 两次实跑一致、形态①元断言让三缺陷态真实 `FAILED`。

## 5. VM 全量验收与反向验证

- [x] 5.1 Debian13 VM：`cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism -- --nocapture`（涉及确定性代码 MUST 重跑）、`cargo fmt --all` 后 `cargo fmt --all -- --check`、`python tools/scripts/check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_porting_docs.py`、`openspec validate --specs`；复核三版本号仍 24、四处同步不变、`EffectKind` 码表逐字节不动、`apply_ability_effect` 仍 196 行且 `apply_extended_ability_effect` 等既存函数不超 200、golden hash 按新实现两次实跑复核同值，中性夹具逐字节回落 C16 链。验证：VM 全绿、输出留档 `decision-memo.md`「## 验证记录（apply 收尾占位）」。
- [x] 5.2 **形态①「改坏验红」A-B 双证据第二证据**：在 VM 刻意改坏被测代码（把预算 helper 改回 `constants.*.max(1)`、把逐帧判定改成每帧全额扣血、把 `code_slot_effects()` 的 `EffectKind::Wave` 金额改回 `data[2]`），跑 2.3 / 3.3 / 4.1 / 4.2 专项回归得到 `FAILED`，恢复后全绿；与「测试内反例元断言」共同构成 `CODEBUDDY.md §5` 形态①双证据，命令输出回填 `decision-memo.md`。验证：`decision-memo.md` 登记 A-B 输出与 §5 形态①结论、由 `critic` 清单第 11 项③复核。

## 6. 文档与规格同步

- [x] 6.1 **规则文档同步核对**：按 `WC3-MELEE-RULES.md §14` 第 5 条在 `decision-memo.md` 的「## 规则文档同步」小节给出结论，就地更新 §15 变更记录与附录「规则 → 实现覆盖对照」R6 行末列，同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8；实现状态仍按三态判定为「部分落地」、不升级，不改 `R-x.y` 条文 / S1–S6 与 N1–N6 范围 / 参考项目数量。验证：`openspec validate --specs`、`check_encoding.py` 通过。
- [x] 6.2 **移植文档同步**（文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-26`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md` 第 23 条，顺延 C16 第 22 条，实际编号由 `port-doc-syncer` 顺延核定）：tasks 全勾之后、归档之前由 `port-doc-syncer` 按 token 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚（`tickSpellFields` 的 `timer` / `done`、`landWave` 的 `each` / `buildingReduction` / `spellTypeMult`、`waveSchedule` / `waveField` / `WAVE_FIELDS` / `SpellFieldInit`）与结论（逐帧波次整数帧调度闭环、槽位 DataB 优先 [取舍]、每跳金额真值驱动、形态①双证据），四份索引 `updated` 与 reports 索引同步（就地更新、编号不重排），并把「## 移植文档同步」结论写进 `decision-memo.md`。验证：`python tools/scripts/check_porting_docs.py` `violations=0`。
- [ ] 6.3 归档前核对资产与法律边界：`git ls-files` 无暴雪资产 / MPQ 派生数值真值表 / 导出数据目录入库、`NOTICE.md` 登记来源与许可证；`critic` 代码门（全清单）复核参考对照、规则文档同步、考古锚边界与 §5 反向验证双证据；真窗口人工验收 / CI 双平台归人工或 VM、不标通过。验证：资产扫描与代码门报告通过（CI 双平台与真窗口人工验收归人工或 VM、不代签）。

## Workflow follow-up

- 归档时把 `ability-system` 的 ADDED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成（提交信息描述中文），`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
