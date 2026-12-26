# Design — ability-full-code-semantics

## Context

见 `proposal.md` 的 Why / What Changes；本文件只写「怎么实现」。C10 已归档（`2026-12-26-ability-conditional-logic-and-ai-casting`），按 `CODEBUDDY.md §9` 不改归档快照。现状：`crates/w3-core/src/ability_semantics.rs:42` 的 `ABILITY_SEMANTICS` 213 条、每条单个 `value_slot`；`crates/w3-core/src/ability_conditional.rs:60` 的 `CONDITIONAL_RULES` 6 个 code、`conditional_effects()`（`:247`）在 `resolve_effects_with_semantics()` 基础链上按规则追加条件段；`crates/w3-core/src/sim_match_combat.rs:900` 的 `Wave` 分支用 `constants.chain_damage`；`crates/w3-core/src/sim_match_ai_casting.rs:16` 固定取第一个敌对目标。定义层门控 `FrozenDefinitions::ability_meta_slots` 与 `useSpecific` 派生的 `(语义码, 槽位) → FNV 标签` 已在 C10 落地（`crates/w3-core/src/gameplay_meta_slots.rs`）。

只读实测（`git show f66d2830:src/sim/spells.ts`）：`SPELL_HANDLERS` 块 `:1696` 起 219 命中 / 216 唯一，其中 `kind` / `opts` / `rank` 为对象字段伪键，与项目 213 条 `ABILITY_SEMANTICS` 白名单一致；按 code 键切块的 handler body 内 `d(lvl, i)` 出现 240 次、分布 `0×100 / 1×70 / 2×41 / 3×13 / 4×10 / 5×6`（本会话只读抽取命令输出、口径为逐次出现计数，见 `decision-memo.md` 验证记录），其中 63 个 code 块用多个不同槽位；共享 handler 函数（`stormBolt` `:1645`、`thunderClap` `:1659`、`slow` `:1637`、`devourSpell` `:1491`、`frostArmor` `:1689`）以别名被 11 处 code 绑定复用；`d(lvl,i)` 助手 `:870`、`SpellApi` 动作词汇表 `:36-234`、`applyAbilityMods` 的 `case "data"` 1–9 减 1 落槽 `src/data/objectData.ts:1005`。以上均为 `[已核]` 结构事实；数值真值不冻结进权威定义、运行时读本机导出（ADR 0004）。

## Goals / Non-Goals

- **Goals**：213 个 code 的逐 code 动作 × 槽位语义可复核并落到效果链；扩展原语消费真值；AI 施法按技能语义选目标；守确定性契约（ADR 0002）、零资产口径（ADR 0001 2026-12-26 修订）、代码预算；四件套与决策纪要一致。
- **Non-Goals**：不改已归档 C8 / C9 / C10 四件套 / decision-memo 快照；不升级 JASS VM（用户 2026-12-26 拍板）；不做 `war3map.w3a` 地图对象覆盖 / WESTRING 本地化解析 / `SpellApi` 全量副作用接口 / 逐 code 手工 handler 的完整语义复刻；不改 `CommandKind` / proto / 快照形状 / 状态哈希参与字段集合、不 bump 三版本号；不代替真窗口人工验收 / CI 双平台门禁。

## Decisions

