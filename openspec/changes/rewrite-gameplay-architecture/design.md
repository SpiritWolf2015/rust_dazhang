# Design

## Context

见 `proposal.md`「## Why」：用户 2026-12-13 原始拍板「帧同步底层按 `vera20k`、现有帧同步决定不变；**War3 游戏业务逻辑按 `WarsmashModEngine`**」；已归档 / 已完成的 `rewrite-presentation-architecture` 只重写表现 / 渲染层，是 leader 把「一个 change 的起步范围」误当成「整个复刻方向」，用户本轮明确指出偏差并要求「游戏业务逻辑也按照 WarsmashModEngine 的代码组织架构、数据结构、算法来重写」；经摆明 AGPLv3 不得复制代码、ADR 0002 帧同步内核不动两条硬约束后，用户通过 AskUserQuestion 明确拍板「按 Warsmash 架构复刻玩法层（推荐）」——Rust clean-room 按 Warsmash 组织架构 / 数据结构 / 算法语义重写玩法业务逻辑，范围含 `crates/w3-core/`、由 `sim-owner` 实施，玩法层考古对照报告已完成、再走规格门实施。

本项目现状落点（leader 已核实模块与行号真实）：`RtsMatch`（`crates/w3-core/src/sim_match.rs:413`）、`EntityStore`（`crates/w3-core/src/entity.rs:23`）、`StaticWorld`（`crates/w3-core/src/world.rs:70`）；现有玩法模块 `ability_runtime.rs` / `ability_system.rs` / `command.rs` / `sim_match_frame.rs` / `sim_match_combat.rs` / `nav.rs` / `faction_mechanics.rs` / `faction_neutral.rs` / `melee_mechanisms.rs` / `creep.rs` / `item_shop.rs` / `static_placement.rs` / `gameplay.rs`；`fixed.rs` / `frame.rs` / `command.rs` / `state_hash.rs` / `snapshot.rs` **保持不动**（帧同步底层按 `vera20k`）。实测 `SNAPSHOT_VERSION` / `SIM_VERSION` = 19（`crates/w3-core/src/snapshot.rs:159-160`），与 `openspec/config.yaml:13` 的「当前 12」属存量口径差、非本轮引入。

前置只读报告（本轮对话内产出、逐锚取料，不冒充本会话重新委派）：`warsmash-archaeologist` 玩法层考古对照报告（固定提交 `f9e0aeed…`，`UPSTREAM.md:14`；**三方 HEAD 口径差一律 `[待核]`**：上一轮文档记 `1452b9f4` / 194、上一轮校验记 `53038a9f` / 197、本轮实测 `d5798320` / 198，不得写死任一数值为已核）与 `reference-researcher` 参考对照报告（**T4 主命中 / T1·T6 边界不变 / T3·T5 交叉 / T2·T7 排除**）。锚缩写：`W/` = `WarsmashModEngine/core/src/com/etheller/warsmash/viewer5/handlers/w3x/simulation/`、`U/` = `WarsmashModEngine/core/src/com/etheller/warsmash/units/`、`J/` = `WarsmashModEngine/jassparser/src/com/etheller/interpreter/ast/`、`A/` = `WarsmashModEngine/core/assets/abilityBehaviors/`。矩阵 `docs/references/UPSTREAM.md:98-122`；`docs/porting/**` 属 L3 推导层、非权威（`openspec/config.yaml:50-63` / `CODEBUDDY.md §9`）。规格门 `status: pending`、由人拍板。

## Goals / Non-Goals

**Goals:**

- 以 Rust clean-room 按 `W/CSimulation.java:91,99-143,511` 的**唯一状态所有者**语义重组 `w3-core` 权威集合，按 `W/CUnit.java:109,116-267` / `W/CWidget.java:26-31` / `W/players/CPlayer.java:40-80` 做实体字段分层。
- 按 `U/DataTable.java:22,27,50,81,156` / `U/StandardObjectData.java:27-58,88-95,113-117,189-217,231-253` / `U/manager/MutableObjectData.java:24,27,32,42-56,411,423,425,428` / `W/data/CUnitData.java:59,224-225,241,291-329` 的 **`C*Data` 查表分层**组织构造注入的冻结定义。
- 按 `W/players/CPlayerUnitOrderExecutor.java:18,43-51,81-90,94-116` / `W/orders/COrder.java:10-25` / `W/behaviors/CBehavior.java:8,10` 落地**订单 / 行为状态机骨架**，完全落在既有 30 Hz 整数帧与稳定命令排序内。
- 守住 ADR 0002 确定性契约、ADR 0001 零资产与 AGPLv3 语义参考边界、ADR 0005 命令帧边界、`WC3-MELEE-RULES.md` 的 `R-x.y` 与 1.0 范围 S1–S6；一次成文四件套一致。

**Non-Goals:**

