# ability-system Specification

## Purpose
本规范定义 P11 技能系统「系统该做什么」：四族技能清单由玩家本机合法导出表在**运行时派生并注入** `FrozenDefinitions`（方案 B 整包替换 FNV 空间，键为 `definition_id()` FNV-1a 32 派生值、仓库默认常量保持合成中性值，ADR 0001 路径 A）、英雄技能学习 / 等级 / 大招、行为原语注册表与施法命令面、道具技能经 `EffectDef` 组合，以及新增权威运行态进入 FNV-1a 状态哈希与 `SNAPSHOT_VERSION`（当前 24）定义的快照的确定性契约；2026-12-19 M4 批次 `m4-ability-effect-layer` 已按 2026-12-18 用户拍板的里程碑分布把效果组合序列 / 技能升级链 / R5 真值消费接到 `ability_effect` 顶层权威态（四处同步、三版本号 23→24、golden hash 重取），见 `ability-effect-composition` 主 spec 与本文件 MODIFIED requirement；本期范围 = 四族英雄技能全量 + 各族代表性单位 / 道具技能，中立英雄 / 野怪 / 全部单位技能顺延标已知限制。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R-x.y` 与 S1–S6 为需求源。

> 相关 ADR：ADR 0001（资产 / 法律；用户 2026-12-26 拍板按 `openwar3` 口径收窄零资产定义：只排除暴雪资产文件与导出数据目录，引擎自研逻辑代码中的 rawcode 分派键 / 行为语义表属 Original code 可入库；运行时真值仍读本机导出表）、ADR 0002（确定性契约）、ADR 0003（范围；完整 JASS VM + 触发器已于 2026-12-18 拍板纳入 1.0）、ADR 0004（冻结定义）、ADR 0005（protobuf canonical）。本 capability 为新增，`deterministic-simulation/spec.md:44` 已含「若拍板确需新增字段 MUST 四处同步并按 ADR 0002 bump 8→9 全套」转义条款，故不写 MODIFIED delta（见 `design.md` D0）。**编号复用澄清**：此处 Q1 为 **P10 规格门 Q1**（版本与权威状态处置），与 P11 Q1（技能清单来源）编号复用含义不同；P11 授权来自用户 2026-11-24 拍板 P4『四族全量 + bump 9 全套』，**不依赖该转义条款**。

## Requirements

### Requirement: 四族技能清单按本机导出 FNV 空间运行时派生

系统 SHALL 在运行时以玩家本机合法导出 `UnitAbilities.heroAbilList` / `abilList` + `AbilityData`（`alias` / `code` / `race` / `hero` / `levels` / `reqLevel` 列）派生四族技能清单的**条目与分类结构**（哪些技能、每族几个、英雄普通技能 + 6 级大招、单位技能、道具技能），经 `definition_id()` FNV-1a 32 把导出 String 主键派生为权威 `DefId` 键并注入 `FrozenDefinitions`；实际条目数由导出表行数如实登记、MUST NOT 臆造精确数字。真值以本机导出表为唯一来源、运行时注入（ADR 0001 路径 A）；仓库默认常量保持合成中性值；按 ADR 0001 2026-12-26 修订口径，提交物只排除暴雪资产文件 / 导出数据目录 / MPQ 派生数值真值表，引擎自研逻辑代码中的 rawcode 分派键与行为语义注册表属 Original code、可入库；玩法语义与 UI 呈现可含经典技能（运行时读取），合规边界只约束提交物（S3 / R2 / R6 / R7.6 / ADR 0001 / 0002 / 0004）。定义层冻结常量经 `compute_defs_hash` 进 `defs_hash` / `content_hash` 快照头部，与新增权威运行态严格区分（`0002-determinism.md:111,115,117`）。

#### Scenario: 四族技能清单全量对齐与冻结常量

- **WHEN** 按 S3 / R6 以本机导出 `UnitAbilities.heroAbilList` / `abilList` + `AbilityData`（`alias` / `code` / `race` / `hero` / `levels` / `reqLevel` 列）运行时派生四族技能清单并注入 `FrozenDefinitions`
- **THEN** 清单条目与分类对齐导出表的**真实结构与分类**（哪些技能、每族几个、英雄普通技能 + 6 级大招、单位技能、道具技能），替换合成占位表的整齐结构口径；**中立英雄 / 野怪 / 全部单位技能纳入全量实现、不再顺延标已知限制**（S3 / S5 / S6 / R6 / R8 / R9 / R7.6 / §14）；实际条目数由导出表行数如实登记、MUST NOT 臆造「四族全量 = 某精确数字」；`DefId` 类别内唯一且为 `definition_id()` FNV-1a 32 派生值、无四字符 ID → `DefId` 映射层、SLK 四字符 ID 不进权威状态 / 状态哈希 / 快照 / 不入库；冻结常量经 `compute_defs_hash` 进入 `defs_hash` / `content_hash` 快照头部、与新增权威运行态严格区分（`0002-determinism.md:111,115,117`）；`cargo test -p w3-core --test determinism` 全绿（S3 / R6 / R2 / ADR 0002）

#### Scenario: 两层张力与零资产合规

- **WHEN** 核对技能定义来源、清单派生层次与仓库跟踪文件
- **THEN** 「运行时以本机导出表为真值、玩法 / UI 可含经典技能语义」与「按 ADR 0001 2026-12-26 修订口径，提交物只排除暴雪资产文件 / 导出数据目录 / MPQ 派生数值真值表；引擎自研逻辑代码中的 rawcode 分派键与行为语义表可入库」被显式区分为两个层次——运行时注入 FNV 派生定义、仓库默认常量保持合成中性值（ADR 0001 路径 A）；不静默改规则（`WC3-MELEE-RULES.md §14`）；无 `*.slk` / MPQ 派生 JSON / PNG / GLB 入库（`python tools/verify_all.py` 资产扫描通过），本机导出表规模元数据只登记规模与分类、不登记任何具体技能名 / rawcode / 数值（导出数据留玩家本机、gitignored `config.toml` 提供路径、不入库，ADR 0001）（R6 / R7.6 / ADR 0001 / 0002 / 0004 / `WC3-MELEE-RULES.md:7,124,351,374`）

### Requirement: 英雄技能点 / 等级 / 学习 / 升级与大招

系统 SHALL 以确定性权威状态承载英雄技能点、等级与已学技能等级，6 级解锁大招；学习 / 升级 MUST 经确定性命令面结算、逐帧可重放，并 SHALL 接到升级链（等级阈值 / 大招解锁 / 学习上限 / 冷却递减）按稳定 `EntityId` 顺序结算（R6.1 / R6.4 / R12.4 / ADR 0002）。升级链数值真值运行时读玩家本机合法导出表、MUST NOT 冻结进权威定义或入库（ADR 0001 路径 A / ADR 0004 / §14）。

#### Scenario: 技能学习逐帧确定

- **WHEN** 两实例交错推进同一「升级 → 学习 → 6 级学大招」命令帧流
- **THEN** 技能点 / 等级 / 各技能等级逐帧一致、`compute_state_hash()` 相等、`first_difference()` 返回 `None`；6 级前大招不可学、升级链按稳定序结算、`cargo test -p w3-core --test determinism` 全绿（R6.1 / R12.4 / ADR 0002 §6-8）

#### Scenario: 四族技能学习 / 升级 / 效果组合全量判据（S3 / R6.4）

- **WHEN** 以注入的四族定义构造每族技能学习 / 升级 / 效果组合脚本并推进到可判定帧
- **THEN** 升级链与技能分类按稳定 `EntityId` 顺序确定性产出、双实例逐帧哈希一致，四族技能全量 CPU 回归全绿（S3 / R6.4 / ADR 0002；验证：`cargo test -p w3-core` 四族技能全量回归 + 反向验证）

### Requirement: 行为原语注册表与 EffectKind 最小扩展

系统 SHALL 以既有 `EffectKind` 原语集（持续 AOE / zone、召唤、光环受益集、被动 proc 订阅、变身 / 状态切换、点目标、buff 分类移除、链接弹射、随机消费）承接多 `EffectDef` 组合序列，经单一 `BehaviorCatalog` 注册表按行为类型查表分派；注册新行为 MUST 为扩展而非散落分支，效果定义 → 行为目录 → 运行态分层 SHALL 只借鉴 `abilitybuilder` + `abilities` 的结构语义（R6 / R5 / R7.6 / ADR 0002 / OCP / `docs/references/UPSTREAM.md` 矩阵 T4）。MUST NOT 复制 AGPLv3 代码 / 引入 Java / LibGDX 依赖，MUST NOT 借本 capability 引入 JASS VM / 触发器（ADR 0001 / ADR 0003 / 里程碑 §8 M6 行）。

#### Scenario: OCP 注册表与四处同步

- **WHEN** 新增一种行为原语并在 `BehaviorCatalog` 注册后跑结算与哈希
- **THEN** 结算入口查表分派、无散落 `if behavior == ...` 分支；每个原语对应的权威运行态进入状态哈希 / 快照 / `first_difference()` / `restore_snapshot()` 四处同步，`cargo test -p w3-core --test determinism` 反例断言全绿（R6 / R12.4 / ADR 0002 §6-8 / SRP / OCP / DIP）

#### Scenario: 效果组合序列稳定序结算（R6 / R7.6）

- **WHEN** 同一效果组合序列在稳定码序与不稳定顺序下分别驱动两实例推进
- **THEN** 正式态按稳定码序与稳定 `EntityId` 序结算、双实例逐帧哈希与快照一致；不稳定顺序的退化实现令内容身份断言失败、恢复后通过，道具效果仍走 `EffectDef` 组合、无 JASS 直调（R7.6 / `CODEBUDDY.md §5` 形态①；验证：效果组合回归 + A-B 对照输出）

### Requirement: 施法命令面、目标形态与 R1 可移动性

施法 SHALL 走 `GameplayCommandKind::Cast`（点目标 / 范围 / 方向按「只追加 kind 码 / proto tag」扩展）；建造走 `Train { is_building: true }`，攻击 / 移动 / 停止走 `CommandKind::{Attack, Move, Stop}`；MUST NOT 出现 `GameplayCommandKind::Attack` / `::Build`，命令按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序（R1 / R1.4 / R12.2 / ADR 0002 / ADR 0005）。

#### Scenario: 命令面分派与穷尽分发

- **WHEN** 提交施法 / 建造 / 攻击 / 移动 / 停止命令并跑穷尽分发与 protobuf 往返
- **THEN** 分别落到 `Cast` / `Train { is_building: true }` / `CommandKind::{Attack, Move, Stop}`，无 `::Attack` / `::Build` 变体（`gameplay.rs:1322-1546` / `command.rs:11-49`）；同源校验 + 稳定排序通过（R1 / R12.2 / ADR 0002 §2-3 / ADR 0005 §3）

#### Scenario: 框选含建筑只为可移动单位生成 Move

- **WHEN** 框选同时含金矿 / 树木 / 建筑 / 资源点与可移动单位并下达 `Move`
- **THEN** 只为可移动单位生成 `Move`、落点按稳定 `EntityId` 顺序；金矿 / 树木 / 建筑 / 资源点 MUST NOT 出现在 `Move` 命令中、MUST NOT 改变位置（R1.1 / R1.4 / R13.6 / `unit-orders` spec），`cargo test -p w3-core --lib` 的 R1 回归全绿

### Requirement: 道具技能走 EffectDef 组合（R7.6）

道具 abilList / 效果 SHALL 一律走既有 `EffectDef` 组合结算，MUST NOT 直接执行任意 JASS 技能、MUST NOT 引入 JASS / wtg 触发器 VM（R7.6 / N5 / ADR 0003）。

#### Scenario: 道具效果不经 JASS 路径

- **WHEN** 使用任一含 abilList 的道具并核对效果结算路径
- **THEN** 效果经 `Settlement` 单一结算所有者（`gameplay.rs:851-853`）+ `EffectDef` 组合消费，无 JASS 直调；`crates/` 内无 `war3map.j` / 触发器 VM 引用（R7.6 / `gameplay.rs:2318` / `0003-scope.md:15,38`）

### Requirement: 新增权威运行态进入状态哈希与 bump 9 快照

技能系统新增的全部权威运行态（zone / 召唤 / 光环受益集 / 被动 proc / 变身 / buff 分类 / 链接 / `rng_draws`）SHALL 用 `BTreeMap` / `BTreeSet` 稳定序、按稳定 `EntityId` 顺序，同步进入 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION`（当前 8、本期 bump 9）定义的快照、`first_difference()` 与 `restore_snapshot()` 四处（R12.4 / ADR 0002 §6-8）。

