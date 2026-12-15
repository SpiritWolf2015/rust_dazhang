# Design

## Context

动机见 `proposal.md`「## Why」，不在此复述。现状逐锚：`crates/w3-core/src/gameplay_architecture.rs:77` 的 `DefinitionTables<'a>` 是构造注入 `&FrozenDefinitions` 的只读查表层，`:130` 的 `is_movable_def` 已 `pub` 且给出三层判据（中立建筑类别 `neutral_building_categories()` → 四族角色 `is_building && !uprootable` → `UnitDef.speed_raw != 0`；`:143-146` 对 `units()` 未登记 `DefId` 返回 `true`（`None => true`）是内核既有语义、本 change 不修订），`:285-289` 的 `UnitTier::is_movable` 才以 `self.def_id == 0 || tables.is_movable_def(self.def_id)` 回落运行时 `EntityView.speed`（`def_id == 0` 回落属该方法、不属 `is_movable_def`），`crates/w3-core/src/lib.rs:81` 已 `pub use gameplay_architecture::{… DefinitionTables …}`；骨架 API 由 `rewrite-gameplay-architecture` 落地，其 `decision-memo.md`「## 待确认项」代码门 residual ① 明确登记「框选仍走 `crates/w3-client/src/input.rs:58` 既有判据，风险口径双份，建议后续由 `client-owner` 接入并反向验证」。本项目侧：`crates/w3-client/src/input.rs:48` 的 `derive_movability` 只用 `UnitDef.speed_raw > 0` 单判据；`:68` 的 `filter_movable`、`:96` 的 `effective_movability` 与 `:966` / `:1073` 两个消费点已实现「按实体来源分层」判据，`effective_movability` 的 rustdoc 逐字记载 R1.4 反向验证理由（`Builder::spawn` 因 `CommandQueue::submit` 的 `speed > 0` 校验把 frame-0 建筑 speed 抬到 `max(1)`，视图 speed 无法区分建筑，故 MUST NOT 用视图覆盖已登记项）。`RtsMatch`（`crates/w3-core/src/sim_match.rs:413`）是唯一写入者、字段全私有、`BTreeMap` 稳定序；`crates/w3-core/src/sim_match_state.rs:10` 的 `definition_tables()` 供内核侧只读借用。业务规则依据 **R1.1 `[已核]` / R1.2 `[已核]` / R1.4 `[已核]+[取舍]` / R9.1 `[已核]` / R13.6 `[取舍]`**，1.0 范围 S1–S6 不变；`UnitDef.speed_raw` 等数值 `[待核]`、以本机导出 SLK 核对、不冻结进权威定义（`WC3-MELEE-RULES.md §14` / `openspec/config.yaml:81`）。ADR 0002 契约：`SimFixed` Q47.16 / 30 Hz 整数帧 / `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的帧后完整快照（实测 `crates/w3-core/src/snapshot.rs:159` 为 19，`openspec/config.yaml:13` 口径当前 12，属**存量口径差、非本轮引入、不据本 change 统一订正**）。用户 2026-12-14 拍板「帧同步底层按 `vera20k`、现有帧同步决定不变」沿用；leader 上一轮把「后续 change 真重组 `RtsMatch`」列为选项中**过度保守且不准确的那一支**，本轮按用户判断收窄、如实登记该澄清（`decision-memo.md` C1 / 被否方向台账 R1）。

## Goals / Non-Goals

**Goals:**

- 让 `derive_movability` 以 `defs.units().contains_key(&def_id)` 判登记后仅对已登记 `DefId` 复用 `DefinitionTables::is_movable_def` 三层判据、未登记 `DefId` 保守 `false`，消掉口径双份，仅改 `crates/w3-client/src/input.rs`（G1）。
- 保住 `effective_movability` / `filter_movable` 与两处消费点的语义、R1.4 反向验证理由与键盘 `M` / `A` 路径的 R1.4 过滤（G2）。
- 以四类缺陷态（三类 + 未登记 `DefId` 被放行）真经生产路径注入完成反向验证（改坏验红），`determinism` 作零改动基线（G3）。
- 四件套一致性、参考对照 / 参考缺口登记、规则文档同步与移植文档契约、规格门 `status: pending`（G4）。

**Non-Goals:**

