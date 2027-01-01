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

### Requirement: `CastContext.wave` 预算重入与波前权威运行态承接

系统 SHALL 逐 code 承接 `CastContext.wave` 预算重入与 `WaveImpact` 对象展开的运行时动作语义，把 244 条规则组的逐 code 波次链、冲击对象形状、按到达序预算消耗补齐；新增权威波前运行态字段 MUST 进入状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（26→27）四处同步，三版本号 26→27、ADR 0005 线格式随动。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则 `WC3-MELEE-RULES.md` `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`（`R1.4` 特别校验）。本批属已知限制收口、非新增 code 承接；244 条 ≠ 213 code 不冒充逐项对齐，三态「部分落地」不升级，C25 后「剩 0 个固有盲区」结论不变。

#### Scenario: 4 条逐 code 波次链规则组与对象展开（R6 / R7.6 / R5.3 / ADR 0001 / ADR 0004）

- **WHEN** 按 `reference-researcher` 参考对照报告与 `openwar3-archaeologist` 考古对照报告的符号级调用链（`SPELL_HANDLERS[code]` `spells.ts:1696` → `SpellApi.launchWave` `world.ts:24553` → `spawnWaveProjectile`:20679 → `SimProjectile.wave`:20714,`:291-301` → `tickWaveProjectile`:20731/20801-20802 → `applySpellEffect`:20802 → 同一 handler 重入 `ctx={targetId,x,y,wave:w}` `:20758` → `waveAllowance`:886-887 → `spendWave`:889-892 → `spellDamage`）实测落编译期逐 code 波次链规则组
- **THEN** 系统 SHALL 登记 **4 条 / 4 code**（**按 code 字面量升序、逐条唯一、全在 213 真 code 白名单内**：`ACbf ANbf AOsh AUcs`），逐条中文注释登记上游锚与金额形状（`AOsh` cap=`d(lvl,1,0)` / 每体 `d(lvl,0,75)` / `dmg>0` 才 `spellDamage` / `launchWave` `:2352-2357,2363`；`AUcs` cap=`d(lvl,1,300)` / 每体 `d(lvl,0,75)` / `dmg<=0 return` / `emitEffect(specialArt)` `:2373-2380,2386`；`ANbf` / `ACbf` 经 `breath()` 共享 cap=`d(lvl,1,0)` / 每体 `d(lvl,0,65)` / haze soak 门控 / burn buff 不占预算 `:2445,2456,902-927,925`）；`api.launchWave` 调用点恰 4 处 `:925,2363,2386,2428`；`AUim` **不读 `ctx.wave`、无预算**（`:2409-2433,2428`）MUST NOT 纳入预算规则组；`ACbc` 仅注释 `:897`、注册表无独立键，是否按 `ANbf` 族归并 MUST 回到人结合导出表拍板、列入待确认项、不臆造；系统 SHALL 按 `WaveOptions`(`spells.ts:696-706`) / `CastContext`(`:721-736`) / `SimProjectile.wave`(`world.ts:291-301`) / `WaveImpact`(`:37982`) 逐字段登记等价权威形状，算术 MUST 用 `SimFixed` Q47.16 整数（乘法 i64 乘后 `>>16`）、MUST NOT 引 `f64` / `HashMap` / 墙钟 / 独立随机源 / IO；`SPELLAPI_PRIMITIVE_RULES` **244 条 / 188 unique code**、`SpellApiAction` 37 变体、`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（码 0–20）MUST 逐字节不动；槽位真值 / 倍率 / 半径 / 预算 MUST NOT 冻结进编译期默认常量（ADR 0004）；规则组 / 新模块 SHALL 守 `check_code_budget.py` 单文件 2000 行 / 单函数 200 行；MUST NOT 复制 TS 源文件 / 引明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / 依赖或子模块；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: 权威波前对象字段、Q47.16 整数与稳定 EntityId 序（R6 / R12.2 / ADR 0002）

- **WHEN** 承接 `WaveImpact` 对象展开与 `SimProjectile.wave` 的跨帧运行态（`world.ts:20714,20760,291-301,37982`）
- **THEN** 系统 SHALL 新增**单一权威波前对象**，最少含 `ox,oy,dirX,dirY,travelled,dist,halfWidth,speed,budget`（一律 Q47.16 `SimFixed` 整数）、`hit`（稳定 `EntityId` 有序集合，替代上游 `hit:number[]`+`includes`）、`code/rank/abilityId/casterId`（`DefId` / 整数）；理由 MUST 如实登记：`settled_wave_amount()` 是「按受益者数均分」、无法表达 `spendWave` 的「按到达序逐个消费剩余额度」，且 `WaveField` 是编译期派生、明确不进四处同步（`crates/w3-core/src/ability_wave_field.rs:11-14,47-51`），预算与去重状态跨帧存活、影响伤害数值 → 按 ADR 0002 须进四处同步并 bump 版本号；新增字段 MUST 同时进入 `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `restore_snapshot` / `first_difference()`（ADR 0002 `docs/decisions/0002-determinism.md:194`）；几何与额度 MUST 用 30 Hz 整数帧步长、FNV-1a 显式字节编码不变、单一权威字段无第二套口径；`trail.art` / `hitArt` / `hitAttach` / `dot.art` / `stun.art` / `healField` / `emitEffect` / `spawnedProjectiles` / `projectileImpacts` / `spellEffects` MUST 保持表现层只读派生、不承接、不进权威状态 / 哈希 / 快照；验证见 `tasks.md` 2.1 / 3.1 / 4.2。

#### Scenario: 按到达序消费预算、跨 body 累计与耗尽后跑到 dist（R6 / R12.2 / ADR 0002 / ADR 0004）

- **WHEN** 波前逐帧命中 body 并按到达序调用 `waveAllowance`:886-887 / `spendWave`:889-892 / `spellDamage`
- **THEN** 系统 SHALL 按**到达序逐个消费剩余额度**：`cap<=0` 不封顶、`dealt=min(dmg,max(0,budget))`（`:890-891`）、预算**跨 body 累计、不跨波重置**；预算耗尽波 MUST 仍跑到 `dist`、仅伤害为 0（`:20734,20748-20757,20763`）；`travelled=min(dist,travelled+p.speed*dt)` MUST 改 **30 Hz 整数帧步长**、`halfWidth+WAVE_SWEEP_MARGIN` 取 `unitsInAreaInternal` 等价**整数平方**判据、`hit` 稳定 `EntityId` 序去重、`travelled>=dist` 即 `removeProjectile`（`:20763,20772,37925`），驱动在 projectile 循环 `:28814-28815`；`this.casting` 保存 / 恢复支撑嵌套重入 `:20821-20822` 与 `ctx.targetId && !ctx.wave` 把 Spell Shield 限定为施法 `:20815` MUST 有等价权威态、MUST NOT 引 `ctx.wave` 的 TS 对象就地回写；MUST NOT 引 `api.rng()`（`spells.ts:37`）/ `tick(dt)` 浮点秒制（`world.ts:25873`）/ `Math.hypot`（`:4751,5536,20683`）/ `emitEffect`（`spells.ts:199,1495`；`world.ts:24655`）表现层 / 新增帧阶段或独立随机源，`step()` 既有阶段顺序 MUST 不变、`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变；金额真值 MUST 运行时读本机合法导出表、不冻结（ADR 0004）；验证见 `tasks.md` 2.2 / 3.1 / 4.2。

#### Scenario: WaveImpact 均摊侧复用既有件、两套预算分离与槽位真值运行时注入（R6 / R12.2 / ADR 0002 / ADR 0004）

- **WHEN** 波前落地走 `WaveImpact` 的 `landWave` 均摊侧（`world.ts:23829,23825`，`waveImpacts` 以 `w.t-=dt` 落地 `:23501-23506`），且 4 code 读取等级槽位真值
- **THEN** 系统 SHALL **复用**既有 `WaveField` / `settled_wave_amount()` / `settled_wave_damage()` / `wave_radius_fallback()`（`crates/w3-core/src/ability_wave_field.rs:47-64,84,97,119`，文件头 `:1-7` 已自述承接 `world.ts:23817-23857` 即均摊 + 建筑减伤）、`WaveState{period,remaining,count}`(`gameplay.rs:1862-1866`) 与 `waves: BTreeMap<u32,WaveState>`(`:2708`) 整数帧波钟 + 稳定序、`wave_chain_field()`(`:143`) / `wave_chain_frames()`(`:160`) / `wave_schedule()` / `spellapi_effects()` 双门控(`ability_spellapi_rules.rs:1699`) / 244 条·188 code(`:21,177`) / `ability_conditional.rs:283-295` / `sim_match_combat.rs:159-178` / `sim_match_items_faction.rs:27-31`，MUST NOT 把均摊侧重复登记为「新覆盖」或造第二套查表 / 结算口径；**治疗预算 `maxHealPerWave` 走 `healWave` 同族均摊、与 `spendWave` 伤害预算不是同一机制**（`spells.ts:536-538,641-643,2652`；`world.ts:23818`）MUST 如实登记、MUST NOT 混入伤害预算；槽位真值 / 倍率 / 半径 / 预算 MUST 运行时读本机合法导出表注入、不冻结进编译期默认常量（ADR 0004），派生口径沿用 `level.data[slot]` 与既有 `AbilitySemantic.value_slot`；`SPELLAPI_PRIMITIVE_RULES` 244 条与 `spellapi_effects()` / `spellapi_rules_by_code()` / `conditional_effects()` 三函数体与签名逐字节不动、双门控 + 槽位配对语义与 C10 六条精确规则优先不变、无 `.or_else` 绕过、单一查表出口与单一追加点；数值真值 [待核] 只留需本机导出核对一类并写清消法；验证见 `tasks.md` 2.2 / 3.3 / 4.2。

#### Scenario: 新权威字段进四处同步与三版本号 26→27（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 因对象展开 + 新权威波前运行态字段而同步确定性契约（`docs/decisions/0002-determinism.md:194` 四处同步口径、`docs/decisions/0005-protobuf-payload.md:34-44` canonical / `PROTOCOL_VERSION` 口径）
- **THEN** 新增权威状态字段 MUST **同时**进入 `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照（帧提交后的完整状态、头部含 `defs_hash` / `content_hash`） / `restore_snapshot` / `first_difference()` 四处同步；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION`（`crates/w3-core/src/snapshot.rs:231-232`） / `PROTOCOL_VERSION`（`crates/w3-net/src/packet.rs:117`） MUST 由 26 bump 到 **27**（`snapshot.rs:225-232` 记 25→26 全套同步先例），旧 v26 及更早快照 / 回放 / 网络包按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移；`compute_defs_hash` 布局与内容身份 MUST 不变，编译期静态表按 C9 先例不进 `compute_defs_hash`（已知限制）；ADR 0005 canonical 线格式随动（`字段编号只追加、不复用、不改名`、`repeated` + 显式顺序、禁止 unknown fields 透传、禁止非规范 varint），如需新增 proto tag / `GameplayCommandKind` MUST 显式登记并说明随动口径、回到人拍板、不臆造、列入待确认项；`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（码 0–20）、`ABILITY_BEHAVIOR_BITS` 稳定位序、`waves` / `hit` 的 `BTreeMap` / 稳定 `EntityId` 序与 FNV-1a 显式字节编码逐字节不动；验证见 `tasks.md` 3.2 / 4.3 / 4.4 / 5.1。

#### Scenario: 双实例逐帧哈希 / 快照一致与 first_difference()（R12.2 / R12.4 / ADR 0002）

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进含 4 条逐 code 波次链规则组、权威波前对象与按到达序预算结算的逐帧结算
- **THEN** 双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，bump 后 27）MUST 一致、`first_difference()` MUST 为 `None`、恢复一致；golden hash SHALL 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C25「按新实现两次实跑复核同值」口径，因新增权威字段与结算取值可能变），MUST NOT 沿用旧值或冒充逐字节不变 / 已换值；`rust-toolchain.toml` 固定 1.101.0 / rustfmt 1.12.0，本批 Unix VM 验收与 CI 同版；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；跨平台确定性仍按 ADR 0002 复核记录口径、不声称全平台达成；验证见 `tasks.md` 4.3 / 4.4 / 5.1。

#### Scenario: 缺表 / 未登记 code / 合成 fixture 回落 C25 链与 R1.4 不可移动性（R6 / R1.2 / R1.4 / R12.2）