- 不改 `fixed.rs` / `frame.rs` / `command.rs` / `state_hash.rs` / `snapshot.rs` 的契约、帧同步 / 网络载荷 / `w3-net` / `w3-relay` / `w3-content` / `w3-app` 冻结注入边界、许可证与 `UPSTREAM.md`（ADR 0002 / 0004 / 0005）。
- **不复制 `WarsmashModEngine` AGPLv3 代码**、不引入 Java / LibGDX 依赖、不贴可编译完整实现（用户拍板的「照抄代码」方向已被两条硬约束澄清为 clean-room 语义复刻）。
- 不一次吞下技能数据驱动（`W/abilitybuilder/parser/AbilityBuilderParserUtil.java:17-48` / `A/*.json`）、触发器 / JASS 接缝（`W/CSimulation.java:139,1128` / `J/scope/trigger/Trigger.java:16,33,45,71,80,130` / `J/scope/GlobalScope.java:62,84,98-104,485-499,699-702`）、寻路范围枚举（`W/pathing/*` / `W/CWorldCollision.java:11,192-231`）、Melee 初始化动作表、中立实体 / 玩家 / 胜负完整枚举；一律登记为后续独立 change / 已知限制。
- 不把 `float` / delta / 昼夜 `SIMULATION_STEP_TIME` / JASS `GlobalScope` 上层依赖带进 `w3-core` 权威状态；不修订 ADR 0002。
- 不预设 golden hash 不变结论（`[待核]`、据实登记）、不以 CPU 全绿冒充真窗口人工验收、不 self-approve 规格门、不回填指纹。

## Decisions

### D1 选 clean-room 按 Warsmash 组织架构落地玩法层（用户拍板口径）

- **决定**：按 `decision-memo.md` P1 / C1 的用户拍板，用 Rust clean-room 按 Warsmash 组织架构 / 数据结构 / 算法语义重写玩法业务逻辑：`w3-core` 唯一状态所有者集中持有 `units/newUnits/removedUnits/destructables/items/players/handleIdTo*` / `worldCollision` / `seededRandom` / `gameTurnTick` / `activeTimers` 语义的权威集合（`W/CSimulation.java:91,99-143,511`），构造注入冻结定义后建 `C*Data` 查表（`:145-161,173-175`）；实体字段按 widget / unit / player 三层（`W/CWidget.java:26-31` / `W/CUnit.java:109,116-267` / `W/players/CPlayer.java:40-80`）；包分层语义以 Rust 模块 / trait / 组合 / 所有权承接。`CSimulation` 位于 `viewer5/` 包内但**不 import LibGDX 渲染类**（`W/CSimulation.java:22-38,110,139`），经 controller 回调发事件（`:521,529`）、`transient` 标记（`:110`）——本项目承接为 `drain_events()` 只读事件与可重建缓存，MUST NOT 反写模拟状态。业务规则依据 **R1.1 [已核] / R3.1 [已核] / R11.4 [取舍] / R12.2 [取舍] / R12.4 [取舍]**，1.0 范围 S1 / S2 / S3 不变。
- **备选方案（alternatives considered）**：
  - **① clean-room 按 Warsmash 组织架构落地玩法层** → **采纳**（用户 AskUserQuestion 明确拍板）。依据考古报告组织分层 / 算法语义与本项目现状缺口；代价是需重组 `w3-core` 玩法模块、改造既有回归与 golden hash 基线并逐项据实登记；既有 `gameplay-systems` 4 条 requirement 不变。
  - **② 直接照抄 `WarsmashModEngine` Java 代码 / 引入 Java / LibGDX** → **被否**：AGPLv3 与 GPLv3 组合有条件、只借鉴设计语义、不得复制任何代码（`UPSTREAM.md:53,109` / `ADR 0001:17,59,66-73,94-99`）；用户 2026-12-13 拍板接受的 AGPLv3 衍生作品争议只放宽到 `docs/porting/**` 短代码片段对照、**未触发** ADR 0001「决定引入 AGPLv3 代码」复核点、GPLv3-only 不变，许可证变更属人工独占（`CODEBUDDY.md §10`）。本轮用户「照抄代码」方向经 leader 摆明硬约束后已澄清为 clean-room 语义复刻，不冒充用户已确认许可证变更。
  - **③ 继续只重写表现 / 渲染层、玩法业务逻辑留待以后** → **被否**：用户本轮明确指出该理解偏差（leader 把一个 change 的起步范围误当成整个复刻方向），要求立刻启动玩法层新 change。
  - **④ 改 ADR 0002 帧同步契约以承载 Warsmash `1/20f` delta / 昼夜 `float` / JASS `GlobalScope`** → **被否**：用户拍板「现有帧同步决定不变」，本 change 明定 `fixed.rs` / `frame.rs` / `command.rs` / `state_hash.rs` / `snapshot.rs` 契约不动；`[待核]` JASS 接缝若不能在既有 30 Hz 契约内落地，登记缺口回人拍板、不修订 ADR 0002。
  - **⑤ 一次吞下技能数据驱动 / 触发器 JASS / 寻路枚举 / Melee 动作表** → **被否**：参考缺口与范围收口（D3），不臆造、不改多个 owner 的文件。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：SRP / 唯一状态所有者——权威集合、查表、订单 / 行为骨架各守一处；DIP / `w3-core` 不反向依赖上层——`SimulationRenderController` / `GlobalScope` / `PathingGrid` 类上层依赖一律换成 `drain_events()` 只读事件；显式失败不静默降级；只读参考不复制代码（ADR 0001）。
