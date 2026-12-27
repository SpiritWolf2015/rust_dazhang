# Spec Delta

## ADDED Requirements

### Requirement: 14 个 `AURA_BUFFS` 光环每帧广播承接与剩余 25 code 运行时机制收口

系统 SHALL 以 14 条编译期静态语义承接 14 个 `AURA_BUFFS` code 并统一映射既有 `EffectKind::BuffStat`(2)；在既有 `auras` 每帧消费点 MUST 按「每帧重算、不叠加」广播、按稳定 `EntityId` 序结算并对称回退；25 → 11 口径演进与 213 code 全部有明确归属 MUST 如实登记，MUST NOT 把 244 条冒充 213 code 逐项对齐或把 14 类光环冒充 `R-x.y` 已实现。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则 `WC3-MELEE-RULES.md` `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`（`R1.4` 特别校验）。零新增权威运行态字段 → 既有 `auras` 已进状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 24）四处同步、无需新增字段，三版本号仍 24。

#### Scenario: 14 条静态语义表与既有码表映射（R6 / R7.6 / R5.3 / ADR 0001 / ADR 0004）

- **WHEN** 从 C22 后剩余 25 code 中取 14 个对象外 `AURA_BUFFS` code（`openwar3/src/sim/spells.ts:5288` 起、条目 `:5289–5348`，无 handler、每帧 `applyAuras`（`openwar3/src/sim/world.ts:18081` / `:26139`）驱动）落编译期静态表 `AURA_BUFF_SEMANTICS`
- **THEN** 系统 SHALL 登记 **14 条 / 14 code**（按 code 字面量升序、逐条唯一、全在 213 真 code 白名单内：`Aabr AHab AHad AOac AOae AUau AEar AEah Aapl Aakb Aoar Aarm Aasl AUav`），字段至少含 `code: DefId` / `EffectKind` / 主槽 `u8` / 双列次槽 `u8` / 光环种类枚举或 `[取舍]` 中文注释；14 条 MUST 只映射**既有** `EffectKind::BuffStat`(2)（沿用 C19 `applyBuff`→BuffStat 的 `[取舍]` 先例），逐条中文注释登记上游光环 kind / 主槽 / 默认值 / 特殊标记的依据（`AuraEffect` 槽位契约 `spells.ts:5261-5283`、`d(lvl,i,def=0)` `:870-873`）；`SPELLAPI_PRIMITIVE_RULES` **244 条 / 188 unique code**、`SpellApiAction` 37 变体、`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）MUST 逐字节不动、不新增 `EffectKind` / proto 变体、不硬塞规则组（C22 被否方向不翻案）；纯函数查表出口 `aura_buff_semantic()` MUST 零 IO / 零 `f64` / 零 `HashMap` / 零墙钟 / 零独立随机源；静态表按 C9 先例不进 `compute_defs_hash` 并登记已知限制；`d()` 默认值等数值真值 MUST NOT 冻结进编译期默认常量（ADR 0004）；14 类光环只承接静态形状，`stat_mod` 深层 armor / regen / haste / pctOfMax 需新 stat 种类属已知限制、MUST NOT 冒充 `R-x.y` 已实现；规则组 / 新模块 SHALL 守 `check_code_budget.py` 单文件 2000 行 / 单函数 200 行；MUST NOT 复制 TS 源文件 / 引明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / 依赖或子模块；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: 既有 `auras` 每帧消费点广播与「每帧重算、不叠加」（R6 / R12.2 / ADR 0002）

- **WHEN** 在 `crates/w3-core/src/sim_match_world.rs:1218` `advance_gameplay_timers` → `:1336` `retain`（由 `sim_match_frame.rs:418` 在 `step()` 调用）的既有 `auras` 每帧消费点按 `AuraState.ability` 的 `AbilityDef.semantic_code` 查表并广播
- **THEN** 系统 SHALL 派生 `EffectDef { kind: BuffStat, amount: level.data[slot], duration_frames: level.duration_frames }`，受益单位 MUST 按稳定 `EntityId` 序结算；上游 `applyAuras` 每帧清 `auraKinds` / `auraPassHeld` 后重算、同 pass 不叠加（`world.ts:18083-18084,18302,18214,18450-18451,18188`，`AURA_TICK=2` `:3911` / `AURA_REFRESH` `:3916`），故系统 MUST 用既有 `Settlement::stat_mod`（`gameplay.rs:1329`）/ `apply_stat_mod`（`:1343`）/ `revert_stat_mod`（`:1360`）对称结算或 `duration_frames` 短期 buff 时效实现**每帧重算、不叠加**，MUST NOT 每帧 `saturating_add` 到 `stat_mods` 永久账本、MUST NOT 让重复帧累积 `stat_mods`；不改 `step()` 既有阶段顺序、不改 `auras` 写入点（`sim_match_combat.rs:1517`）语义、不改 `spellapi_effects()` / `spellapi_rules_by_code()` / `conditional_effects()` 三函数体与签名、不改 `compute_state_hash` / 快照 / `first_difference()` / 恢复四处同步、不新增权威运行态字段 / 帧阶段 / 独立随机源；`buff_categories` 登记（`sim_match_combat.rs:781-793`）不变；验证见 `tasks.md` 3.1 / 3.2 / 4.2。

#### Scenario: 25 → 11 口径演进与 213 code 全部有明确归属（R6 / R7.6 / §14 第 5 条）

- **WHEN** 收口 C22「25 code 固有盲区」口径并登记本批承接后的归属
- **THEN** 系统 SHALL 如实登记 **25 = 14 个 `AURA_BUFFS` + 11 个固有盲区**（其中 15 个有 `CODE_ACTION_SLOTS` 真值、kind 全 `BuffStat` = 14 光环 + `Auns`，10 个无槽位真值）、**C23 后剩 11 code**（`ACdv Adev AIdm ANsl Agra Ambt Amed Asac Atdp Atlp Auns`）未承接；**244 条 ≠ 213 code 不冒充逐项对齐**，但 213 code MUST 全部有明确归属（188 进规则组 / 14 由本批光环广播承接 / 11 固有盲区）；`Auns` 有 `BuffStat` 槽位真值但属 `unsummonBuilding` 运行时动作、10 个无槽位真值，逐类如实登记为 `emitEffect` 表现层 / 已承接 targeting helper `getUnit` / 需 `ctx` / 对象展开 / 新权威字段的运行时动作；C22 `design.md:36` / 01 篇 / 06 篇的「25 code 固有盲区」措辞 SHALL 就地订正为「C23 承接 14 个 `AURA_BUFFS` 后的 11 个」（口径推进、非翻案）；11 code MUST NOT 冒充已覆盖；实现状态仍按三态判定「部分落地」、不升级；验证见 `tasks.md` 3.2 / 6.1 / 6.2。

#### Scenario: 命中 / 未命中回落 C22 链与 R1.4 不可移动性（R6 / R1.2 / R1.4 / R12.2）

- **WHEN** 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture 推进效果链，且含光环广播命中 / 未命中帧
- **THEN** 未命中 MUST 逐字节回落 C22 链；命中派生 `EffectDef` MUST 按稳定 `EntityId` 序与既有 `EffectDef` 组合结算、不新增帧阶段 / 权威字段 / 独立随机源；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4 特别校验）；`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变；`ABILITY_BEHAVIOR_BITS` 稳定位序与 C10 六条精确规则优先 MUST 不变、无 `.or_else` 绕过；验证见 `tasks.md` 3.2 / 4.3。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-core/tests/ability_aura_broadcast.rs`（≥8 项）逐项核静态表 14 条 code 升序 / 唯一 / 白名单 / 只映射既有 `BuffStat`、查表出口纯函数、每帧广播金额取 `level.data[slot]` 且 `duration_frames` 取等级持续、稳定 `EntityId` 序、不叠加、双实例逐帧哈希 / 快照一致、三版本号仍 24 与 golden hash 两次实跑、R1.4 不可移动性不动，并按 VM 全量测试失败输出逐项适配既有回归（只改期望、保留元断言与稳定序语义）
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让表非稳定序 / 混入未登记 code / 每帧叠加 / 受益集不稳定 / 新增 `EffectKind` 码等缺陷态必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`「## 验证记录」）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`first_difference()` 为 `None`；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.1 / 4.2 / 4.3 / 4.4 / 5.2。

