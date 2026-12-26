# Tasks

> C15 独立 change。用户 2026-12-26「已推送。继续完整实现技能模块功能，可以分多个 change 或 git 提交，具体你看情况拆分，中间不要再停下来问我了」放行连续多批次，延续 C1→C14 的独立 OpenSpec change 批次模式；承接 C13 代码门 residual 与 01 篇 §8 / 06 篇 §7 登记的剩余固有盲区（`waveField` DataB–F 槽位、`tickSpellFields` / `landWave` 波次结算、`SpellApi` 状态依赖）中的**波次字段结算**，C14 `ability-target-flags-canonical` 并行 apply 的目录不碰。业务规则引用 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`，1.0 范围 S1–S6 不变。编译 / 测试 / 格式化 / 全量门禁一律在 Debian13 VM 执行，本机只做文件编辑与 `tar` 同步；真窗口人工验收 / CI 双平台归人工或 VM、不代签。

## 1. 参考对照与规格

- [x] 1.1 用 `git show f66d2830:<path>` 复核 `openwar3` 固定提交锚（`src/sim/spells.ts:516-600,1004,1054-1056,1067-1097,1083,1090-1096,870-873,814,819,686,691,511`、`src/sim/world.ts:23092,23114,23368-23449,23404,23407,23817-23857,23829,23857,37982,37984`），把本会话 `reference-researcher` 对照报告（两层标记、不借鉴清单、参考缺口、WarsmashModEngine 语义边界）逐条落 `design.md`「## 参考项目对照」，并复用 01 篇 §8 / 06 篇 §7 既有已核锚与本机合法导出表槽位口径。验证：`openspec validate ability-wave-field-settlement --strict` 通过。
- [x] 1.2 规格门：`critic` 按清单第 7 / 10 项审四件套一致性并出报告，由用户本会话放行后把 `status: approved` + 实算四件套指纹写入 `decision-memo.md`；复核 D1–D3 方案取舍「待确认项」不冒充已拍板。验证：`python -c "import sys; sys.path.insert(0,'tools/scripts'); import verify_all as v; print(v.spec_gate_check())"` 输出 True。

## 2. `waveField` 槽位真值消费（D1）

- [ ] 2.1 在 `crates/w3-core/src/ability_targeting.rs`（或新模块）新增编译期 `WaveField` 结构与纯函数 `wave_field(level) -> WaveField`：波数 / 波间隔复用 `wave_schedule()`（30 Hz 整数帧、`cast_frames.max(1)` 保底属 [取舍]）、每波伤害取 `data[1]`（DataB）、`building_reduction` 取 `data_fixed[3]`（DataD 的 Q47.16 raw）、`max_damage_per_wave` 取 `data[5]`（DataF）、区域半径取 `area_raw`（沿用 `zone_radius_raw()`）；零新增权威运行态字段 / 定义层表 / 运行时明文槽位表，不改 `compute_defs_hash` 布局。验证：`cargo check --workspace`、`check_code_budget.py` 不超阈值、C14 链既有 `ability_targeting` / 注入链回归不退化。
- [ ] 2.2 把 C10 `ConditionalRule::Wave` / C13 `wave_schedule()` 的 `Wave` 效果链金额改用 `data[1]` 真值（`crates/w3-core/src/ability_conditional.rs:137-151` 现为 `level.data[1]`，核对后如有差异如实登记）；`artPerWave` / `dot.dps` / `SHARD_GAP=0.05` / `SHARD_FALL=0.8` 秒制与表现字段登记 [取舍] 固有盲区、不承接；数值真值运行时读本机合法导出表、不冻结进编译期默认常量（ADR 0004）。验证：`cargo check --workspace`、C13 专项回归与目录注入测试不退化、`Wave` 效果链金额真值断言通过。
- [ ] 2.3 专项回归（先在 `crates/w3-core/tests/ability_wave_field_settlement.rs` 落）：`wave_field()` DataB / DataD / DataF 真值消费、波数与波间隔整数帧、区域半径真值 `area_raw` 优先、缺表 / 合成 fixture 中性回落 C14 链。验证：新增 ≥3 项通过、含形态①测试内反例元断言（旧硬编码金额必失败、新真值派生必通过）。

## 3. `landWave` 均分与 `buildingReduction` 结算（D2）

- [ ] 3.1 在 `crates/w3-core/src/sim_match_combat.rs` 的 `BehaviorKind::Wave` / `AreaDamage` / `Zone` 结算点按 `each = maxDamage>0 && hit.length*damage>maxDamage ? maxDamage/hit.length : damage`（`world.ts:23829`），用 `SimFixed` Q47.16 整数除法按既有 `ZoneState.beneficiaries`（`BTreeSet<EntityId>` 稳定序）数均分 `max_damage_per_wave`，再用定点乘施加 `building_reduction` 且仅对 `FactionUnitRole.is_building` 目标生效；新增逻辑优先放文件级 helper / 新模块，`apply_ability_effect` 已 196 行 MUST NOT 推过 200。验证：`cargo check --workspace`、`check_code_budget.py` `over_limit_functions=0`、三处结算点同源 helper 与稳定序一致。
- [ ] 3.2 用既有 `EffectDef.duration_frames`（30 Hz 整数帧）与 `ZoneState.remaining` 表达 `tickSpellFields` 的逐帧 `timer-=dt` / `done++`，不引 `tick(dt)` 浮点秒制 / `f64` / 墙钟 / 独立随机源 / 新权威字段；无 `maxDamage` 声明时回落 `effect.amount.max(0)`（C11/C12 口径），缺表 / 无 MetaData 槽位 / 合成 fixture 逐字节回落 C14 链；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 因本结算获得 `Move` 资格，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4）。验证：`cargo check --workspace`、C14 既有目标池 / 效果链专项回归不退化、R1 相关回归全绿、`first_difference()` 为 `None`。
- [ ] 3.3 专项回归补 `maxDamage` 按 beneficiaries 数 Q47.16 整数均分（含反例元断言）、`buildingReduction` 定点乘仅作用建筑（非建筑不受影响）、波次逐帧剩余整数帧、中性夹具逐字节回落 C14 链。验证：新增 ≥3 项通过、元断言防退化让「不除以 beneficiaries 数 / 减伤恒真」旧实现必失败。

## 4. 专项回归与形态①（D3）

- [ ] 4.1 完成 `crates/w3-core/tests/ability_wave_field_settlement.rs` ≥8 项：DataB/D/D/F 真值消费、均分与建筑减伤、波数 / 间隔整数帧、区域半径真值、缺表 / 中性夹具逐字节回落 C14 链、双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`EffectKind` 码表（C2 码 0–20）与三版本号仍 24、golden hash 两次实跑一致；含形态①「测试内反例元断言」与元断言防退化。验证：专项 ≥8 项通过、`cargo test -p w3-core --test determinism` 纳入 5.1 重跑。
- [ ] 4.2 保持 `EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动、proto / 线格式（ADR 0005）不变、`compute_defs_hash` 布局不变、四处同步与三版本号仍 24 不 bump；编译期 `WaveField` 结构按 C9 先例不进 `compute_defs_hash` 并登记已知限制；沿用 C14 重取后的新 golden hash 值，如本批实现导致 `defs_hash` 再变化则再次如实重取。验证：C14 链专项回归不退化、双实例逐帧哈希 / 快照一致、`first_difference()` 为 `None`。