- **对跨平台确定性的影响**：`w3-core` 权威状态组织改动，若新增字段 MUST 同进 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的帧后完整快照与 `first_difference()` 并跑 `cargo test -p w3-core --test determinism`；`HashMap` / `HashSet` 迭代与 `Set<CTimer>` 不得作权威顺序（`W/CSimulation.java:119-122,138,577`），改用 `BTreeMap` + 稳定 `EntityId` 顺序；golden hash 是否变化据实登记、不得声称不变。ADR 0002 复核记录中 macOS / ARM64 / 其它 rustc 仍属待验证项，**不得据本 change 声称跨平台确定性有新验证**。

### D2 与 ADR 0002 张力清单：可直接借鉴语义 vs 必须改写

- **决定**：按考古报告的张力清单逐条处置。**可直接借鉴语义**＝唯一状态所有者、`C*Data` 查表分层、订单 / 行为状态机、按 tick 冷却（`W/CUnit.java:154` 的 `cooldownEndTime`）与每 tick 回复（`W/CUnitMethodsPart1.run():305-312`）、能力行为数据驱动、中立玩家归类（`W/CSimulation.java:180-216` / `W/unit/CUnitClassification.java:12-25`）。**必须改写**＝`float` → `SimFixed`（`W/CWidget.java:29-31` / `W/CUnit.java:118-156` / `W/combat/attacks/CUnitAttack.java:29-64`）；delta 累积 `1/20f`（`WarsmashConstants.java:17`）与昼夜 `float` 累加（`W/CSimulation.java:562-563`）→ 冻结 30 Hz 整数帧、无 delta；无命令排序 → `ExecuteFrame → PlayerId → Sequence → Arrival`；无哈希 → `BTreeMap` + FNV-1a；无快照 → 完整快照（`transient` 思路区分可重建缓存）；上层依赖 → 只读事件。帧循环 `CSimulation.update()` 无 delta → `CUnit.update():698` → `CUnitMethodsPart1.run():146` → `CBehavior.update/begin` → `gameTurnTick++`（`:544`）→ `CTimer` 按 `getEngineFireTick()<=gameTurnTick`（`:583`）→ `globalScope.runThreads()`（`:598`）的顺序语义只作**骨架参照**，MUST NOT 引入 `Gdx.graphics.getDeltaTime()`（`viewer5/handlers/w3x/War3MapViewer.java:1150`）或 `while(updateTime>=STEP)` 渲染驱动循环（`:1169-1174`）。业务规则依据 **R1.3 [已核] / R11.4 [取舍] / R12.2 [取舍] / R12.7 [取舍] / R13.6 [取舍]**；`[待核]` 数值（R5.3 克制矩阵数值、`abilityBehaviors/*.json` 分组）不得冻结进权威定义。
- **备选方案（alternatives considered）**：① 按张力清单逐条 clean-room 改写、ADR 0002 契约不动——**采纳**；② 照搬 Warsmash `float` / delta / 无哈希 / 无快照语义并把 `GlobalScope` / `PathingGrid` 注入 `w3-core`——**被否**，违反 ADR 0002 §1 / §5 与 `w3-core` 零上层依赖；③ 借本 change 修订 ADR 0002 或 `SNAPSHOT_VERSION` 契约——**被否**，用户拍板「现有帧同步决定不变」，越界且改四件套会触发规格解锁；④ 用 `rts_kernel_cs` 的 `double` 路线承载 Warsmash 数值字段——**被否**，矩阵 T2 排除（`UPSTREAM.md:107` / ADR 0002）。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：正确性 / 确定性优先；`w3-core` 零上层依赖与冻结输入边界（ADR 0004）不变；表现层不得反写模拟状态；只读参考不复制代码。
- **对跨平台确定性的影响**：所有 `float` / delta / 昼夜累加 / 渲染帧率 / 墙钟一律不进权威状态 / 状态哈希 / 快照；`SimFixed` Q47.16、30 Hz 整数帧、稳定命令排序、FNV-1a 与 `SNAPSHOT_VERSION` 完整快照契约不变；新增权威状态按 `CODEBUDDY.md §5` 同步进哈希与快照，反向验证改坏验红（D4）。不构成 ADR 0002 跨平台确定性的新验证。

### D3 范围收口：第一个 change 只做组织架构，参考缺口回到人拍板