#### Scenario: 四处同步与改坏验红

- **WHEN** 故意漏将某一技能权威运行态字段写入哈希或快照其一，再以完整实现重跑
- **THEN** `cargo test -p w3-core --test determinism` 的反例元断言在缺陷态失败、修复态通过（形态①）；完整实现下四处同步、双实例逐帧哈希一致、快照销毁重建后从 N+1 续算一致（R12.4 / `CODEBUDDY.md §5` / ADR 0002 §6-8）

#### Scenario: v9 快照恢复不重复施放

- **WHEN** 捕获含进行中施法 / 冷却 / buff / zone / 召唤 / `rng_draws` 的 v9 快照，销毁实例后恢复并回放
- **THEN** `SNAPSHOT_VERSION == SIM_VERSION == PROTOCOL_VERSION == 9`，技能运行态完整恢复、不重复施放、不重复扣费、不重复消费随机码（R12.4 / ADR 0002 §7 / `deterministic-simulation/spec.md:58-61` 快照往返先例）

### Requirement: 随机流消费契约

技能相关随机 SHALL 复用单条 match-owned 整数 LCG、每帧恰好消费一次，消费顺序以显式 `rng_draws` 编码进快照 / `first_difference()`；MUST NOT 新增 per-skill 独立流或让表现层消费权威流（R12.4 / ADR 0002 §4）。

#### Scenario: 单流逐帧一致

- **WHEN** 两实例交错推进含被动 proc / 闪避 / 暴击 / 链接随机消费的技能帧流并捕获快照
- **THEN** 每帧只消费一次主 LCG、`rng_draws` 序列逐帧相等、`first_difference()` 返回 `None`、恢复后续算不重复（R12.4 / ADR 0002 §4 / P8.5c `0002-determinism.md:113` 先例）

### Requirement: bump 9 全套与旧 v8 明确拒绝

系统 SHALL 把 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 三者同步 bump 8→9；`w3net.proto` 只追加 tag、`reserved 14 to 32` 与 `EffectDef reserved 4 to 8` 保持；旧 v8 快照 / 回放 / 包 MUST 按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` + relay `Reject` 明确拒绝（R12.4 / ADR 0002 §7-8 / ADR 0005 §3）。

#### Scenario: 旧 v8 拒绝与三版本号一致

- **WHEN** 以旧 v8 快照 / v8 protobuf 包调用恢复与 `Packet::decode`
- **THEN** 恢复返回 `SnapshotError::UnsupportedVersion` / `SimVersionMismatch`、decode 返回 `VersionMismatch`（`packet.rs:154-156`）且 relay 回 `Reject`、不提供跨版本迁移；新 v9 三版本号一致、`cargo test --workspace` 全绿（R12.4 / ADR 0002 §7 / ADR 0005 §3 / `0005-protobuf-payload.md:87`）

### Requirement: golden hash 重取与跨平台待验证登记

golden hash SHALL 按 v9 新实现如实重取、MUST NOT 沿用 v8 值 `0x0b53a047b1f8e5e0`；Debian 12 / macOS / ARM64 / 其它 rustc 逐字节比对 MUST 登记为「待 VM / 人工」，MUST NOT 声称 bump 9 后双平台 / 全平台确定性已验证（R12.4 / ADR 0002 / `0002-determinism.md:118`）。

#### Scenario: v9 基线重取且不冒用旧值

- **WHEN** 运行 `crates/w3-core/examples/golden_hash.rs` 并核对 ADR 0002 追加的复核记录
- **THEN** Windows 侧 `final_hash` 为 v9 重取值、未沿用 `0x0b53a047b1f8e5e0`（`golden_hash.rs:75-77`）；复核记录显式写「Debian 12 / macOS / ARM64 / 其它 rustc 待 VM / 人工」，无「已验证全平台」措辞（R12.4 / ADR 0002 §8 / `0002-determinism.md:118`）

### Requirement: AI 施法边界（本期不含 AI 自主施法）

本期 SHALL NOT 引入 AI 自主施法 / AI 全量行为（顺延 P12、基于 v9 再评估）；技能 MUST 可被真人命令 / 回放 / 联机 lockstep 确定性驱动，`AiScript` 现有取 `Cast` 目标 ID 的只读夹具不顺延改动（R12.7 / §0.3 T5 / S1）。

#### Scenario: 三路径驱动一致且无新增 AI 施法源

- **WHEN** 核对本期 `crates/w3-core/` 是否新增 AI 自主施法决策路径，并以真人 / 回放 / 联机三路径喂同一 `Cast` 帧流
- **THEN** 无新增 AI 施法命令源 / 决策字段；三路径逐帧哈希一致，`SetAi` / `run_ai` 既有行为不变（R12.7 / R12.2 / S1 / `dual-faction/spec.md:36`）

### Requirement: 表现层只读派生与零资产合规

技能特效 / HUD / 冷却显示 SHALL 为表现层只读派生、MUST NOT 反写权威状态或进状态哈希 / 快照 / `first_difference()`；MUST NOT 引入 Warsmash Java / LibGDX 代码或 `*.j` / `.jui`、MUST NOT 引入暴雪资产或 MPQ 派生数据（R10.5 / R7.6 / ADR 0001 / ADR 0002 §5）。

#### Scenario: 表现层丢帧不改权威状态

- **WHEN** 表现层渲染技能特效 / 冷却进度且动画丢帧或资源加载失败
- **THEN** `compute_state_hash()` 与快照逐字节不变、无权威字段被反写；`python tools/scripts/verify_all.py` 资产扫描通过、无 AGPLv3 代码复制（R10.5 / ADR 0002 §5 / ADR 0001 / `UPSTREAM.md:109,114`）

### Requirement: 确定性验收与真窗口人工清单

验收 SHALL 含 `cargo test -p w3-core --test determinism`、`cargo test --workspace`、`cargo fmt --all -- --check`、`python tools/scripts/verify_all.py` 与四族技能逐帧哈希一致 / 回放一致 / 旧 v8 拒绝；新增确定性回归 MUST 含形态①反向验证；真窗口 8.x 人工项 MUST 保持未勾「待人工」、不冒充通过（R12.4 / `CODEBUDDY.md §5` / §9）。

#### Scenario: CPU 验收全绿且人工清单不冒充

- **WHEN** 执行规格门 Q8 已由用户逐条拍板定案的全部 CPU 验收命令并核对 `tasks.md` 第 8 组
- **THEN** determinism / workspace / fmt / verify_all 全绿、反向验证缺陷态失败修复态通过；真窗口人工清单 `8.x` 全部 `- [ ]` 未勾、标「待人工」（R12.4 / `CODEBUDDY.md §5` / 结论 G8）

### Requirement: 顺延项技能全量纳入

系统 SHALL 把中立英雄 / 野怪 / 全部单位技能纳入技能系统全量实现，覆盖 1.0 范围 S3 / S5 / S6 与业务规则 R6 / R8 / R9 / R7.6（`WC3-MELEE-RULES.md:27-30,165-171,184,188-218`）；M4 承接的效果组合 / 升级链 / R5 真值消费 SHALL 使四族技能全量 CPU 判据可执行，MUST NOT 把「引用 `R-x.y`」冒充「该规则已实现」（附录三态判定 / §14 第 5 条）。世界内容余项归 M5、完整 JASS VM / 触发器与 AI 六类行为归 M6，不在本 capability 内（里程碑 §8 M5 / M6 行 / ADR 0003）。

#### Scenario: 顺延项全量范围与规则引用核对

- **WHEN** 核对 P11 归档件「已知限制」第 1 条（顺延项标已知限制）与归档 M4 change 的全量范围，并核对 `design.md` 引用的 S3 / S5 / S6 / R6 / R8 / R9 / R7.6
- **THEN** 中立英雄 / 野怪 / 全部单位技能均在全量实现范围内、无「顺延 / 已知限制」残留于行为契约；每个规则引用可在 `WC3-MELEE-RULES.md` 打开且标注 `[已核]` / `[待核]` / `[取舍]` 核实状态；`openspec validate --all` 通过（S3 / R8 / R9 / §14）

#### Scenario: 四族技能全量回归与反向验证（S3 / R6 / CODEBUDDY.md §5）

- **WHEN** 分别构造四族技能学习 / 升级 / 效果组合脚本并刻意改坏分类查表顺序或让升级链漏接稳定序
- **THEN** 正式态四族技能全量 CPU 回归全绿、双实例逐帧哈希一致；退化态对应回归必失败、恢复后必通过，并加测试内反例元断言防恒真（S3 / R6 / R12.4 / ADR 0002；验证：`cargo test -p w3-core` 四族技能全量回归 + A-B 对照输出）

### Requirement: FNV 空间派生与零资产边界

清单条目与分类 SHALL 在运行时由本机导出 `UnitAbilities.heroAbilList` / `abilList` + `AbilityData` 自动派生，不要求逐条人工核对；导出数据属**仓库文件外证据、不入库**（ADR 0001 路径 A），系统 MUST NOT 把 MPQ 派生名称 / 四字符 rawcode / 数值字面量写进仓库提交物或四件套。**落位规则**已于 2026-12-19 由用户拍板「全量派生」并实施：`AbilityData` 的 `alias` / `race` / `hero` / `item` / `levels` / `reqLevel` 与 `UnitAbilities.heroAbilList` 顺序组合派生席位 / 族别 / 分类 / 英雄槽位，`definition_id()` FNV-1a 32 派生权威 `DefId` 后经 `with_ability_system` 注入；日期与依据登记在 `docs/decisions/0002-determinism.md` 与 `WC3-MELEE-RULES.md §15`（§14 第 2 条）。实际条目数由导出表行数如实登记、MUST NOT 臆造精确数字。

#### Scenario: 人工逐项核对与真实清单固化

- **WHEN** 按落位规则从本机导出 `UnitAbilities.heroAbilList` / `abilList` + `AbilityData`（`alias` / `code` / `race` / `hero` / `levels` / `reqLevel` 列）运行时派生清单，经 `w3-content::parse_ability_catalog` 与 `w3-app::build_ability_catalog` 注入冻结定义；`SYNTHETIC_ABILITY_CATALOG`（`crates/w3-core/src/ability_system.rs:492`）与 `FOUR_RACE_ABILITY_CATALOG`（`crates/w3-client/src/melee/defs.rs:748`）保留为无导出数据时的开发夹具合成回落
- **THEN** 清单条目与分类由导出表自动派生、键落在 `definition_id()` FNV 空间；实际条目数由表行数如实登记、不臆造精确数字；落位规则与日期依据登记在 `docs/decisions/0002-determinism.md` / `WC3-MELEE-RULES.md §15`，无「已逐项人工核对完成」措辞（该项已由方案 B 取代）；`python tools/verify_all.py` 资产扫描通过、`git ls-files` 无导出数据入库（ADR 0001 / `WC3-MELEE-RULES.md §14`）

#### Scenario: 两层张力不被读成矛盾

- **WHEN** 核对「运行时真值以本机导出表为唯一来源」与「提交物零资产 / 仓库默认常量合成中性」两种表述
- **THEN** 两者被显式区分为两个层次：运行时可以有经典技能的玩法语义与 UI 呈现（数据留玩家本机），提交物默认常量保持合成中性、不含暴雪资产 / 导出数据 / MPQ 派生数值真值表；引擎自研逻辑代码中的 rawcode 分派键与行为语义表按 ADR 0001 2026-12-26 修订属 Original code、可入库（S3 / R6 / R7.6 / ADR 0001 路径 A / 0004）（验证见 `tasks.md` 2.2）

### Requirement: 全量清单的两层张力与零资产边界

运行时清单 MUST 以玩家本机合法导出表为唯一真值来源、经 `definition_id()` FNV-1a 32 派生权威 `DefId` 键；仓库按 ADR 0001 2026-12-26 修订口径，提交物只排除暴雪资产文件 / 导出数据目录 / MPQ 派生数值真值表；引擎自研逻辑代码中的 rawcode 分派键与行为语义表可入库，默认常量保持合成中性值、不引入四字符 ID → `DefId` 映射层（ADR 0001 路径 A / 0002 / 0004 / `WC3-MELEE-RULES.md:7,124,351`）。

#### Scenario: 合成原创与零资产合规

- **WHEN** 核对 `crates/w3-client/src/melee/defs.rs` 与 `crates/w3-core/src/ability_system.rs` 的清单定义与仓库跟踪文件
- **THEN** 提交物不含暴雪资产 / 导出数据 / MPQ 派生数值真值表，默认常量为合成中性；引擎自研逻辑代码中的 rawcode 分派键与行为语义表按 ADR 0001 2026-12-26 修订可入库；无 `*.slk` / MPQ 派生 JSON / PNG / GLB / `*.j` / `.jui` 入库（`python tools/verify_all.py` 资产扫描通过）；`WarsmashModEngine`（AGPLv3）只借语义、不复制代码、`openwar3`（MIT）README / docs 实测与自述结论不作本项目已验证事实、不作 WC3 业务规则 / 数值事实来源（ADR 0001 / `docs/references/UPSTREAM.md:101,104,106`）

### Requirement: 新增权威运行态的确定性契约与 bump 10→11 全套

本 change 已拍板新增权威运行态，系统 SHALL 令其同步进入 `compute_state_hash` / `capture_snapshot` / `restore_snapshot` / `first_difference` 四处与 `WorldGameplayState::hash`，并进入 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION`（当前 10；已拍板 10→11）定义的快照；MUST 按 ADR 0002 评估是否 bump `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`，已拍板 10→11 全套同步（R12.4 / ADR 0002 §6-8）。

