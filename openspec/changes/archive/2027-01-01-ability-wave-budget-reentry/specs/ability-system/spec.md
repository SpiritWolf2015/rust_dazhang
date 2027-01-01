# Spec Delta

## ADDED Requirements

### Requirement: `CastContext.wave` 预算重入与波前权威运行态承接

系统 SHALL 逐 code 承接 `CastContext.wave` 预算重入与 `WaveImpact` 对象展开的运行时动作语义，把 244 条规则组的逐 code 波次链、冲击对象形状、按到达序预算消耗补齐；新增权威波前运行态字段 MUST 进入状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（26→27）四处同步，三版本号 26→27、ADR 0005 线格式随动。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则 `WC3-MELEE-RULES.md` `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`（`R1.4` 特别校验）。本批属已知限制收口、非新增 code 承接；244 条 ≠ 213 code 不冒充逐项对齐，三态「部分落地」不升级，C25 后「剩 0 个固有盲区」结论不变。

#### Scenario: 4 条逐 code 波次链规则组与对象展开（R6 / R7.6 / R5.3 / ADR 0001 / ADR 0004）

- **WHEN** 按 `reference-researcher` 参考对照报告与 `openwar3-archaeologist` 考古对照报告的符号级调用链（`SPELL_HANDLERS[code]` `spells.ts:1696` → `SpellApi.launchWave` `world.ts:24553` → `spawnWaveProjectile`:20679 → `SimProjectile.wave`:20714,`:291-301` → `tickWaveProjectile`:20731/20801-20802 → `applySpellEffect`:20802 → 同一 handler 重入 `ctx={targetId,x,y,wave:w}` `:20758` → `waveAllowance`:886-887 → `spendWave`:889-892 → `spellDamage`）实测落编译期逐 code 波次链规则组
- **THEN** 系统 SHALL 登记 **4 条 / 4 code**（**按 code 字面量升序、逐条唯一、全在 213 真 code 白名单内**：`ACbf ANbf AOsh AUcs`），逐条中文注释登记上游锚与金额形状（`AOsh` cap=`d(lvl,1,0)` / 每体 `d(lvl,0,75)` / `dmg>0` 才 `spellDamage` / `launchWave` `:2352-2357,2363`；`AUcs` cap=`d(lvl,1,300)` / 每体 `d(lvl,0,75)` / `dmg<=0 return` / `emitEffect(specialArt)` `:2373-2380,2386`；`ANbf` / `ACbf` 经 `breath()` 共享 cap=`d(lvl,1,0)` / 每体 `d(lvl,0,65)` / haze soak 门控 / burn buff 不占预算 `:2445,2456,902-927,925`）；`api.launchWave` 调用点恰 4 处 `:925,2363,2386,2428`；`AUim` **不读 `ctx.wave`、无预算**（`:2409-2433,2428`）MUST NOT 纳入预算规则组；`ACbc` 仅注释 `:897`、注册表无独立键，是否按 `ANbf` 族归并 MUST 回到人结合导出表拍板、列入待确认项、不臆造；系统 SHALL 按 `WaveOptions`(`spells.ts:696-706`) / `CastContext`(`:721-736`) / `SimProjectile.wave`(`world.ts:291-301`) / `WaveImpact`(`:37982`) 逐字段登记等价权威形状，算术 MUST 用 `SimFixed` Q47.16 整数（乘法 i64 乘后 `>>16`）、MUST NOT 引 `f64` / `HashMap` / 墙钟 / 独立随机源 / IO；`SPELLAPI_PRIMITIVE_RULES` **244 条 / 188 unique code**、`SpellApiAction` 37 变体、`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（码 0–20）MUST 逐字节不动；槽位真值 / 倍率 / 半径 / 预算 MUST NOT 冻结进编译期默认常量（ADR 0004）；规则组 / 新模块 SHALL 守 `check_code_budget.py` 单文件 2000 行 / 单函数 200 行；MUST NOT 复制 TS 源文件 / 引明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / 依赖或子模块；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: 权威波前对象字段、Q47.16 整数与稳定 EntityId 序（R6 / R12.2 / ADR 0002）

- **WHEN** 承接 `WaveImpact` 对象展开与 `SimProjectile.wave` 的跨帧运行态（`world.ts:20714,20760,291-301,37982`）
- **THEN** 系统 SHALL 新增**单一权威波前对象**，最少含 `ox,oy,dirX,dirY,travelled,dist,halfWidth,speed,budget`（一律 Q47.16 `SimFixed` 整数）、`hit`（稳定 `EntityId` 有序集合，替代上游 `hit:number[]`+`includes`）、`code/rank/abilityId/casterId`（`DefId` / 整数）；理由 MUST 如实登记：`settled_wave_amount()` 是「按受益者数均分」、无法表达 `spendWave` 的「按到达序逐个消费剩余额度」，且 `WaveField` 是编译期派生、明确不进四处同步（`crates/w3-core/src/ability_wave_field.rs:11-14,47-51`），预算与去重状态跨帧存活、影响伤害数值 → 按 ADR 0002 须进四处同步并 bump 版本号；新增字段 MUST 同时进入 `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `restore_snapshot` / `first_difference()`（ADR 0002 `docs/decisions/0002-determinism.md:194`）；几何与额度 MUST 用 30 Hz 整数帧步长、FNV-1a 显式字节编码不变、单一权威字段无第二套口径；`trail.art` / `hitArt` / `hitAttach` / `dot.art` / `stun.art` / `healField` / `emitEffect` / `spawnedProjectiles` / `projectileImpacts` / `spellEffects` MUST 保持表现层只读派生、不承接、不进权威状态 / 哈希 / 快照；验证见 `tasks.md` 2.1 / 3.1 / 4.2。

