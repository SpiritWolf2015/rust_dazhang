# Design — ability-residual-truth-and-ai-priority

## Context

见 `proposal.md` 的 Why / What Changes；本文件只写「怎么实现」。C11 已归档（`2026-12-26-ability-full-code-semantics`），按 `CODEBUDDY.md §9` 不改归档快照。现状：`crates/w3-core/src/ability_code_semantics.rs` 的 `CODE_ACTION_SLOTS` 覆盖 117 / 213 个 code 的静态动作 × 槽位配对；`crates/w3-core/src/ability_conditional.rs::code_slot_effects()` 只对静态表中且 `defs.has_meta_slot(code, slot)` 的槽位产出 `EffectDef`，`conditional_effects()` 保持 C10 六条精确规则优先（规则存在但不激活时回落 C9 基础链）；`crates/w3-core/src/sim_match_combat.rs:815` 的 `ChainBounce` 分支用 `constants.chain_damage`（`SYNTHETIC_ABILITY_SYSTEM_CONSTANTS` 默认 5）；`crates/w3-core/src/sim_match_ai_casting.rs:16` 的 `run_ai_casting` 按 `ability_levels` 稳定键序遍历、友敌池由 C11 静态表判定。

本机只读实测（仓库外本机合法导出 `C:/open_rts/godot_warcraft3/assets/slk-exported/Units/AbilityMetaData.json`，748 行 / 26 列）：`field=Data` 且 `data` 在 1–9 的行按 `useSpecific` 组展开得 597 个 code 组，其中 191 个属于项目 213 个真 code 白名单并声明 Data 槽位；C11 静态表覆盖 117 个，剩余 **76 个 code / 230 个声明槽位** 无静态配对、真值未被消费。以上为 `[已核]` 结构事实；数值真值不冻结进权威定义、运行时读本机导出（ADR 0004）。

## Goals / Non-Goals

- **Goals**：213 个 code 中 MetaData 声明了 Data 槽位的 191 个全部消费真值；链式弹射逐跳真值真正结算；AI 施法按确定性类别优先级遍历；守确定性契约（ADR 0002）、零资产口径（ADR 0001 2026-12-26 修订）、代码预算；四件套与决策纪要一致。
- **Non-Goals**：不改已归档 C8–C11 四件套 / decision-memo 快照；不升级 JASS VM；不新增静态表 / 权威运行态字段 / `EffectKind` 码 / proto 变体；不改 `ZoneState` / `ChainState` 等运行态结构（避免三版本号 bump 与四处同步）；不做 `war3map.w3a` 覆盖 / WESTRING 明文解析 / `SpellApi` 全量副作用复刻；不代替真窗口人工验收 / CI 双平台门禁。

## Decisions