#### Scenario: 四处同步与形态①改坏验红

- **WHEN** 对任一新增权威运行态字段故意漏写哈希 / 快照 / `first_difference` / restore 之一，再以完整实现重跑 `cargo test -p w3-core --test determinism`
- **THEN** `CODEBUDDY.md §5` 形态①反例元断言在缺陷态失败、修复态通过；完整实现下四处同步 + `WorldGameplayState::hash`、双实例逐帧哈希一致、快照销毁重建后从 N+1 续算一致；`cargo test -p w3-core --test determinism` 全绿（R12.4 / ADR 0002 §6-8 / `critic.md` 清单第 11 项③）

#### Scenario: bump 10→11 全套与旧版本拒绝

- **WHEN** 按已拍板 bump 10→11 全套核对三版本号消费者与 golden hash 时
- **THEN** 用户 2026-11-28 已拍板 bump 10→11 全套；`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 三者同步 10→11、全仓 Grep 旧版本号无残留、旧 v10 快照 / 回放 / 包按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` + relay `Reject` 明确拒绝、`w3net.proto` 只追加新 tag 并保留 `reserved`、golden hash 按 v11 如实重取（R12.4 / ADR 0002 §7-8 / ADR 0005 §3）

### Requirement: 验收线与人工清单边界

验收 SHALL 含 `cargo test -p w3-core --test determinism`、`cargo test --workspace`、`cargo fmt --all -- --check` 与形态①反向验证；真窗口 8.x 人工清单 MUST 保持未勾「待人工」、不冒充通过；golden hash 双平台 / CI 双平台 / 参考缺口 MUST 如实登记为待 VM / 人工，不写成已验证；N1–N6（尤其 N5 JASS / wtg 触发器 VM）明确不做（R12.4 / `CODEBUDDY.md §5` / §9 / `WC3-MELEE-RULES.md:43-49`）。

#### Scenario: CPU 验收全绿且人工清单不冒充

- **WHEN** 执行 apply 阶段的 CPU 验收命令并核对 `tasks.md` 人工清单组与 `decision-memo.md`「已知限制」
- **THEN** determinism / workspace / fmt / verify_all 的对应检查全绿、形态①缺陷态失败修复态通过；真窗口 8.x 人工项全部 `- [ ]` 未勾标「待人工」、golden hash 双平台 / CI 双平台 / 参考缺口如实标「待 VM / 人工」、无「已验证全平台」措辞（R12.4 / `CODEBUDDY.md §5` / §9）

#### Scenario: N1–N6 明确不做

- **WHEN** 核对本 change 的实现边界与 `crates/` 内引用
- **THEN** 无 JASS / wtg 触发器 VM（N5）、地图编辑器（N2）、RPG 自定义地图（N3）、剧情战役（N4）、纯本地单机对局形态（N1）、暴雪资产入库（N6）；道具技能经既有 `EffectDef` 组合走 R7.6、MUST NOT 直接执行任意 JASS（`WC3-MELEE-RULES.md:43-49,184` / `0003-scope.md:15,38`）（验证见 `tasks.md` 3.2）

### Requirement: 规则文档同步核对

玩法 change 收尾 SHALL 按 `WC3-MELEE-RULES.md §14` 第 5 条在 `decision-memo.md`「## 规则文档同步」小节给出结论，需同步则更新附录「规则 → 实现覆盖对照」对应行与 §15 变更记录、无需同步则写明依据；apply 收尾按 §14 第 5 条据实给出结论（规则文档同步由 `docs-owner` 落定、结论登记在 `decision-memo.md`「## 规则文档同步」），MUST NOT 把「引用 `R-x.y`」冒充「规则已实现」（三态判定 / §14 第 5 条 / `critic.md` 清单第 13 项）。

#### Scenario: 规则文档同步结论不冒充已实现

- **WHEN** 核对 `decision-memo.md`「## 规则文档同步」小节与 `tasks.md` 规则文档同步核对复选框
- **THEN** 小节非空且结论如实（apply 收尾按 §14 第 5 条据实给出结论、规则文档同步由 `docs-owner` 落定、结论登记在 `decision-memo.md`「## 规则文档同步」）、未把「design 引用 R6 / R8 / R9」冒充「规则已实现」；真窗口 8.x 人工清单仍「未执行 / 待人工」、不标通过；`tools/verify_all.py::rule_doc_sync_check()` 对 `status: pending` 豁免（§14 第 5 条 / `critic.md` 清单第 13 项）（成文期措辞；p13 现状 `approved`，该结构门禁生效）

### Requirement: 技能多等级真值通道与语义码

系统 SHALL 在运行时由玩家本机合法导出 `AbilityData` 表派生并注入技能的逐等级真值与由 `code` 列 FNV-1a 32 派生的语义码，作为后续技能行为分派与数值消费的定义层载体；导出数据属**仓库文件外证据、不入库**（ADR 0001 路径 A / ADR 0004）。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` 与 `S3` / `S4` 为需求源（1.0 技能层细化，不新增 `R-x.y` 编号）。

#### Scenario: 多等级真值由导出表派生并注入

- **WHEN** 从本机导出 `AbilityData` 的 `levels` 与 `DataA1..DataI{N}` / `Cost{N}` / `Cool{N}` / `Cast{N}` / `Dur{N}` / `HeroDur{N}` / `Area{N}` / `Rng{N}` / `targs{N}` / `UnitID{N}` / `BuffID{N}` / `EfctID{N}` 列组合派生逐等级行，经 `w3-content` 冻结定义与 `w3-app::freeze_definitions` 注入 `w3-core::FrozenDefinitions`
- **THEN** 每技能按 `levels` 列钳制登记逐等级法力 / 冷却 / 施法 / 持续 / 英雄持续 / 范围 / 射程与 `DataA..DataI` 数值，缺列按显式 0 / 空表达、MUST NOT 用编译期常量冒充原版真值；`targs` / `UnitID` / `BuffID` / `EfctID` 字符串列经 FNV 派生稳定键进 `FrozenDefinitions` / `defs_hash`；按 ADR 0001 2026-12-26 修订，引擎自研逻辑代码中的 rawcode 分派键与行为语义表属 Original code、可入库，暴雪资产 / 导出数据目录仍不入库；`defs_hash` / `content_hash` 对注入态内容敏感，`MatchConfig.content_hash` 一致；`git ls-files` 无导出数据 / 四字符 rawcode / MPQ 派生数值字面量入库（验证见 `tasks.md` 1.3 / 2.2）

#### Scenario: 缺表与合成夹具逐字节不变

- **WHEN** 缺任一必需源表、源表无对应列，或走无导出数据的合成开发夹具路径
- **THEN** 不注入新增定义层段，`compute_defs_hash()` 只在非空时追加编码段，`defs_hash` / `content_hash` 与既有字节链逐字节一致；新增字段全属定义层内容、只进 `compute_defs_hash()` / `content_hash()` / 快照头部，MUST NOT 进 `compute_state_hash()` / `first_difference()` 与 `restore_snapshot()` 的运行态分支（ADR 0002 §5-8）；`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24 不 bump，golden hash 基线不变；旧快照 / 回放 / 网络包格式不变（ADR 0002 / ADR 0004，验证见 `tasks.md` 2.3 / 3.2）

#### Scenario: 语义码不冒充行为真值已接通

- **WHEN** 核对语义码与既有 `behavior_id` 中性键、`BehaviorCatalog` 九原语的关系
- **THEN** 语义码明确登记为稳定分派键、本 change 不消费，`resolve_effects()` / `apply_ability_effect()` 行为不变，CPU 回归与确定性验收不冒充「技能已完整实现 / 已人工验收」；真窗口 8.x 人工清单与 CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过（附录三态判定 / §14 第 5 条）

### Requirement: 技能行为原语集合与统一结算消费点

