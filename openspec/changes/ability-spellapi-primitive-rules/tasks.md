# Tasks

> C18 独立 change。用户 2026-12-26 本会话「已推送。继续」延续放行连续批次，延续 C1→C17 的独立 OpenSpec change + 规格门模式；承接 C17 代码门 residual ③（门控口径边界 / declared 门控回落）与 ④（饱和态整除关系 / 首帧命中），并从 `openwar3` 固定提交 `f66d2830` 的 `src/sim/spells.ts::SPELL_HANDLERS` 承接 5 类 `SpellApi` 动作的 16 处调用点；C14–C17 均已归档、不碰其目录。业务规则引用 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`（`R1.4` 为特别校验编号），1.0 范围 S1–S6 不变。编译 / 测试 / 格式化 / 全量门禁一律在 Debian13 VM 执行，本机只做文件编辑与 `tar` 同步；真窗口人工验收 / CI 双平台归人工或 VM、不代签。

## 1. 参考对照与规格

- [x] 1.1 用固定提交 `f66d2830` 的只读核实结论复核上游锚（`src/sim/spells.ts:36-234,1696,1892,1913,2228,3386,3595,4408,4425,4901,2626,2997,2821,3387,3620,4557,4014,870-873,1645-1653,1689,1733-1748` 与 `src/sim/world.ts:18808-18853`），把本会话参考对照结论（两层标记、不借鉴清单、参考缺口、WarsmashModEngine 语义边界、`UPSTREAM.md:14` 是 WarsmashModEngine / `:13` 是 rts_kernel_cs）逐条落 `design.md`「## 参考项目对照」，并复用 C16 `decision-memo.md` C7 / 01 篇 / 06 篇 / C17 `design.md` 既有已核锚与本项目 `resolve_effects_with_semantics()` / `conditional_effects()` / `AREA_WAVE_RULES` / `SHARED_HANDLER_SHAPES` 现状锚。验证：`openspec validate ability-spellapi-primitive-rules --strict` 通过。
- [x] 1.2 规格门：`critic` 按清单第 7 / 10 项审四件套一致性并出报告，由用户本会话放行后把 `status: approved` + 实算四件套指纹写入 `decision-memo.md`；复核 D1–D3 方案取舍「待确认项」不冒充已拍板。验证：`python -c "import sys; sys.path.insert(0,'tools/scripts'); import verify_all as v; print(v.spec_gate_check())"` 输出 True。

## 2. 两个边界收口（D1）

- [x] 2.1 把 `crates/w3-core/src/ability_conditional.rs:274-279` 的 `wave_slot_amount()` 改为：在 `crates/w3-core/src/ability_wave_field.rs:142-149` 的 `wave_chain_field()` declared 门控未激活时逐字节回落 C16 的 `level.data[slot.min(8)]` 口径（`data[2]≠0` 且 `data[0]` / `data[1]` / `cast_frames` 为 0 的定义层夹具 Wave 段金额不再静默变 0），门控激活时保持 C17 DataB 优先 [取舍] 单一金额源；登记 **declared 门控回落 [取舍]**，不得两处各读不同槽位造成静默分叉、不冻结数值真值进编译期默认常量（ADR 0004）。验证：`cargo check --workspace`、`data[2]≠0` 区分性专项断言证明新 `data[2]` / 旧 0 不同、C17 链激活态回归不退化。
- [x] 2.2 把 `crates/w3-core/src/ability_wave_field.rs:196-200` 的 `is_wave_frame()` 改为在 `wave_chain_frames()` 的 `saturating_mul` 令 `remaining` 触顶 `u32::MAX` 时仍能命中首帧（例如 `remaining / bounces` 的 u64 整除等价式或显式首帧条件），纯 `u64` 整数、无 `f64` / 浮点 / 除零、不引 `api.rng()` / `tick(dt)` 浮点秒制；`ChainState` 结构 / `AbilitySystemState` / `compute_state_hash` / 快照 / `first_difference()` / 恢复四处同步一律不动、零新增权威运行态字段；新增逻辑放文件级 helper / 新模块守 `check_code_budget.py`。验证：`cargo check --workspace`、饱和首帧命中且波次仍落地的专项通过、中性夹具逐字节回落 C17 链、`first_difference()` 为 `None`。

## 3. `SpellApi` 逐 code 原语规则组（D2）

- [x] 3.1 在 `crates/w3-core/src/ability_targeting.rs`（或新模块）按 `code_id` 稳定序追加编译期静态规则组 `SPELLAPI_PRIMITIVE_RULES`（16 条，字段含 `code: DefId` 与 `primitive: EffectKind` / 动作标志），把 `dispel`（`AIdc AIdi Aadm Adch Adis Adtn Advm Aprg`）/ `endBuffGroup`（`AEsf AEtq`）/ `burnMana`（`AEmb Aabs Adtn Aste`）/ `holdPosition`（`Ashm`）/ `dismissSummons`（`AOsf`）映射到既有 `EffectKind`（`Dispel` / `RemoveBuffCategory` / `Damage` 等），`Adtn` 两类动作按 2 条规则登记；提供文件级查表 helper（同 `area_wave_rule()` 线性查表、表长固定、无运行时 IO）。验证：`cargo check --workspace`、`code_id` 稳定序专项通过、C2 码表与 `effect_kind_code()`（码 0–20）逐字节不动、`check_code_budget.py` `over_limit_functions=0`。
- [x] 3.2 在 `crates/w3-core/src/ability_conditional.rs` 的 `resolve_effects_with_semantics()`（`:201-251`）或 `conditional_effects()`（`:335-371`）的既有追加点按 `def.semantic_code` 查表附加 `EffectDef`：`amount` / `duration_frames` 由 `level.data[slot]` 与 `CODE_ACTION_SLOTS` 的 `ActionSlot { kind, slot }` 真值可表达部分派生，稳定 `EntityId` 序不变、不改既有消费点签名；规则组按 C9 先例不进 `compute_defs_hash` 并登记已知限制；不复制 TS 源文件 / 不引依赖或子模块 / 不引入明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / 新 `EffectKind` 或 proto 变体 / 不冻结槽位真值进编译期默认常量。验证：`cargo check --workspace`、命中追加与 `compute_defs_hash` 内容身份不变专项通过、C17 链既有回归不退化。
- [x] 3.3 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture MUST 逐字节回落 C17 链；`Settlement` / `notify_creep_death` 单一死亡登记口径不变、不新增帧阶段 / 权威字段 / 独立随机源；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中且框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4）。验证：`cargo check --workspace`、命中 / 未命中回落专项通过、R1.4 判据与双实例逐帧 `compute_state_hash()` / `capture_snapshot()` 一致。

## 4. 专项回归与形态①（D3）

- [x] 4.1 在 `crates/w3-core/tests/ability_spellapi_primitive_rules.rs` 落 declared 门控回落定义层夹具（`data[2]≠0` 区分性反例）与饱和触顶 `u32::MAX` 首帧命中且波次仍落地两项，含形态①「测试内构造反例 + 元断言防退化」（让无条件取 `data[1]`、饱和首帧不命中两缺陷态必失败、新实现必通过）。验证：新增 ≥2 项通过、元断言对两缺陷态真实 `FAILED`、派生 helper 无第二套口径。
- [x] 4.2 补规则组稳定 `code_id` 序、命中 / 未命中回落 C17 链（含未登记 code 反例）、`compute_defs_hash` 内容身份不变与反例元断言（让规则组未登记 code 也追加的旧实现必失败）。验证：新增 ≥2 项通过、元断言防退化、中性夹具逐字节回落 C17 链、`first_difference()` 为 `None`。
- [x] 4.3 完成专项 ≥8 项：既有 `EffectKind` 码表（C2 码 0–20）/ 三版本号仍 24 / golden hash 两次实跑一致、`compute_defs_hash` 内容身份不变、双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、R1.4 不可移动性不动。验证：`cargo test -p w3-core --test ability_spellapi_primitive_rules` 全绿、`first_difference()` 为 `None`、专项 ≥8 项通过。
- [x] 4.4 保持 `EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动、proto / 线格式（ADR 0005）不变、`compute_defs_hash` 布局不变、四处同步与三版本号仍 24 不 bump；golden hash 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C17「按新实现两次实跑复核同值」口径，不冒充逐字节不变也不冒充已换值）；编译期静态表按 C9 先例不进 `compute_defs_hash` 并登记已知限制；**形态①第一证据**：测试内反例元断言覆盖无条件取 `data[1]` / 饱和首帧不命中 / 未登记 code 也追加三缺陷态。验证：C17 链专项回归不退化、双实例逐帧哈希 / 快照一致、golden hash 两次实跑一致、形态①元断言让三缺陷态真实 `FAILED`。