## 5. VM 全量验收与反向验证

- [ ] 5.1 Debian13 VM：`cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism -- --nocapture`（涉及确定性代码 MUST 重跑）、`cargo fmt --all` 后 `cargo fmt --all -- --check`、`python tools/scripts/check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_porting_docs.py`、`openspec validate --specs`；复核三版本号仍 24、四处同步不变、`EffectKind` 码表逐字节不动、golden hash 两次实跑沿用 C14 重取后的新值（若本批致 `defs_hash` 变化则再次如实重取、不冒充逐字节不变），中性夹具逐字节回落 C14 链。验证：VM 全绿、输出留档 `decision-memo.md`「## 验证记录（apply 收尾占位）」。
- [ ] 5.2 **形态①「改坏验红」A-B 双证据**：在 VM 刻意改坏被测代码（把 `wave_field()` 改成恒零结构、把均分 helper 改成不除以 beneficiaries 数、把建筑判定改成恒真），跑 2.3 / 3.3 / 4.1 专项回归得到 `FAILED`，恢复后全绿；与「测试内反例元断言」共同构成 `CODEBUDDY.md §5` 双证据，命令输出回填 `decision-memo.md`。验证：`decision-memo.md` 登记 A-B 输出与 §5 形态①结论、由 `critic` 清单第 11 项③复核。

## 6. 文档与规格同步

- [ ] 6.1 **规则文档同步核对**：按 `WC3-MELEE-RULES.md §14` 第 5 条在 `decision-memo.md` 的「## 规则文档同步」小节给出结论，就地更新 §15 变更记录与附录「规则 → 实现覆盖对照」R6 行末列，同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8；实现状态仍按三态判定为「部分落地」、不升级，不改 `R-x.y` 条文 / S1–S6 与 N1–N6 范围 / 参考项目数量。验证：`openspec validate --specs`、`check_encoding.py` 通过。
- [ ] 6.2 **移植文档同步**（文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-26`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md` 第 21 条，顺延 C14 第 20 条）：tasks 全勾之后、归档之前由 `port-doc-syncer` 按 token 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md`、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚（`SpellFieldInit` / `waveField` DataB–F / `tickSpellFields` / `landWave`）与「波次字段真值消费 / 均分结算 / 形态①」结论，四份索引 `updated` 与 reports 索引同步（就地更新、编号不重排），并把「## 移植文档同步」结论写进 `decision-memo.md`。验证：`python tools/scripts/check_porting_docs.py` `violations=0`。
- [ ] 6.3 归档前核对资产与法律边界：`git ls-files` 无暴雪资产 / MPQ 派生数值真值表 / 导出数据目录入库、`NOTICE.md` 登记来源与许可证；`critic` 代码门（全清单）复核参考对照、规则文档同步、考古锚边界与 §5 反向验证双证据；真窗口人工验收 / CI 双平台归人工或 VM、不标通过。验证：资产扫描与代码门报告通过（CI 双平台与真窗口人工验收归人工或 VM、不代签）。

## Workflow follow-up

- 归档时把 `ability-system` 的 ADDED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成（提交信息描述中文），`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