系统 SHALL 提供一组可组合、稳定编码的效果 / 行为原语，使技能语义可由数据驱动注册表映射到统一结算消费点；旧稳定码逐字节不动、新增原语不引入新的权威运行态字段（ADR 0002 §5-8 / ADR 0004）。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` 与 `S3` / `S4` 为需求源。

#### Scenario: 原语码表只追加且可往返

- **WHEN** 扩展 `EffectKind` / `BehaviorKind` 并调用 `effect_kind_code()` / `decode_effect_kind()` / `BehaviorKind::code()` / `from_code()` / `effect_kind()` 与 `BuffCategory::from_effect_kind()`
- **THEN** 旧码（0–12 效果码 / 0–8 行为码）逐字节不动，新增码唯一且可往返、未知码显式拒绝；所有穷尽匹配（含 `BuffCategory`）覆盖新增变体；`BehaviorCatalog::synthetic()` 由 `ALL` 自动注册全部原语并进入 `compute_defs_hash()`（验证见 `tasks.md` 1.3 / 2.2）

#### Scenario: 新增原语经统一消费点落既有权威态

- **WHEN** 效果链中出现新增原语，经 `apply_ability_effect()` 按 `BehaviorCatalog` 查表分派
- **THEN** 每个原语都落到既有 `AbilitySystemState` 权威字段或既有 `Settlement` 动作，不新增 `Snapshot` 顶层字段、不改 `compute_state_hash()` / `first_difference()` / `restore_snapshot()` 四处同步与状态哈希参与字段集合；双实例逐帧哈希 / 快照一致，三版本号仍 24 不 bump（ADR 0002，验证见 `tasks.md` 2.3 / 3.2）

#### Scenario: 原语面不冒充具名技能已实现

- **WHEN** 核对新增原语与 `semantic_code` / 具名技能实现状态的关系
- **THEN** 新增原语只登记为可组合码表、C2 不消费语义码、不实现任何具名技能（归 C3–C6）；golden hash 按新实现连跑两次实跑重取、不沿用旧值；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」，真窗口 8.x 人工清单与 CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过（附录三态判定 / §14 第 5 条）

### Requirement: 语义码行为组合的数据驱动分派

系统 SHALL 在运行时由玩家本机合法导出 `AbilityData` 的列结构特征派生「语义码 → 行为组合位掩码」注册表，注入冻结定义并由既有效果链消费；导出数据属**仓库文件外证据、不入库**（ADR 0001 路径 A / ADR 0004）。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` 与 `S3` / `S4` 为需求源。

#### Scenario: 行为组合由结构特征派生并注入

- **WHEN** 从 C1 的逐等级真值行按 `UnitID` / `BuffID` / `EfctID` / `Area` / `Rng` / `Dur` / `HeroDur` / `targs` / `DataA..I` 列的存在或非零派生行为组合位掩码，经 `definition_id("code:<code>")` 派生的语义码注入 `FrozenDefinitions`
- **THEN** 注册表按 `DefId` 稳定序登记，按 ADR 0001 2026-12-26 修订，引擎自研逻辑代码中的 rawcode 分派键与技能名常量属 Original code、可入库；提交物仍不含暴雪资产 / 导出数据 / MPQ 派生数值真值表；`compute_defs_hash()` 只在非空时追加编码段，缺表 / 空表路径逐字节不变；`git ls-files` 无导出数据入库（验证见 `tasks.md` 1.3 / 2.2）

#### Scenario: 既有效果链按注册表追加原语

- **WHEN** 施法时 `resolve_effects()` 按语义码查表并按固定位表追加 `EffectDef` 原语
- **THEN** 追加原语经 C2 的 `apply_ability_effect()` / `apply_extended_ability_effect()` 与既有 `Settlement` 消费，不新增帧阶段 / 命令变体 / 独立随机流；`EffectCompositionState` 组合记录与 R5 真值消费链不变；双实例逐帧哈希 / 快照一致，零新增权威运行态字段、三版本号仍 24、golden hash 不变（ADR 0002，验证见 `tasks.md` 2.3 / 3.2）

#### Scenario: 结构派生不冒充逐项语义对齐

- **WHEN** 核对结构特征派生与参考项目逐 code 手工 handler 的差异
- **THEN** 差异按 `[取舍]` 如实登记，C3 不实现分域具名技能规则（归 C4–C6）；CPU 回归 / 代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」，真窗口 8.x 人工清单与 CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过（附录三态判定 / §14 第 5 条）

### Requirement: 四族英雄技能分域判据

系统 SHALL 对四族英雄普通 / 大招技能的学习、升级、6 级大招、技能点与自动施法订阅提供全量 CPU 判据，且判据经既有确定性四处同步验证；引用 `R-x.y` 或 CPU 回归 MUST NOT 冒充真窗口人工验收（附录三态判定 / §14 第 5 条）。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` 与 `S3` 为需求源。

#### Scenario: 四席位英雄技能帧流确定性一致

- **WHEN** 按 `AbilityCatalog` 的 `HeroBasic` / `HeroUltimate` 分类逐席位构造学习 → 升级 → 施法帧流，经既有 `learn_ability()` / `level_up_hero()` / C3 分派与 C2 消费点结算
- **THEN** 双实例逐帧 `compute_state_hash()` / `capture_snapshot()` / `first_difference()` / `restore_snapshot()` 一致，`AbilityHudModel` 只读投影与权威态一致；技能点 / 等级 / 冷却 / 施法记录进入既有权威态（验证见 `tasks.md` 1.2）

#### Scenario: 分域边界缺陷态必被检出

- **WHEN** 构造大招需求等级降为 1、技能点置 0、等级超过 `levels` 上限的缺陷态
- **THEN** 对应判据断言必变红并带元断言防恒真，恢复后全绿；6 级大招解锁与 `levels` 上限按冻结清单分类校验（验证见 `tasks.md` 1.3）

#### Scenario: 判据不冒充规则已完整实现

- **WHEN** 核对判据与真窗口人工验收、真实导出清单的关系
- **THEN** 合成夹具判据如实登记、不冒充逐项对齐或人工验收通过；零内核实现改动、三版本号仍 24、golden hash 不变；真窗口 8.x 人工清单与 CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过

### Requirement: 中立与酒馆技能分域判据

系统 SHALL 对中立英雄 / 酒馆、野怪、中立建筑技能提供全量 CPU 判据，经既有确定性四处同步验证；引用 `R-x.y` 或 CPU 回归 MUST NOT 冒充真窗口人工验收（附录三态判定 / §14 第 5 条）。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R8` / `R9` 与 `S3` / `S5` / `S6` 为需求源。

#### Scenario: 顺延项全量分类帧流确定性一致

- **WHEN** 按 `AbilityCatalog` 的 `NeutralHero` / `NeutralHeroUltimate` / `Creep` / `NeutralUnit` 分类构造学习 / 施法帧流，经既有 `learn_ability()` / C3 分派与 C2 消费点结算
- **THEN** 双实例逐帧 `compute_state_hash()` / `capture_snapshot()` / `first_difference()` / 恢复一致；`AbilityRosterRuntimeState.category_counts` 登记对应分类，技能权威态出现施法派生记录（验证见 `tasks.md` 1.2）

#### Scenario: 中立分域边界缺陷态必被检出

- **WHEN** 构造中立英雄大招需求等级降为 1、剔除野怪条目的缺陷态
- **THEN** 对应判据断言必变红并带元断言防恒真，恢复后全绿；中立英雄大招按 6 级校验、非英雄分类不响应 `LearnAbility`（验证见 `tasks.md` 1.3）

#### Scenario: 判据不冒充规则已完整实现

- **WHEN** 核对判据与真窗口人工验收、真实导出清单的关系
- **THEN** 合成结构席位判据如实登记、不冒充逐项对齐或人工验收通过；仅 `learn_ability()` 按 `level_req` 数据驱动泛化、不引入分类白名单，三版本号仍 24、golden hash 不变；真窗口 8.x 人工清单与 CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过

### Requirement: 兵种建筑物品技能收口判据与人工验收清单

系统 SHALL 对 `Unit` / `Item` / `NeutralItem` 余下分类提供全量 CPU 判据，并按 §14 第 5 条如实登记真窗口人工验收清单；引用 `R-x.y` 或 CPU 回归 MUST NOT 冒充真窗口人工验收（附录三态判定）。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R13` 与 `S3` / `S4` 为需求源。

#### Scenario: 余下分类帧流确定性一致

- **WHEN** 按 `AbilityCatalog` 的 `Unit` / `Item` / `NeutralItem` 分类构造施法帧流，经 C3 分派与 C2 消费点结算
- **THEN** 双实例逐帧 `compute_state_hash()` / `capture_snapshot()` / `first_difference()` / 恢复一致；道具效果仍走既有 `EffectDef` 组合、不引入 JASS VM 入口（R7.6，验证见 `tasks.md` 1.2）

#### Scenario: 收口缺陷态必被检出

- **WHEN** 构造剔除道具条目、乱序提交的缺陷态
- **THEN** 对应判据断言必变红并带元断言防恒真，恢复后全绿；命令排序键 `ExecuteFrame → PlayerId → Sequence → Arrival` 不变（验证见 `tasks.md` 1.3）

#### Scenario: 人工验收清单不代签

- **WHEN** 核对六棒收口结论与真窗口人工验收 / CI 双平台门禁
- **THEN** 六棒 apply 已实施、CPU 回归全绿如实登记，但真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；实现状态仍按附录三态判定为「部分落地」、不升级；三版本号仍 24、golden hash 不变

### Requirement: 技能语义注册表与多等级数值消费

系统 SHALL 提供按四字符 code 分派键的技能语义注册表（引擎自研逻辑代码，ADR 0001 2026-12-26 复核记录口径），并让效果链消费运行时由本机导出表注入的多等级数值真值；相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` 与 `S3` / `S4` 为需求源。

#### Scenario: 语义码与注册表一致

- **WHEN** 以 `code_id("XXXX")` 编译期 FNV 生成注册表键，`definition_id("code:<code>")` 在 app 层派生语义码
- **THEN** 两者逐字一致；`semantics_by_code()` 按语义码返回动作组合与数值槽位；注册表按 code 稳定序、不进运行时 IO（验证见 `tasks.md` 2.2）

#### Scenario: 效果链消费多等级真值

- **WHEN** `resolve_effects()` 经 `semantic_effects()` 查表，`EffectDef.amount` 取 `AbilityLevelDef.data[value_slot]`、`duration_frames` 取等级持续，召唤类携 `UnitID` 派生键
- **THEN** 效果链携带真实数值而非恒 0；`SummonUnit` 分支按该键查 `FrozenDefinitions.units()` 生成实体、未登记回落合成常量；零新增权威运行态字段、三版本号仍 24、golden hash 不变（ADR 0002，验证见 `tasks.md` 2.3）

#### Scenario: 不冒充逐项对齐或人工验收

- **WHEN** 核对注册表覆盖（157 / 216 个 handler code）、数值槽位（统一 DataA）、等级（首级）与逐 code 条件逻辑
- **THEN** 差距如实登记为后续独立 change 范围；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」，真窗口 8.x 人工清单与 CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过（附录三态判定 / §14 第 5 条）

### Requirement: 全量语义注册表与逐等级数值槽位

系统 SHALL 按 `openwar3` `SPELL_HANDLERS` 的 code 键全量提供语义注册表，按上游 `d(lvl, i)` 索引细分数值槽位，并让效果链按施法者已学等级消费 `AbilityLevelDef` 真值；相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` 与 `S3` / `S4` 为需求源。

#### Scenario: 注册表全量且槽位可核

- **WHEN** 只读抽取 `openwar3/src/sim/spells.ts:1814` 的 `SPELL_HANDLERS` 全部 code 键，按 handler body 动作集合与首次 `d(lvl, i)` 索引生成 Rust 常量表
- **THEN** 表含 216 个唯一 code 键、按 code 稳定排序；`value_slot` 分布覆盖上游 0–5 索引且非 0 槽位条目与上游 `d()` 索引一致；`code_id()` 与 `definition_id("code:<code>")` 逐字一致（验证见 `tasks.md` 1.2 / 2.2）

#### Scenario: 效果链按已学等级消费真值

- **WHEN** `resolve_effects()` 按 `(caster, ability)` 从 `WorldGameplayState.abilities.ability_levels` 取已学等级，换算索引并钳到 `def.levels` 范围后传给 `semantic_effects()`
- **THEN** `EffectDef.amount` 取 `levels[index].data[value_slot]`、`duration_frames` 取该等级持续；`EntityId::NONE` / 未学 / 无等级真值回落首级且既有字节链不变；零新增权威运行态字段、三版本号仍 24、golden hash 不变（ADR 0002，验证见 `tasks.md` 2.3）

#### Scenario: 不冒充逐 code 语义对齐

- **WHEN** 核对「首次 `d(lvl,i)` 索引」与逐 code 条件逻辑 / `AbilityMetaData` 字段语义 / AI 施法决策的关系
- **THEN** 如实登记为后续独立 change 范围；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」，真窗口 8.x 人工清单与 CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过（附录三态判定 / §14 第 5 条）

### Requirement: 固定提交锚与技能语义表真值一致性

系统 SHALL 让技能语义注册表与全部考古锚对 `openwar3` 固定提交 `f66d2830` 逐条可复核，并对等级索引越界作显式钳位；相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` 与 `S3` / `S4` 为需求源，1.0 范围 S1–S6 不变。

