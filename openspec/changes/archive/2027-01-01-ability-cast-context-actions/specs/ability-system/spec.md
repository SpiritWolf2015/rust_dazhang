# Spec Delta

## ADDED Requirements

### Requirement: 最后 11 个固有盲区 code 的运行时动作承接

系统 SHALL 逐 code 承接 C23 后剩余 11 个固有盲区 code，使 213 真 code 全部有明确承接；施法 `ctx`（`target_id` / `x` / `y`，Q47.16 整数原始值）与相应权威字段 MUST 进入状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 24→25）四处同步，三版本号 24→25、ADR 0005 线格式随动。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则 `WC3-MELEE-RULES.md` `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`（`R1.4` 特别校验）。实现状态仍按三态判定「部分落地」、不升级、不冒充逐项语义对齐。

#### Scenario: 11 条逐 code 分派形状与施法 ctx 三字段（R6 / R7.6 / R5.3 / ADR 0001 / ADR 0004）

- **WHEN** 按 `reference-researcher` 参考对照报告与 `openwar3-archaeologist` 考古对照报告的 11 键 handler 逐条实测（`spells.ts`：`Adev`:2278 / `ACdv`:2285 → `devourSpell`:1491；`Ambt`:3430；`Auns`:3735-3739；`Amed`:4090-4092；`ANsl`:4692-4699；`Agra`:4741；`Asac`:4843-4849；`Atlp`:4871-4874；`Atdp`:4876；`AIdm`:4948-4952；`SPELL_HANDLERS`:1696、`type Handler`:738、`SpellApi`:36、`CastContext`:721-723、`d(lvl,i,def=0)`:870-873、`lv(def,rank)`:5100-5102）落编译期逐 code 分派形状
- **THEN** 系统 SHALL 登记 **11 条 / 11 code**（按 code 字面量升序、逐条唯一、全在 213 真 code 白名单内），逐条中文注释登记上游动作形状与依据；系统 SHALL 引入施法 `ctx` 三字段 `target_id` / `x` / `y`，对应 `CastContext`:721-723 的 TS `number` 字段形状，但本项目坐标 MUST 一律用 `SimFixed` Q47.16 整数原始值、MUST NOT 引 `f64` / `HashMap` / 墙钟 / 独立随机源 / IO；`SPELLAPI_PRIMITIVE_RULES` **244 条 / 188 unique code**、`SpellApiAction` 37 变体、`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）MUST 逐字节不动、MUST NOT 新增 `EffectKind` 码与 proto 变体（如需新增 `GameplayCommandKind` / proto tag MUST 显式登记并说明 ADR 0005 canonical 线格式随动与 `PROTOCOL_VERSION` bump 口径、回到人拍板）；`d()` 默认值 / `lvl.area` 等数值真值 MUST NOT 冻结进编译期默认常量（ADR 0004）；规则组 / 新模块 SHALL 守 `check_code_budget.py` 单文件 2000 行 / 单函数 200 行；MUST NOT 复制 TS 源文件 / 引明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / 依赖或子模块；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: 槽位真值运行时注入与早退判据形状（R6 / R12.2 / ADR 0004）

- **WHEN** 11 code 的运行时动作读取等级槽位真值（如 `Auns`:3735-3739 的 `unsummonBuilding(...,d(lvl,0,0.5),d(lvl,1,50))` 槽 0 ratio / 槽 1 step、`AIdm`:4948-4952 的 `if(lvl.area>0) fellTrees(...)`、`Agra`:4741 的 `grabTree(caster,def,rank,ctx.x,ctx.y)`）与早退判据（`devourSpell`:1492-1493 的 `!t||!api.hostile||t.building||t.isHero`、`Asac`:4843-4849 的 `!t||t.isHero||t.building||!caster.building`、`Atlp`:4871-4874 的 `!t||t===caster||t.owner!==caster.owner||t.flying`、`ANsl`:4692-4699 的 `lvl.summon && t.typeId!==lvl.summon`）
- **THEN** 槽位真值 MUST 运行时读本机合法导出表注入、不冻结进编译期默认常量（ADR 0004），派生口径沿用 `level.data[slot]` 与既有 `AbilitySemantic.value_slot`；早退判据系统 SHALL 只承接既有 `context.target` / `AbilityTargetKind::Entity` / `cast_targs_mask`（`crates/w3-core/src/sim_match_combat.rs:1253` 的 `conditional_effects()` 调用点）、`AbilityTargetKind`（`ability_system.rs:944`）与 `("tree", TargetWord::Tree)`（`ability_targeting.rs:105`）可表达的判据形状，MUST NOT 引 `getUnit` · `hostile` · `lv` 深层判据 / `api.hostile` / `Math.hypot` / `Infinity` 半径；`SPELLAPI_PRIMITIVE_RULES` 244 条与 `spellapi_effects()` / `spellapi_rules_by_code()` / `conditional_effects()` 三函数体与签名逐字节不动、双门控 + 槽位配对语义与 C10 六条精确规则优先不变、无 `.or_else` 绕过、单一查表出口与单一追加点；数值真值 [待核] 只留需本机导出核对一类并写清消法；验证见 `tasks.md` 2.2 / 3.2 / 4.2。

#### Scenario: 权威运行态承接与帧结算、复用既有等价权威态（R6 / R12.2 / ADR 0002）

- **WHEN** 在既有每帧消费点按稳定 `EntityId` 序承接 11 code 的 `devour` / `setReplenishTarget` / `unsummonBuilding` / `dropHeldCorpses` / `removeFromGame` / `grabTree` / `sacrificeInto` / `boardPilot` / `dropPilots` / `fellTrees` 及其逐帧 `tick*` 结算（`world.ts`：`setReplenishTarget`:24644 → `well.replenishTargetId`，`tickReplenish`:17617-17670；`unsummonBuilding`:11322-11342；`grabTree`:21190-21207 → `caster.warClub`；`sacrificeInto`:7425-7438 → `pit.building.queue`；`boardPilot`:24745 → `issueGarrison`:7825 / `cargoHold`:7712-7725 归一 `"Acar"`:7722；`dropPilots`:24746-24748；`dropHeldCorpses`:24363-24374 / `claimCorpses`:24330-24349；`removeFromGame`:24720；`fellTrees`:24764 → `fellTreesInternal`:24794-24803；`devour`:24625 → `devourInternal`:17978-17992 / `tickDevour`:17995-18020；`spellApi`:24544）
- **THEN** 系统 SHALL 优先复用既有等价权威态以减少新增字段：`FactionMechanicsState.moon_wells: BTreeMap<EntityId,i64>`（`crates/w3-core/src/faction_mechanics.rs:474`）、`corpses: BTreeMap<EntityId,u32>`（`:466`）、`advance_faction_mechanics_moon_wells`（`sim_match_items_faction.rs:1468`）、`faction_bind_moon_well`（`:1646`）、`RaiseCorpse` / `ConsumeCorpse` / `BindMoonWell` 命令（`gameplay.rs:1989,1995,2018`）、`melee_mechanisms.moon_well_charges`（`:456`）、`CastPoint` / `CastArea` / `CastDirection` 命令（`gameplay.rs:2069,2076,2084`）；结算 MUST 用 30 Hz 整数帧与稳定 `EntityId` 序、MUST NOT 引 `api.rng()`（`spells.ts:37`）/ `tick(dt)` 浮点秒制（`world.ts:25873`）/ `Math.hypot`（`spells.ts:1127,1160`；`world.ts:4751,5536`）/ `emitEffect`（`:199,1495`）/ `this.corpses`（`world.ts:9336`）/ `ctx.wave` 预算重入（`:726-727`）/`BuildJob.timeLeft` 浮点时长 / `Infinity` 半径；借上游「槽位真值运行时注入、稳定序遍历（`world.ts:17996,24365`）、整数帧结算」形状，MUST NOT 新增帧阶段或独立随机源、MUST NOT 改 `step()` 既有阶段顺序、`Settlement` / `notify_creep_death` 单一死亡登记口径不变；`SUMMON_FALLBACK`:1257-1260 只服务 `AUcb` / `ANef`、MUST NOT 纳入这 11 code；验证见 `tasks.md` 3.1 / 3.2 / 4.2。

#### Scenario: 新权威运行态字段进四处同步与三版本号 24→25（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 因施法 `ctx` 与相应权威运行态字段引入而同步确定性契约（`docs/decisions/0002-determinism.md:194` 四处同步口径、`docs/decisions/0005-protobuf-payload.md:34-44` canonical / `PROTOCOL_VERSION` 口径）
- **THEN** 新增权威状态字段 MUST **同时**进入 `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照（帧提交后的完整状态、头部含 `defs_hash` / `content_hash`） / `restore_snapshot` / `first_difference()` 四处同步；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION`（`crates/w3-core/src/snapshot.rs:205-206`） / `PROTOCOL_VERSION`（`crates/w3-net/src/packet.rs:105`） MUST 由 24 bump 到 **25**（`snapshot.rs:201` 记 23→24 全套同步先例），旧 v24 及更早快照 / 回放 / 网络包按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移；`compute_defs_hash` 布局与内容身份 MUST 不变，编译期静态表按 C9 先例不进 `compute_defs_hash`（已知限制）；ADR 0005 canonical 线格式随动（`字段编号只追加、不复用、不改名`、`repeated` + 显式顺序、禁止 unknown fields 透传、禁止非规范 varint），如需新增 proto tag / `GameplayCommandKind` MUST 显式登记并说明随动口径、回到人拍板、不臆造；`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（码 0–20）、`ABILITY_BEHAVIOR_BITS` 稳定位序逐字节不动；验证见 `tasks.md` 3.1 / 4.3 / 4.4 / 5.1。