#### Scenario: 按到达序消费预算、跨 body 累计与耗尽后跑到 dist（R6 / R12.2 / ADR 0002 / ADR 0004）

- **WHEN** 波前逐帧命中 body 并按到达序调用 `waveAllowance`:886-887 / `spendWave`:889-892 / `spellDamage`
- **THEN** 系统 SHALL 按**到达序逐个消费剩余额度**：`cap<=0` 不封顶、`dealt=min(dmg,max(0,budget))`（`:890-891`）、预算**跨 body 累计、不跨波重置**；预算耗尽波 MUST 仍跑到 `dist`、仅伤害为 0（`:20734,20748-20757,20763`）；`travelled=min(dist,travelled+p.speed*dt)` MUST 改 **30 Hz 整数帧步长**、`halfWidth+WAVE_SWEEP_MARGIN` 取 `unitsInAreaInternal` 等价**整数平方**判据、`hit` 稳定 `EntityId` 序去重、`travelled>=dist` 即 `removeProjectile`（`:20763,20772,37925`），驱动在 projectile 循环 `:28814-28815`；`this.casting` 保存 / 恢复支撑嵌套重入 `:20821-20822` 与 `ctx.targetId && !ctx.wave` 把 Spell Shield 限定为施法 `:20815` MUST 有等价权威态、MUST NOT 引 `ctx.wave` 的 TS 对象就地回写；MUST NOT 引 `api.rng()`（`spells.ts:37`）/ `tick(dt)` 浮点秒制（`world.ts:25873`）/ `Math.hypot`（`:4751,5536,20683`）/ `emitEffect`（`spells.ts:199,1495`；`world.ts:24655`）表现层 / 新增帧阶段或独立随机源，`step()` 既有阶段顺序 MUST 不变、`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变；金额真值 MUST 运行时读本机合法导出表、不冻结（ADR 0004）；验证见 `tasks.md` 2.2 / 3.1 / 4.2。

#### Scenario: WaveImpact 均摊侧复用既有件、两套预算分离与槽位真值运行时注入（R6 / R12.2 / ADR 0002 / ADR 0004）

- **WHEN** 波前落地走 `WaveImpact` 的 `landWave` 均摊侧（`world.ts:23829,23825`，`waveImpacts` 以 `w.t-=dt` 落地 `:23501-23506`），且 4 code 读取等级槽位真值
- **THEN** 系统 SHALL **复用**既有 `WaveField` / `settled_wave_amount()` / `settled_wave_damage()` / `wave_radius_fallback()`（`crates/w3-core/src/ability_wave_field.rs:47-64,84,97,119`，文件头 `:1-7` 已自述承接 `world.ts:23817-23857` 即均摊 + 建筑减伤）、`WaveState{period,remaining,count}`(`gameplay.rs:1862-1866`) 与 `waves: BTreeMap<u32,WaveState>`(`:2708`) 整数帧波钟 + 稳定序、`wave_chain_field()`(`:143`) / `wave_chain_frames()`(`:160`) / `wave_schedule()` / `spellapi_effects()` 双门控(`ability_spellapi_rules.rs:1699`) / 244 条·188 code(`:21,177`) / `ability_conditional.rs:283-295` / `sim_match_combat.rs:159-178` / `sim_match_items_faction.rs:27-31`，MUST NOT 把均摊侧重复登记为「新覆盖」或造第二套查表 / 结算口径；**治疗预算 `maxHealPerWave` 走 `healWave` 同族均摊、与 `spendWave` 伤害预算不是同一机制**（`spells.ts:536-538,641-643,2652`；`world.ts:23818`）MUST 如实登记、MUST NOT 混入伤害预算；槽位真值 / 倍率 / 半径 / 预算 MUST 运行时读本机合法导出表注入、不冻结进编译期默认常量（ADR 0004），派生口径沿用 `level.data[slot]` 与既有 `AbilitySemantic.value_slot`；`SPELLAPI_PRIMITIVE_RULES` 244 条与 `spellapi_effects()` / `spellapi_rules_by_code()` / `conditional_effects()` 三函数体与签名逐字节不动、双门控 + 槽位配对语义与 C10 六条精确规则优先不变、无 `.or_else` 绕过、单一查表出口与单一追加点；数值真值 [待核] 只留需本机导出核对一类并写清消法；验证见 `tasks.md` 2.2 / 3.3 / 4.2。

#### Scenario: 新权威字段进四处同步与三版本号 26→27（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 因对象展开 + 新权威波前运行态字段而同步确定性契约（`docs/decisions/0002-determinism.md:194` 四处同步口径、`docs/decisions/0005-protobuf-payload.md:34-44` canonical / `PROTOCOL_VERSION` 口径）
- **THEN** 新增权威状态字段 MUST **同时**进入 `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照（帧提交后的完整状态、头部含 `defs_hash` / `content_hash`） / `restore_snapshot` / `first_difference()` 四处同步；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION`（`crates/w3-core/src/snapshot.rs:231-232`） / `PROTOCOL_VERSION`（`crates/w3-net/src/packet.rs:117`） MUST 由 26 bump 到 **27**（`snapshot.rs:225-232` 记 25→26 全套同步先例），旧 v26 及更早快照 / 回放 / 网络包按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移；`compute_defs_hash` 布局与内容身份 MUST 不变，编译期静态表按 C9 先例不进 `compute_defs_hash`（已知限制）；ADR 0005 canonical 线格式随动（`字段编号只追加、不复用、不改名`、`repeated` + 显式顺序、禁止 unknown fields 透传、禁止非规范 varint），如需新增 proto tag / `GameplayCommandKind` MUST 显式登记并说明随动口径、回到人拍板、不臆造、列入待确认项；`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（码 0–20）、`ABILITY_BEHAVIOR_BITS` 稳定位序、`waves` / `hit` 的 `BTreeMap` / 稳定 `EntityId` 序与 FNV-1a 显式字节编码逐字节不动；验证见 `tasks.md` 3.2 / 4.3 / 4.4 / 5.1。