- **D1 全量表由只读抽取脚本生成、以 213 白名单为界**。按 `^  XXXX:` 切块 → 排除 `kind` / `opts` / `rank` 伪键与不在 `ABILITY_SEMANTICS` 的键 → 别名 code 展开共享 handler 函数体 → 对 body 每行 `d(lvl, i)` 取其邻近 2 行内 `api.*` 动作，按 `SpellApi` 词汇表映射 `EffectKind`，未配对的槽位回落 `BuffStat`；输出按 `(code, slot)` 稳定序的 `ActionSlot { kind, slot }` 表到 `crates/w3-core/src/ability_code_semantics.rs`。**ADR 0002**：静态编译期表、无运行时 IO、无浮点；槽位索引与分派键属引擎逻辑、不进 `compute_defs_hash`（延续 C9 静态表已知限制）。业务规则依据：`R6` / `R7.6`（技能真值与效果组合，[已核]），静态可抽取边界属 [取舍]。被否：把 213 个 handler 逐条手工写进 Rust（工作量大、易与固定提交漂移、违背「能自查先自查」）；只靠键表静态配对（共享函数体 / `ctx` 依赖无法覆盖）。依据 `spells.ts:1696,1645,1659,870,1670,1674,1071-1095,2574,2580` 与 `objectData.ts:1005`。
- **D2 效果链按表 + MetaData 槽位声明消费真值**。`conditional_effects()` 先按 C10 六条精确规则处理（优先级不变、逐字节不回退），未命中时按语义码查 D1 全量表，对每个 `(kind, slot)` 且 `defs.has_meta_slot(code, slot)` 的项追加 `EffectDef { kind, amount: level.data[slot], duration_frames }`；未登记 code / 缺表 / 合成夹具回落 C9 `semantic_effects()` 基础链。**ADR 0002**：`level` 由既有 `ability_levels` 稳定键序与 `def.levels` 钳位派生，金额为整数、顺序稳定，无 `f64` / 独立随机源；不新增 `EffectKind` 码、不改 ADR 0005 线格式。业务规则依据：`R6` / `R7.6`（[已核]）、`R5.3` 克制倍率口径不因多槽位改写（[取舍]）。被否：让全量表直接替换 `ABILITY_SEMANTICS` 的 `value_slot`（破坏 C8/C9/C10 全部既有回归与中性夹具）；把槽位真值塞进运行态字段（触发三版本号 bump 与四处同步）。依据 `spells.ts:870,1670,1674,1071-1095` 与 `objectData.ts:1005`。
- **D3 `Wave` 改用 `effect.amount` 真值**。`apply_extended_ability_effect()` 的 `Wave` 分支把 `Settlement::damage(..., constants.chain_damage)` 改为 `effect.amount.max(0)`；其余扩展原语既有真值消费点逐字节不动。**ADR 0002**：只改消费点取值、不改权威态字段集合 / 帧阶段 / 四处同步，不 bump 三版本号；中性夹具（无 MetaData 槽位 / 无全量表命中）既有字节链不变。业务规则依据：`R6` 技能数值真值消费（[已核]）；`constants.chain_damage` 继续作为未注入时的合成回落（[取舍]）。被否：新增 `chain_damage` 可注入常量（会改 `compute_defs_hash` 布局、超出本批范围）。
- **D4 AI 施法目标选择为友敌池分离 + 整数评分**。`run_ai_casting` 按 D1 表的动作是否含 `Heal` / `BuffStat` 判断友方类：友方池取同席存活单位、按整数 HP 缺口比例（`(max_hp - hp) * SCALE / max_hp` 定点、最低血量优先）评分并以稳定 `EntityId` 序破平局；敌对池取敌席存活单位、按稳定 `EntityId` 序；复用既有法力 / 冷却 / `validate_gameplay_command` / `apply_gameplay` 与 `pending_tasks` 独立键基址 `0x4000_0000`。**ADR 0002**：评分为 `SimFixed` Q47.16 整数运算、无 `f64` / 墙钟 / 独立随机源，决策不进联机 `CommandBatch`（§0.3 T5 / ADR 0005 §4），零新增权威运行态字段、不 bump 三版本号。业务规则依据：`R12.7` 六类行为（[已核]）、`R12.2` 各端重算（[已核]）、`R12.4` 快照一致（[已核]）；ROLE 优先级 / 难度调参不照搬属 [取舍]。被否：移植 `CAST_RULES` 全表与 `-Infinity` / `Math.hypot` 浮点评分（经验调参 + 浮点入权威层）；新增独立 AI 施法时钟或第二套决策源（旁路 `step()`）。依据 `openwar3/src/ai/casting.ts:226,627,681,690-691,699,715-731`、`src/ai/plus/casting.ts:46-70,1228` 与本项目 `sim_match_ai_casting.rs:16`。
- **D5 验收口径**：形态①用「测试内反例元断言 + 刻意改坏被测代码 A-B 对照」双证据；全量编译 / 测试 / 格式化 / 门禁一律在 Debian13 VM 跑，本机只做文件编辑与 `tar` 同步。**ADR 0002**：golden hash 按新实现两次实跑复核，中性夹具逐字节不变；真窗口人工验收与 CI 双平台归人工 / VM、不代签。业务规则依据：`R6` / `R12.4` 的可执行 CPU 判据（[已核]），真窗口人工验收按 `CODEBUDDY.md §10` 归人工（[取舍]）。

## 参考项目对照

