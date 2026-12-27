# Spec Delta

## ADDED Requirements

### Requirement: 共享 handler 展开后的逐 code 形状规则组与剩余 89 code 映射梳理

系统 SHALL 按 code 字面量稳定序维护 221 条规则组（169+52、124+41=165 code、剩 48），52 条 SHALL 只映射既有 7 种 `EffectKind`、不新增 `SpellApiAction` 变体；系统 SHALL 把剩余 89 code 登记为「41 承接 / 14 `AURA_BUFFS` / 34 固有盲区」，MUST NOT 把 221 条冒充 213 code 逐项对齐；既有追加点查表与 `EffectDef` 派生链 MUST 不变，缺表 / 未登记 code / 合成 fixture MUST 逐字节回落 C20 链。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则 `WC3-MELEE-RULES.md` `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`（`R1.4` 特别校验）。零新增权威运行态字段 → 三版本号 24 与由 `SNAPSHOT_VERSION` 定义的快照不变。

#### Scenario: 规则组稳定序、既有码表映射与 89 code 三类归属（R6 / R7.6 / R5.3 / ADR 0001 / ADR 0004）

- **WHEN** 展开 9 个共享 helper 定义体（一层 + `summonSpell`→`summonMany` 二层，33 code）与对象内 10 个 `XXXX: <Handler>,` 别名引用键（8 个产生规则），把 52 条新规则按 code 字面量升序插入既有 169 条正确位置、全表重排为 221 条 / 165 个 unique code
- **THEN** 规则组 SHALL 按 code 字面量稳定序登记、同 code 多动作 MUST 多条且相邻成连续段（同 code 内按 `effect_kind_code` 升序再 action 名稳定序，`spellapi_rules_by_code()` 一次给出）；动作分布 MUST 为 `requestSummon` 20 / `applyBuff` 10 / `spellDamage` 6 / `claimCorpses` 5 / `revealArea` 5 / `addSpellField` 2 / `launchWave` 2 / `spellHeal` 2 = 52；52 条 SHALL 只映射到既有 `EffectKind`；`Zone`(4) 为 `addSpellField` 的未落地默认分支，本批 2 条均命中 `WAVE_FIELDS` 取 `Wave`(15)（`applyBuff`→`BuffStat`(2) / `spellHeal`→`Heal`(1) / `addSpellField`→`Zone`(4)，`WAVE_FIELDS={AHbz,ANrf}` 命中时取 `Wave`(15) / `launchWave`→`Wave`(15) / `requestSummon`→`Summon`(5)（20 个新 code 均无 `SummonUnit` 槽位真值）/ `spellDamage`→`Damage`(0) / `revealArea`→`Reveal`(16) / `claimCorpses`→`Resurrect`(18)），`Arpl` / `Arpm` 的 `replenishPulse` MUST 只取 `Heal`(1)、不混入 `applyBuff` / `spellDamage`；`SpellApiAction` MUST NOT 新增变体、`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）MUST 逐字节不动、无新增 (code, primitive) 重复（C20 的 4 处重复不变）；系统 SHALL 把剩余 89 code 登记为 41 承接 + 14 `AURA_BUFFS`（`AEah AEar AHab AHad AOac AOae AUau AUav Aabr Aakb Aapl Aarm Aasl Aoar`，已由既有定义层机制承接、光环每帧驱动属固有盲区）+ 34 固有盲区 / 表现层 / 已承接 targeting helper，剩余 48 code MUST NOT 冒充已覆盖；逐条中文注释登记 [取舍] 依据与「不新增 `EffectKind` 码」；MUST NOT 复制 TS 源文件 / 引入明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / 新 `EffectKind` 或 proto 变体 / 依赖或子模块；静态表按 C9 先例不进 `compute_defs_hash` 并登记已知限制；规则组文件 SHALL 保持 ≤2000 行以守 `check_code_budget.py`；数值真值 MUST NOT 冻结进编译期默认常量（ADR 0004）；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: 既有追加点消费与双门控槽位配对（R6 / R7.6 / R5.3 / ADR 0002 / ADR 0004）

- **WHEN** 由 `spellapi_effects()` 的既有追加点对命中规则派生 `EffectDef` 追加段
- **THEN** 查表与派生链 SHALL 语义不变（`semantics_by_code()` 白名单 + `wave_chain_field()` declared 门控双条件才激活、`amount` 由 `level.data[slot]` 与 `CODE_ACTION_SLOTS` 真值可表达部分派生、槽位优先同 `kind` 的 `ActionSlot.slot`、无配对回落 `AbilitySemantic.value_slot`、`duration_frames` 由 `level.duration_frames`），只因规则组扩充使 41 个新 code（89 中 32 个有槽位真值、其中 12 个属 41 承接 code；9 个命中 `AREA_WAVE_RULES` / `SHARED_HANDLER_SHAPES`、2 个命中 `CONDITIONAL_RULES`、2 个命中 `WAVE_FIELDS`）在注入真值后产出对应原语效果；`spellapi_effects()` / `spellapi_rules_by_code()` / `spellapi_rule()` / `conditional_effects()` 签名与函数体、双门控 + 槽位配对语义 MUST 不变、单一查表出口与单一追加点不变、`ABILITY_BEHAVIOR_BITS` 稳定位序与 C10 六条精确规则优先 MUST 不变、无 `.or_else` 绕过、稳定 `EntityId` 序不变、零新增权威运行态字段；验证见 `tasks.md` 3.1 / 4.2。

#### Scenario: 命中 / 未命中回落 C20 链与 R1.4 不可移动性（R6 / R1.2 / R1.4 / R12.2）

- **WHEN** 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture 推进效果链，且含新规则命中的施法帧
- **THEN** 未命中 MUST 逐字节回落 C20 链，命中的附加 `EffectDef` MUST 按稳定 `EntityId` 序与既有 `EffectDef` 组合结算、不新增帧阶段 / 权威字段 / 独立随机源；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4 特别校验）；`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变；验证见 `tasks.md` 3.2 / 4.3。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-core/tests/ability_shared_handler_expansion.rs`（≥8 项）逐项核规则组 221 条 / 165 code 稳定 code 字面量序与同 code 连续段（含 `LITERALS` 期望表）、52 条新规则只映射既有 7 种 `EffectKind`、`spellapi_effects()` 双门控与槽位配对、命中 / 未命中回落 C20 链、`compute_defs_hash` 内容身份、双实例逐帧哈希 / 快照一致、R1.4 不可移动性不动，并适配 3 个既有专项与 `crates/w3-app/tests/` 效果链长度断言（只改期望、逐下标断言新增段、保留全部元断言与稳定序语义）
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让规则组非稳定序 / 同 code 不连续 / helper 展开混入未登记 code / 双门控失效 / 槽位错配 / 新增 `EffectKind` 码等缺陷态必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`「## 验证记录」）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`first_difference()` 为 `None`；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.1 / 4.2 / 4.3 / 4.4 / 5.2。