#### Scenario: 表与锚按固定提交逐条可核

- **WHEN** 用 `git show f66d2830:src/sim/spells.ts` 重抽取 `SPELL_HANDLERS`（`:1696`）的 code 键与 handler body 首次 `d(lvl, i)`（助手 `:870`）索引
- **THEN** 表含 213 个唯一真 code 键、不含 `kind` / `opts` / `rank` 等对象字段伪键，按 code 稳定排序；`value_slot` 分布与固定提交 `d()` 索引一致（40 个非 0）；`code_id()` 与 `definition_id("code:<code>")` 逐字一致；全部文档锚为固定提交实测行号（验证见 `tasks.md` 1.2 / 2.2）

#### Scenario: 等级索引越界显式钳位

- **WHEN** `semantic_effects(def, level_index)` 收到超出 `def.levels` 范围的索引
- **THEN** 钳到末级并消费该等级真值，MUST NOT 静默返回零值效果链；`def.levels` 为空时返回空序列；零新增权威运行态字段、三版本号仍 24、golden hash 不变（ADR 0002，验证见 `tasks.md` 2.3）

#### Scenario: 不冒充内容身份校验已覆盖

- **WHEN** 核对静态 `ABILITY_SEMANTICS` 与 `compute_defs_hash` / `content_hash` 的关系
- **THEN** 如实登记「静态表不进定义哈希、两端静态表不同无法由内容身份校验显式拒绝」为已知限制，不冒充 ADR 0004 已覆盖；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」，真窗口 8.x 人工清单与 CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过（附录三态判定 / §14 第 5 条）

### Requirement: 逐 code 条件逻辑与 `useSpecific` 字段语义

系统 SHALL 把 `Units/AbilityMetaData.slk` 的 `useSpecific` / `notSpecific` / `field` / `data` / `displayName` 字段语义接到定义层内容身份校验，并据此按稳定 code 规则消费逐等级真值，产生半额 / 极性反转 / 多波 / 弹射衰减四类条件效果；相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` 与 `S3` / `S4` 为需求源，1.0 范围 S1–S6 不变。全部数值 MUST 运行时读玩家本机合法导出表、不冻结进编译期默认常量（ADR 0004），条件结算 MUST 为 30 Hz 整数帧下的 `SimFixed` Q47.16 整数运算、不引入 `f64` / 墙钟 / 独立随机源（ADR 0002）。

#### Scenario: `useSpecific` 归属判定与数据槽位派生

- **WHEN** 内容层解析 `Units/AbilityMetaData.yaml` 的元数据行，按 `useSpecific` 逗号表（小写、滤空与 `_`）与 `notSpecific` 判定一个四字符字段 ID 是否属于某 base code / alias，并按 `field` 与 `data`（1–9）路由到 `DataA..I` 槽位
- **THEN** `useSpecific` 非空且不含目标技能时该字段不归属、`notSpecific` 命中时不归属、两列皆空时适用全部技能；派生的 `(语义码, 槽位) → displayName` FNV 标签按稳定键序注入 `FrozenDefinitions` 且仅在非空时追加进 `compute_defs_hash()`；缺表 / 解析失败显式上报、合成夹具与既有 `defs_hash` 逐字节不变（ADR 0001 路径 A / ADR 0004，验证见 `tasks.md` 1.1 / 2.1）

#### Scenario: 半额与极性反转按目标分类结算（R6 / R7.6）

- **WHEN** 极性类技能对目标施放，目标侧由既有权威单位的 `owner` 与定义层 `FactionUnitRole.is_undead`（`UnitBalance.type` 分类词派生）得出友方 / 敌对 / 亡灵三态
- **THEN** 友方非亡灵（或反向技能的友方亡灵）得到全额 `Heal`、敌方亡灵（或反向技能的敌方非亡灵）得到 `amount / 2` 的 `Damage`、其余组合不产生该效果；`amount` 取已学等级 `DataA`；半额用整数除法向零截断，退化态（缺极性判定 / 缺亡灵分类 / 缺 MetaData 槽位）回落既有语义效果链、不静默造伤（验证见 `tasks.md` 2.2 / 3.1）

#### Scenario: 多波与弹射衰减按等级真值产出（R6 / R7.6）

- **WHEN** 波次类技能读 `DataA` 波数、`Cast` 波间隔帧与 `DataB` 每波伤害；弹射类技能读 `DataB` 目标数与 `DataC` 衰减（Q47.16 raw）
- **THEN** 效果链按稳定顺序追加逐波 / 逐跳的 `EffectDef`，弹射第 `i` 跳金额为 `base * (1 - decay)^i`（`SimFixed` 定点乘幂、整数截断），MUST NOT 用 `Math.pow` 或浮点；波数 / 跳数按既有代码规模与确定性预算钳位；缺 MetaData 槽位声明时规则不激活、既有字节链逐字节不变（ADR 0002，验证见 `tasks.md` 2.3 / 3.1）

#### Scenario: 确定性契约与不冒充人工验收

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进含条件效果的施法帧，并核对三版本号 / golden hash / 真窗口清单
- **THEN** 零新增权威运行态字段、不改状态哈希参与字段集合 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 恢复、三版本号仍 24，golden hash 按新实现复核；双实例逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致（ADR 0002）；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过，CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」（附录三态判定 / §14 第 5 条）

### Requirement: 全量逐 code 动作 × 槽位语义与真值结算

系统 SHALL 让技能语义注册表覆盖 `openwar3` 固定提交 `f66d2830` 的 213 个真 code 键的逐 code 动作 × 数值槽位语义，并让效果链与扩展原语消费这些槽位的运行时本机导出真值；相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` 与 `S3` / `S4` 为需求源，1.0 范围 S1–S6 不变。全部数值 MUST 运行时读玩家本机合法导出表、不冻结进编译期默认常量（ADR 0004），结算 MUST 为 30 Hz 整数帧下的 `i64` / `SimFixed` Q47.16 整数运算、不引入 `f64` / 墙钟 / 独立随机源（ADR 0002）。

#### Scenario: 逐 code 动作 × 槽位表按固定提交可核

- **WHEN** 用 `git show f66d2830:src/sim/spells.ts` 按 code 键切块（现有 213 个真 code 键为白名单、排除 `kind` / `opts` / `rank` 伪键），展开共享 handler 函数体，抽取 `d(lvl, i)` 槽位与邻近 `api.*` 动作
- **THEN** 生成按 `(code, slot)` 稳定序的 `ActionSlot { kind, slot }` 表，槽位索引 0–8 对应 `DataA..I`（与 `objectData.ts:1005` 的 1–9 减 1 同口径）；`code_id()` 与 `definition_id("code:<code>")` 逐字一致；表只登记分派键与槽位、不登记任何数值真值（验证见 `tasks.md` 1.1 / 2.1）

#### Scenario: 效果链按表与 MetaData 槽位声明消费真值（R6 / R7.6）

- **WHEN** 对已登记 code 施法，且 `FrozenDefinitions::ability_meta_slots`（`useSpecific` 派生）声明该 `(code, slot)`、C10 六条精确条件规则未命中
- **THEN** 效果链为每个声明槽位追加 `EffectDef { kind, amount: level.data[slot], duration_frames }`，不同槽位取各自真值、MUST NOT 全链共用一个 `value_slot`；未登记 code / 缺表 / 合成夹具逐字节回落 C9 语义效果链；C10 条件规则优先且不被覆写（验证见 `tasks.md` 2.2 / 3.1）

#### Scenario: 扩展原语真值结算与确定性契约（R6 / ADR 0002）

- **WHEN** `Wave` 等扩展原语经既有 `apply_extended_ability_effect()` 消费点结算，并以同源冻结定义与命令帧流构造两台对局推进施法帧
- **THEN** `Wave` 伤害取 `effect.amount.max(0)` 而非合成常量，其余既有原语真值消费点逐字节不变；零新增权威运行态字段、不改状态哈希参与字段集合 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 恢复、三版本号仍 24，golden hash 按新实现复核；双实例逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致（验证见 `tasks.md` 3.2 / 5.1）

#### Scenario: 不冒充逐项对齐或人工验收（§14 第 5 条）

- **WHEN** 核对静态可抽取覆盖与真窗口清单
- **THEN** 如实登记「共享 helper / 运行时 `ctx` / `SpellApi` 状态依赖的 handler 语义不可静态抽取」为已知限制，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过

### Requirement: MetaData 槽位声明驱动的全量真值消费与链式弹射结算

系统 SHALL 让技能效果链消费 `useSpecific` 派生的定义层槽位声明所覆盖的全部 Data 槽位真值，并让链式弹射原语结算效果链携带的逐跳真值；相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` 与 `S3` / `S4` 为需求源，1.0 范围 S1–S6 不变。全部数值 MUST 运行时读玩家本机合法导出表、不冻结进编译期默认常量（ADR 0004），结算 MUST 为 30 Hz 整数帧下的 `i64` / `SimFixed` Q47.16 整数运算、不引入 `f64` / 墙钟 / 独立随机源（ADR 0002）。

#### Scenario: 声明槽位逐个消费真值（R6 / R7.6）

- **WHEN** 对已登记 code 施法、C10 六条精确规则未命中，且 `FrozenDefinitions::ability_meta_slots()`（`useSpecific` 派生）为该语义码声明了若干 `(code, slot)`
- **THEN** `code_slot_effects()` 按稳定键序为每个声明槽位追加一条 `EffectDef`；`kind` 优先取 C11 静态表 `ActionSlot.kind`，无静态配对时按 C9 `ABILITY_SEMANTICS.kinds` 顺序分配（缺失回落 `BuffStat`）；`amount` 取 `level.data[slot]`、`duration_frames` 取等级持续；C10 规则存在但槽位声明不全时 MUST 回落 C9 基础链、不落到全量表（验证见 `tasks.md` 2.2 / 3.1）

#### Scenario: 链式弹射真值与确定性契约（R6 / ADR 0002）

- **WHEN** `ChainBounce` 原语经既有 `apply_ability_effect()` 消费点结算，并以同源冻结定义与命令帧流构造两台对局推进含弹射效果的施法帧
- **THEN** 伤害取 `effect.amount.max(0)` 而非 `constants.chain_damage` 合成常量，C10 `Chain` 规则的逐跳定点衰减金额真正生效；零新增权威运行态字段、不改状态哈希参与字段集合 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 恢复、三版本号仍 24，golden hash 按新实现复核；双实例逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致（验证见 `tasks.md` 3.2 / 5.1）

#### Scenario: 中性夹具与不冒充人工验收（§14 第 5 条）

- **WHEN** 无 MetaData 槽位声明 / 合成夹具推进，并核对静态可抽取覆盖与真窗口清单
- **THEN** 效果链逐字节回落 C9 语义效果链；如实登记「共享 helper / 运行时 `ctx` / `SpellApi` 状态依赖的 handler 语义不可静态抽取」与「静态表不进 `compute_defs_hash`（C9 先例）」为已知限制，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过

### Requirement: 区域/多波真值与目标允许判据

系统 SHALL 用 Rust 承接运行时区域 / 多波真值（`lvl.area` / `range_raw` / `waveSchedule` 口径）与目标允许（`admits` / `allows`）判据：在 `apply_ability_effects()` 与 `Zone` / `AreaDamage` / `Wave` 的 beneficiaries 过滤处统一消费由 `targs_mask`、既有单位分类与 `owner` 派生的判据。相关 ADR：0001/0002/0003/0004/0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4` 为需求源，S1–S6 不变。数值 MUST 运行时读本机合法导出表（ADR 0004）；结算 MUST 为 30 Hz 整数帧 `i64` / `SimFixed` Q47.16，零新增权威运行态字段、四处同步不变、三版本号仍 24（ADR 0002）。

