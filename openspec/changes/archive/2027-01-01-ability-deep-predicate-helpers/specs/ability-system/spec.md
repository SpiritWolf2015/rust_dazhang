# Spec Delta

## ADDED Requirements

### Requirement: `SpellApi` 深层判据 helper 承接（`getUnit` · `hostile` · `lv`）

系统 SHALL 承接 `getUnit` 稳定 id 查表、`hostile` 有向联盟矩阵敌我裁决、`lv` / `d()` / `requiredHeroLevel` 等级读形与越界钳制的深层判据语义，补齐 244 条规则组运行时所依赖的判据；新增权威状态字段 MUST 进入状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（27→28）四处同步，三版本号 27→28、ADR 0005 canonical 线格式随动。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则 `WC3-MELEE-RULES.md` `R6` / `R7.6` / `R5.3` / `R1.2.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`（`R1.4` 特别校验）。本批属已知限制收口、非新增 code 承接；244 条 ≠ 213 code 不冒充逐项对齐，三态「部分落地」不升级，「剩 0 个固有盲区」结论不变。

#### Scenario: 单 helper 语义与深层判据规则组（R6 / R7.6 / R5.3 / ADR 0001 / ADR 0004）

- **WHEN** 按 `reference-researcher` 参考对照报告与 `openwar3-archaeologist` 考古对照报告的 `SpellApi` 接口成员（`openwar3/src/sim/spells.ts:36,38,41,43,47,52,56`）与实现（`openwar3/src/sim/world.ts:24544-24552`）实测落编译期判据 / 规则组
- **THEN** 系统 SHALL 承接 `getUnit(id)` 稳定 id 查表与**缺失显式失败不静默降级**、按 code 字面量升序 / 逐条唯一 / 全在 213 真 code 白名单登记规则组并逐条中文注释登记上游锚；`SPELLAPI_PRIMITIVE_RULES` 是**本项目编译期静态表**（`git grep -n "SPELLAPI_PRIMITIVE_RULES" f66d2830 -- src/` 为空），上游对应物是 `SPELL_HANDLERS: Record<string, Handler>`（`spells.ts:1696`，`Handler:738`）与「唯一取 handler 并执行的分派函数」`applySpellEffect`（`world.ts:20801-20840`，`:20802` 取 handler、`:20822` 设 `this.casting`、`:20837` 调用 handler；`SPELL_HANDLERS[` 全 `src/` 共 3 处，另两处 `world.ts:20008` / `:33713` 是存在性检查、非分派）；固定提交实测计数 `api.getUnit(ctx.targetId)` 74 / `api.hostile(caster` 29 / `lv(def,rank)` 45 / `admits` 10 / `allows` 2 / `undead` 4 / `ally` 16 只作覆盖度旁证、MUST NOT 冒充逐项对齐；算术 MUST 用 `SimFixed` Q47.16 整数（乘法 i64 乘后 `>>16`）、MUST NOT 引 `f64` / `HashMap` / 墙钟 / 独立随机源 / IO；`SPELLAPI_PRIMITIVE_RULES` **244 条 / 188 unique code**、`SpellApiAction` 37 变体、`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（码 0–20）MUST 逐字节不动；MUST NOT 复制 TS 源文件 / 引明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / 依赖或子模块；规则组 / 新模块 SHALL 守 `check_code_budget.py` 单文件 2000 行 / 单函数 200 行；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: `hostile` 三段有向判据与联盟矩阵（R6 / R5.3 / R12.2 / ADR 0002）

- **WHEN** 以 `hostile(a,b)` 判定敌我（`openwar3/src/sim/world.ts:15514-15534`、`:15532-15533`、`:15565-15567`）
- **THEN** 系统 SHALL 按 `neutralPassive` 短路 → `playerPassive(a,b)` 联盟矩阵**有向**裁决 → 回落 `a.team!==b.team` 三段顺序判定，MUST NOT 退化为无向 `team` 比较或静默吞掉联盟矩阵结论；`HostileSide` 字段 `:1795`、`jassOwnerOf:1796`、`allied:15846-15850`、`undeadClassified:18755-18759`、`targetAllowedAfterKind:18808,18822` 只登记语义形状、不取数值；`WarsmashModEngine`（AGPLv3）敌我判据「玩家联盟矩阵 PASSIVE 的否定」（`JassNative510_IsUnitEnemy.java:257`、`CommonEnvironment.java:933-936`、`ABConditionIsUnitEnemy.java:12,20-27`）仅作语义旁证、MUST NOT 复制代码；判定结果 MUST 由权威状态与冻结定义导出、不引第二套口径、稳定 `EntityId` 序与 FNV-1a 显式字节编码不变；验证见 `tasks.md` 2.1 / 3.1 / 4.2。

#### Scenario: KIND / ALLEGIANCE 分离与目标允许链路（R6 / R7.6 / R12.2 / ADR 0002）

- **WHEN** 效果链按「联盟矩阵 → 敌我 → 目标允许」链路消费 `targsAdmit`（`world.ts:18784-18788`）→ `targsKindError`（`openwar3/src/sim/targeting.ts:47-99`，只管种类）→ `allegianceAdmits`（`world.ts:18848-18853`）
- **THEN** 系统 SHALL 保持**种类判据与联盟判据分离**（不互相混用、不把 `d()` 槽位错配），`:18797` 是 `private targetAllowed`、`:18808` 是 `private targetAllowedAfterKind`、`:18802` 转调前者、`:18822` 是 `if (this.hostile(caster, target))` 消费点，逐锚如实登记；字段伤害另走 `areaEffectAffects:23114`、`targetFlagSet` 归一缓存 `openwar3/src/data/abilities.ts:110` 只作语义边界；共享目标选择 helper `enemiesInArea:1110-1112` / `alliesInArea:1116-1119` / `lineTargets:1124-1141` / `chainFrom:1150-1172` / `dur:852` 只借分层形状、MUST NOT 引 TS 对象就地回写 / TS `Map` / `api.rng()` 独立随机流 / `Math.hypot` 浮点几何；既有 `ability_targeting.rs` / `EffectDef` 组合与单一查表出口 MUST 不变、无 `.or_else` 绕过；验证见 `tasks.md` 2.2 / 3.1 / 4.2。

#### Scenario: `lv` / `d()` / `requiredHeroLevel` 等级读形与越界钳制（R6 / R7.6 / ADR 0004）

- **WHEN** 规则组读取等级数据与 DataA..I 槽位（`openwar3/src/sim/spells.ts:5100-5102`、`:870-873`；`openwar3/src/data/abilities.ts:1969-1971`）
- **THEN** 系统 SHALL 承接 `lv(def,rank)=levelData[min(rank,len)-1]`（**1-based、越界钳制**）、`d(lvl,i,def=0)` 读 DataA..I 的 NaN 安全槽位读与缺值 / 越界回落、`requiredHeroLevel=max(1,reqLevel)+levelSkip*(rank-1)` 与等级门消费点 `world.ts:21841`（学技能门）/ `:22134`（降级钳制）、`abilities.ts:313-315,382,1688-1702`、`AbilityRegistry:1397`、`loadAbilityRegistry:1630`、AI 侧 clamp `openwar3/src/ai/casting.ts:605-620`；`:1966-1968` 为注释、工作树 `2f30e36f` 已漂到 `:2092` 按 `UPSTREAM.md:38` 标 [待核] 口径差、归 `docs-owner` 核定、不写死任一为已核；等级数值 MUST 运行时由本机合法导出 SLK 组装、MUST NOT 冻结进编译期默认常量（ADR 0004）、不引 SLK 覆盖 / JASS VM；既有 `level.data[slot]` 与 `AbilitySemantic.value_slot` 派生口径 MUST 不变；验证见 `tasks.md` 2.2 / 3.2 / 4.1。

#### Scenario: 槽位真值运行时注入与不冻结（R6 / ADR 0001 / ADR 0004）

- **WHEN** 命中 / 未命中帧取等级槽位、倍率、半径、目标允许位与敌我联盟矩阵真值
- **THEN** 系统 SHALL 运行时读本机合法导出表注入真值、MUST NOT 冻结进编译期默认常量或入库任何 MPQ 派生 JSON / 数值真值表（ADR 0001 / ADR 0004）；`d()` 保底 / `POLARITY_DAMAGE_SHARE` / `CREEP_HERO_RESIST_LEVEL` / `HeroAbilityLevelSkip` 一类数值真值属 [待核]、需本机合法 `Units/AbilityData.slk` / `AbilityMetaData.slk` / `MiscGame` 导出与真客户端复核并写清「谁、用什么、怎么消」，MUST NOT 据 `openwar3` 自述或实测冒充本项目已验证事实（`UPSTREAM.md:106`）；四字符 rawcode 分派键 / 行为语义注册表属 Original code、`NOTICE.md` 登记；验证见 `tasks.md` 2.2 / 3.2 / 4.1。

#### Scenario: 新权威字段进四处同步与三版本号 27→28（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 因新增权威字段 / 规则组而同步确定性契约（ADR 0002 `docs/decisions/0002-determinism.md:194` 四处同步口径、`docs/decisions/0005-protobuf-payload.md:34-44` canonical / `PROTOCOL_VERSION` 口径）
- **THEN** 新增权威状态字段 MUST **同时**进入 `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照（帧提交后的完整状态、头部含 `defs_hash` / `content_hash`） / `restore_snapshot` / `first_difference()` 四处同步；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION`（`crates/w3-core/src/snapshot.rs`）/ `PROTOCOL_VERSION`（`crates/w3-net/src/packet.rs:125`）MUST 由 27 bump 到 **28**，旧 v27 及更早快照 / 回放 / 网络包按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移；ADR 0005 canonical 线格式（proto）随动 MUST 显式登记（字段编号只追加 / 不复用 / 不改名、`repeated` + 显式顺序、禁止 unknown fields 透传、禁止非规范 varint），如需新增 proto tag / `GameplayCommandKind` MUST 显式登记并说明随动口径、回到人拍板、不臆造、列入待确认项；`compute_defs_hash` 布局与内容身份 MUST 不变、编译期静态表按 C9 先例不进 `compute_defs_hash`（已知限制）；`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（码 0–20）、`ABILITY_BEHAVIOR_BITS` 稳定位序、稳定 `EntityId` 序与 FNV-1a 显式字节编码逐字节不动；`HEADER_LEN == 25`（W3N1 25 字节固定帧头）与数值真值 25 不动；验证见 `tasks.md` 3.2 / 4.3 / 4.4 / 5.1。

