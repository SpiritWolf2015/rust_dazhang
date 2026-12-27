# Spec Delta

## ADDED Requirements

### Requirement: 剩余单处运行时动作逐 code 形状规则组与剩余 48 code 三类归属

系统 SHALL 按 code 字面量稳定序维护 244 条规则组（221+23、165+23=188 code、剩 25），`SpellApiAction` 追加 19 变体（18→37）；23 条 SHALL 只映射既有 4 种 `EffectKind`；48 code 三类归属（23 承接 / 14 `AURA_BUFFS` / 11 固有盲区）与 89→48→25 口径演进 MUST 如实登记，MUST NOT 把 244 条冒充 213 code 逐项对齐；既有追加点查表与 `EffectDef` 派生链 MUST 不变。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则 `WC3-MELEE-RULES.md` `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`（`R1.4` 特别校验）。零新增权威运行态字段 → 三版本号 24 与由 `SNAPSHOT_VERSION` 定义的快照不变。

#### Scenario: 规则组稳定序、19 变体与既有码表映射（R6 / R7.6 / R5.3 / ADR 0001 / ADR 0004）

- **WHEN** 从剩余 48 code 取 19 类单处运行时动作 / 23 条 (code, action) 规则 / 23 个 unique code（每 code 1 条），把 23 条新规则按 code 字面量升序插入既有 221 条正确位置、全表重排为 244 条 / 188 个 unique code
- **THEN** 规则组 SHALL 按 code 字面量稳定序登记、同 code 相邻成连续段（同 code 内按 `effect_kind_code` 升序再 action 名稳定序，`spellapi_rules_by_code()` 一次给出）；`SpellApiAction` SHALL 追加 **19 变体**（18 → 37，各带中文 `///` 注释登记上游 code 数 / 语义形状）、`SpellApiPrimitiveRule` 注释「18 类」→「37 类」；动作分布 MUST 为 `Transform`(8) 16 / `Summon`(5) 4 / `Damage`(0) 2 / `Reveal`(16) 1 = 23，全部为既有 `EffectKind`（`crates/w3-core/src/effect_kind.rs:52,57,60,68` 即 0/5/8/16 [已核]）；19 类 → 4 种映射属 [取舍]（`Transform`(8)：`teleport` / `massTeleport` / `transmute` / `mirrorImage` / `createIllusion` / `toggleImmolation` / `toggleRoot` / `toggleSpiritForm` / `couple` / `decouple` / `callToArms` / `taunt` / `voodoo` 13 类 16 code；`Summon`(5)：`inferno` 2 / `startFactory` / `entangleMine`；`Damage`(0)：`chargePlayer` / `manaFlare`；`Reveal`(16)：`revealEnemyStructures`），沿用 C18 `burnMana`→Damage / C19 `requestSummon`→Summon / C20 `changeOwner`→Transform 与 `revealArea`→Reveal 先例，4 个 Summon code 均无 `SummonUnit`(17) 槽位真值一律取 `Summon`(5)；`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）MUST 逐字节不动、不新增 `EffectKind` / proto 变体、无新增 (code, primitive) 重复（C20 的 4 处 `AEmb`/`Adtn`/`Asds`/`Auco` 不变）、23 新 code 与既有 165 code 不相交且全部在 213 白名单内；23 新 code 中 5 个（`AAns` / `AEbl` / `AIil` / `ANtm` / `Ansp`）有 `CODE_ACTION_SLOTS` 槽位真值、其余 18 个回落 `AbilitySemantic.value_slot`；`WAVE_FIELDS` / `AREA_WAVE_RULES` / `SHARED_HANDLER_SHAPES` / `CONDITIONAL_RULES` MUST NOT 被这 23 code 命中；逐条中文 `// [取舍]` 注释登记映射依据与「不新增 `EffectKind` 码」；MUST NOT 复制 TS 源文件 / 引入明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / 依赖或子模块；静态表按 C9 先例不进 `compute_defs_hash` 并登记已知限制；规则组文件 SHALL 保持 ≤2000 行以守 `check_code_budget.py`；数值真值 MUST NOT 冻结进编译期默认常量（ADR 0004）；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: 剩余 48 code 三类归属与 89 → 48 → 25 口径演进（R6 / R7.6 / §14 第 5 条）

- **WHEN** 收口用户「剩余 89 code」方向并登记 25 个未进规则组 code 的逐类归属
- **THEN** 系统 SHALL 如实登记口径演进 **89 → 48 → 25**（C20 后剩 89、C21 承接 41 后剩 48、C22 承接 23 后剩 25）、**244 条 ≠ 213 code 不冒充逐项对齐**；48 code 三类归属 MUST 互斥计数为 **23 由 C22 规则组承接** + **14 个对象外 `AURA_BUFFS` 条目**（`AEah AEar AHab AHad AOac AOae AUau AUav Aabr Aakb Aapl Aarm Aasl Aoar`，`openwar3/src/sim/spells.ts:5288` 起、条目 `:5289–5348`、无 handler、每帧 `applyAuras`（`openwar3/src/sim/world.ts:18081` / `:26139`）驱动，已由既有 `ABILITY_SEMANTICS` / `CODE_ACTION_SLOTS` 定义层机制承接；14 code 在两表**均各有条目** [已核]，光环每帧驱动需新权威运行态字段属固有盲区、不承接）+ **11 个固有盲区 / 表现层 / 已承接 targeting helper**（`ACdv Adev` 为 `devourSpell` 别名键、`AIdm` `fellTrees`、`ANsl` `removeFromGame`、`Agra` `grabTree`、`Ambt` `setReplenishTarget`、`Amed` `dropHeldCorpses`、`Asac` `sacrificeInto`、`Atdp` `dropPilots`、`Atlp` `boardPilot`、`Auns` `unsummonBuilding`）；14 光环 code 的 `CODE_ACTION_SLOTS` 槽位真值「部分有」措辞 SHALL 就地订正为「全部有」（口径推进、非翻案），C21「34 个固有盲区」就地订正为「C22 承接 19 类动作后的 11 个固有盲区」；25 code MUST NOT 冒充已覆盖；实现状态仍按三态判定「部分落地」、不升级；验证见 `tasks.md` 3.2 / 6.1 / 6.2。

