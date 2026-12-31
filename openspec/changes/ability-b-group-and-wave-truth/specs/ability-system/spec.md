# Spec Delta

## ADDED Requirements

### Requirement: ACbc 数据表分组与分派键语义承接

系统 SHALL 把 `ACbc` 登记为 `ANbf` 下的 creep 别名、非独立分派 code，MUST 复用既有数据表分组与 `code` 作分派键、`code_id` 稳定序体例，且 MUST NOT 据参考项目结论判定「应登记独立 code」。业务规则 `R6` / `R7.6` / `R12.2` / `S3`，ADR 0001 / 0004；结论 K1，见 `design.md`「## 参考项目对照」。

#### Scenario: DIRECTIONAL_WAVES 与 useSpecific 分组、无独立 handler 键（R6 / 结论 K1）

- **WHEN** 按 `openwar3/src/data/abilities.ts:524-529`（`DIRECTIONAL_WAVES` 含 `ANbf,ACbc,ACbf,ACcv`）、`:544`（`Ucs1..4` 的 `useSpecific` 组）、`:666`、`:819-820` 与 `src/sim/spells.ts:897`（"the creep's `ACbc` under it"）、`:1696`、`:2445,2447-2456` 复核，并对固定提交 `f66d2830` 跑 `git grep -n ACbc f66d2830 -- src/`（8 处、无 handler 键）
- **THEN** 系统 SHALL 登记 `ACbc` 为数据表分组的 creep 别名而非 `SPELL_HANDLERS` / `KNOWN_ABILITIES` 独立键，MUST 沿用既有 `code` 分派键与 `code_id` 稳定序、MUST NOT 新增独立 code 或改 213 真 code 归属演进；借鉴只限数据表分组与分派键体例，MUST NOT 复制 TS 实现、MUST NOT 把 `openwar3`（MIT）自述结论冒充 WC3 玩法 / 数值事实源（业务规则唯一权威 `WC3-MELEE-RULES.md`）；是否登记独立 code 属玩法决策、按 `UPSTREAM.md:114` 回人拍板、列入 `decision-memo.md`「## 待确认项」、不臆造；验证见 `tasks.md` 1.1 / 7.1。

### Requirement: spendWave / healWave 两套预算机制区分与治疗波承接

系统 SHALL 把 `spendWave` 伤害预算与 `healWave` 治疗均摊作为两套机制分别承接，MUST NOT 静默归并、MUST NOT 重复登记为「新覆盖」、MUST NOT 造第二套查表口径。业务规则 `R6` / `R12.2` / `R7.6` / `S3`，ADR 0002 / 0004；结论 K2，见 `design.md`「## 参考项目对照」。

#### Scenario: 伤害预算逐 body 顺序扣减与治疗均摊分列（R6 / R12.2 / 结论 K2）

- **WHEN** 复核 `openwar3/src/sim/spells.ts:886-894`（`waveAllowance` cap、`Math.min(dmg, budget)` 逐 body 顺序扣减，消费点 `:913,2356,2377`）与 `src/sim/world.ts:23795-23814`（`healPerWave` / `maxHealPerWave` → `each = cap/reached.length` `:23802`、`healLife` `:23805`、`buildingReduction` share `:23804`，由 `landWave` `:23818` 触发）
- **THEN** 系统 SHALL 令伤害预算侧复用既有 `WaveFront` 顺序预算扣减 / 治疗侧复用既有 `WaveField` 每波均摊同源口径，MUST NOT 把两套机制合并为一张查表或把 `healWave` 重复登记为「新覆盖」；继承 C26 / C30 / C31 已登记结论、不借结论 K2 追加新权威字段或第二结算点；数值真值 MUST 由本机合法导出表运行时注入、不冻结（ADR 0004），几何一律 Q47.16 整数、30 Hz 整数帧、单流拓扑不变；验证见 `tasks.md` 1.2 / 3.1。

### Requirement: B 类倍率真值待核边界与运行时注入