#### Scenario: 区域半径与多波调度承接（R6 / R7.6 / R5.3）

- **WHEN** 对已登记 code 施法、等级定义携带 `area_raw` / `range_raw` / `cast_frames` / `data[slot]` 真值，效果链进入 `Zone` / `Wave` 原语（上游 `waveSchedule(lvl) = { waves: d(lvl,0,6), interval: max(0, lvl.castTime) }`、`waveField` 的 `area: lvl.area`、`WAVE_FIELDS={AHbz,ANrf}`、`tickSpellFields` / `landWave` 调度形状）
- **THEN** 区域半径 MUST 由 `level.area_raw`（不可用时 `range_raw` / `constants.point_radius_raw` 中性回落）写入既有 `ZoneState.radius_raw`；波数与波间隔 MUST 按 `waveSchedule` 口径折 30 Hz 整数帧，用既有 `EffectDef.duration_frames`、`ZoneState.remaining` 与 `beneficiaries` 表达，波次金额 MUST 取 `level.data[slot]` 真值；C10 `ConditionalRule::Wave` SHALL 改用该 waveSchedule 口径；整数帧换算与 `SimFixed` Q47.16 定点运算 MUST NOT 引入 `f64` / 秒制 / 独立随机源（验证见 `tasks.md` 2.1 / 2.2 / 2.3）

#### Scenario: 目标允许判据统一消费（R1.2 / R5.3 / R7.6）

- **WHEN** `apply_ability_effects()`（`crates/w3-core/src/sim_match_combat.rs:988` 起）与 `Zone` / `AreaDamage` / `Wave` 的 beneficiaries 过滤按 `targs_mask` 选取候选目标
- **THEN** 系统 SHALL 用与 `crates/w3-content/src/definitions.rs:1675-1692` 同口径 FNV-1a 64 位折叠的**编译期词面稳定位表**派生「air / ground / structure / organic / hero / ancient 与 self / friend / allies / enemy」位判定的纯函数，并结合既有 `FactionUnitRole { is_building, uprootable, is_worker, is_undead, slot }` 与既有权威单位 `owner` 派生 `admits` / `allows`；两处消费 MUST 使用同一判据、不新增定义层表、不新增权威运行态字段、不改 `compute_defs_hash` 布局；`targs_mask` 有碰撞、不可按词反查 MUST 登记 `[取舍]`；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 因目标允许判据获得 `Move` 命令资格，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1 特别校验；验证见 `tasks.md` 3.1 / 3.2）

#### Scenario: 静态规则组与确定性契约（R6 / R12.2 / R12.4 / ADR 0002）

- **WHEN** 按 `def.code` 分支与共享 handler 形状追加「区域 / 波次 / 目标允许」规则组（按 `code_id` 稳定序的编译期静态表，复用 `CODE_ACTION_SLOTS` / `ABILITY_SEMANTICS` / `CONDITIONAL_RULES`），并以同源冻结定义与命令帧流构造两台对局推进区域 / 多波施法帧
- **THEN** 只承接既有定义层真值可表达的部分，MUST NOT 复制 TS 源文件 / 做 `war3map.w3a` 覆盖 / 引 JASS VM / 升级 `EffectKind` 或 proto 变体；静态表按 C9 先例不进 `compute_defs_hash` 并登记为已知限制；两端重算逐帧 `compute_state_hash()` 与 `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`first_difference()` 为 `None`（ADR 0005 canonical 线格式不变），golden hash `0xaf2ac97d2437a5dc` 按新实现两次实跑复核，三版本号仍 24（验证见 `tasks.md` 4.1 / 4.2 / 5.1）

#### Scenario: 中性夹具与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 无 MetaData 槽位 / 合成 fixture 推进，并核对静态可抽取覆盖与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C12 链；如实登记「静态表不进 `compute_defs_hash`（C9 先例）」「同 base code 多 alias 覆盖需后续按 alias 细分」「共享 helper / 运行时 `ctx` / `SpellApi` 状态依赖的 handler 语义不可静态抽取」为已知限制，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过

### Requirement: 目标格式语义词规范词表与无碰撞目标允许判据

系统 SHALL 用「lowercase + 别名归一 + 去重后按规范词稳定位索引折叠」取代 FNV-1a 词哈希生成 `targs_mask`，并 SHALL 令 `w3-content` 与 `w3-core` 共用同一规范词表同序的稳定位，使 KIND / ALLEGIANCE 目标允许判据无跨类别碰撞、词面全集可归一；系统 MUST 补齐成对词 / 排除词 / ALLOW-list / allegiance 判据并给出跨类别反例元断言。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4` 为需求源。零新增权威运行态字段 → 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 24）字段集合不变、四处同步与三版本号 24 不变（ADR 0002）；数值真值 MUST 运行时读取、不冻结进编译期默认常量（ADR 0004）。

#### Scenario: 规范词表与别名归一（R6 / R5.3 / R7.6 / ADR 0004）

- **WHEN** `crates/w3-content/src/definitions.rs` 的 `targs_mask()` 处理本机合法导出 `targs1..4` 列词面（本机 27 个不同词面，含 `vuln` / `invu` / `aliv` / `debr` / `terr` / 大写词面与长 / 短别名）
- **THEN** `targs_mask()` SHALL 先 lowercase、经编译期 `TARGS_ALIASES` 归一到 `TARGS_CANON_WORDS` 规范词、去重后按该词表字母序稳定位索引折叠 `1 << index`（≤64 词、无碰撞、可反查），MUST NOT 再用 FNV-1a 词哈希折叠、MUST NOT 保留运行时明文词表；`parse_ability_behaviors` 的 `BEHAVIOR_BIT_POINT_TARGET`（`row.range != 0 || row.targs_mask != 0`）、`w3-app/src/inject.rs:232` 注入链与 `w3-app/tests/ability_catalog_injection.rs:224` 的 `assert_ne!(..., 0)` 口径不变；稳定词表 / 别名表属编译期静态表、按 C9 先例不进 `compute_defs_hash`（已知限制）；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: 判据补齐与跨类别碰撞消除（R1.2 / R5.3 / R7.6 / ADR 0002）

- **WHEN** `crates/w3-core/src/ability_targeting.rs` 的 `targs_word_bit()` 派生位、`admits` / `allows` 在两消费点（链入口 / beneficiaries）按 `targs_mask` 选取候选目标，掩码含 `self` / `allies` / `friend` / `nonancient` / `mech` 等真值
- **THEN** `TARGS_WORD_BITS` SHALL 与 content **同一规范词表同序**、`targs_word_bit()` SHALL 查表返回稳定位、MUST NOT 再按 FNV 折叠；`admits` SHALL 补齐成对词（`hero,nonhero` / `ancient,nonancient` / `nonsapper,sapper` 不限制）、排除词（`nonancient` / `nonsapper`）、`organic` 与 `mechanical` 互斥、`structure` 单独正判、`air|ground|structure` ALLOW-list；`allows` SHALL 补齐 `friend=friend|player|allies`、无 allegiance 词放行、caster 特判（`self` 或 `friend` / `player` 才命中 caster）、`notself` 排除 caster、`player` 单独仅己方、敌对需 `enemy`、`neutral` 与 `neutralPassive` 最近判据 [取舍]；`self` 位 MUST NOT 触发 `Air`、`allies` 位 MUST NOT 触发 `Structure`，5 组跨类别碰撞 MUST 全部消除；`mask == 0` 恒放行、中性夹具逐字节回落 C13 链、两消费点同源单一 helper 不变；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 因本判据获得 `Move` 命令资格，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4 特别校验）；验证见 `tasks.md` 3.1 / 3.2 / 4.2。

#### Scenario: 跨类别反例元断言与词面全集回归（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 专项回归逐一注入 5 组历史碰撞位（bit55 `air`/`self`、bit63 `allies`/`stru`、bit44 `mech`/`nonhero`/`notself`、bit13 `friend`/`neut`、bit0 `nonancient`/`player`）并核规范词表与别名归一、词面全集覆盖、`defs_hash` 内容身份
- **THEN** 每组 MUST 有「注入 A 类位不触发 B 类判据」的测试内反例元断言（让旧 FNV 实现必失败、新实现必通过）；规范词表 SHALL 与 `w3-content` 逐词稳定位一致，别名归一 SHALL 覆盖大小写 / 长别名 / 短别名，词面全集 SHALL 覆盖 `vuln` / `invu` / `aliv` / `debr` / `terr` / `ward` / `tree` / `dead` 等；`defs_hash` SHALL 随 `targs_mask` 规范值变化而变（ADR 0004 内容身份），双实例逐帧 `compute_state_hash()` 与 `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`first_difference()` 为 `None`；形态① MUST 同时含「测试内反例元断言」与「刻意改坏被测代码 A-B 验红」双证据（`CODEBUDDY.md §5`）；验证见 `tasks.md` 4.1 / 4.2 / 5.2。

#### Scenario: 内容身份与确定性契约（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** `compute_defs_hash`（`crates/w3-core/src/gameplay.rs:553-571`）编码等级定义，并以同源冻结定义与命令帧流构造两台对局推进目标允许 / 区域施法帧
- **THEN** `write_u64(level.targs_mask)` 布局 MUST 不变，但注入值由规范词表稳定位派生变化 → `defs_hash` / `content_hash` / golden hash SHALL 按新实现两次实跑**如实重取**，MUST NOT 沿用 C13 的 `0xaf2ac97d2437a5dc`、MUST NOT 声称逐字节不变（C2 先例）；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24、不 bump，`compute_state_hash` / 快照 / `first_difference()` / 恢复四处同步不变，ADR 0005 canonical 线格式与快照形状不变；稳定词表 / 别名表属编译期静态表、按 C9 先例不进 `compute_defs_hash` 并登记为已知限制；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`（`tests/determinism.rs` 全绿）；验证见 `tasks.md` 5.1 / 5.2。

#### Scenario: 中性夹具与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 无 MetaData 槽位 / 合成 fixture 推进，并核对规范词表覆盖与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C13 链；如实登记「稳定词表 / 别名表按 C9 先例不进 `compute_defs_hash`」「`neutral` / `neutralPassive` 最近判据」「`world.ts:23116` 上游自建 Set 绕过别名属其自身不一致、本项目禁第二套口径」为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 6.1 / 6.3。

### Requirement: 波次字段真值消费与均分结算

