# Spec Delta

## ADDED Requirements

### Requirement: 八类次主要 `SpellApi` 动作逐 code 形状规则组与既有追加点消费

系统 SHALL 按 code 字面量稳定序维护 169 条编译期动作规则组（既有 111 条 + 本批 58 条规则 / 52 code，27 重叠、25 新 code，合并 124 个 unique code、213 白名单剩余 89），把 8 类次主要 `SpellApi` 动作映射到**既有** 5 种 `EffectKind`；既有追加点查表与 `EffectDef` 派生链 MUST 不变，缺表 / 未登记 code / 合成 fixture MUST 逐字节回落 C19 链。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则 `WC3-MELEE-RULES.md` `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`（`R1.4` 特别校验）。零新增权威运行态字段，故不涉及新增状态进入状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 24）的声明；四处同步与三版本号 24 不变。

#### Scenario: 规则组稳定序与八类动作映射到既有码表（R6 / R7.6 / R5.3 / ADR 0001 / ADR 0004）

- **WHEN** 扩展 `SpellApiAction` 追加 8 变体并在 `crates/w3-core/src/ability_spellapi_rules.rs`（或新模块）追加 58 条规则 / 52 个 unique code，与既有 111 条合并为 169 条 / 124 个 unique code
- **THEN** 规则组 SHALL 按 code 字面量稳定序登记、同 code 多动作 MUST 多条且相邻成连续段（同 code 内按 `primitive` 稳定字节序即 `effect_kind_code` 升序、同 primitive 按 action 名稳定序，`spellapi_rules_by_code()` 一次给出），8 类动作 SHALL 只映射到既有 `EffectKind`（`spellDamage` / `killUnit`→`Damage`(0)、`morphToggle` / `hexUnit` / `changeOwner`→`Transform`(8)、`emitLightning`→`ChainBounce`(11)、`revealArea`→`Reveal`(16)、`claimCorpses`→`Resurrect`(18)），逐条中文注释登记 [取舍] 映射依据与「不新增 `EffectKind` 码」；C2 码表与 `effect_kind_code()`（码 0–20）MUST 逐字节不动；合并表 4 处 (code, primitive) 重复（`AEmb` / `Adtn` / `Asds` / `Auco`）按稳定序产出多条同 kind 效果 MUST 登记为 [取舍]、派生链语义不变；MUST NOT 复制 TS 源文件 / 引入明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / 新 `EffectKind` 或 proto 变体 / 依赖或子模块；严格对象内口径 58 条 MUST NOT 承接宽口径 59 条（对象外共享 helper `:5145/:5195` 的 `claimCorpses` 误归属 `Apxf`）；静态表按 C9 先例不进 `compute_defs_hash` 并登记已知限制；新增逻辑 SHALL 放新模块或保持规则组文件 ≤2000 行以守 `check_code_budget.py`；数值真值 MUST NOT 冻结进编译期默认常量（ADR 0004）；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: 既有追加点消费与双门控槽位配对（R6 / R7.6 / R5.3 / ADR 0002 / ADR 0004）

- **WHEN** 由 `spellapi_effects()` 的既有追加点对命中规则派生 `EffectDef` 追加段
- **THEN** 查表与派生链 SHALL 语义不变（`semantics_by_code()` 白名单 + `wave_chain_field()` declared 门控双条件才激活、`amount` 由 `level.data[slot]` 与 `CODE_ACTION_SLOTS` 真值可表达部分派生、槽位优先同 `kind` 的 `ActionSlot.slot`、无配对回落 `AbilitySemantic.value_slot`、`duration_frames` 由 `level.duration_frames`），只因规则组扩充使 52 个 code（其中 32 个有槽位真值 / 20 个无）在注入真值后产出对应原语效果；`spellapi_effects()` / `spellapi_rules_by_code()` / `conditional_effects()` 签名与双门控 + 槽位配对语义 MUST 不变、单一查表出口与单一追加点不变、`ABILITY_BEHAVIOR_BITS` 稳定位序与 C10 六条精确规则优先 MUST 不变、无 `.or_else` 绕过、稳定 `EntityId` 序不变、零新增权威运行态字段；验证见 `tasks.md` 3.1 / 4.2。

#### Scenario: 命中 / 未命中回落 C19 链与 R1.4 不可移动性（R6 / R1.2 / R1.4 / R12.2）

- **WHEN** 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture 推进效果链，且含新规则命中的施法帧
- **THEN** 未命中 MUST 逐字节回落 C19 链，命中的附加 `EffectDef` MUST 按稳定 `EntityId` 序与既有 `EffectDef` 组合结算、不新增帧阶段 / 权威字段 / 独立随机源；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4 特别校验）；`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变；验证见 `tasks.md` 3.2 / 4.3。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-core/tests/ability_spellapi_secondary_actions.rs`（≥8 项）逐项核规则组 169 条 / 124 code 稳定 code 字面量序与同 code 连续段、8 类动作映射到既有 5 种码表且 `effect_kind_code()` 不变、4 处 (code, primitive) 重复的多条同 kind 效果稳定序、命中 / 未命中回落 C19 链、`spellapi_effects()` 双门控与槽位配对、`compute_defs_hash` 内容身份不变、双实例逐帧哈希 / 快照一致、R1.4 不可移动性不动
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让规则组非稳定序 / 同 code 不连续、双门控失效、未登记 code 也追加、槽位错配、宽口径 59 条混入等缺陷态必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`「## 验证记录」）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`first_difference()` 为 `None`；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.4 / 5.2。

#### Scenario: 确定性契约与内容身份（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进含新规则命中的施法与逐帧结算
- **THEN** `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()` / 恢复四处同步 MUST 不变，三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24、不 bump；`compute_defs_hash` 布局 MUST 不变、内容身份（注入态）MUST 不变，`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动、ADR 0005 canonical 线格式与快照形状不变；golden hash SHALL 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C19「按新实现两次实跑复核同值」口径），MUST NOT 沿用旧值或冒充逐字节不变 / 已换值；`rust-toolchain.toml` 固定 1.101.0 / rustfmt 1.12.0，本批 Unix VM 验收与 CI 同版；验证见 `tasks.md` 4.3 / 5.1。

#### Scenario: 中性夹具与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对固有盲区登记与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C19 链；如实登记 `SpellApi` 运行时 `ctx` / `CastContext.wave` 预算重入 / `WaveImpact` 对象展开 / art / `dot` / `stun` / `spellTypeMult` / `api.rng()` 独立随机流 / `tick(dt)` 浮点秒制 / `emitEffect` 表现层 / 编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；`emitEffect` 56 code / `getUnit` 70 code（已承接 targeting helper）与 `raiseClaimed` / `possess` / `couple` / `decouple` 等单处运行时动作 MUST 留后续批次；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 3.2 / 4.3 / 5.1 / 6.1 / 6.3（主句「中性夹具逐字节回落 C19 链」由 3.2 / 4.3 / 5.1 承载，真窗口清单 / 文档同步由 6.1 / 6.3 承载）。