系统 SHALL 对 `buildingReduction` / `halfRing.factor` / `pctOfMax` / `spellTypeMult` 四类 B 类倍率只登记结构与 `[待核]` 真值边界，MUST NOT 把上游编译期默认字面量或倍率真值冻结进编译期常量、MUST NOT 造第二套查表口径。业务规则 `R5.3` / `R6` / `R12.2` / `S3`，ADR 0001 / 0004；结论 K3，见 `design.md`「## 参考项目对照」。

#### Scenario: 四类倍率结构可核、真值留待核并写清消法（R5.3 / 结论 K3）

- **WHEN** 复核 `buildingReduction` = DataD（`openwar3/src/sim/spells.ts:1094` / `src/sim/world.ts:23846-23850` 门控）、`halfRing.factor`（`spells.ts:553-557`，`:3119` `d(lvl,5,0.5)` 为上游编译期默认字面量）、`pctOfMax`（布尔由 Data 非零派生，`:5275-5279,5336`、`world.ts:23854`）、`spellTypeMult` = `damageMultiplier(AttackType.Spells,t.armorType)`（`world.ts:24473-24476,23857`，护甲类 `DamageBonusSpells` 非 SLK 列，对应 `R5.3` 七行克制矩阵口径），并核 `openwar3/tools/data-readme.md:171,175,179-184` 只给 `dataa1..datai1` 与 `AbilityMetaData.slk` decoder ring、`tools/verify-gameplay-constants.mjs:5-8,20` 范围不含 `spells.ts`
- **THEN** 系统 SHALL 只登记「结构 [已核] / 真值 [待核]」两层标记，MUST NOT 把 `d(lvl,5,0.5)` 等字面量冻结进本项目编译期常量（ADR 0004）、MUST NOT 用合成中性值冒充真值、MUST NOT 把护甲类倍率混入护甲数值；`[待核]` 只留「数值真值需本机合法导出表 / 原版客户端 tooltip 或字符串明文核对」（谁：`content-owner` + 人工；用什么：本机合法导出表与原版客户端；怎么消：核出真值后运行时注入、不冻结）与「真窗口人工验收 / CI 双平台」两类并写清「谁、用什么、怎么消」，参考缺口按 `UPSTREAM.md:114` 回人拍板、不臆造；验证见 `tasks.md` 1.3 / 7.2。

### Requirement: 权威字段四处同步与三版本号条件口径

系统 SHALL 按「能自查先自查」以两套触发条件收敛权威运行态字段口径：新增权威状态 MUST 同时进入状态哈希与由 `SNAPSHOT_VERSION`（当前 29）定义的快照及 `restore_snapshot` / `first_difference()` 四处同步；零新增时 MUST 保持三版本号 29 不变。业务规则 `R12.2` / `R12.4` / `R6` / `S4`，ADR 0002 / 0005；结论 K4，见 `design.md`「## 参考项目对照」。

#### Scenario: 零新增权威字段收敛口径、29 不 bump（R12.2 / R12.4 / 结论 K4 / C23 先例）

