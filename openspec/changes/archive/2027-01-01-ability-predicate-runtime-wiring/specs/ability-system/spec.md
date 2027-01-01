# Spec Delta

## ADDED Requirements

### Requirement: 深层判据运行链接线（真实联盟矩阵 · 英雄等级门）

系统 SHALL 把 C27 `derive_deep_predicate()` 出口所依赖的中性夹具换成权威真值：注入区分「未写入 / 明确拒绝」的有向联盟矩阵、在结算 / 学习入口读取 `cast.hero_level` 并让等级门不通过时显式失败，保持固定帧阶段唯一执行器消费拓扑与四处同步；新增权威字段 MUST 进入状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（28→29）。业务规则 `WC3-MELEE-RULES.md` `R6` / `R7.6` / `R5.3` / `R1.2.2` / `R12.2` / `R12.4`，`R1.4` 特别校验；相关 ADR 0001 / 0002 / 0003 / 0004 / 0005；本批属已知限制收口、三态「部分落地」不升级。

#### Scenario: 真实联盟矩阵注入与有向裁决（R6 / R5.3 / R12.2 / ADR 0002 / ADR 0004）

- **WHEN** 在 `crates/w3-core/src/sim_match_combat.rs:1377` 把空 `AllianceMatrix::default()` 换成由权威状态 / 冻结定义运行时注入的有向矩阵，并沿 `openwar3/src/sim/alliances.ts:61-67,98-102,114-117,142-163` 与 `src/game/rts.ts:2288-2293,2303-2304` 实测形状区分「未写入」与「明确拒绝」
- **THEN** 系统 SHALL 令「未写入」回落到 team 比较（等价 `world.ts:15532-15533` 的 `playerPassive` 返回 null 才回落）、「明确拒绝」走 `AllianceMatrix` 有向裁决，MUST NOT 把二者混为一谈或静默吞掉矩阵结论；`hostile()` MUST 保持 `neutralPassive` 短路 → `AllianceMatrix` 有向裁决 → `TeamFallback` 三段顺序且不退化为无向 team 比较；`world.ts:1796-1803` `jassOwnerOf` / `world.ts:15540-15560` Neutral Hostile 普通玩家行 / `alliances.ts:98-102` 自身恒真仅作语义形状参照；MUST NOT 引入不可序列化闭包 / TS `Uint8Array` 回调注入（`world.ts:5091,5100,5104`、`rts.ts:1117,1121-1122` 只作分层对照），矩阵升为权威字段 MUST 是确定性数据并进四处同步（`vera20k/src/sim/world/world_hash.rs:531-537,687-689,1493-1503`、`src/sim/house_diplomacy.rs:85-96,145`、`src/sim/snapshot.rs:804-821`）；`WarsmashModEngine`（AGPLv3）`CBasePlayer.java:24,52-62,140-153` / `CSimulation.java:216-219` / `JassNative94_SetPlayerAlliance.java:273` / `CAbilityAttack.java:50-51` 仅作语义旁证、MUST NOT 复制代码；验证见 `tasks.md` 2.1 / 3.1 / 4.1。

#### Scenario: 英雄等级门在结算 / 学习入口显式失败（R6 / R7.6 / R12.2 / ADR 0004）

- **WHEN** 在施法结算 / 英雄技能学习入口读取 `cast.hero_level`（`sim_match_combat.rs:1390-1399` 已取权威英雄态）并消费 `required_hero_level()` / `learn_allowed()` / `downgrade_level()`
- **THEN** 系统 SHALL 令等级门不通过时**显式失败**（英文 `reason=`，`DeepPredicateError` 同族）、MUST NOT 静默降级或只由测试消费；对照 `openwar3/src/data/abilities.ts:1969-1972`（skip 取 `levelSkip` 或 `gameNum("HeroAbilityLevelSkip")` → `gameplayConstants.ts:628-630`）全仓真实消费点仅 `world.ts:21841` 学技能门 / `world.ts:22134` 降级钳制 / `src/render/mapViewer.ts:16968` HUD 三处，`hero.level` 为 `SimUnit.level`（`world.ts:2450`）；**纠正预设**：AI `src/ai/casting.ts:605-620` 不调用 `requiredHeroLevel`，只消费已学等级（`ab.level<1` / `castUseError` / `def.levelData`），MUST NOT 把 AI 侧写成等级门消费点；`WarsmashModEngine`（AGPLv3）`CAbilityHero.java:180-192,222-223` / `AbstractCAbility.java:100-111` 借「等级门在结算链内一步、失败 `missingHeroLevelRequirement(...)` 显式回报」、禁止复制代码；`HeroAbilityLevelSkip` / `reqLevel` / `levelSkip` 真值属 [待核]，由 `content-owner` + 人工用玩家本机合法 `AbilityData.slk` / `AbilityMetaData.slk` / `MiscGame.txt` 或原版客户端核对后运行时注入、MUST NOT 冻结进编译期常量或入库（ADR 0001 / 0004，不据 `openwar3` 自述冒充已验证事实）；验证见 `tasks.md` 2.2 / 3.1 / 4.2。

