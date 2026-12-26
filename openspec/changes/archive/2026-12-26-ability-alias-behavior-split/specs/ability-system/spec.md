# Spec Delta

## ADDED Requirements

### Requirement: 同 code 多 alias 行为组合细分与形状承接

系统 SHALL 以 alias 派生键注入行为组合掩码、保留语义码回落键，并经单一查表 helper 按「alias 键优先、code 键回落」消费；同 code 多 alias 的形状 SHALL 由按 `code_id` 稳定序的共享 handler 组静态表在既有定义层真值可表达时承接。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则见 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`。零新增权威运行态字段，故不涉及新增状态进入哈希与快照的声明；`SNAPSHOT_VERSION` 定义的快照（当前 24）、四处同步与三版本号 24 不变。

#### Scenario: alias 派生键注入与语义码回落（R6 / R7.6 / R5.3 / ADR 0004）

- **WHEN** `w3-app` 由本机合法导出表构造 `AbilityBehaviorRow` 并注入 `FrozenDefinitions::ability_behaviors()`
- **THEN** 系统 SHALL 以 `definition_id(alias)`（与 `AbilityDef` 主键同口径）为每个 alias 注入其 `behavior_mask`，同 base code 的多个 alias MUST NOT 互相覆盖；`definition_id` 派生结果冲突时 MUST 显式拒绝、不静默降级；系统 SHALL 同时保留 `semantic_code` → 行为组合的回落键，且同 code 的多个 alias 若无各自 `AbilityBehaviorRow` 时 MUST 按稳定序取首个非空掩码并登记 [取舍]；MUST NOT 冻结 alias 明文词表真值或数值真值进编译期默认常量，注入态身份仍由 `compute_defs_hash` 既有 `ability_behaviors` 段编码消费；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: 单一查表 helper 与 alias 优先 / code 回落（R6 / R7.6 / R12.2 / ADR 0002）

- **WHEN** `w3-core::resolve_effects_with_semantics()` 按 `ability`（DefId = alias 键）与 `def.semantic_code` 构造效果链
- **THEN** 系统 SHALL 先按 `ability` 查 `ability_behaviors()`、未命中再按 `def.semantic_code` 回落，两处及任何后续消费点 MUST 共用单一查表 helper、不得出现第二套口径；命中后 MUST 按 `ABILITY_BEHAVIOR_BITS` 稳定位序追加原语，空表 / 缺表 SHALL 不追加且逐字节回落 C15 链；`FrozenDefinitions::ability_behaviors()` 的键语义 SHALL 明确为「优先 alias 键、回落 code 键」；验证见 `tasks.md` 2.3 / 4.2。

#### Scenario: 共享 handler 组形状承接与稳定序（R6 / R1.2 / R12.2 / ADR 0001）

- **WHEN** 同 code 多 alias 需要承接上游共享绑定与「按 alias 决定 aim」的形状
- **THEN** 系统 SHALL 按 `code_id` 稳定序登记「共享 handler 组」静态表（可复用 C13 `SHARED_HANDLER_*` / `AREA_WAVE_RULES`），派生为「alias → 行为组」规则，且 SHALL 只在既有定义层真值可表达时激活、缺表逐字节回落 C15 链；MUST NOT 复制 TypeScript 源文件 / 引入依赖或子模块 / 做 `war3map.w3a` 覆盖 / 引 JASS VM / 升级 `EffectKind` 或 proto 变体；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4 特别校验）；验证见 `tasks.md` 3.1 / 3.2 / 3.3。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-app/tests/ability_alias_behavior_split.rs`（≥6 项）与 `crates/w3-core/tests/ability_alias_behavior_split.rs`（≥4 项）逐项核同 code 多 alias 掩码不互相覆盖、alias 键优先与 code 键回落、稳定序首个非空、缺表 / 中性夹具逐字节回落 C15 链
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让旧 `out.insert(code, mask)` 覆盖实现与恒按 `semantic_code` 查表实现必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`）；专项 SHALL 含 `compute_defs_hash` 随键变化、双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`first_difference()` 为 `None`、`EffectKind` 码表（C2 码 0–20）与三版本号仍 24、golden hash 两次实跑一致；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.1 / 4.3 / 5.2。

#### Scenario: 确定性契约与内容身份（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** `compute_defs_hash` 按既有 `ability_behaviors` 段编码注入态，并以同源冻结定义与命令帧流构造两台对局推进效果链
- **THEN** `hash_defs_tail` 的 `write_u64(len)` / `write_u32(key)` / `write_u64(mask)` 布局 MUST 不变，`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24、不 bump，`compute_state_hash` / 快照 / `first_difference()` / 恢复四处同步不变，ADR 0005 canonical 线格式与快照形状不变；键由 code 改 alias 后 `defs_hash` / golden hash SHALL 按新实现两次实跑如实重取 / 复核，MUST NOT 沿用旧值或冒充逐字节不变；编译期共享 handler 组静态表按 C9 先例不进 `compute_defs_hash` 并登记为已知限制；验证见 `tasks.md` 5.1 / 5.2。

#### Scenario: 中性夹具与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对固有盲区登记与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C15 链；如实登记 `SpellApi` 运行时 `ctx` / `WaveImpact` 对象展开 / art / `api.rng()` / 编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 6.1 / 6.3。
