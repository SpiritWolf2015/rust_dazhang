# Design — ability-conditional-logic-and-ai-casting

## Context

见 `proposal.md` 的 Why / What Changes；本文件只写「怎么实现」。C9 已归档（`2026-12-26-ability-semantics-anchor-reconciliation`），按 `CODEBUDDY.md §9` 不改归档快照，用本独立 change 收口其 Non-Goals 三项。现状：`crates/w3-core/src/ability_semantics.rs:1132` 的 `semantic_effects()` 按 `value_slot` 取单值、`:43` 的 `ABILITY_SEMANTICS` 213 个真 code 键；`crates/w3-core/src/gameplay.rs:2785` 的 `resolve_effects()` 是效果链单一出口，`crates/w3-core/src/sim_match_combat.rs:982` 的 `apply_ability_effects()` 持有施法者 / 目标上下文；`crates/w3-content/src/metadata.rs:17` 的 `MetaDataField` 只解析 6 列；`crates/w3-core/src/sim_match_world.rs:1493` 的 `run_ai` 中性回落只发 `Gather`；`crates/w3-core/src/gameplay.rs:522` 的 `compute_defs_hash()` 对非空定义表追加编码段。

只读实测（本机合法导出，仓库外）：`Units/AbilityMetaData.json` 748 行 / 26 列，680 行有 `useSpecific`（286 组），`field=Data` 646 行，`data` 列 1–9 为 DataA..I 的 1-based 槽位，`displayName` 为 `WESTRING_AEVAL_*` 键；`Hbz1..6` 组 `AHbz,ACbz,ANrf,ACrf`、`Ocl1..3` 组 `AOcl,AOhw,ACcl,AChv,ANfl`、`Hhb1` 组 `AHhb`、`Udc1` 组 `AUdc,ACdc`。`Units/AbilityData.json` 实测 `AOcl` `DataC1=0.15`、`AOhw` `DataC1=0.25`、`AHbz` `DataA1=6`/`DataB1=30`/`Cast1=1`、`ANrf` `DataA1=6`/`DataB1=25`/`Cast1=1`；`Units/UnitBalance.json` 的 `type` 列有 82 行含 `undead` 分类词。以上均为 `[已核]` 结构事实；数值真值不冻结进权威定义、运行时读本机导出（ADR 0004）。

## Goals / Non-Goals

- **Goals**：三项能力可验证落地且守确定性契约（ADR 0002）、零资产口径（ADR 0001 2026-12-26 修订）、代码预算；四件套与决策纪要一致；定义层新增字段进 `compute_defs_hash`、运行态零新增。
- **Non-Goals**：不改已归档 C8 / C9 四件套 / decision-memo 快照；不升级 JASS VM（用户 2026-12-26 拍板）；不做 `war3map.w3a` 地图对象覆盖 / WESTRING 本地化解析 / `SpellApi` 全量副作用接口；不改 `CommandKind` / proto / 快照形状 / 状态哈希参与字段集合、不 bump 三版本号；不做真窗口人工验收 / CI 双平台门禁。

## Decisions