## 5. VM 全量验收与反向验证

- [x] 5.1 Debian13 VM：`cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism -- --nocapture`（涉及确定性代码 MUST 重跑）、`cargo fmt --all` 后 `cargo fmt --all -- --check`、`python tools/scripts/check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_porting_docs.py`、`openspec validate --specs`；复核三版本号仍 24、四处同步不变、`EffectKind` 码表逐字节不动、`apply_ability_effect` 仍 196 行 / `apply_extended_ability_effect` 仍 174 行 / `ability_conditional.rs` 既存函数不超 200、golden hash 按新实现两次实跑复核同值，中性夹具逐字节回落 C17 链。验证：VM 全绿、输出留档 `decision-memo.md`「## 验证记录（apply 收尾占位）」。
- [x] 5.2 **形态①「改坏验红」A-B 双证据第二证据**：在 VM 刻意改坏被测代码（把 `wave_slot_amount()` 改回无条件 `data[1]`、把 `is_wave_frame()` 改回触顶不命中的整除判定、把查表追加点改成未登记 code 也追加），跑 4.1 / 4.2 / 4.3 专项回归得到 `FAILED`，恢复后全绿；与「测试内反例元断言」共同构成 `CODEBUDDY.md §5` 形态①双证据，命令输出回填 `decision-memo.md`。验证：`decision-memo.md` 登记 A-B 输出与 §5 形态①结论、由 `critic` 清单第 11 项③复核。