- **openwar3**（MIT，矩阵 T7，固定提交 `f66d2830`，`docs/references/UPSTREAM.md:15`）：`src/sim/spells.ts:1696` `SPELL_HANDLERS`、`:1645` `stormBolt` / `:1659` `thunderClap` / `:1067` `waveField` / `:1150` `chainFrom` 共享原语与 code 绑定分层（`:1733` `AHtb:stormBolt`、`:1744` `AHtc:thunderClap`、`:1813` `AHbz`、`:1820` `ANrf`）；`:870` `d(lvl,i,def)`、`:1670,1674` 雷霆一击多槽位、`:1071-1095` waveField 多槽位、`:2574,2580` 闪电链弹射数 / 衰减；`SpellApi` `:36-234`（`launchWave:74` / `spellDamage:76` / `spellHeal:80` / `applyBuff:81` / `dispel:83` / `requestSummon:114` / `addSpellField:234`）；`src/data/objectData.ts:1005` `case "data"` 1–9 减 1 落槽；`src/ai/casting.ts:226` `CAST_RULES`、`:627` `wants`、`:681` `pickTarget`（`:690-691` 友敌池分离）、`:715-731` `score`（`hero`=10、`dying`/`hurt` 按 HP 比例）、`src/ai/plus/casting.ts:46-70` ROLE 优先级与 `:1228` 按优先级遍历。借鉴：共享原语 + code 绑定分层、按调用点建「code → (动作, 槽位集合)」静态表、when/prefer/score 与友敌池分离的规则表结构；按用户 2026-12-26 拍板（ADR 0001 同日复核记录）用 Rust 重写等价逻辑、不复制 TypeScript 源文件、不引入依赖 / 子模块，`NOTICE.md` 登记来源与许可证。**不借鉴**：TS `Record` / 闭包形态、`f64` / `Math.pow` / `Math.hypot` / `-Infinity` 评分、`rng()` 独立随机流、`tick(dt)` 浮点秒制、`CAST_PERIOD=0.5s`、ROLE 难度调参与 `PREFERRED` 倍率；`0.5` 半额 / `0.15` / `0.25` 衰减 / `85` / `130` 等具体数值不作 WC3 数值事实、不冻结（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）；不据其 README / docs 实测与自述结论声称 ADR 0002 跨平台确定性已达成。逐锚考古结论见 `docs/porting/openwar3/details/01-技能语义注册表与分派.md`，本项目对照见 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md`。
- **WarsmashModEngine**（AGPLv3，矩阵 T4，固定提交 `f9e0aeed`）：只读语义参考（技能行为结构 / 单位数据分层），不复制代码、不引入 Java / LibGDX 依赖，复核点不放宽；本轮未从其固定提交取证、不作 `[已核]` 结论。
- **JASS VM 定位**：`openwar3/src/sim/spells.ts` 不 import jass；本项目 M6 `crates/w3-core/src/jass_vm.rs` 保持既有定位（R7.6 VM MUST NOT 直接执行任意 JASS 技能），支持用户「不升级 JASS VM」拍板。
- **参考缺口（如实登记）**：五个参考项目均无「30 Hz 整数帧 / `SimFixed` Q47.16 / FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照 / `AiState.pending_tasks` 稳定键序」同口径（`UPSTREAM.md:42` 的 `vera20k` 有定点数与全状态哈希但非本项目同口径；openwar3 为 `tick(dt)` 浮点秒制与 `rngDraws` 回放校验，非等价物），故「静态表如何守内容身份、AI 目标选择如何守四处同步」参考项目无答案，按 ADR 0002 由本项目既有契约决定、回到人拍板；共享 helper / 运行时 `ctx` / `SpellApi` 状态依赖的 handler 语义不可静态抽取，登记为已知限制。

## Risks / Trade-offs

- [Risk] D1 静态抽取被误读为「213 个 code 已与上游逐项语义对齐」 → Mitigation：如实登记「按调用点静态可抽取部分覆盖，其余 handler 仍走 C9 语义表」，实现状态仍「部分落地」；表只登记分派键 / 槽位 / 动作码，不登记数值真值。
- [Risk] 多槽位效果链改变 `composition_code` / 权威组合记录，被误读为确定性漏洞 → Mitigation：只在 MetaData 槽位声明时激活，中性夹具逐字节不变；`compute_state_hash` / 快照 / 四处同步 / 三版本号不变，golden hash 两次实跑复核。
- [Risk] AI 友方池评分改变既有 `run_ai` 中性回落行为、影响 `determinism` 与 golden hash → Mitigation：只在「有已学技能 + 有合法目标 + 可用性检查通过」时产出，专项回归含退化态验红；合成夹具无已学技能时逐字节不变。
- [Risk] `Wave` 改用 `effect.amount` 后合成回落语义变化 → Mitigation：未注入 / 无 MetaData 槽位时 `effect.amount` 仍走既有常量派生路径，登记 `[取舍]` 并核中性夹具字节链。

## Migration Plan

无运行时迁移：不改快照 / 回放 / 网络包格式、不 bump 三版本号。新增静态表与消费分支均为可选激活，缺表 / 缺槽位声明中性回落；回滚只需移除全量表激活门控与 `run_ai_casting` 友敌池分支，golden hash 按回退实现复核。

## Open Questions

无。真窗口人工验收 / CI 双平台门禁归人工 / VM（不代签），不构成影响方案或任务拆分的未决问题。