- **WHEN** 自查收敛为纯函数派生 + 编译期静态表（按 C9 先例不进 `compute_defs_hash`）、零新增权威运行态字段
- **THEN** 系统 SHALL 保持 `SNAPSHOT_VERSION` / `SIM_VERSION`（`crates/w3-core/src/snapshot.rs:288-289`）/`PROTOCOL_VERSION`（`crates/w3-net/src/packet.rs:141`）仍 **29** 不 bump、`HEADER_LEN=25`，四处同步（`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `restore_snapshot` / `first_difference()`）、`compute_defs_hash` 布局与内容身份、ADR 0005 canonical 线格式、`sim_match_frame.rs` 单流拓扑、码表与计数、`w3-core` 分层依赖全部零改动；golden hash 沿用 29 基线、不重取、不冒充逐字节不变也不冒充已换值；按 C23 / C31「能自查先自查、口径推进非翻案」如实登记并列入 `decision-memo.md`「## 待确认项」；验证见 `tasks.md` 3.1 / 6.2。

#### Scenario: 若新增权威字段则四处同步、29→30 全套与版本明确拒绝（R12.4 / ADR 0002 / 结论 K4）

- **WHEN** 实施期自查证明确需新增权威运行态字段（整数 / 布尔 / `BTreeMap` 稳定键序）以承接 `healWave` 治疗侧结算
- **THEN** 系统 SHALL 同时把该字段写入 `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `restore_snapshot` / `first_difference()` 四处同步，三版本号 29→**30** 全套 bump、旧 v29 及更早按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝且不提供迁移、版本拒绝先于 payload 解码，ADR 0005 canonical 线格式随动显式登记（`w3net.proto` 无新增 tag / 变体则一字不动）、golden hash 按新实现两次实跑重取、跨 crate 版本断言同口径适配、按既有体例追加 `docs/decisions/0002-determinism.md` 复核记录；MUST 按 `CODEBUDDY.md §8` 同步回查四件套并**重走规格门 + 人拍板**，不静默放行；借鉴 `vera20k` 固定提交 `305ea3a75` 的 `src/net/lockstep.rs` 等四处同步 / 版本拒绝门禁动机、T6 线格式仍以 ADR 0005 为准；验证见 `tasks.md` 3.2 / 3.3。

### Requirement: B 组 residual 全量收口与规格门条件边界

系统 SHALL 在规格门批准后按「方向拍板覆盖」同源就地刷新 C30 / C31 四件套 21 处锚漂移并同步回查其余三份，MUST 对纯口径 / 锚订正 residual 按既有先例就地订正或如实登记、不追溯改归档件。业务规则 `R12.2` / `R12.7` / `R1.4` / `S1`，ADR 0001 / 0002；结论 K6，见 `design.md`「## 参考项目对照」。

#### Scenario: 21 处锚漂移规格门批准后同源刷新与四件套同步回查（R12.2 / 结论 K6）

- **WHEN** 规格门批准后修订 C30（`ability-runtime-mechanism-reconciliation`）/ C31（`ability-wave-settlement-shapes`）四件套仍引 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md:686-718` / §7 `:1197` 的 21 处锚（实测 `#### 5.8.7` 在 `:694`、`## 7.` 在 `:1391`）
- **THEN** 系统 SHALL 由 `spec-steward` 同源就地刷新 21 处锚、按 `CODEBUDDY.md §8` 同步回查其余三份 artifact 并**重走规格门 + 人拍板**、由 `critic` 复审，MUST NOT 成文期先改四件套（会触发指纹失配与规格解锁）；`CONTRIBUTING.md:63`「由 `SNAPSHOT_VERSION` 定义的快照字段或恢复校验（当前 12）」就地订正 29（唯一未登记的当前态消费者），`grep -rln "当前 12"` 其余命中属历期历史登记、按先例零改写；`docs/roadmap/1.0-gameplay-milestones.md` §8 与 `docs/decisions/0002-determinism.md` 复核记录按 C32 结论不追加、仅当 C33 触发新增权威字段 / bump 版本号时按既有体例追加；验证见 `tasks.md` 2.1 / 2.2。

#### Scenario: 历期口径 / 锚 residual 按先例零改写或保留历史注记（R12.7 / R1.4 / 结论 K6）

- **WHEN** 复核 `crates/w3-core/**` 其余 6 处 `C14 链` 历期口径（`ability_conditional.rs:141`、`ability_wave_field.rs:71,140`、`sim_match_combat.rs:1128`、`tests/ability_wave_field_settlement.rs:33,665`）、`docs/porting/**` 61 行「在 E 盘」历期同步段、Warsmash 本地 HEAD 短哈希 stale（`UPSTREAM.md:38` 的 `74c12571`，见 `docs/porting/comparison/05-经典开局装配与拾取对照.md:124`、`docs/porting/warsmash/details/08-开局布阵与拾取添加混合语义.md:37,113`）、归档历史快照残留（`ConcordRTS` 等）、`R1.2.2` 非正式编号、「9 条 residual」与 R9 已消解的计数精度、`critic` 同源 10 行口径
- **THEN** 系统 SHALL 按 `UPSTREAM.md:38` Q10 先例「只写定性结论 + `git diff --stat` / `--numstat` / `--shortstat` 复核入口、不写死具体哈希为已核」交独立 change 追溯改写或保留历史注记、归 `docs-owner`，MUST NOT 追溯改归档件 / 改矩阵固定提交列 / 静默改权威规则条文；`R1.4` 特别校验（建筑 / 树木 / 金矿 / 资源点 MUST NOT 出现在 `Move` 命令 Scenario、框选含建筑时只为可移动单位生成 `Move`）与 `R12.7` AI 玩家席位口径本批不涉及、不变；验证见 `tasks.md` 2.3 / 2.4。