#### Scenario: 确定性契约与内容身份（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进含光环广播的逐帧结算
- **THEN** 零新增权威运行态字段 → `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()` / 恢复四处同步 MUST 不变，三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24、不 bump（拍板选项「24→25」属自查前预估、按自查收敛为口径推进、非翻案）；`compute_defs_hash` 布局与内容身份 MUST 不变，`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动、ADR 0005 canonical 线格式与快照形状不变；golden hash SHALL 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C22「按新实现两次实跑复核同值」口径），MUST NOT 沿用旧值或冒充逐字节不变 / 已换值；`rust-toolchain.toml` 固定 1.101.0 / rustfmt 1.12.0，本批 Unix VM 验收与 CI 同版；验证见 `tasks.md` 4.3 / 5.1。

#### Scenario: 中性夹具、固有盲区与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对 11 个未承接 code 的逐类登记与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C22 链；如实登记 14 个 `AURA_BUFFS` 只承接静态形状（armor / manaRegen / haste / hpRegen / damagePct / lifesteal / thorns / dot 的深层 `stat_mod` 种类需新 stat 种类）与 11 个固有盲区 / 表现层 / 已承接 targeting helper，以及 `SpellApi` 运行时 `ctx` / `CastContext.wave` 预算重入 / `WaveImpact` 对象展开 / art / `dot` / `stun` / `spellTypeMult` / `api.rng()` 独立随机流 / `tick(dt)` 浮点秒制（`auraClock -= dt`）/ `Math.hypot` 几何 / `this.corpses` / 编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 3.2 / 4.3 / 5.1 / 6.1 / 6.3。