- **D1 全量真值消费改由 MetaData 槽位声明驱动**。`code_slot_effects()` 从 `defs.ability_meta_slots()`（`BTreeMap<(DefId,u8),u64>` 稳定键序）取该语义码的全部声明槽位，逐槽 `kind` 优先取 `CODE_ACTION_SLOTS` 的 `ActionSlot.kind`，无静态配对时按 C9 `ABILITY_SEMANTICS.kinds` 顺序分配（缺失回落 `BuffStat`），`amount = level.data[slot]`、`duration_frames = level.duration_frames`；声明为空 / 未登记 code / 合成夹具返回 `None`，由 `conditional_effects()` 回落 C9 基础链。**ADR 0002**：纯定义层数据驱动、无运行时 IO / 浮点 / 独立随机源；不改状态哈希参与字段集合 / 快照 / 四处同步，三版本号仍 24；C10 规则优先由 `conditional_effects()` 的 `match conditional_rule(...)` 保证，规则存在但不激活时不调用本函数（C11 代码门 R2 修复口径不变）。业务规则依据：`R6` / `R7.6`（技能真值与效果组合，[已核]），`kind` 按 `kinds` 顺序分配属 [取舍]。被否：继续扩 handler 静态配对（残差是共享 helper / `ctx` / `api.rng()` / `lvl.area` 的固有盲区，见参考对照）；把槽位真值写进 `ZoneState` / `ChainState`（新增权威字段、触发版本号 bump）。依据 `objectData.ts:1005-1017,816-831`、`abilities.ts:1031,30` 与本机导出实测。
- **D2 `ChainBounce` 改用 `effect.amount` 真值**。`apply_ability_effect()` 的 `ChainBounce` 分支把 `Settlement::damage(&mut vitals, constants.chain_damage)` 改为 `effect.amount.max(0)`，使 C10 `Chain` 规则的 `(1-decay)^i` 定点衰减逐跳金额生效；`constants.chain_damage` 保留为定义层常量、不再被该分支消费，既有 `ChainState` 登记（bounces / remaining）逐字节不动。**ADR 0002**：只改消费点取值、不改权威态字段集合 / 帧阶段 / 四处同步，不 bump 三版本号；中性夹具（无 MetaData 槽位 / 无全量表命中）既有字节链不变。业务规则依据：`R6` 技能数值真值消费（[已核]）；未注入回落语义属 [取舍]。被否：新增可注入 `chain_bounce_damage` 常量（改 `compute_defs_hash` 布局、超范围）。依据 `spells.ts:2570,2580,2589` 与本项目 `ability_conditional.rs` 的 C10 `Chain` 规则。
- **D3 AI 施法类别优先级为编译期常量 + 稳定排序**。新增纯函数 `cast_priority(defs, ability) -> u8`：从 `CODE_ACTION_SLOTS` / `ABILITY_SEMANTICS` 动作组合派生整数类别权重（含 `SummonUnit`=3 > 含 `Heal`/`BuffStat`=2 > 含 `Damage`=1 > 其它=0）；`run_ai_casting` 对 `learned` 以「权重降序 + 原 `ability_levels` 键序升序」稳定排序后再遍历，沿用既有法力 / 冷却 / `validate_gameplay_command` / `apply_gameplay` 与 C11 友敌池目标选择。**ADR 0002**：权重为编译期常量、不进权威运行态 / 状态哈希 / 快照，评分为整数、稳定键序破平局，决策不进联机 `CommandBatch`（§0.3 T5 / ADR 0005 §4）；`pending_tasks` 独立键基址 `0x4000_0000` 不变，键改为表示决策序（原为 learned 键序位置）登记 `[取舍]`。业务规则依据：`R12.7` 六类行为（[已核]）、`R12.2` 各端重算（[已核]）、`R12.4` 快照一致（[已核]）；ROLE 难度调参 / `spellValue` 权重不照搬属 [取舍]；**上游事实是经典 caster 按命令卡序、`ai/casting.ts:220-224` 自承「技能间偏好未确证」，优先级排序只存在于 Computer+（`ai/plus/casting.ts:1265`）**，故本项目的类别权重是本项目新增设计、非上游已确立事实，登记 [取舍] 并回到人拍板、不静默改规则。被否：移植 `CAST_RULES` 全表与 `CAST_RULES[def.code] ?? classDefault`（经验调参、含 code 词表）；新增独立 AI 施法时钟或第二套决策源。依据 `ai/casting.ts:220-224,605,613,1084`、`ai/plus/casting.ts:1228,1265,1269` 与本项目 `sim_match_ai_casting.rs:16`。
- **D4 验收口径**：形态①用「测试内反例元断言 + 刻意改坏被测代码 A-B 对照」双证据；全量编译 / 测试 / 格式化 / 门禁一律在 Debian13 VM 跑，本机只做文件编辑与 `tar` 同步。**ADR 0002**：golden hash 按新实现两次实跑复核，中性夹具逐字节不变；真窗口人工验收与 CI 双平台归人工 / VM、不代签。业务规则依据：`R6` / `R12.4` 的可执行 CPU 判据（[已核]），真窗口人工验收按 `CODEBUDDY.md §10` 归人工（[取舍]）。

## 参考项目对照

