# Spec Delta

## ADDED Requirements

### Requirement: 14 个 AURA_BUFFS 光环深层语义承接

系统 SHALL 逐 code 承接 C23 只做静态形状的 14 个 `AURA_BUFFS` 光环深层语义；新增 stat 种类与权威字段 MUST 进入状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（25→26）四处同步，三版本号 25→26、ADR 0005 线格式随动。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则 `WC3-MELEE-RULES.md` `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`（`R1.4` 特别校验）。本批属已知限制收口、非新增 code 承接；244 条 ≠ 213 code 不冒充逐项对齐，三态「部分落地」不升级。

#### Scenario: 14 条逐 code 深层语义规则组与新 stat 种类（R6 / R7.6 / R5.3 / ADR 0001 / ADR 0004）

- **WHEN** 按 `reference-researcher` 参考对照报告与 `openwar3-archaeologist` 考古对照报告的 `AURA_BUFFS`:5288-5355 逐 code 实测落编译期逐 code 深层语义规则组（`AuraEffect` 8 字段 `spells.ts:5261-5283`、`BuffKind` `world.ts:729-742`、`d(lvl,i,def)`:870-873、`lv(def,rank)`:5100-5102）
- **THEN** 系统 SHALL 登记 **14 条 / 14 code**（**按 code 字面量升序、逐条唯一、全在 213 真 code 白名单内**：`AEah AEar AHab AHad AOac AOae AUau AUav Aabr Aakb Aapl Aarm Aasl Aoar`），逐条中文注释登记上游 kind / 主槽 / 双列次槽 / 标记与依据（`AEah` thorns :5308；`AEar` damagePct rangedOnly :5298；`AHab` manaRegen d(0,0.75) :5290；`AHad` armor d(0,1.5) :5289；`AOac` damagePct :5299；`AOae` haste 双列 d(0,0.1)/d(1,0.05) :5293；`AUau` haste+hpRegen 两条 effect :5294-5297；`AUav` lifesteal meleeOnly :5300-5307；`Aabr` hpRegen pctOfMax :5337；`Aakb` damagePct :5309；`Aapl` dot duration d(0,120)+undispellable+唯一 hostile :5310-5317；`Aarm` manaRegen pctOfMax :5338；`Aasl` haste 或 slow 符号分支 d(0,-0.6)/d(1,0) :5348-5354；`Aoar` hpRegen pctOfMax :5336）；系统 SHALL 新增 armor / manaRegen / hpRegen / haste / damagePct / lifesteal / thorns / dot / pctOfMax 派生 stat 账本，算术 MUST 用 `SimFixed` Q47.16 整数（乘法 i64 乘后 `>>16`）、MUST NOT 引 `f64` / `HashMap` / 墙钟 / 独立随机源 / IO；`SPELLAPI_PRIMITIVE_RULES` **244 条 / 188 unique code**、`SpellApiAction` 37 变体、`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（码 0–20）MUST 逐字节不动；槽位真值 / 倍率 / radius / duration MUST NOT 冻结进编译期默认常量（ADR 0004）；规则组 / 新模块 SHALL 守 `check_code_budget.py` 单文件 2000 行 / 单函数 200 行；MUST NOT 复制 TS 源文件 / 引明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / 依赖或子模块；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: 槽位真值运行时注入、每帧重算派生与同组最强去重（R6 / R12.2 / ADR 0002 / ADR 0004）

- **WHEN** 14 code 的深层语义读取等级槽位真值（`d(lvl,i)` 主槽 / `value2` 双列次槽）、`recomputeStats` 逐 kind 派生（`world.ts:16425-16426,16449,16483,16563,16603,16609,16612,16629`）与同组多源同帧判据（`auraPassHeld`:18450-18460、`auraGroup="${code}:${kind}"`:18314、`AURA_EFFECTS` WeakMap:4236）
- **THEN** 槽位真值 MUST 运行时读本机合法导出表注入、不冻结进编译期默认常量（ADR 0004），派生口径沿用 `level.data[slot]` 与既有 `AbilitySemantic.value_slot`；系统 SHALL 按 **每帧重算派生、按组去重取最强、不叠加** 的等价形状结算（`Settlement::stat_mod`）、MUST NOT 每帧 `saturating_add` 到永久账本、MUST NOT 让同组多源叠加；`dot` 每帧伤害 SHALL 走 `tickBuffs`:17391-17395 等价整数帧结算路径；`SPELLAPI_PRIMITIVE_RULES` 244 条与 `spellapi_effects()` / `spellapi_rules_by_code()` / `conditional_effects()` 三函数体与签名逐字节不动、双门控 + 槽位配对语义与 C10 六条精确规则优先不变、无 `.or_else` 绕过、单一查表出口与单一追加点；数值真值 [待核] 只留需本机导出核对一类并写清消法；验证见 `tasks.md` 2.2 / 3.1 / 4.2。

#### Scenario: 受益集判据（radius / 三解 side / rangedOnly / meleeOnly / pctOfMax / undispellable / duration）（R6 / R12.2 / ADR 0002）

- **WHEN** 在既有每帧消费点（`crates/w3-core/src/sim_match_world.rs:1361`）承接 `applyAuras`:18081 → `auraSources`:18354-18372 → `lvl.area || 900`:18108 → `r2=radius*radius`:18139 / `dx*dx+dy*dy>r2`:18159-18161 → `auraSide` 三解 :18327-18339（由 `targs1` 旗标）→ `targetAllowed`:18797 → `applyBuffInternal`:18183 的等价受益集判据
- **THEN** `radius` MUST 用**整数平方比较**、MUST NOT 引 `Math.hypot`（`world.ts:4751,5536`）或 `Infinity` 半径；敌我**三解 side** SHALL 由既有旗标派生、按稳定 `EntityId` 序结算；`rangedOnly`:18171 / `meleeOnly`:18176,:18264-18267 需权威 `weapon.ranged` / enabled-weapons 标记（`ranged=!!t.weapon?.ranged`:18168）；`pctOfMax` 时 `value=e.value*(manaRegen?t.maxMana:t.maxHp)`:18179 需目标 `max_hp` / `max_mana` 参与解析且 MUST 用 Q47.16 定点乘算；`undispellable` / `duration` / aura-TTL（`spells.ts:1384-1385` `survivesDispel`、`AURA_TICK`:3911 / `AURA_REFRESH`:3916）需 `BuffInstance` 增旗标与**整数刷新时钟**、`timeLeft` MUST NOT 用浮点；三解 side / radius / duration 需 `AuraState` 增字段（`gameplay.rs:1805`、`auras: BTreeMap<u32,AuraState>`:2660、`ability_aura_broadcast.rs:229` 派生）；结算 MUST 用 30 Hz 整数帧与稳定 `EntityId` 序、MUST NOT 引 `api.rng()`（`spells.ts:37`）/ `tick(dt)` 浮点秒制（`world.ts:25873`）/ `auraClock -= dt`（`:26136-26138`）/ `emitEffect`（`spells.ts:199,1495`）表现层、MUST NOT 新增帧阶段或独立随机源、MUST NOT 改 `step()` 既有阶段顺序、`Settlement` / `notify_creep_death` 单一死亡登记口径不变；14 光环不在 `SPELL_HANDLERS`:1696、走 `AURA_BUFFS[ab.code]` 分派（`world.ts:18093`）；验证见 `tasks.md` 2.2 / 3.1 / 4.2。

#### Scenario: 新权威字段进四处同步与三版本号 25→26（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 因新增 stat 种类与权威字段而同步确定性契约（`docs/decisions/0002-determinism.md:194` 四处同步口径、`docs/decisions/0005-protobuf-payload.md:34-44` canonical / `PROTOCOL_VERSION` 口径）
- **THEN** 新增权威状态字段 MUST **同时**进入 `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照（帧提交后的完整状态、头部含 `defs_hash` / `content_hash`） / `restore_snapshot` / `first_difference()` 四处同步；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION`（`crates/w3-core/src/snapshot.rs:214-215`） / `PROTOCOL_VERSION`（`crates/w3-net/src/packet.rs:110`） MUST 由 25 bump 到 **26**（`snapshot.rs:208-214` 记 24→25 全套同步先例），旧 v25 及更早快照 / 回放 / 网络包按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移；`compute_defs_hash` 布局与内容身份 MUST 不变，编译期静态表按 C9 先例不进 `compute_defs_hash`（已知限制）；ADR 0005 canonical 线格式随动（`字段编号只追加、不复用、不改名`、`repeated` + 显式顺序、禁止 unknown fields 透传、禁止非规范 varint），如需新增 proto tag / `GameplayCommandKind` MUST 显式登记并说明随动口径、回到人拍板、不臆造、列入待确认项；`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（码 0–20）、`ABILITY_BEHAVIOR_BITS` 稳定位序、`auras` 的 `BTreeMap` 稳定序与 FNV-1a 显式字节编码逐字节不动；验证见 `tasks.md` 3.2 / 4.3 / 4.4 / 5.1。