## 6. 文档与规格同步

- [x] 6.1 **规则文档同步核对**：按 `WC3-MELEE-RULES.md §14` 第 5 条在 `decision-memo.md` 的「## 规则文档同步」小节给出结论，就地更新 §15 变更记录与附录「规则 → 实现覆盖对照」R6 行末列，同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8；实现状态仍按三态判定为「部分落地」、不升级，不改 `R-x.y` 条文 / S1–S6 与 N1–N6 范围 / 参考项目数量。验证：`openspec validate --specs`、`check_encoding.py` 通过。
- [x] 6.2 **移植文档同步**（文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-26`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md` 第 24 条，顺延 C17 第 23 条，实际编号由 `port-doc-syncer` 顺延核定）：tasks 全勾之后、归档之前由 `port-doc-syncer` 按 token 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚（`SpellApi` 词汇表 / `SPELL_HANDLERS` / 5 类动作调用点 / `d(lvl,i,def)` / 共享绑定 / `targetAllowedAfterKind` 边界）与结论（逐 code 原语规则组、declared 门控回落 [取舍]、饱和首帧承保、形态①双证据），四份索引 `updated` 与 reports 索引同步（就地更新、编号不重排），并把「## 移植文档同步」结论写进 `decision-memo.md`。验证：`python tools/scripts/check_porting_docs.py` `violations=0`。
- [ ] 6.3 归档前核对资产与法律边界：`git ls-files` 无暴雪资产 / MPQ 派生数值真值表 / 导出数据目录入库、`NOTICE.md` 登记来源与许可证；`critic` 代码门（全清单）复核参考对照、规则文档同步、考古锚边界与 §5 反向验证双证据；真窗口人工验收 / CI 双平台归人工或 VM、不标通过。验证：资产扫描与代码门报告通过（CI 双平台与真窗口人工验收归人工或 VM、不代签）。

## Workflow follow-up

- 归档时把 `ability-system` 的 ADDED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成（提交信息描述中文），`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