#### Scenario: 确定性契约与内容身份（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进含新规则命中的施法与逐帧结算
- **THEN** `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()` / 恢复四处同步 MUST 不变，三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24、不 bump；`compute_defs_hash` 布局 MUST 不变、内容身份（注入态）MUST 不变，`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动、ADR 0005 canonical 线格式与快照形状不变；golden hash SHALL 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C20「按新实现两次实跑复核同值」口径），MUST NOT 沿用旧值或冒充逐字节不变 / 已换值；`rust-toolchain.toml` 固定 1.101.0 / rustfmt 1.12.0，本批 Unix VM 验收与 CI 同版；验证见 `tasks.md` 4.3 / 5.1。

#### Scenario: 中性夹具、固有盲区与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对 48 个未进规则组 code 的逐类登记与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C20 链；如实登记 14 个对象外 `AURA_BUFFS`（passive auras、每帧 `applyAuras` 驱动、无 handler）与 34 个固有盲区 / 表现层 / 已承接 targeting helper（2 个 `devourSpell` 别名键 + 32 个其它动作 code），以及 `SpellApi` 运行时 `ctx` / `CastContext.wave` 预算重入 / `WaveImpact` 对象展开 / art / `dot` / `stun` / `spellTypeMult` / `api.rng()` 独立随机流 / `tick(dt)` 浮点秒制 / `Math.*` 几何 / `emitEffect` 表现层 / `getUnit`（已承接 targeting helper）/ 编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 3.2 / 4.3 / 5.1 / 6.1 / 6.3。