- 不重组 `RtsMatch` 权威集合（不动 `state_hash.rs` 的 FNV-1a 哈希字段集 / `snapshot.rs` 的 `Snapshot` 顶层字段与 `SNAPSHOT_VERSION`(19) / `first_difference()` / `restore_snapshot()` / golden hash 基线）、不改 `sim_match.rs` / `fixed.rs` / `frame.rs` / `command.rs`；`w3-core` 零改动。
- 不下发 `LayeredView`（要改 `app.rs` 的 `ClientApp` trait 签名、范围更大）、不改 `client.rs`；不改 `w3-net` / `w3-relay` / `w3-content` / `w3-app` / `Cargo.lock` / CI / 工具脚本 / 许可证 / `UPSTREAM.md`。
- 不改既有 `rts-command-hud` 的 requirement 正文与 `#### Scenario:`；不新建近重复 / broad catch-all capability；不改 `docs/`（本轮 `spec-steward` 只写 `openspec/`）。
- 不复制 AGPLv3 代码、不引入 Java / LibGDX 依赖、不改许可证；不据本 change 声称跨平台确定性有新验证。

## Decisions

### D1 判据接入：只改 `derive_movability`，复用 `is_movable_def` 三层判据

- **决定**：`client-owner` 独占 `crates/w3-client/src/input.rs`；`derive_movability`（`:48`）先用 `defs.units().contains_key(&def_id)`（或等价登记判据）判 `DefId` 是否登记：**未登记 `DefId` 在 `input.rs` 内显式保守置 `false`、不放行未知类型、不生成 `Move`**；**仅登记 `DefId`** 才由 `DefinitionTables::new(defs)` 构造只读查表调用 `is_movable_def`，把三层判据（中立建筑类别 / 四族角色 `is_building`·`uprootable` / `UnitDef.speed_raw`）作为装配期唯一判据来源。`is_movable_def` 的 `None => true`（`gameplay_architecture.rs:143-146`）是内核既有语义、**本 change 不修订**，表现层以登记判据保守拦截，与既有 `is_some_and`（`input.rs:55-58`）的定义缺失 `false` 语义一致，守住「显式失败不静默降级」（`openspec/config.yaml:45`）与 R1.4、不打挂 `crates/w3-client/tests/movability.rs:232-233`；`DefinitionTables` 与 `is_movable_def` 已 `pub` 且 `lib.rs:81` 已导出，故无需改 `w3-core`、无需新 `pub` API、无需改 `Cargo.toml`；`MovabilityMap`（`BTreeMap`）稳定序不变。业务规则 **R1.1 / R1.2 / R1.4 / R9.1 / R13.6**，核实状态：R1.1 / R1.2 / R9.1 `[已核]`、R1.4 `[已核]+[取舍]`、R13.6 `[取舍]`，`UnitDef.speed_raw` 数值 `[待核]`、不冻结进权威定义。
- **备选方案（alternatives considered）**：① **继续保留两套判据（本 change 只登记已知限制、不接入）** → **被否**，口径双份是 `rewrite-gameplay-architecture` 代码门 residual ① 明示风险、用户本轮明确拍板「只需要把骨架 API 接进表现层可移动性过滤」；② **改 `w3-core` 的 `DefinitionTables` / 新增 `pub` 导出或把 `is_movable_def` 换个签名** → 被否，已 `pub` 已导出、越出「只写 `openspec/` → 只改 `input.rs`」范围且会让 `sim-owner` 成为第二 owner；③ **在 `filter_movable` 或消费点内联三层判据** → 被否，会破坏「按实体来源分层」既有契约与 `effective_movability` 的 R1.4 反向验证理由、扩大 diff；④ **用名称 / `DefId` 数值白名单表达分类** → 被否，R1.2 / R1.4 / R9.1 明定由定义层数据驱动、不用建筑名字符串白名单（Warsmash 语义佐证见「## 参考项目对照」）；⑤ **逐 `DefId` 直接调 `is_movable_def` 而不先判登记** → 被否，`None => true`（`gameplay_architecture.rs:143-146`）会放行未登记 `DefId`（如 `999_999`）生成 `Move`，违反「显式失败不静默降级」（`openspec/config.yaml:45`）与 R1.4、打挂 `crates/w3-client/tests/movability.rs:232-233`，且会让 D1 / tasks「保守 `false`」与 Scenario「逐条相同」相冲（即本轮成文期 blocker，已由「限已登记 `DefId`」口径消解）；⑥ **改 `w3-core` 把 `is_movable_def` 的 `None => true` 改成 `false`** → 被否，`None => true` 是内核既有语义、本 change 不修订，改内核越出「只改 `input.rs`」范围并让 `sim-owner` 成为第二 owner、apply 期被迫改已提交代码或解锁四件套重走规格门。
- **架构原则与分层依赖（ADR 0002 及 `openspec/config.yaml` context）**：SRP（判据归定义层、装配派生归表现层）、DIP（依赖 `w3-core` 已导出的只读抽象而非自建规则）、唯一状态所有者不变、`w3-core` 零上层依赖；显式失败不静默降级（`input.rs` 内登记判据把未登记 `DefId` 保守置 `false`，不把内核 `None => true` 透传为可移动）；中文提交信息 / rustfmt / 跨平台 Python 脚本基线照旧；ADR 0005 命令帧边界不受影响。
- **对跨平台确定性的影响**：`w3-core` 权威状态 / 帧序 / 命令排序 / 哈希 / 快照集合改动为零，故 `cargo test -p w3-core --test determinism` 只作零改动基线；表现层只读派生不进 FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()`；golden hash 据实登记（预期不变但不得声称必然不变），不构成 ADR 0002 跨平台确定性的新验证（macOS / ARM64 / 其它 rustc 仍待验证）。

### D2 反向验证理由与消费点语义：一律不变

- **决定**：`effective_movability`（`:96`）/ `filter_movable`（`:68`）与 `:966` / `:1073` 的签名、分层判据与「已登记项原样保留、仅未登记项按视图 speed 补齐」语义逐字不变；**必须保住**「不能用 `WorldView.speed` 覆盖装配期已登记项」的 R1.4 反向验证理由：`Builder::spawn` 因 `CommandQueue::submit` 的 `speed > 0` 校验把 frame-0 建筑 `speed` 抬到 `max(1)`，视图 speed 无法区分建筑，覆盖会让 R1 bug 从 frame-0 路径复发（`runtime-entity-orders/spec.md`「frame-0 speed 被抬过、视图 speed 不可替代装配映射」/ `command-hotkeys/spec.md`「键盘 M / A 路径复用 R1.4 分层可移动性过滤」）。键盘 `M` / `A` 路径复用 R1.4 过滤不变（R13.6 `[取舍]`），混选含建筑时只给可移动单位生成 `Move`、按稳定 `EntityId` 顺序（R1.1 / R1.4 `[已核]+[取舍]` / R9.1）。
- **备选方案（alternatives considered）**：① **顺手把 `effective_movability` 也改成三层判据 / 直接下发 `LayeredView`** → 被否，后者要改 `app.rs` 的 `ClientApp` trait 签名、范围更大，且覆盖装配期已登记项会让 R1 bug 复发；② **把 `derive_movability` 结果改由运行时视图现算、不再装配期登记** → 被否，与 R1.4 分层判据及 D2 反向验证理由冲突；③ **改 `app.rs` trait 或 `client.rs` 传递 `DefinitionTables`** → 被否，装配期 `derive_movability` 已持有 `&FrozenDefinitions`、无需扩大接缝。
- **架构原则与分层依赖**：LoD / CARP（表现层只经只读查表派生、不持有内核状态）、显式失败不静默降级（全为不可移动实体时英文结构化 `key=value` 日志 + 反馈位）、表现层不反写模拟状态；`w3-core` 零上层依赖不变。
- **对跨平台确定性的影响**：有效映射仍是每次 `apply` 从当前 `view` 现算的只读派生、不持久化、不监听生产事件；零新增权威状态字段，故无需扩展哈希 / 快照；`SNAPSHOT_VERSION` / 稳定命令排序 / FNV-1a 布局一律不变。

### D3 不重组 `RtsMatch` 权威集合、不下发 `LayeredView`

- **决定**：用户 2026-12-14 明确判断并经 leader 逐锚核实——**不需要**重组 `RtsMatch` 权威状态集合。理由：重组会动 `state_hash.rs` 的 FNV-1a 哈希字段集、`snapshot.rs` 的 `Snapshot` 顶层字段与 `SNAPSHOT_VERSION`(19)、`first_difference()` / `restore_snapshot()` 与 golden hash 基线，与「帧同步底层按 `vera20k`、现有帧同步决定不变」相冲；`RtsMatch` 本就是唯一写入者、字段全私有、`BTreeMap` 稳定序，已满足 `CSimulation` 唯一状态所有者语义，重组是纯重分组无功能收益。leader 上一轮把「后续 change 真重组 `RtsMatch`」列为选项属**过度保守且不准确**，本轮按用户判断收窄、如实登记该澄清；`LayeredView` 不下发（要改 trait 范围更大）。业务规则 R1.1 / R12.4 / R13.6 的确定性契约零冲击（ADR 0002）。
- **备选方案（alternatives considered）**：① **后续 change 真重组 `RtsMatch` 权威集合** → **被否**，用户本轮判断明确「不需要」、leader 上一轮该选项过度保守且不准确（C1 / 被否方向台账 R1）；② **下发 `LayeredView` 改 `app.rs` 的 `ClientApp` trait 签名** → 被否，范围更大、与「只改 `input.rs`」相冲（被否方向台账 R2）；③ **借本 change 统一订正 `SNAPSHOT_VERSION` 存量口径差（`config.yaml:13` 的 12 vs 实测 19）** → 被否，属存量口径差、非本轮引入，越界且改四件套会触发规格解锁，由后续独立 change 收口。
- **架构原则与分层依赖**：唯一状态所有者与 `w3-core` 不反向依赖上层不变；ADR 0001 只读参考不复制代码、零资产；ADR 0005 呈现管线唯一接缝 / 命令帧边界不变；`docs/porting/**` 属 L3 推导层、不覆盖权威层。
- **对跨平台确定性的影响**：权威状态 / 哈希 / 快照集合与 `first_difference()` 顶层字段一律不动，golden hash 变化据实登记；`python tools/scripts/verify_all.py` 的 `spec_gate_check()` 因 `status: pending` 报红属预期 fail-closed 信号、不绕过；ADR 0002 复核记录待验证项不变。

### D4 反向验证、门禁与验收边界

- **决定**：新增 CPU 回归覆盖 `specs/rts-command-hud/spec.md` 的 `#### Scenario:`，判据直接比对三层判据与装配映射逐**已登记** `DefId` 结果、未登记 `DefId` 保守 `false` 不生成 `Move`、混选过滤结果、稳定 `EntityId` 落点，并加元断言防恒真；**反向验证（改坏验红，`CODEBUDDY.md §5` 形态① / ②）**四类缺陷态（退化为名称白名单 / 用 `WorldView.speed` 覆盖装配期已登记项 / 绕过 `DefinitionTables::is_movable_def` 另立单判据 / 未登记 `DefId` 被 `None => true` 放行生成 `Move`）MUST 真经生产路径注入、非旁路模拟，证明判据在缺陷态必红、正式态全绿、既有 `crates/w3-client/tests/movability.rs:232-233` 断言不退化，缺陷态 / 修复态命令输出留档。涉及 `w3-core` 权威状态 / 帧序 / 命令排序 / 哈希 / 快照的改动为零，故 `cargo test -p w3-core --test determinism` 作**零改动基线**；`cargo fmt --all -- --check`、`cargo test --workspace`、`python tools/scripts/check_encoding.py`、`openspec validate <name> --strict`、`python tools/scripts/verify_all.py --fingerprint <name>` 全跑，指纹如实记录、不回填。真窗口人工清单「待人工 / 不标通过」（R13.6 / ADR 0002）。
- **备选方案（alternatives considered）**：① **只跑全量门禁、以「全绿」当验证** → 被否，`CODEBUDDY.md §5` 与 `openspec/config.yaml` 的 `rules.tasks` 明确「仅全绿不构成验证」；② **把缺陷态做成旁路模拟（不经过 `InputState::apply`）** → 被否，非生产路径、元断言会恒真（D1 显式失败不静默降级 / `critic` 清单第 11 项③）；③ **以 CPU 全绿 / CI 全绿代签真窗口验收** → 被否，`tasks.md` 组 5 保持 `- [ ]`。
- **架构原则与分层依赖**：正确性 / 确定性优先、显式失败不静默降级；`w3-core` 零依赖与冻结输入边界不变；`CODEBUDDY.md §3` 中文提交信息 / 英文日志边界照旧。
- **对跨平台确定性的影响**：`determinism` 全绿是零改动基线、不是新验证；新回归落在表现层判据、不引入新权威状态 / 命令 / 事件；golden hash 据实登记、不得声称不变。

### D5 单一 owner、参考对照复用、文档契约与规格门

- **决定**：`client-owner` 独占 `crates/w3-client/src/input.rs`；本轮 `spec-steward` 只写 `openspec/`（四件套 + `decision-memo.md`），不改 `crates/` / `docs/` / `tools/` / `.github/` / `CODEBUDDY.md` / CI / 权限配置；`w3-net` / `w3-relay` / `w3-content` / `w3-app` / `Cargo.lock` / 工具脚本 / 许可证 / `UPSTREAM.md` 零改动。参考对照报告在**写本 `design.md` 之前**由 `reference-researcher` 对话内产出（矩阵边界与许可证结论**复用** `openspec/changes/rewrite-gameplay-architecture/design.md:72-94`、标明复用不冒充本轮新产出，Warsmash 锚本轮实际打开核验）；「## 参考项目对照」逐条引用，3 条参考缺口与四方 HEAD 口径差一律 `[待核]` / 回人拍板、不臆造。零资产入库、零 MPQ 派生 JSON / PNG / GLB / 音效，不复制 AGPLv3 代码、不引入 Java / LibGDX、不改许可证。规则文档同步与移植文档契约按 `openspec/config.yaml` 的 `rules.tasks` 与 `decision-memo.md` 两个小节执行。规格门 `status: pending`、不回填指纹、不 self-approve。业务规则 R1.1 / R1.2 / R1.4 / R9.1 / R13.6，1.0 范围 S1–S6 不变。
- **备选方案（alternatives considered）**：① **由 `sim-owner` / `docs-owner` 顺带改内核或文档** → 被否，「一个 change 一个 owner，不要同时改多个 owner 的文件」；② **写「## 省略说明」豁免规格门** → 被否，用户明确拍板「需要另起 change 走规格门」；③ **把参考对照当成新产出 / 把复用结论冒充本轮委派新报告** → 被否，如实标明复用；④ **把 `docs/porting/**` 回写塞进本轮成文期** → 被否，`CODEBUDDY.md §9` 由 `port-doc-syncer` 归档前按 token 完成。
- **架构原则与分层依赖**：`w3-core` 零上层依赖与冻结输入边界不变；ADR 0001 只读参考不复制代码、零资产；ADR 0005 命令帧边界不变；`docs/porting/**` 推导层不覆盖权威层。
- **对跨平台确定性的影响**：`spec_gate_check()` 因 `pending` 报红属预期 fail-closed、不绕过；`SNAPSHOT_VERSION` 契约 / 稳定命令排序 / FNV-1a 哈希不变，golden hash 变化据实登记；ADR 0002 待验证项不变。

## 参考项目对照

> 归属声明：矩阵边界与许可证结论**复用** `openspec/changes/rewrite-gameplay-architecture/design.md:72-94`（标明复用、不冒充本轮新产出）；下列 Warsmash 锚为**本轮实际打开核验**（`reference-researcher` 参考对照报告、对话内产出，写本 `design.md` 之前完成）；矩阵 `docs/references/UPSTREAM.md:98-122`。命中 **T4 主 / T1·T6 边界不变 / T3·T5 交叉 / T2·T7 排除**；`UPSTREAM.md:114` 明定 T3/T4/T5 MUST NOT 参考 `ConcordRTS`。凡涉及 Warsmash 锚行号 / 路径的结论一律 `[待核]`「本地 HEAD 实测、固定提交行号未复核」，不冒充已核。`decision-memo.md` 中来自参考项目的承重约束锚均指向矩阵条目或参考项目内路径。

- **项目 `WarsmashModEngine`（AGPLv3，T4 主命中）**
  - **路径**：`CUnitType.java:35,39,150,154,263`（`speed` / `building` 由定义表注入）；`CAbilityRoot.java:243,246,247,259,262,263`（rooted → `setMoveBehavior(null)` + `setStructure(true)`；uprooting 反之）；`CUnitClassification.java:6,8-21`（`TOWNHALL` / `TREE` / `ANCIENT` / `NEUTRAL` 分类枚举）；`CAbilityNeutralBuilding.java:32,33,100,141,198,202`（`activationRadius` / `interactionType` / `neutralinteract` 数据驱动）。本轮实际打开核验；锚缩写沿用 `docs/references/UPSTREAM.md:14` 固定提交 `f9e0aeed…`，路径 / 行号 `[待核]`。
  - **借鉴**：「定义层数据驱动、分类字段、uprootable 例外」的设计语义，佐证 R1.2 / R1.4 / R9.1「不用名字白名单、由定义层分类与可移动性字段判定」；与 `is_movable_def` 的三层结构（中立建筑类别 / 四族角色 `is_building`·`uprootable` / `UnitDef.speed_raw`）语义同构，**只借鉴设计语义**、不复制代码。
  - **明确不借鉴（含许可证理由）**：AGPLv3 与本项目 GPLv3 组合有条件，**只借鉴设计语义、不得复制任何代码**（`UPSTREAM.md:53,109` / `ADR 0001:17,59,66-73,94-99` / `openspec/config.yaml` 的 `rules.design`）；不引入 Java / LibGDX 依赖、不触发 ADR 0001「决定引入 AGPLv3 代码」复核点、GPLv3-only 不变；用户 2026-12-13 拍板允许的「短代码片段对照」只在 `docs/porting/**` 内、带 `路径:行号` 锚、仅对照用、不进 `crates/`；`float` 数值（`speed` 等）不作事实来源、`UnitDef.speed_raw` 仍 `[待核]`、以本机导出 SLK 核对。
  - **锚**：`docs/references/UPSTREAM.md:14`（固定提交）/ `:53` / `:109`（矩阵 T4）/ `:118-122`（触发时机 / 参考缺口）/ `:98-122`（矩阵）；`docs/decisions/0001-license.md:49,66-73,94-99`；上列 Warsmash 项目内路径（`[待核]`）；`openspec/changes/rewrite-gameplay-architecture/design.md:72-94`（复用）；`WC3-MELEE-RULES.md:362,364,371`（附录「参考项目佐证锚」已有同类机制锚）。
- **项目 `vera20k`（GPLv3 + Section 7，T1 / T6 边界不变）**
  - **路径 / 借鉴**：`src/net/`、`services/relay-protocol/`（`UPSTREAM.md:106,112`；已确认存在）——用户拍板「帧同步底层按 `vera20k`、现有帧同步决定不变」，`fixed.rs` / `frame.rs` / `command.rs` / `state_hash.rs` / `snapshot.rs` 保持不动；本项目 `SimFixed` / 30 Hz 整数帧 / 稳定命令排序 / FNV-1a / `SNAPSHOT_VERSION` 契约不变。
  - **明确不借鉴（含许可证理由）**：本 change 不改帧同步 / 网络载荷 / `w3-net` / `w3-relay`，**不据上游改 ADR 0002 / ADR 0005**，不复制代码（GPLv3 + Section 7 附加条款只有真复制代码时才进入，`ADR 0001:14` / `UPSTREAM.md:50`），**不声称跨平台确定性有新验证**（macOS / ARM64 / 其它 rustc 仍待验证）。
  - **锚**：`docs/references/UPSTREAM.md:106`（T1）/ `:112`（T6 / T7 交叉注记）/ `:114`（交叉参考注记）/ `:50` / `:122`；`docs/decisions/0002-determinism.md` 复核记录；`docs/decisions/0005-protobuf-payload.md`。
- **项目 `godot_warcraft3`（MIT，T3 / T5 交叉）**
  - **路径 / 借鉴**：`docs/design/game/ROADMAP.md:10-14,74-86` Melee Bootstrap「先实现子集」只作**分批范围参照**；`FACTION_UNIT_ROSTERS.md:1-9` 自承「原创三族…名称、造价和数值是…种子，不是最终平衡承诺」，用作「不冒充经典复刻」的自证（`UPSTREAM.md:108,110`）。
  - **明确不借鉴（含许可证理由）**：MIT 与 GPLv3 **单向兼容**（`ADR 0001:49`），但按 `UPSTREAM.md:108,110` 与 ADR 0001 只读参考、**不复制 GDScript / Godot 宿主实现**（ADR 0003 否决 Godot 宿主）；原创三族单位名 / 数值不作经典复刻、不作 `UnitDef` 事实来源；资产与派生 JSON / PNG 一律不入库（ADR 0001）。
  - **锚**：`docs/references/UPSTREAM.md:108`（T3）/ `:110`（T5）/ `:114`（交叉参考注记）/ `:122`（参考缺口）；`docs/decisions/0001-license.md:49`；`godot_warcraft3/docs/design/game/ROADMAP.md:10-14,74-86`；`godot_warcraft3/docs/design/game/FACTION_UNIT_ROSTERS.md:1-9`。
- **项目 `rts_kernel_cs`（MIT，T2）—— 排除、明确不借鉴**：本轮打开 `docs/MOVEMENT.md:73-81`：`:73`「正式玩法必须由权威单位定义约束…未声明跨平台确定性」、`:76`「Definitions are copied into a canonical catalog」；其 **`double` 路线与「不承诺跨平台确定性」不采用**（`UPSTREAM.md:107` / `ADR 0002:15,18,78`），C# 实现不复制；移动积分 / 寻路 / 帧阶段语义本 change 不作事实来源（本 change 只接定义层判据、不动 `w3-core`）。锚 `docs/references/UPSTREAM.md:107` / `:114`；`docs/decisions/0002-determinism.md:15,18,78`；`rts_kernel_cs/docs/MOVEMENT.md:73-81`。
- **项目 `ConcordRTS`（GPL-3.0-only，T7）—— 排除、明确不借鉴**：`UPSTREAM.md:114` 明定 T3/T4/T5 MUST NOT 参考；`README.md:28,41,58,69,79` 自述「逐字节一致」「开发验收完成 N 项」**不作已验证事实**、不得据其声称跨平台确定性已达成；其 RA2/YR 专属格式与规则不作 WC3 事实来源（WC3 业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）；GPL-3.0-only 同族、只读、不复制代码、不引入依赖、不作子模块。锚 `docs/references/UPSTREAM.md:33,112,114`；`docs/decisions/0001-license.md`（2026-11-22 准入复核）；`openspec/config.yaml` 的 `rules.design`。

**参考缺口登记（一律 `[待核]` / 回到人拍板，不臆造）**：① 五项目均无「表现层只读映射 / 装配期登记项不得被 `WorldView.speed` 覆盖」这一本项目 R1.4 反向验证判据，`[取舍]`、不臆造为经典 WC3 事实（`UPSTREAM.md:122`）；② `is_movable_def` 三层判据是已落地骨架 API、参考项目无现成答案，`UnitDef.speed_raw` 仍 `[待核]`、以本机导出 SLK 核对；③ **四方 HEAD 口径差**：本轮实测 Warsmash 本地 HEAD `686554b6`，与固定提交 `f9e0aeed…`（`UPSTREAM.md:14`）及既有三方口径 `1452b9f4` / 194、`53038a9f` / 197、`d5798320` / 198 均不符，且 `W/unit/CUnitClassification.java` 与实际 `simulation/CUnitClassification.java` 路径不符 —— 锚行号 / 路径一律 `[待核]`、固定提交行号未复核、不得写死任一数值为已核。按 `UPSTREAM.md:122`「参考项目也没有答案」与 `openspec/config.yaml` 的 `rules.design`，以上一律**回到用户拍板、不臆造**，不静默写成已核实经典事实、不冻结进权威定义（`decision-memo.md` C7 /「## 待确认项」）。

## Risks / Trade-offs

- **[Risk] 把「接入骨架 API」误做成重组 `RtsMatch` 权威集合 / 改 `app.rs` trait** → Mitigation：D3 / 被否方向台账 R1 / R2，用户 2026-12-14 拍板与 leader 上一轮过度保守澄清如实登记；`git diff` 仅 `crates/w3-client/src/input.rs`，`w3-core` 零 diff。
- **[Risk] 用 `WorldView.speed` 覆盖装配期已登记项，令 R1 bug 从 frame-0 路径复发** → Mitigation：D2 逐字保住 `effective_movability` rustdoc 的 R1.4 反向验证理由；`tasks.md` 3.2 把该退化列为四类缺陷态之一、真经生产路径注入验红；`runtime-entity-orders/spec.md` 既有 Scenario 不改写。
- **[Risk] 判据接入悄悄引入第二套白名单 / 绕过 `DefinitionTables`** → Mitigation：D1 备选④⑤、D4 四类缺陷态改坏验红与元断言防恒真（`critic` 清单第 11 项③），`critic` 第 12 项复核参考对照。
- **[Risk] 逐 `DefId` 直接调 `is_movable_def` 把内核 `None => true` 透传、放行未登记 `DefId` 生成 `Move`** → Mitigation：D1 登记判据（`defs.units().contains_key`）+ 备选⑤⑥；`tasks.md` 1.1 / 3.1 / 3.2 与 `specs/rts-command-hud/spec.md` 的「未登记 `DefId` 保守 `false`」THEN 判据、既有 `crates/w3-client/tests/movability.rs:232-233` 断言不退化（`openspec/config.yaml:45` / R1.4）；**不改 `w3-core`**。
- **[Risk] 把 `[待核]` 数值、四方 HEAD 口径差 / 路径不符写死为已核，或据本 change 声称跨平台确定性有新验证** → Mitigation：「## 参考项目对照」缺口登记与 D1 / D5，`WC3-MELEE-RULES.md §14` 第 2 条；golden hash 据实登记、不得声称不变。
- **[Risk] 把 AGPLv3 借鉴语义误写成可复制代码或许可证已变更** → Mitigation：T4 不借鉴项、`UPSTREAM.md:53,109` / `ADR 0001:66-73,94-99`；本 change 不引入代码 / 依赖、GPLv3-only 不变、未触发复核点，许可证变更属人工独占。
- **[Risk] 规格门 `status: pending` 令 `spec_gate_check()` 报红** → Mitigation：D5——这是走规格门的正确 fail-closed 信号，不绕过、不改门禁、不回填指纹、不 self-approve；指纹由 `python tools/scripts/verify_all.py --fingerprint wire-gameplay-skeleton-to-input-filter` 如实记录供人拍板后回填。
- **[Risk] 移植知识库回写被误认为已完成 / 推导层结论覆盖权威层** → Mitigation：`decision-memo.md`「## 移植文档同步」如实登记「未触及 + 依据」并声明归档前由 `port-doc-syncer` 按 token `warsmash` 回写的条件，`tasks.md` 组 2 / 组 4 声明 `rules.tasks` 契约。
- **[Risk] 以 CPU 全绿 / CI 全绿冒充真窗口验收或规则文档已同步** → Mitigation：D4，真窗口清单「待人工 / 不标通过」；`decision-memo.md`「## 规则文档同步」给真实结论、不由成文期预写「已同步」。
- **[Trade-off] 只接判据、不下发 `LayeredView` / 不重组权威集合** → 换取「ADR 0002 / vera20k 底层契约不动、单一 owner、范围收口」；代价是骨架 API 的其余消费面（`LayeredView` 下发、trait 范围）仍登记为后续独立 change / 已知限制，不冒充已解决。
- **[Trade-off] 参考对照矩阵边界与许可证结论复用上一轮报告** → 换取「不重复委派、如实标明归属」；代价是本轮只新开 Warsmash 锚、锚行号 / 路径仍 `[待核]`，四方 HEAD 口径差回人拍板、不臆造。

## Migration Plan

无数据迁移、无公开契约破坏（无 **BREAKING**）。步骤：① 成文期只写 `openspec/` 四件套 + `decision-memo.md`，`openspec validate wire-gameplay-skeleton-to-input-filter --strict` 通过；② 规格门由 `critic` 按清单第 7 / 10 / 12 / 13 项出报告、**由人拍板**（不拿沉默当授权），批准前不得开工；③ `client-owner` 按 D1 / D2 / D4 改 `input.rs`（含未登记 `DefId` 保守 `false` 的登记判据）并跑四类缺陷态反向验证与零改动 `determinism` 基线；④ `critic` 代码门（全清单）→ 本地中文提交 → **人工 push** → CI 双平台 `python tools/scripts/verify_all.py`；⑤ 移植文档同步（若触及，由 `port-doc-syncer` 按 token `warsmash` 只增不覆盖）与规则文档同步结论收尾 → 归档由人工，`openspec archive` 把本 delta 的 `## ADDED Requirements` 合并进主 `openspec/specs/rts-command-hud/spec.md`、既有 requirement 正文与 Scenario 不变。回滚：仅回退 `input.rs` 的 `derive_movability` 判据来源，不涉及快照 / 协议 / 存档版本号、`SNAPSHOT_VERSION` 不 bump、无迁移脚本。实现期确需改四件套任一 artifact 即视为解锁，MUST 按 `CODEBUDDY.md §8` 同步回查其余三份、重算指纹并重走规格门。

## Open Questions

- golden hash 是否变化 → 据实登记、**不预设结论**、不得声称不变；若结论改变四件套任一 artifact，MUST 按 `CODEBUDDY.md §8` 同步回查其余三份并重走规格门。
- 四方 HEAD 口径差与 Warsmash 锚行号 / 路径不符 → `[待核]`、回人拍板，不写死任一数值为已核；换提交 / 升级时 MUST 回查全部锚。
- T4 本轮新开的 Warsmash 锚是否需落盘 `docs/porting/**` → 归档前由 `port-doc-syncer` 按 token `warsmash` 判定，只增不覆盖、不重编号；本轮成文期不写 `docs/`。