- **决定**：本 change 只做玩法层组织架构落地（D1 / D2），技能数据驱动、触发器 / JASS 接缝、寻路范围枚举、Melee 动作表、中立实体 / 玩家 / 胜负完整枚举登记为**后续独立 change / 已知限制**。参考缺口逐条如实登记、回到人拍板、不臆造（`UPSTREAM.md:122` / `openspec/config.yaml` 的 `rules.design`）：① Melee 初始化动作表语义不在 Warsmash 固定提交内（`UPSTREAM.md:109` 指向 `godot_warcraft3/docs/design/game/ROADMAP.md` §0 / §2-C）；② `A/*.json` 15 个按种族命名、分组不对称（兽族仅 `orcHeroActives.json`，`core/assets/abilityBehaviors/orcHeroActives.json:1-4`），不得据此推经典技能清单；③ AGPLv3 clean-room 借鉴的模块粒度与衍生作品边界；④ `[待核]` JASS 脚本接缝能否在既有 30 Hz 契约内落地，若不能登记缺口回人拍板、**不修订 ADR 0002**；⑤ 三方 HEAD 口径差（`1452b9f4` / 194、`53038a9f` / 197、`d5798320` / 198）一律 `[待核]`，不得写死任一数值为已核；⑥ golden hash 是否变化据实登记、不预设。补充锚：`jassparser/antlr-src/Jass.g4`、`fdfparser/antlr-src/FDF.g4`、`resources/Scripts/Abilities/Human/Archmage/Blizzard.j`、`resources/Scripts/melee.jui:1-18,21-25` 只作格式 / 语义边界、不作事实来源。业务规则依据 **R5.1 [已核] / R5.2 [已核] / R5.3 [已核框架/已核数值，不冻结] / R9.1 [已核] / R13.6 [取舍]**。
- **备选方案（alternatives considered）**：① 只做组织架构 + 逐条登记缺口——**采纳**；② 一次吞下全玩法语义（技能 / 触发器 / 寻路 / Melee 动作表）——**被否**，参考缺口未决、越出本 change 范围、涉及多个 change 与 owner；③ 凭 `A/*.json` 分组臆造经典技能清单或把 `[待核]` 数值冻结进权威定义——**被否**，`rules.design` / `WC3-MELEE-RULES.md §14` 第 2 条；④ 把三方 HEAD 口径差写死为已核或据此宣称锚已复核——**被否**，一律 `[待核]` 回人拍板。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：显式失败不静默降级——缺口登记而非静默按「未命中」跳过；SRP——一次 change 只解决玩法层组织架构一处；`docs/porting/**` 属 L3 推导层、不覆盖权威层。
- **对跨平台确定性的影响**：缺口结论与 `[待核]` 数值只作文档登记，不进权威状态 / 哈希 / 快照；`[待核]` 数值不得冻结进权威定义；不改变 ADR 0002 契约，也不构成跨平台确定性的新验证。

### D4 验证策略：回归 + 反向验证（改坏验红）+ 确定性门禁 + 人工验收边界

- **决定**：新增 / 修改覆盖「唯一所有者与分层字段的逐帧哈希一致」「混合选中集合的 R1 可移动性过滤」「订单骨架不改命令排序与帧相位」的回归；按 `CODEBUDDY.md §5` 形态① / ② 构造退化——`HashMap` 迭代顺序、delta 帧推进、归属校验旁路、新增权威状态遗漏进哈希 / 快照——缺陷态真经生产路径注入，证明判据必失败、正式态必通过，并以元断言防判据恒真、缺陷态 / 修复态命令输出留档。MUST 重跑 `cargo test -p w3-core --test determinism -- --nocapture`；全量门禁含 `cargo fmt --all -- --check`、`cargo test --workspace`、`python tools/scripts/check_encoding.py`、`openspec validate rewrite-gameplay-architecture --strict`、`python tools/scripts/verify_all.py --fingerprint rewrite-gameplay-architecture`（如实记录、不回填门禁）；真窗口人工清单「待人工 / 不标通过」，CI MUST NOT 声称已验证真实画面。业务规则依据 **R12.4 [取舍] / R13.6 [取舍] / R1.4 [已核]+[取舍]**。
- **备选方案（alternatives considered）**：① 只跑 `cargo test --workspace` 全绿即放行——**被否**，违反 `CODEBUDDY.md §5` 反向验证硬门禁；② 把 golden hash 不变写成已确认或据本 change 声称跨平台确定性新验证——**被否**，golden hash 是否变化据实登记、ADR 0002 待验证项不变；③ 用离屏 / CPU 全绿替代真窗口验收——**被否**，`CODEBUDDY.md §9` 人工清单边界；④ 把规格门写成 `approved` / 回填指纹绕过 `pending` 报红——**被否**，规格门由人拍板。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：显式失败不静默降级——反例必经真实判据路径、非旁路模拟；中文提交信息 / rustfmt / 跨平台 Python 脚本基线照旧；ADR 0005 命令帧边界不受影响。
- **对跨平台确定性的影响**：新增回归属 `w3-core` 权威状态 / 帧序 / 命令排序 / 哈希 / 快照判据，MUST 证明缺陷态失败、修复态通过；`determinism` 全绿是必要条件而非充分条件；golden hash 变化据实登记、不宣称不变，不构成 ADR 0002 跨平台确定性的新验证。

### D5 确定性 / 资产 / 版本边界、单一 owner、移植文档契约与规格门

