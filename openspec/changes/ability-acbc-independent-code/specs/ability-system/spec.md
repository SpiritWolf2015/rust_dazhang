# Spec Delta

## ADDED Requirements

### Requirement: ACbc 独立 code 静态表登记与单一分派缝复用

系统 SHALL 在既有技能语义静态表登记 `ACbc` 一条独立 code 作为用户拍板的玩法决策，MUST 复用既有分派键构造、效果原语 / 数值槽位体例与单一查表出口，MUST NOT 造第二套查表口径、新增逐 code 规则组或新增权威运行态字段，MUST NOT 把该条目冒充上游真 code 键之一。业务规则 `R6` / `R7.6` / `R12.2` / `S3`，ADR 0001 / 0002 / 0004；结论 K1 / K3，见 `design.md`「## 参考项目对照」。

#### Scenario: 静态表按稳定序新增一条并如实登记来源（R6 / R7.6 / 结论 K1）

- **WHEN** 在 `crates/w3-core/src/ability_semantics.rs:43` 的按 code 字面量稳定排序静态表新增 `code_id("ACbc")` 一条，复用 `code_id()`（`:10-30` 编译期 FNV-1a 32、与 `w3-app::definition_id("code:<code>")` 同口径）/ `EffectKind` / `value_slot` 体例与 `semantics_by_code()`（`:1122`）单一线性查表
- **THEN** 系统 SHALL 只经既有分派缝查到该条目、MUST NOT 新增第二查表函数 / 逐 code 规则组 / 权威运行态字段，且 SHALL 如实登记「用户 2026-12-31 拍板的玩法决策 + `openwar3` 固定提交 `f66d2830` 上游无 `SPELL_HANDLERS` 键」的参考缺口，MUST NOT 把 `ACbc` 冒充上游 213 真 code 键之一；登记为「213 上游真 code 键 + 1 用户拍板条目 = 214」，业务规则唯一权威 `WC3-MELEE-RULES.md`；验证见 `tasks.md` 1.1 / 1.2 / 5.1。

#### Scenario: 上游结构已核事实不被玩法决策推翻（R6 / 结论 K1 / UPSTREAM.md:114）

- **WHEN** 复核 `openwar3/src/data/abilities.ts:524-529`（`DIRECTIONAL_WAVES` 含 `ANbf,ACbc,ACbf,ACcv`）、`:544`（`Ucs1..4` `useSpecific` 组）、`:666`、`:819-820`（仅 `ANbf` / `ACbf` 各 `target:"point"`）、`src/sim/spells.ts:897`（"the creep's `ACbc` under it"）、`:1696`（`SPELL_HANDLERS`）、`:2445,2456`（`ANbf` / `ACbf` → `breath`）、`:2447-2455`、`src/ai/casting.ts:968` 与 `git grep -n ACbc f66d2830 -- src/` 恰 8 处、无 handler 键
- **THEN** 系统 SHALL 保持 K1「`ACbc` 是 `ANbf` 下 creep 别名、非独立分派 code」的 [已核] 上游结构结论不变，用户拍板登记独立 code 属玩法决策、依据不是上游结构，MUST NOT 静默归并 / 不重复登记为「新覆盖」/ 不臆造上游真值；MUST NOT 复制 TS 实现、MUST NOT 把 `openwar3`（MIT）自述结论冒充 WC3 玩法 / 数值 / 规则事实源；参考缺口按 `UPSTREAM.md:114` 回人拍板；验证见 `tasks.md` 1.2 / 1.3 / 5.1。

### Requirement: 既有计数断言同步与 213→214 定性化边界

系统 SHALL 在静态表由 213 变 214 后同步或定性化既有写死计数断言，MUST NOT 写死可漂移计数为已核、MUST NOT 追溯洗白历期登记。业务规则 `R6` / `R12.2` / `S3`，ADR 0002；结论 K3 / `UPSTREAM.md:38` Q10，见 `design.md` D2。

#### Scenario: 逐锚核出全部计数消费者并同步或定性化（R6 / CODEBUDDY.md §3 / Q10）

- **WHEN** 静态表新增一条使 `ABILITY_SEMANTICS.len()` 变 214，逐锚复核 `crates/w3-core/tests/ability_residual_action_shapes.rs:700`、`crates/w3-core/tests/ability_shared_handler_expansion.rs:743`、`crates/w3-core/tests/ability_spellapi_action_shapes.rs:994`、`crates/w3-core/tests/ability_spellapi_secondary_actions.rs:935`、`crates/w3-core/tests/ability_wave_settlement_shapes.rs:426-430`、`crates/w3-app/tests/ability_semantics_dispatch.rs:145,147` 的写死 213 断言，`ABILITY_SEMANTICS.len() - all.len() == 25`（`:722` / `:765` / `crates/w3-core/tests/ability_spellapi_secondary_actions.rs:949`）、`crates/w3-app/tests/ability_semantics_dispatch.rs:150` 的 `nonzero == 40`，以及 `:58` `take(32)` / `:70` `is_empty()` / `:144` `let table = ...` / `all_in_whitelist` 辅助是否受影响
- **THEN** 系统 SHALL 把直接计数断言同步为 214 或按 `CODEBUDDY.md §3` / `UPSTREAM.md:38` Q10 口径定性化（只写定性结论 + `git diff --stat` / `--numstat` / `--shortstat` 复核入口、不写死可漂移计数为 `[已核]`），SHALL 如实登记「213 上游真 code 键 + 1 用户拍板条目 = 214」且 MUST NOT 把 `ACbc` 冒充上游 213 之一；相对量 / 槽位分布 / `take(32)` / `is_empty` / `all_in_whitelist` 逐项核后按实登记、不臆造未受影响的消费者；验证见 `tasks.md` 2.1 / 2.2。