#### Scenario: 双实例逐帧哈希 / 快照一致与 first_difference()（R12.2 / R12.4 / ADR 0002）

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进含 4 条逐 code 波次链规则组、权威波前对象与按到达序预算结算的逐帧结算
- **THEN** 双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，bump 后 27）MUST 一致、`first_difference()` MUST 为 `None`、恢复一致；golden hash SHALL 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C25「按新实现两次实跑复核同值」口径，因新增权威字段与结算取值可能变），MUST NOT 沿用旧值或冒充逐字节不变 / 已换值；`rust-toolchain.toml` 固定 1.101.0 / rustfmt 1.12.0，本批 Unix VM 验收与 CI 同版；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；跨平台确定性仍按 ADR 0002 复核记录口径、不声称全平台达成；验证见 `tasks.md` 4.3 / 4.4 / 5.1。

#### Scenario: 缺表 / 未登记 code / 合成 fixture 回落 C25 链与 R1.4 不可移动性（R6 / R1.2 / R1.4 / R12.2）

- **WHEN** 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture 推进效果链，且含 4 code 命中 / 未命中帧
- **THEN** 未命中 MUST 逐字节回落 **C25 链**；命中派生 MUST 按稳定 `EntityId` 序与既有 `EffectDef` 组合结算、不新增帧阶段 / 独立随机源；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（`R1.4` 特别校验，可移动性由定义层数据决定、MUST NOT 用名字 / 段位白名单，`R1.2`）；`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变；`ABILITY_BEHAVIOR_BITS` 稳定位序与 C10 六条精确规则优先 MUST 不变、无 `.or_else` 绕过；验证见 `tasks.md` 3.3 / 4.2 / 4.3。

#### Scenario: 已知限制收口与不新增 EffectKind 码 / proto 变体（R6 / R7.6 / §14 第 5 条）

- **WHEN** 收口 C24 / C25「`ctx.wave` 预算重入 / `WaveImpact` 对象展开属已知限制」并登记本批承接后的口径
- **THEN** 系统 SHALL 如实登记本批为**已知限制收口、不是新增 code 承接**：C24 后 **213 真 code 全部有明确承接、剩 0 个固有盲区** 结论不变、`SPELLAPI_PRIMITIVE_RULES` 244 条 / 188 code 与 `SpellApiAction` 37 变体不变、**244 条 ≠ 213 code 不冒充逐项对齐**；`docs/porting/**` 按 `feedback_porting_docs_stay_current` 就地订正 C24 / C25 正文与计数为「C26 已承接」、不追加订正段、不重编号，`00-索引.md` C25 历史同步段不追溯改写；知识库图形化表达 SHALL 按 `CODEBUDDY.md §9` mermaid 规则（图按符号名定位、`路径:行号` 只作复核锚、不贴上游代码片段）；MUST NOT 新增 `EffectKind` 码与 proto 变体（如需新增 `GameplayCommandKind` / proto tag MUST 显式登记并说明 ADR 0005 随动与 `PROTOCOL_VERSION` bump 口径、列入待确认项由人拍板）；实现状态仍按三态判定「部分落地」、不升级；不改 `R-x.y` 条文 / S1–S6 与 N1–N6 范围 / 参考项目数量；剩余已知限制（`getUnit` · `hostile` · `lv` 深层判据 / 编译期静态表不进 `compute_defs_hash`）MUST 如实登记、不冒充已消除；验证见 `tasks.md` 3.3 / 6.1 / 6.2。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-core/tests/ability_wave_budget_reentry.rs`（≥8 项）逐项核 4 条规则组升序 / 唯一 / 白名单、`AUim` 不纳入、槽位真值运行时注入不冻结、按到达序消费预算、权威波前字段与 Q47.16 整数 / 稳定 `EntityId` 序、新权威字段进四处同步与三版本号 26→27、双实例逐帧哈希 / 快照一致、`first_difference()` 为 `None`、golden hash 两次实跑、`R1.4` 不可移动性不动，并按 VM 全量测试失败输出逐项适配既有回归（只改期望、保留元断言与稳定序语义）
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让表非稳定序 / 混入未登记 code / 新增 `EffectKind` 码 / 新权威字段漏进四处同步 / 预算跨波重置 / `hit` 用不稳定序 / `f64` 混入 /「每体均分」冒充「按到达序」等缺陷态必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`「## 验证记录」）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，bump 后 27）一致、`first_difference()` 为 `None`；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.1 / 4.2 / 4.3 / 4.4 / 5.2。

#### Scenario: 中性夹具、已知限制与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对参考对照两层标记、不借鉴清单与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C25 链；如实登记 `api.rng()` 独立随机流（`spells.ts:37`）/ `tick(dt)` 浮点秒制（`world.ts:25873`）/ `Math.hypot` 几何（`:4751,5536,20683`）/ `emitEffect`（`spells.ts:199,1495`；`world.ts:24655`）表现层 / `getUnit` · `hostile` · `lv` 深层判据 / 编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；`[待核]` 只留两类并写清「谁、用什么、怎么消」：① 数值 / 键位 / 倍率真值需本机合法导出表（`Units/AbilityData.slk` + `AbilityMetaData.slk` + `WorldEditStrings.txt`）核对（ADR 0001 / 0004）；② 真窗口人工验收 / CI 双平台归人工或 VM（`CODEBUDDY.md §9 / §10`，不代签）；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 3.3 / 4.3 / 5.1 / 6.1 / 6.3。