- **决定**：`sim-owner` 独占 `crates/w3-core/` 玩法层改动；`w3-net` / `w3-relay` / `w3-content` / `w3-app` / `Cargo.lock` / CI / 工具脚本 / `.codebuddy/` / `docs/references/UPSTREAM.md` 零改动，本轮 `spec-steward` 只写 `openspec/`，归档前 `port-doc-syncer` 按 `tasks.md` 组 4 契约回写 `docs/porting/**`（上游 token 仅 `warsmash`）。零资产入库、零 MPQ 派生 JSON / PNG / GLB / 音效，不复制 AGPLv3 代码、不引入 Java / LibGDX、不改许可证；`config.yaml` 的「当前 12」与实测 `snapshot.rs:159` 的 19 属**存量口径差、非本轮引入、不据本 change 统一订正**；golden hash 是否变化据实登记、不得声称不变。规格门 `status: pending`、不回填指纹、不 self-approve。业务规则依据 **R12.2 [取舍] / R12.4 [取舍] / R12.7 [取舍]**，1.0 范围 S1 / S2 不变。
- **备选方案（alternatives considered）**：① 由 `client-owner` / `content-owner` 顺带改表现层或导出管线——**被否**，「一个 change 一个 owner，不要同时改多个 owner 的文件」；② 顺带改 `UPSTREAM.md` 矩阵或统一订正 `SNAPSHOT_VERSION` 存量口径差——**被否**，本 change 只写 `openspec/`、越界且改四件套会触发规格解锁，由后续独立 change 收口；③ 写「## 省略说明」豁免规格门——**被否**，用户明确拍板走规格门；④ 把 `docs/porting/**` 回写塞进本轮 `spec-steward` 成文期——**被否**，`CODEBUDDY.md §9` 由 `port-doc-syncer` 归档前按 token 完成。
- **架构原则与分层依赖（ADR 0002 及 config.yaml context）**：唯一状态所有者与 `w3-core` 不反向依赖上层不变；ADR 0001 只读参考不复制代码、零资产；ADR 0005 呈现管线唯一接缝 / 命令帧边界不变；`docs/porting/**` 属 L3 推导层、不覆盖权威层。
- **对跨平台确定性的影响**：`python tools/scripts/verify_all.py` 的 `spec_gate_check()` 因 `status: pending` 报红属预期 fail-closed 信号、不绕过；`SNAPSHOT_VERSION` 契约 / 稳定命令排序 / FNV-1a 哈希不变，golden hash 变化据实登记；ADR 0002 复核记录的待验证项（macOS / ARM64 / 其它 rustc）不变。

## 参考项目对照

> 归属声明：本小节逐条引用本轮用户任务书提供的「已完成的前置只读报告」（`warsmash-archaeologist` 玩法层考古对照报告与 `reference-researcher` 参考对照报告、对话内产出、leader 转达），**不冒充本会话重新委派产出新报告**；锚缩写见「## Context」，固定提交 `docs/references/UPSTREAM.md:14` = `f9e0aeed…`，本地 HEAD `d5798320` / 198 与另两方 `1452b9f4` / 194、`53038a9f` / 197 口径差**一律 `[待核]`**、不得写死任一数值为已核；凡涉及 `W/` / `U/` / `J/` / `A/` 锚的结论一律标 `[待核]`（本地 HEAD 实测、固定提交行号未复核），不冒充已核。矩阵命中 **T4 主 / T1·T6 边界不变 / T3·T5 交叉 / T2·T7 排除**；`UPSTREAM.md:114` 明定 T3/T4/T5 MUST NOT 参考 `ConcordRTS`。`decision-memo.md` 中来自参考项目的承重约束锚均指向矩阵条目或参考项目内可核验路径。