### Requirement: 权威字段四处同步与三版本号条件口径

系统 SHALL 按「能自查先自查」以两套触发条件收敛：新增权威状态 MUST 同时进入状态哈希与由 `SNAPSHOT_VERSION`（当前 29）定义的快照及四处同步；零新增时 MUST 保持三版本号 29 不变。业务规则 `R12.2` / `R12.4` / `S4`，ADR 0002 / 0005；结论 K4，见 `design.md` D3。

#### Scenario: 零新增权威字段收敛口径、29 不 bump（R12.2 / R12.4 / 结论 K4）

- **WHEN** 自查收敛为只改编译期静态表 + 既有计数断言、零新增权威运行态字段（静态表按 C9 先例不进 `compute_defs_hash`，`docs/porting/00-索引.md:280`；`crates/w3-core/src/gameplay.rs:534`）
- **THEN** 系统 SHALL 保持 `SNAPSHOT_VERSION` / `SIM_VERSION`（`crates/w3-core/src/snapshot.rs:288-289`）/`PROTOCOL_VERSION`（`crates/w3-net/src/packet.rs:141`）仍 **29** 不 bump、`HEADER_LEN=25`，四处同步（`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `restore_snapshot` / `first_difference()`）、`compute_defs_hash` 布局与内容身份、ADR 0005 canonical 线格式、`sim_match_frame.rs` 单流拓扑、码表与计数、`w3-core` 分层依赖全部零改动；golden hash 沿用 29 基线、不重取（`docs/decisions/0002-determinism.md:194`）；`git diff -- crates/w3-core/src/gameplay.rs crates/w3-core/src/snapshot.rs crates/w3-net/src/packet.rs` 应为空；验证见 `tasks.md` 3.2 / 6.2。

#### Scenario: 若新增权威字段则四处同步、29→30 全套（R12.4 / ADR 0002 / 结论 K4）

- **WHEN** 实施期自查证明确需新增权威运行态字段
- **THEN** 系统 SHALL 同时把该字段写入 `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `restore_snapshot` / `first_difference()` 四处同步，三版本号 29→**30** 全套 bump、旧 v29 及更早按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝且不提供迁移、版本拒绝先于 payload 解码，ADR 0005 canonical 线格式随动显式登记、golden hash 按新实现两次实跑重取、按既有体例追加 `docs/decisions/0002-determinism.md` 复核记录；MUST 按 `CODEBUDDY.md §8` 同步回查四件套并**重走规格门 + 人拍板**，不静默放行；T6 线格式仍以 ADR 0005 为准、`rts_kernel_cs` 的 `double` 路线不采用（Q47.16 整数数学）；验证见 `tasks.md` 3.3。

### Requirement: 专项回归、反向验证（改坏验红）与 determinism 重跑

系统 SHALL 对本批静态表与查表改动提供可构造缺陷态的专项回归，MUST 证明测试在缺陷态失败、修复后通过，MUST 重跑 `cargo test -p w3-core --test determinism`。业务规则 `R6` / `R12.2` / `R12.4` / `S3`，ADR 0002 / 0004；结论 K4 / `CODEBUDDY.md §5`，见 `design.md` D4。

#### Scenario: 形态①/②缺陷态验红与 determinism 重跑（R12.2 / CODEBUDDY.md §5）

- **WHEN** 新增 / 修改覆盖 `code_id("ACbc")` 条目与 `semantics_by_code()` 单一查表的专项回归
- **THEN** 系统 SHALL 以形态①（测试内构造反例 + 元断言防退化，让旧实现必失败、新实现必通过）或形态②（刻意不新增 / 去掉该条目或改坏 `semantics_by_code` 查表作 A-B 对照验红，保留命令输出与源码 md5、恢复后与备份一致）证明缺陷态失败、修复后通过，MUST NOT 以「全绿」冒充反向验证；无法构造缺陷态的 MUST 在 `design.md` 登记理由与替代证据、由 `critic` 清单第 11 项③复核；MUST 重跑 **`cargo test -p w3-core --test determinism`** 与 `cargo test -p w3-core --test determinism -- --nocapture`；VM 单平台通过 MUST NOT 冒充 CI 双平台 `verify_all.py` 或双平台 golden hash 逐字节比对通过、不得写成「已验证跨平台」；验证见 `tasks.md` 3.1 / 6.2。