#### Scenario: 双实例逐帧哈希 / 快照一致与 first_difference()（R12.2 / R12.4 / ADR 0002）

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进含深层判据 helper、新权威字段与 27→28 版本守卫的逐帧结算
- **THEN** 双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，bump 后 28）MUST 一致、`first_difference()` MUST 为 `None`、恢复一致；golden hash SHALL 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C26「按新实现两次实跑复核同值」口径，因新增权威字段与结算取值可能变），MUST NOT 沿用旧值或冒充逐字节不变 / 已换值；`rust-toolchain.toml` 固定 1.101.0 / rustfmt，本批 Unix VM 验收与 CI 同版；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；跨平台确定性仍按 ADR 0002 复核记录口径、不声称全平台达成；验证见 `tasks.md` 4.3 / 4.4 / 5.1。

#### Scenario: 缺表 / 未登记 code / 合成 fixture 回落 C26 链与 R1.4 不可移动性（R6 / R1.2.2 / R1.4 / R12.2）

- **WHEN** 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture 推进效果链，且含判据命中 / 未命中帧
- **THEN** 未命中 MUST 逐字节回落 **C26 链**；命中派生 MUST 按稳定 `EntityId` 序与既有 `EffectDef` 组合结算、不新增帧阶段 / 独立随机源；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（`R1.4` 特别校验，可移动性由定义层数据决定、MUST NOT 用名字 / 段位白名单，`R1.2.2`）；`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变；`ABILITY_BEHAVIOR_BITS` 稳定位序与 C10 六条精确规则优先 MUST 不变、无 `.or_else` 绕过；验证见 `tasks.md` 3.3 / 4.2 / 4.3。

#### Scenario: 已知限制收口与不新增 EffectKind 码 / proto 变体（R6 / R7.6 / §14 第 5 条）

- **WHEN** 收口 C24–C26「`getUnit` · `hostile` · `lv` 深层判据属已知限制」并登记本批承接后的口径
- **THEN** 系统 SHALL 如实登记本批为**已知限制收口、不是新增 code 承接**：C24 后 **213 真 code 全部有明确承接、剩 0 个固有盲区** 结论不变、`SPELLAPI_PRIMITIVE_RULES` 244 条 / 188 code 与 `SpellApiAction` 37 变体不变、**244 条 ≠ 213 code 不冒充逐项对齐**、不改 213 code 归属演进；`docs/porting/**` 按 `feedback_porting_docs_stay_current` 就地订正 C24–C26 正文与计数为「C27 已承接」、不追加订正段、不重编号，`00-索引.md` C26 历史同步段不追溯改写；知识库图形化表达 SHALL 按 `CODEBUDDY.md §9` mermaid 规则（图按符号名定位、`路径:行号` 只作复核锚、图围栏 ≤80 行、不贴上游代码片段）；MUST NOT 新增 `EffectKind` 码与 proto 变体（如需新增 `GameplayCommandKind` / proto tag MUST 显式登记并说明 ADR 0005 随动与 `PROTOCOL_VERSION` bump 口径、列入待确认项由人拍板）；实现状态仍按三态判定「部分落地」、不升级；不改 `R-x.y` 条文 / S1–S6 与 N1–N6 范围 / 参考项目数量；剩余已知限制（`api.rng()` / `tick(dt)` / `Math.hypot` / `emitEffect` / 编译期静态表不进 `compute_defs_hash`）MUST 如实登记、不冒充已消除；验证见 `tasks.md` 3.3 / 6.1 / 6.2。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-core/tests/ability_deep_predicate_helpers.rs`（≥8 项）逐项核判据规则组升序 / 唯一 / 白名单、稳定 id 查表与缺表显式失败、`hostile` 三段判据、KIND / ALLEGIANCE 分离、`lv` 1-based 越界钳制与等级门 clamp、槽位真值运行时注入不冻结、新权威字段进四处同步与三版本号 27→28、双实例逐帧哈希 / 快照一致、`first_difference()` 为 `None`、golden hash 两次实跑、`R1.4` 不可移动性不动，并按 VM 全量测试失败输出逐项适配既有回归（只改期望、保留元断言与稳定序语义）
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让表非稳定序 / 混入未登记 code / `hostile` 退化为无向 team 比较 / 新增 `EffectKind` 码 / 新权威字段漏进四处同步 / `lv` 0-based 或越界不钳制 / `f64` 混入 / 槽位真值冻结等缺陷态必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`「## 验证记录」）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，bump 后 28）一致、`first_difference()` 为 `None`；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.1 / 4.2 / 4.3 / 4.4 / 5.2。

#### Scenario: 中性夹具、已知限制与不冒充人工验收（§14 第 5 条 / ADR 0004）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对参考对照两层标记、不借鉴清单与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C26 链；如实登记 `api.rng()` 独立随机流 / `tick(dt)` 浮点秒制 / `Math.hypot` 几何 / `emitEffect` 表现层 / 编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；**参考缺口**（五项目无「编译期逐 code 规则组守内容身份 / canonical 线格式随动」同口径答案）MUST 按 `UPSTREAM.md:114` 回到人拍板、不臆造；`[待核]` 只留两类并写清「谁、用什么、怎么消」：① 数值 / 键位 / 倍率真值需本机合法导出表（`Units/AbilityData.slk` + `AbilityMetaData.slk` + `MiscGame`）或原版客户端核对（ADR 0001 / 0004）；② 真窗口人工验收 / CI 双平台归人工或 VM（`CODEBUDDY.md §9 / §10`，不代签）；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM（`ssh vm-debian13-xfce-01`，`/srv/rust_dazhang`，cargo 在 `/root/.cargo/bin/cargo`）；验证见 `tasks.md` 3.3 / 4.3 / 5.1 / 6.1 / 6.3。