#### Scenario: 固定帧阶段唯一执行器与调用拓扑不变（R6 / R12.2 / R12.4 / ADR 0002）

- **WHEN** 以同源冻结定义与命令帧流推进含真实联盟矩阵、等级门与新权威字段的逐帧结算
- **THEN** 系统 SHALL 保持 `derive_deep_predicate()` 在固定帧阶段唯一执行器 `settle_deep_predicate()` 内被消费（`crates/w3-core/src/sim_match_combat.rs:1331` 调用 → `:1346` 定义 → `:1420-1421` 消费 → `:1425-1427` record 挂 `DeepPredicateRuntimeState.records`，现状 [已核]），**只换注入数据、不新建派生出口调用、不改调用拓扑**；执行器 MUST NOT 持有第二套持久态；`rts_kernel_cs`（MIT）`src/Rts.Kernel/MatchCommandExecutor.cs:5-8,28-45` / `docs/FRAMEWORK.md:64,113` / `MatchSnapshot.cs:18-32,36-43` 只作帧阶段边界对照锚，其 `double` 路线与「不承诺跨平台确定性」MUST NOT 采用（ADR 0002）；`openwar3/src/sim/world.ts:20801-20840` `applySpellEffect` 唯一取 handler 并执行的入口、`src/sim/spells.ts:721-736` `CastContext` 只带瞄准信息而 rank / caster 为独立参数、`:1696` 分派边界只借分层形状，MUST NOT 引 `this.casting` 全局可变态 / `ctx.wave` 对象重入预算 / TS `Map`；验证见 `tasks.md` 3.2 / 4.3。
#### Scenario: KIND / ALLEGIANCE 分层链形状与显式失败（R6 / R7.6 / R12.2 / ADR 0002）

- **WHEN** 判据按上游实测分层链消费目标允许结果（`openwar3/src/sim/targeting.ts:45-47`、`world.ts:18784-18787`、`:18808-18831`、`:18848-18852`、`:24548,24551-24552`）
- **THEN** 系统 SHALL 保持 `targs_admit()`（只问 KIND）与 `allegiance_admits()`（ALLEGIANCE 半）分离、MUST NOT 混用或把 `d()` 槽位错配；逐锚如实登记订正后的链顺序：`targetError` 早段「存活 / 隐藏 / 离场（`world.ts:18622-18629`）→ `hostile` 用于 invulnerable / magicImmune 门（`:18630`,`:18636-18637`）→ `targetAllowed`（`:18638`）→ ward（`:18648`）」、`targetAllowedAfterKind`（`:18808`）**KIND 先于 ALLEGIANCE**（`:18810` 先返回 `kindError`、`:18818-18821` 有「无 allegiance 限制 / self / notself」短路、`:18822` 才 `if (this.hostile(caster,target))`）、`:18805-18807` 注释 `kindError` 只读 target 与 row 可在一轮 `applyAuras` 每目标缓存一次；MUST NOT 写成「敌我 → KIND → ALLEGIANCE」四类单向串行判据；`alliances.ts:98-102` / `world.ts:1796-1803,15540-15560` 佐证 Neutral Hostile 作为矩阵普通行走 `coAllied`、creep 对 12/12 由自身恒真保住「creeps 不互殴」；验证见 `tasks.md` 2.1 / 3.2 / 4.2。