### Requirement: 规则文档同步、移植文档契约与参考对照诚实边界

系统 SHALL 按 `WC3-MELEE-RULES.md §14` 第 5 条给「## 规则文档同步」结论并收尾同步附录「规则 → 实现覆盖对照」与 §15 变更记录，MUST 按 `openspec/config.yaml` 的 `rules.tasks` 登记考古对照 / 移植文档契约与 mermaid 图围栏，MUST NOT 预填执行结论与验证数字。业务规则 `R6` / `R12.2` / `R12.4` / §14 第 5 条 / `S1` / `S3` / `S4`，ADR 0001 / 0002 / 0004；结论 K1–K5，见 `design.md` D5。

#### Scenario: 规则文档同步结论与 C20–C35 零改动（R6 / R12.2 / §14 第 5 条）

- **WHEN** 玩法 change 收尾回答是否需要同步 `docs/references/WC3-MELEE-RULES.md`
- **THEN** 系统 SHALL 给「需同步」结论（成文期给结论、不预填执行数字），按 §14 第 2 / 5 条与 `CODEBUDDY.md §9` 就地追加 §15 变更记录 1 行（注明日期 2026-12-31 与依据：用户拍板「ACbc 独立 code」）并同步附录「规则 → 实现覆盖对照」`| R6（§6）· 技能独立行 |`（`:409`）行末列，就地追加不重排编号；结论写进 `decision-memo.md`「## 规则文档同步」；MUST NOT 改 `R-x.y` 条文 / `S1`–`S6` 与 `N1`–`N6` 范围 / 参考项目数量 / 状态标记口径 / 三态判定，MUST NOT 把引用规则编号冒充「已完整实现 / 已人工验收」；**C20–C35 十六个 active change 四件套与归档件、主 `openspec/specs/ability-system/spec.md` 成文期 MUST 零改动**（归档时才合并 ADDED delta）；验证见 `tasks.md` 4.1 / 6.4。

#### Scenario: 考古对照、移植文档契约与 mermaid 图围栏（R12.2 / ADR 0001 / CODEBUDDY.md §9）

- **WHEN** 收尾按 `CODEBUDDY.md §9` 走一次考古对照并按上游 token 登记 / 同步 `docs/porting/**`
- **THEN** 系统 SHALL 由三个 `*-archaeologist` 只读出带 `路径:行号` 锚的考古对照报告、声明移植文档契约：文档类别（L3 推导层对照 / 索引登记行的就地订正）、front matter（`status` / `owner` / `token` / `updated`）、最近 `docs/porting/00-索引.md` 登记位置（C33 段 `:295` 之后）、九段结构与 mermaid 图围栏（`:71-75`：≤80 行、前后 3 行内有 `路径:行号` 锚、逐锚说明表、不贴上游代码片段）、`python tools/scripts/check_porting_docs.py` 验证步骤；tasks 全勾之后、归档之前 MUST 由 `port-doc-syncer` 按上游 token（`openwar3` / `warsmash` / `vera20k`）完成同步并把「## 移植文档同步」结论写进 `decision-memo.md`；`docs/porting/**` 是 L3 推导层、非权威，不覆盖 `CODEBUDDY.md` / `WC3-MELEE-RULES.md` / ADR / `openspec/specs`；验证见 `tasks.md` 5.1 / 5.2。

#### Scenario: 参考对照逐条落点与许可证边界（R6 / R12.2 / 结论 K1–K5）

- **WHEN** 复核 `design.md`「## 参考项目对照」K1–K5 逐条（项目 / 路径 / 借鉴 / 不借鉴含许可证理由 / 锚）与矩阵命中 T7 / T4 主、T3 / T1 / T6 / T2 交叉、T5 不命中（`UPSTREAM.md:98-104,113,118`）
- **THEN** 系统 SHALL 保持 K1「`ACbc` 上游结构 [已核] / 玩法决策用户拍板」、K2「Warsmash 仅语义对照、AGPLv3 不复制代码」、K3「本项目落点：静态表按 code 字面量稳定序、单一查表、不造第二套口径」、K4「确定性 / 许可证边界与口径 A / B」、K5「`[待核]` 只留数值真值与人工验收两类」逐条一致且可打开，承重约束锚指向矩阵条目或参考项目内路径；`WarsmashModEngine`（AGPLv3）禁止复制代码、`openwar3`（MIT）不作 WC3 玩法 / 格式 / 数值 / 规则事实源；参考缺口按 `UPSTREAM.md:114` 回人拍板、不臆造；真窗口人工验收 / CI 双平台 / 双平台 golden hash 一律「待人工 / 待 VM」、不标通过；由 `critic` 清单第 12 项复核；验证见 `tasks.md` 5.1 / 6.5。
