# Tasks

> C13 独立 change。用户 2026-12-26「继续按照 opnewar3（即 openwar3）业务逻辑源码用 rust 完整实现技能业务逻辑」放行，延续 C1→C12 的独立 OpenSpec change 批次模式；承接 C12 收尾登记的「共享 helper / 运行时 `ctx` / `SpellApi` 状态依赖 / `lvl.area` / `def.code` 分支」后续范围。业务规则引用 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`，1.0 范围 S1–S6 不变。编译 / 测试 / 格式化 / 全量门禁一律在 Debian13 VM 执行，本机只做文件编辑与 `tar` 同步；真窗口人工验收 / CI 双平台归人工或 VM、不代签。

## 1. 参考对照与规格

- [x] 1.1 用 `git show f66d2830:<path>` 复核 `openwar3` 固定提交锚（`spells.ts:36-74,114,234,870-873,1027-1062,1054-1056,516-570,686-688,814,819,1004,1067-1097,1083,1100-1119,1645-1696,1733-1748,3638-3640,5142`、`world.ts:24436-24455,24547,18784,18848,18808-18853,23104-23133,23092-23101,23368-23443,23817-23857,5151-5154`、`sim/targeting.ts:47-98`、`data/abilities.ts:60-67,131-141,268-297,1389,1630-1715,1667,1685,1969-1972`、`data/objectData.ts:825-832,861-875,990-1016`），把 `reference-researcher` 对照报告与 `openwar3-archaeologist` 考古结论（两层标记、不借鉴清单、参考缺口、WarsmashModEngine `targetsAllowed` 语义边界）逐条落 `design.md`「## 参考项目对照」。验证：`openspec validate ability-area-wave-targeting --strict` 通过。
- [x] 1.2 规格门：`critic` 按清单第 7 / 10 项审四件套一致性并出报告，由用户本会话放行后把 `status: approved` + 四件套指纹写入 `decision-memo.md`；复核 D1–D3 方案取舍「待确认项」不冒充已拍板。验证：`python -c "import sys; sys.path.insert(0,'tools/scripts'); import verify_all as v; print(v.spec_gate_check())"` 输出 True。

## 2. `lvl.area` / `range_raw` 与多波字段调度承接（D1）

- [x] 2.1 在 `sim_match_combat.rs` 的 Zone 构造点把 `constants.point_radius_raw` 取值改为由 `level.area_raw`（不可用时 `range_raw` / 既有常量中性回落）写入 `ZoneState.radius_raw`；波数 / 波间隔按 `waveSchedule` 口径折 30 Hz 整数帧，用 `EffectDef.duration_frames` / `ZoneState.remaining` / `beneficiaries` 表达，波次金额取 `level.data[slot]`；纯整数帧与 `SimFixed` Q47.16、不引 `f64` / 秒制 / 独立随机源。验证：`cargo check --workspace`、`tools/scripts/check_code_budget.py` 不超阈值、C10/C11/C12 既有专项回归不退化。
- [x] 2.2 把 C10 `ConditionalRule::Wave`（`ability_conditional.rs:137-147`）改用 waveSchedule 口径（`d(lvl,0,6)` 对应 `data[0]` 槽、`max(0, castTime)` 对应 `cast_frames`，保底属 `[取舍]` 并登记），保证 `tickSpellFields` / `landWave` 形状与既有 `WAVE_FIELDS={AHbz,ANrf}` 一致；不改 `EffectKind` / proto 变体、不改 `compute_defs_hash` 布局。验证：`cargo check --workspace`、C10 `ability_semantics_dispatch.rs` 与 C12 `ability_residual_truth.rs` 全绿。
- [x] 2.3 专项回归：区域半径真值生效（含合成常量反例元断言）、波数与波间隔整数帧调度、波次金额取 `level.data[slot]`、缺表 / 无 MetaData 槽位 / 合成 fixture 逐字节回落 C12 链、双实例逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致。验证：新增 ≥4 项通过、含形态①测试内反例元断言。

## 3. KIND / ALLEGIANCE 目标允许判据承接（D2）

- [x] 3.1 在 `w3-core` 新增编译期 FNV 词面稳定位表（与 `crates/w3-content/src/definitions.rs:1675-1692` 同口径折叠、零明文词表）与「该 `targs_mask` 是否含 air / ground / structure / organic / hero / ancient 与 self / friend / allies / enemy 等位」的纯函数，结合 `FactionUnitRole`（`faction_neutral.rs:224-237`）与既有权威单位 `owner` 派生 `admits` / `allows`；静态表按 C9 先例不进 `compute_defs_hash` 并登记已知限制，碰撞不可按词反查登记 `[取舍]`。验证：`cargo check --workspace`、`check_code_budget.py` 通过、位表与 content 折叠口径逐词比对一致。
- [x] 3.2 在 `apply_ability_effects()`（`sim_match_combat.rs:988` 起）与 `Zone` / `AreaDamage` / `Wave` 的 beneficiaries 过滤处统一消费同一判据；R1 特别校验：建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 因本判据获得 `Move` 资格，框选含建筑时 MUST 只为可移动单位生成 `Move`。验证：`cargo check --workspace`、既有目标池 / 效果链专项回归不退化、R1 相关回归全绿。
- [x] 3.3 专项回归：KIND 位（air / ground / structure / organic / hero / ancient）与 ALLEGIANCE 位（self / friend / allies / enemy）分别命中 / 不命中、两消费点判据一致、建筑不可移动反例、双实例逐帧哈希 / 快照一致、`targs_mask` 碰撞 [取舍] 如实登记。验证：新增 ≥4 项通过、含形态①测试内反例元断言。

## 4. `def.code` 分支与共享 handler 形状静态表承接（D3）

- [x] 4.1 按 `code_id` 稳定序追加「区域 / 波次 / 目标允许」编译期静态规则组，复用 `CODE_ACTION_SLOTS` / `ABILITY_SEMANTICS` / `CONDITIONAL_RULES` 的真值可表达部分；承接 `SPELL_HANDLERS` 共享绑定与 `def.code` 二次分派形状，不复制 TS 源文件、不做 `war3map.w3a` 覆盖、不引 JASS VM、不升级 `EffectKind` / proto 变体；alias 覆盖细分登记为后续独立项、不冒充 213 个 code 逐项对齐。验证：`cargo check --workspace`、`check_code_budget.py` 通过、规则组稳定序与既有静态表计数口径一致。
- [x] 4.2 专项回归：规则组命中 / 未命中回落 C12 链、稳定 `code_id` 序、静态表不计入 `compute_defs_hash` 的内容身份不变、双实例逐帧一致。验证：新增 ≥3 项通过、含形态①测试内反例元断言。

## 5. VM 全量验收与反向验证

- [x] 5.1 Debian13 VM：`cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism -- --nocapture`（涉及确定性代码 MUST 重跑）、`cargo fmt --all -- --check`、`python tools/scripts/check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_porting_docs.py`、`openspec validate --specs`；复核三版本号仍 24、四处同步不变与 golden hash `0xaf2ac97d2437a5dc` 两次实跑一致，中性夹具逐字节回落 C12 链。验证：VM 全绿、输出留档 `decision-memo.md`「## 验证记录（apply 收尾占位）」。
- [x] 5.2 **形态①「改坏验红」A-B 双证据**：在 VM 刻意改坏被测代码（如把 `radius_raw` 改回 `constants.point_radius_raw`、把 `admits` / `allows` 改成恒真、把静态规则组查表改成恒空），跑 2.3 / 3.3 / 4.2 专项回归得到 `FAILED`，恢复后全绿；与「测试内反例元断言」共同构成 §5 双证据，命令输出回填 `decision-memo.md`。验证：`decision-memo.md` 登记 A-B 输出与 §5 形态①结论。

## 6. 文档与规格同步

- [x] 6.1 **规则文档同步核对**：按 `WC3-MELEE-RULES.md §14` 第 5 条在 `decision-memo.md` 的「## 规则文档同步」小节给出结论，就地更新 §15 变更记录与附录「规则 → 实现覆盖对照」R6 / R12 行末列，同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8；实现状态仍按三态判定为「部分落地」、不升级，不改 `R-x.y` 条文 / S1–S6 与 N1–N6 范围 / 参考项目数量。验证：`openspec validate --specs`、`check_encoding.py` 通过。
- [x] 6.2 **移植文档同步**（文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-26`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md` 追加条目）：由 `port-doc-syncer` 按 token 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md`、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚与「区域/多波/目标允许/共享 handler 形状」结论，四份索引 `updated` 与 reports 索引同步；并把「## 移植文档同步」结论写进 `decision-memo.md`。验证：`python tools/scripts/check_porting_docs.py` `violations=0`。
- [ ] 6.3 归档前核对资产与法律边界：`git ls-files` 无暴雪资产 / MPQ 派生数值真值表 / 导出数据目录入库；`critic` 代码门（全清单）复核参考对照、规则文档同步、考古锚边界与 §5 反向验证双证据；真窗口人工验收 / CI 双平台归人工或 VM、不标通过。验证：资产扫描与代码门报告通过（CI 双平台与真窗口人工验收归人工或 VM、不代签）。

## Workflow follow-up

- 归档时把 `ability-system` 的 ADDED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成（提交信息描述中文），`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