- **D1 `useSpecific` 走「内容层解析 → app 派生键注入 → 内核定义哈希」定义层通道**。扩展 `MetaDataField` 补 `use_specific` / `not_specific` / `data_slot` / `display_name`，提供 `field_belongs_to()` 与 `data_slots()` 派生 `(code, slot, tag)`；app 层按 `definition_id("code:<code>")` 与 `ability_semantics::code_id()` 同口径注入 `FrozenDefinitions.ability_meta_slots: BTreeMap<(DefId,u8),u64>`，`compute_defs_hash()` 非空追加编码段。**ADR 0002**：属定义层内容身份、不进每帧状态哈希 / 快照 / 四处同步，两端不一致由既有内容身份校验显式拒绝（ADR 0004）。被否：把 `useSpecific` 组直接写成 Rust 常量表（会把运行时本机导出语义冻结进编译期、绕过内容身份校验）；把标签写进 `WorldGameplayState`（新增权威运行态字段、触发三版本号 bump 与四处同步）。业务规则依据：`R6` / `R7.6`（技能真值注入与效果组合，[已核]，`WC3-MELEE-RULES.md` 附录 R6 行），`R5.3` 定义层身份口径属 [取舍]。依据 `openwar3/src/data/objectData.ts:825,834,842,929,1005` 与 `src/data/abilities.ts:1438,1825`。
- **D2 条件逻辑为静态规则表 + 运行时定义层门控**。新增 `ability_conditional.rs`：`CONDITIONAL_RULES` 按 `code_id` 稳定序登记 `Polarity` / `Wave` / `Chain` 三类规则（槽位索引属引擎逻辑，不是数值真值），仅当 `defs.ability_meta_slots` 含该 code 的所需槽位时激活；效果链由 `resolve_effects()` 单一出口按规则改写 / 追加，缺 MetaData / 合成夹具逐字节回落 C9 行为。**ADR 0002**：全部金额为 `i64` / `SimFixed` Q47.16 整数运算（半额用整数除法、`(1-decay)^i` 用定点乘幂），稳定顺序、无 `f64` / 墙钟 / 独立随机源；不新增 `EffectKind` 码、不改 ADR 0005 线格式。被否：在 `apply_extended_ability_effect()` 逐分支加 code 特判（分散效果链构造、破坏单一出口）；转录 `openwar3` `CAST_RULES` 全表或 `Math.pow`（浮点与非权威随机源进入模拟层）。业务规则依据：`R6` / `R7.6`（技能效果组合与道具边界，[已核]）、`R5.3`（伤害倍率口径不因条件效果改写，[取舍]）；数值真值不冻结、运行时读本机导出（ADR 0004，[取舍]）。依据 `spells.ts:866,1278,1701,1722,1054,1067,1150,2570,2589`。
- **D3 分数列真值补 `data_fixed: [i64;9]`（Q47.16 raw）**，`AbilityLevelRow` / `AbilityLevelDef` 各加一字段并进定义哈希；既有 `data: [i64;9]` 整数列口径逐字节不动。**ADR 0002**：只改定义层内容身份，不改运行态字段集合，不 bump 三版本号；`decay` 取 `data_fixed[2]`、`amount` 取 `data[0]`。被否：把 `data` 改成定点（会缩放既有 `value_slot` 金额、破坏 C8/C9 回归）；在内核用 `f64` 解析（违反 ADR 0002）。业务规则依据：`R6` 技能逐等级真值（[已核]），Q47.16 定点换算属 [取舍]（本项目自有契约）。依据本机导出实测 `DataC1=0.15/0.25` 与 `decimal_to_i64` 现有口径 `definitions.rs:1614,1623`。
- **D4 亡灵分类走既有 `FactionUnitRole` 定义层表**：`UnitRoles.isUndead` 由 `UnitBalance.type` 分类词派生（`w3-export::misc` 与 `tools/scripts/gen_misc_tables.py` 同口径），`FactionUnitRole.is_undead` 与 `hash_faction_unit_roles()` 同步，`apply_ability_effects()` 由既有 `UnitState.def_id` 查表。**ADR 0002**：定义层只读派生、零新增权威运行态字段，`undead` 属分类词而非 race（`spells.ts:44,1278`）。被否：新增单位运行态 `is_undead` 字段或按 `DefId` 白名单硬编码（新增权威字段 / 违反 `R1` 与数据驱动口径）。业务规则依据：`R1` 实体分类与可移动性（[已核]）、`R6` 技能目标分类消费（[取舍]，本项目以 `UnitBalance.type` 分类词替代上游 race 分类）。
- **D5 AI 施法决策落在 `run_ai` 中性回落路径**：按 `ability_levels` 稳定键序枚举 AI 席位已学技能、按稳定 `EntityId` 序选合法目标，经 `validate_gameplay_command()` + `apply_gameplay()` 发内部 `Cast`，决策计数写入既有 `AiState.pending_tasks`（独立键基址、不与 `JASS_*` 保留键冲突）；注入 JASS 脚本时 `run_jass_ai` 提前返回、本路径不激活。**ADR 0002**：复用既有决策周期 / 日程 / 同源校验 / 内部命令不入队不注入重放，零新增权威运行态字段、不 bump 三版本号；决策不进联机 `CommandBatch`（§0.3 T5 / ADR 0005 §4）。被否：新增独立 AI 施法时钟或第二套决策源（旁路 `step()`）；把 AI 施法命令写进帧批（破坏各端重算与回放一致）。业务规则依据：`R12.7` 六类行为与 AI 全量功能（[已核]）、`R12.2` 各端重算（[已核]）、`R12.4` 快照与回放一致（[已核]），决策周期沿用既有 30 Hz 整数帧属 [取舍]。依据 `openwar3/src/ai/casting.ts:497,605,613,618`、`src/ai/index.ts:232` 与本项目 `sim_match_world.rs:1493,1609`、`jass_vm.rs:538`。
- **D6 验收口径**：形态①用「测试内反例元断言 + 刻意改坏被测代码 A-B 对照」双证据；全量编译 / 测试 / 格式化 / 门禁一律在 Debian13 VM 跑，本机只做文件编辑与 `tar` 同步。**ADR 0002**：golden hash 按新实现两次实跑复核，中性夹具（无 MetaData 槽位 / 无已学技能）逐字节不变；真窗口人工验收与 CI 双平台归人工 / VM、不代签。业务规则依据：`R6` / `R12.4` 的可执行 CPU 判据（[已核]），真窗口人工验收按 `CODEBUDDY.md §10` 归人工（[取舍]）。

## 参考项目对照