#### Scenario: 双实例逐帧哈希 / 快照一致与 first_difference()（R12.2 / R12.4 / ADR 0002）

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进含 14 条深层语义规则组、新 stat 账本与新权威字段的逐帧结算
- **THEN** 双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，bump 后 26）MUST 一致、`first_difference()` MUST 为 `None`、恢复一致；golden hash SHALL 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C24「按新实现两次实跑复核同值」口径，因新增权威字段与结算取值可能变），MUST NOT 沿用旧值或冒充逐字节不变 / 已换值；`rust-toolchain.toml` 固定 1.101.0 / rustfmt 1.12.0，本批 Unix VM 验收与 CI 同版；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；跨平台确定性仍按 ADR 0002 复核记录口径、不声称全平台达成；验证见 `tasks.md` 4.3 / 4.4 / 5.1。

#### Scenario: 缺表 / 未登记 code / 合成 fixture 回落 C24 链与 R1.4 不可移动性（R6 / R1.2 / R1.4 / R12.2）

- **WHEN** 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture 推进效果链，且含 14 code 命中 / 未命中帧
- **THEN** 未命中 MUST 逐字节回落 **C24 链**；命中派生 MUST 按稳定 `EntityId` 序与既有 `EffectDef` 组合结算、不新增帧阶段 / 独立随机源；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（`R1.4` 特别校验，可移动性由定义层数据决定、MUST NOT 用名字 / 段位白名单，`R1.2`）；`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变；`ABILITY_BEHAVIOR_BITS` 稳定位序与 C10 六条精确规则优先 MUST 不变、无 `.or_else` 绕过；验证见 `tasks.md` 3.3 / 4.2 / 4.3。

#### Scenario: 已知限制收口与不新增 EffectKind 码 / proto 变体（R6 / R7.6 / §14 第 5 条）

- **WHEN** 收口 C23 / C24「14 类光环深层 `stat_mod` 种类属已知限制」并登记本批承接后的口径
- **THEN** 系统 SHALL 如实登记本批为**已知限制收口、不是新增 code 承接**：C24 后 **213 真 code 全部有明确承接、剩 0 个固有盲区** 结论不变、`SPELLAPI_PRIMITIVE_RULES` 244 条 / 188 code 与 `SpellApiAction` 37 变体不变、**244 条 ≠ 213 code 不冒充逐项对齐**；`docs/porting/**` 按 `feedback_porting_docs_stay_current` 就地订正 C23 / C24 正文与计数为「C25 已承接」、不追加订正段、不重编号，`00-索引.md` C24 历史同步段不追溯改写；知识库图形化表达 SHALL 按 `CODEBUDDY.md §9` mermaid 规则（图按符号名定位、`路径:行号` 只作复核锚、不贴上游代码片段）；MUST NOT 新增 `EffectKind` 码与 proto 变体（如需新增 `GameplayCommandKind` / proto tag MUST 显式登记并说明 ADR 0005 随动与 `PROTOCOL_VERSION` bump 口径、列入待确认项由人拍板）；实现状态仍按三态判定「部分落地」、不升级；不改 `R-x.y` 条文 / S1–S6 与 N1–N6 范围 / 参考项目数量；验证见 `tasks.md` 3.3 / 6.1 / 6.2。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-core/tests/ability_aura_deep_effects.rs`（≥8 项）逐项核 14 条规则组升序 / 唯一 / 白名单、槽位真值运行时注入不冻结、受益集判据、新权威字段与 stat 种类进四处同步与三版本号 25→26、双实例逐帧哈希 / 快照一致、`first_difference()` 为 `None`、golden hash 两次实跑、`R1.4` 不可移动性不动，并按 VM 全量测试失败输出逐项适配既有回归（只改期望、保留元断言与稳定序语义）
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让表非稳定序 / 混入未登记 code / 新增 `EffectKind` 码 / 新权威字段漏进四处同步 / 每帧叠加 `stat_mods` / `f64` 混入 / radius 用开方比较等缺陷态必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`「## 验证记录」）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，bump 后 26）一致、`first_difference()` 为 `None`；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.1 / 4.2 / 4.3 / 4.4 / 5.2。

#### Scenario: 中性夹具、已知限制与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对参考对照两层标记、不借鉴清单与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C24 链；如实登记 `SpellApi` 运行时 `ctx.wave` 预算重入 / `WaveImpact` 对象展开 / `api.rng()` 独立随机流 / `tick(dt)` 浮点秒制 / `auraClock -= dt` / `Math.hypot` 几何 / `emitEffect` 表现层 / `getUnit` · `hostile` · `lv` 深层判据 / 编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；`[待核]` 只留数值真值需本机导出核对与真窗口人工验收两类并写清「谁、用什么、怎么消」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 3.3 / 4.3 / 5.1 / 6.1 / 6.3。