- **项目 `WarsmashModEngine`（AGPLv3，T4 主命中 / 玩法层考古，`decision-memo.md` C2–C5 / C8 / C9）**
  - **路径**：`W/CSimulation.java:22-38,91,99-143,110,139,145-161,173-175,180-216,511,521,529,544,562-563,577,583,589-593,598,1128,119-122,138`；`W/CUnit.java:109,116-267,154,118-156,698,1435,1444`；`W/CWidget.java:26-31,29-31`；`W/players/CPlayer.java:40-80,43-70`；`W/players/CPlayerUnitOrderExecutor.java:18,27-40,43-51,81-90,94-116`；`W/orders/COrder.java:10-25`；`W/behaviors/CBehavior.java:8,10`；`W/CUnitMethodsPart1.run():146,176-208,229,254,305-312,324`；`W/data/CUnitData.java:59,224-225,241,291-329`；`W/abilities/CAbility.java:12-25`；`W/abilitybuilder/parser/AbilityBuilderParserUtil.java:17-48`；`W/combat/attacks/CUnitAttack.java:29-64`；`W/combat/attacks/CAttackType.java:5` / `CDefenseType.java:5-13`；`W/pathing/{CPathfindingProcessor,GridMapping,Node,PathfindingJob,Direction}.java`；`W/CWorldCollision.java:11,192-231`；`W/trigger/JassGameEventsWar3.java:20-65`；`W/unit/CUnitClassification.java:12-25`；`W/destructable/CDestructableType.java:8-25`；`W/abilities/neutral/CAbilityNeutralBuilding.java:22,43,80`；`W/players/CPlayerGameResult.java:5-9`；`U/DataTable.java:22,27,50,81,156`；`U/StandardObjectData.java:27-58,88-95,113-117,189-217,231-253`；`U/manager/MutableObjectData.java:24,27,32,42-56,411,423,425,428`；`J/scope/trigger/Trigger.java:16,33,45,71,80,130`；`J/scope/GlobalScope.java:62,84,98-104,485-499,699-702`；`A/*.json`（15 个按种族命名）；`core/assets/abilityBehaviors/orcHeroActives.json:1-4`；`core/src/com/etheller/warsmash/util/WarsmashConstants.java:17,57`；`viewer5/handlers/w3x/War3MapViewer.java:1150,1169-1174`；`jassparser/antlr-src/Jass.g4`；`fdfparser/antlr-src/FDF.g4`；`resources/Scripts/Abilities/Human/Archmage/Blizzard.j`；`resources/Scripts/melee.jui:1-18,21-25`。
  - **借鉴**：唯一状态所有者与构造注入 5 份 parsed*Data 后建 5 张 `C*Data` 查表；widget / unit / player 实体字段分层；`CPlayerUnitOrderExecutor` 归属校验 → `unit.order(...)` → `COrder` 目标类型 → `CBehavior.update/begin` 的订单 / 行为状态机；按 tick 的 `cooldownEndTime` / 每 tick 回复 / `onTick`；能力行为数据驱动与包分层；中立玩家归类（`neutralAggressive` / `neutralPassive`）与 `CUnitClassification` 语义。以上**只借鉴设计语义链**，以 Rust 模块 / trait / 组合 / 所有权 clean-room 落地（D1 / D2）。
  - **明确不借鉴（含许可证理由）**：AGPLv3 与本项目 GPLv3 组合有条件，**只借鉴设计语义、不得复制任何代码**、不引入 Java / LibGDX 依赖（`UPSTREAM.md:53,109` / `ADR 0001:17,59,66-73,94-99`）；用户 2026-12-13 拍板允许的「短代码片段对照」只在 `docs/porting/**` 内、带 `路径:行号` 锚、仅对照用、不贴可编译完整实现、不进 `crates/`、**未触发** ADR 0001「决定引入 AGPLv3 代码」复核点、GPLv3-only 不变（`docs/porting/00-索引.md`「合规边界」/ ADR 0001 修订记录）。`float` → `SimFixed`、delta `1/20f` / 昼夜 `float` / `Gdx.graphics.getDeltaTime()` → 冻结 30 Hz 整数帧、无命令排序 → 稳定排序、无哈希 → `BTreeMap` + FNV-1a、无快照 → 完整快照、`SimulationRenderController` / `GlobalScope` / `PathingGrid` 上层依赖 → `drain_events()` 只读事件，一律**必须改写**（D2）；技能数据驱动 / 触发器 JASS / 寻路枚举 / Melee 动作表属后续独立 change，不作本 change 事实来源（D3）。
  - **锚**：`docs/references/UPSTREAM.md:14`（固定提交）/ `:53` / `:109`（矩阵 T4）/ `:118-122`（触发时机 / 参考缺口）；`docs/decisions/0001-license.md:17,59,66-73,94-99`；`docs/decisions/0002-determinism.md`（ADR 0002 §1 / §5）；上列全部 `W/` / `U/` / `J/` / `A/` 路径（`[待核]`：本地 HEAD 实测、固定提交行号未复核）；`decision-memo.md` C2–C5 / C8–C11。

- **项目 `vera20k`（GPLv3 + Section 7，T1 / T6 边界不变）**
  - **路径 / 借鉴**：`src/net/`、`services/relay-protocol/`、`docs/`（`UPSTREAM.md:106` / `:112`）——用户拍板「帧同步底层按 `vera20k`、现有帧同步决定不变」，`fixed.rs` / `frame.rs` / `command.rs` / `state_hash.rs` / `snapshot.rs` 保持不动；本项目 `SimFixed` / 30 Hz 整数帧 / 稳定命令排序 / FNV-1a / `SNAPSHOT_VERSION` 契约不变。
  - **明确不借鉴**：本 change 不改帧同步 / 网络载荷 / `w3-net` / `w3-relay`，**不据上游提议改 ADR 0002 / ADR 0005**，不复制代码（GPLv3 + Section 7 附加条款只有真的复制代码时才进入，`ADR 0001:14` / `UPSTREAM.md:50`），**不声称跨平台确定性有新验证**（macOS / ARM64 / 其它 rustc 仍待验证）。
  - **锚**：`docs/references/UPSTREAM.md:106`（T1）/ `:112`（T7 交叉注记）/ `:114`（交叉参考注记）/ `:50`；`docs/decisions/0002-determinism.md` 复核记录；`docs/decisions/0005-protobuf-payload.md`。