- **WHEN** 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture 推进效果链，且含 4 code 命中 / 未命中帧
- **THEN** 未命中 MUST 逐字节回落 **C25 链**；命中派生 MUST 按稳定 `EntityId` 序与既有 `EffectDef` 组合结算、不新增帧阶段 / 独立随机源；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（`R1.4` 特别校验，可移动性由定义层数据决定、MUST NOT 用名字 / 段位白名单，`R1.2`）；`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变；`ABILITY_BEHAVIOR_BITS` 稳定位序与 C10 六条精确规则优先 MUST 不变、无 `.or_else` 绕过；验证见 `tasks.md` 3.3 / 4.2 / 4.3。

#### Scenario: 已知限制收口与不新增 EffectKind 码 / proto 变体（R6 / R7.6 / §14 第 5 条）

- **WHEN** 收口 C24 / C25「`ctx.wave` 预算重入 / `WaveImpact` 对象展开属已知限制」并登记本批承接后的口径
- **THEN** 系统 SHALL 如实登记本批为**已知限制收口、不是新增 code 承接**：C24 后 **213 真 code 全部有明确承接、剩 0 个固有盲区** 结论不变、`SPELLAPI_PRIMITIVE_RULES` 244 条 / 188 code 与 `SpellApiAction` 37 变体不变、**244 条 ≠ 213 code 不冒充逐项对齐**；`docs/porting/**` 按 `feedback_porting_docs_stay_current` 就地订正 C24 / C25 正文与计数为「C26 已承接」、不追加订正段、不重编号，`00-索引.md` C25 历史同步段不追溯改写；知识库图形化表达 SHALL 按 `CODEBUDDY.md §9` mermaid 规则（图按符号名定位、`路径:行号` 只作复核锚、不贴上游代码片段）；MUST NOT 新增 `EffectKind` 码与 proto 变体（如需新增 `GameplayCommandKind` / proto tag MUST 显式登记并说明 ADR 0005 随动与 `PROTOCOL_VERSION` bump 口径、列入待确认项由人拍板）；实现状态仍按三态判定「部分落地」、不升级；不改 `R-x.y` 条文 / S1–S6 与 N1–N6 范围 / 参考项目数量；剩余已知限制（`getUnit` · `hostile` · `lv` 深层判据 / 编译期静态表不进 `compute_defs_hash`）MUST 如实登记、不冒充已消除；验证见 `tasks.md` 3.3 / 6.1 / 6.2。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-core/tests/ability_wave_budget_reentry.rs`（≥8 项）逐项核 4 条规则组升序 / 唯一 / 白名单、`AUim` 不纳入、槽位真值运行时注入不冻结、按到达序消费预算、权威波前字段与 Q47.16 整数 / 稳定 `EntityId` 序、新权威字段进四处同步与三版本号 26→27、双实例逐帧哈希 / 快照一致、`first_difference()` 为 `None`、golden hash 两次实跑、`R1.4` 不可移动性不动，并按 VM 全量测试失败输出逐项适配既有回归（只改期望、保留元断言与稳定序语义）
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让表非稳定序 / 混入未登记 code / 新增 `EffectKind` 码 / 新权威字段漏进四处同步 / 预算跨波重置 / `hit` 用不稳定序 / `f64` 混入 /「每体均分」冒充「按到达序」等缺陷态必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`「## 验证记录」）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，bump 后 27）一致、`first_difference()` 为 `None`；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.1 / 4.2 / 4.3 / 4.4 / 5.2。

#### Scenario: 中性夹具、已知限制与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对参考对照两层标记、不借鉴清单与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C25 链；如实登记 `api.rng()` 独立随机流（`spells.ts:37`）/ `tick(dt)` 浮点秒制（`world.ts:25873`）/ `Math.hypot` 几何（`:4751,5536,20683`）/ `emitEffect`（`spells.ts:199,1495`；`world.ts:24655`）表现层 / `getUnit` · `hostile` · `lv` 深层判据 / 编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；`[待核]` 只留两类并写清「谁、用什么、怎么消」：① 数值 / 键位 / 倍率真值需本机合法导出表（`Units/AbilityData.slk` + `AbilityMetaData.slk` + `WorldEditStrings.txt`）核对（ADR 0001 / 0004）；② 真窗口人工验收 / CI 双平台归人工或 VM（`CODEBUDDY.md §9 / §10`，不代签）；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 3.3 / 4.3 / 5.1 / 6.1 / 6.3。

### Requirement: 三乘子形状单一 Q47.16 结算点承接

系统 SHALL 在既有单一结算点按 `openwar3/src/sim/world.ts:23850 → :23854 → :23856 → :23857` 顺序承接 `pctOfMax` / `halfRing` / `spellTypeMult` 三个乘子形状，MUST 复用既有 Q47.16 整数原语与同源查表口径。业务规则 `R6` / `R12.2` / `R5.3` / `S3`，ADR 0002 / 0004；结论 R1 / R2 / R3 与 K1 / K2 / K3 / K4 / K7 / K10，见 `design.md`「## 参考项目对照」。

#### Scenario: 三乘子顺序、门控与 Q47.16 整数边界（R6 / R12.2 / 结论 R1 / R2 / K1 / K2 / K7 / K10）

- **WHEN** 在 `crates/w3-core/src/ability_wave_field.rs:90-133` 的 `settled_wave_amount()` / `settled_wave_damage()` 结算命中集 → 均摊 → 逐单位乘子 → 落伤害链
- **THEN** 系统 SHALL 按 `pctOfMax`（按目标 `max_hp` 比例）→ `halfRing`（内环全额 / 外环 `factor`）→ `spellTypeMult`（护甲类倍率 Q47.16 raw 槽位、非护甲数值）顺序施加，复用 `q47_mul`（`ability_aura_deep_effects.rs:541-545`）/ `wave_q47_mul`（`ability_wave_budget_reentry.rs:328-331`）以 `i128` 中间量、乘后 `>>16`、饱和到 `i64`；MUST NOT 引入 `f64` / `libm` / `Math.hypot` / `Math.sqrt` / 独立随机源 / 第二结算点；`spellapi_effects()` 双门控与槽位配对语义不变；验证见 `tasks.md` 1.1 / 5.1。

#### Scenario: halfRing 两环整数平方判据与 falling wave field 侧（R6 / R5.3 / 结论 R1 / R3 / K3 / K4 / K9）

- **WHEN** 判定目标落在内环还是外环（上游 `Math.hypot(t.x-w.x,t.y-w.y)-t.radius > fullRadius` 的等价形状）
- **THEN** 系统 SHALL 用 `within_wave_sweep`（`ability_wave_budget_reentry.rs:354-363`）同口径整数平方 `d2<=r2`（`i128` 防溢出）表达「到体边缘距离」，内环全额、外环乘 `factor`，且该判定 MUST 只落在 falling wave field（每波独立均摊）侧、MUST NOT 落在 travelling wave front（顺序预算扣减）侧；MUST NOT 把 `halfRing` 退化为单环或混入 `f64` 开方比例；01 篇 §5.18.4 既有已核锚按结论 K9 复用、不臆造新锚；验证见 `tasks.md` 1.2 / 5.1。

#### Scenario: 缺表 / 未登记 code / 中性夹具逐字节回落 C30 链（R12.2 / ADR 0004 / 结论 R3 / K12 / K15 / K16）

- **WHEN** 本机合法导出表缺列、逐 code 规则组未登记该 `code_id`、或合成 fixture 为中性值（`d()` NaN-safe 与 `dataCell` 两种「无值」区分，结论 K12）
- **THEN** 系统 SHALL 无条件逐字节回落 **C30 链**（`effect.amount.max(0)` 与既有均摊 / 建筑减伤口径），MUST NOT 把上游编译期默认字面量（结论 K13 / K14）冻结进本项目常量（ADR 0004，结论 K16）、MUST NOT 用 B 类倍率真值（无 SLK 导出列可核，结论 K15 / R3）造真值、MUST NOT 让未登记 code 也承接；`[待核]` 真值写明「谁、用什么、怎么消」；验证见 `tasks.md` 2.2 / 5.1。

### Requirement: 逐 code 规则组与同源查表口径

系统 SHALL 按 `code_id` 稳定序提供编译期静态规则组，MUST 保证升序 / 唯一 / 全在 213 真 code 白名单内，且只复用既有分派缝与已承接形状。业务规则 `R6` / `R12.2` / `S3`，ADR 0001 / 0004；结论 R1 / R3 / R4 与 K8 / K9 / K11 / K17 / K18 / K19，见 `design.md`「## 参考项目对照」。

#### Scenario: 静态表稳定序、白名单与运行时真值注入（R6 / R12.2 / 结论 R1 / K17 / K18 / K19）

- **WHEN** 构造逐 code 规则组（沿用 C9 / C21 / C22 编译期静态表体例）并核 `SPELL_HANDLERS` / `DIRECTIONAL_WAVES` / `useSpecific` 三组 / `WAVE_FIELDS` 分派缝（结论 K17）
- **THEN** 系统 SHALL 令静态表按 `code_id` 升序、唯一、全部落在 213 真 code 白名单内；槽位真值 / 倍率 / 半径 / 预算 MUST 由本机合法导出表运行时注入、不冻结进编译期默认常量（ADR 0004）；静态表按 C9 先例 MUST NOT 进 `compute_defs_hash`；244 条 ≠ 213 code 不冒充逐项对齐、C24 后 213 真 code 全部有明确承接与剩 0 个固有盲区结论不变；验证见 `tasks.md` 2.1 / 5.2。

#### Scenario: 已承接形状不重复登记为新覆盖、不造第二套查表口径（R12.2 / R5.3 / 结论 R1 / R2 / K5 / K6 / K8 / K9 / K11 / K19）

- **WHEN** 收口 `buildingReduction`（`WaveField.building_reduction_raw` = DataD / `data_fixed[3]`，结论 K11）、`maxDamagePerWave`（DataF）、`each` 均摊、`WaveFront` 预算重入、光环回复侧 `pctOfMax`（`ability_aura_deep_effects.rs:539-562`）、`healWave` / `spendWave` 两套预算（结论 K5 / K6）
- **THEN** 系统 SHALL 复用 `WaveField` / `wave_field()` / `AuraDeepLedger` / `q47_mul` / `wave_q47_mul` 同源口径（结论 K8），MUST NOT 把 `each` / `buildingReduction` / 光环回复侧 `pctOfMax` / `WaveFront` 预算重入 / `healWave` 重复登记为「新覆盖」、MUST NOT 造第二套查表口径；同名两机制 `pctOfMax`（光环再生按 maxHp/maxMana、波次伤害按受害者 maxHp，结论 K7）按结论 K8 / K9 只借共用定点乘原语、不重复登记；严格落在结论 K19 的可承接增量边界；验证见 `tasks.md` 2.3 / 4.2。

### Requirement: 权威字段四处同步与三版本号条件口径

系统 SHALL 按「能自查先自查」收敛权威运行态字段口径：新增权威状态 MUST 同时进入状态哈希与由 `SNAPSHOT_VERSION` 定义的快照及四处同步；零新增时 MUST 保持三版本号 29 不变。业务规则 `R12.2` / `R12.4` / `S4`，ADR 0002 / 0005；结论 R4 / R5 / R6 与 K18 / K20 / K21 / K22，见 `design.md`「## 参考项目对照」。

#### Scenario: 零新增权威字段收敛口径、29 不 bump（R12.2 / R12.4 / 结论 R4 / R5 / K20 / K22）

- **WHEN** 自查收敛为纯函数派生 + 编译期静态表、零新增权威运行态字段
- **THEN** 系统 SHALL 保持 `SNAPSHOT_VERSION` / `SIM_VERSION`（`snapshot.rs:288-289`）/`PROTOCOL_VERSION`（`packet.rs:141`）仍 **29** 不 bump，四处同步（`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `restore_snapshot` / `first_difference()`）与 `compute_defs_hash` 布局与内容身份、ADR 0005 canonical 线格式、`HEADER_LEN == 25` 与数值真值 25 全部零改动；golden hash 不重取 / 沿用 29 基线、不冒充逐字节不变也不冒充已换值；按 C23 先例「拍板选项 24→25 属自查前预估、按能自查先自查收敛，口径推进非翻案」如实登记并列入 `decision-memo.md` 待确认项；只借抽取计数作回放状态校验的动机旁证、不引数值路线（结论 K21 / K22）；验证见 `tasks.md` 3.1 / 6.1。

#### Scenario: 若新增权威字段则四处同步、29→30 全套与版本明确拒绝（R12.4 / ADR 0002 / ADR 0005 / 结论 R5 / R6 / K18 / K20 / K21）

- **WHEN** 实施期自查证明确需新增权威运行态字段（整数 / 布尔 / `BTreeMap` 稳定键序）
- **THEN** 系统 SHALL 同时把该字段写入 `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `restore_snapshot` / `first_difference()` 四处同步，三版本号 29→**30** 全套 bump、旧 v29 及更早按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝且不提供迁移、版本拒绝先于 payload 解码（结论 R5 / K18），ADR 0005 canonical 线格式随动显式登记（字段编号只追加、`repeated` + 显式顺序、禁 unknown fields 透传、禁非规范 varint；`w3net.proto` 无新增 tag / 变体则一字不动），golden hash 按新实现两次实跑复核、跨 crate 版本断言同口径适配；MUST 按 `CODEBUDDY.md §8` 同步回查四件套并**重走规格门 + 人拍板**，不静默放行；验证见 `tasks.md` 3.2 / 3.3 / 5.3。

#### Scenario: 码表 / 计数 / 函数体零改动与单流哈希边界（R12.2 / R12.4 / 结论 R4 / R6 / K18 / K21）

- **WHEN** 两种条件口径任一成立并核 `compute_state_hash` 首个 mix 与 `rngState` 不进 hash/dump 的对照口径（结论 K21）
- **THEN** 系统 SHALL 保持 `EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()` 码 0–20、`ABILITY_BEHAVIOR_BITS` 稳定位序、`SPELLAPI_PRIMITIVE_RULES` 244 条 / 188 code、`SpellApiAction` 37 变体、`DEEP_PREDICATE_RULES` 6 条、稳定 `EntityId` 序与 FNV-1a 显式字节编码、三函数体与签名（`spellapi_effects()` / `spellapi_rules_by_code()` / `conditional_effects()`）零改动；MUST NOT 借 `WaveImpact` 对象展开 / TS 就地回写作为本项目新增权威态形态（结论 K20）；`w3-content` 原始 `f64` 坐标仍是冻结输入、不进快照与哈希；验证见 `tasks.md` 3.3 / 4.1。

### Requirement: 固定帧阶段唯一执行器与诚实边界

系统 SHALL 保持既有 `step()` 阶段顺序与单一执行器、单流拓扑不变，MUST 如实登记剩余已知限制与三态判定。业务规则 `R6` / `R12.2` / `R5.3` / `R1.2.2` / `R1.4` / `S3` / `S4`，ADR 0001 / 0002；结论 R4 / R7 与 K5 / K6 / K19 / K20 / K21，见 `design.md`「## 参考项目对照」。

#### Scenario: 帧阶段 / 单流拓扑 / 几何整数边界 / R1.4 特别校验（R1.2.2 / R1.4 / 结论 R4 / K20 / K21）

- **WHEN** 三乘子形状与逐 code 规则组接入固定帧阶段执行器
- **THEN** 系统 SHALL 保持 `step()` 既有阶段顺序、`Settlement` / `notify_creep_death` 单一死亡登记口径、`sim_match_frame.rs:487-495` 单流拓扑（8g 唯一主 LCG 后继、阶段 11 恰好一次消费、MUST NOT 新增 per-skill 独立流）零改动；MUST NOT 新增帧阶段 / 独立随机源 / 第二执行器 / 不可序列化闭包 / `f64` / `Math.hypot` / `Math.sqrt` / `libm` / `tick(dt)`；几何一律 Q47.16 整数（`i128` 中间量、乘后 `>>16`、整数平方 `d2<=r2`）、30 Hz 整数帧；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中、框选含建筑时只为可移动单位生成 `Move`（`R1.4` 特别校验，`R1.2.2` 可移动性由定义层数据决定、不用名字/段位白名单）；验证见 `tasks.md` 4.1 / 5.4。

#### Scenario: 已知限制与三态不升级（R6 / R12.2 / 结论 R7 / K5 / K6 / K19）

- **WHEN** 收尾登记本批相对 C30 的增量与「已知限制收口」性质
- **THEN** 系统 SHALL 如实登记增量仅为三乘子形状 + 逐 code 规则组；C24 后 213 真 code 全部有明确承接与剩 0 个固有盲区结论不变、244 条 ≠ 213 code 不冒充逐项对齐、三态「部分落地」不升级；剩余已知限制（`healWave` 治疗波、`ACbc` 归并、B 类真值、`dot` / `stun` / `hitArt` / `healField` / `magicImmune` / `provoke` / 表现派生 / 编译期静态表不进 `compute_defs_hash`）MUST 如实登记、不冒充已消除；`healWave` 与 `spendWave` 两套预算机制分离、不重复登记为「新覆盖」（结论 K5 / K6）；`[待核]` 只留数值真值与真窗口人工验收 / CI 双平台两类并写清「谁、用什么、怎么消」；验证见 `tasks.md` 4.2 / 6.4。

### Requirement: 专项回归与形态①双证据

系统 SHALL 以 ≥8 项专项回归与 `CODEBUDDY.md §5` 形态①双证据证明三乘子形状在缺陷态失败、修复后通过，MUST 重跑 `cargo test -p w3-core --test determinism`。业务规则 `R6` / `R12.2` / `S3`，ADR 0002 / 0004；结论 R7 / R4 与 K19 / K22，见 `design.md`「## 参考项目对照」。

#### Scenario: 专项 ≥8 项与形态①第一证据（元断言防退化）（R6 / R12.2 / 结论 R4 / R7 / K19）

- **WHEN** 新增专项回归集合（Q47.16 整数乘与 `i128` 防溢出、两环整数平方判据、三乘子顺序与门控、静态表升序/唯一/全在 213 白名单、缺表/未登记 code/中性夹具逐字节回落 C30 链、双实例逐帧 `compute_state_hash()` / `capture_snapshot()` 一致与 `first_difference()` 为 `None`、golden hash 两次实跑（若 bump）、三版本号与旧版本明确拒绝（若 bump）、`R1.4` 不动）
- **THEN** 系统 SHALL 在测试内构造反例并加元断言防退化，让「三乘子顺序错乱 / `halfRing` 退化为单环 / `pctOfMax` 误用 mana 池 / `spellTypeMult` 混入护甲数值 / `f64` 混入 / 槽位真值冻结 / 新权威字段漏进四处同步 / 三版本号只 bump 部分 / 第二执行器 / `EffectKind` 码新增 / 未登记 code 也承接」缺陷态必失败、新实现必通过；既有回归按 C27 / C28 先例只改期望、保留元断言与稳定序语义、不放宽校验口径；MUST NOT 以「全绿」冒充反向验证；验证见 `tasks.md` 5.1 / 5.2。

#### Scenario: 形态①第二证据与 determinism 重跑（R12.2 / CODEBUDDY.md §5 / 结论 R7 / K22）

- **WHEN** 在 Debian13 VM（`ssh vm-debian13-xfce-01`，`/srv/rust_dazhang`）刻意改坏被测代码做 A-B 验红并恢复
- **THEN** 系统 SHALL 保留缺陷态 / 修复态命令输出与源码 md5（恢复后与备份一致），并重跑 **`cargo test -p w3-core --test determinism`**（涉及确定性代码硬门禁）；双实例逐帧 `compute_state_hash()` / `capture_snapshot()` 一致与 `first_difference()` 为 `None` 的专项结果回填 `decision-memo.md`「## 验证记录」；VM 单平台结构门禁通过 MUST NOT 冒充 CI 双平台 `verify_all.py` 或双平台 golden hash 逐字节比对通过、不得写成「已验证跨平台」；验证见 `tasks.md` 5.3 / 5.4 / 6.1。

### Requirement: 规则与移植文档同步诚实边界

系统 SHALL 按 `WC3-MELEE-RULES.md §14` 第 5 条给「## 规则文档同步」结论并收尾同步，MUST 按 `openspec/config.yaml` 的 `rules.tasks` 登记移植文档契约、MUST NOT 预填执行结论与验证数字。业务规则 `R6` / `R12.2` / `R12.4` / §14 第 5 条 / `S1` / `S3` / `S4`，ADR 0001 / 0002 / 0004；结论 R7 与 K19，见 `design.md`「## 参考项目对照」。

#### Scenario: 规则文档同步结论与 C20–C30 零改动（R6 / R12.2 / §14 第 5 条 / 结论 R7）

- **WHEN** 玩法 change 收尾回答是否需要同步 `docs/references/WC3-MELEE-RULES.md`
- **THEN** 系统 SHALL 给「需同步」结论（成文期给结论、不预填执行数字），按 §14 第 5 条与 `CODEBUDDY.md §9` 更新 §15 变更记录（依据 §14 第 2 条注明日期 2026-12-31 与依据：用户拍板「承接 C26 剩余结算形状」）与附录「规则 → 实现覆盖对照」R6 技能独立行 / R12 行末列、`docs/decisions/0002-determinism.md` 复核记录、`docs/roadmap/1.0-gameplay-milestones.md` §8；结论写进 `decision-memo.md`「## 规则文档同步」，由 `verify_all.py::rule_doc_sync_check()` 把结构、`critic` 清单第 13 项复核语义；MUST NOT 改 `R-x.y` 条文 / S1–S6 与 N1–N6 范围 / 参考项目数量 / 状态标记口径；**C20–C30 十一个 active change 与归档件 MUST 零改动、主 `openspec/specs/ability-system/spec.md` 成文期零改动**（归档时才合并 ADDED delta）；验证见 `tasks.md` 6.2 / 6.5。

#### Scenario: 移植文档同步契约与 mermaid 规则（R12.2 / R12.4 / ADR 0001 / 结论 K19）

- **WHEN** 收尾按上游 token `openwar3` 登记并同步 `docs/porting/**`
- **THEN** 系统 SHALL 声明移植文档契约：文档类别（推导层对照 / details 篇）、front matter（`status` / `owner` / `token` / `updated`，四份索引 `updated: 2026-12-31`）、最近 `docs/porting/00-索引.md` 登记位置（C30 段之后追加 **C31 段**、`docs/porting/reports/00-索引.md` 第 **37** 条顺延 C30 第 36 条）、`python tools/scripts/check_porting_docs.py` 验证步骤；按 `CODEBUDDY.md §9` mermaid 规则（图按符号名定位、`路径:行号` 只作复核锚、图围栏 ≤80 行、逐锚说明表、不贴上游代码片段）由 `critic` 与 `check_porting_docs.py` 复核；tasks 全勾之后、归档之前 MUST 由 `port-doc-syncer` 完成同步并把「## 移植文档同步」结论写进 `decision-memo.md`；`docs/porting/**` 是 L3 推导层、非权威，不覆盖 `CODEBUDDY.md` / `WC3-MELEE-RULES.md` / ADR / `openspec/specs`；真窗口人工验收 / CI 双平台 / 双平台 golden hash 一律「待人工 / 待 VM」、不标通过；验证见 `tasks.md` 6.3 / 6.5。

### Requirement: 参考对照编号一致性

系统 SHALL 令四件套的参考对照结论编号全局一致、逐条可打开、主题一一对应，MUST NOT 把结论编号错位或把参考项目结论冒充本项目已验证事实。业务规则 `R6` / `R12.2` / `R12.4`，ADR 0001 / 0002 / 0004；结论 R1–R7 与 K1–K22，见 `design.md`「## 参考项目对照」。

#### Scenario: R1–R7 与 K1–K22 逐条落点与许可证边界（R6 / R12.2 / 结论 R1–R7 / K1–K22）

- **WHEN** 复核 `proposal.md` / 本 delta / `design.md` / `tasks.md` 的参考对照编号与主题对应关系
- **THEN** 系统 SHALL 保持 R1「外环倍率与五类形状分界」、R2「同名 `pctOfMax` 共用定点乘原语」、R3「B 类倍率真值缺口」、R4「既有确定性契约承接边界」、R5「T1/T6 四处同步 + bump + 版本拒绝动机」、R6「T2/T3/T4 交叉、T5 不命中」、R7「三问判定 / 参考缺口 / 许可证 / 两类 `[待核]`」逐条一致；K1「`WaveImpact` 22 字段」、K2「`landWave` 结算顺序」、K3「`halfRing` 消费点形状」、K4「falling wave field 侧」、K5「两套预算分离」、K6「治疗侧 `healWave` 独立」、K7「同名两机制」、K8「不重复登记 / 复用同源原语」、K9「复用既有已核锚」、K10「护甲类倍率非护甲数值」、K11「`buildingReduction` 逐锚」、K12「两种无值区分」、K13「四保底编译期字面量」、K14「常量核对脚本范围」、K15「B 类参考缺口」、K16「字面量不进本项目常量」、K17「分派缝与逐 code 组」、K18「既有承接逐锚自查」、K19「可承接增量边界」、K20「不借对象展开 / 就地回写」、K21「`stateHash` 首个 mix 与 `rngState` 边界」、K22「抽取计数只作动机旁证」逐条一致；项目 / 路径:行 / 借鉴 / 不借鉴含许可证理由 / 两层标记 / 锚见 `design.md` 同编号条目（矩阵 `UPSTREAM.md:98-106,110-111,114`，固定提交 `f66d2830` 见 `:15`）；`WarsmashModEngine`（AGPLv3）禁止复制代码、`openwar3`（MIT）不作 WC3 玩法 / 数值 / 规则事实源（业务规则唯一权威 `WC3-MELEE-RULES.md`）；参考缺口按 `UPSTREAM.md:114` 回人拍板、不臆造；验证见 `tasks.md` 6.5 与 `decision-memo.md`「## 待确认项」。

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

### Requirement: 本机合法导出表产出与 schema 校验

系统 SHALL 用玩家本机合法 1.27a 的 4 个 MPQ 经自研 `w3-export --defs-dir` 导出完整必需表到 git 排除的 `local_data/`，MUST 校验 `SlkTable::validate()` 与 `recordCount` 恒等于 `records` 长度；产物 MUST NOT 入库。业务规则 `WC3-MELEE-RULES.md` `R12.2` / `R12.4` / `S4`，相关 ADR 0001 / 0002 / 0004；本批为内容 / 导出层核对能力、三态「部分落地」不升级。

#### Scenario: 4 MPQ 优先级合并导出与 validate（R12.2 / R12.4 / ADR 0001 / ADR 0004）

- **WHEN** 按 `docs/references/EXPORT-YAML-SCHEMA.md:72-82` 多 MPQ 优先级（`:79` 4 归档序列 `war3.mpq → War3x.mpq → War3xLocal.mpq → War3Patch.mpq`、patch 最后、后者覆盖前者、只「文件不存在」才回退、其它解码错误立即失败不静默降级）用 `/public/war3-1.27a` 的 4 个 MPQ 跑 `cargo run -p w3-export -- --mpq <war3.mpq> --mpq <War3x.mpq> --mpq <War3xLocal.mpq> --mpq <War3Patch.mpq> --defs-dir local_data/tables`（`config.toml.example:61` 是 2 归档最小化示例，本批按 `docs/references/EXPORT-YAML-SCHEMA.md:79` 用 4 归档序列；不依赖外部 Python）
- **THEN** 系统 SHALL 一次产出 `crates/w3-app/tests/required_export_tables.rs:16-33` 的 `REQUIRED` 所列 8 张 `Units/*.yaml`（含 `Units/AbilityData.yaml`）+ 8 张 `Misc/*.yaml`（`crates/w3-client/src/melee/real_match_tests.rs:13` 同口径），`SlkTable::validate()` MUST 通过、`recordCount` MUST 恒等于 `records` 长度（0 豁免）；`SlkTable` YAML schema 为 `source` / `headers` / `recordCount` / `records`、一律字符串不做数值 / 布尔推断（`EXPORT-YAML-SCHEMA.md:24-47,88`）；`docs/references/EXPORT-YAML-SCHEMA.md:95` 标题「12 张必需表」与 `:99-100` 表内 8+8=16 不自洽属文档口径待订正、以代码契约为准、归 `docs-owner` 处置、不替权威文档拍板计数；产物 MUST 只留 VM 本机 `local_data/`（`.gitignore:15,26,27,42,72` 已排除 `config.toml` / `*.mpq` / `*.slk` / `/local_data/`）、MUST NOT 入库（ADR 0001 / 0004）；验证见 `tasks.md` 1.1 / 1.2 / 5.1。

### Requirement: 可选自定义 schema txt 表与零真值核对报告

系统 SHALL 提供按主键匹配、不依赖行序的换表核对能力（区分新增 / 删除记录、新增 / 删除字段、已有字段值变化），MUST 令主键缺失 / 重复显式失败、比较不改输入；报告 SHALL 只含列名 / 枚举 / 计数 / 分档 / 核对方法与可复核证据锚，MUST NOT 含具体技能名 / rawcode / 数值真值。业务规则 `R6` / `R12.2`，相关 ADR 0001 / 0004。

#### Scenario: 按主键比较与报告零真值（R6 / R12.2 / ADR 0001 / ADR 0004）

- **WHEN** 核对脚本（跨平台 Python 放 `tools/scripts/*.py`，`os.name` 判平台差异、运行输出英文 / 注释中文、不写 `.ps1` / `.sh` / `.bat` / `.cmd`）对 `Units/AbilityData.yaml` 与 `Units/*MetaData.yaml` 做列名 / 枚举核对与换表比较
- **THEN** 系统 SHALL 按主键匹配、MUST NOT 依赖行序，MUST 区分新增 / 删除记录、新增 / 删除字段、已有字段值变化（借 `godot_warcraft3/tools/slk-export/README.md:7-16` 与 `tools/slk-export/src/compare-tables.mjs:5-45` 的「列名 + 主键 + 值变化分类」口径），主键缺失 / 重复 MUST 显式失败、比较 MUST NOT 改输入；列名字典只核 `cost1..` / `cool1..` / `dur1..` / `dataa1..datai1` / `targs1` / `hero` / `levels` / `reqLevel` / `levelSkip` / `Ucs1..4` 等列名与 `AbilityMetaData.slk` + `WorldEditStrings.txt` 的 `DataA..DataI` 解码结构 / `code` 分派键语义（`openwar3/docs/wc3-data-formats.md:85,117`、`tools/data-readme.md:171,175,179-184`），**不核具体数值真值结论**；报告 SHALL 沿用 `tools/scripts/gen_ability_audit.py` 与 `EXPORT-YAML-SCHEMA.md:44-47` 的 `AbilityAudit.yaml` 口径（只含计数 / 分档 / 关联单位数、写本机 `local_data/`、git 排除、不入库）、MUST NOT 含具体技能名 / 四字符 rawcode / 数值；`"-"` → NaN 与「缺列」→ 0 的区分、`d()` 兜底 ≠ 真值只作核对纪律格式对照（`openwar3/src/data/abilities.ts:2251-2278`、`src/sim/spells.ts:863-873`，均固定提交，[已核]）；验证见 `tasks.md` 2.1 / 2.2 / 2.3。

#### Scenario: 可选 txt 表不改 16 张必需表契约（R6 / R12.2 / ADR 0001 / ADR 0004）

- **WHEN** 为核对 `HeroAbilityLevelSkip` 等 txt 键而导出 `MiscGame.txt` / `WorldEditStrings.txt` 到本机
- **THEN** 系统 SHALL 复用 `crates/w3-export/src/export/txt.rs` 已有 txt 解析能力（`txt_tests.rs` 在）与 `EXPORT-YAML-SCHEMA.md:91-93` 自定义 schema（`[Section]` + `//` / `#` 注释 + `Key=Value`、统一输出 `SlkTable` 三列 `section` / `key` / `value`），MUST NOT 新增 16 张必需表契约（`:95-100` 明确 txt 不进必需表）；**本项目已有 `MiscGame.txt` 专用投射链但只覆盖 R5.3 七行伤害倍率**（`crates/w3-export/src/export/mod.rs:312-320` 可选输入、缺表回落中性空表；`misc.rs:127-137,174-205,394-401` 的 `DAMAGE_BONUS_KEYS` 七键 → `MechanismValues.yaml` 的 `damage_matrix`；`crates/w3-content/src/definitions.rs:1423-1428` 还原整数矩阵），它 MUST NOT 被写成「通用 txt 必需表消费路径」或「完全没有 `MiscGame.txt` 读取」；产物 MUST 只留本机、不入库；`UPSTREAM.md:114` 的「是否新增必需表 / 扩展该键消费路径」范围变化属设计待确认项、回到人拍板、不臆造；验证见 `tasks.md` 1.3 / 2.4。

### Requirement: A1 / A2 / B 三类拆分与不自行升级结论

系统 SHALL 把遗留 `[待核]` 数值真值分 A1 / A2 / B 三类登记并各给消法，MUST NOT 统一写成「本机导出表核对后运行时注入」，MUST NOT 自行把 `[待核]` 升级为 `[已核]` 或写死真值结论；A1 / A2 区分依据 MUST 标明 [取舍] 本项目导出 schema 约束、非上游事实。业务规则 `R6` / `R5.3` / `R12.4` / `S3`，相关 ADR 0001 / 0002 / 0004。

#### Scenario: A1 类 SLK 列与 ADR 0004 消法（R6 / R12.4 / ADR 0004）

- **WHEN** 核对 `reqLevel` / `levelSkip` 及四个 `d()` 保底对应的 `DataA..DataI` 槽位、`ACbc` 归并的 `Ucs1..4` 槽位
- **THEN** 系统 SHALL 登记为 A1 类（SLK 列、现有 16 张必需表已覆盖），消法写清「谁、用什么、怎么消」：由 `content-owner` + **人工**用本机合法 `Units/AbilityData.slk` / `AbilityMetaData.slk` / `WorldEditStrings.txt` 核对后运行时注入、不冻结进编译期常量（ADR 0004）；`reqLevel` / `levelSkip` 与 `openwar3/docs/wc3-data-formats.md:85` / `tools/data-readme.md:171` 列名互证、`dataa{L}..datai{L}` 空值语义按 `openwar3/src/data/abilities.ts:1688-1703,2247-2278` 只作格式对照，MUST NOT 据 `openwar3` 自述 / 实测结论冒充本项目已验证事实或 WC3 玩法 / 数值 / 规则事实（`UPSTREAM.md:104,106`）；结论 MUST 待人工拍板、不冒充已核；验证见 `tasks.md` 3.1。

#### Scenario: A2 类 txt 键范围前提与 B 类参考缺口（R6 / R5.3 / R12.4 / ADR 0004 / UPSTREAM.md:114）

- **WHEN** 核对 `HeroAbilityLevelSkip` 与 `POLARITY_DAMAGE_SHARE=0.5` / `CREEP_HERO_RESIST_LEVEL=6`
- **THEN** 系统 SHALL 把 `HeroAbilityLevelSkip` 登记为 A2 类（`Units\MiscGame.txt [Misc]` INI 键、非 SLK 列；`openwar3/src/data/gameplayConstants.ts:5-8,129-130`、`docs/wc3-data-formats.md:112-117`、`tools/verify-gameplay-constants.mjs:30-40` 的 `parseMiscIni` 确证非 SYLK）：该键既不在 16 张必需表契约、也不在现有 `DamageBonus*` 专用投射覆盖内，而**运行时注入槽位已存在**（`crates/w3-core/src/ability_deep_predicate_helpers.rs:607-614` 的 `slot_fallback` / `required_level` / `level_skip` 标「运行时注入，不冻结」、`:613` 点名该键、`:54-60` 模块头并列 [待核]）；缺的是「该键 → `level_skip` 槽位」的导出 / 消费路径，故 MUST 登记「是否新增 txt 必需表 / 扩展该键消费路径」为范围前提与设计待确认项（`【待确认】`）、按 `UPSTREAM.md:114` 回人拍板，MUST NOT 写成「由现有导出表核对后注入」「新建注入槽位」或「完全没有 `MiscGame.txt` 读取」；B 类（0.5 与 6）SHALL 登记为「无 SLK 导出列、[待核] + 参考缺口 + `【待确认】`」：`openwar3/src/sim/spells.ts:863-873`（`:865` 原文 "The tooltip's word, not a column"）、`:856-859`（patch 1.03 note）、`tools/verify-gameplay-constants.mjs:20,74,94,138,161,179` 的 `SOURCE` 固定 `gameplayConstants.ts`、`parseTsBlock` 只解析其 `export const` 块、从不核 `spells.ts`，故消法只能是原版客户端 tooltip / 字符串明文核对或保持合成中性值、按 `UPSTREAM.md:114` 回用户拍板，MUST NOT 写成「导出表核对后运行时注入」、不冒充已验证、不自作主张判定与 `WC3-MELEE-RULES.md` 的 `R-x.y` 口径；本批相对 C28 的真正增量是把既有消法里隐含的导出范围变化显式拍板（A2 扩展前提）与 B 类参考缺口登记，MUST NOT 写成「首次登记这些 [待核]」（C28 `decision-memo.md:47,61` 已有登记、列了 `MiscGame.txt` 但未写「需扩展导出契约 / 新增该键消费路径」）；验证见 `tasks.md` 3.2 / 3.3。

#### Scenario: 诚实边界与三态不升级（R6 / R12.4 / §8 / §3）

- **WHEN** 收口本批核对能力、证据与结论
- **THEN** 系统 SHALL 只登记「可复核的导出 / 核对能力与证据、结论待人工拍板」，按 `CODEBUDDY.md §8`「无证据项 MUST NOT 写成用户已确认、不拿沉默当授权」与 §3「`[待核]` 只留数值真值需本机导出数据 / 原版客户端核对、真窗口人工验收 / CI 双平台两类」；MUST NOT 把 `[待核]` 数值真值升级为 `[已核]`、写死结论、把真值写进编译期常量 / `FrozenDefinitions` 默认值 / 任何提交物；`[待核]` 只留 A1 / A2 / B 三类与真窗口人工验收 / CI 双平台；实现状态仍按 `WC3-MELEE-RULES.md` 附录三态判定「部分落地」、不升级、不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；`R1.4` 特别校验编号（建筑 / 树木 / 金矿 / 资源点 MUST NOT 响应 `Move`）本批不涉及、口径不变；验证见 `tasks.md` 3.4 / 5.1。

### Requirement: `ACbc` 归并数据依据登记与结论待人工拍板

系统 SHALL 为 `ACbc` 归并登记来自本机合法导出表与只读参考项目的数据依据与证据锚，MUST NOT 静默归并、臆造或自行拍板登记独立 code。业务规则 `R6` / `S3`，相关 ADR 0001 / 0004；`healWave` 不在本批范围。

#### Scenario: ACbc 归并依据与结论待拍板（R6 / S3 / ADR 0001 / ADR 0004）

- **WHEN** 以 `AbilityMetaData.slk` + `WorldEditStrings.txt` 的 `code` 分派键 / `useSpecific` 槽位语义与本机合法 `Units/AbilityData.yaml` 核对 `ACbc`
- **THEN** 系统 SHALL 登记「`openwar3/tools/data-readme.md:175`（"The decoder ring"）、`:179-184`（"`code` is the dispatch key"；"`DataA..DataI` mean nothing on their own"；"Two abilities sharing a `useSpecific` value share an engine implementation and column meaning"）与 `openwar3/src/sim/spells.ts:897`（`ACbc` 仅注释列为 `ANbf` BREATH 族 creep 技能、注册表无独立键）只证槽位语义共享、不给数值真值」的数据依据与证据锚；`WarsmashModEngine`（AGPLv3）`MutableObjectData.java:411-428` 的 `urac`/`arac`/`frac`/`grac` 仅作 race 字段语义参考、禁止复制代码、不引 Java / LibGDX 依赖；`ACbc` 归并是否登记独立 code 属 C26 待确认项（C26 `decision-memo.md:43`「本机合法导出表核对 + 人拍板」）、结论 MUST 待人工拍板、不静默归并、不臆造；`healWave` MUST NOT 纳入本批；验证见 `tasks.md` 4.1。

### Requirement: 确定性契约零影响、零资产入库与文档同步诚实边界

系统 SHALL 保持确定性契约、内容身份与资产合规边界零改动，MUST 如实登记 golden hash 口径；规则 / 移植文档同步结论 SHALL 成文期给「需同步」、MUST NOT 预填执行结论与验证数字。业务规则 `R12.2` / `R12.4` / §14 第 5 条，相关 ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 三版本号 / 四处同步 / 内容身份零改动（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 本批导出 / 核对能力落地并与既有确定性契约并跑
- **THEN** 系统 SHALL 不新增 / 不改 `w3-core` 权威状态、不 bump 三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`（仍 29）、不改四处同步（`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `restore_snapshot` / `first_difference()`）/ `compute_defs_hash` 布局与内容身份 / `SPELLAPI_PRIMITIVE_RULES` 244 条·188 code / `SpellApiAction` 37 变体 / `EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()` 码 0–20 / `HEADER_LEN == 25` / ADR 0005 canonical 线格式；编译期静态表按 C9 先例不进 `compute_defs_hash`（已知限制）；`w3-content` 原始 `f64` 坐标仍是冻结输入、不进快照与哈希；`w3-core` MUST NOT 依赖 `w3-content` / 上层；golden hash 按 C14–C28 口径若实现不涉及权威态变化则如实登记「不重取 / 沿用 29 基线」、MUST NOT 冒充逐字节不变也不冒充已换值；本批不改 `crates/w3-core/` 确定性代码、无 `tests/determinism.rs` 重跑义务，实施期若触及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；**C20–C28 九个 active change 与归档件 MUST 零改动**（会解锁规格门重审、九指纹失配）；验证见 `tasks.md` 5.1 / 5.2。

#### Scenario: 零资产扫描与规则 / 移植文档同步诚实边界（R12.2 / §14 第 5 条 / ADR 0001）

- **WHEN** 收尾做零资产扫描、玩法规则文档同步核对与移植文档同步登记
- **THEN** 系统 SHALL 令 `git ls-files` 无 MPQ / SLK / 派生导出数据 / `local_data/`、`config.toml` gitignored（`.gitignore:15,26,27,42,72`，`verify_all.py::asset_scan()`），入库的只有自研工具代码 / schema 文档 / 跨平台 Python 核对脚本 / 只含列名·枚举·计数·分档·证据锚的报告（ADR 0001 2026-12-26 复核记录）；玩法 change 收尾 SHALL 按 `WC3-MELEE-RULES.md §14` 第 5 条给「## 规则文档同步」结论「需同步」并更新附录「规则 → 实现覆盖对照」与 §15 变更记录（成文期 MUST NOT 预填执行结论与验证数字、不冒充已执行），由 `verify_all.py::rule_doc_sync_check()` 把结构、由 `critic` 清单第 13 项复核语义；`docs/porting/**` 触及 token `openwar3`、归档前 MUST 由 `port-doc-syncer` 按 `config.yaml` 的 `rules.tasks` 移植文档契约（文档类别 / front matter `status` / `owner` / `token` / `updated` / `docs/porting/00-索引.md` 登记位置 / `check_porting_docs.py` 验证）同步并按 `CODEBUDDY.md §9` mermaid 规则补图（图按符号名定位、`路径:行号` 只作溯源锚、图围栏 ≤80 行、不贴上游代码片段）；真窗口人工验收 / CI 双平台归人工或 VM、不代签；VM 全量验收（`cargo test --workspace --no-fail-fast` / `cargo fmt --all -- --check` / 各 check 脚本 / `openspec validate --specs` / 本机只读结构校验）一律 Debian13 VM（`ssh vm-debian13-xfce-01`，`/srv/rust_dazhang`，cargo `/root/.cargo/bin/cargo`，`rust-toolchain.toml` 固定 1.101.0）；验证见 `tasks.md` 5.1 / 6.1 / 6.2 / 6.3。

### Requirement: 最后 11 个固有盲区 code 的运行时动作承接

系统 SHALL 逐 code 承接 C23 后剩余 11 个固有盲区 code，使 213 真 code 全部有明确承接；施法 `ctx`（`target_id` / `x` / `y`，Q47.16 整数原始值）与相应权威字段 MUST 进入状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 24→25）四处同步，三版本号 24→25、ADR 0005 线格式随动。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则 `WC3-MELEE-RULES.md` `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`（`R1.4` 特别校验）。实现状态仍按三态判定「部分落地」、不升级、不冒充逐项语义对齐。

#### Scenario: 11 条逐 code 分派形状与施法 ctx 三字段（R6 / R7.6 / R5.3 / ADR 0001 / ADR 0004）

- **WHEN** 按 `reference-researcher` 参考对照报告与 `openwar3-archaeologist` 考古对照报告的 11 键 handler 逐条实测（`spells.ts`：`Adev`:2278 / `ACdv`:2285 → `devourSpell`:1491；`Ambt`:3430；`Auns`:3735-3739；`Amed`:4090-4092；`ANsl`:4692-4699；`Agra`:4741；`Asac`:4843-4849；`Atlp`:4871-4874；`Atdp`:4876；`AIdm`:4948-4952；`SPELL_HANDLERS`:1696、`type Handler`:738、`SpellApi`:36、`CastContext`:721-723、`d(lvl,i,def=0)`:870-873、`lv(def,rank)`:5100-5102）落编译期逐 code 分派形状
- **THEN** 系统 SHALL 登记 **11 条 / 11 code**（按 code 字面量升序、逐条唯一、全在 213 真 code 白名单内），逐条中文注释登记上游动作形状与依据；系统 SHALL 引入施法 `ctx` 三字段 `target_id` / `x` / `y`，对应 `CastContext`:721-723 的 TS `number` 字段形状，但本项目坐标 MUST 一律用 `SimFixed` Q47.16 整数原始值、MUST NOT 引 `f64` / `HashMap` / 墙钟 / 独立随机源 / IO；`SPELLAPI_PRIMITIVE_RULES` **244 条 / 188 unique code**、`SpellApiAction` 37 变体、`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（C2 码 0–20）MUST 逐字节不动、MUST NOT 新增 `EffectKind` 码与 proto 变体（如需新增 `GameplayCommandKind` / proto tag MUST 显式登记并说明 ADR 0005 canonical 线格式随动与 `PROTOCOL_VERSION` bump 口径、回到人拍板）；`d()` 默认值 / `lvl.area` 等数值真值 MUST NOT 冻结进编译期默认常量（ADR 0004）；规则组 / 新模块 SHALL 守 `check_code_budget.py` 单文件 2000 行 / 单函数 200 行；MUST NOT 复制 TS 源文件 / 引明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / 依赖或子模块；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: 槽位真值运行时注入与早退判据形状（R6 / R12.2 / ADR 0004）

- **WHEN** 11 code 的运行时动作读取等级槽位真值（如 `Auns`:3735-3739 的 `unsummonBuilding(...,d(lvl,0,0.5),d(lvl,1,50))` 槽 0 ratio / 槽 1 step、`AIdm`:4948-4952 的 `if(lvl.area>0) fellTrees(...)`、`Agra`:4741 的 `grabTree(caster,def,rank,ctx.x,ctx.y)`）与早退判据（`devourSpell`:1492-1493 的 `!t||!api.hostile||t.building||t.isHero`、`Asac`:4843-4849 的 `!t||t.isHero||t.building||!caster.building`、`Atlp`:4871-4874 的 `!t||t===caster||t.owner!==caster.owner||t.flying`、`ANsl`:4692-4699 的 `lvl.summon && t.typeId!==lvl.summon`）
- **THEN** 槽位真值 MUST 运行时读本机合法导出表注入、不冻结进编译期默认常量（ADR 0004），派生口径沿用 `level.data[slot]` 与既有 `AbilitySemantic.value_slot`；早退判据系统 SHALL 只承接既有 `context.target` / `AbilityTargetKind::Entity` / `cast_targs_mask`（`crates/w3-core/src/sim_match_combat.rs:1253` 的 `conditional_effects()` 调用点）、`AbilityTargetKind`（`ability_system.rs:944`）与 `("tree", TargetWord::Tree)`（`ability_targeting.rs:105`）可表达的判据形状，MUST NOT 引 `getUnit` · `hostile` · `lv` 深层判据 / `api.hostile` / `Math.hypot` / `Infinity` 半径；`SPELLAPI_PRIMITIVE_RULES` 244 条与 `spellapi_effects()` / `spellapi_rules_by_code()` / `conditional_effects()` 三函数体与签名逐字节不动、双门控 + 槽位配对语义与 C10 六条精确规则优先不变、无 `.or_else` 绕过、单一查表出口与单一追加点；数值真值 [待核] 只留需本机导出核对一类并写清消法；验证见 `tasks.md` 2.2 / 3.2 / 4.2。

#### Scenario: 权威运行态承接与帧结算、复用既有等价权威态（R6 / R12.2 / ADR 0002）

- **WHEN** 在既有每帧消费点按稳定 `EntityId` 序承接 11 code 的 `devour` / `setReplenishTarget` / `unsummonBuilding` / `dropHeldCorpses` / `removeFromGame` / `grabTree` / `sacrificeInto` / `boardPilot` / `dropPilots` / `fellTrees` 及其逐帧 `tick*` 结算（`world.ts`：`setReplenishTarget`:24644 → `well.replenishTargetId`，`tickReplenish`:17617-17670；`unsummonBuilding`:11322-11342；`grabTree`:21190-21207 → `caster.warClub`；`sacrificeInto`:7425-7438 → `pit.building.queue`；`boardPilot`:24745 → `issueGarrison`:7825 / `cargoHold`:7712-7725 归一 `"Acar"`:7722；`dropPilots`:24746-24748；`dropHeldCorpses`:24363-24374 / `claimCorpses`:24330-24349；`removeFromGame`:24720；`fellTrees`:24764 → `fellTreesInternal`:24794-24803；`devour`:24625 → `devourInternal`:17978-17992 / `tickDevour`:17995-18020；`spellApi`:24544）
- **THEN** 系统 SHALL 优先复用既有等价权威态以减少新增字段：`FactionMechanicsState.moon_wells: BTreeMap<EntityId,i64>`（`crates/w3-core/src/faction_mechanics.rs:474`）、`corpses: BTreeMap<EntityId,u32>`（`:466`）、`advance_faction_mechanics_moon_wells`（`sim_match_items_faction.rs:1468`）、`faction_bind_moon_well`（`:1646`）、`RaiseCorpse` / `ConsumeCorpse` / `BindMoonWell` 命令（`gameplay.rs:1989,1995,2018`）、`melee_mechanisms.moon_well_charges`（`:456`）、`CastPoint` / `CastArea` / `CastDirection` 命令（`gameplay.rs:2069,2076,2084`）；结算 MUST 用 30 Hz 整数帧与稳定 `EntityId` 序、MUST NOT 引 `api.rng()`（`spells.ts:37`）/ `tick(dt)` 浮点秒制（`world.ts:25873`）/ `Math.hypot`（`spells.ts:1127,1160`；`world.ts:4751,5536`）/ `emitEffect`（`:199,1495`）/ `this.corpses`（`world.ts:9336`）/ `ctx.wave` 预算重入（`:726-727`）/`BuildJob.timeLeft` 浮点时长 / `Infinity` 半径；借上游「槽位真值运行时注入、稳定序遍历（`world.ts:17996,24365`）、整数帧结算」形状，MUST NOT 新增帧阶段或独立随机源、MUST NOT 改 `step()` 既有阶段顺序、`Settlement` / `notify_creep_death` 单一死亡登记口径不变；`SUMMON_FALLBACK`:1257-1260 只服务 `AUcb` / `ANef`、MUST NOT 纳入这 11 code；验证见 `tasks.md` 3.1 / 3.2 / 4.2。

#### Scenario: 新权威运行态字段进四处同步与三版本号 24→25（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 因施法 `ctx` 与相应权威运行态字段引入而同步确定性契约（`docs/decisions/0002-determinism.md:194` 四处同步口径、`docs/decisions/0005-protobuf-payload.md:34-44` canonical / `PROTOCOL_VERSION` 口径）
- **THEN** 新增权威状态字段 MUST **同时**进入 `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照（帧提交后的完整状态、头部含 `defs_hash` / `content_hash`） / `restore_snapshot` / `first_difference()` 四处同步；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION`（`crates/w3-core/src/snapshot.rs:205-206`） / `PROTOCOL_VERSION`（`crates/w3-net/src/packet.rs:105`） MUST 由 24 bump 到 **25**（`snapshot.rs:201` 记 23→24 全套同步先例），旧 v24 及更早快照 / 回放 / 网络包按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移；`compute_defs_hash` 布局与内容身份 MUST 不变，编译期静态表按 C9 先例不进 `compute_defs_hash`（已知限制）；ADR 0005 canonical 线格式随动（`字段编号只追加、不复用、不改名`、`repeated` + 显式顺序、禁止 unknown fields 透传、禁止非规范 varint），如需新增 proto tag / `GameplayCommandKind` MUST 显式登记并说明随动口径、回到人拍板、不臆造；`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（码 0–20）、`ABILITY_BEHAVIOR_BITS` 稳定位序逐字节不动；验证见 `tasks.md` 3.1 / 4.3 / 4.4 / 5.1。

#### Scenario: 双实例逐帧哈希 / 快照一致与 first_difference()（R12.2 / R12.4 / ADR 0002）

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进含 11 code 运行时动作与新权威字段的逐帧结算
- **THEN** 双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，bump 后 25）MUST 一致、`first_difference()` MUST 为 `None`、恢复一致；golden hash SHALL 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C23「按新实现两次实跑复核同值」口径，因新增权威字段与结算取值可能变），MUST NOT 沿用旧值或冒充逐字节不变 / 已换值；`rust-toolchain.toml` 固定 1.101.0 / rustfmt 1.12.0，本批 Unix VM 验收与 CI 同版；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；跨平台确定性仍按 ADR 0002 复核记录口径、不声称全平台达成；验证见 `tasks.md` 4.3 / 4.4 / 5.1。

#### Scenario: 缺表 / 未登记 code / 合成 fixture 回落 C23 链与 R1.4 不可移动性（R6 / R1.2 / R1.4 / R12.2）

- **WHEN** 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture 推进效果链，且含 11 code 命中 / 未命中帧
- **THEN** 未命中 MUST 逐字节回落 C23 链；命中派生 MUST 按稳定 `EntityId` 序与既有 `EffectDef` 组合结算、不新增帧阶段 / 独立随机源；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（`R1.4` 特别校验，可移动性由定义层数据决定、MUST NOT 用名字 / 段位白名单，`R1.2`）；`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变；`ABILITY_BEHAVIOR_BITS` 稳定位序与 C10 六条精确规则优先 MUST 不变、无 `.or_else` 绕过；验证见 `tasks.md` 3.2 / 4.2 / 4.3。

#### Scenario: 213 code 归属口径演进与不新增 EffectKind 码 / proto 变体（R6 / R7.6 / §14 第 5 条）

- **WHEN** 收口 C23「11 code 属固有盲区 / 剩 11 code / 213 code 归属 188/14/11」口径并登记本批承接后的归属
- **THEN** 系统 SHALL 如实登记 **11 code 已承接、剩 0 个固有盲区**，213 code 归属口径由 **188/14/11 → 11 已承接、剩 0 个固有盲区** 推进（口径推进、非翻案；`docs/porting/**` 按 `feedback_porting_docs_stay_current` 就地订正正文与计数、不追加订正段、不重编号，`00-索引.md` C23 历史同步段不追溯改写）；**244 条 ≠ 213 code 不冒充逐项对齐**；MUST NOT 新增 `EffectKind` 码与 proto 变体（如需新增 `GameplayCommandKind` / proto tag MUST 显式登记并说明 ADR 0005 随动与 `PROTOCOL_VERSION` bump 口径、列入待确认项由人拍板）；C23 已把 14 类光环深层 `stat_mod` 种类登记为已知限制、本批 MUST NOT 冒充已实现；实现状态仍按三态判定「部分落地」、不升级；验证见 `tasks.md` 3.2 / 6.1 / 6.2。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-core/tests/ability_cast_context_actions.rs`（≥8 项）逐项核 11 条分派升序 / 唯一 / 白名单、`ctx` 三字段与 Q47.16 整数原始值、槽位真值运行时注入不冻结、早退判据形状、新权威运行态字段进四处同步与三版本号 24→25、双实例逐帧哈希 / 快照一致、`first_difference()` 为 `None`、golden hash 两次实跑、`R1.4` 不可移动性不动，并按 VM 全量测试失败输出逐项适配既有回归（只改期望、保留元断言与稳定序语义）
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让表非稳定序 / 混入未登记 code / 新增 `EffectKind` 码 / 新权威字段漏进四处同步 / `f64` 混入 / 缺 ctx 早退失效等缺陷态必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`「## 验证记录」）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，bump 后 25）一致、`first_difference()` 为 `None`；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.1 / 4.2 / 4.3 / 4.4 / 5.2。

#### Scenario: 中性夹具、已知限制与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对参考对照两层标记、不借鉴清单与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C23 链；如实登记 `SpellApi` 运行时 `ctx.wave` 预算重入 / `WaveImpact` 对象展开 / `api.rng()` 独立随机流 / `tick(dt)` 浮点秒制 / `Math.hypot` 几何 / `this.corpses` / `emitEffect` 表现层 / `getUnit` · `hostile` · `lv` 深层判据 / 14 类光环深层 `stat_mod` 种类 / 编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；`[待核]` 只留数值真值需本机导出核对与真窗口人工验收两类并写清「谁、用什么、怎么消」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 3.2 / 4.3 / 5.1 / 6.1 / 6.3。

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

### Requirement: 14 个 AURA_BUFFS 光环深层语义承接

系统 SHALL 逐 code 承接 C23 只做静态形状的 14 个 `AURA_BUFFS` 光环深层语义；新增 stat 种类与权威字段 MUST 进入状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（25→26）四处同步，三版本号 25→26、ADR 0005 线格式随动。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则 `WC3-MELEE-RULES.md` `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`（`R1.4` 特别校验）。本批属已知限制收口、非新增 code 承接；244 条 ≠ 213 code 不冒充逐项对齐，三态「部分落地」不升级。

#### Scenario: 14 条逐 code 深层语义规则组与新 stat 种类（R6 / R7.6 / R5.3 / ADR 0001 / ADR 0004）

- **WHEN** 按 `reference-researcher` 参考对照报告与 `openwar3-archaeologist` 考古对照报告的 `AURA_BUFFS`:5288-5355 逐 code 实测落编译期逐 code 深层语义规则组（`AuraEffect` 8 字段 `spells.ts:5261-5283`、`BuffKind` `world.ts:729-742`、`d(lvl,i,def)`:870-873、`lv(def,rank)`:5100-5102）
- **THEN** 系统 SHALL 登记 **14 条 / 14 code**（**按 code 字面量升序、逐条唯一、全在 213 真 code 白名单内**：`AEah AEar AHab AHad AOac AOae AUau AUav Aabr Aakb Aapl Aarm Aasl Aoar`），逐条中文注释登记上游 kind / 主槽 / 双列次槽 / 标记与依据（`AEah` thorns :5308；`AEar` damagePct rangedOnly :5298；`AHab` manaRegen d(0,0.75) :5290；`AHad` armor d(0,1.5) :5289；`AOac` damagePct :5299；`AOae` haste 双列 d(0,0.1)/d(1,0.05) :5293；`AUau` haste+hpRegen 两条 effect :5294-5297；`AUav` lifesteal meleeOnly :5300-5307；`Aabr` hpRegen pctOfMax :5337；`Aakb` damagePct :5309；`Aapl` dot duration d(0,120)+undispellable+唯一 hostile :5310-5317；`Aarm` manaRegen pctOfMax :5338；`Aasl` haste 或 slow 符号分支 d(0,-0.6)/d(1,0) :5348-5354；`Aoar` hpRegen pctOfMax :5336）；系统 SHALL 新增 armor / manaRegen / hpRegen / haste / damagePct / lifesteal / thorns / dot / pctOfMax 派生 stat 账本，算术 MUST 用 `SimFixed` Q47.16 整数（乘法 i64 乘后 `>>16`）、MUST NOT 引 `f64` / `HashMap` / 墙钟 / 独立随机源 / IO；`SPELLAPI_PRIMITIVE_RULES` **244 条 / 188 unique code**、`SpellApiAction` 37 变体、`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（码 0–20）MUST 逐字节不动；槽位真值 / 倍率 / radius / duration MUST NOT 冻结进编译期默认常量（ADR 0004）；规则组 / 新模块 SHALL 守 `check_code_budget.py` 单文件 2000 行 / 单函数 200 行；MUST NOT 复制 TS 源文件 / 引明文词表真值 / `war3map.w3a` 覆盖 / JASS VM / 依赖或子模块；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: 槽位真值运行时注入、每帧重算派生与同组最强去重（R6 / R12.2 / ADR 0002 / ADR 0004）

- **WHEN** 14 code 的深层语义读取等级槽位真值（`d(lvl,i)` 主槽 / `value2` 双列次槽）、`recomputeStats` 逐 kind 派生（`world.ts:16425-16426,16449,16483,16563,16603,16609,16612,16629`）与同组多源同帧判据（`auraPassHeld`:18450-18460、`auraGroup="${code}:${kind}"`:18314、`AURA_EFFECTS` WeakMap:4236）
- **THEN** 槽位真值 MUST 运行时读本机合法导出表注入、不冻结进编译期默认常量（ADR 0004），派生口径沿用 `level.data[slot]` 与既有 `AbilitySemantic.value_slot`；系统 SHALL 按 **每帧重算派生、按组去重取最强、不叠加** 的等价形状结算（`Settlement::stat_mod`）、MUST NOT 每帧 `saturating_add` 到永久账本、MUST NOT 让同组多源叠加；`dot` 每帧伤害 SHALL 走 `tickBuffs`:17391-17395 等价整数帧结算路径；`SPELLAPI_PRIMITIVE_RULES` 244 条与 `spellapi_effects()` / `spellapi_rules_by_code()` / `conditional_effects()` 三函数体与签名逐字节不动、双门控 + 槽位配对语义与 C10 六条精确规则优先不变、无 `.or_else` 绕过、单一查表出口与单一追加点；数值真值 [待核] 只留需本机导出核对一类并写清消法；验证见 `tasks.md` 2.2 / 3.1 / 4.2。

#### Scenario: 受益集判据（radius / 三解 side / rangedOnly / meleeOnly / pctOfMax / undispellable / duration）（R6 / R12.2 / ADR 0002）

- **WHEN** 在既有每帧消费点（`crates/w3-core/src/sim_match_world.rs:1361`）承接 `applyAuras`:18081 → `auraSources`:18354-18372 → `lvl.area || 900`:18108 → `r2=radius*radius`:18139 / `dx*dx+dy*dy>r2`:18159-18161 → `auraSide` 三解 :18327-18339（由 `targs1` 旗标）→ `targetAllowed`:18797 → `applyBuffInternal`:18183 的等价受益集判据
- **THEN** `radius` MUST 用**整数平方比较**、MUST NOT 引 `Math.hypot`（`world.ts:4751,5536`）或 `Infinity` 半径；敌我**三解 side** SHALL 由既有旗标派生、按稳定 `EntityId` 序结算；`rangedOnly`:18171 / `meleeOnly`:18176,:18264-18267 需权威 `weapon.ranged` / enabled-weapons 标记（`ranged=!!t.weapon?.ranged`:18168）；`pctOfMax` 时 `value=e.value*(manaRegen?t.maxMana:t.maxHp)`:18179 需目标 `max_hp` / `max_mana` 参与解析且 MUST 用 Q47.16 定点乘算；`undispellable` / `duration` / aura-TTL（`spells.ts:1384-1385` `survivesDispel`、`AURA_TICK`:3911 / `AURA_REFRESH`:3916）需 `BuffInstance` 增旗标与**整数刷新时钟**、`timeLeft` MUST NOT 用浮点；三解 side / radius / duration 需 `AuraState` 增字段（`gameplay.rs:1805`、`auras: BTreeMap<u32,AuraState>`:2660、`ability_aura_broadcast.rs:229` 派生）；结算 MUST 用 30 Hz 整数帧与稳定 `EntityId` 序、MUST NOT 引 `api.rng()`（`spells.ts:37`）/ `tick(dt)` 浮点秒制（`world.ts:25873`）/ `auraClock -= dt`（`:26136-26138`）/ `emitEffect`（`spells.ts:199,1495`）表现层、MUST NOT 新增帧阶段或独立随机源、MUST NOT 改 `step()` 既有阶段顺序、`Settlement` / `notify_creep_death` 单一死亡登记口径不变；14 光环不在 `SPELL_HANDLERS`:1696、走 `AURA_BUFFS[ab.code]` 分派（`world.ts:18093`）；验证见 `tasks.md` 2.2 / 3.1 / 4.2。

#### Scenario: 新权威字段进四处同步与三版本号 25→26（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 因新增 stat 种类与权威字段而同步确定性契约（`docs/decisions/0002-determinism.md:194` 四处同步口径、`docs/decisions/0005-protobuf-payload.md:34-44` canonical / `PROTOCOL_VERSION` 口径）
- **THEN** 新增权威状态字段 MUST **同时**进入 `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照（帧提交后的完整状态、头部含 `defs_hash` / `content_hash`） / `restore_snapshot` / `first_difference()` 四处同步；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION`（`crates/w3-core/src/snapshot.rs:214-215`） / `PROTOCOL_VERSION`（`crates/w3-net/src/packet.rs:110`） MUST 由 25 bump 到 **26**（`snapshot.rs:208-214` 记 24→25 全套同步先例），旧 v25 及更早快照 / 回放 / 网络包按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移；`compute_defs_hash` 布局与内容身份 MUST 不变，编译期静态表按 C9 先例不进 `compute_defs_hash`（已知限制）；ADR 0005 canonical 线格式随动（`字段编号只追加、不复用、不改名`、`repeated` + 显式顺序、禁止 unknown fields 透传、禁止非规范 varint），如需新增 proto tag / `GameplayCommandKind` MUST 显式登记并说明随动口径、回到人拍板、不臆造、列入待确认项；`EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()`（码 0–20）、`ABILITY_BEHAVIOR_BITS` 稳定位序、`auras` 的 `BTreeMap` 稳定序与 FNV-1a 显式字节编码逐字节不动；验证见 `tasks.md` 3.2 / 4.3 / 4.4 / 5.1。

#### Scenario: 双实例逐帧哈希 / 快照一致与 first_difference()（R12.2 / R12.4 / ADR 0002）

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进含 14 条深层语义规则组、新 stat 账本与新权威字段的逐帧结算
- **THEN** 双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，bump 后 26）MUST 一致、`first_difference()` MUST 为 `None`、恢复一致；golden hash SHALL 按新实现两次实跑复核（固定脚本中性夹具、沿用 C14–C24「按新实现两次实跑复核同值」口径，因新增权威字段与结算取值可能变），MUST NOT 沿用旧值或冒充逐字节不变 / 已换值；`rust-toolchain.toml` 固定 1.101.0 / rustfmt 1.12.0，本批 Unix VM 验收与 CI 同版；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；跨平台确定性仍按 ADR 0002 复核记录口径、不声称全平台达成；验证见 `tasks.md` 4.3 / 4.4 / 5.1。

#### Scenario: 缺表 / 未登记 code / 合成 fixture 回落 C24 链与 R1.4 不可移动性（R6 / R1.2 / R1.4 / R12.2）

- **WHEN** 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture 推进效果链，且含 14 code 命中 / 未命中帧
- **THEN** 未命中 MUST 逐字节回落 **C24 链**；命中派生 MUST 按稳定 `EntityId` 序与既有 `EffectDef` 组合结算、不新增帧阶段 / 独立随机源；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（`R1.4` 特别校验，可移动性由定义层数据决定、MUST NOT 用名字 / 段位白名单，`R1.2`）；`Settlement` / `notify_creep_death` 单一死亡登记口径 MUST 不变；`ABILITY_BEHAVIOR_BITS` 稳定位序与 C10 六条精确规则优先 MUST 不变、无 `.or_else` 绕过；验证见 `tasks.md` 3.3 / 4.2 / 4.3。

#### Scenario: 已知限制收口与不新增 EffectKind 码 / proto 变体（R6 / R7.6 / §14 第 5 条）

- **WHEN** 收口 C23 / C24「14 类光环深层 `stat_mod` 种类属已知限制」并登记本批承接后的口径
- **THEN** 系统 SHALL 如实登记本批为**已知限制收口、不是新增 code 承接**：C24 后 **213 真 code 全部有明确承接、剩 0 个固有盲区** 结论不变、`SPELLAPI_PRIMITIVE_RULES` 244 条 / 188 code 与 `SpellApiAction` 37 变体不变、**244 条 ≠ 213 code 不冒充逐项对齐**；`docs/porting/**` 按 `feedback_porting_docs_stay_current` 就地订正 C23 / C24 正文与计数为「C25 已承接」、不追加订正段、不重编号，`00-索引.md` C24 历史同步段不追溯改写；知识库图形化表达 SHALL 按 `CODEBUDDY.md §9` mermaid 规则（图按符号名定位、`路径:行号` 只作复核锚、不贴上游代码片段）；MUST NOT 新增 `EffectKind` 码与 proto 变体（如需新增 `GameplayCommandKind` / proto tag MUST 显式登记并说明 ADR 0005 随动与 `PROTOCOL_VERSION` bump 口径、列入待确认项由人拍板）；实现状态仍按三态判定「部分落地」、不升级；不改 `R-x.y` 条文 / S1–S6 与 N1–N6 范围 / 参考项目数量；验证见 `tasks.md` 3.3 / 6.1 / 6.2。

#### Scenario: 专项回归与形态①双证据（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 新增专项回归 `crates/w3-core/tests/ability_aura_deep_effects.rs`（≥8 项）逐项核 14 条规则组升序 / 唯一 / 白名单、槽位真值运行时注入不冻结、受益集判据、新权威字段与 stat 种类进四处同步与三版本号 25→26、双实例逐帧哈希 / 快照一致、`first_difference()` 为 `None`、golden hash 两次实跑、`R1.4` 不可移动性不动，并按 VM 全量测试失败输出逐项适配既有回归（只改期望、保留元断言与稳定序语义）
- **THEN** 覆盖与回落 MUST 有「测试内构造反例 + 元断言防退化」（让表非稳定序 / 混入未登记 code / 新增 `EffectKind` 码 / 新权威字段漏进四处同步 / 每帧叠加 `stat_mods` / `f64` 混入 / radius 用开方比较等缺陷态必失败、新实现必通过），并 MUST 有 `CODEBUDDY.md §5` 形态①「刻意改坏被测代码 A-B 验红」第二证据（VM 内改坏得 `FAILED`、恢复后全绿，命令输出回填 `decision-memo.md`「## 验证记录」）；专项 SHALL 含双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，bump 后 26）一致、`first_difference()` 为 `None`；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；验证见 `tasks.md` 4.1 / 4.2 / 4.3 / 4.4 / 5.2。

#### Scenario: 中性夹具、已知限制与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 空表 / 合成夹具推进，并核对参考对照两层标记、不借鉴清单与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C24 链；如实登记 `SpellApi` 运行时 `ctx.wave` 预算重入 / `WaveImpact` 对象展开 / `api.rng()` 独立随机流 / `tick(dt)` 浮点秒制 / `auraClock -= dt` / `Math.hypot` 几何 / `emitEffect` 表现层 / `getUnit` · `hostile` · `lv` 深层判据 / 编译期静态表不进 `compute_defs_hash` 为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；`[待核]` 只留数值真值需本机导出核对与真窗口人工验收两类并写清「谁、用什么、怎么消」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 3.3 / 4.3 / 5.1 / 6.1 / 6.3。

### Requirement: 随机流口径就地订正与单一随机源边界

系统 SHALL 把 `api.rng() 独立随机流` 的错误预设就地订正为「上游其实是单一随机流 + 抽取计数回放校验」，MUST NOT 新增 per-skill 独立流或独立随机源。业务规则 `WC3-MELEE-RULES.md` `R6` / `R12.2` / `S3`，相关 ADR 0002 / 0004；结论 R1 / R2 与 K1 / K2 / K3，见 `design.md`「## 参考项目对照」。

#### Scenario: 06 篇 §5.8.7 与 C28 memo C7 就地订正（R6 / R12.2 / ADR 0002 / 结论 R1 / K1 / K2）

- **WHEN** 按 `CODEBUDDY.md §3` 就地订正 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md:697` §5.8.7 的 mermaid 节点 `N3["api.rng() 独立随机流"]` 与正文、C28 `decision-memo.md` C7 与 C29 段相关剩余限制措辞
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

### Requirement: ACbc 数据表分组与分派键语义承接

系统 SHALL 把 `ACbc` 登记为 `ANbf` 下的 creep 别名、非独立分派 code，MUST 复用既有数据表分组与 `code` 作分派键、`code_id` 稳定序体例，且 MUST NOT 据参考项目结论判定「应登记独立 code」。业务规则 `R6` / `R7.6` / `R12.2` / `S3`，ADR 0001 / 0004；结论 K1，见 `design.md`「## 参考项目对照」。

#### Scenario: DIRECTIONAL_WAVES 与 useSpecific 分组、无独立 handler 键（R6 / 结论 K1）

- **WHEN** 按 `openwar3/src/data/abilities.ts:524-529`（`DIRECTIONAL_WAVES` 含 `ANbf,ACbc,ACbf,ACcv`）、`:544`（`Ucs1..4` 的 `useSpecific` 组）、`:666`、`:819-820` 与 `src/sim/spells.ts:897`（"the creep's `ACbc` under it"）、`:1696`、`:2445,2447-2456` 复核，并对固定提交 `f66d2830` 跑 `git grep -n ACbc f66d2830 -- src/`（8 处、无 handler 键）
- **THEN** 系统 SHALL 登记 `ACbc` 为数据表分组的 creep 别名而非 `SPELL_HANDLERS` / `KNOWN_ABILITIES` 独立键，MUST 沿用既有 `code` 分派键与 `code_id` 稳定序、MUST NOT 新增独立 code 或改 213 真 code 归属演进；借鉴只限数据表分组与分派键体例，MUST NOT 复制 TS 实现、MUST NOT 把 `openwar3`（MIT）自述结论冒充 WC3 玩法 / 数值事实源（业务规则唯一权威 `WC3-MELEE-RULES.md`）；是否登记独立 code 属玩法决策、按 `UPSTREAM.md:114` 回人拍板、列入 `decision-memo.md`「## 待确认项」、不臆造；验证见 `tasks.md` 1.1 / 7.1。

### Requirement: spendWave / healWave 两套预算机制区分与治疗波承接

系统 SHALL 把 `spendWave` 伤害预算与 `healWave` 治疗均摊作为两套机制分别承接，MUST NOT 静默归并、MUST NOT 重复登记为「新覆盖」、MUST NOT 造第二套查表口径。业务规则 `R6` / `R12.2` / `R7.6` / `S3`，ADR 0002 / 0004；结论 K2，见 `design.md`「## 参考项目对照」。

#### Scenario: 伤害预算逐 body 顺序扣减与治疗均摊分列（R6 / R12.2 / 结论 K2）

- **WHEN** 复核 `openwar3/src/sim/spells.ts:886-894`（`waveAllowance` cap、`Math.min(dmg, budget)` 逐 body 顺序扣减，消费点 `:913,2356,2377`）与 `src/sim/world.ts:23795-23814`（`healPerWave` / `maxHealPerWave` → `each = cap/reached.length` `:23802`、`healLife` `:23805`、`buildingReduction` share `:23804`，由 `landWave` `:23818` 触发）
- **THEN** 系统 SHALL 令伤害预算侧复用既有 `WaveFront` 顺序预算扣减 / 治疗侧复用既有 `WaveField` 每波均摊同源口径，MUST NOT 把两套机制合并为一张查表或把 `healWave` 重复登记为「新覆盖」；继承 C26 / C30 / C31 已登记结论、不借结论 K2 追加新权威字段或第二结算点；数值真值 MUST 由本机合法导出表运行时注入、不冻结（ADR 0004），几何一律 Q47.16 整数、30 Hz 整数帧、单流拓扑不变；验证见 `tasks.md` 1.2 / 3.1。

### Requirement: B 类倍率真值待核边界与运行时注入

系统 SHALL 对 `buildingReduction` / `halfRing.factor` / `pctOfMax` / `spellTypeMult` 四类 B 类倍率只登记结构与 `[待核]` 真值边界，MUST NOT 把上游编译期默认字面量或倍率真值冻结进编译期常量、MUST NOT 造第二套查表口径。业务规则 `R5.3` / `R6` / `R12.2` / `S3`，ADR 0001 / 0004；结论 K3，见 `design.md`「## 参考项目对照」。

#### Scenario: 四类倍率结构可核、真值留待核并写清消法（R5.3 / 结论 K3）

- **WHEN** 复核 `buildingReduction` = DataD（`openwar3/src/sim/spells.ts:1094` / `src/sim/world.ts:23846-23850` 门控）、`halfRing.factor`（`spells.ts:553-557`，`:3119` `d(lvl,5,0.5)` 为上游编译期默认字面量）、`pctOfMax`（布尔由 Data 非零派生，`:5275-5279,5336`、`world.ts:23854`）、`spellTypeMult` = `damageMultiplier(AttackType.Spells,t.armorType)`（`world.ts:24473-24476,23857`，护甲类 `DamageBonusSpells` 非 SLK 列，对应 `R5.3` 七行克制矩阵口径），并核 `openwar3/tools/data-readme.md:171,175,179-184` 只给 `dataa1..datai1` 与 `AbilityMetaData.slk` decoder ring、`tools/verify-gameplay-constants.mjs:5-8,20` 范围不含 `spells.ts`
- **THEN** 系统 SHALL 只登记「结构 [已核] / 真值 [待核]」两层标记，MUST NOT 把 `d(lvl,5,0.5)` 等字面量冻结进本项目编译期常量（ADR 0004）、MUST NOT 用合成中性值冒充真值、MUST NOT 把护甲类倍率混入护甲数值；`[待核]` 只留「数值真值需本机合法导出表 / 原版客户端 tooltip 或字符串明文核对」（谁：`content-owner` + 人工；用什么：本机合法导出表与原版客户端；怎么消：核出真值后运行时注入、不冻结）与「真窗口人工验收 / CI 双平台」两类并写清「谁、用什么、怎么消」，参考缺口按 `UPSTREAM.md:114` 回人拍板、不臆造；验证见 `tasks.md` 1.3 / 7.2。

### Requirement: B 组 residual 全量收口与规格门条件边界

系统 SHALL 在规格门批准后按「方向拍板覆盖」同源就地刷新 C30 / C31 四件套 21 处锚漂移并同步回查其余三份，MUST 对纯口径 / 锚订正 residual 按既有先例就地订正或如实登记、不追溯改归档件。业务规则 `R12.2` / `R12.7` / `R1.4` / `S1`，ADR 0001 / 0002；结论 K6，见 `design.md`「## 参考项目对照」。

#### Scenario: 21 处锚漂移规格门批准后同源刷新与四件套同步回查（R12.2 / 结论 K6）

- **WHEN** 规格门批准后修订 C30（`ability-runtime-mechanism-reconciliation`）/ C31（`ability-wave-settlement-shapes`）四件套仍引 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md:686-718` / §7 `:1197` 的 21 处锚（实测 `#### 5.8.7` 在 `:697`、`## 7.` 在 `:1394`）
- **THEN** 系统 SHALL 由 `spec-steward` 同源就地刷新 21 处锚、按 `CODEBUDDY.md §8` 同步回查其余三份 artifact 并**重走规格门 + 人拍板**、由 `critic` 复审，MUST NOT 成文期先改四件套（会触发指纹失配与规格解锁）；`CONTRIBUTING.md:63`「由 `SNAPSHOT_VERSION` 定义的快照字段或恢复校验（当前 12）」就地订正 29（唯一未登记的当前态消费者），`grep -rln "当前 12"` 其余命中属历期历史登记、按先例零改写；`docs/roadmap/1.0-gameplay-milestones.md` §8 与 `docs/decisions/0002-determinism.md` 复核记录按 C32 结论不追加、仅当 C33 触发新增权威字段 / bump 版本号时按既有体例追加；验证见 `tasks.md` 2.1 / 2.2。

#### Scenario: 历期口径 / 锚 residual 按先例零改写或保留历史注记（R12.7 / R1.4 / 结论 K6）

- **WHEN** 复核 `crates/w3-core/**` 其余 6 处 `C14 链` 历期口径（`ability_conditional.rs:141`、`ability_wave_field.rs:71,140`、`sim_match_combat.rs:1128`、`tests/ability_wave_field_settlement.rs:33,665`）、`docs/porting/**` 61 行「在 E 盘」历期同步段、Warsmash 本地 HEAD 短哈希 stale（`UPSTREAM.md:38` 的 `74c12571`，见 `docs/porting/comparison/05-经典开局装配与拾取对照.md:124`、`docs/porting/warsmash/details/08-开局布阵与拾取添加混合语义.md:37,113`）、归档历史快照残留（`ConcordRTS` 等）、`R1.2.2` 非正式编号、「9 条 residual」与 R9 已消解的计数精度、`critic` 同源 10 行口径
- **THEN** 系统 SHALL 按 `UPSTREAM.md:38` Q10 先例「只写定性结论 + `git diff --stat` / `--numstat` / `--shortstat` 复核入口、不写死具体哈希为已核」交独立 change 追溯改写或保留历史注记、归 `docs-owner`，MUST NOT 追溯改归档件 / 改矩阵固定提交列 / 静默改权威规则条文；`R1.4` 特别校验（建筑 / 树木 / 金矿 / 资源点 MUST NOT 出现在 `Move` 命令 Scenario、框选含建筑时只为可移动单位生成 `Move`）与 `R12.7` AI 玩家席位口径本批不涉及、不变；验证见 `tasks.md` 2.3 / 2.4。

### Requirement: 专项回归、反向验证与 determinism 重跑

系统 SHALL 对涉及 `w3-core` 权威状态 / 帧序 / 状态哈希 / 快照的新增回归测试证明缺陷态会失败、修复后通过，MUST 重跑 `cargo test -p w3-core --test determinism`。业务规则 `R6` / `R12.2` / `R12.4` / `S3`，ADR 0002 / 0004；结论 K4，见 `design.md`「## 参考项目对照」。

#### Scenario: 反向验证形态①/②与 determinism 重跑（R12.2 / CODEBUDDY.md §5 / 结论 K4）

- **WHEN** 新增 / 修改涉及 `w3-core` 权威状态、帧序、命令排序、状态哈希或快照的回归测试
- **THEN** 系统 SHALL 以形态①（测试内构造反例 + 元断言防退化）或形态②（缺陷态 / 修复态 A-B 对照、刻意改坏被测代码验红并保留命令输出与源码 md5）证明缺陷态失败、修复后通过，MUST NOT 以「全绿」冒充反向验证；无法构造缺陷态的 MUST 在 `design.md` 登记理由与替代证据、由 `critic` 清单第 11 项③复核；MUST 重跑 **`cargo test -p w3-core --test determinism`** 与 `cargo test -p w3-core --test determinism -- --nocapture`；VM 单平台结构门禁通过 MUST NOT 冒充 CI 双平台 `verify_all.py` 或双平台 golden hash 逐字节比对通过、不得写成「已验证跨平台」；验证见 `tasks.md` 4.1 / 6.2。

### Requirement: 规则文档同步与移植文档契约诚实边界

系统 SHALL 按 `WC3-MELEE-RULES.md §14` 第 5 条给「## 规则文档同步」结论并收尾同步附录「规则 → 实现覆盖对照」与 §15 变更记录，MUST 按 `openspec/config.yaml` 的 `rules.tasks` 登记移植文档契约、MUST NOT 预填执行结论与验证数字。业务规则 `R6` / `R12.2` / `R12.4` / §14 第 5 条 / `S1` / `S3` / `S4`，ADR 0001 / 0002 / 0004；结论 K5 / K6，见 `design.md`「## 参考项目对照」。

#### Scenario: 规则文档同步结论与 C20–C32 零改动（R6 / R12.2 / §14 第 5 条）

- **WHEN** 玩法 change 收尾回答是否需要同步 `docs/references/WC3-MELEE-RULES.md`
- **THEN** 系统 SHALL 给「需同步」结论（成文期给结论、不预填执行数字），按 §14 第 5 条与 `CODEBUDDY.md §9` 就地追加 §15 变更记录 1 行（依据 §14 第 2 条注明日期 2026-12-31 与依据：用户拍板「B 组 + 技能新批次」）并同步附录「规则 → 实现覆盖对照」`R6（§6）· 技能独立行` / `R12（§12）` 行末列，由 `verify_all.py::rule_doc_sync_check()` 校验结构、`critic` 清单第 13 项复核语义；结论写进 `decision-memo.md`「## 规则文档同步」；MUST NOT 改 `R-x.y` 条文 / `S1`–`S6` 与 `N1`–`N6` 范围 / 参考项目数量 / 状态标记口径 / 三态判定；**C20–C32 十三个 active change 四件套与归档件、主 `openspec/specs/ability-system/spec.md` 成文期 MUST 零改动**（归档时才合并 ADDED delta）；验证见 `tasks.md` 5.1 / 6.3。

#### Scenario: 移植文档契约与参考项目对照复核（R12.2 / ADR 0001 / 结论 K5 / K6）

- **WHEN** 收尾按上游 token 登记并同步 `docs/porting/**`，并复核 `design.md`「## 参考项目对照」的 K1–K6 逐条落点
- **THEN** 系统 SHALL 声明移植文档契约：文档类别（推导层对照 / 索引登记行的就地订正）、front matter（`status` / `owner` / `token` / `updated`）、最近 `docs/porting/00-索引.md` 登记位置、`python tools/scripts/check_porting_docs.py` 验证步骤；tasks 全勾之后、归档之前 MUST 由 `port-doc-syncer` 按上游 token（`openwar3` / `warsmash` / `vera20k`）完成同步并把「## 移植文档同步」结论写进 `decision-memo.md`；`docs/porting/**` 是 L3 推导层、非权威，不覆盖 `CODEBUDDY.md` / `WC3-MELEE-RULES.md` / ADR / `openspec/specs`；矩阵命中 T7 / T4 主、T3 / T1 / T6 / T2 交叉、T5 不命中（`UPSTREAM.md:98-104,113,118`），由 `critic` 清单第 12 项复核锚能否打开、是否误带 AGPLv3 代码或 `double` 路线、是否把 `openwar3` 自述结论冒充本项目已验证事实；参考缺口按 `UPSTREAM.md:114` 回人拍板、不臆造；真窗口人工验收 / CI 双平台 / 双平台 golden hash 一律「待人工 / 待 VM」、不标通过；验证见 `tasks.md` 5.2 / 6.3 / 7.1。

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

### Requirement: AI 施法决策分层与友敌池形状分类与精确查表

系统 SHALL 以 `openwar3/src/ai/casting.ts:605,613,618`（`tryCast` / 决策分层 / 独立 pass 时钟）、`:681,691,715-731`（`pickTarget` 友敌池 / `score`）、`src/ai/plus/casting.ts:46-70,1228`（ROLE 优先级） 为只读对照，把AI 施法决策相位、可用性门与友敌池分区登记为按 code 字面量稳定序的 `AI_CAST_PHASES` 静态表，每项 MUST 带 `AiCastPhase` 形状之一，并提供 `cast_phase()` 精确查表（缺表显式回落）；MUST NOT 复制 TypeScript 源文件、不新增权威运行态字段、不进状态哈希 / 快照、不 bump 三版本号、不冻结数值真值。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004；`docs/references/UPSTREAM.md`「参考优先级」小节。

#### Scenario: 稳定序与精确查表

- **WHEN** 回归遍历 `AI_CAST_PHASES` 并调用 `cast_phase`
- **THEN** 表 MUST 无重复、按 code 字面量稳定序，每个 code MUST 命中唯一形状，未知 code MUST 显式回落 `None`

#### Scenario: 形状分区

- **WHEN** 回归核对表中形状集合
- **THEN** 至少两类形状 MUST 有代表键，且结论为 `[取舍]` 本项目回归夹具口径、不冒充上游语义真值一一对应

### Requirement: 反向验证与三类文档同步诚实边界

系统 SHALL 以形态①反例元断言证明缺陷态必失败（缺表 / 重复），并 MUST 重跑 `determinism` 与 `cargo fmt --all -- --check`；SHALL 按 `WC3-MELEE-RULES.md` §14 第 5 条与 `openspec/config.yaml` 的 `rules.tasks` 给出三类同步结论，MUST NOT 预填执行结论与验证数字、MUST NOT 把上游自述结论冒充本项目已验证事实。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S1` / `S3` / `S4`；`CODEBUDDY.md §3 / §5 / §8 / §9 / §10`。

#### Scenario: 改坏验红与 determinism

- **WHEN** 回归构造未知 code / 重复 code 反例
- **THEN** 反例 MUST 被判据判红、修复态 MUST 通过，`determinism` MUST 全绿且三版本号仍 29

#### Scenario: 三类同步与人工验收不代签

- **WHEN** 收尾核对三类同步小节与门禁输出
- **THEN** 每类结论 MUST 存在且非空、三个知识库门禁与 `verify_all.py` 的 Python 部分 MUST 通过；CPU 回归 MUST NOT 写成「规则已完整实现 / 已人工验收」

### Requirement: 持续场与波次整数帧调度形状分类与精确查表

系统 SHALL 以 `openwar3/src/sim/world.ts:23092,23114,23136-23141,23368,23449,23506`（`addSpellFieldInternal` / `areaEffectAffects` / `tickSpellFields` / `landWave`） 为只读对照，把持续场 / 波次的整数帧调度形状登记为按 code 字面量稳定序的 `FIELD_TICK_SHAPES` 静态表，每项 MUST 带 `FieldTickShape` 形状之一，并提供 `field_tick_shape()` 精确查表（缺表显式回落）；MUST NOT 复制 TypeScript 源文件、不新增权威运行态字段、不进状态哈希 / 快照、不 bump 三版本号、不冻结数值真值。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004；`docs/references/UPSTREAM.md`「参考优先级」小节。

#### Scenario: 稳定序与精确查表

- **WHEN** 回归遍历 `FIELD_TICK_SHAPES` 并调用 `field_tick_shape`
- **THEN** 表 MUST 无重复、按 code 字面量稳定序，每个 code MUST 命中唯一形状，未知 code MUST 显式回落 `None`

#### Scenario: 形状分区

- **WHEN** 回归核对表中形状集合
- **THEN** 至少两类形状 MUST 有代表键，且结论为 `[取舍]` 本项目回归夹具口径、不冒充上游语义真值一一对应

### Requirement: 目标允许与阵营承认形状分类与精确查表

系统 SHALL 以 `openwar3/src/sim/world.ts:10867,10973,10990,11060,23114`（`targsAdmit` / `areaEffectAffects`）、`src/sim/targeting.ts:47-98`（`targsKindError`） 为只读对照，把目标允许与阵营承认判据登记为按 code 字面量稳定序的 `ADMISSION_STAGES` 静态表，每项 MUST 带 `AdmissionStage` 形状之一，并提供 `admission_stage()` 精确查表（缺表显式回落）；MUST NOT 复制 TypeScript 源文件、不新增权威运行态字段、不进状态哈希 / 快照、不 bump 三版本号、不冻结数值真值。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004；`docs/references/UPSTREAM.md`「参考优先级」小节。

#### Scenario: 稳定序与精确查表

- **WHEN** 回归遍历 `ADMISSION_STAGES` 并调用 `admission_stage`
- **THEN** 表 MUST 无重复、按 code 字面量稳定序，每个 code MUST 命中唯一形状，未知 code MUST 显式回落 `None`

#### Scenario: 形状分区

- **WHEN** 回归核对表中形状集合
- **THEN** 至少两类形状 MUST 有代表键，且结论为 `[取舍]` 本项目回归夹具口径、不冒充上游语义真值一一对应

### Requirement: 光环 / 被动 / buff 深层语义形状分类与精确查表

系统 SHALL 以 `openwar3/src/sim/spells.ts:4985-5007`（光环 / 被动族注释）、`docs/abilities-audit.md`、本项目 `AURA_BUFF_SEMANTICS` 上游锚 为只读对照，把光环 / 被动族形状与每帧重算登记为按 code 字面量稳定序的 `PASSIVE_SHAPES` 静态表，每项 MUST 带 `PassiveShape` 形状之一，并提供 `passive_shape()` 精确查表（缺表显式回落）；MUST NOT 复制 TypeScript 源文件、不新增权威运行态字段、不进状态哈希 / 快照、不 bump 三版本号、不冻结数值真值。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004；`docs/references/UPSTREAM.md`「参考优先级」小节。

#### Scenario: 稳定序与精确查表

- **WHEN** 回归遍历 `PASSIVE_SHAPES` 并调用 `passive_shape`
- **THEN** 表 MUST 无重复、按 code 字面量稳定序，每个 code MUST 命中唯一形状，未知 code MUST 显式回落 `None`

#### Scenario: 形状分区

- **WHEN** 回归核对表中形状集合
- **THEN** 至少两类形状 MUST 有代表键，且结论为 `[取舍]` 本项目回归夹具口径、不冒充上游语义真值一一对应

### Requirement: 道具 / 商店 / 回城类技能效果形状分类与精确查表

系统 SHALL 以 `openwar3/docs/items.md:29,83,105,119,167,205,238`（三扇门 / 分发器 / 目标 / 携带能力）、`docs/orbs.md` 为只读对照，把道具 / 商店技能的三类分发形状登记为按 code 字面量稳定序的 `ITEM_DISPATCH_SHAPES` 静态表，每项 MUST 带 `ItemDispatchShape` 形状之一，并提供 `item_dispatch_shape()` 精确查表（缺表显式回落）；MUST NOT 复制 TypeScript 源文件、不新增权威运行态字段、不进状态哈希 / 快照、不 bump 三版本号、不冻结数值真值。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004；`docs/references/UPSTREAM.md`「参考优先级」小节。

#### Scenario: 稳定序与精确查表

- **WHEN** 回归遍历 `ITEM_DISPATCH_SHAPES` 并调用 `item_dispatch_shape`
- **THEN** 表 MUST 无重复、按 code 字面量稳定序，每个 code MUST 命中唯一形状，未知 code MUST 显式回落 `None`

#### Scenario: 形状分区

- **WHEN** 回归核对表中形状集合
- **THEN** 至少两类形状 MUST 有代表键，且结论为 `[取舍]` 本项目回归夹具口径、不冒充上游语义真值一一对应

### Requirement: 技能点 / 等级 / 学习 / 升级形状分类与精确查表

系统 SHALL 以 `openwar3/src/data/abilities.ts:269,314,382,1688-1699`（`levelData[rank-1]` / `reqLevel` / `levelData` 构造）、`src/ai/casting.ts` 学习门 为只读对照，把英雄技能等级门与学习形状登记为按 code 字面量稳定序的 `LEVELING_SHAPES` 静态表，每项 MUST 带 `LevelingShape` 形状之一，并提供 `leveling_shape()` 精确查表（缺表显式回落）；MUST NOT 复制 TypeScript 源文件、不新增权威运行态字段、不进状态哈希 / 快照、不 bump 三版本号、不冻结数值真值。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004；`docs/references/UPSTREAM.md`「参考优先级」小节。

#### Scenario: 稳定序与精确查表

- **WHEN** 回归遍历 `LEVELING_SHAPES` 并调用 `leveling_shape`
- **THEN** 表 MUST 无重复、按 code 字面量稳定序，每个 code MUST 命中唯一形状，未知 code MUST 显式回落 `None`

#### Scenario: 形状分区

- **WHEN** 回归核对表中形状集合
- **THEN** 至少两类形状 MUST 有代表键，且结论为 `[取舍]` 本项目回归夹具口径、不冒充上游语义真值一一对应

### Requirement: 四族技能全量 CPU 回归形状分类与精确查表

系统 SHALL 以 `openwar3/src/sim/spells.ts:1696` `SPELL_HANDLERS` 199 键、`docs/melee-ai.md` / `docs/night-elf.md` / `docs/creeps.md` 为只读对照，把四族技能全量回归的分派键与族别分区登记为按 code 字面量稳定序的 `RACE_REGRESSION_SLOTS` 静态表，每项 MUST 带 `RaceSlot` 形状之一，并提供 `race_slot()` 精确查表（缺表显式回落）；MUST NOT 复制 TypeScript 源文件、不新增权威运行态字段、不进状态哈希 / 快照、不 bump 三版本号、不冻结数值真值。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004；`docs/references/UPSTREAM.md`「参考优先级」小节。

#### Scenario: 稳定序与精确查表

- **WHEN** 回归遍历 `RACE_REGRESSION_SLOTS` 并调用 `race_slot`
- **THEN** 表 MUST 无重复、按 code 字面量稳定序，每个 code MUST 命中唯一形状，未知 code MUST 显式回落 `None`

#### Scenario: 形状分区

- **WHEN** 回归核对表中形状集合
- **THEN** 至少两类形状 MUST 有代表键，且结论为 `[取舍]` 本项目回归夹具口径、不冒充上游语义真值一一对应

### Requirement: 汇总验收与总纲归档收口形状分类与精确查表

系统 SHALL 以 `docs/roadmap/1.0-gameplay-milestones.md` §4 M4 / §6 验收线、`openspec/specs/ability-system/spec.md` 合并结果 为只读对照，把十个子模块汇总验收的完成登记登记为按 code 字面量稳定序的 `CLOSURE_STAGES` 静态表，每项 MUST 带 `ClosureStage` 形状之一，并提供 `closure_stage()` 精确查表（缺表显式回落）；MUST NOT 复制 TypeScript 源文件、不新增权威运行态字段、不进状态哈希 / 快照、不 bump 三版本号、不冻结数值真值。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004；`docs/references/UPSTREAM.md`「参考优先级」小节。

#### Scenario: 稳定序与精确查表

- **WHEN** 回归遍历 `CLOSURE_STAGES` 并调用 `closure_stage`
- **THEN** 表 MUST 无重复、按 code 字面量稳定序，每个 code MUST 命中唯一形状，未知 code MUST 显式回落 `None`

#### Scenario: 形状分区

- **WHEN** 回归核对表中形状集合
- **THEN** 至少两类形状 MUST 有代表键，且结论为 `[取舍]` 本项目回归夹具口径、不冒充上游语义真值一一对应

### Requirement: 驱散族逐 code 语义与 buff 存活判据

系统 SHALL 以 `openwar3` 固定提交 `f66d2830` 的 `src/sim/spells.ts:1303` `DISPEL_CODES` 与 `:1352-1356` `survivesDispel` 为只读对照，把五个驱散族基 code 与八个 `api.dispel` 调用点登记为按 code 字面量稳定序的编译期常量；MUST 提供 `survives_dispel()` 纯函数判据（`undispellable` / AURA / 冰霜减速 / STUN 四类存活、`untilHealed` Sanctuary 成对眩晕为唯一例外）与精确查表函数；MUST NOT 复制 TypeScript 源文件、不新增权威运行态字段、不进状态哈希 / 快照、不 bump 三版本号、不冻结数值真值。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004；`docs/references/UPSTREAM.md`「参考优先级」小节。

#### Scenario: 稳定序与精确查表

- **WHEN** 回归遍历 `DISPEL_CODES` / `DISPEL_CALL_SITES` 并调用 `is_dispel_code` / `is_dispel_call_site`
- **THEN** 两表 MUST 无重复、按 code 字面量稳定序，驱散族 code MUST 同时是调用点，未知 code MUST NOT 命中

#### Scenario: 四类存活与例外

- **WHEN** 对 `DispelSurvivor` 五种取值调用 `survives_dispel`
- **THEN** 四类 MUST 存活、`UntilHealedSanctuary` MUST 不存活，且结论与上游 `survivesDispel` 一致

### Requirement: 召唤族逐 code 形状分类与精确查表

系统 SHALL 以 `openwar3` 固定提交 `f66d2830` 的 `src/sim/spells.ts:5202` / `:1231` 共享 helper 为只读对照，把召唤族 code 登记为按 code 字面量稳定序的 `SUMMON_RULES` 静态表，每项 MUST 带 `SummonShape` 六类形状之一（施法者位置 / 指定点 / 守卫 / 龙卷风 / 批量 / 解散），并提供 `summon_shape()` 精确查表与 `is_many()` 判据；MUST NOT 复制 TypeScript 源文件、不新增权威运行态字段、不进状态哈希 / 快照、不 bump 三版本号、不冻结数值真值。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004。

#### Scenario: 稳定序与精确查表

- **WHEN** 回归遍历 `SUMMON_RULES` 并调用 `summon_shape`
- **THEN** 表 MUST 无重复、按 code 字面量稳定序，每 code MUST 命中唯一形状，未知 code MUST 显式回落 `None`

#### Scenario: 形状分区

- **WHEN** 回归核对守卫类 `Aeye` / `Ahwd` / `Asta` 与 `ANto` / `AOwd` 的形状
- **THEN** 守卫类 MUST 恰为 3 条、`ANto` MUST 为龙卷风、`AOwd` MUST 为指定点，且 `is_many` 只对批量形状为真

### Requirement: 按 openwar3 完整实现技能的子 change 序列与进度跟踪

系统 SHALL 以本总 change 为伞，把「按 `openwar3` 源码设计用 Rust 写完 1.0 要求的完整技能模块功能」分解为驱散 / 召唤 / AI 施法决策 / 持续场与波次调度 / 目标允许 / 光环被动 / 道具商店 / 英雄等级 / 四族全量回归 / 汇总收口十类子功能模块，每类 MUST 由独立子 change 走四件套 + 规格门 + Rust 实现 + CPU 回归 + 形态①反向验证 + 三类文档同步结论并归档；总纲 `tasks.md` MUST 逐项跟踪子 change 完成状态、MUST NOT 以总 change 自身的单条回归冒充子模块完成。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004；`docs/references/UPSTREAM.md`「参考优先级」小节；`docs/roadmap/1.0-gameplay-milestones.md` §4 M4。

#### Scenario: 子 change 逐个承接

- **WHEN** 按总纲新建某个子 change
- **THEN** 该 change MUST 声明所依据的 `openwar3` 固定提交 `f66d2830` 逐锚对照、Rust 落点、CPU 回归与反向验证、三类文档同步结论，并在归档后由总纲 tasks 对应项勾选

#### Scenario: 总纲不冒充实现

- **WHEN** 总 change 自身只有总纲四件套与进度勾选
- **THEN** 结论 MUST NOT 写成「技能模块已完整实现」，未完成子 change MUST 保持未勾选并如实登记

### Requirement: 总 change 归档条件与验收

系统 SHALL 仅在十个子 change 全部归档并合并主 specs、总纲 tasks 全勾、四族技能全量 CPU 回归与 `cargo test -p w3-core --test determinism` 全绿、`WC3-MELEE-RULES.md` 附录 R6 覆盖判定按人工拍板升级、真窗口 `8.x` 人工清单与 CI 双平台 / 双平台 golden hash 比对由人工 / VM 给出结论后，才允许归档本总 change；MUST NOT 以 CPU 回归 / 离屏截图 / 同机结果冒充「规则已完整实现 / 已人工验收」，AI 不代签。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S1` / `S3` / `S4`；`CODEBUDDY.md §3 / §5 / §8 / §9 / §10`。

#### Scenario: 归档前核对

- **WHEN** 提出归档本总 change
- **THEN** MUST 逐项核对十个子 change 的归档状态、总纲 tasks 勾选、主 specs 合并结果、三类文档同步结论与人工验收清单，缺一项即不得归档

#### Scenario: 人工验收不代签

- **WHEN** CPU 回归与门禁给出全绿结果
- **THEN** 真窗口 `8.x` 清单与 CI 双平台 MUST 保持如实标注状态，未标通过的一律不冒充通过

### Requirement: openwar3 逐 code 语义键全量承接回归

系统 SHALL 以 `openwar3` 固定提交 `f66d2830` 的 `src/sim/spells.ts:1696` `SPELL_HANDLERS` 键（199 个四字符 rawcode 分派键，ADR 0001 允许的引擎自研逻辑常量）为只读对照基准，把键表按字母序稳定排列成编译期常量；MUST 断言每个键由本项目 `ABILITY_SEMANTICS` / `CODE_ACTION_SLOTS` / `CONDITIONAL_RULES` / `AURA_BUFF_SEMANTICS` / `WAVE_BUDGET_REENTRY_RULES` 静态表精确承接，且本项目语义表为该键表的超集；MUST NOT 复制 TypeScript 源文件、不引入依赖 / 子模块、不新增权威运行态字段、不 bump 三版本号。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004；`docs/references/UPSTREAM.md`「参考优先级」小节。

#### Scenario: 199 键全量承接

- **WHEN** 回归遍历 `OPENWAR3_SPELL_HANDLER_CODES` 并逐键调用 `code_id` 与静态表查表
- **THEN** 每键 MUST 命中至少一张静态表、键表 MUST 无重复且按字母序稳定排列，语义表命中项 MUST 与 `code_id` 值一致

#### Scenario: 超集与常量边界

- **WHEN** 回归核对本项目 `ABILITY_SEMANTICS` 对上游键的覆盖数
- **THEN** 覆盖数 MUST 不小于 199，且常量表 MUST NOT 含 `SPELL_HANDLERS` 之外的伪造键，不冻结任何上游数值真值

### Requirement: 反向验证与里程碑级文档同步诚实边界

系统 SHALL 以形态①反例元断言证明缺陷态必失败（缺表 / 伪造键 / 重复键），并 MUST 重跑 `cargo test -p w3-core --test determinism -- --nocapture` 与 `cargo fmt --all -- --check`；SHALL 按 `WC3-MELEE-RULES.md` §14 第 5 条与 `openspec/config.yaml` 的 `rules.tasks` 给出「规则文档同步」「移植文档同步」「源码分析同步」三类结论，MUST NOT 预填执行结论与验证数字、MUST NOT 把上游自述结论冒充本项目已验证事实；真窗口人工验收 / CI 双平台 / 双平台 golden hash 比对一律「待人工 / 待 VM」。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S1` / `S3` / `S4`；`CODEBUDDY.md §3 / §5 / §8 / §9 / §10`。

#### Scenario: 改坏验红

- **WHEN** 回归内构造未知 code / 伪造键 / 重复键三类局部反例
- **THEN** 反例 MUST 被承接 / 稳定序判据判红，修复态 MUST 通过，`determinism` MUST 全绿且三版本号仍 29

#### Scenario: 三类同步结论与人工验收不代签

- **WHEN** 收尾核对 `decision-memo.md` 三类同步小节与门禁输出
- **THEN** 每类结论 MUST 存在且非空、给出落盘去向或无需同步依据，三个知识库门禁与 `verify_all.py` 的 Python 部分 MUST 通过；CPU 回归 MUST NOT 写成「规则已完整实现 / 已人工验收」

### Requirement: 技能数值真值运行时注入与 ACbc 分派键核对

系统 SHALL 以 ADR 0004 为口径，令 B 类倍率（7×8 攻防倍率等）与 `ACbc` 独立 code 的数值真值由本机合法导出表在运行时注入、MUST NOT 冻结进编译期常量；缺表 MUST 逐字节回落合成中性值且 `content_hash` 不变，注入真值 MUST 覆盖默认并改变内容身份；`code_id("ACbc")` MUST 由单一语义表精确分派。系统 SHALL 提供内联合成 fixture 回归（不读真实导出数据、不打印真值）与形态①反例元断言。业务规则 `R5.3` / `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004。

#### Scenario: 缺表中性回落与真值注入

- **WHEN** 回归分别以 `None` 与含 `damage_matrix` 的合成 misc 表调用 `from_slk_tables` → `freeze_definitions`
- **THEN** 缺表 MUST 得 7×8 中性 100 且 `content_hash` 与 `FrozenDefinitions::empty()` 一致；注入 MUST 覆盖默认、改变 `content_hash`，真值来自数据而非编译期常量

#### Scenario: ACbc 分派键

- **WHEN** 回归以 `code_id("ACbc")` 查 `ABILITY_SEMANTICS`
- **THEN** MUST 命中唯一条目且 FNV 派生稳定可复现，不冻结任何等级真值进编译期常量

### Requirement: 反向验证、VM 完整门禁与三类文档同步诚实边界

系统 SHALL 以形态①反例元断言证明漏注入退化态必失败、正式态必通过；MUST 在 Debian13 VM Linux 下跑完整 `python3 tools/scripts/verify_all.py` 并给出 `Verification OK`（含 `cargo fmt` / `cargo test`），MUST NOT 以宿主机无 cargo 作为门禁未跑的借口；SHALL 按 `WC3-MELEE-RULES.md` §14 第 5 条与 `openspec/config.yaml` 的 `rules.tasks` 给出三类同步结论并把数值真值 `[待核]` 升为 `[已核]`（运行时注入形态），MUST NOT 预填执行结论、MUST NOT 把上游编译期默认字面量冒充本项目真值来源。真窗口人工验收 / CI 双平台 / 双平台 golden hash 比对一律「待人工 / 待 VM」、AI 不代签。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S1` / `S3` / `S4`；`CODEBUDDY.md §3 / §5 / §8 / §9 / §10`。

#### Scenario: 完整门禁与反向验证

- **WHEN** 在 Debian13 VM 执行完整 `verify_all.py` 与本回归
- **THEN** 结果 MUST 为 `Verification OK` 且回归 4 passed / `determinism` 全绿，漏注入反例 MUST 被判据判红

#### Scenario: 待核消除与人工验收不代签

- **WHEN** 收尾核对三类同步小节与规则文档结论
- **THEN** 数值真值 MUST 登记为 `[已核]`（运行时注入 + VM 端到端证据）、上游编译期默认字面量标 `[取舍]`；真窗口 `8.x` 与 CI 双平台 MUST 保持如实标注状态，未标通过的一律不冒充通过