#### Scenario: 既有追加点消费与双门控槽位配对（R6 / R7.6 / R5.3 / ADR 0002 / ADR 0004）

- **WHEN** 由 `spellapi_effects()` 的既有追加点对命中规则派生 `EffectDef` 追加段
- **THEN** 查表与派生链 SHALL 语义不变（`semantics_by_code()` 白名单 + `wave_chain_field()` declared 门控双条件才激活、`amount` 由 `level.data[slot]` 与 `CODE_ACTION_SLOTS` 真值可表达部分派生、槽位优先同 `kind` 的 `ActionSlot.slot`、无配对回落 `AbilitySemantic.value_slot`、`duration_frames` 由 `level.duration_frames`），只因规则组扩充使 23 个新 code 在注入真值后产出对应原语效果（`AAns`=5 / `Ansp`=2 非 0 的槽位真值可表达部分派生）；`spellapi_effects()` / `spellapi_rules_by_code()` / `spellapi_rule()` / `conditional_effects()` 签名与函数体、双门控 + 槽位配对语义 MUST 不变、单一查表出口与单一追加点不变、`ABILITY_BEHAVIOR_BITS` 稳定位序与 C10 六条精确规则优先 MUST 不变、无 `.or_else` 绕过、稳定 `EntityId` 序不变、零新增权威运行态字段；`voodoo` / `manaFlare` / `chargePlayer` 运行时深层需新权威字段，只承接形状、MUST NOT 冒充 `R-x.y` 已实现；验证见 `tasks.md` 3.1 / 4.2。

#### Scenario: 命中 / 未命中回落 C21 链与 R1.4 不可移动性（R6 / R1.2 / R1.4 / R12.2）

- **WHEN** 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture 推进效果链，且含新规则命中的施法帧
- **THEN** 未命中 MUST 逐字节回落 C21 链，命中的附加 `EffectDef` MUST 按稳定 `EntityId` 序与既有 `EffectDef` 组合结算、不新增帧阶段 / 权威字段 / 独立随机源；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4 特别校验）；`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变；验证见 `tasks.md` 3.2 / 4.3。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-core/tests/ability_residual_action_shapes.rs`（≥8 项）逐项核规则组 244 条 / 188 code 稳定 code 字面量序与同 code 连续段（含 `LITERALS` 期望表）、23 条新规则只映射既有 4 种 `EffectKind`、`SpellApiAction` 37 变体、`spellapi_effects()` 双门控与槽位配对、命中 / 未命中回落 C21 链、`compute_defs_hash` 内容身份、双实例逐帧哈希 / 快照一致、R1.4 不可移动性不动，并适配 4 个既有专项与 `crates/w3-app/tests/` 效果链长度断言（只改期望、逐下标断言新增段、保留全部元断言与稳定序语义）
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让规则组非稳定序 / 同 code 不连续 / 混入未登记 code / 双门控失效 / 槽位错配 / 新增 `EffectKind` 码等缺陷态必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`「## 验证记录」）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`first_difference()` 为 `None`；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.1 / 4.2 / 4.3 / 4.4 / 5.2。

#### Scenario: 确定性契约与内容身份（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进含新规则命中的施法与逐帧结算
- **THEN** `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()` / 恢复四处同步 MUST 不变，三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24、不 bump；`compute_defs_hash` 布局 MUST 不变、内容身份（注入态）MUST 不变，`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动、ADR 0005 canonical 线格式与快照形状不变；golden hash SHALL 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C21「按新实现两次实跑复核同值」口径），MUST NOT 沿用旧值或冒充逐字节不变 / 已换值；`rust-toolchain.toml` 固定 1.101.0 / rustfmt 1.12.0，本批 Unix VM 验收与 CI 同版；验证见 `tasks.md` 4.3 / 5.1。

#### Scenario: 中性夹具、固有盲区与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对 25 个未进规则组 code 的逐类登记与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C21 链；如实登记 14 个对象外 `AURA_BUFFS`（passive auras、每帧 `applyAuras` 驱动、无 handler）与 11 个固有盲区 / 表现层 / 已承接 targeting helper（`emitEffect` 表现层 / `getUnit` 已承接 targeting helper / `hostile`·`abilityOf`·`unitsInArea` 等判据 helper 不承接），以及 `SpellApi` 运行时 `ctx` / `CastContext.wave` 预算重入 / `WaveImpact` 对象展开 / art / `dot` / `stun` / `spellTypeMult` / `api.rng()` 独立随机流 / `tick(dt)` 浮点秒制（`auraClock -= dt`）/ `Math.*` 几何 / 编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 3.2 / 4.3 / 5.1 / 6.1 / 6.3。