#### Scenario: 新权威字段进四处同步与三版本号 28→29（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 因真实联盟矩阵 / 等级门引入或修改权威字段而同步确定性契约（ADR 0002 `docs/decisions/0002-determinism.md:194` 四处同步口径、`docs/decisions/0005-protobuf-payload.md:34-44` canonical / `PROTOCOL_VERSION` 口径）
- **THEN** 新增权威状态字段 MUST **同时**进入 `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照（帧提交后的完整状态、头部含 `defs_hash` / `content_hash`） / `restore_snapshot` / `first_difference()` 四处同步；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION`（`crates/w3-core/src/snapshot.rs:269-270`）/ `PROTOCOL_VERSION`（`crates/w3-net/src/packet.rs:133`）MUST 由 28 bump 到 **29**，旧 v28 及更早快照 / 回放 / 网络包按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移；ADR 0005 canonical 线格式（proto）随动 MUST 显式登记（字段编号只追加 / 不复用 / 不改名、`repeated` + 显式顺序、禁止 unknown fields 透传、禁止非规范 varint），`vera20k/services/relay-protocol/src/envelope.rs:38-40,109,131,162-166` / `varint.rs:2,46` 借「版本拒绝先于 payload 解码、显式失败不静默降级」、线格式仍以 W3N1 25B 头 + protobuf 为准；如需新增 proto tag / `GameplayCommandKind` MUST 显式登记并说明随动口径、回到人拍板、不臆造、列入待确认项；`compute_defs_hash` 布局与内容身份 MUST 不变、编译期静态表按 C9 先例不进 `compute_defs_hash`（已知限制）；`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（码 0–20）、`SPELLAPI_PRIMITIVE_RULES` 244 条 / 188 code、`SpellApiAction` 37 变体、三函数体与签名、稳定 `EntityId` 序与 FNV-1a 显式字节编码逐字节不动；`HEADER_LEN == 25`（W3N1 25 字节固定帧头）与数值真值 25 不动；验证见 `tasks.md` 3.2 / 4.3 / 4.4 / 5.1。

#### Scenario: 双实例逐帧哈希 / 快照一致与 first_difference()（R12.2 / R12.4 / ADR 0002）

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进含真实联盟矩阵、等级门与 28→29 版本守卫的逐帧结算
- **THEN** 双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，bump 后 29）MUST 一致、`first_difference()` MUST 为 `None`、恢复一致；golden hash SHALL 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C27「按新实现两次实跑复核同值」口径，因新增权威字段与结算取值可能变），MUST NOT 沿用旧值或冒充逐字节不变 / 已换值；`rust-toolchain.toml` 固定 1.101.0 / rustfmt，本批 Unix VM 验收与 CI 同版；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；跨平台确定性仍按 ADR 0002 复核记录口径、不声称全平台达成；验证见 `tasks.md` 4.3 / 4.4 / 5.1。

#### Scenario: 缺表 / 未登记 code / 中性夹具回落 C27 链与 R1.4 不可移动性（R6 / R1.2.2 / R1.4 / R12.2）

- **WHEN** 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture 推进效果链，且含判据命中 / 未命中帧
- **THEN** 未命中 MUST 逐字节回落 **C27 链**；命中派生 MUST 按稳定 `EntityId` 序与既有 `EffectDef` 组合结算、不新增帧阶段 / 独立随机源 / 第二执行器；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（`R1.4` 特别校验，可移动性由定义层数据决定、MUST NOT 用名字 / 段位白名单，`R1.2.2`）；`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变；`ABILITY_BEHAVIOR_BITS` 稳定位序与 C10 六条精确规则优先 MUST 不变、无 `.or_else` 绕过；验证见 `tasks.md` 3.3 / 4.2 / 4.3。
#### Scenario: 已知限制收口与不新增 EffectKind 码 / proto 变体（R6 / R7.6 / §14 第 5 条）