系统 SHALL 用编译期 `WaveField` 纯函数消费 `waveField` 的 DataB / DataD / DataF 槽位真值，并在 `BehaviorKind::Wave` / `AreaDamage` / `Zone` 结算点按 `ZoneState.beneficiaries` 数用 Q47.16 整数除法均分 `maxDamagePerWave`、仅对建筑定点乘施加 `buildingReduction`；逐帧调度 MUST 用 30 Hz 整数帧表达。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则见 `WC3-MELEE-RULES.md` 的 `R6` / `R5.3` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`。零新增权威运行态字段 → 状态哈希与 `SNAPSHOT_VERSION` 快照（当前 24）、四处同步与三版本号 24 不变。

#### Scenario: `waveField` 槽位真值消费（R6 / R5.3 / R7.6 / ADR 0004）

- **WHEN** 在 `crates/w3-core/src/ability_targeting.rs`（或新模块）以既有等级真值调用 `wave_field(level) -> WaveField`，且本机合法导出表已注入 DataB–F 槽位
- **THEN** `WaveField` SHALL 只由编译期结构与既有字段派生：波数 / 波间隔取 `wave_schedule()`（30 Hz 整数帧）、每波伤害取 `data[1]`（DataB）、`building_reduction` 取 `data_fixed[3]`（DataD 的 Q47.16 raw）、`max_damage_per_wave` 取 `data[5]`（DataF）、区域半径取 `area_raw`（已有 `zone_radius_raw()` 的 `area_raw > 0` 优先口径）；MUST NOT 新增权威运行态字段 / 定义层表 / 运行时明文槽位表；C10 `ConditionalRule::Wave` / C13 `wave_schedule()` 的 `Wave` 效果链金额 SHALL 改为消费 `data[1]` 真值（现为 `level.data[1]`，核对后如有差异如实登记）；`artPerWave` / `dot.dps` / `SHARD_GAP=0.05` / `SHARD_FALL=0.8` 秒制与表现字段属固有盲区、MUST NOT 承接、如实登记 [取舍]；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: `landWave` 均分与 `buildingReduction` 结算（R1.2 / R5.3 / R12.2 / ADR 0002）

- **WHEN** `crates/w3-core/src/sim_match_combat.rs` 的 `BehaviorKind::Wave` / `AreaDamage` / `Zone` 结算点取得效果链金额、等级真值与既有 `ZoneState.beneficiaries`
- **THEN** 当 `max_damage_per_wave > 0` 且 `beneficiaries 数 × 每波伤害 > max_damage_per_wave` 时，系统 SHALL 用 `SimFixed` Q47.16 整数除法把 `max_damage_per_wave` 按稳定 `EntityId` 序的 beneficiaries 数均分（`each = maxDamage / hit.length`），否则回落每波伤害；`building_reduction` SHALL 以定点乘仅施加于 `FactionUnitRole.is_building` 目标，非建筑目标伤害不受该乘子影响；无 `maxDamage` 声明 / 缺表 / 无 MetaData 槽位 / 合成 fixture 时 SHALL 逐字节回落 `effect.amount.max(0)`（C11/C12 口径）的 C14 链；新增逻辑 MUST 放在文件级 helper / 新模块，`sim_match_combat.rs::apply_ability_effect`（已收口到 196 行）MUST NOT 推过 `check_code_budget.py` 单函数 200 行；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 因本结算获得 `Move` 命令资格，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4 特别校验）；验证见 `tasks.md` 3.1 / 3.2 / 4.2。

#### Scenario: 逐帧波次调度的整数帧表达（R12.2 / R12.4 / ADR 0002）

- **WHEN** 多波效果链按帧推进，需要表达上游 `tickSpellFields`（`world.ts:23368-23449`）的逐帧 `timer-=dt` / `done++`
- **THEN** 系统 SHALL 用既有 `EffectDef.duration_frames`（30 Hz 整数帧）与 `ZoneState.remaining` 表达波间隔与剩余波次，波数 / 间隔 SHALL 与 `wave_schedule()` 同源；MUST NOT 引入 `tick(dt)` 浮点秒制 / `f64` / 墙钟 / 独立随机源 / 新权威字段；波数钳到既有引擎预算、间隔 `max(1)` 保底属 [取舍] 并如实登记；验证见 `tasks.md` 2.3 / 3.2 / 4.1。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** `crates/w3-core/tests/ability_wave_field_settlement.rs` 的专项回归（≥8 项）逐项核 DataB / DataD / DataF 真值消费、按 beneficiaries 数 Q47.16 均分、建筑减伤仅作用建筑、波数 / 间隔整数帧、区域半径真值、缺表 / 中性夹具逐字节回落 C14 链
- **THEN** 均分与减伤 MUST 有「测试内构造反例 + 元断言防退化」（让旧实现必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏 `wave_field()` / 均分 helper / 建筑判定得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`first_difference()` 为 `None`、`EffectKind` 码表（C2 码 0–20）与三版本号仍 24、golden hash 两次实跑一致；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.1 / 4.2 / 5.2。

#### Scenario: 确定性契约与内容身份（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** `compute_defs_hash`（`crates/w3-core/src/gameplay.rs:553-571`）编码等级定义，并以同源冻结定义与命令帧流构造两台对局推进波次结算帧
- **THEN** `write_u64(level.targs_mask)` / `write_i64(level.data[*])` / `write_i64(level.data_fixed[*])` 布局 MUST 不变，`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24、不 bump，`compute_state_hash` / 快照 / `first_difference()` / 恢复四处同步不变，ADR 0005 canonical 线格式与快照形状不变；本批 SHALL 沿用 C14 重取后的新 golden hash 值两次实跑复核，若本批实现导致 `defs_hash` 再变化则 SHALL 再次如实重取、MUST NOT 冒充逐字节不变；编译期 `WaveField` 结构属编译期静态表、按 C9 先例不进 `compute_defs_hash` 并登记为已知限制；验证见 `tasks.md` 5.1 / 5.2。

#### Scenario: 中性夹具与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 无 MetaData 槽位 / 合成 fixture 推进，并核对固有盲区登记与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C14 链；如实登记 `artPerWave` / `dot` / `stun` / `halfRing` / `pctOfMax` / `spellTypeMult` / `Math.hypot` / `api.rng()` / `WaveImpact` 对象展开、`SpellApi` 状态依赖、编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 6.1 / 6.3。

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

### Requirement: 逐帧波次调度真值闭环与槽位口径统一

系统 SHALL 由既有等级真值派生 `ChainState` 的波次预算、以 30 Hz 整数帧整除关系闭环逐帧调度，并把 `EffectKind::Wave` 的槽位金额与 `wave_field()` 的 DataB 口径统一到单一派生源；缺表 / 中性夹具 MUST 逐字节回落 C16 链。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则见 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`。零新增权威运行态字段，故不涉及新增状态进入哈希与快照的声明；`SNAPSHOT_VERSION` 定义的快照（当前 24）、四处同步与三版本号 24 不变。

#### Scenario: `ChainState` 波次预算真值驱动（R6 / R7.6 / R5.3 / ADR 0004）

- **WHEN** `BehaviorKind::Wave` / `BehaviorKind::ChainBounce` 在 `crates/w3-core/src/sim_match_combat.rs` 插入 `ChainState`
- **THEN** 系统 SHALL 由 `crates/w3-core/src/ability_wave_field.rs::wave_field(level)` 的 `waves` / `interval_frames`、`wave_schedule()`、`EffectDef.duration_frames` 与 C10 `Chain` 规则的真值派生 `bounces` / `remaining`，MUST NOT 再以 `constants.chain_bounces.max(1)` / `constants.zone_frames.max(1)` 合成常量作预算；无真值 / 缺表 / 合成 fixture SHALL 逐字节回落 C16 链；`ChainState` 结构 / `AbilitySystemState` / `compute_state_hash` / 快照 / `first_difference()` / 恢复四处同步 MUST 一律不动、零新增权威运行态字段；数值真值运行时读本机合法导出表、MUST NOT 冻结进编译期默认常量；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: 30 Hz 逐帧调度闭环与稳定 `EntityId` 序（R6 / R1.2 / R12.2 / ADR 0002）

- **WHEN** `crates/w3-core/src/sim_match_state.rs` 逐帧递减 `chains.remaining` 且 `crates/w3-core/src/sim_match_items_faction.rs::advance_faction_mechanics_abilities` 处理链式扣血
- **THEN** 系统 SHALL 按 `ChainState.bounces` / `remaining` 的 30 Hz 整数帧整除关系判定「该帧是否为一波 / 一跳」，逐帧波次 MUST ≤ 预算且维持稳定 `EntityId` 序；命中时 SHALL 用 `chain.ability` 查 `FrozenDefinitions.abilities()` 的 `levels` 与 `wave_field()` 派生每跳金额，无真值 MUST 回落 `combat.chain_bounce_damage_per_tick` 常量、中性夹具逐字节回落 C16 链；`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变、不新增帧阶段 / 权威字段 / 独立随机源；上游 `tickSpellFields` 的 `timer` / `done` 形状 SHALL 用既有整数帧表达、MUST NOT 引 `tick(dt)` 浮点秒制或 `f64` 除法；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4 特别校验）；验证见 `tasks.md` 3.1 / 3.2 / 4.2。

#### Scenario: 槽位真值口径统一与区分性专项断言（R6 / R7.6 / R12.2 / ADR 0001）

- **WHEN** `crates/w3-core/src/ability_conditional.rs::code_slot_effects()` 为 `EffectKind::Wave` 取槽位金额，且激活态经 `wave_field()` 以 `level.data[1]`（DataB）均分结算
- **THEN** 两处 MUST 统一到单一派生源（登记 **DataB 优先 [取舍]**，或按 `CODE_ACTION_SLOTS` 的 `ActionSlot.slot` 与 `wave_field` 同源派生），MUST NOT 两处各读不同槽位造成静默分叉；专项 SHALL 含区分性断言（令 `data[1] != data[2]` 证明激活态走 DataB）；MUST NOT 复制 TypeScript 源文件 / 引入依赖或子模块 / 升级 `EffectKind` 或 proto 变体 / 把槽位真值冻结进编译期默认常量（ADR 0004）；新增逻辑 SHALL 放文件级 helper / 新模块以守 `check_code_budget.py`（`apply_ability_effect` 仍 196 行、`apply_extended_ability_effect` 等既存函数不得推过 200）；验证见 `tasks.md` 4.1 / 4.3。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-core/tests/ability_wave_frame_scheduling.rs`（≥8 项）逐项核 `ChainState.bounces` / `remaining` 真值驱动、逐帧波次 ≤ 预算且稳定 `EntityId` 序、每跳金额按 `wave_field` 真值、`combat.chain_bounce_damage_per_tick` 中性回落、缺表 / 合成 fixture 逐字节回落 C16 链
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让旧常量预算实现、恒常量扣血实现与两处各读不同槽位实现必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`「## 验证记录」）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`first_difference()` 为 `None`、`EffectKind` 码表（C2 码 0–20）与三版本号仍 24、golden hash 两次实跑一致；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.3 / 5.2。

#### Scenario: 确定性契约与内容身份（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进逐帧波次调度
- **THEN** `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()` / 恢复四处同步 MUST 不变，三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24、不 bump；`compute_defs_hash` 布局 MUST 不变，`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动、ADR 0005 canonical 线格式与快照形状不变；golden hash SHALL 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C16「按新实现两次实跑复核同值」口径），MUST NOT 沿用旧值或冒充逐字节不变 / 已换值；编译期静态表按 C9 先例不进 `compute_defs_hash` 并登记为已知限制；验证见 `tasks.md` 5.1 / 5.2。

#### Scenario: 中性夹具与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对固有盲区登记与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C16 链；如实登记 `SpellApi` 运行时 `ctx` / `WaveImpact` 对象展开 / art / `dot` / `stun` / `halfRing` / `pctOfMax` / `spellTypeMult` / `api.rng()` / 编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 6.1 / 6.3。

### Requirement: `SpellApi` 逐 code 原语规则组与两处边界收口

系统 SHALL 收口两处边界（declared 门控回落 C16 的 `level.data[slot]` 口径、饱和触顶 `u32::MAX` 纯整数命中首帧），并 SHALL 按 `code_id` 稳定序维护编译期 `SPELLAPI_PRIMITIVE_RULES` 规则组，在既有追加点按 `def.semantic_code` 查表把 5 类 `SpellApi` 动作 code 映射为既有 `EffectKind` 原语并附加 `EffectDef`；缺表 / 未登记 code / 合成 fixture MUST 逐字节回落 C17 链。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则见 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`。零新增权威运行态字段，故不涉及新增状态进入哈希与快照的声明；`SNAPSHOT_VERSION` 定义的快照（当前 24）、四处同步与三版本号 24 不变。