### Requirement: 专项回归、反向验证与 determinism 重跑

系统 SHALL 对涉及 `w3-core` 权威状态 / 帧序 / 状态哈希 / 快照的新增回归测试证明缺陷态会失败、修复后通过，MUST 重跑 `cargo test -p w3-core --test determinism`。业务规则 `R6` / `R12.2` / `R12.4` / `S3`，ADR 0002 / 0004；结论 K4，见 `design.md`「## 参考项目对照」。

#### Scenario: 反向验证形态①/②与 determinism 重跑（R12.2 / CODEBUDDY.md §5 / 结论 K4）

- **WHEN** 新增 / 修改涉及 `w3-core` 权威状态、帧序、命令排序、状态哈希或快照的回归测试
- **THEN** 系统 SHALL 以形态①（测试内构造反例 + 元断言防退化）或形态②（缺陷态 / 修复态 A-B 对照、刻意改坏被测代码验红并保留命令输出与源码 md5）证明缺陷态失败、修复后通过，MUST NOT 以「全绿」冒充反向验证；无法构造缺陷态的 MUST 在 `design.md` 登记理由与替代证据、由 `critic` 清单第 11 项③复核；MUST 重跑 **`cargo test -p w3-core --test determinism`** 与 `cargo test -p w3-core --test determinism -- --nocapture`；VM 单平台结构门禁通过 MUST NOT 冒充 CI 双平台 `verify_all.py` 或双平台 golden hash 逐字节比对通过、不得写成「已验证跨平台」；验证见 `tasks.md` 4.1 / 6.2。

### Requirement: 规则文档同步与移植文档契约诚实边界

系统 SHALL 按 `WC3-MELEE-RULES.md §14` 第 5 条给「## 规则文档同步」结论并收尾同步附录「规则 → 实现覆盖对照」与 §15 变更记录，MUST 按 `openspec/config.yaml` 的 `rules.tasks` 登记移植文档契约、MUST NOT 预填执行结论与验证数字。业务规则 `R6` / `R12.2` / `R12.4` / §14 第 5 条 / `S1` / `S3` / `S4`，ADR 0001 / 0002 / 0004；结论 K5 / K6，见 `design.md`「## 参考项目对照」。

#### Scenario: 规则文档同步结论与 C20–C32 零改动（R6 / R12.2 / §14 第 5 条）

- **WHEN** 玩法 change 收尾回答是否需要同步 `docs/references/WC3-MELEE-RULES.md`
- **THEN** 系统 SHALL 给「需同步」结论（成文期给结论、不预填执行数字），按 §14 第 5 条与 `CODEBUDDY.md §9` 就地追加 §15 变更记录 1 行（依据 §14 第 2 条注明日期 2026-12-31 与依据：用户拍板「B 组 + 技能新批次」）并同步附录「规则 → 实现覆盖对照」`R6（§6）· 技能独立行` / `R12（§12）` 行末列，由 `verify_all.py::rule_doc_sync_check()` 校验结构、`critic` 清单第 13 项复核语义；结论写进 `decision-memo.md`「## 规则文档同步」；MUST NOT 改 `R-x.y` 条文 / `S1`–`S6` 与 `N1`–`N6` 范围 / 参考项目数量 / 状态标记口径 / 三态判定；**C20–C32 十三个 active change 四件套与归档件、主 `openspec/specs/ability-system/spec.md` 成文期 MUST 零改动**（归档时才合并 ADDED delta）；验证见 `tasks.md` 5.1 / 6.3。