- **WHEN** 收口 C27「运行链是中性夹具」并登记本批接线后的口径
- **THEN** 系统 SHALL 如实登记本批为**已知限制收口、不是新增 code 承接**：C24 后 **213 真 code 全部有明确承接、剩 0 个固有盲区** 结论不变、`SPELLAPI_PRIMITIVE_RULES` 244 条 / 188 code 与 `SpellApiAction` 37 变体、`DEEP_PREDICATE_RULES` 6 条不变、**244 条 ≠ 213 code 不冒充逐项对齐**、不改 213 code 归属演进；`docs/porting/**` 按 `feedback_porting_docs_stay_current` 就地订正 C27 正文与计数为「C28 已接入」、不追加订正段、不重编号，`00-索引.md` C27 历史同步段不追溯改写；知识库图形化表达 SHALL 按 `CODEBUDDY.md §9` mermaid 规则（图按符号名定位、`路径:行号` 只作复核锚、图围栏 ≤80 行、不贴上游代码片段）；MUST NOT 新增 `EffectKind` 码与 proto 变体（如需新增 `GameplayCommandKind` / proto tag MUST 显式登记并说明 ADR 0005 随动与 `PROTOCOL_VERSION` bump 口径、列入待确认项由人拍板）；实现状态仍按三态判定「部分落地」、不升级；不改 `R-x.y` 条文 / S1–S6 与 N1–N6 范围 / 参考项目数量；剩余已知限制（`api.rng()` / `tick(dt)` / `Math.hypot` / `emitEffect` / 编译期静态表不进 `compute_defs_hash`）MUST 如实登记、不冒充已消除；验证见 `tasks.md` 3.3 / 6.1 / 6.2。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-core/tests/ability_predicate_runtime_wiring.rs`（或扩展既有专项）逐项核真实矩阵「未写入 / 明确拒绝」二分、`hostile` 三段命中段、等级门在结算 / 学习入口被读与显式失败、唯一执行器消费拓扑、新权威字段进四处同步与三版本号 29、双实例逐帧哈希 / 快照一致、`first_difference()` 为 `None`、golden hash 两次实跑、`R1.4` 不可移动性不动，并按 VM 全量测试失败输出逐项适配既有回归（只改期望、保留元断言与稳定序语义）
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让矩阵把「未写入」当「明确拒绝」 / `hostile` 退化为无向 team 比较 / 等级门被静默降级 / 不可序列化闭包混入 / 新权威字段漏进四处同步 / 三版本号只 bump 部分 / 出现第二执行器 / 槽位真值冻结 / `f64` 混入等缺陷态必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`「## 验证记录」）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，bump 后 29）一致、`first_difference()` 为 `None`；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.1 / 4.2 / 4.3 / 4.4 / 5.2。

#### Scenario: 中性夹具、已知限制与不冒充人工验收（§14 第 5 条 / ADR 0004）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对参考对照状态标记、不借鉴清单与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C27 链；如实登记 `api.rng()` 独立随机流 / `tick(dt)` 浮点秒制 / `Math.hypot` 几何 / `emitEffect` 表现层 / 编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；**参考缺口**（五项目无「新权威字段四处同步 + 三版本号 bump + 静态表不进 `compute_defs_hash`」完全同口径答案）MUST 按 `UPSTREAM.md:114` 回到人拍板、不臆造，落点以 ADR 0002 / ADR 0005 §3 / C27 `design.md` D3 为准；`[待核]` 只留两类并写清「谁、用什么、怎么消」：① 数值 / 键位 / 倍率真值（`HeroAbilityLevelSkip` / `reqLevel` / `levelSkip`）需本机合法导出表（`Units/AbilityData.slk` + `AbilityMetaData.slk` + `MiscGame.txt`）或原版客户端核对（ADR 0001 / 0004），由 `content-owner` + 人工核对后运行时注入、不冻结；② 真窗口人工验收 / CI 双平台归人工或 VM（`CODEBUDDY.md §9 / §10`，不代签）；固定提交 / 本地 HEAD 口径差按 `UPSTREAM.md:38` 登记、归 `docs-owner` 核定，不把 `git show` 实测源码锚降级为 [待核]；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM（`ssh vm-debian13-xfce-01`，`/srv/rust_dazhang`，cargo 在 `/root/.cargo/bin/cargo`）；验证见 `tasks.md` 3.3 / 4.3 / 5.1 / 6.3。