#### Scenario: declared 门控回落与饱和触顶首帧命中（R6 / R7.6 / R5.3 / ADR 0002）

- **WHEN** `crates/w3-core/src/ability_conditional.rs::wave_slot_amount()` 取 `EffectKind::Wave` 的槽位金额且 `crates/w3-core/src/ability_wave_field.rs::wave_chain_field()` 的 declared 门控（`data[0]` / `data[1]` / `cast_frames` 三者均为 0）未激活，或 `wave_chain_frames()` 的 `saturating_mul` 令 `remaining` 触顶 `u32::MAX`
- **THEN** 系统 SHALL 令 Wave 段金额逐字节回落 C16 的 `level.data[slot]` 口径（`data[2]≠0` 的定义层夹具不再静默变 0）并登记 [取舍]，且 `is_wave_frame()` SHALL 仍能命中首帧（例如 `remaining / bounces` 的 u64 整除等价式或显式首帧条件，MUST NOT 引 `f64` / 浮点 / 除零）；二者只在定义层真值 / 极端边界激活，中性夹具 MUST 逐字节回落 C17 链；数值真值运行时读本机合法导出表、MUST NOT 冻结进编译期默认常量（ADR 0004）；专项 SHALL 含 `data[2]≠0` 区分性反例与饱和首帧命中断言；验证见 `tasks.md` 2.1 / 2.2 / 4.2。

#### Scenario: 逐 code 原语规则组与既有追加点（R6 / R7.6 / R5.3 / ADR 0001 / ADR 0004）

- **WHEN** 在 `crates/w3-core/src/ability_targeting.rs`（或新模块）追加 `SPELLAPI_PRIMITIVE_RULES` 编译期静态规则组，并由 `resolve_effects_with_semantics()` 或 `conditional_effects()` 的既有追加点按 `def.semantic_code` 查表
- **THEN** 规则组 SHALL 按 `code_id` 稳定序给出 16 条，字段含 `code: DefId` 与 `primitive: EffectKind` / 动作标志，且 MUST 只映射到既有 `EffectKind`（`Dispel` / `RemoveBuffCategory` / `Damage` 等），C2 码表与 `effect_kind_code()`（码 0–20）MUST 逐字节不动；命中时 SHALL 附加 `EffectDef`，其 `amount` / `duration_frames` 由 `level.data[slot]` 与 `CODE_ACTION_SLOTS` 真值可表达部分派生；MUST NOT 复制 TS 源文件 / 引入明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / 新 `EffectKind` 或 proto 变体 / 依赖或子模块；规则组按 C9 先例不进 `compute_defs_hash` 并登记为已知限制；新增逻辑 SHALL 放文件级 helper / 新模块以守 `check_code_budget.py`（`apply_ability_effect` 仍 196 行、`apply_extended_ability_effect` 仍 174 行、`ability_conditional.rs` 既存函数不得推过 200）；验证见 `tasks.md` 3.1 / 3.2 / 4.3。

#### Scenario: 命中 / 未命中回落 C17 链与 R1.4 不可移动性（R6 / R1.2 / R1.4 / R12.2）

- **WHEN** 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture 推进效果链，且含 `dispel` / `burnMana` 等规则命中的施法帧
- **THEN** 未命中 MUST 逐字节回落 C17 链，命中的附加 `EffectDef` MUST 按稳定 `EntityId` 序与既有 `EffectDef` 组合结算、不新增帧阶段 / 权威字段 / 独立随机源；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4 特别校验）；`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变；验证见 `tasks.md` 3.3 / 4.4。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-core/tests/ability_spellapi_primitive_rules.rs`（≥8 项）逐项核 declared 门控回落定义层夹具（`data[2]≠0` 区分性反例）、饱和触顶首帧命中、规则组稳定 `code_id` 序与命中 / 未命中回落 C17 链、既有 `EffectKind` 码表 / 三版本号仍 24 / golden hash 两次实跑一致、`compute_defs_hash` 内容身份不变、双实例逐帧哈希 / 快照一致、R1.4 不可移动性不动
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让无条件取 `data[1]`、饱和首帧不命中、规则组未登记 code 也追加的实现必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`「## 验证记录」）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`first_difference()` 为 `None`；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.5 / 5.2。

#### Scenario: 确定性契约与内容身份（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进含规则命中的施法与逐帧波次调度
- **THEN** `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()` / 恢复四处同步 MUST 不变，三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24、不 bump；`compute_defs_hash` 布局 MUST 不变、内容身份（注入态）MUST 不变，`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动、ADR 0005 canonical 线格式与快照形状不变；golden hash SHALL 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C17「按新实现两次实跑复核同值」口径），MUST NOT 沿用旧值或冒充逐字节不变 / 已换值；验证见 `tasks.md` 4.6 / 5.1。

#### Scenario: 中性夹具与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对固有盲区登记与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C17 链；如实登记 `SpellApi` 运行时 `ctx` / `WaveImpact` 对象展开 / art / `dot` / `stun` / `spellTypeMult` / `api.rng()` / 编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 6.1 / 6.3。

### Requirement: 五类 `SpellApi` 动作逐 code 形状规则组与既有追加点消费

系统 SHALL 按 code 字面量稳定序维护约 111 条编译期动作规则组（既有 16 条 + 95 条动作规则 / 90 code，合并后 99 个 unique code、6 个 code 与 C18 重叠且同 code 多动作多条相邻连续），把 5 类 `SpellApi` 动作映射到**既有** `EffectKind`；既有追加点查表与 `EffectDef` 派生链 MUST 不变，缺表 / 未登记 code / 合成 fixture MUST 逐字节回落 C18 链。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则见 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`。零新增权威运行态字段，故不涉及新增状态进入哈希与快照的声明；由 `SNAPSHOT_VERSION` 定义的快照（当前 24）、四处同步与三版本号 24 不变。

#### Scenario: 规则组稳定序与五类动作映射到既有码表（R6 / R7.6 / R5.3 / ADR 0001 / ADR 0004）

- **WHEN** 扩展 `SpellApiAction` 追加 5 变体并在 `crates/w3-core/src/ability_spellapi_rules.rs`（或新模块）追加 95 条动作规则 / 90 code（6 个 code 与 C18 重叠），与既有 16 条合并为约 111 条规则组 / 99 个 unique code
- **THEN** 规则组 SHALL 按 code 字面量稳定序登记、同 code 多动作 MUST 多条且相邻成连续段（`spellapi_rules_by_code()` 一次给出），五类动作 SHALL 只映射到既有 `EffectKind`（`applyBuff`→`BuffStat`(2) / `spellHeal`→`Heal`(1) / `addSpellField`→`Zone`(4)（`WAVE_FIELDS={AHbz,ANrf}` 或 `AREA_WAVE_RULES` 命中时用 `Wave`(15)）/ `launchWave`→`Wave`(15) / `requestSummon`→`Summon`(5) 或 `SummonUnit`(17)），逐条中文注释登记 [取舍] 映射依据与「不新增 `EffectKind` 码」；C2 码表与 `effect_kind_code()`（码 0–20）MUST 逐字节不动；MUST NOT 复制 TS 源文件 / 引入明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / 新 `EffectKind` 或 proto 变体 / 依赖或子模块；静态表按 C9 先例不进 `compute_defs_hash` 并登记已知限制；新增逻辑 SHALL 放新模块或保持规则组文件 ≤2000 行以守 `check_code_budget.py`（`apply_ability_effect` 仍 196 行 / `apply_extended_ability_effect` 仍 174 行 / `ability_conditional.rs` 既存函数不得推过 200）；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: 既有追加点消费与双门控槽位配对（R6 / R7.6 / R5.3 / ADR 0002 / ADR 0004）

- **WHEN** 由 `spellapi_effects()` 的既有追加点对命中规则派生 `EffectDef` 追加段
- **THEN** 查表与派生链 SHALL 语义不变（`semantics_by_code()` 白名单 + `wave_chain_field()` declared 门控双条件才激活、`amount` 由 `level.data[slot]` 与 `CODE_ACTION_SLOTS` 真值可表达部分派生、槽位优先同 `kind` 的 `ActionSlot.slot`、无配对回落 `AbilitySemantic.value_slot`、`duration_frames` 由 `level.duration_frames`），只因规则组扩充使 90 个 code 在注入真值后产出对应原语效果；`ABILITY_BEHAVIOR_BITS` 稳定位序与 C10 六条精确规则优先 MUST 不变、无 `.or_else` 绕过、不改既有消费点签名、稳定 `EntityId` 序不变、零新增权威运行态字段；数值真值运行时读本机合法导出表、MUST NOT 冻结进编译期默认常量（ADR 0004）；验证见 `tasks.md` 3.1 / 4.2。

#### Scenario: 命中 / 未命中回落 C18 链与 R1.4 不可移动性（R6 / R1.2 / R1.4 / R12.2）

- **WHEN** 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture 推进效果链，且含新规则命中的施法帧
- **THEN** 未命中 MUST 逐字节回落 C18 链，命中的附加 `EffectDef` MUST 按稳定 `EntityId` 序与既有 `EffectDef` 组合结算、不新增帧阶段 / 权威字段 / 独立随机源；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4 特别校验）；`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变；验证见 `tasks.md` 3.2 / 4.3。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-core/tests/ability_spellapi_action_shapes.rs`（≥8 项）逐项核规则组稳定 code 字面量序、同 code 多动作连续段、五类动作映射到既有码表且 `effect_kind_code()` 不变、命中 / 未命中回落 C18 链、`spellapi_effects()` 双门控与槽位配对、`compute_defs_hash` 内容身份不变、双实例逐帧哈希 / 快照一致、R1.4 不可移动性不动
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让规则组非稳定序 / 同 code 不连续、双门控失效、未登记 code 也追加、槽位错配等缺陷态必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`「## 验证记录」）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`first_difference()` 为 `None`；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.4 / 5.2。

#### Scenario: 确定性契约与内容身份（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进含新规则命中的施法与逐帧结算
- **THEN** `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()` / 恢复四处同步 MUST 不变，三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24、不 bump；`compute_defs_hash` 布局 MUST 不变、内容身份（注入态）MUST 不变，`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）逐字节不动、ADR 0005 canonical 线格式与快照形状不变；golden hash SHALL 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C18「按新实现两次实跑复核同值」口径），MUST NOT 沿用旧值或冒充逐字节不变 / 已换值；`rust-toolchain.toml` 固定 1.101.0 / rustfmt 1.12.0，本批 Unix VM 验收与 CI 同版；验证见 `tasks.md` 4.3 / 5.1。

#### Scenario: 中性夹具与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对固有盲区登记与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C18 链；如实登记 `SpellApi` 运行时 `ctx` / `casting` / `WaveImpact` 对象展开 / art / `dot` / `stun` / `spellTypeMult` / `api.rng()` 独立随机流 / `tick(dt)` 浮点秒制 / `SHARD_FALL` / `SHARD_GAP` / `magicImmune` / `provoke` / `ctx.wave` 预算重入 / field 捕获 team/targetFlags 与编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 3.2 / 4.3 / 5.1 / 6.1 / 6.3（主句「中性夹具逐字节回落 C18 链」由 3.2 / 4.3 / 5.1 承载，真窗口清单 / 文档同步由 6.1 / 6.3 承载）。