- **项目 `godot_warcraft3`（MIT，T3 / T5 交叉）**
  - **路径 / 借鉴**：`godot_warcraft3/docs/design/game/ROADMAP.md:12,74-86`（Melee Bootstrap 阶段判据）只作**分批范围参照**；`docs/data/PIPELINE.md` / `WC3_ASSET_PATHS.md` / `CONTENT_PACKS.md` 的 SLK / 地图数据分层口径（`UPSTREAM.md:108` / `:110`）。
  - **明确不借鉴（含许可证理由）**：MIT 与 GPLv3 **单向兼容**（`ADR 0001:49`），但本项目按 `UPSTREAM.md:108` / `:110` 与 ADR 0001 只读参考、**不复制 GDScript / Godot 宿主实现**（ADR 0003 否决 Godot 宿主），资产与派生 JSON / PNG 一律不入库；`ROADMAP.md` 的 Melee 初始化动作表语义**不在 Warsmash 固定提交内**，登记为参考缺口回人拍板、不臆造（`UPSTREAM.md:109` / `:122`）。
  - **锚**：`docs/references/UPSTREAM.md:108`（T3）/ `:109`（T4 缺口指向）/ `:110`（T5）/ `:122`（参考缺口）/ `:114`；`docs/decisions/0001-license.md:49`；`godot_warcraft3/docs/design/game/ROADMAP.md:12,74-86`。

- **项目 `rts_kernel_cs`（MIT，T2）—— 排除、明确不借鉴**：`docs/FRAMEWORK.md` / `MOVEMENT.md` / `NAVIGATION.md` 的移动 / 寻路 / 帧阶段语义本 change 不作事实来源；其 **`double` 路线与「不承诺跨平台确定性」不采用**（`UPSTREAM.md:107` / ADR 0002）。锚 `docs/references/UPSTREAM.md:107` / `:114`；`docs/decisions/0002-determinism.md`。

- **项目 `ConcordRTS`（GPL-3.0-only，T7）—— 排除、明确不借鉴**：`UPSTREAM.md:114` 明定 T3/T4/T5 MUST NOT 参考；其 RA2/YR 专属格式（SHP / VXL / TMP / MIX / INI）、规则 / 地图 / 单位 / 科技 / 数值 / 键位绝不作 WC3 事实来源（WC3 业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）；`README.md` 自述「开发验收完成 N 项」「逐字节一致」不作已验证事实、不得据其声称跨平台确定性已达成；只读、不复制代码、不引入依赖、不作子模块。锚 `docs/references/UPSTREAM.md:112`（T7）/ `:114`（交叉参考注记）/ `openspec/config.yaml` 的 `rules.design`。

**参考缺口登记（一律 `[待核]` / 回到人拍板，不臆造）**：① Melee 初始化动作表语义不在 Warsmash 固定提交内（`UPSTREAM.md:109` → `ROADMAP.md` §0 / §2-C）；② `A/*.json` 15 个按种族分组不对称（兽族仅 `orcHeroActives.json`），不得据此推经典技能清单；③ AGPLv3 clean-room 借鉴的模块粒度与衍生作品边界；④ `[待核]` JASS 脚本接缝能否在既有 30 Hz 契约内落地（若不能登记缺口回人拍板、不修订 ADR 0002）；⑤ 三方 HEAD 口径差（`1452b9f4` / 194、`53038a9f` / 197、`d5798320` / 198）与 `W/` / `U/` / `J/` / `A/` 锚行号未复核；⑥ golden hash 是否变化据实登记、不预设；⑦ `WarsmashModEngine` 自身 `float` / delta / 无哈希 / 无快照处不作 ADR 0002 契约的事实来源。按 `UPSTREAM.md:122`「参考项目也没有答案」与 `openspec/config.yaml` 的 `rules.design`，以上一律**回到用户拍板、不臆造**，不静默写成已核实经典事实、不冻结进权威定义（`decision-memo.md` C11 / D3）。

## Risks / Trade-offs