#### Scenario: 双实例逐帧哈希 / 快照一致与 first_difference()（R12.2 / R12.4 / ADR 0002）

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进含 11 code 运行时动作与新权威字段的逐帧结算
- **THEN** 双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，bump 后 25）MUST 一致、`first_difference()` MUST 为 `None`、恢复一致；golden hash SHALL 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C23「按新实现两次实跑复核同值」口径，因新增权威字段与结算取值可能变），MUST NOT 沿用旧值或冒充逐字节不变 / 已换值；`rust-toolchain.toml` 固定 1.101.0 / rustfmt 1.12.0，本批 Unix VM 验收与 CI 同版；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；跨平台确定性仍按 ADR 0002 复核记录口径、不声称全平台达成；验证见 `tasks.md` 4.3 / 4.4 / 5.1。

#### Scenario: 缺表 / 未登记 code / 合成 fixture 回落 C23 链与 R1.4 不可移动性（R6 / R1.2 / R1.4 / R12.2）

- **WHEN** 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture 推进效果链，且含 11 code 命中 / 未命中帧
- **THEN** 未命中 MUST 逐字节回落 C23 链；命中派生 MUST 按稳定 `EntityId` 序与既有 `EffectDef` 组合结算、不新增帧阶段 / 独立随机源；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（`R1.4` 特别校验，可移动性由定义层数据决定、MUST NOT 用名字 / 段位白名单，`R1.2`）；`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变；`ABILITY_BEHAVIOR_BITS` 稳定位序与 C10 六条精确规则优先 MUST 不变、无 `.or_else` 绕过；验证见 `tasks.md` 3.2 / 4.2 / 4.3。

#### Scenario: 213 code 归属口径演进与不新增 EffectKind 码 / proto 变体（R6 / R7.6 / §14 第 5 条）

- **WHEN** 收口 C23「11 code 属固有盲区 / 剩 11 code / 213 code 归属 188/14/11」口径并登记本批承接后的归属
- **THEN** 系统 SHALL 如实登记 **11 code 已承接、剩 0 个固有盲区**，213 code 归属口径由 **188/14/11 → 11 已承接、剩 0 个固有盲区** 推进（口径推进、非翻案；`docs/porting/**` 按 `feedback_porting_docs_stay_current` 就地订正正文与计数、不追加订正段、不重编号，`00-索引.md` C23 历史同步段不追溯改写）；**244 条 ≠ 213 code 不冒充逐项对齐**；MUST NOT 新增 `EffectKind` 码与 proto 变体（如需新增 `GameplayCommandKind` / proto tag MUST 显式登记并说明 ADR 0005 随动与 `PROTOCOL_VERSION` bump 口径、列入待确认项由人拍板）；C23 已把 14 类光环深层 `stat_mod` 种类登记为已知限制、本批 MUST NOT 冒充已实现；实现状态仍按三态判定「部分落地」、不升级；验证见 `tasks.md` 3.2 / 6.1 / 6.2。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-core/tests/ability_cast_context_actions.rs`（≥8 项）逐项核 11 条分派升序 / 唯一 / 白名单、`ctx` 三字段与 Q47.16 整数原始值、槽位真值运行时注入不冻结、早退判据形状、新权威运行态字段进四处同步与三版本号 24→25、双实例逐帧哈希 / 快照一致、`first_difference()` 为 `None`、golden hash 两次实跑、`R1.4` 不可移动性不动，并按 VM 全量测试失败输出逐项适配既有回归（只改期望、保留元断言与稳定序语义）
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让表非稳定序 / 混入未登记 code / 新增 `EffectKind` 码 / 新权威字段漏进四处同步 / `f64` 混入 / 缺 ctx 早退失效等缺陷态必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`「## 验证记录」）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，bump 后 25）一致、`first_difference()` 为 `None`；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.1 / 4.2 / 4.3 / 4.4 / 5.2。

#### Scenario: 中性夹具、已知限制与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对参考对照两层标记、不借鉴清单与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C23 链；如实登记 `SpellApi` 运行时 `ctx.wave` 预算重入 / `WaveImpact` 对象展开 / `api.rng()` 独立随机流 / `tick(dt)` 浮点秒制 / `Math.hypot` 几何 / `this.corpses` / `emitEffect` 表现层 / `getUnit` · `hostile` · `lv` 深层判据 / 14 类光环深层 `stat_mod` 种类 / 编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；`[待核]` 只留数值真值需本机导出核对与真窗口人工验收两类并写清「谁、用什么、怎么消」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 3.2 / 4.3 / 5.1 / 6.1 / 6.3。