#### Scenario: 移植文档契约与参考项目对照复核（R12.2 / ADR 0001 / 结论 K5 / K6）

- **WHEN** 收尾按上游 token 登记并同步 `docs/porting/**`，并复核 `design.md`「## 参考项目对照」的 K1–K6 逐条落点
- **THEN** 系统 SHALL 声明移植文档契约：文档类别（推导层对照 / 索引登记行的就地订正）、front matter（`status` / `owner` / `token` / `updated`）、最近 `docs/porting/00-索引.md` 登记位置、`python tools/scripts/check_porting_docs.py` 验证步骤；tasks 全勾之后、归档之前 MUST 由 `port-doc-syncer` 按上游 token（`openwar3` / `warsmash` / `vera20k`）完成同步并把「## 移植文档同步」结论写进 `decision-memo.md`；`docs/porting/**` 是 L3 推导层、非权威，不覆盖 `CODEBUDDY.md` / `WC3-MELEE-RULES.md` / ADR / `openspec/specs`；矩阵命中 T7 / T4 主、T3 / T1 / T6 / T2 交叉、T5 不命中（`UPSTREAM.md:98-104,113,118`），由 `critic` 清单第 12 项复核锚能否打开、是否误带 AGPLv3 代码或 `double` 路线、是否把 `openwar3` 自述结论冒充本项目已验证事实；参考缺口按 `UPSTREAM.md:114` 回人拍板、不臆造；真窗口人工验收 / CI 双平台 / 双平台 golden hash 一律「待人工 / 待 VM」、不标通过；验证见 `tasks.md` 5.2 / 6.3 / 7.1。

### Requirement: 参考对照编号一致性

系统 SHALL 令四件套的参考对照结论编号 K1–K6 全局一致、逐条可打开、主题一一对应，MUST NOT 把结论编号错位或把参考项目结论冒充本项目已验证事实。业务规则 `R6` / `R12.2` / `R12.4`，ADR 0001 / 0002 / 0004；结论 K1–K6，见 `design.md`「## 参考项目对照」。

#### Scenario: K1–K6 逐条落点与许可证边界（R6 / R12.2 / 结论 K1–K6）

- **WHEN** 复核 `proposal.md` / 本 delta / `design.md` / `tasks.md` 的参考对照编号与主题对应关系
- **THEN** 系统 SHALL 保持 K1「`ACbc` 是 `ANbf` 下 creep 别名、非独立分派 code」、K2「`spendWave` 伤害预算与 `healWave` 治疗均摊两套机制」、K3「B 类倍率无本机导出列可核、结构 [已核] / 真值 [待核]」、K4「`vera20k` 四处同步 / 版本拒绝门禁动机、T6 线格式以 ADR 0005 为准」、K5「`WarsmashModEngine` `core/assets/abilityBehaviors/` 按种族 / 英雄分组行为结构」、K6「`UPSTREAM.md:38` / 06 篇 `:694` / `:1391`、`CONTRIBUTING.md:63` 锚可核验性与 Q10 先例」逐条一致；项目 / 路径 / 借鉴 / 不借鉴（含许可证理由）/ 锚见 `design.md` 同编号条目（矩阵 `UPSTREAM.md:98-106,110-111,113,114,118`，固定提交 `f66d2830` 见 `:15`）；`WarsmashModEngine`（AGPLv3）禁止复制代码、`openwar3`（MIT）不作 WC3 玩法 / 格式 / 数值 / 规则事实源（业务规则唯一权威 `WC3-MELEE-RULES.md`）；B 组 residual 不命中 T1–T7 实现主题（C32 `design.md:52` 先例）、只落矩阵「维护」/「复审」；验证见 `tasks.md` 7.1 与 `decision-memo.md`「## 待确认项」。