- **[Risk] 把用户「照抄代码」方向误写成可复制 AGPLv3 代码或许可证已变更** → Mitigation：proposal / decision-memo 如实登记偏差澄清与许可证边界，D1 备选②、`UPSTREAM.md:53,109` / `ADR 0001:66-73,94-99`；本 change 不引入代码 / 依赖、GPLv3-only 不变、未触发复核点，许可证变更属人工独占。
- **[Risk] 借本 change 改 ADR 0002 帧同步契约（float / delta / JASS GlobalScope / 无哈希 / 无快照）** → Mitigation：D2 张力清单逐条「必须改写」，`fixed.rs` / `frame.rs` / `command.rs` / `state_hash.rs` / `snapshot.rs` 契约不动，用户拍板「现有帧同步决定不变」。
- **[Risk] 新增权威状态字段未同时进状态哈希与 `SNAPSHOT_VERSION` 快照，或 `HashMap` 迭代顺序作权威顺序** → Mitigation：D1 / D2 / specs「唯一所有者与分层字段」与「反向验证」，`cargo test -p w3-core --test determinism` 重跑 + 缺陷态遗漏进哈希 / 快照反例断言。
- **[Risk] 把 `[待核]` 数值、三方 HEAD 口径差、`A/*.json` 分组不对称冻结进权威定义或冒充已核** → Mitigation：D3 /「## 参考项目对照」缺口登记，一律 `[待核]` 回人拍板、不静默改规则（`WC3-MELEE-RULES.md §14`）。
- **[Risk] 一次吞下技能数据驱动 / 触发器 JASS / 寻路枚举 / Melee 动作表，或把参考缺口臆造成已核语义** → Mitigation：D3 范围收口、后续独立 change / 已知限制登记。
- **[Risk] 规格门 `status: pending` 令 `spec_gate_check()` 报红** → Mitigation：D5——这是走规格门的正确 fail-closed 信号，不绕过、不改门禁、不回填指纹、不 self-approve；指纹由 `python tools/scripts/verify_all.py --fingerprint rewrite-gameplay-architecture` 如实记录供人拍板后回填。
- **[Risk] 移植知识库回写被误认为已完成 / 推导层结论覆盖权威层** → Mitigation：`decision-memo.md`「## 移植文档同步」如实登记「尚未同步 + 依据」、`tasks.md` 组 4 声明 `rules.tasks` 契约并由 `port-doc-syncer` 归档前按 token 完成、`python tools/scripts/check_porting_docs.py` 复跑。
- **[Risk] 以 CPU 全绿 / CI 全绿冒充真窗口验收或跨平台确定性新验证** → Mitigation：D4，真窗口清单「待人工 / 不标通过」，ADR 0002 复核记录的待验证项不变、golden hash 变化据实登记。
- **[Trade-off] 只借鉴 Warsmash 组织架构语义、不引入 Java 实现与 JASS / GlobalScope 接缝** → 换取「不复制 AGPLv3 代码、ADR 0002 契约不动」；代价是技能数据驱动 / 触发器 / 寻路 / Melee 动作表不在本 change 范围，逐项登记为取舍与后续独立 change，不冒充已解决。
- **[Trade-off] 第一个 change 只落地组织架构 + golden hash 变化据实登记** → 换取「范围收口、四件套一致、不拿沉默当授权」；代价是既有回归与 golden hash 基线可能需按新组织重算，若结论改变四件套任一 artifact 须按 `CODEBUDDY.md §8` 同步回查并一起更新、重走规格门。

## Migration Plan

1. 规格门：由 `critic` 按清单第 7 / 10 / 12 / 13 项审四件套一致性、参考对照、规则符合性与决策纪要，出报告后**由人拍板**；`status: pending` 期不得开工、不回填指纹。
2. `/opsx:apply` 由单一 owner `sim-owner` 在 `crates/w3-core/` 落地唯一状态所有者 / 实体字段分层 / 查表组织 / 订单·行为骨架（D1 / D2），按 `tasks.md` 组 1–3 顺序推进；每完成一项勾对应复选框。
3. 一次考古对照（玩法层考古对照报告**已完成**，`warsmash-archaeologist` 只读）→ 移植文档同步（`port-doc-syncer` 按 `tasks.md` 组 4 契约回写 `docs/porting/**`，上游 token 仅 `warsmash`，`check_porting_docs.py` 复跑）→ `critic` 代码门（全清单）→ 本地中文提交 → **人工 push** → CI 双平台 `python tools/scripts/verify_all.py` → 真窗口人工清单逐项由人工观察 → `/opsx:archive`（人工）。
4. 回滚策略：组织架构全在 `w3-core` 玩法模块、不改 `fixed.rs` / `frame.rs` / `command.rs` / `state_hash.rs` / `snapshot.rs` 契约，可整批回退玩法模块改动；若已 bump 快照版本或改变 golden hash，按 `CODEBUDDY.md §5` / ADR 0002 §7 明确拒绝旧版本恢复，不做静默兼容；`docs/porting/**` 属只增不覆盖的推导层，回退实现不删除既有篇目。
5. 任何四件套 artifact 改动按 `CODEBUDDY.md §8` 同步回查其余三份并一起更新、重算指纹并重走规格门（重新出 `critic` 报告、由人拍板），不得由实现方自行放行。

## Open Questions

- **golden hash 是否变化**：**待确认项、据实登记、不预设结论**。推荐「按新组织重算并如实登记，不声称不变」；依据 `CODEBUDDY.md §5` 与本轮用户任务书「golden hash 是否变化据实登记、不得声称不变」；代价是既有 golden hash 基线可能需更新、须走反向验证；备选为预先写死「不变」（被否于 D4 备选②）。结论若改变四件套任一 artifact，MUST 按 `CODEBUDDY.md §8` 同步回查其余三份、重算指纹并重走规格门。
- **三方 HEAD 口径差（`1452b9f4` / 194、`53038a9f` / 197、`d5798320` / 198）与 `W/` / `U/` / `J/` / `A/` 锚行号**：`[待核]`，一律回人拍板，不写死任一数值为已核；换提交 / 升级时 MUST 回查全部锚。
- **`[待核]` JASS 脚本接缝能否在既有 30 Hz 契约内落地**：若不能登记缺口回人拍板、**不修订 ADR 0002**；本 change 不实现触发器 / JASS。
- **AGPLv3 clean-room 借鉴的模块粒度与衍生作品边界**：参考缺口，回人拍板；本 change 不复制代码、不改许可证。
- **真窗口人工观感验收、CI 双平台裁决**：待人工，清单一律「待人工 / 不标通过」，本机全绿不冒充 CI 通过。
