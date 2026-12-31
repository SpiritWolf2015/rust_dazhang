# Spec Delta

## ADDED Requirements

### Requirement: 随机流口径就地订正与单一随机源边界

系统 SHALL 把 `api.rng() 独立随机流` 的错误预设就地订正为「上游其实是单一随机流 + 抽取计数回放校验」，MUST NOT 新增 per-skill 独立流或独立随机源。业务规则 `WC3-MELEE-RULES.md` `R6` / `R12.2` / `S3`，相关 ADR 0002 / 0004；结论 R1 / R2 与 K1 / K2 / K3，见 `design.md`「## 参考项目对照」。

#### Scenario: 06 篇 §5.8.7 与 C28 memo C7 就地订正（R6 / R12.2 / ADR 0002 / 结论 R1 / K1 / K2）

- **WHEN** 按 `CODEBUDDY.md §3` 就地订正 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md:686-718` §5.8.7 的 mermaid 节点 `N3["api.rng() 独立随机流"]` 与正文、C28 `decision-memo.md` C7 与 C29 段相关剩余限制措辞
- **THEN** 系统 SHALL 把标签与措辞改为「不引 per-handler 独立随机源（上游其实是单流 + roll count 校验）」，证据锚为 `openwar3/src/sim/spells.ts:36-37`（`SpellApi.rng()` 仅接口声明、全库 `git grep api.rng` 零命中、`SPELL_HANDLERS:1696` 无 handler 消费）、`src/sim/world.ts:24544-24545,5146-5154,25625-25643`（`spellApi.rng` 委托 `SimWorld` 单一 seeded Park–Miller LCG）、`src/game/replayHash.ts:26,50-66`（进回放状态校验的是 `rngDraws`、`rngState` 不进 `stateHash` / `stateDump`）、`vera20k/src/sim/rng.rs:1-5` 与 `src/sim/world/world_hash.rs:596,741-743`、`WarsmashModEngine` `CSimulation.java:682-684`（单一 `seededRandom`，AGPLv3 只借语义、禁止复制代码）；MUST 就地订正、不追加订正段、不重编号、C20–C29 历史同步段不追溯改写；C30 四件套与 `decision-memo.md` 一律按订正后口径登记；验证见 `tasks.md` 1.1 / 1.2 / 6.3。

#### Scenario: 既有单流承接不动与抽取计数仅作动机旁证（R6 / R12.2 / ADR 0002 / 结论 R2 / K3）

- **WHEN** 复核本项目既有单流承接（`crates/w3-core/src/ability_system.rs:1102,1126-1129,1158,1164,1300-1315,1353-1363` 的 `AbilityRngDraw` / `rng_draws` / `next_rng_seq`、`sim_match_state.rs:175-191` 的 `mix_ability_rng`、`creep.rs:40-42,375-431,561-580,634-641` 的域分隔事件驱动 LCG、`sim_match_frame.rs:418-425,489` 的 8g 唯一主 LCG 后继与阶段 11 恰好一次消费、`docs/decisions/0002-determinism.md:44-47`）
- **THEN** 系统 SHALL 保持单流拓扑与「MUST NOT 新增 per-skill 独立流」注释零改动，MUST NOT 引闭包暴露 / 浮点归一化返回 / 中局 reseed / COARSE 1/16 冒充 ADR 0002 逐帧 FNV-1a；「抽取计数作回放状态校验」只作动机旁证、不据此新增 `rngDraws` 式权威字段或改四处同步；`R1.4` 特别校验编号（建筑 / 树木 / 金矿 / 资源点 MUST NOT 响应 `Move`、框选含建筑时只为可移动单位生成 `Move`）本批不涉及、口径不变；验证见 `tasks.md` 1.2 / 4.1 / 5.1。

### Requirement: 运行时机制口径就地订正与 ACbc 归属边界

系统 SHALL 把 `tick(dt)` / `Math.hypot` / `emitEffect` 的剩余限制措辞就地订正为「C26 已等价承接形状、数值路线不借」，MUST NOT 静默归并 `ACbc` 或重复登记为新覆盖。业务规则 `R6` / `R12.2` / `R5.3` / `S3` / `S4`，相关 ADR 0001 / 0002 / 0004；结论 R3 / R4 / R5 与 K10–K17，见 `design.md`「## 参考项目对照」。

#### Scenario: 整数帧等价承接与不借浮点路线（R6 / R12.2 / ADR 0002 / 结论 R3 / K10 / K11 / K12）

- **WHEN** 就地订正 C28 memo C7 与 06 篇 §7 的「剩余已知限制」逐类措辞
- **THEN** 系统 SHALL 登记「C26 已由 `wave_front_step`（整数帧等价式）/ `within_wave_sweep`（`i128` 平方、`d2<=r2`）/ `wave_q47_mul` 等价承接形状，数值路线不借」，锚 `crates/w3-core/src/ability_wave_budget_reentry.rs:327-331,333-340,354-363` 与 `sim_match_wave_fronts.rs:1-20,22-55`（单一每帧消费点）；上游三段 `tick`（`openwar3/src/sim/world.ts:25873-25880`）、`tickBuffs`（`:17365,17391-17395,17405-17406`）、`applyAuras`（`:18081,18450-18460`）、`tickWaveProjectile`（`:20731-20774`）、`Math.hypot`（`world.ts:4751,5536,20683,23856`；`spells.ts:1127,1136-1138,1160,2266,5042`）只作对照；MUST NOT 借 `dt` 参数传播 / `elapsed += dt` / `auraClock -= dt` / `1/20f` / 浮点累加器 / `Math.sqrt` / `Math.pow` / `libm`；`rts_kernel_cs`（T2，`UPSTREAM.md:99`）的 `double` 路线不采用；`halfRing` / `pctOfMax` / `spellTypeMult` / `buildingReduction` 等 C26 §7 剩余结算形状仍属已知限制、C30 不冒充已承接；验证见 `tasks.md` 2.1 / 4.2。

#### Scenario: 表现层只读派生与 ACbc 数据表分组 / 两套预算机制区分（R6 / R5.3 / ADR 0001 / ADR 0002 / 结论 R4 / R5 / K13–K17）

- **WHEN** 收口 `emitEffect` 表现派生口径与 `ACbc` / `healWave` 归属登记
- **THEN** 系统 SHALL 保持 `emitEffect`（`openwar3/src/sim/spells.ts:193-199,1491-1495`、`src/sim/world.ts:24655-24659,5201,25548-25551` 的 `drainSpellEffects()` 只读消费队列、`src/game/replayHash.ts:8` 「reads the sim alone, never a render entry」）为表现层只读派生、不进权威状态 / 哈希 / 快照（`docs/decisions/0002-determinism.md:25,47,49-53`、`crates/w3-client/src/app.rs:504`、`ability_hud.rs:47-50`），编译期静态表不进 `compute_defs_hash`（C9 先例）、MUST NOT 新增 `EffectKind` 码与 proto 变体；`ACbc` SHALL 登记为「数据表分组 `DIRECTIONAL_WAVES`（`src/data/abilities.ts:524-529`，`:527`）与 `Ucs1..4` 的 `useSpecific` 组（`:544`，`src/ai/casting.ts:968`）」，MUST NOT 写成 `SPELL_HANDLERS`（`spells.ts:1696`）键或 `KNOWN_ABILITIES` 键（`abilities.ts:819-820` 只有 ANbf/ACbf）、MUST NOT 写成 handler 归并；`spells.ts:897` 仅注释、`AUim`（`:2409-2433`）无预算、`api.launchWave` 调用点恰 4 处（`:925,2363,2386,2428`）、`healWave`（`world.ts:23795-23813`、`:23802` 均摊、`spells.ts:641-643`、`world.ts:23818`）与 `spendWave`（`spells.ts:886-894`）是两套机制，按 C26 `decision-memo.md:43` 与 06 篇 §5.10 / §7 MUST NOT 重复登记为「新覆盖」或造第二套查表口径；`ACbc` 归并 / `healWave` 属 C26/C29 待确认项、结论按 `UPSTREAM.md:114` 回人拍板、不静默归并、不臆造；验证见 `tasks.md` 2.2 / 2.3 / 6.3。

### Requirement: 确定性契约零影响与已知限制收口

系统 SHALL 保持确定性契约、内容身份、线格式与资产合规边界零改动，MUST 如实登记 golden hash 口径；零新增权威状态故无需进入状态哈希与由 `SNAPSHOT_VERSION` 定义的快照。业务规则 `R12.2` / `R12.4` / `S4`，相关 ADR 0001 / 0002 / 0004 / 0005；结论 R6 / R7 与 K18 / K19，见 `design.md`「## 参考项目对照」。

#### Scenario: 三版本号 29 / 四处同步 / 内容身份零改动（R12.2 / R12.4 / ADR 0002 / ADR 0005 / 结论 R6 / K18）

- **WHEN** 本批口径订正 + 专项回归与既有确定性契约并跑
- **THEN** 系统 SHALL 零新增 / 零修改 `w3-core` 权威状态字段、不 bump 三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION`（`crates/w3-core/src/snapshot.rs:288-289`）/`PROTOCOL_VERSION`（`crates/w3-net/src/packet.rs:141`）（仍 **29**）、不改四处同步（`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `restore_snapshot` / `first_difference()`）/ `compute_defs_hash` 布局与内容身份 / ADR 0005 canonical 线格式 / `EffectKind`·`BehaviorKind` 码表与 `effect_kind_code()` 码 0–20 / `SPELLAPI_PRIMITIVE_RULES` 244 条·188 code / `SpellApiAction` 37 变体 / `DEEP_PREDICATE_RULES` 6 条 / `HEADER_LEN == 25`；零新增权威状态故 **无需声明进入状态哈希与快照**（`openspec/config.yaml:13,75` 写 `SNAPSHOT_VERSION` 当前 12 属权威文档版本残留、按既有登记交独立 change、C30 不收敛）；golden hash 不重取 / 沿用 29 基线、MUST NOT 冒充逐字节不变也不冒充已换值；`w3-content` 原始 `f64` 坐标仍是冻结输入、不进快照与哈希；`w3-core` MUST NOT 依赖 `w3-content` / 上层；**C20–C29 十个 active change 与归档件 MUST 零改动**（会解锁规格门重审、十指纹失配）；验证见 `tasks.md` 3.1 / 5.1 / 5.2。

#### Scenario: 零资产扫描与单流整数帧契约不退化（R12.2 / R12.4 / §14 第 5 条 / ADR 0001 / 结论 R7 + K18 / K19）

- **WHEN** 收尾做零资产扫描与确定性契约核对
- **THEN** 系统 SHALL 令 `git ls-files` 无 MPQ / SLK / 派生导出数据 / `local_data/`、`config.toml` gitignored（`verify_all.py::asset_scan()`），零 MPQ 派生数据 / 真实导出 JSON / 游戏资产入库（ADR 0001 2026-12-26 复核记录）；几何一律 Q47.16 整数、30 Hz 整数帧、零 `f64` / 独立随机源 / 墙钟 / IO，稳定 `EntityId` 序、命令 `ExecuteFrame → PlayerId → Sequence → Arrival` 排序、FNV-1a 显式字节编码不变；`step()` 阶段顺序、单一执行器拓扑、`Settlement` / `notify_creep_death` 单一死亡登记口径不变；编译期静态表按 C9 先例不进 `compute_defs_hash`（已知限制）、数值真值运行时读本机合法导出表不冻结（ADR 0004）；`vera20k`（T1，`UPSTREAM.md:98`）命名 owner 哈希与 T6 / ADR 0005 canonical 版本拒绝只在有 bump 时交叉核、本批零 bump 故不借线格式（`W3N1` 25B 头 + protobuf 为准、`HEADER_LEN == 25` 不动）；真窗口人工验收 / CI 双平台归人工或 VM、不代签；验证见 `tasks.md` 3.1 / 5.1 / 5.2。

### Requirement: 专项回归不退化与诚实边界

系统 SHALL 以只读专项 / 既有回归（含 `cargo test -p w3-core --test determinism` 重跑）证明既有单流 / 整数帧 / 整数平方判据不退化，MUST NOT 升级三态或冒充规则已完整实现。业务规则 `R6` / `R12.2` / `R1.2.2` / `S3`，相关 ADR 0002 / 0004；结论 R3 / R7 与 K12 / K19，见 `design.md`「## 参考项目对照」。

#### Scenario: determinism 重跑与既有判据不退化（R6 / R12.2 / ADR 0002 / 结论 R3 / K12 / K19）

- **WHEN** 在 Debian13 VM（`ssh vm-debian13-xfce-01`，`/srv/rust_dazhang`，cargo `/root/.cargo/bin/cargo`，`rust-toolchain.toml` 固定 1.101.0）跑 `cargo test -p w3-core --test determinism` 与既有专项 / 只读专项回归（`crates/w3-core/tests/ability_wave_budget_reentry.rs`、`ability_wave_frame_scheduling.rs`、`ability_predicate_runtime_wiring.rs`、`ability_system.rs` 等既有回归集合）
- **THEN** 系统 SHALL 证明既有单一随机流（`AbilityRngDraw` / `rng_draws` / 8g 唯一主 LCG 后继）、30 Hz 整数帧（`wave_front_step` 整数帧等价式）、整数平方判据（`within_wave_sweep` 的 `i128` 平方 `d2<=r2`）均不退化，逐项命令输出回填 `decision-memo.md`「## 验证记录」、成文期不预填；`cargo test --workspace --no-fail-fast` 与 `cargo fmt --all -- --check` 同批 VM 全量验收；VM 单平台结构门禁通过 MUST NOT 冒充 CI 双平台 `verify_all.py` 或双平台 golden hash 逐字节比对通过、不得写成「已验证跨平台」；验证见 `tasks.md` 4.1 / 4.2 / 5.2。

#### Scenario: 反向验证形态①或理由登记与三态不升级（R6 / R12.2 / R1.2.2 / CODEBUDDY.md §5 / 结论 R7 / K19）

- **WHEN** 判定本批是否新增 `w3-core` 权威状态 / 帧序 / 命令排序 / 状态哈希 / 快照相关回归测试
- **THEN** 若新增，系统 SHALL 按 `CODEBUDDY.md §5` 形态①双证据证明缺陷态失败、修复后通过（测试内反例元断言 + VM 刻意改坏被测代码 A-B 验红、保留命令输出）；若未新增，系统 SHALL 在 `design.md` D4 登记理由与替代证据（既有回归 + `determinism` 重跑 + 只读专项），MUST NOT 以「全绿」冒充反向验证；`[待核]` 只留数值真值需本机合法导出表 / 原版客户端核对与真窗口人工验收 / CI 双平台两类并写清「谁、用什么、怎么消」；C24 后 213 真 code 全部有明确承接、剩 0 个固有盲区结论不变，244 条 ≠ 213 code 不冒充逐项对齐、三态「部分落地」不升级、不冒充「规则已完整实现 / 已人工验收」；`R1.4` 特别校验编号（建筑 / 树木 / 金矿 / 资源点 MUST NOT 响应 `Move`、框选含建筑时只为可移动单位生成 `Move`）口径不变；验证见 `tasks.md` 4.3 / 4.4 / 5.1。

### Requirement: 规则与移植文档同步诚实边界

系统 SHALL 按 `WC3-MELEE-RULES.md §14` 第 5 条给「## 规则文档同步」结论并收尾同步，MUST 按 `openspec/config.yaml` 的 `rules.tasks` 登记移植文档契约、MUST NOT 预填执行结论与验证数字。业务规则 `R6` / `R12.2` / `R12.4` / §14 第 5 条 / `S1` / `S3` / `S4`，相关 ADR 0001 / 0002 / 0004；结论 R7 与 K19，见 `design.md`「## 参考项目对照」。

#### Scenario: 规则文档同步结论与收尾同步（R6 / R12.2 / §14 第 5 条 / 结论 R7）

- **WHEN** 玩法 change 收尾回答是否需要同步 `docs/references/WC3-MELEE-RULES.md`
- **THEN** 系统 SHALL 给「需同步」结论（成文期给结论、不预填执行数字），按 §14 第 5 条与 `CODEBUDDY.md §9` 更新 §15 变更记录（依据 §14 第 2 条注明日期 2026-12-31 与依据：用户拍板「口径订正收口」）与附录「规则 → 实现覆盖对照」R6 技能独立行 / R12 行末列、`docs/roadmap/1.0-gameplay-milestones.md` §8；结论写进 `decision-memo.md`「## 规则文档同步」，由 `verify_all.py::rule_doc_sync_check()` 把结构、`critic` 清单第 13 项复核语义（不把规则编号引用冒充已实现、真窗口人工清单未标通过）；MUST NOT 改 `R-x.y` 条文 / S1–S6 与 N1–N6 范围 / 参考项目数量 / 状态标记口径；验证见 `tasks.md` 6.1。

#### Scenario: 移植文档同步契约与 C20–C29 零改动（R12.2 / R12.4 / ADR 0001 / 结论 K19）

- **WHEN** 收尾按上游 token `openwar3` 登记并同步 `docs/porting/**`
- **THEN** 系统 SHALL 声明移植文档契约：文档类别（推导层对照 / details 篇）、front matter（`status` / `owner` / `token` / `updated`，四份索引 `updated: 2026-12-31`）、最近 `docs/porting/00-索引.md` 登记位置（C29 段之后追加 C30 段、`docs/porting/reports/00-索引.md` 第 **36** 条顺延 C29 第 35 条）、落点 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md`（按 `config.yaml` context 的 token → 目录映射、不跨 token 堆放）、`python tools/scripts/check_porting_docs.py` 验证步骤；按 `CODEBUDDY.md §9` mermaid 规则（图按符号名定位、`路径:行号` 只作复核锚、图围栏 ≤80 行、逐锚说明表、不贴上游代码片段）由 `critic` 与 `check_porting_docs.py` 复核；tasks 全勾之后、归档之前 MUST 由 `port-doc-syncer` 完成同步并把「## 移植文档同步」结论写进 `decision-memo.md`；`docs/porting/**` 是 L3 推导层、非权威，不覆盖 `CODEBUDDY.md` / `WC3-MELEE-RULES.md` / ADR / `openspec/specs`；**C20–C29 十个 active change 与归档件 MUST 零改动、主 `openspec/specs/ability-system/spec.md` 成文期零改动**（归档时才合并 ADDED delta）；验证见 `tasks.md` 6.2 / 6.3。