- **openwar3**（MIT，矩阵 T7，固定提交 `f66d2830`，`docs/references/UPSTREAM.md:15`）：`src/sim/spells.ts:866` `POLARITY_DAMAGE_SHARE`、`:1278` `POLARITY_SPELLS`、`:1701` `AHhb` / `:1722` `AUdc` 的半额与反转；`:1004` `WAVE_FIELDS`、`:1054` `waveSchedule`、`:1067` `waveField` 的多波；`:1150` `chainFrom`、`:2570` `AOcl` / `:2589` `AOhw` 的弹射衰减（`DataC` 与目标数 `DataB`）；`src/data/objectData.ts:825` `fieldBelongsTo`、`:929` `field` 路由、`:1005` `data` 1–9 减 1 落槽；`src/data/abilities.ts:1438` `AbilityRegistry.meta`、`:1825` 运行时读 `Units\AbilityMetaData.slk`、`:521,542` `DIRECTIONAL_WAVES`；`src/ai/casting.ts:497,605,613,618` 决策分层与「AI 与玩家同一可用性门」、`src/ai/index.ts:232` 独立 pass 时钟。借鉴：code→规则分派、数值一律从等级 Data 槽读取、meta 四列路由、决策层 / 合法性门分层；按用户 2026-12-26 拍板（ADR 0001 同日复核记录）用 Rust 重写等价逻辑、不复制 TypeScript 源文件、不引入依赖 / 子模块，`NOTICE.md` 登记来源与许可证。**不借鉴**：TS 源码、`f64` / `Math.pow` / `Math.hypot`、`CAST_PERIOD=0.5s` 与 `CHAIN_BOUNCE_DELAY=0.15s` 的墙钟口径、独立随机流、Plus 难度 / 兵力 / 聊天超范围工程，`0.15/0.25/30/25/85/130` 等回退默认值不作 WC3 数值事实（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）；不据其 README / docs 实测与自述结论声称 ADR 0002 跨平台确定性已达成。逐锚考古结论见 `docs/porting/openwar3/details/01-技能语义注册表与分派.md`，本项目对照见 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md`。
- **WarsmashModEngine**（AGPLv3，矩阵 T4，固定提交 `f9e0aeed`）：只读语义参考（技能行为结构 / 单位数据分层），不复制代码、不引入 Java / LibGDX 依赖，复核点不放宽；本轮未从其固定提交取证、不作 `[已核]` 结论。
- **JASS VM 定位**：`openwar3/src/sim/spells.ts` 不 import jass；本项目 M6 `crates/w3-core/src/jass_vm.rs` 保持既有定位（R7.6 VM MUST NOT 直接执行任意 JASS 技能），支持用户「不升级 JASS VM」拍板。
- **参考缺口（如实登记）**：五个参考项目均无「FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照 / 30 Hz 整数帧」同口径（`UPSTREAM.md:42` 的 `vera20k` 有定点数与全状态哈希、但非本项目同口径），故「定义层新增表如何进内容身份、条件效果与 AI 决策如何守四处同步」参考项目无答案，按 ADR 0002 由本项目既有契约决定、回到人拍板；本机 `WorldEditStrings.txt` 未纳入导出编排，字段可读名只以 `displayName` FNV 标签作内容身份、不解析本地化明文。

## Risks / Trade-offs

- [Risk] `useSpecific` 标签 / 条件规则被误读为「已逐项对齐 213 个 code 语义」 → Mitigation：规则只覆盖极性 / 波次 / 弹射三类共 4 个 code 组，其余 209 个 code 仍走 C9 静态语义表；如实登记 `[取舍]`，实现状态仍「部分落地」。
- [Risk] `data_fixed` 与 `ability_meta_slots` 改变 `defs_hash` 被误读为确定性漏洞 → Mitigation：按 D1 / D3 明确为 ADR 0004 定义层内容身份，非每帧状态哈希；中性夹具逐字节不变、golden hash 两次实跑复核。
- [Risk] AI 施法决策改变既有 `run_ai` 中性回落行为、影响 `determinism` 与 golden hash → Mitigation：只在「有已学技能 + 有合法目标 + 可用性检查通过」时产出，合成夹具无已学技能时逐字节不变；专项回归含退化态验红。
- [Risk] 半额 / 衰减的整数截断与上游 `0.5` / `Math.pow` 的浮点结果不完全一致 → Mitigation：登记 `[取舍]`，权威只认整数 Q47.16 结果；数值真值仍来自本机导出、不冻结。

## Migration Plan

无运行时迁移：不改快照 / 回放 / 网络包格式、不 bump 三版本号。新增字段均为定义层可选注入，缺表 / 缺列中性回落；回滚只需移除规则表激活门控与 `run_ai` 施法分支，golden hash 按回退实现复核。

## Open Questions

无。真窗口人工验收 / CI 双平台门禁归人工 / VM（不代签），不构成影响方案或任务拆分的未决问题。