- **openwar3**（MIT，矩阵 T7，固定提交 `f66d2830`，`docs/references/UPSTREAM.md:15`）：`src/data/objectData.ts:1005-1017` `case "data"`（`slot = data - 1` → `lvl.data[slot]`）、`:816-831` `fieldBelongsTo` 的 `useSpecific` / `notSpecific` 判定、`src/data/abilities.ts:1031`（字段可读名来自 `AbilityMetaData.slk` 的 `useSpecific` 行、非行为推断）与 `:30`（`Ocr1..Ocr6` 声明 `useSpecific=AOcr,ACct,ANdb`）——据此把 `useSpecific` 派生的槽位声明集合作为「该 code 有哪些数值列」的数据驱动依据；`src/ai/casting.ts:150` `Trigger`、`:169` `Prefer`、`:226` `CAST_RULES`、`:220-224`（命令卡序、首条命中胜、自承技能间偏好未确证）、`:605,613` `tryCast` 遍历 `u.abilities`、`:1084` `classDefault` 兜底、`:959` `friendlySpell`；`src/ai/plus/casting.ts:67,377` `LADDER` / `roleRank`、`:1228,1265` 按 role 优先级排序（与经典命令卡序恰成对照）、`:1269` 按序取首张可施放、`src/ai/plus/targeting.ts:261` `spellValue`；`src/data/objectData.ts:825,829-831,929`、`src/data/abilities.ts:277-283,294-297,1031,1297,1698-1699` 的九槽与 `useSpecific` 数据口径；`src/sim/spells.ts:1054-1055` `waveSchedule` 用 `lvl.castTime`、`:1067-1097` `waveField` 共享 helper（`:1083` `area: lvl.area`）、`:1888-1895`（`Adis` 用 `lvl.area`）、`:1653,5142`（`def.code` 分支）、`:37` `api.rng()`、`:2570,2580,2589` 弹射衰减。借鉴：`useSpecific` + `data` 槽位路由的数据驱动路径、**Computer+ 分支**的静态类别优先级表 + 首命中即返回的结构（经典 AI 侧只借 `CAST_RULES` 表驱动与 `classDefault` 兜底分类，不借「经典 AI 有技能间优先级」这一结论——`ai/casting.ts:220-226` 自承偏好未确证）、把「非 Data 字段 / code 分支 / 共享 helper / 独立随机流」识别为静态抽取固有盲区；按用户 2026-12-26 拍板（ADR 0001 同日复核记录）用 Rust 重写等价逻辑、不复制 TypeScript 源文件、不引入依赖 / 子模块，`NOTICE.md` 登记来源与许可证。**T3 边界（两层标记）**：openwar3 上游**实现结构** `[已核]`（`fieldBelongsTo` / `case "data"` / 九槽装载逐锚实测，复用 `docs/porting/00-索引.md:103,110-111` 既有登记）；**语义权威性**按 `UPSTREAM.md:106`（T3/T4/T5 不以 openwar3 作语义主参考）不作本项目 WC3 格式 / 玩法语义权威，格式语义主参考仍为 T3 `godot_warcraft3`、业务规则唯一权威仍为 `WC3-MELEE-RULES.md`，该口径漂移已由 `00-索引.md:105` 登记为归 `docs-owner` 核定的既有 residual、本 change 不改权威矩阵、不新造待核。本项目侧 `FrozenDefinitions::ability_meta_slots` 已是 C10 落地的 `useSpecific` 派生结果，数据驱动补齐不依赖把 openwar3 当真值源。**不借鉴**：TS `MappedData` / SLK 解析实现（T3 主参考 `godot_warcraft3`）、`dataStr` 字符串语义外推、具体 code / Trigger 词表、ROLE 赋值与 `spellValue` 权重（经验调参、非经典事实）、`f64` / `Math.pow` / `Math.hypot` / `-Infinity` 评分、`api.rng()` 独立随机流、`tick(dt)` 浮点秒制；`0.15` / `0.25` / `85` 等具体数值不作 WC3 数值事实、不冻结（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）；不据其 README / docs 实测与自述结论声称 ADR 0002 跨平台确定性已达成。逐锚考古结论见 `docs/porting/openwar3/details/01-技能语义注册表与分派.md`，本项目对照见 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md`。
- **WarsmashModEngine**（AGPLv3，矩阵 T4，固定提交 `f9e0aeed`）：只读语义参考（技能行为结构 / 单位数据分层），不复制代码、不引入 Java / LibGDX 依赖，复核点不放宽；本轮未从其固定提交取证、不作 `[已核]` 结论。
- **JASS VM 定位**：`openwar3/src/sim/spells.ts` 不 import jass；本项目 M6 `crates/w3-core/src/jass_vm.rs` 保持既有定位（R7.6 VM MUST NOT 直接执行任意 JASS 技能），支持用户「不升级 JASS VM」拍板。
- **参考缺口（如实登记）**：五个参考项目均无「30 Hz 整数帧 / `SimFixed` Q47.16 / FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照 / `AiState.pending_tasks` 稳定键序」同口径（`UPSTREAM.md:42` 的 `vera20k` 有定点数与全状态哈希但非本项目同口径；openwar3 为 `tick(dt)` 浮点秒制与 `rngDraws` 回放校验，非等价物），故「定义层槽位表如何守内容身份、AI 类别权重如何守四处同步」参考项目无答案，按 ADR 0002 由本项目既有契约决定、回到人拍板；静态抽取固有盲区登记为已知限制。

## Risks / Trade-offs

- [Risk] D1 被误读为「213 个 code 已与上游逐项语义对齐」 → Mitigation：如实登记「191 个 code 有 MetaData 声明槽位、其中 76 个由 kinds 顺序分配 kind 属 [取舍]」，静态抽取盲区与静态表不进 `compute_defs_hash` 属已知限制，实现状态仍「部分落地」。
- [Risk] 声明槽位全量产出改变 `composition_code` / 权威组合记录 → Mitigation：只在 MetaData 槽位声明时激活，中性夹具逐字节不变；`compute_state_hash` / 快照 / 四处同步 / 三版本号不变，golden hash 两次实跑复核。
- [Risk] `ChainBounce` 改用 `effect.amount` 改变既有回归期望 → Mitigation：C10 `ability_semantics_dispatch.rs` 与 C11 `ability_full_code_semantics.rs` 等既有回归复跑；未注入 / 无 MetaData 槽位时效果链仍为 C9 基础链，登记 [取舍] 并核中性夹具字节链。
- [Risk] AI 类别排序改变 `pending_tasks` 键含义、影响既有回归 → Mitigation：键基址不变、单技能夹具不受影响；专项回归含双实例逐帧一致与退化态验红；键表示决策序如实登记 [取舍]。

## Migration Plan

无运行时迁移：不改快照 / 回放 / 网络包格式、不 bump 三版本号。新增消费分支均为 MetaData 槽位声明可选激活，缺表 / 缺列中性回落；回滚只需移除 D1 的声明槽位遍历与 D3 的排序，golden hash 按回退实现复核。

## Open Questions

无。真窗口人工验收 / CI 双平台门禁归人工 / VM（不代签），不构成影响方案或任务拆分的未决问题。
